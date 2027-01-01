//! The third blow of a chain. It always hits everything around, and then does
//! something that only this character can. Everything about that is in this file.

use crate::STEP;
use crate::combat::{Home, Moves, Shape, Shot};
use crate::enemy::{Foe, Mood};
use crate::math::V2;
use crate::who::Who;
use crate::world::{Event, World};

/// Something a third blow leaves on the ground for a while.
#[derive(Clone, Debug, PartialEq)]
pub struct Left {
    pub id: u32,
    pub at: V2,
    pub left: f32,
    /// An anvil to strike, or else a ring that heals.
    pub anvil: bool,
}

pub const RING: f32 = 2.2;
const ANVIL_WAVE: f32 = 3.6;
const TOLL: f32 = 4.5;

impl Who {
    /// The name of the third blow, and what it does.
    pub fn third(self) -> (&'static str, &'static str) {
        match self {
            Who::Fighter => ("Shield bash", "throws one enemy into the others"),
            Who::Helper => ("Staff spin", "leaves a ring that heals you while you stand in it"),
            Who::Traveller => ("Kick and shot", "kicks enemies away and rolls you back"),
            Who::Warden => ("Full spin", "lands three times"),
            Who::Linkbearer => ("Pull", "drags enemies into one spot"),
            Who::Reckoner => ("Settle up", "grows with every blow you landed before it"),
            Who::Smith => ("Anvil drop", "leaves an anvil. Strike it to send out a shockwave"),
            Who::Mender => ("Low sweep", "heals you a little for each enemy it hits"),
            Who::Hearthkeeper => ("Thrown lid", "throws a lid that jumps from enemy to enemy"),
            Who::Bellringer => ("Toll", "staggers everything near, and wakes every Listener"),
            Who::Storyteller => ("Change of mask", "copies the last attack an enemy used"),
            Who::Courier => ("Through the line", "shoots one arrow through everybody"),
        }
    }
}

impl Who {
    /// How to try it for the first time.
    pub fn third_goal(self) -> &'static str {
        match self {
            Who::Fighter => {
                "Attack {attack} three times in a row. Your shield throws one enemy into the others"
            }
            Who::Helper => {
                "Attack {attack} three times in a row. Then stand in the ring your staff leaves"
            }
            Who::Traveller => "Attack {attack} three times in a row. You kick, and roll back",
            Who::Warden => "Attack {attack} three times in a row. The third blow lands three times",
            Who::Linkbearer => {
                "Attack {attack} three times in a row. Your chain pulls them together"
            }
            Who::Reckoner => {
                "Attack {attack} three times in a row. The third counts every blow before it"
            }
            Who::Smith => "Attack {attack} three times in a row. Then strike the anvil you drop",
            Who::Mender => {
                "Attack {attack} three times in a row. The third heals you for each one it hits"
            }
            Who::Hearthkeeper => {
                "Attack {attack} three times in a row. Your lid jumps from one to the next"
            }
            Who::Bellringer => {
                "Attack {attack} three times in a row. Your bell staggers everything near"
            }
            Who::Storyteller => {
                "Attack {attack} three times in a row. The third copies their last attack"
            }
            Who::Courier => {
                "Attack {attack} three times in a row. The third arrow goes through everybody"
            }
        }
    }
}

impl World {
    /// The third blow lands.
    pub(crate) fn third(&mut self, m: &Moves) {
        let (at, facing) = (self.body.at, self.body.facing);
        let power = self.hero.strength() * m.light_mult;
        let tally = std::mem::take(&mut self.body.tally).min(10);
        let mult = match self.hero.who {
            // Three blows that are worth as much as one and a half.
            Who::Warden => 0.7,
            Who::Reckoner => 1.1 + 0.12 * tally as f32,
            _ => 1.5,
        };
        // One arrow instead of three.
        if self.hero.who == Who::Courier {
            return self.arrow(facing, power * 2.4);
        }
        let near: Vec<u32> = self
            .foes
            .iter()
            .filter(|f| f.at.dist(at) < m.light_reach + 0.4 + f.foe.stats().size || m.ranged)
            .map(|f| f.id)
            .collect();
        self.strike(m.light_mult * mult, m.light_reach + 0.4, 3.2, false);
        match self.hero.who {
            Who::Fighter => {
                let ahead = self
                    .foes
                    .iter_mut()
                    .filter(|f| near.contains(&f.id) && !f.foe.heavy())
                    .filter(|f| (f.at - at).norm().dot(facing) > 0.3)
                    .min_by(|a, b| a.at.dist(at).total_cmp(&b.at.dist(at)));
                if let Some(f) = ahead {
                    f.push = facing * 22.0;
                    f.thrown = 0.45;
                    f.mood = Mood::Staggered { t: 0.8 };
                }
            }
            Who::Helper => self.leave_behind(at, 5.0, false),
            Who::Traveller => {
                let close = |f: &&mut crate::enemy::Enemy| f.at.dist(at) < 3.0;
                let mut kicked = false;
                for f in self.foes.iter_mut().filter(close).filter(|f| !f.foe.heavy()) {
                    f.push = (f.at - at).norm() * 12.0;
                    f.mood = Mood::Staggered { t: 0.6 };
                    kicked = true;
                }
                if kicked {
                    self.body.push = facing * -16.0;
                }
            }
            Who::Warden => {
                self.again = vec![0.16, 0.32];
                // The first two do not push anybody out of reach of the next.
                self.foes.iter_mut().for_each(|f| f.push = V2::default());
            }
            Who::Linkbearer => {
                let spot = at + facing * 2.0;
                self.events.push(Event::Ring { at: spot, radius: 1.4, friendly: true });
                for f in self.foes.iter_mut().filter(|f| !f.foe.heavy()) {
                    if f.at.dist(at) < 6.5 && f.health > 0.0 {
                        // Pushes fade so that they carry about a seventh of themselves.
                        f.push = (spot - f.at) * 7.2;
                        f.mood = Mood::Staggered { t: 0.7 };
                    }
                }
            }
            Who::Reckoner if tally >= 4 => {
                self.events.push(Event::Ring { at, radius: 3.0, friendly: true });
            }
            Who::Smith => self.leave_behind(at + facing * 1.6, 8.0, true),
            Who::Mender => self.body.healing += 4.0 * near.len().min(4) as f32,
            Who::Hearthkeeper => self.throw_lid(facing, power * 0.7),
            Who::Bellringer => {
                self.events.push(Event::Toll);
                self.events.push(Event::Ring { at, radius: TOLL, friendly: true });
                for f in self.foes.iter_mut().filter(|f| f.at.dist(at) < TOLL) {
                    if !f.foe.heavy() && f.foe != Foe::Listener {
                        f.mood = Mood::Staggered { t: 0.9 };
                    }
                }
                self.make_noise(14.0);
            }
            Who::Storyteller => {
                if let Some(shape) = self.seen {
                    self.let_out(shape, 0.5);
                }
            }
            _ => {}
        }
        self.bury();
    }

    fn leave_behind(&mut self, at: V2, left: f32, anvil: bool) {
        // Only one at a time.
        let id = self.id();
        self.ground = vec![Left { id, at, left, anvil }];
    }

    fn arrow(&mut self, dir: V2, damage: f32) {
        let id = self.id();
        self.events.push(Event::Swing { heavy: true, round: false });
        self.shots.push(Shot {
            id,
            at: self.body.at + dir * 0.6,
            vel: dir * 24.0,
            radius: 0.4,
            damage,
            left: 0.7,
            friendly: true,
            pierce: true,
            seek: false,
            bounces: 0,
            home: Home::Never,
            shape: None,
            already_hit: vec![],
        });
    }

    fn throw_lid(&mut self, dir: V2, damage: f32) {
        let id = self.id();
        self.shots.push(Shot {
            id,
            at: self.body.at + dir * 0.6,
            vel: dir * 13.0,
            radius: 0.35,
            damage,
            left: 1.0,
            friendly: true,
            pierce: false,
            seek: true,
            bounces: 3,
            home: Home::Never,
            shape: None,
            already_hit: vec![],
        });
    }

    /// What earlier third blows still do.
    pub(crate) fn after_thirds(&mut self) {
        self.again.iter_mut().for_each(|t| *t -= STEP);
        if self.again.iter().any(|t| *t <= 0.0) {
            self.again.retain(|t| *t > 0.0);
            let m = self.hero.moves();
            self.strike(m.light_mult * 0.5, m.light_reach + 0.4, 3.2, false);
            if !self.again.is_empty() {
                self.foes.iter_mut().for_each(|f| f.push = V2::default());
            }
        }
        self.ground.iter_mut().for_each(|g| g.left -= STEP);
        self.ground.retain(|g| g.left > 0.0);
        let inside = self.ground.iter().any(|g| !g.anvil && g.at.dist(self.body.at) < RING);
        if inside {
            self.body.health = (self.body.health + 4.0 * STEP).min(self.hero.max_health());
        }
        // Whoever is thrown takes the next one down too.
        for i in 0..self.foes.len() {
            self.foes[i].thrown = (self.foes[i].thrown - STEP).max(0.0);
            if self.foes[i].thrown == 0.0 {
                continue;
            }
            let (at, size) = (self.foes[i].at, self.foes[i].foe.stats().size);
            let met = (0..self.foes.len()).find(|&k| {
                let f = &self.foes[k];
                k != i && !f.foe.heavy() && f.at.dist(at) < size + f.foe.stats().size + 0.2
            });
            if let Some(k) = met {
                self.foes[i].thrown = 0.0;
                self.events.push(Event::Crash { at });
                for j in [i, k] {
                    self.foes[j].health -= 8.0;
                    self.foes[j].mood = Mood::Staggered { t: 1.6 };
                }
            }
        }
        self.bury();
    }

    /// A blow passes here. An anvil in its way rings.
    pub(crate) fn strike_anvil(&mut self, reach: f32) {
        let (from, facing) = (self.body.at, self.body.facing);
        let ahead = |at: V2| at.dist(from + facing * 0.8) < reach;
        let Some(k) = self.ground.iter().position(|g| g.anvil && g.left < 7.9 && ahead(g.at))
        else {
            return;
        };
        let at = self.ground.remove(k).at;
        self.events.push(Event::Ring { at, radius: ANVIL_WAVE, friendly: true });
        for i in 0..self.foes.len() {
            if self.foes[i].at.dist(at) < ANVIL_WAVE + self.foes[i].foe.stats().size {
                self.hit_foe(i, self.hero.strength() * 1.2, true, 1.5, Shape::Slam);
            }
        }
    }

    /// Lets a blow out in the shape of an enemy's.
    fn let_out(&mut self, shape: Shape, part: f32) {
        self.release_as(&[shape], self.hero.strength() * part);
        self.events.push(Event::Released { at: self.body.at, shapes: vec![shape] });
    }
}
