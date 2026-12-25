//! What two powers do once they have grown into one. Bell Choir lives in `collision`
//! and Last Rage in `attack`, where the hits are made.
use bevy::prelude::*;
use turborand::{rng::Rng, TurboRand};

use super::{
    combat::{PlayerCombat, RunUpgrade},
    dash::{update_dash_strike, BoltStrike, Lightning},
    smoke_form::SmokeForm,
    Player,
};
use crate::{
    attack::{AttackPhase, CircularStrike, Damageable, RelicBurst},
    controller::Combo,
    enemy::BodyContact,
    floor::EnemyKilledMessage,
    game_states::ingame::InGameSet,
    layers::world_z,
    state::State,
    stats::{Cooldown, Damage, Health, Level, Revenge},
    GameState,
};

/// Needle Dance: a kill this soon after a dash, or after the last such kill, keeps it going.
const DANCE: f32 = 1.;
/// Thundercloud: how far it reaches, and its damage next to a basic hit.
const CLOUD_REACH: f32 = 46.;
const CLOUD: f32 = 1.5;
const CLOUD_GAP: f32 = 0.03;
/// Eye of the Storm.
const STORM_SECONDS: f32 = 2.;
const STORM_AGAIN: f32 = 0.35;
const STORM: f32 = 0.4;
/// A bit wider than the flip itself, since the flip pulled them in and pushes them out again.
const STORM_REACH: f32 = 1.4;

/// Lightning that stays where a flip came down.
#[derive(Component)]
pub(crate) struct Storm {
    owner: Entity,
    reach: f32,
    left: f32,
    next: f32,
}

pub(crate) fn register(app: &mut App) {
    app.add_systems(
        Update,
        (
            (thundercloud, brew, storm)
                .chain()
                .after(update_dash_strike)
                .before(crate::floor::resolve_boss_defeat)
                .before(crate::stats::trigger_enemy_death),
            needle_dance.after(crate::stats::trigger_enemy_death),
        )
            .in_set(InGameSet::Post)
            .run_if(in_state(GameState::InGame)),
    );
}

fn needle_dance(
    time: Res<Time>,
    mut kills: MessageReader<EnemyKilledMessage>,
    mut players: Query<(&State, &PlayerCombat, &mut Cooldown, &mut Combo), With<Player>>,
    mut left: Local<f32>,
) {
    let killed = kills.read().count() > 0;
    let Ok((state, build, mut dash, mut combo)) = players.single_mut() else {
        *left = 0.;
        return;
    };
    *left -= time.delta_secs();
    if state.equals(State::Dashing) {
        *left = DANCE;
    }
    if killed && *left > 0. && build.has(RunUpgrade::NeedleDance) {
        *left = DANCE;
        dash.refill(build.has(RunUpgrade::LooseSpring));
        combo.ambush();
    }
}

type Foe<'a> = (Entity, &'a Transform, &'a mut Health, &'a BodyContact);
type Foes<'w, 's> =
    Query<'w, 's, Foe<'static>, (With<Damageable>, Without<Player>)>;
type Him<'a> = (&'a Damage, &'a Level, &'a mut Revenge);

/// Lightning on everyone alive this close, one after the other from the inside out.
fn strike_around(
    center: Vec2,
    reach: f32,
    scale: f32,
    (basic, level, rage): (&Damage, &Level, &mut Revenge),
    foes: &mut Foes,
    lightning: &mut Lightning,
) {
    let damage = Damage::new((basic.amount as f32 * scale * rage.multiplier()).round() as u32);
    let mut near: Vec<_> = foes
        .iter_mut()
        .filter(|(.., health, _)| health.current > 0)
        .map(|foe| (foe.1.translation.xy().distance(center), foe))
        .filter(|(far, (.., contact))| *far <= reach + contact.radius())
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (n, (_, (entity, body, mut health, contact))) in near.into_iter().enumerate() {
        let way = (body.translation.xy() - center).normalize_or_zero();
        lightning.strike(
            (entity, body, &mut health, contact),
            (&damage, Some(basic), Some(level), Some(&mut *rage)),
            way,
            CLOUD_GAP * n as f32,
        );
    }
}

/// His first cut since he became smoke.
fn thundercloud(
    mut players: Query<
        (&Transform, &PlayerCombat, &mut SmokeForm, Him),
        (With<Player>, Added<AttackPhase>),
    >,
    mut foes: Foes,
    mut lightning: Lightning,
) {
    for (body, build, mut smoke, (basic, level, mut rage)) in &mut players {
        if smoke.discharge() && build.has(RunUpgrade::Thundercloud) {
            let center = body.translation.xy();
            let him = (basic, level, &mut *rage);
            strike_around(center, CLOUD_REACH, CLOUD, him, &mut foes, &mut lightning);
        }
    }
}

fn brew(
    landings: Query<(&CircularStrike, &ChildOf), (Added<CircularStrike>, Without<RelicBurst>)>,
    players: Query<(&Transform, &PlayerCombat), With<Player>>,
    mut commands: Commands,
) {
    for (flip, owner) in &landings {
        let owner = owner.parent();
        let Ok((body, build)) = players.get(owner) else {
            continue;
        };
        if build.has(RunUpgrade::EyeOfTheStorm) {
            commands.spawn((
                Storm {
                    owner,
                    reach: flip.0 * STORM_REACH,
                    left: STORM_SECONDS,
                    // The flip itself is the first strike.
                    next: STORM_AGAIN,
                },
                Transform::from_translation(body.translation),
            ));
        }
    }
}

fn storm(
    time: Res<Time>,
    mut storms: Query<(Entity, &Transform, &mut Storm)>,
    mut players: Query<Him, With<Player>>,
    mut foes: Foes,
    mut lightning: Lightning,
    mut commands: Commands,
    rng: Local<Rng>,
) {
    for (entity, place, mut storm) in &mut storms {
        storm.left -= time.delta_secs();
        storm.next -= time.delta_secs();
        let owner = players.get_mut(storm.owner);
        let (true, Ok((basic, level, mut rage))) = (storm.left > 0., owner) else {
            commands.entity(entity).try_despawn();
            continue;
        };
        if storm.next > 0. {
            continue;
        }
        storm.next += STORM_AGAIN;
        let center = place.translation.xy();
        let him = (basic, level, &mut *rage);
        strike_around(center, storm.reach, STORM, him, &mut foes, &mut lightning);
        // One more on the empty floor, so he sees where it still strikes.
        let way = Vec2::from_angle(rng.f32() * std::f32::consts::TAU);
        let at = center + way * storm.reach * (0.3 + 0.7 * rng.f32());
        lightning.flash(BoltStrike {
            at: at.extend(world_z::MAP),
            wait: 0.,
        });
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;
    use crate::helper::Shake;

    fn scene(powers: &[RunUpgrade], foes: [f32; 2]) -> (App, Entity, [Entity; 2]) {
        let mut app = App::new();
        app.init_resource::<Time>()
            .add_message::<BoltStrike>()
            .add_message::<EnemyKilledMessage>()
            .add_systems(Update, (thundercloud, brew, storm, needle_dance).chain());
        app.world_mut().spawn(Shake::default());
        let mut build = PlayerCombat::default();
        powers.iter().for_each(|&power| build.grant(power));
        let him = app
            .world_mut()
            .spawn((
                Player,
                State::Idle,
                Transform::default(),
                (SmokeForm::default(), build, Combo::default()),
                (Revenge::default(), Damage::new(20), Level::default()),
                Cooldown::new(650),
            ))
            .id();
        let foes = foes.map(|x| {
            app.world_mut()
                .spawn((
                    Damageable,
                    Transform::from_xyz(x, 0., 0.),
                    BodyContact::new(2., 5),
                    Health::new(100),
                ))
                .id()
        });
        (app, him, foes)
    }

    fn life(app: &App, foes: [Entity; 2]) -> [u32; 2] {
        foes.map(|foe| app.world().get::<Health>(foe).unwrap().current)
    }

    fn cut(app: &mut App, him: Entity) {
        app.world_mut().entity_mut(him).remove::<AttackPhase>();
        app.world_mut().entity_mut(him).insert(AttackPhase {
            timer: Timer::from_seconds(1., TimerMode::Once),
            recovery: 0.,
        });
        app.update();
    }

    #[test]
    fn only_the_first_cut_after_smoke_thunders() {
        let (mut app, him, foes) = scene(&[RunUpgrade::Thundercloud], [20., 90.]);
        cut(&mut app, him);
        assert_eq!(life(&app, foes), [100, 100]);
        app.world_mut().get_mut::<SmokeForm>(him).unwrap().start();
        cut(&mut app, him);
        assert_eq!(life(&app, foes), [70, 100]);
        cut(&mut app, him);
        assert_eq!(life(&app, foes), [70, 100]);
    }

    #[test]
    fn a_storm_strikes_where_he_landed_and_then_ends() {
        let (mut app, him, foes) = scene(&[RunUpgrade::EyeOfTheStorm], [20., 60.]);
        app.world_mut()
            .spawn((CircularStrike(25.), ChildOf(him)));
        app.update();
        // He walks away, it stays.
        app.world_mut().get_mut::<Transform>(him).unwrap().translation.x = 60.;
        for _ in 0..40 {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(100));
            app.update();
        }
        assert_eq!(life(&app, foes), [100 - 5 * 8, 100]);
        let mut storms = app.world_mut().query::<&Storm>();
        assert_eq!(storms.iter(app.world()).count(), 0);
    }

    #[test]
    fn a_kill_after_a_dash_gives_it_back() {
        for (wait, ready) in [(0.4, true), (1.5, false)] {
            let (mut app, him, foes) = scene(&[RunUpgrade::NeedleDance], [20., 60.]);
            app.world_mut().entity_mut(him).insert(State::Dashing);
            app.update();
            app.world_mut().entity_mut(him).insert(State::Idle);
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_secs_f32(wait));
            app.world_mut().write_message(EnemyKilledMessage(foes[0]));
            app.update();
            assert_eq!(app.world().get::<Cooldown>(him).unwrap().is_ready(), ready);
        }
    }
}
