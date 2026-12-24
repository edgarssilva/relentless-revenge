use bevy::{
    math::Vec2,
    prelude::*,
    time::{Time, Timer, TimerMode},
};
use bevy::{math::Vec3Swizzles, prelude::RemovedComponents};
use leafwing_input_manager::prelude::ActionState;

use crate::{
    attack::{ChargePhase, RecoverPhase},
    movement::{
        direction::Direction,
        easing::{EaseFunction, EaseTo},
        iso_mul,
    },
    player::{combat::PlayerCombat, dash::DashStrike, Player, PlayerActions},
    state::State,
    stats::{Cooldown, Damage, MovementSpeed, Revenge},
};

//TODO: Better name this
#[derive(Component, Default)]
pub struct Controlled {
    pub move_to: Option<Vec2>,
    facing: Option<Vec2>,
}

impl Controlled {
    pub fn facing(&self, fallback: Direction) -> Vec2 {
        self.facing
            .unwrap_or_else(|| iso_mul(fallback.vec()).normalize())
    }
}

#[derive(Component, Default)]
pub struct Combo {
    next_step: usize,
    chain_remaining: f32,
    buffer_remaining: f32,
    after_dash: bool,
}

fn movement_speed(speed: &MovementSpeed, revenge: Option<&Revenge>) -> f32 {
    speed.speed as f32 * revenge.map_or(1.0, Revenge::multiplier)
}

pub fn move_player(
    mut query: Query<
        (
            &mut State,
            &mut Direction,
            &mut Controlled,
            &Transform,
            &MovementSpeed,
            Option<&Revenge>,
            &ActionState<PlayerActions>,
            Has<RecoverPhase>,
        ),
        With<Player>,
    >,
    time: Res<Time>,
) {
    if let Ok((
        mut state,
        mut direction,
        mut controlled,
        transform,
        mv_speed,
        revenge,
        action_state,
        recovering,
    )) = query.single_mut()
    {
        if !(recovering || state.equals(State::Idle) || state.equals(State::Walking)) {
            controlled.move_to = None;
            return;
        }

        let mut dir = Vec2::ZERO;

        for action in PlayerActions::DIRECTIONS {
            if action_state.pressed(&action) {
                if let Some(action_dir) = action.direction() {
                    dir += action_dir.vec();
                    direction.set(action_dir);
                }
            }
        }

        let world_dir = iso_mul(dir);
        if let Some(facing) = world_dir.try_normalize() {
            controlled.facing = Some(facing);
        }

        //iso_mul sets the direction to the screen directions
        let speed = movement_speed(mv_speed, revenge);
        let dir = iso_mul(dir.normalize_or_zero() * speed * time.delta_secs());

        controlled.move_to = (dir != Vec2::ZERO).then(|| transform.translation.xy() + dir);
        if !recovering {
            state.set(if controlled.move_to.is_some() {
                State::Walking
            } else {
                State::Idle
            });
        }
    }
}

pub(crate) const DASH_DISTANCE: f32 = 44.0;
const DASH_SPEED_MULTIPLIER: f32 = 1.55;

pub fn dash_ability(
    mut query: Query<
        (
            &mut State,
            &Transform,
            &Direction,
            &Controlled,
            &ActionState<PlayerActions>,
            &mut Cooldown,
            &MovementSpeed,
            Option<&Revenge>,
            Option<(&PlayerCombat, &Damage)>,
            Option<&crate::progression::Footwork>,
            Entity,
        ),
        With<Player>,
    >,
    mut commands: Commands,
) -> Result {
    if let Ok((
        mut state,
        transform,
        direction,
        controlled,
        action_state,
        mut cooldown,
        speed,
        revenge,
        combat,
        style,
        entity,
    )) = query.single_mut()
    {
        let mut dir = Vec2::ZERO;

        if matches!(*state, State::Attacking(_)) || state.equals(State::Dashing) {
            return Ok(());
        }

        for action in PlayerActions::DIRECTIONS {
            if action_state.pressed(&action) {
                if let Some(action_dir) = action.direction() {
                    dir += action_dir.vec();
                }
            }
        }

        if action_state.just_pressed(&PlayerActions::Dash) && cooldown.is_ready() {
            state.set(State::Dashing);
            cooldown.spend_dash(combat.is_some_and(|(build, _)| {
                build.has(crate::player::combat::RunUpgrade::LooseSpring)
            }));

            let forward = iso_mul(dir)
                .try_normalize()
                .unwrap_or_else(|| controlled.facing(*direction));
            let distance = DASH_DISTANCE * style.copied().unwrap_or_default().distance();
            let new_pos = transform.translation.xy() + forward * distance;
            // Isometric movement maps each unit of input to sqrt(2) world units.
            let dash_speed = movement_speed(speed, revenge).max(1.0)
                * std::f32::consts::SQRT_2
                * DASH_SPEED_MULTIPLIER;
            let duration = distance / dash_speed;
            let mut player = commands.get_entity(entity)?;
            player.insert(EaseTo::new(new_pos, EaseFunction::Dash, duration).across_gaps());
            if combat
                .is_some_and(|(build, _)| build.has(crate::player::combat::RunUpgrade::ChainHook))
            {
                player.insert(crate::boss::HookReady);
            }
            if let Some((_, damage)) = combat.filter(|(build, _)| {
                build.has(crate::player::combat::RunUpgrade::Backblast)
            }) {
                let multiplier = revenge.map_or(1.0, Revenge::multiplier);
                crate::attack::RelicBurst::spawn(
                    player.commands_mut(),
                    entity,
                    transform.translation.xy(),
                    24.0,
                    Damage::new((damage.amount as f32 * 0.75 * multiplier).round() as u32),
                );
            }
            if let Some((_, damage)) = combat.filter(|(combat, _)| combat.has_damaging_dash()) {
                let multiplier = revenge.map_or(1.0, Revenge::multiplier);
                let amount = (damage.amount as f32 * multiplier * 0.8).round() as u32;
                player.insert(DashStrike::new(
                    transform.translation.xy(),
                    Damage::new(amount),
                ));
            }
        }
    }
    Ok(())
}

pub fn finish_dash(
    mut query: Query<&mut State, (With<Player>, Without<EaseTo>)>,
    mut removals: RemovedComponents<EaseTo>,
) {
    for entity in removals.read() {
        if let Ok(mut state) = query.get_mut(entity) {
            if state.equals(State::Dashing) {
                state.set(State::Idle);
            }
        }
    }
}

const ATTACK_BUFFER_SECONDS: f32 = 0.40;

pub fn attack_ability(
    playground: Option<Res<crate::playground::Playground>>,
    mut query: Query<
        (
            &mut State,
            &ActionState<PlayerActions>,
            &Direction,
            &Controlled,
            &PlayerCombat,
            &mut Combo,
            Option<&crate::stats::Health>,
            Entity,
        ),
        With<Player>,
    >,
    time: Res<Time>,
    mut commands: Commands,
) {
    let Ok((mut state, input, direction, controlled, combat, mut combo, health, entity)) =
        query.single_mut()
    else {
        return;
    };

    let delta = time.delta_secs();
    combo.chain_remaining = (combo.chain_remaining - delta).max(0.0);
    combo.buffer_remaining = (combo.buffer_remaining - delta).max(0.0);

    if state.equals(State::Dashing) {
        *combo = Combo {
            after_dash: true,
            ..default()
        };
        return;
    }

    let pressed = input.just_pressed(&PlayerActions::Attack);
    if let State::Attacking(index) = *state {
        if pressed {
            let step = combat.steps()[index as usize];
            combo.buffer_remaining =
                ATTACK_BUFFER_SECONDS.max(step.windup + step.active + step.recovery);
        }
        return;
    }

    if !(pressed || combo.buffer_remaining > 0.0 || playground.is_some_and(|lab| lab.auto_attack)) {
        return;
    }

    let steps = combat.steps();
    let index = if combo.chain_remaining > 0.0 {
        combo.next_step % steps.len()
    } else {
        0
    };
    let mut step = steps[index];
    if combo.after_dash && combat.has(crate::player::combat::RunUpgrade::Ambush) {
        step.damage_scale *= 2.0;
    }
    combo.after_dash = false;
    if combat.has(crate::player::combat::RunUpgrade::BloodPrice)
        && health.is_some_and(|hp| hp.current.saturating_mul(2) < hp.max)
    {
        step.damage_scale *= 1.4;
    }
    combo.next_step = index + 1;
    combo.chain_remaining = 1.0;
    combo.buffer_remaining = 0.0;

    state.set(State::Attacking(index as u32));
    commands.entity(entity).insert(ChargePhase {
        timer: Timer::from_seconds(step.windup, TimerMode::Once),
        step,
        forward: controlled.facing(*direction),
    });
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::{TimePlugin, TimeUpdateStrategy};

    use super::*;
    use crate::{
        attack::{attack_phase_system, charge_phase_system, recover_phase_system},
        stats::Damage,
    };

    #[test]
    fn player_can_walk_during_recovery_without_cancelling_the_combo() {
        use crate::map::{
            generation::MapResource,
            map::{Map, Room},
            walkable::restrict_movement,
        };

        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_millis(50));
        app.insert_resource(time)
            .insert_resource(MapResource::new(Map {
                rooms: vec![Room::new(IVec2::ZERO, 4)],
                bridges: vec![],
            }))
            .add_systems(Update, (move_player, restrict_movement).chain());
        let mut input = ActionState::<PlayerActions>::default();
        input.press(&PlayerActions::MoveUp);
        let player = app
            .world_mut()
            .spawn((
                Player,
                State::Attacking(0),
                Transform::default(),
                Direction::SOUTH,
                MovementSpeed::new(36),
                Controlled::default(),
                input,
            ))
            .id();

        app.update();
        assert_eq!(
            app.world().get::<Transform>(player).unwrap().translation,
            Vec3::ZERO
        );

        app.world_mut().entity_mut(player).insert(RecoverPhase {
            timer: Timer::from_seconds(0.06, TimerMode::Once),
        });
        app.update();
        assert!(app.world().get::<Transform>(player).unwrap().translation.y > 0.0);
        assert_eq!(app.world().get::<State>(player), Some(&State::Attacking(0)));
    }

    #[test]
    fn faster_players_dash_the_same_distance_in_less_time() {
        for speed in [36, 54] {
            let mut app = App::new();
            app.add_systems(Update, dash_ability);
            let mut input = ActionState::<PlayerActions>::default();
            input.press(&PlayerActions::Dash);
            let mut cooldown = Cooldown::new(1);
            cooldown.update(Duration::from_millis(10));

            let player = app
                .world_mut()
                .spawn((
                    Player,
                    State::Idle,
                    Transform::default(),
                    Direction::SOUTH,
                    Controlled::default(),
                    input,
                    cooldown,
                    MovementSpeed::new(speed),
                ))
                .id();
            app.update();

            let dash = app.world().get::<EaseTo>(player).unwrap();
            assert!((dash.position.length() - DASH_DISTANCE).abs() < 0.001);
            let expected = 0.5576 * 36.0 / speed as f32;
            assert!((dash.duration - expected).abs() < 0.001);
        }
    }

    #[test]
    fn buffered_combo_reaches_the_granted_finisher_and_wraps() {
        let mut app = App::new();
        app.add_plugins(TimePlugin)
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                20,
            )))
            .add_systems(
                Update,
                (
                    recover_phase_system,
                    attack_phase_system,
                    charge_phase_system,
                    attack_ability,
                )
                    .chain(),
            );
        app.update();

        let mut combat = PlayerCombat::default();
        assert_eq!(combat.steps().len(), 3);
        combat.grant(crate::player::combat::RunUpgrade::FlipFinisher);
        combat.grant(crate::player::combat::RunUpgrade::FlipFinisher);
        assert_eq!(combat.steps().len(), 4);
        let player = app
            .world_mut()
            .spawn((
                Player,
                State::Idle,
                ActionState::<PlayerActions>::default(),
                Transform::default(),
                Direction::SOUTH,
                Controlled::default(),
                Damage::new(10),
                combat,
                Combo::default(),
            ))
            .id();

        let set_attack = |app: &mut App, pressed| {
            let mut input = app
                .world_mut()
                .get_mut::<ActionState<PlayerActions>>(player)
                .unwrap();
            if pressed {
                input.press(&PlayerActions::Attack);
            } else {
                input.release(&PlayerActions::Attack);
            }
        };
        set_attack(&mut app, true);
        app.update();
        assert_eq!(app.world().get::<State>(player), Some(&State::Attacking(0)));
        for next in [1, 2, 3, 0] {
            set_attack(&mut app, false);
            for _ in 0..10 {
                app.update();
            }
            set_attack(&mut app, true);
            app.update();
            assert_ne!(
                app.world().get::<State>(player),
                Some(&State::Attacking(next))
            );
            set_attack(&mut app, false);
            for _ in 0..45 {
                app.update();
                if app.world().get::<State>(player) == Some(&State::Attacking(next)) {
                    break;
                }
            }
            assert_eq!(
                app.world().get::<State>(player),
                Some(&State::Attacking(next))
            );
            if next == 3 {
                let finisher = app.world().get::<ChargePhase>(player).unwrap().step;
                assert!(matches!(
                    finisher.pattern,
                    crate::player::combat::StrikePattern::Flip { .. }
                ));
            }
        }

        for _ in 0..60 {
            app.update();
        }
        assert_eq!(app.world().get::<State>(player), Some(&State::Idle));
        set_attack(&mut app, true);
        app.update();
        assert_eq!(app.world().get::<State>(player), Some(&State::Attacking(0)));
    }
}
