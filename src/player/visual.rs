use std::time::Duration;

use bevy::{
    animation::graph::AnimationNodeIndex,
    gltf::{Gltf, GltfAssetLabel, GltfMaterialName},
    prelude::*,
    world_serialization::WorldInstanceReady,
};

use crate::{
    attack::{AttackPhase, ChargePhase, RecoverPhase},
    layers::world_z,
    movement::{direction::Direction, iso_mul},
    rendering::{actor_material, ActorOutline, PixelSnappedVisual, ToonMaterial, ToonRamp},
    state::State,
};

use super::Player;

const MODEL: &str = "models/player/wayfarer.glb";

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
            Transform::from_rotation(heading(Direction::SOUTH)),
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
        ("Ochre", ToonRamp::Ochre),
        ("Leather", ToonRamp::Leather),
        ("Hair", ToonRamp::Hair),
        ("Plum", ToonRamp::Plum),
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

fn heading(direction: Direction) -> Quat {
    let world = iso_mul(direction.vec());
    // Blender -Y forward exports to glTF +Z, then the player's X rotation
    // brings it into the Z-up world plane.
    Quat::from_rotation_y(world.x.atan2(-world.y))
}

pub(crate) fn update_player_visual(
    players: Query<(&Direction, &State), With<Player>>,
    mut visuals: Query<(&ChildOf, &PlayerVisual, &mut Transform)>,
    mut animators: Query<(&mut AnimationPlayer, &mut AnimationTransitions)>,
) {
    for (parent, visual, mut transform) in &mut visuals {
        let Ok((&direction, &state)) = players.get(parent.parent()) else {
            continue;
        };
        let rotation = heading(direction);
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

        let (twist, lean, height, forward) = if let Some(windup) = windup {
            let progress = windup.0.fraction();
            (
                -0.55 * progress,
                -0.22 * progress,
                1.0 - 0.16 * progress,
                -0.7 * progress,
            )
        } else if let Some(strike) = strike {
            let progress = (strike.0.fraction() * 3.0).min(1.0);
            (
                -0.55 + 1.55 * progress,
                -0.22 + 0.47 * progress,
                0.84 + 0.16 * progress,
                -0.7 + 1.9 * progress,
            )
        } else if let Some(recovery) = recovery {
            let remaining = 1.0 - recovery.0.fraction();
            (remaining, 0.25 * remaining, 1.0, 1.2 * remaining)
        } else {
            (0.0, 0.0, 1.0, 0.0)
        };

        transform.set_if_neq(Transform {
            translation: Vec3::new(0.0, world_z::MAP - world_z::PLAYER, forward),
            rotation: Quat::from_rotation_y(twist) * Quat::from_rotation_x(lean),
            scale: Vec3::new(1.0, height, 1.0),
        });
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
