//! The last stook: a haystack nobody brought in, with a greatsword stuck in it.
//! It sleeps until it is struck. Cut down, it comes back as two, and then as
//! four. Two of a size that stand together for a while grow into one again, so
//! keep them apart, or make one charge into the other.

use crate::STEP;
use crate::combat::Shape;
use crate::enemy::{Enemy, Foe, Mood};
use crate::items::{Item, Kind, Rarity};
use crate::math::{V2, v2};
use crate::past::Past;
use crate::world::{Drop, Event, Loot, World};

/// Where it stands: the key of the place, and how far from its middle.
pub const PLACE: &str = "plumb";
pub const SPOT: V2 = v2(16.0, 52.0);
/// Seconds side by side until two become one.
pub const KNIT: f32 = 3.0;
/// A junk version, a little weaker than a plain one.
const POWER: u32 = 10;
const XP: u32 = 120;

impl Foe {
    /// What it falls apart into.
    fn smaller(self) -> Option<Foe> {
        match self {
            Foe::Stook => Some(Foe::Shock),
            Foe::Shock => Some(Foe::Sheaf),
            _ => None,
        }
    }

    fn larger(self) -> Option<Foe> {
        match self {
            Foe::Shock => Some(Foe::Stook),
            Foe::Sheaf => Some(Foe::Shock),
            _ => None,
        }
    }

    pub fn straw(self) -> bool {
        matches!(self, Foe::Stook | Foe::Shock | Foe::Sheaf)
    }

    /// Its own health and that of everything still inside it.
    fn all_health(self) -> f32 {
        self.stats().health + self.smaller().map_or(0.0, |s| 2.0 * s.all_health())
    }
}

impl World {
    fn here(&self) -> Option<V2> {
        (self.land().id == PLACE && !self.in_demo()).then(|| self.land().mid + SPOT)
    }

    /// Puts it in its field, or what it left there.
    pub(crate) fn stack(&mut self) {
        let Some(at) = self.here() else { return };
        if !self.goals.stook {
            let id = self.id();
            self.foes.push(Enemy::new(id, Foe::Stook, at, self.tuning.enemy_health));
        } else if !self.goals.sword {
            self.leave_sword(at);
        }
    }

    fn leave_sword(&mut self, at: V2) {
        if self.drops.iter().any(|d| matches!(&d.loot, Loot::Item(i) if i.junk)) {
            return;
        }
        let id = self.id();
        let (kind, rarity) = (Kind::Greatsword, Rarity::Common);
        let past = Past::roll(rarity, true, &mut self.rng);
        let item = Item { id, kind, rarity, power: POWER, special: None, junk: true, past };
        self.drops.push(Drop { id, at, loot: Loot::Item(item) });
    }

    /// One piece was cut down. It falls apart, and the last one leaves the sword.
    pub(crate) fn fall_apart(&mut self, f: &Enemy) {
        if let Some(part) = f.foe.smaller() {
            self.events.push(Event::Puff { at: f.at });
            let away = (f.at - self.body.at).norm();
            for side in [-1.0, 1.0] {
                let out = v2(-away.y, away.x) * side;
                let id = self.id();
                self.foes.push(Enemy {
                    home: f.home,
                    push: (out + away * 0.4) * 9.0,
                    facing: out,
                    mood: Mood::Staggered { t: 0.9 },
                    // Each half keeps one of its attacks.
                    learned: (part == Foe::Shock).then_some(if side < 0.0 {
                        Shape::Slam
                    } else {
                        Shape::Rush
                    }),
                    sewn: f.sewn,
                    ..Enemy::new(id, part, f.at + out * 0.8, self.tuning.enemy_health)
                });
            }
        } else if !self.foes.iter().any(|o| o.foe.straw()) {
            self.goals.stook = true;
            self.events.push(Event::Died { at: f.at, foe: Foe::Stook });
            self.leave_sword(f.at);
            self.gain(XP);
        }
    }

    /// The other one of its size that it would like to be one with again.
    pub(crate) fn twin(&self, i: usize) -> Option<usize> {
        let f = &self.foes[i];
        f.foe.larger().filter(|_| !f.sewn)?;
        (0..self.foes.len())
            .filter(|&k| k != i && self.foes[k].foe == f.foe && !self.foes[k].sewn)
            .min_by(|&a, &b| self.foes[a].at.dist(f.at).total_cmp(&self.foes[b].at.dist(f.at)))
    }

    /// Two side by side grow together. It works once; after that the straw is too short.
    pub(crate) fn knit(&mut self) {
        // The player went away: it goes back to sleep in one piece.
        if self.foes.iter().any(|f| f.foe.larger().is_some() && f.mood == Mood::Idle) {
            self.foes.retain(|f| !f.foe.straw());
            return self.stack();
        }
        for f in self.foes.iter_mut().filter(|f| f.foe == Foe::Stook && f.mood == Mood::Idle) {
            f.sewn = false;
        }
        for i in 0..self.foes.len() {
            let Some(k) = self.twin(i).filter(|&k| k > i) else {
                self.foes[i].knit = 0.0;
                continue;
            };
            let (a, b) = (&self.foes[i], &self.foes[k]);
            let calm = |f: &Enemy| !matches!(f.mood, Mood::Staggered { .. } | Mood::Rushing { .. });
            let near = a.at.dist(b.at) < 2.0 * a.foe.stats().size + 0.6;
            let t = if near && calm(a) && calm(b) { a.knit + STEP } else { 0.0 };
            self.foes[i].knit = t;
            self.foes[k].knit = t;
            if t < KNIT {
                continue;
            }
            let b = self.foes.remove(k);
            let a = self.foes.remove(i);
            let Some(foe) = a.foe.larger() else { return };
            let id = self.id();
            let whole = Enemy::new(id, foe, (a.at + b.at) * 0.5, self.tuning.enemy_health);
            self.events.push(Event::Puff { at: whole.at });
            self.foes.push(Enemy {
                home: a.home,
                health: (a.health + b.health).min(whole.max_health),
                mood: Mood::Recover { t: 1.0 },
                sewn: true,
                ..whole
            });
            return;
        }
    }

    /// How much of the whole thing is left, while it is awake.
    pub fn straw_left(&self) -> Option<f32> {
        let parts = || self.foes.iter().filter(|f| f.foe.straw() && f.in_fight());
        let inside = |f: &Enemy| f.foe.all_health() - f.foe.stats().health;
        let more = self.tuning.enemy_health;
        let left: f32 = parts().map(|f| f.health + inside(f) * more).sum();
        parts().next().map(|_| (left / (Foe::Stook.all_health() * more)).min(1.0))
    }
}
