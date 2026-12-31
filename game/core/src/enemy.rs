use crate::combat::{BOLT_RADIUS, SLAM_RADIUS, Shape, Zone};
use crate::math::V2;
use crate::world::BODY;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Foe {
    Boar,
    Spitter,
    Mauler,
    Warden,
}

pub struct FoeStats {
    pub name: &'static str,
    pub health: f32,
    pub damage: f32,
    pub speed: f32,
    pub size: f32,
    pub sight: f32,
    pub xp: u32,
    /// Attacks in the order they are used, over and over. Predictable on purpose.
    pub pattern: &'static [Shape],
}

impl Foe {
    pub fn stats(self) -> FoeStats {
        use Shape::*;
        match self {
            Foe::Boar => FoeStats {
                name: "Boar",
                health: 30.0,
                damage: 14.0,
                speed: 3.0,
                size: 0.6,
                sight: 8.0,
                xp: 14,
                pattern: &[Rush],
            },
            Foe::Spitter => FoeStats {
                name: "Spitter",
                health: 22.0,
                damage: 11.0,
                speed: 1.6,
                size: 0.5,
                sight: 10.0,
                xp: 14,
                pattern: &[Bolt],
            },
            Foe::Mauler => FoeStats {
                name: "Mauler",
                health: 75.0,
                damage: 22.0,
                speed: 2.1,
                size: 0.9,
                sight: 8.0,
                xp: 30,
                pattern: &[Slam],
            },
            Foe::Warden => FoeStats {
                name: "The Warden",
                health: 380.0,
                damage: 24.0,
                speed: 2.6,
                size: 1.5,
                sight: 10.0,
                xp: 160,
                pattern: &[Rush, Slam, Bolt, Slam, Rush, Bolt],
            },
        }
    }

    pub fn slam_radius(self) -> f32 {
        if self == Foe::Warden { SLAM_RADIUS + 1.0 } else { SLAM_RADIUS }
    }

    /// The ground one of its attacks covers.
    pub fn zone(self, shape: Shape) -> Zone {
        match shape {
            Shape::Rush => {
                Zone { long: RUSH_SPEED * RUSH_TIME, reach: self.stats().size + BODY + 0.15 }
            }
            Shape::Bolt => Zone { long: 7.5, reach: BOLT_RADIUS + BODY },
            Shape::Slam => Zone { long: 0.0, reach: self.slam_radius() + BODY },
        }
    }

    /// Which way its bolts fly, turned from where it looks.
    pub fn spread(self) -> &'static [f32] {
        if self == Foe::Warden { &[-0.35, 0.0, 0.35] } else { &[0.0] }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Mood {
    Idle,
    Chase,
    /// Showing what is about to happen. `t` counts up to `Enemy::windup()`.
    Windup {
        shape: Shape,
        t: f32,
    },
    /// Only a rush lasts; bolts and slams land at the end of the windup.
    Rushing {
        t: f32,
        landed: bool,
        /// Healers it already ran into.
        grazed: [bool; 2],
    },
    Recover {
        t: f32,
    },
    Staggered {
        t: f32,
    },
}

pub const RUSH_TIME: f32 = 0.5;
pub const RUSH_SPEED: f32 = 12.0;

#[derive(Clone, Debug)]
pub struct Enemy {
    pub id: u32,
    pub foe: Foe,
    pub at: V2,
    pub home: V2,
    pub facing: V2,
    pub health: f32,
    pub max_health: f32,
    pub mood: Mood,
    pub step: usize,
    /// Leftover push from being hit.
    pub push: V2,
}

impl Enemy {
    pub fn next_shape(&self) -> Shape {
        let p = self.foe.stats().pattern;
        p[self.step % p.len()]
    }

    /// The Warden speeds up once at half health.
    pub fn enraged(&self) -> bool {
        self.foe == Foe::Warden && self.health < self.max_health * 0.5
    }

    pub fn windup(&self, shape: Shape) -> f32 {
        let t = match shape {
            Shape::Rush => 0.75,
            Shape::Bolt => 0.65,
            Shape::Slam => 0.95,
        };
        if self.enraged() { t * 0.8 } else { t }
    }

    /// Distance at which this enemy starts its next attack.
    pub fn reach(&self) -> f32 {
        match self.next_shape() {
            Shape::Rush => 5.0,
            Shape::Bolt => 7.5,
            Shape::Slam => self.foe.slam_radius() * 0.75,
        }
    }

    pub fn in_fight(&self) -> bool {
        self.mood != Mood::Idle
    }
}
