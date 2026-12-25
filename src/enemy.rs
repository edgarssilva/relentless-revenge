use std::f32::consts::FRAC_PI_2;

use bevy::{
    gltf::GltfAssetLabel,
    mesh::{
        morph::{MeshMorphWeights, MorphWeights},
        MeshTag,
    },
    prelude::*,
};
use bevy_rapier2d::prelude::{
    ActiveCollisionTypes, ActiveEvents, Collider, CollisionGroups, RigidBody,
};

use crate::{
    attack::Damageable,
    boss::{update_slime, update_slime_visuals, SlimeAttack},
    collision::{damageable_collision, BodyLayers},
    floor::resolve_boss_defeat,
    game_states::ingame::InGameSet,
    layers::world_z,
    manifest::enemy::EnemyData,
    map::generation::MapResource,
    movement::easing::EaseTo,
    player::{Player, PlayerHit},
    rendering::{actor_material, enemy_material, ActorOutline, PixelSnappedVisual, ToonMaterial, ToonRamp},
    stats::{Cooldown, Damage, Health, Money, MovementSpeed, StatsBundle, XP},
    GameState,
};

mod animation;
mod eye;
mod regional;
use regional::{Ability, Species};
mod gargoyle;
mod state_machine;
mod wander;

use wander::{wander, Wander};

pub(crate) use eye::EyeBolt;
use eye::{aim_and_shoot, attach_bolt_visuals, update_bolts, EyeAttack};

use state_machine::update_maw;
pub(crate) use state_machine::{closest_point_on_segment, MawState};

pub(crate) const NOTICE_DISTANCE: f32 = 46.0;
const CONTACT_DISTANCE: f32 = 7.5;
pub(crate) const PLAYER_BODY_RADIUS: f32 = 3.5;
const CONTACT_RECOVERY: f32 = 0.55;

#[derive(Component)]
pub(crate) struct BodyContact {
    radius: f32,
    damage: Damage,
}

impl BodyContact {
    pub(crate) fn radius(&self) -> f32 {
        self.radius
    }

    pub fn new(radius: f32, damage: u32) -> Self {
        Self {
            radius,
            damage: Damage::new(damage),
        }
    }
}

#[derive(Component, Default)]
pub(crate) struct ContactRecovery(f32);

impl ContactRecovery {
    pub fn start(&mut self) {
        self.0 = CONTACT_RECOVERY;
    }
}

pub struct EnemyBehaviourPlugin;

impl Plugin for EnemyBehaviourPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (
                (
                    tick_contact_recovery,
                    tick_knockup,
                    chase_player,
                    regional::act,
                    update_maw,
                    gargoyle::cast,
                    update_slime.after(resolve_boss_defeat),
                    aim_and_shoot,
                    wander,
                    apply_body_contact,
                    update_bolts,
                    attach_bolt_visuals,
                )
                    .chain()
                    .after(damageable_collision),
                animation::animate.after(wander),
                gargoyle::show_eruption.after(gargoyle::cast),
                update_slime_visuals.after(update_slime),
                update_hit_flash.after(damageable_collision),
                update_outlines.after(aim_and_shoot),
            )
                .in_set(InGameSet::Post)
                .run_if(in_state(GameState::InGame)),
        );
    }
}

#[derive(Component)]
pub struct Enemy;

#[derive(Component, Clone, Copy)]
pub(crate) enum EnemyKind {
    Maw,
    Eye,
    Sporeling,
    Gargoyle,
    Regional(Species),
}

impl EnemyKind {
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        match name {
            "Belfry Gargoyle" => Some(Self::Gargoyle),
            "Maw Crawler" => Some(Self::Maw),
            "Flying Eye" => Some(Self::Eye),
            "Sporeling" => Some(Self::Sporeling),
            _ => Species::named(name).map(Self::Regional),
        }
    }

    fn model(self) -> (&'static str, &'static [ToonRamp]) {
        use ToonRamp::*;
        // Slots follow the material order emitted by build_enemies.py.
        match self {
            Self::Regional(species) => (species.path(), &[Slate, Charcoal, Ivory, Crimson]),
            Self::Gargoyle => (
                "models/enemies/belfry_gargoyle.glb",
                &[Slate, Charcoal, Ivory, Moss, Crimson],
            ),
            Self::Maw => (
                "models/enemies/maw_crawler.glb",
                &[Rust, Ivory, Charcoal, Crimson],
            ),
            Self::Eye => (
                "models/enemies/flying_eye.glb",
                &[Violet, Ivory, Crimson, Charcoal],
            ),
            Self::Sporeling => ("models/enemies/sporeling.glb", &[Ivory, Charcoal, Moss]),
        }
    }

    // Rest-pose mesh bounds measured along the model's Y-up axis.
    pub(crate) fn hurtbox_heights(self, elite: bool) -> Vec2 {
        let bounds = match self {
            Self::Regional(species) => Vec2::new(0.0, species.height()),
            Self::Maw => Vec2::new(0.0, 8.58),
            Self::Sporeling => Vec2::new(0.0, 11.82),
            Self::Eye => Vec2::new(3.42, 10.91),
            Self::Gargoyle => Vec2::new(0.0, 12.30),
        };
        bounds * self.scale(elite)
    }

    fn scale(self, elite: bool) -> f32 {
        match (self, elite) {
            (Self::Sporeling, false) => 0.84,
            (Self::Eye, false) => 0.90,
            (Self::Maw | Self::Gargoyle | Self::Regional(_), false) => 1.0,
            (Self::Maw, true) => 1.85,
            (_, true) => 1.65,
        }
    }

    pub(crate) fn load(
        self,
        assets: &AssetServer,
        materials: &mut Assets<ToonMaterial>,
        palette: crate::manifest::floor::EnemyPalette,
        elite: bool,
    ) -> EnemyModel {
        let (path, ramps) = self.model();
        let meshes = ramps
            .iter()
            .enumerate()
            .map(|(primitive, &ramp)| {
                let label = GltfAssetLabel::Primitive { mesh: 0, primitive };
                (
                    assets.load(label.from_asset(path)),
                    materials.add(enemy_material(ramp, palette, elite)),
                )
            })
            .collect();

        let radius = match self {
            Self::Maw | Self::Gargoyle | Self::Regional(_) => 4.5,
            Self::Eye => 3.7,
            Self::Sporeling => 4.0,
        };
        EnemyModel {
            meshes,
            normal_flash: materials.add(actor_material(ToonRamp::Ivory, ActorOutline::Enemy)),
            crit_flash: materials.add(actor_material(ToonRamp::Violet, ActorOutline::Enemy)),
            radius: radius * self.scale(elite),
            elite,
            kind: self,
            health: 1.0,
            damage: 1.0,
        }
    }
}

pub(crate) struct EnemyModel {
    meshes: Vec<(Handle<Mesh>, Handle<ToonMaterial>)>,
    normal_flash: Handle<ToonMaterial>,
    crit_flash: Handle<ToonMaterial>,
    radius: f32,
    kind: EnemyKind,
    elite: bool,
    health: f32,
    damage: f32,
}

impl EnemyModel {
    /// As strong as the region it comes from.
    pub(crate) fn for_region(mut self, region: &crate::manifest::floor::EnemyRegion) -> Self {
        self.health = region.health;
        self.damage = region.damage;
        self
    }

    pub(crate) fn spawn(
        &self,
        commands: &mut Commands,
        data: &EnemyData,
        position: Vec2,
        player: Vec2,
    ) -> Entity {
        let vitality = if self.elite { 3 } else { 1 };
        let reward = if self.elite { 2 } else { 1 };
        let scaled = |value: u32, by: f32| (value as f32 * by).round() as u32;
        let enemy = commands
            .spawn((
                Name::new(data.name.clone()),
                Enemy,
                self.kind,
                Visibility::default(),
                Transform::from_translation(position.extend(world_z::MAP))
                    .with_rotation(facing(player - position)),
                StatsBundle {
                    health: Health::new(scaled(data.health * vitality, self.health)),
                    damage: Damage::new(scaled(data.damage, self.damage)),
                    speed: MovementSpeed::new(data.speed),
                    xp: XP::new(data.xp * reward),
                    cooldown: Cooldown::new(if self.elite { data.cooldown * 3 / 4 } else { data.cooldown }),
                },
                Money(data.money * reward),
                // A touch in a crowd is hard to avoid, so it grows half as fast as an attack.
                BodyContact::new(self.radius, scaled(data.contact_damage, 0.5 + 0.5 * self.damage)),
                Wander::new(position),
                Damageable,
                RigidBody::KinematicPositionBased,
                Collider::ball(self.radius),
                CollisionGroups::new(BodyLayers::ENEMY, BodyLayers::PLAYER_ATTACK),
                ActiveEvents::COLLISION_EVENTS,
                ActiveCollisionTypes::all(),
            ))
            .id();
        if self.elite {
            commands.entity(enemy).insert(Elite);
        }
        let pivot = commands
            .spawn((
                ChildOf(enemy),
                PixelSnappedVisual,
                Visibility::default(),
                Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)),
            ))
            .id();
        let pose_count = match self.kind {
            EnemyKind::Regional(_) => 4,
            EnemyKind::Gargoyle => 2,
            EnemyKind::Maw => 5,
            EnemyKind::Eye | EnemyKind::Sporeling => 3,
        };
        let model = commands
            .spawn((
                ChildOf(pivot),
                Transform::from_scale(Vec3::splat(self.kind.scale(self.elite))),
                Visibility::default(),
                animation::Motion::new(enemy, position),
                MorphWeights::new(
                    vec![0.0; pose_count],
                    Some(self.meshes[0].0.clone()),
                )
                .expect("enemy pose count fits Bevy's morph limit"),
            ))
            .id();
        match self.kind {
            EnemyKind::Regional(species) => {
                commands.entity(enemy).remove::<Wander>().insert(Ability::new(species));
            }
            EnemyKind::Gargoyle => {
                commands.entity(enemy).remove::<Wander>().insert(gargoyle::Gargoyle::new(&data.attack));
            }
            EnemyKind::Eye => {
                commands.entity(enemy).insert(EyeAttack::new(&data.attack));
            }
            EnemyKind::Maw => {
                commands.entity(enemy).insert(MawState::default());
            }
            EnemyKind::Sporeling => {
                commands.entity(enemy).insert(Chaser);
            }
        }
        for (mesh, material) in &self.meshes {
            commands.spawn((
                ChildOf(model),
                Mesh3d(mesh.clone()),
                MeshMorphWeights::Reference(model),
                MeshMaterial3d(material.clone()),
                EnemyPrimitive(enemy),
                FlashMaterials {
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

#[derive(Component)]
struct Chaser;

fn chase_player(
    players: Query<(&Transform, &Health), (With<Player>, Without<Chaser>)>,
    mut chasers: Query<
        (&mut Transform, &Health, &MovementSpeed),
        (With<Chaser>, Without<Player>, Without<EaseTo>, Without<Knockup>),
    >,
    time: Res<Time>,
    map: Res<MapResource>,
) {
    let Ok((player, health)) = players.single() else {
        return;
    };
    if health.current == 0 {
        return;
    }
    for (mut transform, health, speed) in &mut chasers {
        let offset = player.translation.xy() - transform.translation.xy();
        if health.current > 0 && offset.length_squared() <= NOTICE_DISTANCE.powi(2) {
            pursue(
                &mut transform,
                &map,
                offset,
                speed.speed as f32 * time.delta_secs(),
                4.0,
            );
        }
    }
}

fn tick_contact_recovery(mut players: Query<&mut ContactRecovery, With<Player>>, time: Res<Time>) {
    for mut recovery in &mut players {
        recovery.0 = (recovery.0 - time.delta_secs()).max(0.0);
    }
}

fn apply_body_contact(
    mut players: Query<(&Transform, &mut Health, &mut ContactRecovery), With<Player>>,
    bodies: Query<
        (
            &Transform,
            &Health,
            &BodyContact,
            Option<&MawState>,
            Option<&SlimeAttack>,
            Option<&Ability>,
        ),
        (Without<Player>, Without<Knockup>),
    >,
    map: Res<MapResource>,
    mut hits: MessageWriter<PlayerHit>,
) {
    let Ok((player, mut health, mut recovery)) = players.single_mut() else {
        return;
    };
    if health.current == 0 || recovery.0 > 0.0 {
        return;
    }
    let position = player.translation.xy();
    let strongest = bodies
        .iter()
        .filter(|(body, health, contact, maw, slime, ability)| {
            let origin = body.translation.xy();
            health.current > 0
                && !ability.is_some_and(Ability::committed)
                && !maw.is_some_and(MawState::is_committed)
                && !slime.is_some_and(SlimeAttack::is_slamming)
                && origin.distance_squared(position)
                    <= (contact.radius + PLAYER_BODY_RADIUS).powi(2)
                && map.clip_player_move(origin, position) == position
        })
        .map(|(_, _, contact, _, _, _)| contact.damage)
        .max_by_key(|damage| damage.amount);
    if let Some(damage) = strongest {
        let lost = health.damage(&damage);
        if lost > 0 {
            hits.write(PlayerHit(lost));
            recovery.start();
        }
    }
}

fn pursue(transform: &mut Transform, map: &MapResource, offset: Vec2, travel: f32, stop: f32) {
    let distance = offset.length();
    if distance <= stop {
        return;
    }
    transform.rotation = facing(offset);
    let step = offset * (travel.min(distance - stop) / distance);
    step_on_floor(transform, map, step);
}

fn step_on_floor(transform: &mut Transform, map: &MapResource, step: Vec2) {
    let from = transform.translation.xy();
    let try_step = |start, target| {
        let end = map.clip_player_move(start, target);
        if map.get_tile_at_world_pos(&end).is_some_and(|tile| tile.walkable) {
            end
        } else {
            start
        }
    };
    let direct = try_step(from, from + step);
    let end = if direct == from + step {
        direct
    } else {
        let x = try_step(from, from + Vec2::new(step.x, 0.0));
        let slide = try_step(x, x + Vec2::new(0.0, step.y));
        if slide.distance_squared(from) > direct.distance_squared(from) {
            slide
        } else {
            direct
        }
    };
    transform.translation = end.extend(transform.translation.z);
}

#[derive(Component)]
pub(crate) struct Knockup(Timer);

impl Knockup {
    pub(crate) fn new() -> Self {
        Self(Timer::from_seconds(0.32, TimerMode::Once))
    }

    pub(crate) fn height(&self) -> f32 {
        let flight = self.0.fraction();
        8.0 * 4.0 * flight * (1.0 - flight)
    }
}

fn tick_knockup(time: Res<Time>, mut launches: Query<(Entity, &mut Knockup)>, mut commands: Commands) {
    for (entity, mut launch) in &mut launches {
        if launch.0.tick(time.delta()).is_finished() {
            commands.entity(entity).remove::<Knockup>();
        }
    }
}

#[derive(Component)]
pub(crate) struct HitFlash {
    pub timer: Timer,
    pub critical: bool,
}

// Keep the outline on the mesh so shared materials and hit flashes never change it.
#[derive(Component)]
#[require(MeshTag)]
pub(crate) struct EnemyPrimitive(pub Entity);

/// Optional visual rank. Attack telegraphs take priority over the elite rim.
#[derive(Component)]
pub(crate) struct Elite;

fn update_outlines(
    owners: Query<(
        Option<&MawState>,
        Option<&EyeAttack>,
        Option<&gargoyle::Gargoyle>,
        Option<&SlimeAttack>,
        Option<&Ability>,
        Has<Elite>,
    )>,
    mut meshes: Query<(&EnemyPrimitive, &mut MeshTag)>,
    mut tags: Local<bevy::ecs::entity::EntityHashMap<u32>>,
) {
    // IDs only need to match within this frame. Assign one per owner so the
    // first 64 actors never collide, even when their entity indices repeat.
    tags.clear();
    for (owner, mut tag) in &mut meshes {
        let id = tags.len() as u32 & 63;
        let value = *tags.entry(owner.0).or_insert_with(|| {
            let Ok((maw, eye, gargoyle, slime, ability, elite)) = owners.get(owner.0) else {
                return id << 3;
            };
            let attacking = ability.is_some_and(Ability::charging)
                || maw.is_some_and(MawState::is_committed)
                || eye.is_some_and(EyeAttack::is_aiming)
                || gargoyle.is_some_and(gargoyle::Gargoyle::is_marking)
                || slime.is_some_and(SlimeAttack::is_winding_up);
            (id << 3)
                | (u32::from(elite) << 2)
                | (u32::from(slime.is_some()) << 1)
                | u32::from(attacking)
        });
        if tag.value != value {
            tag.value = value;
        }
    }
}

#[derive(Component)]
struct FlashMaterials {
    original: Handle<ToonMaterial>,
    normal: Handle<ToonMaterial>,
    critical: Handle<ToonMaterial>,
}

fn update_hit_flash(
    time: Res<Time>,
    mut commands: Commands,
    mut flashes: Query<(Entity, &mut HitFlash)>,
    mut meshes: Query<(&EnemyPrimitive, &FlashMaterials, &mut MeshMaterial3d<ToonMaterial>)>,
) {
    for (entity, mut flash) in &mut flashes {
        flash.timer.tick(time.delta());
        if flash.timer.is_finished() {
            commands.entity(entity).try_remove::<HitFlash>();
        }
    }

    for (owner, materials, mut current) in &mut meshes {
        let desired = match flashes.get(owner.0) {
            Ok((_, flash)) if !flash.timer.is_finished() => {
                if flash.critical {
                    &materials.critical
                } else {
                    &materials.normal
                }
            }
            _ => &materials.original,
        };
        if &current.0 != desired {
            current.0 = desired.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::map::map::{Map, Room};

    #[test]
    fn overlapping_pack_has_distinct_outline_ids() {
        let mut app = App::new();
        app.add_systems(Update, update_outlines);
        let mut parts = Vec::new();
        for _ in 0..64 {
            let owner = app.world_mut().spawn_empty().id();
            parts.push(app.world_mut().spawn(EnemyPrimitive(owner)).id());
        }
        app.update();
        let mut mask = 0u64;
        for part in parts {
            let tag = app.world().get::<MeshTag>(part).unwrap().value;
            mask |= 1u64 << (tag >> 3);
        }
        assert_eq!(mask, u64::MAX);
    }

    #[test]
    fn outline_tracks_attack_without_changing_the_shared_mesh_identity() {
        let mut app = App::new();
        app.add_systems(Update, update_outlines);
        let enemy = app.world_mut().spawn(MawState::Pursuit).id();
        let body = app.world_mut().spawn(EnemyPrimitive(enemy)).id();
        let jaws = app.world_mut().spawn(EnemyPrimitive(enemy)).id();
        let tag = |app: &App, part| app.world().get::<MeshTag>(part).unwrap().value;

        app.update();
        let idle = tag(&app, body);
        assert_eq!(idle & 7, 0);
        assert_eq!(tag(&app, jaws), idle);

        app.world_mut().entity_mut(enemy).insert(MawState::Windup {
            remaining: 0.3,
            direction: Vec2::X,
        });
        app.update();
        assert_eq!(tag(&app, body), idle | 1);
        assert_eq!(tag(&app, jaws), idle | 1);

        app.world_mut().entity_mut(enemy).insert(MawState::Pursuit);
        app.update();
        assert_eq!(tag(&app, jaws), idle);

        app.world_mut().entity_mut(enemy).insert(Elite);
        app.update();
        assert_eq!(tag(&app, jaws), idle | 4);
    }

    #[test]
    fn knockup_reaches_its_apex_and_expires_without_moving_the_body() {
        let mut app = App::new();
        app.init_resource::<Time>().add_systems(Update, tick_knockup);
        let ground = Transform::from_xyz(0.0, 0.0, world_z::MAP);
        let enemy = app.world_mut().spawn((ground, Knockup::new())).id();

        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(160));
        app.update();
        assert_eq!(app.world().get::<Knockup>(enemy).unwrap().height(), 8.0);

        app.update();
        assert!(app.world().get::<Knockup>(enemy).is_none());
        assert_eq!(app.world().get::<Transform>(enemy), Some(&ground));
    }

    #[test]
    fn chaser_closes_distance_and_overlapping_enemies_share_contact_recovery() {
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(50));
        app.insert_resource(time)
            .insert_resource(MapResource::new(Map {
                rooms: vec![Room::new(IVec2::ZERO, 5)],
                bridges: vec![],
            }))
            .add_message::<PlayerHit>()
            .add_systems(
                Update,
                (tick_contact_recovery, chase_player, apply_body_contact).chain(),
            );
        let player = app
            .world_mut()
            .spawn((
                Player,
                Transform::default(),
                Health::new(100),
                ContactRecovery::default(),
            ))
            .id();
        let enemy = app
            .world_mut()
            .spawn((
                Chaser,
                Transform::from_xyz(0.0, -30.0, world_z::MAP),
                Health::new(60),
                MovementSpeed::new(30),
                BodyContact::new(4.0, 5),
            ))
            .id();

        app.update();
        assert!(app.world().get::<Transform>(enemy).unwrap().translation.y > -30.0);
        for _ in 0..14 {
            app.update();
        }
        assert_eq!(app.world().get::<Health>(player).unwrap().current, 95);

        app.world_mut().spawn((
            Transform::default(),
            Health::new(10),
            BodyContact::new(4.0, 3),
        ));
        for _ in 0..5 {
            app.update();
        }
        assert_eq!(app.world().get::<Health>(player).unwrap().current, 95);
        for _ in 0..8 {
            app.update();
        }
        assert_eq!(app.world().get::<Health>(player).unwrap().current, 90);
    }
}
