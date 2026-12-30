//! The hand of the player: the tool taken from the build menu, the road being drawn,
//! and what a press of the mouse does. A road is drawn from a press to where the
//! button is let go, or by a click at each of its corners. A curved one is then bent by
//! moving the mouse, and a click more lays it. A building is placed by a click.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::curve::Curve;
use crate::fields::Patch;
use crate::ground::from_middle;
use crate::ledger;
use crate::menu;
use crate::needs::Building;
use crate::roads::{self, Plan, Refusal, RoadSize};
use crate::site::{Site, Unfit};
use crate::town::{House, Town};
use crate::{Event, Tuning, World};

/// What the hand can hold: a card of the build menu each.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tool {
    Road(RoadSize),
    TakeUp,
    Place(Building),
    Field,
}

impl Tool {
    /// Every one of them, tab by tab, and last what removes, which is on every tab.
    pub fn all() -> impl Iterator<Item = Tool> {
        Tab::ALL.into_iter().flat_map(|tab| tab.tools().iter().copied()).chain([Tool::TakeUp])
    }

    pub fn title(self) -> &'static str {
        match self {
            Tool::Road(RoadSize::Path) => "Footpath",
            Tool::Road(RoadSize::Lane) => "Lane",
            Tool::Road(RoadSize::Street) => "High street",
            Tool::TakeUp => "Remove",
            Tool::Place(building) => building.title(),
            Tool::Field => "Field",
        }
    }

    /// The tab its card is on, and its place there. What removes has none.
    pub fn place(self) -> Option<(Tab, usize)> {
        Tab::ALL.into_iter().find_map(|tab| Some((tab, tab.tools().iter().position(|&tool| tool == self)?)))
    }
}

/// A leaf of the build menu. A tool added to its tools has a card and a key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tab {
    #[default]
    Roads,
    Food,
    Work,
    Comfort,
}

impl Tab {
    pub const ALL: [Tab; 4] = [Tab::Roads, Tab::Food, Tab::Work, Tab::Comfort];

    pub fn title(self) -> &'static str {
        match self {
            Tab::Roads => "Roads",
            Tab::Food => "Water and bread",
            Tab::Work => "Work",
            Tab::Comfort => "Comforts",
        }
    }

    /// As many as there are [`CARDS`] at the most, and of roads one less: the last is for
    /// the card that has them curved.
    pub fn tools(self) -> &'static [Tool] {
        match self {
            Tab::Roads => {
                &[Tool::Road(RoadSize::Path), Tool::Road(RoadSize::Lane), Tool::Road(RoadSize::Street)]
            }
            Tab::Food => &[
                Tool::Place(Building::Well),
                Tool::Place(Building::Mill),
                Tool::Field,
                Tool::Place(Building::Fishery),
                Tool::Place(Building::Watermill),
            ],
            Tab::Work => &[
                Tool::Place(Building::Market),
                Tool::Place(Building::Smithy),
                Tool::Place(Building::Quarry),
                Tool::Place(Building::Guildhall),
            ],
            Tab::Comfort => &[
                Tool::Place(Building::Cross),
                Tool::Place(Building::Garden),
                Tool::Place(Building::Orchard),
                Tool::Place(Building::Inn),
                Tool::Place(Building::Chapel),
                Tool::Place(Building::Square),
            ],
        }
    }

    fn next(self) -> Tab {
        let place = Tab::ALL.iter().position(|&tab| tab == self).unwrap_or(0);
        Tab::ALL[(place + 1) % Tab::ALL.len()]
    }
}

/// The keys of the cards of a tab, from the left, and their marks in text.
pub const CARDS: [(Act, &str); 6] = [
    (Act::of(World::ACTIONS, "card_1"), "{card_1}"),
    (Act::of(World::ACTIONS, "card_2"), "{card_2}"),
    (Act::of(World::ACTIONS, "card_3"), "{card_3}"),
    (Act::of(World::ACTIONS, "card_4"), "{card_4}"),
    (Act::of(World::ACTIONS, "card_5"), "{card_5}"),
    (Act::of(World::ACTIONS, "card_6"), "{card_6}"),
];
const NEXT_TAB: Act = Act::of(World::ACTIONS, "next_tab");
const REMOVE: Act = Act::of(World::ACTIONS, "remove");
const CURVED: Act = Act::of(World::ACTIONS, "curved");

/// How far the pointer moves with the button down before it is a drag, in canvas
/// pixels.
const DRAG: i32 = 5;
/// How far it moves on the ground, by a turn of the view say, before it is one.
const DRAG_GROUND: f32 = 90.0;
/// How far it goes on the ground from a building just placed before the next is shown.
const REST: f32 = 40.0;
/// The steps a refusal is told for.
const TOLD: u32 = 110;

/// A road being drawn.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Draft {
    pub from: Vec2,
    /// Where on the canvas the button went down, and on the ground.
    pub pressed: (i32, i32),
    pub ground: Vec2,
    /// Whether the end has been elsewhere since, by the hand or by the view.
    pub dragged: bool,
    /// Whether it was a click, so that the next one ends the road and begins another
    /// there.
    pub by_clicks: bool,
    /// Of a curved road, its other end, once that is set, and the ground that was
    /// under the pointer then: it bends as the pointer goes from there.
    pub end: Option<(Vec2, Vec2)>,
}

/// Whether a road that is refused for it straight is refused for it however it bends.
fn ends_it(why: Refusal) -> bool {
    matches!(why, Refusal::Short | Refusal::OffTheGreen | Refusal::InWater)
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Build {
    /// The leaf of the menu that is open.
    pub tab: Tab,
    pub tool: Option<Tool>,
    pub draft: Option<Draft>,
    /// Whether roads are drawn curved.
    pub curved: bool,
    /// Where a field that is being laid out was begun.
    pub corner: Option<Vec2>,
    /// The place on the ground under the pointer, and none over the menu.
    pub hover: Option<Vec2>,
    /// The house or the building that is seen under the pointer.
    pub over: Option<u32>,
    /// Where the pointer was when a building was placed, until it goes on from there.
    pub placed: Option<Vec2>,
    /// Why the last road was not laid, and the steps it is still told for.
    pub refused: Option<(Refusal, u32)>,
    /// Why the last building was not placed, and the same.
    pub unfit: Option<(Unfit, u32)>,
}

impl Build {
    /// The road as it would be laid now, while one is drawn.
    pub fn plan(&self, town: &Town, tuning: &Tuning) -> Option<Plan> {
        self.plan_to(self.hover, town, tuning)
    }

    fn plan_to(&self, to: Option<Vec2>, town: &Town, tuning: &Tuning) -> Option<Plan> {
        let (Some(Tool::Road(size)), Some(draft), Some(to)) = (self.tool, &self.draft, to) else {
            return None;
        };
        let width = tuning.road(size).width;
        let roads = &town.roads;
        let Some((end, ground)) = draft.end else {
            let mut plan = roads::plan(roads, size, width, draft.from, to).priced(tuning);
            if !self.curved {
                return Some(town.over(plan));
            }
            // What a bend may cure is not told, and does not hide what the river says.
            plan.refusal = plan.refusal.filter(|&why| ends_it(why));
            plan = town.over(plan);
            plan.refusal = plan.refusal.filter(|&why| ends_it(why));
            return Some(plan);
        };
        let ends = [draft.from, end].map(|place| roads::snap(roads, place, width));
        let curve: Curve = roads::bent(roads, ends[0], ends[1], to - ground);
        Some(town.over(roads::plan_along(roads, size, width, curve).priced(tuning)))
    }

    /// Where a road would begin, when none is drawn yet.
    pub fn start(&self, town: &Town, tuning: &Tuning) -> Option<(Vec2, f32)> {
        let (Some(Tool::Road(size)), None, Some(at)) = (self.tool, &self.draft, self.hover) else {
            return None;
        };
        let width = tuning.road(size).width;
        let at = roads::snap(&town.roads, at, width);
        (from_middle(at) <= roads::ROAD_REACH).then_some((at, width))
    }

    /// The piece of road a press would take up.
    pub fn doomed(&self, town: &Town) -> Option<u32> {
        let (Some(Tool::TakeUp), Some(at), None) = (self.tool, self.hover, self.doomed_building(town)) else {
            return None;
        };
        roads::road_at(&town.roads, at).map(|road| road.id)
    }

    /// The building a press would take away.
    pub fn doomed_building<'a>(&self, town: &'a Town) -> Option<&'a House> {
        let over = self.over.filter(|_| self.tool == Some(Tool::TakeUp))?;
        town.houses.iter().find(|house| house.id == over && Building::of(house.kind).is_some())
    }

    /// The field as it would be laid out now: a plain one until one is drawn.
    pub fn patch(&self, town: &Town, tuning: &Tuning) -> Option<Patch> {
        let (Some(Tool::Field), Some(at)) = (self.tool, self.hover) else {
            return None;
        };
        let patch = match self.corner {
            Some(from) if from.distance(at) > DRAG_GROUND => town.patch(from, Some(at)),
            Some(from) => town.patch(from, None),
            None => town.patch(at, None),
        };
        Some(patch.priced(tuning))
    }

    /// The same, to be shown: not over the one that was laid out just now.
    pub fn shown_patch(&self, town: &Town, tuning: &Tuning) -> Option<Patch> {
        self.patch(town, tuning).filter(|_| self.placed.is_none() || self.unfit.is_some())
    }

    /// Why the field that was drawn just now was not laid out.
    pub fn refused_field(&self) -> Option<Unfit> {
        self.unfit.filter(|_| self.tool == Some(Tool::Field) && self.corner.is_none()).map(|(why, _)| why)
    }

    /// The field a press would give up.
    pub fn doomed_field(&self, town: &Town) -> Option<u32> {
        let (Some(Tool::TakeUp), Some(at)) = (self.tool, self.hover) else {
            return None;
        };
        let other = self.doomed_building(town).is_some() || self.doomed(town).is_some();
        town.field_at(at).filter(|_| !other).map(|field| field.id)
    }

    /// The building in hand as it would be placed now.
    pub fn site(&self, town: &Town, tuning: &Tuning) -> Option<Site> {
        let (Some(Tool::Place(building)), Some(at)) = (self.tool, self.hover) else {
            return None;
        };
        Some(town.site(building, at, tuning))
    }

    /// The same, to be shown: not over the one that was placed just now, but for one
    /// more press there, which is told why it does nothing.
    pub fn shown_site(&self, town: &Town, tuning: &Tuning) -> Option<Site> {
        self.site(town, tuning).filter(|_| self.placed.is_none() || self.unfit.is_some())
    }

    fn take(&mut self, tool: Option<Tool>) {
        // A road drawn from here goes on in the other size.
        let drawn = matches!((self.tool, tool), (Some(Tool::Road(_)), Some(Tool::Road(_))));
        if !drawn {
            self.draft = None;
        }
        self.corner = None;
        self.tool = tool;
        self.placed = None;
        self.refused = None;
        self.unfit = None;
    }

    /// One step: `hover` is the ground under the pointer and `over` the house, as the
    /// player saw them.
    pub fn step(
        &mut self,
        input: &Input,
        prev: &Input,
        (hover, over): (Option<Vec2>, Option<u32>),
        (name, town, tuning): (&str, &mut Town, &Tuning),
        events: &mut Vec<Event>,
    ) {
        let (tool, tab, curved) = (self.tool, self.tab, self.curved);
        self.act(input, prev, (hover, over), (name, town, tuning), events);
        if self.tab != tab {
            events.push(Event::LeafTurned);
        } else if self.tool != tool || self.curved != curved {
            events.push(Event::ToolTaken);
        }
    }

    fn act(
        &mut self,
        input: &Input,
        prev: &Input,
        (hover, over): (Option<Vec2>, Option<u32>),
        (name, town, tuning): (&str, &mut Town, &Tuning),
        events: &mut Vec<Event>,
    ) {
        let pressed = input.newly_pressed(prev);
        self.refused = self.refused.and_then(|(why, left)| Some((why, left.checked_sub(1)?)));
        self.unfit = self.unfit.and_then(|(why, left)| Some((why, left.checked_sub(1)?)));

        if pressed.held(NEXT_TAB) {
            self.tab = self.tab.next();
        }
        let keyed = CARDS.iter().zip(self.tab.tools()).find(|((act, _), _)| pressed.held(*act));
        let keyed = keyed.map(|(_, &tool)| tool).or(pressed.held(REMOVE).then_some(Tool::TakeUp));
        if let Some(tool) = keyed {
            self.take((self.tool != Some(tool)).then_some(tool));
        }

        // A road that waits for its bend has the whole of the canvas, the menu too: to
        // bend it toward the foot of the page the pointer goes there.
        let bending = self.draft.as_ref().is_some_and(|draft| draft.end.is_some());
        let on_curve = !bending && input.pointer.is_some_and(|pixel| menu::on_curve(self.tab, pixel));
        if pressed.held(CURVED) || pressed.mouse_left && on_curve {
            self.curved = !self.curved;
            // One that waits for its bend is given up.
            self.draft = self.draft.take().filter(|draft| draft.end.is_none());
        }

        let card = input.pointer.and_then(|pixel| menu::at(self.tab, pixel));
        // A road that is drawn goes on under what is told in the corner.
        let drawn = self.draft.is_some() || self.corner.is_some();
        let covered = |pixel| menu::covers(pixel) || !drawn && ledger::covers(name, town, tuning, pixel);
        let on_menu = !bending && input.pointer.is_some_and(covered);
        // What the player saw as the button was let go.
        let shown = self.hover;
        self.hover = if on_menu { None } else { hover };
        self.over = if on_menu { None } else { over };
        let near = |from: Vec2| self.hover.is_some_and(|at| at.distance(from) < REST);
        self.placed = self.placed.filter(|&from| near(from));

        if pressed.mouse_left && on_menu {
            if let Some(tab) = input.pointer.and_then(menu::tab_at) {
                self.tab = tab;
            } else if let Some(tool) = card {
                self.take((self.tool != Some(tool)).then_some(tool));
            }
            return;
        }
        // The right button lets go of the road, and with none drawn, of the tool.
        if pressed.mouse_right {
            if self.draft.is_some() || self.corner.is_some() {
                self.draft = None;
                self.corner = None;
                self.refused = None;
            } else {
                self.take(None);
            }
            return;
        }
        match self.tool {
            Some(Tool::Road(_)) => self.draw_road(input, prev, shown, (town, tuning), events),
            Some(Tool::TakeUp) if pressed.mouse_left => {
                if let Some(id) = self.doomed(town) {
                    town.take_up(id, events);
                } else if let Some(id) = self.doomed_building(town).map(|house| house.id) {
                    town.take_down(id, events);
                } else if let Some(id) = self.doomed_field(town) {
                    town.leave(id, events);
                }
            }
            Some(Tool::Field) => {
                if pressed.mouse_left {
                    self.corner = self.hover;
                    self.unfit = None;
                } else if !input.mouse_left && prev.mouse_left && self.corner.is_some() {
                    // To where it was last shown.
                    self.hover = self.hover.or(shown);
                    let patch = self.patch(town, tuning);
                    self.corner = None;
                    let Some(patch) = patch else { return };
                    let unfit = patch.unfit.or((!town.purse.has(patch.price)).then_some(Unfit::Gold));
                    self.unfit = unfit.map(|why| (why, TOLD));
                    match unfit {
                        Some(why) => events.push(Event::NotPlaced { why }),
                        None => {
                            town.sow(&patch, events);
                            self.placed = self.hover;
                        }
                    }
                }
            }
            Some(Tool::Place(_)) if pressed.mouse_left => {
                let Some(site) = self.site(town, tuning) else { return };
                let unfit = site.unfit.or((!town.purse.has(site.price)).then_some(Unfit::Gold));
                self.unfit = unfit.map(|why| (why, TOLD));
                match unfit {
                    Some(why) => events.push(Event::NotPlaced { why }),
                    None => {
                        town.place(&site, events);
                        self.placed = self.hover;
                    }
                }
            }
            _ => {}
        }
    }

    fn draw_road(
        &mut self,
        input: &Input,
        prev: &Input,
        shown: Option<Vec2>,
        (town, tuning): (&mut Town, &Tuning),
        events: &mut Vec<Event>,
    ) {
        let down = input.mouse_left && !prev.mouse_left;
        let up = !input.mouse_left && prev.mouse_left;
        let Some(draft) = &mut self.draft else {
            let (true, Some(pressed), Some(ground)) = (down, input.pointer, self.hover) else {
                return;
            };
            let Some((from, _)) = self.start(town, tuning) else {
                self.refuse(Refusal::OffTheGreen, events);
                return;
            };
            self.refused = None;
            self.draft = Some(Draft {
                from,
                pressed,
                ground,
                dragged: false,
                by_clicks: false,
                end: None,
            });
            return;
        };
        if draft.end.is_some() {
            if down
                && let Some(plan) = self.plan(town, tuning)
                && self.lay(&plan, town, events)
            {
                self.go_on_from(plan.curve.to);
            }
        } else if draft.by_clicks {
            if down && let Some(plan) = self.plan(town, tuning) {
                if self.curved {
                    self.set_end(&plan, events);
                } else if self.lay(&plan, town, events) {
                    self.go_on_from(plan.curve.to);
                }
            }
        } else if up {
            if input.pointer.is_some() && !draft.dragged {
                draft.by_clicks = true;
                return;
            }
            // To where it was drawn, and not to where the pointer is now: a menu may
            // have been open between the two.
            if let Some(plan) = self.plan_to(shown, town, tuning) {
                if self.curved && self.set_end(&plan, events) {
                    return;
                }
                if !self.curved {
                    self.lay(&plan, town, events);
                }
            }
            self.draft = None;
        } else {
            let (x0, y0) = draft.pressed;
            let by_hand = (input.pointer)
                .is_some_and(|(x, y)| (x - x0).abs().max((y - y0).abs()) > DRAG);
            let by_view = self.hover.is_some_and(|at| at.distance(draft.ground) > DRAG_GROUND);
            draft.dragged |= by_hand || by_view;
        }
    }

    /// After a road is laid: drawn by clicks, the next begins where it ends.
    fn go_on_from(&mut self, place: Vec2) {
        self.draft = self.draft.take().filter(|draft| draft.by_clicks).map(|draft| Draft {
            from: place,
            end: None,
            ..draft
        });
    }

    /// Sets the other end of a curved road, or says why not.
    fn set_end(&mut self, plan: &Plan, events: &mut Vec<Event>) -> bool {
        if let Some(why) = plan.refusal.filter(|&why| ends_it(why)) {
            self.refuse(why, events);
            return false;
        }
        self.refused = None;
        let ground = self.hover.unwrap_or(plan.curve.to);
        if let Some(draft) = &mut self.draft {
            draft.end = Some((plan.curve.to, ground));
        }
        true
    }

    fn refuse(&mut self, why: Refusal, events: &mut Vec<Event>) {
        self.refused = Some((why, TOLD));
        events.push(Event::RoadRefused { why });
    }

    /// Lays the road, or says why not.
    fn lay(&mut self, plan: &Plan, town: &mut Town, events: &mut Vec<Event>) -> bool {
        let why = plan.refusal.or((!town.purse.has(plan.price())).then_some(Refusal::Gold));
        if let Some(why) = why {
            self.refuse(why, events);
            return false;
        }
        self.refused = None;
        town.lay(plan, events);
        true
    }
}
