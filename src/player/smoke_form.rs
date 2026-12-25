//! For a moment he is only smoke: everything goes through him, and he can still cut.
//! With Live Smoke, and always in Revenge, whoever he touches gets a shock.
use bevy::prelude::*;
use leafwing_input_manager::prelude::ActionState;

use super::{
    combat::{PlayerCombat, RunUpgrade},
    dash::{update_dash_strike, Lightning},
    Player, PlayerActions,
};
use crate::{
    attack::Damageable,
    enemy::{BodyContact, PLAYER_BODY_RADIUS},
    game_states::ingame::InGameSet,
    stats::{Damage, Health, Level, Revenge},
    GameState,
};

/// Part of a basic hit, and seconds until the same enemy gets the next shock.
const SHOCK: f32 = 0.5;
const SHOCK_AGAIN: f32 = 0.5;
/// How far out of him the lightning reaches.
const SHOCK_REACH: f32 = 2.;

#[derive(Component, Default)]
pub(crate) struct SmokeForm {
    left: f32,
    wait: f32,
    /// He has not cut since he became smoke.
    loaded: bool,
    shocked: Vec<(Entity, f32)>,
}

impl SmokeForm {
    pub const SECONDS: f32 = 3.;
    /// From one start to the next.
    pub const RECHARGE: f32 = 18.;

    pub fn on(&self) -> bool {
        self.left > 0.
    }

    pub fn left(&self) -> f32 {
        self.left
    }

    /// How far it recharged, zero to one.
    pub fn charge(&self) -> f32 {
        1. - self.wait / Self::RECHARGE
    }

    pub(super) fn start(&mut self) {
        self.rise();
        self.wait = Self::RECHARGE;
    }

    /// Smoke that costs him nothing.
    pub(super) fn rise(&mut self) {
        (self.left, self.loaded) = (Self::SECONDS, true);
        self.shocked.clear();
    }

    /// True for his first cut since he became smoke.
    pub(super) fn discharge(&mut self) -> bool {
        std::mem::take(&mut self.loaded)
    }

    fn advance(&mut self, dt: f32) {
        self.left = (self.left - dt).max(0.);
        self.wait = (self.wait - dt).max(0.);
        self.shocked.retain_mut(|(_, wait)| {
            *wait -= dt;
            *wait > 0.
        });
    }
}

pub(crate) fn shocks(build: &PlayerCombat, rage: &Revenge) -> bool {
    rage.active || build.has(RunUpgrade::LiveSmoke)
}

pub(crate) fn register(app: &mut App) {
    app.add_systems(
        Update,
        (
            become_smoke
                .in_set(InGameSet::Normal)
                .after(crate::controller::attack_ability),
            shock_touched
                .in_set(InGameSet::Post)
                .after(update_dash_strike)
                .before(crate::floor::resolve_boss_defeat)
                .before(crate::stats::trigger_enemy_death),
        )
            .run_if(in_state(GameState::InGame)),
    );
}

fn become_smoke(
    time: Res<Time>,
    mut players: Query<
        (&mut SmokeForm, &PlayerCombat, &ActionState<PlayerActions>),
        With<Player>,
    >,
) {
    for (mut form, build, input) in &mut players {
        form.advance(time.delta_secs());
        if input.just_pressed(&PlayerActions::Smoke)
            && form.wait <= 0.
            && build.has(RunUpgrade::SmokeForm)
        {
            form.start();
        }
    }
}

type Him<'a> = (
    &'a Transform,
    &'a mut SmokeForm,
    &'a PlayerCombat,
    &'a mut Revenge,
    &'a Damage,
    &'a Level,
);

fn shock_touched(
    mut players: Query<Him, With<Player>>,
    mut targets: Query<
        (Entity, &Transform, &mut Health, &BodyContact),
        (With<Damageable>, Without<Player>),
    >,
    mut lightning: Lightning,
) {
    for (him, mut form, build, mut rage, basic, level) in &mut players {
        if !form.on() || !shocks(build, &rage) {
            continue;
        }
        let damage = Damage::new((basic.amount as f32 * SHOCK * rage.multiplier()).round() as u32);
        let at = him.translation.truncate();
        for (entity, target, mut health, contact) in &mut targets {
            let away = target.translation.truncate() - at;
            let near = contact.radius() + PLAYER_BODY_RADIUS + SHOCK_REACH;
            if health.current == 0
                || away.length_squared() > near * near
                || form.shocked.iter().any(|(who, _)| *who == entity)
            {
                continue;
            }
            form.shocked.push((entity, SHOCK_AGAIN));
            lightning.strike(
                (entity, target, &mut health, contact),
                (&damage, Some(basic), Some(level), Some(&mut *rage)),
                away.normalize_or_zero(),
                0.,
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::{helper::Shake, player::dash::BoltStrike};

    fn scene(powers: &[RunUpgrade]) -> (App, Entity, Entity) {
        let mut app = App::new();
        app.init_resource::<Time>()
            .add_message::<BoltStrike>()
            .add_systems(Update, (become_smoke, shock_touched).chain());
        app.world_mut().spawn(Shake::default());
        let mut build = PlayerCombat::default();
        powers.iter().for_each(|&power| build.grant(power));
        let him = app
            .world_mut()
            .spawn((
                Player,
                Transform::default(),
                SmokeForm::default(),
                build,
                Revenge::default(),
                Damage::new(20),
                Level::default(),
                ActionState::<PlayerActions>::default(),
            ))
            .id();
        let foe = app
            .world_mut()
            .spawn((
                Damageable,
                Transform::from_xyz(6., 0., 0.),
                BodyContact::new(2., 5),
                Health::new(100),
            ))
            .id();
        (app, him, foe)
    }

    fn press(app: &mut App, him: Entity) -> bool {
        let mut input = app
            .world_mut()
            .get_mut::<ActionState<PlayerActions>>(him)
            .unwrap();
        input.press(&PlayerActions::Smoke);
        app.update();
        let mut input = app
            .world_mut()
            .get_mut::<ActionState<PlayerActions>>(him)
            .unwrap();
        input.release(&PlayerActions::Smoke);
        input.tick(
            bevy::platform::time::Instant::now(),
            bevy::platform::time::Instant::now(),
        );
        app.world().get::<SmokeForm>(him).unwrap().on()
    }

    fn wait(app: &mut App, seconds: f32) {
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_secs_f32(seconds));
        app.update();
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::ZERO);
    }

    fn life(app: &App, foe: Entity) -> u32 {
        app.world().get::<Health>(foe).unwrap().current
    }

    #[test]
    fn he_needs_to_learn_it_and_then_wait_for_it() {
        let (mut app, him, _) = scene(&[]);
        assert!(!press(&mut app, him));
        let (mut app, him, foe) = scene(&[RunUpgrade::SmokeForm]);
        assert!(press(&mut app, him));
        wait(&mut app, SmokeForm::SECONDS - 0.1);
        assert!(app.world().get::<SmokeForm>(him).unwrap().on());
        wait(&mut app, 0.2);
        assert!(!app.world().get::<SmokeForm>(him).unwrap().on());
        assert!(!press(&mut app, him));
        wait(&mut app, SmokeForm::RECHARGE - SmokeForm::SECONDS);
        assert!(press(&mut app, him));
        // Plain smoke hurts nobody.
        assert_eq!(life(&app, foe), 100);
    }

    #[test]
    fn live_smoke_and_revenge_shock_whoever_he_touches() {
        for (powers, rage) in [
            (&[RunUpgrade::SmokeForm, RunUpgrade::LiveSmoke][..], false),
            (&[RunUpgrade::SmokeForm], true),
        ] {
            let (mut app, him, foe) = scene(powers);
            app.world_mut().get_mut::<Revenge>(him).unwrap().active = rage;
            app.update();
            assert_eq!(life(&app, foe), 100);
            press(&mut app, him);
            let first = 100 - life(&app, foe);
            assert!(first >= 10);
            wait(&mut app, 0.3);
            assert_eq!(life(&app, foe), 100 - first);
            wait(&mut app, 0.3);
            assert_eq!(life(&app, foe), 100 - 2 * first);
        }
    }
}
