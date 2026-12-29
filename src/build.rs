//! The hand of the player: the tool taken from the build menu, the road being drawn,
//! and what a press of the mouse does. A road is drawn from a press to where the
//! button is let go, or by a click at each of its corners. A curved one is then bent by
//! moving the mouse, and a click more lays it.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::curve::Curve;
use crate::ground::from_middle;
use crate::menu;
use crate::roads::{self, Plan, Refusal, RoadSize};
use crate::town::Town;
use crate::{Event, Tuning, World};

/// A place of the build menu. A new one goes in [`Tool::ALL`], where it is to stand.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Tool {
    Road(RoadSize),
    TakeUp,
}

impl Tool {
    pub const ALL: [Tool; 4] = [
        Tool::Road(RoadSize::Path),
        Tool::Road(RoadSize::Lane),
        Tool::Road(RoadSize::Street),
        Tool::TakeUp,
    ];

    pub fn title(self) -> &'static str {
        match self {
            Tool::Road(RoadSize::Path) => "Footpath",
            Tool::Road(RoadSize::Lane) => "Lane",
            Tool::Road(RoadSize::Street) => "High street",
            Tool::TakeUp => "Remove",
        }
    }

    /// The action that takes it, and its mark in text.
    pub fn act(self) -> (Act, &'static str) {
        match self {
            Tool::Road(RoadSize::Path) => (FOOTPATH, "{footpath}"),
            Tool::Road(RoadSize::Lane) => (LANE, "{lane}"),
            Tool::Road(RoadSize::Street) => (STREET, "{high_street}"),
            Tool::TakeUp => (REMOVE, "{remove}"),
        }
    }
}

const FOOTPATH: Act = Act::of(World::ACTIONS, "footpath");
const LANE: Act = Act::of(World::ACTIONS, "lane");
const STREET: Act = Act::of(World::ACTIONS, "high_street");
const REMOVE: Act = Act::of(World::ACTIONS, "remove");
const CURVED: Act = Act::of(World::ACTIONS, "curved");

/// How far the pointer moves with the button down before it is a drag, in canvas
/// pixels.
const DRAG: i32 = 5;
/// How far it moves on the ground, by a turn of the view say, before it is one.
const DRAG_GROUND: f32 = 90.0;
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
    matches!(why, Refusal::Short | Refusal::OffTheGreen)
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Build {
    pub tool: Option<Tool>,
    pub draft: Option<Draft>,
    /// Whether roads are drawn curved.
    pub curved: bool,
    /// The place on the ground under the pointer, and none over the menu.
    pub hover: Option<Vec2>,
    /// Why the last road was not laid, and the steps it is still told for.
    pub refused: Option<(Refusal, u32)>,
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
            let mut plan = roads::plan(roads, size, width, draft.from, to);
            if self.curved {
                plan.refusal = plan.refusal.filter(|&why| ends_it(why));
            }
            return Some(plan);
        };
        let ends = [draft.from, end].map(|place| roads::snap(roads, place, width));
        let curve: Curve = roads::bent(roads, ends[0], ends[1], to - ground);
        Some(roads::plan_along(roads, size, width, curve))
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
        let (Some(Tool::TakeUp), Some(at)) = (self.tool, self.hover) else {
            return None;
        };
        roads::road_at(&town.roads, at).map(|road| road.id)
    }

    fn take(&mut self, tool: Option<Tool>) {
        // A road drawn from here goes on in the other size.
        let drawn = matches!((self.tool, tool), (Some(Tool::Road(_)), Some(Tool::Road(_))));
        if !drawn {
            self.draft = None;
        }
        self.tool = tool;
        self.refused = None;
    }

    /// One step: `hover` is the ground under the pointer, as the player saw it.
    pub fn step(
        &mut self,
        input: &Input,
        prev: &Input,
        hover: Option<Vec2>,
        (town, tuning): (&mut Town, &Tuning),
        events: &mut Vec<Event>,
    ) {
        let pressed = input.newly_pressed(prev);
        self.refused = self.refused.and_then(|(why, left)| Some((why, left.checked_sub(1)?)));

        for tool in Tool::ALL {
            if pressed.held(tool.act().0) {
                self.take((self.tool != Some(tool)).then_some(tool));
            }
        }

        // A road that waits for its bend has the whole of the canvas, the menu too: to
        // bend it toward the foot of the page the pointer goes there.
        let bending = self.draft.as_ref().is_some_and(|draft| draft.end.is_some());
        let on_curve = !bending && input.pointer.is_some_and(menu::on_curve);
        if pressed.held(CURVED) || pressed.mouse_left && on_curve {
            self.curved = !self.curved;
            // One that waits for its bend is given up.
            self.draft = self.draft.take().filter(|draft| draft.end.is_none());
        }

        let over = input.pointer.and_then(menu::at);
        let on_menu = !bending && input.pointer.is_some_and(menu::covers);
        // What the player saw as the button was let go.
        let shown = self.hover;
        self.hover = if on_menu { None } else { hover };

        if pressed.mouse_left && on_menu {
            if let Some(tool) = over {
                self.take((self.tool != Some(tool)).then_some(tool));
            }
            return;
        }
        // The right button lets go of the road, and with none drawn, of the tool.
        if pressed.mouse_right {
            if self.draft.is_some() {
                self.draft = None;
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
        if let Some(why) = plan.refusal {
            self.refuse(why, events);
            return false;
        }
        self.refused = None;
        town.lay(plan, events);
        true
    }
}
