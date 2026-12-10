use bevy::prelude::*;

use crate::stats::{
    CriticalHit, Damage, Health, Level, Money, MovementSpeed, Progression, Revenge, XP,
};

use super::Player;

#[derive(Component)]
pub(crate) struct PlayerHud;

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
        ),
        With<Player>,
    >,
    mut hud: Query<&mut Text, With<PlayerHud>>,
) {
    let Ok(mut text) = hud.single_mut() else {
        return;
    };

    let status = match player.single() {
        Ok((health, rage, damage, crit, speed, level, xp, progression, money)) => {
            let rage_status = if rage.active { "  •  REVENGE" } else { "" };
            let multiplier = rage.multiplier();
            format!(
                "Health  {} / {}\nRage  {:.0} / {:.0}{}\nDamage  {:.0}   Speed  {:.0}\nCrit  {:.0}% ×{}\nLevel  {}   XP  {} / {}\nMoney  {}",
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

    if text.0 != status {
        text.0 = status;
    }
}
