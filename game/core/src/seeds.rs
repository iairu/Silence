//! Seeds: they grow beside the safe roads, and grow back while the player sleeps. Each kind
//! can be thrown in a fight, and planted in a town, where it stays. Some can be eaten.

use crate::combat::Shape;
use crate::enemy::{Foe, Mood};
use crate::errands::{ERRANDS, along};
use crate::land::{Land, keep_out, lands};
use crate::math::{V2, v2};
use crate::quest::room;
use crate::world::{Event, World};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Seed {
    Turnhead,
    Pepperpod,
    Burr,
    BellPea,
    WaterNut,
    DrumBean,
    GlassThistle,
    LateCrocus,
}

pub const SEEDS: [Seed; 8] = [
    Seed::Turnhead,
    Seed::Pepperpod,
    Seed::Burr,
    Seed::BellPea,
    Seed::WaterNut,
    Seed::DrumBean,
    Seed::GlassThistle,
    Seed::LateCrocus,
];

/// Plants in the whole world that remember who planted them.
const GARDEN: usize = 60;
/// How far a seed flies, and for how long.
const THROW: f32 = 9.0;
const FLIGHT: f32 = 0.4;

impl Seed {
    pub fn name(self) -> &'static str {
        match self {
            Seed::Turnhead => "Turnhead",
            Seed::Pepperpod => "Pepperpod",
            Seed::Burr => "Burr",
            Seed::BellPea => "Bell pea",
            Seed::WaterNut => "Water nut",
            Seed::DrumBean => "Drum bean",
            Seed::GlassThistle => "Glass thistle",
            Seed::LateCrocus => "Late crocus",
        }
    }

    fn pick(self) -> &'static str {
        match self {
            Seed::Turnhead => "Pick turnhead seeds",
            Seed::Pepperpod => "Pick pepperpods",
            Seed::Burr => "Pick burrs",
            Seed::BellPea => "Pick bell peas",
            Seed::WaterNut => "Pick water nuts",
            Seed::DrumBean => "Pick drum beans",
            Seed::GlassThistle => "Pick glass thistles",
            Seed::LateCrocus => "Pick late crocuses",
        }
    }

    /// What it does when it is thrown, as far as one can tell by looking at it.
    pub fn thrown(self) -> &'static str {
        match self {
            Seed::Turnhead => "Crows go for it, and leave you alone",
            Seed::Pepperpod => "It bursts, and small enemies jump back",
            Seed::Burr => "It sticks, and whoever it sticks to is slower",
            Seed::BellPea => "It rattles where it lands",
            Seed::WaterNut => "It bounces, and hits twice",
            Seed::DrumBean => "It hops to the nearest enemy and knocks it over",
            Seed::GlassThistle => "A flash that blinds everybody around it",
            Seed::LateCrocus => "Nothing happens. It’s a flower",
        }
    }

    /// What it does when it is eaten by a fire, until the player sleeps again.
    pub fn eaten(self) -> Option<&'static str> {
        match self {
            Seed::Turnhead => Some("Stamina comes back faster"),
            Seed::Pepperpod => Some("The first blow on everybody burns"),
            Seed::WaterNut => Some("You recover by yourself when you are badly hurt"),
            Seed::DrumBean => Some("You dodge further"),
            Seed::LateCrocus => Some("You carry two more meals"),
            _ => None,
        }
    }
}

/// Something the player has put into the ground.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Plant {
    pub town: String,
    pub seed: Seed,
    pub at: V2,
    /// How often the player has slept since then.
    pub nights: u32,
}

/// A seed in the air.
#[derive(Clone, Copy, Debug)]
pub struct Lob {
    pub seed: Seed,
    pub from: V2,
    pub to: V2,
    pub t: f32,
}

impl Lob {
    /// Where it is, and how high.
    pub fn now(&self) -> (V2, f32) {
        let t = (self.t / FLIGHT).min(1.0);
        (self.from + (self.to - self.from) * t, 1.2 * (1.0 - t) + 4.0 * t * (1.0 - t))
    }
}

/// Where seeds grow along each safe road.
static PATCHES: LazyLock<Vec<Vec<(Seed, V2)>>> = LazyLock::new(|| {
    let grow = |land: &Land| {
        let Some((e, seed)) =
            ERRANDS.iter().find(|e| e.road == land.id).and_then(|e| e.seed.map(|seed| (e, seed)))
        else {
            return vec![];
        };
        let spot = |n: usize| {
            let side = e.beside.unwrap_or(6.5) * if n.is_multiple_of(2) { 1.0 } else { -1.0 };
            let x = -50.0 + 20.0 * n as f32 + 3.0 * (n as f32 * 2.3 + land.mid.x).sin();
            (seed, room(land, along(land, v2(x, side)), 0.6))
        };
        (0..6).map(spot).collect()
    };
    lands().iter().map(grow).collect()
});

pub fn patches(land: &Land) -> &'static [(Seed, V2)] {
    &PATCHES[land.index()]
}

impl World {
    /// Everything that grows here and can be picked now.
    pub fn ripe(&self) -> impl Iterator<Item = (usize, Seed, V2)> + '_ {
        let demo = self.in_demo();
        let new = |n: usize| !self.heard.picked.contains(&self.key(&n.to_string()));
        let all = patches(self.land()).iter().enumerate().map(|(n, p)| (n, p.0, p.1));
        all.filter(move |p| !demo && new(p.0))
    }

    pub(crate) fn patch(&self) -> Option<(usize, Seed)> {
        let near = |p: &(usize, Seed, V2)| p.2.dist(self.body.at) < 1.6;
        self.ripe().find(near).map(|p| (p.0, p.1))
    }

    pub(crate) fn pickable(&self) -> Option<&'static str> {
        self.patch().map(|p| p.1.pick())
    }

    pub(crate) fn pick(&mut self, n: usize, seed: Seed) {
        let key = self.key(&n.to_string());
        self.heard.picked.insert(key);
        self.give(seed, 2);
    }

    pub(crate) fn give(&mut self, seed: Seed, n: u32) {
        *self.hero.seeds.entry(seed).or_default() += n;
        self.hero.hand.get_or_insert(seed);
        self.events.push(Event::Got { text: format!("{n} {}", seed.name()) });
        self.events.push(Event::Saved);
    }

    /// Takes one out of the bag. When they run out, the next kind comes to hand.
    fn take(&mut self, seed: Seed) -> bool {
        let Some(n) = self.hero.seeds.get_mut(&seed).filter(|n| **n > 0) else { return false };
        *n -= 1;
        if *n == 0 {
            self.hero.seeds.remove(&seed);
            if self.hero.hand == Some(seed) {
                self.hero.hand = self.hero.seeds.keys().next().copied();
            }
        }
        true
    }

    // ---- what one does with them --------------------------------------------------

    pub(crate) fn hold_seed(&mut self, seed: Seed) {
        if self.hero.seeds.contains_key(&seed) {
            self.hero.hand = Some(seed);
        }
    }

    pub(crate) fn throw_seed(&mut self, aim: V2) {
        let Some(seed) = self.hero.hand.filter(|_| self.talk.is_none()) else { return };
        if self.lobs.len() > 2 || !self.take(seed) {
            return;
        }
        let at = self.body.at;
        let ahead = |f: &V2| (*f - at).norm().dot(aim) > 0.6 && f.dist(at) < THROW;
        let near = self.foes.iter().map(|f| f.at).filter(ahead);
        let to = near.min_by(|a, b| a.dist(at).total_cmp(&b.dist(at)));
        self.body.facing = aim;
        self.lobs.push(Lob { seed, from: at, to: to.unwrap_or(at + aim * 6.0), t: 0.0 });
    }

    pub(crate) fn move_lobs(&mut self) {
        self.lobs.iter_mut().for_each(|l| l.t += crate::STEP);
        let (down, up) = self.lobs.iter().copied().partition(|l: &Lob| l.t >= FLIGHT);
        self.lobs = up;
        let down: Vec<Lob> = down;
        down.into_iter().for_each(|l| self.burst(l.seed, l.to));
    }

    fn burst(&mut self, seed: Seed, at: V2) {
        let around = |foes: &[crate::enemy::Enemy], far: f32| -> Vec<usize> {
            let mut all: Vec<usize> = (0..foes.len()).collect();
            all.retain(|i| foes[*i].foe != Foe::Cart && foes[*i].at.dist(at) < far);
            all.sort_by(|a, b| foes[*a].at.dist(at).total_cmp(&foes[*b].at.dist(at)));
            all
        };
        self.events.push(Event::Burst { at, seed });
        let big = |f: &crate::enemy::Enemy| f.foe.heavy() || f.leads();
        match seed {
            Seed::Turnhead => {
                for i in around(&self.foes, 12.0) {
                    if self.foes[i].foe == Foe::Crow {
                        self.foes[i].mood = Mood::Flee { t: 3.0 };
                    }
                }
            }
            Seed::Pepperpod => {
                for i in around(&self.foes, 3.4) {
                    let f = &mut self.foes[i];
                    if !big(f) {
                        f.push = (f.at - at + f.facing * -0.1).norm() * 10.0;
                        f.mood = Mood::Staggered { t: 0.9 };
                    }
                }
            }
            Seed::Burr => {
                for i in around(&self.foes, 2.6) {
                    self.foes[i].stuck = 7.0;
                }
            }
            Seed::BellPea => self.noise = (at, 26.0),
            Seed::WaterNut => {
                if let Some(&i) = around(&self.foes, 3.0).first() {
                    let damage = 9.0 + 2.0 * self.hero.level as f32;
                    self.hit_foe(i, damage, false, 1.0, Shape::Bolt);
                    self.hit_foe(i, damage, true, 1.0, Shape::Bolt);
                }
            }
            Seed::DrumBean => {
                if let Some(&i) = around(&self.foes, 8.0).first() {
                    let f = &mut self.foes[i];
                    f.mood = Mood::Staggered { t: if big(f) { 1.0 } else { 2.2 } };
                }
            }
            Seed::GlassThistle => {
                for i in around(&self.foes, 6.0) {
                    let f = &mut self.foes[i];
                    f.veiled = false;
                    f.mood = Mood::Staggered { t: if big(f) { 0.7 } else { 1.5 } };
                }
            }
            Seed::LateCrocus => {}
        }
    }

    pub(crate) fn eat_seed(&mut self, seed: Seed) {
        if !self.by_the_fire() {
            return self.events.push(Event::Say { text: "Cook it at a fire first" });
        }
        if seed.eaten().is_none() {
            return self.events.push(Event::Say { text: "You can’t eat it. You did try" });
        }
        if self.take(seed) {
            self.hero.supper = Some(seed);
            if seed == Seed::LateCrocus {
                self.hero.meals += 2;
            }
            self.events.extend([Event::Ate, Event::Saved]);
        }
    }

    /// Whether the player ate this at the last fire.
    pub(crate) fn tastes(&self, seed: Seed) -> bool {
        self.hero.supper == Some(seed)
    }

    pub(crate) fn plant(&mut self, seed: Seed) {
        let land = self.land();
        let at = self.body.at + self.body.facing * 1.1;
        let say = |text| Event::Say { text };
        if land.road || self.in_demo() {
            return self.events.push(say("Nobody would water it here. Plant it in a town"));
        }
        let wet = land.wet(at);
        let free = self.heard.garden.iter().all(|p| p.at.dist(at) > 0.8);
        if !free || keep_out(at, 0.3).dist(at) > 0.05 || self.heard.garden.len() >= GARDEN {
            return self.events.push(say("There is no room for it here"));
        }
        if (seed == Seed::WaterNut) != wet {
            let text = if wet { "It is too wet for it here" } else { "It needs water" };
            return self.events.push(say(text));
        }
        if self.take(seed) {
            self.heard.garden.push(Plant { town: land.id.clone(), seed, at, nights: 0 });
            self.events.extend([say("Planted. It needs a night"), Event::Saved]);
        }
    }

    /// What the player planted in this place.
    pub fn garden(&self) -> impl Iterator<Item = &Plant> {
        let here = &self.land().id;
        self.heard.garden.iter().filter(move |p| p.town == *here)
    }

    pub(crate) fn grow(&mut self) {
        self.heard.garden.iter_mut().for_each(|p| p.nights += 1);
        self.heard.picked.clear();
        self.hero.supper = None;
    }
}
