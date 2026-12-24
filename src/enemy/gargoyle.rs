use bevy::{light::NotShadowCaster, mesh::primitives::AnnulusMeshBuilder, prelude::*};

use super::{facing, ContactRecovery, Knockup};
use crate::{
    animation::PoseStyle,
    layers::world_z,
    manifest::AttackData,
    map::generation::MapResource,
    movement::easing::EaseTo,
    player::{Player, PlayerHit},
    rendering::{toon_material, ToonMaterial, ToonRamp},
    stats::{Cooldown, Damage, Health},
};

const RANGE: f32 = 65.0;
const BURST: f32 = 0.38;

#[derive(Component)]
pub(super) struct Gargoyle {
    radius: f32,
    windup: f32,
    target: Vec2,
    phase: Phase,
    repeats: u8,
}

enum Phase {
    Perched,
    Marking(f32),
    Erupting(f32),
}

impl Gargoyle {
    pub fn new(attack: &AttackData) -> Self {
        let AttackData::Melee { size, duration } = attack else {
            panic!("Belfry Gargoyle needs a ground attack");
        };
        Self {
            radius: size.x * 0.5,
            windup: *duration,
            target: Vec2::ZERO,
            phase: Phase::Perched,
            repeats: 0,
        }
    }

    pub(super) fn is_marking(&self) -> bool {
        matches!(self.phase, Phase::Marking(_))
    }

    pub fn pose(&self, style: PoseStyle) -> [f32; 2] {
        match self.phase {
            Phase::Perched => [0.0, 0.0],
            Phase::Marking(t) => [style.sample(t, PoseStyle::DEFAULT_FPS) / self.windup, 0.0],
            Phase::Erupting(t) => [0.0, 1.0 - style.sample(t, PoseStyle::DEFAULT_FPS) / BURST],
        }
    }
}

pub(super) fn cast(
    mut players: Query<
        (&Transform, &mut Health, &mut ContactRecovery),
        (With<Player>, Without<Gargoyle>),
    >,
    mut statues: Query<
        (
            &mut Transform,
            &Health,
            &Damage,
            &mut Cooldown,
            &mut Gargoyle,
            Has<Knockup>,
            Has<EaseTo>,
            Has<super::Elite>,
        ),
        Without<Player>,
    >,
    time: Res<Time>,
    map: Res<MapResource>,
    mut hits: MessageWriter<PlayerHit>,
) {
    let Ok((player, mut health, mut recovery)) = players.single_mut() else {
        return;
    };
    let position = player.translation.xy();
    let dt = time.delta_secs();
    for (mut body, hp, damage, mut cooldown, mut statue, airborne, pushed, elite) in &mut statues {
        if hp.current == 0 || health.current == 0 || airborne || pushed {
            if matches!(statue.phase, Phase::Marking(_)) {
                cooldown.reset();
            }
            statue.phase = Phase::Perched;
            continue;
        }
        let origin = body.translation.xy();
        statue.phase = match statue.phase {
            Phase::Perched => {
                if !cooldown.is_ready()
                    || origin.distance_squared(position) > RANGE * RANGE
                    || map.clip_player_move(origin, position) != position
                {
                    continue;
                }
                body.rotation = facing(position - origin);
                statue.repeats = if elite { 2 } else { 0 };
                statue.target = position;
                Phase::Marking(0.0)
            }
            Phase::Marking(t) if t + dt < statue.windup => Phase::Marking(t + dt),
            Phase::Marking(_) => {
                cooldown.reset();
                if position.distance_squared(statue.target) <= statue.radius.powi(2)
                    && map.clip_player_move(statue.target, position) == position
                {
                    let lost = health.damage(damage);
                    if lost > 0 {
                        hits.write(PlayerHit(lost));
                        recovery.start();
                    }
                }
                Phase::Erupting(0.0)
            }
            Phase::Erupting(t) if t + dt < BURST => Phase::Erupting(t + dt),
            Phase::Erupting(_)
                if statue.repeats > 0
                    && origin.distance_squared(position) <= RANGE * RANGE
                    && map.clip_player_move(origin, position) == position =>
            {
                statue.repeats -= 1;
                statue.target = position;
                body.rotation = facing(position - origin);
                Phase::Marking(0.0)
            }
            Phase::Erupting(_) => Phase::Perched,
        };
    }
}

#[derive(Component)]
pub(super) enum EruptionVisual {
    Ring,
    Shards,
}

pub(super) struct EruptionKit {
    ring: Handle<Mesh>,
    warning: Handle<ToonMaterial>,
    shard: Handle<Mesh>,
    stone: Handle<ToonMaterial>,
}

pub(super) fn show_eruption(
    statues: Query<(&Gargoyle, &Transform), Without<EruptionVisual>>,
    added: Query<Entity, Added<Gargoyle>>,
    mut visuals: Query<(&ChildOf, &EruptionVisual, &mut Transform, &mut Visibility)>,
    mut kit: Local<Option<EruptionKit>>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
) {
    for entity in &added {
        // Every gargoyle shares these, so the renderer can batch them.
        let kit = kit.get_or_insert_with(|| EruptionKit {
            ring: meshes.add(AnnulusMeshBuilder::new(0.86, 1.0, 32)),
            warning: materials.add(toon_material(ToonRamp::CrimsonEdge)),
            shard: meshes.add(Cone::new(0.31, 1.0).mesh().resolution(5)),
            stone: materials.add(toon_material(ToonRamp::Slate)),
        });
        commands.spawn((
            ChildOf(entity),
            EruptionVisual::Ring,
            Mesh3d(kit.ring.clone()),
            MeshMaterial3d(kit.warning.clone()),
            Transform::default(),
            Visibility::Hidden,
            NotShadowCaster,
        ));
        commands
            .spawn((
                ChildOf(entity),
                EruptionVisual::Shards,
                Transform::default(),
                Visibility::Hidden,
            ))
            .with_children(|group| {
                for (x, y, h) in [
                    (-0.49, 0.16, 0.8),
                    (0.0, 0.28, 1.3),
                    (0.49, 0.14, 0.9),
                    (0.0, -0.46, 0.72),
                ] {
                    group.spawn((
                        Mesh3d(kit.shard.clone()),
                        MeshMaterial3d(kit.stone.clone()),
                        Transform::from_xyz(x, y, h * 0.5)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                            .with_scale(Vec3::new(1.0, h, 1.0)),
                    ));
                }
            });
    }
    for (parent, visual, mut transform, mut visibility) in &mut visuals {
        let Ok((statue, body)) = statues.get(parent.parent()) else {
            continue;
        };
        let height = match (visual, &statue.phase) {
            (EruptionVisual::Ring, Phase::Marking(_)) => 1.0,
            (EruptionVisual::Shards, Phase::Erupting(t)) => (1.0 - t / BURST).max(0.01),
            _ => {
                visibility.set_if_neq(Visibility::Hidden);
                continue;
            }
        };
        visibility.set_if_neq(Visibility::Inherited);
        transform.translation = body.rotation.inverse()
            * (statue.target.extend(world_z::GROUND_MARK) - body.translation);
        transform.scale = Vec3::new(1.0, 1.0, height) * statue.radius;
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::map::map::{Map, Room};

    #[test]
    fn eruption_locks_its_target_hits_once_and_can_be_interrupted() {
        for (dodge, interrupt, elite, expected) in [
            (false, false, false, 88),
            (true, false, false, 100),
            (false, true, false, 100),
            (false, false, true, 64),
            (true, false, true, 76),
            (false, true, true, 100),
        ] {
            let mut app = App::new();
            let mut time = Time::<()>::default();
            time.advance_by(Duration::from_millis(100));
            app.insert_resource(time)
                .insert_resource(MapResource::new(Map {
                    rooms: vec![Room::new(IVec2::ZERO, 5)],
                    bridges: vec![],
                }))
                .add_message::<PlayerHit>()
                .add_systems(Update, cast);
            let player = app
                .world_mut()
                .spawn((
                    Player,
                    Transform::from_xyz(0.0, -22.0, 0.0),
                    Health::new(100),
                    ContactRecovery::default(),
                ))
                .id();
            let mut cooldown = Cooldown::new(2200);
            cooldown.update(Duration::from_secs(3));
            let statue = app
                .world_mut()
                .spawn((
                    Transform::default(),
                    Health::new(95),
                    Damage::new(12),
                    cooldown,
                    Gargoyle::new(&AttackData::Melee {
                        size: Vec2::splat(18.0),
                        duration: 0.85,
                    }),
                ))
                .id();
            if elite {
                app.world_mut()
                    .entity_mut(statue)
                    .insert(crate::enemy::Elite);
            }
            app.update();
            if dodge {
                app.world_mut()
                    .get_mut::<Transform>(player)
                    .unwrap()
                    .translation
                    .x = 11.0;
            }
            if interrupt {
                app.world_mut().entity_mut(statue).insert(Knockup::new());
            }
            for _ in 0..8 {
                app.update();
            }
            assert_eq!(app.world().get::<Health>(player).unwrap().current, 100);
            for _ in 0..34 {
                app.update();
            }
            assert_eq!(app.world().get::<Health>(player).unwrap().current, expected);
        }
    }
}
