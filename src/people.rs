//! The people in the streets: from their doors to the well, the mill, their work and one
//! another, and back. They are what is seen of the town and nothing else: who is served
//! by what is `needs.rs`, no rule reads them, and they have a chance of their own, so
//! that a town is the same without them.

use std::collections::BTreeMap;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::needs::{Building, Door, Need, Walks};
use crate::fields::{Crop, Field};
use crate::roads::Road;
use crate::town::{GROWING, House, Town};
use crate::view::chance;
use crate::{Event, Tuning};

/// The most that are out at once.
const MOST: usize = 220;
/// How many are out for each family.
const EACH: f32 = 0.9;
/// How fast they go, in units a second, and how long a step is.
const PACE: f32 = 64.0;
const STRIDE: f32 = 25.0;
/// From nearer than so far their feet are seen, and their shadows.
const FEET_SEEN: f32 = 2600.0;
/// How far they go to see one another, and the farthest anyone goes.
const VISIT: f32 = 1300.0;
const FARTHEST: f32 = 9000.0;

/// How far a horse is before its cart, and how many who would go to the fields go with one.
const CART: f32 = 105.0;
const CARTS: f32 = 0.15;
/// The most of those at once.
const TEAMS: usize = 3;

/// What one is out for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Errand {
    Need(Need),
    Visit,
    /// To a field, by its id.
    Farm,
    /// With a horse and a cart of grain, from a field to its mill.
    Cart,
    /// Come to live here, or gone to live elsewhere.
    Arrive,
    Leave,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Walker {
    pub id: u32,
    /// The house one is of.
    pub house: u32,
    /// The house or the building one goes to, 0 for the end of a road.
    pub to: u32,
    pub errand: Errand,
    /// Whether it is fish that one goes for, and not bread.
    pub fish: bool,
    /// Where one walks, on the right-hand side of the road, and how long that is.
    pub way: Vec<Vec2>,
    pub long: f32,
    /// How far along it one is.
    pub gone: f32,
    pub back: bool,
    /// The steps one still stays where one went.
    pub stays: u32,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct People {
    pub out: Vec<Walker>,
    rng: Rng,
    ids: u32,
    /// The steps to the next that sets out.
    wait: u32,
}

/// The right-hand side of a way, `share` of the half of each road from its middle.
fn aside(way: &[(Vec2, f32)], share: f32) -> Vec<Vec2> {
    let mut places: Vec<(Vec2, f32)> = Vec::new();
    for &(at, half) in way {
        if places.last().is_none_or(|(last, _)| last.distance(at) > 0.5) {
            places.push((at, half));
        }
    }
    let count = places.len();
    let along = |k: usize| (places[k + 1].0 - places[k].0).normalized();
    (0..count)
        .map(|k| {
            let (at, half) = places[k];
            let (before, after) = (along(k.max(1).min(count - 1) - 1), along(k.min(count - 2)));
            let out = (before + after).normalized();
            // At a corner a little more, so as to stay as far from the middle.
            let more = 1.0 / out.dot(after).max(0.6);
            at + out.perpendicular() * (half * share * more)
        })
        .collect()
}

fn length(way: &[Vec2]) -> f32 {
    way.windows(2).map(|two| two[0].distance(two[1])).sum()
}

impl Walker {
    /// The place `far` along its way.
    fn place(&self, far: f32) -> Vec2 {
        let mut left = far.max(0.0);
        for two in self.way.windows(2) {
            let long = two[0].distance(two[1]);
            if left <= long && long > 0.0 {
                return two[0] + (two[1] - two[0]) * (left / long);
            }
            left -= long;
        }
        *self.way.last().expect("a way has two places")
    }

    /// Where one is, and the way one looks.
    pub fn at(&self) -> (Vec2, f32) {
        // Over a corner one turns, and not at it.
        let (from, to) = (self.place(self.gone - 9.0), self.place((self.gone + 9.0).min(self.long)));
        (self.place(self.gone), (to - from).angle())
    }

    /// Whether one is where nobody sees it: in a house.
    pub fn is_in(&self, town: &Town) -> bool {
        self.stays > 0
            && !matches!(self.errand, Errand::Farm | Errand::Cart)
            && town.houses.iter().find(|house| house.id == self.to).is_none_or(|house| !stands_before(house))
    }

    fn turn_back(&mut self) {
        self.back = true;
        self.stays = 0;
        self.gone = self.long - self.gone;
        // On the other side of the road: by the houses' own ways it is as good.
        self.way.reverse();
    }

    pub fn look(&self) -> &'static str {
        let of = |names: &[&'static str]| names[(chance(self.id, 70) * names.len() as f32) as usize % names.len()];
        match self.errand {
            Errand::Need(Need::Water) => of(&["woman_0", "woman_1", "woman_2", "woman_3", "man_1", "child_0"]),
            Errand::Need(Need::Bread) => of(&["woman_0", "woman_2", "woman_3", "man_2", "child_1", "child_0"]),
            Errand::Need(Need::Work) => of(&["man_0", "man_1", "man_2", "man_3", "woman_1", "merchant"]),
            Errand::Need(Need::Chapel) => of(&["monk", "woman_1", "man_3", "monk", "woman_0"]),
            Errand::Cart => "horse",
            Errand::Farm => of(&["farmer_0", "farmer_1", "farmer_0", "woman_1"]),
            Errand::Visit | Errand::Need(Need::Comfort) => of(&[
                "man_0", "man_1", "man_2", "man_3", "woman_0", "woman_1", "woman_2", "woman_3", "child_0", "child_1",
            ]),
            Errand::Arrive | Errand::Leave => of(&["man_0", "man_2", "man_3", "woman_0", "woman_3"]),
        }
    }

    /// What one carries.
    pub fn carries(&self) -> Option<&'static str> {
        match (self.errand, self.back) {
            // They are too large for a child.
            _ if self.look().starts_with("child") => None,
            (Errand::Need(Need::Water), _) => Some("yoke"),
            (Errand::Need(Need::Bread), true) if self.fish => Some("fish"),
            (Errand::Need(Need::Bread), true) => Some("basket"),
            (Errand::Need(Need::Work), _) if !self.look().starts_with("merchant") => Some("tools"),
            (Errand::Farm, false) => Some("staff"),
            (Errand::Farm, true) => Some("sheaf"),
            (Errand::Arrive | Errand::Leave, _) => Some("sack"),
            _ => None,
        }
    }

    /// One's name and what one is out for, as the page tells it.
    pub fn about(&self, town: &Town) -> String {
        const MEN: [&str; 16] = [
            "Wat", "Hob", "Perkin", "Godwin", "Hugh", "Osbert", "Simon", "Alard", "Tom", "Ralf", "Piers", "Edmund",
            "Gilbert", "Adam", "Jankin", "Miles",
        ];
        const WOMEN: [&str; 16] = [
            "Maud", "Agnes", "Edith", "Alys", "Joan", "Isolde", "Cecily", "Beatrix", "Hawise", "Emma", "Mabel",
            "Rohese", "Avice", "Sybil", "Marjory", "Ellen",
        ];
        let look = self.look();
        let names = if look.starts_with("woman") || look == "child_1" { &WOMEN } else { &MEN };
        let name = names[(chance(self.id, 71) * 16.0) as usize % 16];
        let name = if look == "monk" { format!("Brother {name}") } else { name.to_string() };
        let to = town.houses.iter().find(|house| house.id == self.to);
        let place = to.and_then(|house| Building::of(house.kind)).map(Building::title);
        let place = place.unwrap_or("town").to_lowercase();
        let does = match (self.errand, self.back) {
            (Errand::Need(Need::Water), false) => "going for water".to_string(),
            (Errand::Need(Need::Water), true) => "bringing water home".to_string(),
            (Errand::Need(Need::Bread), false) if place == "fishery" => "off to the fishery for fish".to_string(),
            (Errand::Need(Need::Bread), true) if place == "fishery" => "bringing fish home".to_string(),
            (Errand::Need(Need::Bread), false) => format!("off to the {place} for bread"),
            (Errand::Need(Need::Bread), true) => "bringing bread home".to_string(),
            (Errand::Need(Need::Work), false) => format!("going to work at the {place}"),
            (Errand::Need(Need::Work), true) => "home from work".to_string(),
            (Errand::Need(Need::Chapel), false) => format!("on the way to the {place}"),
            (Errand::Need(Need::Chapel), true) => "home from prayers".to_string(),
            (Errand::Need(Need::Comfort), false) => format!("off to the {place}"),
            (Errand::Need(Need::Comfort), true) => format!("home from the {place}"),
            (Errand::Cart, _) => "carting grain to the mill".to_string(),
            (Errand::Farm, false) => "off to the fields".to_string(),
            (Errand::Farm, true) => "home from the fields".to_string(),
            (Errand::Visit, false) => "off to see a neighbor".to_string(),
            (Errand::Visit, true) => "home from a neighbor's".to_string(),
            (Errand::Arrive, _) => "come to live here".to_string(),
            (Errand::Leave, _) => "moving away".to_string(),
        };
        format!("{name}, {does}")
    }
}

/// Whether one who goes there is seen there, and not gone in.
fn stands_before(house: &House) -> bool {
    is_open(house) || matches!(Building::of(house.kind), Some(Building::Well | Building::Market))
}

/// Whether it is open ground, that one walks into.
fn is_open(house: &House) -> bool {
    use Building::{Cross, Garden, Orchard, Quarry, Square};
    matches!(Building::of(house.kind), Some(Square | Garden | Orchard | Cross | Quarry))
}

/// Before its door, on its own ground, and `side` of the half of that aside.
fn doorstep(house: &House, side: f32) -> Vec2 {
    let slab = house.slab();
    let aside = if stands_before(house) { slab.along * (side * 0.6 * slab.half.x) } else { Vec2::ZERO };
    house.at + house.front() * (slab.half.y - if is_open(house) { 22.0 } else { 12.0 }) + aside
}

impl People {
    pub fn new(seed: u64) -> People {
        People {
            out: Vec::new(),
            rng: Rng::new(seed ^ 0x9e0_91e),
            ids: 0,
            wait: 30,
        }
    }

    /// What was taken away is no longer walked on or to.
    pub fn mend_for(&mut self, town: &Town, news: &[Event]) {
        let changed = |event: &Event| matches!(event, Event::RoadTakenUp { .. } | Event::HouseGone { .. } | Event::FieldGone { .. });
        if news.iter().any(changed) {
            self.mend(town);
        }
    }

    /// One step, after the town's own, whose events are `news`.
    pub fn step(&mut self, town: &Town, tuning: &Tuning, news: &[Event]) {
        self.mend_for(town, news);
        for walker in &mut self.out {
            if walker.stays > 0 {
                walker.stays -= 1;
                if walker.stays == 0 && walker.errand == Errand::Cart {
                    // Unloaded, and that is the end of it.
                    walker.back = true;
                } else if walker.stays == 0 {
                    walker.turn_back();
                    walker.gone = 0.0;
                }
                continue;
            }
            walker.gone += PACE * (0.84 + 0.32 * chance(walker.id, 72)) * DT;
            if walker.gone >= walker.long && !walker.back {
                walker.gone = walker.long;
                walker.stays = match walker.errand {
                    Errand::Arrive | Errand::Leave => 0,
                    _ => 90 + self.rng.index(260) as u32,
                };
                // Who comes to stay is done.
                walker.back = walker.stays == 0;
            }
        }
        self.out.retain(|walker| !(walker.back && walker.gone >= walker.long));

        for event in news {
            match *event {
                Event::FamilyCame { house } => self.moves(house, Errand::Arrive, town, tuning),
                Event::FamilyLeft { house } => self.moves(house, Errand::Leave, town, tuning),
                _ => {}
            }
        }
        self.wait = self.wait.saturating_sub(1);
        if self.wait > 0 {
            return;
        }
        let families = town.houses.iter().map(|house| house.families).sum::<u32>() as f32;
        let want = ((families * EACH) as usize).min(MOST);
        // As they are out for a minute or so, this keeps up.
        self.wait = (1200 / want.max(1) as u32).clamp(4, 90);
        if self.out.len() < want {
            self.sets_out(town, tuning);
        }
    }

    /// Someone sets out from a house taken by chance, for what is met for it or to see
    /// a neighbor.
    fn sets_out(&mut self, town: &Town, tuning: &Tuning) {
        let lived: Vec<&House> =
            town.houses.iter().filter(|house| house.families > 0 && house.age == GROWING).collect();
        if lived.is_empty() {
            return;
        }
        let house = lived[self.rng.index(lived.len())];
        let out = self.out.iter().filter(|walker| walker.house == house.id).count() as u32;
        if out > house.families {
            return;
        }
        let met = Need::ALL.into_iter().filter(|&need| house.by[need as usize] != 0);
        let mut errands: Vec<Errand> = met.map(Errand::Need).collect();
        errands.push(Errand::Visit);
        if !town.fields.is_empty() {
            errands.push(Errand::Farm);
        }
        let errand = errands[self.rng.index(errands.len())];
        if errand == Errand::Farm {
            self.sends_to_a_field(house, town, tuning);
            return;
        }
        let to = match errand {
            Errand::Need(need) => town.houses.iter().find(|other| other.id == house.by[need as usize]),
            _ => {
                let near = |other: &&&House| other.id != house.id && other.at.distance(house.at) < VISIT;
                let near: Vec<&&House> = lived.iter().filter(near).collect();
                (!near.is_empty()).then(|| *near[self.rng.index(near.len())])
            }
        };
        let Some(to) = to else { return };
        let walks = Walks::new(&town.roads, tuning);
        let (Some(from_door), Some(to_door)) = (walks.door(house), walks.door(to)) else {
            return;
        };
        if let Some(way) = walks.way(from_door, to_door, FARTHEST) {
            let side = self.rng.range_f32(-1.0, 1.0);
            self.goes(house.id, to.id, errand, (doorstep(house, 0.0), &way, doorstep(to, side)));
            if let Some(walker) = self.out.last_mut() {
                walker.fish = Building::of(to.kind) == Some(Building::Fishery);
            }
        }
    }

    /// Someone goes to work in the field nearest their house.
    fn sends_to_a_field(&mut self, house: &House, town: &Town, tuning: &Tuning) {
        let near = town.fields.iter().min_by(|a, b| a.at.distance(house.at).total_cmp(&b.at.distance(house.at)));
        let walks = Walks::new(&town.roads, tuning);
        if self.rng.chance(CARTS) {
            self.sends_a_cart(town, &walks, tuning);
            return;
        }
        let Some(field) = near else { return };
        let (Some(from), Some(to)) = (walks.door(house), walks.gate(field.gate)) else { return };
        let Some(way) = walks.way(from, to, 2600.0) else { return };
        let slab = field.slab();
        let part = vec2(self.rng.range_f32(-0.7, 0.7), self.rng.range_f32(-0.6, 0.7));
        let spot = slab.at + slab.along * (part.x * slab.half.x) + field.front() * (part.y * slab.half.y);
        // In at the gate, and from there on over the furrows.
        let gate = field.track().at - (field.gate - field.track().at);
        self.goes(house.id, field.id, Errand::Farm, (doorstep(house, 0.0), &way, gate));
        if let Some(walker) = self.out.last_mut() {
            walker.way.push(spot);
            walker.long = length(&walker.way);
        }
    }

    /// A cart goes from a field of wheat to the nearest mill.
    fn sends_a_cart(&mut self, town: &Town, walks: &Walks, tuning: &Tuning) {
        let sown: Vec<&Field> = town.fields.iter().filter(|field| field.crop == Crop::Wheat).collect();
        if sown.is_empty() {
            return;
        }
        let field = sown[self.rng.index(sown.len())];
        let on_its_way = |walker: &Walker| walker.errand == Errand::Cart && walker.house == field.id;
        let teams = self.out.iter().filter(|walker| walker.errand == Errand::Cart).count();
        if teams >= TEAMS || self.out.iter().any(on_its_way) {
            return;
        }
        let Some(from) = walks.gate(field.gate) else { return };
        let far = walks.far(from, tuning.field.reach);
        let is_mill = |house: &&House| house.age == GROWING && Building::of(house.kind).is_some_and(Building::is_mill);
        let mills = town.houses.iter().filter(is_mill).filter_map(|house| {
            let door = walks.door(house)?;
            Some((walks.between(from, &far, door), house, door))
        });
        let nearest = mills.min_by(|a, b| a.0.total_cmp(&b.0)).filter(|(cost, ..)| *cost <= tuning.field.reach);
        let Some((_, mill, door)) = nearest else { return };
        let Some(way) = walks.way(from, door, FARTHEST) else { return };
        // The horse begins at the gate, with the cart behind it in the field.
        let track = field.track();
        let gate = track.at - (field.gate - track.at);
        let within = gate - (field.gate - gate).normalized() * CART;
        self.goes(field.id, mill.id, Errand::Cart, (within, &way, doorstep(mill, 0.0)));
        if let Some(walker) = self.out.last_mut() {
            walker.gone = CART;
        }
    }

    /// A family comes up the road from the end of one, or goes away by it.
    fn moves(&mut self, house: u32, errand: Errand, town: &Town, tuning: &Tuning) {
        if self.out.len() >= MOST {
            return;
        }
        let Some(house) = town.houses.iter().find(|other| other.id == house) else { return };
        let walks = Walks::new(&town.roads, tuning);
        let Some(door) = walks.door(house) else { return };
        let far = walks.far(door, FARTHEST);
        // The open ends of roads, where the land goes on.
        let mut ends: Vec<Door> = Vec::new();
        for (k, road) in town.roads.iter().enumerate() {
            let open = road.open(&town.roads);
            for (open, along) in open.into_iter().zip([0.0, road.line().length()]) {
                let end = Door { road: k, along };
                if open && walks.between(door, &far, end) <= FARTHEST {
                    ends.push(end);
                }
            }
        }
        if ends.is_empty() {
            return;
        }
        let end = ends[self.rng.index(ends.len())];
        let Some(way) = walks.way(end, door, FARTHEST) else { return };
        let from = way[0].0;
        self.goes(house.id, 0, errand, (from, &way, doorstep(house, 0.0)));
        if let Some(walker) = self.out.last_mut().filter(|_| errand == Errand::Leave) {
            walker.way.reverse();
        }
    }

    fn goes(&mut self, house: u32, to: u32, errand: Errand, (from, way, end): (Vec2, &[(Vec2, f32)], Vec2)) {
        let share = self.rng.range_f32(0.22, 0.66);
        let mut places = vec![from];
        if way.first().zip(way.last()).is_some_and(|(a, b)| a.0.distance(b.0) > 1.0) {
            places.extend(aside(way, share));
        }
        places.push(end);
        let long = length(&places);
        self.ids += 1;
        self.out.push(Walker {
            id: self.ids,
            house,
            to,
            errand,
            fish: false,
            way: places,
            long,
            gone: 0.0,
            back: false,
            stays: 0,
        });
    }

    /// After a road or a house went: who is on ground that is no road any more, or comes
    /// from a house that is gone, is no longer there, and who goes to one turns back.
    fn mend(&mut self, town: &Town) {
        let stands = |id: u32| {
            town.houses.iter().any(|house| house.id == id) || town.fields.iter().any(|field| field.id == id)
        };
        let lines: Vec<_> = town.roads.iter().map(|road: &Road| (road.line(), road.width / 2.0)).collect();
        let on = |at: &Vec2| lines.iter().any(|(line, half)| line.off(*at) < half + 30.0);
        self.out.retain_mut(|walker| {
            if walker.errand != Errand::Leave && !stands(walker.house) {
                return false;
            }
            // The two ends of a way are doorsteps, or at a field its gate and a place in it,
            // and all else is on a road.
            let inside = |at: &Vec2| town.fields.iter().any(|field| field.slab().grown(8.0).holds(*at));
            let count = walker.way.len();
            let on = |at: &Vec2| on(at) || walker.errand == Errand::Farm && inside(at);
            if count > 2 && !walker.way[1..count - 1].iter().all(on) {
                return false;
            }
            if walker.errand == Errand::Cart && !stands(walker.to) {
                return false;
            }
            if walker.to != 0 && !stands(walker.to) && !walker.back {
                walker.turn_back();
            }
            true
        });
    }

    /// The one within a little of a place on the ground.
    pub fn near(&self, at: Vec2, town: &Town) -> Option<&Walker> {
        let seen = self.out.iter().filter(|walker| !walker.is_in(town));
        seen.map(|walker| (walker.at().0.distance(at), walker))
            .filter(|(far, _)| *far < 26.0)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, walker)| walker)
    }
}

/// The shoes under a robe, from its middle.
const SHOE: f32 = 5.0;

/// Who is out, from `far` off: from too far to see a foot nobody has shoes, and nobody casts
/// a shadow, which is most of what they cost.
pub fn draw(people: &People, town: &Town, far: f32, d: &mut DrawList) {
    let near = far < FEET_SEEN;
    let mut all: BTreeMap<&'static str, Vec<(Vec3, Turn3, f32, u32)>> = BTreeMap::new();
    let mut put = |name: &'static str, at: Vec3, turn: Turn3, scale: f32, id: u32| {
        all.entry(name).or_default().push((at, turn, scale, id));
    };
    for walker in people.out.iter().filter(|walker| !walker.is_in(town)) {
        let (at, heading) = walker.at();
        let still = walker.stays > 0;
        let look = walker.look();
        if walker.errand == Errand::Cart {
            // It is as large as it will be once it is out of the field, and until it is unloaded.
            let grown = ((walker.gone - CART) / 30.0).clamp(0.1, 1.0);
            let left = if still { (walker.stays as f32 / 20.0).clamp(0.1, 1.0) } else { 1.0 };
            let behind = walker.place(walker.gone - CART);
            let size = grown.min(left);
            let bob = if still { 0.0 } else { trig::sin(walker.gone / STRIDE * std::f32::consts::PI).abs() };
            put(look, at.at_height(0.6 + 1.5 * bob), Turn3::about_z(heading), size, walker.id);
            put("handcart_load", behind.at_height(0.6), Turn3::about_z((at - behind).angle()), size, walker.id);
            continue;
        }
        // A child is this much of a grown one, and the legs of a farmer are seen, which
        // shoes on a longer step would leave.
        let size: f32 = if look.starts_with("child") { 0.6 } else { 1.0 };
        let step = if look.starts_with("farmer") { 4.0 } else { 9.0 * size };
        // A step is half a turn of the legs.
        let (sin, cos) = trig::sin_cos(walker.gone / (STRIDE * size.sqrt()) * std::f32::consts::PI);
        let (sin, cos) = if still { (0.0, 0.0) } else { (sin, cos) };
        let faces = Turn3::about_z(heading);
        let sways = faces * Turn3::about(vec3(1.0, 0.0, 0.0), sin * 0.05);
        let body = at.at_height(0.6 + 1.8 * cos.abs());
        put(look, body, sways, 1.0, walker.id);
        if let Some(name) = walker.carries() {
            put(name, body, sways, 1.0, walker.id);
        }
        for side in [-1.0, 1.0].into_iter().filter(|_| near) {
            let ahead = sin * side * step;
            let up = (cos * side).max(0.0) * 3.5 * size;
            let foot = at.at_height(0.6 + up) + faces.apply(vec3(ahead, side * SHOE * size, 0.0));
            put("shoe", foot, faces, size, walker.id);
        }
    }
    for (name, places) in all {
        let small = name == "shoe";
        for (at, turn, scale, id) in places {
            let solid = d.solid(name, at).orient(turn).scale(scale);
            let solid = if small || !near { solid.no_shadow() } else { solid };
            solid.tag("person", id);
        }
    }
}
