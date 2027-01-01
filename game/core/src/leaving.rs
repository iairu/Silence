//! Getting out of a town, and being thrown out of one.
//!
//! Nobody tells an outsider how to leave. A way opens once the player knows two different
//! things about it: some are seen beside the arch, some overheard, and whoever knows a road
//! almost says its name. A town that has been hit three
//! times pushes the player onto a dangerous road and shuts its gate for a while.
//! `scripts/quests.py` writes `data/leaving.json`.

use crate::healer::{Speaker, Talk};
use crate::land::{Exit, Land, keep_out};
use crate::math::{V2, v2};
use crate::quest::Step;
use crate::world::{Event, World};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::{LazyLock, Mutex};

/// What one can know about a road. Two different ones open it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Clue {
    Direction,
    Sign,
    Name,
    /// What the road asks of whoever walks it.
    Need,
}

pub const ENOUGH: usize = 2;
/// Blows after which a town has had enough.
pub const PATIENCE: u32 = 3;
/// Quests until a town has agreed never to mention it again.
const SHUT: u32 = 8;
/// Seconds one stands still until one hears what others say, and how far off they may be.
const LISTEN: f32 = 4.0;
const EARSHOT: std::ops::Range<f32> = 2.5..9.0;

#[derive(Debug, Deserialize)]
struct Road {
    name: String,
    see: String,
    hear: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Manner {
    Friendly,
    Wary,
    Proud,
    Sad,
    Selling,
}

#[derive(Debug, Deserialize)]
struct Town {
    mood: Manner,
    /// What people say instead of an answer.
    deflects: String,
    /// The road one is pushed onto, and whether a cart has to take one there.
    banished: String,
    cart: bool,
}

#[derive(Debug, Deserialize)]
struct Leaving {
    roads: BTreeMap<String, Road>,
    towns: BTreeMap<String, Town>,
}

static LEAVING: LazyLock<Leaving> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../data/leaving.json")).expect("it is part of the game")
});

fn road(id: &str) -> Option<&'static Road> {
    let all: &'static Leaving = &LEAVING;
    all.roads.get(id)
}

/// Where something can be seen that tells about this way: beside its arch, clear of people.
fn sign_at(land: &Land, e: &Exit) -> V2 {
    let out = (e.at - e.come).norm();
    let mid = e.come + out * 1.5;
    let spots =
        [2.6, -2.6, 3.6, -3.6, 1.6, -1.6].map(|side| (side, mid + v2(-out.y, out.x) * side));
    let clear = |at: V2| {
        keep_out(at, 0.6).dist(at) < 0.1 && land.people.iter().all(|p| p.at.dist(at) > 3.2)
    };
    spots.into_iter().map(|s| s.1).find(|at| clear(*at)).unwrap_or(mid)
}

/// The name of a town as people say it, without what some add to it.
fn capital(id: &str) -> String {
    id[..1].to_uppercase() + &id[1..]
}

/// A name that somebody stops halfway through.
fn bitten(name: &str) -> String {
    format!("{}…", &name[..name.len().div_ceil(2).max(3)])
}

/// A line put together while playing. Each is kept once, for as long as the game runs.
fn kept(line: String) -> &'static str {
    static LINES: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());
    let mut all = LINES.lock().unwrap_or_else(|e| e.into_inner());
    if let Some(known) = all.get(line.as_str()) {
        return known;
    }
    let line: &'static str = line.leak();
    all.insert(line);
    line
}

impl World {
    fn town(&self) -> Option<&'static Town> {
        let all: &'static Leaving = &LEAVING;
        all.towns.get(&self.land().id)
    }

    fn clues(&self, road: &str) -> usize {
        self.heard.clues.get(road).map_or(0, |c| c.len())
    }

    /// Whether the player knows something about a way, and not yet enough.
    pub(crate) fn guesses(&self) -> bool {
        let open = |e: &&Exit| !self.knows(&e.to);
        self.land().exits.iter().filter(open).any(|e| self.clues(&e.to) > 0)
    }

    /// The player has found something out about a road.
    pub(crate) fn find_out(&mut self, road: &str, clue: Clue) {
        if self.knows(road) || !self.heard.clues.entry(road.into()).or_default().insert(clue) {
            return;
        }
        let opens = self.clues(road) >= ENOUGH;
        if opens {
            self.heard.ways.push(road.into());
            self.events.push(Event::Learned);
        }
        self.events.push(Event::Clue { opens });
        self.events.push(Event::Saved);
    }

    /// People on a road know what the next one asks of whoever walks it.
    pub(crate) fn hear_of_a_road(&mut self) {
        let towns = self.land().exits.iter().filter_map(|e| Land::named(&e.to));
        let mut next = towns.flat_map(|t| &t.exits).filter(|e| !self.knows(&e.to));
        if let Some(e) = next.next() {
            self.find_out(&e.to, self.told_of(&e.to));
        }
    }

    /// The name of the road, or what it asks, whichever is missing.
    fn told_of(&self, road: &str) -> Clue {
        let named = self.heard.clues.get(road).is_some_and(|c| c.contains(&Clue::Name));
        if named { Clue::Need } else { Clue::Name }
    }

    // ---- seeing and hearing -------------------------------------------------------

    /// Signs beside the arches that nobody has looked at yet.
    pub fn signs(&self) -> impl Iterator<Item = (&'static Exit, V2)> + '_ {
        let land = self.land();
        let town = !land.road && !self.in_demo();
        let new = |e: &&Exit| !self.heard.said.contains(&format!("{}/seen", e.to));
        land.exits.iter().filter(move |_| town).filter(new).map(|e| (e, sign_at(land, e)))
    }

    pub(crate) fn sign(&self) -> Option<&'static Exit> {
        let at = self.body.at;
        // Somebody who stands nearer comes first.
        let person = self.person().map_or(f32::MAX, |i| self.land().people[i].at.dist(at));
        self.signs().find(|s| s.1.dist(at) < person.min(2.4)).map(|s| s.0)
    }

    pub(crate) fn look_closer(&mut self, e: &'static Exit) {
        let Some(road) = road(&e.to) else { return };
        let at = self.body.at;
        self.talk = Some(Talk::new(Speaker::Spot(at), vec![&road.see]));
        self.heard.said.insert(format!("{}/seen", e.to));
        self.find_out(&e.to, Clue::Sign);
    }

    /// Whoever stands still, and does not talk, hears what people say who know a road.
    pub(crate) fn listen(&mut self) {
        let quiet = self.talk.is_none() && self.body.moving < 0.1 && self.body.fight == 0.0;
        self.still = if quiet && !self.body.spirit { self.still + crate::STEP } else { 0.0 };
        if self.still < LISTEN || self.land().road || self.in_demo() {
            return;
        }
        let at = self.body.at;
        let new = |id: &str| !self.heard.said.contains(&format!("{id}/heard"));
        let near = self.land().people.iter().filter(|p| !p.road.is_empty());
        let near = near.filter(|p| EARSHOT.contains(&p.at.dist(at)) && new(&p.road));
        let Some(p) = near.min_by(|a, b| a.at.dist(at).total_cmp(&b.at.dist(at))) else { return };
        let Some(road) = road(&p.road) else { return };
        self.still = 0.0;
        self.body.facing = (p.at - at).norm();
        let words = vec!["(They haven’t noticed you. You can hear every word.)", &road.hear];
        self.talk = Some(Talk::new(Speaker::Spot(at), words));
        self.heard.said.insert(format!("{}/heard", p.road));
        self.find_out(&p.road, self.told_of(&p.road));
    }

    // ---- asking -------------------------------------------------------------------

    /// Somebody who has talked with the player for a while, or has nothing else to say.
    pub(crate) fn warm(&self, who: &str, small_talk: usize) -> bool {
        let begins = format!("{}/Say", self.key(who));
        let said = self.heard.said.iter().filter(|s| s.starts_with(&begins)).count();
        said >= small_talk.min(2)
    }

    /// Instead of an answer.
    pub(crate) fn no_answer(&self, about_road: bool) -> Vec<&'static str> {
        let Some(town) = self.town() else { return vec!["I couldn’t say."] };
        if about_road {
            return vec![&town.deflects];
        }
        vec![match town.mood {
            Manner::Friendly => "Oh, you’ll find your way round! Have you eaten?",
            Manner::Wary => "Who wants to know?",
            Manner::Proud => "If you lived here, you’d know.",
            Manner::Sad => "It doesn’t matter what it’s called. Not to somebody passing through.",
            Manner::Selling => "That’s information. Information isn’t free.",
        }]
    }

    /// Whoever knows a road almost says where it goes, and bites their tongue.
    pub(crate) fn let_slip(&mut self, id: &str) -> Option<&'static str> {
        let named = self.heard.clues.get(id).is_some_and(|c| c.contains(&Clue::Name));
        if named || self.knows(id) {
            return None;
        }
        let (land, town) = (Land::named(id)?, self.town()?);
        let to = &land.exits.iter().find(|e| e.to != self.land().id)?.to;
        self.find_out(id, Clue::Name);
        let to = bitten(&capital(to));
        let line = match town.mood {
            Manner::Friendly => format!("That road? That’s the one to {to} Oh! Have you eaten?"),
            Manner::Wary => format!("It’s not as if it went to {to} I didn’t say anything."),
            Manner::Proud => format!("Everybody here knows that it goes to {to} Everybody HERE."),
            Manner::Sad => format!("They all went to {to} No. It doesn’t matter."),
            Manner::Selling => format!("That’s the quickest way to {to} Ha! No. That costs extra."),
        };
        Some(kept(line))
    }

    /// The names of towns the player knows no way to are bitten off halfway.
    pub(crate) fn swallow(&self, words: Vec<&'static str>) -> Vec<&'static str> {
        let here = self.land();
        let strange = |e: &&Exit| !here.road && !self.knows(&e.to);
        let names: Vec<String> = here
            .exits
            .iter()
            .filter(strange)
            .filter_map(|e| Land::named(&e.to)?.exits.iter().find(|e| e.to != here.id))
            .map(|e| capital(&e.to))
            .collect();
        let cut = |line: &'static str| match names.iter().find(|n| line.contains(n.as_str())) {
            Some(name) => {
                let half = bitten(name);
                kept(line.replace(&format!("{name}?"), &half).replace(name.as_str(), &half))
            }
            None => line,
        };
        words.into_iter().map(cut).collect()
    }

    /// Who told the player about a road tells them again.
    pub(crate) fn again(&mut self, id: &str, talk: &'static [String]) -> Vec<&'static str> {
        let (Some(road), Some(town)) = (road(id), self.town()) else { return vec![] };
        let before = talk.split_last().map_or(&[][..], |t| t.1).iter().map(String::as_str);
        let mut words: Vec<&'static str> = before.collect();
        words.push(&road.name);
        words.push(match town.mood {
            Manner::Friendly => "…Who told you? Well. At least eat something before you go.",
            Manner::Wary => "…I didn’t tell you that. Somebody did, but not me.",
            Manner::Proud => "You’ve found it by yourself, then. Fine. That’s how it should be.",
            Manner::Sad => "You’ll go, then. Everybody goes, once they know what it’s called.",
            Manner::Selling => "You’ve already paid somebody for that. I can see it.",
        });
        words
    }

    // ---- being thrown out ---------------------------------------------------------

    /// The town has had enough.
    pub(crate) fn throw_out(&mut self) {
        let here = self.land();
        let Some(town) = self.town() else { return };
        // Where somebody has already won, another road has to do.
        let wild = |id: &str| {
            let beaten = self.heard.beaten.get(id).map_or(0, |b| b.len());
            Land::named(id).is_some_and(|l| l.danger > 0 && beaten < l.foes.len())
        };
        let others = || here.exits.iter().map(|e| e.to.as_str());
        let to = std::iter::once(town.banished.as_str()).chain(others()).find(|id| wild(id));
        let Some(to) = to.or_else(|| others().next()) else { return };
        let (Some(land), Some(way)) = (Land::named(to), road(to)) else { return };
        let cart = town.cart && to == town.banished;
        let side = land.exits.iter().position(|e| e.to == here.id).unwrap_or(0);
        self.heard.anger.remove(&here.id);
        self.heard.shut.insert(here.id.clone(), SHUT);
        self.heard.thrown = here.id.clone();
        if !self.knows(to) {
            self.heard.ways.push(to.into());
        }
        let words = vec![
            "(Everybody comes. Nobody shouts. Somebody has already packed your bag.)",
            if cart {
                "(A sack over your head, and then a cart. It takes a long time.)"
            } else {
                "(They walk you to the arch and push you through the mist.)"
            },
            way.name.as_str(),
            "(Somebody shouts that after you. Then the gate shuts.)",
        ];
        self.talk = Some(Talk::new(Speaker::Spot(self.body.at), words));
        self.expelled = Some((land.index(), land.exits[side].come, side));
    }

    /// Whether a town is about to throw the player out.
    pub fn expelled(&self) -> bool {
        self.expelled.is_some()
    }

    /// Once everything is said, one is on the road.
    pub(crate) fn expel(&mut self) {
        if self.talk.is_none()
            && let Some((place, at, side)) = self.expelled.take()
        {
            self.leave(place, at, side);
        }
    }

    /// Whether the gate at this end of a road is shut to the player.
    pub(crate) fn shut(&self, e: &Exit) -> bool {
        self.land().road && !self.body.spirit && self.heard.shut.contains_key(&e.to)
    }

    pub(crate) fn shut_gate(&self) -> Option<usize> {
        let near = |e: &Exit| e.at.dist(self.body.at) < 5.0 && self.shut(e);
        self.land().exits.iter().position(near).filter(|_| !self.held)
    }

    /// Somebody stands behind a shut gate.
    pub(crate) fn at_the_gate(&self, exit: usize) -> Talk {
        let at = Speaker::Spot(self.body.at);
        if self.heard.thrown == self.land().exits[exit].to {
            return Talk::new(at, vec!["(Nobody answers. Behind the gate somebody is sweeping.)"]);
        }
        let asks = vec!["I hit somebody. I’d like to settle it.", "(Walk away.)"];
        let old = vec![false; asks.len()];
        let words = vec!["(Two people sit in front of the gate. They stop talking.)"];
        Talk { asks, old, step: Some(Step::Gate(exit)), ..Talk::new(at, words) }
    }

    pub(crate) fn settle_it(&mut self, exit: usize, n: usize) {
        if n > 0 {
            return;
        }
        let town = self.land().exits[exit].to.clone();
        self.heard.shut.remove(&town);
        let words = vec![
            "(They fetch the one it was about. It takes a while.)",
            "…Well. You came back to say it. Come in, then.",
        ];
        self.talk = Some(Talk::new(Speaker::Spot(self.body.at), words));
    }

    /// Something else has happened in the world.
    pub(crate) fn gates_open(&mut self) {
        self.heard.shut.retain(|_, quests| {
            *quests -= 1;
            *quests > 0
        });
    }
}
