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
pub(crate) struct PlayerHud;

#[derive(Component)]
pub(crate) struct DamageFrame;

#[derive(Component)]
pub(crate) struct DamageText;

#[derive(Component)]
pub(crate) struct ProgressToast;

pub(crate) fn spawn_player_hud(mut commands: Commands) {
    commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                top: px(16),
                left: px(16),
                padding: UiRect::axes(px(14), px(10)),
                ..default()
            },
            BackgroundColor(Color::srgba(0.06, 0.07, 0.10, 0.88)),
        ))
        .with_child((
            PlayerHud,
            Text::default(),
            TextFont {
                font_size: FontSize::Px(16.0),
                ..default()
            },
        ));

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
                    TextFont {
                        font_size: FontSize::Px(20.0),
                        ..default()
                    },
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
            TextFont {
                font_size: FontSize::Px(20.0),
                ..default()
            },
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
    bosses: Query<&Health, With<Boss>>,
    mut hud: Query<&mut Text, With<PlayerHud>>,
) {
    let Ok(mut text) = hud.single_mut() else {
        return;
    };

    let mut status = match player.single() {
        Ok((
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
        )) => {
            let rage_status = if rage.active { "  •  REVENGE" } else { "" };
            let multiplier = rage.multiplier();
            let dash_status = if dash.is_ready() {
                "Ready".to_owned()
            } else {
                format!("{:.1}s", dash.timer.remaining_secs())
            };
            let dash_upgrade = if combat.has_damaging_dash() {
                " · Damaging dash"
            } else {
                ""
            };
            let combo_status = if matches!(state, State::Attacking(3)) {
                "4 / 4 · Flip finisher".to_owned()
            } else if combat.has_finisher() {
                "4 hits · Flip finisher unlocked".to_owned()
            } else {
                format!(
                    "3 hits · Flip finisher at level {}",
                    PlayerCombat::FINISHER_LEVEL
                )
            };
            let exit_status = if playtest.0 {
                String::new()
            } else {
                let position = transform.translation.truncate();
                let exit = match portal.destination {
                    _ if portal.boss_locked => floor
                        .boss
                        .and_then(|boss| bosses.get(boss).ok())
                        .map_or_else(
                            || "Defeat Demon Slime to descend".to_owned(),
                            |hp| format!("Demon Slime  {} / {} · Exit locked", hp.current, hp.max),
                        ),
                    Some(_) if portal.fraction() >= 1.0 => "Descending…".to_owned(),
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
                            exit_arrow(offset),
                            (offset.length() / TILE_SIZE).ceil()
                        )
                    }
                    None => "Final floor".to_owned(),
                };
                format!("\nFloor {}  ·  {}", floor.floor, exit)
            };
            format!(
                "Health  {} / {}\nRage  {:.0} / {:.0}{}\nDamage  {:.0}   Speed  {:.0}\nCrit  {:.0}% ×{}\nLevel  {}   XP  {} / {}\nMoney  {}\nDash  {dash_status}{dash_upgrade}\nCombo  {combo_status}{exit_status}",
                health.current,
                health.max,
                rage.amount.floor(),
                rage.total,
                rage_status,
                (damage.amount as f32 * multiplier).round(),
                speed.speed as f32 * multiplier,
                crit.chance * 100.0,
                crit.multiplier,
                level.level,
                xp.amount,
                progression.xp_to_level_up(level.level),
                money.0,
            )
        }
        Err(_) => "Defeated".to_owned(),
    };

    if playtest.0 {
        status.push_str("\nF5  Retry room   F6  Unlock flip finisher");
    }

    if text.0 != status {
        text.0 = status;
    }
}

fn exit_arrow(offset: Vec2) -> &'static str {
    // Match the world axes to the isometric view used by the movement controls.
    let screen = Vec2::new(offset.x + offset.y, offset.y - offset.x);
    let arrows = ["→", "↗", "↑", "↖", "←", "↙", "↓", "↘"];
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
        (Some(boss), _, _) if boss.unlocked_dash => {
            Some("Demon Slime defeated · Damaging dash unlocked".to_owned())
        }
        (Some(_), _, _) => Some("Demon Slime defeated".to_owned()),
        (None, _, false) if *remaining > 0.0 && text.0.starts_with("Demon Slime defeated") => None,
        (None, Some(level), _) if level.unlocked_finisher => {
            Some(format!("LEVEL {}  ·  Flip finisher unlocked", level.level))
        }
        (None, Some(level), _) => Some(format!("LEVEL {}  ·  Health restored", level.level)),
        (None, None, true) => Some(match &floor.domain {
            Some(domain) => format!("FLOOR {}  ·  {}", floor.floor, domain.name),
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
            .add_systems(Startup, spawn_player_hud)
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
            "LEVEL 6  ·  Flip finisher unlocked"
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
            .add_systems(Startup, spawn_player_hud)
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
