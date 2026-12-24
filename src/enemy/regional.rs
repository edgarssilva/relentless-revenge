use super::*;
use crate::rendering::impact::Impact;

macro_rules! species {
    ($($kind:ident, $name:literal, $file:literal, $height:literal;)*) => {
        #[derive(Clone, Copy, PartialEq, Debug)]
        pub(crate) enum Species { $($kind,)* }
        impl Species {
            pub(super) fn named(name: &str) -> Option<Self> {
                match name { $($name => Some(Self::$kind),)* _ => None }
            }
            pub(super) fn path(self) -> &'static str {
                match self { $(Self::$kind => concat!("models/enemies/", $file, ".glb"),)* }
            }
            pub(super) fn height(self) -> f32 {
                match self { $(Self::$kind => $height,)* }
            }
        }
    }
}

species! {
    Hopper, "Reed Hopper", "reed_hopper", 10.0;
    Conch, "Echo Conch", "echo_conch", 13.1;
    Cantor, "Tide Cantor", "tide_cantor", 13.7;
    Ram, "Furnace Ram", "furnace_ram", 11.0;
    Imp, "Cinder Imp", "cinder_imp", 12.0;
    Crab, "Anvil Crab", "anvil_crab", 8.5;
    Lancer, "Crown Lancer", "crown_lancer", 14.0;
    Moth, "Veil Moth", "veil_moth", 13.0;
    Rook, "Royal Rook", "royal_rook", 12.3;
    Leech, "Chalice Leech", "chalice_leech", 12.65;
    Deacon, "Thorn Deacon", "thorn_deacon", 13.7;
    Widow, "Bell Widow", "bell_widow", 11.4;
    Hare, "Rime Hare", "rime_hare", 15.0;
    Lynx, "Shard Lynx", "shard_lynx", 10.0;
    Lantern, "Tomb Lantern", "tomb_lantern", 14.0;
    Toad, "Briar Toad", "briar_toad", 10.0;
    Archer, "Pod Archer", "pod_archer", 12.55;
    Nurse, "Bloom Nurse", "bloom_nurse", 12.8;
}

use Species::*;
const WINDUP: f32 = 0.53;

#[derive(Clone, Copy)]
enum Phase {
    Approach,
    Windup(f32, Vec2),
    Travel {
        elapsed: f32,
        delta: Vec2,
        duration: f32,
        height: f32,
    },
}

#[derive(Component)]
pub(super) struct Ability {
    kind: Species,
    phase: Phase,
}

impl Ability {
    pub(super) fn new(kind: Species) -> Self {
        Self {
            kind,
            phase: Phase::Approach,
        }
    }
    pub(super) fn committed(&self) -> bool {
        !matches!(self.phase, Phase::Approach)
    }
    pub(super) fn charging(&self) -> bool {
        matches!(self.phase, Phase::Windup(..))
    }
    pub(super) fn crouch(&self) -> f32 {
        match self.phase {
            Phase::Windup(left, _) => (1.0 - left / WINDUP).sqrt(),
            _ => 0.0,
        }
    }
}

fn heal(commands: &mut Commands, hp: &mut Health, pos: Vec3, amount: u32) {
    if hp.current > 0 && hp.current < hp.max {
        hp.current = (hp.current + amount).min(hp.max);
        Impact::spawn(
            commands,
            None,
            pos + Vec3::Z * 6.,
            Vec2::Y,
            0.,
            |c| c.effects.heal_sparks,
            false,
        );
    }
}

pub(super) fn act(
    mut players: Query<(&Transform, &mut Health, &mut ContactRecovery), With<Player>>,
    mut actors: Query<
        (
            Entity,
            &mut Transform,
            &mut Ability,
            &MovementSpeed,
            &Damage,
            &mut Cooldown,
            Has<Knockup>,
            Has<EaseTo>,
        ),
        Without<Player>,
    >,
    mut health: Query<&mut Health, (With<Enemy>, Without<Player>)>,
    allies: Query<(Entity, &GlobalTransform), With<Enemy>>,
    map: Res<MapResource>,
    time: Res<Time>,
    mut commands: Commands,
    mut hits: MessageWriter<PlayerHit>,
) {
    let Ok((player, mut hp, mut recovery)) = players.single_mut() else {
        return;
    };
    let target = player.translation.xy();
    let dt = time.delta_secs();
    for (id, mut body, mut skill, speed, damage, mut cooldown, launched, pushed) in &mut actors {
        if hp.current == 0 || launched || pushed || !health.get(id).is_ok_and(|h| h.current > 0) {
            if !matches!(skill.phase, Phase::Approach) {
                body.translation.z = world_z::MAP;
                skill.phase = Phase::Approach;
                cooldown.reset();
            }
            continue;
        }
        let from = body.translation.xy();
        let offset = target - from;
        let distance = offset.length();
        let kind = skill.kind;
        let mut strike = 0.;
        let mut shoot =
            |origin: Vec2, dir: Vec2, count: usize, spread: f32, speed: f32, range: f32| {
                // A ring released directly on the player should only hit once.
                let count = if origin.distance(target) < 8. {
                    1
                } else {
                    count
                };
                for i in 0..count {
                    let angle = (i as f32 - (count - 1) as f32 * 0.5) * spread;
                    EyeBolt::spawn(
                        &mut commands,
                        origin,
                        Vec2::from_angle(angle).rotate(dir),
                        speed,
                        range / speed,
                        *damage,
                    );
                }
            };
        match skill.phase {
            Phase::Approach => {
                if distance > NOTICE_DISTANCE {
                    continue;
                }
                let range = match kind {
                    Crab | Leech => 11.,
                    Hopper | Hare | Toad | Ram | Lynx | Lancer => 29.,
                    Widow => 24.,
                    _ => 43.,
                };
                body.rotation = facing(offset);
                let clear = map.clip_player_move(from, target) == target;
                if cooldown.is_ready() && distance <= range && clear {
                    skill.phase = Phase::Windup(WINDUP, offset);
                } else {
                    let stop = if clear && range > 30. { 20. } else { 4. };
                    pursue(&mut body, &map, offset, speed.speed as f32 * dt, stop);
                }
            }
            Phase::Windup(left, aim) => {
                if left > dt {
                    skill.phase = Phase::Windup(left - dt, aim);
                    continue;
                }
                cooldown.reset();
                skill.phase = Phase::Approach;
                let dir = aim.try_normalize().unwrap_or(Vec2::X);
                let travel = |delta, duration, height| Phase::Travel {
                    elapsed: 0.,
                    delta,
                    duration,
                    height,
                };
                match kind {
                    Hopper => skill.phase = travel(aim, 0.42, 10.),
                    Hare => skill.phase = travel(aim + dir * 7., 0.31, 6.),
                    Toad => skill.phase = travel(aim, 0.62, 13.),
                    Ram => skill.phase = travel(dir * 34., 0.41, 0.),
                    Lynx => skill.phase = travel(aim, 0.26, 3.),
                    Lancer => skill.phase = travel(dir * (aim.length() - 8.).max(0.), 0.22, 0.),
                    Crab => strike = 13.,
                    Leech => strike = 11.,
                    Conch => {
                        shoot(from, dir, 1, 0., 54., 54.);
                        shoot(from, dir, 1, 0., 30., 48.);
                    }
                    Imp => {
                        shoot(from, dir, 3, 0.32, 40., 43.);
                        skill.phase = travel(-dir * 9., 0.24, 2.);
                    }
                    Moth => {
                        shoot(from, dir, 2, 0.38, 47., 50.);
                        skill.phase = travel(dir.perp() * 14., 0.38, 5.);
                    }
                    Rook => shoot(
                        from,
                        Vec2::from_angle(std::f32::consts::FRAC_PI_4).rotate(dir),
                        4,
                        std::f32::consts::FRAC_PI_2,
                        39.,
                        55.,
                    ),
                    Deacon => shoot(from, dir, 5, 0.28, 37., 46.),
                    Widow => shoot(from, dir, 10, std::f32::consts::TAU / 10., 27., 32.),
                    Lantern => shoot(from, dir, 3, 0.13, 29., 55.),
                    Archer => shoot(from, dir, 1, 0., 83., 60.),
                    Cantor | Nurse => {
                        let radius = if kind == Nurse { 22. } else { 34. };
                        let mut wounded = allies
                            .iter()
                            .filter(|(other, t)| {
                                let pos = t.translation().xy();
                                *other != id
                                    && from.distance(pos) <= radius
                                    && map.clip_player_move(from, pos) == pos
                                    && health
                                        .get(*other)
                                        .is_ok_and(|h| h.current > 0 && h.current < h.max)
                            })
                            .collect::<Vec<_>>();
                        if wounded.is_empty() {
                            shoot(from, dir, 1, 0., 38., 48.);
                        } else {
                            wounded.sort_by_key(|(e, _)| health.get(*e).unwrap().current);
                            for (other, t) in
                                wounded.into_iter().take(if kind == Nurse { 3 } else { 1 })
                            {
                                heal(
                                    &mut commands,
                                    &mut health.get_mut(other).unwrap(),
                                    t.translation(),
                                    if kind == Nurse { 12 } else { 26 },
                                );
                            }
                        }
                    }
                }
            }
            Phase::Travel {
                elapsed,
                delta,
                duration,
                height,
            } => {
                let next = (elapsed + dt).min(duration);
                step_on_floor(&mut body, &map, delta * ((next - elapsed) / duration));
                let t = next / duration;
                body.translation.z = world_z::MAP + 4. * height * t * (1. - t);
                // Stop a charge at impact, even on a frame that crosses the target.
                let closest = closest_point_on_segment(from, body.translation.xy(), target);
                let ram_hit = kind == Ram
                    && closest.distance(target) <= CONTACT_DISTANCE
                    && map.clip_player_move(closest, target) == target;
                if ram_hit {
                    body.translation = closest.extend(world_z::MAP);
                } else if next < duration {
                    skill.phase = Phase::Travel {
                        elapsed: next,
                        delta,
                        duration,
                        height,
                    };
                    continue;
                }
                skill.phase = Phase::Approach;
                let end = body.translation.xy();
                let dir = delta.try_normalize().unwrap_or(Vec2::X);
                match kind {
                    Hopper => strike = 9.,
                    Hare => shoot(end, -dir, 1, 0., 44., 23.),
                    Toad => shoot(end, dir, 7, std::f32::consts::TAU / 7., 32., 19.),
                    Ram => strike = 10.,
                    Lynx => shoot(end, dir, 3, 0.5, 50., 20.),
                    Lancer => shoot(end, dir, 1, 0., 78., 21.),
                    _ => {}
                }
            }
        }
        if strike > 0. {
            let at = body.translation.xy();
            Impact::spawn(
                &mut commands,
                None,
                body.translation + Vec3::Z,
                Vec2::Y,
                0.,
                |c| c.effects.enemy_strike_sparks,
                false,
            );
            if recovery.0 <= 0.
                && at.distance(target) <= strike
                && map.clip_player_move(at, target) == target
            {
                let lost = hp.damage(damage);
                if lost > 0 {
                    hits.write(PlayerHit(lost));
                    recovery.start();
                    if kind == Leech {
                        heal(
                            &mut commands,
                            &mut health.get_mut(id).unwrap(),
                            body.translation,
                            lost * 2,
                        );
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::map::{Map, Room};
    use std::time::Duration;

    fn encounter(kind: Species) -> (App, Entity, Entity) {
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(50));
        app.insert_resource(time)
            .insert_resource(MapResource::new(Map {
                rooms: vec![Room::new(IVec2::ZERO, 5)],
                bridges: vec![],
            }))
            .add_message::<PlayerHit>()
            .add_systems(Update, act);
        let player = app
            .world_mut()
            .spawn((
                Player,
                Transform::from_xyz(0., 20., 0.),
                Health::new(100),
                ContactRecovery::default(),
            ))
            .id();
        let mut cooldown = Cooldown::new(1500);
        cooldown.update(Duration::from_secs(2));
        let enemy = app
            .world_mut()
            .spawn((
                Enemy,
                Transform::from_xyz(0., 0., world_z::MAP),
                Health::new(100),
                MovementSpeed::new(20),
                Damage::new(10),
                cooldown,
                Ability::new(kind),
            ))
            .id();
        (app, enemy, player)
    }

    #[test]
    fn hopper_lands_on_locked_position_and_can_be_dodged() {
        let (mut app, enemy, player) = encounter(Hopper);
        app.update();
        assert!(app.world().get::<Ability>(enemy).unwrap().charging());
        app.world_mut()
            .get_mut::<Transform>(player)
            .unwrap()
            .translation
            .x = 18.;
        for _ in 0..15 {
            app.update();
        }
        assert!(app.world().get::<Transform>(enemy).unwrap().translation.z > 8.);
        for _ in 0..5 {
            app.update();
        }
        let pos = app.world().get::<Transform>(enemy).unwrap().translation;
        assert!(pos.distance(Vec3::new(0., 20., world_z::MAP)) < 0.01);
        assert_eq!(app.world().get::<Health>(player).unwrap().current, 100);
    }

    #[test]
    fn ram_hits_during_the_charge_before_reaching_its_endpoint() {
        let (mut app, enemy, player) = encounter(Ram);
        for _ in 0..21 {
            app.update();
        }
        assert_eq!(app.world().get::<Health>(player).unwrap().current, 90);
        assert!(app.world().get::<Transform>(enemy).unwrap().translation.y < 21.);
    }

    #[test]
    fn knockup_cancels_flight_and_resets_height() {
        let (mut app, enemy, _) = encounter(Hopper);
        for _ in 0..16 {
            app.update();
        }
        app.world_mut().entity_mut(enemy).insert(Knockup::new());
        app.update();
        assert_eq!(
            app.world().get::<Transform>(enemy).unwrap().translation.z,
            world_z::MAP
        );
        assert!(!app.world().get::<Ability>(enemy).unwrap().committed());
    }

    #[test]
    fn support_prioritizes_living_wounded_allies_and_caps_healing() {
        for (kind, expected) in [(Nurse, [0, 22, 32, 100, 99]), (Cantor, [0, 36, 20, 95, 99])] {
            let (mut app, _, _) = encounter(kind);
            let allies = [0, 10, 20, 95, 99].map(|current| {
                app.world_mut()
                    .spawn((
                        Enemy,
                        GlobalTransform::from_xyz(3., 3., 0.),
                        Health { current, max: 100 },
                    ))
                    .id()
            });
            for _ in 0..12 {
                app.update();
            }
            assert_eq!(
                allies.map(|e| app.world().get::<Health>(e).unwrap().current),
                expected
            );
        }
    }

    #[test]
    fn shipped_rosters_have_stats_and_meshes() {
        let yaml = include_str!("../../assets/entities/enemies/data.yaml");
        serde_yaml::from_str::<crate::manifest::enemy::RawEnemyManifest>(yaml).unwrap();
        let data: serde_yaml::Value = serde_yaml::from_str(yaml).unwrap();
        let domains = crate::manifest::floor::shipped_manifest();
        for depth in 1..=35 {
            let mix = domains.spawn_mix(depth).unwrap();
            assert!((3..=5).contains(&mix.current.enemies.len()));
            for (_, name) in &mix.current.enemies {
                assert!(data["enemies"]
                    .as_sequence()
                    .unwrap()
                    .iter()
                    .any(|e| e["name"] == name.as_str()));
                let (path, _) = EnemyKind::from_name(name).unwrap().model();
                assert!(std::path::Path::new("assets").join(path).is_file());
            }
        }
    }
}
