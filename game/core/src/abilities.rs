//! Seven abilities, one per button. Everything about them is in this file.
//!
//! They serve the parry and the echoes instead of replacing them. All are
//! open from the start for the first play test; classes will hand them out.

use crate::combat::Shape;
use crate::enemy::{Foe, Mood};
use crate::math::V2;
use crate::player::{Act, Echo, Move};
use crate::world::{Event, World};

pub const COUNT: usize = 7;

pub struct Ability {
    /// The keys, as printed on the keyboard.
    pub keys: &'static str,
    pub name: &'static str,
    pub text: &'static str,
    /// Seconds until it can be used again.
    pub rest: f32,
    pub stamina: f32,
}

const fn a(
    keys: &'static str,
    name: &'static str,
    text: &'static str,
    rest: f32,
    stamina: f32,
) -> Ability {
    Ability { keys, name, text, rest, stamina }
}

pub const SPIN: usize = 0;
pub const LET_GO: usize = 1;
pub const LEAP: usize = 2;
pub const SHOUT: usize = 3;
pub const WARD: usize = 4;
pub const MEND: usize = 5;
pub const CHORUS: usize = 6;

pub const ABILITIES: [Ability; COUNT] = [
    a("Q", "Spin", "Strikes everything around you.", 4.0, 20.0),
    a("E", "Let go", "Lets out your oldest echo at once, without an attack.", 1.0, 0.0),
    a("R", "Leap", "Jump over danger and strike the ground where you land.", 8.0, 25.0),
    a("T", "Shout", "Staggers everything near you. The Warden only flinches.", 14.0, 0.0),
    a("G", "Ward", "For three seconds, the next blow is parried for you.", 16.0, 0.0),
    a("Y or Z", "Mend", "Slowly heals 35. A blow stops it.", 20.0, 0.0),
    a("X", "Full chorus", "Lets out a wave, seekers and a shockwave together.", 45.0, 0.0),
];

pub const SPIN_TIME: f32 = 0.35;
pub const SPIN_REACH: f32 = 2.7;
pub const LEAP_TIME: f32 = 0.5;
const LEAP_SPEED: f32 = 10.0;
const LEAP_RADIUS: f32 = 2.2;
pub const CAST_TIME: f32 = 0.3;
const SHOUT_RADIUS: f32 = 6.0;
const WARD_TIME: f32 = 3.0;

/// The level at which each one is learned, unless a quest teaches it before.
pub const LEVELS: [u32; COUNT] = [1, 2, 3, 4, 5, 1, 6];

impl World {
    /// Whether the player has ability `i`. The test level has them all.
    pub fn can(&self, i: usize) -> bool {
        self.in_demo() || self.hero.level >= LEVELS[i] || self.hero.taught.contains(&i)
    }

    /// Tries to use ability `i`, `aim` being the direction to go or face.
    pub(crate) fn use_ability(&mut self, i: usize, aim: V2) {
        let Some(ability) = ABILITIES.get(i).filter(|_| self.can(i)) else { return };
        if matches!(self.body.act, Act::Dodge { .. } | Act::Hurt { .. } | Act::Leap { .. }) {
            return;
        }
        let left = self.body.rests[i];
        let echo_missing = i == LET_GO && self.body.echoes.is_empty();
        if left > 0.0 || echo_missing || !self.spend(ability.stamina) {
            self.events.push(Event::NotReady { ability: i, left });
            return;
        }
        self.body.rests[i] = ability.rest;
        self.body.facing = aim;
        self.body.act = Act::Cast { t: 0.0 };
        self.body.now = Move::Ability(i);
        self.make_noise(if i == SHOUT { 14.0 } else { 5.0 });
        let at = self.body.at;
        self.events.push(Event::Cast { ability: i, at });
        match i {
            SPIN => {
                self.body.act = Act::Spin { t: 0.0 };
                self.strike_around(at, SPIN_REACH, 1.3);
            }
            LET_GO => self.release(1),
            LEAP => self.body.act = Act::Leap { t: 0.0, dir: aim },
            SHOUT => {
                for f in &mut self.foes {
                    if f.at.dist(at) < SHOUT_RADIUS {
                        let t = if f.foe == Foe::Warden { 0.4 } else { 1.6 };
                        f.mood = Mood::Staggered { t };
                    }
                }
                self.events.push(Event::Ring { at, radius: SHOUT_RADIUS, friendly: true });
            }
            WARD => self.body.ward = WARD_TIME,
            MEND => self.body.healing += 35.0,
            _ => {
                // The echoes being held stay for later.
                let held = std::mem::take(&mut self.body.echoes);
                self.body.echoes = [Shape::Rush, Shape::Bolt, Shape::Slam]
                    .map(|shape| Echo { shape, left: 1.0 })
                    .into();
                self.release(3);
                self.body.echoes = held;
            }
        }
    }

    /// Moves a leap along. Returns what the player does next.
    pub(crate) fn leap(&mut self, t: f32, dir: V2) -> Act {
        self.body.at += dir * (LEAP_SPEED * crate::STEP);
        let t = t + crate::STEP;
        if t < LEAP_TIME {
            return Act::Leap { t, dir };
        }
        let at = self.body.at;
        self.events.push(Event::Ring { at, radius: LEAP_RADIUS, friendly: true });
        self.strike_around(at, LEAP_RADIUS, 1.5);
        Act::Free
    }

    fn strike_around(&mut self, at: V2, radius: f32, mult: f32) {
        let damage = self.hero.strength() * mult;
        for i in 0..self.foes.len() {
            if self.foes[i].at.dist(at) < radius + self.foes[i].foe.stats().size {
                self.hit_foe(i, damage, true, 1.0, Shape::Slam);
            }
        }
        self.bury();
    }
}
