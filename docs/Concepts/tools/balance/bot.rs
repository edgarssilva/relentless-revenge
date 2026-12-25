//! Plays the real game through the real keys, without a window, and logs every floor.
//! RR_BOT=low|mid|high  RR_RUNS=n  RR_LOG=file  RR_MINUTES=limit of game time per run
//! RR_SKIP=1 leaves everything lying that elites drop
use std::{collections::{HashMap, VecDeque}, io::Write, time::Duration};

use bevy::{
    app::{PluginGroupBuilder, ScheduleRunnerPlugin},
    input::InputSystems,
    mesh::MeshTag,
    prelude::*,
    render::{settings::{RenderCreation, WgpuSettings}, RenderPlugin},
    time::TimeUpdateStrategy,
};
use leafwing_input_manager::plugin::InputManagerSystem;

use crate::{
    boss::{Boss, SlimeAttack},
    enemy::{BodyContact, Enemy, EnemyPrimitive, EyeBolt},
    floor::{BossDefeated, FloorResource},
    map::{generation::{MapResource, TILE_SIZE}, walkable::PortalProgress},
    pickup::Pickup,
    player::{combat::{PlayerCombat, RunUpgrade}, items::Items, Player, PlayerHit},
    progression::Save,
    state::State,
    stats::{Cooldown, Damage, Health, Level, Money, Revenge, XP},
    GameState,
};

struct Rng(u64);

impl Rng {
    fn new() -> Self {
        Self(std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos() as u64 ^ ((std::process::id() as u64) << 32) | 1)
    }
    fn f32(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 40) as f32 / (1u64 << 24) as f32
    }
    fn chance(&mut self, p: f64) -> bool {
        (self.f32() as f64) < p
    }
    fn usize(&mut self, r: std::ops::Range<usize>) -> usize {
        ((self.f32() * r.end as f32) as usize).min(r.end - 1)
    }
}

const DT: f32 = 1. / 60.;

pub fn wanted() -> bool {
    std::env::var("RR_BOT").is_ok()
}

fn shots(mut clock: Local<f32>, mut n: Local<u32>, mut cmd: Commands, mut cams: Query<&mut Projection>) {
    use bevy::render::view::screenshot::{save_to_disk, Screenshot};
    let Ok(dir) = std::env::var("RR_SHOTS") else { return };
    if let Ok(z) = std::env::var("RR_ZOOM") {
        for mut p in &mut cams {
            if let Projection::Orthographic(o) = &mut *p { o.scale = z.parse().unwrap(); }
        }
    }
    *clock += DT;
    if *clock > 1.5 {
        *clock = 0.;
        *n += 1;
        cmd.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{dir}/{:04}.png", *n)));
    }
}

pub fn headless(plugins: PluginGroupBuilder) -> PluginGroupBuilder {
    if std::env::var("RR_SHOTS").is_ok() {
        return plugins
            .set(WindowPlugin {
                primary_window: Some(bevy::window::Window {
                    visible: false,
                    resolution: (1280, 720).into(),
                    present_mode: bevy::window::PresentMode::Immediate,
                    ..default()
                }),
                ..default()
            })
            .disable::<bevy::audio::AudioPlugin>();
    }
    plugins
        .set(RenderPlugin {
            render_creation: RenderCreation::Automatic(Box::new(WgpuSettings { backends: None, ..default() })),
            ..default()
        })
        .set(WindowPlugin {
            primary_window: None,
            exit_condition: bevy::window::ExitCondition::DontExit,
            ..default()
        })
        .disable::<bevy::winit::WinitPlugin>()
        .disable::<bevy::audio::AudioPlugin>()
        .add(ScheduleRunnerPlugin::run_loop(Duration::ZERO))
}

struct Skill {
    react: f32,
    notice: f64,
    mash: f32,
    step_back: f64,
}

#[derive(Resource)]
struct Bot {
    skill: Skill,
    rng: Rng,
    clock: f32,
    threats: HashMap<Entity, (f32, bool)>,
    bolts: HashMap<Entity, (Vec2, Vec2, f32, bool)>,
    path: Vec<Vec2>,
    path_age: f32,
    mash: f32,
    relic: f32,
    hp: HashMap<Entity, (u32, u32)>,
    boss_windup: Option<(Vec2, bool)>,
    boss_aim: Vec2,
    boss_open: f32,
    greedy: bool,
    flip: f32,
    dash_wait: f32,
    back: f32,
    why: std::collections::BTreeMap<String, u32>,
    idle: f32,
    log: std::fs::File,
    runs: u32,
    limit: f32,
    run: u32,
    f: Floor,
    ran: Run,
    over: f32,
    last_level: i32,
    skip: bool,
    found: Vec<String>,
    told: String,
}

#[derive(Default)]
struct Floor {
    n: u32,
    time: f32,
    fight: f32,
    taken: u32,
    touch: u32,
    hits: u32,
    kills: u32,
    enemies: u32,
    kill_hits: u32,
    low: f32,
    coins: u32,
    dealt: u32,
    rage: f32,
    levels: u32,
    full: u32,
}

#[derive(Default)]
struct Run {
    time: f32,
    kills: u32,
    coins0: u32,
}

pub fn register(app: &mut App) {
    let skill = match std::env::var("RR_BOT").unwrap().as_str() {
        "low" => Skill { react: 0.36, notice: 0.45, mash: 0.26, step_back: 0.15 },
        "high" => Skill { react: 0.17, notice: 0.93, mash: 0.12, step_back: 0.9 },
        _ => Skill { react: 0.25, notice: 0.74, mash: 0.17, step_back: 0.5 },
    };
    let get = |k: &str, d: &str| std::env::var(k).unwrap_or(d.into());
    let log = std::fs::OpenOptions::new().create(true).append(true).open(get("RR_LOG", "/tmp/rr.log")).unwrap();
    app.insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f32(DT)))
        .insert_resource(Bot {
            skill,
            rng: Rng::new(),
            clock: 0.,
            threats: default(),
            bolts: default(),
            path: vec![],
            path_age: 0.,
            mash: 0.,
            relic: 0.,
            hp: default(),
            boss_windup: None,
            boss_aim: Vec2::ZERO,
            boss_open: 0.,
            greedy: false,
            flip: 0.,
            dash_wait: 0.,
            back: 0.,
            why: default(),
            idle: 0.,
            log,
            runs: get("RR_RUNS", "1").parse().unwrap(),
            limit: get("RR_MINUTES", "60").parse::<f32>().unwrap() * 60.,
            run: 0,
            f: default(),
            ran: default(),
            over: 0.,
            last_level: 1,
            skip: std::env::var("RR_SKIP").is_ok(),
            found: vec![],
            told: String::new(),
        })
        .add_systems(
            PreUpdate,
            play.after(InputSystems)
                .before(InputManagerSystem::Unify)
                .run_if(in_state(GameState::InGame)),
        )
        .add_systems(Last, shots)
        .add_systems(Last, watch.run_if(in_state(GameState::InGame)));
}

fn tile(p: Vec2) -> IVec2 {
    (p / TILE_SIZE).round().as_ivec2() * TILE_SIZE as i32
}

fn walkable(map: &MapResource, p: Vec2) -> bool {
    map.get_tile_at_world_pos(&p).is_some_and(|t| t.walkable)
}

fn clear(map: &MapResource, a: Vec2, b: Vec2) -> bool {
    if map.clip_player_move(a, b) != b {
        return false;
    }
    let n = (a.distance(b) / 3.).ceil().max(1.) as i32;
    (1..=n).all(|i| walkable(map, a.lerp(b, i as f32 / n as f32)))
}

fn route(map: &MapResource, from: Vec2, to: Vec2) -> Vec<Vec2> {
    let (a, b) = (tile(from), tile(to));
    let mut prev: HashMap<IVec2, IVec2> = HashMap::new();
    prev.insert(a, a);
    let mut queue = VecDeque::from([a]);
    while let Some(at) = queue.pop_front() {
        if at == b {
            break;
        }
        for d in [IVec2::X, IVec2::Y, IVec2::NEG_X, IVec2::NEG_Y] {
            let next = at + d * TILE_SIZE as i32;
            if map.get_tile(next).is_some_and(|t| t.walkable)
                && !prev.contains_key(&next)
                && map.clip_player_move(at.as_vec2(), next.as_vec2()) == next.as_vec2()
            {
                prev.insert(next, at);
                queue.push_back(next);
            }
        }
    }
    let mut out = vec![to];
    let mut at = b;
    while at != a {
        let Some(&p) = prev.get(&at) else { return vec![to] };
        out.push(at.as_vec2());
        at = p;
    }
    out.reverse();
    out
}

const MOVES: [(i32, i32); 8] = [(0, 1), (1, 1), (1, 0), (1, -1), (0, -1), (-1, -1), (-1, 0), (-1, 1)];

fn world(m: (i32, i32)) -> Vec2 {
    let v = Vec2::new(m.0 as f32, m.1 as f32);
    Vec2::new(v.x - v.y, v.x + v.y).normalize()
}

fn closest_move(dir: Vec2) -> (i32, i32) {
    *MOVES.iter().max_by(|a, b| world(**a).dot(dir).total_cmp(&world(**b).dot(dir))).unwrap()
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn play(
    mut bot: ResMut<Bot>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    players: Query<(&Transform, &Health, &State, &Cooldown, &PlayerCombat, &crate::stats::MovementSpeed, &Revenge, &crate::player::smoke_form::SmokeForm), With<Player>>,
    enemies: Query<(Entity, &Transform, &Health, &BodyContact, Has<Boss>, Option<&SlimeAttack>), Or<(With<Enemy>, With<Boss>)>>,
    tags: Query<(&EnemyPrimitive, &MeshTag)>,
    bolts: Query<(Entity, &Transform), With<EyeBolt>>,
    pickups: Query<&Transform, With<Pickup>>,
    floor: Res<FloorResource>,
    portal: Res<PortalProgress>,
    map: Res<MapResource>,
    save: Option<Res<Save>>,
) {
    let bot = &mut *bot;
    keys.release_all();
    // A key must be up for a frame before it can be pressed again.
    keys.clear();
    bot.clock += DT;
    let now = bot.clock;
    let Ok((pose, hp, state, dash, build, speed, revenge, smoke)) = players.single() else {
        // Results: spend coins on whatever is affordable, then retry.
        bot.over += DT;
        if let Some(save) = save {
            let _ = save;
            let phase = (bot.over * 10.) as i32;
            if bot.over < 3. {
                if phase % 4 == 0 { keys.press(KeyCode::Digit1) }
                if phase % 4 == 2 { keys.press(KeyCode::Digit2) }
            } else if phase % 10 == 0 {
                keys.press(KeyCode::F5);
            }
        }
        return;
    };
    let won = crate::progression::won(&floor, &portal);
    if won {
        bot.over += DT;
        let phase = (bot.over * 10.) as i32;
        if bot.over < 3. {
            if phase % 4 == 0 { keys.press(KeyCode::Digit1) }
            if phase % 4 == 2 { keys.press(KeyCode::Digit2) }
        } else if phase % 10 == 0 {
            keys.press(KeyCode::F5);
        }
        return;
    }
    bot.over = 0.;
    if hp.current == 0 {
        return;
    }
    // Cinematics freeze the game. Skip them, they are counted by the report instead.
    if (now * 60.) as i32 % 30 == 0 {
        keys.press(KeyCode::Enter);
    }
    if floor.pending_relics > 0 && !floor.relic_offer.is_empty() {
        bot.relic += DT;
        if bot.relic > 1.2 {
            bot.relic = 0.;
            keys.press([KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3][bot.rng.usize(0..floor.relic_offer.len().min(3))]);
        }
    }
    let at = pose.translation.truncate();
    let velocity = speed.speed as f32 * revenge.multiplier() * std::f32::consts::SQRT_2;

    // What he has noticed so far.
    let charging: std::collections::HashSet<Entity> =
        tags.iter().filter(|(_, t)| t.value & 1 == 1).map(|(o, _)| o.0).collect();
    bot.threats.retain(|e, _| charging.contains(e));
    for e in &charging {
        if !bot.threats.contains_key(e) {
            let dodge = bot.rng.chance(bot.skill.notice);
            bot.threats.insert(*e, (now, dodge));
        }
    }
    let live: HashMap<Entity, Vec2> = bolts.iter().map(|(e, t)| (e, t.translation.truncate())).collect();
    bot.bolts.retain(|e, _| live.contains_key(e));
    for (&e, &p) in &live {
        match bot.bolts.get_mut(&e) {
            Some(b) => { if p != b.0 { b.1 = (p - b.0) / DT; } b.0 = p; }
            None => { let dodge = bot.rng.chance(bot.skill.notice); bot.bolts.insert(e, (p, Vec2::ZERO, now, dodge)); }
        }
    }
    let react = bot.skill.react;
    // Circles to be out of, with a time window in seconds from now.
    let mut circles: Vec<(Vec2, f32)> = vec![];
    for (e, t, health, contact, boss, slime) in &enemies {
        if health.current == 0 { continue; }
        let p = t.translation.truncate();
        if boss {
            let winding = slime.is_some_and(SlimeAttack::is_winding_up);
            if winding && bot.boss_windup.is_none() {
                bot.boss_aim = at;
                let dodge = bot.rng.chance(bot.skill.notice.powf(0.6));
                bot.boss_windup = Some((at, dodge));
                bot.greedy = !bot.rng.chance(bot.skill.notice.powf(0.6));
            } else if !winding {
                if bot.boss_windup.take().is_some() { bot.boss_open = now; }
            }
            if let (Some((aim, true)), Some((seen, _))) = (bot.boss_windup, bot.threats.get(&e)) {
                if now - seen > react {
                    circles.push((aim, 19.));
                    if !slime.is_some_and(SlimeAttack::is_slamming) {
                        // The fan of bolts widens with distance.
                        let ray = (aim - p).normalize_or_zero();
                        for d in [12., 24., 40.] { circles.push((p + ray * d, 6. + 0.45 * d)); }
                    }
                }
            }
        } else if let Some((seen, true)) = bot.threats.get(&e) {
            if now - seen > react && p.distance(at) < 34. {
                circles.push((p, contact.radius() + 11.));
            }
        }
    }
    // Nobody starts a new swing into a boss move they have seen coming.
    let noticed = !circles.is_empty() && matches!(bot.boss_windup, Some((_, true)));
    // After a boss move there is room for two cuts, a third one gets punished.
    let late_cut = floor.boss.is_some() && !bot.greedy && bot.boss_windup.is_none() && now - bot.boss_open > 0.55;
    let hold = noticed || late_cut;
    let shots: Vec<(Vec2, Vec2)> = bot.bolts.values()
        .filter(|b| b.3 && now - b.2 > react && b.1 != Vec2::ZERO)
        .map(|b| (b.0, b.1)).collect();
    let danger = |dir: Vec2, v: f32| -> f32 {
        let mut score = 0.;
        for i in 1..=6 {
            let t = i as f32 * 0.09;
            let p = at + dir * v * t;
            for (c, r) in &circles {
                let d = p.distance(*c);
                if d < *r { score += (1. - d / r) * 1.5 + 0.2; }
            }
            for (b, bv) in &shots {
                let d = p.distance(*b + *bv * t);
                if d < 7.5 { score += (1. - d / 7.5) * 2. + 0.4; }
            }
        }
        score
    };
    // As smoke nothing can touch him, so he stays in and cuts.
    let mut stay = danger(Vec2::ZERO, 0.);
    if smoke.on() {
        stay = 0.;
    } else if stay > 0.6 && smoke.charge() >= 1. && build.has(RunUpgrade::SmokeForm) {
        keys.press(KeyCode::KeyK);
        return;
    }

    // Where he wants to go.
    let target = enemies.iter().filter(|e| e.2.current > 0)
        .map(|(e, t, h, c, b, _)| (e, t.translation.truncate(), h.current, c.radius(), b))
        .min_by(|a, b| {
            let cost = |x: &(Entity, Vec2, u32, f32, bool)| x.1.distance(at) + if clear(&map, at, x.1) { 0. } else { 60. };
            cost(a).total_cmp(&cost(b))
        });
    bot.idle = if target.is_some() { 0. } else { bot.idle + DT };
    let late = bot.idle > 12.;
    let lying = floor.drops.iter().filter(|_| !bot.skip).map(|d| d.at)
        .min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)));
    if lying.is_some_and(|d| d.distance(at) < 9.) && (now * 60.) as i32 % 10 == 0 {
        keys.press(KeyCode::KeyE);
    }
    let goal = target.map(|t| t.1)
        .or(lying.filter(|_| bot.idle < 20.))
        .or_else(|| pickups.iter().filter(|_| !late).map(|p| p.translation.truncate())
            .filter(|p| walkable(&map, *p) || p.distance(at) > 25.)
            .min_by(|a, b| a.distance(at).total_cmp(&b.distance(at))))
        .or(portal.destination);
    let Some(goal) = goal else { return };

    let press = |keys: &mut ButtonInput<KeyCode>, m: (i32, i32)| {
        if m.1 > 0 { keys.press(KeyCode::KeyW) }
        if m.1 < 0 { keys.press(KeyCode::KeyS) }
        if m.0 < 0 { keys.press(KeyCode::KeyA) }
        if m.0 > 0 { keys.press(KeyCode::KeyD) }
    };
    bot.mash -= DT;
    bot.dash_wait -= DT;
    // Attack stays down until the flip is charged, then he lets go.
    if bot.flip > 0. {
        bot.flip -= DT;
        keys.press(KeyCode::KeyJ);
    }
    let attacking = matches!(state, State::Attacking(_));
    let reach = target.is_some_and(|t| {
        let longer = if build.has(RunUpgrade::LongBlades) { 8. } else { 0. };
        t.1.distance(at) < 16. + 5. * bot.skill.step_back as f32 + longer + t.3 * 0.6 && map.clip_player_move(at, t.1) == t.1
    });

    if stay > 0.25 && attacking && dash.is_ready() && bot.dash_wait <= 0. {
        // Break the cut with a dash, if that gets him out.
        let far = |m: &(i32, i32)| at + world(*m) * crate::controller::DASH_DISTANCE;
        let best = MOVES.iter().filter(|m| clear(&map, at, far(m)))
            .min_by(|a, b| danger(world(**a), velocity * 1.5).total_cmp(&danger(world(**b), velocity * 1.5)));
        if let Some(&m) = best {
            if danger(world(m), velocity * 1.5) < stay {
                press(&mut keys, m);
                keys.press(KeyCode::Space);
                bot.dash_wait = 0.35;
                return;
            }
        }
    }
    if stay > 0.25 && !attacking {
        // Best way out, and stay on the stone.
        let best = MOVES.iter()
            .filter(|m| walkable(&map, at + world(**m) * 7.) && map.clip_player_move(at, at + world(**m) * 7.) == at + world(**m) * 7.)
            .min_by(|a, b| {
                let cost = |m: &(i32, i32)| danger(world(*m), velocity) - 0.1 * world(*m).dot((goal - at).normalize_or_zero());
                cost(a).total_cmp(&cost(b))
            });
        if let Some(&m) = best {
            if danger(world(m), velocity) < stay {
                press(&mut keys, m);
                if danger(world(m), velocity) > 0.9 && dash.is_ready() && bot.dash_wait <= 0. {
                    keys.press(KeyCode::Space);
                    bot.dash_wait = 0.35;
                }
                return;
            }
        }
    }
    // Step out of the ones already touching him before swinging again.
    let touching: Vec<Vec2> = enemies.iter().filter(|e| e.2.current > 0)
        .map(|(_, t, _, c, _, _)| (t.translation.truncate(), c.radius() + 5.5))
        .filter(|(p, r)| p.distance(at) < *r).map(|p| p.0).collect();
    if touching.is_empty() || smoke.on() { bot.back = 0.; }
    else if bot.back == 0. { bot.back = if bot.rng.chance(bot.skill.step_back) { 0.28 } else { -0.45 }; }
    if bot.back < 0. { bot.back = (bot.back + DT).min(0.); }
    if bot.back > 0.02 && !attacking {
        bot.back = (bot.back - DT).max(0.01);
        let room = |m: &&(i32, i32)| {
            let to = at + world(**m) * 9.;
            if !clear(&map, at, to) { return -1e6; }
            enemies.iter().filter(|e| e.2.current > 0).map(|e| e.1.translation.truncate().distance(to)).fold(1e6, f32::min)
        };
        if let Some(&m) = MOVES.iter().max_by(|a, b| room(a).total_cmp(&room(b))) {
            press(&mut keys, m);
            return;
        }
    }
    if hold && target.is_some_and(|t| t.1.distance(at) < 40.) { return; }
    if reach {
        press(&mut keys, closest_move(goal - at));
        if bot.mash <= 0. {
            keys.press(KeyCode::KeyJ);
            bot.mash = bot.skill.mash * (0.7 + 0.6 * bot.rng.f32());
            let around = enemies.iter().filter(|e| e.2.current > 0 && e.1.translation.truncate().distance(at) < 24.).count();
            if build.has_finisher() && around > 1 {
                bot.flip = 0.5;
                bot.mash = 0.6;
            }
        }
        return;
    }
    if attacking && !hold && bot.mash <= 0. && target.is_some_and(|t| t.1.distance(at) < 30.) {
        keys.press(KeyCode::KeyJ);
        bot.mash = bot.skill.mash;
    }
    bot.path_age -= DT;
    if bot.path_age <= 0. || bot.path.last().is_none_or(|p| p.distance(goal) > 12.) {
        bot.path = route(&map, at, goal);
        bot.path_age = 0.25;
    }
    let next = bot.path.iter().rev().take(200).find(|p| p.distance(at) < 60. && clear(&map, at, **p)).copied()
        .unwrap_or_else(|| bot.path.iter().copied().find(|p| p.distance(at) > 4.).unwrap_or(goal));
    let to = next - at;
    // Steps finer than one frame of walking would only make him shake.
    if to.length() < 1.2 && target.is_none() { return; }
    let mut options: Vec<_> = MOVES.iter().filter(|m| world(**m).dot(to) > 0.).collect();
    options.sort_by(|a, b| world(**b).dot(to).total_cmp(&world(**a).dot(to)));
    let m = options.iter().find(|m| clear(&map, at, at + world(***m) * to.length().min(6.))).map(|m| **m).unwrap_or(closest_move(to));
    press(&mut keys, m);
    let far = to.length() > 40. && world(m).dot(to.normalize()) > 0.93;
    let through = build.has_damaging_dash() && target.is_some_and(|t| (18. ..40.).contains(&t.1.distance(at)) && clear(&map, at, t.1));
    if (far || through) && dash.is_ready() && bot.dash_wait <= 0. && !attacking {
        keys.press(KeyCode::Space);
        bot.dash_wait = 0.5 + 0.8 * bot.rng.f32();
    }
}

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
fn watch(
    mut bot: ResMut<Bot>,
    mut players: Query<(&mut Transform, &Health, &Damage, &Level, &XP, &Money, &PlayerCombat, &Revenge, &Items), With<Player>>,
    mut told: MessageReader<crate::drops::Told>,
    enemies: Query<(Entity, &Health, &Transform), (Or<(With<Enemy>, With<Boss>)>, Without<Player>)>,
    mut hits: MessageReader<PlayerHit>,
    states: Query<&State, With<Player>>,
    mut bosses: MessageReader<BossDefeated>,
    floor: Res<FloorResource>,
    portal: Res<PortalProgress>,
    map: Res<MapResource>,
    clock: Res<Time>,
    save: Option<Res<Save>>,
    mut exit: MessageWriter<AppExit>,
) {
    let bot = &mut *bot;
    let dt = clock.delta_secs();
    for hit in hits.read() {
        bot.f.taken += hit.0;
        let when = match states.single() { Ok(State::Dashing) => "dash", Ok(State::Attacking(_)) => "attack", _ => "walk" };
        let kind = if floor.boss.is_some() { "boss" } else if hit.0 <= 5 { "touch" } else { "strike" };
        *bot.why.entry(format!("{kind} {when}")).or_default() += hit.0;
        if hit.0 <= 5 { bot.f.touch += hit.0; }
        bot.f.hits += 1;
        if floor.boss.is_some() && std::env::var("RR_TRACE").is_ok() {
            let _ = writeln!(bot.log, "{{\"k\":\"bosshit\",\"lost\":{},\"when\":\"{when}\",\"wind\":{},\"greedy\":{},\"open\":{:.2}}}", hit.0, bot.boss_windup.is_some(), bot.greedy, bot.clock - bot.boss_open);
        }
    }
    let dead_boss = bosses.read().count() as u32;
    let mut seen = HashMap::new();
    for (e, h, _) in &enemies {
        let (last, n) = bot.hp.get(&e).copied().unwrap_or((h.current, 0));
        let hit = h.current < last;
        if hit { bot.f.dealt += last - h.current; }
        seen.insert(e, (h.current, n + hit as u32));
    }
    let same = floor.floor == bot.f.n;
    if same {
        for (e, (last, n)) in &bot.hp {
            if !seen.contains_key(e) {
                bot.f.kills += 1;
                bot.f.kill_hits += n + (*last > 0) as u32;
                bot.f.dealt += last;
            }
        }
    }
    let _ = dead_boss;
    let coins = save.as_ref().map_or(0, |s| s.coins);
    let player = players.single_mut().ok();
    let won = crate::progression::won(&floor, &portal);
    let dead = player.is_none() && floor.floor > 0;
    let stats = player.as_ref().map(|p| (p.1.current, p.1.max, p.2.amount, p.3.level, p.4.amount, p.6.upgrades().len(), p.7.active));
    if let Some(s) = stats {
        bot.f.low = bot.f.low.min(s.0 as f32 / s.1 as f32);
        if s.6 { bot.f.rage += dt; }
        if s.3 > bot.last_level { bot.f.levels += (s.3 - bot.last_level) as u32; }
        bot.last_level = s.3;
        bot.f.full = s.1;
    }
    for news in told.read() {
        bot.found.push(format!("{}@{}", news.title, floor.floor));
    }
    if let Some(p) = &player { bot.told = format!("{:?}", p.8.held()); }
    // Skipped shots still cost a player their time, so count only play here.
    bot.f.time += dt;
    bot.ran.time += dt;
    if let Some(p) = &player {
        let at = p.0.translation.truncate();
        if enemies.iter().any(|(_, h, t)| h.current > 0 && t.translation.truncate().distance(at) < 50.) {
            bot.f.fight += dt;
        }
    }
    let end = (dead || won) && bot.f.n > 0;
    if (!same || end) && bot.f.n > 0 && bot.f.time > 2. {
        let f = std::mem::take(&mut bot.f);
        let s = stats.unwrap_or((0, f.full, 0, bot.last_level, 0, 0, false));
        let line = format!(
            "{{\"k\":\"floor\",\"run\":{},\"floor\":{},\"time\":{:.1},\"fight\":{:.1},\"taken\":{},\"hits\":{},\"touch\":{},\"kills\":{},\"enemies\":{},\"kill_hits\":{},\"low\":{:.2},\"hp\":{},\"max\":{},\"dmg\":{},\"level\":{},\"levels\":{},\"xp\":{},\"powers\":{},\"rage\":{:.1},\"dealt\":{},\"coins\":{}}}\n",
            bot.run, f.n, f.time, f.fight, f.taken, f.hits, f.touch, f.kills, f.enemies, f.kill_hits, f.low, s.0, s.1, s.2, s.3, f.levels, s.4, s.5, f.rage, f.dealt, coins as i64 - f.coins as i64
        );
        bot.log.write_all(line.as_bytes()).unwrap();
        bot.ran.kills += f.kills;
    }
    if !same || end {
        bot.f = Floor { n: if end { 0 } else { floor.floor }, low: 1., enemies: floor.enemies.len() as u32, coins, ..default() };
        seen.clear();
    }
    let over_time = bot.ran.time > bot.limit;
    if end && bot.ran.time > 3. || over_time {
        let line = format!(
            "{{\"k\":\"run\",\"run\":{},\"floor\":{},\"won\":{},\"late\":{},\"time\":{:.0},\"kills\":{},\"level\":{},\"coins\":{},\"found\":{:?},\"held\":{:?}}}\n",
            bot.run, floor.floor, won, over_time, bot.ran.time, bot.ran.kills, bot.last_level, coins as i64 - bot.ran.coins0 as i64, bot.found, bot.told
        );
        let why = format!("{{\"k\":\"why\",\"v\":{:?}}}\n", bot.why);
        bot.why.clear();
        bot.log.write_all(why.as_bytes()).unwrap();
        if bot.ran.time > 3. { bot.log.write_all(line.as_bytes()).unwrap(); bot.run += 1; }
        bot.found.clear();
        if bot.run >= bot.runs || over_time { exit.write(AppExit::Success); }
        bot.ran = Run { coins0: coins, ..default() };
        bot.last_level = 1;
    }
    // Rescue a lost bot, and say so in the log.
    if bot.f.time > 240. {
        let mut note = String::new();
        if let Some(mut p) = player {
            let at = p.0.translation.truncate();
            let who = enemies.iter().next().map(|e| (e.2.translation.truncate(), e.1.current));
            note = format!("{{\"k\":\"stuck\",\"floor\":{},\"at\":\"{at:?}\",\"foe\":\"{who:?}\",\"stone\":{},\"exit\":\"{:?}\",\"hp\":{},\"seed\":\"{:?}\"}}\n", floor.floor, who.is_some_and(|w| walkable(&map, w.0)), portal.destination, p.1.current, route(&map, at, who.map_or(at, |w| w.0)).len());
            let to = enemies.iter().next().map(|e| e.2.translation.truncate()).or(portal.destination);
            if let Some(to) = to { p.0.translation.x = to.x; p.0.translation.y = to.y; }
        }
        bot.log.write_all(note.as_bytes()).unwrap();
        bot.f.time = 0.;
    }
    bot.hp = seen;
}
