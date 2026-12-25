//! The cape: a small net of points that hangs from his shoulders.
//!
//! Physics gives it weight, wind and delay. A drawn "shape" for each move pulls it towards a
//! strong silhouette, so it never turns into mush. Z is up, in world units.
//! `rendering/cape.rs` puts it on him.
use bevy::math::{Quat, Vec2, Vec3};
use std::f32::consts::{FRAC_PI_2, TAU};

pub(crate) const COLS: usize = 36;
pub(crate) const ROWS: usize = 12;
const STEP: f32 = 1.0 / 240.0;
const N: usize = COLS * ROWS;

/// Everything worth tuning by hand.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Feel {
    length: f32,
    pub(crate) collar: f32,
    hem: f32,
    gravity: f32,
    /// Push of air on the flat side of the cloth, and along it.
    sail: f32,
    skin: f32,
    /// How hard moving air makes it flap.
    flap: f32,
    damping: f32,
    /// How stiff the cloth is against folding.
    fold: f32,
    /// How much loose strips resist twisting.
    flat: f32,
    /// Pull towards the drawn shape. Zero is pure physics.
    shape: f32,
    /// How much of his turning the cloth takes along at once.
    turn: f32,
    /// The cloth never feels him move faster than this.
    top_speed: f32,
}

impl Default for Feel {
    fn default() -> Self {
        Self {
            length: 9.8,
            collar: 3.0,
            hem: 4.8,
            gravity: 140.0,
            sail: 0.16,
            skin: 1.8,
            flap: 0.30,
            damping: 1.6,
            fold: 0.15,
            flat: 0.7,
            shape: 1.0,
            turn: 0.75,
            top_speed: 95.0,
        }
    }
}

/// Where the cloth wants to go in each move.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Shape {
    /// Only weight and wind.
    Hang,
    /// Streams behind, rolling.
    Run,
    /// Straight back, like a speed line.
    Dash,
    /// The held pose after a dash: open and sinking.
    Land,
    /// Swept back and kept open while he cuts.
    Slash,
    /// Thrown wide by a turn.
    Spin,
    /// Climbs and burns, in a fall.
    Rise,
    /// Revenge: the wind has it.
    Wind,
}

/// His body at one moment, as far as the cape cares. Everything is measured from `at`, the floor below him.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Body {
    pub(crate) at: Vec3,
    /// Nothing hangs lower than this.
    pub(crate) floor: f32,
    /// Where his chest points.
    pub(crate) yaw: f32,
    /// From his left shoulder to his right one. Not level while he flips.
    pub(crate) right: Vec3,
    pub(crate) hips: Vec3,
    pub(crate) neck: Vec3,
    pub(crate) head: Vec3,
    /// Left, right.
    pub(crate) feet: [Vec3; 2],
}

impl Body {
    pub(crate) fn forward(&self) -> Vec3 {
        Vec3::new(self.yaw.cos(), self.yaw.sin(), 0.0)
    }
    pub(crate) fn neck(&self) -> Vec3 {
        self.at + self.neck
    }
    pub(crate) fn head(&self) -> Vec3 {
        self.at + self.head
    }
    pub(crate) fn spine(&self) -> Vec3 {
        (self.neck - self.hips).normalize_or(Vec3::Z)
    }
    pub(crate) fn back(&self) -> Vec3 {
        self.right.cross(self.spine()).normalize_or(-self.forward())
    }
    /// Where the collar sits. `u` goes from -1 on his left to 1 on his right.
    pub(crate) fn anchor(&self, u: f32, collar: f32) -> Vec3 {
        let a = u * 1.35;
        self.neck() + self.right * collar * a.sin() / 1.35_f32.sin() + self.back() * 2.9 * a.cos()
            - self.spine() * (1.0 + 1.1 * u * u)
    }
    /// Start, end, thickness.
    pub(crate) fn solids(&self) -> [(Vec3, Vec3, f32); 5] {
        let (r, b, hips) = (self.right, self.back(), self.at + self.hips);
        let chest = self.neck() - self.spine() * 1.0;
        let [left, right] = self.feet.map(|f| self.at + f + Vec3::Z);
        [
            // His back is round, so the cloth rests a little behind the bones.
            (hips - r * 1.0 + b * 0.4, chest - r * 1.7 + b * 0.8, 2.1),
            (hips + r * 1.0 + b * 0.4, chest + r * 1.7 + b * 0.8, 2.1),
            (hips - r * 1.2, left, 1.5),
            (hips + r * 1.2, right, 1.5),
            (self.head() + Vec3::Z * 0.8, self.head() + Vec3::Z * 1.8, 2.3),
        ]
    }
    fn mix(a: &Self, b: &Self, t: f32) -> Self {
        Self { at: a.at.lerp(b.at, t), ..a.ease(b, t) }
    }
    /// Closer to another pose, but still in his own place.
    pub(crate) fn ease(&self, to: &Self, t: f32) -> Self {
        Self {
            at: self.at,
            floor: to.floor,
            yaw: self.yaw + (to.yaw - self.yaw) * t,
            right: self.right.lerp(to.right, t).normalize_or(to.right),
            hips: self.hips.lerp(to.hips, t),
            neck: self.neck.lerp(to.neck, t),
            head: self.head.lerp(to.head, t),
            feet: [self.feet[0].lerp(to.feet[0], t), self.feet[1].lerp(to.feet[1], t)],
        }
    }
}

#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Air {
    pub(crate) wind: Vec3,
    /// Zero is steady, one is wild.
    pub(crate) gust: f32,
}

impl Air {
    pub(crate) fn at(&self, p: Vec3, t: f32) -> Vec3 {
        let speed = self.wind.length();
        if speed < 0.01 {
            return Vec3::ZERO;
        }
        let dir = self.wind / speed;
        // Gusts travel with the wind, so they cross the cloth instead of hitting it all at once.
        let s = t - p.dot(dir) / speed.max(12.0);
        let swell = 0.6 * (s * 1.9).sin() + 0.4 * (s * 4.3 + 1.0).sin();
        let side = Vec3::new(-dir.y, dir.x, 0.0);
        self.wind * (1.0 + 0.75 * self.gust * swell)
            + side * speed * self.gust * 0.4 * (s * 3.1 + 2.0).sin()
            + Vec3::Z * speed * self.gust * 0.25 * (s * 5.3).sin()
    }
}

/// One rag of the hem. All heights go from zero at the collar to one at the longest reach.
#[derive(Clone, Debug)]
pub(crate) struct Strip {
    pub(crate) from: usize,
    pub(crate) to: usize,
    /// Where the rip on each side starts.
    pub(crate) left: f32,
    pub(crate) right: f32,
    /// The rips themselves, from the collar down, as places across the cloth.
    sides: [Vec<f32>; 2],
}

impl Strip {
    pub(crate) fn sides(&self, v: f32) -> (f32, f32) {
        let at = |line: &Vec<f32>| {
            let y = v.clamp(0.0, 1.0) * (line.len() - 1) as f32;
            let i = (y as usize).min(line.len() - 2);
            line[i] + (line[i + 1] - line[i]) * (y - i as f32)
        };
        (at(&self.sides[0]), at(&self.sides[1]))
    }
}

/// The rips, lifted from the Player 07 drawings together with `cape.png`.
/// One line for each strip: its columns, its slits, then both of its sides.
const RIPS: &str = include_str!("cape.txt");

pub(crate) fn strips() -> Vec<Strip> {
    RIPS.lines()
        .map(|line| {
            let n: Vec<f32> = line.split(' ').map(|n| n.parse().expect("a number")).collect();
            let half = (n.len() - 4) / 2;
            Strip {
                from: n[0] as usize,
                to: n[1] as usize,
                left: n[2],
                right: n[3],
                sides: [n[4..4 + half].to_vec(), n[4 + half..].to_vec()],
            }
        })
        .collect()
}

/// The slit right of every column, and how much each column goes its own way.
fn columns(strips: &[Strip]) -> ([f32; COLS], [f32; COLS]) {
    let (mut slits, mut own) = ([1.0; COLS], [0.0; COLS]);
    for (i, s) in strips.iter().enumerate() {
        if s.to < COLS - 1 {
            slits[s.to] = s.right;
        }
        own[s.from..=s.to].fill(((i as f32 * 0.618 + 0.13).fract() - 0.5) * 2.0);
    }
    (slits, own)
}

struct Link {
    a: usize,
    b: usize,
    rest: f32,
    give: f32,
}

pub(crate) struct Cape {
    pub(crate) feel: Feel,
    /// Where the slit right of each column starts. One means no slit.
    slits: [f32; COLS],
    /// Which strip a column belongs to, as a number that makes it move its own way.
    own: [f32; COLS],
    /// Height from which a column is free of its neighbours.
    free: [f32; COLS],
    /// First and last column of each strip, and its first loose row.
    spans: Vec<(usize, usize, usize)>,
    pub(crate) at: [Vec3; N],
    before: [Vec3; N],
    links: Vec<Link>,
    body: Body,
    shape: Shape,
    /// Seconds in this shape, and how much of the pull is in.
    age: f32,
    pull: f32,
    /// How much longer than cut it is. Revenge loosens it.
    long: f32,
    time: f32,
    left: f32,
    phase: f32,
}

pub(crate) const fn id(c: usize, r: usize) -> usize {
    r * COLS + c
}
pub(crate) fn side(c: usize) -> f32 {
    2.0 * c as f32 / (COLS - 1) as f32 - 1.0
}
pub(crate) fn down(r: usize) -> f32 {
    r as f32 / (ROWS - 1) as f32
}

impl Cape {
    pub(crate) fn new(body: Body, feel: Feel, strips: &[Strip]) -> Self {
        let (slits, own) = columns(strips);
        let mut free = [1.0; COLS];
        for s in strips {
            free[s.from..=s.to].fill(s.left.max(s.right));
        }
        // Cut flat on a table: every column fans out a little towards the hem.
        let spans = strips.iter().map(|s| {
            let first = (1..ROWS).find(|&r| down(r) > s.left.min(s.right)).unwrap_or(ROWS);
            (s.from, s.to, first)
        }).collect();
        let cut = |c: usize, r: usize| {
            let (u, v) = (side(c), down(r));
            let half = feel.collar * 1.25 * (1.0 - v) + feel.hem * v;
            Vec2::new(u * half, v * feel.length)
        };
        let mut links = Vec::new();
        let mut tie = |a: (usize, usize), b: (usize, usize), give: f32| {
            // Threads across a slit are cut.
            let whole = |from: usize, to: usize| (from..to).all(|c| slits[c] >= down(a.1.max(b.1)));
            if a.0 < COLS && b.0 < COLS && b.1 < ROWS && whole(a.0.min(b.0), a.0.max(b.0)) {
                links.push(Link {
                    a: id(a.0, a.1),
                    b: id(b.0, b.1),
                    rest: cut(a.0, a.1).distance(cut(b.0, b.1)),
                    give,
                });
            }
        };
        for r in 0..ROWS {
            for c in 0..COLS {
                tie((c, r), (c, r + 1), 1.0);
                if r > 0 {
                    tie((c, r), (c + 1, r), 1.0);
                }
                tie((c, r), (c + 1, r + 1), 0.35);
                tie((c + 1, r), (c, r + 1), 0.35);
                tie((c, r), (c, r + 2), feel.fold);
                if r > 0 {
                    tie((c, r), (c + 2, r), feel.fold);
                    tie((c, r), (c + 6, r), feel.fold * 0.6);
                }
            }
        }
        let mut at = [Vec3::ZERO; N];
        for r in 0..ROWS {
            for c in 0..COLS {
                at[id(c, r)] = body.anchor(side(c), feel.collar) + body.back() * 0.3 * down(r)
                    - Vec3::Z * feel.length * down(r);
            }
        }
        Self { feel, slits, own, free, spans, at, before: at, links, body, shape: Shape::Hang, age: 0.0, pull: 0.0, long: 1.0, time: 0.0, left: 0.0, phase: 0.0 }
    }

    /// How far below its slits a bit of cloth is, zero to about one.
    fn loose(&self, c: usize, v: f32) -> f32 {
        ((v - self.free[c]) / 0.45).clamp(0.0, 1.3)
    }

    /// Moves the cloth and him to another place without any wind.
    pub(crate) fn carry(&mut self, way: Vec3) {
        for p in self.at.iter_mut().chain(&mut self.before) {
            *p += way;
        }
        self.body.at += way;
    }

    /// Lets the cloth out, or takes it in again.
    pub(crate) fn loosen(&mut self, to: f32, dt: f32) {
        self.long += (to - self.long) * (1.0 - (-dt * 7.0).exp());
    }

    pub(crate) fn update(&mut self, body: Body, shape: Shape, air: Air, dt: f32) {
        if shape != self.shape {
            if self.shape == Shape::Hang {
                self.pull = 0.0;
            }
            (self.shape, self.age) = (shape, 0.0);
        }
        let mut from = self.body;
        from.yaw = nearest_turn(body.yaw, from.yaw);
        let total = self.left + dt;
        let steps = (total / STEP) as usize;
        self.left = total - steps as f32 * STEP;
        for i in 1..=steps {
            let now = Body::mix(&from, &body, i as f32 / steps as f32);
            self.step(now, air);
        }
        if steps > 0 {
            self.body = body;
        }
    }

    fn step(&mut self, body: Body, air: Air) {
        let feel = self.feel;
        self.time += STEP;
        self.age += STEP;
        self.pull += (1.0 - self.pull) * (1.0 - (-STEP * 14.0).exp());

        // Past his top speed the cloth is carried along, so a dash pulls hard but never explodes.
        let moved = body.at - self.body.at;
        let speed = moved.length() / STEP;
        let carried = moved * (1.0 - (feel.top_speed / speed.max(0.001)).min(1.0));
        let felt = (moved - carried) / STEP;
        // In a quick turn the cloth swings around with him instead of passing through his legs.
        if self.shape != Shape::Spin {
            let turn = Quat::from_rotation_z((body.yaw - self.body.yaw) * feel.turn);
            let neck = self.body.neck();
            for p in self.at.iter_mut().chain(&mut self.before) {
                *p = neck + turn * (*p - neck);
            }
        }
        self.body = body;
        // Fire is not flat.
        let flat = match self.shape {
            Shape::Rise => 0.12,
            Shape::Wind => 0.35,
            _ => feel.flat,
        };

        let mut push = [Vec3::ZERO; N];
        let mut parts = [0.0f32; N];
        let keep = (-feel.damping * STEP).exp();
        // How fast the air passes him. Faster air flaps faster.
        let flow = air.at(body.neck(), self.time) - felt;
        let rush = flow.length();
        self.phase += STEP * (5.0 + 0.24 * rush).min(26.0);
        let stream = flow.try_normalize().unwrap_or(-body.forward());

        for r in 0..ROWS - 1 {
            for c in 0..COLS - 1 {
                if self.slits[c] < down(r + 1) {
                    continue;
                }
                let q = [id(c, r), id(c + 1, r), id(c + 1, r + 1), id(c, r + 1)];
                let [p0, p1, p2, p3] = q.map(|i| self.at[i]);
                let mid = (p0 + p1 + p2 + p3) * 0.25;
                let speed = q.iter().map(|&i| self.at[i] - self.before[i]).sum::<Vec3>() * 0.25 / STEP;
                let normal = (p2 - p0).cross(p3 - p1).normalize_or_zero();
                let v = down(r) + 0.5 / (ROWS - 1) as f32;
                // A wave that rolls from the collar to the hem, a bit late on one side.
                let own = self.own[c] * 2.4 * self.loose(c, v);
                let wave = (self.phase - v * 5.2 + side(c) * 0.9 + own).sin()
                    + 0.45 * (self.phase * 1.7 - v * 8.0 - side(c) * 1.6).sin();
                let rel = air.at(mid, self.time) - speed + normal * rush * feel.flap * wave * v;
                let across = rel.dot(normal);
                let force = normal * across * across.abs() * feel.sail + rel * feel.skin;
                for i in q {
                    push[i] += force;
                    parts[i] += 1.0;
                }
            }
        }

        for p in self.at.iter_mut().chain(&mut self.before) {
            *p += carried;
        }

        for r in 1..ROWS {
            for c in 0..COLS {
                let i = id(c, r);
                let mut a = push[i] / parts[i].max(1.0) - Vec3::Z * feel.gravity;
                if let Some((mut goal, stiff)) = self.goal(&body, side(c), down(r), stream) {
                    // Loose strips spread like fingers and never line up.
                    let (loose, own) = (self.loose(c, down(r)), self.own[c]);
                    let beat = (self.phase * (0.8 + 0.25 * own) - down(r) * 5.0 + own * 9.0).sin();
                    goal += (body.right * (own * 1.7 + 0.5 * beat) + Vec3::Z * (own * 7.0).sin() * 1.1
                        + Vec3::Z * beat * 0.8) * loose;
                    let w = stiff * feel.shape * self.pull;
                    // Eases into the shape instead of bouncing around it.
                    let v = (self.at[i] - self.before[i]) / STEP - felt;
                    a += (goal - self.at[i]) * w - v * 0.7 * w.sqrt();
                }
                let v = (self.at[i] - self.before[i]) * keep;
                self.before[i] = self.at[i];
                self.at[i] += v + a * STEP * STEP;
            }
        }
        for c in 0..COLS {
            self.at[c] = body.anchor(side(c), feel.collar);
            self.before[c] = self.at[c];
        }

        let solids = body.solids();
        // The line he hides behind leans half as much as he does, so the sides can still hang down.
        let (neck, back) = (body.neck(), (body.back() - body.forward()).normalize());
        for _ in 0..3 {
            for l in &self.links {
                let d = self.at[l.b] - self.at[l.a];
                let len = d.length().max(1e-5);
                let (wa, wb) = ((l.a >= COLS) as u8 as f32, (l.b >= COLS) as u8 as f32);
                if wa + wb == 0.0 {
                    continue;
                }
                let fix = d * ((len - l.rest * self.long) / len * l.give / (wa + wb));
                self.at[l.a] += fix * wa;
                self.at[l.b] -= fix * wb;
            }
            // A strip may curl along its length but does not spin around like a ribbon.
            for &(from, to, first) in &self.spans {
                for r in first..ROWS {
                    let above = self.at[id(to, r - 1)] - self.at[id(from, r - 1)];
                    let here = self.at[id(to, r)] - self.at[id(from, r)];
                    let fix = (above.normalize_or_zero() * here.length() - here) * 0.5 * flat;
                    for c in from..=to {
                        let t = 2.0 * (c - from) as f32 / (to - from).max(1) as f32 - 1.0;
                        self.at[id(c, r)] += fix * t;
                    }
                }
            }
            for i in COLS..N {
                let p = outside(self.at[i], &solids, back, body.floor);
                if p != self.at[i] {
                    // Cloth sticks a little to what it rests on. This is what lets it come to rest.
                    self.before[i] = self.before[i].lerp(p - (felt * STEP), 0.12);
                    self.at[i] = p;
                }
            }
        }
        // It may brush past his shoulders but never stays in front of him or over his face.
        for i in COLS..N {
            let ahead = -1.8 - (self.at[i] - neck).dot(back);
            if ahead > 0.0 {
                let fix = back * ahead * 0.05;
                self.at[i] += fix;
                self.before[i] += fix * 0.7;
            }
        }
        // Never longer than it was cut, whatever happens.
        for r in 1..ROWS {
            for c in 0..COLS {
                let (i, up) = (id(c, r), id(c, r - 1));
                let rest = feel.length * self.long / (ROWS - 1) as f32 * 1.06;
                let d = self.at[i] - self.at[up];
                if d.length_squared() > rest * rest {
                    let p = self.at[up] + d.normalize() * rest;
                    // Move its past too, or the correction turns into speed.
                    self.before[i] += (p - self.at[i]) * 0.8;
                    self.at[i] = p;
                }
            }
        }
    }

    /// Where this bit of cloth would be in a drawing of the move, and how hard it is pulled there.
    fn goal(&self, body: &Body, u: f32, v: f32, stream: Vec3) -> Option<(Vec3, f32)> {
        let feel = &self.feel;
        let length = feel.length * self.long;
        let top = body.anchor(u, feel.collar);
        let flat = |d: Vec3| Vec3::new(d.x, d.y, 0.0).normalize_or(-body.forward());
        let (behind, right) = (flat(stream), body.right);
        let wave = |k: f32, side: f32| (self.phase - v * k + u * side).sin();
        // `up` is the angle from hanging: a quarter turn is level.
        let along = |up: f32, bend: f32| {
            // Follow an arc instead of a line, so it leaves the shoulders softly.
            let mut p = Vec3::ZERO;
            let n = 6;
            for i in 0..n {
                let s = (i as f32 + 0.5) / n as f32 * v;
                let a = up + bend * (s - 0.5);
                p += (behind * a.sin() - Vec3::Z * a.cos()) * (length * v / n as f32);
            }
            p
        };
        let spread = |hem: f32| right * u * (hem - feel.collar) * v;
        match self.shape {
            Shape::Hang => None,
            Shape::Run => {
                let p = along(1.30, 0.35) + spread(5.6) + Vec3::Z * 2.1 * v * wave(4.8, 1.2);
                Some((top + p, 260.0))
            }
            Shape::Dash => {
                Some((top + along(1.62, 0.0) + spread(4.6) + Vec3::Z * 0.35 * v * wave(9.0, 2.0), 1500.0))
            }
            Shape::Land => {
                // Still flying when he stops, then it sinks.
                let sink = (self.age / 0.75).min(1.0);
                let back = -body.forward();
                let a = 1.5 - 0.95 * sink * sink;
                let p = (back * a.sin() - Vec3::Z * a.cos()) * length * v + spread(5.0);
                // Held hard at first, so the strips do not curl forward when he stops.
                Some((top + p, 90.0 + 1500.0 * (1.0 - sink).powi(3)))
            }
            Shape::Slash => {
                let back = -body.forward();
                let a = 1.12 + 0.4 * (v - 0.5);
                let p = (back * a.sin() - Vec3::Z * a.cos()) * length * v * 0.96 + spread(5.2);
                Some((top + p, 420.0))
            }
            Shape::Spin => {
                let out = (top - body.neck()).normalize_or(-body.forward());
                let out = flat(out + body.back() * 0.6);
                let p = out * length * v * 0.94 - Vec3::Z * 3.0 * v * v;
                Some((top + p, 420.0))
            }
            Shape::Wind => {
                // Torn loose and dragged along: almost level, with big slow waves that end in a whip.
                let t = self.phase;
                let roll = (t * 0.62 - v * 4.4 + u * 1.3).sin() + 0.45 * (t * 1.1 - v * 7.5 - u * 2.0).sin();
                let sway = (t * 0.45 - v * 3.0 + 1.0).sin();
                let p = along(1.52 + 0.16 * (t * 0.21).sin(), 0.55)
                    + Vec3::Z * 2.3 * v * roll
                    + right * (u * 3.0 + 1.9 * sway * v) * v;
                Some((top + p, 330.0))
            }
            Shape::Rise => {
                // Tongues of fire: each part of the hem climbs, folds and falls back on its own.
                let t = self.time * 5.2;
                let climb = 1.0 - v * (0.16 + 0.22 * (t * 1.3 + u * 6.0).sin());
                let roll = (t * 1.5 - v * 5.5 + u * 4.0).sin() + 0.6 * (t * 2.3 - v * 8.0 - u * 7.0).sin();
                let sway = (t * 1.1 - v * 4.2 + u * 1.5).sin();
                // Leaves his back low, then curls up into tips.
                let a = 1.75 + 0.20 * (t * 0.45 + u).sin() + 1.0 * (v - 0.5);
                let back = -body.forward();
                let (sin, cos) = a.sin_cos();
                let p = (back * sin - Vec3::Z * cos) * length * v * climb
                    + (back * cos + Vec3::Z * sin) * 2.6 * v * roll
                    + right * (u * 4.6 + 2.8 * sway * v) * v;
                Some((top + p, 420.0))
            }
        }
    }

    /// Longest stretch of any thread, for the tests.
    #[cfg(test)]
    pub(crate) fn stretch(&self) -> f32 {
        self.links.iter().filter(|l| l.give == 1.0 && l.b == l.a + COLS)
            .map(|l| self.at[l.a].distance(self.at[l.b]) / l.rest).fold(0.0, f32::max)
    }
    #[cfg(test)]
    pub(crate) fn fastest(&self) -> f32 {
        (0..N).map(|i| self.at[i].distance(self.before[i]) / STEP).fold(0.0, f32::max)
    }
}

fn outside(mut p: Vec3, solids: &[(Vec3, Vec3, f32)], back: Vec3, floor: f32) -> Vec3 {
    for (k, &(a, b, r)) in solids.iter().enumerate() {
        let ab = b - a;
        let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
        let d = p - (a + ab * t);
        let len = d.length();
        if len < r && k == 4 {
            // Off the head it always slides backwards.
            p += (d + back * r).normalize_or(back) * (r - len);
        } else if len < r {
            p += d * ((r - len) / len.max(1e-4));
        }
    }
    p.z = p.z.max(floor + 0.35);
    p
}

/// Turns an angle the short way round.
pub(crate) fn nearest_turn(from: f32, to: f32) -> f32 {
    from + (to - from + FRAC_PI_2 * 2.0).rem_euclid(TAU) - FRAC_PI_2 * 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn standing() -> Body {
        Body {
            at: Vec3::ZERO, floor: 0.0, yaw: 0.0, right: Vec3::NEG_Y, hips: Vec3::Z * 7.6, neck: Vec3::new(1.2, 0.0, 12.6), head: Vec3::new(1.8, 0.0, 13.4),
            feet: [Vec3::new(2.0, 1.5, 0.0), Vec3::new(-1.5, -1.5, 0.0)],
        }
    }

    fn check(cape: &Cape, limit: f32) {
        assert!(cape.at.iter().all(|p| p.is_finite() && p.z > 0.3));
        assert!(cape.stretch() < limit, "stretch {}", cape.stretch());
    }

    #[test]
    fn it_comes_to_rest_and_hangs() {
        let mut cape = Cape::new(standing(), Feel::default(), &strips());
        for _ in 0..60 * 5 {
            cape.update(standing(), Shape::Hang, Air::default(), 1.0 / 60.0);
        }
        check(&cape, 1.12);
        assert!(cape.fastest() < 1.5, "still moving at {}", cape.fastest());
        assert!(cape.at[id(COLS / 2, ROWS - 1)].z < standing().neck().z - 6.0);
    }

    #[test]
    fn it_flies_when_he_runs_and_survives_a_dash() {
        for fps in [30.0, 60.0, 144.0] {
            let mut body = standing();
            let mut cape = Cape::new(body, Feel::default(), &strips());
            let mut height = 0.0;
            for i in 0..(fps * 2.0) as usize {
                body.at.x += 51.0 / fps;
                cape.update(body, Shape::Run, Air::default(), 1.0 / fps);
                check(&cape, 1.3);
                if i as f32 >= fps {
                    height += (cape.at[id(COLS / 2, ROWS - 1)].z - body.neck().z) / fps;
                }
            }
            let hem = cape.at[id(COLS / 2, ROWS - 1)];
            assert!(hem.x < body.neck().x - 6.0, "{fps}: not behind him");
            assert!(height > -4.0, "{fps}: not flying, {height}");
            for i in 0..(fps * 0.6) as usize {
                let dashing = (i as f32) < fps * 0.15;
                body.at.x += if dashing { 295.0 / fps } else { 0.0 };
                cape.update(body, if dashing { Shape::Dash } else { Shape::Land }, Air::default(), 1.0 / fps);
                check(&cape, 1.6);
                assert!(cape.at.iter().all(|p| p.distance(body.neck()) < 17.0));
            }
        }
    }

    #[test]
    fn it_never_ends_up_in_front_of_him_after_a_spin() {
        let mut body = standing();
        let mut cape = Cape::new(body, Feel::default(), &strips());
        for i in 0..33 {
            body.yaw = -TAU * (i + 1) as f32 / 33.0;
            body.right = Quat::from_rotation_z(body.yaw) * Vec3::NEG_Y;
            cape.update(body, Shape::Spin, Air::default(), 1.0 / 60.0);
        }
        for _ in 0..60 {
            cape.update(body, Shape::Hang, Air::default(), 1.0 / 60.0);
        }
        let face = body.head() + body.forward() * 1.5;
        assert!(cape.at.iter().all(|p| (*p - face).dot(body.forward()) < 0.0));
        assert!(cape.at[id(COLS / 2, ROWS - 1)].z < body.neck().z - 5.0);
    }

    #[test]
    fn a_new_floor_does_not_pull_on_it() {
        let mut stays = Cape::new(standing(), Feel::default(), &strips());
        let mut goes = Cape::new(standing(), Feel::default(), &strips());
        let way = Vec3::new(400.0, -900.0, 30.0);
        goes.carry(way);
        let there = Body { at: way, floor: way.z, ..standing() };
        for _ in 0..10 {
            stays.update(standing(), Shape::Hang, Air::default(), 1.0 / 60.0);
            goes.update(there, Shape::Hang, Air::default(), 1.0 / 60.0);
        }
        assert!(goes.at.iter().zip(&stays.at).all(|(a, b)| a.distance(*b + way) < 0.3));
    }
}
