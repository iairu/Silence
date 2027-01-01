//! Talking with townsfolk, and what becomes of it when one strikes them.
//!
//! Whoever one talks to, there is always something to choose from. Nothing that is
//! said here is a duty: one can ask, tease, refuse or walk off, and no way through
//! the game depends on being liked. `scripts/quests.py` writes `data/talks.json`.

use crate::forks::Way;
use crate::healer::{Speaker, Talk};
use crate::land::Person;
use crate::leaving::{Clue, PATIENCE};
use crate::night::TELLS;
use crate::quest::Step;
use crate::world::{Event, World};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::LazyLock;

/// Topics on the screen at once, besides the two that are always the last.
const SHOWN: usize = 3;
/// Seconds one has to hold the attack before a blow falls on somebody in a town.
pub const HOLD: f32 = 0.5;
/// Seconds somebody lies on the ground, and then in which a "sorry" still counts.
pub const DOWN: f32 = 2.6;
const SORRY: f32 = 10.0 + DOWN;
/// How far off people notice a blow.
const SEEN: f32 = 16.0;

/// What one can talk about with somebody.
#[derive(Debug, Default, Deserialize)]
struct Chatter {
    /// What they say first.
    greet: Option<String>,
    says: Vec<Say>,
    /// Where one is.
    #[serde(rename = "where")]
    here: Option<String>,
    #[serde(default)]
    others: Vec<String>,
    points: Option<Points>,
    arch: Option<String>,
    edge: Option<String>,
}

#[derive(Debug, Deserialize)]
struct Say {
    say: String,
    then: Vec<String>,
    /// Two ways on after that.
    #[serde(default)]
    ways: Vec<Way>,
}

/// A direction by the compass, and the road it is about, if it is about one.
#[derive(Debug, Deserialize)]
struct Points {
    line: String,
    road: String,
}

static TALKS: LazyLock<BTreeMap<String, BTreeMap<String, Chatter>>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../data/talks.json")).expect("the talks are part of it")
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Topic {
    Quest,
    Way,
    Say(usize),
    /// After what was said first, one of the two ways on.
    Fork(usize, usize),
    Where,
    Others,
    Points,
    Rumour,
    Fish,
    /// What came last night, and the three things one can say about it.
    Night,
    Told(usize),
    Arch,
    Edge,
    /// The next few topics, or back to them from a fork.
    More,
    Back,
    Off,
}

/// What a town holds against the player.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Anger {
    pub blows: u32,
    /// Quests until the town lets it rest.
    pub left: u32,
    /// Who was struck, and for how many nights they stay silent.
    pub struck: BTreeMap<String, u32>,
    /// Who saw it.
    pub saw: BTreeSet<String>,
}

/// A blow that has just fallen on somebody.
#[derive(Clone, Copy, Debug)]
pub struct Blow {
    pub who: usize,
    pub t: f32,
}

/// Nobody strikes a child. They are round the corner before the blow lands.
fn child(who: &str) -> bool {
    ["child", "boy", "girl", "daughter", "note runner"]
        .iter()
        .any(|w| who.to_lowercase().contains(w))
}

fn lines(all: &'static [String]) -> Vec<&'static str> {
    all.iter().map(String::as_str).collect()
}

impl World {
    fn someone(&self, i: usize) -> &'static Person {
        &self.land().people[i]
    }

    fn chatter(&self, i: usize) -> Option<&'static Chatter> {
        let all: &'static BTreeMap<_, _> = &TALKS;
        all.get(&self.land().id)?.get(&self.someone(i).who)
    }

    fn anger(&self) -> Option<&Anger> {
        self.heard.anger.get(&self.land().id)
    }

    /// They saw what the player did here, or everybody has heard of it by now.
    fn wary(&self, who: &str) -> bool {
        self.anger().is_some_and(|a| a.blows > 1 || a.blows > 0 && a.saw.contains(who))
    }

    /// How many of a person's lines about what they know have been said.
    fn told(&self, i: usize) -> usize {
        let p = self.someone(i);
        self.heard.talks.get(&self.key(&p.who)).copied().unwrap_or(0).min(p.talk.len())
    }

    /// Everything one could bring up now, with its words, and whether it was said before.
    fn topics(&self, i: usize) -> Vec<(Topic, &'static str, bool)> {
        let p = self.someone(i);
        let c = self.chatter(i);
        let mut all = vec![];
        let mut add = |topic, words, here: bool| {
            if here {
                all.push((topic, words, self.heard.said.contains(&self.said(i, topic))));
            }
        };
        let told = self.told(i) == p.talk.len();
        let (way, again) = match p.road.is_empty() {
            true => ("What’s that over there?", "Tell me about that place again."),
            false => ("", "Tell me about that road again."),
        };
        // Nobody has to ask about a road: whoever knows one cannot quite keep it to themselves.
        let road = !p.road.is_empty();
        let told = told || road;
        let knows = if road { self.knows(&p.road) } else { !p.part.is_empty() };
        if self.wary(&p.who) {
            add(Topic::Way, if told { again } else { way }, knows);
            return all;
        }
        if let Some((words, over)) = self.quest_topic(&p.who) {
            all.push((Topic::Quest, words, over));
        }
        let mut add = |topic, words, here: bool| {
            if here {
                all.push((topic, words, self.heard.said.contains(&self.said(i, topic))));
            }
        };
        add(Topic::Way, way, knows && !told);
        add(Topic::Night, "Something came last night.", self.news_of_the_night(&p.who));
        let Some(c) = c else {
            add(Topic::Way, again, knows && told);
            return all;
        };
        for (n, s) in c.says.iter().enumerate() {
            add(Topic::Say(n), s.say.as_str(), true);
        }
        add(Topic::Fish, "Do you fish here?", self.angler(i).is_some());
        add(Topic::Points, "Which way would you go?", c.points.is_some());
        add(Topic::Rumour, "Heard anything odd?", self.rumour(&p.who).is_some());
        add(Topic::Others, "What do people say about other towns?", !c.others.is_empty());
        add(Topic::Where, "Where am I?", c.here.is_some());
        add(Topic::Arch, "What are the arches for?", c.arch.is_some());
        add(Topic::Edge, "Who keeps the edge of town like that?", c.edge.is_some());
        add(Topic::Way, again, knows && told);
        all
    }

    fn said(&self, i: usize, topic: Topic) -> String {
        format!("{}/{topic:?}", self.key(&self.someone(i).who))
    }

    /// Somebody says this, and then one can go on asking.
    pub(crate) fn chat(&self, i: usize, words: Vec<&'static str>, page: usize) -> Talk {
        let words = self.swallow(words);
        let all = self.topics(i);
        let pages = all.len().div_ceil(SHOWN).max(1);
        // One topic alone on a further page is better shown at once.
        let fits = all.len() == SHOWN + 1;
        let page = if fits { 0 } else { page % pages };
        let take = if fits { SHOWN + 1 } else { SHOWN };
        let mut shown: Vec<_> = all.into_iter().skip(page * SHOWN).take(take).collect();
        if pages > 1 && !fits {
            shown.push((Topic::More, "Something else.", false));
        }
        shown.push((Topic::Off, "I’m off.", false));
        Talk {
            asks: shown.iter().map(|s| s.1).collect(),
            old: shown.iter().map(|s| s.2).collect(),
            topics: shown.iter().map(|s| s.0).collect(),
            page,
            step: Some(Step::Chat(i)),
            ..Talk::new(Speaker::Person(i), words)
        }
    }

    fn fork(&self, i: usize, n: usize) -> String {
        format!("{}/{n}", self.key(&self.someone(i).who))
    }

    /// The way with this name, as `take_way` writes it.
    pub(crate) fn way(&self, key: &str) -> Option<&'static Way> {
        let all: &'static BTreeMap<_, BTreeMap<String, Chatter>> = &TALKS;
        let mut parts = key.split('/');
        let who = all.get(parts.next()?)?.get(parts.next()?)?;
        let n: usize = parts.next()?.parse().ok()?;
        who.says.get(n)?.ways.get(parts.next()?.parse::<usize>().ok()?)
    }

    /// Two things one can say now, and only one of them.
    fn at_a_fork(&self, i: usize, n: usize, words: Vec<&'static str>, page: usize) -> Talk {
        let ways = self.chatter(i).map_or(&[][..], |c| &c.says[n].ways);
        let mut asks: Vec<&str> = ways.iter().map(|w| w.say.as_str()).collect();
        let mut topics: Vec<_> = (0..ways.len()).map(|k| Topic::Fork(n, k)).collect();
        let mut old: Vec<bool> =
            topics.iter().map(|t| self.heard.said.contains(&self.said(i, *t))).collect();
        asks.extend(["Something else.", "I’m off."]);
        topics.extend([Topic::Back, Topic::Off]);
        old.extend([false, false]);
        let step = Some(Step::Chat(i));
        Talk { asks, old, topics, page, step, ..Talk::new(Speaker::Person(i), words) }
    }

    /// Nobody lets one leave with nothing. Whoever gave only a face, or keeps away from the
    /// player, still calls something useful after them.
    fn parting(&mut self, i: usize) -> Option<Talk> {
        let only = std::mem::take(&mut self.cheered);
        if !only && !self.wary(&self.someone(i).who) {
            return None;
        }
        let c = self.chatter(i)?;
        let points = c.points.as_ref().filter(|p| p.road.is_empty()).map(|p| p.line.as_str());
        let turn = self.heard.said.len();
        let other = c.others.get(turn % c.others.len().max(1)).map(String::as_str);
        let line = other.or(points).or(c.here.as_deref()).or(c.arch.as_deref())?;
        Some(Talk::new(Speaker::Person(i), vec!["(They call after you.)", line]))
    }

    /// The player walks up to somebody.
    pub(crate) fn greet(&mut self, i: usize) -> Talk {
        let p = self.someone(i);
        self.cheered = false;
        let nights = self.anger().and_then(|a| a.struck.get(&p.who)).copied().unwrap_or(0);
        if nights > 0 {
            let fresh = self.blow.is_some_and(|b| b.who == i && b.t < SORRY);
            let asks = match fresh {
                true => vec!["I’m sorry.", "You were in my way.", "(Say nothing.)"],
                false => vec!["I hit you. It won’t happen again.", "(Leave them alone.)"],
            };
            let words = match fresh {
                true => "(They hold the place where it hurts, and look at you.)",
                false => "(They don’t answer. They don’t look away either.)",
            };
            let old = vec![false; asks.len()];
            let step = Some(Step::Sorry(i));
            return Talk { asks, old, step, ..Talk::new(Speaker::Person(i), vec![words]) };
        }
        // They have been waiting for an answer, and ask by themselves.
        if self.awaited_by(i)
            && let Some(talk) = self.quest_talk(i)
        {
            return talk;
        }
        if self.wary(&p.who) {
            return self.chat(i, vec!["(They take a step back.)"], 0);
        }
        let news = self.after_the_night(&p.who);
        let slip = if self.told(i) > 0 { self.let_slip(&p.road) } else { None };
        let greet = news.or(slip).or(self.chatter(i).and_then(|c| c.greet.as_deref()));
        // The first thing they ever say leads up to what they know.
        if self.told(i) == 0 && p.talk.len() > 1 {
            self.heard.talks.insert(self.key(&p.who), 1);
            let words = std::iter::once(p.talk[0].as_str()).chain(self.let_slip(&p.road)).collect();
            return self.chat(i, words, 0);
        }
        let usual = if p.talk.len() > 1 || p.road.is_empty() && p.part.is_empty() {
            p.talk[0].as_str()
        } else {
            "Yes?"
        };
        self.chat(i, vec![greet.unwrap_or(usual)], 0)
    }

    /// The player picked one of the topics.
    pub(crate) fn talk_about(&mut self, i: usize, topic: Topic, page: usize) {
        let p = self.someone(i);
        let c = self.chatter(i);
        let words = match topic {
            Topic::Off => {
                self.talk = self.parting(i);
                return;
            }
            Topic::Back => {
                self.talk = Some(self.chat(i, vec!["What else?"], page));
                return;
            }
            Topic::More => {
                // The last words stay on the screen.
                self.talk = Some(self.chat(i, vec!["What else?"], page + 1));
                return;
            }
            Topic::Quest => {
                self.talk = self.quest_talk(i);
                return;
            }
            Topic::Way if !p.road.is_empty() => self.again(&p.road, &p.talk),
            Topic::Way => {
                let told = self.told(i);
                if !self.warm(&p.who, c.map_or(0, |c| c.says.len())) {
                    self.no_answer(false)
                } else if told == p.talk.len() {
                    p.talk.last().map(String::as_str).into_iter().collect()
                } else {
                    self.heard.talks.insert(self.key(&p.who), told + 1);
                    if told + 1 == p.talk.len() {
                        self.learn(p);
                    }
                    vec![p.talk[told].as_str()]
                }
            }
            Topic::Say(n) => {
                let Some(say) = c.map(|c| &c.says[n]) else { return };
                self.heard.said.insert(self.said(i, topic));
                let words = lines(&say.then);
                let fork = self.fork(i, n);
                if !say.ways.is_empty() && self.forks(&fork) {
                    self.talk = Some(self.at_a_fork(i, n, words, page));
                    return;
                }
                words
            }
            Topic::Fork(n, k) => {
                let Some(way) = c.and_then(|c| c.says[n].ways.get(k)) else { return };
                self.take_way(&self.fork(i, n), k, way);
                lines(&way.then)
            }
            Topic::Where => c.and_then(|c| c.here.as_deref()).into_iter().collect(),
            Topic::Others => c.map_or(vec![], |c| lines(&c.others)),
            Topic::Rumour => self.rumour(&p.who).into_iter().collect(),
            Topic::Fish => self.lend(i),
            Topic::Night => {
                let words = vec!["Nothing came. Nothing ever comes. I’d have…", "…I was asleep."];
                let mut asks = TELLS.to_vec();
                asks.extend(["Something else.", "I’m off."]);
                let mut topics: Vec<_> = (0..TELLS.len()).map(Topic::Told).collect();
                topics.extend([Topic::Back, Topic::Off]);
                let (old, step) = (vec![false; asks.len()], Some(Step::Chat(i)));
                let talk = Talk::new(Speaker::Person(i), words);
                self.talk = Some(Talk { asks, old, topics, page, step, ..talk });
                return;
            }
            Topic::Told(k) => self.tell_of_it(k),
            Topic::Arch => c.and_then(|c| c.arch.as_deref()).into_iter().collect(),
            Topic::Edge => c.and_then(|c| c.edge.as_deref()).into_iter().collect(),
            Topic::Points => {
                let points = c.and_then(|c| c.points.as_ref());
                if !self.warm(&p.who, c.map_or(0, |c| c.says.len())) {
                    self.no_answer(true)
                } else {
                    if let Some(to) = points.filter(|to| !to.road.is_empty()) {
                        self.find_out(&to.road, Clue::Direction);
                    }
                    points.map(|to| to.line.as_str()).into_iter().collect()
                }
            }
        };
        if topic != Topic::Way || self.told(i) == p.talk.len() {
            self.heard.said.insert(self.said(i, topic));
        }
        if !words.is_empty() {
            self.talk = Some(self.chat(i, words, page));
        }
    }

    /// Somebody has told what they know.
    fn learn(&mut self, p: &Person) {
        if !p.part.is_empty() {
            self.heard.parts.push(self.key(&p.part));
        }
        self.events.push(Event::Learned);
    }

    // ---- blows ------------------------------------------------------------------

    /// Somebody peaceful so close that a swing would hit them, with no enemy about.
    pub(crate) fn beside(&self) -> Option<usize> {
        let at = self.body.at;
        let calm = self.body.fight == 0.0 && !self.foes.iter().any(|f| f.at.dist(at) < 9.0);
        let near = |p: &Person| p.at.dist(at) < 2.4;
        self.land().people.iter().position(near).filter(|i| calm && self.there(*i))
    }

    /// Holding the attack beside somebody. Nobody is ever hit by accident.
    pub(crate) fn raise_hand(&mut self, i: usize, held: bool) {
        if !held {
            self.hand = 0.0;
            return;
        }
        let was = self.hand;
        self.hand += crate::STEP;
        self.talk = self.talk.take().filter(|_| was > 0.0 && self.hand < HOLD);
        if was < HOLD && self.hand >= HOLD && self.down(i) == 0.0 {
            self.strike_person(i);
        }
    }

    /// What to say while the weapon stays down.
    pub(crate) fn hand_notice(&self) -> Option<&'static str> {
        let near = self.hand > 0.0 && self.hand < HOLD;
        match self.gentle {
            _ if !near => None,
            true => Some("Your weapon stays down"),
            false => Some("Your weapon stays down. Hold {attack} to strike"),
        }
    }

    fn strike_person(&mut self, i: usize) {
        let p = self.someone(i);
        if self.gentle || child(&p.who) {
            return;
        }
        self.talk = None;
        self.body.facing = (p.at - self.body.at).norm();
        self.body.act = crate::player::Act::Light { t: 0.0, landed: true, blow: 0 };
        self.events.push(Event::Swing { heavy: true, round: false });
        self.events.push(Event::Struck { at: p.at });
        self.blow = Some(Blow { who: i, t: 0.0 });
        let saw = |q: &&Person| q.who != p.who && q.at.dist(p.at) < SEEN;
        let saw: Vec<String> =
            self.land().people.iter().filter(saw).map(|q| q.who.clone()).collect();
        let a = self.heard.anger.entry(self.land().id.clone()).or_default();
        a.blows += 1;
        a.left = if a.blows == 1 { 2 } else { 5 };
        a.struck.insert(p.who.clone(), 2);
        a.saw.extend(saw);
        let enough = a.blows >= PATIENCE;
        self.events.push(Event::Saved);
        if enough {
            self.throw_out();
        }
    }

    /// How far somebody lies on the ground, from 0 to 1.
    pub fn down(&self, i: usize) -> f32 {
        let Some(b) = self.blow.filter(|b| b.who == i && b.t < DOWN) else { return 0.0 };
        (b.t / 0.25).min((DOWN - b.t) / 0.7).clamp(0.0, 1.0)
    }

    pub(crate) fn blow_passes(&mut self) {
        if let Some(b) = &mut self.blow {
            b.t += crate::STEP;
        }
    }

    /// An apology, or none.
    pub(crate) fn make_up(&mut self, i: usize, n: usize) {
        let who = self.someone(i).who.clone();
        let fresh = self.blow.is_some_and(|b| b.who == i && b.t < SORRY);
        if n > 0 {
            if fresh {
                let words = vec!["(They turn their back on you.)"];
                self.talk = Some(Talk::new(Speaker::Person(i), words));
            }
            return;
        }
        let town = self.land().id.clone();
        if let Some(a) = self.heard.anger.get_mut(&town) {
            // Said at once, it stays between the two. Later, the town hears that it was said.
            a.blows = if fresh { a.blows.saturating_sub(1) } else { 0 };
            a.struck.insert(who, 1);
            if a.blows == 0 {
                (a.left, a.saw) = (0, BTreeSet::new());
            }
        }
        self.blow = None;
        let words = match fresh {
            true => "(They nod, slowly. They don’t smile.) Not today. Ask me tomorrow.",
            false => "Well. You said it. Give me until tomorrow.",
        };
        self.talk = Some(Talk::new(Speaker::Person(i), vec![words]));
    }

    /// A night has passed.
    pub(crate) fn sleep_on_it(&mut self) {
        self.heard.taken.clear();
        self.heard.bets = 0;
        for a in self.heard.anger.values_mut() {
            a.struck.retain(|_, nights| {
                *nights -= 1;
                *nights > 0
            });
        }
        self.heard.anger.retain(|_, a| a.blows > 0 || !a.struck.is_empty());
    }

    /// Something else happened in the world, and people talk about that now.
    pub(crate) fn time_heals(&mut self) {
        for a in self.heard.anger.values_mut().filter(|a| a.blows > 0) {
            a.left = a.left.saturating_sub(1);
            if a.left == 0 {
                (a.blows, a.saw) = (0, BTreeSet::new());
            }
        }
        self.heard.anger.retain(|_, a| a.blows > 0 || !a.struck.is_empty());
    }

    /// Whether somebody within reach can be talked to.
    /// Whether somebody is here now. Some only come along once the road is quiet.
    pub fn there(&self, i: usize) -> bool {
        let p = &self.land().people[i];
        (self.quiet || !p.after) && self.stays_up(&p.who)
    }

    /// Nobody appears out of thin air: they come while the player is somewhere else.
    pub(crate) fn come_along(&mut self) {
        let land = self.land();
        let far = |p: &Person| p.after && p.at.dist(self.body.at) > 18.0;
        if !self.quiet && land.people.iter().any(far) {
            self.quiet = land.foes.iter().all(|f| self.is_beaten(f.0, f.1));
        }
    }

    pub(crate) fn person(&self) -> Option<usize> {
        let near = |p: &Person| p.at.dist(self.body.at) < 2.5;
        self.land().people.iter().position(near).filter(|i| self.there(*i) && self.down(*i) == 0.0)
    }
}
