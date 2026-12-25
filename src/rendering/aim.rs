//! Cuts made with the mouse go toward the cursor.
use bevy::{ecs::system::SystemParam, prelude::*, window::PrimaryWindow};

use super::{
    hud::Place,
    plugin::{PixelCanvasQuad, PixelWorldCamera, VIEW_WIDTH},
};
use crate::{
    layers::world_z,
    player::Player,
    progression::{Aim, Save},
};

/// A cursor this close to his feet or his middle points nowhere.
const TOO_CLOSE: f32 = 5.0;

/// The point at this height that is drawn under the cursor. The world lies on the canvas in the
/// middle of the window. The kick of a hit is left out, or the aim would shake too.
fn under_cursor(place: &Place, cursor: Vec2, camera: &Transform, height: f32) -> Option<Vec2> {
    let from_middle = cursor - place.corner - place.size * 0.5;
    // Window Y points down, camera Y points up.
    let view = from_middle * Vec2::new(1.0, -1.0) * VIEW_WIDTH / place.size.x;
    let start = camera.translation + camera.rotation * view.extend(0.0);
    // There is no perspective, so every pixel looks the same way.
    let way = camera.rotation * Vec3::NEG_Z;
    let point = start + way * ((height - start.z) / way.z);
    point.is_finite().then(|| point.truncate())
}

#[derive(SystemParam)]
pub(crate) struct MouseAim<'w, 's> {
    save: Option<Res<'w, Save>>,
    mouse: Option<Res<'w, ButtonInput<MouseButton>>>,
    windows: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
    canvases: Query<'w, 's, &'static Transform, With<PixelCanvasQuad>>,
    cameras: Query<'w, 's, &'static Transform, With<PixelWorldCamera>>,
    players: Query<'w, 's, &'static Transform, With<Player>>,
}

impl MouseAim<'_, '_> {
    /// The mouse button went down in this frame, so it was not J.
    pub fn clicked(&self) -> bool {
        self.mouse
            .as_ref()
            .is_some_and(|mouse| mouse.just_pressed(MouseButton::Left))
    }

    /// From him to the cursor. None when the cuts follow his walk, or the cursor is no help.
    pub fn toward_cursor(&self) -> Option<Vec2> {
        // Practice rooms have no profile, they use the default.
        if self.save.as_ref().map_or(Aim::default(), |save| save.aim) == Aim::Movement {
            return None;
        }
        let window = self.windows.single().ok()?;
        let cursor = window.cursor_position()?;
        let place = Place::new(window, self.canvases.single().ok()?);
        let camera = self.cameras.single().ok()?;
        let body = self.players.single().ok()?.translation;
        let from_him = |height| {
            under_cursor(&place, cursor, camera, height).map(|point| point - body.truncate())
        };
        let floor = from_him(body.z - world_z::PLAYER + world_z::MAP)?;
        let middle = from_him(body.z)?;
        if floor.length().min(middle.length()) < TOO_CLOSE {
            return None;
        }
        floor.try_normalize()
    }
}

#[cfg(test)]
mod tests {
    use bevy::{math::DVec2, window::WindowResolution};
    use leafwing_input_manager::prelude::ActionState;

    use super::*;
    use crate::{
        attack::ChargePhase,
        controller::{attack_ability, move_player, Combo, Controlled},
        movement::direction::Direction,
        player::{combat::PlayerCombat, PlayerActions},
        rendering::plugin::fit_pixel_canvas,
        state::State,
        stats::MovementSpeed,
    };

    const RIGHT: Vec2 = Vec2::splat(std::f32::consts::FRAC_1_SQRT_2);

    fn camera(over: Vec3) -> Transform {
        // As in setup_pixel_camera, following him.
        Transform::from_translation(over + Vec3::new(10., -10., 10.)).with_rotation(
            Transform::from_xyz(1., -1., 1.)
                .looking_at(Vec3::ZERO, Vec3::Z)
                .rotation,
        )
    }

    fn window(wide: u32, tall: u32, scale: f32) -> Window {
        Window {
            resolution: WindowResolution::new(wide, tall).with_scale_factor_override(scale),
            ..default()
        }
    }

    /// The way the picture is made: the camera, then the canvas, then the window.
    fn drawn_at(point: Vec3, camera: &Transform, canvas: &Transform, window: &Window) -> Vec2 {
        let view = camera.rotation.inverse() * (point - camera.translation);
        let on_canvas =
            view.truncate() / VIEW_WIDTH * canvas.scale.x + canvas.translation.truncate();
        window.size() * 0.5 + on_canvas * Vec2::new(1., -1.)
    }

    struct Stage(App, Entity);

    impl Stage {
        /// He stands somewhere and last walked to the right of the screen.
        fn new(window: Window) -> Self {
            let mut app = App::new();
            app.init_resource::<Time>()
                .init_resource::<ButtonInput<MouseButton>>()
                .insert_resource(crate::rendering::plugin::PixelCamera::for_tests())
                .add_systems(
                    Update,
                    (fit_pixel_canvas, move_player, attack_ability).chain(),
                );
            let body = Vec3::new(83., 47., world_z::PLAYER);
            let world = app.world_mut();
            world.spawn((window, PrimaryWindow));
            world.spawn((PixelCanvasQuad, Transform::default()));
            world.spawn((PixelWorldCamera::default(), camera(body)));
            let player = world
                .spawn((
                    Player,
                    Transform::from_translation(body),
                    State::Idle,
                    Direction::East,
                    Controlled::default(),
                    MovementSpeed::new(36),
                    PlayerCombat::default(),
                    Combo::default(),
                    ActionState::<PlayerActions>::default(),
                ))
                .id();
            app.update();
            Self(app, player)
        }

        fn get<T: Component>(&self) -> &T {
            self.0.world().get(self.1).unwrap()
        }

        /// Puts the cursor over a point on the floor, seen from his feet.
        fn point_at(&mut self, offset: Vec2) {
            let body = self.get::<Transform>().translation;
            self.point_over((body.truncate() + offset).extend(world_z::MAP));
        }

        fn point_over(&mut self, point: Vec3) {
            let world = self.0.world_mut();
            let mut views = world.query_filtered::<&Transform, With<PixelWorldCamera>>();
            let camera = *views.single(world).unwrap();
            let mut quads = world.query_filtered::<&Transform, With<PixelCanvasQuad>>();
            let canvas = *quads.single(world).unwrap();
            let mut windows = world.query::<&mut Window>();
            let mut window = windows.single_mut(world).unwrap();
            let at = drawn_at(point, &camera, &canvas, &window) * window.scale_factor();
            window.set_physical_cursor_position(Some(at.as_dvec2()));
        }

        fn hide_cursor(&mut self) {
            let world = self.0.world_mut();
            let mut windows = world.query::<&mut Window>();
            let mut window = windows.single_mut(world).unwrap();
            window.set_physical_cursor_position(None::<DVec2>);
        }

        fn strike(&mut self, by_mouse: bool) {
            let player = self.1;
            let world = self.0.world_mut();
            if by_mouse {
                world
                    .resource_mut::<ButtonInput<MouseButton>>()
                    .press(MouseButton::Left);
            }
            let mut input = world.get_mut::<ActionState<PlayerActions>>(player).unwrap();
            input.press(&PlayerActions::Attack);
            self.0.update();
            let world = self.0.world_mut();
            world.resource_mut::<ButtonInput<MouseButton>>().reset_all();
            let mut input = world.get_mut::<ActionState<PlayerActions>>(player).unwrap();
            input.release(&PlayerActions::Attack);
            let now = std::time::Instant::now();
            input.tick(now, now);
        }

        /// The cut is over, so a queued one starts now.
        fn finish(&mut self) {
            let player = self.1;
            let mut player = self.0.world_mut().entity_mut(player);
            player.remove::<ChargePhase>().insert(State::Idle);
            player.get_mut::<Combo>().unwrap().end_swing();
            self.0.update();
        }

        fn cut(&self) -> Vec2 {
            self.get::<ChargePhase>().forward
        }

        fn looks(&self) -> Vec2 {
            self.get::<Controlled>().looking(*self.get::<Direction>())
        }
    }

    fn close(a: Vec2, b: Vec2) -> bool {
        a.abs_diff_eq(b, 0.01)
    }

    #[test]
    fn the_point_under_the_cursor_is_the_one_drawn_there() {
        let camera = camera(Vec3::new(83., 47., world_z::PLAYER));
        // A perfect fit, black bars on each side, a scaled display with an odd size, and a small one.
        for (wide, tall, scale) in [
            (1280, 720, 1.),
            (1700, 720, 1.),
            (1601, 1203, 1.5),
            (500, 400, 1.),
        ] {
            let window = window(wide, tall, scale);
            let mut app = App::new();
            app.insert_resource(crate::rendering::plugin::PixelCamera::for_tests())
                .add_systems(Update, fit_pixel_canvas);
            app.world_mut().spawn((window.clone(), PrimaryWindow));
            let quad = app
                .world_mut()
                .spawn((PixelCanvasQuad, Transform::default()))
                .id();
            app.update();
            let canvas = app.world().get::<Transform>(quad).unwrap();
            let place = Place::new(&window, canvas);
            for height in [world_z::MAP, world_z::PLAYER, -30.] {
                for spot in [
                    Vec2::new(83., 47.),
                    Vec2::new(120., 60.),
                    Vec2::new(40., 90.),
                ] {
                    let cursor = drawn_at(spot.extend(height), &camera, canvas, &window);
                    let found = under_cursor(&place, cursor, &camera, height).unwrap();
                    assert!(
                        found.abs_diff_eq(spot, 0.01),
                        "{wide}x{tall}: {found} {spot}"
                    );
                }
            }
        }
        // Nothing to aim at while the window has no size.
        let nothing = Place {
            corner: Vec2::ZERO,
            size: Vec2::ZERO,
        };
        assert_eq!(under_cursor(&nothing, Vec2::ZERO, &camera, 0.), None);
    }

    #[test]
    fn a_click_cuts_toward_the_cursor_and_j_where_he_walks() {
        let away = Vec2::new(-24., 7.);
        for by_mouse in [true, false] {
            let mut stage = Stage::new(window(1601, 1203, 1.5));
            stage.point_at(away);
            stage.strike(by_mouse);
            let expected = if by_mouse { away.normalize() } else { RIGHT };
            assert!(close(stage.cut(), expected));
            // He looks along the cut, also after it, until he walks.
            assert!(close(stage.looks(), expected));
            stage.finish();
            assert!(close(stage.looks(), expected));
            // The dash and J still ask for the way he walked.
            let walked = stage.get::<Controlled>().facing(Direction::East);
            assert!(close(walked, RIGHT));

            let player = stage.1;
            let world = stage.0.world_mut();
            let mut input = world.get_mut::<ActionState<PlayerActions>>(player).unwrap();
            input.press(&PlayerActions::MoveLeft);
            stage.0.update();
            assert!(close(stage.looks(), -RIGHT));
        }
    }

    #[test]
    fn the_movement_setting_ignores_the_cursor() {
        let dir = std::env::temp_dir().join(format!("rr-aim-{}", std::process::id()));
        let mut stage = Stage::new(window(1280, 720, 1.));
        crate::progression::setup(&mut stage.0.world_mut().commands(), &dir);
        stage.0.world_mut().flush();
        stage.point_at(Vec2::new(-24., 7.));
        stage.0.world_mut().resource_mut::<Save>().aim = Aim::Movement;
        stage.strike(true);
        assert!(close(stage.cut(), RIGHT));
        stage.finish();
        stage.0.world_mut().resource_mut::<Save>().aim = Aim::Mouse;
        stage.strike(true);
        assert!(close(stage.cut(), Vec2::new(-24., 7.).normalize()));
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_queued_click_reads_the_cursor_when_its_cut_starts() {
        let mut stage = Stage::new(window(1280, 720, 1.));
        stage.point_at(Vec2::new(0., 20.));
        stage.strike(true);
        stage.strike(true);
        assert!(close(stage.cut(), Vec2::Y));
        stage.point_at(Vec2::new(0., -20.));
        stage.finish();
        assert_eq!(stage.get::<State>(), &State::Attacking(1));
        assert!(close(stage.cut(), Vec2::NEG_Y));
        // Queued with J, the cursor does not matter. The last press decides.
        stage.strike(true);
        stage.strike(false);
        stage.finish();
        assert_eq!(stage.get::<State>(), &State::Attacking(2));
        assert!(close(stage.cut(), RIGHT));
    }

    #[test]
    fn without_a_useful_cursor_a_click_follows_his_walk() {
        let mut stage = Stage::new(window(1280, 720, 1.));
        let body = stage.get::<Transform>().translation;
        for middle in [false, true] {
            stage.point_over(if middle {
                body
            } else {
                body.with_z(world_z::MAP)
            });
            stage.strike(true);
            assert!(close(stage.cut(), RIGHT));
            stage.finish();
        }
        stage.point_at(Vec2::new(0., 20.));
        stage.hide_cursor();
        stage.strike(true);
        assert!(close(stage.cut(), RIGHT));
    }
}
