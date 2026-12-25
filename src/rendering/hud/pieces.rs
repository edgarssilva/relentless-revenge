//! Powers floating around the open portal. He takes one by walking into it.
use bevy::prelude::*;

use super::{
    letters::{BODY, TITLE},
    pictures::{self, Art},
    rand, redraw, Pen, H, W,
};
use crate::{
    colors::{colors, Paint},
    drops::{Drop, Loot, REACH},
    layers::world_z,
    player::combat::RunUpgrade,
    progression::pick::Piece,
    stats::Blade,
};

/// How high they float, in pixels.
const FLOAT: f32 = 18.;
/// How long one flies out of the portal, and back in when he took another.
const FLY: f32 = 0.45;
const LEAVE: f32 = 0.35;
/// Closer than this he can read what it does, in world units.
const READ: f32 = 46.;

pub(super) fn tones(blade: Blade) -> [Paint; 4] {
    let menus = &colors().menus;
    match blade {
        Blade::Red => menus.red,
        Blade::Blue => menus.blue,
        Blade::Both => menus.both,
    }
}

/// The offer as it was last drawn, so the pieces can leave after he chose.
#[derive(Default)]
pub(super) struct Offered {
    floor: u32,
    pieces: Vec<Piece>,
    leaving: Vec<(Piece, bool, f32)>,
}

impl Offered {
    pub fn follow(
        &mut self,
        floor: u32,
        offer: &[Piece],
        has: impl Fn(RunUpgrade) -> bool,
        dt: f32,
    ) {
        self.leaving.retain_mut(|(.., age)| {
            *age += dt;
            *age < LEAVE
        });
        if floor != self.floor {
            *self = Self { floor, ..default() };
        }
        let chosen = self.pieces.iter().any(|piece| has(piece.power));
        if chosen {
            self.leaving = self
                .pieces
                .drain(..)
                .map(|piece| (piece, has(piece.power), 0.))
                .collect();
        }
        self.pieces.clear();
        self.pieces.extend_from_slice(offer);
    }

    pub fn draw(
        &self,
        pen: &mut Pen,
        place: impl Fn(Vec3) -> Vec2,
        hero: Vec2,
        portal: Vec2,
        completes: impl Fn(RunUpgrade) -> Option<RunUpgrade>,
        now: f32,
    ) {
        let ground = |at: Vec2| place(at.extend(world_z::MAP));
        let center = ground(portal);
        for (piece, taken, age) in &self.leaving {
            let t = age / LEAVE;
            let from = ground(piece.at) - Vec2::Y * FLOAT;
            let to = if *taken {
                ground(hero) - Vec2::Y * 16.
            } else {
                center
            };
            let at = from.lerp(to, t * t);
            let (art, tones) = (pictures::power(piece.power), tones(piece.power.blade()));
            gem(pen, at, (13. * (1. - t * 0.8)) as i32, art, tones, *taken);
        }
        let near = self
            .pieces
            .iter()
            .enumerate()
            .filter(|(_, piece)| piece.age > 0.)
            .map(|(n, piece)| (n, piece.at.distance(hero)))
            .filter(|&(_, far)| far < READ)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(n, _)| n);
        for (n, piece) in self.pieces.iter().enumerate() {
            if piece.age <= 0. {
                continue;
            }
            let out = (piece.age / FLY).min(1.);
            let out = 1. - (1. - out).powi(2);
            let foot = center.lerp(ground(piece.at), out);
            // It bobs a pixel, each one at another time.
            let bob = (now * 2.2 + n as f32 * 2.1).sin().round();
            let at = foot - Vec2::Y * (FLOAT * out + bob);
            shadow(pen, foot, out);
            let on = near == Some(n);
            let size = if on { 15. } else { 12. };
            let blade = piece.power.blade();
            aura(pen, at, blade, n as u32, now);
            let art = pictures::power(piece.power);
            gem(pen, at, (size * out) as i32, art, tones(blade), on);
            if on && out >= 1. {
                let more = completes(piece.power).map(|whole| {
                    let other = whole.needs().iter().find(|&&part| part != piece.power);
                    let other = other.map_or("", |part| part.name());
                    (format!("With {other} it can become {}", whole.name()), Blade::Both)
                });
                let more = more.as_ref().map(|(text, blade)| (text.as_str(), tones(*blade)[2]));
                label(pen, at, center, piece.power.words(), more);
            }
        }
    }
}

/// What an elite left, where it fell. Items have no blade, so they stay without its color.
pub(super) fn drops(
    pen: &mut Pen,
    place: impl Fn(Vec3) -> Vec2,
    hero: Vec2,
    drops: &[Drop],
    now: f32,
) {
    let near = drops
        .iter()
        .map(|drop| drop.at.distance(hero))
        .enumerate()
        .filter(|&(_, far)| far < READ)
        .min_by(|a, b| a.1.total_cmp(&b.1));
    for (n, drop) in drops.iter().enumerate() {
        let out = (drop.age / FLY).min(1.);
        let up = 1. - (1. - out).powi(2);
        let foot = place(drop.at.extend(world_z::MAP));
        let bob = (now * 2.2 + n as f32 * 2.1).sin().round();
        let at = foot - Vec2::Y * (FLOAT * up + bob);
        shadow(pen, foot, up);
        let far = near.filter(|&(nearest, _)| nearest == n).map(|(_, far)| far);
        let (art, tones) = match drop.loot {
            Loot::Item(item) => (pictures::item(item), plain()),
            Loot::Power(power) => {
                aura(pen, at, power.blade(), n as u32, now);
                (pictures::power(power), tones(power.blade()))
            }
        };
        let size = if far.is_some() { 15. } else { 12. };
        gem(pen, at, (size * up) as i32, art, tones, far.is_some());
        if let Some(far) = far.filter(|_| out >= 1.) {
            let color = if far < REACH { colors().menus.white } else { colors().menus.quiet };
            let more = drop.loot.has_a_price().then_some(("Press E to take it", color));
            label(pen, at, at, drop.loot.words(), more);
        }
    }
}

pub(super) fn plain() -> [Paint; 4] {
    let menus = &colors().menus;
    [menus.black, menus.faint, menus.quiet, menus.white]
}

fn shadow(pen: &mut Pen, foot: Vec2, out: f32) {
    for dy in -3_i32..=3 {
        let half = (12. * out * (1. - (dy as f32 / 3.6).powi(2)).sqrt()) as i32;
        for x in -half..=half {
            pen.dot(
                foot.x as i32 + x,
                foot.y as i32 + dy,
                colors().menus.black,
                110,
            );
        }
    }
}

/// Red smokes and blue sparks, so the blade does not hang on the color alone.
fn aura(pen: &mut Pen, at: Vec2, blade: Blade, n: u32, now: f32) {
    let [dark, deep, main, light] = tones(blade);
    if blade != Blade::Blue {
        for puff in 0..5_u32 {
            let clock = now * 0.55 + puff as f32 / 5. + n as f32 * 0.37;
            let (t, turn) = (clock.fract(), clock.floor() as u32);
            let seed = &mut redraw(turn as f32, 1., 97 + puff * 31 + n * 7);
            let side = rand(seed) * 14. - 7. + (t * 7. + rand(seed) * 6.).sin() * 2.;
            let (x, y) = ((at.x + side) as i32, (at.y - 8. - t * 17.) as i32);
            let long = if t < 0.5 { 4 } else { 2 };
            pen.rect(
                x,
                y,
                long,
                if t < 0.3 { 2 } else { 1 },
                if t < 0.6 { dark } else { deep },
            );
        }
    }
    if blade != Blade::Red {
        let seed = &mut redraw(now, 9., 401 + n * 57);
        for heading in [0.4_f32, 2.6] {
            if rand(seed) < 0.3 {
                let from = at + Vec2::from_angle(heading + rand(seed)) * 10.;
                pen.bolt(from, heading, 8., seed, 0, [deep, main, light]);
            }
        }
    }
}

fn gem(pen: &mut Pen, at: Vec2, r: i32, art: &Art, tones: [Paint; 4], bright: bool) {
    let (x, y) = (at.x as i32, at.y as i32);
    let [_, deep, main, light] = tones;
    let menus = &colors().menus;
    pen.gem_edge(x, y, r);
    for dy in -r..=r {
        let half = r - dy.abs();
        pen.rect(x - half, y + dy, half * 2 + 1, 1, menus.black);
        let edge = if bright { main } else { deep };
        for in_from in 0..2.min(half + 1) {
            let lit = if bright && dy < 0 { light } else { edge };
            pen.dot(x - half + in_from, y + dy, lit, 255);
            pen.dot(
                x + half - in_from,
                y + dy,
                if dy < 0 { edge } else { deep },
                255,
            );
        }
    }
    if r >= 10 {
        let color = if bright { menus.white } else { menus.quiet };
        pen.stamp(art, x - 4, y - 4, |_| color);
    }
}

/// Its name and one line, on the side away from the portal.
fn label(
    pen: &mut Pen,
    at: Vec2,
    portal: Vec2,
    (name, line): (&str, &str),
    more: Option<(&str, Paint)>,
) {
    let menus = &colors().menus;
    let wide = [Some(line), more.map(|(text, _)| text)]
        .into_iter()
        .flatten()
        .map(|text| BODY.width(text))
        .max()
        .unwrap_or(0)
        .max(TITLE.width(name));
    let (x, y) = (at.x as i32, at.y as i32);
    let mut side = at.x - portal.x;
    // No room on that side of the screen: the words go to the other one.
    if side < -24. && x - 22 - wide < 6 {
        side = 25.;
    } else if side > 24. && x + 22 + wide > W - 24 {
        side = -25.;
    }
    // 0 puts a text left of its place, 1 right of it, 2 around it.
    let (from, top, how) = if side < -24. {
        (x - 22, y - 14, 0)
    } else if side > 24. {
        (x + 22, y - 14, 1)
    } else {
        (x, y + 22, 2)
    };
    let low = H - 34 - 11 * i32::from(more.is_some());
    let top = top.clamp(40, low);
    let start = |width: i32| {
        let start = match how {
            0 => from - width,
            1 => from,
            _ => from - width / 2,
        };
        // Never over the edge of the screen, and all lines move together.
        let block = match how {
            0 => from - wide,
            1 => from,
            _ => from - wide / 2,
        };
        start + block.clamp(6, (W - 24 - wide).max(6)) - block
    };
    pen.words(&TITLE, start(TITLE.width(name)), top, name, menus.white);
    pen.words(&BODY, start(BODY.width(line)), top + 19, line, menus.text);
    if let Some((more, color)) = more {
        pen.words(&BODY, start(BODY.width(more)), top + 31, more, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn he_takes_one_and_the_others_fall_back() {
        let piece = |power| Piece::new(power, Vec2::ZERO);
        let offer = [piece(RunUpgrade::Backblast), piece(RunUpgrade::SplitBell)];
        let mut old = Offered::default();
        old.follow(1, &offer, |_| false, 0.1);
        assert!(old.leaving.is_empty());
        old.follow(1, &[], |power| power == RunUpgrade::SplitBell, 0.1);
        let taken: Vec<_> = old.leaving.iter().map(|(_, taken, _)| *taken).collect();
        assert_eq!(taken, [false, true]);
        old.follow(1, &[], |_| true, 1.);
        assert!(old.leaving.is_empty());
        // A new floor starts empty.
        old.follow(1, &offer, |_| false, 0.1);
        old.follow(2, &[], |_| true, 0.1);
        assert!(old.leaving.is_empty() && old.pieces.is_empty());
    }

    #[test]
    fn a_name_is_readable_at_every_edge() {
        let mut data = vec![0; (W * H * 4) as usize];
        for at in [
            Vec2::ZERO,
            Vec2::new(W as f32, H as f32),
            Vec2::new(320., 350.),
        ] {
            for power in crate::progression::RELICS {
                let more = Some(("With Heavy Landing it can become Eye of the Storm", tones(Blade::Both)[2]));
                label(&mut Pen(&mut data), at, Vec2::new(320., 180.), power.words(), more);
            }
        }
    }
}
