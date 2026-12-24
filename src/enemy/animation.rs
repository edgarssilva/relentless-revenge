use std::f32::consts::TAU;

use bevy::{mesh::morph::MorphWeights, prelude::*};

use super::{gargoyle::Gargoyle, Enemy, EyeAttack, Knockup, MawState};
use crate::{animation::PoseStyle, movement::easing::EaseTo};

#[derive(PartialEq)]
struct PoseSample {
    time: f32,
    attack_phase: Option<std::mem::Discriminant<MawState>>,
    moving: bool,
}

#[derive(Component)]
pub(super) struct Motion {
    owner: Entity,
    last_position: Vec2,
    phase: f32,
    stride: f32,
    attack: (f32, f32),
    last_sample: Option<PoseSample>,
}

impl Motion {
    pub fn new(owner: Entity, position: Vec2) -> Self {
        Self {
            owner,
            last_position: position,
            phase: (position.x + position.y * 0.37).rem_euclid(TAU),
            stride: 0.0,
            attack: (0.0, 0.0),
            last_sample: None,
        }
    }
}

// Shape key order matches animate() in assets/models/enemies/build_enemies.py.
// Only the visual mesh deforms. Movement and collisions stay on the owner.
pub(super) fn animate(
    style: Res<PoseStyle>,
    time: Res<Time>,
    enemies: Query<
        (
            &Transform,
            Option<&MawState>,
            Option<&EyeAttack>,
            Option<&Gargoyle>,
            Option<&super::Ability>,
            Has<Knockup>,
            Has<EaseTo>,
        ),
        With<Enemy>,
    >,
    mut models: Query<(&mut Motion, &mut MorphWeights)>,
) {
    for (mut motion, mut morphs) in &mut models {
        let Ok((transform, maw, eye, gargoyle, ability, airborne, pushed)) = enemies.get(motion.owner)
        else {
            continue;
        };
        let now = time.elapsed_secs();
        if let Some(gargoyle) = gargoyle {
            morphs.weights_mut().copy_from_slice(&gargoyle.pose(*style));
            continue;
        }
        if let Some(eye) = eye {
            // Six poses per beat keep both wing extremes visible.
            let beat = (style.sample(now, PoseStyle::WING_FPS) * TAU * 3.0 + motion.phase).sin();
            morphs.weights_mut().copy_from_slice(&[
                beat.max(0.0),
                (-beat).max(0.0),
                eye.charge(*style),
            ]);
            continue;
        }

        let position = transform.translation.xy();
        let distance = motion.last_position.distance(position);
        motion.last_position = position;
        let walking = !airborne && !pushed && matches!(maw, None | Some(MawState::Pursuit));
        let moving = walking && distance > 0.001;
        if moving {
            motion.phase = (motion.phase + distance * TAU / 10.0) % TAU;
            motion.stride = (motion.stride + time.delta_secs() * 12.0).min(1.0);
        } else {
            motion.stride = (motion.stride - time.delta_secs() * 10.0).max(0.0);
        }
        // Integrate recovery every tick, including held frames. An interrupted
        // windup must relax from the crouch without opening the jaws.
        motion.attack = maw.map_or((0.0, 0.0), |state| {
            state.attack_pose(motion.attack, time.delta_secs())
        });
        let fps = if !walking {
            PoseStyle::ATTACK_FPS
        } else if moving {
            PoseStyle::DEFAULT_FPS
        } else {
            PoseStyle::IDLE_FPS
        };
        let sample = PoseSample {
            time: style.sample(now, fps),
            attack_phase: maw.map(std::mem::discriminant),
            moving,
        };
        if let Some(ability) = ability {
            morphs.weights_mut()[3] = ability.crouch();
        }
        if *style == PoseStyle::Stepped && motion.last_sample.as_ref() == Some(&sample) {
            continue;
        }
        motion.last_sample = Some(sample);
        let weights = morphs.weights_mut();
        let (windup, bite) = motion.attack;
        let free = 1.0 - windup - bite;
        let breath = 0.5 + 0.5 * (now * 4.0 + motion.phase).sin();
        let step = motion.phase.sin() * motion.stride * free;
        weights[0] = breath * (1.0 - motion.stride) * free;
        weights[1] = step.max(0.0);
        weights[2] = (-step).max(0.0);
        if maw.is_some() {
            weights[3] = windup;
            weights[4] = bite;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn held_crouch_updates_immediately_on_lunge() {
        let mut app = App::new();
        app.init_resource::<PoseStyle>()
            .init_resource::<Time>()
            .add_systems(Update, animate);
        let owner = app.world_mut().spawn((Enemy, Transform::default())).id();
        let model = app
            .world_mut()
            .spawn((
                Motion::new(owner, Vec2::ZERO),
                MorphWeights::new(vec![0.0; 5], None).unwrap(),
            ))
            .id();
        let sample = |app: &mut App, state| {
            app.world_mut().entity_mut(owner).insert(state);
            app.update();
            let weights = app.world().get::<MorphWeights>(model).unwrap().weights();
            (weights[3], weights[4])
        };
        let crouch = |remaining| MawState::Windup {
            remaining,
            direction: Vec2::X,
        };
        let first = sample(&mut app, crouch(0.3));
        assert!(first.0 > 0.0);
        assert_eq!(sample(&mut app, crouch(0.29)), first);
        app.insert_resource(PoseStyle::Smooth);
        assert_ne!(sample(&mut app, crouch(0.28)), first);
        app.insert_resource(PoseStyle::Stepped);
        let bite = sample(
            &mut app,
            MawState::Lunge {
                remaining: 0.15,
                direction: Vec2::X,
                hit: false,
            },
        );
        assert_eq!(bite, (0.0, 1.0));
    }
}
