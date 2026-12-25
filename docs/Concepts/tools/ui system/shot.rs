use bevy::{prelude::*, render::view::screenshot::{save_to_disk, Screenshot}};
use crate::{floor::*, player::Player, stats::*, GameState};
pub fn window() -> WindowPlugin { WindowPlugin { primary_window: Some(Window { visible: false, resolution: bevy::window::WindowResolution::new(num("WIDE", 2560) as u32, num("TALL", 1440) as u32).with_scale_factor_override(1.0), ..default() }), ..default() } }
fn num(n: &str, or: usize) -> usize { std::env::var(n).ok().and_then(|d| d.parse().ok()).unwrap_or(or) }
pub fn plugin(app: &mut App) {
    app.add_systems(Update, at_portal.run_if(in_state(GameState::InGame))).add_systems(PreUpdate, keys.after(bevy::input::InputSystems)).add_systems(Last, shoot.run_if(in_state(GameState::InGame)));
}
static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
fn keys(mut keys: ResMut<ButtonInput<KeyCode>>) {
    let n = N.load(std::sync::atomic::Ordering::SeqCst);
    for tap in std::env::var("KEYS").unwrap_or_default().split(',') { if let Some((at, name)) = tap.split_once(':') {
        let code = match name { "Tab" => KeyCode::Tab, "1" => KeyCode::Digit1, "Down" => KeyCode::ArrowDown, "Up" => KeyCode::ArrowUp, "Enter" => KeyCode::Enter, "W" => KeyCode::KeyW, "A" => KeyCode::KeyA, "S" => KeyCode::KeyS, "D" => KeyCode::KeyD, _ => KeyCode::Escape };
        let on = at.parse::<usize>().is_ok_and(|a| (a..a + if ["Tab", "W", "A", "S", "D"].contains(&name) { num("HOLD", 60) } else { 2 }).contains(&n));
        if on { if !keys.pressed(code) { keys.press(code); } } else if keys.pressed(code) { keys.release(code); }
    } }
}
fn shoot(mut cmd: Commands, mut floor: ResMut<FloorResource>, mut req: MessageWriter<TriggerNextFloorMessage>, mut quit: MessageWriter<AppExit>, mut hero: Query<&mut Health, With<Player>>, mut build: Query<&mut crate::player::combat::PlayerCombat>, mut rage: Query<&mut Revenge, With<Player>>) {
    let n = N.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    if n == 60 && num("FLOOR", 0) > 1 { floor.floor = num("FLOOR", 0) as u32 - 1; req.write(TriggerNextFloorMessage); }
    for mut h in &mut hero { if n < num("DIE", 999999) { h.current = h.max; } else { h.current = 0; } }
    if n == 100 && num("LOOT", 0) == 1 { use crate::player::combat::RunUpgrade::*; for mut b in &mut build { for u in [DamagingDash, FlipFinisher, ChainHook, SplitBell, LongBlades, EchoingSteel] { b.grant(u); } } }
    if n > 100 && num("LOOT", 0) == 1 { for mut r in &mut rage { r.amount = r.total * 0.62; r.red = r.total * 0.36; } }
    if n % num("EVERY", 60) == 0 { cmd.spawn(Screenshot::primary_window()).observe(save_to_disk(format!("{}/{n:04}.png", std::env::var("OUT").unwrap()))); }
    if n > num("UNTIL", 600) { quit.write(AppExit::Success); }
}

fn at_portal(floor: Res<FloorResource>, portal: Res<crate::map::walkable::PortalProgress>, mut foes: Query<&mut Health, (With<crate::enemy::Enemy>, Without<Player>)>, mut hero: Query<&mut Transform, With<Player>>) {
    if num("PORTAL", 0) == 0 { return; }
    let n = N.load(std::sync::atomic::Ordering::SeqCst);
    if n > 90 && n < 170 { for mut f in &mut foes { f.current = 0; } }
    if n > num("TAKE", 999999) { if let (Some(piece), Ok(mut hero)) = (floor.relic_offer.first(), hero.single_mut()) { let z = hero.translation.z; hero.translation = (hero.translation.truncate() + (piece.at - hero.translation.truncate()).clamp_length_max(0.6)).extend(z); } }
    if let (Some(to), Ok(mut hero), 260) = (portal.destination, hero.single_mut(), n) { let z = hero.translation.z; hero.translation = (to + Vec2::new(-20., 12.)).extend(z); }
}
