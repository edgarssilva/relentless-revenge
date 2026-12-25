//! Every color of the game comes from `assets/colors.yaml`. The file is read again when
//! it is saved, so a color can be tried while the game runs.
use std::{
    path::PathBuf,
    sync::{LazyLock, RwLock},
    time::{Duration, SystemTime},
};

use bevy::prelude::*;
use serde::Deserialize;
use serde_yaml::Value;

const BUILT_IN: &str = include_str!("../assets/colors.yaml");

/// One color as written in the file: red, green, blue and how solid it is.
#[derive(Clone, Copy, Debug, Deserialize, Eq, PartialEq)]
#[serde(try_from = "String")]
pub(crate) struct Paint(pub [u8; 4]);

impl Paint {
    pub fn color(self) -> Color {
        let [r, g, b, a] = self.0;
        Color::srgba_u8(r, g, b, a)
    }

    /// What lights and shaders calculate with.
    pub fn linear(self) -> Vec3 {
        self.color().to_linear().to_vec3()
    }

    /// The numbers as they look on the screen.
    fn seen(self) -> Vec3 {
        Vec3::from_array(std::array::from_fn(|i| self.0[i] as f32 / 255.))
    }
}

impl TryFrom<String> for Paint {
    type Error = String;

    fn try_from(text: String) -> Result<Self, String> {
        let digits = text
            .strip_prefix('#')
            .filter(|d| d.is_ascii())
            .unwrap_or("");
        let part = |i: usize| u8::from_str_radix(&digits[2 * i..2 * i + 2], 16).ok();
        match (digits.len(), digits.bytes().all(|b| b.is_ascii_hexdigit())) {
            (6, true) => Some([part(0), part(1), part(2), Some(255)]),
            (8, true) => Some([part(0), part(1), part(2), part(3)]),
            _ => None,
        }
        .and_then(|[r, g, b, a]| Some(Self([r?, g?, b?, a?])))
        .ok_or(format!("\"{text}\" is not a color like \"#d23549\""))
    }
}

/// Every name of the file, once. A missing or unknown name is an error, not a surprise.
macro_rules! colors {
    ($($group:ident: $Group:ident { $($name:ident: $Kind:ty,)* })*) => {
        #[derive(Clone, Debug, PartialEq)]
        pub(crate) struct Colors { $(pub $group: $Group,)* }
        $(
            #[derive(Clone, Debug, PartialEq)]
            pub(crate) struct $Group { $(pub $name: $Kind,)* }
        )*

        impl Colors {
            fn build(mut tree: Value) -> Result<Self, String> {
                let colors = Self { $($group: $Group { $($name: take::<$Kind>(
                    &mut tree, stringify!($group), stringify!($name),
                )?,)* },)* };
                match leftover(&tree) {
                    Some(name) => Err(format!("the game does not know \"{name}\"")),
                    None => Ok(colors),
                }
            }
        }
    };
}

colors! {
    red_blade: RedBlade {
        body: [Paint; 3], light: [Paint; 3], deep: [Paint; 3], shell: [Paint; 3],
        cracks: [Paint; 3], grip: [Paint; 3], aura: Paint, smear: [Paint; 3], smoke: [Paint; 3],
        smear_critical: Paint, sparks: [Paint; 2], dash: [Paint; 2],
        ring: [Paint; 2], bar: [Paint; 4], mist: [Paint; 6],
    }
    blue_blade: BlueBlade {
        body: [Paint; 3], light: [Paint; 3], deep: [Paint; 3], shell: [Paint; 3],
        cracks: [Paint; 3], grip: [Paint; 3], aura: Paint, smear: [Paint; 3], arc: [Paint; 2],
        sparks: [Paint; 2], bolt: [Paint; 2], ring: [Paint; 2], flash: Paint,
        bar: [Paint; 4], mist: [Paint; 6],
    }
    both_blades: BothBlades {
        red_body: [Paint; 3], red_light: [Paint; 3], red_deep: [Paint; 3],
        blue_body: [Paint; 3], blue_light: [Paint; 3], blue_deep: [Paint; 3],
        cracks: [Paint; 3], aura: Paint, smear: [Paint; 3], meet: [Paint; 3], smoke: [Paint; 3], arc: [Paint; 2],
        third_sparks: [Paint; 2], sparks: [Paint; 2], dash: [Paint; 2],
        ring: [Paint; 2], flash: Paint, lightning: [Paint; 3], bolt: [Paint; 4],
        bar: [Paint; 4], mist: [Paint; 6],
    }
    hero: Hero {
        eye: [Paint; 3], skin: [Paint; 3], shaded_skin: [Paint; 3], hair: [Paint; 3],
        hood: [Paint; 3], hood_inside: [Paint; 3], revenge_hood: [Paint; 3],
        revenge_hood_inside: [Paint; 3], revenge_hair: [Paint; 3], revenge_eye: [Paint; 3], shirt: [Paint; 3], trousers: [Paint; 3],
        trousers_shade: [Paint; 3], boots: [Paint; 3],
    }
    cape: Cape {
        gray: [Paint; 3], gray_shade: [Paint; 3], blue: [Paint; 3], blue_shade: [Paint; 3],
        line: Paint, rags: Paint, revenge_gray: [Paint; 3], revenge_gray_shade: [Paint; 3],
        revenge_blue: [Paint; 3], revenge_blue_shade: [Paint; 3],
        revenge_line: Paint,
    }
    rewards: Rewards {
        experience: [Paint; 3], coin: [Paint; 3],
    }
    palette: Palette {
        night: Paint, ink: [Paint; 3], slate: [Paint; 7], rust: [Paint; 6], moss: [Paint; 7],
        violet: [Paint; 4], crimson: [Paint; 4], cobalt: [Paint; 6], tide: [Paint; 5],
        amber: [Paint; 5], lamplight: [Paint; 20],
    }
    materials: Materials {
        slate: [Paint; 3], charcoal: [Paint; 3], ivory: [Paint; 3], rust: [Paint; 3],
        moss: [Paint; 3], violet: [Paint; 3], crimson: [Paint; 3],
        warning: [Paint; 3], cobalt: [Paint; 3], ice: [Paint; 3], tide: [Paint; 3],
        amber: [Paint; 3],
    }
    lights: Lights {
        torch: Paint, candle: Paint, flame: [Paint; 2], mushroom: Paint, fireflies: [Paint; 2],
        embers: [Paint; 2], stars: [Paint; 2], eye_shot: Paint, relic_burst: Paint,
    }
    effects: Effects {
        spark_shadow: Paint, heal_sparks: [Paint; 2], enemy_strike_sparks: [Paint; 2],
        relic_sparks: [Paint; 2], elite_stripes: [Paint; 2], kiln_cracks: Paint,
    }
    hud: Hud {
        ink: Paint, white: Paint, off: Paint, ahead: Paint, level: Paint, experience: Paint, experience_new: Paint,
        gold: Paint, dim_gold: Paint, here: [Paint; 2], boss_gem: [Paint; 2], blood: Paint,
        face: [Paint; 4], face_hurt: [Paint; 4], face_revenge: [Paint; 8], elite_health: Paint,
        boss_health: Paint, health_back: Paint, boss_name: Paint,
    }
    menus: Menus {
        white: Paint, text: Paint, quiet: Paint, faint: Paint, gold: Paint, black: Paint,
        red: [Paint; 4], blue: [Paint; 4], both: [Paint; 4],
        red_mist: [Paint; 5], blue_mist: [Paint; 5], behind: Paint,
    }
    story: Story { black_bars: Paint, words: Paint, }
    tools: Tools {
        powers_title: Paint, powers_behind: Paint, panel: Paint, panel_border: Paint,
        panel_text: Paint, row: Paint, row_hover: Paint, chosen: Paint, chosen_hover: Paint,
        tile: Paint, tile_here: Paint, tile_next: Paint, tile_bridge: Paint,
        tile_blocked: Paint, hitbox: Paint, hitbox_critical: Paint, body: Paint, charge: Paint,
        charge_warning: Paint,
    }
}

impl Palette {
    /// In the order the shaders know them by number.
    pub fn swatches(&self) -> impl Iterator<Item = Paint> + '_ {
        let ramps: [&[Paint]; 10] = [
            &self.ink,
            &self.slate,
            &self.rust,
            &self.moss,
            &self.violet,
            &self.crimson,
            &self.cobalt,
            &self.tide,
            &self.amber,
            &self.lamplight,
        ];
        std::iter::once(self.night).chain(ramps.into_iter().flatten().copied())
    }
}

/// Where a color sits in the lookup table of the shader, see palette.wesl.
pub(crate) fn lookup_slot(Paint([r, g, b, _]): Paint) -> usize {
    (r as usize + 4 * g as usize + 9 * b as usize) % 128
}

fn read(text: &str) -> Result<Colors, String> {
    let mut tree: Value = serde_yaml::from_str(text).map_err(|e| e.to_string())?;
    let written = tree.clone();
    // The palette first, so the rest points to the colors the shaders really use.
    let palette = tree.get_mut("palette").ok_or("\"palette\" is missing")?;
    resolve(palette, &written, 0)?;
    separate(palette);
    let known = tree.clone();
    resolve(&mut tree, &known, 0)?;
    Colors::build(tree)
}

/// Puts the real color in the place of every name like `palette.crimson.3`.
fn resolve(value: &mut Value, tree: &Value, depth: u8) -> Result<(), String> {
    match value {
        Value::String(name) if !name.starts_with('#') => {
            if depth > 16 {
                return Err(format!("\"{name}\" points back to itself"));
            }
            let mut found = tree;
            for part in name.split('.') {
                found = match part.parse::<usize>() {
                    Ok(place) => place.checked_sub(1).and_then(|at| found.get(at)),
                    Err(_) => found.get(part),
                }
                .ok_or(format!("there is no color called \"{name}\""))?;
            }
            let mut found = found.clone();
            resolve(&mut found, tree, depth + 1)?;
            *value = found;
        }
        Value::Sequence(list) => {
            for value in list {
                resolve(value, tree, depth)?;
            }
        }
        Value::Mapping(group) => {
            for (_, value) in group.iter_mut() {
                resolve(value, tree, depth)?;
            }
        }
        _ => {}
    }
    Ok(())
}

/// The shader finds a palette color by a short number made from it. When two colors get
/// the same number, move the second one by a step too small to see.
fn separate(palette: &mut Value) {
    let mut taken = [false; 128];
    let mut place = |value: &mut Value| {
        let Some(paint) = value
            .as_str()
            .and_then(|c| Paint::try_from(c.to_owned()).ok())
        else {
            return;
        };
        let free = (0..=12_i32)
            .flat_map(|far| {
                (-far..=far).flat_map(move |r| {
                    (-far..=far).filter_map(move |g| {
                        let b = far - r.abs() - g.abs();
                        (b >= 0).then_some([[r, g, b], [r, g, -b]])
                    })
                })
            })
            .flatten()
            .filter_map(|step| {
                let mut near = paint;
                for (part, step) in near.0.iter_mut().zip(step) {
                    *part = u8::try_from(i32::from(*part) + step).ok()?;
                }
                Some(near)
            })
            .find(|&near| !taken[lookup_slot(near)]);
        if let Some(near) = free {
            taken[lookup_slot(near)] = true;
            let [r, g, b, _] = near.0;
            *value = Value::String(format!("#{r:02x}{g:02x}{b:02x}"));
        }
    };
    let Some(ramps) = palette.as_mapping_mut() else {
        return;
    };
    for (_, ramp) in ramps.iter_mut() {
        match ramp {
            Value::Sequence(list) => list.iter_mut().for_each(&mut place),
            single => place(single),
        }
    }
}

fn take<T: serde::de::DeserializeOwned>(
    tree: &mut Value,
    group: &str,
    name: &str,
) -> Result<T, String> {
    let value = tree
        .get_mut(group)
        .and_then(Value::as_mapping_mut)
        .and_then(|group| group.remove(name))
        .ok_or(format!("\"{group}.{name}\" is missing"))?;
    serde_yaml::from_value(value).map_err(|e| format!("{group}.{name}: {e}"))
}

fn leftover(tree: &Value) -> Option<String> {
    tree.as_mapping()?.iter().find_map(|(group, names)| {
        let group = group.as_str().unwrap_or("?");
        match names.as_mapping() {
            Some(names) => names
                .keys()
                .next()
                .map(|name| format!("{group}.{}", name.as_str().unwrap_or("?"))),
            None => Some(group.to_owned()),
        }
    })
}

static COLORS: LazyLock<RwLock<&'static Colors>> = LazyLock::new(|| {
    RwLock::new(Box::leak(Box::new(
        read(BUILT_IN).expect("the colors built into the game are fine"),
    )))
});

/// The colors right now. Ask again every time instead of keeping them.
pub(crate) fn colors() -> &'static Colors {
    *COLORS.read().unwrap()
}

/// Which color to use, so it can be asked for again after a change.
pub(crate) type Pick = fn(&Colors) -> Paint;

/// The file was saved with other colors.
#[derive(Message, Default)]
pub(crate) struct Recolored;

#[derive(Resource)]
struct ColorFile {
    path: PathBuf,
    saved: Option<SystemTime>,
}

impl ColorFile {
    /// Reads the file if it was saved since the last time. True when the colors changed.
    fn refresh(&mut self) -> bool {
        let saved = std::fs::metadata(&self.path)
            .and_then(|file| file.modified())
            .ok();
        if saved.is_none() || saved == self.saved {
            return false;
        }
        self.saved = saved;
        let fresh = std::fs::read_to_string(&self.path)
            .map_err(|e| e.to_string())
            .and_then(|text| read(&text));
        match fresh {
            Ok(fresh) if fresh != *colors() => {
                // A few kilobytes for each save while trying colors.
                *COLORS.write().unwrap() = Box::leak(Box::new(fresh));
                true
            }
            Ok(_) => false,
            Err(problem) => {
                error!("colors.yaml: {problem}. The game keeps the last good colors.");
                false
            }
        }
    }
}

#[cfg(not(target_os = "android"))]
fn file_path() -> PathBuf {
    bevy::asset::io::file::FileAssetReader::get_base_path().join("assets/colors.yaml")
}

/// An app has no such file next to it. It keeps the colors built into the game.
#[cfg(target_os = "android")]
fn file_path() -> PathBuf {
    PathBuf::new()
}

pub(crate) struct ColorsPlugin;

impl Plugin for ColorsPlugin {
    fn build(&self, app: &mut App) {
        let mut file = ColorFile {
            path: file_path(),
            saved: None,
        };
        file.refresh();
        app.insert_resource(file)
            .insert_resource(ClearColor(colors().palette.night.color()))
            .add_message::<Recolored>()
            .add_systems(PreUpdate, watch)
            .add_systems(Update, repaint_screen.run_if(on_message::<Recolored>));
    }
}

fn watch(
    time: Res<Time<Real>>,
    mut wait: Local<Duration>,
    mut file: ResMut<ColorFile>,
    mut recolored: MessageWriter<Recolored>,
) {
    *wait += time.delta();
    if *wait < Duration::from_millis(250) {
        return;
    }
    *wait = Duration::ZERO;
    if file.refresh() {
        info!("New colors from colors.yaml");
        recolored.write_default();
    }
}

#[derive(Component)]
pub(crate) struct Back(Pick);
#[derive(Component)]
pub(crate) struct Border(Pick);
#[derive(Component)]
pub(crate) struct Words(Pick);

/// The color behind a box, kept in step with the file. The same goes for the two below.
pub(crate) fn back(pick: Pick) -> (BackgroundColor, Back) {
    (BackgroundColor(pick(colors()).color()), Back(pick))
}

pub(crate) fn border(pick: Pick) -> (BorderColor, Border) {
    (BorderColor::all(pick(colors()).color()), Border(pick))
}

pub(crate) fn words(pick: Pick) -> (TextColor, Words) {
    (TextColor(pick(colors()).color()), Words(pick))
}

fn repaint_screen(
    mut backs: Query<(&Back, &mut BackgroundColor)>,
    mut borders: Query<(&Border, &mut BorderColor)>,
    mut texts: Query<(&Words, &mut TextColor)>,
    mut empty: ResMut<ClearColor>,
) {
    let colors = colors();
    for (pick, mut color) in &mut backs {
        color.0 = (pick.0)(colors).color();
    }
    for (pick, mut color) in &mut borders {
        *color = BorderColor::all((pick.0)(colors).color());
    }
    for (pick, mut color) in &mut texts {
        color.0 = (pick.0)(colors).color();
    }
    empty.0 = colors.palette.night.color();
}

/// The colors the shaders ask for by name, as a file they can import.
pub(crate) fn shader_module() -> String {
    fn number(Vec3 { x, y, z }: Vec3) -> String {
        format!("vec3<f32>({x:?}, {y:?}, {z:?})")
    }
    let c = colors();
    let mut module = String::from("// Written by colors.rs from assets/colors.yaml.\n");
    for (name, paints) in [
        ("RED_DASH", c.red_blade.dash.as_slice()),
        ("REVENGE_DASH", &c.both_blades.dash),
        ("RED_RING", &c.red_blade.ring),
        ("BLUE_RING", &c.blue_blade.ring),
        ("REVENGE_RING", &c.both_blades.ring),
        ("RED_AURA", &[c.red_blade.aura]),
        ("BLUE_AURA", &[c.blue_blade.aura]),
        ("REVENGE_AURA", &[c.both_blades.aura]),
        ("BLUE_ARC", &c.blue_blade.arc),
        ("REVENGE_ARC", &c.both_blades.arc),
        ("LIGHTNING", &c.both_blades.lightning),
        ("EYE", &c.hero.eye),
        ("REVENGE_EYE", &c.hero.revenge_eye),
        ("FLAME", &c.lights.flame),
        ("EMBERS", &c.lights.embers),
        ("STARS", &c.lights.stars),
        ("ELITE_STRIPES", &c.effects.elite_stripes),
        ("KILN_CRACKS", &[c.effects.kiln_cracks]),
        ("SPARK_SHADOW", &[c.effects.spark_shadow]),
        ("EXPERIENCE", &c.rewards.experience),
        ("COIN", &c.rewards.coin),
    ] {
        for (n, paint) in paints.iter().enumerate() {
            module += &format!("const {name}_{} = {};\n", n + 1, number(paint.linear()));
        }
    }
    // The mist is mixed as seen on the screen.
    for (name, paints) in [
        ("RED_MIST", c.red_blade.mist),
        ("BLUE_MIST", c.blue_blade.mist),
        ("REVENGE_MIST", c.both_blades.mist),
    ] {
        let tones = paints.map(|paint| number(paint.seen())).join(", ");
        module += &format!("const {name} = array<vec3<f32>, 6>({tones});\n");
    }
    for (name, paints) in [
        ("MENU_RED", c.menus.red_mist),
        ("MENU_BLUE", c.menus.blue_mist),
    ] {
        let tones = paints.map(|paint| number(paint.seen())).join(", ");
        module += &format!("const {name} = array<vec3<f32>, 5>({tones});\n");
    }
    module += &format!("const MENU_BEHIND = {};\n", number(c.menus.behind.seen()));
    module
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_paints_the_whole_game_and_stays_as_written() {
        let colors = read(BUILT_IN).unwrap();
        assert_eq!(colors.palette.night, Paint([0x14, 0, 0x19, 255]));
        assert_eq!(colors.red_blade.sparks[0], colors.palette.crimson[2]);
        // No color of the palette had to move for the shader.
        let written: Value = serde_yaml::from_str(BUILT_IN).unwrap();
        let mut moved = written["palette"].clone();
        separate(&mut moved);
        assert_eq!(moved, written["palette"]);
    }

    #[test]
    fn a_mistake_says_where_it_is() {
        let broken = |from: &str, to: &str| {
            assert!(BUILT_IN.contains(from));
            read(&BUILT_IN.replacen(from, to, 1)).unwrap_err()
        };
        assert!(broken("\"#7f53be\"", "purple").contains("\"purple\""));
        assert!(broken("\"#7f53be\"", "\"#7f53b\"").contains("both_blades.lightning"));
        assert!(broken("  torch:", "  torhc:").contains("lights.torch"));
        assert!(broken("  torch:", "  extra: \"#000000\"\n  torch:").contains("lights.extra"));
        assert!(broken("  behind: \"#06040f\"", "  behind: menus.behind").contains("itself"));
        assert!(broken("palette.crimson.4 #", "palette.crimson.9 #").contains("crimson.9"));
    }

    #[test]
    fn equal_palette_colors_get_their_own_place() {
        // Two whole lists painted black.
        let text = BUILT_IN
            .replacen(
                "  violet: [\"#34284f\", \"#523772\", \"#8055ad\", \"#b989e6\"]",
                "  violet: [\"#000000\", \"#000000\", \"#000000\", \"#000000\"]",
                1,
            )
            .replacen("[\"#541522\", \"#9c2633\"", "[\"#000000\", \"#ffffff\"", 1);
        let colors = read(&text).unwrap();
        let mut slots: Vec<_> = colors.palette.swatches().map(lookup_slot).collect();
        slots.sort();
        slots.dedup();
        assert_eq!(slots.len(), 68);
        assert!(colors
            .palette
            .violet
            .iter()
            .all(|c| c.0[..3].iter().all(|&part| part < 8)));
        // Names still point to what the shader uses.
        assert_eq!(colors.materials.violet[0], colors.palette.violet[1]);
    }
}
