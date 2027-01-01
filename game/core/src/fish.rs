//! Fishing. The tool takes the place of the weapon, which hangs on the back meanwhile.
//! Nobody has to fish for anything: it is a pastime, and trouble ends it at once.
//! What bites where is in `data/fishing.json`.

use crate::STEP;
use crate::healer::{Speaker, Talk};
use crate::items::{BAG_SIZE, Item, Kind, Rarity};
use crate::land::{SHALLOW, hard};
use crate::math::{V2, v2};
use crate::player::Act;
use crate::quest::Step;
use crate::world::{Drop, Event, Input, Loot, World};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

/// Seconds in which one has to press once the float goes under.
const BITE: f32 = 0.6;
/// Seconds to answer a pull, and how long a wrong step at its start is forgiven.
const PULL: f32 = 1.3;
const GRACE: f32 = 0.45;
/// Wrong answers until the line snaps.
const SNAP: u8 = 2;
/// Right answers one can go on with after the fish is tired, for a bigger one.
const RISK: u8 = 4;
/// Seconds the fish stay away after somebody ran past or shouted.
const SCARED: f32 = 10.0;
/// How far from who knows the water the fishing place reaches.
const PLACE: f32 = 26.0;
/// A cast that flies as far as it can takes this long to swing.
const SWING: f32 = 1.1;
/// Fish in the basket at most.
pub const BASKET: usize = 8;
/// Meals one can carry on top of the usual.
const EXTRA: u32 = 6;

#[derive(Debug, Deserialize)]
struct Book {
    fish: Vec<Fish>,
    junk: Vec<String>,
    spots: Vec<Place>,
    #[serde(rename = "noFishing")]
    never: Vec<Never>,
}

#[derive(Debug, Deserialize)]
pub struct Fish {
    pub id: String,
    pub name: String,
    pub look: String,
    /// Pulls until it is tired.
    pulls: u8,
    /// Meals it makes at a fire. Those that make none are kept.
    meals: u32,
    /// Takes the hook only with bait.
    #[serde(default)]
    shy: bool,
    /// Centimetres, usually.
    long: f32,
}

#[derive(Debug, Deserialize)]
struct Place {
    town: String,
    place: String,
    tool: Kind,
    fish: Vec<String>,
    /// Whoever is there says this when one asks about fishing.
    line: String,
}

#[derive(Debug, Deserialize)]
struct Never {
    town: String,
    place: String,
    line: String,
}

static BOOK: LazyLock<Book> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../data/fishing.json")).expect("the fish are part of it")
});

/// Every place to fish, as town, part of it, and what it takes.
pub fn places() -> impl Iterator<Item = (&'static str, &'static str, Kind)> {
    BOOK.spots.iter().map(|s| (s.town.as_str(), s.place.as_str(), s.tool))
}

pub fn fish(id: &str) -> Option<&'static Fish> {
    BOOK.fish.iter().find(|f| f.id == id)
}

/// A fish in the basket.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Caught {
    pub id: String,
    pub long: u32,
}

/// A line in the water, or a net above it.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub at: V2,
    /// From the player to the water.
    pub way: V2,
    pub now: Now,
    /// Number of the fish in the book. None is something else.
    prey: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Now {
    /// Swinging back, for as long as the button is held.
    Swing { t: f32 },
    /// Seconds until the bite. Shortly before it the float nods.
    Wait { left: f32, nods: u8 },
    /// The float is under.
    Bite { t: f32 },
    /// It swims off this way, and one steers the other way.
    Pull { way: V2, t: f32, right: u8, wrong: u8 },
    /// Held up for a moment, to look at.
    Show { t: f32 },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sign {
    Cast,
    Nod,
    Bite,
    Tug,
    Right,
    Snapped,
    Gone,
    Landed,
}

impl Fish {
    /// Centimetres, usually.
    pub fn long(&self) -> f32 {
        self.long
    }
}

impl Line {
    /// What is at the end of it, if that is a fish.
    pub fn prey(&self) -> Option<&'static Fish> {
        self.prey.map(|i| &BOOK.fish[i])
    }
}

impl World {
    /// The fishing place the player is at, and whether their tool is right for it.
    fn fishing_place(&self) -> Option<&'static Place> {
        let land = self.land();
        let near = |place: &str| {
            let mut who = land.people.iter().filter(|p| p.part == place);
            who.any(|p| p.at.dist(self.body.at) < PLACE)
        };
        let book: &'static Book = &BOOK;
        let mut here = book.spots.iter().filter(|s| s.town == land.id && near(&s.place));
        let first = here.clone().next();
        here.find(|s| self.hero.tool.as_ref().is_some_and(|t| t.kind == s.tool)).or(first)
    }

    /// What the page says now is only about fishing.
    pub fn hint(&self) -> bool {
        self.notice.is_some() && self.notice == self.tip.map(|t| t.0)
    }

    /// What somebody has to say who knows the water here, with the number of their place.
    pub(crate) fn angler(&self, i: usize) -> Option<&'static str> {
        let (land, book): (_, &'static Book) = (self.land(), &BOOK);
        let p = &land.people[i];
        let here = book.spots.iter().find(|s| s.town == land.id && s.place == p.part)?;
        Some(&here.line)
    }

    /// They lend whatever one needs here.
    pub(crate) fn lend(&mut self, i: usize) -> Vec<&'static str> {
        let (land, book): (_, &'static Book) = (self.land(), &BOOK);
        let p = &land.people[i];
        let Some(here) = book.spots.iter().find(|s| s.town == land.id && s.place == p.part) else {
            return vec![];
        };
        let mut words = vec![here.line.as_str()];
        if !self.owns(here.tool) {
            self.hand_over(here.tool);
            words.push(match here.tool {
                Kind::Net => "Take the net. Stand at the edge, or ankle deep, keep still, and be quick when it twitches.",
                Kind::Pole => "Here, a pole. Stand on the rock. When it pulls one way, you pull the other.",
                _ => "Take a rod. Wait until the float goes under. Not when it nods. Under.",
            });
        } else if here.tool != Kind::Net && !self.owns(Kind::Bait) {
            self.hand_over(Kind::Bait);
            words.push("They like worms. Here, a tin of them. Don’t open it indoors.");
        } else {
            words.push("You have all you need. The rest is waiting.");
        }
        if !self.owns(Kind::Basket) {
            self.hand_over(Kind::Basket);
            words.push("And a basket for your back, if you want to keep what you catch.");
        }
        words
    }

    fn owns(&self, kind: Kind) -> bool {
        let h = &self.hero;
        h.tool.iter().chain(h.worn()).chain(&h.bag).any(|i| i.kind == kind)
    }

    fn hand_over(&mut self, kind: Kind) {
        let id = self.id();
        let item = Item {
            id,
            kind,
            rarity: Rarity::Common,
            power: 0,
            special: None,
            junk: false,
            past: None,
        };
        self.events.push(Event::Got { text: item.kind.name().to_lowercase() });
        let full = self.hero.bag.len() >= BAG_SIZE;
        // Into the hand or onto the back at once, if that is free.
        match kind {
            Kind::Basket if self.hero.charm.is_none() => self.hero.charm = Some(item),
            Kind::Rod | Kind::Net | Kind::Pole if self.hero.tool.is_none() => {
                self.hero.tool = Some(item)
            }
            _ if full => {
                self.drops.push(Drop { id, at: self.body.at, loot: Loot::Item(item) });
            }
            _ => self.hero.bag.push(item),
        }
        self.events.push(Event::Saved);
    }

    /// Takes the right tool out at the water, or puts it away again.
    pub(crate) fn tool_use(&self) -> Option<&'static str> {
        if self.line.is_some() || self.body.fight > 0.0 || self.foes.iter().any(|f| f.in_fight()) {
            return None;
        }
        if let Some(t) = &self.hero.tool {
            return Some(match t.kind {
                Kind::Net => "Put the net away",
                Kind::Pole => "Put the pole away",
                _ => "Put the rod away",
            });
        }
        let here = self.fishing_place()?;
        let close = (0..16).any(|i| {
            let way = V2::from_angle(i as f32 * std::f32::consts::TAU / 16.0);
            self.land().wade(self.body.at + way * 2.5) > 0.0
        });
        let has = self.hero.bag.iter().any(|i| i.kind == here.tool);
        (close && has).then_some(match here.tool {
            Kind::Net => "Take out the net",
            Kind::Pole => "Take out the pole",
            _ => "Take out the rod",
        })
    }

    pub(crate) fn swap_tool(&mut self) {
        if let Some(t) = self.hero.tool.take() {
            self.hero.bag.push(t);
        } else if let Some(here) = self.fishing_place()
            && let Some(i) = self.hero.bag.iter().position(|i| i.kind == here.tool)
        {
            self.hero.tool = Some(self.hero.bag.remove(i));
        }
        self.events.push(Event::Saved);
    }

    fn float(&mut self, sign: Sign) {
        let at = self.line.as_ref().map_or(self.body.at, |l| l.at);
        self.events.push(Event::Fishing { at, sign });
    }

    /// With a tool in the hand the attack button fishes. Returns what is left to do for the
    /// rest of the body.
    pub(crate) fn fish(&mut self, mut input: Input) -> Input {
        if self.body.bound.sent > 0.0 && !self.body.spirit {
            // A law sends them home, and the legs obey.
            let way = (self.land().camp - self.body.at).norm();
            input = Input { mv: way, ..Input::default() };
        }
        self.scared = (self.scared - STEP).max(0.0);
        self.tip = self.tip.map(|t| (t.0, t.1 - STEP)).filter(|t| t.1 > 0.0);
        let tool = self.hero.tool.as_ref().map(|t| t.kind).filter(|_| !self.body.spirit);
        let Some(tool) = tool else {
            self.line = None;
            return input;
        };
        let pressed = input.attack && !self.attack_was;
        let trouble = self.body.fight > 0.0 || self.foes.iter().any(|f| f.in_fight());
        if trouble || self.body.sunk > 0.0 {
            self.line = None;
            if pressed || input.ability.is_some() || (input.guard && !self.guard_was) {
                // One press, and the weapon is out. The tool lies where it fell.
                if let Some(t) = self.hero.tool.take() {
                    let at = self.body.at - self.body.facing * 1.2;
                    let at = if hard(at, 0.2) { self.body.at } else { at };
                    self.drops.push(Drop { id: t.id, at, loot: Loot::Item(t) });
                }
                return input;
            }
            input.attack = false;
            return input;
        }
        if input.ability.is_some() || (input.sprint && input.mv.len() > 0.1) {
            self.scared = SCARED;
        }
        if input.dodge {
            self.line = None;
        }
        if let Some(line) = self.line.take() {
            self.line = self.go_fishing(line, &input, pressed, tool);
            if self.line.is_some() {
                input.mv = V2::default();
                input.interact = false;
            }
        } else if pressed && matches!(self.body.act, Act::Free) && self.talk.is_none() {
            self.cast(&input, tool);
        }
        let quiet = self.line.is_none() && self.hero.fished < 2 && self.talk.is_none();
        if let Some(hint) = self.fishing_hint(tool).filter(|_| quiet && self.tip.is_none()) {
            self.tip = Some((hint, 0.0));
        }
        Input { attack: false, guard: false, ability: None, ..input }
    }

    fn fishing_hint(&self, tool: Kind) -> Option<&'static str> {
        let here = self.fishing_place().filter(|p| p.tool == tool)?;
        Some(match here.tool {
            Kind::Net => "Press {attack} to hold the net over the water",
            _ => "Hold {attack} to cast towards the water, and let go",
        })
    }

    /// The first water in this direction, or a little beside it, between `near` and `far`.
    fn water_ahead(&self, way: V2, near: f32, far: f32) -> Option<V2> {
        let land = self.land();
        [0.0f32, 0.3, -0.3, 0.6, -0.6, 0.9, -0.9].into_iter().find_map(|a| {
            let way = V2::from_angle(way.angle() + a);
            let mut at = (0..).map(|i| near + i as f32 * 0.4).take_while(|d| *d <= far);
            at.any(|d| land.wade(self.body.at + way * d) > 0.15).then_some(way)
        })
    }

    fn cast(&mut self, input: &Input, tool: Kind) {
        let (land, book): (_, &'static Book) = (self.land(), &BOOK);
        let way = input.aim.map_or(self.body.facing, |a| a.norm());
        let wade = land.wade(self.body.at);
        let far: f32 = if tool == Kind::Net { 2.2 } else { 8.0 };
        let Some(way) = self.water_ahead(way, far.min(2.0) * 0.6, far) else {
            self.tip = Some(("Turn to the water", 2.5));
            return;
        };
        let Some(here) = self.fishing_place() else {
            let near = |place: &str| {
                let mut who = land.people.iter().filter(|p| p.part == place);
                who.any(|p| p.at.dist(self.body.at) < PLACE)
            };
            let never = book.never.iter().find(|n| n.town == land.id && near(&n.place));
            self.tip =
                Some((never.map_or("Nothing lives in this water", |n| n.line.as_str()), 3.0));
            return;
        };
        if here.tool != tool {
            let words = match here.tool {
                Kind::Net => "The water is too low for that. A net would do",
                Kind::Pole => "The water is too fast for that. It takes a pole",
                _ => "The water is too deep for that. It takes a rod",
            };
            self.tip = Some((words, 3.0));
            return;
        }
        if tool == Kind::Net && wade > SHALLOW {
            self.tip = Some(("The water is too deep here", 2.5));
            return;
        }
        if tool == Kind::Pole && wade > 0.0 {
            self.tip = Some(("The water pulls too hard. Stand on dry ground", 2.5));
            return;
        }
        self.body.facing = way;
        let prey = self.what_bites(here);
        let now = Now::Swing { t: 0.0 };
        self.line = Some(Line { at: self.body.at + way, way, now, prey });
    }

    fn what_bites(&mut self, here: &Place) -> Option<usize> {
        let bait = self.hero.charm.as_ref().is_some_and(|c| c.kind == Kind::Bait);
        if self.rng.chance(1.0 / 6.0) {
            return None;
        }
        let kept = self.heard.said.contains(ONLY_ONE);
        let all: Vec<usize> = (BOOK.fish.iter().enumerate())
            .filter(|(_, f)| here.fish.contains(&f.id) && (bait || !f.shy))
            .filter(|(_, f)| f.id != "bellcarp" || !kept)
            .map(|f| f.0)
            .collect();
        // The one great fish is not there every time.
        let pick = *self.rng.pick(&all);
        let great = BOOK.fish[pick].id == "bellcarp" && !self.rng.chance(0.35);
        Some(if great { all[0] } else { pick })
    }

    fn wait(&mut self) -> Now {
        let bait = self.hero.charm.as_ref().is_some_and(|c| c.kind == Kind::Bait);
        let left = 3.0 + 5.0 * self.rng.unit();
        let nods = 1 + self.rng.chance(0.5) as u8;
        Now::Wait { left: if bait { left * 0.5 + 0.6 } else { left }, nods }
    }

    fn go_fishing(
        &mut self,
        mut line: Line,
        input: &Input,
        pressed: bool,
        tool: Kind,
    ) -> Option<Line> {
        let walks = input.mv.len() > 0.5;
        // A net lifts them out at once.
        let need = line.prey.filter(|_| tool != Kind::Net).map_or(0, |i| BOOK.fish[i].pulls);
        // One learns the first few times what to do, and then sees it.
        let new = self.hero.fished < 3;
        match line.now {
            Now::Swing { t } => {
                let t = t + STEP;
                if input.attack && tool != Kind::Net {
                    line.now = Now::Swing { t };
                    return Some(line);
                }
                let (near, far) = match tool {
                    Kind::Net => (1.0, 1.0),
                    Kind::Pole => (2.2, 4.5),
                    _ => (2.2, 7.5),
                };
                let wanted = near + (far - near) * (t / SWING).min(1.0);
                // It lands in the water, a little nearer or further if it has to.
                let land = self.land();
                let wet = |d: &f32| land.wade(self.body.at + line.way * *d) > 0.15;
                let less = (0..20).map(|i| wanted - i as f32 * 0.35).take_while(|d| *d > 0.5);
                let more = (1..24).map(|i| wanted + i as f32 * 0.35).take_while(|d| *d < 8.5);
                let d = less.chain(more).find(wet)?;
                line.at = self.body.at + line.way * d;
                line.now = self.wait();
                self.line = Some(line.clone());
                self.float(Sign::Cast);
                Some(line)
            }
            Now::Wait { left, nods } => {
                if walks {
                    return None;
                }
                let before = nods > 0 && left < 0.9 * nods as f32 + 0.5;
                if pressed {
                    let close = left < 2.4;
                    self.float(if close { Sign::Gone } else { Sign::Cast });
                    if close {
                        self.tip = Some(("Too early. It’s gone", 2.5));
                    }
                    return None;
                }
                if self.scared > 0.0 {
                    if new {
                        self.tip = Some(("They are hiding. Keep quiet for a moment", 0.0));
                    }
                    return Some(line);
                }
                let left = left - STEP;
                line.now = Now::Wait { left, nods: nods - before as u8 };
                if before {
                    self.float(Sign::Nod);
                }
                if left <= 0.0 {
                    line.now = Now::Bite { t: 0.0 };
                    self.float(Sign::Bite);
                }
                Some(line)
            }
            Now::Bite { t } => {
                let t = t + STEP;
                if new {
                    self.tip = Some(("Now! Press {attack}", 0.0));
                }
                if pressed {
                    if need == 0 {
                        return self.land_it(line, 0);
                    }
                    line.now = self.pull(line.way, None, 0, 0);
                    self.float(Sign::Tug);
                    return Some(line);
                }
                if t > BITE {
                    self.float(Sign::Gone);
                    self.tip = Some(("It got away", 2.5));
                    return None;
                }
                line.now = Now::Bite { t };
                Some(line)
            }
            Now::Pull { way, t, mut right, mut wrong } => {
                let t = t + STEP;
                if right >= need && (pressed || right >= need + RISK) {
                    return self.land_it(line, right - need);
                }
                if right >= need {
                    self.tip =
                        Some(("It’s tired. {attack} lands it. Or hold on for a bigger one", 0.0));
                } else if new {
                    self.tip = Some(("Steer against it, the way it does not pull", 0.0));
                }
                let steer = if input.mv.len() > 0.3 { input.mv.norm().dot(way) } else { 0.0 };
                let good = steer < -0.5;
                if !(good && t > 0.1 || steer > 0.5 && t > GRACE || t > PULL) {
                    line.now = Now::Pull { way, t, right, wrong };
                    return Some(line);
                }
                if good {
                    right += 1;
                    self.body.combo += 1;
                    self.body.flow_left = 3.0;
                    self.events.push(Event::Combo { count: self.body.combo });
                    self.float(Sign::Right);
                } else {
                    wrong += 1;
                    self.body.combo = 0;
                    if wrong >= SNAP {
                        self.float(Sign::Snapped);
                        self.tip = Some(("The line snapped", 2.5));
                        return None;
                    }
                }
                line.now = self.pull(line.way, Some(way), right, wrong);
                self.float(Sign::Tug);
                Some(line)
            }
            Now::Show { t } => {
                line.now = Now::Show { t: t + STEP };
                (t < 1.6 && !(walks && t > 0.5)).then_some(line)
            }
        }
    }

    /// Off to the left, to the right, or straight away, but never twice the same way.
    fn pull(&mut self, out: V2, was: Option<V2>, right: u8, wrong: u8) -> Now {
        let side = v2(-out.y, out.x);
        let ways = [side, side * -1.0, out];
        let ways: Vec<V2> =
            ways.into_iter().filter(|w| was.is_none_or(|o| o.dist(*w) > 0.1)).collect();
        Now::Pull { way: *self.rng.pick(&ways), t: 0.0, right, wrong }
    }

    fn land_it(&mut self, mut line: Line, more: u8) -> Option<Line> {
        self.hero.fished += 1;
        self.tip = None;
        self.float(Sign::Landed);
        line.now = Now::Show { t: 0.0 };
        let Some(i) = line.prey else {
            let find = self.rng.pick(&BOOK.junk).clone();
            self.hero.scrap[0] += 1;
            self.events.extend([Event::Caught { text: find, long: 0 }, Event::Saved]);
            return Some(line);
        };
        let f = &BOOK.fish[i];
        let size = (0.85 + 0.3 * self.rng.unit()) * (1.0 + 0.09 * more as f32);
        let long = (f.long * size).round() as u32;
        self.events.push(Event::Caught { text: f.name.clone(), long });
        let keeps = self.hero.charm.as_ref().is_some_and(|c| c.kind == Kind::Basket);
        if f.id == "bellcarp" {
            self.heard.said.insert(ONLY_ONE.into());
        }
        if keeps && self.hero.catch.len() < BASKET {
            self.hero.catch.push(Caught { id: f.id.clone(), long });
        } else {
            let words = match keeps {
                true => vec![f.look.as_str(), "Your basket is full."],
                false => vec![f.look.as_str(), "You have no basket on your back to put it in."],
            };
            let food = f.meals > 0;
            let asks =
                if food { vec!["Put it back.", "Eat it here."] } else { vec!["Put it back."] };
            self.talk = Some(Talk {
                old: vec![false; asks.len()],
                asks,
                step: Some(Step::Catch(i)),
                ..Talk::new(Speaker::Spot(self.body.at), words)
            });
        }
        self.events.push(Event::Saved);
        Some(line)
    }

    /// Without a basket it is eaten on the spot, or goes back.
    pub(crate) fn eat_raw(&mut self, i: usize) {
        self.body.healing += 10.0 + 8.0 * BOOK.fish[i].meals as f32;
        self.events.push(Event::Ate);
    }

    /// What is in the basket is fried at a fire, and makes meals for the way.
    pub(crate) fn cook(&mut self) {
        let meals = |c: &Caught| fish(&c.id).map_or(0, |f| f.meals);
        let (most, mut count, mut new) = (self.hero.max_meals() + EXTRA, 0, 0);
        let have = self.hero.meals;
        self.hero.catch.retain(|c| {
            let goes = meals(c) > 0 && have + new < most;
            (count, new) = (count + goes as u32, new + if goes { meals(c) } else { 0 });
            !goes
        });
        if count > 0 {
            self.hero.meals = (have + new).min(most);
            self.events
                .push(Event::Say { text: "You fried your catch. That makes a few more meals" });
        }
    }
}

const ONLY_ONE: &str = "bellcarp";
