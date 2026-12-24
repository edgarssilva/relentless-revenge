//! Only a completed portal hold starts a descent. Debug jumps and new runs
//! still load immediately, but entering a boss room always introduces its owner.
use super::{
    health_bars::HealthBar,
    plugin::{world_units_per_texel, PixelCamera, PixelWorldCamera},
};
use crate::{
    boss::BossKind,
    floor::{FloorResource, SpawnFloorEntitiesMessage, TriggerNextFloorMessage},
    game_states::{ingame::InGameSet, loading::GameAssets},
    helper::IsometricCameraFollow,
    layers::world_z,
    map::generation::{LevelPortalTile, MAP_HEIGHT},
    map::walkable::{PortalProgress, PORTAL_HOLD_SECONDS},
    player::{
        hud::{update_progress_toast, ProgressToast},
        Player,
    },
    GameState,
};
use bevy::{mesh::morph::MorphWeights, prelude::*, ui::UiSystems};

const CHANNEL: f32 = 0.56;
const DROP: f32 = CHANNEL + 0.98;
const IMPACT: f32 = 0.73;
const KNEEL: f32 = 0.76;
const LAND: f32 = IMPACT + KNEEL + 1.12;
const WIPE_OUT: f32 = DROP - CHANNEL;
const QUICK_IN: f32 = 0.49;
const INTRO: f32 = 2.85;

// The pose track uses the authored DROP + LAND timeline. Scale its clock
// as one unit so the channel, floor swap and impact always stay synchronized.
#[derive(Clone, Copy, Default)]
struct Travel {
    seconds: f32,
    zoom: f32,
    fall_height: f32,
    lift: f32,
}

#[derive(Resource)]
pub(crate) struct TransitionSettings {
    regular: Travel,
    biome: Travel,
    cancel_seconds: f32,
    pub(super) effect_fps: f32,
}

impl Default for TransitionSettings {
    fn default() -> Self {
        Self {
            regular: Travel {
                seconds: 3.65,
                zoom: 0.24,
                fall_height: 35.,
                lift: 0.55,
            },
            biome: Travel {
                seconds: 4.7,
                zoom: 0.41,
                fall_height: 23.,
                lift: 1.,
            },
            cancel_seconds: 0.90,
            effect_fps: 12.,
        }
    }
}

#[derive(Message)]
pub(crate) struct BeginDescent;

#[derive(Default, PartialEq, Clone, Copy)]
enum Shot {
    #[default]
    Play,
    Drop,
    Swap,
    Land,
    Intro,
    Restore,
}

#[derive(Default, Resource)]
pub(crate) struct Director {
    shot: Shot,
    charge: f32,
    returning: bool,
    biome: bool,
    travel: Travel,
    effect_step: f32,
    elapsed: f32,
    boss: Option<(Vec3, BossKind)>,
}

impl Director {
    fn charge_camera(&mut self, portal: &PortalProgress, settings: &TransitionSettings, dt: f32) {
        let goal = portal.fraction();
        self.returning = self.charge > goal;
        self.charge = goal.max(self.charge - dt / settings.cancel_seconds);
        if !self.returning {
            self.biome = portal.changes_biome;
            self.travel = if self.biome {
                settings.biome
            } else {
                settings.regular
            };
            self.effect_step = (DROP + LAND) / (self.travel.seconds * settings.effect_fps);
        }
    }

    fn sweep(&self) -> f32 {
        match self.shot {
            Shot::Drop => ((self.elapsed - CHANNEL) / WIPE_OUT).clamp(0., 1.),
            Shot::Land => (1. - self.elapsed / QUICK_IN).clamp(0., 1.),
            _ => 0.,
        }
    }

    // Keep the shaft scrolling in the same direction across the map swap.
    pub(super) fn shaft(&self) -> Vec2 {
        let clock = match self.shot {
            Shot::Drop => self.elapsed - DROP,
            Shot::Land => self.elapsed,
            _ => return Vec2::ZERO,
        };
        // Quantize relative to the swap, guaranteeing full coverage on both sides.
        let stepped = (clock.abs() / self.effect_step).round() * self.effect_step;
        let coverage = if !self.biome {
            // Move the front continuously. The shader steps individual pixels.
            self.sweep()
        } else if clock < 0. {
            ease((WIPE_OUT - stepped) / (WIPE_OUT - 0.07))
        } else {
            ease((0.33 - stepped) / 0.29)
        };
        Vec2::new(coverage, clock)
    }

    pub(super) fn channel(&self) -> f32 {
        if self.shot == Shot::Drop {
            ease(self.elapsed / CHANNEL)
        } else {
            0.
        }
    }

    pub(super) fn discharge(&self) -> f32 {
        if self.shot != Shot::Land || self.elapsed < IMPACT {
            return 0.;
        }
        let age = (self.elapsed - IMPACT) * self.travel.seconds / (DROP + LAND);
        (1. - age / 0.92).max(0.)
    }

    pub(super) fn landing_dust(&self) -> f32 {
        if self.shot != Shot::Land || self.elapsed < IMPACT {
            return 0.;
        }
        let age = (self.elapsed - IMPACT) * self.travel.seconds / (DROP + LAND);
        if age >= 0.32 {
            return 0.;
        }
        // Six discrete exposures. Zero disables the effect.
        1. + (age * 18.).floor()
    }

    pub(super) fn quick_wipe(&self) -> bool {
        !self.biome && matches!(self.shot, Shot::Drop | Shot::Land)
    }

    fn cut(&mut self, shot: Shot) {
        if shot != Shot::Play {
            self.charge = 0.;
            self.returning = false;
        }
        self.shot = shot;
        self.elapsed = 0.;
    }
}

pub(crate) fn playing(director: Res<Director>, menu: Option<Res<crate::progression::menu::Menu>>) -> bool {
    !menu.is_some_and(|m| m.active()) && matches!(director.shot, Shot::Play | Shot::Restore)
}

pub(crate) fn register(app: &mut App) {
    app.init_resource::<Director>()
        .init_resource::<TransitionSettings>()
        .add_message::<BeginDescent>()
        .add_message::<crate::map::shockwave::Landing>()
        .configure_sets(Update, InGameSet::Normal.run_if(playing))
        .configure_sets(Update, InGameSet::Post.run_if(playing))
        .add_systems(
            Update,
            (pose_boss, pose_diver, kick_up_stone)
                .after(on_spawn)
                .before(InGameSet::Normal)
                .run_if(in_state(GameState::InGame)),
        )
        .add_systems(OnEnter(GameState::InGame), setup_frame)
        .add_systems(
            PostUpdate,
            frame
                .after(update_progress_toast)
                .before(UiSystems::Layout)
                .run_if(in_state(GameState::InGame)),
        );
}

pub(crate) fn tick(
    menu: Option<Res<crate::progression::menu::Menu>>,
    mut director: ResMut<Director>,
    portal: Res<PortalProgress>,
    settings: Res<TransitionSettings>,
    mut starts: MessageReader<BeginDescent>,
    mut next: MessageWriter<TriggerNextFloorMessage>,
    mut impacts: MessageWriter<crate::map::shockwave::Landing>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    // A portal hold can finish on the frame Escape opens the menu.
    if menu.is_some_and(|m| m.active()) {
        if starts.read().last().is_some() && director.shot == Shot::Play {
            director.cut(Shot::Drop);
        }
        return;
    }
    let previous = director.elapsed;
    if director.shot == Shot::Play {
        director.charge_camera(&portal, &settings, time.delta_secs());
    } else {
        let speed = if matches!(director.shot, Shot::Drop | Shot::Land) {
            (DROP + LAND) / director.travel.seconds
        } else {
            1.
        };
        director.elapsed += time.delta_secs() * speed;
    }
    if director.shot == Shot::Land && previous < IMPACT && director.elapsed >= IMPACT {
        impacts.write(crate::map::shockwave::Landing {
            heavy: director.biome,
        });
    }
    let skip = keys.just_pressed(KeyCode::Enter);
    let begin = starts.read().last().is_some();
    match director.shot {
        Shot::Play if begin => director.cut(Shot::Drop),
        Shot::Drop if director.elapsed >= DROP || skip => {
            next.write(TriggerNextFloorMessage);
            director.cut(Shot::Swap);
        }
        Shot::Land if director.elapsed >= LAND || skip => {
            let reveal = director.boss.is_some();
            director.cut(if reveal { Shot::Intro } else { Shot::Restore });
        }
        Shot::Intro if director.elapsed >= INTRO || skip => director.cut(Shot::Restore),
        Shot::Restore => director.cut(Shot::Play),
        _ => {}
    }
}

pub(crate) fn on_spawn(
    mut director: ResMut<Director>,
    mut spawns: MessageReader<SpawnFloorEntitiesMessage>,
    keys: Res<ButtonInput<KeyCode>>,
    floor: Res<FloorResource>,
    bosses: Query<(&Transform, &BossKind)>,
) {
    if spawns.read().last().is_none() {
        // Generation is synchronous. A refused request must release the camera.
        if director.shot == Shot::Swap {
            director.cut(Shot::Restore);
        }
        return;
    }
    director.boss = floor
        .boss
        .and_then(|id| bosses.get(id).ok())
        .map(|(pos, kind)| (pos.translation + Vec3::Z * 11.5, *kind));
    if director.shot == Shot::Swap && !keys.just_pressed(KeyCode::Enter) {
        director.cut(Shot::Land);
    } else if director.boss.is_some() {
        director.cut(Shot::Intro);
    } else if director.shot != Shot::Play {
        director.cut(Shot::Restore);
    }
}

// Sample the brace, falling and kneeling poses without a somersault.
fn pose_diver(
    director: Res<Director>,
    visuals: Query<&crate::player::PlayerVisual>,
    mut models: Query<&mut Transform, With<crate::player::HeroAsset>>,
    mut animators: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    let t = match director.shot {
        Shot::Drop => director.elapsed,
        Shot::Land => DROP + director.elapsed,
        Shot::Intro => DROP + LAND,
        _ => return,
    };
    let (Ok(visual), Ok(mut model)) = (visuals.single(), models.single_mut()) else {
        return;
    };
    let impact = DROP + IMPACT;
    // Hold the final downstroke through the fall, then absorb the
    // impact on one knee. Rise slowly as the discharge fades.
    let frame = if t < impact {
        32. + 10. * ease(t / CHANNEL)
    } else if t < impact + KNEEL {
        24. + 10. * ease((t - impact) / KNEEL)
    } else {
        34. + 25. * ease((t - impact - KNEEL) / (LAND - IMPACT - KNEEL))
    };
    visual.dive(&mut model, &mut animators, frame, t < impact);
}

#[derive(Component)]
struct Chip {
    origin: Vec2,
    drift: Vec2,
    age: f32,
    duration: f32,
}

fn kick_up_stone(
    director: Res<Director>,
    mut commands: Commands,
    mut landings: MessageReader<crate::map::shockwave::Landing>,
    players: Query<&Transform, With<Player>>,
    mut chips: Query<(Entity, &mut Transform, &mut Chip), Without<Player>>,
    time: Res<Time>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<super::ToonMaterial>>,
) {
    for (id, mut pose, mut chip) in &mut chips {
        chip.age += time.delta_secs();
        let t = chip.age / chip.duration;
        if t >= 1. {
            commands.entity(id).despawn();
            continue;
        }
        let step = (t * 10.).floor() * 0.1;
        let z = 330. * chip.duration.powi(2) * step * (1. - step);
        pose.translation = (chip.origin + chip.drift * step).extend(0.5 + z);
        pose.rotation = Quat::from_rotation_x(5. * step) * Quat::from_rotation_z(chip.drift.x);
        pose.scale = Vec3::splat(1. - step * step);
    }
    if landings.read().last().is_none() {
        return;
    }
    let Ok(player) = players.single() else { return };
    let mesh = meshes.add(Cuboid::new(1.45, 0.85, 1.15));
    let stone = materials.add(super::toon_material(super::ToonRamp::Slate));
    for n in 0..if director.biome { 22 } else { 14 } {
        let direction = Vec2::from_angle(n as f32 * 2.4);
        let origin = player.translation.truncate() + direction * 3.;
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(stone.clone()),
            Transform::from_translation(origin.extend(0.5)),
            Chip {
                origin,
                drift: direction * (0.6 + 0.6 * director.travel.lift) * (9. + (n * 7 % 11) as f32),
                age: 0.,
                duration: 0.21 + (n % 5) as f32 * 0.033,
            },
        ));
    }
}

// Use the sculpted inhale and compression poses without starting an attack.
fn pose_boss(
    director: Res<Director>,
    mut bodies: Query<&mut MorphWeights, With<crate::boss::SlimeBody>>,
) {
    if director.shot != Shot::Intro {
        return;
    }
    let t = (director.elapsed * 16.).floor() / 16.;
    let inhale = ease((t - 0.44) / 0.88) * ease((1.77 - t) / 0.45);
    let squash = ease((t - 1.42) / 0.28) * ease((2.12 - t) / 0.42);
    for mut body in &mut bodies {
        body.weights_mut()
            .copy_from_slice(&[0.52 * squash, 0., 0.92 * inhale]);
    }
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}

// A single clock for a full revolution. Carry the turn through the
// hidden floor swap and ease out over the whole kneeling recovery.
fn orbit_progress(travel: Travel, charge: f32, elapsed: f32) -> f32 {
    let seconds = charge * PORTAL_HOLD_SECONDS + elapsed * travel.seconds / (DROP + LAND);
    let t = (seconds / (PORTAL_HOLD_SECONDS + travel.seconds)).clamp(0., 1.);
    let smoother = t * t * t * (10. + t * (6. * t - 15.));
    0.55 * smoother + 0.45 * ease(t)
}

// Catch up to the destination early. The lens then holds on the ground
// while the diver continues accelerating, followed by a short damped kick.
fn landing(travel: Travel, t: f32) -> (f32, f32) {
    let fall = (t / IMPACT).min(1.);
    let height = travel.fall_height * (1. - fall * (0.28 + 0.72 * fall));
    let catch = 1. - ease(fall / 0.58);
    let seconds = (t - IMPACT).max(0.) * travel.seconds / (DROP + LAND);
    let recoil = -4.5 * (seconds * 36.).sin() * (-seconds * 14.).exp();
    (height, (travel.fall_height + 6.) * catch + recoil)
}

// Apply the shot before the usual pixel snapping, including on the handoff
// frame. Derive scale from the live resolution so F3 works mid-shot.
pub(super) fn direct_camera(
    director: Res<Director>,
    pixels: Res<PixelCamera>,
    portal: Res<PortalProgress>,
    mut launch: Local<Option<Vec2>>,
    mut cameras: Query<
        (&mut Transform, &mut Projection, &IsometricCameraFollow),
        With<PixelWorldCamera>,
    >,
    mut players: Query<&mut Transform, (With<Player>, Without<PixelWorldCamera>)>,
    mut lift: Query<
        &mut Transform,
        (
            With<LevelPortalTile>,
            Without<Player>,
            Without<PixelWorldCamera>,
        ),
    >,
) {
    if director.shot != Shot::Drop {
        *launch = None;
    }
    let charging = director.shot == Shot::Play;
    if charging && director.charge == 0. && !director.returning {
        return;
    }
    let (Ok((mut camera, mut projection, follow)), Ok(mut player)) =
        (cameras.single_mut(), players.single_mut())
    else {
        return;
    };
    let Projection::Orthographic(ortho) = &mut *projection else {
        return;
    };
    let mut target = player.translation.truncate().extend(world_z::PLAYER);
    let mut offset = follow.offset;
    let mut zoom = 1.;
    let mut height = 0.;
    let mut deck = 0.;
    let t = director.elapsed;
    let orbit = |yaw: f32, pitch: f32| {
        Vec3::new(
            yaw.sin() * pitch.cos(),
            -yaw.cos() * pitch.cos(),
            pitch.sin(),
        ) * follow.offset.length()
    };
    let travel = director.travel;
    match director.shot {
        Shot::Play | Shot::Drop | Shot::Land => {
            let elapsed = match director.shot {
                Shot::Drop => t,
                Shot::Land => DROP + t,
                _ => 0.,
            };
            let charge = if charging { director.charge } else { 1. };
            let arc = orbit_progress(travel, charge, elapsed);
            let scale = travel.seconds / (DROP + LAND);
            let push = if director.shot == Shot::Land {
                1. - ease((t - IMPACT - 0.18) / (LAND - IMPACT - 0.18))
            } else {
                ease(
                    (charge * PORTAL_HOLD_SECONDS + elapsed * scale)
                        / (PORTAL_HOLD_SECONDS + CHANNEL * scale),
                )
            };
            offset = orbit(
                follow.offset.x.atan2(-follow.offset.y) + std::f32::consts::TAU * arc,
                follow.offset.normalize().z.asin() - 0.08 * travel.lift * push,
            );
            zoom -= travel.zoom * push;
            if director.shot == Shot::Drop {
                // Draw the player into the center while the runes contract.
                // Release the deck under their feet and accelerate straight down.
                let start = *launch.get_or_insert(player.translation.truncate());
                let center = portal.destination.unwrap_or(start);
                let position = start.lerp(center, ease(t / (CHANNEL * 0.65)));
                player.translation = position.extend(world_z::PLAYER);
                target = position.extend(world_z::PLAYER);
                let plunge = director.sweep();
                height = -112. * plunge * plunge;
                deck = -40. * ease(plunge * 1.45);
                target.z += height + 6. * ease(plunge);
            } else if director.shot == Shot::Land {
                let (altitude, focus) = landing(travel, t);
                height = altitude;
                target.z += focus;
            }
        }
        Shot::Intro => {
            if let Some((focus, _)) = director.boss {
                let weight = ease(t / 0.8) * ease((INTRO - t) / 0.76);
                target = target.lerp(focus, weight);
                offset = offset.lerp(orbit(-0.34 + 0.68 * ease(t / INTRO), 0.51), weight);
                zoom -= weight * (0.55 + 0.045 * ease(t / INTRO));
            }
        }
        Shot::Restore | Shot::Swap => {}
    }
    if !charging {
        player.translation.z = world_z::PLAYER + height;
        for mut transform in &mut lift {
            transform.translation.z = world_z::MAP + deck - MAP_HEIGHT / 2.;
        }
    }
    camera.translation = target + offset;
    camera.look_at(target, Vec3::Z);
    ortho.scale = world_units_per_texel(pixels.resolution()) * zoom;
}

#[derive(Component)]
pub(crate) struct GameplayHud;
#[derive(Component)]
struct Matte;
#[derive(Component)]
struct Caption;

fn setup_frame(mut commands: Commands, assets: Res<GameAssets>) {
    for top in [true, false] {
        let mut bar = commands.spawn((
            Matte,
            GlobalZIndex(100),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: px(0),
                top: if top { px(0) } else { Val::Auto },
                bottom: if top { Val::Auto } else { px(0) },
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            crate::colors::back(|c| c.story.black_bars),
        ));
        if !top {
            bar.with_child((
                Caption,
                Text::new(""),
                crate::colors::words(|c| c.story.words),
                TextFont {
                    font: assets.font.clone().into(),
                    font_size: FontSize::Px(54.),
                    font_smoothing: bevy::text::FontSmoothing::None,
                    ..default()
                },
            ));
        }
    }
}

fn frame(
    director: Res<Director>,
    mut bars: Query<&mut Node, With<Matte>>,
    mut captions: Query<&mut Text, With<Caption>>,
    mut hud: Query<
        (&mut Visibility, Has<GameplayHud>),
        Or<(With<GameplayHud>, With<HealthBar>, With<ProgressToast>)>,
    >,
) {
    let t = director.elapsed;
    let mut title = "";
    let size = match director.shot {
        Shot::Intro => {
            if let Some((_, kind)) = director.boss {
                if (0.65..INTRO - 0.56).contains(&t) {
                    title = kind.name();
                }
            }
            11. * ease(t / 0.48) * ease((INTRO - t) / 0.48)
        }
        Shot::Drop | Shot::Swap | Shot::Land | Shot::Restore => 0.,
        Shot::Play => return,
    };
    for mut node in &mut bars {
        node.height = percent(size);
    }
    for mut caption in &mut captions {
        if caption.0 != title {
            caption.0 = title.to_owned();
        }
    }
    for (mut visible, root) in &mut hud {
        if director.shot != Shot::Restore {
            visible.set_if_neq(Visibility::Hidden);
        } else if root {
            visible.set_if_neq(Visibility::Inherited);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::shockwave::Landing;
    use std::time::Duration;

    fn scene(boss: bool) -> App {
        let mut app = App::new();
        app.init_resource::<Director>()
            .init_resource::<TransitionSettings>()
            .init_resource::<Time>()
            .init_resource::<PortalProgress>()
            .init_resource::<TransitionSettings>()
            .init_resource::<FloorResource>()
            .init_resource::<ButtonInput<KeyCode>>()
            .add_message::<Landing>()
            .add_message::<TriggerNextFloorMessage>()
            .add_message::<BeginDescent>()
            .add_message::<SpawnFloorEntitiesMessage>()
            .add_systems(Update, (tick, on_spawn).chain());
        if boss {
            let id = app
                .world_mut()
                .spawn((Transform::default(), BossKind::BellKeeper))
                .id();
            app.world_mut().resource_mut::<FloorResource>().boss = Some(id);
        }
        app.world_mut().write_message(BeginDescent);
        app.update();
        assert!(app.world().resource::<Director>().shot == Shot::Drop);
        app
    }

    fn spawn(app: &mut App) {
        app.world_mut().write_message(SpawnFloorEntitiesMessage {
            seed: 1,
            spawn_rooms: vec![],
            player_pos: Vec2::ZERO,
            portal_pos: Vec2::ZERO,
            palette: default(),
            kiln_heat: 0.,
        });
    }

    fn advance(app: &mut App, seconds: f32, expected: Shot) {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f32(seconds));
        app.update();
        assert!(app.world().resource::<Director>().shot == expected);
    }

    #[test]
    fn camera_carries_velocity_through_the_channel_and_completes_one_turn() {
        let settings = TransitionSettings::default();
        for travel in [settings.regular, settings.biome] {
            let dt = 0.001;
            let at = orbit_progress(travel, 1., 0.);
            let before = orbit_progress(travel, 1. - dt / PORTAL_HOLD_SECONDS, 0.);
            let after = orbit_progress(travel, 1., dt * (DROP + LAND) / travel.seconds);
            assert!(before < at && at < after);
            assert!((after - 2. * at + before).abs() < 1e-5);
            assert_eq!(orbit_progress(travel, 0., 0.), 0.);
            assert!(orbit_progress(travel, 1., DROP) > at);
            assert_eq!(orbit_progress(travel, 1., DROP + LAND), 1.);
        }
    }

    #[test]
    fn orbit_never_reverses_during_the_plunge_or_recovery() {
        let settings = TransitionSettings::default();
        for travel in [settings.regular, settings.biome] {
            let mut last = 0.;
            for step in 0..=240 {
                let t = step as f32 / 240.;
                let turn = orbit_progress(travel, 1., t * (DROP + LAND));
                assert!(turn >= last && turn <= 1.);
                last = turn;
            }
            assert_eq!(last, 1.);
        }
    }

    #[test]
    fn falling_player_closes_the_gap_after_the_camera_settles() {
        let settings = TransitionSettings::default();
        for travel in [settings.regular, settings.biome] {
            let (start, focus) = landing(travel, 0.);
            assert_eq!(focus - start, 6.);
            let (high, lens) = landing(travel, IMPACT * 0.7);
            let (low, _) = landing(travel, IMPACT * 0.85);
            assert_eq!(lens, 0.);
            assert!(high > 9. && high - low < low);
            assert_eq!(landing(travel, IMPACT), (0., 0.));
            assert!(landing(travel, IMPACT + 0.05).1 < 0.);
        }
    }

    #[test]
    fn leaving_the_ring_unwinds_the_camera_before_releasing_it() {
        let settings = TransitionSettings::default();
        let mut director = Director {
            charge: 0.8,
            ..default()
        };
        let portal = PortalProgress::default();
        director.charge_camera(&portal, &settings, settings.cancel_seconds * 0.4);
        assert!(director.returning && (director.charge - 0.4).abs() < 1e-5);
        director.charge_camera(&portal, &settings, settings.cancel_seconds);
        assert!(director.returning && director.charge == 0.);
        director.charge_camera(&portal, &settings, 0.01);
        assert!(!director.returning);
    }

    #[test]
    fn discharge_outlasts_the_dust_on_both_routes() {
        let settings = TransitionSettings::default();
        for travel in [settings.regular, settings.biome] {
            let mut director = Director { travel, ..default() };
            director.cut(Shot::Land);
            assert_eq!(director.discharge(), 0.);
            director.elapsed = IMPACT;
            assert_eq!(director.discharge(), 1.);
            let rate = (DROP + LAND) / travel.seconds;
            director.elapsed += 0.46 * rate;
            assert_eq!(director.landing_dust(), 0.);
            assert!((director.discharge() - 0.5).abs() < 1e-5);
            director.elapsed += 0.5 * rate;
            assert_eq!(director.discharge(), 0.);
        }
    }

    #[test]
    fn wipe_waits_for_channel_then_tracks_the_drop() {
        let mut director = Director::default();
        director.cut(Shot::Drop);
        director.elapsed = CHANNEL;
        assert!(director.sweep() < 1e-5);
        director.elapsed = CHANNEL + WIPE_OUT * 0.45;
        assert!((0.4..0.5).contains(&director.sweep()));
    }

    #[test]
    fn short_sweep_meets_at_full_coverage_then_reveals_the_landing() {
        let mut director = Director::default();
        director.cut(Shot::Drop);
        assert_eq!(director.sweep(), 0.);
        director.elapsed = DROP;
        assert_eq!(director.sweep(), 1.);
        director.cut(Shot::Land);
        assert_eq!(director.sweep(), 1.);
        director.elapsed = IMPACT;
        assert!(director.sweep() < 0.35);
        director.elapsed = LAND;
        assert_eq!(director.sweep(), 0.);
    }

    #[test]
    fn regular_wipe_covers_the_swap_and_releases_control_after_recovery() {
        let mut app = scene(false);
        spawn(&mut app);
        let scale = TransitionSettings::default().regular.seconds / (DROP + LAND);
        advance(&mut app, DROP * scale + 0.01, Shot::Land);
        let director = app.world().resource::<Director>();
        assert!(director.quick_wipe());
        assert_eq!(director.shaft().x, 1.);
        advance(&mut app, LAND * scale + 0.01, Shot::Restore);
        assert!(!app.world().resource::<Director>().quick_wipe());
    }

    #[test]
    fn shaft_covers_the_swap_and_clears_before_impact() {
        let mut director = Director::default();
        let mut portal = PortalProgress::default();
        portal.changes_biome = true;
        director.charge_camera(&portal, &TransitionSettings::default(), 0.);
        director.cut(Shot::Drop);
        assert_eq!(director.shaft().x, 0.);
        director.elapsed = DROP - 1. / 30.;
        assert_eq!(director.shaft().x, 1.);
        director.elapsed = DROP;
        let cut = director.shaft();
        director.cut(Shot::Land);
        assert_eq!(director.shaft(), cut);
        director.elapsed = IMPACT;
        assert_eq!(director.shaft().x, 0.);
        director.cut(Shot::Intro);
        assert_eq!(director.shaft(), Vec2::ZERO);
    }

    #[test]
    fn boss_intro_waits_for_landing_and_can_be_skipped() {
        let mut app = scene(true);
        let scale = TransitionSettings::default().regular.seconds / (DROP + LAND);
        advance(&mut app, scale * DROP * 0.5, Shot::Drop);
        assert!(app
            .world()
            .resource::<Messages<TriggerNextFloorMessage>>()
            .is_empty());
        spawn(&mut app);
        advance(&mut app, scale * DROP * 0.51, Shot::Land);
        assert_eq!(
            app.world()
                .resource::<Messages<TriggerNextFloorMessage>>()
                .len(),
            1
        );
        advance(&mut app, scale * (IMPACT + 0.01), Shot::Land);
        assert_eq!(app.world().resource::<Messages<Landing>>().len(), 1);
        advance(&mut app, scale * (LAND - IMPACT), Shot::Intro);
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Enter);
        advance(&mut app, 0.1, Shot::Restore);
        advance(&mut app, 0.1, Shot::Play);
    }

    #[test]
    fn skipped_descent_and_refused_generation_both_release_control() {
        for authorized in [true, false] {
            let mut app = scene(false);
            if authorized {
                spawn(&mut app);
            }
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::Enter);
            advance(&mut app, 0.1, Shot::Restore);
            advance(&mut app, 0.1, Shot::Play);
            assert_eq!(
                app.world()
                    .resource::<Messages<TriggerNextFloorMessage>>()
                    .len(),
                1
            );
        }
    }
}
