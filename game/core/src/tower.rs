//! The white tower on Goodbye Hill. Nobody lives there, but the stairs are full of people who
//! have been meaning to go up for years. Whoever clears them has a fire of their own, and one
//! evening the hill wants its tower back.

use crate::STEP;
use crate::enemy::{Enemy, Foe, Mood};
use crate::land::{Block, Land, Round, keep_out};
use crate::math::{V2, v2};
use crate::player::Body;
use crate::world::{Event, World};

pub const HILL: &str = "oldthanks-sift";
/// Once the evening is over for good.
const KEPT: &str = "tower";
/// Where it stands, from the middle of the road, and half of its width.
pub const TOWER: V2 = v2(54.0, 13.0);
pub const WIDE: f32 = 3.1;
const FIRE: V2 = v2(49.0, 17.0);
const TABLE: V2 = v2(59.0, 16.6);
/// The door that does not fit leans here.
const DOOR: V2 = v2(50.6, 13.9);
/// Where one goes in.
const STEPS: V2 = v2(54.0, 16.7);
/// How many wait on the stairs, and how many are back on them after a lost evening.
const QUEUE: usize = 14;
const BACK: usize = 5;
/// Who comes in the evening, and how many of them may slip inside.
const LATERS: usize = 16;
const THERES: usize = 4;
pub const INSIDE: u8 = 5;
/// Seconds until they come.
const QUIET: f32 = 6.0;

#[derive(Clone, Debug, Default)]
pub struct Evening {
    /// Seconds since the fire at the top was lit.
    pub t: f32,
    came: bool,
    /// How many have slipped past.
    pub inside: u8,
    pub won: bool,
}

/// What stands around the tower.
pub struct Yard {
    pub tower: V2,
    pub fire: V2,
    pub table: V2,
    pub door: V2,
    pub steps: V2,
}

pub fn yard(land: &Land) -> Option<Yard> {
    (land.id == HILL).then(|| Yard {
        tower: land.mid + TOWER,
        fire: land.mid + FIRE,
        table: land.mid + TABLE,
        door: land.mid + DOOR,
        steps: land.mid + STEPS,
    })
}

/// Puts the walls and the table in the way.
pub(crate) fn build(land: &mut Land) {
    let Some(y) = yard(land) else { return };
    land.rounds.push(Round { at: y.tower, r: WIDE, tall: 13.0 });
    land.boxes.push(Block { at: y.table, half: v2(1.1, 0.6), turn: 0.2, tall: 0.9 });
}

/// They stand in a line: out of the door, and once around the yard.
fn queue(land: &Land) -> impl Iterator<Item = (Foe, V2)> {
    let steps = land.mid + STEPS;
    (0..QUEUE).map(move |i| {
        let t = i as f32;
        let bend = 2.6 * (1.0 - (t * 0.42).cos());
        (Foe::Later, steps + v2(0.5 + t * 0.35 + bend * 0.4, 0.9 + t * 1.05))
    })
}

impl World {
    /// Who waits on the stairs, if this is where the tower is.
    pub(crate) fn tower_foes(&self) -> Vec<(Foe, V2)> {
        let land = self.land();
        if land.id == HILL { queue(land).collect() } else { vec![] }
    }

    /// Whether nobody is left on the stairs.
    pub fn stairs_clear(&self) -> bool {
        let land = self.land();
        land.id == HILL && queue(land).all(|(foe, at)| self.is_beaten(foe, at))
    }

    /// The fire at the foot of the tower burns for whoever cleared the stairs.
    pub fn tower_fire(&self) -> Option<V2> {
        yard(self.land()).filter(|_| self.stairs_clear()).map(|y| y.fire)
    }

    /// Whether the tower is theirs for good.
    pub fn tower_kept(&self) -> bool {
        self.heard.nights.contains(KEPT)
    }

    /// Whether it is dark here now.
    pub fn is_night(&self) -> bool {
        self.night.is_some() || self.evening.is_some()
    }

    pub(crate) fn at_the_tower(&self) -> Option<&'static str> {
        let y = yard(self.land())?;
        let me = self.body.at;
        if self.body.fight > 0.0 || self.held {
            return None;
        }
        if y.steps.dist(me) < 1.5 {
            return if !self.stairs_clear() {
                Some("Push past the queue")
            } else if self.evening.is_none() && !self.tower_kept() {
                Some("Go up and light the fire at the top")
            } else {
                None
            };
        }
        (y.door.dist(me) < 1.5).then_some("Try the door")
    }

    /// True if that was what the player wanted.
    pub(crate) fn use_the_tower(&mut self) -> bool {
        let Some(does) = self.at_the_tower() else { return false };
        self.tip = Some(match does {
            "Push past the queue" => {
                self.wake_the_queue();
                ("“Excuse me. We were here first. We were going up LATER.”", 5.0)
            }
            "Try the door" => ("It doesn’t fit. It’s a very good door, for another house", 4.0),
            _ => {
                self.evening = Some(Evening::default());
                // Whoever else is left on the road stays away from the light.
                self.foes.clear();
                self.events.push(Event::Saved);
                ("It gets dark. From up there you could see the whole road. It’s full", 5.0)
            }
        });
        true
    }

    fn wake_the_queue(&mut self) {
        let asleep = |f: &&mut Enemy| f.foe == Foe::Later && f.mood == Mood::Idle;
        for f in self.foes.iter_mut().filter(asleep) {
            (f.mood, f.wait) = (Mood::Chase, 1.0 + (f.id % 5) as f32 * 0.5);
        }
    }

    pub(crate) fn evening_passes(&mut self) {
        // Whoever hits one of them has hit the whole queue.
        if self.foes.iter().any(|f| f.foe == Foe::Later && f.mood != Mood::Idle) {
            self.wake_the_queue();
        }
        let Some(y) = yard(self.land()) else { return };
        let Some(e) = &mut self.evening else { return };
        e.t += STEP;
        if e.won || e.t < QUIET {
            return;
        }
        if !e.came {
            e.came = true;
            self.tip = Some(("They come up the path, slowly, and all at once", 4.5));
            for k in 0..LATERS + THERES {
                let (row, file) = ((k / 4) as f32, (k % 4) as f32);
                let at = y.steps + v2(-21.0 - row * 2.2 - file * 0.5, 2.0 + file * 2.3);
                let foe = if k % 5 == 4 { Foe::ThereThere } else { Foe::Later };
                let id = self.id();
                let mut f = Enemy::new(id, foe, keep_out(at, 0.5), self.tuning.enemy_health);
                (f.mood, f.wait) = (Mood::Chase, 0.5 * file);
                self.foes.push(f);
            }
            return;
        }
        let before = self.foes.len();
        self.foes.retain(|f| f.foe != Foe::Later || f.at.dist(y.steps) > 1.1);
        let slipped = (before - self.foes.len()) as u8;
        if slipped > 0 {
            e.inside += slipped;
            self.tip = Some(("One of them is on the stairs. It has sat down", 3.0));
        }
        if e.inside >= INSIDE {
            self.lose_the_evening();
        } else if self.foes.is_empty() {
            e.won = true;
            self.heard.nights.insert(KEPT.into());
            self.coins(20);
            self.tip =
                Some(("It gets light. The tower is yours, and it knows. The door doesn’t", 7.0));
            self.evening = None;
            self.fill();
            self.events.push(Event::Saved);
        }
    }

    /// Nobody is lost in this, only the stairs. True if it was the evening that ended.
    pub(crate) fn lose_the_evening(&mut self) -> bool {
        if self.evening.take().is_none() {
            return false;
        }
        let land = self.land();
        let back: Vec<_> = queue(land).take(BACK).map(|(f, at)| self.mark(f, at)).collect();
        if let Some(beaten) = self.heard.beaten.get_mut(HILL) {
            beaten.retain(|m| !back.contains(m));
        }
        let health = (self.hero.max_health() * 0.5).ceil();
        self.body =
            Body::new(keep_out(land.mid + FIRE + v2(-1.5, 1.0), crate::world::BODY), health);
        self.held = false;
        self.fill();
        self.tip =
            Some(("You wake by a cold fire. They’re on the stairs again. Five of them", 6.0));
        self.events.push(Event::Saved);
        true
    }

    /// A Later does nothing while somebody looks at it. It does it as soon as they look away.
    /// Those who come in the evening want the stairs more than the player. True if it waits.
    pub(crate) fn put_off(&mut self, i: usize) -> bool {
        let evening = self.evening.as_ref().is_some_and(|e| !e.won);
        let steps = yard(self.land()).map(|y| y.steps).filter(|_| evening);
        let (me, facing, spirit) = (self.body.at, self.body.facing, self.body.spirit);
        let f = &mut self.foes[i];
        if spirit || !matches!(f.mood, Mood::Chase | Mood::Windup { .. }) {
            return false;
        }
        let way = f.at - me;
        let seen = way.len() < 11.0 && way.norm().dot(facing) > 0.45;
        if seen {
            // Not now.
            (f.mood, f.wait, f.pace) = (Mood::Chase, f.wait.max(0.25), 0.0);
            f.at = keep_out(f.at + f.push * STEP, f.size());
            f.push = f.push * 0.88;
            return true;
        }
        let Some(steps) = steps.filter(|_| way.len() > 4.5) else { return false };
        let to = steps - f.at;
        f.facing = to.norm();
        f.at = keep_out(f.at + f.facing * (1.5 * STEP), f.size());
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::world::{Command, Input};

    fn at_the_steps() -> World {
        let mut w = World::new(5);
        let hill = Land::named(HILL).unwrap();
        w.command(Command::Go { place: hill.index(), at: None });
        w.command(Command::Arrive);
        w.foes.retain(|f| f.foe == Foe::Later);
        w.body.at = keep_out(hill.mid + STEPS, crate::world::BODY);
        w
    }

    fn press(w: &mut World) {
        w.step(Input { interact: true, ..Input::default() });
        w.step(Input::default());
    }

    fn beat(w: &mut World, all: impl Fn(&Enemy) -> bool) {
        w.foes.iter_mut().filter(|f| all(f)).for_each(|f| f.health = 0.0);
        w.step(Input::default());
    }

    fn clear(w: &mut World) {
        beat(w, |_| true);
        w.body.fight = 0.0;
        w.held = false;
        w.body.at = keep_out(w.land().mid + STEPS, crate::world::BODY);
        assert!(w.stairs_clear());
    }

    #[test]
    fn the_ground_around_the_tower_is_free() {
        let hill = Land::named(HILL).unwrap();
        for (_, at) in queue(hill) {
            assert!(keep_out(at, 0.45).dist(at) < 0.1, "{:?}", at - hill.mid);
        }
        for p in [FIRE + v2(-1.5, 1.0), STEPS] {
            assert!(keep_out(hill.mid + p, 0.45).dist(hill.mid + p) < 0.1, "{p:?}");
        }
    }

    #[test]
    fn fourteen_stand_on_the_stairs_and_one_blow_wakes_them_all() {
        let mut w = at_the_steps();
        assert_eq!(w.foes.len(), QUEUE);
        assert!(w.tower_fire().is_none());
        assert_eq!(w.nearby(), Some("Push past the queue"));
        for _ in 0..120 {
            w.step(Input::default());
        }
        assert!(w.foes.iter().all(|f| f.mood == Mood::Idle), "they only wait");
        w.foes[3].mood = Mood::Chase;
        w.step(Input::default());
        assert!(w.foes.iter().all(|f| f.in_fight()));
    }

    #[test]
    fn a_later_moves_only_behind_your_back() {
        let mut w = at_the_steps();
        w.foes.truncate(1);
        let me = w.land().mid + v2(44.0, 24.0);
        w.body.at = me;
        w.body.facing = v2(1.0, 0.0);
        w.foes[0].at = me + v2(5.0, 0.0);
        w.foes[0].mood = Mood::Chase;
        for _ in 0..180 {
            w.step(Input::default());
        }
        assert!((w.foes[0].at.dist(me) - 5.0).abs() < 0.1);
        let full = w.body.health;
        w.body.facing = v2(-1.0, 0.0);
        for _ in 0..240 {
            w.step(Input::default());
        }
        assert!(w.body.health < full);
    }

    #[test]
    fn clear_stairs_have_a_fire_for_good() {
        let mut w = at_the_steps();
        clear(&mut w);
        w.body.at = w.tower_fire().unwrap() + v2(0.0, 1.5);
        assert!(w.by_the_fire());
        press(&mut w);
        assert!(w.stairs_clear() && w.rested);
        assert!(w.foes.iter().all(|f| f.foe != Foe::Later));
    }

    #[test]
    fn the_evening_is_won_once() {
        let mut w = at_the_steps();
        clear(&mut w);
        assert_eq!(w.nearby(), Some("Go up and light the fire at the top"));
        press(&mut w);
        assert!(w.is_night());
        for _ in 0..(QUIET * 60.0) as usize + 5 {
            w.step(Input::default());
        }
        let count = |foe| w.foes.iter().filter(|f| f.foe == foe).count();
        assert_eq!((count(Foe::Later), count(Foe::ThereThere)), (LATERS, THERES));
        beat(&mut w, |_| true);
        w.step(Input::default());
        assert!(w.tower_kept() && !w.is_night() && w.stairs_clear());
    }

    #[test]
    fn whoever_hides_has_five_on_the_stairs_again() {
        let mut w = at_the_steps();
        clear(&mut w);
        press(&mut w);
        // Far away, and looking the other way.
        w.body.at = w.land().mid + v2(20.0, 30.0);
        w.body.facing = v2(-1.0, 0.0);
        for _ in 0..60 * 60 {
            w.step(Input::default());
            w.body.health = w.hero.max_health();
            if w.evening.is_none() {
                break;
            }
        }
        assert!(w.evening.is_none() && !w.tower_kept() && !w.stairs_clear());
        assert_eq!(w.foes.iter().filter(|f| f.foe == Foe::Later).count(), BACK);
    }

    #[test]
    fn falling_in_the_evening_costs_the_stairs_and_nothing_else() {
        let mut w = at_the_steps();
        clear(&mut w);
        press(&mut w);
        w.body.health = 1.0;
        w.hit_player(50.0, 0.0, crate::combat::Shape::Slam, None);
        assert!(!w.body.spirit && w.evening.is_none() && !w.stairs_clear());
    }

    #[test]
    fn a_hug_holds_until_one_raises_the_guard() {
        let mut w = at_the_steps();
        let me = w.body.at;
        w.foes = vec![Enemy::new(900, Foe::ThereThere, me + v2(1.4, 1.0), 1.0)];
        w.foes[0].mood = Mood::Chase;
        let held = (0..400).any(|_| {
            w.step(Input::default());
            w.body.netted > 0.0
        });
        assert!(held);
        for _ in 0..40 {
            w.step(Input::default());
        }
        w.step(Input { guard: true, ..Input::default() });
        assert_eq!(w.body.netted, 0.0);
    }
}
