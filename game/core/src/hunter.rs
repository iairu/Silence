//! Nadir, who is paid to bring the player in. They learn from how the player fights and come
//! with an answer to whatever is used most. Every answer can be seen, and has one gap.

use crate::STEP;
use crate::combat::Shape;
use crate::enemy::{Enemy, Foe, Mood};
use crate::items::{Item, Kind, Rarity, Trait};
use crate::land::{Land, MEADOW, keep_out};
use crate::math::{V2, v2};
use crate::player::{Act, Move};
use crate::world::{Event, Input, World};
use serde::{Deserialize, Serialize};

/// What a player can rely on too much.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Habit {
    Normal,
    Charged,
    Running,
    Far,
    Dodging,
    Parrying,
}

pub const HABITS: [Habit; 6] =
    [Habit::Normal, Habit::Charged, Habit::Running, Habit::Far, Habit::Dodging, Habit::Parrying];

/// How many of the last moves they have written down.
const WATCHED: usize = 60;
/// How long they can be seen before they begin.
pub const SEEN: f32 = 10.0;
/// How long a net flies, and how long it holds.
const FLIGHT: f32 = 0.7;
pub(crate) const HELD: f32 = 1.5;
/// How far from the player the outline of a cloak is the real one.
const NEAR: f32 = 3.0;
/// The second blow of two blades falls this long after the first.
const LATE: f32 = 0.75;

#[derive(Clone, Copy, Debug)]
pub struct Net {
    pub from: V2,
    pub at: V2,
    /// From 0 to 1, on its way.
    pub t: f32,
}

/// What a meeting is about. Every one is different, and only the last is the long fight.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Visit {
    /// In the test level, again and again.
    #[default]
    Test,
    /// They only stand there and write something down.
    Watch,
    /// They come down the road for everybody to see. A third of their health, and they go.
    Walk,
    /// In the middle of somebody else's fight, which is now theirs as well.
    Both,
    /// This time the player finds the footprints first.
    Tracks,
    Last,
}

/// How far it has come between the two, kept with the journey.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Order {
    /// How many meetings are over.
    pub met: u8,
    /// They come only after the player has been in a town again.
    pub due: bool,
    /// The place where they first saw the player.
    pub first: Option<(String, V2)>,
    pub caught: u8,
    /// However it ended, they have stopped looking.
    pub done: bool,
}

/// What it says when somebody is delivered after all.
const DELIVERED: [&str; 4] = [
    "“This is the address.” It’s a wall",
    "“I’ve never been here myself.” They knock. It stays a wall",
    "They untie you. “I’m paid either way.”",
    "They look at the wall for rather a long time. Then they go",
];

/// The south-east, where the order is valid. Towns and safe roads are left alone.
const TOWNS: [&str; 5] = ["mirrim", "cupfall", "ochrelle", "quayle", "tangle"];

fn in_corner(land: &Land) -> bool {
    land.road && land.danger > 0 && TOWNS.iter().any(|t| land.id.split('-').any(|e| e == *t))
}

#[derive(Clone, Debug, Default)]
pub struct Hunter {
    pub visit: Visit,
    /// Whether they know that the player is there.
    pub aware: bool,
    /// Where they stood and watched. The tea is still warm.
    pub cup: Option<V2>,
    /// Seconds of peace, or until their next blow at a monster.
    quiet: f32,
    /// The habits they have brought an answer to.
    pub brings: Vec<Habit>,
    /// Whether they come with two at once.
    two: bool,
    pub seen: f32,
    pub rope: Option<[V2; 2]>,
    rope_rest: f32,
    pub net: Option<Net>,
    net_rest: f32,
    /// How far the outline stands beside them, and the time until it changes sides.
    pub beside: V2,
    turn: f32,
    /// Where their feet were, the newest last.
    pub prints: Vec<V2>,
    /// The late blow is still to come, or is the one that falls now.
    due: bool,
    late: bool,
    /// Seconds since the fight was over, and who won it.
    pub over: Option<f32>,
    pub beaten: bool,
    was: V2,
}

impl Hunter {
    pub fn has(&self, habit: Habit) -> bool {
        self.over.is_none() && self.brings.contains(&habit)
    }
}

/// The most used first. Whoever has not fought yet is taken for somebody who just hits.
pub fn most_used(log: &[Habit]) -> Vec<Habit> {
    let count = |h: &Habit| log.iter().filter(|l| *l == h).count();
    let mut all: Vec<Habit> = HABITS.into_iter().filter(|h| count(h) > 0).collect();
    all.sort_by_key(|h| std::cmp::Reverse(count(h)));
    if all.is_empty() { vec![Habit::Normal] } else { all }
}

impl World {
    /// They write everything down that happens in a fight.
    pub(crate) fn noted(&mut self, habit: Habit) {
        let writes = self.hunter.is_some() || !self.in_demo() && in_corner(self.land());
        if !writes || self.body.fight == 0.0 {
            return;
        }
        let log = &mut self.heard.watched;
        log.push(habit);
        let old = log.len().saturating_sub(WATCHED);
        log.drain(..old);
    }

    /// Puts them at the far end of the test level, alone.
    pub(crate) fn hunt(&mut self, wish: Option<Habit>, two: bool) {
        self.foes.clear();
        self.shots.clear();
        self.ground.clear();
        let mut brings = most_used(&self.heard.watched);
        if let Some(h) = wish {
            brings.retain(|b| *b != h);
            brings.insert(0, h);
        }
        if two && brings.len() == 1 {
            brings.push(if brings[0] == Habit::Normal { Habit::Dodging } else { Habit::Normal });
        }
        brings.truncate(1 + two as usize);
        let id = self.id();
        let at = keep_out(MEADOW.mid + v2(9.0, -1.0), 0.5);
        self.foes.push(Enemy::new(id, Foe::Nadir, at, self.tuning.enemy_health));
        let was = self.body.at;
        self.hunter = Some(Hunter { brings, two, was, aware: true, ..Hunter::default() });
        self.body.netted = 0.0;
    }

    /// Where an enemy seems to be.
    pub fn seems(&self, f: &Enemy) -> V2 {
        match &self.hunter {
            Some(h) if f.foe == Foe::Nadir => f.at + h.beside,
            _ => f.at,
        }
    }

    /// Everything about them that is not an ordinary enemy. True if that was all.
    pub(crate) fn stalk(&mut self, i: usize) -> bool {
        let Some(mut h) = self.hunter.take() else { return false };
        let f = &mut self.foes[i];
        let (me, to) = (self.body.at, self.body.at - f.at);
        let dist = to.len();
        if h.prints.last().is_none_or(|p| p.dist(f.at) > 0.75) {
            h.prints.push(f.at);
            let old = h.prints.len().saturating_sub(26);
            h.prints.drain(..old);
        }

        if let Some(t) = &mut h.over {
            *t += STEP;
            (h.rope, h.net, h.beside) = (None, None, V2::default());
            f.mood = Mood::Idle;
            // They lie there for a while, or tip their hat. Then they go.
            if *t > 3.0 {
                f.facing = (f.at - me).norm();
                f.at = keep_out(f.at + f.facing * (3.6 * STEP), f.size());
            }
            let again = *t > 9.0 && h.visit == Visit::Test;
            let two = h.two;
            self.hunter = Some(h);
            if again {
                // Next time they have read what happened in the last one.
                self.hunt(None, two);
            }
            return true;
        }
        let visit = h.visit;
        if matches!(visit, Visit::Watch | Visit::Both) {
            self.hunter = Some(h);
            self.keep_company(i);
            return true;
        }
        if !h.aware {
            // They sit there with their back to everything. Whoever hits first hits hard.
            f.mood = Mood::Idle;
            let hit = f.health < f.max_health;
            if hit {
                f.health = f.health.min(f.max_health * 2.0 / 3.0);
                f.mood = Mood::Staggered { t: 2.0 };
            }
            if hit || dist < 5.0 {
                (h.aware, h.seen) = (true, SEEN);
                let said = if hit {
                    "“Oh. You found ME.”"
                } else {
                    "“I could hear you breathing.”"
                };
                self.tip = Some((said, 4.0));
            }
            self.hunter = Some(h);
            return true;
        }

        h.rope_rest = (h.rope_rest - STEP).max(0.0);
        h.net_rest = (h.net_rest - STEP).max(0.0);

        // A cloak of sand: the outline stands beside them, on one side and then the other.
        h.turn = if h.turn <= 0.0 { 7.0 } else { h.turn - STEP };
        let side = if h.turn > 3.5 { 1.0 } else { -1.0 };
        let apart = if h.has(Habit::Far) { ((dist - NEAR) / 2.0).clamp(0.0, 1.0) } else { 0.0 };
        let goal = v2(-to.y, to.x).norm() * (1.8 * side * apart);
        h.beside += (goal - h.beside) * (5.0 * STEP);

        // Two posts and a rope, always between the two.
        let lying = h.rope.map(|[a, b]| (a + b) * 0.5);
        let useless = lying.is_none_or(|m| (m - f.at).dot(to) < 0.0 || m.dist(f.at) > 6.0);
        let calm = matches!(f.mood, Mood::Idle | Mood::Chase);
        if h.has(Habit::Running)
            && useless
            && calm
            && h.rope_rest == 0.0
            && (4.0..13.0).contains(&dist)
        {
            let (mid, across) = (f.at + to.norm() * 2.0, v2(-to.y, to.x).norm() * 2.8);
            h.rope = Some([mid - across, mid + across]);
            h.rope_rest = 5.0;
        }

        // The net goes after whoever rolls away.
        let rolls = matches!(self.body.act, Act::Dodge { .. });
        if h.has(Habit::Dodging)
            && rolls
            && h.net.is_none()
            && h.net_rest == 0.0
            && dist < 8.0
            && matches!(f.mood, Mood::Chase | Mood::Windup { .. } | Mood::Recover { .. })
        {
            h.net = Some(Net { from: f.at, at: f.at, t: 0.0 });
        }
        if let Some(net) = &mut h.net {
            net.t += STEP / FLIGHT;
            net.at = net.from + (me - net.from) * net.t.min(1.0);
            if net.t >= 1.0 {
                (h.net, h.net_rest) = (None, 4.0);
                if matches!(self.body.act, Act::Guard { .. }) {
                    // Straight back over their own head.
                    f.mood = Mood::Staggered { t: 2.0 };
                    self.events.push(Event::Parried { at: me, shape: Shape::Bolt });
                } else {
                    self.body.netted = HELD;
                    f.wait = 0.0;
                    self.events.push(Event::Blocked { at: me });
                }
            }
        }

        // The second blade comes late, whatever became of the first.
        if h.due && matches!(f.mood, Mood::Recover { .. } | Mood::Staggered { .. }) {
            (h.due, h.late) = (false, true);
            f.mood = Mood::Windup { shape: Shape::Slam, t: f.windup(Shape::Slam) - LATE };
        }

        let enough = visit == Visit::Walk && f.health < f.max_health * 2.0 / 3.0;
        let waits = f.mood == Mood::Idle;
        if waits {
            h.seen += STEP;
            f.facing = to.norm();
            if dist > 5.0 {
                let pace = if visit == Visit::Test { 2.6 } else { 1.5 };
                f.at = keep_out(f.at + f.facing * (pace * STEP), f.size());
            }
            if h.seen > SEEN && dist < 9.0 {
                f.mood = Mood::Chase;
                f.wait = 0.8;
                self.tip = Some(("“There you are. It’s nothing personal.”", 4.0));
            }
        }
        self.hunter = Some(h);
        enough && self.settle_hunt(true) || waits
    }

    /// An attack of theirs has just fallen.
    pub(crate) fn followed(&mut self, shape: Shape) {
        if let Some(h) = &mut self.hunter {
            h.due = h.has(Habit::Parrying) && !h.late && shape != Shape::Bolt;
            h.late = false;
        }
    }

    /// Whether their answer takes care of this blow. The gaps are in here, too.
    pub(crate) fn answered(&mut self, i: usize, by: Shape) -> bool {
        let Some(h) = self.hunter.as_ref().filter(|_| self.foes[i].foe == Foe::Nadir) else {
            return false;
        };
        if h.over.is_some() || h.visit == Visit::Watch {
            return true;
        }
        if !h.aware {
            return false;
        }
        let (now, me) = (self.body.now, self.body.at);
        let (shield, shoes) = (h.has(Habit::Normal), h.has(Habit::Charged));
        let side = if h.turn > 3.5 { 1.0 } else { -1.0 };
        let shot = by == Shape::Bolt;
        let f = &mut self.foes[i];
        let down = matches!(f.mood, Mood::Staggered { .. });
        let front = (me - f.at).norm().dot(f.facing) > 0.0;
        match now {
            Move::Chain | Move::Round if shield && front && !down => {
                self.events.push(Event::Blocked { at: f.at });
                return true;
            }
            Move::Charged | Move::Echo if shield && !down => {
                f.mood = Mood::Staggered { t: 1.6 };
            }
            Move::Charged if shoes && !shot && !down => {
                let at = f.at;
                f.push = v2(-f.facing.y, f.facing.x) * (15.0 * side);
                self.events.push(Event::Puff { at });
                return true;
            }
            Move::Run if shoes => f.mood = Mood::Staggered { t: 1.2 },
            _ => {}
        }
        false
    }

    /// What the net, the rope and the log have to do with the player's own step.
    pub(crate) fn hunted(&mut self, input: Input) -> Input {
        if self.body.netted == 0.0 {
            return input;
        }
        self.body.netted = (self.body.netted - STEP).max(0.0);
        // A moment to understand it. After that a raised guard throws it off.
        let caught = self.body.netted > HELD - 0.35;
        if input.guard && !self.guard_was && !caught {
            self.body.netted = 0.0;
        } else if self.tip.is_none() {
            let net = self.hunter.is_some();
            self.tip = Some(match net {
                true => ("A net. {guard} throws it off", 1.2),
                false => ("“There, there.” {guard} gets you out of it", 1.2),
            });
        }
        Input { guard: input.guard && !caught, interact: input.interact, ..Input::default() }
    }

    /// Whoever runs does not see a rope. Whoever walks steps over it, and a jump clears it.
    pub(crate) fn trip(&mut self) {
        let (at, high) = (self.body.at, self.body.high());
        let Some(h) = &mut self.hunter else { return };
        let was = std::mem::replace(&mut h.was, at);
        let Some([a, b]) = h.rope else { return };
        let runs = self.body.moving > 5.6 || matches!(self.body.act, Act::Dash { .. });
        let side = |p: V2, q: V2, r: V2| (q.x - p.x) * (r.y - p.y) - (q.y - p.y) * (r.x - p.x);
        let apart = |x: f32, y: f32| (x > 0.0) != (y > 0.0);
        let over =
            apart(side(a, b, was), side(a, b, at)) && apart(side(was, at, a), side(was, at, b));
        if !over || !runs || high > 0.25 {
            return;
        }
        (h.rope, h.rope_rest) = (None, 6.0);
        self.body.act = Act::Hurt { t: 1.1 };
        self.body.push = V2::default();
        let amount = (self.hero.max_health() * 0.08).round();
        self.body.health = (self.body.health - amount).max(1.0);
        self.events.push(Event::Hurt { at, amount: amount as u32 });
        self.foes.iter_mut().filter(|f| f.foe == Foe::Nadir).for_each(|f| f.wait = 0.0);
    }

    /// Nobody dies in this. Whoever has lost is helped up.
    pub(crate) fn settle_hunt(&mut self, beaten: bool) -> bool {
        let fights =
            |v: Visit| matches!(v, Visit::Test | Visit::Walk | Visit::Tracks | Visit::Last);
        // Whoever falls to a monster while they only watch has simply fallen.
        let awake = self.foes.iter().any(|f| f.foe == Foe::Nadir && f.in_fight());
        let ours = |h: &&mut Hunter| h.over.is_none() && (beaten || fights(h.visit) && awake);
        let Some(h) = self.hunter.as_mut().filter(ours) else { return false };
        let visit = h.visit;
        (h.over, h.beaten) = (Some(0.0), beaten);
        for f in self.foes.iter_mut().filter(|f| f.foe == Foe::Nadir) {
            (f.health, f.mood) = (f.health.max(1.0), Mood::Idle);
        }
        self.shots.clear();
        self.body.netted = 0.0;
        if !beaten {
            self.body.act = Act::Hurt { t: 1.2 };
        }
        if fights(visit) {
            self.body.health = self.hero.max_health();
        }
        let caught = self.heard.order.caught;
        let said = match (visit, beaten) {
            (Visit::Test | Visit::Last, true) => "“Now that one I didn’t have.”",
            (Visit::Tracks, true) => "“You found me first. I’ll have to write that down.”",
            (Visit::Both, true) => "“The jungle can have you today.”",
            (_, true) => "They nod, and write something down",
            (Visit::Test, false) => "“That’s you caught. Do get up.”",
            (_, false) if caught == 0 => "“That’s once. Do get up, the paper says alive.”",
            (_, false) if caught == 1 => "“That’s twice. Third time I have to take you along.”",
            (_, false) => "“And that’s three. Come along, please.”",
        };
        self.tip = Some((said, 5.0));
        if visit != Visit::Test {
            self.turned_over(visit, beaten);
        }
        true
    }

    /// A meeting is over, and this is what is left of it.
    fn turned_over(&mut self, visit: Visit, beaten: bool) {
        let order = &mut self.heard.order;
        order.due = false;
        order.caught += !beaten as u8;
        // The last one comes again until somebody has won it.
        order.met += (visit != Visit::Last || beaten) as u8;
        order.done = order.caught >= 3 || visit == Visit::Last && beaten;
        if visit == Visit::Last && beaten {
            let id = self.id();
            let (level, rarity) = (self.hero.level, Rarity::Legendary);
            let mut book = Item::make(id, Kind::Charm, rarity, level, &mut self.rng);
            book.special = Some(Trait::Notebook);
            // There is always room for a book.
            self.got(book.name());
            self.hero.bag.push(book);
        }
        self.events.push(Event::Saved);
    }

    /// Sees to it that they come, and that they are gone afterwards.
    pub(crate) fn look_out(&mut self) {
        if let Some(t) = &mut self.delivered {
            let was = (*t / 5.0) as usize;
            *t += STEP;
            let now = (*t / 5.0) as usize;
            if was != now || *t <= STEP * 1.5 {
                self.tip = DELIVERED.get(now).map(|said| (*said, 5.0));
            }
            if now >= DELIVERED.len() {
                self.delivered = None;
            }
        }
        if self.in_demo() || self.body.spirit {
            return;
        }
        let me = self.body.at;
        if let Some(h) = &self.hunter {
            let over = h.over.unwrap_or(0.0);
            if over > 4.0 && self.heard.order.caught >= 3 && !h.beaten {
                self.hunter = None;
                self.delivered = Some(0.0);
                return self.back_to_town();
            }
            if h.cup.is_some_and(|c| over > 2.0 && c.dist(me) < 2.2) {
                self.tip = Some(("A teacup. It’s still warm", 1.0));
            }
            if over > 9.0 {
                self.foes.retain(|f| f.foe != Foe::Nadir);
                if h.cup.is_none() {
                    self.hunter = None;
                }
            }
            return;
        }
        let land = self.land();
        let order = &self.heard.order;
        if !order.due || order.done || self.talk.is_some() || !in_corner(land) {
            return;
        }
        let around = |f: &&Enemy| f.in_fight() && f.at.dist(me) < 14.0;
        let around = self.foes.iter().filter(around).count();
        let calm = self.body.fight == 0.0 && !self.held && !self.foes.iter().any(|f| f.in_fight());
        let calm = calm && land.exits.iter().all(|e| e.at.dist(me) > 20.0);
        let cleared = !self.foes.iter().any(Enemy::opposes);
        let passes = |town: &str| land.id.split('-').any(|e| e == town);
        let begun = self.heard.watched.len() >= 8;
        let (visit, far) = match order.met {
            0 if begun && (around > 0 || calm && cleared) => (Visit::Watch, 15.0),
            1 if calm && (passes("mirrim") || passes("cupfall")) => (Visit::Walk, 24.0),
            2 if passes("ochrelle") && around >= 2 => (Visit::Both, 11.0),
            // Nothing lives there any more that could be fought together.
            2 if passes("ochrelle") && calm && cleared => (Visit::Tracks, 24.0),
            3 if calm => (Visit::Tracks, 24.0),
            4 if calm
                && order
                    .first
                    .as_ref()
                    .is_some_and(|(id, at)| *id == land.id && at.dist(me) < 18.0) =>
            {
                (Visit::Last, 20.0)
            }
            _ => return,
        };
        if let Some(at) = self.spot_for(far) {
            self.appear(visit, at);
        }
    }

    /// A dry place that far away, as straight ahead as possible.
    fn spot_for(&self, far: f32) -> Option<V2> {
        let (land, me, way) = (self.land(), self.body.at, self.body.facing);
        let fits = |p: &V2| {
            land.inside(*p)
                && land.depth(*p) < 0.1
                && p.dist(me) > far * 0.75
                && land.exits.iter().all(|e| e.at.dist(*p) > 6.0)
        };
        [0.0, 0.4, -0.4, 0.8, -0.8, 1.3, -1.3, 1.9, -1.9, 2.5, -2.5, 3.1]
            .into_iter()
            .map(|a: f32| v2(way.x * a.cos() - way.y * a.sin(), way.x * a.sin() + way.y * a.cos()))
            .map(|way| keep_out(me + way * far, 0.5))
            .find(fits)
    }

    fn appear(&mut self, visit: Visit, at: V2) {
        let (id, me) = (self.id(), self.body.at);
        let mut f = Enemy::new(id, Foe::Nadir, at, self.tuning.enemy_health);
        f.facing = (me - at).norm();
        let mut h = Hunter { visit, was: me, aware: visit != Visit::Tracks, ..Hunter::default() };
        if matches!(visit, Visit::Walk | Visit::Tracks | Visit::Last) {
            h.brings = most_used(&self.heard.watched);
            if visit == Visit::Last && h.brings.len() == 1 {
                h.brings.push(if h.brings[0] == Habit::Normal {
                    Habit::Dodging
                } else {
                    Habit::Normal
                });
            }
            h.brings.truncate(1 + (visit == Visit::Last) as usize);
        }
        if visit == Visit::Tracks {
            f.facing = (at - me).norm();
            let steps = (at - me).len() - 5.0;
            h.prints = (0..26).map(|i| me + f.facing * (5.0 + steps * i as f32 / 25.0)).collect();
            self.tip = Some(("Footprints, one foot before the other, and no hurry in them", 5.0));
        }
        if visit == Visit::Watch {
            h.cup = Some(at);
            self.heard.order.first = Some((self.land().id.clone(), me));
        }
        self.foes.push(f);
        self.hunter = Some(h);
    }

    /// Watching from a dune, or fighting next to the player: nothing of theirs is meant for
    /// the player in these two.
    fn keep_company(&mut self, i: usize) {
        let me = self.body.at;
        let Some(h) = self.hunter.as_mut() else { return };
        h.seen += STEP;
        let (visit, seen) = (h.visit, h.seen);
        self.foes[i].mood = Mood::Idle;
        if visit == Visit::Watch {
            let f = &mut self.foes[i];
            f.facing = (me - f.at).norm();
            if seen > 14.0 || f.at.dist(me) < 7.0 {
                h.over = Some(0.0);
                self.tip = Some(("Somebody has written something down", 4.0));
                self.turned_over(visit, true);
            }
            return;
        }
        let here = self.foes[i].at;
        let others = |f: &&Enemy| f.foe != Foe::Nadir && f.in_fight();
        let near = (0..self.foes.len())
            .filter(|&k| others(&&self.foes[k]) && self.foes[k].at.dist(me) < 16.0)
            .min_by(|&a, &b| self.foes[a].at.dist(here).total_cmp(&self.foes[b].at.dist(here)));
        let Some(k) = near else {
            h.quiet += STEP;
            if h.quiet > 2.0 {
                h.over = Some(0.0);
                self.tip = Some(("“Back to back. That won’t go in the book.”", 5.0));
                self.turned_over(visit, true);
            }
            return;
        };
        // The monsters go for both. Theirs is not a good place to stand.
        h.quiet = h.quiet.min(0.0) - STEP;
        let strikes = h.quiet < -1.3;
        if strikes {
            h.quiet = 0.0;
        }
        let way = self.foes[k].at - here;
        let close = way.len() < self.foes[k].size() + 1.3;
        let crowd = self.foes.iter().filter(others).filter(|f| f.at.dist(here) < 2.5).count();
        let f = &mut self.foes[i];
        f.facing = way.norm();
        f.health -= crowd as f32 * 4.0 * STEP;
        if !close {
            f.at = keep_out(f.at + f.facing * (f.foe.stats().speed * STEP), f.size());
        }
        if close && strikes {
            let o = &mut self.foes[k];
            o.health -= 16.0;
            self.events.push(Event::Puff { at: o.at });
        }
        if self.foes[i].health < self.foes[i].max_health * 0.3 {
            self.settle_hunt(true);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::Kind;
    use crate::world::Command;

    /// The test level with Nadir in it, already close and ready.
    fn hunted_with(wish: Habit, kind: Kind) -> World {
        let mut w = World::new(3);
        w.command(Command::Hunt { wish: Some(wish), two: false });
        w.hero.weapon.kind = kind;
        w.foes[0].at = w.body.at + v2(3.0, 0.0);
        w.foes[0].mood = Mood::Chase;
        w.foes[0].wait = 99.0;
        w.step(Input::default());
        w
    }

    fn lash(w: &mut World, mv: Move, by: Shape) -> f32 {
        let before = w.foes[0].health;
        w.body.now = mv;
        w.hit_foe(0, 20.0, false, 1.0, by);
        before - w.foes[0].health
    }

    #[test]
    fn nadir_is_seen_for_ten_seconds_before_anything_happens() {
        let mut w = World::new(3);
        w.command(Command::Hunt { wish: None, two: false });
        assert_eq!(w.hunter.as_ref().unwrap().brings, [Habit::Normal]);
        let mut t = 0.0;
        while !w.foes[0].in_fight() {
            w.step(Input::default());
            t += STEP;
            assert!(t < 30.0, "they never came");
        }
        assert!(t >= 10.0, "{t}");
        assert!(w.tip.is_some());
    }

    #[test]
    fn every_answer_of_nadirs_has_its_gap() {
        // The shield stops a normal blow, not a charged one, and then it is down.
        let mut w = hunted_with(Habit::Normal, Kind::Blade);
        assert_eq!(lash(&mut w, Move::Chain, Shape::Slam), 0.0);
        assert!(lash(&mut w, Move::Charged, Shape::Slam) > 0.0);
        assert!(lash(&mut w, Move::Chain, Shape::Slam) > 0.0);
        // Light shoes step aside from a charged blow, and lose against a run.
        let mut w = hunted_with(Habit::Charged, Kind::Blade);
        assert_eq!(lash(&mut w, Move::Charged, Shape::Slam), 0.0);
        assert!(lash(&mut w, Move::Run, Shape::Rush) > 0.0);
        assert!(lash(&mut w, Move::Charged, Shape::Slam) > 0.0);
    }

    #[test]
    fn a_rope_trips_whoever_runs() {
        for (sprint, jump, falls) in
            [(true, false, true), (false, false, false), (true, true, false)]
        {
            let mut w = hunted_with(Habit::Running, Kind::Blade);
            w.foes[0].at = w.body.at + v2(8.0, 0.0);
            for _ in 0..20 {
                w.step(Input::default());
            }
            let rope = w.hunter.as_ref().unwrap().rope.expect("a rope lies there");
            let full = w.body.health;
            while w.body.at.x < rope[0].x + 0.4 {
                let close = rope[0].x - w.body.at.x < 1.4;
                let jump = jump && close && w.body.air == 0.0;
                w.step(Input { mv: v2(1.0, 0.0), sprint, jump, ..Input::default() });
                w.foes[0].wait = 99.0;
                if w.body.health < full {
                    break;
                }
            }
            assert_eq!(w.body.health < full, falls, "sprint {sprint}, jump {jump}");
        }
    }

    #[test]
    fn a_cloak_of_sand_is_only_an_outline() {
        let far = || {
            let mut w = hunted_with(Habit::Far, Kind::Bow);
            for _ in 0..60 {
                w.foes[0].at = w.body.at + v2(8.0, 0.0);
                w.step(Input::default());
            }
            w
        };
        // Aimed at the outline it goes wide. Aimed at the footprints it does not.
        for hurts in [false, true] {
            let mut w = far();
            let (at, seems) = (w.foes[0].at, w.seems(&w.foes[0]));
            assert!(at.dist(seems) > 1.2);
            let aim = Some(if hurts { at } else { seems } - w.body.at);
            w.step(Input { aim, attack: true, ..Input::default() });
            for _ in 0..50 {
                w.step(Input { aim, ..Input::default() });
            }
            assert_eq!(w.foes[0].health < w.foes[0].max_health, hurts);
        }
        let mut w = far();
        // Close by there is only one of them.
        for _ in 0..60 {
            w.foes[0].at = w.body.at + v2(1.5, 0.0);
            w.step(Input::default());
        }
        assert!(w.foes[0].at.dist(w.seems(&w.foes[0])) < 0.2);
    }

    #[test]
    fn a_net_holds_whoever_rolls_and_not_whoever_parries() {
        for parry in [false, true] {
            let mut w = hunted_with(Habit::Dodging, Kind::Blade);
            w.step(Input { dodge: true, ..Input::default() });
            let mut held = false;
            for n in 0..70 {
                w.step(Input { guard: parry && n > 30, ..Input::default() });
                held |= w.body.netted > 0.0;
            }
            assert_eq!(held, !parry);
            assert_eq!(matches!(w.foes[0].mood, Mood::Staggered { .. }), parry);
            if held {
                let at = w.body.at;
                w.step(Input { mv: v2(1.0, 0.0), ..Input::default() });
                assert!(w.body.at.dist(at) < 0.01);
                w.step(Input { guard: true, ..Input::default() });
                assert_eq!(w.body.netted, 0.0);
            }
        }
    }

    #[test]
    fn the_second_blade_comes_late() {
        let mut w = hunted_with(Habit::Parrying, Kind::Blade);
        w.foes[0].at = w.body.at + v2(1.2, 0.0);
        w.foes[0].mood = Mood::Windup { shape: Shape::Slam, t: 0.0 };
        let (mut falls, mut t) = (vec![], 0.0);
        while t < 3.0 {
            w.events.clear();
            w.step(Input::default());
            t += STEP;
            if w.events.iter().any(|e| matches!(e, Event::Ring { .. })) {
                falls.push(t);
            }
            w.foes[0].wait = 99.0;
        }
        assert_eq!(falls.len(), 2, "{falls:?}");
        assert!((0.6..0.9).contains(&(falls[1] - falls[0])));
    }

    #[test]
    fn nobody_dies_when_nadir_wins_and_they_learn_when_they_lose() {
        let mut w = hunted_with(Habit::Far, Kind::Blade);
        w.body.health = 1.0;
        w.foes[0].at = w.body.at + v2(1.2, 0.0);
        w.foes[0].mood = Mood::Windup { shape: Shape::Slam, t: 0.9 };
        for _ in 0..30 {
            w.step(Input::default());
        }
        assert!(!w.body.spirit && w.hunter.as_ref().unwrap().over.is_some());

        let mut w = hunted_with(Habit::Far, Kind::Blade);
        for _ in 0..9 {
            w.step(Input { dodge: true, ..Input::default() });
            w.body.stamina = 100.0;
            (0..40).for_each(|_| w.step(Input::default()));
            w.foes[0].at = w.body.at + v2(3.0, 0.0);
        }
        w.foes[0].health = 1.0;
        lash(&mut w, Move::Chain, Shape::Slam);
        for _ in 0..620 {
            w.step(Input::default());
        }
        let h = w.hunter.as_ref().unwrap();
        assert!(h.over.is_none() && h.brings == [Habit::Dodging], "{:?}", h.brings);
    }

    /// On Rootsand, with nobody else there and a good reason to come.
    fn on_rootsand(met: u8) -> World {
        let mut w = World::new(3);
        let road = Land::named("mirrim-ochrelle").unwrap();
        let mid = (0..400)
            .map(|i| road.mid + v2((i % 20) as f32 - 10.0, (i / 20) as f32 - 10.0))
            .find(|p| road.free(*p) > 1.5 && road.depth(*p) < 0.1)
            .unwrap();
        w.command(Command::Go { place: road.index(), at: None });
        w.command(Command::Arrive);
        for _ in 0..10 {
            w.step(Input::default());
        }
        assert_eq!(w.land().id, road.id);
        w.foes.clear();
        w.held = false;
        w.body.at = mid;
        w.heard.watched = vec![Habit::Charged; 9];
        w.heard.order =
            Order { met, due: true, first: Some((road.id.clone(), mid)), ..Order::default() };
        w.step(Input::default());
        w
    }

    fn wait(w: &mut World, seconds: f32) {
        for _ in 0..(seconds / STEP) as usize {
            w.step(Input::default());
            w.foes.iter_mut().filter(|f| f.in_fight()).for_each(|f| f.wait = 9.0);
        }
    }

    #[test]
    fn somebody_watches_from_a_dune_and_leaves_their_tea() {
        let mut w = on_rootsand(0);
        let h = w.hunter.as_ref().expect("somebody stands there");
        let cup = h.cup.unwrap();
        assert_eq!(h.visit, Visit::Watch);
        assert_eq!(lash(&mut w, Move::Chain, Shape::Slam), 0.0);
        wait(&mut w, 26.0);
        assert!(w.foes.is_empty() && !w.heard.order.due);
        assert_eq!(w.heard.order.met, 1);
        w.body.at = cup;
        w.step(Input::default());
        assert!(w.tip.unwrap().0.contains("teacup"));
    }

    #[test]
    fn they_walk_up_in_plain_sight_and_leave_after_a_third() {
        let mut w = on_rootsand(1);
        assert_eq!(w.hunter.as_ref().unwrap().brings, [Habit::Charged]);
        wait(&mut w, 9.0);
        assert!(!w.foes[0].in_fight());
        wait(&mut w, 20.0);
        assert!(w.foes[0].in_fight());
        w.foes[0].health *= 0.6;
        w.step(Input::default());
        assert!(w.hunter.as_ref().unwrap().over.is_some());
        assert_eq!(w.heard.order.met, 2);
        wait(&mut w, 10.0);
        assert!(w.hunter.is_none() && w.foes.is_empty());
        wait(&mut w, 5.0);
        assert!(w.hunter.is_none(), "not before the player has been somewhere");
    }

    #[test]
    fn whoever_finds_them_first_takes_a_third() {
        let mut w = on_rootsand(3);
        assert_eq!(w.hunter.as_ref().unwrap().prints.len(), 26);
        wait(&mut w, 15.0);
        assert!(!w.hunter.as_ref().unwrap().aware);
        lash(&mut w, Move::Chain, Shape::Slam);
        w.step(Input::default());
        assert!(w.foes[0].health <= w.foes[0].max_health * 2.0 / 3.0);
        assert!(w.hunter.as_ref().unwrap().aware);
    }

    #[test]
    fn back_to_back_until_it_is_quiet() {
        let w = on_rootsand(2);
        // Nothing lives there any more, so it is the footprints instead.
        assert_eq!(w.hunter.as_ref().unwrap().visit, Visit::Tracks);
        let mut w = on_rootsand(2);
        (w.hunter, w.foes) = (None, vec![]);
        for x in [-2.0, 2.0] {
            let id = w.id();
            let at = w.body.at + v2(x, 2.0);
            let mut boar = Enemy::new(id, Foe::Boar, at, 1.0);
            (boar.mood, boar.wait) = (Mood::Chase, 9.0);
            w.foes.push(boar);
        }
        w.step(Input::default());
        assert_eq!(w.hunter.as_ref().unwrap().visit, Visit::Both);
        for _ in 0..90 {
            wait(&mut w, 1.0);
            w.body.health = w.hero.max_health();
        }
        assert!(w.foes.is_empty(), "{:?}", w.foes);
        assert_eq!(w.heard.order.met, 3);
    }

    #[test]
    fn the_last_one_ends_it_either_way() {
        let mut w = on_rootsand(4);
        assert_eq!(w.hunter.as_ref().unwrap().brings.len(), 2);
        wait(&mut w, 25.0);
        w.foes[0].health = 0.0;
        w.step(Input::default());
        assert!(w.heard.order.done);
        let book = w.hero.bag.iter().find(|i| i.special == Some(Trait::Notebook)).unwrap();
        assert_eq!(book.name(), "Notebook");

        let mut w = on_rootsand(4);
        w.heard.order.caught = 2;
        wait(&mut w, 25.0);
        assert!(w.settle_hunt(false));
        wait(&mut w, 4.5);
        assert!(w.delivered.is_some() && w.leaving.is_some());
        assert!(w.heard.order.done);
    }

    #[test]
    fn the_notebook_writes_down_one_blow_in_every_fight() {
        let mut w = World::new(3);
        let mut book = Item::make(9, Kind::Charm, Rarity::Legendary, 1, &mut w.rng);
        book.special = Some(Trait::Notebook);
        w.hero.charm = Some(book);
        for (echoes, rest) in [(1, 0.0), (1, 5.0), (2, 0.0)] {
            w.hit_player(3.0, 0.0, Shape::Slam, None);
            assert_eq!(w.body.echoes.len(), echoes);
            wait(&mut w, rest);
        }
    }
}
