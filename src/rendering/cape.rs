//! Hangs the cape from `player/cape.rs` on his skeleton and draws it. It is drawn in held
//! steps like he is, but the cloth itself never stops moving in between.
use bevy::{
    asset::{AssetEventSystems, RenderAssetUsages},
    camera::visibility::NoFrustumCulling,
    image::ImageLoaderSettings,
    light::{NotShadowCaster, NotShadowReceiver},
    mesh::{Indices, MeshVertexBufferLayoutRef, PrimitiveTopology},
    pbr::{MaterialPipeline, MaterialPipelineKey},
    prelude::*,
    render::render_resource::{AsBindGroup, RenderPipelineDescriptor, SpecializedMeshPipelineError},
    shader::ShaderRef,
    transform::TransformSystems,
};

use super::{feedback::Flash, plugin::PixelWorldCamera, repaint::HeroPaint, ToonRamp};
use crate::{
    animation::PoseStyle,
    colors::Recolored,
    attack::{AttackPhase, ChargePhase, RecoverPhase},
    layers::world_z,
    movement::easing::EaseTo,
    player::{
        cape::{
            down, id, nearest_turn, side, strips, Air, Body, Cape, Feel, Shape, Strip, COLS, ROWS,
        },
        hood::HoodOff,
        Player, PlayerVisual,
    },
    state::State,
    stats::Revenge,
    GameState,
};

/// From the middle of the player down to his feet.
const FEET: Vec3 = Vec3::new(0., 0., world_z::MAP - world_z::PLAYER);
/// Further than this in one frame is a new floor, not a move.
const LONGEST: f32 = 60.;
/// Faster down than this is a fall, in units a second.
const FALLING: f32 = 25.;
/// In Revenge the cloth is this much longer, and this wind has it, in units a second.
const LOOSE: f32 = 1.4;
const WIND: f32 = 26.;
/// How long it keeps flying after a dash or a fall.
const LANDING: f32 = 0.45;

pub(super) fn register(app: &mut App) {
    bevy::asset::embedded_asset!(app, "shaders/cape.wesl");
    app.add_plugins(MaterialPlugin::<Cloth>::default())
        .add_systems(Startup, setup)
        .add_systems(Update, repaint.run_if(on_message::<Recolored>))
        .add_systems(
            PostUpdate,
            wear.after(TransformSystems::Propagate)
                .before(AssetEventSystems)
                .run_if(in_state(GameState::InGame)),
        )
        .add_systems(OnExit(GameState::InGame), take_off);
}

/// A bone of his that the cape has to know about.
#[derive(Component, Clone, Copy)]
pub(crate) struct Joint(usize);

impl Joint {
    pub fn called(name: &str) -> Option<Self> {
        ["pelvis", "neck", "head", "upper.L", "upper.R", "foot.L", "foot.R"]
            .iter()
            .position(|joint| *joint == name)
            .map(Self)
    }
}

#[derive(Asset, AsBindGroup, Clone, TypePath)]
struct Cloth {
    #[texture(0)]
    cloth: Handle<Image>,
    #[texture(1)]
    paint: Handle<Image>,
    // In Revenge, the column he flashes in.
    #[uniform(2)]
    look: Vec4,
}

impl Material for Cloth {
    fn fragment_shader() -> ShaderRef {
        "embedded://isometric/rendering/shaders/cape.wesl".into()
    }

    fn prepass_fragment_shader() -> ShaderRef {
        "embedded://isometric/rendering/shaders/cape.wesl".into()
    }

    fn alpha_mode(&self) -> AlphaMode {
        AlphaMode::Mask(0.5)
    }

    /// Both sides of it show.
    fn specialize(
        _: &MaterialPipeline,
        descriptor: &mut RenderPipelineDescriptor,
        _: &MeshVertexBufferLayoutRef,
        _: MaterialPipelineKey<Self>,
    ) -> Result<(), SpecializedMeshPipelineError> {
        descriptor.primitive.cull_mode = None;
        Ok(())
    }

    fn enable_shadows() -> bool {
        false
    }
}

#[derive(Component)]
struct Cloak;

fn setup(
    mut commands: Commands,
    assets: Res<AssetServer>,
    paint: Res<HeroPaint>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut cloths: ResMut<Assets<Cloth>>,
) {
    commands.spawn((
        Cloak,
        Mesh3d(meshes.add(Sheets::default().mesh())),
        MeshMaterial3d(cloths.add(Cloth {
            // Its values are numbers, not colors.
            cloth: assets
                .load_builder()
                .with_settings(|image: &mut ImageLoaderSettings| image.is_srgb = false)
                .load("models/player/cape.png"),
            paint: paint.cape.clone(),
            look: Vec4::ZERO,
        })),
        Transform::default(),
        Visibility::Hidden,
        NoFrustumCulling,
        NotShadowCaster,
        NotShadowReceiver,
    ));
}

/// `repaint.rs` changed the picture, touching the material sends it to the screen.
fn repaint(mut cloths: ResMut<Assets<Cloth>>) {
    for _ in cloths.iter_mut() {}
}

fn take_off(mut cloak: Query<&mut Visibility, With<Cloak>>) {
    for mut shown in &mut cloak {
        *shown = Visibility::Hidden;
    }
}

/// How he stands, measured from his feet and turned so that he looks along x.
#[derive(Clone, Copy)]
struct Stance([Vec3; 7]);

impl Stance {
    fn lerp(self, to: Self, t: f32) -> Self {
        Self(std::array::from_fn(|i| self.0[i].lerp(to.0[i], t)))
    }

    /// The same stance somewhere in the world. `last` is where his chest pointed before.
    fn body(self, look: f32, at: Vec3, floor: f32, last: f32) -> Body {
        let turn = Quat::from_rotation_z(look);
        let [hips, neck, head, left, right, foot_l, foot_r] = self.0.map(|p| turn * p);
        let right = (right - left).normalize_or(turn * Vec3::NEG_Y);
        // On his side in a flip his chest points up or down, so keep the old way.
        let yaw = if right.truncate().length() > 0.35 { right.x.atan2(-right.y) } else { last };
        Body {
            at,
            floor,
            yaw,
            right,
            hips,
            neck,
            head,
            feet: [foot_l, foot_r],
        }
    }
}

/// What he is doing, as far as the cape cares.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Act {
    Stand,
    Walk,
    /// How far he is, zero to one.
    Dash(f32),
    Cut,
    Flip,
    FlipLands,
    /// Into a portal, or out of one.
    Fall,
}

impl Act {
    fn shape(self, since_flight: f32, revenge: bool) -> Shape {
        match self {
            Act::Walk => Shape::Run,
            Act::Dash(t) if t >= 0.62 => Shape::Land,
            Act::Dash(t) if t >= 1. / 3. => Shape::Dash,
            // He crouches first, and the cloth is already swept back.
            Act::Dash(_) | Act::Cut => Shape::Slash,
            Act::Flip => Shape::Spin,
            Act::FlipLands => Shape::Land,
            Act::Stand if since_flight < LANDING => Shape::Land,
            Act::Fall => Shape::Rise,
            _ if revenge => Shape::Wind,
            _ => Shape::Hang,
        }
    }

    /// Drawings a second when his own pose stays the same. A new pose always gets a new one.
    fn rate(self, calm: bool) -> f32 {
        match self {
            Act::Stand if calm => 6.,
            Act::Stand | Act::Walk => 10.,
            Act::Cut | Act::FlipLands | Act::Fall => PoseStyle::ATTACK_FPS,
            Act::Dash(_) | Act::Flip => 24.,
        }
    }
}

struct Worn {
    owner: Entity,
    cape: Cape,
    strips: Vec<Strip>,
    /// Where he looks and how he stands, a moment behind so that the cloth feels a pull, not a cut.
    look: f32,
    stance: Stance,
    body: Body,
    /// The same net a moment ago, from his feet. The black rags hang on it, so they trail behind.
    late: Vec<Vec3>,
    act: Act,
    /// Seconds in this act, and since the last dash or fall.
    age: f32,
    since_flight: f32,
    air: Air,
    /// Right on the screen, on the floor, and which way along it the wind blows in Revenge.
    screen: Vec3,
    lee: f32,
    hold: f32,
    /// His neck and shoulders in the last drawing.
    drawn: Option<[Vec3; 3]>,
}

impl Worn {
    fn new(owner: Entity, stance: Stance, look: f32, at: Vec3, floor: f32) -> Self {
        let strips = strips();
        let body = stance.body(look, at, floor, look);
        let cape = Cape::new(body, Feel::default(), &strips);
        Self {
            owner,
            late: cape.at.iter().map(|p| *p - at).collect(),
            cape,
            strips,
            look,
            stance,
            body,
            act: Act::Stand,
            age: 1.,
            since_flight: LANDING,
            air: Air::default(),
            screen: Vec3::X,
            lee: 1.,
            hold: 0.,
            drawn: None,
        }
    }

    fn advance(&mut self, act: Act, stance: Stance, look: f32, at: Vec3, floor: f32, revenge: bool, dt: f32) {
        if std::mem::discriminant(&act) != std::mem::discriminant(&self.act) {
            self.age = 0.;
            self.hold = 0.;
        }
        self.act = act;
        self.age += dt;
        self.since_flight = if matches!(act, Act::Dash(_) | Act::Fall) { 0. } else { self.since_flight + dt };
        // A flip is one quick turn, the cloth has to go all the way around with him.
        let ease = |speed: f32| if act == Act::Flip { 1. } else { 1. - (-dt * speed).exp() };
        self.look = nearest_turn(look, self.look);
        self.look += (look - self.look) * ease(26.);
        self.stance = self.stance.lerp(stance, ease(42.));
        let mut body = self.stance.body(self.look, at, floor, self.body.yaw);
        body.yaw = nearest_turn(self.body.yaw, body.yaw);
        self.body = body;

        // From in front of him, but always across the screen, so that the cloth is never hidden behind him.
        let back = -body.forward();
        if back.dot(self.screen) * self.lee < -0.35 {
            self.lee = -self.lee;
        }
        let way = (back * 0.6 + self.screen * self.lee * 0.8).normalize_or(back);
        let wind = if revenge { way * WIND + Vec3::Z * 5. } else { Vec3::ZERO };
        self.air.gust = if revenge { 0.5 } else { 0. };
        self.air.wind = self.air.wind.lerp(wind, 1. - (-dt * 5.).exp());
        self.cape.loosen(if revenge { LOOSE } else { 1. }, dt);
        self.cape.update(body, act.shape(self.since_flight, revenge), self.air, dt);
        let follow = 1. - (-dt * 9.).exp();
        for (late, now) in self.late.iter_mut().zip(&self.cape.at) {
            *late = late.lerp(*now - at, follow);
        }
        self.hold -= dt;
    }

    /// The cloth from his feet, moved so that the collar sits on him exactly as he is drawn.
    fn fitted(&self, net: impl Iterator<Item = Vec3>, exact: &Body, look: f32) -> Vec<Vec3> {
        let turn = Quat::from_rotation_z(look - self.look);
        let mut net: Vec<Vec3> = net.map(|p| turn * p).collect();
        for c in 0..COLS {
            let slip = exact.anchor(side(c), self.cape.feel.collar) - net[id(c, 0)];
            for r in 0..ROWS {
                net[id(c, r)] += slip * (1. - down(r));
            }
        }
        net
    }

    fn draw(&mut self, stance: Stance, look: f32, toward: Vec3) -> Mesh {
        let exact = stance.body(look, Vec3::ZERO, 0., self.body.yaw);
        let net = self.fitted(self.cape.at.iter().map(|p| *p - self.body.at), &exact, look);
        let late = self.fitted(self.late.iter().copied(), &exact, look);
        let mut sheets = Sheets::default();
        for strip in &self.strips {
            sheets.banner(&net, strip, toward);
        }
        // Do we see the outside of the cape?
        let outside = (0..COLS - 6)
            .step_by(3)
            .map(|c| {
                let p = |c: usize, r: usize| net[id(c, r)];
                let normal = (p(c + 5, 5) - p(c, 5)).cross(p(c, 10) - p(c, 5));
                normal.normalize_or_zero().dot(toward)
            })
            .sum::<f32>()
            < 0.;
        // The rags stay on his side of the banners, whatever the wind does.
        let below = toward * if outside { -1.8 } else { 1. };
        for n in 0..RAGS.len() {
            sheets.rag(&late, &self.strips, n, &exact, below, toward);
        }
        sheets.mesh()
    }
}

fn act(
    state: State,
    ease: Option<&EaseTo>,
    charge: Option<&ChargePhase>,
    strikes: bool,
    recover: Option<&RecoverPhase>,
) -> Act {
    let resting = recover.map_or(1., |phase| phase.timer.fraction());
    match state {
        State::Walking => Act::Walk,
        State::Dashing => Act::Dash(ease.map_or(1., |e| (e.elapsed / e.duration).clamp(0., 1.))),
        State::Attacking(3) => match charge.map(|phase| phase.timer.fraction()) {
            Some(t) if t > 0.12 => Act::Flip,
            Some(_) => Act::Stand,
            None if strikes || resting < 0.3 => Act::FlipLands,
            None => Act::Stand,
        },
        State::Attacking(_) if charge.is_some() || strikes || resting < 0.4 => Act::Cut,
        _ => Act::Stand,
    }
}

fn wear(
    time: Res<Time>,
    style: Res<PoseStyle>,
    flash: Res<Flash>,
    hood: Res<HoodOff>,
    players: Query<
        (
            Entity,
            &Transform,
            &State,
            &Revenge,
            Option<&EaseTo>,
            Option<&ChargePhase>,
            Has<AttackPhase>,
            Option<&RecoverPhase>,
        ),
        With<Player>,
    >,
    pivots: Query<&GlobalTransform, (With<PlayerVisual>, Without<Cloak>)>,
    joints: Query<(&Joint, &GlobalTransform), Without<Cloak>>,
    camera: Query<&Transform, (With<PixelWorldCamera>, Without<Player>, Without<Cloak>)>,
    mut cloak: Query<
        (
            &Mesh3d,
            &MeshMaterial3d<Cloth>,
            &mut Transform,
            &mut GlobalTransform,
            &mut Visibility,
        ),
        (With<Cloak>, Without<Player>),
    >,
    mut meshes: ResMut<Assets<Mesh>>,
    mut cloths: ResMut<Assets<Cloth>>,
    mut worn: Local<Option<Worn>>,
    mut revenged: Local<bool>,
) {
    let Ok((mesh, cloth, mut local, mut global, mut shown)) = cloak.single_mut() else {
        return;
    };
    let mut found = [None; 7];
    for (joint, place) in &joints {
        found[joint.0] = Some(place.translation());
    }
    let (Ok((owner, middle, &state, rage, ease, charge, strikes, recover)), Ok(pivot), Ok(camera)) =
        (players.single(), pivots.single(), camera.single())
    else {
        *worn = None;
        shown.set_if_neq(Visibility::Hidden);
        return;
    };
    if found.iter().any(Option::is_none) {
        shown.set_if_neq(Visibility::Hidden);
        return;
    }
    // He is drawn on whole pixels, the cloth moves with where he really is.
    let feet = pivot.translation() + FEET;
    let ahead = pivot.rotation() * Vec3::Z;
    let look = ahead.y.atan2(ahead.x);
    let unturn = Quat::from_rotation_z(-look);
    let stance = Stance(found.map(|p| unturn * (p.unwrap() - feet)));
    let at = middle.translation + FEET;
    // Falling into a portal there is nothing to lie on.
    let below = at.z < world_z::MAP - 1.;
    let floor = if below { f32::NEG_INFINITY } else { world_z::MAP };
    let dt = time.delta_secs().min(0.05);

    if worn.as_ref().is_some_and(|worn| worn.owner != owner) {
        *worn = None;
    }
    let worn = worn.get_or_insert_with(|| Worn::new(owner, stance, look, at, floor));
    let jump = at - worn.body.at;
    let jumps = jump.length() > LONGEST;
    if jumps {
        // A new floor loads in the middle of his fall. The cloth must not notice.
        worn.cape.carry(jump);
        worn.body.at = at;
    }
    let falls = below || (jumps && worn.act == Act::Fall) || worn.body.at.z - at.z > FALLING * dt.max(0.001);
    let act = if falls { Act::Fall } else { act(state, ease, charge, strikes, recover) };
    worn.screen = (camera.rotation * Vec3::X).with_z(0.).normalize_or(Vec3::X);
    worn.advance(act, stance, look, at, floor, rage.active, dt);

    shown.set_if_neq(Visibility::Visible);
    let place = Transform::from_translation(feet);
    if *local != place {
        *local = place;
        *global = place.into();
    }
    let turn = Quat::from_rotation_z(look);
    let pose = [1, 3, 4].map(|n| turn * stance.0[n]);
    let same = |last: [Vec3; 3]| last.iter().zip(&pose).all(|(a, b)| a.distance(*b) < 0.02);
    let calm = worn.age > 0.8;
    if *style == PoseStyle::Smooth
        || worn.hold <= 0.
        || *revenged != rage.active
        || !worn.drawn.is_some_and(same)
    {
        worn.hold = 1. / act.rate(calm);
        worn.drawn = Some(pose);
        let _ = meshes.insert(&mesh.0, worn.draw(stance, look, *camera.back()));
    }
    *revenged = rage.active;
    let hit = match flash.tone() {
        Some(ToonRamp::Ivory) => 6.,
        Some(_) => 7.,
        None => 0.,
    };
    let wanted = Vec4::new((rage.active || hood.0) as u8 as f32, hit, 0., 0.);
    if cloths.get(&cloth.0).is_some_and(|cloth| cloth.look != wanted) {
        if let Some(mut cloth) = cloths.get_mut(&cloth.0) {
            cloth.look = wanted;
        }
    }
}

// ------------------------------------------------------------------------------ The cloth as a mesh

/// The black rags below: place across, width, reach, and how far they swing out to one side.
const RAGS: [(f32, f32, f32, f32); 5] = [
    (0.86, 0.24, 1.02, 1.2),
    (0.62, 0.22, 0.92, 0.2),
    (0.02, 0.18, 0.90, -1.6),
    (0.36, 0.22, 1.0, -0.3),
    (0.99, 0.16, 0.86, 2.4),
];
/// The top of the cape lies this far behind the cloth of his hood.
const UNDER: f32 = 1.8;

/// Sheets of cloth, each one a grid of points.
#[derive(Default)]
struct Sheets {
    points: Vec<Vec3>,
    normals: Vec<Vec3>,
    uvs: Vec<Vec2>,
    index: Vec<u32>,
}

impl Sheets {
    /// One strip from the collar down, as wide as the rips beside it allow.
    fn banner(&mut self, net: &[Vec3], strip: &Strip, toward: Vec3) {
        const LONG: usize = 44;
        let across = (strip.to - strip.from + 1).max(3) * 2;
        let ease = |t: f32| t * t * (3. - 2. * t);
        let open = |v: f32, slit: f32| ease(((v - slit) * (ROWS - 1) as f32).clamp(0., 1.));
        let (mut points, mut uvs) = (Vec::new(), Vec::new());
        for j in 0..=LONG {
            let v = j as f32 / LONG as f32 * 0.96;
            let (left, right) = strip.sides(v);
            let under = toward * -UNDER * (1. - ease(((v - 0.12) / 0.26).clamp(0., 1.)));
            for i in 0..=across {
                let t = i as f32 / across as f32;
                let u = left + (right - left) * t;
                let apart = open(v, strip.left) * (1. - t) + open(v, strip.right) * t;
                let mut p = place(net, (0, COLS - 1), u, v);
                if apart > 0. {
                    p = p.lerp(place(net, (strip.from, strip.to), u, v), apart);
                }
                points.push(p + under);
                uvs.push(Vec2::new(u, v));
            }
        }
        self.grid(points, uvs, across + 1, toward);
    }

    fn rag(&mut self, net: &[Vec3], strips: &[Strip], n: usize, body: &Body, below: Vec3, toward: Vec3) {
        const LONG: usize = 24;
        const WIDE: usize = 5;
        let (u, wide, reach, swing) = RAGS[n];
        let column = (u * (COLS - 1) as f32) as usize;
        let span = strips
            .iter()
            .find(|s| s.to >= column)
            .map_or((0, COLS - 1), |s| (s.from, s.to));
        let (mut points, mut uvs) = (Vec::new(), Vec::new());
        for j in 0..=LONG {
            let t = j as f32 / LONG as f32;
            let v = 0.38 + (reach - 0.38) * t;
            for i in 0..=WIDE {
                let s = i as f32 / WIDE as f32;
                let p = place(net, span, u + (s - 0.5) * wide, v);
                // Closer to his body than the banners, and spreading out at the ends.
                points.push(
                    p - body.back() * 0.9 * t.min(0.5) - Vec3::Z * 0.8 * t
                        + body.right * swing * t * t
                        + below,
                );
                uvs.push(Vec2::new(2. + (n as f32 + 0.04 + 0.92 * s) / RAGS.len() as f32, t));
            }
        }
        self.grid(points, uvs, WIDE + 1, toward);
    }

    fn grid(&mut self, points: Vec<Vec3>, uvs: Vec<Vec2>, w: usize, toward: Vec3) {
        let (base, h) = (self.points.len(), points.len() / w);
        // Light from the wider surface. Single small faces would only make noise.
        let reach = (w / 3).clamp(2, 6);
        self.normals.extend((0..points.len()).map(|k| {
            let (i, j) = (k % w, k / w);
            let p = |i: usize, j: usize| points[j * w + i];
            let across = p((i + reach).min(w - 1), j) - p(i.saturating_sub(reach), j);
            let long = p(i, (j + 5).min(h - 1)) - p(i, j.saturating_sub(5));
            let normal = across.cross(long).normalize_or(toward);
            // We always look at the side that faces us.
            if normal.dot(toward) < 0. { -normal } else { normal }
        }));
        self.points.extend(points);
        self.uvs.extend(uvs);
        for j in 0..h - 1 {
            for i in 0..w - 1 {
                let k = base + j * w + i;
                self.index
                    .extend([k, k + 1, k + w + 1, k, k + w + 1, k + w].map(|k| k as u32));
            }
        }
    }

    fn mesh(mut self) -> Mesh {
        if self.points.is_empty() {
            // A mesh without corners is not allowed.
            self.points = vec![Vec3::ZERO; 3];
            self.normals = vec![Vec3::Z; 3];
            self.uvs = vec![Vec2::ZERO; 3];
            self.index = vec![0, 1, 2];
        }
        Mesh::new(PrimitiveTopology::TriangleList, RenderAssetUsages::default())
            .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.points)
            .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normals)
            .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, self.uvs)
            .with_inserted_indices(Indices::U32(self.index))
    }
}

fn curve(p: [Vec3; 4], t: f32) -> Vec3 {
    0.5 * (2. * p[1]
        + (p[2] - p[0]) * t
        + (2. * p[0] - 5. * p[1] + 4. * p[2] - p[3]) * t * t
        + (3. * p[1] - p[0] - 3. * p[2] + p[3]) * t * t * t)
}

/// A place on the cloth, zero to one across and down. Only the columns of `span` count,
/// so strips come apart below a slit.
fn place(net: &[Vec3], span: (usize, usize), u: f32, v: f32) -> Vec3 {
    let (lo, hi) = (span.0 as i32, span.1 as i32);
    let get = |c: i32, r: i32| {
        // Past the edge, continue in a straight line.
        let at = |c: i32, r: i32| net[id(c.clamp(lo, hi) as usize, r as usize)];
        let (cc, rr) = (c.clamp(lo, hi), r.clamp(0, ROWS as i32 - 1));
        if c != cc {
            at(cc, rr) * 2. - at(cc - (c - cc), rr)
        } else if r != rr {
            at(cc, rr) * 2. - at(cc, rr - (r - rr))
        } else {
            at(cc, rr)
        }
    };
    let (x, y) = (u * (COLS - 1) as f32, v * (ROWS - 1) as f32);
    let c = (x.floor() as i32).clamp(lo, (hi - 1).max(lo));
    let r = (y as i32).min(ROWS as i32 - 2);
    let line = |r: i32| curve([-1, 0, 1, 2].map(|i| get(c + i, r)), x - c as f32);
    curve([-1, 0, 1, 2].map(|i| line(r + i)), y - r as f32)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Upright, looking along x.
    fn upright() -> Stance {
        let p = Vec3::new;
        Stance([
            p(0., 0., 7.6), p(1.2, 0., 12.6), p(1.8, 0., 13.4),
            p(1., 2., 12.), p(1., -2., 12.), p(2., 1.5, 0.), p(-1.5, -1.5, 0.),
        ])
    }

    #[test]
    fn his_chest_points_where_he_looks_even_on_his_side() {
        for look in [0., 1.3, -2.8] {
            let body = upright().body(look, Vec3::ZERO, 0., 9.);
            assert!((nearest_turn(look, body.yaw) - look).abs() < 1e-3);
            assert!(body.back().dot(body.forward()) < -0.8);
        }
        // Lying on his side the shoulders stand above each other.
        let side = Stance(upright().0.map(|p| Quat::from_rotation_x(1.57) * p));
        assert_eq!(side.body(0., Vec3::ZERO, 0., 9.).yaw, 9.);
    }

    #[test]
    fn the_collar_stays_on_him_while_he_turns_around() {
        let mut worn = Worn::new(Entity::PLACEHOLDER, upright(), 0., Vec3::ZERO, 0.);
        let look = 3.;
        worn.advance(Act::Walk, upright(), look, Vec3::ZERO, 0., false, 1. / 60.);
        assert!(worn.look < 2.);
        let exact = upright().body(look, Vec3::ZERO, 0., 0.);
        let net = worn.fitted(worn.cape.at.iter().copied(), &exact, look);
        for c in 0..COLS {
            let collar = exact.anchor(side(c), worn.cape.feel.collar);
            assert!(net[id(c, 0)].distance(collar) < 1e-3);
        }
        let mesh = worn.draw(upright(), look, Vec3::new(0.6, -0.6, 0.5).normalize());
        assert!(mesh.count_vertices() > 1000);
    }
}
