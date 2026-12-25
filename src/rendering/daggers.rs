//! What the two daggers do while he moves. The red one smokes and drops ash, the blue one
//! throws small lightning, a cut leaves a smear in the air and both give off light.
use bevy::{
    asset::{AssetEventSystems, RenderAssetUsages},
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, PrimitiveTopology},
    prelude::*,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
    transform::TransformSystems,
};
use turborand::{rng::Rng, SeededCore, TurboRand};

use super::{
    cut::{Cut, Spot, LIFE},
    pipeline::PixelPostProcessSettings, plugin::PixelWorldCamera, ToonMaterial,
};
use crate::{
    attack::{AttackPhase, ChargePhase, CriticalStrike, DaggerSwing, Lifetime, Phantom, RecoverPhase},
    colors::{colors, Paint},
    layers::{effect_order, world_z},
    player::{combat::StrikePattern, Player},
    state::State,
    stats::{Blade, Revenge},
    GameState,
};

/// Where the color starts above the grip and where the point is, in the dagger's own axes.
const ROOT: f32 = 1.7;
const TIP: [f32; 2] = [10.4, 10.1];
/// How long a smear stays in the air.
const SMEAR: f32 = 0.12;
/// A trail that is not longer than this looks like a stray line.
const SHORT: f32 = 9.;
/// One pixel of the 640 x 360 picture.
const PIXEL: f32 = 0.3;
/// The floor, seen from his middle.
const FLOOR: f32 = world_z::MAP + 0.09 - world_z::PLAYER;

pub(super) fn register(app: &mut App) {
    bevy::asset::embedded_asset!(app, "shaders/smear.wesl");
    bevy::asset::embedded_asset!(app, "shaders/bits.wesl");
    app.add_plugins((
        MaterialPlugin::<Smear>::default(),
        MaterialPlugin::<Bits>::default(),
    ))
    .add_systems(Startup, setup)
    .add_systems(
        PostUpdate,
        follow
            .after(TransformSystems::Propagate)
            .before(AssetEventSystems)
            .run_if(in_state(GameState::InGame)),
    )
    .add_systems(Update, echoes.after(crate::attack::lifetimes))
    .add_systems(OnExit(GameState::InGame), clear);
}

/// Sits on the node of a dagger in his hand.
#[derive(Component)]
pub(crate) struct Dagger {
    side: usize,
    material: Handle<ToonMaterial>,
    /// Grip and direction in the last frame, seen from his middle.
    last: Option<(Vec3, Vec3, Vec3)>,
    slices: Vec<Slice>,
    /// The cut it is in, or the last one while that still hangs in the air.
    cut: Option<Cut>,
    /// How hard it moves, zero to one. Jumps up and cools down.
    heat: f32,
    owed: [f32; 3],
    /// How awake it is, zero to one. Follows its own side of Rage.
    level: Option<f32>,
    /// Plumes of smoke that hang on the blade, from the point down.
    plumes: [Vec<Vec3>; 3],
}

impl Dagger {
    pub fn new(blade: Blade, material: Handle<ToonMaterial>) -> Self {
        Self {
            side: usize::from(blade == Blade::Blue),
            material,
            last: None,
            slices: Vec::new(),
            cut: None,
            heat: 0.,
            owed: [0.; 3],
            level: None,
            plumes: default(),
        }
    }
}

/// How awake the red and the blue blade are, zero to one.
fn awake(rage: &Revenge) -> [f32; 2] {
    if rage.active {
        // Never calmer than a full bar looks, and it still burns down a little.
        return [0.75 + 0.25 * (rage.amount / rage.total.max(1.)).clamp(0., 1.); 2];
    }
    // Both share one bar, so with even play a side only gets to half of it. Count the
    // first half for more, or he would almost never see them at their strongest.
    rage.sides().to_array().map(|side| 1. - (1. - side.clamp(0., 1.)).powi(2))
}

#[derive(Clone)]
pub(super) struct Slice {
    pub root: Vec3,
    pub tip: Vec3,
    pub age: f32,
    /// Where the root is between his middle and the point, zero to one.
    pub inner: f32,
    /// The angle around him, only for a cut.
    pub turn: Option<f32>,
}

#[derive(Asset, AsBindGroup, Clone, TypePath)]
struct Smear {
    #[uniform(0)]
    tones: [Vec4; 3],
    // Blue, Revenge, seed.
    #[uniform(0)]
    kind: Vec4,
    // Where two cuts cross. The last number says if they do.
    #[uniform(0)]
    meet: [Vec4; 3],
}

/// Loose pixels. The mesh carries their colors.
#[derive(Asset, AsBindGroup, Clone, TypePath)]
struct Bits {
    #[uniform(0)]
    unused: Vec4,
}

macro_rules! flat {
    ($Kind:ty, $file:literal, $order:expr) => {
        impl Material for $Kind {
            fn fragment_shader() -> ShaderRef {
                concat!("embedded://isometric/rendering/shaders/", $file).into()
            }
            fn alpha_mode(&self) -> AlphaMode {
                AlphaMode::Blend
            }
            fn depth_bias(&self) -> f32 {
                $order
            }
            fn enable_prepass() -> bool {
                false
            }
            fn enable_shadows() -> bool {
                false
            }
        }
    };
}
flat!(Smear, "smear.wesl", effect_order::BLADE_SMEAR);
flat!(Bits, "bits.wesl", effect_order::BLADE_BITS);

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Puff,
    Ash,
    Spark,
}

struct Bit {
    kind: Kind,
    at: Vec3,
    way: Vec3,
    age: f32,
    life: f32,
    size: f32,
    seed: f32,
    revenge: bool,
}

/// A short bolt that jumps out of the blade and back. It moves along with the dagger.
struct Arc {
    side: usize,
    from: f32,
    to: f32,
    out: f32,
    /// Has a colored edge next to its white core.
    thick: bool,
    age: f32,
    life: f32,
    seed: u64,
    revenge: bool,
}

#[derive(Resource)]
struct Air {
    smears: [(Entity, Handle<Mesh>, Handle<Smear>); 2],
    bits: (Entity, Handle<Mesh>),
    loose: Vec<Bit>,
    arcs: Vec<Arc>,
    seed: u64,
    was: Option<Vec3>,
}

impl Air {
    fn carried(&mut self, middle: Vec3, dt: f32) -> Vec3 {
        let was = self.was.replace(middle).unwrap_or(middle);
        ((middle - was) / dt.max(0.001)).clamp_length_max(60.) * 0.45
    }
}

fn empty() -> Mesh {
    Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
}

fn setup(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut smears: ResMut<Assets<Smear>>,
    mut bits: ResMut<Assets<Bits>>,
) {
    let always = (
        Transform::default(),
        Visibility::Hidden,
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
    );
    let smears = [0., 1.].map(|blue| {
        let mesh = meshes.add(ribbon(&[], SMEAR, None));
        let material = smears.add(Smear {
            tones: [Vec4::ZERO; 3],
            kind: Vec4::X * blue,
            meet: [Vec4::ZERO; 3],
        });
        let id = commands
            .spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(material.clone()),
                always.clone(),
            ))
            .id();
        (id, mesh, material)
    });
    let mesh = meshes.add(Dots::default().mesh());
    let id = commands
        .spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(bits.add(Bits { unused: Vec4::ZERO })),
            always,
        ))
        .id();
    commands.insert_resource(Air {
        smears,
        bits: (id, mesh),
        loose: Vec::new(),
        arcs: Vec::new(),
        seed: 7,
        was: None,
    });
}

fn clear(mut air: ResMut<Air>, mut shown: Query<&mut Visibility>) {
    air.loose.clear();
    air.arcs.clear();
    for id in [air.smears[0].0, air.smears[1].0, air.bits.0] {
        if let Ok(mut shown) = shown.get_mut(id) {
            *shown = Visibility::Hidden;
        }
    }
}

/// Newest slice last. Across: root to point. Along: how old. A cut also lays its shadow on
/// the floor at `floor`, so you see where it hits.
fn ribbon(slices: &[Slice], life: f32, floor: Option<f32>) -> Mesh {
    // A mesh without corners is not allowed, so hide one flat triangle in it.
    let mut points = vec![[0.; 3]; 3];
    let mut uvs = vec![[1., 0.]; 3];
    let mut looks = vec![[0.; 2]; 3];
    let mut index: Vec<u32> = vec![0, 1, 2];
    let layers = floor.map(Some).into_iter().chain([None]);
    for (n, slice, floor) in layers.flat_map(|floor| slices.iter().enumerate().map(move |(n, s)| (n, s, floor))) {
        let base = points.len() as u32;
        points.extend([slice.root, slice.tip].map(|p| p.with_z(floor.unwrap_or(p.z)).to_array()));
        let age = (slice.age / life).clamp(0., 1.);
        uvs.extend([[age, slice.inner], [age, 1.]]);
        // No cut, a cut, the shadow of a cut.
        let kind = slice.turn.map_or(0., |_| if floor.is_some() { 2. } else { 1. });
        looks.extend([[slice.turn.unwrap_or(0.), kind]; 2]);
        if n > 0 {
            index.extend([base - 2, base - 1, base, base, base - 1, base + 1]);
            index.extend([base - 2, base, base - 1, base, base + 1, base - 1]);
        }
    }
    let normals = vec![[0., 0., 1.]; points.len()];
    empty()
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uvs)
        .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, looks)
        .with_inserted_indices(Indices::U32(index))
}

/// Squares on the pixel grid that face the camera.
#[derive(Default)]
struct Dots {
    points: Vec<[f32; 3]>,
    uvs: Vec<[f32; 2]>,
    looks: Vec<[f32; 2]>,
    colors: Vec<[f32; 4]>,
}

struct View {
    at: Vec3,
    right: Vec3,
    up: Vec3,
    back: Vec3,
}

impl Dots {
    /// `hole` eats the square away, `seed` picks where.
    fn square(&mut self, view: &View, at: Vec3, pixels: f32, paint: Paint, hole: f32, seed: f32) {
        let delta = at - view.at;
        let snap = |v: f32| ((v / PIXEL - pixels * 0.5).round()) * PIXEL;
        let (x, y) = (snap(delta.dot(view.right)), snap(delta.dot(view.up)));
        let corner = view.at + view.right * x + view.up * y + view.back * delta.dot(view.back);
        let color = paint.linear().extend(1.).to_array();
        for (u, v) in [(0., 0.), (1., 0.), (1., 1.), (0., 1.)] {
            let p = corner + (view.right * u + view.up * v) * pixels * PIXEL;
            self.points.push(p.to_array());
            self.uvs.push([u * pixels, v * pixels]);
            self.looks.push([hole, seed + 100. * pixels]);
            self.colors.push(color);
        }
    }

    fn mesh(mut self) -> Mesh {
        if self.points.is_empty() {
            self.points = vec![[0.; 3]; 4];
            self.uvs = vec![[0.; 2]; 4];
            self.looks = vec![[1., 0.]; 4];
            self.colors = vec![[0.; 4]; 4];
        }
        let index = (0..self.points.len() as u32 / 4)
            .flat_map(|q| [0, 1, 2, 0, 2, 3].map(|i| q * 4 + i))
            .collect();
        let normals = vec![[0., 0., 1.]; self.points.len()];
        empty()
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.points)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_1, self.looks)
            .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, self.colors)
            .with_inserted_indices(Indices::U32(index))
    }
}

/// Turns one arrow into the other the way you would draw it on paper, so a cut never
/// shows up as a line seen from its side. `out` picks the side when both ways are as long.
fn swing(view: &View, from: Vec3, to: Vec3, out: Vec2, t: f32) -> Vec3 {
    let flat = |v: Vec3| Vec2::new(v.dot(view.right), v.dot(view.up));
    let (a, b) = (flat(from), flat(to));
    let mut turn = a.angle_to(b);
    if turn.is_nan() {
        return from.lerp(to, t);
    }
    if turn.abs() > 2.3 && Vec2::from_angle(turn * 0.5).rotate(a).dot(out) < 0. {
        turn -= turn.signum() * std::f32::consts::TAU;
    }
    let now = Vec2::from_angle(a.to_angle() + turn * t) * a.length().lerp(b.length(), t);
    let deep = from.dot(view.back).lerp(to.dot(view.back), t);
    view.right * now.x + view.up * now.y + view.back * deep
}

/// A held pose jumps to the next one. Fill the way between them, oldest first.
fn sweep(view: &View, from: (Vec3, Vec3, Vec3), to: (Vec3, Vec3, Vec3), long: f32) -> Vec<Slice> {
    let hands = from.0 + to.0;
    let out = Vec2::new(hands.dot(view.right), hands.dot(view.up));
    let turn = from.1.angle_between(to.1).to_degrees();
    let steps = (turn / 6.).max(from.0.distance(to.0) / 1.5).ceil().clamp(1., 36.) as usize;
    (1..=steps)
        .map(|n| {
            let t = n as f32 / steps as f32;
            let grip = from.2.lerp(to.2, t) + swing(view, from.0, to.0, out, t);
            let way = swing(view, from.1, to.1, out, t);
            Slice {
                root: grip + way * ROOT,
                tip: grip + way * long,
                age: (1. - t) * SMEAR * 0.45,
                inner: 0.,
                turn: None,
            }
        })
        .collect()
}

/// The poses he holds are far apart, so the way through them has corners. Round them off, but
/// keep both ends: the last one is the blade itself. Too short a piece is no trail at all.
fn rounded(slices: &[Slice]) -> Vec<Slice> {
    let long: f32 = slices.windows(2).map(|two| two[0].tip.distance(two[1].tip)).sum();
    if long < SHORT {
        return Vec::new();
    }
    let mut smooth = slices.to_vec();
    for _ in 0..2 {
        let was = smooth.clone();
        for (n, slice) in smooth.iter_mut().enumerate() {
            let wide = n.min(was.len() - 1 - n).min(5);
            let near = &was[n - wide..=n + wide];
            let share = 1. / near.len() as f32;
            slice.root = near.iter().map(|s| s.root).sum::<Vec3>() * share;
            slice.tip = near.iter().map(|s| s.tip).sum::<Vec3>() * share;
        }
    }
    smooth
}

/// The late copy of a third cut is only smoke, without a blade.
fn echoes(
    echoes: Query<(Entity, &DaggerSwing, &Lifetime, Option<&Mesh3d>), With<Phantom>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut smears: ResMut<Assets<Smear>>,
    mut commands: Commands,
) {
    for (id, swing, lifetime, mesh) in &echoes {
        let mut cut = Cut::new(swing.size, Vec2::X, true, Spot { turn: -1.9, far: 14., high: 6. }, false);
        cut.follow(Spot { turn: 1.9, far: 14., high: 1.5 });
        cut.age = lifetime.0.fraction() * LIFE;
        // Its own middle is halfway to the edge and as high as his chest.
        let middle = Vec3::new(-0.5 * swing.size.x, 0., -DaggerSwing::HEIGHT);
        let ribbon = ribbon(&cut.slices(middle), LIFE, Some(-DaggerSwing::HEIGHT + 0.09));
        if let Some(mesh) = mesh {
            let _ = meshes.insert(&mesh.0, ribbon);
            continue;
        }
        commands.entity(id).insert((
            Mesh3d(meshes.add(ribbon)),
            MeshMaterial3d(smears.add(Smear {
                tones: colors().red_blade.smear.map(|paint| paint.linear().extend(1.)),
                kind: Vec4::Z * (id.index_u32() % 61) as f32 * 0.37,
                meet: [Vec4::ZERO; 3],
            })),
            NoFrustumCulling,
            NotShadowCaster,
            NotShadowReceiver,
        ));
    }
}

fn follow(
    time: Res<Time>,
    mut air: ResMut<Air>,
    player: Query<
        (&GlobalTransform, &State, &Revenge, Has<RecoverPhase>, Option<&ChargePhase>, Has<AttackPhase>),
        With<Player>,
    >,
    critical: Query<(), (With<DaggerSwing>, With<CriticalStrike>, With<ChildOf>)>,
    mut daggers: Query<(&mut Dagger, &GlobalTransform)>,
    mut camera: Query<(&Transform, &mut PixelPostProcessSettings), With<PixelWorldCamera>>,
    mut shown: Query<&mut Visibility, Without<Dagger>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut smears: ResMut<Assets<Smear>>,
    mut toons: ResMut<Assets<ToonMaterial>>,
) {
    let (Ok((camera, mut style)), Ok((body, state, rage, resting, charge, active))) = (camera.single_mut(), player.single())
    else {
        return;
    };
    let view = View {
        at: camera.translation,
        right: *camera.right(),
        up: *camera.up(),
        back: *camera.back(),
    };
    let dt = time.delta_secs();
    let clock = time.elapsed_secs();
    let awake = awake(rage);
    let revenge = rage.active;
    let cutting = matches!(state, State::Attacking(_) | State::Dashing);
    let middle = body.translation();
    // Smoke is carried along for a moment when he runs.
    let carried = air.carried(middle, dt);
    let Air {
        loose,
        arcs,
        seed,
        smears: trails,
        bits,
        ..
    } = &mut *air;
    let rng = &Rng::with_seed(*seed);
    *seed = rng.u64(..);
    let mut lines = [None; 2];
    let mut dots = Dots::default();
    for (mut dagger, place) in &mut daggers {
        let dagger = &mut *dagger;
        let side = dagger.side;
        // A hit wakes it up quickly but never in one jump.
        let level = dagger.level.map_or(awake[side], |was| was + (awake[side] - was) * (1. - (-6. * dt).exp()));
        dagger.level = Some(level);
        let grip = place.translation();
        let way = (place.rotation() * Vec3::Y).normalize_or(Vec3::Z);
        let now = (grip - middle, way, middle);
        let last = dagger.last.replace(now).unwrap_or(now);
        let long = TIP[side];
        let tip = grip + way * long;
        // A new floor is no cut.
        let moved = (now.0 + now.1 * long).distance(last.0 + last.1 * long);
        let jumped = middle.distance(last.2) > 20.;
        let push = if cutting { moved / 6. } else { (moved / 14.).min(0.45) };
        dagger.heat = (dagger.heat - 4.5 * dt).max(push.min(1.)).max(0.);
        let heat = dagger.heat;
        for slice in &mut dagger.slices {
            slice.age += dt;
        }
        // Always from the old end, a hole in the middle would become a straight line.
        let gone = dagger.slices.iter().rposition(|slice| slice.age >= SMEAR);
        dagger.slices.drain(..gone.map_or(0, |n| n + 1));
        // Only the blade that cuts draws: red, then blue, then both.
        let mine = match state {
            State::Attacking(index @ 0..=2) => *index == 2 || *index as usize == side,
            _ => false,
        };
        let ending = dagger.cut.as_mut().is_some_and(|cut| {
            cut.age += dt;
            cut.gone()
        });
        if ending || jumped {
            dagger.cut = None;
        }
        // The blade jumps from its last windup pose into the cut.
        if let Some(charge) = charge.filter(|charge| mine && charge.timer.fraction() < 1.) {
            if let StrikePattern::Forward { size } = charge.step.pattern {
                if moved > 5. && charge.timer.fraction() > 0.7 {
                    let start = Spot::new(last.0 + last.1 * long, charge.forward);
                    let both = matches!(state, State::Attacking(2));
                    let mut cut = Cut::new(size, charge.forward, side == 0, start, both);
                    cut.follow(Spot::new(now.0 + now.1 * long, charge.forward));
                    dagger.cut = Some(cut);
                }
            }
        }
        if let Some(cut) = dagger.cut.as_mut().filter(|_| mine && active) {
            cut.follow(Spot::new(now.0 + now.1 * long, cut.ahead));
        }
        // The flip. A dash has its smoke.
        let flips = matches!(state, State::Attacking(3..)) && !resting && moved > 5.;
        if flips && !jumped {
            dagger.slices.extend(sweep(&view, last, now, long));
        }
        lines[side] = Some((grip + way * ROOT, tip, way));

        let beat = (clock * 12.).floor();
        // Calm most of the time, wilder with its own Rage and in a cut.
        let wild = (0.45 + 1.35 * level) * if revenge { 1.5 } else { 1. };
        let mut owe = |slot: usize, slow: f32, fast: f32| {
            dagger.owed[slot] += (slow + (fast - slow) * heat) * wild * dt;
            let n = dagger.owed[slot].floor();
            dagger.owed[slot] -= n;
            n as usize
        };
        let (red, blue) = (side == 0, side == 1);
        let back = place.rotation() * Vec3::X;
        let between = |rng: &Rng, a: f32, b: f32| a + (b - a) * rng.f32();
        if red || revenge {
            let share = if red { 1. } else { 0.4 };
            for _ in 0..owe(0, 3. * share, 16. * share) {
                // Most of it leaves near the point, so it curls off the blade like a flame.
                let up = 1. - rng.f32() * rng.f32();
                loose.push(Bit {
                    kind: Kind::Puff,
                    at: grip + way * between(rng, 4., 4.5).lerp(long, up) + back * between(rng, 0.2, 1.),
                    way: carried
                        + way * 1.5
                        + Vec3::new(between(rng, -1.2, 1.2), between(rng, -1.2, 1.2), between(rng, 3.5, 6.5)),
                    age: 0.,
                    life: between(rng, 0.3, 0.62),
                    size: between(rng, 1.5, 3.) + 1.8 * level,
                    seed: rng.f32(),
                    revenge,
                });
            }
        }
        // Black smoke that hangs on the back of the blade. Every knot chases the one before it,
        // so it curls up when he stands and is dragged behind when he moves.
        let c = colors();
        let smoke = if revenge { c.both_blades.smoke } else { c.red_blade.smoke };
        for (n, plume) in dagger.plumes.iter_mut().enumerate() {
            // Grows knot by knot. The lowest one only comes out when it is wide awake.
            let knots = match (side, n) {
                (0, 0) => 5. + 8. * level,
                (0, 1) => 2. + 7. * level,
                (0, _) => 10. * (level - 0.45),
                (_, 0) if revenge => 3. + 4. * level,
                _ => 0.,
            } as usize;
            let root = grip + way * long * [0.93, 0.66, 0.42][n] + back * 0.7;
            if jumped {
                plume.clear();
            }
            plume.truncate(knots);
            while plume.len() < knots {
                plume.push(plume.last().map_or(root, |end| end + view.up * 0.6));
            }
            let mut before = root;
            for (i, knot) in plume.iter_mut().enumerate() {
                let i = i as f32;
                let curl = (clock * 5.5 - i * 0.95 + n as f32 * 2.).sin() * (0.2 + (0.12 + 0.08 * level) * i);
                let wanted = before + view.up * 0.66 + view.right * curl + back * 0.12;
                *knot += (wanted - *knot) * (1. - (-26. * dt).exp());
                *knot = before + (*knot - before).clamp_length_max(1.15);
                before = *knot;
            }
            let fat = [3.2, 2.3, 1.6][n] + 2.4 * level;
            for i in 1..knots {
                let t = i as f32 / knots as f32;
                // Lumps that change a few times a second. The end falls apart.
                let lump = ((beat * 0.5).floor() * 1.7 + i as f32 * 2.9 + n as f32).sin();
                let pixels = (fat * (1.15 - t) + 0.8 * lump).round().max(1.);
                if t > 0.55 + 0.2 * level && lump < -0.1 {
                    continue;
                }
                let (a, b) = (plume[i - 1], plume[i]);
                let steps = (a.distance(b) / PIXEL / 2.).ceil().max(1.);
                for step in 0..steps as usize {
                    // Never nearer than his feet, so a cut can't drag it over his face.
                    let at = a.lerp(b, step as f32 / steps) - view.back * 3.;
                    let at = at - view.back * (at - middle).dot(view.back).max(0.);
                    dots.square(&view, at, pixels, smoke[0], 0., 0.);
                    if pixels > 2. && t > 0.2 {
                        let lit = at + view.right * PIXEL + view.up * PIXEL + view.back * 0.1;
                        dots.square(&view, lit, pixels - 2., smoke[1], 0., 0.);
                    }
                }
            }
        }
        if red {
            for _ in 0..owe(1, 2.2, 17.) {
                loose.push(Bit {
                    kind: Kind::Ash,
                    at: grip + way * between(rng, 4., long) + back * between(rng, 0.3, 1.2),
                    way: carried
                        + back * between(rng, 1., 5.)
                        + Vec3::new(between(rng, -2., 2.), between(rng, -2., 2.), between(rng, 2., 7.)),
                    age: 0.,
                    life: between(rng, 0.4, 0.9),
                    size: if rng.f32() < 0.25 + 0.4 * level { 2. } else { 1. },
                    seed: rng.f32(),
                    revenge,
                });
            }
        }
        if blue || revenge {
            let share = if blue { 1. } else { 0.5 };
            // Bolts are gone in a blink, so at rest only their number shows how full it is.
            for _ in 0..owe(2, (2. + 3.5 * level) * share, 16. * share) {
                let from = between(rng, ROOT, long * 0.75);
                arcs.push(Arc {
                    side,
                    from,
                    to: (from + between(rng, 2. + 2. * level, 4. + 3.5 * level)).min(long + 0.6 + 1.5 * level),
                    out: between(rng, 0.6, 1.4 + 1.2 * level) * if rng.f32() < 0.5 { -1. } else { 1. },
                    thick: rng.f32() < 1.2 * (level - 0.4),
                    age: 0.,
                    life: between(rng, 0.08, 0.14 + 0.1 * level),
                    seed: rng.u64(..),
                    revenge,
                });
            }
        }
        if blue {
            for _ in 0..owe(1, 1.2, 15.) {
                loose.push(Bit {
                    kind: Kind::Spark,
                    at: grip + way * between(rng, 3., long),
                    way: Vec3::new(between(rng, -7., 7.), between(rng, -7., 7.), between(rng, -2., 8.)),
                    age: 0.,
                    life: between(rng, 0.12, 0.28),
                    size: 1.,
                    seed: rng.f32(),
                    revenge,
                });
            }
        }

        // The red one breathes slowly, the blue one flickers.
        let waver = if red {
            0.88 + 0.12 * (clock * 2.4).sin()
        } else {
            0.84 + 0.16 * (beat * 12.9898).sin() * (beat * 4.1).cos()
        };
        let power = (0.3 + 0.62 * level + 0.35 * heat) * waver;
        if let Some(mut toon) = toons.get_mut(&dagger.material) {
            let swing = if cutting { heat } else { 0. };
            let stepped = (level * 16.).round() / 16.;
            let next = Vec4::new(1. + side as f32, stepped, f32::from(revenge), (swing * 8.).round() / 8.);
            if toon.extension.dagger != next {
                toon.extension.dagger = next;
            }
        }
        style.daggers[2 * side] = (grip + way * ROOT * 0.5).extend(power);
        style.daggers[2 * side + 1] = tip.extend(if revenge { 2. } else { side as f32 });

        let (id, mesh, material) = &trails[side];
        let cut = dagger.cut.as_ref().map(|cut| cut.slices(middle)).filter(|cut| !cut.is_empty());
        let trail = if cut.is_some() { Vec::new() } else { rounded(&dagger.slices) };
        let visible = cut.is_some() || !trail.is_empty();
        if let Ok(mut shown) = shown.get_mut(*id) {
            shown.set_if_neq(if visible { Visibility::Visible } else { Visibility::Hidden });
        }
        if visible {
            let _ = meshes.insert(mesh, match &cut {
                Some(cut) => ribbon(cut, LIFE, Some(middle.z + FLOOR)),
                None => ribbon(&trail, SMEAR, None),
            });
            let mut paints = match (revenge, side) {
                (true, _) => colors().both_blades.smear,
                (_, 0) => colors().red_blade.smear,
                _ => colors().blue_blade.smear,
            };
            if side == 0 && !revenge && cut.is_some() && !critical.is_empty() {
                paints[2] = colors().red_blade.smear_critical;
            }
            if let Some(mut material) = smears.get_mut(material) {
                material.tones = paints.map(|paint| paint.linear().extend(1.));
                material.kind = Vec4::new(side as f32, f32::from(revenge), (beat % 61.) * 0.37, level);
                let both = !revenge && dagger.cut.as_ref().is_some_and(|cut| cut.both);
                material.meet = colors().both_blades.meet.map(|paint| paint.linear().extend(f32::from(both)));
            }
        }
    }
    if daggers.is_empty() {
        style.daggers = [Vec4::ZERO; 4];
    }

    for bit in loose.iter_mut() {
        bit.age += dt;
        bit.at += bit.way * dt;
        match bit.kind {
            Kind::Puff => bit.way *= 1. - 1.8 * dt,
            Kind::Ash => bit.way.z -= 11. * dt,
            Kind::Spark => bit.way *= 1. - 5. * dt,
        }
        let t = bit.age / bit.life;
        let c = colors();
        let smoke = if bit.revenge { c.both_blades.smoke } else { c.red_blade.smoke };
        let arc = if bit.revenge { c.both_blades.arc } else { c.blue_blade.arc };
        let (paint, pixels, hole) = match bit.kind {
            // Fat at first, then it burns away to nothing.
            Kind::Puff => {
                let fat = (bit.size * (1.1 - t * t)).round().max(1.);
                (smoke[usize::from(bit.seed > 0.75)], fat, 0.)
            }
            Kind::Ash => (smoke[if t < 0.35 { 2 } else { 0 }], if t > 0.7 { 1. } else { bit.size }, 0.),
            Kind::Spark => (arc[usize::from(t < 0.5)], 1., 0.),
        };
        dots.square(&view, bit.at, pixels, paint, hole, bit.seed);
    }
    loose.retain(|bit| bit.age < bit.life);
    for arc in arcs.iter_mut() {
        arc.age += dt;
        let Some((root, tip, way)) = lines[arc.side] else { continue };
        let grip = root - way * ROOT;
        // Drawn again twenty times a second, never twice the same.
        let draw = Rng::with_seed(arc.seed ^ ((arc.age * 20.) as u64).wrapping_mul(0x9e37_79b9));
        let flat = (tip - root) - view.back * (tip - root).dot(view.back);
        let aside = view.back.cross(flat).normalize_or(view.right);
        let bends = 5;
        let corner = |n: usize| {
            let t = n as f32 / bends as f32;
            let free = arc.seed % 2 == 0;
            let bow = if free { t } else { (t * std::f32::consts::PI).sin() } * arc.out;
            let jitter = if n == 0 { 0. } else { (draw.f32() - 0.5) * 1.9 };
            grip + way * (arc.from + (arc.to - arc.from) * t) + aside * (bow + jitter) + view.back * 0.6
        };
        let c = colors();
        let paint = if arc.revenge { c.both_blades.arc } else { c.blue_blade.arc };
        let corners: Vec<_> = (0..=bends).map(corner).collect();
        let mut line = |shift: Vec3, paint: Paint| {
            for pair in corners.windows(2) {
                let steps = (pair[0].distance(pair[1]) / PIXEL).ceil().max(1.) as usize;
                for n in 0..steps {
                    dots.square(&view, pair[0].lerp(pair[1], n as f32 / steps as f32) + shift, 1., paint, 0., 0.);
                }
            }
        };
        // The edge first, so it never covers the core.
        if arc.thick {
            line(aside * PIXEL * arc.out.signum(), paint[0]);
        }
        line(Vec3::ZERO, paint[usize::from(arc.age < arc.life * 0.7)]);
    }
    arcs.retain(|arc| arc.age < arc.life);
    let any = !dots.points.is_empty();
    if let Ok(mut shown) = shown.get_mut(bits.0) {
        shown.set_if_neq(if any { Visibility::Visible } else { Visibility::Hidden });
    }
    if any {
        let _ = meshes.insert(&bits.1, dots.mesh());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_blade_wakes_up_with_its_own_side_of_rage() {
        let mut rage = Revenge::default();
        assert_eq!(awake(&rage), [0., 0.]);
        rage.fill(rage.total * 0.3, Blade::Red);
        let [some, blue] = awake(&rage);
        assert!(some > 0.3 && blue == 0.);
        rage.fill(rage.total * 0.6, Blade::Red);
        let [more, blue] = awake(&rage);
        assert!(more > some && more <= 1. && blue == 0.);

        // Even play at a nearly full bar wakes both, and Revenge is never calmer than that.
        let mut rage = Revenge::default();
        rage.fill(rage.total, Blade::Both);
        let [red, blue] = awake(&rage);
        assert_eq!(red, blue);
        assert!(red >= 0.75);
        (rage.active, rage.amount) = (true, 1.);
        assert!(awake(&rage)[0] >= red);
    }
}
