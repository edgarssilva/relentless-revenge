use bevy::{
    asset::{embedded_asset, RenderAssetUsages},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

use super::ToonRamp;
use crate::animation::PoseStyle;
use crate::attack::{AttackPhase, CriticalStrike, DaggerSwing};
use crate::layers::{local_z, world_z};
use crate::player::combat::DAGGER_POSES;

pub(super) struct SwooshPlugin;

impl Plugin for SwooshPlugin {
    fn build(&self, app: &mut App) {
        embedded_asset!(app, "shaders/swoosh.wesl");
        app.add_plugins(MaterialPlugin::<Swoosh>::default())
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
    // Active fraction, direction (zero for both blades), thickness, ink width.
    #[uniform(0)]
    stroke: Vec4,
}

impl Material for Swoosh {
    fn fragment_shader() -> ShaderRef {
        "embedded://isometric/rendering/shaders/swoosh.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Blend
    }

    fn enable_prepass() -> bool {
        false
    }

    fn enable_shadows() -> bool {
        false
    }
}

impl Swoosh {
    fn new(swing: &DaggerSwing, critical: bool, progress: f32) -> Self {
        // Keep the large faces matte. Reserve the lightest swatch for the bevel.
        let [shadow, steel, bone] = ToonRamp::Ivory.colors();
        let trail = if swing.revenge {
            ToonRamp::Crimson.colors()[0]
        } else {
            shadow
        };
        let face = if critical {
            ToonRamp::Rust.colors()[2]
        } else if swing.revenge {
            ToonRamp::Rust.colors()[1]
        } else {
            steel
        };
        let direction = match swing.combo {
            1 => -1.0,
            2 => 0.0,
            _ => 1.0,
        };

        Self {
            ink: ToonRamp::Charcoal.colors()[0].extend(1.0),
            trail: trail.extend(1.0),
            edge: face.extend(1.0),
            bevel: bone.extend(1.0),
            stroke: Vec4::new(
                progress,
                direction,
                if critical { 0.78 } else { 0.65 },
                0.045,
            ),
        }
    }
}

fn draw_swings(
    swings: Query<(
        Entity,
        &DaggerSwing,
        &ChildOf,
        Has<CriticalStrike>,
        Option<&MeshMaterial3d<Swoosh>>,
    )>,
    style: Res<PoseStyle>,
    phases: Query<&AttackPhase>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Swoosh>>,
    mut commands: Commands,
) {
    for (entity, swing, owner, critical, handle) in &swings {
        let Ok(phase) = phases.get(owner.parent()) else {
            continue;
        };
        // The middle third of the 60-frame clip is the active strike.
        let frame = style.frame((1.0 + phase.timer.fraction()) * 20.0, DAGGER_POSES);
        let progress = (frame - 20.0) / 20.0;
        if let Some(handle) = handle {
            if let Some(mut material) = materials.get_mut(handle) {
                if material.stroke.x == progress {
                    continue;
                }
                material.stroke.x = progress;
            }
        } else {
            // The strike owns the effect, including its facing, lunge and despawn.
            commands.entity(entity).insert((
                Mesh3d(meshes.add(ribbon(swing.size))),
                MeshMaterial3d(materials.add(Swoosh::new(swing, critical, progress))),
            ));
        }
    }
}

const SEGMENTS: usize = 32;

// Round off the collider's flat nose and stop short of its rear corners.
// The arc is centered on the strike, halfway along the player's reach.
fn ribbon(size: Vec2) -> Mesh {
    let radii = size * Vec2::new(0.48, 0.445);
    // Match the projected gameplay footprint. Raising this to hand height
    // shifts the strike up-screen in the isometric camera.
    let z = world_z::MAP + 0.08 - world_z::PLAYER - local_z::PLAYER_MELEE_ATTACK;
    let grip = Vec3::new(-size.x * 0.5, 0.0, z);

    let mut positions = Vec::new();
    let mut uvs = Vec::new();
    let mut indices = Vec::new();
    for i in 0..=SEGMENTS {
        let u = i as f32 / SEGMENTS as f32;
        let angle = (2.0 * u - 1.0) * 136.0_f32.to_radians();
        let edge = (radii * Vec2::from_angle(angle)).extend(z);
        // Sweep back toward the hand, leaving a small opening at the grip.
        positions.push(edge.to_array());
        positions.push(edge.lerp(grip, 0.88).to_array());
        uvs.extend([[u, 0.0], [u, 1.0]]);
        if i > 0 {
            let j = 2 * i as u16;
            indices.extend([j - 2, j, j - 1, j - 1, j, j + 1]);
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
                for vertex in vertices {
                    let height = vertex[2] + world_z::PLAYER + local_z::PLAYER_MELEE_ATTACK;
                    assert!((height - world_z::MAP).abs() < 0.1);
                    let p = Vec3::from(*vertex).xy();
                    for (&a, &b) in hull.iter().zip(hull.iter().cycle().skip(1)) {
                        assert!((b - a).perp_dot(p - a) >= 0.0);
                    }
                }
                assert!((vertices[SEGMENTS][0] - size.x * 0.48).abs() < 0.001);
                let depth = vertices[SEGMENTS][0] - vertices[SEGMENTS + 1][0];
                assert!(depth > size.x * 0.8);
                assert!(vertices.iter().any(|v| v[1] > size.y * 0.43));
                let indices = mesh.indices().unwrap().iter().collect::<Vec<_>>();
                assert_eq!(indices.len(), SEGMENTS * 6);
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
            (30, 0.15),
            (79, 0.15),
            (80, 0.4),
            (109, 0.4),
            (110, 0.55),
            (199, 0.55),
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
        assert_eq!(material.stroke.xy(), Vec2::new(0.5, -1.0));
        assert_eq!(material.trail.truncate(), ToonRamp::Crimson.colors()[0]);
        assert_eq!(material.edge.truncate(), ToonRamp::Rust.colors()[2]);
    }
}
