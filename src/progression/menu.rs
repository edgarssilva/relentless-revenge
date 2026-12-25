//! What the menus say and do: pause, the question before quitting and the end of a run.
//! `rendering::hud::menu` paints them.
use super::*;
use crate::{
    player::{
        items::{Item, Items},
        powers,
    },
    stats::{CriticalHit, Revenge},
};

/// After a death the fingers still fight. They must not buy anything or start a new run.
const LET_GO: f32 = 0.8;

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub(crate) enum Action {
    #[default]
    Resume,
    Blades,
    Health,
    Style,
    Healing,
    Aim,
    Retry,
    Quit,
    Confirm,
}

#[derive(Clone, Copy, PartialEq)]
enum Screen {
    Pause,
    Quit,
    /// The run is over. True when he won.
    Results(bool),
}

/// What stands at the end of a line.
#[derive(Default)]
pub(crate) enum Value {
    #[default]
    Nothing,
    Gold(u32),
    Words(String),
}

#[derive(Default)]
pub(crate) struct Row {
    action: Action,
    pub label: &'static str,
    pub value: Value,
    /// One line about it, only seen while he is on it.
    pub hint: String,
    /// False when he can not have it yet.
    pub open: bool,
    /// Something for the next run.
    pub shop: bool,
}

impl Row {
    fn new(action: Action, label: &'static str) -> Self {
        Self {
            action,
            label,
            open: true,
            ..default()
        }
    }

    #[cfg(test)]
    pub fn line(shop: bool) -> Self {
        Self {
            shop,
            ..Self::new(Action::Resume, "Line")
        }
    }
}

/// What he is made of, kept so it can still be read after he died.
#[derive(Default, Clone)]
pub(crate) struct Run {
    pub powers: Vec<RunUpgrade>,
    pub items: Vec<Item>,
    pub damage: f32,
    pub critical: f64,
    pub gold: u32,
}

#[derive(Default)]
pub(crate) struct Page {
    pub title: &'static str,
    pub note: String,
    pub rows: Vec<Row>,
    /// His gold, when there is something to buy.
    pub coins: Option<u32>,
    pub keys: Vec<(&'static str, &'static str)>,
    pub run: Run,
}

#[derive(Resource, Default)]
pub(crate) struct Menu {
    screen: Option<Screen>,
    pub page: Page,
    pub focus: usize,
    /// The line under the mouse.
    pub hovered: Option<usize>,
    pub(super) clicked: Option<Action>,
    /// Seconds since this screen opened, and since he moved to this line.
    open_for: f32,
    here_for: f32,
}

impl Menu {
    pub fn active(&self) -> bool {
        self.screen.is_some()
    }

    pub fn focus_on(&mut self, row: usize) {
        if row != self.focus {
            (self.focus, self.here_for) = (row, 0.);
        }
    }

    /// Zero to one while the two cuts are drawn.
    pub fn settled(&self) -> f32 {
        (self.here_for / 0.1).min(1.)
    }
}

pub(crate) fn unpaused(menu: Res<Menu>) -> bool {
    !matches!(menu.screen, Some(Screen::Pause | Screen::Quit))
}

pub(super) fn register(app: &mut App) {
    app.init_resource::<Menu>()
        .add_systems(
            Update,
            (buttons, change_aim)
                .chain()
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

/// Arrows, WASD or the mouse to move, Enter, Space or a click to choose.
pub(crate) fn buttons(
    time: Res<Time<Real>>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut menu: ResMut<Menu>,
) {
    if !menu.active() {
        if menu.clicked.is_some() {
            menu.clicked = None;
        }
        return;
    }
    menu.clicked = None;
    menu.open_for += time.delta_secs();
    menu.here_for += time.delta_secs();
    let rows = menu.page.rows.len();
    if rows == 0 || matches!(menu.screen, Some(Screen::Results(_))) && menu.open_for < LET_GO {
        return;
    }
    let pressed = |codes: [KeyCode; 2]| codes.iter().any(|&code| keys.just_pressed(code));
    if pressed([KeyCode::ArrowDown, KeyCode::KeyS]) {
        let next = (menu.focus + 1) % rows;
        menu.focus_on(next);
    }
    if pressed([KeyCode::ArrowUp, KeyCode::KeyW]) {
        let next = (menu.focus + rows - 1) % rows;
        menu.focus_on(next);
    }
    let click = menu
        .hovered
        .filter(|_| mouse.just_released(MouseButton::Left));
    let chosen = click.or(pressed([KeyCode::Enter, KeyCode::Space]).then_some(menu.focus));
    if let Some(row) = chosen.and_then(|row| menu.page.rows.get(row)) {
        menu.clicked = row.open.then_some(row.action);
    }
}

fn change_aim(menu: Res<Menu>, save: Option<ResMut<Save>>) {
    if let (Some(Action::Aim), Some(mut save)) = (menu.clicked, save) {
        save.aim = match save.aim {
            Aim::Mouse => Aim::Movement,
            Aim::Movement => Aim::Mouse,
        };
    }
}

// Change modes after gameplay so a resume click cannot also trigger an attack.
fn refresh(
    mut menu: ResMut<Menu>,
    keys: Res<ButtonInput<KeyCode>>,
    mut clock: ResMut<Time<Virtual>>,
    floor: Res<FloorResource>,
    portal: Res<PortalProgress>,
    players: Query<(), With<Player>>,
    stats: Query<(&PlayerCombat, &Damage, &CriticalHit, &Money, &Revenge, &Items), With<Player>>,
    profile: Option<Res<Save>>,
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
            (Some(Quit), Some(Action::Confirm)) => {
                exit.write(AppExit::Success);
                return;
            }
            (Some(Quit), _) if escape => Some(Pause),
            (Some(Quit), Some(Action::Resume)) => Some(Pause),
            (Some(Pause), Some(Action::Quit)) => Some(Quit),
            (Some(Pause), Some(Action::Resume)) => None,
            (Some(Pause), _) if escape => None,
            (None, _) if escape && floor.floor > 0 => Some(Pause),
            (Some(Results(_)), _) => None,
            (current, _) => current,
        }
    };
    // The end of a run has its own way out, he is not there to come back to.
    if menu.clicked == Some(Action::Quit) && results {
        exit.write(AppExit::Success);
        return;
    }
    // The last look at him. A dead player is already gone.
    if let Ok((build, damage, critical, money, rage, items)) = stats.single() {
        let run = &mut menu.page.run;
        run.powers.clear();
        run.powers.extend(build.shown());
        run.items.clear();
        run.items.extend_from_slice(items.held());
        run.damage = damage.amount as f32 * rage.multiplier();
        (run.critical, run.gold) = (critical.chance, money.0);
    }
    if next != menu.screen {
        if next.is_some() {
            clock.pause();
        } else {
            clock.unpause();
        }
        menu.screen = next;
        menu.clicked = None;
        (menu.focus, menu.hovered) = (0, None);
        (menu.open_for, menu.here_for) = (0., 0.);
    }
    if let Some(screen) = next {
        let run = std::mem::take(&mut menu.page.run);
        menu.page = write(screen, &floor, profile.as_ref().map(|p| &***p), run);
    }
}

fn write(screen: Screen, floor: &FloorResource, profile: Option<&Profile>, run: Run) -> Page {
    let place = match &floor.domain {
        Some(domain) => format!("Floor {}, {}", floor.floor, domain.name),
        None => format!("Floor {}", floor.floor),
    };
    let choose = ("Enter", "Choose");
    match screen {
        Screen::Pause => Page {
            title: "Paused",
            note: place,
            rows: [Row::new(Action::Resume, "Resume")]
                .into_iter()
                .chain(profile.map(aim))
                .chain([Row::new(Action::Quit, "Quit to desktop")])
                .collect(),
            keys: vec![choose, ("Esc", "Resume")],
            coins: None,
            run,
        },
        Screen::Quit => Page {
            title: "Quit?",
            note: "The run ends. Your gold stays.".into(),
            rows: vec![
                Row::new(Action::Resume, "Keep playing"),
                Row::new(Action::Confirm, "Quit to desktop"),
            ],
            keys: vec![choose, ("Esc", "Back")],
            coins: None,
            run,
        },
        Screen::Results(victory) => {
            let mut rows = vec![Row::new(Action::Retry, "New run")];
            rows.extend(profile.into_iter().flat_map(shop));
            rows.push(Row::new(Action::Quit, "Quit to desktop"));
            Page {
                title: if victory { "Victory" } else { "Defeated" },
                note: place,
                rows,
                coins: profile.map(|profile| profile.coins),
                keys: vec![choose, ("F5", "New run")],
                run,
            }
        }
    }
}

fn aim(profile: &Profile) -> Row {
    let (way, hint) = match profile.aim {
        Aim::Mouse => ("Mouse", "A click cuts toward the cursor"),
        Aim::Movement => ("Movement", "A click cuts the way you walk"),
    };
    Row {
        value: Value::Words(way.into()),
        hint: hint.into(),
        ..Row::new(Action::Aim, "Aim")
    }
}

/// What he can buy with the gold he brought back.
fn shop(profile: &Profile) -> [Row; 4] {
    let upgrade = |action, label, rank, step| {
        let bonus = rank * step;
        let price = Profile::price(rank);
        let (value, hint) = match price {
            Some(price) if rank == 0 => (Value::Gold(price), format!("+{step}% in every run")),
            Some(price) => (
                Value::Gold(price),
                format!("+{bonus}% now, then +{}%", bonus + step),
            ),
            None => (Value::Words("Full".into()), format!("+{bonus}%")),
        };
        Row {
            value,
            hint,
            open: price.is_some_and(|price| price <= profile.coins),
            shop: true,
            ..Row::new(action, label)
        }
    };
    let unlocked = profile.combat_dashes >= MILESTONE;
    let (style, effect) = match profile.style {
        Footwork::Standard => ("Standard", "Normal dash"),
        Footwork::Sidestep => ("Sidestep", "25% shorter, back 20% sooner"),
        Footwork::LongStride => ("Long Stride", "30% longer, back 15% later"),
    };
    let dash = Row {
        value: Value::Words(if unlocked {
            style.into()
        } else {
            format!("{}/{MILESTONE}", profile.combat_dashes)
        }),
        hint: if unlocked {
            effect.into()
        } else {
            "Dash near enemies to unlock".into()
        },
        open: unlocked,
        shop: true,
        ..Row::new(Action::Style, "Footwork")
    };
    let heals = profile.levels >= HEALING_LEVELS;
    let healing = Row {
        value: Value::Words(if heals {
            "Yours".into()
        } else {
            format!("{}/{HEALING_LEVELS}", profile.levels)
        }),
        hint: if heals {
            "A new level heals you".into()
        } else {
            "Gain levels in any run to unlock".into()
        },
        open: heals,
        shop: true,
        ..Row::new(Action::Healing, "Level healing")
    };
    [
        upgrade(
            Action::Blades,
            "Blade damage",
            profile.blades,
            Profile::BLADES,
        ),
        upgrade(Action::Health, "Max health", profile.hide, Profile::HIDE),
        dash,
        healing,
    ]
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    struct Stage(App, std::path::PathBuf);

    impl Stage {
        fn new() -> Self {
            let dir = std::env::temp_dir().join(format!("rr-menu-{}", Rng::new().u64(..)));
            let mut app = App::new();
            app.init_resource::<Menu>()
                .init_resource::<Time<Virtual>>()
                .init_resource::<Time<Real>>()
                .init_resource::<PortalProgress>()
                .init_resource::<ButtonInput<KeyCode>>()
                .init_resource::<ButtonInput<MouseButton>>()
                .insert_resource(FloorResource {
                    floor: 2,
                    ..default()
                })
                .add_systems(Update, (buttons, change_aim).chain())
                .add_systems(Last, (refresh, save_changes));
            setup(&mut app.world_mut().commands(), &dir);
            app.world_mut().flush();
            app.world_mut().resource_mut::<Save>().coins = 100;
            Self(app, dir)
        }

        fn tap(&mut self, key: KeyCode) {
            let app = &mut self.0;
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(key);
            app.update();
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .reset_all();
        }

        fn wait(&mut self, seconds: f32) {
            self.0
                .world_mut()
                .resource_mut::<Time<Real>>()
                .advance_by(Duration::from_secs_f32(seconds));
            self.0.update();
            self.0
                .world_mut()
                .resource_mut::<Time<Real>>()
                .advance_by(Duration::ZERO);
        }

        fn menu(&self) -> &Menu {
            self.0.world().resource()
        }

        fn paused(&self) -> bool {
            self.0.world().resource::<Time<Virtual>>().is_paused()
        }
    }

    impl Drop for Stage {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.1);
        }
    }

    #[test]
    fn pause_works_without_a_mouse_and_escape_always_goes_back() {
        let mut stage = Stage::new();
        stage.0.world_mut().spawn(Player);
        stage.tap(KeyCode::Escape);
        assert!(stage.paused() && stage.menu().page.title == "Paused");
        assert!(stage
            .menu()
            .page
            .rows
            .iter()
            .all(|row| row.open && !row.shop));
        // Up from the first line is the last one: quit, but only after a question.
        stage.tap(KeyCode::ArrowUp);
        stage.tap(KeyCode::Enter);
        assert_eq!(stage.menu().page.title, "Quit?");
        assert_eq!(stage.menu().focus, 0);
        stage.tap(KeyCode::Escape);
        assert_eq!(stage.menu().page.title, "Paused");
        stage.tap(KeyCode::Space);
        assert!(!stage.paused() && !stage.menu().active());

        stage.tap(KeyCode::Escape);
        stage.0.world_mut().resource_mut::<Menu>().hovered = Some(0);
        let mut mouse = stage
            .0
            .world_mut()
            .resource_mut::<ButtonInput<MouseButton>>();
        mouse.press(MouseButton::Left);
        mouse.release(MouseButton::Left);
        stage.0.update();
        assert!(!stage.paused());
    }

    #[test]
    fn aim_changes_in_the_pause_menu_and_is_saved_right_away() {
        let mut stage = Stage::new();
        stage.0.world_mut().spawn(Player);
        stage.tap(KeyCode::Escape);
        stage.tap(KeyCode::ArrowDown);
        let shown = |stage: &Stage| {
            let row = &stage.menu().page.rows[1];
            assert_eq!(row.label, "Aim");
            match &row.value {
                Value::Words(words) => words.clone(),
                _ => panic!("Aim shows no value"),
            }
        };
        let saved = |stage: &Stage| {
            let mut app = App::new();
            setup(&mut app.world_mut().commands(), &stage.1);
            app.world_mut().flush();
            app.world().resource::<Save>().aim
        };
        assert_eq!(shown(&stage), "Mouse");
        stage.tap(KeyCode::Enter);
        assert_eq!(saved(&stage), Aim::Movement);
        // One press is one change, and the game stays paused.
        stage.0.update();
        assert_eq!(shown(&stage), "Movement");
        assert!(stage.paused());

        stage.0.world_mut().resource_mut::<Menu>().hovered = Some(1);
        let mut mouse = stage
            .0
            .world_mut()
            .resource_mut::<ButtonInput<MouseButton>>();
        mouse.press(MouseButton::Left);
        mouse.release(MouseButton::Left);
        stage.0.update();
        assert_eq!(saved(&stage), Aim::Mouse);
    }

    #[test]
    fn results_wait_for_calm_hands_and_sell_only_what_he_can_pay() {
        let mut stage = Stage::new();
        stage.0.update();
        assert!(stage.paused() && stage.menu().page.title == "Defeated");
        stage.tap(KeyCode::Space);
        assert_eq!(stage.menu().clicked, None);
        stage.wait(1.);
        let open = |stage: &Stage| {
            let rows = stage.menu().page.rows.iter().filter(|row| row.open);
            rows.map(|row| row.action).collect::<Vec<_>>()
        };
        use Action::*;
        assert_eq!(open(&stage), [Retry, Blades, Health, Quit]);
        stage.tap(KeyCode::KeyS);
        stage.tap(KeyCode::Enter);
        assert_eq!(stage.menu().clicked, Some(Blades));
        stage.0.world_mut().resource_mut::<Save>().buy(true);
        stage.wait(0.);
        assert_eq!(open(&stage), [Retry, Quit]);
        // He stays on the line, but there is nothing to buy with.
        stage.tap(KeyCode::Enter);
        assert_eq!((stage.menu().focus, stage.menu().clicked), (1, None));
    }
}
