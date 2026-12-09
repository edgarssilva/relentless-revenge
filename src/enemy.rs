use std::f32::consts::FRAC_PI_2;

use bevy::{gltf::GltfAssetLabel, prelude::*};
use bevy_rapier2d::prelude::{
    ActiveCollisionTypes, ActiveEvents, Collider, CollisionGroups, RigidBody,
};

use crate::{
    attack::Damageable,
    collision::{damageable_collision, BodyLayers},
    game_states::ingame::InGameSet,
    layers::world_z,
    manifest::enemy::EnemyData,
    map::generation::MapResource,
    movement::easing::EaseTo,
    player::Player,
    rendering::{actor_material, ActorOutline, PixelSnappedVisual, ToonMaterial, ToonRamp},
    stats::{Cooldown, Damage, Health, Money, MovementSpeed, StatsBundle, XP},
    GameState,
};

mod state_machine;

pub(crate) use state_machine::MawState;
use state_machine::{update_maw, update_maw_pose, MawPose};

const NOTICE_DISTANCE: f32 = 18.0;
const CONTACT_DISTANCE: f32 = 7.5;

pub struct EnemyBehaviourPlugin;

impl Plugin for EnemyBehaviourPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                pursue_player,
                update_maw.after(damageable_collision),
                update_maw_pose.after(update_maw),
                update_hit_flash.after(damageable_collision),
                hover,
            )
                .in_set(InGameSet::Post)
                .run_if(in_state(GameState::InGame)),
        );
    }
}

#[derive(Component)]
pub struct Enemy;

#[derive(Clone, Copy)]
pub(crate) enum EnemyKind {
    Maw,
    Eye,
    Sporeling,
}

impl EnemyKind {
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        match name {
            "Maw Crawler" => Some(Self::Maw),
            "Flying Eye" => Some(Self::Eye),
            "Sporeling" => Some(Self::Sporeling),
            _ => None,
        }
    }

    fn model(self) -> (&'static str, &'static [ToonRamp]) {
        use ToonRamp::*;
        // Slots follow the material order emitted by build_enemies.py.
        match self {
            Self::Maw => (
                "models/enemies/maw_crawler.glb",
                &[Rust, Charcoal, Crimson, Ivory],
            ),
            Self::Eye => (
                "models/enemies/flying_eye.glb",
                &[Violet, Ivory, Crimson, Charcoal],
            ),
            Self::Sporeling => ("models/enemies/sporeling.glb", &[Ivory, Charcoal, Moss]),
        }
    }

    pub(crate) fn load(
        self,
        assets: &AssetServer,
        materials: &mut Assets<ToonMaterial>,
    ) -> EnemyModel {
        let (path, ramps) = self.model();
        let meshes = ramps
            .iter()
            .enumerate()
            .map(|(primitive, &ramp)| {
                let label = GltfAssetLabel::Primitive { mesh: 0, primitive };
                (
                    assets.load(label.from_asset(path)),
                    materials.add(actor_material(ramp, ActorOutline::Enemy)),
                )
            })
            .collect();

        let radius = match self {
            Self::Maw => 4.5,
            Self::Eye => 3.7,
            Self::Sporeling => 4.0,
        };
        EnemyModel {
            meshes,
            normal_flash: materials.add(actor_material(ToonRamp::Ivory, ActorOutline::Enemy)),
            crit_flash: materials.add(actor_material(ToonRamp::Violet, ActorOutline::Enemy)),
            radius,
            kind: self,
        }
    }
}

pub(crate) struct EnemyModel {
    meshes: Vec<(Handle<Mesh>, Handle<ToonMaterial>)>,
    normal_flash: Handle<ToonMaterial>,
    crit_flash: Handle<ToonMaterial>,
    radius: f32,
    kind: EnemyKind,
}

impl EnemyModel {
    pub(crate) fn spawn(
        &self,
        commands: &mut Commands,
        data: &EnemyData,
        position: Vec2,
        player: Vec2,
    ) -> Entity {
        let enemy = commands
            .spawn((
                Name::new(data.name.clone()),
                Enemy,
                Visibility::default(),
                Transform::from_translation(position.extend(world_z::MAP))
                    .with_rotation(facing(player - position)),
                StatsBundle {
                    health: Health::new(data.health),
                    damage: Damage::new(data.damage),
                    speed: MovementSpeed::new(data.speed),
                    xp: XP::new(data.xp),
                    cooldown: Cooldown::new(data.cooldown),
                },
                Money(data.money),
                Damageable,
                RigidBody::KinematicPositionBased,
                Collider::ball(self.radius),
                CollisionGroups::new(BodyLayers::ENEMY, BodyLayers::PLAYER_ATTACK),
                ActiveEvents::COLLISION_EVENTS,
                ActiveCollisionTypes::all(),
            ))
            .id();
        let pivot = commands
            .spawn((
                ChildOf(enemy),
                PixelSnappedVisual,
                Visibility::default(),
                Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)),
            ))
            .id();
        let mut model =
            commands.spawn((ChildOf(pivot), Transform::default(), Visibility::default()));
        let model = match self.kind {
            EnemyKind::Eye => model.insert(Hover((position.x + position.y) * 0.1)).id(),
            EnemyKind::Maw => model.insert(MawPose(enemy)).id(),
            EnemyKind::Sporeling => model.id(),
        };
        if matches!(self.kind, EnemyKind::Maw) {
            commands.entity(enemy).insert(MawState::default());
        }
        for (mesh, material) in &self.meshes {
            commands.spawn((
                ChildOf(model),
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                FlashMaterials {
                    enemy,
                    original: material.clone(),
                    normal: self.normal_flash.clone(),
                    critical: self.crit_flash.clone(),
                },
            ));
        }
        enemy
    }
}

fn facing(direction: Vec2) -> Quat {
    // The Blender meshes face -Y in the Z-up world.
    Quat::from_rotation_z(direction.x.atan2(-direction.y))
}

fn pursue_player(
    mut players: Query<(&Transform, &mut Health), (With<Player>, Without<Enemy>)>,
    mut enemies: Query<
        (
            &mut Transform,
            &Health,
            &MovementSpeed,
            &Damage,
            &mut Cooldown,
        ),
        (With<Enemy>, Without<Player>, Without<EaseTo>, Without<MawState>),
    >,
    map: Res<MapResource>,
    time: Res<Time>,
) {
    let Ok((player, mut player_health)) = players.single_mut() else {
        return;
    };

    for (mut transform, health, speed, damage, mut cooldown) in &mut enemies {
        if health.current == 0 || player_health.current == 0 {
            continue;
        }
        let from = transform.translation.xy();
        let direction = player.translation.xy() - from;
        let distance = direction.length();
        if distance > NOTICE_DISTANCE {
            continue;
        }
        if distance <= CONTACT_DISTANCE {
            // An intervening pillar still provides cover at close range.
            if cooldown.is_ready()
                && map.clip_player_move(from, player.translation.xy()) == player.translation.xy()
            {
                player_health.damage(damage);
                cooldown.reset();
            }
            continue;
        }

        pursue(&mut transform, &map, direction, speed.speed as f32 * time.delta_secs());
    }
}

fn pursue(transform: &mut Transform, map: &MapResource, offset: Vec2, travel: f32) {
    transform.rotation = facing(offset);
    let distance = offset.length();
    let travel = travel.min(distance - CONTACT_DISTANCE);
    let from = transform.translation.xy();
    let to = map.clip_player_move(from, from + offset * (travel / distance));
    if map.get_aprox_tile(&to).is_some_and(|tile| tile.walkable) {
        transform.translation = to.extend(world_z::MAP);
    }
}

#[derive(Component)]
struct Hover(f32);

fn hover(time: Res<Time>, mut eyes: Query<(&Hover, &mut Transform)>) {
    for (hover, mut transform) in &mut eyes {
        transform.translation.y = (time.elapsed_secs() * 4.0 + hover.0).sin() * 0.7;
    }
}

#[derive(Component)]
pub(crate) struct HitFlash {
    pub timer: Timer,
    pub critical: bool,
}

#[derive(Component)]
struct FlashMaterials {
    enemy: Entity,
    original: Handle<ToonMaterial>,
    normal: Handle<ToonMaterial>,
    critical: Handle<ToonMaterial>,
}

fn update_hit_flash(
    time: Res<Time>,
    mut commands: Commands,
    mut flashes: Query<(Entity, &mut HitFlash)>,
    mut meshes: Query<(&FlashMaterials, &mut MeshMaterial3d<ToonMaterial>)>,
) {
    for (entity, mut flash) in &mut flashes {
        flash.timer.tick(time.delta());
        if flash.timer.is_finished() {
            commands.entity(entity).try_remove::<HitFlash>();
        }
    }

    for (materials, mut current) in &mut meshes {
        let desired = match flashes.get(materials.enemy) {
            Ok((_, flash)) if !flash.timer.is_finished() => {
                if flash.critical { &materials.critical } else { &materials.normal }
            }
            _ => &materials.original,
        };
        if &current.0 != desired {
            current.0 = desired.clone();
        }
    }
}
