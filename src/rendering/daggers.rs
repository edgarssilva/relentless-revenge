//! What the two daggers do while he moves. The red one smokes and drops ash, the blue one
//! throws small lightning, a cut leaves a smear in the air and both give off light.
use bevy::{
    asset::{AssetEventSystems, RenderAssetUsages},
    camera::visibility::NoFrustumCulling,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError},
    shader::ShaderRef,
    transform::TransformSystems,
};
use turborand::{rng::Rng, SeededCore, TurboRand};

use super::{
    pipeline::PixelPostProcessSettings, plugin::PixelWorldCamera, ToonMaterial,
};
use crate::{
    attack::RecoverPhase,
    colors::{colors, Paint},
    player::Player,
    state::State,
    stats::{Blade, Revenge},
    GameState,
};

/// Where the color starts above the grip and where the point is, in the dagger's own axes.
const ROOT: f32 = 1.7;
const TIP: [f32; 2] = [10.4, 10.1];
/// How long a smear stays in the air.
const SMEAR: f32 = 0.12;
/// One pixel of the 640 x 360 picture.
const PIXEL: f32 = 0.3;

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
    /// How hard it moves, zero to one. Jumps up and cools down.
    heat: f32,
    owed: [f32; 3],
    /// Two plumes of smoke that hang on the blade, at the point and lower down.
    plumes: [Vec<Vec3>; 2],
}

impl Dagger {
    pub fn new(blade: Blade, material: Handle<ToonMaterial>) -> Self {
        Self {
            side: usize::from(blade == Blade::Blue),
            material,
            last: None,
            slices: Vec::new(),
            heat: 0.,
            owed: [0.; 3],
            plumes: default(),
        }
    }
}

struct Slice {
    root: Vec3,
    tip: Vec3,
    age: f32,
}

#[derive(Asset, AsBindGroup, Clone, TypePath)]
struct Smear {
    #[uniform(0)]
    tones: [Vec4; 3],
    // Blue, Revenge, seed.
    #[uniform(0)]
    kind: Vec4,
}

/// Loose pixels. The mesh carries their colors.
#[derive(Asset, AsBindGroup, Clone, TypePath)]
struct Bits {
    #[uniform(0)]
    unused: Vec4,
}

macro_rules! flat {
    ($Kind:ty, $file:literal) => {
        impl Material for $Kind {
            fn fragment_shader() -> ShaderRef {
                concat!("embedded://isometric/rendering/shaders/", $file).into()
            }
            fn alpha_mode(&self) -> AlphaMode {
                AlphaMode::Blend
            }
            /// Whole pixels, no blending. The alpha tells the post-process to keep their color.
            fn specialize(
                _: &MaterialPipeline,
                descriptor: &mut RenderPipelineDescriptor,
                _: &MeshVertexBufferLayoutRef,
                _: MaterialPipelineKey<Self>,
            ) -> Result<(), SpecializedMeshPipelineError> {
                for target in descriptor.fragment.iter_mut().flat_map(|f| f.targets.iter_mut()).flatten() {
                    target.blend = None;
                }
                Ok(())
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
flat!(Smear, "smear.wesl");
flat!(Bits, "bits.wesl");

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
        let mesh = meshes.add(ribbon(&[]));
        let material = smears.add(Smear {
            tones: [Vec4::ZERO; 3],
            kind: Vec4::X * blue,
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

/// Newest slice last. Across: root to point. Along: how old.
fn ribbon(slices: &[Slice]) -> Mesh {
    // A mesh without corners is not allowed, so hide one flat triangle in it.
    let mut points = vec![[0.; 3]; 3];
    let mut uvs = vec![[1., 0.]; 3];
    let mut index: Vec<u32> = vec![0, 1, 2];
    for (n, slice) in slices.iter().enumerate() {
        let base = points.len() as u32;
        points.extend([slice.root.to_array(), slice.tip.to_array()]);
        let age = (slice.age / SMEAR).clamp(0., 1.);
        uvs.extend([[age, 0.], [age, 1.]]);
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
    let steps = (turn / 9.).max(from.0.distance(to.0) / 1.5).ceil().clamp(1., 24.) as usize;
    (1..=steps)
        .map(|n| {
            let t = n as f32 / steps as f32;
            let grip = from.2.lerp(to.2, t) + swing(view, from.0, to.0, out, t);
            let way = swing(view, from.1, to.1, out, t);
            Slice {
                root: grip + way * ROOT,
                tip: grip + way * long,
                age: (1. - t) * SMEAR * 0.45,
            }
        })
        .collect()
}

fn follow(
    time: Res<Time>,
    mut air: ResMut<Air>,
    player: Query<(&GlobalTransform, &State, &Revenge, Has<RecoverPhase>), With<Player>>,
    mut daggers: Query<(&mut Dagger, &GlobalTransform)>,
    mut camera: Query<(&Transform, &mut PixelPostProcessSettings), With<PixelWorldCamera>>,
    mut shown: Query<&mut Visibility, Without<Dagger>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut smears: ResMut<Assets<Smear>>,
    mut toons: ResMut<Assets<ToonMaterial>>,
) {
    let (Ok((camera, mut style)), Ok((body, state, rage, resting))) = (camera.single_mut(), player.single())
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
    let level = (rage.amount / rage.total.max(1.)).clamp(0., 1.);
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
        let travelled = moved + middle.distance(last.2);
        // Only the blade that cuts draws a line: red, then blue, then both.
        let cuts = match state {
            _ if resting => false,
            State::Attacking(0) => side == 0 && moved > 5.,
            State::Attacking(1) => side == 1 && moved > 5.,
            State::Attacking(_) => moved > 5.,
            // The way into the dash is no cut, only the flight is.
            State::Dashing => way.angle_between(last.1) < 0.6,
            _ => false,
        };
        if cuts && !jumped && travelled > 1.2 {
            dagger.slices.extend(sweep(&view, last, now, long));
        }
        lines[side] = Some((grip + way * ROOT, tip, way));

        let beat = (clock * 12.).floor();
        // Calm most of the time, wilder with Rage and in a cut.
        let wild = (0.55 + 0.75 * level) * if revenge { 1.5 } else { 1. };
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
                    size: between(rng, 1.5, 3.5),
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
            let knots = match (side, n) {
                (0, 0) => 6 + (4. * level) as usize,
                (0, _) => 4 + (2. * level) as usize,
                (_, 0) if revenge => 5,
                _ => 0,
            };
            let root = grip + way * long * [0.93, 0.66][n] + back * 0.7;
            if plume.len() != knots || jumped {
                *plume = (0..knots).map(|i| root + view.up * i as f32 * 0.6).collect();
            }
            let mut before = root;
            for (i, knot) in plume.iter_mut().enumerate() {
                let i = i as f32;
                let curl = (clock * 5.5 - i * 0.95 + n as f32 * 2.).sin() * (0.2 + 0.15 * i);
                let wanted = before + view.up * 0.66 + view.right * curl + back * 0.12;
                *knot += (wanted - *knot) * (1. - (-26. * dt).exp());
                *knot = before + (*knot - before).clamp_length_max(1.15);
                before = *knot;
            }
            let fat = [3.6, 2.7][n] + 1.2 * level;
            for i in 1..knots {
                let t = i as f32 / knots as f32;
                // Lumps that change a few times a second. The end falls apart.
                let lump = ((beat * 0.5).floor() * 1.7 + i as f32 * 2.9 + n as f32).sin();
                let pixels = (fat * (1.15 - t) + 0.9 * lump).round().max(1.);
                if t > 0.55 && lump < -0.1 {
                    continue;
                }
                let (a, b) = (plume[i - 1], plume[i]);
                let steps = (a.distance(b) / PIXEL / 2.).ceil().max(1.);
                for step in 0..steps as usize {
                    // Behind him when both are in the same place, never over his face.
                    let at = a.lerp(b, step as f32 / steps) - view.back * 3.;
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
                    size: if rng.f32() < 0.35 { 2. } else { 1. },
                    seed: rng.f32(),
                    revenge,
                });
            }
        }
        if blue || revenge {
            let share = if blue { 1. } else { 0.5 };
            for _ in 0..owe(2, 2.2 * share, 16. * share) {
                let from = between(rng, ROOT, long * 0.75);
                arcs.push(Arc {
                    side,
                    from,
                    to: (from + between(rng, 2., 4.5)).min(long + 0.6),
                    out: between(rng, 0.7, 1.7) * if rng.f32() < 0.5 { -1. } else { 1. },
                    age: 0.,
                    life: between(rng, 0.08, 0.16),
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
        let power = (0.42 + 0.33 * level + 0.35 * heat) * waver;
        if let Some(mut toon) = toons.get_mut(&dagger.material) {
            let swing = if cutting { heat } else { 0. };
            let next = Vec4::new(1. + side as f32, level, f32::from(revenge), (swing * 8.).round() / 8.);
            if toon.extension.dagger != next {
                toon.extension.dagger = next;
            }
        }
        style.daggers[2 * side] = (grip + way * ROOT * 0.5).extend(power);
        style.daggers[2 * side + 1] = tip.extend(if revenge { 2. } else { side as f32 });

        let (id, mesh, material) = &trails[side];
        let visible = dagger.slices.len() > 1;
        if let Ok(mut shown) = shown.get_mut(*id) {
            shown.set_if_neq(if visible { Visibility::Visible } else { Visibility::Hidden });
        }
        if visible {
            let _ = meshes.insert(mesh, ribbon(&dagger.slices));
            let paints = match (revenge, side) {
                (true, _) => colors().both_blades.smear,
                (_, 0) => colors().red_blade.smear,
                _ => colors().blue_blade.smear,
            };
            if let Some(mut material) = smears.get_mut(material) {
                material.tones = paints.map(|paint| paint.linear().extend(1.));
                material.kind = Vec4::new(side as f32, f32::from(revenge), (beat % 61.) * 0.37, level);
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
        for pair in corners.windows(2) {
            let steps = (pair[0].distance(pair[1]) / PIXEL).ceil().max(1.) as usize;
            for n in 0..steps {
                let at = pair[0].lerp(pair[1], n as f32 / steps as f32);
                dots.square(&view, at, 1., paint[usize::from(arc.age < arc.life * 0.7)], 0., 0.);
            }
        }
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
