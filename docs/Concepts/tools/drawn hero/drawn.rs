//! Prototype: the hero as a few ink drawings on a card that faces the camera.
//! The game's own timers pick the drawing. Code adds breath, bounce and stretch,
//! and the shader lets the cloak sway and the ink lines jitter.
use bevy::{
    asset::embedded_asset,
    camera::visibility::{NoFrustumCulling, RenderLayers},
    image::{ImageLoaderSettings, ImageSampler},
    light::{NotShadowCaster, NotShadowReceiver},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
};

use crate::{
    attack::{AttackPhase, ChargePhase, RecoverPhase},
    controller::Controlled,
    layers::world_z,
    movement::{direction::Direction, easing::EaseTo},
    player::{Player, PlayerVisual},
    state::State,
    stats::{MovementSpeed, Revenge},
};

use super::{
    hero::{HeroCamera, HERO_LAYER},
    plugin::VIEW_WIDTH,
};

const COLUMNS: u32 = 8;
const ROWS: u32 = 5;
/// Atlas pixels in one cell, where the ground point sits in it, and how many
/// atlas pixels make one pixel of a 2560 wide screen.
const CELL: f32 = 512.0;
const FOOT: Vec2 = Vec2::new(182.0, 440.0);
/// Where his hips sit in a cell. Below this line the legs bend, above it he moves whole.
const HIP: f32 = 292.0;
const DENSITY: f32 = 1.5;
const GHOSTS: usize = 4;
/// How long he stays frozen in the end pose of a dash if nothing else is pressed.
const HOLD: f32 = 0.70;
/// How long he hangs on his blades after the last swing if nothing else is pressed.
const SPENT: f32 = 0.55;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Cel {
    Idle,
    RunA,
    RunB,
    RunC,
    RunD,
    Dash,
    WindOne,
    HitOne,
    HitTwo,
    WindThree,
    HitThree,
    Flip,
    Land,
    Kneel,
    Ready,
    Spent,
    WindTwo,
    Through,
}

const DRAWINGS: u32 = 18;

#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Drawing {
    // Column, row, mirrored, seconds.
    #[uniform(0)]
    cell: Vec4,
    // Cloak sway in atlas pixels, how fast it flaps, ghost, power.
    #[uniform(0)]
    motion: Vec4,
    // Hip line, knee bend, chest heave, forward lean, all in atlas pixels.
    #[uniform(0)]
    body: Vec4,
    #[texture(1)]
    #[sampler(2)]
    sheet: Handle<Image>,
}

impl Material for Drawing {
    fn fragment_shader() -> ShaderRef {
        "embedded://rrdrawnhero/rendering/shaders/drawn.wesl".into()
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

/// The brush stroke he leaves when he is too fast to see.
#[derive(Asset, TypePath, AsBindGroup, Clone)]
struct Streak {
    // Length over width, seconds since he arrived, power, seed.
    #[uniform(0)]
    stroke: Vec4,
}

impl Material for Streak {
    fn fragment_shader() -> ShaderRef {
        "embedded://rrdrawnhero/rendering/shaders/streak.wesl".into()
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

#[derive(Component)]
struct Stroke;

/// Zero is him. The others are the trail of a dash.
#[derive(Component)]
struct Card(usize);

#[derive(Default)]
struct Motion {
    mirrored: bool,
    back: bool,
    cel: Option<Cel>,
    since: f32,
    stride: f32,
    drawn: Vec3,
    trail: [(Vec3, Vec4, f32); GHOSTS],
    next_ghost: usize,
    ghost_wait: f32,
    dash_from: Vec3,
    vanished: bool,
    /// Seconds since he became visible again, large when long ago.
    arrived: f32,
    /// Seconds since his last swing ended, large when long ago.
    swung: f32,
    /// Which swing of the combo it was. Only the big ones bring him to his knee.
    swing: usize,
    /// How out of breath he is, zero to one, and where he is in the breath.
    strain: f32,
    breath: f32,
}

pub(super) fn register(app: &mut App) {
    embedded_asset!(app, "shaders/drawn.wesl");
    embedded_asset!(app, "shaders/streak.wesl");
    app.add_plugins((MaterialPlugin::<Drawing>::default(), MaterialPlugin::<Streak>::default()))
        .add_systems(Startup, spawn)
        .add_systems(Update, fling)
        .add_systems(PostUpdate, draw.after(TransformSystems::Propagate));
}

fn spawn(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<Drawing>>,
    mut strokes: ResMut<Assets<Streak>>,
) {
    let sheet = assets
        .load_builder()
        .with_settings(|settings: &mut ImageLoaderSettings| {
            settings.is_srgb = false;
            settings.sampler = ImageSampler::linear();
        })
        .load("drawn/hero.png");
    let mesh = meshes.add(Rectangle::new(1.0, 1.0));
    commands.spawn((
        Stroke,
        Mesh3d(mesh.clone()),
        MeshMaterial3d(strokes.add(Streak { stroke: Vec4::ZERO })),
        Transform::default(),
        Visibility::Hidden,
        RenderLayers::layer(HERO_LAYER),
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
    ));
    for n in 0..=GHOSTS {
        commands.spawn((
            Card(n),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(materials.add(Drawing {
                cell: Vec4::ZERO,
                motion: Vec4::ZERO,
                body: Vec4::ZERO,
                sheet: sheet.clone(),
            })),
            Transform::default(),
            Visibility::Hidden,
            RenderLayers::layer(HERO_LAYER),
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
}

/// Lungs over one breath: full at a third, empty at the end.
fn gasp(t: f32) -> f32 {
    let x = if t < 0.34 { t / 0.34 } else { 1.0 - (t - 0.34) / 0.66 };
    x * x * (3.0 - 2.0 * x)
}

/// One heavy step: falls onto the foot fast, pushes up slowly.
fn step(t: f32) -> f32 {
    if t < 0.3 { t / 0.3 } else { 1.0 - ((t - 0.3) / 0.7).powf(1.6) }
}

/// Settles from `from` to one with a small overshoot, like a cloth snapping still.
fn settle(from: f32, seconds: f32) -> f32 {
    1.0 + (from - 1.0) * (-seconds * 22.0).exp() * (seconds * 30.0).cos()
}

/// The finisher throws him forward. The hit still lands when the game says so.
fn fling(
    mut commands: Commands,
    players: Query<(Entity, &Transform, &ChargePhase), (With<Player>, Added<ChargePhase>)>,
) {
    for (player, at, charge) in &players {
        if matches!(charge.step.pattern, crate::player::combat::StrikePattern::Flip { .. }) {
            commands.entity(player).insert(EaseTo::new(
                at.translation.truncate() + charge.forward * 20.0,
                crate::movement::easing::EaseFunction::EaseInOutQuad,
                charge.step.windup,
            ));
        }
    }
}

fn sheet_cell(cel: Cel, back: bool, mirrored: bool) -> Vec4 {
    let index = cel as u32 + if back { DRAWINGS } else { 0 };
    Vec4::new((index % COLUMNS) as f32, (index / COLUMNS) as f32, f32::from(mirrored), 0.0)
}

fn draw(
    time: Res<Time>,
    portal: Option<Res<crate::map::walkable::PortalProgress>>,
    players: Query<
        (
            &Direction,
            &State,
            &Controlled,
            Option<&MovementSpeed>,
            Option<&Revenge>,
            Option<&EaseTo>,
            Option<&ChargePhase>,
            Option<&AttackPhase>,
            Option<&RecoverPhase>,
        ),
        With<Player>,
    >,
    mut visuals: Query<(&ChildOf, &mut PlayerVisual, &GlobalTransform), (Without<Card>, Without<Stroke>)>,
    lens: Query<&Transform, (With<HeroCamera>, Without<Card>, Without<Stroke>)>,
    mut cards: Query<
        (&Card, &mut Transform, &mut GlobalTransform, &mut Visibility, &MeshMaterial3d<Drawing>),
        (Without<HeroCamera>, Without<Stroke>),
    >,
    mut stroke: Query<(&mut Transform, &mut GlobalTransform, &mut Visibility, &MeshMaterial3d<Streak>), (With<Stroke>, Without<HeroCamera>, Without<PlayerVisual>)>,
    mut strokes: ResMut<Assets<Streak>>,
    mut materials: ResMut<Assets<Drawing>>,
    mut motion: Local<Motion>,
) {
    let (Ok((parent, mut visual, placed)), Ok(lens)) = (visuals.single_mut(), lens.single()) else {
        for (_, _, _, mut shown, _) in &mut cards {
            *shown = Visibility::Hidden;
        }
        return;
    };
    let Ok((&direction, &state, controlled, speed, revenge, ease, charge, active, recover)) =
        players.get(parent.parent())
    else {
        return;
    };
    let dt = time.delta_secs();
    let now = time.elapsed_secs();
    let (right, up) = (lens.rotation * Vec3::X, lens.rotation * Vec3::Y);
    let motion = &mut *motion;

    let heading = match state {
        State::Dashing => ease.and_then(|e| (e.position - e.start?).try_normalize()),
        _ => charge.map(|phase| phase.forward),
    }
    .unwrap_or_else(|| controlled.facing(direction));
    // During a cut keep the side it started with.
    if charge.is_some() || !matches!(state, State::Attacking(_)) {
        let across = heading.dot(right.truncate());
        let away = heading.dot(up.truncate());
        if across.abs() > 0.2 {
            // Every drawing faces the left edge of its page.
            motion.mirrored = across > 0.0;
        }
        motion.back = away > 0.15;
    }

    let pace = speed.map_or(1.0, |s| s.speed as f32 / 36.0) * revenge.map_or(1.0, Revenge::multiplier);
    let hold = portal.as_ref().map_or(0., |p| p.fraction());
    let charging = charge.map_or(1.0, |phase| phase.timer.fraction());

    let (mut scale, mut lift, mut turn, mut sway) = (Vec2::ONE, 0.0, 0.0, 4.0);
    let (mut body, mut slide) = (Vec4::new(HIP, 0.0, 0.0, 0.0), 0.0);
    // How fast the cape flaps. Only running has real wind in it.
    let flap = if state == State::Walking { 17.0 } else { 9.0 };
    motion.arrived += dt;
    motion.swung = if matches!(state, State::Attacking(_)) { 0.0 } else { motion.swung + dt };
    if !matches!(state, State::Idle | State::Walking) {
        motion.swung = motion.swung.min(if state == State::Dashing { 9.0 } else { 0.0 });
    }
    if let State::Attacking(n) = state {
        motion.swing = n as usize;
        // A swing cuts the end pose short.
        motion.arrived = 9.0;
    }
    let work = match state {
        State::Attacking(_) | State::Dashing => 0.55,
        State::Walking => 0.12,
        _ => -0.16,
    };
    motion.strain = (motion.strain + work * dt).clamp(0.0, 1.0);
    let cel = if let Some((frame, falling)) = visual.dive.take() {
        sway = 14.0;
        if falling || frame < 40.0 { Cel::Land } else { Cel::Idle }
    } else {
        match state {
            State::Idle | State::Walking if hold > 0. => Cel::Kneel,
            State::Walking => {
                motion.stride = (motion.stride + dt * 8.2 * pace.sqrt().clamp(0.7, 1.4)) % 4.0;
                motion.arrived = 9.0;
                motion.swung = 9.0;
                sway = 13.0;
                [Cel::RunA, Cel::RunB, Cel::RunC, Cel::RunD][motion.stride as usize]
            }
            State::Dashing => {
                // Same thirds as the dash itself: plant, be gone, hold at the far end.
                let t = ease.map_or(1.0, |e| (e.elapsed / e.duration).clamp(0.0, 1.0));
                if t < 20.0 / 60.0 {
                    sway = 3.0;
                    motion.arrived = 9.0;
                    Cel::Ready
                } else if t < 35.0 / 60.0 {
                    Cel::Dash
                } else {
                    Cel::Through
                }
            }
            State::Idle if motion.arrived < HOLD => Cel::Through,
            State::Idle if motion.swung < SPENT && motion.swing > 1 => Cel::Spent,
            State::Attacking(3) if charge.is_some() => {
                sway = 6.0;
                let flight = ((charging - 0.12) / 0.88).clamp(0.0, 1.0);
                if flight == 0.0 {
                    scale = Vec2::new(1.08, 0.90);
                    Cel::WindThree
                } else {
                    lift = 18.0 * 4.0 * flight * (1.0 - flight);
                    // Held turns read better than a smooth wheel.
                    turn = (flight * 9.0).floor() / 9.0 * std::f32::consts::TAU;
                    Cel::Flip
                }
            }
            State::Attacking(3) => Cel::Land,
            State::Attacking(step) => match (step, charge.is_some()) {
                (0, true) => Cel::WindOne,
                (0, _) => Cel::HitOne,
                (1, true) => Cel::WindTwo,
                (1, _) => Cel::HitTwo,
                (_, true) => Cel::WindThree,
                _ => Cel::HitThree,
            },
            _ => Cel::Idle,
        }
    };
    if motion.cel != Some(cel) {
        motion.cel = Some(cel);
        motion.since = 0.0;
    }
    let since = motion.since;
    motion.since += dt;

    // The little in-between life that keeps one drawing from looking frozen.
    match cel {
        Cel::Idle | Cel::Spent => {
            // Worn out: a quick gasp in, a long sink out, all of it in the knees and shoulders.
            // The more he just did, the faster and deeper he gasps.
            motion.breath = (motion.breath + dt / (2.5 - 1.2 * motion.strain)).fract();
            let t = (motion.breath * 24.0).floor() / 24.0;
            let (air, late) = (gasp(t), gasp((t + 0.92).fract()));
            let deep = 1.0 + 0.35 * motion.strain;
            body = Vec4::new(HIP, (3.0 + 24.0 * (1.0 - late)) * deep, 15.0 * air * deep, 9.0 * (1.0 - late));
            // Weight drifts from one foot to the other, he never stands quite still.
            turn = 0.022 * (now * 0.9).sin() + 0.012 * (now * 2.3).sin();
            // The cape is still swinging from whatever he just did.
            sway = 3.0 + 13.0 * (-since * 4.5).exp();
            scale = Vec2::new(settle(1.05, since), settle(0.92, since));
        }
        Cel::Ready => {
            // Rocks back over the rear foot, then leans into the push and trembles.
            let load = (since / 0.17).clamp(0.0, 1.0);
            turn = -0.09 * (load * std::f32::consts::PI).sin() + 0.17 * load.powi(3);
            slide = -4.0 * (load * std::f32::consts::FRAC_PI_2).sin();
            scale = Vec2::new(settle(1.07, since), 1.0 - 0.02 * load);
        }
        Cel::Through => {
            // Already past them. He snaps into the pose and freezes there, only the cloak
            // still arrives. Near the end his arms and knees give in.
            let age = if motion.vanished { 0.0 } else { motion.arrived };
            let snap = (-age * 20.0).exp();
            let sag = ((age - 0.45) / (HOLD - 0.45)).clamp(0.0, 1.0);
            scale = Vec2::new(1.0 + 0.16 * snap, 1.0 - 0.10 * snap);
            turn = -0.04 * snap;
            slide = -5.0 * snap;
            body = Vec4::new(HIP, 4.0 * (1.0 - snap) + 10.0 * sag * sag, 0.0, 0.0);
            sway = 3.0 + 17.0 * (-age * 5.0).exp();
        }
        Cel::RunA | Cel::RunB | Cel::RunC | Cel::RunD => {
            // Two heavy steps per round. He drops onto each foot and has to push himself up again.
            let round = motion.stride / 2.0;
            let weight = step(round.fract());
            body = Vec4::new(HIP, 15.0 * weight, 0.0, 5.0 * weight);
            slide = 1.5 * (0.5 - weight);
            turn = 0.05 * weight + if round < 1.0 { 0.025 } else { -0.025 };
        }
        Cel::WindOne | Cel::WindTwo | Cel::WindThree if lift == 0.0 && scale == Vec2::ONE => {
            // Heaves the weight back, shaking, until the swing breaks loose.
            let heave = charging * charging * (3.0 - 2.0 * charging);
            body = Vec4::new(HIP, 16.0 * heave, 0.0, -4.0 * heave);
            turn = -0.10 * heave + 0.014 * (now * 75.0).sin() * charging;
            slide = -3.0 * heave;
            scale = Vec2::new(1.0 - 0.04 * charging, 1.0);
        }
        Cel::HitOne | Cel::HitTwo | Cel::HitThree => {
            // The blade pulls him along and down, and he only just keeps his feet.
            let pull = 1.0 - (-since * 11.0).exp();
            let far = if cel == Cel::HitThree { 1.5 } else { 1.0 };
            scale = Vec2::new(settle(1.20, since), settle(0.90, since));
            turn = far * (0.16 * pull - 0.05 * (since / 0.32).clamp(0.0, 1.0));
            slide = far * 4.0 * pull * (1.0 - 0.6 * (since / 0.32).clamp(0.0, 1.0));
            body = Vec4::new(HIP, far * 14.0 * (since / 0.30).clamp(0.0, 1.0), 0.0, 0.0);
            sway = 4.0 + 13.0 * (-since * 8.0).exp();
        }
        Cel::Land => {
            // Crashes down and stays down.
            scale = Vec2::new(settle(1.20, since), settle(0.72, since));
            body = Vec4::new(HIP, 12.0 * (since / 0.30).clamp(0.0, 1.0), 0.0, 0.0);
            sway = 4.0 + 14.0 * (-since * 6.0).exp();
        }
        _ => {}
    }
    let _ = (active, recover);

    let cell = sheet_cell(cel, motion.back, motion.mirrored);
    let unit = VIEW_WIDTH / 2560.0 / DENSITY;
    let foot = placed.translation() + Vec3::Z * (world_z::MAP - world_z::PLAYER) + Vec3::Z * lift;
    let side = if motion.mirrored { -1.0 } else { 1.0 };

    let way = (right * heading.dot(right.truncate()) + up * heading.dot(up.truncate())).normalize_or_zero();
    let gone = cel == Cel::Dash;
    if cel == Cel::Ready {
        motion.dash_from = foot;
    }
    if gone && !motion.vanished {
        // The pose he struck hangs in the air where he stood.
        motion.trail[0] = (motion.dash_from, sheet_cell(Cel::Ready, motion.back, motion.mirrored), now);
        motion.next_ghost = 1;
        motion.ghost_wait = 0.03;
    }
    motion.ghost_wait -= dt;
    if gone && motion.ghost_wait <= 0.0 && motion.next_ghost < GHOSTS {
        motion.trail[motion.next_ghost] = (foot, cell, now);
        motion.next_ghost += 1;
        motion.ghost_wait = 0.035;
    }
    if motion.vanished && !gone {
        motion.arrived = 0.0;
    }
    motion.vanished = gone;
    motion.drawn = if gone || motion.arrived < 0.02 { foot } else { motion.drawn };
    let foot = foot + way * slide;

    let power = if revenge.is_some_and(|r| r.active) { 1.0 } else { 0.0 };
    for (card, mut pose, mut global, mut shown, handle) in &mut cards {
        let (foot, cell, ghost) = if card.0 == 0 {
            if gone {
                *shown = Visibility::Hidden;
                continue;
            }
            (foot, cell, 0.0)
        } else {
            let (at, cell, born) = motion.trail[card.0 - 1];
            let left = 1.0 - (now - born) / 0.34;
            if born == 0.0 || left <= 0.0 {
                *shown = Visibility::Hidden;
                continue;
            }
            (at, cell, left)
        };
        *shown = Visibility::Visible;
        let (scale, turn) = if card.0 == 0 { (scale, turn) } else { (Vec2::ONE, 0.0) };
        let mut center = (Vec2::splat(CELL * 0.5) - FOOT) * Vec2::new(side, -1.0) * scale;
        if turn != 0.0 {
            // A spinning body turns around its middle, everything else over his feet.
            let middle = if cel == Cel::Flip { Vec2::new(0.0, 120.0) } else { Vec2::ZERO };
            center = middle + Vec2::from_angle(turn * side).rotate(center - middle);
        }
        *pose = Transform {
            translation: foot + (right * center.x + up * center.y) * unit - lens.forward() * (card.0 as f32 * -0.5),
            rotation: lens.rotation * Quat::from_rotation_z(turn * side),
            scale: (scale * CELL * unit).extend(1.0),
        };
        *global = GlobalTransform::from(*pose);
        if let Some(mut material) = materials.get_mut(&handle.0) {
            material.cell = Vec4::new(cell.x, cell.y, cell.z, now);
            material.motion = Vec4::new(sway, flap, ghost, power);
            material.body = if card.0 == 0 { body } else { Vec4::new(HIP, 0.0, 0.0, 0.0) };
        }
    }
    if let Ok((mut pose, mut global, mut shown, handle)) = stroke.single_mut() {
        let span = motion.drawn - motion.dash_from;
        let flat = Vec2::new(span.dot(right), span.dot(up));
        let age = if gone { 0.0 } else { motion.arrived };
        if flat.length() < 2.0 || age > 0.30 || cel == Cel::Ready {
            *shown = Visibility::Hidden;
        } else {
            *shown = Visibility::Visible;
            let (long, wide) = (flat.length() + 90.0 * unit, 210.0 * unit);
            *pose = Transform {
                translation: motion.dash_from + span * 0.5 + up * 105.0 * unit + lens.forward() * 4.0,
                rotation: lens.rotation * Quat::from_rotation_z(flat.to_angle()),
                scale: Vec3::new(long, wide, 1.0),
            };
            *global = GlobalTransform::from(*pose);
            if let Some(mut material) = strokes.get_mut(&handle.0) {
                material.stroke = Vec4::new(long / wide, age / 0.30, power, motion.dash_from.x);
            }
        }
    }
    let _ = ROWS;
}
