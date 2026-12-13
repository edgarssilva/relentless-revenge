use bevy::prelude::*;

use crate::stats::{
    Cooldown, CriticalHit, Damage, Health, Level, Money, MovementSpeed, Progression, Revenge, XP,
};

use super::{combat::PlayerCombat, Player, PlayerHit, PlayerLevelUp};
use crate::{
    boss::Boss,
    floor::{BossDefeated, CombatPlaytest, FloorResource, GenerateFloorMessage},
    map::{generation::TILE_SIZE, walkable::PortalProgress},
    state::State,
};

#[derive(Component)]
pub(crate) struct DamageFrame;

#[derive(Component)]
pub(crate) struct DamageText;

#[derive(Component)]
pub(crate) struct ProgressToast;

#[derive(Clone, Copy)]
pub(crate) enum Meter {
    Health,
    Rage,
    Experience,
}

#[derive(Component)]
pub(crate) struct Fill {
    meter: Meter,
    fraction: Option<f32>,
}

#[derive(Component)]
pub(crate) enum Readout {
    Meter(Meter),
    Actions,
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
    assets: Res<AssetServer>,
    game: Res<crate::game_states::loading::GameAssets>,
) {
    let font = pixel_font(&game.font);
    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            left: px(16),
            top: px(16),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Start,
            ..default()
        })
        .with_children(|hud| {
            for (meter, path, base, light, shade) in [
                (Meter::Health, "ui/hp.png", 0xea3b42, 0xff7770, 0x9c2633),
                (Meter::Rage, "ui/rage.png", 0xf06530, 0xffb945, 0xa5312b),
                (Meter::Experience, "ui/xp.png", 0x3f5cb3, 0x9cb6f4, 0x293f7e),
            ] {
                // The 154 x 19 frames are drawn at 2x, with a 125 x 10 inset.
                hud.spawn((
                    ImageNode::new(assets.load(path)),
                    Node {
                        width: px(308),
                        height: px(38),
                        ..default()
                    },
                ))
                .with_children(|row| {
                    row.spawn((
                        Fill {
                            meter,
                            fraction: None,
                        },
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(40),
                            top: px(10),
                            width: px(0),
                            height: px(20),
                            border: UiRect::vertical(px(2)),
                            ..default()
                        },
                        BackgroundColor(Color::srgb_u32(base)),
                        BorderColor {
                            top: Color::srgb_u32(light),
                            bottom: Color::srgb_u32(shade),
                            ..default()
                        },
                    ));
                    row.spawn((
                        Readout::Meter(meter),
                        Text::default(),
                        font.clone(),
                        TextShadow {
                            offset: Vec2::splat(2.),
                            color: Color::BLACK,
                        },
                        Node {
                            position_type: PositionType::Absolute,
                            left: px(48),
                            top: px(-2),
                            ..default()
                        },
                    ));
                });
            }
            for label in [Readout::Actions, Readout::Objective, Readout::Details] {
                hud.spawn((
                    label,
                    Text::default(),
                    font.clone(),
                    Node {
                        margin: UiRect::top(px(4)),
                        padding: UiRect::horizontal(px(8)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.06, 0.05, 0.11, 0.9)),
                ));
            }
        });
    spawn_feedback(&mut commands, font);
}

fn spawn_feedback(commands: &mut Commands, font: TextFont) {
    commands
        .spawn((
            DamageFrame,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                border: UiRect::all(px(8)),
                padding: UiRect::top(px(18)),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Start,
                ..default()
            },
            BorderColor::all(Color::NONE),
            Visibility::Hidden,
            GlobalZIndex(10),
        ))
        .with_children(|frame| {
            frame
                .spawn((
                    Node {
                        padding: UiRect::axes(px(12), px(6)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.17, 0.02, 0.04, 0.92)),
                ))
                .with_child((
                    DamageText,
                    Text::default(),
                    TextColor(Color::srgb(1.0, 0.68, 0.65)),
                    font.clone(),
                ));
        });

    commands
        .spawn(Node {
            position_type: PositionType::Absolute,
            top: px(66),
            width: percent(100),
            justify_content: JustifyContent::Center,
            ..default()
        })
        .with_child((
            ProgressToast,
            Node {
                padding: UiRect::axes(px(18), px(8)),
                ..default()
            },
            Text::default(),
            TextColor(Color::srgb(0.85, 0.96, 1.0)),
            font.clone(),
            BackgroundColor(Color::srgba(0.07, 0.13, 0.22, 0.94)),
            Visibility::Hidden,
        ));
}

pub(crate) fn update_player_hud(
    player: Query<
        (
            &Health,
            &Revenge,
            &Damage,
            &CriticalHit,
            &MovementSpeed,
            &Level,
            &XP,
            &Progression,
            &Money,
            &PlayerCombat,
            &Cooldown,
            &State,
            &Transform,
        ),
        With<Player>,
    >,
    playtest: Res<CombatPlaytest>,
    floor: Res<FloorResource>,
    portal: Res<PortalProgress>,
    bosses: Query<(&Health, &Name), With<Boss>>,
    save: Option<Res<crate::progression::Save>>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mut fills: Query<(&mut Fill, &mut Node)>,
    mut labels: Query<(&Readout, &mut Text, &mut Node), Without<Fill>>,
) {
    let player = player.single().ok();
    let mut targets = [0.; 3];
    let mut messages = [String::new(), String::new(), String::new()];
    let mut actions = "DEFEATED".to_owned();
    let mut objective = String::new();
    let mut details = String::new();

    if let Some((
        health,
        rage,
        damage,
        crit,
        speed,
        level,
        xp,
        progression,
        money,
        combat,
        dash,
        state,
        transform,
    )) = player
    {
        let (earned, needed) = level_progress(level.level, xp.amount, progression);
        targets = [
            health.current as f32 / health.max.max(1) as f32,
            rage.amount / rage.total.max(1.),
            earned as f32 / needed.max(1) as f32,
        ];
        let mode = if rage.active { "REVENGE" } else { "RAGE" };
        messages = [
            format!("HP   {} / {}", health.current, health.max),
            format!("{mode}   {:.0} / {:.0}", rage.amount.floor(), rage.total),
            format!("LV {}  {}/{} XP", level.level, earned, needed),
        ];
        let dash_status = if dash.is_ready() {
            "READY".to_owned()
        } else {
            format!("{:.1}s", dash.timer.remaining_secs())
        };
        let upgrade = if combat.has_damaging_dash() { "+" } else { "" };
        actions = format!("DASH{upgrade} {dash_status}   {} G   [TAB]", money.0);
        if matches!(state, State::Attacking(3)) {
            actions = "FLIP FINISHER   4 / 4".to_owned();
        }
        if keys.pressed(KeyCode::Tab) {
            let multiplier = rage.multiplier();
            let combo = if combat.has_finisher() {
                "4 hits - Flip finisher".to_owned()
            } else {
                format!("3 hits - Flip at LV {}", PlayerCombat::FINISHER_LEVEL)
            };
            details = format!(
                "DMG {:.0}   SPD {:.0}   CRIT {:.0}% x{}\n{combo}",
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
                Some(_) if portal.fraction() >= 1.0 => "Descending...".to_owned(),
                Some(_) if portal.fraction() > 0.0 => {
                    format!("Descending  {:.0}%", portal.fraction() * 100.0)
                }
                Some(destination) if position.distance(destination) <= TILE_SIZE * 2.0 => {
                    "Stand on the exit ring".to_owned()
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
            if matches!(floor.floor, 3 | 4) {
                objective.push_str(&format!("\nFloor 5 boss - {}", floor.opening_boss.name()));
            }
            if floor.pending_relics > 0 && !keys.pressed(KeyCode::Tab) {
                details = crate::progression::relic_menu(&floor.relic_offer);
            }
        }
    }
    if playtest.0 {
        objective = "F5 Retry   F6 Unlock flip".to_owned();
    } else if let Some(save) = &save {
        let won = crate::progression::won(&floor, &portal);
        if player.is_none() || won {
            actions = if won { "VICTORY" } else { "DEFEATED" }.to_owned();
            objective = format!("Reached floor {}", floor.floor);
            details = save.shop();
        }
    }

    for (mut fill, mut node) in &mut fills {
        let target = player.map(|_| targets[fill.meter as usize]);
        let width = px(fill.advance(target, time.delta_secs()));
        if node.width != width {
            node.width = width;
        }
    }
    for (label, mut text, mut node) in &mut labels {
        let value = match label {
            Readout::Meter(meter) => &messages[*meter as usize],
            Readout::Actions => &actions,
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

impl Fill {
    fn advance(&mut self, target: Option<f32>, dt: f32) -> f32 {
        // Keep subpixel progress during slow rage decay. Ease 99% of a change in 150 ms.
        self.fraction = target.map(|value| {
            let end = value.clamp(0., 1.);
            let start = self.fraction.unwrap_or(end);
            end + (start - end) * (-31. * dt).exp()
        });
        (125. * self.fraction.unwrap_or_default()).round() * 2.
    }
}

fn level_progress(level: i32, xp: u32, progression: &Progression) -> (u32, u32) {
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
    mut toast: Query<(&mut Text, &mut Visibility), With<ProgressToast>>,
) {
    let level = levels.read().last();
    let boss = bosses.read().last();
    let entered_floor = floors.read().last().is_some() && !playtest.0;
    let Ok((mut text, mut visibility)) = toast.single_mut() else {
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
        (None, Some(level), _) => Some(format!("LEVEL {}  -  Health restored", level.level)),
        (None, None, true) => Some(match &floor.domain {
            Some(domain) => format!("FLOOR {}  -  {}", floor.floor, domain.name),
            None => format!("FLOOR {}", floor.floor),
        }),
        (None, None, false) => None,
    };

    if let Some(notice) = notice {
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

pub(crate) fn update_player_hit_feedback(
    mut hits: MessageReader<PlayerHit>,
    mut remaining: Local<f32>,
    time: Res<Time>,
    mut frame: Query<(&mut BorderColor, &mut Visibility), With<DamageFrame>>,
    mut label: Query<&mut Text, With<DamageText>>,
) {
    const LABEL_DURATION: f32 = 0.65;
    const FLASH_DURATION: f32 = 0.26;

    let damage = hits
        .read()
        .fold(0_u32, |total, hit| total.saturating_add(hit.0));
    if damage > 0 {
        *remaining = LABEL_DURATION;
        if let Ok(mut text) = label.single_mut() {
            text.0 = format!("-{damage} HP");
        }
    } else {
        *remaining = (*remaining - time.delta_secs()).max(0.0);
    }

    if let Ok((mut border, mut visibility)) = frame.single_mut() {
        let flash =
            ((*remaining - (LABEL_DURATION - FLASH_DURATION)) / FLASH_DURATION).clamp(0.0, 1.0);
        border.set_if_neq(BorderColor::all(Color::srgba(
            1.0,
            0.10,
            0.17,
            flash * 0.90,
        )));
        visibility.set_if_neq(if *remaining > 0.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn experience_resets_at_each_threshold_and_keeps_overflow() {
        let progression = Progression::new(100, 1.5);
        assert_eq!(level_progress(1, 0, &progression), (0, 150));
        assert_eq!(level_progress(2, 150, &progression), (0, 75));
        assert_eq!(level_progress(2, 166, &progression), (16, 75));
    }

    #[test]
    fn meters_ease_both_ways_and_snap_on_respawn() {
        let mut fill = Fill {
            meter: Meter::Rage,
            fraction: None,
        };
        assert_eq!(fill.advance(Some(0.), 0.), 0.);
        let rising = fill.advance(Some(1.), 0.016);
        assert!(rising > 0. && rising < 250.);
        assert_eq!(rising % 2., 0.);
        assert_eq!(fill.advance(Some(1.2), 0.2), 250.);
        assert!(fill.advance(Some(0.), 0.016) < 250.);
        assert_eq!(fill.advance(None, 0.), 0.);
        assert_eq!(fill.advance(Some(1.), 0.), 250.);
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

    #[test]
    fn player_hit_feedback_combines_hits_and_expires() {
        let mut app = App::new();
        app.add_message::<PlayerHit>()
            .insert_resource(Time::<()>::default())
            .add_systems(Startup, |mut commands: Commands| {
                spawn_feedback(&mut commands, default())
            })
            .add_systems(Update, update_player_hit_feedback);
        app.update();

        let mut frames = app
            .world_mut()
            .query_filtered::<&Visibility, With<DamageFrame>>();
        let mut labels = app.world_mut().query_filtered::<&Text, With<DamageText>>();
        assert_eq!(*frames.single(app.world()).unwrap(), Visibility::Hidden);

        app.world_mut().write_message(PlayerHit(7));
        app.world_mut().write_message(PlayerHit(12));
        app.update();
        assert_eq!(*frames.single(app.world()).unwrap(), Visibility::Inherited);
        assert_eq!(labels.single(app.world()).unwrap().0, "-19 HP");

        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs(1));
        app.update();
        assert_eq!(*frames.single(app.world()).unwrap(), Visibility::Hidden);
    }
}
