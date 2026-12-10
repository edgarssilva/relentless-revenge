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
    attack::{AttackPhase, ChargePhase, CircularStrike, RecoverPhase},
    controller::Controlled,
    layers::{local_z, world_z},
    movement::{direction::Direction, iso_mul},
    rendering::{
        actor_material, toon_material, ActorOutline, PixelSnappedVisual, ToonMaterial, ToonRamp,
    },
    state::State,
};

use super::{combat::StrikePattern, Player};

const MODEL: &str = "models/player/dual_dagger_rogue.glb";

#[derive(Component, Default)]
pub(crate) struct PlayerVisual {
    playback: Option<Playback>,
}

struct Playback {
    animator: Entity,
    idle: AnimationNodeIndex,
    walk: AnimationNodeIndex,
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
        ("Cobalt", ToonRamp::Cobalt),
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
    let (Some(idle), Some(walk)) = (
        gltf.named_animations.get("Idle"),
        gltf.named_animations.get("Walk"),
    ) else {
        warn!("Rogue model is missing its Idle or Walk clip");
        return;
    };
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

    let (graph, nodes) = AnimationGraph::from_clips([idle.clone(), walk.clone()]);
    let mut transitions = AnimationTransitions::new();
    transitions
        .play(&mut animation, nodes[0], Duration::ZERO)
        .repeat();
    commands
        .entity(animator)
        .insert((AnimationGraphHandle(graphs.add(graph)), transitions));
    visual.playback = Some(Playback {
        animator,
        idle: nodes[0],
        walk: nodes[1],
    });
}

fn heading(world: Vec2) -> Quat {
    // Blender -Y forward exports to glTF +Z, then the player's X rotation
    // brings it into the Z-up world plane.
    Quat::from_rotation_y(world.x.atan2(-world.y))
}

pub(crate) fn update_player_visual(
    players: Query<(&Direction, &State, &Controlled), With<Player>>,
    mut visuals: Query<(&ChildOf, &PlayerVisual, &mut Transform)>,
    mut animators: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    for (parent, visual, mut transform) in &mut visuals {
        let Ok((&direction, &state, controlled)) = players.get(parent.parent()) else {
            continue;
        };
        let rotation = heading(controlled.facing(direction));
        if transform.rotation != rotation {
            transform.rotation = rotation;
        }
        let Some(playback) = &visual.playback else {
            continue;
        };
        let Ok((mut animation, mut transitions)) = animators.get_mut(playback.animator) else {
            continue;
        };
        let clip = if state == State::Walking {
            playback.walk
        } else {
            playback.idle
        };
        if transitions.get_main_animation() != Some(clip) {
            transitions
                .play(&mut animation, clip, Duration::from_millis(85))
                .repeat();
        }
    }
}

pub(crate) fn update_player_attack_pose(
    players: Query<
        (
            Option<&ChargePhase>,
            Option<&AttackPhase>,
            Option<&RecoverPhase>,
        ),
        With<Player>,
    >,
    pivots: Query<&ChildOf, With<PlayerVisual>>,
    mut models: Query<(&ChildOf, &mut Transform), With<RogueAsset>>,
) {
    for (parent, mut transform) in &mut models {
        let Ok(pivot) = pivots.get(parent.parent()) else {
            continue;
        };
        let Ok((windup, strike, recovery)) = players.get(pivot.parent()) else {
            continue;
        };

        let mut lift = 0.0;
        let (twist, lean, height, forward) = if let Some(windup) = windup {
            let progress = windup.timer.fraction();
            match windup.step.pattern {
                StrikePattern::Forward { sweep, .. } => (
                    -0.55 * sweep.signum() * progress,
                    -0.22 * progress,
                    1.0 - 0.16 * progress,
                    -0.7 * progress,
                ),
                StrikePattern::Flip { .. } => {
                    let flip = ((progress - 0.12) / 0.88).clamp(0.0, 1.0);
                    lift = 18.0 * (std::f32::consts::PI * flip).sin();
                    let tuck = if progress < 0.12 {
                        progress / 0.12
                    } else {
                        (std::f32::consts::PI * flip).sin()
                    };
                    (0.0, -std::f32::consts::TAU * flip, 1.0 - 0.2 * tuck, 0.0)
                }
            }
        } else if let Some(strike) = strike {
            if let Some(sweep) = strike.sweep {
                let progress = (strike.timer.fraction() * 3.0).min(1.0);
                (
                    -0.55 * sweep.signum() + sweep * progress,
                    -0.22 + 0.47 * progress,
                    0.84 + 0.16 * progress,
                    -0.7 + 1.9 * progress,
                )
            } else {
                (0.0, 0.3, 0.86, 0.0)
            }
        } else if let Some(recovery) = recovery {
            let remaining = 1.0 - recovery.timer.fraction();
            if let Some(sweep) = recovery.sweep {
                (
                    (sweep - 0.55 * sweep.signum()) * remaining,
                    0.25 * remaining,
                    1.0,
                    1.2 * remaining,
                )
            } else {
                (0.0, 0.3 * remaining, 1.0 - 0.14 * remaining, 0.0)
            }
        } else {
            (0.0, 0.0, 1.0, 0.0)
        };

        let rotation = Quat::from_rotation_y(twist) * Quat::from_rotation_x(lean);
        let pivot_offset = if matches!(
            windup.map(|phase| phase.step.pattern),
            Some(StrikePattern::Flip { .. })
        ) {
            // Rotate the airborne body around its torso instead of around its feet.
            let torso = Vec3::Y * 6.0;
            torso - rotation * torso
        } else {
            Vec3::ZERO
        };
        transform.set_if_neq(Transform {
            translation: Vec3::new(0.0, world_z::MAP - world_z::PLAYER + lift, forward)
                + pivot_offset,
            rotation,
            scale: Vec3::new(1.0, height, 1.0),
        });
    }
}

pub(crate) fn spawn_flip_rings(
    strikes: Query<(Entity, &CircularStrike), Added<CircularStrike>>,
    mut kit: Local<Option<(Handle<Mesh>, Handle<ToonMaterial>)>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<ToonMaterial>>,
    mut commands: Commands,
) {
    for (strike, radius) in &strikes {
        let (mesh, material) = kit.get_or_insert_with(|| {
            (
                meshes.add(AnnulusMeshBuilder::new(0.82, 1.0, 48)),
                materials.add(toon_material(ToonRamp::Ice)),
            )
        });
        commands.spawn((
            ChildOf(strike),
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(
                0.0,
                0.0,
                world_z::MAP + 0.6 - world_z::PLAYER - local_z::PLAYER_MELEE_ATTACK,
            )
            .with_scale(Vec3::splat(radius.0)),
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
    use crate::{controller::move_player, player::PlayerActions, stats::MovementSpeed};

    #[test]
    fn finisher_pose_turns_the_model_upside_down_above_the_floor() {
        use crate::player::combat::{PlayerCombat, RunUpgrade};

        let mut app = App::new();
        app.add_systems(Update, update_player_attack_pose);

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
        assert!((pose.rotation * Vec3::Y).y < -0.99);
        assert!(pose.translation.y > world_z::MAP - world_z::PLAYER + 18.0);
    }

    #[test]
    fn movement_input_turns_the_model_and_switches_to_the_walk_clip() {
        let mut app = App::new();
        app.add_plugins((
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
                    playback: Some(Playback {
                        animator,
                        idle,
                        walk,
                    }),
                },
                Transform::default(),
            ))
            .id();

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

            let rotation = app.world().get::<Transform>(visual).unwrap().rotation;
            let world_forward = player_rotation * rotation * Vec3::Z;
            assert!(world_forward.abs_diff_eq(iso_mul(Vec2::Y).normalize().extend(0.0), 1e-5));
        }
    }
}
