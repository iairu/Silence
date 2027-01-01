//! In the south-west a piece of paper on a door is the law, whoever wrote it. Two slips and
//! a nail, and everybody close by obeys: monsters, and the one who wrote it. Healers and
//! townsfolk are left alone, and no law can stand in the way of a quest.

use crate::STEP;
use crate::enemy::{Foe, Mood};
use crate::items::Rarity;
use crate::land::{Land, SHALLOW, hard};
use crate::math::{V2, v2};
use crate::player::Act;
use crate::quest::room;
use crate::world::{BODY, Drop, Event, Loot, World};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;
use std::sync::LazyLock;

/// How far a law reaches: about thirty steps.
pub const REACH: f32 = 18.0;
/// Nobody is caught by the same law again before this many seconds.
const REST: f32 = 5.0;
/// Where paper counts. It also does on the roads between these.
const TOWNS: [&str; 4] = ["kingsrest", "twain", "plumb", "sevenbridge"];

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Whoever {
    StrikesFirst,
    Runs,
    OnTheLeft,
    TooClose,
    Tallest,
    OutOfLine,
    Noisy,
    TurnsBack,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Must {
    Sit,
    PutDown,
    Apologise,
    Swap,
    Copy,
    Jump,
    Pay,
    GoHome,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Slip {
    Who(Whoever),
    Must(Must),
}

pub const WHO: [Whoever; 8] = [
    Whoever::StrikesFirst,
    Whoever::Runs,
    Whoever::OnTheLeft,
    Whoever::TooClose,
    Whoever::Tallest,
    Whoever::OutOfLine,
    Whoever::Noisy,
    Whoever::TurnsBack,
];
pub const MUST: [Must; 8] = [
    Must::Sit,
    Must::PutDown,
    Must::Apologise,
    Must::Swap,
    Must::Copy,
    Must::Jump,
    Must::Pay,
    Must::GoHome,
];

impl Slip {
    pub fn words(self) -> &'static str {
        match self {
            Slip::Who(w) => match w {
                Whoever::StrikesFirst => "Whoever strikes first",
                Whoever::Runs => "Whoever runs",
                Whoever::OnTheLeft => "Whoever stands on the left",
                Whoever::TooClose => "Whoever comes too close",
                Whoever::Tallest => "Whoever is the tallest",
                Whoever::OutOfLine => "Whoever is not in line",
                Whoever::Noisy => "Whoever makes a noise",
                Whoever::TurnsBack => "Whoever turns their back",
            },
            Slip::Must(m) => match m {
                Must::Sit => "must sit down",
                Must::PutDown => "must put down what they’re holding",
                Must::Apologise => "must say sorry",
                Must::Swap => "must swap places",
                Must::Copy => "must do as the next one does",
                Must::Jump => "must jump",
                Must::Pay => "must pay a coin",
                Must::GoHome => "must go home",
            },
        }
    }
}

/// Where the slips lie, in metres from the middle of their place.
const LYING: [(Slip, &str, f32, f32); 16] = [
    (Slip::Who(Whoever::Runs), "kingsrest-twain", -52.0, 2.0),
    (Slip::Must(Must::Sit), "kingsrest", 31.0, 9.0),
    (Slip::Who(Whoever::StrikesFirst), "kingsrest", 1.0, -17.0),
    (Slip::Must(Must::PutDown), "kingsrest", 7.0, -20.0),
    (Slip::Who(Whoever::OnTheLeft), "twain", -25.0, 4.0),
    (Slip::Who(Whoever::TooClose), "twain", -1.0, 17.0),
    (Slip::Must(Must::Apologise), "twain", 25.0, 13.0),
    (Slip::Must(Must::Swap), "twain", 11.0, -14.0),
    (Slip::Who(Whoever::Tallest), "plumb", 1.0, -24.0),
    (Slip::Who(Whoever::OutOfLine), "plumb", 25.0, -23.0),
    (Slip::Must(Must::Copy), "plumb", -25.0, 7.0),
    (Slip::Must(Must::Jump), "plumb", 3.0, 6.0),
    (Slip::Who(Whoever::Noisy), "sevenbridge", 3.0, 38.0),
    (Slip::Who(Whoever::TurnsBack), "sevenbridge", 5.0, -39.0),
    (Slip::Must(Must::Pay), "sevenbridge", -30.0, 3.0),
    (Slip::Must(Must::GoHome), "sevenbridge", -40.0, 9.0),
];

static PLACES: LazyLock<Vec<(Slip, &'static str, V2)>> = LazyLock::new(|| {
    let at = |id: &str, x, y| room(Land::named(id).unwrap(), v2(x, y), 0.6);
    LYING.iter().map(|&(slip, id, x, y)| (slip, id, at(id, x, y))).collect()
});

/// Every slip, where it lies, and the place that is in.
pub fn slips() -> &'static [(Slip, &'static str, V2)] {
    &PLACES
}

/// A law on a door, a post or a tree.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Nailed {
    pub place: String,
    pub at: V2,
    pub who: Whoever,
    pub must: Must,
}

impl Nailed {
    pub fn words(&self) -> [&'static str; 2] {
        [Slip::Who(self.who).words(), Slip::Must(self.must).words()]
    }
}

/// What a law has done to somebody.
#[derive(Clone, Debug, Default)]
pub struct Bound {
    /// Seconds until a law can catch them again.
    pub rest: f32,
    /// Seconds with empty hands, and seconds on the way home.
    pub empty: f32,
    pub sent: f32,
    /// Seconds in which a blow for one is a blow for the other, too.
    pub copies: f32,
    /// The next blow goes wide.
    pub sorry: bool,
    /// Seconds on the ground.
    pub sits: f32,
    paid: bool,
}

impl Bound {
    fn pass(&mut self) {
        for t in [&mut self.rest, &mut self.empty, &mut self.sent, &mut self.copies, &mut self.sits]
        {
            *t = (*t - STEP).max(0.0);
        }
    }
}

/// The player, or an enemy by its place in the list.
type Body = Option<usize>;

impl World {
    /// Whether paper counts for anything here.
    pub fn lawful(&self) -> bool {
        let id = &self.land().id;
        !self.in_demo() && id.split('-').all(|town| TOWNS.contains(&town))
    }

    /// The slips that still lie around here.
    pub fn slips_here(&self) -> impl Iterator<Item = (Slip, V2)> + '_ {
        let all = slips().iter().filter(|s| s.1 == self.land().id && !self.in_demo());
        all.filter(|s| !self.heard.slips.contains(&s.0)).map(|s| (s.0, s.2))
    }

    pub(crate) fn slip_near(&self) -> Option<Slip> {
        self.slips_here().find(|s| s.1.dist(self.body.at) < 1.6).map(|s| s.0)
    }

    pub(crate) fn take_slip(&mut self, slip: Slip) {
        self.heard.slips.insert(slip);
        self.events.push(Event::Got { text: format!("a slip: “{}”", slip.words()) });
        let whole = [WHO.map(Slip::Who), MUST.map(Slip::Must)]
            .iter()
            .all(|all| all.iter().any(|s| self.heard.slips.contains(s)));
        if whole && self.heard.nailed.is_empty() && self.hero.law.is_none() {
            self.tip = Some(("Two slips make a law. Put them together in your inventory", 6.0));
        }
        self.events.push(Event::Saved);
    }

    /// How many laws one can hang up at a time.
    pub fn nails(&self) -> usize {
        // The second nail was the leader's, in Drummer's Ditch.
        let ditch = Land::named("kingsrest-twain").map_or(0, |l| l.foes.len());
        let beaten = self.heard.beaten.get("kingsrest-twain").map_or(0, BTreeSet::len);
        1 + (ditch > 0 && beaten >= ditch) as usize
    }

    /// Two slips, ready to be nailed to something.
    pub(crate) fn put_together(&mut self, law: Option<(Whoever, Must)>) {
        let has = |s: Slip| self.heard.slips.contains(&s);
        if law.is_none_or(|(w, m)| has(Slip::Who(w)) && has(Slip::Must(m))) {
            self.hero.law = law;
        }
    }

    /// The laws that hang here.
    pub fn laws(&self) -> impl Iterator<Item = &Nailed> {
        let here = &self.land().id;
        self.heard.nailed.iter().filter(move |n| n.place == *here && !self.in_demo())
    }

    /// A charged blow drives the nail in, if there is something to drive it into.
    pub(crate) fn nail_up(&mut self) {
        let Some((who, must)) = self.hero.law.filter(|_| self.lawful()) else { return };
        let (at, ahead) = (self.body.at, self.body.facing);
        let wall = (0..6).map(|i| at + ahead * (0.7 + 0.25 * i as f32)).find(|p| hard(*p, 0.1));
        let Some(wall) = wall else {
            self.tip = Some(("Hold {attack} right in front of a door, a post or a tree", 3.0));
            return;
        };
        self.hero.law = None;
        let (most, place) = (self.nails(), self.land().id.clone());
        let all = &mut self.heard.nailed;
        // The nail comes out of the oldest one.
        all.drain(..(all.len() + 1).saturating_sub(most));
        let at = wall - ahead * 0.15;
        all.push(Nailed { place, at, who, must });
        self.events.extend([Event::Nailed { at }, Event::Saved]);
    }

    /// A normal blow tears it down again.
    pub(crate) fn tear_down(&mut self) {
        let (at, here) = (self.body.at + self.body.facing * 0.8, self.land().id.clone());
        let hit = |n: &Nailed| n.place == here && n.at.dist(at) < 1.3;
        if let Some(i) = self.heard.nailed.iter().position(hit).filter(|_| !self.in_demo()) {
            let old = self.heard.nailed.remove(i);
            self.events.extend([Event::Torn { at: old.at }, Event::Saved]);
        }
    }

    fn bound(&mut self, who: Body) -> &mut Bound {
        match who {
            None => &mut self.body.bound,
            Some(i) => &mut self.foes[i].bound,
        }
    }

    fn stands(&self, who: Body) -> V2 {
        who.map_or(self.body.at, |i| self.foes[i].at)
    }

    /// Everybody who is close enough does what it says.
    pub(crate) fn obey_laws(&mut self) {
        self.body.bound.pass();
        self.foes.iter_mut().for_each(|f| f.bound.pass());
        let begins = |m: Mood| matches!(m, Mood::Windup { t, .. } if t <= STEP * 1.5);
        let strikes = match self.body.act {
            Act::Light { t, .. } | Act::Dash { t, .. } | Act::Charging { t } => t <= STEP * 2.5,
            _ => false,
        };
        let first = self.calm > 3.0;
        let busy = strikes || self.foes.iter().any(|f| matches!(f.mood, Mood::Windup { .. }));
        let began: Vec<Body> = (0..self.foes.len())
            .filter(|i| begins(self.foes[*i].mood))
            .map(Some)
            .chain(strikes.then_some(None))
            .collect();
        if self.foes.iter().any(|f| f.health <= 0.0) {
            self.bury();
            return;
        }
        self.calm = if busy { 0.0 } else { self.calm + STEP };
        if self.body.spirit {
            return;
        }
        let laws: Vec<Nailed> = self.laws().cloned().collect();
        if laws.is_empty() {
            self.read = None;
            return;
        }
        let near = laws.iter().position(|l| l.at.dist(self.body.at) < REACH);
        if near != self.read {
            self.read = near;
            if let Some(i) = near {
                self.events.push(Event::Law { words: laws[i].words() });
            }
        }
        for law in laws {
            let all = (0..self.foes.len())
                .filter(|i| self.foes[*i].in_fight() && self.foes[*i].foe != Foe::Cart)
                .map(Some)
                .chain([None]);
            let close: Vec<Body> = all.filter(|b| self.stands(*b).dist(law.at) < REACH).collect();
            let tall = |b: &Body| b.map_or(0.0, |i| self.foes[i].size());
            let tallest = close.iter().max_by(|a, b| tall(a).total_cmp(&tall(b))).copied();
            let caught: Vec<Body> = close
                .iter()
                .copied()
                .filter(|b| match law.who {
                    Whoever::StrikesFirst => first && began.contains(b),
                    Whoever::Tallest => b.is_some() && tallest == Some(*b),
                    _ => self.fits(*b, law.who, law.at, &close),
                })
                .collect();
            for who in caught {
                if self.bound(who).rest == 0.0 {
                    self.bound(who).rest = REST;
                    self.make(who, law.must, &close);
                }
            }
        }
    }

    fn fits(&self, b: Body, who: Whoever, paper: V2, close: &[Body]) -> bool {
        let at = self.stands(b);
        let in_fight = self.body.fight > 0.0;
        let Some(i) = b else {
            let act = self.body.act;
            let foe = self.foes.iter().filter(|f| f.in_fight());
            let foe = foe.min_by(|a, b| a.at.dist(at).total_cmp(&b.at.dist(at)));
            return match who {
                Whoever::Runs => {
                    self.body.moving > 6.0 || matches!(act, Act::Dash { .. } | Act::Dodge { .. })
                }
                Whoever::OnTheLeft => in_fight && at.x < paper.x,
                Whoever::TooClose => foe.is_some_and(|f| f.at.dist(at) < f.size() + BODY + 1.0),
                Whoever::OutOfLine => in_fight,
                Whoever::Noisy => self.noise.1 >= 8.0,
                Whoever::TurnsBack => foe.is_some_and(|f| {
                    let way = f.at - at;
                    self.body.moving > 0.5
                        && way.len() < 9.0
                        && self.body.facing.dot(way.norm()) < -0.5
                }),
                _ => false,
            };
        };
        let f = &self.foes[i];
        match who {
            Whoever::Runs => matches!(f.mood, Mood::Rushing { .. }) || f.pace > 4.0,
            Whoever::OnTheLeft => at.x < paper.x,
            Whoever::TooClose => close.iter().filter(|o| **o != b).any(|o| {
                let other = o.map_or(BODY, |k| self.foes[k].size());
                self.stands(*o).dist(at) < f.size() + other + 0.7
            }),
            Whoever::OutOfLine => f.foe != Foe::Even || f.loose,
            // Whoever stamps on the ground, caws, or rings a bell.
            Whoever::Noisy => {
                let loud = matches!(f.mood, Mood::Windup { shape: crate::combat::Shape::Slam, .. });
                loud || f.foe == Foe::Crow && matches!(f.mood, Mood::Windup { .. })
            }
            Whoever::TurnsBack => {
                let way = (self.body.at - at).norm();
                f.pace > 0.5 && f.facing.dot(way) < -0.3 || matches!(f.mood, Mood::Flee { .. })
            }
            _ => false,
        }
    }

    /// It can't be helped.
    fn make(&mut self, who: Body, must: Must, close: &[Body]) {
        let at = self.stands(who);
        let id = self.id();
        // The large ones obey, too, but only half as long.
        let big = who.is_some_and(|i| self.foes[i].foe.heavy() || self.foes[i].leads());
        let long = |t: f32| if big { t * 0.5 } else { t };
        match (must, who) {
            (Must::Sit, Some(i)) => {
                self.foes[i].bound.sits = long(2.0);
                self.foes[i].mood = Mood::Staggered { t: long(2.0) };
            }
            (Must::Sit, None) => {
                self.body.bound.sits = 1.4;
                self.body.act = Act::Hurt { t: 1.4 };
            }
            (Must::PutDown, Some(i)) => {
                let f = &mut self.foes[i];
                f.bound.empty = long(5.0);
                f.wait = f.wait.max(long(5.0));
                if matches!(f.mood, Mood::Windup { .. } | Mood::Rushing { .. }) {
                    f.mood = Mood::Recover { t: 0.5 };
                }
            }
            (Must::PutDown, None) => self.body.bound.empty = 4.0,
            (Must::Apologise, Some(i)) => {
                self.foes[i].bound.sorry = true;
                self.foes[i].mood = Mood::Staggered { t: long(0.8) };
            }
            (Must::Apologise, None) => self.body.bound.sorry = true,
            (Must::Swap, _) => {
                let across = |b: &&Body| who.is_some() != b.is_some();
                let near = |b: &&Body| self.stands(**b).dist(at);
                let other = close.iter().filter(across);
                let Some(&other) = other.min_by(|a, b| near(a).total_cmp(&near(b))) else { return };
                let there = self.stands(other);
                // Nobody is put where they would drown.
                if [at, there].iter().any(|p| self.land().wade(*p) > SHALLOW) {
                    return;
                }
                for (b, to) in [(who, there), (other, at)] {
                    match b {
                        Some(i) => self.foes[i].at = to,
                        None => self.body.at = to,
                    }
                }
                self.events.push(Event::Puff { at: there });
            }
            (Must::Copy, _) => self.bound(who).copies = long(6.0),
            (Must::Jump, Some(i)) => self.foes[i].mood = Mood::Staggered { t: long(0.7) },
            (Must::Jump, None) => self.body.air = self.body.air.max(STEP),
            (Must::Pay, Some(i)) => {
                if !std::mem::replace(&mut self.foes[i].bound.paid, true) {
                    self.drops.push(Drop { id, at, loot: Loot::Scrap(Rarity::Uncommon) });
                }
            }
            (Must::Pay, None) => {
                let purse = &mut self.hero.scrap[Rarity::Uncommon as usize];
                if *purse > 0 {
                    *purse -= 1;
                    let at = crate::land::keep_out(at - self.body.facing * 2.2, 0.3);
                    self.drops.push(Drop { id, at, loot: Loot::Scrap(Rarity::Uncommon) });
                }
            }
            (Must::GoHome, Some(i)) => {
                self.foes[i].bound.sent = long(3.0);
                self.foes[i].mood = Mood::Chase;
            }
            (Must::GoHome, None) => self.body.bound.sent = 1.5,
        }
        self.events.push(Event::Obeyed { at, words: Slip::Must(must).words() });
    }

    /// A blow for one is a blow for whoever stands next to them.
    pub(crate) fn copy_blow(&mut self, hit: Body, amount: f32) {
        let at = self.stands(hit);
        let mine = hit.map_or(self.body.bound.copies, |i| self.foes[i].bound.copies) > 0.0;
        let near = (0..self.foes.len()).filter(|k| Some(*k) != hit);
        let near = near.filter(|k| self.foes[*k].at.dist(at) < 5.0 && self.foes[*k].health > 0.0);
        let near = near.filter(|k| mine || self.foes[*k].bound.copies > 0.0);
        let next =
            near.min_by(|a, b| self.foes[*a].at.dist(at).total_cmp(&self.foes[*b].at.dist(at)));
        if let Some(k) = next {
            self.foes[k].health -= amount;
            let at = self.foes[k].at;
            self.events.push(Event::Hit { at, amount: amount as u32, heavy: false });
        }
    }
}

/// What one has found, for the page.
pub fn found(slips: &BTreeSet<Slip>) -> (Vec<Whoever>, Vec<Must>) {
    let who = WHO.into_iter().filter(|w| slips.contains(&Slip::Who(*w)));
    let must = MUST.into_iter().filter(|m| slips.contains(&Slip::Must(*m)));
    (who.collect(), must.collect())
}
