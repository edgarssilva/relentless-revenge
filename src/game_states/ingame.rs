use std::time::Duration;

use bevy::prelude::*;
use bevy::time::common_conditions::on_timer;
use bevy::transform::TransformSystems;
use bevy_persistent::prelude::*;
use leafwing_input_manager::prelude::InputManagerPlugin;

use crate::attack::{attack_phase_system, charge_phase_system, recover_phase_system};
use crate::floor::{resolve_boss_defeat, CombatPlaytest, TriggerNextFloorMessage};
use crate::game_states::ingame::InGameSet::{Normal, Post};
use crate::map::debug::{setup_debug_grid, update_combat_debug, update_debug_grid};
use crate::map::shockwave::update_ground_shockwave;
use crate::pickup::collect_pickups;
use crate::player::{
    dash::update_dash_strike,
    hud::{tell_news, update_player_hud, Words},
    spawn_flip_rings, spawn_player, update_player_attack_pose, update_player_visual, PlayerHit,
    PlayerLevelUp,
};
use crate::rendering::{plugin::PixelRenderPlugin, KEY_LIGHT_POSITION};
use crate::stats::{level_up, revenge_mode};
use crate::{
    animation::AnimationPlugin,
    attack::{lifetimes, tick_cooldown},
    collision::CollisionPlugin,
    controller::{attack_ability, cut_landing, dash_ability, finish_dash, move_player, smoke_is_safe},
    enemy::EnemyBehaviourPlugin,
    floor::FloorPlugin,
    helper::follow_player_camera,
    movement::MovementPlugin,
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
        crate::player::smoke_form::register(app);
        app.init_resource::<Words>()
            .init_resource::<crate::player::hood::HoodOff>()
            .add_message::<PlayerHit>()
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
            .add_systems(
                Update,
                (auto_save.run_if(on_timer(Duration::from_secs(25))), statistics)
                    .run_if(in_state(GameState::InGame))
                    .run_if(CombatPlaytest::disabled),
            )
            .add_systems(
                OnEnter(GameState::InGame),
                (
                    setup_game,
                    spawn_player.run_if(CombatPlaytest::disabled),
                )
                    .chain(),
            )
            //TODO: Check system ordering and optimize it
            .add_systems(
                Update,
                (
                    follow_player_camera,
                    (
                        tick_cooldown,
                        recover_phase_system,
                        attack_phase_system,
                        charge_phase_system,
                        crate::attack::echo_cuts,
                        move_player,
                        dash_ability,
                        cut_landing,
                        attack_ability,
                        crate::attack::heavy_landing,
                    )
                        .chain(),
                    lifetimes,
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
                    update_dash_strike.after(crate::movement::easing::ease_to_position),
                    smoke_is_safe.after(crate::movement::easing::ease_to_position),
                    resolve_boss_defeat
                        .after(update_dash_strike)
                        .after(crate::collision::damageable_collision),
                    crate::map::garden::update_blooms
                        .after(update_dash_strike)
                        .before(finish_dash)
                        .before(trigger_enemy_death),
                    finish_dash.after(update_dash_strike),
                    update_player_visual,
                    crate::player::hood::blow_hood_off,
                    update_player_attack_pose,
                    spawn_flip_rings,
                    trigger_enemy_death.after(update_dash_strike),
                    update_player_hud.after(trigger_enemy_death),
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
                    tell_news,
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
        #[cfg(not(target_os = "android"))]
        let dir = dirs::data_dir().unwrap().join("relentless_revenge");
        #[cfg(target_os = "android")]
        let dir = crate::touch::save_dir();
        crate::progression::setup(&mut commands, &dir);
        commands.insert_resource(
            Persistent::<Statistics>::builder()
                .name("statistics")
                // Keep statistics written by bincode 1.x readable.
                .format(StorageFormat::BincodeLegacy)
                .path(dir.join("statistic.bin"))
                .default(Statistics::default())
                // A phone can stop the game in the middle of saving. Count from zero then,
                // or the game would never start again.
                .revertible(true)
                .revert_to_default_on_deserialization_errors(true)
                .build()
                .expect("Failed to create persistent statistics"),
        );
    }

    commands.spawn((
        DirectionalLight {
            illuminance: 5000.0,
            // These crash some phones: https://github.com/bevyengine/bevy/issues/8214
            shadow_maps_enabled: cfg!(not(target_os = "android")),
            ..Default::default()
        },
        Transform::from_translation(KEY_LIGHT_POSITION).looking_at(Vec3::ZERO, Vec3::Z),
    ));

    floor_writer.write(TriggerNextFloorMessage);
}
