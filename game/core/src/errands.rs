//! People with small errands on the roads. On a dangerous one somebody in a town asks for
//! something from out there, and somebody else comes along once it is quiet. `data/errands.json` holds what they ask and
//! say, and is written by hand; here each errand becomes an ordinary quest. Some of them
//! are against the time.

use crate::items::{Kind, Rarity};
use crate::land::{Land, Person};
use crate::math::{V2, v2};
use crate::quest::{Choice, QUESTS, Quest, Spot};
use crate::seeds::Seed;
use crate::world::{Event, World};
use serde::Deserialize;
use std::sync::LazyLock;

/// Metres a second one has to make on average, with a moment to spare at every stop.
const SWIFT: f32 = 4.6;
const STOP: f32 = 2.5;

#[derive(Deserialize)]
pub struct Errand {
    /// Their name, unless it says something else.
    id: Option<String>,
    pub road: String,
    /// Whoever asks lives in this town, and not beside the road.
    #[serde(default)]
    town: String,
    /// They only come once the road is quiet.
    #[serde(default)]
    after: bool,
    pub who: String,
    pub x: f32,
    pub y: f32,
    hello: String,
    /// What grows along this road, and what they pay with.
    pub seed: Option<Seed>,
    /// How far beside the road it grows, where the ground is narrow.
    pub beside: Option<f32>,
    begin: Vec<String>,
    no: String,
    task: String,
    /// Whether it has to be done in time.
    #[serde(default)]
    swift: bool,
    /// Places along the road, and how far beside its middle.
    spots: Vec<Spot>,
    back: String,
    choices: Vec<Choice>,
    later: String,
}

fn read() -> Vec<Errand> {
    serde_json::from_str(include_str!("../data/errands.json")).expect("it is part of the game")
}

pub static ERRANDS: LazyLock<Vec<Errand>> = LazyLock::new(read);

/// Who waits on this road.
pub fn waiting(road: &str) -> impl Iterator<Item = Person> {
    ERRANDS.iter().filter(move |e| e.road == road && e.town.is_empty()).map(|e| Person {
        who: e.who.clone(),
        at: v2(e.x, e.y),
        talk: vec![e.hello.clone()],
        road: String::new(),
        part: String::new(),
        after: e.after,
    })
}

/// The point this far along a road, and this far beside its middle. Counts from the middle.
pub fn along(land: &Land, p: V2) -> V2 {
    let mut ends: Vec<V2> = land.exits.iter().map(|e| e.come - land.mid).collect();
    ends.sort_by(|a, b| a.x.total_cmp(&b.x));
    let (Some(a), Some(b)) = (ends.first(), ends.last()) else { return p };
    let t = ((p.x - a.x) / (b.x - a.x).max(1.0)).clamp(0.0, 1.0);
    v2(p.x, a.y + (b.y - a.y) * t + p.y)
}

fn lower(who: &str) -> String {
    let mut all = who.chars();
    all.next().map(|c| c.to_lowercase().chain(all).collect()).unwrap_or_default()
}

/// All errands as quests, their places still counted from the middle of the road.
pub(crate) fn quests() -> impl Iterator<Item = Quest> {
    read().into_iter().map(|e| {
        let land = Land::named(&e.road).expect("every errand has a road");
        let place = |s: Spot| Spot { at: along(land, s.at), ..s };
        let name = if e.seed.is_some() { e.who.clone() } else { format!("the {}", lower(&e.who)) };
        let asked = !e.town.is_empty();
        Quest {
            id: e.id.unwrap_or_else(|| e.who.to_lowercase()),
            town: if asked { e.town } else { e.road.clone() },
            place: e.road,
            home: format!("Go back to {name}"),
            giver: e.who,
            begin: e.begin,
            no: e.no,
            task: e.task,
            spots: e.spots.into_iter().map(place).collect(),
            back: e.back,
            here: false,
            hunt: None,
            nightly: false,
            foes: vec![],
            cast: vec![],
            choices: e.choices,
            later: e.later,
            gift: Kind::Charm,
            rarity: if asked { Rarity::Uncommon } else { Rarity::Common },
            xp: if asked { 80 } else { 40 },
            teaches: None,
            part: String::new(),
            seed: e.seed,
            swift: e.swift,
            side: asked,
        }
    })
}

/// Something that has to be done in time: which quest, and the seconds left.
pub type Run = Option<(usize, f32)>;

impl World {
    /// The time begins as soon as nobody talks any more.
    pub(crate) fn set_off(&mut self, quest: usize) {
        let q = &QUESTS[quest];
        if !q.swift {
            return;
        }
        let mut at = self.body.at;
        let mut long = 0.0;
        for s in &q.spots {
            long += s.at.dist(at);
            at = s.at;
        }
        self.run = Some((quest, long / SWIFT + STOP * q.spots.len() as f32));
    }

    /// Seconds left, if there is something to hurry for.
    pub fn hurry(&self) -> Option<f32> {
        self.run.map(|r| r.1)
    }

    pub(crate) fn time_runs(&mut self) {
        let Some((quest, left)) = self.run else { return };
        let q = &QUESTS[quest];
        if self.looks(&q.id) >= q.spots.len() || self.land().id != q.place {
            self.run = None;
        } else if self.talk.is_none() {
            self.run = Some((quest, left - crate::STEP));
            if left <= crate::STEP {
                // Nothing is lost. One can take it on once more.
                self.run = None;
                self.heard.quests.remove(&q.id);
                self.events.extend([Event::TooLate, Event::Saved]);
            }
        }
    }
}
