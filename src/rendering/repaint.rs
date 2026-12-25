//! Puts new colors on what already stands in the world, after colors.yaml was saved.
//! Everything drawn from now on asks for its color anyway.
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::{
    palette::prepare_palette, pipeline::PixelPostProcessSettings, ToonMaterial,
};
use crate::colors::{colors, shader_module, Paint, Recolored};

const MODULE: &str = "embedded://isometric/rendering/shaders/colors.wesl";

pub(super) fn register(app: &mut App) {
    app.init_resource::<HeroPaint>()
        .add_systems(PreUpdate, repaint.run_if(on_message::<Recolored>));
    let mut shaders = app.world_mut().resource_mut::<Assets<Shader>>();
    let module = shaders.add(Shader::from_wesl(shader_module(), MODULE));
    app.insert_resource(ColorShader(module));
}

/// `super::colors` for every shader.
#[derive(Resource)]
struct ColorShader(Handle<Shader>);

type Column = [Paint; 3];

/// The pictures his model takes its colors from. A column is one color and its rows are
/// in shadow, normal and in the light. The blades have three more rows, for Revenge.
#[derive(Resource)]
pub(crate) struct HeroPaint {
    pub body: Handle<Image>,
    pub red: Handle<Image>,
    pub blue: Handle<Image>,
    pub cape: Handle<Image>,
}

impl FromWorld for HeroPaint {
    fn from_world(world: &mut World) -> Self {
        let mut images = world.resource_mut::<Assets<Image>>();
        let [body, red, blue, cape] = pictures().map(|picture| images.add(picture));
        Self { body, red, blue, cape }
    }
}

// The columns stand in the same order in assets/models/player/build_hero.py,
// which is how the model finds them.
fn hero_columns() -> [Column; 12] {
    let h = &colors().hero;
    [
        h.skin,
        h.shaded_skin,
        h.hair,
        h.hood,
        h.hood_inside,
        h.shirt,
        h.trousers,
        h.trousers_shade,
        h.boots,
        h.revenge_hood,
        h.revenge_hood_inside,
        h.revenge_hair,
    ]
}

/// Red, then blue. Each one as it is, then in Revenge.
fn blade_columns() -> [[[Column; 6]; 2]; 2] {
    let c = colors();
    let (red, blue, both) = (&c.red_blade, &c.blue_blade, &c.both_blades);
    [
        [
            [red.body, red.light, red.deep, red.shell, red.cracks, red.grip],
            [both.red_body, both.red_light, both.red_deep, red.shell, both.cracks, red.grip],
        ],
        [
            [blue.body, blue.light, blue.deep, blue.shell, blue.cracks, blue.grip],
            [both.blue_body, both.blue_light, both.blue_deep, blue.shell, both.cracks, blue.grip],
        ],
    ]
}

/// The first six stand in the order of `cape.png`. The last two are for when he is hit.
fn cape_columns() -> [[Column; 8]; 2] {
    let c = &colors().cape;
    let hit = [colors().materials.ivory, colors().materials.crimson];
    let columns = |gray, gray_shade, blue, blue_shade, line| {
        [gray, gray_shade, blue, blue_shade, [line; 3], [c.rags; 3], hit[0], hit[1]]
    };
    [
        columns(c.gray, c.gray_shade, c.blue, c.blue_shade, c.line),
        columns(c.revenge_gray, c.revenge_gray_shade, c.revenge_blue, c.revenge_blue_shade, c.revenge_line),
    ]
}

/// His body, the red blade, the blue blade and the cape.
fn pictures() -> [Image; 4] {
    let [red, blue] = blade_columns().map(|sets| picture(&sets));
    [picture(&[hero_columns()]), red, blue, picture(&cape_columns())]
}

fn picture<const N: usize>(sets: &[[Column; N]]) -> Image {
    let rows = sets
        .iter()
        .flat_map(|set| (0..3).flat_map(move |row| set.iter().flat_map(move |column| column[row].0)));
    Image::new(
        Extent3d {
            width: N as u32,
            height: 3 * sets.len() as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rows.collect(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    )
}

fn repaint(
    module: Res<ColorShader>,
    hero: Res<HeroPaint>,
    mut shaders: ResMut<Assets<Shader>>,
    mut images: ResMut<Assets<Image>>,
    mut toons: ResMut<Assets<ToonMaterial>>,
    mut cameras: Query<&mut PixelPostProcessSettings>,
) {
    let _ = shaders.insert(&module.0, Shader::from_wesl(shader_module(), MODULE));
    for (image, picture) in [&hero.body, &hero.red, &hero.blue, &hero.cape].into_iter().zip(pictures()) {
        let _ = images.insert(image, picture);
    }
    for (_, material) in toons.iter_mut() {
        material.extension.repaint();
    }
    for mut camera in &mut cameras {
        camera.palette = prepare_palette();
    }
}
