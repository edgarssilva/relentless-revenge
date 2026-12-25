//! Playing on a phone. The fingers press the same keys as on a PC, so the rest of the game
//! does not know about them.
#![cfg_attr(not(target_os = "android"), allow(dead_code))]
use bevy::{
    input::{touch::Touches, InputSystems},
    prelude::*,
    window::PrimaryWindow,
};
use leafwing_input_manager::plugin::InputManagerSystem;

use crate::{
    colors::colors,
    player::{
        combat::{PlayerCombat, RunUpgrade},
        Player,
    },
    progression::menu::Menu,
    speed::Speed,
    GameState,
};

/// How far the thumb moves for the ring to be full, in points. There are 160 in an inch.
const STICK: f32 = 52.;
/// A thumb that only rests does not walk.
const REST: f32 = 12.;
/// Each of the eight ways gets the same share of the circle.
const DIAGONAL: f32 = 0.383;
/// A button also takes fingers a little beside it.
const MARGIN: f32 = 12.;

#[derive(Component, Clone, Copy, Debug, Eq, PartialEq)]
enum Button {
    Attack,
    Dash,
    Smoke,
    Pause,
    /// Shows how fast the game runs. A tap changes how many pixels it draws.
    Speed,
}

impl Button {
    const ALL: [Self; 5] = [
        Self::Attack,
        Self::Dash,
        Self::Smoke,
        Self::Pause,
        Self::Speed,
    ];

    fn key(self) -> KeyCode {
        match self {
            Self::Attack => KeyCode::KeyJ,
            Self::Dash => KeyCode::Space,
            Self::Smoke => KeyCode::KeyK,
            Self::Pause => KeyCode::Escape,
            Self::Speed => KeyCode::F3,
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Attack => "Attack",
            Self::Dash => "Dash",
            Self::Smoke => "Smoke",
            Self::Pause => "II",
            Self::Speed => "",
        }
    }

    /// From the right edge and from the bottom to the middle, then how wide it is.
    fn place(self, window: Vec2) -> (Vec2, f32) {
        let (right, bottom, wide) = match self {
            Self::Attack => (78., 82., 96.),
            Self::Dash => (170., 56., 68.),
            Self::Smoke => (62., 178., 62.),
            Self::Pause => (44., window.y - 60., 44.),
            Self::Speed => (window.x - 50., window.y - 60., 52.),
        };
        (window - Vec2::new(right, bottom), wide)
    }

    fn at(point: Vec2, window: Vec2, smoke: bool) -> Option<Self> {
        Self::ALL
            .into_iter()
            .filter(|&button| smoke || button != Self::Smoke)
            .map(|button| {
                let (middle, wide) = button.place(window);
                (button, middle.distance(point) - wide * 0.5)
            })
            .filter(|&(_, beside)| beside <= MARGIN)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(button, _)| button)
    }
}

/// The keys for a thumb this far from where it came down. Window Y points down.
fn steps(pull: Vec2) -> [(KeyCode, bool); 4] {
    let way = if pull.length() < REST {
        Vec2::ZERO
    } else {
        pull.normalize()
    };
    [
        (KeyCode::KeyW, way.y < -DIAGONAL),
        (KeyCode::KeyS, way.y > DIAGONAL),
        (KeyCode::KeyA, way.x < -DIAGONAL),
        (KeyCode::KeyD, way.x > DIAGONAL),
    ]
}

/// What each finger does, decided when it comes down.
#[derive(Resource, Default)]
struct Fingers {
    /// The finger, where it came down and where it is now.
    stick: Option<(u64, Vec2, Vec2)>,
    buttons: Vec<(u64, Button)>,
    /// The finger on a menu. A menu needs one frame to see where it is before it lets go.
    menu: Option<u64>,
}

fn hold(keys: &mut ButtonInput<KeyCode>, key: KeyCode, down: bool) {
    if down {
        keys.press(key);
    } else if keys.pressed(key) {
        keys.release(key);
    }
}

fn read_fingers(
    touches: Res<Touches>,
    menu: Res<Menu>,
    players: Query<&PlayerCombat, With<Player>>,
    mut fingers: ResMut<Fingers>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut windows: Query<&mut Window, With<PrimaryWindow>>,
) {
    let Ok(mut window) = windows.single_mut() else {
        return;
    };
    let size = window.size();
    // The real window has no cursor, so nobody should try to move it there.
    let window = window.bypass_change_detection();

    if let Some(id) = fingers.menu {
        if let Some(touch) = touches.get_pressed(id) {
            window.set_cursor_position(Some(touch.position()));
        } else {
            mouse.release(MouseButton::Left);
            fingers.menu = None;
        }
    }

    if menu.active() {
        fingers.stick = None;
        fingers.buttons.clear();
        if fingers.menu.is_none() && !mouse.just_released(MouseButton::Left) {
            if let Some(touch) = touches.iter_just_pressed().next() {
                window.set_cursor_position(Some(touch.position()));
                mouse.press(MouseButton::Left);
                fingers.menu = Some(touch.id());
            }
        }
    } else {
        if fingers.menu.is_none() && window.cursor_position().is_some() {
            window.set_cursor_position(None);
        }
        let smoke = players
            .single()
            .is_ok_and(|build| build.has(RunUpgrade::SmokeForm));
        fingers.stick = fingers.stick.and_then(|(id, from, _)| {
            let touch = touches.get_pressed(id)?;
            Some((id, from, touch.position()))
        });
        fingers
            .buttons
            .retain(|&(id, _)| touches.get_pressed(id).is_some());
        for touch in touches.iter_just_pressed() {
            let at = touch.start_position();
            if let Some(button) = Button::at(at, size, smoke) {
                fingers.buttons.push((touch.id(), button));
            } else if at.x < size.x * 0.5 && fingers.stick.is_none() {
                fingers.stick = Some((touch.id(), at, touch.position()));
            }
        }
    }

    let pull = fingers.stick.map_or(Vec2::ZERO, |(_, from, now)| now - from);
    for (key, down) in steps(pull) {
        hold(&mut keys, key, down);
    }
    for button in Button::ALL {
        let down = fingers.buttons.iter().any(|&(_, held)| held == button);
        hold(&mut keys, button.key(), down);
    }
}

#[derive(Component)]
struct Ring;
#[derive(Component)]
struct Thumb;
#[derive(Component)]
struct SpeedLabel;

fn circle(wide: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: px(wide),
        height: px(wide),
        border: UiRect::all(px(2)),
        border_radius: BorderRadius::MAX,
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    }
}

fn setup(mut commands: Commands, game: Res<crate::game_states::loading::GameAssets>) {
    let ink = &colors().palette;
    let back = ink.ink[0].color().with_alpha(0.35);
    let line = ink.slate[5].color().with_alpha(0.45);
    let font = TextFont {
        font: game.font.clone().into(),
        font_size: FontSize::Px(20.),
        ..default()
    };
    let words = TextColor(ink.slate[6].color().with_alpha(0.8));
    for button in Button::ALL {
        let mut spot = commands.spawn((
            button,
            GlobalZIndex(50),
            circle(0.),
            BackgroundColor(back),
            BorderColor::all(line),
        ));
        spot.with_children(|spot| {
            let mut label = spot.spawn((Text::new(button.label()), font.clone(), words));
            if button == Button::Speed {
                label.insert((SpeedLabel, TextLayout::justify(Justify::Center)));
            }
        });
    }
    commands.spawn((
        Ring,
        GlobalZIndex(50),
        circle(STICK * 2.),
        BorderColor::all(line),
        Visibility::Hidden,
    ));
    commands.spawn((
        Thumb,
        GlobalZIndex(51),
        circle(STICK),
        BackgroundColor(line),
        Visibility::Hidden,
    ));
}

fn put(node: &mut Mut<Node>, middle: Vec2, wide: f32) {
    let (left, top) = (px(middle.x - wide * 0.5), px(middle.y - wide * 0.5));
    if node.left != left || node.top != top || node.width != px(wide) {
        (node.left, node.top) = (left, top);
        (node.width, node.height) = (px(wide), px(wide));
    }
}

fn draw(
    fingers: Res<Fingers>,
    menu: Res<Menu>,
    players: Query<&PlayerCombat, With<Player>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut buttons: Query<(&Button, &mut Node, &mut Visibility), (Without<Ring>, Without<Thumb>)>,
    mut ring: Single<(&mut Node, &mut Visibility), (With<Ring>, Without<Thumb>)>,
    mut thumb: Single<(&mut Node, &mut Visibility), (With<Thumb>, Without<Ring>)>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let seen = |on: bool| if on { Visibility::Visible } else { Visibility::Hidden };
    let build = players.single().ok();
    for (button, mut node, mut shown) in &mut buttons {
        let (middle, wide) = button.place(window.size());
        put(&mut node, middle, wide);
        let has = *button != Button::Smoke
            || build.is_some_and(|build| build.has(RunUpgrade::SmokeForm));
        shown.set_if_neq(seen(has && !menu.active()));
    }
    if let Some((_, from, now)) = fingers.stick {
        put(&mut ring.0, from, STICK * 2.);
        put(&mut thumb.0, from + (now - from).clamp_length_max(STICK), STICK);
    }
    ring.1.set_if_neq(seen(fingers.stick.is_some()));
    thumb.1.set_if_neq(seen(fingers.stick.is_some()));
}

/// Frames in a second, and below it how long the game, the drawing and the waiting take.
fn show_speed(speed: Res<Speed>, mut label: Single<&mut Text, With<SpeedLabel>>) {
    if speed.is_changed() {
        let Speed { frames, game, draw, wait } = *speed;
        label.0 = format!("{frames:.0}\n{game:.0} {draw:.0} {wait:.0}");
    }
}

pub(crate) struct TouchPlugin;

impl Plugin for TouchPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Fingers>()
            .add_systems(
                PreUpdate,
                read_fingers
                    .after(InputSystems)
                    .before(InputManagerSystem::Unify)
                    .run_if(in_state(GameState::InGame)),
            )
            .add_systems(OnEnter(GameState::InGame), setup)
            .add_systems(
                Update,
                (draw, show_speed).run_if(in_state(GameState::InGame)),
            );
        #[cfg(target_os = "android")]
        app.insert_resource(bevy::winit::WinitSettings {
            focused_mode: bevy::winit::UpdateMode::Continuous,
            // In the background it should not eat the battery.
            ..bevy::winit::WinitSettings::mobile()
        });
    }
}

/// The game has no sound yet, and the sound of Bevy keeps a phone busy in the background.
#[cfg(target_os = "android")]
pub(crate) fn phone_plugins() -> bevy::app::PluginGroupBuilder {
    DefaultPlugins
        .set(ImagePlugin::default_nearest())
        .set(crate::speed::render_plugin())
        .set(WindowPlugin {
            primary_window: Some(Window {
                resizable: false,
                mode: bevy::window::WindowMode::BorderlessFullscreen(MonitorSelection::Primary),
                ..default()
            }),
            ..default()
        })
        .disable::<bevy::audio::AudioPlugin>()
}

/// The folder of the app. Nothing else can read it, and it goes when the app is removed.
#[cfg(target_os = "android")]
pub(crate) fn save_dir() -> std::path::PathBuf {
    bevy::android::ANDROID_APP
        .get()
        .and_then(|app| app.internal_data_path())
        .expect("Android gives every app a folder")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn held(pull: Vec2) -> Vec<KeyCode> {
        steps(pull)
            .into_iter()
            .filter_map(|(key, down)| down.then_some(key))
            .collect()
    }

    #[test]
    fn the_stick_walks_eight_ways_and_rests_in_the_middle() {
        use KeyCode::*;
        assert!(held(Vec2::new(4., -6.)).is_empty());
        assert_eq!(held(Vec2::new(0., -40.)), [KeyW]);
        assert_eq!(held(Vec2::new(40., 5.)), [KeyD]);
        assert_eq!(held(Vec2::new(-30., 30.)), [KeyS, KeyA]);
    }

    #[test]
    fn buttons_do_not_cover_each_other_or_the_stick() {
        for window in [Vec2::new(640., 360.), Vec2::new(915., 412.)] {
            for button in Button::ALL {
                let (middle, wide) = button.place(window);
                assert_eq!(Button::at(middle, window, true), Some(button));
                assert!(Rect::from_corners(Vec2::ZERO, window).contains(middle + wide * 0.5));
                assert!(Rect::from_corners(Vec2::ZERO, window).contains(middle - wide * 0.5));
                for other in Button::ALL.into_iter().filter(|&other| other != button) {
                    let (there, size) = other.place(window);
                    assert!(middle.distance(there) > (wide + size) * 0.5, "{button:?} {other:?}");
                }
            }
            assert_eq!(Button::at(window * Vec2::new(0.2, 0.7), window, true), None);
        }
        let (smoke, _) = Button::Smoke.place(Vec2::new(915., 412.));
        assert_eq!(Button::at(smoke, Vec2::new(915., 412.), false), None);
    }
}
