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
        actor_material, cape::Joint, dagger_material, repaint::HeroPaint, toon_material, ActorOutline, PixelSnappedVisual,
        ToonMaterial, ToonRamp,
    },
    state::State,
    stats::{Blade, MovementSpeed, Revenge},
};

use super::{combat::StrikePattern, hood::Headwear, Player};

const IDLE_SPEED: f32 = 0.72;
const MODEL: &str = "models/player/hero.glb";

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
    channel: AnimationNodeIndex,
}

/// The hand the portal pulls its lightning from. Only the blue blade makes lightning.
#[derive(Component)]
pub(crate) struct ChannelHand;

/// Sits on his left eye, for the glow.
#[derive(Component)]
pub(crate) struct PlayerHead;

#[derive(Component)]
pub(crate) struct HeroAsset(Handle<Gltf>);

pub(super) fn spawn_visual(commands: &mut Commands, assets: &AssetServer, player: Entity) {
    let visual = commands
        .spawn((
            ChildOf(player),
            PixelSnappedVisual,
            PlayerVisual::default(),
            Transform::from_rotation(heading(iso_mul(Direction::South.vec()))),
            Visibility::default(),
        ))
        .id();

    // The existing player transform is centered 7.5 units above the floor
    // and maps the model's Y-up axis to world Z. Keep the snap pivot free
    // to move while placing the model's foot origin on the floor.
    commands
        .spawn((
            ChildOf(visual),
            HeroAsset(assets.load(MODEL)),
            WorldAssetRoot(assets.load(GltfAssetLabel::Scene(0).from_asset(MODEL))),
            Transform::from_xyz(0.0, world_z::MAP - world_z::PLAYER, 0.0),
        ))
        .observe(setup_hero);
}

fn setup_hero(
    ready: On<WorldInstanceReady>,
    mut commands: Commands,
    instances: Query<(&HeroAsset, &ChildOf)>,
    children: Query<&Children>,
    material_names: Query<&GltfMaterialName>,
    names: Query<&Name>,
    meshes: Query<(), With<Mesh3d>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
    gltfs: Res<Assets<Gltf>>,
    paint: Res<HeroPaint>,
    mut graphs: ResMut<Assets<AnimationGraph>>,
    mut animators: Query<&mut AnimationPlayer>,
    mut visuals: Query<&mut PlayerVisual>,
) {
    let Ok((asset, parent)) = instances.get(ready.entity) else {
        return;
    };
    let Some(gltf) = gltfs.get(&asset.0) else {
        return;
    };
    // One material for him and one for each blade. Their colors come from colors.yaml.
    let mut paints = Vec::new();
    let mut blades = Vec::new();
    for name in gltf.named_materials.keys() {
        let (mut material, picture, blade) = match name.as_ref() {
            "Hero" => (actor_material(ToonRamp::Charcoal, ActorOutline::Player), &paint.body, None),
            "Red blade" => (dagger_material(true), &paint.red, Some(Blade::Red)),
            "Blue blade" => (dagger_material(false), &paint.blue, Some(Blade::Blue)),
            _ => continue,
        };
        material.base.base_color_texture = Some(picture.clone());
        let material = materials.add(material);
        if let Some(blade) = blade {
            blades.push((name.as_ref(), blade, material.clone()));
        }
        paints.push((name.as_ref(), material));
    }

    for entity in children.iter_descendants(ready.entity) {
        if meshes.contains(entity) {
            commands.entity(entity).insert(NotShadowCaster);
        } else if let Ok(name) = names.get(entity) {
            // The nodes come from build_hero.py. A blade turns around its own grip.
            let name = name.as_str();
            if let Some((_, blade, material)) = blades.iter().find(|(node, ..)| *node == name) {
                commands.entity(entity).insert((
                    crate::rendering::blades::Blade::default(),
                    crate::rendering::daggers::Dagger::new(*blade, material.clone()),
                ));
                if *blade == Blade::Blue {
                    commands.entity(entity).insert(ChannelHand);
                }
            }
            if let Some(joint) = Joint::called(name) {
                commands.entity(entity).insert(joint);
            }
            if let Some(part) = Headwear::called(name) {
                commands.entity(entity).insert((part, part.shown(0)));
            }
            if name == "Eye" {
                commands.entity(entity).insert(PlayerHead);
            }
        }
        let Ok(name) = material_names.get(entity) else {
            continue;
        };
        if let Some((_, material)) = paints.iter().find(|(paint, _)| *paint == name.0) {
            commands
                .entity(entity)
                .remove::<MeshMaterial3d<StandardMaterial>>()
                .insert((
                    MeshMaterial3d(material.clone()),
                    crate::rendering::feedback::Skin(material.clone()),
                ));
        }
    }

    let names = ["Idle", "Walk", "Slash", "Return", "Cross", "Flip", "Dash", "Channel"];
    let mut clips = Vec::new();
    for name in names {
        let Some(clip) = gltf.named_animations.get(name) else {
            warn!("The hero is missing his {name} clip");
            return;
        };
        clips.push(clip.clone());
    }
    let Some(animator) = children
        .iter_descendants(ready.entity)
        .find(|&entity| animators.contains(entity))
    else {
        warn!("The hero has no animation player");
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
        channel: nodes[7],
    });
}

fn heading(world: Vec2) -> Quat {
    // Blender -Y forward exports to glTF +Z, then the player's X rotation
    // brings it into the Z-up world plane.
    Quat::from_rotation_y(world.x.atan2(-world.y))
}

// Frame numbers of the clips in hero.blend at 60 Hz. The spin accelerates near
// the apex, so use shorter holds there to keep the direction readable.
const FLIP_WINDUP: &[f32] = &[
    1.2, 2.4, 4.8, 6.8, 8.5, 9.9, 11.2, 12.5, 13.9, 15.6, 17.6, 19.0, 20.0,
];

const CHANNEL_KEYS: &[f32] = &[
    0., 2., 4., 7., 10., 13., 16., 22., 28., 32., 34., 35., 37., 39., 40., 41., 42.,
];

impl PlayerVisual {
    pub(crate) fn dive(
        &self,
        model: &mut Transform,
        animators: &mut Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
        frame: f32,
        channeling: bool,
    ) {
        let Some(playback) = &self.playback else {
            return;
        };
        let Ok((mut animation, mut transitions)) = animators.get_mut(playback.animator) else {
            return;
        };
        let clip = if channeling { playback.channel } else { playback.attacks[3] };
        if transitions.get_main_animation() != Some(clip) {
            transitions.play(&mut animation, clip, Duration::ZERO);
        }
        let keys: &[f32] = if channeling {
            CHANNEL_KEYS
        } else {
            &[24., 27., 30., 34., 36., 38., 40., 42., 44., 46., 48., 50., 52., 54., 56., 58., 59.]
        };
        let held = PoseStyle::Stepped.frame(frame, keys);
        animation
            .animation_mut(clip)
            .unwrap()
            .set_speed(0.)
            .set_seek_time(held / 60.);
        *model = Transform::from_translation(Vec3::Y * (world_z::MAP - world_z::PLAYER));
    }
}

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
    portal: Option<Res<crate::map::walkable::PortalProgress>>,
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
        let rotation = heading(facing.unwrap_or_else(|| controlled.looking(direction)));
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
        let hold = portal.as_ref().map_or(0., |p| p.fraction());
        let (clip, seek) = match state {
            State::Idle | State::Walking if hold > 0. => {
                let frame = PoseStyle::Stepped.frame(32. * hold, CHANNEL_KEYS);
                (playback.channel, Some(frame / 60.))
            }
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
            ((0.95 * pace.sqrt()).clamp(0.55, 1.25), 0.6, 8.0)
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
    mut models: Query<(&ChildOf, &mut Transform), With<HeroAsset>>,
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
    strikes: Query<(Entity, &CircularStrike, Has<crate::attack::RelicBurst>, Option<&ChildOf>), Added<CircularStrike>>,
    owners: Query<(&Revenge, &Transform)>,
    mut bolts: Option<ResMut<Messages<super::dash::BoltStrike>>>,
    time: Option<Res<Time>>,
    mut rings: Option<ResMut<Assets<crate::rendering::flip_ring::BrushRing>>>,
    mut camera_shake: Query<&mut Shake>,
    mut kit: Local<Option<(Handle<Mesh>, Handle<Mesh>, Handle<ToonMaterial>, Handle<ToonMaterial>)>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
    mut commands: Commands,
) {
    for (strike, radius, burst, owner) in &strikes {
        if !burst {
            if let Ok(mut shake) = camera_shake.single_mut() {
                shake.land_flip();
            }
            // One bolt comes down with him.
            let him = owner.and_then(|owner| owners.get(owner.parent()).ok());
            if let (Some((_, him)), Some(bolts)) = (him, &mut bolts) {
                bolts.write(super::dash::BoltStrike {
                    at: him.translation + Vec3::Z * (world_z::MAP - world_z::PLAYER),
                    wait: 0.,
                });
            }
        }
        let (mesh, brush, ice, amber) = kit.get_or_insert_with(|| {
            (
                meshes.add(AnnulusMeshBuilder::new(0.82, 1.0, 48)),
                meshes.add(Rectangle::new(2.0, 2.0)),
                materials.add(toon_material(ToonRamp::Ice)),
                materials.add(toon_material(ToonRamp::Amber)),
            )
        });
        let material = if burst { amber } else { ice };
        let power = owner.is_some_and(|o| owners.get(o.parent()).is_ok_and(|(rage, _)| rage.active));
        let floor = world_z::MAP - world_z::PLAYER - local_z::PLAYER_MELEE_ATTACK;
        let mark = floor + world_z::GROUND_MARK - world_z::MAP;
        commands.spawn((
            ChildOf(strike),
            Transform::from_xyz(0.0, 0.0, floor + 4.0),
            crate::rendering::lights::PixelLight {
                color: if burst {
                    |c| c.lights.relic_burst
                } else if power {
                    |c| c.both_blades.flash
                } else {
                    |c| c.blue_blade.flash
                },
                toward: None,
                radius: radius.0,
                intensity: if burst { 1.0 } else { 0.6 },
            },
        ));
        if let (false, Some(rings), Some(time)) = (burst, rings.as_mut(), time.as_ref()) {
            let ring = Vec4::new(time.elapsed_secs_wrapped(), 0.18, power as u32 as f32, (strike.index_u32() % 97) as f32);
            commands.spawn((
                ChildOf(strike),
                Mesh3d(brush.clone()),
                MeshMaterial3d(rings.add(crate::rendering::flip_ring::BrushRing { ring })),
                Transform::from_xyz(0.0, 0.0, mark).with_scale(Vec3::splat(radius.0)),
            ));
            continue;
        }
        commands.spawn((
            ChildOf(strike),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(0.0, 0.0, mark).with_scale(Vec3::splat(radius.0)),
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
                        channel: AnimationNodeIndex::new(8),
                    }),
                },
                Transform::default(),
            ))
            .id();

        (animator, visual)
    }

    #[test]
    fn descent_stays_upright_and_braces_at_contact() {
        let mut app = App::new();
        app.init_resource::<Time>().add_systems(
            Update,
            |clock: Res<Time>,
             visuals: Query<&PlayerVisual>,
             mut models: Query<&mut Transform, With<HeroAsset>>,
             mut animators: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>| {
                visuals.single().unwrap().dive(
                    &mut models.single_mut().unwrap(),
                    &mut animators,
                    clock.elapsed_secs() * 20.,
                    clock.elapsed_secs() < 1.,
                );
            },
        );
        let player = app.world_mut().spawn(Player).id();
        let (animator, _) = spawn_test_visual(&mut app, player);
        let model = app
            .world_mut()
            .spawn((HeroAsset(default()), Transform::default()))
            .id();
        let sample = |app: &mut App, millis| {
            app.world_mut()
                .resource_mut::<Time>()
                .advance_by(Duration::from_millis(millis));
            app.update();
            *app.world().get::<Transform>(model).unwrap()
        };
        let start = sample(&mut app, 0);
        let mid = sample(&mut app, 720);
        let channel = app
            .world()
            .get::<AnimationPlayer>(animator)
            .unwrap()
            .animation(AnimationNodeIndex::new(8))
            .unwrap();
        assert_eq!(channel.seek_time(), 13. / 60.);
        assert_eq!(mid.rotation, Quat::IDENTITY);
        assert_eq!(mid.translation, start.translation);
        let landed = sample(&mut app, 480);
        assert!(landed.translation.abs_diff_eq(start.translation, 1e-4));
        let clip = app
            .world()
            .get::<AnimationPlayer>(animator)
            .unwrap()
            .animation(AnimationNodeIndex::new(6))
            .unwrap();
        assert_eq!(clip.seek_time(), 24. / 60.);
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
                Direction::South,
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
        assert!((seek - 0.032 * 4.0 * 0.95).abs() < 1e-5);
        assert_eq!(speed, 0.95);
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
                Direction::South,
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
            EaseFunction::QuadraticOut,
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
                HeroAsset(Handle::default()),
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
                Direction::South,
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
                HeroAsset(Handle::default()),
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
                Direction::South,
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
                assert!((speed - 0.95 * (50.0_f32 / 36.0).sqrt()).abs() < 1e-5);
            } else {
                assert_eq!(speed, IDLE_SPEED);
            }

            let rotation = app.world().get::<Transform>(visual).unwrap().rotation;
            let world_forward = player_rotation * rotation * Vec3::Z;
            assert!(world_forward.abs_diff_eq(iso_mul(Vec2::Y).normalize().extend(0.0), 1e-5));
        }
    }
}
