use bevy::{
    gltf::GltfAssetLabel, light::NotShadowCaster, mesh::primitives::AnnulusMeshBuilder,
    platform::collections::HashMap, prelude::*,
};
use std::f32::consts::FRAC_PI_2;
use turborand::{rng::Rng, SeededCore, TurboRand};

use super::{
    debris::Debris,
    generation::{tile_pos_to_world_2d, MapResource, TileMarker},
    map::TileVariant,
};
use crate::{
    attack::RelicBurst,
    enemy::{closest_point_on_segment, ContactRecovery},
    layers::world_z,
    player::{Player, PlayerHit},
    rendering::{toon_material, ToonMaterial, ToonRamp},
    state::State as PlayerState,
    stats::{Damage, Health},
};

const POISON_RADIUS: f32 = 15.0;
const WINDUP: f32 = 1.4;
const REGROW: f32 = 8.0;
const DASH_RADIUS: f32 = 7.0;

#[derive(Debug, PartialEq, Clone, Copy)]
enum Phase {
    Open,
    Charging(f32),
    Closed(f32),
}

#[derive(Debug, PartialEq)]
enum Release {
    None,
    Poison,
    Friendly,
}

impl Phase {
    fn tick(&mut self, dt: f32, nearby: bool, dashed: bool) -> Release {
        *self = match *self {
            Self::Closed(left) if left > dt => Self::Closed(left - dt),
            Self::Closed(_) => Self::Open,
            _ if dashed => {
                *self = Self::Closed(REGROW);
                return Release::Friendly;
            }
            Self::Open if nearby => Self::Charging(0.0),
            Self::Open => Self::Open,
            Self::Charging(t) if t + dt < WINDUP => Self::Charging(t + dt),
            Self::Charging(_) => {
                *self = Self::Closed(REGROW);
                return if nearby {
                    Release::Poison
                } else {
                    Release::None
                };
            }
        };
        Release::None
    }
}

#[derive(Component)]
pub(crate) struct Bloom {
    center: Vec2,
    phase: Phase,
    flower: Entity,
    boundary: Entity,
    countdown: Entity,
}

struct Model(Vec<(Handle<Mesh>, Handle<ToonMaterial>)>);

impl Model {
    fn load(
        assets: &AssetServer,
        materials: &mut Assets<ToonMaterial>,
        path: &'static str,
        ramps: &[ToonRamp],
    ) -> Self {
        Self(
            ramps
                .iter()
                .enumerate()
                .map(|(primitive, &ramp)| {
                    let label = GltfAssetLabel::Primitive { mesh: 0, primitive };
                    (
                        assets.load(label.from_asset(path)),
                        materials.add(toon_material(ramp)),
                    )
                })
                .collect(),
        )
    }

    fn place(&self, parent: &mut ChildSpawnerCommands, transform: Transform) -> Entity {
        let mut model = parent.spawn((transform, Visibility::default()));
        for (mesh, material) in &self.0 {
            model.with_child((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                NotShadowCaster,
            ));
        }
        model.id()
    }
}

// Pick opposite corners of the combat area. The spawn, portal and bridge axes
// stay clear, and no enemy starts inside a flower.
fn sites(map: &MapResource, debris: &HashMap<IVec2, Debris>, seed: u64) -> Vec<(usize, IVec2)> {
    let rng = Rng::with_seed(seed);
    let mut result = Vec::new();
    for (index, room) in map.blueprint.rooms.iter().enumerate() {
        let diagonal = IVec2::new(1, if rng.bool() { 1 } else { -1 });
        for dir in [diagonal, -diagonal] {
            for offset in [
                IVec2::splat(2),
                IVec2::new(3, 2),
                IVec2::new(2, 3),
                IVec2::splat(3),
            ] {
                let pos = room.pos + offset * dir;
                if !map.has_pillar(pos)
                    && !debris.contains_key(&pos)
                    && map
                        .get_tile_at_world_pos(&tile_pos_to_world_2d(pos))
                        .is_some_and(|tile| {
                            tile.walkable && matches!(tile.variant, TileVariant::Standard)
                        })
                {
                    result.push((index, pos));
                    break;
                }
            }
        }
    }
    result
}

pub(super) fn plant(
    commands: &mut Commands,
    assets: &AssetServer,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<ToonMaterial>,
    map: &MapResource,
    debris: &HashMap<IVec2, Debris>,
    seed: u64,
    spawn_rooms: &mut [Vec<Vec2>],
) {
    use ToonRamp::*;
    let roots = Model::load(
        assets,
        materials,
        "models/garden/trailing_roots.glb",
        &[Rust, Moss],
    );
    let bloom = Model::load(
        assets,
        materials,
        "models/garden/blightbloom.glb",
        &[Moss, Crimson, Amber, Ivory],
    );
    let ring = meshes.add(AnnulusMeshBuilder::new(0.94, 1.0, 40));
    let warning = materials.add(toon_material(CrimsonEdge));
    let timer = materials.add(toon_material(Amber));
    let upright = Quat::from_rotation_x(FRAC_PI_2);
    for tile in map.tiles.values() {
        let Some(side) = tile.empty_neighbors.first() else {
            continue;
        };
        if !matches!(tile.variant, TileVariant::Standard)
            || debris.contains_key(&tile.pos)
            || (tile.pos.x + tile.pos.y + seed as i32 % 3).rem_euclid(3) != 0
        {
            continue;
        }
        let rotation = Quat::from_rotation_z(side.vec().to_angle()) * upright;
        commands
            .spawn((
                TileMarker,
                Transform::from_translation(map.tile_to_world(tile)),
                Visibility::default(),
            ))
            .with_children(|parent| {
                roots.place(parent, Transform::from_rotation(rotation));
            });
    }
    for (index, pos) in sites(map, debris, seed) {
        let center = tile_pos_to_world_2d(pos);
        spawn_rooms[index].retain(|p| *p != center);
        let id = commands
            .spawn((
                TileMarker,
                Transform::from_translation(center.extend(world_z::MAP)),
                Visibility::default(),
            ))
            .id();
        commands.entity(id).with_children(|parent| {
            let flower = bloom.place(parent, Transform::from_rotation(upright));
            let mut circle = |material: &Handle<ToonMaterial>| {
                parent
                    .spawn((
                        Mesh3d(ring.clone()),
                        MeshMaterial3d(material.clone()),
                        NotShadowCaster,
                        Transform::from_xyz(0., 0., world_z::GROUND_MARK - world_z::MAP),
                        Visibility::Hidden,
                    ))
                    .id()
            };
            let bloom = Bloom {
                center,
                flower,
                phase: Phase::Open,
                boundary: circle(&warning),
                countdown: circle(&timer),
            };
            parent.commands().entity(id).insert(bloom);
        });
    }
}

pub(crate) fn update_blooms(
    time: Res<Time>,
    mut blooms: Query<&mut Bloom>,
    mut player: Query<
        (
            Entity,
            &Transform,
            &PlayerState,
            &mut Health,
            &mut ContactRecovery,
        ),
        With<Player>,
    >,
    mut visuals: Query<(&mut Transform, &mut Visibility), Without<Player>>,
    mut previous: Local<Option<Vec2>>,
    mut hits: MessageWriter<PlayerHit>,
    mut commands: Commands,
) {
    if blooms.is_empty() {
        *previous = None;
        return;
    }
    let Ok((owner, transform, state, mut health, mut recovery)) = player.single_mut() else {
        return;
    };
    let end = transform.translation.xy();
    let start = previous.replace(end).unwrap_or(end);
    if health.current == 0 {
        return;
    }
    for mut bloom in &mut blooms {
        let center = bloom.center;
        let nearby = center.distance_squared(end) <= POISON_RADIUS.powi(2);
        let dashed = *state == PlayerState::Dashing
            && start != end
            && closest_point_on_segment(start, end, center).distance_squared(center)
                <= DASH_RADIUS.powi(2);
        match bloom.phase.tick(time.delta_secs(), nearby, dashed) {
            Release::Friendly => {
                RelicBurst::spawn(&mut commands, owner, center, 28., Damage::new(170))
            }
            Release::Poison => {
                let lost = health.damage(&Damage::new(36));
                if lost > 0 {
                    hits.write(PlayerHit(lost));
                    recovery.start();
                }
            }
            Release::None => {}
        }
        let (size, radius, progress) = match bloom.phase {
            Phase::Open => (1., 0., 0.),
            Phase::Charging(t) => (1. + 0.18 * t / WINDUP, POISON_RADIUS, t / WINDUP),
            Phase::Closed(left) => (0.25 + 0.75 * (1. - left).max(0.), 0., 0.),
        };
        for (entity, scale) in [
            (bloom.flower, size),
            (bloom.boundary, radius),
            (bloom.countdown, radius * progress),
        ] {
            if let Ok((mut transform, mut visibility)) = visuals.get_mut(entity) {
                if scale > 0. {
                    visibility.set_if_neq(Visibility::Inherited);
                    if transform.scale.x != scale {
                        transform.scale = Vec3::splat(scale);
                    }
                } else {
                    visibility.set_if_neq(Visibility::Hidden);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::map::generate_map;

    #[test]
    fn poison_checks_position_at_release_and_regrows() {
        for inside in [false, true] {
            let mut phase = Phase::Open;
            assert_eq!(phase.tick(0., true, false), Release::None);
            assert_eq!(phase.tick(WINDUP - 0.1, true, false), Release::None);
            let result = phase.tick(0.11, inside, false);
            assert_eq!(
                result,
                if inside {
                    Release::Poison
                } else {
                    Release::None
                }
            );
            assert_eq!(phase.tick(1., true, true), Release::None);
            phase.tick(REGROW - 1., false, false);
            assert_eq!(phase, Phase::Open);
        }
    }

    #[test]
    fn dash_crossing_reverses_a_charging_bloom_once_without_a_dash_upgrade() {
        let mut app = App::new();
        app.init_resource::<Time>()
            .add_message::<PlayerHit>()
            .add_systems(Update, update_blooms);
        let player = app
            .world_mut()
            .spawn((
                Player,
                PlayerState::Idle,
                Transform::from_xyz(-12., 0., 0.),
                Health::new(100),
                ContactRecovery::default(),
            ))
            .id();
        let [flower, boundary, countdown] = [(); 3].map(|_| {
            app.world_mut()
                .spawn((Transform::default(), Visibility::default()))
                .id()
        });
        let plant = app
            .world_mut()
            .spawn(Bloom {
                center: Vec2::ZERO,
                phase: Phase::Open,
                flower,
                boundary,
                countdown,
            })
            .id();
        app.update();
        assert_eq!(
            app.world().get::<Bloom>(plant).unwrap().phase,
            Phase::Charging(0.)
        );
        for x in [18., -18.] {
            app.world_mut()
                .entity_mut(player)
                .insert((PlayerState::Dashing, Transform::from_xyz(x, 0., 0.)));
            app.update();
        }
        let world = app.world_mut();
        let (burst, damage, transform) = world
            .query::<(&RelicBurst, &Damage, &Transform)>()
            .single(world)
            .unwrap();
        assert_eq!(burst.0, player);
        assert_eq!(damage.amount, 170);
        assert_eq!(transform.translation.xy(), Vec2::ZERO);
        assert_eq!(world.get::<Health>(player).unwrap().current, 100);
    }

    #[test]
    fn flowers_leave_spawns_and_exits_safe_across_layouts() {
        let manifest = crate::manifest::floor::shipped_manifest();
        let domain = manifest
            .domains
            .values()
            .find(|d| d.floors.0 == 31)
            .unwrap();
        for depth in 31..35 {
            for seed in 0..32 {
                let map = MapResource::new(generate_map(&manifest.floor_plan(domain, depth), seed));
                let start = tile_pos_to_world_2d(map.blueprint.rooms[0].pos);
                let debris = super::super::debris::scatter(&map, seed, start);
                let flowers = sites(&map, &debris, seed);
                assert_eq!(flowers.len(), map.blueprint.rooms.len() * 2);
                for (_, pos) in flowers {
                    let center = tile_pos_to_world_2d(pos);
                    assert!(center.distance(start) > POISON_RADIUS);
                    assert!(center.distance(map.exit_position().unwrap()) > POISON_RADIUS);
                    assert!(!map.has_pillar(pos) && !debris.contains_key(&pos));
                }
            }
        }
    }
}
