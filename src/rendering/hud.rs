//! The HUD, painted by hand on one 640 x 360 picture so its pixels are always
//! the same size as the pixels of the world. What it says is decided in `player::hud`.
use std::f32::consts::{PI, TAU};

use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::PrimaryWindow,
};

use super::cinematic::GameplayHud;
use super::plugin::{PixelCanvasQuad, PixelWorldCamera, VIEW_WIDTH};
use crate::{
    colors::{colors, Hud, Paint},
    floor::FloorResource,
    game_states::ingame::InGameSet,
    helper::Shake,
    layers::world_z,
    map::{
        shockwave::{front, REVENGE_LONG, REVENGE_REACH},
        walkable::PortalProgress,
    },
    boss::Boss,
    player::{
        combat::{PlayerCombat, RunUpgrade},
        dash::BoltStrike,
        hud::{level_progress, Words},
        items::{Item, Items},
        smoke_form::SmokeForm,
        Player, PlayerHit,
    },
    progression::menu::Menu,
    stats::{Cooldown, Health, Level, Progression, Revenge, XP},
    GameState,
};
use letters::{Letters, BODY, TITLE};
use pictures::Art;

mod letters;
mod menu;
mod pictures;
mod pieces;

const W: i32 = 640;
const H: i32 = 360;

/// Ink closes in below this much health. It is the only warning, he has no health bar.
const LOW_HEALTH: f32 = 0.35;
/// Sparks and a slow pulse start here, just before Revenge.
pub(super) const NEAR_REVENGE: f32 = 0.85;

const BLACK: Paint = Paint([0, 0, 0, 255]);
/// How long one bolt stays, and when it starts to fade.
const STRIKE: f32 = 0.18;
const STRIKE_FADES: f32 = 0.09;
/// How fast the lightning ring of Revenge burns out. It is gone before the shockwave it rides on.
const BURST: f32 = 2.6;

#[derive(Component)]
struct Board(Handle<Image>);

pub(super) fn register(app: &mut App) {
    menu::register(app);
    app.add_systems(OnEnter(GameState::InGame), setup)
        .add_systems(
            Update,
            (lie_on_canvas, paint.after(InGameSet::Post)).run_if(in_state(GameState::InGame)),
        );
}

/// One picture pixel for every pixel of the world.
fn board() -> Image {
    let mut image = Image::new_fill(
        Extent3d {
            width: W as u32,
            height: H as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        &[0; 4],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    image
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let image = images.add(board());
    commands.spawn((
        Board(image.clone()),
        Corner,
        GameplayHud,
        ImageNode::new(image),
        GlobalZIndex(-1),
        Node {
            position_type: PositionType::Absolute,
            ..default()
        },
    ));
}

/// A picture that lies exactly on the canvas, also when the window has black bars.
#[derive(Component)]
struct Corner;

/// Where the canvas is in the window.
pub(super) struct Place {
    pub corner: Vec2,
    pub size: Vec2,
}

impl Place {
    pub fn new(window: &Window, canvas: &Transform) -> Self {
        let size = canvas.scale.xy();
        let corner = (window.size() - size) * 0.5 + canvas.translation.xy() * Vec2::new(1., -1.);
        Self { corner, size }
    }

    /// How large one pixel of the picture is in the window.
    fn pixel(&self) -> f32 {
        self.size.x / W as f32
    }
}

fn lie_on_canvas(
    window: Query<&Window, With<PrimaryWindow>>,
    canvas: Query<&Transform, With<PixelCanvasQuad>>,
    mut boards: Query<&mut Node, With<Corner>>,
) {
    let (Ok(window), Ok(canvas)) = (window.single(), canvas.single()) else {
        return;
    };
    let Place { corner, size } = Place::new(window, canvas);
    let desired = [px(corner.x), px(corner.y), px(size.x), px(size.y)];
    for mut node in &mut boards {
        if [node.left, node.top, node.width, node.height] != desired {
            [node.left, node.top, node.width, node.height] = desired;
        }
    }
}

/// What moves on its own between two frames.
struct Memory {
    offered: pieces::Offered,
    seed: u32,
    /// Pieces that fall: place, speed, seconds left and color.
    shards: Vec<Shard>,
    /// The red and the blue side of Rage as drawn, as they really are, and
    /// whether a hit just made them one pixel thicker.
    rage: Vec2,
    last_rage: Vec2,
    swell: Vec2,
    /// Lightning on those he dashed through: where, and seconds since it fell.
    strikes: Vec<(Vec3, f32)>,
    revenge: bool,
    burst: f32,
    hurt: f32,
    low: f32,
    beat: f32,
    dash_ready: bool,
    dash_flash: f32,
    smoke_ready: bool,
    smoke_flash: f32,
    xp: f32,
    earned: f32,
    level: i32,
    level_flash: f32,
    powers: usize,
    power_flash: f32,
    floor: u32,
    foes: usize,
}

struct Shard {
    at: Vec2,
    speed: Vec2,
    left: f32,
    color: Paint,
    weight: f32,
    size: i32,
}

impl Memory {
    fn new(rage: &Revenge, level: i32) -> Self {
        Self {
            offered: default(),
            seed: 77,
            shards: Vec::new(),
            rage: rage.sides(),
            last_rage: rage.sides(),
            swell: Vec2::ZERO,
            strikes: Vec::new(),
            revenge: rage.active,
            burst: 0.,
            hurt: 0.,
            low: 0.,
            beat: 0.,
            dash_ready: true,
            dash_flash: 0.,
            smoke_ready: true,
            smoke_flash: 0.,
            xp: 0.,
            earned: 0.,
            level,
            level_flash: 0.,
            powers: 0,
            power_flash: 0.,
            floor: 0,
            foes: 0,
        }
    }

    fn advance(&mut self, dt: f32) {
        let fade = |value: &mut f32, speed: f32| *value = (*value - speed * dt).max(0.);
        fade(&mut self.swell.x, 6.);
        fade(&mut self.swell.y, 6.);
        fade(&mut self.burst, BURST);
        fade(&mut self.hurt, 3.2);
        fade(&mut self.dash_flash, 5.);
        fade(&mut self.smoke_flash, 5.);
        fade(&mut self.level_flash, 1.2);
        fade(&mut self.power_flash, 0.7);
        self.strikes.retain_mut(|(_, age)| {
            *age += dt;
            *age < STRIKE
        });
        self.shards.retain_mut(|shard| {
            shard.speed.y += shard.weight * dt;
            shard.at += shard.speed * dt;
            shard.left -= dt;
            shard.left > 0.
        });
    }

    /// Each blade pushes its own side toward the other.
    fn follow_rage(&mut self, sides: Vec2, active: bool, dt: f32) {
        for side in 0..2 {
            if sides[side] > self.last_rage[side] + 0.004 && !active {
                self.swell[side] = 1.;
            }
        }
        // In Revenge the two are one, and a hit still thickens the bar.
        if active && sides.element_sum() > self.last_rage.element_sum() + 0.004 {
            self.swell.x = 1.;
        }
        self.last_rage = sides;
        self.rage += (sides - self.rage) * ease(14., dt);
        if active {
            self.rage = Vec2::ZERO;
            if !self.revenge {
                (self.burst, self.hurt) = (1., 0.);
            }
        }
        self.revenge = active;
    }

    fn bleed(&mut self, him: Vec2) {
        let Hud {
            ink, blood, white, ..
        } = colors().hud;
        for n in 0..16 {
            let [a, b, c] = [(); 3].map(|_| rand(&mut self.seed));
            let way = Vec2::from_angle((n as f32 + a) / 16. * TAU);
            self.shards.push(Shard {
                at: him + way * 6.,
                speed: way * Vec2::new(1., 0.7) * (60. + 120. * b) - Vec2::Y * 40.,
                left: 0.25 + 0.25 * c,
                color: [ink, blood, blood, white][n % 4],
                weight: 260.,
                size: 3,
            });
        }
    }

    fn drip(&mut self, him: Vec2) {
        for _ in 0..3 {
            let [a, b] = [(); 2].map(|_| rand(&mut self.seed));
            self.shards.push(Shard {
                at: him + Vec2::new(a * 12. - 6., b * 8.),
                speed: Vec2::new(a * 10. - 5., 10.),
                left: 0.5,
                color: colors().hud.blood,
                weight: 260.,
                size: 3,
            });
        }
    }
}

type Stats<'a> = (
    &'a Health,
    &'a Revenge,
    &'a Level,
    &'a XP,
    &'a Progression,
    &'a Cooldown,
    &'a PlayerCombat,
    &'a Transform,
    &'a SmokeForm,
    &'a Items,
);

fn paint(
    time: Res<Time>,
    floor: Res<FloorResource>,
    portal: Res<PortalProgress>,
    mut hits: MessageReader<PlayerHit>,
    mut bolts: MessageReader<BoltStrike>,
    player: Query<Stats, With<Player>>,
    camera: Query<(&Transform, &Shake), With<PixelWorldCamera>>,
    bosses: Query<&Name, With<Boss>>,
    board: Query<&Board>,
    words: Res<Words>,
    menu: Res<Menu>,
    mut images: ResMut<Assets<Image>>,
    mut memory: Local<Option<Memory>>,
) {
    let hit = hits.read().any(|hit| hit.0 > 0);
    let bolts: Vec<_> = bolts.read().map(|bolt| (bolt.at, -bolt.wait)).collect();
    let (Ok(board), Ok((camera, shake))) = (board.single(), camera.single()) else {
        return;
    };

    let player = player.single().ok();
    if player.is_none() && memory.is_none() {
        return;
    }
    let Some(mut image) = images.get_mut(&board.0) else {
        return;
    };
    let Some(data) = image.data.as_mut() else {
        return;
    };
    data.fill(0);
    let Some((health, rage, level, xp, progression, dash, combat, body, smoke, items)) = player else {
        // Dead. The next run starts fresh.
        *memory = None;
        return;
    };
    // The menu needs the whole screen, and nothing here moves while the clock stands still.
    if menu.active() {
        return;
    }
    let mut pen = Pen(data);
    let old = memory.get_or_insert_with(|| Memory::new(rage, level.level));
    let (dt, now) = (time.delta_secs(), time.elapsed_secs());
    // Where a point in the world lands on this picture.
    let place = |point: Vec3| {
        let view = camera.rotation.inverse() * (point - camera.translation);
        (view.xy() - shake.offset()) * Vec2::new(1., -1.) * W as f32 / VIEW_WIDTH
            + Vec2::new(W as f32, H as f32) * 0.5
    };
    let him = place(body.translation + Vec3::Z * 8.);
    let life = health.current as f32 / health.max.max(1) as f32;
    let power = (rage.amount / rage.total.max(1.)).clamp(0., 1.);

    old.advance(dt);
    if hit {
        old.hurt = 1.;
        old.bleed(him);
    }
    old.follow_rage(rage.sides(), rage.active, dt);
    old.strikes.extend(bolts);

    old.low = if life < LOW_HEALTH { old.low + dt } else { 0. };
    if life < LOW_HEALTH {
        let need = 1. - life / LOW_HEALTH;
        // Two thumps per beat, faster the closer he is.
        let beat = (now * (1.1 + 0.4 * need)).fract();
        let second = if beat > 0.22 {
            0.6 * (-(beat - 0.22) * 9.).exp()
        } else {
            0.
        };
        let thump = (-beat * 7.).exp() + second;
        // The ink rushes in, swings a little too far, then stays.
        let rush = 1. - (-old.low * 9.).exp() * (old.low * 14.).cos();
        let wet = (50. + 205. * thump.min(1.)) as u8;
        pen.ink((17. + 15. * need) * rush, wet, (now * 5.) as u32);
        if thump > 0.9 && old.beat <= 0.9 {
            old.drip(him);
        }
        old.beat = thump;
    }
    if old.burst > 0. {
        revenge_ring(&mut pen, 1. - old.burst, now, him, |way, reach| {
            place((body.translation.xy() + way * reach).extend(world_z::MAP))
        });
    }

    for (n, &(at, age)) in old.strikes.iter().enumerate() {
        if age >= 0. {
            let tones = if rage.active {
                let [_, deep, soft, _] = colors().both_blades.bolt;
                [deep, soft]
            } else {
                colors().blue_blade.bolt
            };
            let seed = &mut redraw(now, 20., 11 + n as u32 * 131);
            pen.strike(place(at), age > STRIKE_FADES, tones, seed);
        }
    }

    if power > NEAR_REVENGE && !rage.active {
        bar_sparks(&mut pen, old.rage, now);
    }
    let (earned, needed) = level_progress(level.level, xp.amount, progression);
    if level.level > old.level {
        old.level_flash = 1.;
    }
    old.level = level.level;
    let earned = earned as f32 / needed.max(1) as f32;
    old.xp = if earned < old.xp {
        earned
    } else {
        old.xp + (earned - old.xp) * ease(5., dt)
    };
    old.earned = earned;
    bars(&mut pen, old, rage, power, now);
    for shard in &old.shards {
        let size = (1 + i32::from(shard.left > 0.1) + i32::from(shard.left > 0.22)).min(shard.size);
        pen.rect(
            shard.at.x as i32,
            shard.at.y as i32,
            size,
            size,
            shard.color,
        );
    }
    portrait(&mut pen, old.hurt, rage.active, now);
    level_number(&mut pen, level.level, old.level_flash);
    if dash.is_ready() && !old.dash_ready {
        old.dash_flash = 1.;
    }
    old.dash_ready = dash.is_ready();
    dash_icon(
        &mut pen,
        dash,
        combat.has(RunUpgrade::LooseSpring),
        old.dash_flash,
    );
    let smokes = combat.has(RunUpgrade::SmokeForm);
    if smokes {
        let ready = smoke.charge() >= 1.;
        if ready && !old.smoke_ready {
            old.smoke_flash = 1.;
        }
        old.smoke_ready = ready;
        smoke_icon(&mut pen, smoke, old.smoke_flash);
    }
    if combat.upgrades().len() > old.powers {
        old.power_flash = 1.;
    }
    old.powers = combat.upgrades().len();
    let newest = combat.upgrades().last().filter(|_| old.power_flash > 0.);
    powers(&mut pen, combat.shown(), items.held(), newest.copied(), smokes);

    if let Some(domain) = &floor.domain {
        let left = floor.enemies.len();
        if floor.floor != old.floor {
            (old.floor, old.foes) = (floor.floor, 0);
        }
        old.foes = old.foes.max(left);
        let done = if old.foes == 0 {
            0.
        } else {
            1. - left as f32 / old.foes as f32
        };
        let lit = portal.is_open() && (now * 4.) as i32 % 2 == 0;
        depth(&mut pen, domain.floors, floor.floor, done, lit);
    }

    let offer = &floor.relic_offer;
    old.offered
        .follow(floor.floor, offer, |power| combat.has(power), dt);
    if let Some(portal) = portal.destination {
        let hero = body.translation.xy();
        let completes = |power| combat.completes(power);
        old.offered.draw(&mut pen, place, hero, portal, completes, now);
    }
    pieces::drops(&mut pen, place, body.translation.xy(), &floor.drops, now);
    say(&mut pen, &words);
    if let Some(name) = bosses.iter().next() {
        let x = (W - TITLE.width(name)) / 2;
        pen.words(&TITLE, x, H - 32, name, colors().hud.boss_name);
    }
}

/// Everything the HUD says in words, clear of the Rage bar.
fn say(pen: &mut Pen, words: &Words) {
    let menus = &colors().menus;
    let lines = |pen: &mut Pen, text: &str, mut y: i32, color: Paint| {
        for line in text.lines() {
            pen.words(&BODY, 8, y, line, color);
            y += 12;
        }
        y
    };
    let y = lines(pen, &words.objective, 17, menus.quiet);
    lines(pen, &words.details, y + 8, menus.text);
    if let Some(news) = words.news() {
        let color = if news.level {
            colors().hud.level
        } else {
            menus.white
        };
        let middle = |letters: &Letters, text: &str| (W - letters.width(text)) / 2;
        pen.words(&TITLE, middle(&TITLE, &news.title), 34, &news.title, color);
        pen.words(&BODY, middle(&BODY, &news.line), 55, &news.line, menus.text);
    }
}

/// Revenge breaks out of him: a jagged ring along the floor, then a few bolts.
fn revenge_ring(
    pen: &mut Pen,
    out: f32,
    now: f32,
    him: Vec2,
    on_floor: impl Fn(Vec2, f32) -> Vec2,
) {
    let [dark, deep, soft, core] = colors().both_blades.bolt;
    let mut seed = redraw(now, 30., 5);
    // The front of the shockwave, see shock.rs.
    let reach = front(out / (BURST * REVENGE_LONG), REVENGE_REACH);
    let spikes = (reach * 26.) as usize / 11 + 1;
    let spike: Vec<f32> = (0..=spikes)
        .map(|n| if n < spikes { rand(&mut seed) } else { 0. })
        .collect();
    let mut gap = 0.;
    for n in 0..spikes * 11 {
        if n % 9 == 0 {
            gap = rand(&mut seed);
        }
        // The ring breaks up as it travels.
        if gap < out * 0.8 {
            continue;
        }
        let (from, to) = (spike[n / 11], spike[(n / 11 + 1) % spikes]);
        let jag = from + (to - from) * (n % 11) as f32 / 11.;
        let way = Vec2::from_angle(n as f32 / (spikes * 11) as f32 * TAU);
        let at = on_floor(way, reach + (2. + 5. * out) * jag);
        let (x, y) = (at.x as i32, at.y as i32);
        pen.dot(x, y + 1, dark, 255);
        pen.dot(x, y, if out < 0.12 { soft } else { deep }, 255);
    }
    if out < 0.6 {
        for n in 0..4 {
            let heading = (n as f32 + rand(&mut seed)) / 4. * TAU;
            let length = 16. + 22. * rand(&mut seed);
            pen.bolt(him, heading, length, &mut seed, 1, [deep, soft, core]);
        }
    }
}

/// One small spark from each side, just before they touch.
fn bar_sparks(pen: &mut Pen, sides: Vec2, now: f32) {
    let [dark, deep, soft, _] = colors().both_blades.bolt;
    let mut seed = redraw(now, 12., 1);
    let (red, blue) = (sides.x * W as f32, (1. - sides.y) * W as f32);
    let length = ((blue - red) * 0.3).clamp(0., 12.);
    for (x, heading) in [(red, 0.5), (blue, PI - 0.5)] {
        if rand(&mut seed) < 0.6 {
            let tones = [dark, deep, soft];
            pen.bolt(Vec2::new(x, 4.), heading, length, &mut seed, 0, tones);
        }
    }
}

/// Experience and Rage, the whole width of the screen. Red grows from the left and
/// blue from the right. Purple breaks out where they met and runs back to that place.
fn bars(pen: &mut Pen, old: &Memory, rage: &Revenge, power: f32, now: f32) {
    let c = colors();
    if old.level_flash > 0. {
        pen.rect(0, 0, W, 1, c.hud.experience_new);
    } else {
        // What he just earned stays light until the line has caught up.
        let [caught_up, earned] = [old.xp, old.earned].map(|part| (part * W as f32).round() as i32);
        pen.rect(0, 0, earned, 1, c.hud.experience_new);
        pen.rect(0, 0, caught_up.min(earned), 1, c.hud.experience);
    }
    let at = |part: f32| (part * W as f32).round() as i32;
    // Four pixels, and one more for a moment after a hit.
    let tall = |swell: f32| 4 + i32::from(swell > 0.3);
    if rage.active {
        let (from, to) = rage.span(power.min((1. - old.burst).powf(0.6)));
        pen.bar(at(from), at(to), tall(old.swell.x), c.both_blades.bar, now);
    } else {
        pen.bar(0, at(old.rage.x), tall(old.swell.x), c.red_blade.bar, now);
        pen.bar(W - at(old.rage.y), W, tall(old.swell.y), c.blue_blade.bar, -now);
    }
}

/// Him, bottom left. No frame, just an ink edge.
fn portrait(pen: &mut Pen, hurt: f32, revenge: bool, now: f32) {
    let jolt = if hurt > 0.5 {
        (now * 40.) as i32 % 3 - 1
    } else {
        0
    };
    let hud = &colors().hud;
    let face = if revenge { pictures::FACE_REVENGE } else { pictures::FACE };
    // The ends of his eyes burn in Revenge.
    let lick = (now * 9.) as i32 % 3;
    let paint = |tone: u8| {
        let tone = usize::from(tone - b'0');
        match (hurt > 0.45, revenge) {
            (true, false) => hud.face_hurt[tone],
            (true, true) => hud.face_hurt[[0, 1, 2, 3, 2, 1, 2, 3][tone]],
            (false, false) => hud.face[tone],
            (false, true) => match (tone, lick) {
                (6, 0) => hud.face_revenge[4],
                (7, 1) => hud.face_revenge[6],
                _ => hud.face_revenge[tone],
            },
        }
    };
    let (left, top) = (5 + jolt, H - 34);
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        pen.stamp(face, left + dx, top + dy, |_| hud.ink);
    }
    pen.stamp(face, left, top, paint);
}

/// His level, on the corner of his head. It hops when he gains one.
fn level_number(pen: &mut Pen, level: i32, flash: f32) {
    let label = level.to_string();
    let hop = (8. * (flash - 0.5).max(0.)).round() as i32;
    pen.text(38 - Pen::width(&label), H - 11 - hop, &label, colors().hud.level);
}

/// Dark while it recharges. The line under it fills, one line for each charge.
fn dash_icon(pen: &mut Pen, dash: &Cooldown, spring: bool, flash: f32) {
    let hud = &colors().hud;
    let (x, y) = (43, H - 19 - (3. * flash).round() as i32);
    let ready = dash.is_ready();
    pen.icon(pictures::DASH, x, y, if ready { hud.white } else { hud.off });
    let filling = if dash.timer.is_finished() {
        1.
    } else {
        dash.timer.fraction()
    };
    // The spare charge of Loose Spring empties first, then the timer refills it.
    let (lines, wide) = if spring { (2, 4) } else { (1, 10) };
    for n in 0..lines {
        let part = match (spring, n, dash.charges()) {
            (false, ..) => filling,
            (_, n, charges) if n < i32::from(charges) => 1.,
            (_, n, charges) if n == i32::from(charges) => filling,
            _ => 0.,
        };
        let left = x + n * 6;
        pen.rect(left - 1, H - 7, wide + 2, 3, hud.ink);
        pen.rect(left, H - 6, wide, 1, hud.off);
        pen.rect(left, H - 6, (wide as f32 * part) as i32, 1, hud.white);
    }
}

/// Next to the dash. The line empties while he is smoke, then fills until he can do it again.
fn smoke_icon(pen: &mut Pen, smoke: &SmokeForm, flash: f32) {
    let hud = &colors().hud;
    let (x, y) = (58, H - 19 - (3. * flash).round() as i32);
    let bright = smoke.on() || smoke.charge() >= 1.;
    pen.icon(pictures::SMOKE, x, y, if bright { hud.white } else { hud.off });
    let part = if smoke.on() {
        smoke.left() / SmokeForm::SECONDS
    } else {
        smoke.charge()
    };
    pen.rect(x - 1, H - 7, 12, 3, hud.ink);
    pen.rect(x, H - 6, 10, 1, hud.off);
    pen.rect(x, H - 6, (10. * part) as i32, 1, hud.white);
}

/// What he stole, as small quiet pictures. Four in a row, so they stay clear
/// of the boss bar in the middle.
fn powers(
    pen: &mut Pen,
    upgrades: impl Iterator<Item = RunUpgrade>,
    items: &[Item],
    newest: Option<RunUpgrade>,
    smokes: bool,
) {
    let left = if smokes { 80 } else { 65 };
    // Smoke has its own place, with its recharge.
    let hud = &colors().hud;
    let shown = upgrades
        .filter(|&power| power != RunUpgrade::SmokeForm)
        .map(|power| {
            let color = if newest == Some(power) { hud.white } else { hud.dim_gold };
            (pictures::power(power), color)
        })
        .chain(items.iter().map(|&item| (pictures::item(item), colors().menus.quiet)));
    for (n, (art, color)) in shown.enumerate() {
        pen.icon(
            art,
            left + n as i32 % 4 * 14,
            H - 19 - n as i32 / 4 * 14,
            color,
        );
    }
}

/// How deep he is: one stone for each floor of this region.
fn depth(pen: &mut Pen, (first, last): (u32, u32), here: u32, done: f32, lit: bool) {
    let hud = &colors().hud;
    let x = W - 11;
    let gap = (250 / last.saturating_sub(first).max(1) as i32).min(22);
    let row = |floor: u32| 34 + (floor - first) as i32 * gap;
    for floor in first..last {
        let share = match floor.cmp(&here) {
            std::cmp::Ordering::Less => 1.,
            std::cmp::Ordering::Equal => done,
            std::cmp::Ordering::Greater => 0.,
        };
        let y = row(floor);
        pen.rect(x - 1, y, 3, gap, hud.ink);
        for dy in (0..gap).step_by(3) {
            pen.dot(x, y + dy, hud.off, 255);
        }
        pen.rect(x, y, 1, (gap as f32 * share) as i32, hud.gold);
    }
    for floor in first..=last {
        let y = row(floor);
        if floor == last {
            // The boss keeps the crown.
            let (left, top) = (x - 4, y - 8);
            for (dx, dy) in [
                (1, 0),
                (-1, 0),
                (0, 1),
                (0, -1),
                (1, 1),
                (-1, 1),
                (1, -1),
                (-1, -1),
            ] {
                pen.stamp(pictures::CROWN, left + dx, top + dy, |_| hud.ink);
            }
            pen.stamp(pictures::CROWN, left, top, |tone| match tone {
                _ if floor == here => hud.white,
                b'#' => hud.gold,
                _ => hud.dim_gold,
            });
            pen.gem(x, y + 4, 4, hud.boss_gem[0], hud.boss_gem[1]);
        } else if floor == here {
            let (light, shade) = if lit {
                (hud.gold, hud.dim_gold)
            } else {
                (hud.here[0], hud.here[1])
            };
            pen.gem(x, y, 4, light, shade);
        } else if floor < here {
            pen.gem(x, y, 2, hud.gold, hud.dim_gold);
        } else {
            pen.hollow_gem(x, y, 2, hud.ahead, hud.off);
        }
        if floor == here {
            let label = floor.to_string();
            pen.text(x - 8 - Pen::width(&label), y - 4, &label, hud.white);
        }
    }
}

struct Pen<'a>(&'a mut [u8]);

impl Pen<'_> {
    fn dot(&mut self, x: i32, y: i32, color: Paint, alpha: u8) {
        if (0..W).contains(&x) && (0..H).contains(&y) {
            let i = ((y * W + x) * 4) as usize;
            let Paint([r, g, b, _]) = color;
            self.0[i..i + 4].copy_from_slice(&[r, g, b, alpha]);
        }
    }

    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: Paint) {
        for j in y..y + h {
            for i in x..x + w {
                self.dot(i, j, color, 255);
            }
        }
    }

    fn stamp(&mut self, art: &Art, x: i32, y: i32, color: impl Fn(u8) -> Paint) {
        for (j, row) in art.iter().enumerate() {
            for (i, pixel) in row.bytes().enumerate() {
                if pixel != b'.' {
                    self.dot(x + i as i32, y + j as i32, color(pixel), 255);
                }
            }
        }
    }

    /// A stamp with an ink edge, so it reads on any floor.
    fn icon(&mut self, art: &Art, x: i32, y: i32, color: Paint) {
        let ink = colors().hud.ink;
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            self.stamp(art, x + dx, y + dy, |_| ink);
        }
        self.stamp(art, x, y, |_| color);
    }

    fn width(text: &str) -> i32 {
        text.chars()
            .map(|c| pictures::glyph(c)[0].len() as i32)
            .sum()
    }

    fn text(&mut self, x: i32, y: i32, text: &str, color: Paint) {
        let ink = colors().hud.ink;
        for edge in [true, false] {
            let mut left = x;
            for letter in text.chars() {
                let art = pictures::glyph(letter);
                if edge {
                    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1)] {
                        self.stamp(art, left + dx, y + dy, |_| ink);
                    }
                } else {
                    self.stamp(art, left, y, |_| color);
                }
                left += art[0].len() as i32;
            }
        }
    }

    /// A text with an ink edge, `y` being the top of a capital.
    fn words(&mut self, letters: &Letters, x: i32, y: i32, text: &str, color: Paint) {
        let ink = colors().hud.ink;
        for (left, top, art) in letters.set(x, y, text) {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                self.stamp(art, left + dx, top + dy, |_| ink);
            }
        }
        for (left, top, art) in letters.set(x, y, text) {
            self.stamp(art, left, top, |_| color);
        }
    }

    fn gem_edge(&mut self, x: i32, y: i32, r: i32) {
        for dy in -r - 1..=r + 1 {
            let edge = r + 1 - dy.abs();
            self.rect(x - edge, y + dy, edge * 2 + 1, 1, colors().hud.ink);
        }
    }

    /// Lit from the left, like a cut stone.
    fn gem(&mut self, x: i32, y: i32, r: i32, light: Paint, shade: Paint) {
        self.gem_edge(x, y, r);
        for dy in -r..=r {
            let half = r - dy.abs();
            self.rect(x - half, y + dy, half + 1, 1, light);
            self.rect(x + 1, y + dy, half, 1, shade);
        }
    }

    fn hollow_gem(&mut self, x: i32, y: i32, r: i32, light: Paint, shade: Paint) {
        self.gem_edge(x, y, r);
        for dy in -r..=r {
            let half = r - dy.abs();
            self.dot(x - half, y + dy, light, 255);
            self.dot(x + half, y + dy, shade, 255);
        }
    }

    /// Ink running in from all four sides, ragged, with a thin wet line on its edge.
    fn ink(&mut self, reach: f32, wet: u8, redraw: u32) {
        let run = |at: i32, step: i32, salt: u32| {
            let (cell, t) = (at / step, (at % step) as f32 / step as f32);
            let t = t * t * (3. - 2. * t);
            grain(cell, salt) * (1. - t) + grain(cell + 1, salt) * t
        };
        let side = |length: i32, salt: u32| -> Vec<i32> {
            (0..length)
                .map(|at| {
                    let slow = run(at, 47, salt);
                    // The small tongues are drawn again and again, like the lines on him.
                    let fast = run(at, 7, salt + 10 + redraw * 16).powi(3);
                    (reach * (0.15 + 0.85 * slow * slow + 1.1 * fast * slow)) as i32
                })
                .collect()
        };
        let (top, bottom) = (side(W, 1), side(W, 2));
        let (left, right) = (side(H, 3), side(H, 4));
        let covered = |x: i32, y: i32| {
            !(0..W).contains(&x)
                || !(0..H).contains(&y)
                || y < top[x as usize]
                || H - 1 - y < bottom[x as usize]
                || x < left[y as usize]
                || W - 1 - x < right[y as usize]
        };
        let most = (reach * 2.1) as i32 + 2;
        let Hud { ink, blood, .. } = colors().hud;
        for y in 0..H {
            for x in 0..W {
                if x.min(W - 1 - x) > most && y.min(H - 1 - y) > most {
                    continue;
                }
                if covered(x, y) {
                    self.dot(x, y, ink, 255);
                } else if covered(x - 1, y)
                    || covered(x + 1, y)
                    || covered(x, y - 1)
                    || covered(x, y + 1)
                {
                    self.dot(x, y, blood, wet);
                }
            }
        }
    }

    /// Flat rows from the first tone to the last. The grain is something you feel
    /// more than you see, the ends that are not on the edge of the picture break up,
    /// and the underside frays into the mist that hangs from it.
    fn bar(&mut self, from: i32, to: i32, tall: i32, tones: [Paint; 4], drift: f32) {
        let end = |x: i32| {
            let left = if from > 0 { x - from } else { W };
            let right = if to < W { to - 1 - x } else { W };
            left.min(right) as f32
        };
        let Hud { ink, white, .. } = colors().hud;
        for y in 0..tall {
            let row = (y * 3 + (tall - 1) / 2) / (tall - 1);
            let shift = strand(drift, 7, y);
            for x in from.max(0)..to.min(W) {
                if end(x) < 26. && dash(x, shift, 5., y + 60) > (end(x) + 3.) / 26. {
                    continue;
                }
                let color = match dash(x, shift, 17., y) {
                    light if y > 0 && light > 0.8 => blend(tones[row as usize], white, 0.08),
                    dark if y > 0 && dark < 0.2 => blend(tones[row as usize], BLACK, 0.12),
                    _ => tones[row as usize],
                };
                self.dot(x, y + 2, color, 255);
            }
        }
        // Dark enough to read as smoke and not as a thicker bar.
        let deep = blend(tones[3], ink, 0.38);
        let soft = blend(deep, tones[2], 0.25);
        for (y, (share, color, alpha)) in [(0.52, deep, 190), (0.30, soft, 125), (0.14, soft, 75)]
            .into_iter()
            .enumerate()
        {
            let y = y as i32;
            let shift = strand(drift, 91, y);
            for x in from.max(0)..to.min(W) {
                if dash(x, shift, 11., y + 30) < share * (end(x) / 30.).min(1.) {
                    self.dot(x, y + 2 + tall, color, alpha);
                }
            }
        }
    }

    /// Lightning from above, down to one point.
    fn strike(&mut self, to: Vec2, fading: bool, [deep, soft]: [Paint; 2], seed: &mut u32) {
        const BENDS: i32 = 6;
        let white = colors().hud.white;
        let from = to - Vec2::new(14. * (rand(seed) - 0.5), 46.);
        let mut at = from;
        for n in 1..=BENDS {
            let bend = if n == BENDS {
                0.
            } else {
                (rand(seed) - 0.5) * 11.
            };
            let next = from.lerp(to, n as f32 / BENDS as f32) + Vec2::X * bend;
            let steps = (next - at).length().ceil() as i32;
            for s in 0..steps {
                let p = at.lerp(next, s as f32 / steps as f32);
                let (x, y) = (p.x as i32, p.y as i32);
                if !fading {
                    self.dot(x + 1, y, deep, 255);
                }
                self.dot(x, y, if fading { soft } else { white }, 255);
            }
            at = next;
        }
    }

    /// Tones: its shadow, its thin end and its hot part.
    fn bolt(
        &mut self,
        mut at: Vec2,
        heading: f32,
        length: f32,
        seed: &mut u32,
        forks: u32,
        tones: [Paint; 3],
    ) {
        let [deep, soft, core] = tones;
        let mut left = length;
        while left > 0. {
            let way = Vec2::from_angle(heading + (rand(seed) - 0.5) * 2.2);
            let step = 4. + rand(seed) * 9.;
            let hot = left > length * 0.45;
            for s in 0..step as i32 {
                let p = at + way * s as f32;
                let (x, y) = (p.x as i32, p.y as i32);
                if hot {
                    self.dot(x + 1, y, deep, 255);
                    self.dot(x, y + 1, deep, 255);
                }
                self.dot(x, y, if hot { core } else { soft }, 255);
            }
            at += way * step;
            left -= step;
            if forks > 0 && rand(seed) < 0.28 {
                let turn = heading + (rand(seed) - 0.5) * 2.4;
                self.bolt(at, turn, left * 0.5, seed, forks - 1, tones);
            }
        }
    }
}

/// How far one row of the bar has drifted. Every row has its own speed.
fn strand(drift: f32, salt: u32, row: i32) -> f32 {
    (drift * 8.).floor() * (0.6 + 0.8 * grain(row, salt)) + 90. * grain(row, salt + 1)
}

/// Zero to one, the same along one short dash of a row.
fn dash(x: i32, shift: f32, long: f32, row: i32) -> f32 {
    grain(((x as f32 + shift) / long).floor() as i32, row as u32 + 1)
}

/// How far to move toward a goal this frame, the same at any frame rate.
pub(super) fn ease(speed: f32, dt: f32) -> f32 {
    1. - (-speed * dt).exp()
}

fn blend(Paint(a): Paint, Paint(b): Paint, t: f32) -> Paint {
    Paint(std::array::from_fn(|i| {
        (a[i] as f32 + (b[i] as f32 - a[i] as f32) * t) as u8
    }))
}

fn rand(seed: &mut u32) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    (*seed >> 8) as f32 / 16_777_216.
}

fn warm(mut seed: u32) -> u32 {
    for _ in 0..9 {
        rand(&mut seed);
    }
    seed
}

/// A seed that stays the same between two drawings.
fn redraw(now: f32, per_second: f32, start: u32) -> u32 {
    warm(
        start
            .wrapping_add(((now * per_second) as u32).wrapping_mul(7919))
            .max(1),
    )
}

fn grain(n: i32, salt: u32) -> f32 {
    let mut seed = (n as u32).wrapping_mul(0x9e37_79b9) ^ salt.wrapping_mul(0x85eb_ca6b) | 1;
    for _ in 0..3 {
        rand(&mut seed);
    }
    rand(&mut seed)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::stats::Blade;

    #[test]
    fn everything_stays_inside_the_picture() {
        let mut data = vec![0; (W * H * 4) as usize];
        let hud = &colors().hud;
        let mut pen = Pen(&mut data);
        pen.rect(-5, -5, W + 10, 6, hud.white);
        pen.text(W - 6, H - 4, "99", hud.white);
        pen.bolt(Vec2::new(2., 2.), 0., 900., &mut 7, 2, [hud.ink; 3]);
        pen.strike(Vec2::new(-4., H as f32 + 9.), false, [hud.ink; 2], &mut 7);
        pen.bar(-20, W + 20, 5, colors().red_blade.bar, -900.);
        pen.bar(300, 300, 4, colors().blue_blade.bar, 0.);
        pen.ink(40., 255, 3);
        depth(&mut pen, (1, 1), 1, 0.5, false);
        depth(&mut pen, (6, 20), 40, 1., true);
        assert_eq!(&data[..4], &[0x14, 0, 0x19, 255]);
    }

    #[test]
    fn each_side_of_rage_follows_its_own_blade() {
        let mut old = Memory::new(&Revenge::default(), 1);
        let mut frame = |red, blue, active| {
            old.advance(1. / 60.);
            old.follow_rage(Vec2::new(red, blue), active, 1. / 60.);
            (old.rage, old.swell, old.burst)
        };
        let (bar, swell, _) = frame(0.5, 0., false);
        assert!(bar.x > 0. && bar.x < 0.5 && bar.y == 0.);
        assert_eq!(swell, Vec2::X);
        for _ in 0..60 {
            frame(0.5, 0.2, false);
        }
        let (bar, swell, burst) = frame(0.5, 0.2, false);
        assert!(bar.abs_diff_eq(Vec2::new(0.5, 0.2), 0.01));
        assert_eq!((swell, burst), (Vec2::ZERO, 0.));
        assert_eq!(frame(0.6, 0.4, true).2, 1.);
    }

    #[test]
    fn red_fills_from_the_left_and_blue_from_the_right() {
        let mut rage = Revenge::default();
        rage.fill(rage.total * 0.5, Blade::Red);
        rage.fill(rage.total * 0.25, Blade::Blue);
        let row = |rage: &Revenge| {
            let mut data = vec![0; (W * H * 4) as usize];
            let old = Memory::new(rage, 1);
            bars(
                &mut Pen(&mut data),
                &old,
                rage,
                rage.amount / rage.total,
                0.,
            );
            let line = (2 * W * 4) as usize;
            data[line..line + (W * 4) as usize]
                .chunks(4)
                .map(|pixel| Paint(pixel.try_into().unwrap()))
                .collect::<Vec<_>>()
        };
        let pixels = row(&rage);
        let (red, blue) = (colors().red_blade.bar[0], colors().blue_blade.bar[0]);
        assert_eq!((pixels[0], pixels[W as usize - 1]), (red, blue));
        // Half of it red, a quarter still open, a quarter blue.
        assert!(pixels[320..480].iter().all(|pixel| pixel.0 == [0; 4]));
        assert_eq!((pixels[290], pixels[510]), (red, blue));
        (rage.active, rage.meet) = (true, 0.5);
        assert_eq!(row(&rage)[320], colors().both_blades.bar[0]);
    }

    #[test]
    fn loose_spring_shows_both_charges() {
        let lit = |dash: &Cooldown| {
            let mut data = vec![0; (W * H * 4) as usize];
            dash_icon(&mut Pen(&mut data), dash, true, 0.);
            let line = ((H - 6) * W) as usize * 4;
            data[line..line + W as usize * 4]
                .chunks(4)
                .filter(|pixel| *pixel == [255; 4])
                .count()
        };
        let mut dash = Cooldown::new(650);
        dash.timer.finish();
        dash.recharge_dash(std::time::Duration::ZERO, true);
        let full = lit(&dash);
        dash.spend_dash(true);
        assert!(lit(&dash) < full);
    }
}
