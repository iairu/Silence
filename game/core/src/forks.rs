//! Two ways on. After some answers one can say one of two things, and only one of them: the
//! other stays closed until the player has slept. Every tone leads to something, and nothing
//! on the screen tells what. `scripts/quests.py` writes the ways into `data/talks.json`.

use crate::items::Rarity;
use crate::land::keep_out;
use crate::leaving::Clue;
use crate::math::V2;
use crate::seeds::Seed;
use crate::world::{Drop, Event, Loot, World};
use crate::zones::zone;
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Way {
    pub say: String,
    pub then: Vec<String>,
    pub gets: Brings,
}

/// What a way brings.
#[derive(Debug, Deserialize)]
pub enum Brings {
    /// Something worth knowing.
    Word,
    /// Nothing but a face. Whoever gets only that is told something on leaving.
    Mood,
    Coins(u32),
    /// Something to eat, and for how many meals.
    Food(String, u32),
    Seed(Seed),
    /// Something to keep in a pocket.
    Thing(String),
    /// Something that now lies in this part of the town.
    Find(String, String),
    Road(String, Clue),
}

impl World {
    /// Whether this fork is still open today.
    pub(crate) fn forks(&self, key: &str) -> bool {
        !self.heard.taken.contains(key)
    }

    /// The player went this way. What it brings comes only once.
    pub(crate) fn take_way(&mut self, key: &str, k: usize, way: &'static Way) {
        self.heard.taken.insert(key.into());
        self.cheered = matches!(way.gets, Brings::Mood);
        if !self.heard.given.insert(format!("{key}/{k}")) {
            return;
        }
        let got = |text: String| Event::Got { text };
        match &way.gets {
            Brings::Word | Brings::Mood => {}
            Brings::Coins(n) => self.coins(*n),
            Brings::Food(what, n) => {
                self.hero.meals += n;
                self.events.push(got(what.clone()));
            }
            Brings::Seed(seed) => self.give(*seed, 3),
            Brings::Thing(what) => self.pocket(what),
            Brings::Find(..) => {
                let town = self.land().id.clone();
                self.heard.lying.entry(town).or_default().insert(format!("{key}/{k}"));
                self.lay_out();
            }
            Brings::Road(road, piece) => self.find_out(road, *piece),
        }
        self.events.push(Event::Saved);
    }

    pub(crate) fn coins(&mut self, n: u32) {
        self.hero.scrap[Rarity::Uncommon as usize] += n;
        self.events.push(Event::Got { text: format!("{n} Uncommon scrap") });
    }

    pub(crate) fn pocket(&mut self, what: &str) {
        self.hero.pockets.push(what.into());
        self.events.push(Event::Got { text: what.into() });
    }

    /// Puts down what people said lies somewhere in this town.
    pub(crate) fn lay_out(&mut self) {
        let town = self.land().id.clone();
        for key in self.heard.lying.get(&town).cloned().unwrap_or_default() {
            let here = |d: &Drop| matches!(&d.loot, Loot::Find(k) if *k == key);
            if self.drops.iter().any(here) {
                continue;
            }
            let Some(Brings::Find(_, part)) = self.way(&key).map(|w| &w.gets) else { continue };
            let Some(part) = zone(&town).and_then(|z| z.parts.iter().find(|p| p.id == *part))
            else {
                continue;
            };
            let middle = self.land().mid + V2 { x: part.x, y: part.y };
            let id = self.id();
            let at = self.dry(keep_out(middle, 0.5));
            self.drops.push(Drop { id, at, loot: Loot::Find(key) });
        }
    }

    /// The next place on dry land.
    fn dry(&self, at: V2) -> V2 {
        let land = self.land();
        let good = |p: &V2| land.free(*p) > 0.6 && keep_out(*p, 0.5).dist(*p) < 0.1;
        let around = (0..240).map(|i| {
            let (turn, far) = (i as f32 * 2.4, 0.09 * i as f32);
            at + V2 { x: turn.cos(), y: turn.sin() } * far
        });
        around.into_iter().find(good).unwrap_or(at)
    }

    /// The player has found it.
    pub(crate) fn found(&mut self, key: &str) {
        let town = self.land().id.clone();
        if let Some(lying) = self.heard.lying.get_mut(&town) {
            lying.remove(key);
        }
        let Some(Brings::Find(what, _)) = self.way(key).map(|w| &w.gets) else { return };
        // "9 coins" and "5 mushrooms" are counted, everything else is kept.
        match what.split_once(' ').and_then(|(n, of)| Some((n.parse().ok()?, of))) {
            Some((n, "coins")) => self.coins(n),
            Some((n, _)) => {
                self.hero.meals += n / 2;
                self.events.push(Event::Got { text: what.clone() });
            }
            None => {
                let bare = what.trim_start_matches("an ").trim_start_matches("a ");
                let bare = bare.trim_start_matches("the ");
                let mut letters = bare.chars();
                let first = letters.next().map(|c| c.to_uppercase().to_string());
                self.pocket(&(first.unwrap_or_default() + letters.as_str()));
            }
        }
    }
}
