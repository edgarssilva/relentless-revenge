use std::time::Duration;

use bevy::{
    animation::graph::AnimationNodeIndex,
    gltf::{Gltf, GltfAssetLabel, GltfMaterialName},
    light::NotShadowCaster,
    mesh::primitives::AnnulusMeshBuilder,
    prelude::*,
    world_serialization::WorldInstanceReady,
};

use crate::{
    animation::PoseStyle,
    attack::{AttackPhase, ChargePhase, CircularStrike, RecoverPhase},
    controller::Controlled,
    helper::Shake,
    layers::{local_z, world_z},
    movement::{direction::Direction, easing::EaseTo, iso_mul},
    rendering::{
        actor_material, toon_material, ActorOutline, PixelSnappedVisual, ToonMaterial, ToonRamp,
    },
    state::State,
    stats::{MovementSpeed, Revenge},
};

use super::{combat::StrikePattern, Player};

const IDLE_SPEED: f32 = 0.72;
const MODEL: &str = "models/player/dual_dagger_rogue.glb";

#[derive(Component, Default)]
pub(crate) struct PlayerVisual {
    playback: Option<Playback>,
    loop_time: f32,
}

struct Playback {
    animator: Entity,
    idle: AnimationNodeIndex,
    walk: AnimationNodeIndex,
    attacks: [AnimationNodeIndex; 4],
    dash: AnimationNodeIndex,
}

#[derive(Component)]
pub(crate) struct RogueAsset(Handle<Gltf>);

pub(super) fn spawn_visual(commands: &mut Commands, assets: &AssetServer, player: Entity) {
    let visual = commands
        .spawn((
            ChildOf(player),
            PixelSnappedVisual,
            PlayerVisual::default(),
            Transform::from_rotation(heading(iso_mul(Direction::SOUTH.vec()))),
            Visibility::default(),
        ))
        .id();

    // The existing player transform is centered 7.5 units above the floor
    // and maps the model's Y-up axis to world Z. Keep the snap pivot free
    // to move while placing the model's foot origin on the floor.
    commands
        .spawn((
            ChildOf(visual),
            RogueAsset(assets.load(MODEL)),
            WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(MODEL))),
            Transform::from_xyz(0.0, world_z::MAP - world_z::PLAYER, 0.0),
        ))
        .observe(setup_rogue);
}

fn setup_rogue(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    instances: Query<(&RogueAsset, &ChildOf)>,
    children: Query<&Children>,
    material_names: Query<&GltfMaterialName>,
    meshes: Query<(), With<Mesh3d>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
    gltfs: Res<Assets<Gltf>>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut animators: Query<&mut AnimationPlayer>,
    mut visuals: Query<&mut PlayerVisual>,
) {
    let Ok((asset, parent)) = instances.get(ready.entity) else {
        return;
    };
    let palette = [
        ("Charcoal", ToonRamp::Charcoal),
        ("Slate", ToonRamp::Slate),
        ("Ice", ToonRamp::Ice),
        ("Skin", ToonRamp::Skin),
        ("Ivory", ToonRamp::Ivory),
        ("Crimson", ToonRamp::Crimson),
        ("CrimsonEdge", ToonRamp::CrimsonEdge),
    ]
    .map(|(name, ramp)| {
        (
            name,
            materials.add(actor_material(ramp, ActorOutline::Player)),
        )
    });

    for entity in children.iter_descendants(ready.entity) {
        if meshes.contains(entity) {
            commands.entity(entity).insert(NotShadowCaster);
        }
        let Ok(name) = material_names.get(entity) else {
            continue;
        };
        if let Some((_, material)) = palette.iter().find(|(material, _)| *material == name.0) {
            commands
                .entity(entity)
                .remove::<MeshMaterial3d<StandardMaterial>>()
                .insert(MeshMaterial3d(material.clone()));
        }
    }

    let Some(gltf) = gltfs.get(&asset.0) else {
        return;
    };
    let names = ["Idle", "Walk", "Slash", "Return", "Cross", "Flip", "Dash"];
    let mut clips = Vec::new();
    for name in names {
        let Some(clip) = gltf.named_animations.get(name) else {
            warn!("Rogue model is missing its {name} clip");
            return;
        };
        clips.push(clip.clone());
    }
    let Some(animator) = children
        .iter_descendants(ready.entity)
        .find(|&entity| animators.contains(entity))
    else {
        warn!("Rogue model has no animation player");
        return;
    };
    let (Ok(mut animation), Ok(mut visual)) = (
        animators.get_mut(animator),
        visuals.get_mut(parent.parent()),
    ) else {
        return;
    };

    let (graph, nodes) = AnimationGraph::from_clips(clips);
    let mut transitions = AnimationTransitions::new();
    transitions
        .play(&mut animation, nodes[0], Duration::ZERO)
        .repeat()
        .set_speed(IDLE_SPEED);
    commands
        .entity(animator)
        .insert((AnimationGraphHandle(graphs.add(graph)), transitions));
    visual.playback = Some(Playback {
        animator,
        idle: nodes[0],
        walk: nodes[1],
        attacks: [nodes[2], nodes[3], nodes[4], nodes[5]],
        dash: nodes[6],
    });
}

fn heading(world: Vec2) -> Quat {
    // Blender -Y forward exports to glTF +Z, then the player's X rotation
    // brings it into the Z-up world plane.
    Quat::from_rotation_y(world.x.atan2(-world.y))
}

// Frame numbers in build_rogue.py at 60 Hz. The spin accelerates near
// the apex, so use shorter holds there to keep the direction readable.
const FLIP_WINDUP: &[f32] = &[
    1.2, 2.4, 4.8, 6.8, 8.5, 9.9, 11.2, 12.5, 13.9, 15.6, 17.6, 19.0, 20.0,
];

fn windup_fraction(style: PoseStyle, phase: &ChargePhase) -> f32 {
    let frames: &[f32] = if matches!(phase.step.pattern, StrikePattern::Flip { .. }) {
        FLIP_WINDUP
    } else {
        &[5.0, 10.0, 17.0, 20.0]
    };
    style.frame(phase.timer.fraction() * 20.0, frames) / 20.0
}

fn flight_progress(windup: f32) -> f32 {
    ((windup - 0.12) / 0.88).clamp(0.0, 1.0)
}

pub(crate) fn update_player_visual(
    style: Res<PoseStyle>,
    time: Res<Time>,
    players: Query<
        (
            &Direction,
            &State,
            &Controlled,
            Option<&MovementSpeed>,
            Option<&Revenge>,
            Option<&EaseTo>,
            Option<&ChargePhase>,
            Option<&AttackPhase>,
            Option<&RecoverPhase>,
        ),
        With<Player>,
    >,
    mut visuals: Query<(&ChildOf, &mut PlayerVisual, &mut Transform)>,
    mut animators: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    for (parent, mut visual, mut transform) in &mut visuals {
        let Ok((&direction, &state, controlled, speed, revenge, ease, charge, active, recover)) =
            players.get(parent.parent())
        else {
            continue;
        };
        let facing = if state == State::Dashing {
            ease.and_then(|e| (e.position - e.start?).try_normalize())
        } else {
            charge.map(|phase| phase.forward)
        };
        let rotation = heading(facing.unwrap_or_else(|| controlled.facing(direction)));
        if transform.rotation != rotation {
            transform.rotation = rotation;
        }
        let visual = &mut *visual;
        let Some(playback) = &visual.playback else {
            continue;
        };
        let Ok((mut animation, mut transitions)) = animators.get_mut(playback.animator) else {
            continue;
        };
        // The three thirds of each one-second attack match the gameplay phases.
        // Seek from their timers so buffering and speed changes cannot drift.
        let (clip, seek) = match state {
            State::Walking => (playback.walk, None),
            State::Dashing => {
                let t = ease.map_or(1.0, |e| (e.elapsed / e.duration).clamp(0.0, 1.0));
                let t = style.frame(t * 60.0, &[6., 11., 20., 27., 36., 41., 50., 53., 56.]) / 60.0;
                (playback.dash, Some(t))
            }
            State::Attacking(index) => {
                let t = if let Some(phase) = charge {
                    windup_fraction(*style, phase)
                } else if let Some(phase) = active {
                    1.0 + phase.timer.fraction()
                } else {
                    2.0 + recover.map_or(1.0, |phase| phase.timer.fraction())
                };
                let seek = if t >= 1.0 {
                    let keys: &[f32] = if index == 3 {
                        &[20., 24., 34., 40., 42., 54., 58.]
                    } else {
                        super::combat::DAGGER_POSES
                    };
                    style.frame(t * 20.0, keys) / 60.0
                } else {
                    t / 3.0
                };
                (playback.attacks[index as usize], Some(seek))
            }
            _ => (playback.idle, None),
        };
        let stepped = *style == PoseStyle::Stepped;
        if transitions.get_main_animation() != Some(clip) {
            visual.loop_time = 0.0;
            let fade = if stepped {
                0
            } else if seek.is_some() {
                25
            } else {
                85
            };
            let playing = transitions.play(&mut animation, clip, Duration::from_millis(fade));
            if seek.is_none() {
                playing.repeat();
            }
        }
        let playing = animation.animation_mut(clip).unwrap();
        if let Some(t) = seek {
            playing.set_speed(0.0).set_seek_time(t);
            continue;
        }
        // Keep a continuous clock even between drawings and across F7 toggles.
        let (rate, duration, drawings) = if clip == playback.walk {
            let pace = speed.map_or(1.0, |s| s.speed as f32 / 36.0)
                * revenge.map_or(1.0, Revenge::multiplier);
            ((0.85 * pace.sqrt()).clamp(0.55, 1.25), 0.6, 8.0)
        } else {
            (IDLE_SPEED, 2.0, 20.0)
        };
        if stepped {
            if playing.speed() != 0.0 {
                visual.loop_time = playing.seek_time();
            }
            playing
                .set_speed(0.0)
                .set_seek_time(style.sample(visual.loop_time, drawings / duration));
            visual.loop_time = (visual.loop_time + time.delta_secs() * rate) % duration;
        } else {
            if playing.speed() == 0.0 {
                playing.set_seek_time(visual.loop_time);
            }
            playing.set_speed(rate);
        }
    }
}

pub(crate) fn update_player_attack_pose(
    style: Res<PoseStyle>,
    players: Query<Option<&ChargePhase>, With<Player>>,
    pivots: Query<&ChildOf, With<PlayerVisual>>,
    mut models: Query<(&ChildOf, &mut Transform), With<RogueAsset>>,
) {
    for (parent, mut transform) in &mut models {
        let Ok(pivot) = pivots.get(parent.parent()) else {
            continue;
        };
        let Ok(windup) = players.get(pivot.parent()) else {
            continue;
        };
        let mut pose = Transform::from_xyz(0.0, world_z::MAP - world_z::PLAYER, 0.0);
        // Spin around the torso, banking the blade plane sideways in flight.
        // Leave the floor at frame 2.4 and plant at the circular hit (frame 20).
        if let Some(phase) = windup.filter(|p| matches!(p.step.pattern, StrikePattern::Flip { .. }))
        {
            use std::f32::consts::TAU;
            // Keep the torso on a continuous arc while the skeleton and bank
            // share the same held frame. The hit still lands at frame 20.
            let travel = flight_progress(phase.timer.fraction());
            let flip = flight_progress(windup_fraction(*style, phase));
            let torso = Vec3::Y * 6.0;
            let turn = flip - 0.10 * (TAU * flip).sin();
            // Hold the torso nearly horizontal through the middle of one turn.
            let lean = (flip.min(1.0 - flip) / 0.36).clamp(0.0, 1.0);
            let bank = 78.0_f32.to_radians() * lean * lean * (3.0 - 2.0 * lean);
            pose.rotation = Quat::from_rotation_z(bank) * Quat::from_rotation_y(-TAU * turn);
            pose.translation += torso - pose.rotation * torso;
            pose.translation.y += 18.0 * 4.0 * travel * (1.0 - travel);
        }
        transform.set_if_neq(pose);
    }
}

pub(crate) fn spawn_flip_rings(
    strikes: Query<(Entity, &CircularStrike), Added<CircularStrike>>,
    mut camera_shake: Query<&mut Shake>,
    mut kit: Local<Option<(Handle<Mesh>, Handle<ToonMaterial>)>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
    mut commands: Commands,
) {
    for (strike, radius) in &strikes {
        if let Ok(mut shake) = camera_shake.single_mut() {
            shake.land_flip();
        }
        let (mesh, material) = kit.get_or_insert_with(|| {
            (
                meshes.add(AnnulusMeshBuilder::new(0.82, 1.0, 48)),
                materials.add(toon_material(ToonRamp::Ice)),
            )
        });
        let floor = world_z::MAP - world_z::PLAYER - local_z::PLAYER_MELEE_ATTACK;
        commands.spawn((
            ChildOf(strike),
            Transform::from_xyz(0.0, 0.0, floor + 4.0),
            crate::rendering::lights::PixelLight {
                color: Vec3::new(0.18, 0.52, 1.0),
                radius: radius.0,
                intensity: 1.0,
            },
        ));
        commands.spawn((
            ChildOf(strike),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(0.0, 0.0, floor + 0.6).with_scale(Vec3::splat(radius.0)),
        ));
    }
}

#[cfg(test)]
mod tests {
    use bevy::{
        input::{
            keyboard::{Key, KeyboardInput},
            ButtonState, InputPlugin,
        },
        time::TimeUpdateStrategy,
    };
    use leafwing_input_manager::prelude::InputManagerPlugin;

    use super::*;
    use crate::{controller::move_player, player::PlayerActions};

    #[test]
    fn flip_landing_shakes_once_even_on_a_miss_and_damage_adds_to_it() {
        let mut app = App::new();
        app.init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<ToonMaterial>>()
            .add_systems(Update, spawn_flip_rings);
        let camera = app.world_mut().spawn(Shake::default()).id();
        app.world_mut().spawn(CircularStrike(25.0));
        app.update();
        let kick = app.world().get::<Shake>(camera).unwrap().offset().length();
        assert!(kick > 0.0);
        app.update();
        let mut shake = app.world_mut().get_mut::<Shake>(camera).unwrap();
        assert_eq!(shake.offset().length(), kick);
        shake.add_damage(42, 6);
        assert!(shake.offset().length() > kick);
    }

    fn spawn_test_visual(app: &mut App, player: Entity) -> (Entity, Entity) {
        let animator = app
            .world_mut()
            .spawn((AnimationPlayer::default(), AnimationTransitions::new()))
            .id();
        let idle = AnimationNodeIndex::new(1);
        let walk = AnimationNodeIndex::new(2);
        let visual = app
            .world_mut()
            .spawn((
                ChildOf(player),
                PlayerVisual {
                    loop_time: 0.0,
                    playback: Some(Playback {
                        animator,
                        idle,
                        walk,
                        attacks: [3, 4, 5, 6].map(AnimationNodeIndex::new),
                        dash: AnimationNodeIndex::new(7),
                    }),
                },
                Transform::default(),
            ))
            .id();

        (animator, visual)
    }

    #[test]
    fn stepped_walk_holds_then_advances_and_resumes_smoothly() {
        let mut app = App::new();
        app.init_resource::<PoseStyle>()
            .init_resource::<Time>()
            .add_systems(Update, update_player_visual);
        app.world_mut()
            .resource_mut::<Time>()
            .advance_by(Duration::from_millis(32));
        let player = app
            .world_mut()
            .spawn((
                Player,
                Direction::SOUTH,
                Controlled::default(),
                State::Walking,
            ))
            .id();
        let (animator, _) = spawn_test_visual(&mut app, player);
        let sample = |app: &mut App| {
            app.update();
            let clip = app
                .world()
                .get::<AnimationPlayer>(animator)
                .unwrap()
                .animation(AnimationNodeIndex::new(2))
                .unwrap();
            (clip.seek_time(), clip.speed())
        };
        for _ in 0..3 {
            assert_eq!(sample(&mut app), (0.0, 0.0));
        }
        assert_eq!(sample(&mut app), (0.075, 0.0));
        app.insert_resource(PoseStyle::Smooth);
        let (seek, speed) = sample(&mut app);
        assert!((seek - 0.032 * 4.0 * 0.85).abs() < 1e-5);
        assert_eq!(speed, 0.85);
    }

    #[test]
    fn actions_sample_the_combo_and_dash_timers() {
        let mut app = App::new();
        app.insert_resource(PoseStyle::Smooth)
            .init_resource::<Time>()
            .add_systems(Update, update_player_visual);
        let mut timer = Timer::from_seconds(0.16, TimerMode::Once);
        timer.tick(Duration::from_millis(80));
        let player = app
            .world_mut()
            .spawn((
                Player,
                Direction::SOUTH,
                Controlled::default(),
                AttackPhase {
                    timer,
                    recovery: 0.08,
                },
            ))
            .id();
        let (animator, _) = spawn_test_visual(&mut app, player);
        let check = |app: &App, node, time: f32| {
            let clip = AnimationNodeIndex::new(node);
            let world = app.world();
            assert_eq!(
                world
                    .get::<AnimationTransitions>(animator)
                    .unwrap()
                    .get_main_animation(),
                Some(clip)
            );
            let action = world
                .get::<AnimationPlayer>(animator)
                .unwrap()
                .animation(clip)
                .unwrap();
            assert!((action.seek_time() - time).abs() < 1e-5);
            assert_eq!(action.speed(), 0.0);
        };
        for index in 0..4 {
            app.world_mut()
                .entity_mut(player)
                .insert(State::Attacking(index));
            app.update();
            check(&app, 3 + index as usize, 0.5);
        }
        app.insert_resource(PoseStyle::Stepped);
        app.world_mut()
            .entity_mut(player)
            .insert(State::Attacking(0));
        for (ms, frame) in [(0, 20.), (15, 20.), (30, 23.), (80, 28.), (140, 31.)] {
            app.world_mut()
                .get_mut::<AttackPhase>(player)
                .unwrap()
                .timer
                .set_elapsed(Duration::from_millis(ms));
            app.update();
            check(&app, 3, frame / 60.);
        }
        app.insert_resource(PoseStyle::Smooth);
        let mut dash = EaseTo::new(
            Vec2::X,
            crate::movement::easing::EaseFunction::EaseOutQuad,
            0.4,
        );
        dash.elapsed = 0.1;
        app.world_mut()
            .entity_mut(player)
            .remove::<AttackPhase>()
            .insert((State::Dashing, dash));
        app.update();
        check(&app, 7, 0.25);
        app.insert_resource(PoseStyle::Stepped);
        app.update();
        check(&app, 7, 11. / 60.);
    }

    #[test]
    fn finisher_banks_sideways_spins_forward_and_lands_upright() {
        use crate::player::combat::{PlayerCombat, RunUpgrade};

        let mut app = App::new();
        app.insert_resource(PoseStyle::Smooth)
            .add_systems(Update, update_player_attack_pose);

        let mut combat = PlayerCombat::default();
        combat.grant(RunUpgrade::FlipFinisher);
        let step = combat.steps()[3];
        let mut timer = Timer::from_seconds(step.windup, TimerMode::Once);
        timer.set_elapsed(Duration::from_secs_f32(step.windup * 0.56));
        let player = app
            .world_mut()
            .spawn((
                Player,
                ChargePhase {
                    timer,
                    step,
                    forward: Vec2::X,
                },
            ))
            .id();
        let visual = app
            .world_mut()
            .spawn((ChildOf(player), PlayerVisual::default()))
            .id();
        let model = app
            .world_mut()
            .spawn((
                ChildOf(visual),
                RogueAsset(Handle::default()),
                Transform::default(),
            ))
            .id();

        app.update();

        let pose = app.world().get::<Transform>(model).unwrap();
        let up = pose.rotation * Vec3::Y;
        assert!(up.x < 0.0);
        assert!((up.y.acos().to_degrees() - 78.0).abs() < 0.01);
        assert!((pose.rotation * Vec3::Z).abs_diff_eq(Vec3::NEG_Z, 1e-5));
        assert!(pose.translation.y > world_z::MAP - world_z::PLAYER + 18.0);
        for fraction in [0.34, 0.78, 1.0] {
            app.world_mut()
                .get_mut::<ChargePhase>(player)
                .unwrap()
                .timer
                .set_elapsed(Duration::from_secs_f32(step.windup * fraction));
            app.update();
            let pose = app.world().get::<Transform>(model).unwrap();
            if fraction < 1.0 {
                let forward = pose.rotation * Vec3::Z;
                assert!(forward.y.abs() > 0.65);
                // Face down on ascent and up on descent for a forward roll.
                assert_eq!(forward.y < 0.0, fraction < 0.56);
            } else {
                assert!(pose.rotation.angle_between(Quat::IDENTITY) < 1e-5);
                assert!((pose.translation.y - (world_z::MAP - world_z::PLAYER)).abs() < 1e-4);
            }
        }
    }

    #[test]
    fn stepped_flip_holds_the_pose_but_keeps_the_torso_on_its_arc() {
        use crate::player::combat::{PlayerCombat, RunUpgrade};

        let mut combat = PlayerCombat::default();
        combat.grant(RunUpgrade::FlipFinisher);
        let step = combat.steps()[3];
        let mut app = App::new();
        app.init_resource::<PoseStyle>()
            .init_resource::<Time>()
            .add_systems(Update, (update_player_visual, update_player_attack_pose));
        let player = app
            .world_mut()
            .spawn((
                Player,
                Direction::SOUTH,
                Controlled::default(),
                State::Attacking(3),
                ChargePhase {
                    timer: Timer::from_seconds(step.windup, TimerMode::Once),
                    step,
                    forward: Vec2::X,
                },
            ))
            .id();
        let (animator, visual) = spawn_test_visual(&mut app, player);
        let model = app
            .world_mut()
            .spawn((
                ChildOf(visual),
                RogueAsset(Handle::default()),
                Transform::default(),
            ))
            .id();
        let mut last_rotation = Quat::IDENTITY;
        let mut last_seek = 0.0;
        let mut held_in_flight = false;
        for ms in (0..=480).step_by(4) {
            app.world_mut()
                .get_mut::<ChargePhase>(player)
                .unwrap()
                .timer
                .set_elapsed(Duration::from_millis(ms));
            app.update();
            let pose = app.world().get::<Transform>(model).unwrap();
            let seek = app
                .world()
                .get::<AnimationPlayer>(animator)
                .unwrap()
                .animation(AnimationNodeIndex::new(6))
                .unwrap()
                .seek_time();
            let torso = pose.transform_point(Vec3::Y * 6.0);
            let t = flight_progress(ms as f32 / 480.0);
            let expected = world_z::MAP - world_z::PLAYER + 6.0 + 72.0 * t * (1.0 - t);
            assert!((torso.y - expected).abs() < 0.001);
            assert!(last_rotation.angle_between(pose.rotation).to_degrees() < 48.0);
            if t > 0.1 && t < 0.9 && seek == last_seek {
                assert_eq!(last_rotation, pose.rotation);
                held_in_flight = true;
            }
            last_rotation = pose.rotation;
            last_seek = seek;
        }
        assert!(held_in_flight);
        assert!(last_rotation.angle_between(Quat::IDENTITY) < 1e-5);
        assert!((last_seek - 1.0 / 3.0).abs() < 1e-5);
    }

    #[test]
    fn movement_input_turns_the_model_and_switches_to_the_walk_clip() {
        let mut app = App::new();
        app.insert_resource(PoseStyle::Smooth)
            .add_plugins((
                MinimalPlugins,
                InputPlugin,
                InputManagerPlugin::<PlayerActions>::default(),
            ))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                16,
            )))
            .add_systems(Update, (move_player, update_player_visual).chain());

        let player_rotation = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
        let player = app
            .world_mut()
            .spawn((
                Player,
                Direction::SOUTH,
                State::Idle,
                Transform::from_rotation(player_rotation),
                crate::controller::Controlled::default(),
                MovementSpeed::new(50),
                crate::player::default_keybindings(),
            ))
            .id();
        let (animator, visual) = spawn_test_visual(&mut app, player);
        let idle = AnimationNodeIndex::new(1);
        let walk = AnimationNodeIndex::new(2);
        app.update();
        let active_clip = |app: &App| {
            app.world()
                .get::<AnimationTransitions>(animator)
                .unwrap()
                .get_main_animation()
        };
        assert_eq!(active_clip(&app), Some(idle));

        for (button, expected) in [(ButtonState::Pressed, walk), (ButtonState::Released, idle)] {
            app.world_mut().write_message(KeyboardInput {
                key_code: KeyCode::KeyW,
                logical_key: Key::Character("w".into()),
                text: None,
                state: button,
                repeat: false,
                window: Entity::PLACEHOLDER,
            });
            app.update();
            assert_eq!(active_clip(&app), Some(expected));
            let speed = app
                .world()
                .get::<AnimationPlayer>(animator)
                .unwrap()
                .animation(expected)
                .unwrap()
                .speed();
            if expected == walk {
                assert!((speed - 0.85 * (50.0_f32 / 36.0).sqrt()).abs() < 1e-5);
            } else {
                assert_eq!(speed, IDLE_SPEED);
            }

            let rotation = app.world().get::<Transform>(visual).unwrap().rotation;
            let world_forward = player_rotation * rotation * Vec3::Z;
            assert!(world_forward.abs_diff_eq(iso_mul(Vec2::Y).normalize().extend(0.0), 1e-5));
        }
    }
}
