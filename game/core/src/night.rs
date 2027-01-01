//! Nights in a town. Whoever sits down and waits sees another town in the same place. The first
//! is the watch at Highcrown Castle: one guard, helmets on broomsticks, and this time something
//! does come.

use crate::STEP;
use crate::enemy::{Enemy, Foe, Mood};
use crate::land::{Land, keep_out};
use crate::leaving::Clue;
use crate::math::{V2, v2};
use crate::player::Body;
use crate::world::{Event, World};

const TOWN: &str = "highcrown";
/// Who stays up, and whom one tells about it in the morning.
const AWAKE: &str = "Archer";
const CAPTAIN: &str = "Watch captain";
/// Where one sits, and where the bell hangs, from the middle of the town: in the clearing by
/// the gate, where one can see what comes.
const BENCH: V2 = v2(-49.0, -6.0);
const BELL: V2 = v2(-50.0, -14.5);
/// Three come at a time, from out there.
const FROM: [V2; 3] = [v2(-67.0, -22.0), v2(-66.0, 2.0), v2(-40.0, -30.0)];
const WAVES: u8 = 3;
/// Seconds for which they listen to the bell, and until it can be rung again.
const LISTEN: f32 = 4.5;
const RINGS: f32 = 14.0;

const COMES: [&str; 3] = [
    "Out there stands something that wasn’t there before",
    "Three more. They don’t walk. They only get longer",
    "The last three, and they’re in no hurry at all",
];

#[derive(Clone, Debug, Default)]
pub struct Night {
    /// Seconds since it got dark.
    pub t: f32,
    pub wave: u8,
    rest: f32,
    pub won: bool,
    /// Seconds left of the last ring.
    pub rung: f32,
    bell_rest: f32,
}

/// Where the bench and the bell stand, if this town has them.
pub fn furniture(land: &Land) -> Option<[V2; 2]> {
    (land.id == TOWN).then(|| [land.mid + BENCH, land.mid + BELL])
}

/// What the captain can be told in the morning. Each of them changes something for good.
pub const TELLS: [&str; 3] =
    ["It’s in this sack.", "Sixty years of pennies. I want them back.", "No. Nothing came."];
const OUTCOMES: [&str; 3] = ["sack", "pennies", "peace"];

impl World {
    fn beside_it(&self, k: usize) -> bool {
        furniture(self.land()).is_some_and(|f| f[k].dist(self.body.at) < 1.9)
    }

    fn night_won(&self) -> bool {
        self.heard.nights.contains(TOWN)
    }

    /// What one can do here because of the night.
    pub(crate) fn at_the_wall(&self) -> Option<&'static str> {
        match &self.night {
            None if self.beside_it(0) && !self.night_won() && self.body.fight == 0.0 => {
                Some("Sit down and wait")
            }
            Some(n) if n.won && self.beside_it(0) => Some("Lie down"),
            Some(n) if n.bell_rest == 0.0 && self.beside_it(1) => Some("Ring the bell"),
            _ => None,
        }
    }

    /// True if that was what the player wanted.
    pub(crate) fn use_the_wall(&mut self) -> bool {
        let Some(does) = self.at_the_wall() else { return false };
        match does {
            "Ring the bell" => {
                if let Some(n) = &mut self.night {
                    (n.rung, n.bell_rest) = (LISTEN, RINGS);
                }
                self.events.push(Event::Toll);
            }
            "Lie down" => {
                self.night = None;
                self.rest();
                self.tip = Some(("It’s morning, and somebody is hanging out washing", 4.0));
            }
            _ => {
                self.night = Some(Night::default());
                self.talk = None;
                // Whatever else lives here is asleep.
                self.foes.clear();
                self.tip = Some(("It gets dark. Somebody puts a helmet on a broomstick", 5.0));
            }
        }
        true
    }

    /// Whether somebody is up at this hour.
    pub(crate) fn stays_up(&self, who: &str) -> bool {
        self.night.is_none() || who == AWAKE
    }

    pub(crate) fn night_passes(&mut self) {
        let mid = self.land().mid;
        let left = self.foes.iter().any(|f| f.foe == Foe::LongShadow);
        let Some(n) = &mut self.night else { return };
        n.t += STEP;
        n.rung = (n.rung - STEP).max(0.0);
        n.bell_rest = (n.bell_rest - STEP).max(0.0);
        if left || n.won || n.t < 7.0 {
            n.rest = 4.0;
            return;
        }
        n.rest -= STEP;
        if n.rest > 0.0 {
            return;
        }
        if n.wave == WAVES {
            n.won = true;
            self.heard.nights.insert(TOWN.into());
            self.tip = Some(("It gets light. For a moment you can see three roads", 6.0));
            let roads = self.land().exits.iter().map(|e| e.to.clone()).chain(
                // The castle has one road, and sees the two beyond it.
                ["goldmere-larkspire", "eavesdeep-larkspire"].map(String::from),
            );
            for road in roads.filter(|r| Land::named(r).is_some()).collect::<Vec<_>>() {
                self.find_out(&road, Clue::Direction);
            }
            self.events.push(Event::Saved);
            return;
        }
        self.tip = Some((COMES[n.wave as usize], 4.0));
        n.wave += 1;
        for at in FROM {
            let id = self.id();
            let at = keep_out(mid + at, 0.5);
            let mut f = Enemy::new(id, Foe::LongShadow, at, self.tuning.enemy_health);
            (f.mood, f.long) = (Mood::Chase, 4.0);
            f.wait = 1.0 + 0.6 * (id % 3) as f32;
            self.foes.push(f);
        }
    }

    /// The farther away, the taller. A tall shadow hits hard and is hardly there itself, so
    /// whoever lets it come close has the better of it. True while it goes for the bell.
    pub(crate) fn lengthen(&mut self, i: usize) -> bool {
        let Some([_, bell]) = furniture(self.land()) else { return false };
        let called = self.night.as_ref().is_some_and(|n| n.rung > 0.0);
        let me = self.body.at;
        let f = &mut self.foes[i];
        if matches!(f.mood, Mood::Chase | Mood::Staggered { .. }) {
            let long = (f.at.dist(me) / 4.5).clamp(0.7, 4.0);
            f.long += (long - f.long) * (3.0 * STEP);
        }
        if !called || f.mood != Mood::Chase {
            return false;
        }
        let way = bell - f.at;
        f.facing = way.norm();
        if way.len() > 1.6 {
            f.at = keep_out(f.at + f.facing * (f.foe.stats().speed * 2.2 * STEP), f.size());
        }
        true
    }

    /// Nobody is lost in this. True if the night was what ended it.
    pub(crate) fn sleep_it_off(&mut self) -> bool {
        if self.night.take().is_none() {
            return false;
        }
        self.fill();
        let at = furniture(self.land()).map_or(self.body.at, |f| f[0]);
        let health = (self.hero.max_health() * 0.5).ceil();
        self.body = Body::new(keep_out(at, crate::world::BODY), health);
        self.tip = Some(("You wake on the bench. Somebody has put a blanket over you", 5.0));
        true
    }

    /// Something to tell the captain.
    pub(crate) fn news_of_the_night(&self, who: &str) -> bool {
        let told = |o: &&str| self.heard.nights.contains(&format!("{TOWN}/{o}"));
        self.land().id == TOWN && who == CAPTAIN && self.night_won() && !OUTCOMES.iter().any(told)
    }

    /// What came of it.
    pub(crate) fn tell_of_it(&mut self, k: usize) -> Vec<&'static str> {
        self.heard.nights.insert(format!("{TOWN}/{}", OUTCOMES[k]));
        self.events.push(Event::Saved);
        match k {
            0 => {
                self.pocket("Captain’s helmet");
                vec![
                    "(They open the sack. Something in there purrs.)",
                    "Sixty years. And it fits in a SACK.",
                    "Have my helmet. Tonight I’m standing out there without one. I want to see it.",
                ]
            }
            1 => {
                self.coins(12);
                vec![
                    "Those were for the watch! …You WERE the watch.",
                    "(They count for a long time. Every one of them is polished.)",
                ]
            }
            _ => vec![
                "There. What did I say? Nothing.",
                "(They look at your boots. Something black hangs on one of them, and it moves.)",
                "…Good night, then. I mean good morning.",
            ],
        }
    }

    /// Word has got round on the wall.
    pub(crate) fn after_the_night(&self, who: &str) -> Option<&'static str> {
        let says = match who {
            AWAKE => [
                "The captain showed me. It’s quite small. I’ve been afraid of that since I was nine.",
                "No pay this month. The captain says you’ve got it. All of it.",
                "I saw it, you know. All nine. Shall I say that it was a cloud?",
            ],
            CAPTAIN => [
                "Sixty years without an attack, and one with. I prefer the one.",
                "You again. My pockets are empty, in case that’s what it is.",
                "Sixty years without an attack. Sixty years, and not a day longer, I’ve got a feeling.",
            ],
            _ => return None,
        };
        let k = OUTCOMES.iter().position(|o| self.heard.nights.contains(&format!("{TOWN}/{o}")))?;
        (self.land().id == TOWN).then(|| says[k])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::combat::Shape;
    use crate::world::{Command, Input};

    fn on_the_bench() -> World {
        let mut w = World::new(3);
        let town = Land::named(TOWN).unwrap();
        w.command(Command::Go { place: town.index(), at: None });
        w.command(Command::Arrive);
        w.body.at = keep_out(town.mid + BENCH, crate::world::BODY);
        w
    }

    fn press(w: &mut World) {
        w.step(Input { interact: true, ..Input::default() });
        w.step(Input::default());
    }

    fn until(w: &mut World, done: impl Fn(&World) -> bool) {
        for _ in 0..3000 {
            if done(w) {
                return;
            }
            w.step(Input::default());
            w.body.health = w.hero.max_health();
        }
        panic!("{:?}", w.night);
    }

    #[test]
    fn nine_come_in_three_waves_and_then_it_is_over_for_good() {
        let mut w = on_the_bench();
        assert_eq!(w.nearby(), Some("Sit down and wait"));
        press(&mut w);
        let up = (0..w.land().people.len()).filter(|i| w.there(*i)).count();
        assert_eq!(up, 1, "only one guard is up");
        for wave in 1..=WAVES {
            until(&mut w, |w| !w.foes.is_empty());
            assert_eq!((w.foes.len(), w.night.as_ref().unwrap().wave), (3, wave));
            w.foes.iter_mut().for_each(|f| f.health = 0.0);
            w.step(Input::default());
        }
        until(&mut w, |w| w.night.as_ref().unwrap().won);
        w.body.at = keep_out(w.land().mid + BENCH, crate::world::BODY);
        assert_eq!(w.nearby(), Some("Lie down"));
        press(&mut w);
        assert!(w.night.is_none());
        assert_ne!(w.nearby(), Some("Sit down and wait"));
        // In the morning one thing can be said about it, and only once.
        assert!(w.news_of_the_night(CAPTAIN));
        w.tell_of_it(1);
        assert!(!w.news_of_the_night(CAPTAIN) && w.after_the_night(AWAKE).is_some());
    }

    #[test]
    fn a_shadow_is_weak_close_by_and_strong_far_away() {
        let mut w = on_the_bench();
        press(&mut w);
        until(&mut w, |w| !w.foes.is_empty());
        let mut lost = vec![];
        for (far, long) in [(20.0, 4.0), (1.5, 0.7)] {
            let f = &mut w.foes[0];
            (f.long, f.health) = (long, f.max_health);
            let (hit, at) = (f.damage(), w.body.at + v2(far, 0.0));
            f.at = at;
            w.hit_foe(0, 20.0, false, 0.0, Shape::Slam);
            lost.push((hit, w.foes[0].max_health - w.foes[0].health));
        }
        assert!(lost[0].0 > lost[1].0 * 2.0 && lost[0].1 * 4.0 < lost[1].1, "{lost:?}");
    }

    #[test]
    fn the_bell_calls_them_and_a_lost_night_ends_on_the_bench() {
        let mut w = on_the_bench();
        press(&mut w);
        until(&mut w, |w| !w.foes.is_empty());
        let bell = furniture(w.land()).unwrap()[1];
        w.body.at = keep_out(bell, crate::world::BODY);
        assert_eq!(w.nearby(), Some("Ring the bell"));
        let far = |w: &World| w.foes.iter().map(|f| f.at.dist(bell)).fold(0.0, f32::max);
        let before = far(&w);
        press(&mut w);
        for _ in 0..180 {
            w.step(Input::default());
        }
        assert!(far(&w) < before - 10.0);
        w.hit_player(9999.0, 0.0, Shape::Slam, None);
        assert!(w.night.is_none() && !w.body.spirit && w.body.health > 0.0);
        assert!(w.foes.iter().all(|f| f.foe != Foe::LongShadow) && !w.heard.nights.contains(TOWN));
    }
}
