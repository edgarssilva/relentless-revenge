use bevy::{prelude::*, window::PrimaryWindow};

use super::plugin::{PixelCanvasQuad, PixelWorldCamera, VIEW_WIDTH};
use crate::{
    boss::Boss,
    colors::{back, words, Pick},
    enemy::{Elite, Knockup},
    helper::Shake,
    stats::Health,
};

#[derive(Component)]
pub(super) struct HealthBar {
    owner: Entity,
    fill: Entity,
}

pub(super) fn spawn_bars(
    mut commands: Commands,
    actors: Query<(Entity, &Name, Has<Boss>), Or<(Added<Elite>, Added<Boss>)>>,
) {
    for (owner, name, boss) in &actors {
        let color: Pick = if boss {
            |c| c.hud.boss_health
        } else {
            |c| c.hud.elite_health
        };
        let fill = commands
            .spawn((
                Node {
                    height: percent(100),
                    width: percent(100),
                    ..default()
                },
                back(color),
            ))
            .id();
        let track = commands
            .spawn((
                Node {
                    width: percent(100),
                    height: px(if boss { 14 } else { 8 }),
                    padding: UiRect::all(px(2)),
                    ..default()
                },
                back(|c| c.hud.health_back),
            ))
            .add_child(fill)
            .id();
        let mut bar = commands.spawn((
            HealthBar { owner, fill },
            Node {
                position_type: PositionType::Absolute,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: px(4),
                ..default()
            },
            Visibility::Hidden,
        ));
        if boss {
            bar.with_child((
                Text::new(name.as_str()),
                TextFont {
                    font_size: FontSize::Px(18.0),
                    ..default()
                },
                words(|c| c.hud.boss_name),
            ));
        }
        bar.add_child(track);
    }
}

// The 3D camera renders to a cropped texture. Use the actual canvas width in
// logical pixels so the bar follows the actor through letterboxing and F3.
pub(super) fn update_bars(
    mut commands: Commands,
    actors: Query<(&Health, &Transform, Has<Boss>, Option<&Knockup>)>,
    windows: Query<&Window, With<PrimaryWindow>>,
    cameras: Query<(&Transform, &Shake), With<PixelWorldCamera>>,
    canvases: Query<&Transform, With<PixelCanvasQuad>>,
    mut bars: Query<(Entity, &HealthBar, &mut Node, &mut Visibility)>,
    mut fills: Query<&mut Node, Without<HealthBar>>,
) {
    let (Ok(window), Ok((camera, shake)), Ok(canvas)) =
        (windows.single(), cameras.single(), canvases.single())
    else {
        return;
    };
    let offset = shake.offset();
    let center = window.size() * 0.5 + canvas.translation.xy() * Vec2::new(1.0, -1.0);
    for (entity, bar, mut node, mut visibility) in &mut bars {
        let Ok((health, actor, boss, launch)) = actors.get(bar.owner) else {
            commands.entity(entity).despawn();
            continue;
        };
        let fraction = health.current as f32 / health.max.max(1) as f32;
        if let Ok(mut fill) = fills.get_mut(bar.fill) {
            let width = percent(fraction * 100.0);
            if fill.width != width {
                fill.width = width;
            }
        }
        // Any write to a Node lays out the whole UI again, so only write real changes.
        let mut place = node.clone();
        if boss {
            place.left = percent(20);
            place.width = percent(60);
            place.bottom = px(32);
        } else {
            let feet = actor.translation + Vec3::Z * launch.map_or(0.0, Knockup::height);
            let scale = canvas.scale.x / VIEW_WIDTH;
            let project = |point: Vec3| {
                let view = camera.rotation.inverse() * (point - camera.translation);
                (view.xy() - offset) * Vec2::new(scale, -scale)
            };
            let head = project(feet + Vec3::Z * 24.0);
            let half = canvas.scale.xy() * 0.5;
            // Keep the entire bar in the visible crop while the body is on screen.
            if head.x.abs() > half.x || project(feet).y < -half.y || head.y > half.y {
                visibility.set_if_neq(Visibility::Hidden);
                continue;
            }
            let width = (scale * 14.0).clamp(54.0, 130.0).min(canvas.scale.x);
            let limit = (half.x - width * 0.5).max(0.0);
            let x = head.x.clamp(-limit, limit);
            let y = (head.y - 10.0).max(-half.y);
            place.width = px(width);
            place.left = px((center.x + x - width * 0.5).round());
            place.top = px((center.y + y).round());
        }
        node.set_if_neq(place);
        visibility.set_if_neq(Visibility::Visible);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_ranked_enemies_get_bars_and_the_bars_follow_health_and_despawn() {
        let mut app = App::new();
        app.add_systems(Update, (spawn_bars, update_bars).chain());
        let world = app.world_mut();
        let window = world.spawn((Window::default(), PrimaryWindow)).id();
        world.spawn((PixelWorldCamera::default(), Shake::default(), Transform::default()));
        world.spawn((
            PixelCanvasQuad,
            Transform::from_scale(Vec3::new(960., 540., 1.)),
        ));
        world.spawn((
            Name::new("Sporeling"),
            Health::new(75),
            Transform::default(),
        ));
        let elite = world
            .spawn((
                Name::new("Belfry Gargoyle"),
                Elite,
                Health::new(200),
                Transform::default(),
            ))
            .id();
        let boss = world
            .spawn((
                Name::new("Demon Slime"),
                Boss,
                Health::new(360),
                Transform::default(),
            ))
            .id();
        app.update();
        let mut bars = app.world_mut().query::<&HealthBar>();
        assert_eq!(bars.iter(app.world()).count(), 2);
        let fill = bars
            .iter(app.world())
            .find(|bar| bar.owner == elite)
            .unwrap()
            .fill;
        app.world_mut().get_mut::<Health>(elite).unwrap().current = 50;
        app.update();
        assert_eq!(app.world().get::<Node>(fill).unwrap().width, percent(25));
        let bar_entity = app.world().get::<ChildOf>(fill).unwrap().parent();
        let root = app.world().get::<ChildOf>(bar_entity).unwrap().parent();
        app.world_mut()
            .get_mut::<Transform>(elite)
            .unwrap()
            .translation
            .x = 95.0;
        app.update();
        let center = app.world().get::<Window>(window).unwrap().width() * 0.5;
        assert_eq!(
            app.world().get::<Node>(root).unwrap().left,
            px(center + 480.0 - 70.0)
        );
        app.world_mut()
            .get_mut::<Transform>(elite)
            .unwrap()
            .translation
            .x = 100.0;
        app.update();
        assert_eq!(
            *app.world().get::<Visibility>(root).unwrap(),
            Visibility::Hidden
        );
        app.world_mut().despawn(elite);
        app.update();
        assert_eq!(bars.single(app.world()).unwrap().owner, boss);
        assert!(app.world().get::<Node>(fill).is_none());
    }
}
