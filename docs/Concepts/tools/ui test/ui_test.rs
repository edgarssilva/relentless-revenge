//! Gray box HUD for UI 02. Painted by hand on one 640 x 360 image, so its
//! pixels are always the same size as the pixels of the world.
use bevy::{
    asset::RenderAssetUsages,
    image::ImageSampler,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
    window::PrimaryWindow,
};

use super::canvas::PixelCanvas;
use super::plugin::{PixelCanvasQuad, PixelWorldCamera, VIEW_WIDTH};
use crate::{
    floor::FloorResource,
    game_states::ingame::InGameSet,
    helper::Shake,
    map::walkable::PortalProgress,
    player::{combat::PlayerCombat, Player},
    stats::{Cooldown, Health, Level, Progression, Revenge, XP},
    GameState,
};

const W: i32 = 640;
const H: i32 = 360;
const FONT: &[u8] = include_bytes!("../../assets/ui_test/font.bin");
const FACE: &[u8] = include_bytes!("../../assets/ui_test/face.bin");
const INK: u32 = 0x140019;
const DARK: u32 = 0x21182e;
const GRAY: u32 = 0x504057;
const PALE: u32 = 0xd1dfff;
const ICE: u32 = 0x9cb6f4;
const COBALT: u32 = 0x5d7ee0;
const WHITE: u32 = 0xffffff;
pub(crate) const PLACES: [&str; 4] = ["hidden", "over his head when hurt", "in his picture", "bar in the corner"];

pub(crate) const EFFECTS: [&str; 3] = ["border", "no border", "off"];
/// Below this much health the ink closes in.
const LOW: f32 = 0.35;
/// How far the border reaches into the 640x360 picture, in pixels.
const REACH: f32 = 46.;

/// One set of colors for everything on screen. Red stays danger, ice stays Revenge.
pub(crate) struct Hue {
    pub name: &'static str,
    /// Dark, middle, light. Rage moves from the first to the last as it fills.
    rage: [u32; 3],
    hit: u32,
    xp: u32,
    health: [u32; 2],
    floors: [u32; 2],
}
pub(crate) const HUES: [Hue; 5] = [
    Hue { name: "Bone", rage: [0xa2acb0, 0xd5d3bf, 0xffffff], hit: 0x9cb6f4, xp: 0x7d8b98, health: [0xea3b42, 0x541522], floors: [0xffe285, 0xc0a64e] },
    Hue { name: "Blood", rage: [0x9c2633, 0xea3b42, 0xff7770], hit: 0xffffff, xp: 0x7d8b98, health: [0xf4ecf0, 0x504057], floors: [0xd5d3bf, 0x7d8b98] },
    Hue { name: "Violet", rage: [0x523772, 0x8055ad, 0xb989e6], hit: 0xffffff, xp: 0x52af9f, health: [0xea3b42, 0x541522], floors: [0xffe285, 0xc0a64e] },
    Hue { name: "Cold fire", rage: [0x293f7e, 0x5d7ee0, 0x9cb6f4], hit: 0xffffff, xp: 0xc0a64e, health: [0xea3b42, 0x541522], floors: [0xffe285, 0xc0a64e] },
    Hue { name: "Tide", rage: [0x195159, 0x287a78, 0x93dfbf], hit: 0xffffff, xp: 0xc0a64e, health: [0xea3b42, 0x541522], floors: [0xd5d3bf, 0x7d8b98] },
];

#[derive(Resource)]
pub(crate) struct UiTest {
    pub place: usize,
    pub legend: bool,
    pub hue: usize,
    pub soft: usize,
}

/// How hard he was just hit, one to zero. His drawing reads this.
#[derive(Resource, Default)]
pub(crate) struct Struck(pub f32);

#[derive(Component)]
struct Board(Handle<Image>);

pub(super) fn register(app: &mut App) {
    app.insert_resource(UiTest { place: 0, legend: true, hue: 0, soft: 0 })
        .init_resource::<Struck>()
        .add_systems(OnEnter(GameState::InGame), setup)
        .add_systems(
            Update,
            (keys, react, paint)
                .chain()
                .after(InGameSet::Post)
                .run_if(in_state(GameState::InGame)),
        );
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let mut image = Image::new_fill(
        Extent3d { width: W as u32, height: H as u32, depth_or_array_layers: 1 },
        TextureDimension::D2,
        &[0; 4],
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    image.sampler = ImageSampler::nearest();
    let image = images.add(image);
    commands.spawn((
        Board(image.clone()),
        super::cinematic::GameplayHud,
        ImageNode::new(image),
        GlobalZIndex(-1),
        Node { position_type: PositionType::Absolute, ..default() },
    ));
}

fn keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut ui: ResMut<UiTest>,
    mut player: Query<(&mut Health, &mut Revenge), With<Player>>,
) {
    if keys.just_pressed(KeyCode::Digit5) {
        ui.hue = (ui.hue + 1) % HUES.len();
    }
    if keys.just_pressed(KeyCode::Digit0) {
        ui.soft = (ui.soft + 1) % EFFECTS.len();
    }
    if keys.just_pressed(KeyCode::Digit9) {
        ui.legend = !ui.legend;
    }
    let Ok((mut health, mut rage)) = player.single_mut() else { return };
    if keys.just_pressed(KeyCode::Digit7) {
        health.current = if health.current <= health.max / 6 { health.max } else { health.current - health.max / 6 };
    }
    if keys.just_pressed(KeyCode::Digit8) && !rage.active {
        rage.amount = (rage.amount + rage.total * 0.1).min(rage.total);
    }
}

#[derive(Default)]
struct Stop {
    health: u32,
    active: bool,
    left: f32,
    rest: f32,
    speed: f32,
    // The border: what is left of the last hit, how much Revenge, and how soon a new hit may light it again.
    blood: f32,
    frost: f32,
    wait: f32,
}

/// A hit is shown on him: the world stops for a blink, the camera kicks and he flashes.
fn react(
    ui: Res<UiTest>,
    real: Res<Time<Real>>,
    mut clock: ResMut<Time<Virtual>>,
    mut struck: ResMut<Struck>,
    player: Query<(&Health, &Revenge), With<Player>>,
    mut camera: Query<&mut Shake, With<PixelWorldCamera>>,
    canvas: Query<&MeshMaterial2d<PixelCanvas>, With<PixelCanvasQuad>>,
    mut canvases: ResMut<Assets<PixelCanvas>>,
    mut stop: Local<Stop>,
) {
    // The border slaps in at once and takes a second to leave.
    let dt = clock.delta_secs();
    stop.wait -= real.delta_secs();
    stop.blood = (stop.blood - dt).max(0.);
    let power = if ui.soft == 0 { 1. } else { 0. };
    let hurt = (stop.blood * 1.2).min(1.);
    let border = Vec4::new(hurt * hurt.sqrt() * power, stop.frost * power, real.elapsed_secs(), REACH);
    if let Ok(canvas) = canvas.single() {
        // Left alone while nothing shows, so the material is not uploaded every frame.
        if canvases.get(&canvas.0).is_some_and(|c| c.border.xy() != border.xy() || border.x + border.y > 0.) {
            if let Some(mut canvas) = canvases.get_mut(&canvas.0) { canvas.border = border; }
        }
    }
    struck.0 = (struck.0 - clock.delta_secs() / 0.28).max(0.);
    if stop.left > 0. {
        stop.left -= real.delta_secs();
        if stop.left <= 0. { clock.set_relative_speed(stop.speed); }
    }
    stop.rest -= real.delta_secs();
    let Ok((health, rage)) = player.single() else { return };
    let (hit, burst) = (health.current < stop.health, rage.active && !stop.active);
    let lost = stop.health.saturating_sub(health.current);
    (stop.health, stop.active) = (health.current, rage.active);
    // It creeps in just before Revenge, bursts when it starts and stays, lower, until it ends.
    let full = (rage.amount / rage.total).clamp(0., 1.);
    let goal = if rage.active { 0.62 } else { 0.32 * ((full - 0.85) / 0.15).clamp(0., 1.) };
    if burst { (stop.frost, stop.blood) = (1.25, 0.); }
    stop.frost += (goal - stop.frost) * (1. - (-if stop.frost > goal { 3.2 } else { 6. } * dt).exp());
    if stop.frost < 0.01 { stop.frost = 0.; }
    if ui.soft > 1 { return; }
    // A crowd keeps it lit instead of making it flicker.
    if hit && !burst {
        if stop.wait <= 0. { stop.wait = 0.4; stop.blood = 1.; }
        stop.blood = stop.blood.max(0.8);
    }
    if burst { struck.0 = 0.; }
    if hit {
        struck.0 = if rage.active { 0.75 } else { 1. };
        if let Ok(mut shake) = camera.single_mut() { shake.add_damage(60 + lost.min(60), 6); }
    }
    // Never two stops in a row, or a crowd would freeze the game.
    if (hit && stop.rest <= 0. || burst) && stop.left <= 0. && !clock.is_paused() {
        stop.speed = clock.relative_speed();
        stop.left = if burst { 0.12 } else { 0.07 };
        stop.rest = 0.5;
        clock.set_relative_speed(stop.speed * 0.04);
    }
}

#[derive(Default)]
struct Memory {
    flecks: Vec<(Vec2, Vec2, f32, u32)>,
    low: f32,
    thump: f32,
    rage: f32,
    chunk: f32,
    hold: f32,
    bump: f32,
    health: f32,
    trail: f32,
    hurt: f32,
    since_hurt: f32,
    burst: f32,
    active: bool,
    dash_ready: bool,
    dash_y: f32,
    dash_flash: f32,
    floor: u32,
    foes: usize,
    xp: f32,
    level: i32,
    level_flash: f32,
    bits: Vec<(Vec2, Vec2, f32, u32)>,
    seed: u32,
    live: bool,
    stolen: usize,
    stolen_flash: f32,
}

struct Pen<'a>(&'a mut [u8]);

impl Pen<'_> {
    fn dot(&mut self, x: i32, y: i32, color: u32, alpha: u8) {
        if x < 0 || y < 0 || x >= W || y >= H { return; }
        let i = ((y * W + x) * 4) as usize;
        self.0[i..i + 4].copy_from_slice(&[(color >> 16) as u8, (color >> 8) as u8, color as u8, alpha]);
    }
    fn rect(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        for j in y..y + h { for i in x..x + w { self.dot(i, j, color, 255); } }
    }
    fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, color: u32) {
        self.rect(x, y, w, 1, color);
        self.rect(x, y + h - 1, w, 1, color);
        self.rect(x, y, 1, h, color);
        self.rect(x + w - 1, y, 1, h, color);
    }
    fn icon(&mut self, name: &str, x: i32, y: i32, color: u32) {
        let rows = ICONS.iter().find(|(n, _)| *n == name).map_or(&ICONS[0].1, |(_, rows)| rows);
        for (dx, dy, ink) in [(1, 0, INK), (-1, 0, INK), (0, 1, INK), (0, -1, INK), (0, 0, color)] {
            for (j, row) in rows.iter().enumerate() {
                for (i, c) in row.bytes().enumerate() {
                    if c == b'#' { self.dot(x + i as i32 + dx, y + j as i32 + dy, ink, 255); }
                }
            }
        }
    }
    fn width(text: &str) -> i32 {
        text.bytes().map(|c| FONT[(c.clamp(32, 126) - 32) as usize * 193] as i32).sum()
    }
    fn text(&mut self, x: i32, y: i32, text: &str, color: u32) {
        for (dx, dy, ink) in [(1, 0, INK), (-1, 0, INK), (0, 1, INK), (0, -1, INK), (1, 1, INK), (0, 0, color)] {
            let mut left = x;
            for c in text.bytes() {
                let glyph = &FONT[(c.clamp(32, 126) - 32) as usize * 193..][..193];
                for (n, on) in glyph[1..].iter().enumerate() {
                    if *on == 1 { self.dot(left + n as i32 % 12 + dx, y + n as i32 / 12 + dy, ink, 255); }
                }
                left += glyph[0] as i32;
            }
        }
    }
    // Ink running in from all four sides, solid and ragged, with a thin wet line on its edge.
    fn ink(&mut self, reach: f32, wet: u8, redraw: u32) {
        let grain = |n: i32, salt: u32| {
            let mut seed = (n as u32).wrapping_mul(0x9e37_79b9) ^ salt.wrapping_mul(0x85eb_ca6b) | 1;
            for _ in 0..3 { rand(&mut seed); }
            rand(&mut seed)
        };
        let run = |at: i32, step: i32, salt: u32| {
            let (cell, t) = (at.div_euclid(step), at.rem_euclid(step) as f32 / step as f32);
            let t = t * t * (3. - 2. * t);
            grain(cell, salt) * (1. - t) + grain(cell + 1, salt) * t
        };
        let side = |length: i32, salt: u32| -> Vec<i32> {
            (0..length).map(|at| {
                let slow = run(at, 47, salt);
                // The small tongues are drawn again and again, like the lines on him.
                let fast = run(at, 7, salt + 10 + redraw * 16).powi(3);
                (reach * (0.15 + 0.85 * slow * slow + 1.1 * fast * slow)) as i32
            }).collect()
        };
        let (top, bottom, left, right) = (side(W, 1), side(W, 2), side(H, 3), side(H, 4));
        let covered = |x: i32, y: i32| {
            x < 0 || y < 0 || x >= W || y >= H
                || y < top[x as usize] || H - 1 - y < bottom[x as usize]
                || x < left[y as usize] || W - 1 - x < right[y as usize]
        };
        let most = (reach * 2.1) as i32 + 2;
        for y in 0..H {
            for x in 0..W {
                if x.min(W - 1 - x) > most && y.min(H - 1 - y) > most { continue; }
                if covered(x, y) { self.dot(x, y, INK, 255); }
                else if covered(x - 1, y) || covered(x + 1, y) || covered(x, y - 1) || covered(x, y + 1) { self.dot(x, y, 0xea283a, wet); }
            }
        }
    }
    fn bolt(&mut self, mut at: Vec2, heading: f32, length: f32, seed: &mut u32, forks: u32) {
        let mut left = length;
        while left > 0. {
            let turn = heading + (rand(seed) - 0.5) * 2.2;
            let step = 4. + rand(seed) * 9.;
            for s in 0..step as i32 {
                let p = at + Vec2::from_angle(turn) * s as f32;
                let hot = left > length * 0.45;
                let (x, y) = (p.x as i32, p.y as i32);
                if hot { self.dot(x + 1, y, COBALT, 255); self.dot(x, y + 1, COBALT, 255); }
                self.dot(x, y, if hot { WHITE } else { ICE }, 255);
            }
            at += Vec2::from_angle(turn) * step;
            left -= step;
            if forks > 0 && rand(seed) < 0.28 {
                self.bolt(at, heading + (rand(seed) - 0.5) * 2.4, left * 0.5, seed, forks - 1);
            }
        }
    }
}

const ICONS: [(&str, [&str; 10]); 14] = [
    ("Dash", ["#...#.....", ".#...#....", "..#...#...", "...#...#..", "....#...#.", "....#...#.", "...#...#..", "..#...#...", ".#...#....", "#...#....."]),
    ("FlipFinisher", ["...####...", "..#....#..", ".#......#.", ".#......#.", "........#.", ".#......#.", "###....#..", ".#...##...", "..###.....", ".........."]),
    ("DamagingDash", [".......###", "......####", ".....####.", "#...####..", ".#.####...", "..####....", "#..##.....", ".#..#.....", "..#..#....", "...#..#..."]),
    ("ChainHook", ["##........", "##........", "..#.......", "...#......", "....#..#..", "....#...#.", "....#...##", "....#...##", ".....#.##.", "......##.."]),
    ("LongBlades", ["........##", ".......###", "......###.", ".....###..", "....###...", ".#.###....", "..###.....", "..##......", ".#..#.....", "#........."]),
    ("QuickHands", [".#..#..#..", ".#..#..#..", ".#..#..#..", "..#..#..#.", "..#..#..#.", "..#..#..#.", "...#..#..#", "...#..#..#", "...#..#..#", ".........."]),
    ("BloodPrice", ["....#.....", "....##....", "...###....", "...####...", "..######..", ".#######..", ".########.", ".##.#####.", "..######..", "...####..."]),
    ("Ambush", ["..........", "..######..", ".#......#.", "#...##...#", "#..####..#", "#..####..#", "#...##...#", ".#......#.", "..######..", ".........."]),
    ("Cleave", ["...#####..", ".....####.", ".......###", "........##", "........##", "........##", ".......###", ".....####.", "...#####..", ".........."]),
    ("Backblast", ["#...##...#", ".#..##..#.", "..#....#..", "...####...", "##.####.##", "##.####.##", "...####...", "..#....#..", ".#..##..#.", "#...##...#"]),
    ("SplitBell", ["...#..#...", "..##..##..", ".###...##.", "####..####", "###..#####", "####..####", "#####..###", ".##...###.", "..##..##..", "...#..#..."]),
    ("LooseSpring", ["..######..", ".#........", "..#####...", ".......#..", "..#####...", ".#........", "..#####...", ".......#..", "..######..", ".........."]),
    ("EchoingSteel", [".#..#...#.", "#..#...#.#", "#..#..#..#", "#..#..#..#", "#..#..#..#", "#..#..#..#", "#..#..#..#", "#..#...#.#", ".#..#...#.", ".........."]),
    ("HeavyLanding", ["....##....", "....##....", "....##....", ".#########", "..######..", "...####...", "....##....", "..........", "##.####.##", "#..#..#..#"]),
];

fn mix(a: u32, b: u32, t: f32) -> u32 {
    // Stepped, so the bar stays pixel art and not a smooth gradient.
    let t = (t.clamp(0., 1.) * 5.).round() / 5.;
    let part = |shift: u32| {
        let (a, b) = ((a >> shift & 255) as f32, (b >> shift & 255) as f32);
        ((a + (b - a) * t) as u32) << shift
    };
    part(16) | part(8) | part(0)
}

fn rand(seed: &mut u32) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    (*seed >> 8) as f32 / 16_777_216.
}

fn paint(
    ui: Res<UiTest>,
    time: Res<Time>,
    floor: Res<FloorResource>,
    portal: Res<PortalProgress>,
    player: Query<(&Health, &Revenge, &Level, &XP, &Progression, &Cooldown, &PlayerCombat, &Transform), With<Player>>,
    window: Query<&Window, With<PrimaryWindow>>,
    camera: Query<(&Transform, &Shake), With<PixelWorldCamera>>,
    canvas: Query<&Transform, With<PixelCanvasQuad>>,
    mut board: Query<(&Board, &mut Node)>,
    mut images: ResMut<Assets<Image>>,
    mut old: Local<Memory>,
) {
    let (Ok((board, mut node)), Ok(window), Ok(canvas), Ok((camera, shake))) =
        (board.single_mut(), window.single(), canvas.single(), camera.single())
    else { return };
    let corner = (window.size() - canvas.scale.xy()) * 0.5 + canvas.translation.xy() * Vec2::new(1., -1.);
    (node.left, node.top) = (px(corner.x), px(corner.y));
    (node.width, node.height) = (px(canvas.scale.x), px(canvas.scale.y));

    let Some(mut image) = images.get_mut(&board.0) else { return };
    let Some(data) = image.data.as_mut() else { return };
    data.fill(0);
    if ui.place == 9 { return; }
    let mut pen = Pen(data);
    let Ok((health, rage, level, xp, progression, dash, combat, body)) = player.single() else { return };
    let (dt, now) = (time.delta_secs(), time.elapsed_secs());
    let old = &mut *old;
    let hue = &HUES[ui.hue];
    let on_him = ui.soft < 2;
    // Where a point in the world lands on this picture.
    let place = |point: Vec3| {
        let view = camera.rotation.inverse() * (point - camera.translation);
        (view.xy() - shake.offset()) * Vec2::new(1., -1.) * W as f32 / VIEW_WIDTH + Vec2::new(320., 180.)
    };
    let him = place(body.translation + Vec3::Z * 8.);
    let life = health.current as f32 / health.max.max(1) as f32;
    let power = (rage.amount / rage.total).clamp(0., 1.);
    if !old.live {
        *old = Memory { health: life, trail: life, rage: power, chunk: power, since_hurt: 9., level: level.level, dash_ready: true, seed: 77, live: true, ..default() };
    }

    // What just changed.
    if life < old.health - 0.001 {
        old.hurt = (0.35 + (old.health - life) * 5.).min(1.);
        old.since_hurt = 0.;
        if on_him {
            for n in 0..16 {
                let (a, b, c) = (rand(&mut old.seed), rand(&mut old.seed), rand(&mut old.seed));
                let way = Vec2::from_angle((n as f32 + a) / 16. * std::f32::consts::TAU);
                old.flecks.push((him + way * 6., way * Vec2::new(1., 0.7) * (60. + 120. * b) - Vec2::Y * 40., 0.25 + 0.25 * c, [INK, 0xea283a, 0xea283a, WHITE][n % 4]));
            }
        }
    }
    old.health = life;
    old.since_hurt += dt;
    old.hurt = (old.hurt - dt * 3.2).max(0.);
    if old.since_hurt > 0.35 { old.trail += (life - old.trail) * (1. - (-9. * dt).exp()); }
    if life > old.trail { old.trail = life; }
    if power > old.chunk + 0.004 && !rage.active {
        old.hold = 0.16;
        old.bump = 1.;
        for _ in 0..3 + (90. * (power - old.chunk)) as i32 {
            let (a, b) = (rand(&mut old.seed), rand(&mut old.seed));
            let at = Vec2::new(power * W as f32 - a * 6., 7.);
            old.bits.push((at, Vec2::new(-10. + 70. * (b - 0.3), 25. + 60. * a), 0.35 + 0.3 * b, if a > 0.5 { WHITE } else { hue.hit }));
        }
    }
    old.chunk = power;
    old.hold -= dt;
    if old.hold <= 0. || rage.active || old.rage > power { old.rage += (power - old.rage) * (1. - (-22. * dt).exp()); }
    old.bump = (old.bump - dt * 7.).max(0.);
    if rage.active && !old.active { old.burst = 1.; }
    old.active = rage.active;
    old.burst = (old.burst - dt * 2.6).max(0.);
    if level.level > old.level { old.level_flash = 1.; }
    old.level = level.level;
    old.level_flash = (old.level_flash - dt * 1.2).max(0.);

    // Almost dead. Two thumps per beat, faster the closer he is.
    let need = (1. - life / LOW).clamp(0., 1.);
    let beat = (now * (1.1 + 0.4 * need)).fract();
    let thump = (-beat * 7.).exp() + 0.6 * (-(beat - 0.22).max(0.) * 9.).exp() * f32::from(beat > 0.22);
    // The ink rushes in, swings a little too far, then stays.
    old.low = if life < LOW { old.low + dt } else { 0. };
    if on_him && life < LOW {
        let rush = 1. - (-old.low * 9.).exp() * (old.low * 14.).cos();
        pen.ink((17. + 15. * need) * rush, (50. + 205. * thump.min(1.)) as u8, (now * 5.) as u32);
        if thump > 0.9 && old.thump <= 0.9 {
            for _ in 0..3 {
                let (a, b) = (rand(&mut old.seed), rand(&mut old.seed));
                old.flecks.push((him + Vec2::new(a * 12. - 6., b * 8.), Vec2::new(a * 10. - 5., 10.), 0.5, 0xea283a));
            }
        }
        old.thump = thump;
    }
    old.flecks.retain_mut(|(at, speed, left, _)| {
        speed.y += 260. * dt;
        *at += *speed * dt;
        *left -= dt;
        *left > 0.
    });
    for (at, _, left, color) in &old.flecks {
        let size = if *left > 0.22 { 3 } else if *left > 0.1 { 2 } else { 1 };
        pen.rect(at.x as i32, at.y as i32, size, size, *color);
    }
    // Revenge breaks out of him: a ring along the floor, then a few bolts.
    if on_him && old.burst > 0. {
        let out = 1. - old.burst;
        let reach = 6. + 52. * (1. - (1. - out).powi(2));
        let mut seed = 5 + (now * 30.) as u32 * 7919;
        for _ in 0..9 { rand(&mut seed); }
        let steps = (reach * 26.) as i32 / 11 * 11 + 11;
        // Jagged, like a bolt bent into a circle.
        let spikes: Vec<f32> = (0..steps / 11).map(|_| rand(&mut seed)).collect();
        let spike = |n: i32| spikes[n as usize % spikes.len()];
        let mut wide = 0.;
        for n in 0..steps {
            if n % 9 == 0 { wide = rand(&mut seed); }
            // The ring breaks up as it travels.
            if wide < out * 0.8 { continue; }
            let way = Vec2::from_angle(n as f32 / steps as f32 * std::f32::consts::TAU);
            let at = place(body.translation + (way * (reach + (2. + 5. * out) * (spike(n / 11) + (spike(n / 11 + 1) - spike(n / 11)) * (n % 11) as f32 / 11.))).extend(1.));
            let thick = if out < 0.35 { 3 } else if out < 0.7 { 2 } else { 1 };
            pen.rect(at.x as i32, at.y as i32 + thick, thick, 1, COBALT);
            pen.rect(at.x as i32, at.y as i32, thick, thick, if out < 0.3 { WHITE } else { ICE });
        }
        if out < 0.6 {
            for n in 0..7 {
                let heading = (n as f32 + rand(&mut seed)) / 7. * std::f32::consts::TAU;
                pen.bolt(him, heading, 26. + 40. * rand(&mut seed), &mut seed, 2);
            }
        }
    }
    let close = ((power - 0.85) / 0.15).clamp(0., 1.);
    if (rage.active || close > 0.) && ui.soft != 2 {
        let mut seed = 1 + (now * 12.) as u32 * 7919;
        for _ in 0..9 { rand(&mut seed); }
        let count = if rage.active { 1 + (6. * old.burst) as i32 } else { 1 + (2.5 * close) as i32 };
        for _ in 0..count {
            if rand(&mut seed) > if rage.active { 0.3 + 0.6 * old.burst } else { 0.2 + 0.4 * close } { continue; }
            let along = rand(&mut seed);
            let length = 7. + 20. * if rage.active { 0.3 + old.burst } else { close } * (0.4 + 0.6 * rand(&mut seed));
            // Out of the tip of the bar.
            let (at, heading) = (Vec2::new((power * W as f32 - 90. * along * along).max(4.), 7.), std::f32::consts::FRAC_PI_2);
            pen.bolt(at, heading, length, &mut seed, 1);
        }
    }
    if let Ok(path) = std::env::var("COVER") {
        let part = pen.0.chunks(4).map(|c| c[3] as f32 / 255.).sum::<f32>() / (W * H) as f32;
        use std::io::Write;
        if let Ok(mut f) = std::fs::OpenOptions::new().append(true).create(true).open(path) { let _ = writeln!(f, "{part:.4}"); }
    }

    // Experience and rage, the whole width of the screen.
    let start = if level.level > 1 { progression.xp_to_level_up(level.level - 1) } else { 0 };
    let need = progression.xp_to_level_up(level.level).saturating_sub(start).max(1);
    let earned = xp.amount.saturating_sub(start) as f32 / need as f32;
    old.xp = if earned < old.xp { earned } else { old.xp + (earned - old.xp) * (1. - (-14. * dt).exp()) };
    for x in 0..W { pen.dot(x, 0, INK, 170); }
    pen.rect(0, 0, (old.xp * W as f32).round() as i32, 1, hue.xp);
    if old.level_flash > 0. { pen.rect(0, 0, W, 1, WHITE); }
    // Three pixels at rest. A hit makes it swell, then it settles.
    let tall = 3 + (4. * old.bump).ceil() as i32;
    for y in 1..tall + 3 { for x in 0..W { pen.dot(x, y, INK, 170); } }
    let (full, new) = ((old.rage * W as f32).round() as i32, (power * W as f32).round() as i32);
    let pulse = close * (0.5 + 0.5 * (now * (7. + 7. * close)).sin());
    for x in 0..full {
        let at = x as f32 / W as f32;
        let color = if rage.active { ICE } else if at < 0.5 { mix(hue.rage[0], hue.rage[1], at * 2.) } else { mix(hue.rage[1], hue.rage[2], at * 2. - 1.) };
        let color = mix(color, if rage.active { WHITE } else { PALE }, if rage.active { 0.4 + 0.6 * old.burst } else { pulse });
        pen.rect(x, 2, 1, tall, color);
    }
    if new > full && !rage.active { pen.rect(full, 2, new - full, tall, hue.hit); }
    if full > 1 { pen.rect(full.max(new) - 1, 2, 2, tall, WHITE); }
    old.bits.retain_mut(|(at, speed, left, _)| {
        speed.y += 160. * dt;
        *at += *speed * dt;
        *left -= dt;
        *left > 0.
    });
    for (at, _, left, color) in &old.bits {
        let size = if *left > 0.25 { 2 } else { 1 };
        pen.rect(at.x as i32, at.y as i32, size, size, *color);
    }
    let label = format!("LV {}", level.level);
    pen.text(W - 4 - Pen::width(&label), 6, &label, if old.level_flash > 0. { WHITE } else { hue.xp });

    // Him, bottom left. No frame, just an ink edge.
    let (left, top) = (5, H - 34);
    let jolt = if old.hurt > 0.5 { (now * 40.) as i32 % 3 - 1 } else { 0 };
    for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
        for (n, cell) in FACE.chunks(2).enumerate() {
            if cell[1] == 1 { pen.dot(left + n as i32 % 30 + dx + jolt, top + n as i32 / 30 + dy, INK, 255); }
        }
    }
    let red = (30. * (1. - life)).round() as i32;
    for (n, cell) in FACE.chunks(2).enumerate() {
        let (x, y) = (n as i32 % 30, n as i32 / 30);
        if cell[1] == 0 { continue; }
        let tones = if ui.place == 2 && y >= 30 - red { [0x35081a, 0x9c2633, 0xea3b42, 0xff7770] }
            else if old.hurt > 0.45 { [INK, 0x9c2633, 0xff7770, WHITE] }
            else if rage.active { [0x202c59, 0x3f5cb3, ICE, WHITE] }
            else { [INK, 0x504057, 0x8a7a92, 0xf4ecf0] };
        pen.dot(left + x + jolt, top + y, tones[cell[0] as usize], 255);
    }

    // The dash goes dark when used. The line under it fills, then it pops back.
    let ready = dash.is_ready();
    if ready && !old.dash_ready { old.dash_flash = 1.; }
    old.dash_ready = ready;
    old.dash_flash = (old.dash_flash - dt * 5.).max(0.);
    let (x, y) = (left + 38, H - 19);
    pen.icon("Dash", x, y - (3. * old.dash_flash).round() as i32, if ready { WHITE } else { GRAY });
    pen.rect(x - 1, y + 12, 12, 3, INK);
    pen.rect(x, y + 13, 10, 1, GRAY);
    pen.rect(x, y + 13, if ready { 10 } else { (10. * dash.timer.fraction()) as i32 }, 1, WHITE);

    // What he stole, as small quiet pictures.
    if combat.upgrades.len() > old.stolen { old.stolen_flash = 1.; }
    old.stolen = combat.upgrades.len();
    old.stolen_flash = (old.stolen_flash - dt * 0.7).max(0.);
    for (n, upgrade) in combat.upgrades.iter().enumerate() {
        let (col, row) = (n as i32 % 7, n as i32 / 7);
        let new = n + 1 == combat.upgrades.len() && old.stolen_flash > 0.;
        pen.icon(&format!("{upgrade:?}"), x + 22 + col * 14, y - row * 14, if new { WHITE } else { hue.floors[1] });
    }

    // Health, unless it is hidden or in the picture.
    let bar = |pen: &mut Pen, x: i32, y: i32, w: i32, h: i32| {
        pen.rect(x - 1, y - 1, w + 2, h + 2, INK);
        pen.rect(x, y, w, h, hue.health[1]);
        pen.rect(x, y, (old.trail * w as f32).round() as i32, h, WHITE);
        let now = (life * w as f32).ceil() as i32;
        pen.rect(x, y, now, h, hue.health[0]);
    };
    match ui.place {
        1 if old.since_hurt < 1.8 || life < LOW => {
            let at = place(body.translation + Vec3::Z * 14.);
            bar(&mut pen, at.x as i32 - 14, at.y as i32 - 3 + jolt, 28, 2);
        }
        3 => bar(&mut pen, left, top - 7, 72, 3),
        _ => {}
    }

    // How deep he is: one mark per floor of this region.
    if let Some(domain) = &floor.domain {
        if floor.floor != old.floor { (old.floor, old.foes) = (floor.floor, 0); }
        old.foes = old.foes.max(floor.enemies.len());
        let done = if old.foes == 0 { 0. } else { 1. - floor.enemies.len() as f32 / old.foes as f32 };
        let (first, last) = domain.floors;
        let x = W - 11;
        let gap = (250 / (last - first).max(1) as i32).min(22);
        let [gold, dim] = hue.floors;
        let gem = |pen: &mut Pen, y: i32, r: i32, light: u32, shade: u32, hollow: bool| {
            for dy in -r - 1..=r + 1 {
                let edge = r + 1 - dy.abs();
                pen.rect(x - edge, y + dy, edge * 2 + 1, 1, INK);
                let inner = r - dy.abs();
                if inner < 0 { continue; }
                if hollow {
                    pen.dot(x - inner, y + dy, light, 255);
                    pen.dot(x + inner, y + dy, shade, 255);
                } else {
                    // Lit from the left, like a cut stone.
                    pen.rect(x - inner, y + dy, inner + 1, 1, light);
                    pen.rect(x + 1, y + dy, inner, 1, shade);
                }
            }
        };
        for f in first..last {
            let y = 34 + (f - first) as i32 * gap;
            let share = if f < floor.floor { 1. } else if f == floor.floor { done } else { 0. };
            pen.rect(x - 1, y, 3, gap, INK);
            for dy in (0..gap).step_by(3) { pen.dot(x, y + dy, GRAY, 255); }
            pen.rect(x, y, 1, (gap as f32 * share) as i32, gold);
        }
        for f in first..=last {
            let y = 34 + (f - first) as i32 * gap;
            let here = f == floor.floor;
            if f == last {
                // The boss keeps the crown.
                let crown = ["#...#...#", "#...#...#", "##.###.##", "#########", "#########"];
                for ink in [true, false] {
                    for (j, row) in crown.iter().enumerate() {
                        for (i, c) in row.bytes().enumerate() {
                            if c != b'#' { continue; }
                            let (cx, cy) = (x - 4 + i as i32, y - 8 + j as i32);
                            if ink { pen.rect(cx - 1, cy - 1, 3, 3, INK); }
                            else { pen.dot(cx, cy, if here { WHITE } else if i > 4 || j == 4 { dim } else { gold }, 255); }
                        }
                    }
                }
                gem(&mut pen, y + 4, 4, 0xea3b42, 0x9c2633, false);
            } else if here {
                let lit = portal.is_open() && (now * 4.) as i32 % 2 == 0;
                gem(&mut pen, y, 4, if lit { gold } else { WHITE }, if lit { dim } else { 0xa2acb0 }, false);
            } else if f < floor.floor {
                gem(&mut pen, y, 2, gold, dim, false);
            } else {
                gem(&mut pen, y, 2, 0x8a7a92, GRAY, true);
            }
            if here {
                let label = format!("{f}");
                pen.text(x - 8 - Pen::width(&label), y - 8, &label, WHITE);
            }
        }
    }

    if ui.legend {
        let line = format!("5 colors: {}   7 get hurt   8 rage   9 hide this   0 effects: {}", hue.name, EFFECTS[ui.soft]);
        pen.text(320 - Pen::width(&line) / 2, H - 36, &line, PALE);
    }
}
