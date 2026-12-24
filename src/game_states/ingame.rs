use bevy::camera::ScalingMode;
use bevy::camera_controller::free_camera::{FreeCamera, FreeCameraPlugin};
use bevy::prelude::*;
use bevy::transform::TransformSystems;
use bevy::ui::UiSystems;
use bevy_persistent::prelude::*;
use leafwing_input_manager::prelude::InputManagerPlugin;

use crate::attack::{
    attack_phase_system, attack_spawner_observer, charge_phase_system, recover_phase_system,
};
use crate::effects::spawn_shadows;
use crate::floor::{resolve_boss_defeat, CombatPlaytest, TriggerNextFloorMessage};
use crate::game_states::ingame::InGameSet::{Normal, Post};
use crate::manifest::player::PlayerManifest;
use crate::map::debug::{setup_debug_grid, update_combat_debug, update_debug_grid};
use crate::map::shockwave::update_ground_shockwave;
use crate::pickup::collect_pickups;
use crate::player::{
    dash::update_dash_strike,
    hud::{spawn_player_hud, update_player_hud, update_progress_toast},
    spawn_flip_rings, spawn_player, update_player_attack_pose, update_player_visual, PlayerHit,
    PlayerLevelUp,
};
use crate::rendering::{plugin::PixelRenderPlugin, KEY_LIGHT_POSITION};
//use crate::sorting::ysort;
use crate::stats::{level_up, revenge_mode};
use crate::{
    animation::AnimationPlugin,
    attack::{lifetimes, projectile_break, tick_cooldown},
    collision::CollisionPlugin,
    controller::{attack_ability, dash_ability, finish_dash, move_player},
    enemy::EnemyBehaviourPlugin,
    floor::FloorPlugin,
    helper::{follow_player_camera, helper_camera_controller, IsometricCameraFollow},
    movement::movement::MovementPlugin,
    player::PlayerActions,
    statistics::{auto_save, statistics, Statistics},
    stats::trigger_enemy_death,
    GameState,
};

pub struct InGamePlugin;

//TODO: Refactor this to something meaningful
#[derive(Debug, Hash, PartialEq, Eq, Clone, SystemSet)]
pub(crate) enum InGameSet {
    Normal,
    Post,
}

impl Plugin for InGamePlugin {
    fn build(&self, app: &mut App) {
        crate::progression::register(app);
        app.add_message::<PlayerHit>()
            .add_message::<crate::player::dash::BoltStrike>()
            .add_message::<PlayerLevelUp>()
            .add_plugins(InputManagerPlugin::<PlayerActions>::default())
            .add_plugins(CollisionPlugin)
            .add_plugins(AnimationPlugin)
            .add_plugins(EnemyBehaviourPlugin)
            .add_plugins(FloorPlugin)
            .add_plugins(MovementPlugin)
            .add_plugins(PixelRenderPlugin)
            .add_systems(Startup, setup_debug_grid)
            //.add_plugins(FreeCameraPlugin)
            .add_systems(
                Update,
                (auto_save, statistics)
                    .run_if(in_state(GameState::InGame))
                    .run_if(CombatPlaytest::disabled),
            )
            .add_systems(
                OnEnter(GameState::InGame),
                (
                    setup_game,
                    spawn_player.run_if(CombatPlaytest::disabled),
                    spawn_player_hud,
                )
                    .chain(),
            )
            //TODO: Check system ordering and optimize it
            .add_observer(attack_spawner_observer)
            .add_systems(
                Update,
                (
                    follow_player_camera,
                    helper_camera_controller,
                    (
                        tick_cooldown,
                        recover_phase_system,
                        attack_phase_system,
                        charge_phase_system,
                        crate::attack::echo_cuts,
                        move_player,
                        dash_ability,
                        attack_ability,
                        crate::attack::heavy_landing,
                    )
                        .chain(),
                    lifetimes,
                    projectile_break,
                    collect_pickups.before(level_up),
                    level_up,
                    revenge_mode.before(move_player).before(charge_phase_system),
                )
                    .in_set(Normal)
                    .run_if(in_state(GameState::InGame)),
            )
            .add_systems(
                Update,
                (
                    update_debug_grid,
                    spawn_shadows,
                    update_dash_strike.after(crate::movement::easing::ease_to_position),
                    resolve_boss_defeat
                        .after(update_dash_strike)
                        .after(crate::collision::damageable_collision),
                    crate::map::garden::update_blooms
                        .after(update_dash_strike)
                        .before(finish_dash)
                        .before(trigger_enemy_death),
                    finish_dash.after(update_dash_strike),
                    update_player_visual,
                    update_player_attack_pose,
                    spawn_flip_rings,
                    trigger_enemy_death.after(update_dash_strike),
                    update_player_hud.after(trigger_enemy_death),
                    //ysort,
                )
                    .in_set(Post)
                    .after(Normal)
                    .run_if(in_state(GameState::InGame)),
            )
            .add_systems(
                PostUpdate,
                (
                    update_ground_shockwave.before(TransformSystems::Propagate),
                    update_combat_debug.after(TransformSystems::Propagate),
                    update_progress_toast.before(UiSystems::Layout),
                )
                    .run_if(in_state(GameState::InGame)),
            );
    }
}

fn setup_game(
    mut commands: Commands,
    mut floor_writer: MessageWriter<TriggerNextFloorMessage>,
    playtest: Res<CombatPlaytest>,
) {
    if !playtest.0 {
        let dir = dirs::data_dir().unwrap().join("relentless_revenge");
        crate::progression::setup(&mut commands, &dir);
        commands.insert_resource(
            Persistent::<Statistics>::builder()
                .name("statistics")
                // Keep statistics written by bincode 1.x readable.
                .format(StorageFormat::BincodeLegacy)
                .path(dir.join("statistic.bin"))
                .default(Statistics::default())
                .build()
                .expect("Failed to create persistent statistics"),
        );
    }

    /*commands.spawn((
        FreeCamera::default(),
        IsometricCameraFollow {
            offset: Vec3::new(10.0, -10.0, 10.0),
            smoothness: 9.0,
        },
        Camera3d::default(),
        Projection::Orthographic(OrthographicProjection {
            /*scaling_mode: ScalingMode::FixedVertical {
                viewport_height: 30.0, // Clean zoom level
            },*/
            scale: 0.1,
            near: -1000.0, // Expands the front clipping plane
            far: 1000.0,   // Expands the back clipping plane
            ..OrthographicProjection::default_3d()
        }),
        Transform::from_xyz(100.0, -100.0, 100.0).looking_at(Vec3::new(0.0, 0.0, 0.0), Vec3::Z),
    ));*/
    commands.spawn((
        DirectionalLight {
            illuminance: 5000.0,
            shadow_maps_enabled: true,
            ..Default::default()
        },
        Transform::from_translation(KEY_LIGHT_POSITION).looking_at(Vec3::ZERO, Vec3::Z),
    ));

    floor_writer.write(TriggerNextFloorMessage);
}
