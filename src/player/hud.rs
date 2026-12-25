use bevy::prelude::*;

use crate::stats::{CriticalHit, Damage, Health, Money, MovementSpeed, Progression, Revenge};

use super::{combat::{PlayerCombat, RunUpgrade}, items::Items, Player, PlayerLevelUp};
use crate::{
    boss::Boss,
    drops::Told,
    floor::{BossDefeated, CombatPlaytest, FloorResource, GenerateFloorMessage},
    map::{generation::TILE_SIZE, walkable::PortalProgress},
    progression::LevelHealing,
};

/// What the HUD says in words. The painted HUD writes it on the canvas.
#[derive(Resource, Default)]
pub(crate) struct Words {
    pub objective: String,
    /// Only while he holds Tab.
    pub details: String,
    news: News,
    /// Seconds the news still stays.
    left: f32,
}

#[derive(Default)]
pub(crate) struct News {
    pub title: String,
    pub line: String,
    /// A new level has the color of XP.
    pub level: bool,
}

impl Words {
    pub fn news(&self) -> Option<&News> {
        (self.left > 0.).then_some(&self.news)
    }
}

pub(crate) fn update_player_hud(
    player: Query<
        (
            &Revenge,
            &Damage,
            &CriticalHit,
            &MovementSpeed,
            &Money,
            &PlayerCombat,
            &Items,
            &Transform,
        ),
        With<Player>,
    >,
    playtest: Res<CombatPlaytest>,
    floor: Res<FloorResource>,
    portal: Res<PortalProgress>,
    bosses: Query<(&Health, &Name), With<Boss>>,
    save: Option<Res<crate::progression::Save>>,
    keys: Res<ButtonInput<KeyCode>>,
    mut words: ResMut<Words>,
) {
    let player = player.single().ok();
    let mut objective = String::new();
    let mut details = String::new();

    if let Some((rage, damage, crit, speed, money, combat, items, transform)) = player {
        if keys.pressed(KeyCode::Tab) {
            let multiplier = rage.multiplier();
            let combo = if combat.has_finisher() {
                "3 hits - Hold to flip".to_owned()
            } else {
                format!("3 hits - Flip at LV {}", PlayerCombat::FINISHER_LEVEL)
            };
            details = format!(
                "{} gold\nDMG {:.0}   SPD {:.0}   CRIT {:.0}% x{}\n{combo}",
                money.0,
                damage.amount as f32 * multiplier,
                speed.speed as f32 * multiplier,
                crit.chance * 100.,
                crit.multiplier
            );
            if combat.has_damaging_dash() {
                details.push_str("\nDamaging dash");
            }
            if combat.has(super::combat::RunUpgrade::ChainHook) {
                details.push_str("\nChain Hook - dash then attack");
            }
            details.push_str(&crate::progression::found(combat, items));
            if let Some(save) = &save {
                details.push_str(&format!(
                    "\n{:?}   {} combat dashes",
                    save.style, save.combat_dashes
                ));
            }
        }
        if !playtest.0 {
            let position = transform.translation.truncate();
            let exit = match portal.destination {
                _ if portal.boss_locked => floor
                    .boss
                    .and_then(|boss| bosses.get(boss).ok())
                    .map_or_else(
                        || "Defeat the boss to descend".to_owned(),
                        |(hp, name)| format!("{name}  {} / {} - Exit locked", hp.current, hp.max),
                    ),
                Some(_) if !floor.enemies.is_empty() => {
                    format!("Portal sealed - {} left", floor.enemies.len())
                }
                Some(_) if !portal.is_open() => "Portal opening...".to_owned(),
                Some(_) if portal.fraction() >= 1.0 => "Descending...".to_owned(),
                Some(_) if portal.fraction() > 0.0 => {
                    format!("Descending  {:.0}%", portal.fraction() * 100.0)
                }
                Some(_) if !floor.relic_offer.is_empty() => "Take a power at the portal".to_owned(),
                Some(destination) if position.distance(destination) <= TILE_SIZE * 2.0 => {
                    "Stand inside the portal".to_owned()
                }
                Some(destination) => {
                    let offset = destination - position;
                    format!(
                        "Exit {}  {:.0} tiles",
                        exit_direction(offset),
                        (offset.length() / TILE_SIZE).ceil()
                    )
                }
                None => "Final floor".to_owned(),
            };
            objective = format!("F{}  {exit}", floor.floor);
            if let Some(drop) = floor.drops.first() {
                let way = drop.at - position;
                objective.push_str(&format!(
                    "\n{} lies {}  {:.0} tiles",
                    drop.loot.words().0,
                    exit_direction(way),
                    (way.length() / TILE_SIZE).ceil()
                ));
            }
            if matches!(floor.floor, 31..=35) {
                objective.push_str("\nDash through blooms to poison enemies");
            }
            if matches!(floor.floor, 3 | 4) {
                objective.push_str(&format!("\nFloor 5 boss - {}", floor.opening_boss.name()));
            }
        }
    }
    if playtest.0 {
        objective = "[P] Powers   F5 Reset   F6 Flip".to_owned();
    }

    words.objective = objective;
    words.details = details;
}

/// Experience earned since the last level, and how much the next one needs.
pub(crate) fn level_progress(level: i32, xp: u32, progression: &Progression) -> (u32, u32) {
    let start = if level > 1 {
        progression.xp_to_level_up(level - 1)
    } else {
        0
    };
    (
        xp.saturating_sub(start),
        progression.xp_to_level_up(level).saturating_sub(start),
    )
}

fn exit_direction(offset: Vec2) -> &'static str {
    // Match the world axes to the isometric view used by the movement controls.
    let screen = Vec2::new(offset.x + offset.y, offset.y - offset.x);
    let arrows = ["E", "NE", "N", "NW", "W", "SW", "S", "SE"];
    let sector = (screen.to_angle() / std::f32::consts::FRAC_PI_4).round() as i32;
    arrows[sector.rem_euclid(8) as usize]
}

pub(crate) fn tell_news(
    mut levels: MessageReader<PlayerLevelUp>,
    mut bosses: MessageReader<BossDefeated>,
    mut floors: MessageReader<GenerateFloorMessage>,
    mut told: MessageReader<Told>,
    playtest: Res<CombatPlaytest>,
    floor: Res<FloorResource>,
    time: Res<Time>,
    mut words: ResMut<Words>,
) {
    let level = levels.read().last();
    let boss = bosses.read().last();
    let told = told.read().last();
    let entered_floor = floors.read().last().is_some() && !playtest.0;
    let boss_is_news = words
        .news()
        .is_some_and(|news| news.title.ends_with(" defeated"));

    let news = match (boss, level, entered_floor) {
        (None, ..) if told.is_some() => told.map(|told| (told.title.clone(), told.line.clone())),
        (Some(boss), _, _) => Some((
            format!("{} defeated", boss.kind.name()),
            match (boss.unlocked, boss.kind) {
                (false, _) => String::new(),
                (true, crate::boss::BossKind::DemonSlime) => "Your dash now cuts".into(),
                (true, crate::boss::BossKind::BellKeeper) => {
                    "Chain Hook: attack after a dash".into()
                }
            },
        )),
        (None, _, false) if boss_is_news => None,
        (None, Some(level), _) => Some((
            format!("Level {}", level.level),
            match level.learned {
                Some(RunUpgrade::FlipFinisher) => "Hold attack, let go to flip".into(),
                Some(RunUpgrade::SmokeForm) => "Right click to become smoke".into(),
                _ if level.healing == LevelHealing::New => "Levels heal you now".into(),
                _ => "Damage and health up".into(),
            },
        )),
        (None, None, true) => Some((
            floor
                .domain
                .as_ref()
                .map_or_else(String::new, |domain| domain.name.clone()),
            format!("Floor {}", floor.floor),
        )),
        (None, None, false) => None,
    };

    if let Some((title, line)) = news {
        let level = boss.is_none() && told.is_none() && level.is_some();
        words.news = News { title, line, level };
        words.left = 2.5;
    } else if words.left > 0. {
        words.left -= time.delta_secs();
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn experience_resets_at_each_threshold_and_keeps_overflow() {
        let progression = Progression(crate::manifest::player::Growth {
            xp_curve: 100,
            level_health: 15,
            level_damage: 1.8,
            level_speed: 1,
            level_heal: 0.35,
        });
        assert_eq!(level_progress(1, 0, &progression), (0, 100));
        assert_eq!(level_progress(2, 100, &progression), (0, 300));
        assert_eq!(level_progress(2, 116, &progression), (16, 300));
    }

    #[test]
    fn news_tells_floors_and_the_flip_apart_and_then_goes_away() {
        let mut app = App::new();
        app.add_message::<GenerateFloorMessage>()
            .add_message::<BossDefeated>()
            .add_message::<PlayerLevelUp>()
            .add_message::<Told>()
            .insert_resource(CombatPlaytest(false))
            .insert_resource(FloorResource {
                floor: 3,
                ..default()
            })
            .insert_resource(Time::<()>::default())
            .init_resource::<Words>()
            .add_systems(Update, tell_news);
        app.world_mut()
            .write_message(GenerateFloorMessage { seed: 1 });
        app.update();
        let line = |app: &App| {
            let words = app.world().resource::<Words>();
            words.news().map(|news| (news.line.clone(), news.level))
        };
        assert_eq!(line(&app), Some(("Floor 3".into(), false)));

        app.world_mut().write_message(PlayerLevelUp {
            level: 6,
            learned: Some(RunUpgrade::FlipFinisher),
            healing: default(),
        });
        app.update();
        let flip = "Hold attack, let go to flip".to_owned();
        assert_eq!(line(&app), Some((flip, true)));

        app.world_mut().write_message(PlayerLevelUp {
            level: 7,
            learned: None,
            healing: LevelHealing::New,
        });
        app.update();
        assert_eq!(line(&app), Some(("Levels heal you now".into(), true)));

        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs(3));
        app.update();
        assert_eq!(line(&app), None);
    }
}
