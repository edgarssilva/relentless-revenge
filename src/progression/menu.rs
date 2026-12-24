use super::*;
use crate::{
    colors::{back, border, colors, words, Pick},
    game_states::loading::GameAssets,
    player::powers,
};
use bevy::picking::hover::Hovered;

#[derive(Component, Clone, Copy, PartialEq)]
pub(super) enum Action {
    Blades,
    Health,
    Style,
    Retry,
    Resume,
    Quit,
    Confirm,
}

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Pause,
    Quit,
    Results(bool),
}

#[derive(Resource, Default)]
pub(crate) struct Menu {
    screen: Option<Screen>,
    root: Option<Entity>,
    pub(super) clicked: Option<Action>,
}

impl Menu {
    pub(crate) fn active(&self) -> bool {
        self.screen.is_some()
    }
}

pub(crate) fn unpaused(menu: Res<Menu>) -> bool {
    !matches!(menu.screen, Some(Screen::Pause | Screen::Quit))
}

pub(super) fn register(app: &mut App) {
    app.init_resource::<Menu>()
        .add_systems(
            Update,
            buttons
                .before(between_runs)
                .run_if(in_state(GameState::InGame)),
        )
        .add_systems(
            Last,
            refresh
                .run_if(in_state(GameState::InGame))
                .run_if(powers::closed),
        );
}

const GOLD: Pick = |c| c.menus.title;
const WHITE: Pick = |c| c.menus.text;
const MUTED: Pick = |c| c.menus.quiet;
const MINT: Pick = |c| c.menus.good;

fn buttons(
    mut menu: ResMut<Menu>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut rows: Query<(&Action, &Hovered, &mut BackgroundColor)>,
) {
    menu.clicked = None;
    for (action, hover, mut bg) in &mut rows {
        let primary = matches!(action, Action::Retry | Action::Resume);
        let menus = &colors().menus;
        bg.0 = match (primary, hover.0) {
            (true, true) => menus.main_hover,
            (true, false) => menus.main,
            (false, true) => menus.row_hover,
            _ => menus.row,
        }
        .color();
        if hover.0 && mouse.just_released(MouseButton::Left) {
            menu.clicked = Some(*action);
        }
    }
}

// Change modes after gameplay so a resume click cannot also trigger an attack.
fn refresh(
    mut commands: Commands,
    mut menu: ResMut<Menu>,
    keys: Res<ButtonInput<KeyCode>>,
    mut clock: ResMut<Time<Virtual>>,
    floor: Res<FloorResource>,
    portal: Res<PortalProgress>,
    players: Query<(), With<Player>>,
    profile: Option<Res<Save>>,
    assets: Res<GameAssets>,
    mut exit: MessageWriter<AppExit>,
) {
    use Screen::*;
    let victory = won(&floor, &portal);
    let results = profile.is_some() && floor.floor > 0 && (players.is_empty() || victory);
    let escape = keys.just_pressed(KeyCode::Escape);
    let next = if results {
        Some(Results(victory))
    } else {
        match (menu.screen, menu.clicked) {
            (Some(Quit), _) if escape => Some(Pause),
            (Some(Quit), Some(Action::Confirm)) => {
                exit.write(AppExit::Success);
                return;
            }
            (Some(Pause), Some(Action::Quit)) => Some(Quit),
            (Some(Pause | Quit), Some(Action::Resume)) => None,
            (Some(Pause), _) if escape => None,
            (None, _) if escape && floor.floor > 0 => Some(Pause),
            (Some(Results(_)), _) => None,
            (current, _) => current,
        }
    };
    if next == menu.screen && (next.is_none() || !profile.as_ref().is_some_and(|p| p.is_changed()))
    {
        return;
    }
    if let Some(root) = menu.root.take() {
        commands.entity(root).despawn();
    }
    menu.screen = next;
    let Some(screen) = next else {
        clock.unpause();
        return;
    };
    clock.pause();
    menu.root = Some(draw(
        &mut commands,
        &assets,
        screen,
        floor.floor,
        profile.as_ref().map(|p| &***p),
    ));
}

fn draw(
    commands: &mut Commands,
    assets: &GameAssets,
    screen: Screen,
    floor: u32,
    profile: Option<&Profile>,
) -> Entity {
    let label = |value: String, size, color| {
        (
            Text::new(value),
            TextFont {
                font: assets.font.clone().into(),
                font_size: FontSize::Px(size),
                font_smoothing: bevy::text::FontSmoothing::None,
                ..default()
            },
            words(color),
            Pickable::IGNORE,
        )
    };
    let shopping = matches!(screen, Screen::Results(_));
    let title = match screen {
        Screen::Pause => "PAUSED",
        Screen::Quit => "QUIT TO DESKTOP?",
        Screen::Results(true) => "VICTORY",
        Screen::Results(false) => "DEFEATED",
    };
    commands
        .spawn((
            GlobalZIndex(200),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            back(|c| c.menus.behind),
        ))
        .with_children(|root| {
            root.spawn((
                Node {
                    width: percent(96),
                    max_width: px(560),
                    padding: UiRect::all(px(20)),
                    row_gap: px(8),
                    flex_direction: FlexDirection::Column,
                    border: UiRect::all(px(2)),
                    ..default()
                },
                back(|c| c.menus.panel),
                border(|c| c.menus.border),
            ))
            .with_children(|panel| {
                panel.spawn(label(format!("{title}    /    F{floor}"), 36., GOLD));
                let row = |panel: &mut ChildSpawnerCommands,
                           action: Option<Action>,
                           name: String,
                           detail: String,
                           right: String,
                           accent| {
                    let mut item = panel.spawn((
                        Node {
                            padding: UiRect::axes(px(14), px(9)),
                            align_items: AlignItems::Center,
                            justify_content: JustifyContent::SpaceBetween,
                            ..default()
                        },
                        back(|c| c.menus.row),
                    ));
                    if let Some(action) = action {
                        item.insert((action, Hovered::default()));
                    }
                    item.with_children(|item| {
                        item.spawn((
                            Node {
                                flex_direction: FlexDirection::Column,
                                ..default()
                            },
                            Pickable::IGNORE,
                        ))
                        .with_children(|left| {
                            left.spawn(label(name, 26., WHITE));
                            if !detail.is_empty() {
                                left.spawn(label(detail, 21., MUTED));
                            }
                        });
                        item.spawn(label(right, 24., accent));
                    });
                };
                if screen == Screen::Quit {
                    panel.spawn(label(
                        "This run will end. Permanent upgrades are saved.".into(),
                        22.,
                        MUTED,
                    ));
                    row(
                        panel,
                        Some(Action::Confirm),
                        "Quit game".into(),
                        String::new(),
                        "Confirm".into(),
                        GOLD,
                    );
                } else if let Some(p) = profile {
                    panel.spawn(label(
                        format!("PERMANENT UPGRADES      /      {} G", p.coins),
                        26.,
                        MINT,
                    ));
                    panel.spawn(label(
                        if shopping {
                            "Spend gold for your next run."
                        } else {
                            "Upgrade after victory or defeat."
                        }
                        .into(),
                        22.,
                        MUTED,
                    ));
                    for (action, key, name, rank, step) in [
                        (Action::Blades, 1, "Dagger damage", p.blades, Profile::BLADES),
                        (Action::Health, 2, "Max health", p.hide, Profile::HIDE),
                    ] {
                        let cost = Profile::price(rank);
                        let can_buy = shopping && cost.is_some_and(|n| n <= p.coins);
                        let bonus = rank * step;
                        let last = Profile::RANKS;
                        let detail = match cost {
                            Some(_) => format!("Rank {rank}/{last}    +{bonus}%  >  +{}%", bonus + step),
                            None => format!("Rank {last}/{last}    +{bonus}%"),
                        };
                        let price = match cost {
                            None => "MAX".into(),
                            Some(n) if can_buy => format!("[{key}]  {n} G"),
                            Some(n) => format!("{n} G"),
                        };
                        row(
                            panel,
                            can_buy.then_some(action),
                            name.into(),
                            detail,
                            price,
                            if can_buy { GOLD } else { MUTED },
                        );
                    }
                    let unlocked = p.combat_dashes >= MILESTONE;
                    let (style, effect) = match p.style {
                        Footwork::Standard => ("Standard", "Normal range and cooldown"),
                        Footwork::Sidestep => ("Sidestep", "-25% range    -20% cooldown"),
                        Footwork::LongStride => ("Long Stride", "+30% range    +15% cooldown"),
                    };
                    row(
                        panel,
                        (unlocked && shopping).then_some(Action::Style),
                        format!("Footwork  /  {style}"),
                        if unlocked {
                            effect.into()
                        } else {
                            format!("Combat dashes   {} / {MILESTONE}", p.combat_dashes)
                        },
                        if !unlocked {
                            "Locked"
                        } else if shopping {
                            "[3] Cycle"
                        } else {
                            "Equipped"
                        }
                        .into(),
                        MINT,
                    );
                }
                if shopping {
                    row(
                        panel,
                        Some(Action::Retry),
                        "New run".into(),
                        String::new(),
                        "[F5]".into(),
                        WHITE,
                    );
                } else {
                    row(
                        panel,
                        Some(Action::Resume),
                        "Resume".into(),
                        String::new(),
                        if screen == Screen::Pause { "[Esc]" } else { "" }.into(),
                        WHITE,
                    );
                    if screen == Screen::Pause {
                        row(
                            panel,
                            Some(Action::Quit),
                            "Quit to desktop".into(),
                            String::new(),
                            ">".into(),
                            MUTED,
                        );
                    }
                }
            });
        })
        .id()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pause_blocks_play_and_results_allow_only_affordable_upgrades() {
        let dir = std::env::temp_dir().join(format!("rr-menu-{}", Rng::new().u64(..)));
        let mut app = App::new();
        app.init_resource::<Menu>()
            .init_resource::<Time<Virtual>>()
            .init_resource::<PortalProgress>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ButtonInput<MouseButton>>()
            .init_resource::<crate::rendering::cinematic::Director>()
            .insert_resource(FloorResource {
                floor: 2,
                ..default()
            })
            .insert_resource(GameAssets {
                font: default(),
                map_texture: default(),
                shadow_texture: default(),
            })
            .add_systems(Update, buttons)
            .add_systems(Last, refresh);
        setup(&mut app.world_mut().commands(), &dir);
        app.world_mut().flush();
        app.world_mut().resource_mut::<Save>().coins = 100;
        let player = app.world_mut().spawn(Player).id();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        let actions = |app: &mut App| {
            let world = app.world_mut();
            world
                .query::<&Action>()
                .iter(world)
                .copied()
                .collect::<Vec<_>>()
        };
        assert!(app.world().resource::<Time<Virtual>>().is_paused());
        assert!(actions(&mut app).contains(&Action::Resume));
        assert!(!actions(&mut app).contains(&Action::Blades));
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .reset_all();
        let world = app.world_mut();
        let resume = world
            .query::<(Entity, &Action)>()
            .iter(world)
            .find(|(_, action)| **action == Action::Resume)
            .unwrap()
            .0;
        world.entity_mut(resume).insert(Hovered(true));
        let mut mouse = world.resource_mut::<ButtonInput<MouseButton>>();
        mouse.press(MouseButton::Left);
        mouse.release(MouseButton::Left);
        app.update();
        assert!(!app.world().resource::<Time<Virtual>>().is_paused());
        assert!(actions(&mut app).is_empty());
        app.world_mut().despawn(player);
        app.update();
        assert!(actions(&mut app).contains(&Action::Blades));
        assert!(!actions(&mut app).contains(&Action::Style));
        app.world_mut().resource_mut::<Save>().buy(true);
        app.update();
        assert!(actions(&mut app) == [Action::Retry]);
        std::fs::remove_dir_all(dir).unwrap();
    }
}
