use bevy::prelude::*;

use crate::stats::{CriticalHit, Damage, Health, Money, MovementSpeed, Progression, Revenge};

use super::{combat::PlayerCombat, Player, PlayerLevelUp};
use crate::{
    boss::Boss,
    colors::{back, words},
    floor::{BossDefeated, CombatPlaytest, FloorResource, GenerateFloorMessage},
    map::{generation::TILE_SIZE, walkable::PortalProgress},
};

#[derive(Component)]
pub(crate) struct ProgressToast;

/// Words that hang under the Rage bar. The painted HUD keeps them on the canvas.
#[derive(Component)]
pub(crate) struct UnderBars;

#[derive(Component)]
pub(crate) enum Readout {
    Objective,
    Details,
}

fn pixel_font(font: &Handle<Font>) -> TextFont {
    TextFont {
        font: font.clone().into(),
        font_size: FontSize::Px(32.0),
        font_smoothing: bevy::text::FontSmoothing::None,
        ..default()
    }
}

pub(crate) fn spawn_player_hud(
    mut commands: Commands,
    game: Res<crate::game_states::loading::GameAssets>,
) {
    let font = pixel_font(&game.font);
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Start,
            ..default()
        })
        .insert((UnderBars, crate::rendering::cinematic::GameplayHud))
        .with_children(|hud| {
            for label in [Readout::Objective, Readout::Details] {
                hud.spawn((
                    label,
                    Text::default(),
                    font.clone(),
                    Node {
                        margin: UiRect::top(px(4)),
                        padding: UiRect::horizontal(px(8)),
                        ..default()
                    },
                    back(|c| c.hud.hint_back),
                ));
            }
        });
    spawn_feedback(&mut commands, font);
}

fn spawn_feedback(commands: &mut Commands, font: TextFont) {
    commands
        .spawn((
            UnderBars,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_child((
            ProgressToast,
            Node {
                padding: UiRect::axes(px(18), px(8)),
                ..default()
            },
            Text::default(),
            words(|c| c.hud.news),
            font.clone(),
            back(|c| c.hud.news_back),
            Visibility::Hidden,
        ));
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
    mut labels: Query<(&Readout, &mut Text, &mut Node)>,
) {
    let player = player.single().ok();
    let mut objective = String::new();
    let mut details = String::new();

    if let Some((rage, damage, crit, speed, money, combat, transform)) = player {
        if keys.pressed(KeyCode::Tab) {
            let multiplier = rage.multiplier();
            let combo = if combat.has_finisher() {
                "4 hits - Flip finisher".to_owned()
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
            details.push_str(&crate::progression::relics(combat));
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
            if matches!(floor.floor, 31..=35) {
                objective.push_str("\nDash through blooms to poison enemies");
            }
            if matches!(floor.floor, 3 | 4) {
                objective.push_str(&format!("\nFloor 5 boss - {}", floor.opening_boss.name()));
            }
            if floor.pending_relics > 0 && !keys.pressed(KeyCode::Tab) {
                details = crate::progression::relic_menu(&floor.relic_offer, combat);
            }
        }
    }
    if playtest.0 {
        objective = "[P] Powers   F5 Reset   F6 Flip".to_owned();
    }

    for (label, mut text, mut node) in &mut labels {
        let value = match label {
            Readout::Objective => &objective,
            Readout::Details => &details,
        };
        let display = if value.is_empty() {
            Display::None
        } else {
            Display::Flex
        };
        if node.display != display {
            node.display = display;
        }
        if text.0 != *value {
            text.0.clone_from(value);
        }
    }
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

pub(crate) fn update_progress_toast(
    mut levels: MessageReader<PlayerLevelUp>,
    mut bosses: MessageReader<BossDefeated>,
    mut floors: MessageReader<GenerateFloorMessage>,
    playtest: Res<CombatPlaytest>,
    floor: Res<FloorResource>,
    time: Res<Time>,
    mut remaining: Local<f32>,
    mut toast: Query<(Entity, &mut Text, &mut Visibility), With<ProgressToast>>,
    mut commands: Commands,
) {
    let level = levels.read().last();
    let boss = bosses.read().last();
    let entered_floor = floors.read().last().is_some() && !playtest.0;
    let Ok((toast, mut text, mut visibility)) = toast.single_mut() else {
        return;
    };

    let notice = match (boss, level, entered_floor) {
        (Some(boss), _, _) => {
            let reward = match (boss.unlocked, boss.kind) {
                (false, _) => "",
                (true, crate::boss::BossKind::DemonSlime) => " - Damaging dash unlocked",
                (true, crate::boss::BossKind::BellKeeper) => " - Chain Hook: dash then attack",
            };
            Some(format!("{} defeated{reward}", boss.kind.name()))
        }
        (None, _, false) if *remaining > 0.0 && text.0.contains(" defeated") => None,
        (None, Some(level), _) if level.unlocked_finisher => {
            Some(format!("LEVEL {}  -  Flip finisher unlocked", level.level))
        }
        (None, Some(level), _) => Some(format!("LEVEL {}  -  Damage and health up", level.level)),
        (None, None, true) => Some(match &floor.domain {
            Some(domain) => format!("FLOOR {}  -  {}", floor.floor, domain.name),
            None => format!("FLOOR {}", floor.floor),
        }),
        (None, None, false) => None,
    };

    if let Some(notice) = notice {
        // A new level has the color of XP.
        commands.entity(toast).insert(words(if notice.starts_with("LEVEL") {
            |c| c.hud.level
        } else {
            |c| c.hud.news
        }));
        text.0 = notice;
        *remaining = 2.5;
    } else {
        *remaining = (*remaining - time.delta_secs()).max(0.0);
    }
    visibility.set_if_neq(if *remaining > 0.0 {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    });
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
    fn progression_toast_distinguishes_floors_and_the_flip_unlock() {
        let mut app = App::new();
        app.add_message::<GenerateFloorMessage>()
            .add_message::<BossDefeated>()
            .add_message::<PlayerLevelUp>()
            .insert_resource(CombatPlaytest(false))
            .insert_resource(FloorResource {
                floor: 3,
                ..default()
            })
            .insert_resource(Time::<()>::default())
            .add_systems(Startup, |mut commands: Commands| {
                spawn_feedback(&mut commands, default())
            })
            .add_systems(Update, update_progress_toast);
        app.world_mut()
            .write_message(GenerateFloorMessage { seed: 1 });
        app.update();

        let mut toast = app
            .world_mut()
            .query_filtered::<(&Text, &Visibility), With<ProgressToast>>();
        assert_eq!(toast.single(app.world()).unwrap().0 .0, "FLOOR 3");

        app.world_mut().write_message(PlayerLevelUp {
            level: 6,
            unlocked_finisher: true,
        });
        app.update();
        assert_eq!(
            toast.single(app.world()).unwrap().0 .0,
            "LEVEL 6  -  Flip finisher unlocked"
        );

        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs(3));
        app.update();
        assert_eq!(*toast.single(app.world()).unwrap().1, Visibility::Hidden);
    }
}
