//! His hood. When Revenge starts it blows off, and when it ends it falls back over his head.
//! Like all his moves this is a handful of held drawings, each one its own mesh in `hero.glb`.
use bevy::prelude::*;

use super::Player;
use crate::stats::Revenge;

/// When each drawing on the way down ends, in seconds. The first one also holds through the
/// short stop that starts Revenge.
const BLOWN: [f32; 3] = [0.06, 0.18, 0.30];
/// The way back up is a bit slower.
const BACK: f32 = 0.8;
/// The wind pulls at the hood and his hair while it is down, in drawings a second.
const SWAY: f32 = 8.;

/// Hood up, three drawings on the way, then three with the hood down, over and over.
const UP: u8 = 0;
const DOWN: u8 = 4;

/// The hood is off, or on its way. His cape keeps the color of Revenge until it is back on.
#[derive(Resource, Default)]
pub(crate) struct HoodOff(pub bool);

/// The drawings a part of him shows in, one bit each.
#[derive(Component, Clone, Copy, PartialEq, Debug)]
pub(crate) struct Headwear(u8);

impl Headwear {
    /// The names come from hero.blend.
    pub fn called(name: &str) -> Option<Self> {
        Some(Self(match name {
            "Hood" => 0b0000001,
            "Hood 1" => 0b0000010,
            "Hood 2" => 0b0000100,
            "Hood 3" => 0b0001000,
            "Hood 4" => 0b0010000,
            "Hood 5" => 0b0100000,
            "Hood 6" => 0b1000000,
            "Hair" => 0b0000011,
            "Hair blown" => 0b0001100,
            "Hair free 1" => 0b0010000,
            "Hair free 2" => 0b0100000,
            "Hair free 3" => 0b1000000,
            _ => return None,
        }))
    }

    pub fn shown(self, drawing: u8) -> Visibility {
        if self.0 >> drawing & 1 == 1 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        }
    }
}

/// `off` is how far the hood is, in seconds. `time` only moves it in the wind.
fn drawing(off: f32, time: f32) -> u8 {
    if off <= 0. {
        return UP;
    }
    match BLOWN.iter().position(|&end| off < end) {
        Some(step) => 1 + step as u8,
        None => DOWN + ((time * SWAY) as u32 % 3) as u8,
    }
}

pub(crate) fn blow_hood_off(
    time: Res<Time>,
    player: Query<&Revenge, With<Player>>,
    mut off: Local<f32>,
    mut hood: ResMut<HoodOff>,
    mut parts: Query<(&Headwear, &mut Visibility)>,
) {
    let step = match player.single() {
        Ok(rage) if rage.active => time.delta_secs().max(f32::EPSILON),
        Ok(_) => -time.delta_secs() * BACK,
        // A new run starts with the hood up.
        Err(_) => f32::NEG_INFINITY,
    };
    *off = (*off + step).clamp(0., BLOWN[2]);
    hood.0 = *off > 0.;
    let now = drawing(*off, time.elapsed_secs_wrapped() % 60.);
    for (part, mut shown) in &mut parts {
        shown.set_if_neq(part.shown(now));
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    const PARTS: [&str; 12] = [
        "Hood", "Hood 1", "Hood 2", "Hood 3", "Hood 4", "Hood 5", "Hood 6", "Hair", "Hair blown",
        "Hair free 1", "Hair free 2", "Hair free 3",
    ];

    #[test]
    fn every_drawing_has_one_hood_and_one_head_of_hair() {
        for now in 0..7 {
            let seen: Vec<_> = PARTS
                .iter()
                .filter(|name| Headwear::called(name).unwrap().shown(now) == Visibility::Inherited)
                .collect();
            assert_eq!(seen.len(), 2, "{now}: {seen:?}");
            assert!(seen[0].starts_with("Hood") && seen[1].starts_with("Hair"), "{now}: {seen:?}");
        }
        assert_eq!(Headwear::called("Shirt"), None);
    }

    #[test]
    fn the_hood_comes_off_in_revenge_and_goes_back_on() {
        let mut app = App::new();
        app.init_resource::<Time>().init_resource::<HoodOff>().add_systems(Update, blow_hood_off);
        let him = app.world_mut().spawn((Player, Revenge::default())).id();
        let hood = Headwear::called("Hood").unwrap();
        let part = app.world_mut().spawn((hood, Visibility::default())).id();
        let mut after = |active: bool, millis: u64| {
            app.world_mut().get_mut::<Revenge>(him).unwrap().active = active;
            app.world_mut().resource_mut::<Time>().advance_by(Duration::from_millis(millis));
            app.update();
            *app.world().get::<Visibility>(part).unwrap()
        };
        assert_eq!(after(false, 100), Visibility::Inherited);
        // It is caught at once, even while the world stands still.
        assert_eq!(after(true, 0), Visibility::Hidden);
        assert_eq!(after(true, 400), Visibility::Hidden);
        assert_eq!(after(false, 100), Visibility::Hidden);
        assert_eq!(after(false, 400), Visibility::Inherited);
    }
}
