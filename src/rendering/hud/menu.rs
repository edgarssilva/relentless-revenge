//! Every menu, painted on its own 640 x 360 picture in front of everything. Mist rolls in
//! from both sides, red from the left and blue from the right, see `canvas.wesl`.
use bevy::{prelude::*, window::PrimaryWindow};

use super::{
    board, ease,
    letters::{BODY, HEADLINE, TITLE},
    pictures,
    pieces::{plain, tones},
    Corner, Pen, Place, H, W,
};
use crate::{
    colors::{colors, Paint},
    game_states::ingame::InGameSet,
    progression::menu::{Menu, Page, Run, Value},
    rendering::{canvas::PixelCanvas, cinematic::Director, plugin::PixelCanvasQuad},
    stats::Blade,
    GameState,
};

/// The words start here, and prices end there.
const LEFT: i32 = 58;
const PRICES: i32 = 212;
const RIGHT: i32 = 478;
const ROWS: i32 = 146;
const STEP: i32 = 20;

#[derive(Component)]
struct Front(Handle<Image>);

pub(super) fn register(app: &mut App) {
    app.add_systems(OnEnter(GameState::InGame), setup)
        .add_systems(
            Update,
            (
                point.before(crate::progression::menu::buttons),
                paint.after(InGameSet::Post),
            )
                .run_if(in_state(GameState::InGame)),
        );
}

fn setup(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let image = images.add(board());
    commands.spawn((
        Front(image.clone()),
        Corner,
        ImageNode::new(image),
        GlobalZIndex(200),
        Node {
            position_type: PositionType::Absolute,
            ..default()
        },
    ));
}

/// The top of every line. What he buys for the next run stands apart from the rest.
fn tops(page: &Page) -> Vec<i32> {
    let mut y = ROWS;
    let mut shop = false;
    page.rows
        .iter()
        .map(|row| {
            if row.shop != shop {
                shop = row.shop;
                // Room for the headline above, and for the hint below.
                y += if shop { 30 } else { 26 };
            }
            y += STEP;
            y - STEP
        })
        .collect()
}

fn row_at(page: &Page, point: Vec2) -> Option<usize> {
    let across = (LEFT as f32 - 26.)..(PRICES as f32 + 8.);
    tops(page).into_iter().position(|top| {
        let down = top as f32 - 7.;
        across.contains(&point.x) && (down..down + STEP as f32).contains(&point.y)
    })
}

/// The line under the mouse. It only takes over when the mouse moves.
fn point(
    mut menu: ResMut<Menu>,
    window: Query<&Window, With<PrimaryWindow>>,
    canvas: Query<&Transform, With<PixelCanvasQuad>>,
    mut last: Local<Option<Vec2>>,
) {
    if !menu.active() {
        return;
    }
    let (Ok(window), Ok(canvas)) = (window.single(), canvas.single()) else {
        return;
    };
    let cursor = window.cursor_position();
    let place = Place::new(window, canvas);
    let hovered = cursor.and_then(|at| row_at(&menu.page, (at - place.corner) / place.pixel()));
    if menu.hovered != hovered {
        menu.hovered = hovered;
    }
    if cursor != *last {
        *last = cursor;
        if let Some(row) = hovered {
            menu.focus_on(row);
        }
    }
}

fn paint(
    time: Res<Time<Real>>,
    menu: Res<Menu>,
    director: Res<Director>,
    front: Query<&Front>,
    canvas: Query<&MeshMaterial2d<PixelCanvas>, With<PixelCanvasQuad>>,
    mut canvases: ResMut<Assets<PixelCanvas>>,
    mut images: ResMut<Assets<Image>>,
    mut open: Local<f32>,
    mut drawn: Local<bool>,
) {
    let goal = f32::from(u8::from(menu.active()));
    *open += (goal - *open) * ease(if goal > 0. { 9. } else { 14. }, time.delta_secs());
    if (goal - *open).abs() < 0.004 {
        *open = goal;
    }
    let mist = Vec2::new(*open, time.elapsed_secs());
    if let Ok(canvas) = canvas.single() {
        let stale = |canvas: &PixelCanvas| canvas.menu.x != mist.x || mist.x > 0.;
        if canvases.get(&canvas.0).is_some_and(stale) {
            if let Some(mut canvas) = canvases.get_mut(&canvas.0) {
                canvas.menu = mist;
            }
        }
    }

    let story = director.boss_name();
    let show = menu.active() && *open > 0.55;
    if !show && story.is_none() && !*drawn {
        return;
    }
    let Some(mut image) = front
        .single()
        .ok()
        .and_then(|front| images.get_mut(&front.0))
    else {
        return;
    };
    let Some(data) = image.data.as_mut() else {
        return;
    };
    data.fill(0);
    *drawn = show || story.is_some();
    let mut pen = Pen(data);
    if show {
        page(&mut pen, &menu.page, menu.focus, menu.settled());
        run(&mut pen, &menu.page.run, menu.page.coins.is_none());
    } else if let Some(name) = story {
        let wide = TITLE.width(name);
        pen.words(&TITLE, (W - wide) / 2, H - 27, name, colors().story.words);
    }
}

/// `settled` goes from zero to one right after he moved to another line.
fn page(pen: &mut Pen, page: &Page, focus: usize, settled: f32) {
    let menus = &colors().menus;
    pen.words(&HEADLINE, LEFT, 72, page.title, menus.white);
    pen.words(&BODY, LEFT + 1, 117, &page.note, menus.quiet);
    let tops = tops(page);
    if let Some((first, coins)) = page.rows.iter().position(|row| row.shop).zip(page.coins) {
        let y = tops[first] - 21;
        pen.words(&BODY, LEFT + 1, y, "FOR THE NEXT RUN", menus.white);
        amount(pen, y, coins, menus.gold);
    }
    for (n, (row, &y)) in page.rows.iter().zip(&tops).enumerate() {
        let on = n == focus;
        let color = match (on, row.open) {
            (true, true) => menus.white,
            (false, true) => menus.quiet,
            (_, false) => menus.faint,
        };
        pen.words(&BODY, LEFT + 1, y, row.label, color);
        match &row.value {
            Value::Nothing => {}
            Value::Gold(price) if row.open => amount(pen, y, *price, menus.gold),
            Value::Gold(price) => amount(pen, y, *price, menus.faint),
            Value::Words(words) => {
                let color = if on { menus.text } else { menus.faint };
                pen.words(&BODY, PRICES - BODY.width(words), y, words, color);
            }
        }
        if on {
            let wide = (17. * settled).round() as i32;
            let end = LEFT + BODY.width(row.label) + 6;
            pen.slash(LEFT - 22, y - 1, wide, 17, menus.red, 1);
            pen.slash(end, y + 7, wide, 17, menus.blue, -1);
        }
    }
    // Under the shop, or under everything when nothing is for sale.
    let last = page.rows.iter().rposition(|row| row.shop);
    let last = last.or(page.rows.len().checked_sub(1));
    if let Some((row, last)) = page.rows.get(focus).zip(last) {
        pen.words(&BODY, LEFT + 1, tops[last] + 23, &row.hint, menus.quiet);
    }
    let mut x = LEFT + 1;
    for (key, what) in &page.keys {
        x = pen.key(x, 326, key, what) + 14;
    }
}

fn amount(pen: &mut Pen, y: i32, gold: u32, color: Paint) {
    let text = format!("{gold} gold");
    pen.words(&BODY, PRICES - BODY.width(&text), y, &text, color);
}

/// What he is made of. His gold stands beside the prices when there are any.
fn run(pen: &mut Pen, run: &Run, gold: bool) {
    let menus = &colors().menus;
    let count = (run.powers.len() + run.items.len()) as i32;
    let step = (170 / count.max(1)).clamp(11, 19);
    let tall = 24 + step * count.max(1) + 12 + 45;
    let mut y = ((H - tall) / 2 - 10).max(40);
    pen.words(&BODY, RIGHT, y, "THIS RUN", menus.white);
    y += 24;
    if count == 0 {
        pen.words(&BODY, RIGHT, y, "No powers yet", menus.faint);
        y += step;
    }
    for &power in &run.powers {
        let blade = power.blade();
        let [_, _, main, _] = tones(blade);
        pen.icon(pictures::power(power), RIGHT, y - 2, main);
        pen.words(&BODY, RIGHT + 18, y, power.name(), menus.text);
        // The same two cuts as the menu: red falls, blue rises.
        let (x, far) = (RIGHT - 13, 7);
        if blade != Blade::Blue {
            pen.slash(x, y + 1, far, far, menus.red, 1);
        }
        if blade != Blade::Red {
            pen.slash(x, y + 5, far, far, menus.blue, -1);
        }
        y += step;
    }
    for &item in &run.items {
        pen.icon(pictures::item(item), RIGHT, y - 2, plain()[2]);
        pen.words(&BODY, RIGHT + 18, y, item.words().0, menus.text);
        y += step;
    }
    y += 12;
    for (what, value, color) in [
        ("Damage", format!("{:.0}", run.damage), menus.text),
        (
            "Critical",
            format!("{:.0}%", run.critical * 100.),
            menus.text,
        ),
        ("Gold", run.gold.to_string(), menus.gold),
    ]
    .into_iter()
    .take(if gold { 3 } else { 2 })
    {
        pen.words(&BODY, RIGHT, y, what, menus.quiet);
        pen.words(&BODY, RIGHT + 107 - BODY.width(&value), y, &value, color);
        y += 15;
    }
}

impl Pen<'_> {
    /// A short cut, thick in the middle: one down for two across, like the edges of the
    /// floor. `wide` of `full` is drawn.
    fn slash(&mut self, x: i32, y: i32, wide: i32, full: i32, tones: [Paint; 4], way: i32) {
        let ink = colors().hud.ink;
        let cut = |n: i32| {
            let part = n as f32 / (full - 1) as f32;
            let most = if full > 9 { 2.2 } else { 1. };
            let tall =
                1 + (most * (std::f32::consts::PI * part).sin().max(0.).powf(0.8)).round() as i32;
            (y + way * (n / 2) - tall / 2, tall)
        };
        for n in 0..wide {
            let (top, tall) = cut(n);
            self.rect(x + n - 1, top - 1, 3, tall + 2, ink);
        }
        let [_, deep, main, light] = tones;
        for n in 0..wide {
            let (top, tall) = cut(n);
            self.rect(x + n, top, 1, tall, main);
            if tall > 1 {
                self.dot(x + n, top, light, 255);
            }
            if tall > 2 {
                self.dot(x + n, top + tall - 1, deep, 255);
            }
        }
    }

    /// A key and what it does. Returns where the next one can start.
    fn key(&mut self, x: i32, y: i32, key: &str, what: &str) -> i32 {
        let menus = &colors().menus;
        let wide = BODY.width(key) + 5;
        self.rect(x - 1, y - 4, wide + 2, 15, colors().hud.ink);
        self.rect(x, y - 3, wide, 12, menus.quiet);
        self.rect(x, y + 9, wide, 1, menus.faint);
        for (left, top, art) in BODY.set(x + 3, y, key) {
            self.stamp(art, left, top, |_| menus.black);
        }
        self.words(&BODY, x + wide + 5, y, what, menus.quiet);
        x + wide + 5 + BODY.width(what)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{player::combat::RunUpgrade, progression::menu::Row};

    #[test]
    fn the_mouse_finds_the_line_it_is_on() {
        let list = Page {
            rows: [false, true, true, false].map(Row::line).into(),
            ..default()
        };
        let tops = tops(&list);
        assert_eq!(tops, [146, 196, 216, 262]);
        for (n, &top) in tops.iter().enumerate() {
            let middle = Vec2::new(LEFT as f32 + 10., top as f32 + 3.);
            assert_eq!(row_at(&list, middle), Some(n));
        }
        assert_eq!(row_at(&list, Vec2::new(320., 150.)), None);
    }

    #[test]
    fn a_full_build_still_fits() {
        let mut data = vec![0; (W * H * 4) as usize];
        let mut powers = crate::progression::RELICS.to_vec();
        powers.extend([
            RunUpgrade::FlipFinisher,
            RunUpgrade::DamagingDash,
            RunUpgrade::ChainHook,
            RunUpgrade::SmokeForm,
        ]);
        let full = Run {
            powers,
            items: crate::player::items::Item::ALL.to_vec(),
            damage: 9999.,
            critical: 1.,
            gold: 1_000_000,
        };
        run(&mut Pen(&mut data), &full, true);
        let lit = |x: i32, y: i32| data[((y * W + x) * 4 + 3) as usize] > 0;
        assert!((0..W).all(|x| !lit(x, H - 1)) && (0..H).all(|y| !lit(W - 1, y)));
    }
}
