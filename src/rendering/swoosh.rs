use bevy::{
    asset::{embedded_asset, RenderAssetUsages},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::{AsBindGroup, Extent3d, TextureDimension, TextureFormat},
    shader::ShaderRef,
};

use crate::animation::PoseStyle;
use crate::colors::{colors, Paint};
use crate::layers::effect_order;
use crate::attack::{dagger_outline, AttackPhase, CriticalStrike, DaggerSwing};
use crate::player::combat::DAGGER_POSES;
use crate::stats::Blade;

pub(super) struct SwooshPlugin;

impl Plugin for SwooshPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/swoosh.wesl");
        bevy::asset::embedded_asset!(app, "shaders/ring.wesl");
        app.add_plugins((MaterialPlugin::<Swoosh>::default(), MaterialPlugin::<BrushRing>::default()))
            .add_systems(
                Update,
                draw_swings
                    .after(crate::attack::charge_phase_system)
                    .after(crate::attack::lifetimes),
            );
    }
}

#[derive(Asset, AsBindGroup, Clone, Debug, TypePath)]
struct Swoosh {
    #[uniform(0)]
    ink: Vec4,
    #[uniform(0)]
    trail: Vec4,
    #[uniform(0)]
    edge: Vec4,
    #[uniform(0)]
    bevel: Vec4,
    // Atlas row and swing direction (zero draws both blades).
    #[uniform(0)]
    stroke: Vec2,
    // The other blade, for the third cut. Then smoke, sparks, how far along, a seed.
    #[uniform(0)]
    other: [Vec4; 4],
    #[uniform(0)]
    power: Vec4,
    #[texture(1)]
    poses: Handle<Image>,
}

/// The ring under a flip landing: half smoke, half lightning, violet in Revenge.
#[derive(Asset, AsBindGroup, Clone, TypePath)]
pub(crate) struct BrushRing {
    // Start time, how long it lives, power, seed.
    #[uniform(0)]
    pub ring: Vec4,
}

impl Material for BrushRing {
    fn fragment_shader() -> ShaderRef {
        "embedded://isometric/rendering/shaders/ring.wesl".into()
    }
    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }
    fn depth_bias(&self) -> f32 {
        effect_order::GROUND_RING
    }
    fn enable_prepass() -> bool {
        false
    }
    fn enable_shadows() -> bool {
        false
    }
}

/// Outline, trail, body and the thin accent. Mostly black or white, a little color.
fn tones(paints: [Paint; 4]) -> [Vec4; 4] {
    paints.map(|paint| paint.linear().extend(1.))
}

impl Material for Swoosh {
    fn fragment_shader() -> ShaderRef {
        "embedded://isometric/rendering/shaders/swoosh.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn depth_bias(&self) -> f32 {
        effect_order::CUT
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

impl Swoosh {
    fn new(swing: &DaggerSwing, critical: bool, pose: f32, poses: Handle<Image>) -> Self {
        let (red, blue, storm) = (
            colors().red_blade.cut,
            colors().blue_blade.cut,
            colors().both_blades.cut,
        );
        let (mut first, second, power) = match (swing.revenge, swing.blade()) {
            (true, _) => (storm, storm, Vec2::ONE),
            (_, Blade::Red) => (red, red, Vec2::X),
            (_, Blade::Blue) => (blue, blue, Vec2::Y),
            _ => (red, blue, Vec2::ONE),
        };
        if critical && !swing.revenge && swing.blade() != Blade::Blue {
            first[3] = colors().red_blade.cut_critical;
        }
        let direction = match swing.combo {
            1 => -1.0,
            2 => 0.0,
            _ => 1.0,
        };

        let [ink, trail, edge, bevel] = tones(first);
        Self {
            ink,
            trail,
            edge,
            bevel,
            other: tones(second),
            power: power.extend(0.0).extend(0.0),
            stroke: Vec2::new(pose, direction),
            poses,
        }
    }
}

fn draw_swings(
    swings: Query<(
        Entity,
        &DaggerSwing,
        Option<&ChildOf>,
        Option<&crate::attack::Lifetime>,
        Has<CriticalStrike>,
        Option<&MeshMaterial3d<Swoosh>>,
    )>,
    style: Res<PoseStyle>,
    phases: Query<&AttackPhase>,
    mut poses: Local<Option<Handle<Image>>>,
    mut images: ResMut<Assets<Image>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Swoosh>>,
    mut commands: Commands,
) {
    for (entity, swing, owner, lifetime, critical, handle) in &swings {
        let progress = if let Some(owner) = owner {
            let Ok(phase) = phases.get(owner.parent()) else { continue };
            phase.timer.fraction()
        } else if let Some(lifetime) = lifetime {
            lifetime.0.fraction()
        } else {
            continue;
        };
        // The middle third of the 60-frame clip is the active strike.
        let frame = style.frame((1.0 + progress) * 20.0, DAGGER_POSES);
        let index = DAGGER_POSES[..4].partition_point(|&key| key <= frame) - 1;
        let start = DAGGER_POSES[index];
        let end = DAGGER_POSES[index + 1];
        // Stepped playback always lands on an integer. F7 blends between poses.
        let pose = index as f32 + (frame - start) / (end - start);
        if let Some(handle) = handle {
            if let Some(mut material) = materials.get_mut(handle) {
                if material.stroke.x == pose {
                    continue;
                }
                material.stroke.x = pose;
            }
        } else {
            let atlas = poses.get_or_insert_with(|| images.add(dagger_atlas()));
            // The strike owns the effect, including its facing, lunge and despawn.
            let mut material = Swoosh::new(swing, critical, pose, atlas.clone());
            if owner.is_none() {
                // The delayed copy of a cut is only smoke.
                [material.ink, material.trail, material.edge, material.bevel] = tones(colors().red_blade.cut);
                material.other = tones(colors().red_blade.cut);
                material.power = Vec4::X;
            }
            material.power.w = (entity.index_u32() % 97) as f32;
            commands.entity(entity).insert((
                Mesh3d(meshes.add(ribbon(swing.size))),
                MeshMaterial3d(materials.add(material)),
            ));
        }
    }
}

// Four 48x24 drawings. The symbols . - + # mean transparent, shadow,
// steel and highlight. Omitted pixels at the end of a row are transparent.
fn dagger_atlas() -> Image {
    let mut pixels = Vec::new();
    for row in include_str!("dagger_poses.txt")
        .lines()
        .filter(|row| !row.is_empty())
    {
        assert!(row.len() <= 48);
        let mut line = [0; 48];
        for (pixel, symbol) in line.iter_mut().zip(row.bytes()) {
            *pixel = match symbol {
                b'.' => 0,
                b'-' => 85,
                b'+' => 170,
                b'#' => 255,
                _ => panic!("Unknown dagger palette index"),
            };
        }
        pixels.extend(line);
    }
    assert_eq!(pixels.len(), 48 * 24 * 4);
    Image::new(
        Extent3d {
            width: 48,
            height: 24 * 4,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::R8Unorm,
        RenderAssetUsages::default(),
    )
}

const SHADOW_HEIGHT: f32 = 0.08;

// Rapier uses only XY. Project the same silhouette onto the ground so the
// elevated blade still communicates its reach in the isometric view.
fn ribbon(size: Vec2) -> Mesh {
    let points = dagger_outline(size);
    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();
    for (height, row) in [(SHADOW_HEIGHT, 2.0), (DaggerSwing::HEIGHT, 0.0)] {
        let z = height - DaggerSwing::HEIGHT;
        let base = positions.len() as u16;
        for p in points {
            positions.push(p.extend(z).to_array());
            uvs.push([p.y / size.y + 0.5, p.x / size.x + 0.5 + row]);
        }
        for i in 2..points.len() as u16 {
            indices.extend([base, base + i - 1, base + i]);
        }
    }
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(
        Mesh::ATTRIBUTE_NORMAL,
        vec![[0.0, 0.0, 1.0]; positions.len()],
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
    .with_inserted_indices(Indices::U16(indices))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::player::combat::{PlayerCombat, RunUpgrade, StrikePattern};

    #[test]
    fn cutting_edge_tracks_base_and_upgraded_hitboxes() {
        let mut combat = PlayerCombat::default();
        for upgrade in [None, Some(RunUpgrade::LongBlades), Some(RunUpgrade::Cleave)] {
            if let Some(upgrade) = upgrade {
                combat.grant(upgrade);
            }
            for step in combat.steps() {
                let StrikePattern::Forward { size } = step.pattern else {
                    continue;
                };
                let mesh = ribbon(size);
                let vertices = mesh
                    .attribute(Mesh::ATTRIBUTE_POSITION)
                    .unwrap()
                    .as_float3()
                    .unwrap();
                let hull = crate::attack::dagger_outline(size);
                assert_eq!(vertices.len(), hull.len() * 2);
                for (layer, height) in vertices
                    .chunks_exact(hull.len())
                    .zip([SHADOW_HEIGHT, DaggerSwing::HEIGHT])
                {
                    for (vertex, point) in layer.iter().zip(hull) {
                        let p = Vec3::from(*vertex);
                        assert_eq!(p.xy(), point);
                        let world_height = p.z + DaggerSwing::HEIGHT;
                        assert!((world_height - height).abs() < 0.001);
                    }
                }
                let indices = mesh.indices().unwrap().iter().collect::<Vec<_>>();
                assert_eq!(indices.len(), (hull.len() - 2) * 6);
                for triangle in indices.chunks_exact(3) {
                    let [a, b, c] = [0, 1, 2].map(|i| Vec3::from(vertices[triangle[i]]));
                    assert!((b - a).cross(c - a).z > 0.0);
                }
            }
        }
    }

    #[test]
    fn swoosh_holds_the_same_poses_as_the_daggers() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<Image>>()
            .init_resource::<Assets<Swoosh>>()
            .init_resource::<PoseStyle>()
            .add_systems(Update, draw_swings);
        let player = app
            .world_mut()
            .spawn(AttackPhase {
                timer: Timer::from_seconds(0.2, TimerMode::Once),
                recovery: 0.12,
            })
            .id();
        let id = app
            .world_mut()
            .spawn((
                DaggerSwing {
                    size: Vec2::new(24., 28.),
                    combo: 1,
                    revenge: true,
                },
                CriticalStrike,
                ChildOf(player),
            ))
            .id();
        app.update();
        let handle = app
            .world()
            .get::<MeshMaterial3d<Swoosh>>(id)
            .unwrap()
            .0
            .clone();
        for (ms, expected) in [
            (0, 0.),
            (29, 0.),
            (30, 1.),
            (79, 1.),
            (80, 2.),
            (109, 2.),
            (110, 3.),
            (199, 3.),
        ] {
            app.world_mut()
                .get_mut::<AttackPhase>(player)
                .unwrap()
                .timer
                .set_elapsed(std::time::Duration::from_millis(ms));
            app.update();
            let materials = app.world().resource::<Assets<Swoosh>>();
            assert_eq!(materials.get(&handle).unwrap().stroke.x, expected, "{ms}ms");
        }
        app.insert_resource(PoseStyle::Smooth);
        app.world_mut()
            .get_mut::<AttackPhase>(player)
            .unwrap()
            .timer
            .set_elapsed(std::time::Duration::from_millis(100));
        app.update();
        let materials = app.world().resource::<Assets<Swoosh>>();
        let material = materials.get(&handle).unwrap();
        assert!(material
            .stroke
            .abs_diff_eq(Vec2::new(2. + 2. / 3., -1.0), 1e-5));
        assert_eq!([material.ink, material.trail, material.edge, material.bevel], tones(colors().both_blades.cut));
    }
}
