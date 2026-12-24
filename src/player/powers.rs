use bevy::picking::hover::Hovered;
use bevy::prelude::*;

use super::{
    combat::{PlayerCombat, RunUpgrade},
    Player,
};
use crate::{
    colors::{back, border, colors, words},
    floor::TriggerNextFloorMessage, game_states::loading::GameAssets, progression::RELICS,
};

const EXTRA: [(RunUpgrade, &str); 3] = [
    (
        RunUpgrade::FlipFinisher,
        "Flip Finisher   fourth strike hits all around",
    ),
    (
        RunUpgrade::DamagingDash,
        "Damaging Dash   hit enemies you cross",
    ),
    (
        RunUpgrade::ChainHook,
        "Chain Hook   dash then attack to pull",
    ),
];

fn options() -> impl Iterator<Item = (RunUpgrade, &'static str)> {
    EXTRA.into_iter().chain(RELICS)
}

#[derive(Resource, Default)]
pub(crate) struct PowerPanel {
    open: bool,
    draft: Vec<RunUpgrade>,
    applied: Vec<RunUpgrade>,
}

impl PowerPanel {
    fn toggle(&mut self, power: RunUpgrade) {
        use RunUpgrade::*;
        if self.draft.contains(&power) {
            self.draft
                .retain(|&p| p != power && !(power == FlipFinisher && p == HeavyLanding));
        } else {
            if power == HeavyLanding && !self.draft.contains(&FlipFinisher) {
                self.draft.push(FlipFinisher);
            }
            self.draft.push(power);
        }
    }

    pub fn build(&self) -> PlayerCombat {
        let mut build = PlayerCombat::default();
        for &power in &self.applied {
            build.grant(power);
        }
        build
    }
}

pub(crate) fn closed(panel: Res<PowerPanel>) -> bool {
    !panel.open
}

#[derive(Component)]
pub(crate) struct Overlay;

#[derive(Component, Clone, Copy)]
pub(crate) enum Choice {
    Power(RunUpgrade),
    Clear,
    Apply,
}

#[derive(Component)]
pub(crate) struct Summary;

pub(crate) fn spawn(mut commands: Commands, game: Res<GameAssets>) {
    let font = TextFont {
        font: game.font.clone().into(),
        font_size: FontSize::Px(24.),
        font_smoothing: bevy::text::FontSmoothing::None,
        ..default()
    };
    commands
        .spawn((
            Overlay,
            GlobalZIndex(100),
            Node {
                display: Display::None,
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            back(|c| c.tools.powers_behind),
        ))
        .with_children(|overlay| {
            overlay
                .spawn((
                    Node {
                        width: percent(96),
                        max_width: px(560),
                        max_height: percent(98),
                        padding: UiRect::all(px(12)),
                        row_gap: px(3),
                        flex_direction: FlexDirection::Column,
                        border: UiRect::all(px(2)),
                        ..default()
                    },
                    border(|c| c.menus.border),
                    back(|c| c.menus.panel),
                ))
                .with_children(|panel| {
                    panel.spawn((
                        Text::new("POWER LAB     /     P to cancel"),
                        font.clone(),
                        words(|c| c.tools.powers_title),
                    ));
                    panel.spawn((Summary, Text::default(), font.clone()));
                    for (choice, label) in options()
                        .map(|(power, label)| (Choice::Power(power), label))
                        .chain([
                            (Choice::Clear, "Clear all"),
                            (Choice::Apply, "Enter   /   Restart with selection"),
                        ])
                    {
                        panel
                            .spawn((
                                Hovered::default(),
                                choice,
                                Node {
                                    height: px(32),
                                    min_height: px(0),
                                    padding: UiRect::horizontal(px(10)),
                                    align_items: AlignItems::Center,
                                    ..default()
                                },
                                BackgroundColor::default(),
                            ))
                            .with_child((Text::new(label), font.clone(), Pickable::IGNORE));
                    }
                });
        });
}

pub(crate) fn update(
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut panel: ResMut<PowerPanel>,
    mut overlay: Query<&mut Node, With<Overlay>>,
    mut buttons: Query<(&Choice, &Hovered, &mut BackgroundColor)>,
    mut summary: Query<&mut Text, With<Summary>>,
    players: Query<&PlayerCombat, With<Player>>,
    mut time: ResMut<Time<Virtual>>,
    mut requests: MessageWriter<TriggerNextFloorMessage>,
) {
    let Ok(mut root) = overlay.single_mut() else {
        return;
    };
    if keys.just_pressed(KeyCode::KeyP) {
        panel.open = !panel.open;
        if panel.open {
            panel.draft = match players.single() {
                Ok(build) => options()
                    .filter_map(|(p, _)| build.has(p).then_some(p))
                    .collect(),
                Err(_) => panel.applied.clone(),
            };
            time.pause();
        }
    }
    if panel.open {
        let mut apply = keys.just_pressed(KeyCode::Enter);
        for (choice, interaction, _) in &buttons {
            if interaction.0 && mouse.just_released(MouseButton::Left) {
                match *choice {
                    Choice::Power(power) => panel.toggle(power),
                    Choice::Clear => panel.draft.clear(),
                    Choice::Apply => apply = true,
                }
            }
        }
        if apply {
            panel.applied = panel.draft.clone();
            panel.open = false;
            requests.write(TriggerNextFloorMessage);
        }
    }
    if !panel.open {
        if root.display != Display::None {
            root.display = Display::None;
            time.unpause();
        }
        return;
    }
    if root.display != Display::Flex {
        root.display = Display::Flex;
    }
    for (choice, interaction, mut color) in &mut buttons {
        let selected = match choice {
            Choice::Power(p) => panel.draft.contains(p),
            Choice::Apply => true,
            Choice::Clear => false,
        };
        let menus = &colors().menus;
        let paint = match (selected, interaction.0) {
            (true, true) => menus.main_hover,
            (true, false) => menus.main,
            (false, true) => menus.row_hover,
            (false, false) => menus.row,
        };
        color.set_if_neq(BackgroundColor(paint.color()));
    }
    if let Ok(mut text) = summary.single_mut() {
        let choir = panel.draft.contains(&RunUpgrade::Backblast)
            && panel.draft.contains(&RunUpgrade::SplitBell);
        **text = format!(
            "{} selected   /   {}",
            panel.draft.len(),
            if choir {
                "Bell Choir active"
            } else {
                "Click powers to toggle"
            }
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use RunUpgrade::*;

    #[test]
    fn selection_is_staged_and_rebuilds_without_stacking() {
        let mut panel = PowerPanel::default();
        for (power, _) in options() {
            panel.toggle(power);
        }
        assert!(!panel.build().has_finisher());
        panel.applied = panel.draft.clone();
        let build = panel.build();
        assert!(options().all(|(p, _)| build.has(p)));
        assert!(build.bell_choir());
        panel.toggle(FlipFinisher);
        assert!(!panel.draft.contains(&HeavyLanding));
        panel.toggle(HeavyLanding);
        assert!(panel.draft.contains(&FlipFinisher));
        panel.applied = panel.draft.clone();
        assert_eq!(panel.build().steps().len(), 4);
    }
}
