//! Puts new colors on what already stands in the world, after colors.yaml was saved.
//! Everything drawn from now on asks for its color anyway.
use bevy::{
    asset::RenderAssetUsages,
    prelude::*,
    render::render_resource::{Extent3d, TextureDimension, TextureFormat},
};

use super::{
    palette::prepare_palette, pipeline::PixelPostProcessSettings, OrbMaterial, ToonMaterial,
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

/// The pictures his model takes its colors from. A column is one color and its rows
/// are in shadow, normal and in the light. Each dagger has its own.
#[derive(Resource)]
pub(crate) struct HeroPaint {
    pub body: Handle<Image>,
    pub red: Handle<Image>,
    pub blue: Handle<Image>,
}

impl FromWorld for HeroPaint {
    fn from_world(world: &mut World) -> Self {
        let mut images = world.resource_mut::<Assets<Image>>();
        let [body, red, blue] = hero_columns().map(|columns| images.add(picture(columns)));
        Self { body, red, blue }
    }
}

type Column = [Paint; 3];

/// The columns in the order of RAMPS in scarf_rogue.py, which is how the model finds them.
fn hero_columns() -> [[Column; 25]; 3] {
    let c = colors();
    let (h, red, blue) = (&c.hero, &c.red_blade, &c.blue_blade);
    let with = |metal, back, blood, ember, frost, silver| -> [Column; 25] {
        [
            h.soles,
            h.hair_under,
            h.hair,
            h.hair_locks,
            h.hair_shine,
            h.shaded_skin,
            h.knee,
            h.sweater,
            h.folds,
            h.seams,
            h.trousers,
            h.elbow,
            h.scarf,
            h.scarf_dark,
            h.scarf_edge,
            h.skin,
            h.strings,
            h.wraps,
            metal,
            back,
            blood,
            ember,
            frost,
            h.shoes,
            silver,
        ]
    };
    [
        // Of these six only the last is on his clothes.
        with(red.metal, red.back, red.edge, red.glow, blue.glow, h.metal),
        with(
            red.metal, red.back, red.edge, red.glow, blue.glow, red.shine,
        ),
        with(
            blue.metal, blue.back, red.edge, red.glow, blue.glow, blue.edge,
        ),
    ]
}

fn picture(columns: [Column; 25]) -> Image {
    let rows = (0..3).flat_map(|row| columns.map(|column| column[row].0));
    Image::new(
        Extent3d {
            width: 25,
            height: 3,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        rows.flatten().collect(),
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
    mut orbs: ResMut<Assets<OrbMaterial>>,
    mut cameras: Query<&mut PixelPostProcessSettings>,
) {
    let _ = shaders.insert(&module.0, Shader::from_wesl(shader_module(), MODULE));
    for (image, columns) in [&hero.body, &hero.red, &hero.blue]
        .into_iter()
        .zip(hero_columns())
    {
        let _ = images.insert(image, picture(columns));
    }
    for (_, material) in toons.iter_mut() {
        material.extension.repaint();
    }
    for (_, material) in orbs.iter_mut() {
        material.extension.repaint();
    }
    for mut camera in &mut cameras {
        camera.palette = prepare_palette();
    }
}
