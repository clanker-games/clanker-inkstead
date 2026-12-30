//! What the page tells of the town: how many families there are and what they lack, the
//! one thing worth hearing now, the marks over houses that lack something, and what is
//! under the pointer. It changes nothing.

use engine::prelude::*;

use crate::build::Tool;
use crate::fields::{Crop, Field};
use crate::homes::Kind;
use crate::menu::{CARD_PAPER, COIN, coin, paper_slip, rim};
use crate::needs::{Building, Count, Need, Rank, families};
use crate::people::Walker;
use crate::purse::{Purse, pays};
use crate::town::{GROWING, House, Town};
use crate::view::{KEYS, WORDS};
use crate::{CANVAS, Tuning, World};

/// The color a need is told by, everywhere.
pub const fn color(need: Need) -> Color {
    match need {
        Need::Water => Color::hex(0x2f_5f_9e),
        Need::Bread => Color::hex(0xa8_6a_14),
        Need::Work => Color::hex(0x4d_6b_2c),
        Need::Chapel => Color::hex(0x74_3a_78),
        Need::Comfort => Color::hex(0xb2_44_62),
    }
}

/// A need's sign within `r` of a place: a drop, a loaf, a hammer, a cross or a flower.
pub fn sign(need: Need, at: Vec2, r: f32, ink: Color, d: &mut DrawList) {
    let of = |points: &[(f32, f32)]| -> Vec<Vec2> {
        points.iter().map(|&(x, y)| at + vec2(x, y) * r).collect()
    };
    match need {
        Need::Water => {
            let drop = [
                (0.0, -1.0), (0.3, -0.45), (0.58, 0.05), (0.62, 0.4), (0.4, 0.76), (0.0, 0.9),
                (-0.4, 0.76), (-0.62, 0.4), (-0.58, 0.05), (-0.3, -0.45),
            ];
            d.polygon(&of(&drop), ink).tag("sign", 0);
        }
        Need::Bread => {
            let loaf = [
                (-0.95, 0.35), (-0.9, -0.1), (-0.55, -0.45), (0.0, -0.58), (0.55, -0.45),
                (0.9, -0.1), (0.95, 0.35), (0.75, 0.5), (-0.75, 0.5),
            ];
            d.polygon(&of(&loaf), ink).tag("sign", 0);
            for x in [-0.42, 0.0, 0.42] {
                d.stroke(&of(&[(x - 0.1, -0.32), (x + 0.1, 0.08)]), 0.16 * r, CARD_PAPER).tag("sign", 0);
            }
        }
        Need::Work => {
            d.stroke(&of(&[(-0.62, 0.82), (0.3, -0.25)]), 0.3 * r, ink).tag("sign", 0);
            let head = [(-0.18, -0.62), (0.12, -0.92), (0.92, -0.12), (0.62, 0.18)];
            d.polygon(&of(&head), ink).tag("sign", 0);
        }
        Need::Chapel => {
            d.stroke(&of(&[(0.0, -0.95), (0.0, 0.95)]), 0.32 * r, ink).tag("sign", 0);
            d.stroke(&of(&[(-0.6, -0.32), (0.6, -0.32)]), 0.32 * r, ink).tag("sign", 0);
        }
        Need::Comfort => {
            let round = |middle: Vec2, r: f32| -> Vec<Vec2> {
                (0..8).map(|k| middle + Vec2::from_angle(k as f32 / 8.0 * std::f32::consts::TAU) * r).collect()
            };
            for k in 0..5 {
                let way = Vec2::from_angle((k as f32 / 5.0 - 0.25) * std::f32::consts::TAU);
                d.polygon(&round(at + way * (0.52 * r), 0.42 * r), ink).tag("sign", 0);
            }
            d.polygon(&round(at, 0.28 * r), CARD_PAPER).tag("sign", 0);
        }
    }
}

/// A round of paper with a sign on it.
fn mark(need: Need, at: Vec2, r: f32, edge: Color, d: &mut DrawList) {
    let round = |r: f32| -> Vec<Vec2> {
        (0..14).map(|k| at + Vec2::from_angle(k as f32 / 14.0 * std::f32::consts::TAU) * r).collect()
    };
    d.polygon(&round(r), edge).tag("mark", need as u32);
    d.polygon(&round(r - 1.0), CARD_PAPER).tag("mark", need as u32);
    sign(need, at, r * 0.62, color(need), d);
}

/// The marks over houses: what one must have for more to come to it, always, and with a building in
/// hand what it gives, over those that lack it and more so over those that would get it.
pub fn marks(world: &World, camera: &Camera3, gains: &[u32], d: &mut DrawList) {
    if !world.tuning.needs {
        return;
    }
    let asked = match world.build.tool {
        Some(Tool::Place(building)) => Some(building.gives()),
        _ => None,
    };
    if let Some(need) = asked {
        free_ground(world, need, camera, d);
    }
    let r = 8.0 - 3.0 * world.view.zoom;
    let wants = world.town.rank.wants();
    for house in &world.town.houses {
        if house.kind.room() == 0 || house.age < GROWING {
            continue;
        }
        let gains = gains.contains(&house.id);
        let need = match asked {
            Some(Need::Chapel) if !gains && !house.wants_chapel() => continue,
            Some(Need::Comfort) if !gains => continue,
            Some(need) if gains || !house.met.has(need) && house.families > 0 => need,
            _ => match Need::ALL.into_iter().find(|&need| wants.has(need) && !house.met.has(need)) {
                Some(need) => need,
                None => continue,
            },
        };
        let top = house.at.at_height(house.kind.high() * house.scale + 30.0);
        let Some(at) = camera.project(top, CANVAS) else {
            continue;
        };
        if at.x < -20.0 || at.x > CANVAS.0 as f32 + 20.0 || at.y < -20.0 || at.y > CANVAS.1 as f32 {
            continue;
        }
        if gains {
            mark(need, at, r + 2.0, color(need), d);
        } else {
            mark(need, at, r, KEYS, d);
        }
    }
}

/// Where the ground is free that wants what the building in hand gives.
fn free_ground(world: &World, need: Need, camera: &Camera3, d: &mut DrawList) {
    for place in world.town.wanting.iter().filter(|place| place.need == need) {
        let Some(at) = camera.project(place.at.at_height(20.0), CANVAS) else {
            continue;
        };
        if at.x > -10.0 && at.x < CANVAS.0 as f32 + 10.0 && at.y > 0.0 && at.y < CANVAS.1 as f32 {
            sign(need, at, 5.5, color(need), d);
        }
    }
}

/// The size of its words, and its corner on the canvas.
const SIZE: f32 = 11.0;
const CORNER: Vec2 = vec2(6.0, 6.0);

/// What is told of each need: how many have it, and whether that is too few.
fn parts(town: &Town, count: &Count) -> Vec<(Need, String, bool)> {
    (Need::ALL.into_iter())
        .filter(|&need| {
            let any = || Building::ALL.iter().any(|&of| of.gives() == need && town.placed(of) > 0);
            !matches!(need, Need::Chapel | Need::Comfort) || any()
        })
        .map(|need| {
            let met = count.met[need as usize];
            // Nobody has to have a chapel, or a garden.
            (need, format!("{met}"), met < count.families && !matches!(need, Need::Chapel | Need::Comfort))
        })
        .collect()
}

/// What gold there is, and what comes in in a minute.
fn purse(town: &Town, tuning: &Tuning) -> Option<[String; 2]> {
    let Purse { gold, rate, .. } = town.purse;
    tuning.money.then(|| [gold.to_string(), format!("+{}/min", rate / 100)])
}

fn panel(families: &str, purse: &Option<[String; 2]>, parts: &[(Need, String, bool)]) -> Rect {
    let wide = |words: &str| words_width(words, SIZE);
    let of_parts: f32 = parts.iter().map(|(_, words, _)| 16.0 + wide(words) + 7.0).sum();
    let of_purse = purse.as_ref().map_or(0.0, |[gold, rate]| {
        2.0 * COIN + 3.0 + bold_width(gold, SIZE) + 4.0 + wide(rate) + 12.0
    });
    let long = 7.0 + bold_width(families, SIZE) + 4.0 + wide(LABEL) + 12.0 + of_purse + of_parts;
    Rect::new(CORNER.x, CORNER.y, long, 17.0)
}

const LABEL: &str = "families";

fn told(name: &str, rank: Rank, count: &Count) -> String {
    format!("{name}, {}: {}", rank.name().to_lowercase(), count.families)
}

/// Where the advice ends.
const ADVICE_FOOT: f32 = 41.0;

/// Whether a pixel is on what is told in the corner and not on the ground.
pub fn covers(name: &str, town: &Town, tuning: &Tuning, pixel: (i32, i32)) -> bool {
    let at = vec2(pixel.0 as f32 + 0.5, pixel.1 as f32 + 0.5);
    if !tuning.needs || at.y > ADVICE_FOOT {
        return false;
    }
    let count = town.count();
    let panel = panel(&told(name, town.rank, &count), &purse(town, tuning), &parts(town, &count));
    let advice = town.advice(tuning).map(|(words, _)| {
        let wide = words_width(&words, SIZE) + 10.0;
        Rect::new(CORNER.x, panel.y + panel.h, wide, ADVICE_FOOT - panel.y - panel.h)
    });
    panel.contains(at) || advice.is_some_and(|advice| advice.contains(at))
}

/// The families, how many of them have each need met, and what to hear now.
pub fn draw(world: &World, d: &mut DrawList) {
    if !world.tuning.needs {
        return;
    }
    let count = world.town.count();
    let families = told(&world.name, world.town.rank, &count);
    let parts = parts(&world.town, &count);
    let purse = purse(&world.town, &world.tuning);
    let panel = panel(&families, &purse, &parts);
    d.rect(panel, CARD_PAPER).tag("ledger", 0);
    rim(panel, 1.0, WORDS, d);
    let mut at = vec2(panel.x + 7.0, panel.y + 3.0);
    d.bold_words(at, &families, SIZE, WORDS);
    at.x += bold_width(&families, SIZE) + 4.0;
    d.words(at, LABEL, SIZE, WORDS);
    at.x += words_width(LABEL, SIZE) + 12.0;
    if let Some([gold, rate]) = &purse {
        coin(at + vec2(COIN, 6.0), d);
        at.x += 2.0 * COIN + 3.0;
        d.bold_words(at, gold, SIZE, WORDS);
        at.x += bold_width(gold, SIZE) + 4.0;
        d.words(at, rate, SIZE, WORDS);
        at.x += words_width(rate, SIZE) + 12.0;
    }
    for (need, words, lacks) in &parts {
        sign(*need, at + vec2(5.0, 5.5), 5.5, color(*need), d);
        at.x += 16.0;
        d.words(at, words, SIZE, if *lacks { KEYS } else { WORDS });
        at.x += words_width(words, SIZE) + 7.0;
    }
    if let Some((words, urgent)) = world.town.advice(&world.tuning) {
        let foot = vec2(CORNER.x + words_width(&words, SIZE) / 2.0 + 5.0, ADVICE_FOOT);
        paper_slip("advice", foot, &words, if urgent { KEYS } else { WORDS }, d);
    }
}

/// The house or the building under the pointer, with no tool in hand.
pub fn looked_at(world: &World) -> Option<&House> {
    let over = world.build.over.filter(|_| world.build.tool.is_none() && world.tuning.needs)?;
    world.town.houses.iter().find(|house| house.id == over)
}

/// Who is under the pointer in the street, with no tool in hand.
pub fn met(world: &World) -> Option<&Walker> {
    let at = world.build.hover.filter(|_| world.build.tool.is_none())?;
    world.people.near(at, &world.town)
}

/// The field under the pointer, with no tool in hand.
pub fn field(world: &World) -> Option<&Field> {
    let at = world.build.hover.filter(|_| world.build.tool.is_none())?;
    world.town.field_at(at)
}

/// So many of a thing: `a well`, `2 smithies`.
fn many(name: &str, count: usize) -> String {
    let of_many = |name: &str| match name.strip_suffix('y') {
        Some(name) => format!("{name}ies"),
        None if name.ends_with('s') => format!("{name}es"),
        None => format!("{name}s"),
    };
    match (name, count) {
        ("inn" | "orchard", 1) => format!("an {name}"),
        (_, 1) => format!("a {name}"),
        _ => format!("{count} {}", of_many(name)),
    }
}

fn named(building: Building) -> String {
    Tool::Place(building).title().to_lowercase()
}

/// `a garden`.
pub fn one(building: Building) -> String {
    many(&named(building), 1)
}

/// How many kinds of building are named of those that will go, and the rest counted.
const NAMED: usize = 3;

/// That houses, buildings and fields will go, the first few buildings by their names.
pub fn will_go<'a>(gone: impl Iterator<Item = &'a House>, fields: usize) -> Option<String> {
    let mut counts = [0; Building::ALL.len()];
    let mut homes = 0;
    for house in gone {
        match Building::ALL.iter().position(|&building| building.kind() == house.kind) {
            Some(place) => counts[place] += 1,
            None => homes += 1,
        }
    }
    let mut kinds: Vec<(String, usize)> =
        Building::ALL.iter().map(|&building| named(building)).zip(counts).filter(|&(_, count)| count > 0).collect();
    if kinds.len() > NAMED + 1 {
        let rest = kinds.drain(NAMED..).map(|(_, count)| count).sum();
        kinds.push(("other building".to_string(), rest));
    }
    kinds.extend([("house".to_string(), homes), ("field".to_string(), fields)]);
    let words: Vec<String> =
        kinds.iter().filter(|&&(_, count)| count > 0).map(|(name, count)| many(name, *count)).collect();
    let (last, others) = words.split_last()?;
    let all = if others.is_empty() { last.clone() } else { format!("{} and {last}", others.join(", ")) };
    Some(format!("{all} will go"))
}

/// What a thing costs, and when there will be enough for it if there is not: whether
/// there is, too.
pub fn costs(price: u32, world: &World) -> Option<(String, bool)> {
    if !world.tuning.money {
        return None;
    }
    let wait = world.town.purse.wait(price);
    Some(match (price, wait) {
        (0, _) => ("Free".to_string(), true),
        (_, 0) => (format!("{price} gold"), true),
        (_, 1..60) => (format!("{price} gold, in {} seconds", wait.div_ceil(5) * 5), false),
        (_, 60..90) => (format!("{price} gold, in a minute"), false),
        _ => (format!("{price} gold, in {} minutes", (wait + 30) / 60), false),
    })
}

/// What is told of it.
pub fn about(house: &House, world: &World) -> String {
    let (town, tuning) = (&world.town, &world.tuning);
    if let Some(building) = Building::of(house.kind) {
        let title = Tool::Place(building).title();
        if building == Building::Chapel {
            return format!("{title}: houses in reach, in a better street, grow to three floors");
        }
        if building.gives() == Need::Comfort {
            return format!("{title}: houses in reach have room for more");
        }
        let reach = town.reach(&town.houses, tuning);
        let left = reach.deal(&families(&town.houses)).left;
        let place = town.houses.iter().position(|other| other.id == house.id);
        let (serves, left) = place.map_or((0, 0), |k| (reach.serves[k], left[k]));
        let what = if building == Building::Fishery { "fish" } else { building.gives().name() };
        let words = format!("{title}: {what} for {} of {serves} families", serves - left.min(serves));
        if building == Building::Guildhall {
            return format!("{words}, and room for more in the houses in reach");
        }
        let most = town.mill_most(house, tuning);
        return if building.is_mill() && serves < most && house.age == GROWING {
            format!("{words}, and with more fields for {most}")
        } else {
            words
        };
    }
    let room = house.room();
    if room == 0 {
        return "A barn".to_string();
    }
    let lived = match (house.families, room) {
        (n, _) if house.kind.has_garden() && n > room => format!("{n} families, fed by their garden"),
        (n, _) if house.kind.has_garden() && n > 0 => format!("{n} of {room} families, fed by their garden"),
        (0, _) => "Empty".to_string(),
        (n, 1) => format!("{n} family"),
        // More than there is room for, since what made room for them went.
        (n, _) if n > room => format!("{n} families"),
        (n, _) => format!("{n} of {room} families"),
    };
    let paid = pays(house.families, house.met, house.comforts, &tuning.gold);
    let lived = match (paid + 50) / 100 {
        gold if tuning.money && gold > 0 => format!("{lived}, {gold} gold a minute"),
        _ => lived,
    };
    let next = Need::ALL.into_iter().take(3).find(|&need| !house.met.has(need));
    let grows = matches!(house.kind, Kind::Home(home) if home.floors < home.most);
    match next {
        Some(need) => format!("{lived}, no {}", need.name()),
        None if house.families < room => match house.held {
            Some(need) => format!("{lived}, no {} to spare", need.name()),
            None => format!("{lived}, more to come"),
        },
        None if grows && matches!(house.kind, Kind::Home(home) if home.floors == 2) && !house.met.chapel => {
            format!("{lived}, would grow by a chapel")
        }
        None if grows && matches!(house.kind, Kind::Home(home) if home.floors == 2) && house.comforts == 0 => {
            format!("{lived}, would grow in a better street")
        }
        None if grows => format!("{lived}, soon to grow"),
        None => lived,
    }
}

/// What is told of a field.
pub fn about_field(field: &Field, world: &World) -> String {
    let (town, tuning) = (&world.town, &world.tuning);
    let grows = match field.crop {
        Crop::Wheat => "wheat",
        Crop::Flax => "flax",
        Crop::Cabbage => "cabbages",
    };
    let grain = field.grain(tuning);
    if town.has_mill_by(field.gate, tuning) {
        format!("A field of {grows}, for {grain} families")
    } else {
        format!("A field of {grows}, for {grain} families, but no mill is near it")
    }
}
