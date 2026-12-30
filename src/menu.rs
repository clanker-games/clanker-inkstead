//! The build menu at the foot of the page: a card a tool, each road drawn as wide as
//! it is beside the others. It is drawn from [`Tab::tools`], so a tool added there has
//! its card.

use engine::buttons::{Align, LOOK, Letters, Look};
use engine::prelude::*;

use crate::build::{CARDS, Tab, Tool};
use crate::needs::Building;
use crate::roads::RoadSize;
use crate::view::{KEYS, PAGE, WORDS, casing, fill};
use crate::{CANVAS, PACES, Tuning, World};

const CARD: Vec2 = vec2(57.0, 45.0);
const GAP: f32 = 3.0;
/// From the panel's rim to its cards.
const RIM: f32 = 5.0;
/// Where the panel ends: over the line of keys.
const FOOT: f32 = 344.0;

const PANEL: Color = Color::hex(0xe8_d5_a8);
pub const CARD_PAPER: Color = Color::hex(0xf7_ee_d6);
const MEADOW: Color = Color::hex(0xb4_c4_84);
const BLUE: Color = Color::hex(0x3f_4a_78);

/// The more room before the card of what removes, which is on every tab.
const APART: f32 = 6.0;

/// How large a tab is over the panel, and one of what sets how fast time goes.
const TAB: Vec2 = vec2(88.0, 14.0);
const PACE: Vec2 = vec2(19.0, 17.0);

fn panel() -> Rect {
    let count = CARDS.len() as f32 + 1.0;
    let wide = count * CARD.x + (count - 1.0) * GAP + APART + 2.0 * RIM;
    let high = CARD.y + 2.0 * RIM;
    Rect::new((CANVAS.0 as f32 - wide) / 2.0, FOOT - high, wide, high)
}

/// Where the card is that has `place` on its tab, and after them that of what removes.
pub fn card(place: usize) -> Rect {
    let panel = panel();
    let apart = if place < CARDS.len() { 0.0 } else { APART };
    let x = panel.x + RIM + place as f32 * (CARD.x + GAP) + apart;
    Rect::new(x, panel.y + RIM, CARD.x, CARD.y)
}

/// Where the card of a tool is, once its tab is open.
pub fn card_of(tool: Tool) -> Rect {
    card(tool.place().map_or(CARDS.len(), |(_, place)| place))
}

/// Where the card is that has roads drawn curved, on the tab of roads.
pub fn curve_card() -> Rect {
    card(Tab::Roads.tools().len())
}

/// Whether a pixel is on that card.
pub fn on_curve(tab: Tab, pixel: (i32, i32)) -> bool {
    tab == Tab::Roads && curve_card().contains(middle(pixel))
}

/// Where the ear of a tab is, over the panel.
pub fn ear(tab: Tab) -> Rect {
    let panel = panel();
    let place = Tab::ALL.iter().position(|&other| other == tab).unwrap_or(0) as f32;
    Rect::new(panel.x + 8.0 + place * (TAB.x + 3.0), panel.y - TAB.y + 1.0, TAB.x, TAB.y)
}

pub fn tab_at(pixel: (i32, i32)) -> Option<Tab> {
    Tab::ALL.into_iter().find(|&tab| ear(tab).contains(middle(pixel)))
}

/// Where the paces of time are, the one that stops it first.
pub fn pace_card(pace: usize) -> Rect {
    let count = PACES.len() as f32;
    let x = CANVAS.0 as f32 - 6.0 - (count - pace as f32) * (PACE.x + 2.0) + 2.0;
    Rect::new(x, 6.0, PACE.x, PACE.y)
}

pub fn pace_at(pixel: (i32, i32)) -> Option<usize> {
    (0..PACES.len()).find(|&pace| pace_card(pace).contains(middle(pixel)))
}

fn middle((x, y): (i32, i32)) -> Vec2 {
    vec2(x as f32 + 0.5, y as f32 + 0.5)
}

/// From the first of a row to the last.
fn across(first: Rect, last: Rect) -> Rect {
    Rect::new(first.x, first.y, last.x + last.w - first.x, first.h)
}

/// Whether a pixel of the canvas is on the menu and not on the ground.
pub fn covers(pixel: (i32, i32)) -> bool {
    panel().contains(middle(pixel))
        || pixel.1 >= FOOT as i32
        // With what is between two leaves, and between two paces.
        || across(ear(Tab::ALL[0]), ear(Tab::ALL[Tab::ALL.len() - 1])).contains(middle(pixel))
        || across(pace_card(0), pace_card(PACES.len() - 1)).contains(middle(pixel))
}

/// The tool whose card a pixel is on, with `tab` open.
pub fn at(tab: Tab, pixel: (i32, i32)) -> Option<Tool> {
    let tools = tab.tools().iter().copied().chain([Tool::TakeUp]);
    tools.into_iter().find(|&tool| card_of(tool).contains(middle(pixel)))
}

/// The rim of `rect`, `wide` across and inside it.
pub fn rim(rect: Rect, wide: f32, color: Color, d: &mut DrawList) {
    let Rect { x, y, w, h } = rect;
    for side in [
        Rect::new(x, y, w, wide),
        Rect::new(x, y + h - wide, w, wide),
        Rect::new(x, y + wide, wide, h - 2.0 * wide),
        Rect::new(x + w - wide, y + wide, wide, h - 2.0 * wide),
    ] {
        d.rect(side, color).tag("menu", 0);
    }
}

fn inset(rect: Rect, by: f32) -> Rect {
    Rect::new(rect.x + by, rect.y + by, rect.w - 2.0 * by, rect.h - 2.0 * by)
}

/// The piece of green on a card, with its road.
fn picture(tool: Tool, on: Rect, tuning: &Tuning, d: &mut DrawList) {
    d.rect(on, MEADOW).tag("menu", 0);
    let middle = on.y + on.h / 2.0;
    match tool {
        Tool::Road(size) => {
            // To the scale of the widest, which leaves some green on either side.
            let widest = RoadSize::ALL
                .iter()
                .fold(1.0, |most: f32, &size| most.max(tuning.road(size).width));
            let wide = (on.h - 4.0) * tuning.road(size).width / widest;
            let strip = |wide: f32| Rect::new(on.x, middle - wide / 2.0, on.w, wide);
            d.rect(strip(wide), casing()).tag("menu", 0);
            d.rect(strip(wide - 2.0), fill(size)).tag("menu", 0);
        }
        Tool::TakeUp => {
            for way in [-1.0, 1.0] {
                let arm = vec2(7.0, 5.0 * way);
                let at = vec2(on.x + on.w / 2.0, middle);
                d.stroke(&[at - arm, at + arm], 2.6, KEYS).tag("menu", 0);
            }
        }
        Tool::Place(building) => building_picture(building, vec2(on.x + on.w / 2.0 + 5.0, on.y + on.h), d),
        Tool::Field => {
            let (at, wide) = (vec2(on.x + 14.0, on.y + 2.0), on.w - 18.0);
            for k in 0..4 {
                let color = [0xe2_b8_4e, 0xd2_a4_3c][k % 2];
                d.rect(Rect::new(at.x, at.y + 3.5 * k as f32, wide, 3.5), Color::hex(color)).tag("menu", 0);
            }
            rim(Rect::new(at.x, at.y, wide, 14.0), 0.8, WORDS, d);
        }
    }
}

/// A building on its card, its foot at `at`.
fn building_picture(building: Building, at: Vec2, d: &mut DrawList) {
    const WALL: Color = Color::hex(0xf0_e3_c2);
    const ROOF: Color = Color::hex(0xb4_56_3a);
    const SLATE: Color = Color::hex(0x5a_6a_90);
    const WOOD: Color = Color::hex(0x8a_62_3e);
    let mut shape = |points: &[(f32, f32)], color: Color| {
        let points: Vec<Vec2> = points.iter().map(|&(x, y)| at + vec2(x, y)).collect();
        d.polygon(&points, color).tag("menu", 0);
        d.stroke(&points, 0.8, WORDS).closed().tag("menu", 0);
    };
    let block = |x: f32, y: f32, w: f32, h: f32| [(x, y), (x + w, y), (x + w, y + h), (x, y + h)];
    match building {
        Building::Well => {
            shape(&block(-7.0, -7.0, 14.0, 6.0), Color::hex(0xc9_c0_b2));
            shape(&block(-6.0, -13.0, 1.6, 6.0), WOOD);
            shape(&block(4.4, -13.0, 1.6, 6.0), WOOD);
            shape(&[(-9.0, -12.0), (0.0, -17.0), (9.0, -12.0)], SLATE);
        }
        Building::Mill => {
            shape(&block(-5.0, -11.0, 10.0, 10.0), WOOD);
            shape(&[(-6.0, -11.0), (0.0, -16.0), (6.0, -11.0)], ROOF);
            for (x, y) in [(8.0, 5.0), (-5.0, 8.0), (-8.0, -5.0), (5.0, -8.0)] {
                let (x, y): (f32, f32) = (x, y);
                shape(&[(0.0, -9.5), (x - y * 0.18, y - 9.5 + x * 0.18), (x + y * 0.18, y - 9.5 - x * 0.18)], WALL);
            }
        }
        Building::Market => {
            for x in [-11.0, -0.8, 9.4] {
                shape(&block(x, -8.0, 1.6, 7.0), WOOD);
            }
            shape(&block(-9.0, -4.5, 18.0, 3.5), WALL);
            for k in 0..6 {
                let x = -12.0 + 4.0 * k as f32;
                let color = if k % 2 == 0 { ROOF } else { WALL };
                shape(&[(x + 2.0 - x * 0.2, -14.0), (x + 5.0 - x * 0.2, -14.0), (x + 4.0, -8.0), (x, -8.0)], color);
            }
        }
        Building::Chapel => {
            shape(&block(-3.0, -8.0, 14.0, 7.0), WALL);
            shape(&[(-3.0, -8.0), (-1.0, -12.5), (9.0, -12.5), (11.0, -8.0)], SLATE);
            shape(&block(-9.0, -11.0, 6.0, 10.0), WALL);
            shape(&[(-10.0, -11.0), (-6.0, -17.0), (-2.0, -11.0)], SLATE);
        }
        Building::Guildhall => {
            shape(&block(-9.0, -9.0, 18.0, 8.0), WALL);
            shape(&[(-11.0, -9.0), (-7.0, -14.0), (7.0, -14.0), (11.0, -9.0)], ROOF);
            shape(&block(-2.0, -15.0, 4.0, 3.0), WALL);
            shape(&[(-3.0, -15.0), (0.0, -17.5), (3.0, -15.0)], SLATE);
            shape(&block(-2.0, -5.0, 4.0, 4.0), WOOD);
        }
        Building::Watermill => {
            shape(&block(-8.0, -9.0, 13.0, 8.0), WALL);
            shape(&[(-10.0, -9.0), (-6.0, -15.0), (3.0, -15.0), (7.0, -9.0)], ROOF);
            let wheel: Vec<(f32, f32)> = (0..10)
                .map(|k| trig::sin_cos(k as f32 / 10.0 * std::f32::consts::TAU))
                .map(|(sin, cos)| (9.0 + 5.5 * cos, -6.5 + 5.5 * sin))
                .collect();
            shape(&wheel, WOOD);
            shape(&[(8.0, -7.5), (10.0, -7.5), (10.0, -5.5), (8.0, -5.5)], WALL);
        }
        Building::Fishery => {
            shape(&[(-10.0, -8.0), (-4.0, -13.0), (4.0, -13.0), (8.0, -10.0), (4.0, -6.0), (-4.0, -4.0)], SLATE);
            shape(&[(7.0, -9.5), (13.0, -14.0), (12.0, -5.0)], SLATE);
            shape(&block(-7.0, -9.5, 1.6, 1.6), WALL);
        }
        Building::Smithy => {
            shape(&block(-6.0, -4.0, 9.0, 3.0), WOOD);
            shape(&[(-12.0, -11.0), (8.0, -11.0), (8.0, -8.5), (2.0, -7.0), (2.0, -4.0), (-5.0, -4.0), (-5.0, -7.0)], SLATE);
        }
        Building::Quarry => {
            shape(&[(-13.0, -1.0), (-9.0, -12.0), (-3.0, -15.0), (2.0, -9.0), (2.0, -1.0)], Color::hex(0xc9_c0_b2));
            shape(&block(3.0, -6.0, 8.0, 5.0), Color::hex(0xe0_d8_ca));
        }
        Building::Inn => {
            shape(&block(-10.0, -8.0, 14.0, 7.0), WALL);
            shape(&[(-12.0, -8.0), (-3.0, -15.5), (6.0, -8.0)], ROOF);
            shape(&block(7.0, -15.0, 1.4, 14.0), WOOD);
            shape(&block(8.4, -14.0, 5.6, 5.5), Color::hex(0xe2_b8_4e));
        }
        Building::Square => {
            shape(&[(-14.0, -1.0), (-9.0, -9.0), (9.0, -9.0), (14.0, -1.0)], Color::hex(0xd5_cc_c0));
            shape(&[(-5.0, -3.5), (-3.0, -7.5), (3.0, -7.5), (5.0, -3.5)], Color::hex(0x8f_b2_bb));
            shape(&block(-0.8, -14.0, 1.6, 9.0), WALL);
        }
        Building::Garden => {
            shape(&[(-14.0, -1.0), (-9.0, -10.0), (9.0, -10.0), (14.0, -1.0)], Color::hex(0x7f_9a_4e));
            for (k, (x, y)) in [(-6.0, -7.0), (3.0, -7.5), (-7.0, -3.5), (0.5, -4.0), (7.5, -4.0)].into_iter().enumerate() {
                let color = [0xb2_44_62, 0xf0_e3_c2, 0x3f_4a_78][k % 3];
                shape(&block(x - 1.6, y - 1.6, 3.2, 3.2), Color::hex(color));
            }
        }
        Building::Orchard => {
            for x in [-8.0, 6.0] {
                shape(&block(x - 0.8, -6.0, 1.6, 5.0), WOOD);
                shape(&[(x - 6.0, -8.0), (x - 3.0, -14.0), (x + 3.0, -14.0), (x + 6.0, -8.0), (x, -5.0)], Color::hex(0x7f_9a_4e));
                shape(&block(x - 2.5, -10.5, 2.0, 2.0), ROOF);
                shape(&block(x + 1.5, -9.0, 2.0, 2.0), ROOF);
            }
        }
        Building::Cross => {
            shape(&block(-6.0, -3.0, 12.0, 2.0), WALL);
            shape(&block(-1.2, -17.0, 2.4, 14.0), WALL);
            shape(&block(-4.5, -14.0, 9.0, 2.4), WALL);
        }
    }
}

pub fn draw(world: &World, d: &mut DrawList) {
    let (build, tuning) = (&world.build, &world.tuning);
    let families = world.town.count().families;
    draw_paces(world, d);
    for tab in Tab::ALL {
        let ear = ear(tab);
        let open = build.tab == tab;
        d.rect(ear, if open { CARD_PAPER } else { PANEL }).tag("menu", 0);
        rim(ear, 1.0, if open { KEYS } else { WORDS }, d);
        let (words, size) = (tab.title(), 9.5);
        let at = vec2(ear.x + (ear.w - words_width(words, size)) / 2.0, ear.y + 2.0);
        d.words(at, words, size, if open { KEYS } else { WORDS });
    }
    let panel = panel();
    d.rect(panel, PANEL).tag("menu", 0);
    rim(panel, 1.0, WORDS, d);
    rim(inset(panel, 2.0), 1.0, BLUE, d);
    let keys = CARDS.iter().map(|(_, mark)| *mark);
    let cards = build.tab.tools().iter().copied().zip(keys).chain([(Tool::TakeUp, "{remove}")]);
    for (place, (tool, key)) in cards.enumerate() {
        let card = card_of(tool);
        paper(card, build.tool == Some(tool), place as u32, d);
        picture(tool, picture_on(card), tuning, d);
        name(card, tool.title(), key, d);
        price(card, tool, world, d);
        // What the town has not earned yet says when it will have.
        if let Tool::Place(building) = tool
            && families < world.town.earned_at(building, tuning)
        {
            d.rect(inset(card, 2.0), CARD_PAPER.with_alpha(130)).tag("menu", 0);
            let on = picture_on(card);
            d.rect(on, PANEL).tag("menu", 0);
            let words = format!("{} families", world.town.earned_at(building, tuning));
            let size = (9.5 * (on.w - 3.0) / words_width(&words, 9.5)).min(9.5);
            d.words(vec2(on.x + (on.w - words_width(&words, size)) / 2.0, on.y + 4.5), &words, size, WORDS);
        }
    }
    if build.tab == Tab::Roads {
        let card = curve_card();
        paper(card, build.curved, CARDS.len() as u32 + 1, d);
        curve_picture(picture_on(card), d);
        name(card, "Curved", "{curved}", d);
    }
}

/// How fast time goes: stopped, as it is, and faster.
fn draw_paces(world: &World, d: &mut DrawList) {
    for pace in 0..PACES.len() {
        let on = pace_card(pace);
        let chosen = world.pace_now() == pace;
        d.rect(on, if chosen { Color::WHITE } else { CARD_PAPER }).tag("pace", pace as u32);
        rim(on, if chosen { 2.0 } else { 1.0 }, if chosen { KEYS } else { WORDS }, d);
        let middle = on.center();
        let ink = if chosen { KEYS } else { WORDS };
        if pace == 0 {
            for x in [-3.5, 1.0] {
                d.rect(Rect::new(middle.x + x, middle.y - 4.0, 2.5, 8.0), ink).tag("pace", 0);
            }
            continue;
        }
        for k in 0..pace {
            let x = middle.x - 2.25 * pace as f32 + 4.5 * k as f32;
            let arrow = [vec2(x, middle.y - 4.0), vec2(x + 4.5, middle.y), vec2(x, middle.y + 4.0)];
            d.polygon(&arrow, ink).tag("pace", pace as u32);
        }
    }
}

/// The paper of a card and its rim, which is red when it is chosen.
fn paper(card: Rect, chosen: bool, id: u32, d: &mut DrawList) {
    d.rect(card, if chosen { Color::WHITE } else { CARD_PAPER })
        .tag("card", id);
    let (color, thick) = if chosen { (KEYS, 2.0) } else { (WORDS, 1.0) };
    rim(card, thick, color, d);
}

fn picture_on(card: Rect) -> Rect {
    Rect::new(card.x + 4.0, card.y + 4.0, card.w - 8.0, 18.0)
}

/// How a piece of gold is drawn, and its size as part of a line of words.
const GOLD: Color = Color::hex(0xe2_b8_4e);
pub const COIN: f32 = 4.0;

/// A piece of gold with its middle at `at`.
pub fn coin(at: Vec2, d: &mut DrawList) {
    let round = |r: f32| -> Vec<Vec2> {
        (0..12).map(|k| at + Vec2::from_angle(k as f32 / 12.0 * std::f32::consts::TAU) * r).collect()
    };
    d.polygon(&round(COIN), WORDS).tag("coin", 0);
    d.polygon(&round(COIN - 0.8), GOLD).tag("coin", 0);
    d.rect(Rect::new(at.x - 0.5, at.y - 1.8, 1.0, 3.6), WORDS).tag("coin", 0);
}

/// What a tool costs, along the foot of its card: a road by the house's length and a
/// field by the square.
fn price(card: Rect, tool: Tool, world: &World, d: &mut DrawList) {
    let (town, tuning) = (&world.town, &world.tuning);
    if !tuning.money {
        return;
    }
    let (price, of) = match tool {
        Tool::Road(size) => (tuning.road(size).gold.round() as u32, " a house"),
        Tool::Field => (tuning.field.gold.round() as u32, " a square"),
        Tool::Place(building) => (town.price(building, tuning), ""),
        Tool::TakeUp => return,
    };
    let size = 9.5;
    let words = if price == 0 { "free".to_string() } else { format!("{price}{of}") };
    let ink = if town.purse.has(price) { WORDS } else { KEYS };
    let room = if price == 0 { 0.0 } else { 2.0 * COIN + 2.0 };
    let at = vec2(card.x + (card.w - room - words_width(&words, size)) / 2.0, card.y + 32.5);
    if price > 0 {
        coin(at + vec2(COIN, 5.5), d);
    }
    d.words(at + vec2(room, 0.0), &words, size, ink);
}

/// A road that bends, on its piece of green.
fn curve_picture(on: Rect, d: &mut DrawList) {
    d.rect(on, MEADOW).tag("menu", 0);
    let bow: Vec<Vec2> = (0..=16)
        .map(|k| {
            let x = k as f32 / 8.0 - 1.0;
            vec2(on.x + on.w * (0.5 + 0.34 * x), on.y + 4.5 + 9.0 * x * x)
        })
        .collect();
    for (wide, color) in [(7.0, casing()), (5.0, fill(RoadSize::Lane))] {
        d.stroke(&bow, wide, color).tag("menu", 0);
    }
}

/// The name on a card, and its key.
fn name(card: Rect, title: &str, key: &'static str, d: &mut DrawList) {
    // The longest is as wide as the card.
    let size = (10.0 * (card.w - 5.0) / words_width(title, 10.0)).min(10.0);
    let wide = words_width(title, size);
    d.words(vec2(card.x + (card.w - wide) / 2.0, card.y + 22.5), title, size, WORDS);
    let look = Look {
        align: Align::Left,
        color: KEYS,
        edge: CARD_PAPER,
        letters: Some(Letters {
            face: &engine::FIGTREE_BOLD,
            size: 11.0,
        }),
        ..LOOK
    };
    // On the picture, where a key of any name has room.
    d.button(vec2(card.x + 7.0, card.y + 8.0), key, &look)
        .tag("menu", 0);
}

/// A slip of paper with words on it by the pointer, its foot at `at`.
pub fn slip(at: Vec2, words: &str, ink: Color, d: &mut DrawList) {
    paper_slip("slip", at, words, ink, d);
}

/// The foot of a slip of words for the pointer at `at`: under it, or over it where the
/// menu would be under the slip.
pub fn slip_foot(at: Vec2) -> Vec2 {
    let foot = at.y + 26.0;
    let over = over();
    // Over the quill, which goes up from the pointer.
    vec2(at.x, if foot > over { (at.y - 25.0).min(over) } else { foot })
}

/// The lowest foot of a slip that is clear of the menu and its leaves.
pub fn over() -> f32 {
    panel().y - TAB.y - 2.0
}

/// One that is told by `tag` in the draw list.
pub fn paper_slip(tag: &'static str, at: Vec2, words: &str, ink: Color, d: &mut DrawList) {
    let size = 11.0;
    let (wide, high) = (words_width(words, size) + 10.0, 15.0);
    let x = (at.x - wide / 2.0).min(CANVAS.0 as f32 - wide - 2.0).max(2.0);
    let y = (at.y - high).clamp(2.0, FOOT - high);
    let rect = Rect::new(x, y, wide, high);
    d.rect(rect, CARD_PAPER).tag(tag, 0);
    rim(rect, 1.0, ink, d);
    d.words(vec2(x + 5.0, y + 2.0), words, size, ink);
}

/// What the keys and the mouse do now: a key, and what it does.
pub fn hints(world: &World) -> Vec<(&'static str, &'static str)> {
    let build = &world.build;
    let mut hints = match (build.tool, &build.draft) {
        (Some(Tool::Road(_)), None) => vec![("drag", "draw a road"), ("right click", "put away")],
        (Some(Tool::Road(_)), Some(draft)) if draft.end.is_some() => {
            let lays = if draft.by_clicks { "lay it and go on" } else { "lay it" };
            vec![("move", "bend it"), ("click", lays), ("right click", "stop")]
        }
        (Some(Tool::Road(_)), Some(draft)) if draft.by_clicks && build.curved => {
            vec![("click", "set its end"), ("right click", "stop")]
        }
        (Some(Tool::Road(_)), Some(draft)) if draft.by_clicks => {
            vec![("click", "end it and go on"), ("right click", "stop")]
        }
        (Some(Tool::Road(_)), Some(_)) => vec![("let go", "end it"), ("right click", "stop")],
        (Some(Tool::TakeUp), _) => vec![("click", "remove a road, a building or a field"), ("right click", "put away")],
        (Some(Tool::Place(building)), _) => {
            let by = match building {
                Building::Watermill | Building::Fishery => "build it at the river",
                Building::Quarry => "build it at the foot of a hill",
                _ => "build it beside a road",
            };
            vec![("click", by), ("right click", "put away")]
        }
        (Some(Tool::Field), _) if build.corner.is_some() => vec![("let go", "sow it"), ("right click", "stop")],
        (Some(Tool::Field), _) => vec![("drag", "lay out a field by a road"), ("right click", "put away")],
        (None, _) => vec![("arrows", "move")],
    };
    hints.push(("wheel", "zoom"));
    hints
}

/// The line along the foot of the page, in the letters of the menu over it.
pub fn draw_hints(world: &World, d: &mut DrawList) {
    let (size, foot) = (10.0, CANVAS.1 as f32);
    d.rect(Rect::new(0.0, foot - 12.0, CANVAS.0 as f32, 12.0), PAGE).tag("hud", 0);
    let mut at = vec2(6.0, foot - 11.0);
    for (key, does) in hints(world) {
        d.bold_words(at, key, size, KEYS);
        at.x += bold_width(key, size) + 4.0;
        d.words(at, does, size, WORDS);
        at.x += words_width(does, size) + 14.0;
    }
    // Last, with its keys last, so that keys of longer names run into nothing.
    d.words(at, "turn", size, WORDS);
    at.x += words_width("turn", size) + 4.0;
    let look = Look {
        align: Align::Left,
        color: KEYS,
        edge: PAGE,
        letters: Some(Letters {
            face: &engine::FIGTREE_BOLD,
            size,
        }),
        ..LOOK
    };
    d.button(at + vec2(0.0, 1.5), "{turn_left}  {turn_right}", &look)
        .tag("hud", 0);
}

/// The quill, its nib on the pointer.
pub fn cursor(at: Vec2, d: &mut DrawList) {
    let of = |points: &[(f32, f32)]| -> Vec<Vec2> {
        points.iter().map(|&(x, y)| at + vec2(x, y)).collect()
    };
    let feather = [
        (1.0, -1.0),
        (3.0, -7.0),
        (6.0, -13.0),
        (12.0, -20.0),
        (18.0, -23.0),
        (17.0, -17.0),
        (13.0, -10.0),
        (7.0, -5.0),
    ];
    d.polygon(&of(&feather), Color::hex(0xfb_f5_e6)).tag("cursor", 0);
    d.stroke(&of(&feather), 1.0, WORDS).closed().tag("cursor", 0);
    d.stroke(&of(&[(0.0, 0.0), (6.0, -8.0), (15.0, -20.0)]), 1.0, WORDS)
        .tag("cursor", 0);
}
