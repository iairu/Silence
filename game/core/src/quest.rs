//! Quests: somebody asks for something, the player looks into it, and then
//! decides what to say about it.
//!
//! Nothing ever says which answer was right. A refusal is an answer too. Most answers
//! pay the same, some bring something of their own, and the choice is kept. `scripts/quests.py` writes them all to `data/quests.json`.

use crate::enemy::{Foe, Mood};
use crate::errands;
use crate::healer::{Speaker, Talk};
use crate::items::{Kind, Rarity};
use crate::land::{Land, keep_out};
use crate::leaving::Clue;
use crate::math::{V2, v2};
use crate::seeds::Seed;
use crate::world::{Event, World};
use serde::{Deserialize, Serialize};
use std::sync::LazyLock;

#[derive(Debug, Deserialize)]
pub struct Quest {
    pub id: String,
    pub town: String,
    /// Where things are found: the same town, or a road that leaves it.
    pub place: String,
    /// Nobody, if one simply comes across it.
    pub giver: String,
    pub begin: Vec<String>,
    /// What they say to a no.
    pub no: String,
    /// The one thing to do now, and then where to go with it.
    pub task: String,
    pub home: String,
    /// What is found, one after the other.
    pub spots: Vec<Spot>,
    /// What the giver asks in the end.
    pub back: String,
    /// It ends at the last spot, and not with the giver.
    pub here: bool,
    /// Driving these off around a point solves it too.
    pub hunt: Option<(Foe, f32, f32, f32)>,
    /// They come back every night until it is solved. Nobody else ever does.
    #[serde(default)]
    pub nightly: bool,
    /// Who else waits there, whether anybody asked for help or not.
    pub foes: Vec<(Foe, f32, f32)>,
    /// Who stands there only for this: what they are, and where.
    pub cast: Vec<(String, f32, f32)>,
    pub choices: Vec<Choice>,
    /// What the giver says from then on.
    pub later: String,
    pub gift: Kind,
    pub rarity: Rarity,
    pub xp: u32,
    pub teaches: Option<usize>,
    /// The part of the town whose name one learns.
    pub part: String,
    /// On the safe roads people pay with seeds, and some things have to be done in time.
    #[serde(default)]
    pub seed: Option<Seed>,
    #[serde(default)]
    pub swift: bool,
    /// One of the small ones. What leads onto a road waits until the player knows that road.
    #[serde(default)]
    pub side: bool,
}

#[derive(Debug, Deserialize)]
pub struct Spot {
    #[serde(flatten)]
    pub at: V2,
    /// It is beside somebody, and comes before talking with them.
    #[serde(default)]
    pub near: String,
    /// What lies there, for the picture.
    #[serde(default)]
    pub shows: String,
    pub does: String,
    pub says: Vec<String>,
}

#[derive(Debug, Deserialize)]
pub struct Choice {
    pub say: String,
    pub then: Vec<String>,
    /// How much one must have found to say this.
    #[serde(default)]
    pub needs: usize,
    /// What it brings instead of the usual.
    pub gets: Option<Gets>,
}

#[derive(Clone, Debug, Deserialize)]
pub enum Gets {
    Nothing,
    /// Uncommon scrap, the only coin there is so far.
    Scrap(u32),
    Meals(u32),
    Item(Kind, Rarity),
    /// Something to keep in a pocket.
    Thing(String),
}

/// How far the player is with one quest.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Progress {
    pub seen: usize,
    #[serde(default)]
    pub beaten: bool,
    /// What the player said in the end.
    #[serde(default)]
    pub said: Option<usize>,
}

/// What an answer in a conversation is about.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Offer(usize),
    Look(usize),
    End(usize),
    /// Talking with somebody, and facing somebody one has struck.
    Chat(usize),
    Sorry(usize),
    /// In front of a gate that is shut.
    Gate(usize),
    /// This fish is in the hand, and there is no basket for it.
    Catch(usize),
}

const OFFER: [&str; 2] = ["I’ll do that.", "No."];

/// The nearest place from here where somebody of this size can stand.
pub(crate) fn room(land: &Land, at: V2, size: f32) -> V2 {
    let fits = |p: &V2| land.holds(*p) && keep_out(*p, size).dist(*p) < 0.01;
    (0..400)
        .map(|i| land.mid + at + V2::from_angle(i as f32 * 2.4) * (0.25 * (i as f32).sqrt() * 1.6))
        .find(fits)
        .unwrap_or(land.mid + at)
}

/// The same a few steps from somebody, with open ground between, and out of everybody's talk.
fn beside(land: &Land, who: V2, at: V2) -> V2 {
    let open = |p: V2| {
        let steps = (p.dist(who) / 0.4) as usize;
        let on = |i: usize| who + (p - who) * (i as f32 / steps.max(1) as f32);
        let free = |q: V2| q.dist(who) < 1.4 || keep_out(q, 0.45).dist(q) < 0.01;
        let dry = |q: V2| land.holds(q) && land.free(q) > 0.75 && free(q);
        let far = |from: &V2, room: f32| from.dist(p) > room;
        (0..=steps).map(on).all(dry)
            && land.people.iter().all(|o| far(&o.at, 2.7))
            && land.healers.iter().chain([&land.camp]).all(|o| far(o, 4.5))
            && land.exits.iter().all(|e| far(&e.at, 7.0))
            && land.chests.iter().all(|c| far(&c.0, 2.5))
    };
    (0..500)
        .map(|i| at + V2::from_angle(i as f32 * 2.4) * (0.4 * (i as f32).sqrt()))
        .map(|p| room(land, p, 0.7))
        .find(|p| open(*p))
        .unwrap_or_else(|| room(land, at, 0.7))
}

/// Something people have heard. It points at a big encounter and never says how to beat it.
#[derive(Deserialize)]
pub struct Rumour {
    pub town: String,
    pub who: String,
    pub about: String,
    pub line: String,
}

pub static RUMOURS: LazyLock<Vec<Rumour>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../data/rumours.json")).expect("rumours are part of it")
});

pub static QUESTS: LazyLock<Vec<Quest>> = LazyLock::new(|| {
    let mut all: Vec<Quest> = serde_json::from_str(include_str!("../data/quests.json"))
        .expect("the quests are part of the game");
    all.extend(errands::quests());
    for q in &mut all {
        let land = Land::named(&q.place).expect("every quest has a place");
        for s in &mut q.spots {
            if let Some(p) = land.people.iter().find(|p| p.who == s.near) {
                // So far towards the middle of the town, and so far aside. Or right beside them.
                let way = (land.camp - p.at).norm();
                let (on, aside) = if s.at.x > 0.0 { (s.at.x, s.at.y) } else { (1.6, 0.0) };
                s.at = p.at - land.mid + way * on + v2(-way.y, way.x) * aside;
                if on > 2.5 {
                    s.near.clear();
                    s.at = beside(land, p.at, s.at);
                    continue;
                }
            }
            s.at = room(land, s.at, 0.7);
        }
        for c in &mut q.cast {
            let at = room(land, v2(c.1, c.2), 0.7);
            (c.1, c.2) = (at.x, at.y);
        }
        // On a side quest they wait near the last thing.
        if let Some(last) = q.spots.last().filter(|_| q.side).map(|s| s.at - land.mid) {
            q.foes.iter_mut().for_each(|f| (f.1, f.2) = (f.1 + last.x, f.2 + last.y));
        }
        // Evens always come in threes, side by side.
        let placed = q.foes.iter().flat_map(|&(foe, x, y)| {
            let n = if foe == Foe::Even { 3 } else { 1 };
            (0..n).map(move |k| (foe, v2(x + k as f32 * 1.5, y)))
        });
        q.foes = placed
            .map(|(foe, at)| (foe, room(land, at, foe.stats().size + 0.1)))
            // Where there is a cart, there are bees.
            .flat_map(|(foe, at)| {
                let bees = (foe == Foe::Cart).then_some((Foe::Bees, at.x, at.y));
                std::iter::once((foe, at.x, at.y)).chain(bees)
            })
            .collect();
        if let Some(h) = &mut q.hunt {
            (h.1, h.2) = (h.1 + land.mid.x, h.2 + land.mid.y);
        }
    }
    all
});

/// Everything quests want looked at in this place: which quest, the how manieth, and where.
pub fn things(land: &Land) -> impl Iterator<Item = (&'static str, usize, V2)> + use<'_> {
    let here = |q: &&'static Quest| q.place == land.id;
    QUESTS
        .iter()
        .filter(here)
        .flat_map(|q| q.spots.iter().enumerate().map(|(i, s)| (q.id.as_str(), i, s.at)))
}

impl Quest {
    /// Whether this enemy is one of those the quest is about.
    fn hunts(&self, foe: Foe, home: V2) -> bool {
        self.hunt.is_some_and(|(kind, x, y, far)| kind == foe && home.dist(v2(x, y)) < far)
    }

    fn asks(&self, seen: usize) -> Vec<&'static str>
    where
        Self: 'static,
    {
        let all: &'static Quest = &QUESTS[self.index()];
        all.choices.iter().filter(|c| c.needs <= seen).map(|c| c.say.as_str()).collect()
    }

    fn index(&self) -> usize {
        QUESTS.iter().position(|q| q.id == self.id).unwrap_or(0)
    }
}

impl World {
    /// The quests of this place, with their numbers.
    fn quests_here(&self) -> impl Iterator<Item = (usize, &'static Quest)> + use<> {
        let (town, demo) = (&self.land().id, self.in_demo());
        let quests: &'static Vec<Quest> = &QUESTS;
        quests.iter().enumerate().filter(move |(_, q)| !demo && q.town == *town)
    }

    /// Those one can do something about here.
    fn quests_around(&self) -> impl Iterator<Item = (usize, &'static Quest)> + use<> {
        let (here, demo) = (&self.land().id, self.in_demo());
        let quests: &'static Vec<Quest> = &QUESTS;
        let near = move |q: &Quest| !demo && (q.town == *here || q.place == *here);
        quests.iter().enumerate().filter(move |(_, q)| near(q))
    }

    fn progress(&self, q: &Quest) -> Option<&Progress> {
        self.heard.quests.get(&q.id)
    }

    /// Everything is found out, and only the answer is missing.
    fn ready(&self, q: &Quest) -> bool {
        self.progress(q).is_some_and(|p| p.said.is_none() && (p.beaten || p.seen >= q.spots.len()))
    }

    /// The next thing to look at, for every quest that is under way here.
    fn next_spots(&self) -> impl Iterator<Item = (usize, &'static Spot)> + '_ {
        self.quests_around().filter(|(_, q)| q.place == self.land().id).filter_map(|(i, q)| {
            let seen = match self.progress(q) {
                Some(p) => p.said.is_none().then_some(p.seen).filter(|_| !p.beaten)?,
                // What nobody asks for can be come across.
                None if q.giver.is_empty() => 0,
                None => return None,
            };
            q.spots.get(seen).map(|s| (i, s))
        })
    }

    /// How many things of a quest the player has looked at.
    pub fn looks(&self, id: &str) -> usize {
        self.heard.quests.get(id).map_or(0, |p| p.seen)
    }

    /// Where something waits to be looked at.
    pub fn spots(&self) -> Vec<V2> {
        self.next_spots().map(|s| s.1.at).collect()
    }

    pub(crate) fn spot(&self) -> Option<(usize, &'static Spot)> {
        self.next_spots().find(|s| s.1.at.dist(self.body.at) < 1.8)
    }

    /// The same if it comes before talking: it is beside somebody, or nearer than they are.
    pub(crate) fn spot_first(&self) -> Option<(usize, &'static Spot)> {
        let at = self.body.at;
        let person = self.person().map_or(f32::MAX, |i| self.land().people[i].at.dist(at));
        self.spot().filter(|s| !s.1.near.is_empty() || s.1.at.dist(at) < person)
    }

    /// What is left to see where something is over that nobody had asked for.
    pub(crate) fn remains(&self) -> Option<Talk> {
        let over = |q: &Quest| self.progress(q).is_some_and(|p| p.said.is_some());
        let (_, q) = self
            .quests_around()
            .filter(|(_, q)| q.giver.is_empty() && q.place == self.land().id && over(q))
            .find(|(_, q)| q.spots.iter().any(|s| s.at.dist(self.body.at) < 1.8))?;
        Some(Talk::new(Speaker::Spot(self.body.at), vec![&q.later]))
    }

    /// Whether the player wears the hat that somebody gave them for the walk.
    pub fn borrowed_hat(&self) -> bool {
        self.heard.quests.get("hat").is_some_and(|p| p.said.is_none() && p.seen < 3)
    }

    /// What a quest wants the player to do now, and whether only the way back is left.
    pub(crate) fn quest_goal(&self) -> Option<(&'static str, bool)> {
        self.quests_around().find_map(|(_, q)| {
            self.progress(q).filter(|p| p.said.is_none())?;
            let ready = self.ready(q);
            Some((if ready { q.home.as_str() } else { q.task.as_str() }, ready))
        })
    }

    /// What somebody asks for now: one thing at a time, and the last one once all is done.
    fn asks_for(&self, who: &str) -> Option<(usize, &'static Quest)> {
        let can = |q: &Quest| {
            let road = q.side && Land::named(&q.place).is_some_and(|l| l.road);
            q.giver == who && (!road || self.knows(&q.place))
        };
        let all = || self.quests_here().filter(|(_, q)| can(q));
        let open = |(_, q): &(usize, &Quest)| self.progress(q).is_none_or(|p| p.said.is_none());
        let begun = |(_, q): &(usize, &Quest)| self.progress(q).is_some_and(|p| p.said.is_none());
        // Whoever comes back with an answer is heard before anything new is asked.
        all()
            .find(|(_, q)| self.ready(q) && !q.here)
            .or_else(|| all().find(begun))
            .or_else(|| all().find(open))
            .or_else(|| all().last())
    }

    /// What this person says about their quest, if they have one.
    pub(crate) fn quest_talk(&self, person: usize) -> Option<Talk> {
        let (i, q) = self.asks_for(&self.land().people[person].who)?;
        let who = Speaker::Person(person);
        let say = |words: Vec<&'static str>, asks: Vec<&'static str>, step| {
            Some(Talk { asks, step, ..Talk::new(who, words) })
        };
        let go_on = |words: Vec<&'static str>| Some(self.chat(person, words, 0));
        match self.progress(q) {
            None => {
                let words = q.begin.iter().map(String::as_str).collect();
                say(words, OFFER.to_vec(), Some(Step::Offer(i)))
            }
            Some(p) if p.said.is_some() => go_on(vec![&q.later]),
            Some(p) if self.ready(q) && !q.here => {
                say(vec![&q.back], q.asks(p.seen), Some(Step::End(i)))
            }
            Some(_) => go_on(vec![q.begin.last()?]),
        }
    }

    /// Whether the player has done what this person asked for, and only has to say so.
    pub(crate) fn awaited_by(&self, person: usize) -> bool {
        let who = &self.land().people[person].who;
        self.asks_for(who).is_some_and(|(_, q)| self.ready(q) && !q.here)
    }

    /// How one would bring up somebody's quest, and whether it is over.
    pub(crate) fn quest_topic(&self, who: &str) -> Option<(&'static str, bool)> {
        let (_, q) = self.asks_for(who)?;
        Some(match self.progress(q) {
            None => ("Is something going on here?", false),
            Some(p) if p.said.is_some() => ("How is it now?", true),
            Some(_) if self.ready(q) && !q.here => ("I’ve looked into it.", false),
            Some(_) => ("What did you want again?", false),
        })
    }

    /// Looks at what lies here.
    pub(crate) fn look_at(&self, i: usize, spot: &'static Spot) -> Talk {
        let q = &QUESTS[i];
        let seen = self.progress(q).map_or(0, |p| p.seen);
        let last = q.here && seen + 1 == q.spots.len();
        let asks = if last { q.asks(seen + 1) } else { vec![] };
        let step = Some(if last { Step::End(i) } else { Step::Look(i) });
        Talk {
            asks,
            step,
            ..Talk::new(Speaker::Spot(spot.at), spot.says.iter().map(String::as_str).collect())
        }
    }

    /// It has been looked at. Sometimes that is all it took.
    pub(crate) fn looked(&mut self, i: usize) {
        let q = &QUESTS[i];
        self.heard.quests.entry(q.id.clone()).or_default().seen += 1;
        if self.ready(q) {
            for f in self.foes.iter_mut().filter(|f| q.hunts(f.foe, f.home)) {
                f.mood = Mood::Flee { t: 3.0 };
            }
        }
        self.events.push(Event::Saved);
    }

    /// The player picks one of the answers on the screen.
    pub(crate) fn answer(&mut self, n: usize) {
        let Some(t) = self.talk.as_ref().filter(|t| t.last()) else { return };
        let (Some(step), Some(&say)) = (t.step, t.asks.get(n)) else { return };
        let (who, page, topic) = (t.who, t.page, t.topics.get(n).copied());
        self.talk = None;
        match step {
            Step::Offer(i) if n == 0 => {
                self.heard.quests.entry(QUESTS[i].id.clone()).or_default();
                self.set_off(i);
                // Whoever is sent along a road has heard what it asks.
                if Land::named(&QUESTS[i].place).is_some_and(|l| l.road) {
                    self.find_out(&QUESTS[i].place, Clue::Need);
                }
            }
            Step::Offer(i) => {
                let Speaker::Person(p) = who else { return };
                let no = QUESTS[i].no.as_str();
                self.talk =
                    Some(self.chat(p, vec![if no.is_empty() { "All right." } else { no }], 0));
            }
            Step::Chat(i) => {
                if let Some(topic) = topic {
                    self.talk_about(i, topic, page);
                }
            }
            Step::Sorry(i) => self.make_up(i, n),
            Step::Gate(exit) => self.settle_it(exit, n),
            Step::Catch(i) if n == 1 => self.eat_raw(i),
            Step::End(i) => {
                let q = &QUESTS[i];
                let Some(said) = q.choices.iter().position(|c| c.say == say) else { return };
                let words = q.choices[said].then.iter().map(String::as_str).collect();
                let p = self.heard.quests.entry(q.id.clone()).or_default();
                (p.said, p.seen) = (Some(said), p.seen.max(if q.here { q.spots.len() } else { 0 }));
                self.pay(q, said);
                self.talk = Some(match who {
                    // One can go on talking after that.
                    Speaker::Person(p) => self.chat(p, words, 0),
                    _ => Talk::new(who, words),
                });
            }
            _ => {}
        }
        self.events.push(Event::Saved);
    }

    fn pay(&mut self, q: &'static Quest, said: usize) {
        let at = self.body.at + v2(0.0, 1.0);
        match q.choices[said].gets.clone() {
            None if q.seed.is_some() => {}
            None => self.drop_item(at, q.gift, q.rarity),
            Some(Gets::Item(kind, rarity)) => self.drop_item(at, kind, rarity),
            Some(Gets::Scrap(n)) => {
                self.hero.scrap[Rarity::Uncommon as usize] += n;
                self.events.push(Event::Got { text: format!("{n} Uncommon scrap") });
            }
            Some(Gets::Meals(n)) => {
                self.hero.meals += n;
                self.events.push(Event::Got { text: format!("{n} meals") });
            }
            Some(Gets::Thing(what)) => self.pocket(&what),
            Some(Gets::Nothing) => {}
        }
        if let Some(seed) = q.seed {
            self.give(seed, 3);
            self.hear_of_a_road();
        }
        self.time_heals();
        self.gates_open();
        self.gain(q.xp);
        if let Some(ability) = q.teaches.filter(|i| !self.can(*i)) {
            self.hero.taught.push(ability);
            self.events.push(Event::Taught { ability });
        }
        if !q.part.is_empty() {
            let part = format!("{}/{}", q.town, q.part);
            if !self.heard.parts.contains(&part) {
                self.heard.parts.push(part);
            }
        }
        self.events.push(Event::Learned);
    }

    /// Those who wait here because of a quest.
    pub(crate) fn quest_foes(&self) -> Vec<(Foe, V2)> {
        let here = self.quests_around().filter(|(_, q)| q.place == self.land().id);
        here.flat_map(|q| q.1.foes.iter().map(|f| (f.0, v2(f.1, f.2)))).collect()
    }

    /// What somebody here has heard, as long as it is still true.
    pub(crate) fn rumour(&self, who: &str) -> Option<&'static str> {
        let here = RUMOURS.iter().filter(|r| r.town == self.land().id && r.who == who);
        here.filter(|r| r.about != "last-stook" || !self.goals.stook)
            .map(|r| r.line.as_str())
            .next()
    }

    /// Whether it wandered off for good, because somebody found out what it wanted.
    pub(crate) fn wandered_off(&self, foe: Foe, home: V2) -> bool {
        self.quests_here().any(|(_, q)| {
            q.hunts(foe, home) && self.progress(q).is_some_and(|p| p.seen >= q.spots.len())
        })
    }

    /// Whether beating this one counts for good. Who comes back every night is gone only once
    /// somebody has asked for it.
    pub(crate) fn lasts(&self, foe: Foe, home: V2) -> bool {
        let mut nightly = self.quests_here().filter(|(_, q)| q.nightly && q.hunts(foe, home));
        nightly.all(|(_, q)| self.progress(q).is_some())
    }

    /// Whether the last one somebody wanted gone is defeated, before they asked or after.
    pub(crate) fn settle(&mut self) {
        for (_, q) in self.quests_here().filter(|(_, q)| q.hunt.is_some()) {
            let quests = self.quest_foes();
            let mut all = self.land().foes.iter().chain(&quests).filter(|f| q.hunts(f.0, f.1));
            let some = all.clone().next().is_some();
            if some
                && all.all(|f| self.is_beaten(f.0, f.1))
                && let Some(p) = self.heard.quests.get_mut(&q.id)
            {
                p.beaten = true;
            }
        }
    }
}
