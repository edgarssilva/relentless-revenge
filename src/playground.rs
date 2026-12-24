use bevy::prelude::*;

use crate::{
    animation::PoseStyle,
    colors,
    floor::{FloorResource, TriggerNextFloorMessage},
    game_states::loading::GameAssets,
    manifest::floor::DomainManifest,
    map::shockwave::Landing,
    player::{powers, Player},
    rendering::impact::Impact,
    stats::Health,
    GameState,
};

#[derive(Clone, Copy, PartialEq, Debug)]
pub(crate) enum Subject {
    Empty,
    Solo(&'static str),
    Pack,
    Floor,
}

const SUBJECTS: [Subject; 25] = [
    Subject::Solo("Maw Crawler"),
    Subject::Solo("Flying Eye"),
    Subject::Solo("Sporeling"),
    Subject::Solo("Belfry Gargoyle"),
    Subject::Solo("Reed Hopper"),
    Subject::Solo("Echo Conch"),
    Subject::Solo("Tide Cantor"),
    Subject::Solo("Furnace Ram"),
    Subject::Solo("Cinder Imp"),
    Subject::Solo("Anvil Crab"),
    Subject::Solo("Crown Lancer"),
    Subject::Solo("Veil Moth"),
    Subject::Solo("Royal Rook"),
    Subject::Solo("Chalice Leech"),
    Subject::Solo("Thorn Deacon"),
    Subject::Solo("Bell Widow"),
    Subject::Solo("Rime Hare"),
    Subject::Solo("Shard Lynx"),
    Subject::Solo("Tomb Lantern"),
    Subject::Solo("Briar Toad"),
    Subject::Solo("Pod Archer"),
    Subject::Solo("Bloom Nurse"),
    Subject::Pack,
    Subject::Empty,
    Subject::Floor,
];
const SPEEDS: [f32; 4] = [1., 0.5, 0.25, 0.1];
const EFFECTS: [&str; 3] = ["Hit sparks", "Critical hit", "Heavy landing"];

#[derive(Resource)]
pub(crate) struct Playground {
    pub depth: u32,
    pub seed: u64,
    subject: usize,
    speed: usize,
    effect: usize,
    repeat: bool,
    pub auto_attack: bool,
    visible: bool,
}

impl Playground {
    pub fn subject(&self) -> Subject {
        SUBJECTS[self.subject]
    }

    pub fn full_floor(&self) -> bool {
        self.subject() == Subject::Floor
    }
}

impl Default for Playground {
    fn default() -> Self {
        Self {
            depth: 1,
            seed: 1,
            subject: 0,
            speed: 0,
            effect: 0,
            repeat: false,
            auto_attack: false,
            visible: true,
        }
    }
}

pub(crate) fn register(app: &mut App) {
    app.init_resource::<Playground>()
        .add_systems(OnEnter(GameState::InGame), panel)
        .add_systems(
            Update,
            controls
                .before(crate::floor::generate_floor)
                .after(powers::update)
                .run_if(in_state(GameState::InGame))
                .run_if(powers::closed),
        )
        .add_systems(
            Update,
            heal.after(crate::collision::damageable_collision)
                .before(crate::stats::trigger_enemy_death)
                .run_if(in_state(GameState::InGame)),
        )
        .add_systems(PostUpdate, readout.run_if(in_state(GameState::InGame)));
}

fn heal(mut player: Query<&mut Health, With<Player>>) {
    if let Ok(mut hp) = player.single_mut() {
        hp.current = hp.max;
    }
}

fn controls(
    keys: Res<ButtonInput<KeyCode>>,
    mut lab: ResMut<Playground>,
    domains: Res<DomainManifest>,
    mut reset: MessageWriter<TriggerNextFloorMessage>,
    mut time: ResMut<Time<Virtual>>,
    mut commands: Commands,
    player: Query<&Transform, With<Player>>,
    mut landing: MessageWriter<Landing>,
    mut delay: Local<f32>,
) {
    use KeyCode::*;
    let pressed = |key| keys.just_pressed(key);
    if pressed(KeyH) {
        lab.visible = !lab.visible;
    }
    if pressed(KeyC) {
        lab.auto_attack = !lab.auto_attack;
    }
    if pressed(KeyT) {
        lab.speed = (lab.speed + 1) % SPEEDS.len();
        time.set_relative_speed(SPEEDS[lab.speed]);
    }
    if pressed(KeyQ) || pressed(KeyE) {
        lab.subject =
            (lab.subject + if pressed(KeyQ) { SUBJECTS.len() - 1 } else { 1 }) % SUBJECTS.len();
        reset.write(TriggerNextFloorMessage);
    }
    if pressed(BracketLeft) || pressed(BracketRight) {
        let mut depths: Vec<_> = domains
            .domains
            .values()
            .flat_map(|d| d.floors.0..=d.floors.1)
            .collect();
        depths.sort_unstable();
        if let Some(i) = depths.iter().position(|&d| d == lab.depth) {
            let step = if keys.pressed(ShiftLeft) || keys.pressed(ShiftRight) {
                5
            } else {
                1
            };
            let delta = if pressed(BracketLeft) { -step } else { step };
            lab.depth = depths[(i as i32 + delta).rem_euclid(depths.len() as i32) as usize];
            reset.write(TriggerNextFloorMessage);
        }
    }
    if pressed(KeyR) && lab.full_floor() {
        lab.seed = lab.seed.wrapping_add(1);
        reset.write(TriggerNextFloorMessage);
    }
    if pressed(KeyL) {
        lab.repeat = !lab.repeat;
    }
    if pressed(KeyV) {
        lab.effect = (lab.effect + 1) % EFFECTS.len();
    }
    *delay -= time.delta_secs();
    if pressed(KeyB) || pressed(KeyV) || (lab.repeat && (*delay <= 0. || pressed(KeyL))) {
        let Ok(pos) = player.single() else { return };
        *delay = 0.85;
        if lab.effect == 2 {
            landing.write(Landing { heavy: true });
        } else {
            Impact::spawn(
                &mut commands,
                None,
                pos.translation + Vec3::new(10., 0., 6.),
                Vec2::X,
                0.,
                |c| c.red_blade.sparks,
                lab.effect == 1,
            );
        }
    }
}

#[derive(Component)]
struct Panel;

fn panel(mut commands: Commands, assets: Res<GameAssets>) {
    commands.spawn((
        Panel,
        GlobalZIndex(8),
        Node {
            position_type: PositionType::Absolute,
            right: px(16),
            top: px(16),
            padding: UiRect::axes(px(16), px(12)),
            border: UiRect::left(px(3)),
            ..default()
        },
        colors::border(|c| c.tools.panel_border),
        colors::back(|c| c.tools.panel),
        Text::default(),
        colors::words(|c| c.tools.panel_text),
        TextFont {
            font: assets.font.clone().into(),
            font_size: FontSize::Px(22.),
            font_smoothing: bevy::text::FontSmoothing::None,
            ..default()
        },
    ));
}

fn readout(
    lab: Res<Playground>,
    floor: Res<FloorResource>,
    poses: Res<PoseStyle>,
    mut panel: Query<(&mut Text, &mut Node), With<Panel>>,
) {
    let Ok((mut text, mut node)) = panel.single_mut() else {
        return;
    };
    if !lab.is_changed() && !floor.is_changed() && !poses.is_changed() {
        return;
    }
    node.display = if lab.visible {
        Display::Flex
    } else {
        Display::None
    };
    let Some(domain) = &floor.domain else { return };
    let subject = match lab.subject() {
        Subject::Solo(name) => name,
        Subject::Empty => "Empty room",
        Subject::Pack => "Combat pack",
        Subject::Floor => "Full floor",
    };
    let layout = if lab.full_floor() {
        if domain.floors.1 == lab.depth {
            "Boss arena".to_string()
        } else {
            format!("R   New layout   #{}", lab.seed)
        }
    } else {
        "Practice arena".to_string()
    };
    let status = |on| if on { "on" } else { "off" };
    text.0 = format!(
        "PLAYGROUND       H   Hide\n\n\
         Q / E    {subject}\n\
         [ / ]    F{}   {}\n{layout}\n\n\
         T    Speed   {}x\n\
         F7   {:?} poses\n\
         C    Auto combo {}\n\n\
         V    {}\nB    Play    L   Loop {}\n\n\
         F1   Pixel styling\nF2   Hitboxes\nF3   Resolution\nF4   Lightning\n\n\
         P    Powers    F5   Reset",
        lab.depth,
        domain.name,
        SPEEDS[lab.speed],
        *poses,
        status(lab.auto_attack),
        EFFECTS[lab.effect],
        status(lab.repeat)
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use KeyCode::*;

    fn scene() -> App {
        let mut app = App::new();
        app.init_resource::<Playground>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<Time<Virtual>>()
            .insert_resource(crate::manifest::floor::shipped_manifest())
            .add_message::<TriggerNextFloorMessage>()
            .add_message::<Landing>()
            .add_systems(Update, controls);
        app
    }

    fn tap(app: &mut App, key: KeyCode) {
        let mut keys = ButtonInput::default();
        keys.press(key);
        app.insert_resource(keys).update();
    }

    #[test]
    fn switching_subjects_preserves_depth_and_layout() {
        let mut app = scene();
        tap(&mut app, BracketLeft);
        tap(&mut app, KeyQ);
        assert!(app.world().resource::<Playground>().full_floor());
        tap(&mut app, BracketLeft);
        tap(&mut app, KeyR);
        tap(&mut app, KeyE);
        tap(&mut app, KeyR);
        tap(&mut app, KeyQ);
        let lab = app.world().resource::<Playground>();
        assert_eq!((lab.depth, lab.seed), (34, 2));
        assert!(lab.full_floor());
    }

    #[test]
    fn full_floor_uses_the_generator_and_only_spawns_bosses_at_domain_ends() {
        use crate::floor::{generate_floor, CombatPlaytest, GenerateFloorMessage};
        use crate::map::{generation::MapResource, walkable::PortalProgress};

        let mut app = scene();
        app.insert_resource(CombatPlaytest(true))
            .init_resource::<FloorResource>()
            .init_resource::<MapResource>()
            .init_resource::<PortalProgress>()
            .add_message::<GenerateFloorMessage>()
            .add_systems(Update, generate_floor.after(controls));
        tap(&mut app, KeyQ);
        assert!(app.world().resource::<MapResource>().blueprint.rooms.len() > 1);
        assert!(!app.world().resource::<PortalProgress>().boss_locked);
        tap(&mut app, BracketLeft);
        assert!(app.world().resource::<PortalProgress>().boss_locked);
        tap(&mut app, KeyE);
        assert!(!app.world().resource::<PortalProgress>().boss_locked);
        assert_eq!(
            app.world().resource::<MapResource>().blueprint.rooms.len(),
            1
        );
    }

    #[test]
    fn playback_changes_do_not_reset_the_encounter() {
        let mut app = scene();
        for key in [KeyC, KeyT, KeyL, KeyV] {
            tap(&mut app, key);
            assert!(app
                .world()
                .resource::<Messages<TriggerNextFloorMessage>>()
                .is_empty());
        }
        let lab = app.world().resource::<Playground>();
        assert!(lab.auto_attack && lab.repeat);
        assert_eq!(
            app.world().resource::<Time<Virtual>>().relative_speed(),
            0.5
        );
    }
}
