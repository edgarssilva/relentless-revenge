use bevy::{prelude::*, render::render_resource::ShaderType};
use turborand::{rng::Rng, SeededCore, TurboRand};

use super::{pipeline::PixelPostProcessSettings, plugin::VIEW_WIDTH};
use crate::{
    colors::{colors, Pick},
    floor::SpawnFloorEntitiesMessage,
    manifest::floor::EnemyPalette,
    map::generation::{MapResource, TILE_SIZE},
};

/// Attach to a prop or a child at its wick, spark or other luminous point.
#[derive(Component, Clone, Copy)]
pub(crate) struct PixelLight {
    pub color: Pick,
    /// Leans this far towards a second color, so a swarm is not all the same.
    pub toward: Option<(Pick, f32)>,
    pub radius: f32, // World units
    pub intensity: f32,
}

impl PixelLight {
    fn linear(&self) -> Vec3 {
        let color = (self.color)(colors()).linear();
        self.toward.map_or(color, |(other, far)| {
            color.lerp(other(colors()).linear(), far)
        })
    }
}

// Values shared with pixel_lights.wesl. Unmarked objects illuminate without a sprite.
#[derive(Component, Clone, Copy, PartialEq)]
#[repr(u32)]
pub(crate) enum Emitter {
    Firefly = 1,
    Flame,
    Wick,
    Spore,
    Ember,
    Star,
}

#[derive(Component)]
pub(super) struct Particle {
    home: Vec3,
    phase: f32,
    speed: f32,
}

// Keep the limit in sync with scene.wesl. The camera only uploads nearby lights.
pub(super) const MAX_LIGHTS: usize = 16;

#[derive(Clone, Copy, Default, ShaderType)]
pub(super) struct LightSample {
    position_radius: Vec4,
    color_intensity: Vec4,
    kind: u32,
}

// Match stone_surface.wesl's seeded value noise at floor generation time.
// Sample broad pockets only. Individual chips and glints stay on the GPU.
fn stone_noise(point: Vec2, seed: u32) -> f32 {
    let cell = point.floor().as_ivec2();
    let local = point - point.floor();
    let t = local * local * (Vec2::splat(3.0) - 2.0 * local);
    let at = |offset: IVec2| {
        let p = cell + offset;
        let mut h =
            (p.x as u32).wrapping_mul(0x85eb_ca6b) ^ (p.y as u32).wrapping_mul(0xc2b2_ae35) ^ seed;
        h = (h ^ (h >> 16)).wrapping_mul(0x7feb_352d);
        h = (h ^ (h >> 15)).wrapping_mul(0x846c_a68b);
        ((h ^ (h >> 16)) & 0x00ff_ffff) as f32 / 16777216.0
    };
    let row = |offset| at(offset) * (1.0 - t.x) + at(offset + IVec2::X) * t.x;
    row(IVec2::ZERO) * (1.0 - t.y) + row(IVec2::Y) * t.y
}

fn source_strength(point: Vec2, seed: u32, region: EnemyPalette) -> f32 {
    let erosion = stone_noise(point / 7.5, seed ^ 29);
    if region == EnemyPalette::Kiln {
        let heat =
            stone_noise(point / (TILE_SIZE * 2.2), seed ^ 157) * 0.72 + erosion * 0.18 + 0.05;
        let cell = (Vec2::new(point.x + point.y, point.x - point.y)
            / Vec2::new(0.424264, 0.734847))
        .floor();
        let flake = stone_noise((cell / Vec2::new(3.0, 2.0)).floor() / 2.4, seed ^ 19);
        let fault = stone_noise(point / 9.0, seed ^ 197) - 0.5
            + (erosion - 0.5) * 0.22
            + (flake - 0.5) * 0.18;
        if fault.abs() > 0.046 {
            return 0.0;
        }
        heat - fault.abs() * 2.0
    } else {
        stone_noise(point / 16.0, seed ^ 331) * 0.60 + erosion * 0.25 + 0.075
    }
}

pub(super) fn spawn_particles(
    mut floors: MessageReader<SpawnFloorEntitiesMessage>,
    map: Res<MapResource>,
    camera: Query<&PixelPostProcessSettings>,
    previous: Query<Entity, With<Particle>>,
    mut commands: Commands,
) {
    let Some(floor) = floors.read().last() else {
        return;
    };
    for particle in &previous {
        commands.entity(particle).despawn();
    }
    if floor.palette == EnemyPalette::Keep {
        return;
    }
    let rng = Rng::with_seed(floor.seed ^ 0x7fa8_32bc);
    let Ok(style) = camera.single() else { return };
    let reservoir = -14.0 + 5.0 * style.tide;
    for room in &map.blueprint.rooms {
        let center = room.pos.as_vec2() * TILE_SIZE;
        let edge = (room.radius as f32 + 0.5) * TILE_SIZE;
        let start = rng.f32() * std::f32::consts::TAU;
        if floor.palette != EnemyPalette::Choir {
            let seed = (floor.seed ^ (floor.seed >> 32)) as u32;
            for sector in 0..10 {
                let angle = start + sector as f32 * std::f32::consts::TAU / 10.0;
                let mut best = 0.0;
                let mut source = center;
                for _ in 0..100 {
                    let dir = Vec2::from_angle(angle + (rng.f32() - 0.5) * 0.55);
                    let point =
                        center + dir * (edge * (0.32 + rng.f32() * 0.65) / dir.abs().max_element());
                    if map.get_tile_at_world_pos(&point).is_none() {
                        continue;
                    }
                    let score = source_strength(point, seed, floor.palette);
                    if score > best {
                        source = point;
                        best = score;
                    }
                }
                let (kind, color) = if floor.palette == EnemyPalette::Kiln {
                    if best < 0.59 - style.kiln_heat * 0.12 {
                        continue;
                    }
                    (Emitter::Ember, (|c| c.lights.embers[0]) as Pick)
                } else {
                    if best < 0.78 - style.tide * 0.12 {
                        continue;
                    }
                    (Emitter::Star, (|c| c.lights.stars[0]) as Pick)
                };
                for _ in 0..rng.usize(1..=2) {
                    let home = source.extend(0.35);
                    commands.spawn((
                        DespawnOnExit(crate::GameState::InGame),
                        Transform::from_translation(home),
                        kind,
                        Particle {
                            home,
                            phase: rng.f32() * 30.0,
                            speed: 0.7 + rng.f32() * 0.7,
                        },
                        PixelLight {
                            color,
                            toward: None,
                            radius: 8.0,
                            intensity: 0.0,
                        },
                    ));
                }
            }
            continue;
        }
        for group in 0..7 {
            let direction = Vec2::from_angle(start + group as f32 * 2.4);
            let outside = group >= 4;
            let reach = if outside {
                edge + 14.0
            } else {
                edge * (0.59 + rng.f32() * 0.26)
            };
            let anchor = center + direction * (reach / direction.abs().max_element());
            if outside && map.get_tile_at_world_pos(&anchor).is_some() {
                continue;
            }
            for _ in 0..rng.usize(1..=3) {
                let offset = Vec2::new(rng.f32() - 0.5, rng.f32() - 0.5) * 16.0;
                let height = if outside { reservoir } else { 0.56 };
                let home = (anchor + offset).extend(height + 2.1 + rng.f32() * 1.8);
                commands.spawn((
                    DespawnOnExit(crate::GameState::InGame),
                    Transform::from_translation(home),
                    Emitter::Firefly,
                    Particle {
                        home,
                        phase: rng.f32() * 30.0,
                        speed: 0.75 + rng.f32() * 0.55,
                    },
                    PixelLight {
                        color: |c| c.lights.fireflies[0],
                        toward: Some((|c| c.lights.fireflies[1], rng.f32())),
                        radius: 8.0,
                        intensity: 0.0,
                    },
                ));
            }
        }
    }
}

pub(super) fn drift(
    time: Res<Time>,
    mut particles: Query<(&Emitter, &Particle, &mut Transform, &mut PixelLight)>,
) {
    let tick = (time.elapsed_secs() * 12.0).floor() / 12.0;
    for (kind, particle, mut transform, mut light) in &mut particles {
        let t = tick * particle.speed + particle.phase;
        if *kind != Emitter::Firefly {
            let age = (t / 2.8).fract();
            let rise = if *kind == Emitter::Ember {
                Vec3::new(t.sin() * 1.2, age * 1.6, age * 10.0)
            } else {
                Vec3::new(t.cos() * 1.6, t.sin() * 1.6, age * 7.0)
            };
            transform.translation = particle.home + rise;
            light.intensity = (age * 7.0).min(1.0) * (1.0 - age).sqrt();
            continue;
        }
        transform.translation = particle.home
            + Vec3::new(
                2.3 * t.sin() + (t * 1.7).cos(),
                2.1 * (t * 0.73).cos(),
                0.8 * (t * 1.4).sin(),
            );
        let pulse = (t * 2.1).sin() * 0.5 + 0.5;
        light.intensity = (0.25 + 0.75 * pulse) * (0.90 + 0.10 * (t * 0.55).cos());
    }
}

pub(super) fn collect(
    time: Res<Time>,
    mut camera: Query<(&GlobalTransform, &mut PixelPostProcessSettings)>,
    lights: Query<(
        &GlobalTransform,
        &PixelLight,
        Has<Particle>,
        Option<&Emitter>,
        Option<&InheritedVisibility>,
    )>,
    mut nearby: Local<Vec<(bool, f32, LightSample)>>,
) {
    let Ok((camera, mut style)) = camera.single_mut() else {
        return;
    };
    nearby.clear();
    for (transform, light, ambient, kind, visibility) in &lights {
        if light.intensity <= 0.0 || light.radius <= 0.0 || visibility.is_some_and(|v| !v.get()) {
            continue;
        }
        let pos = transform.translation();
        let phase = (time.elapsed_secs() * 10.0).floor() + pos.x * 2.3 + pos.y;
        let pulse = match kind {
            Some(Emitter::Flame | Emitter::Wick) => 0.85 + 0.14 * phase.sin(),
            Some(Emitter::Spore) => 0.62 + 0.20 * (phase * 0.18).sin(),
            _ => 1.0,
        };
        let delta = pos - camera.translation();
        let x = delta.dot(*camera.right()).abs();
        let y = delta.dot(*camera.up()).abs();
        if x > VIEW_WIDTH * 0.5 + light.radius
            || y > VIEW_WIDTH * 0.5 * 9.0 / 16.0 + light.radius + 12.0
        {
            continue;
        }
        nearby.push((
            ambient,
            x.max(y * 16.0 / 9.0),
            LightSample {
                kind: kind.map_or(0, |v| *v as u32),
                position_radius: pos.extend(light.radius),
                color_intensity: light.linear().extend(light.intensity * pulse),
            },
        ));
    }
    style.light_count = select_lights(&mut nearby, &mut style.lights);
}

fn select_lights(
    nearby: &mut [(bool, f32, LightSample)],
    lights: &mut [LightSample; MAX_LIGHTS],
) -> u32 {
    // Existing attack meshes take priority over lamps, then ambient particles.
    nearby.sort_by(|a, b| {
        (a.0, a.2.kind != 0)
            .cmp(&(b.0, b.2.kind != 0))
            .then_with(|| a.1.total_cmp(&b.1))
    });
    for (slot, (_, _, sample)) in lights.iter_mut().zip(nearby.iter()) {
        *slot = *sample;
    }
    nearby.len().min(MAX_LIGHTS) as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn props_keep_their_slots_in_a_swarm() {
        let mut lights = [LightSample::default(); MAX_LIGHTS];
        let mut candidates: Vec<_> = (0..MAX_LIGHTS)
            .map(|i| {
                let position = Vec4::X * i as f32;
                (
                    true,
                    position.x,
                    LightSample {
                        position_radius: position,
                        ..default()
                    },
                )
            })
            .collect();
        candidates.push((
            false,
            30.0,
            LightSample {
                position_radius: Vec4::X * 30.0,
                ..default()
            },
        ));
        assert_eq!(
            select_lights(&mut candidates, &mut lights),
            MAX_LIGHTS as u32
        );
        assert_eq!(lights[0].position_radius.x, 30.0);
        assert_eq!(
            lights[MAX_LIGHTS - 1].position_radius.x,
            (MAX_LIGHTS - 2) as f32
        );
        assert_eq!(select_lights(&mut [], &mut lights), 0);
    }
}
