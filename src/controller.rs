use bevy::{
    math::Vec2,
    prelude::*,
    time::{Time, Timer, TimerMode},
};
use bevy::{math::Vec3Swizzles, prelude::RemovedComponents};
use leafwing_input_manager::prelude::ActionState;

use crate::{
    attack::{Attack, AttackPhase, CircularStrike, ChargePhase, RecoverPhase},
    movement::{
        direction::Direction,
        easing::{EaseTo, Easing},
        iso_mul,
    },
    player::{combat::{ComboStep, PlayerCombat}, dash::DashStrike, smoke_form::SmokeForm, Player, PlayerActions},
    state::State,
    stats::{Cooldown, Damage, Health, MovementSpeed, Revenge},
};

//TODO: Better name this
#[derive(Component, Default)]
pub struct Controlled {
    pub move_to: Option<Vec2>,
    facing: Option<Vec2>,
    /// The way of his last cut. He keeps looking there until he walks or dashes.
    cut: Option<Vec2>,
}

impl Controlled {
    pub fn facing(&self, fallback: Direction) -> Vec2 {
        self.facing
            .unwrap_or_else(|| iso_mul(fallback.vec()).normalize())
    }

    pub fn looking(&self, fallback: Direction) -> Vec2 {
        self.cut.unwrap_or_else(|| self.facing(fallback))
    }
}

#[derive(Component, Default)]
pub struct Combo {
    next_step: usize,
    chain_remaining: f32,
    buffer_remaining: f32,
    after_dash: bool,
    /// Until the last cut would have ended by itself. A dash can break the cut,
    /// but the next one still waits for this, so nobody attacks faster by dashing.
    swing_remaining: f32,
    /// A dash he asked for a moment too early.
    dash_remaining: f32,
    /// The last press came from the mouse, not from J.
    by_mouse: bool,
    /// How long he has kept attack down.
    held: Option<f32>,
    /// He let go of a full charge, and flips as soon as he can.
    flip_remaining: f32,
}

impl Combo {
    /// After a flip the cuts begin again.
    fn start(&mut self, index: usize, step: &ComboStep) {
        let flip = index == PlayerCombat::FLIP;
        self.next_step = if flip { 0 } else { index + 1 };
        self.chain_remaining = 1.0;
        self.buffer_remaining = 0.0;
        self.swing_remaining = step.windup + step.active + step.recovery;
        if flip {
            self.flip_remaining = 0.0;
        }
    }

    /// How far the flip is charged. It is ready at one, and goes on counting.
    pub fn charge(&self) -> f32 {
        self.held.map_or(0.0, |held| held / CHARGE_SECONDS)
    }
}

#[cfg(test)]
impl Combo {
    pub fn end_swing(&mut self) {
        self.swing_remaining = 0.0;
    }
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
            if state.equals(State::Dashing) {
                controlled.cut = None;
            }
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
            (controlled.facing, controlled.cut) = (Some(facing), None);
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
const DASH_BUFFER_SECONDS: f32 = 0.25;
/// The clip loads up for 20 frames. Only the last few are left, so he goes at once.
const DASH_LOADED: f32 = 16.0 / 60.0;
/// How long the landing of a flip lasts before a dash can follow.
const FLIP_LANDS: f32 = 0.06;
/// How much of the landing pose stays when he only wants to walk on.
const LANDING_BEAT: f32 = 0.25;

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
            Option<&mut Combo>,
            (Option<&ChargePhase>, Option<&AttackPhase>),
            Entity,
        ),
        With<Player>,
    >,
    strikes: Query<(Entity, &ChildOf, &Transform, Has<CircularStrike>), With<Attack>>,
    time: Res<Time>,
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
        mut combo,
        swing,
        entity,
    )) = query.single_mut()
    {
        let flipping = state.equals(State::Attacking(PlayerCombat::FLIP as u32));
        let in_air = flipping
            && match swing {
                (Some(jump), _) => jump.timer.fraction() >= FLIP_JUMPS,
                (_, Some(landing)) => landing.timer.elapsed_secs() < FLIP_LANDS,
                _ => false,
            };
        let mut wanted = action_state.just_pressed(&PlayerActions::Dash);
        if let Some(combo) = &mut combo {
            // In the air he keeps it in mind until he has landed.
            combo.dash_remaining = if wanted || (in_air && combo.dash_remaining > 0.0) {
                DASH_BUFFER_SECONDS
            } else {
                (combo.dash_remaining - time.delta_secs()).max(0.0)
            };
            wanted = combo.dash_remaining > 0.0;
        }
        if !wanted || in_air || !cooldown.is_ready() || state.equals(State::Dashing) {
            return Ok(());
        }

        let mut dir = Vec2::ZERO;
        for action in PlayerActions::DIRECTIONS {
            if action_state.pressed(&action) {
                if let Some(action_dir) = action.direction() {
                    dir += action_dir.vec();
                }
            }
        }

        // A dash breaks any cut, wherever it is.
        for (strike, owner, place, landed) in &strikes {
            if owner.parent() != entity {
                continue;
            }
            if landed {
                // The flip has hit. Its ring stays where he came down.
                commands
                    .entity(strike)
                    .remove::<(ChildOf, Damage)>()
                    .insert(*transform * *place);
            } else {
                commands.entity(strike).despawn();
            }
        }
        if let Some(combo) = &mut combo {
            **combo = Combo {
                after_dash: true,
                swing_remaining: combo.swing_remaining,
                held: combo.held,
                flip_remaining: combo.flip_remaining,
                ..default()
            };
        }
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
        // The step of a cut goes too. Only a fresh one counts as a new dash.
        player.remove::<(ChargePhase, AttackPhase, RecoverPhase, EaseTo)>();
        player.insert(
            EaseTo::new(new_pos, Easing::Dash, duration)
                .across_gaps()
                .skip(DASH_LOADED),
        );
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

/// Between the two ends of a dash he is only smoke, and when he turns into it. Nothing hurts him.
pub fn smoke_is_safe(mut query: Query<(&mut Health, Option<&EaseTo>, Option<&SmokeForm>), With<Player>>) {
    for (mut health, ease, form) in &mut query {
        let safe = ease.is_some_and(EaseTo::is_smoke) || form.is_some_and(SmokeForm::on);
        if health.safe != safe {
            health.safe = safe;
        }
    }
}

/// Once he has arrived, the next move ends the landing pose.
pub fn cut_landing(
    mut query: Query<
        (
            &mut State,
            &EaseTo,
            &ActionState<PlayerActions>,
            &Combo,
            &Cooldown,
            Entity,
        ),
        With<Player>,
    >,
    mut commands: Commands,
) {
    let Ok((mut state, ease, input, combo, cooldown, entity)) = query.single_mut() else {
        return;
    };
    let Some(landing) = ease.landing().filter(|_| state.equals(State::Dashing)) else {
        return;
    };
    let cuts = combo.swing_remaining <= 0.0
        && (combo.buffer_remaining > 0.0
            || combo.flip_remaining > 0.0
            || input.just_pressed(&PlayerActions::Attack));
    let dashes = combo.dash_remaining > 0.0 && cooldown.is_ready();
    let walks = landing >= LANDING_BEAT
        && PlayerActions::DIRECTIONS
            .iter()
            .any(|way| input.pressed(way));
    if cuts || dashes || walks {
        state.set(if walks { State::Walking } else { State::Idle });
        commands.entity(entity).remove::<EaseTo>();
    }
}

const ATTACK_BUFFER_SECONDS: f32 = 0.40;
/// Attack down for this long charges the flip. Letting go does it.
/// The press itself is a cut like any other, so nothing ever waits for a hold.
pub(crate) const CHARGE_SECONDS: f32 = 0.45;
/// While he charged he was ready to go, so he jumps at once.
const FLIP_JUMPS: f32 = 0.12;

pub fn attack_ability(
    playground: Option<Res<crate::playground::Playground>>,
    aim: crate::rendering::aim::MouseAim,
    mut query: Query<
        (
            &mut State,
            &ActionState<PlayerActions>,
            &Direction,
            &mut Controlled,
            &PlayerCombat,
            &mut Combo,
            Option<&Health>,
            Has<RecoverPhase>,
            Entity,
        ),
        With<Player>,
    >,
    time: Res<Time>,
    mut commands: Commands,
) {
    let Ok((mut state, input, direction, mut controlled, combat, mut combo, health, recovering, entity)) =
        query.single_mut()
    else {
        return;
    };

    let delta = time.delta_secs();
    combo.chain_remaining = (combo.chain_remaining - delta).max(0.0);
    combo.swing_remaining = (combo.swing_remaining - delta).max(0.0);

    let pressed = input.just_pressed(&PlayerActions::Attack);
    if pressed {
        combo.by_mouse = aim.clicked();
        combo.held = Some(0.0);
    } else if input.pressed(&PlayerActions::Attack) {
        combo.held = combo.held.map(|held| held + delta);
    } else {
        if combat.has_finisher() && combo.charge() >= 1.0 {
            combo.flip_remaining = ATTACK_BUFFER_SECONDS;
        }
        combo.held = None;
    }
    if state.equals(State::Dashing) {
        // He comes out of the dash cutting.
        if pressed {
            combo.buffer_remaining = ATTACK_BUFFER_SECONDS;
        }
        return;
    }
    combo.buffer_remaining = (combo.buffer_remaining - delta).max(0.0);

    // A cut that has hit makes way for the flip.
    let flips = combo.flip_remaining > 0.0;
    if let State::Attacking(index) = *state {
        if pressed {
            let step = combat.steps()[index as usize];
            combo.buffer_remaining =
                ATTACK_BUFFER_SECONDS.max(step.windup + step.active + step.recovery);
        }
        if !(flips && recovering) {
            return;
        }
        combo.swing_remaining = 0.0;
    }
    combo.flip_remaining = (combo.flip_remaining - delta).max(0.0);

    let auto = playground.is_some_and(|lab| lab.auto_attack);
    if !(pressed || flips || combo.buffer_remaining > 0.0 || auto) {
        return;
    }
    // Only after a cut he broke with a dash. A whole one is over by now.
    if combo.swing_remaining > 0.0 {
        let wait = combo.swing_remaining + delta;
        if flips {
            combo.flip_remaining = combo.flip_remaining.max(wait);
        } else {
            combo.buffer_remaining = combo.buffer_remaining.max(wait);
        }
        return;
    }

    let index = if flips {
        PlayerCombat::FLIP
    } else if combo.chain_remaining > 0.0 {
        combo.next_step % PlayerCombat::FLIP
    } else {
        0
    };
    let mut step = combat.steps()[index];
    if combo.after_dash && combat.has(crate::player::combat::RunUpgrade::Ambush) {
        step.damage_scale *= 2.0;
    }
    combo.after_dash = false;
    if combat.has(crate::player::combat::RunUpgrade::BloodPrice)
        && health.is_some_and(|hp| hp.current.saturating_mul(2) < hp.max)
    {
        step.damage_scale *= 1.4;
    }
    combo.start(index, &step);

    let forward = std::mem::take(&mut combo.by_mouse)
        .then(|| aim.toward_cursor())
        .flatten()
        .unwrap_or_else(|| controlled.facing(*direction));
    controlled.cut = Some(forward);
    state.set(State::Attacking(index as u32));
    let mut timer = Timer::from_seconds(step.windup, TimerMode::Once);
    if flips {
        timer.set_elapsed(timer.duration().mul_f32(FLIP_JUMPS));
    }
    commands
        .entity(entity)
        .remove::<RecoverPhase>()
        .insert(ChargePhase {
            timer,
            step,
            forward,
        });
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use bevy::time::{TimePlugin, TimeUpdateStrategy};

    use super::*;
    use crate::{
        player::combat::RunUpgrade,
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
                Direction::South,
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
            app.init_resource::<Time>().add_systems(Update, dash_ability);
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
                    Direction::South,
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
    fn tapping_repeats_the_three_cuts_and_never_flips() {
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
                Direction::South,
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
        for next in [1, 2, 0, 1] {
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
        }

        for _ in 0..60 {
            app.update();
        }
        assert_eq!(app.world().get::<State>(player), Some(&State::Idle));
        set_attack(&mut app, true);
        app.update();
        assert_eq!(app.world().get::<State>(player), Some(&State::Attacking(0)));
    }

    /// The real order of the systems, without a window or a map.
    fn fight() -> (App, Entity) {
        use crate::{movement::easing::ease_to_position, player::dash::BoltStrike};

        let mut app = App::new();
        app.add_plugins(TimePlugin)
            .init_resource::<crate::map::generation::MapResource>()
            .add_message::<BoltStrike>()
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                10,
            )))
            .add_systems(
                Update,
                (
                    crate::attack::tick_cooldown,
                    recover_phase_system,
                    attack_phase_system,
                    charge_phase_system,
                    move_player,
                    dash_ability,
                    cut_landing,
                    attack_ability,
                    ease_to_position,
                    finish_dash,
                )
                    .chain(),
            );
        app.insert_resource(crate::map::generation::MapResource::new(
            crate::map::map::Map {
                rooms: vec![crate::map::map::Room::new(IVec2::ZERO, 6)],
                bridges: vec![],
            },
        ));
        app.update();
        let mut cooldown = Cooldown::new(650);
        cooldown.update(Duration::from_secs(1));
        let player = app
            .world_mut()
            .spawn((
                Player,
                State::Idle,
                ActionState::<PlayerActions>::default(),
                Transform::default(),
                // Nothing in the way up there.
                Direction::North,
                Controlled::default(),
                Damage::new(10),
                MovementSpeed::new(36),
                cooldown,
                PlayerCombat::default(),
                Combo::default(),
            ))
            .id();
        (app, player)
    }

    /// One press, seen by one frame. Direction keys stay as they are.
    fn tap(app: &mut App, player: Entity, action: PlayerActions) {
        input(app, player).press(&action);
        app.update();
        let mut input = input(app, player);
        input.release(&action);
        input.tick(bevy::platform::time::Instant::now(), bevy::platform::time::Instant::now());
    }

    fn input(app: &mut App, player: Entity) -> Mut<'_, ActionState<PlayerActions>> {
        app.world_mut().get_mut(player).unwrap()
    }

    fn state(app: &App, player: Entity) -> State {
        *app.world().get::<State>(player).unwrap()
    }

    /// Frames of 10 ms until he starts a cut.
    fn frames_to_cut(app: &mut App, player: Entity) -> usize {
        (1..200)
            .find(|_| {
                app.update();
                matches!(state(app, player), State::Attacking(_))
            })
            .unwrap()
    }

    #[test]
    fn a_dash_breaks_every_part_of_a_cut_and_takes_its_strike_away() {
        // In the wind-up, while it hits, and after.
        for wait in [5, 25, 40] {
            let (mut app, player) = fight();
            tap(&mut app, player, PlayerActions::Attack);
            for _ in 0..wait {
                app.update();
            }
            assert_eq!(state(&app, player), State::Attacking(0));
            tap(&mut app, player, PlayerActions::Dash);
            assert_eq!(state(&app, player), State::Dashing, "after {wait} frames");
            let him = app.world().entity(player);
            assert!(!him.contains::<ChargePhase>());
            assert!(!him.contains::<AttackPhase>());
            assert!(!him.contains::<RecoverPhase>());
            let from = him.get::<Transform>().unwrap().translation;
            for _ in 0..60 {
                app.update();
                assert!(!matches!(state(&app, player), State::Attacking(_)));
            }
            assert_eq!(state(&app, player), State::Idle);
            let to = app.world().get::<Transform>(player).unwrap().translation;
            assert!((from.distance(to) - DASH_DISTANCE).abs() < 0.1, "{from} {to} after {wait}");
            let mut strikes = app.world_mut().query::<&Attack>();
            assert_eq!(strikes.iter(app.world()).count(), 0);
        }
    }

    #[test]
    fn breaking_a_cut_never_makes_the_next_one_come_sooner() {
        let (mut app, player) = fight();
        // Quick on his feet, so the dash is over long before the cut would be.
        app.world_mut().get_mut::<MovementSpeed>(player).unwrap().speed = 200;
        tap(&mut app, player, PlayerActions::Attack);
        tap(&mut app, player, PlayerActions::Dash);
        tap(&mut app, player, PlayerActions::Attack);
        let frames = frames_to_cut(&mut app, player) + 2;
        assert!((47..=50).contains(&frames), "{frames}");
        assert_eq!(state(&app, player), State::Attacking(0));
    }

    #[test]
    fn a_cut_asked_for_in_a_dash_comes_as_soon_as_he_lands() {
        let (mut app, player) = fight();
        tap(&mut app, player, PlayerActions::Dash);
        tap(&mut app, player, PlayerActions::Attack);
        // He arrives after 0.19 s and would hold the pose until 0.41 s.
        let frames = frames_to_cut(&mut app, player) + 2;
        assert!((18..=21).contains(&frames), "{frames}");
        let at = app.world().get::<Transform>(player).unwrap().translation;
        assert!((at.length() - DASH_DISTANCE).abs() < 0.1);
    }

    #[test]
    fn an_old_queued_cut_does_not_follow_him_out_of_a_dash() {
        let (mut app, player) = fight();
        tap(&mut app, player, PlayerActions::Attack);
        tap(&mut app, player, PlayerActions::Attack);
        tap(&mut app, player, PlayerActions::Dash);
        for _ in 0..100 {
            app.update();
            assert!(!matches!(state(&app, player), State::Attacking(_)));
        }
    }

    /// Gives him the flip and more, then keeps attack down for some frames.
    fn hold_attack(app: &mut App, player: Entity, more: &[RunUpgrade], frames: usize) {
        let mut combat = app.world_mut().get_mut::<PlayerCombat>(player).unwrap();
        for &upgrade in more {
            combat.grant(upgrade);
        }
        input(app, player).press(&PlayerActions::Attack);
        for _ in 0..frames {
            app.update();
            let now = bevy::platform::time::Instant::now();
            input(app, player).tick(now, now);
        }
        input(app, player).release(&PlayerActions::Attack);
        app.update();
    }

    /// The strikes that are out right now, and what they do.
    fn strikes(app: &mut App) -> Vec<u32> {
        let mut strikes = app.world_mut().query_filtered::<&Damage, With<Attack>>();
        strikes.iter(app.world()).map(|damage| damage.amount).collect()
    }

    #[test]
    fn a_press_always_cuts_and_only_letting_go_of_a_charge_flips() {
        use RunUpgrade::*;
        // Not learned yet, let go too early, then a full charge.
        for (more, frames, flips) in [
            (&[][..], 60, false),
            (&[FlipFinisher][..], 40, false),
            (&[FlipFinisher], 47, true),
            (&[FlipFinisher, QuickHands], 47, true),
        ] {
            let (mut app, player) = fight();
            for &upgrade in more {
                let mut combat = app.world_mut().get_mut::<PlayerCombat>(player).unwrap();
                combat.grant(upgrade);
            }
            hold_attack(&mut app, player, &[], 5);
            assert_eq!(state(&app, player), State::Attacking(0));
            for _ in 0..100 {
                app.update();
            }
            hold_attack(&mut app, player, &[], frames);
            let flipped = (0..10).any(|_| {
                let now = state(&app, player) == State::Attacking(3);
                app.update();
                now
            });
            assert_eq!(flipped, flips, "{more:?} {frames}");
        }
    }

    #[test]
    fn he_never_flips_while_attack_is_down() {
        let (mut app, player) = fight();
        app.world_mut()
            .get_mut::<PlayerCombat>(player)
            .unwrap()
            .grant(RunUpgrade::FlipFinisher);
        input(&mut app, player).press(&PlayerActions::Attack);
        for _ in 0..300 {
            app.update();
            let now = bevy::platform::time::Instant::now();
            input(&mut app, player).tick(now, now);
            assert_ne!(state(&app, player), State::Attacking(3));
        }
        // One cut from the press, then he waits with a full charge.
        assert_eq!(state(&app, player), State::Idle);
        assert!(app.world().get::<Combo>(player).unwrap().charge() > 1.0);
        input(&mut app, player).release(&PlayerActions::Attack);
        app.update();
        assert_eq!(state(&app, player), State::Attacking(3));
        for _ in 0..100 {
            app.update();
        }
        assert_eq!(state(&app, player), State::Idle);
        tap(&mut app, player, PlayerActions::Attack);
        assert_eq!(state(&app, player), State::Attacking(0));
    }

    #[test]
    fn a_charge_survives_a_dash_and_flips_where_he_lands() {
        let (mut app, player) = fight();
        tap(&mut app, player, PlayerActions::Dash);
        // Let go too early, so it was only a cut.
        hold_attack(&mut app, player, &[RunUpgrade::FlipFinisher], 12);
        assert!(app.world().get::<Combo>(player).unwrap().charge() < 1.0);

        let (mut app, player) = fight();
        app.world_mut()
            .get_mut::<PlayerCombat>(player)
            .unwrap()
            .grant(RunUpgrade::FlipFinisher);
        input(&mut app, player).press(&PlayerActions::Attack);
        for _ in 0..50 {
            app.update();
            let now = bevy::platform::time::Instant::now();
            input(&mut app, player).tick(now, now);
        }
        let from = app.world().get::<Transform>(player).unwrap().translation;
        tap(&mut app, player, PlayerActions::Dash);
        input(&mut app, player).release(&PlayerActions::Attack);
        for _ in 0..25 {
            app.update();
        }
        assert_eq!(state(&app, player), State::Attacking(3));
        let to = app.world().get::<Transform>(player).unwrap().translation;
        assert!(from.distance(to) > DASH_DISTANCE - 1.0, "{from} {to}");
    }

    #[test]
    fn a_dash_waits_until_the_flip_has_landed() {
        for wait in [1, 30] {
            let (mut app, player) = fight();
            hold_attack(&mut app, player, &[RunUpgrade::FlipFinisher], 60);
            assert_eq!(state(&app, player), State::Attacking(3));
            let him = app.world().get::<Transform>(player).unwrap().translation;
            for _ in 0..wait {
                app.update();
            }
            tap(&mut app, player, PlayerActions::Dash);
            let mut hit = 0;
            let frames = (1..60)
                .find(|_| {
                    app.update();
                    hit += strikes(&mut app).len();
                    state(&app, player) == State::Dashing
                })
                .unwrap();
            assert!((43 - wait..=49 - wait).contains(&frames), "{wait}: {frames}");
            assert!(hit > 3);
            // The ring stays where he came down.
            let mut rings = app
                .world_mut()
                .query_filtered::<&Transform, (With<CircularStrike>, Without<ChildOf>)>();
            let ring = rings.single(app.world()).unwrap().translation;
            assert!(ring.truncate().distance(him.truncate()) < 0.1);
        }
    }

    #[test]
    fn nothing_hurts_him_only_while_he_is_smoke() {
        let (mut app, player) = fight();
        app.add_systems(Update, smoke_is_safe.after(finish_dash));
        app.world_mut().entity_mut(player).insert(Health::new(1000));
        tap(&mut app, player, PlayerActions::Dash);
        let mut safe = 0;
        for frame in 2..70 {
            app.update();
            let him = app.world().entity(player);
            let moved = him.get::<Transform>().unwrap().translation.length();
            let mut health = app.world_mut().get_mut::<Health>(player).unwrap();
            if health.damage(&Damage::new(1)) == 0 {
                safe += 1;
                assert!(moved < DASH_DISTANCE, "{frame}");
            } else {
                assert!(moved < 0.5 || moved > DASH_DISTANCE - 0.1, "{frame} {moved}");
            }
        }
        // 16 of the 60 frames of the dash, which lasts 0.56 s.
        assert!((14..=16).contains(&safe), "{safe}");
    }

    #[test]
    fn walking_and_an_early_second_dash_end_the_landing() {
        let (mut app, player) = fight();
        input(&mut app, player).press(&PlayerActions::MoveUp);
        tap(&mut app, player, PlayerActions::Dash);
        let frames = (1..100)
            .find(|_| {
                app.update();
                state(&app, player) == State::Walking
            })
            .unwrap();
        assert!((23..=27).contains(&frames), "{frames}");

        // The recharge takes 0.65 s. Asking a bit too early still counts.
        for _ in 0..50 - frames {
            app.update();
        }
        tap(&mut app, player, PlayerActions::Dash);
        assert_ne!(state(&app, player), State::Dashing);
        assert!((1..25).any(|_| {
            app.update();
            state(&app, player) == State::Dashing
        }));
    }
}
