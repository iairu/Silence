use crate::combat::{BOLT_RADIUS, SLAM_RADIUS, Shape, Zone};
use crate::math::V2;
use crate::player::Move;
use crate::world::BODY;

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum Foe {
    Boar,
    Spitter,
    Mauler,
    Warden,
    /// Crows that work in pairs, one in front and one from the side, and steal meals.
    Crow,
    /// Looks like a scarecrow. Blind: it slams whatever made a sound.
    Listener,
    /// Gives back the last kind of blow that hit it.
    Nodder,
    /// Fence posts on legs, three in a row. In line they share every blow.
    Even,
    /// White dust that hides in a cloud of itself. Only a hard blow clears it.
    Flourling,
    /// An old apple cart, and the bees that live in it. See `swarm.rs`.
    Cart,
    Bees,
    /// Lays a coin at your feet. Whoever takes it is followed, and hit harder.
    Giftbearer,
    /// Never starts. It learns any move it has seen three times.
    Notekeeper,
    /// The last stook, its halves and its quarters. See `stook.rs`.
    Stook,
    Shock,
    Sheaf,
    /// The farther away, the taller. See `night.rs`.
    LongShadow,
    /// Knows how you fight. See `hunter.rs`.
    Nadir,
    /// An empty coat. It only does anything once nobody looks. See `tower.rs`.
    Later,
    /// Folded cloth with open arms. It comes faster to whoever is worse off, and holds them.
    ThereThere,
}

/// What became of a Giftbearer's coin.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gift {
    Kept,
    Laid,
    Taken,
    Refused,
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
            Foe::Crow => FoeStats {
                name: "Crow",
                health: 14.0,
                damage: 7.0,
                speed: 4.2,
                size: 0.4,
                sight: 8.0,
                xp: 9,
                pattern: &[Rush],
            },
            Foe::Listener => FoeStats {
                name: "Listener",
                health: 80.0,
                damage: 22.0,
                speed: 4.5,
                size: 0.6,
                sight: 2.0,
                xp: 30,
                pattern: &[Slam],
            },
            Foe::Nodder => FoeStats {
                name: "Nodder",
                health: 70.0,
                damage: 13.0,
                speed: 3.4,
                size: 0.7,
                sight: 7.0,
                xp: 32,
                pattern: &[Rush, Slam, Bolt],
            },
            Foe::Even => FoeStats {
                name: "Even",
                health: 30.0,
                damage: 10.0,
                speed: 3.6,
                size: 0.4,
                sight: 7.0,
                xp: 11,
                pattern: &[Rush],
            },
            Foe::Flourling => FoeStats {
                name: "Flourling",
                health: 25.0,
                damage: 12.0,
                speed: 3.0,
                size: 0.5,
                sight: 7.0,
                xp: 16,
                pattern: &[Rush],
            },
            Foe::Cart => FoeStats {
                name: "Cartbees",
                health: 40.0,
                damage: 0.0,
                speed: 0.0,
                size: 0.9,
                sight: 0.0,
                xp: 24,
                pattern: &[Rush],
            },
            Foe::Bees => FoeStats {
                name: "Cartbees",
                health: 999.0,
                damage: 8.0,
                speed: 5.5,
                size: 0.4,
                sight: 8.0,
                xp: 0,
                pattern: &[Rush],
            },
            Foe::Giftbearer => FoeStats {
                name: "Giftbearer",
                health: 35.0,
                damage: 12.0,
                speed: 2.8,
                size: 0.6,
                sight: 6.0,
                xp: 20,
                pattern: &[Slam],
            },
            Foe::Notekeeper => FoeStats {
                name: "Notekeeper",
                health: 60.0,
                damage: 12.0,
                speed: 3.2,
                size: 0.5,
                sight: 7.0,
                xp: 30,
                pattern: &[Bolt, Bolt, Rush],
            },
            Foe::Stook => FoeStats {
                name: "The last stook",
                health: 340.0,
                damage: 24.0,
                speed: 2.3,
                size: 1.3,
                sight: 10.0,
                xp: 0,
                pattern: &[Slam, Rush, Slam, Slam],
            },
            Foe::Shock => FoeStats {
                name: "The last stook",
                health: 140.0,
                damage: 16.0,
                speed: 3.2,
                size: 0.85,
                sight: 10.0,
                xp: 0,
                pattern: &[Slam, Rush],
            },
            Foe::Sheaf => FoeStats {
                name: "The last stook",
                health: 55.0,
                damage: 10.0,
                speed: 4.4,
                size: 0.45,
                sight: 10.0,
                xp: 0,
                pattern: &[Rush],
            },
            Foe::LongShadow => FoeStats {
                name: "Long shadow",
                health: 75.0,
                damage: 11.0,
                speed: 2.9,
                size: 0.5,
                sight: 90.0,
                xp: 30,
                pattern: &[Slam, Rush],
            },
            Foe::Later => FoeStats {
                name: "Later",
                health: 34.0,
                damage: 11.0,
                speed: 5.2,
                size: 0.42,
                sight: 0.0,
                xp: 9,
                pattern: &[Slam],
            },
            Foe::ThereThere => FoeStats {
                name: "There-there",
                health: 70.0,
                damage: 6.0,
                speed: 1.7,
                size: 0.55,
                sight: 11.0,
                xp: 24,
                pattern: &[Slam],
            },
            Foe::Nadir => FoeStats {
                name: "Nadir",
                health: 300.0,
                damage: 15.0,
                speed: 3.8,
                size: 0.45,
                sight: 60.0,
                xp: 120,
                pattern: &[Rush, Slam, Bolt, Slam],
            },
        }
    }

    /// Too big for anybody to push, throw or stun, or too quick for it. Only a parry stops these.
    pub fn heavy(self) -> bool {
        matches!(self, Foe::Warden | Foe::Stook | Foe::Nadir)
    }

    pub fn slam_radius(self) -> f32 {
        match self {
            Foe::Warden => SLAM_RADIUS + 1.0,
            Foe::Stook => SLAM_RADIUS + 0.7,
            Foe::Later | Foe::ThereThere => SLAM_RADIUS - 0.5,
            _ => SLAM_RADIUS,
        }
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

    /// The same for the leader of a dangerous road.
    pub fn zone_as(self, shape: Shape, leads: bool) -> Zone {
        let zone = self.zone(shape);
        if !leads || shape == Shape::Bolt {
            return zone;
        }
        Zone { reach: zone.reach * LEADER_SIZE, ..zone }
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
    /// Flying off. At 0 it is gone until the player rests.
    Flee {
        t: f32,
    },
}

/// The group of whoever leads the others on a dangerous road, and how much larger it is.
pub const LEADER: u8 = 99;
pub const LEADER_SIZE: f32 = 1.5;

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
    /// Seconds until it wants to attack again. A listener forgets a sound by it.
    pub wait: f32,
    /// Where a listener heard something.
    pub spot: Option<V2>,
    /// What a nodder was hit with last.
    pub learned: Option<Shape>,
    /// Carries a stolen meal.
    pub loot: bool,
    /// An Even out of line.
    pub loose: bool,
    /// A Flourling inside its cloud.
    pub veiled: bool,
    /// Seconds in which it flies, and takes others down.
    pub thrown: f32,
    /// Seconds in which a burr slows it down.
    pub stuck: f32,
    /// How fast it moved in the last step.
    pub pace: f32,
    /// How long a piece of the stook has stood beside another, and whether it grew back once.
    pub knit: f32,
    pub sewn: bool,
    /// Whom bees are after.
    pub prey: Option<u32>,
    pub gift: Gift,
    /// Its group on a dangerous road, or 0. Groups come one after another.
    pub pack: u8,
    /// How often a Notekeeper was hit with each move.
    pub notes: Vec<(Move, u8)>,
    /// How many times its own height a shadow is now.
    pub long: f32,
    /// What a law has done to it.
    pub bound: crate::laws::Bound,
}

impl Enemy {
    pub fn new(id: u32, foe: Foe, at: V2, health: f32) -> Enemy {
        let health = foe.stats().health * health;
        Enemy {
            id,
            foe,
            at,
            home: at,
            facing: V2 { x: 0.0, y: 1.0 },
            health,
            max_health: health,
            mood: Mood::Idle,
            step: 0,
            push: V2::default(),
            wait: 0.0,
            spot: None,
            learned: None,
            loot: false,
            loose: false,
            veiled: false,
            thrown: 0.0,
            stuck: 0.0,
            pace: 0.0,
            knit: 0.0,
            sewn: false,
            prey: None,
            gift: Gift::Kept,
            pack: 0,
            notes: vec![],
            long: 1.0,
            bound: Default::default(),
        }
    }

    /// The same on a dangerous road, in its group. The leader is far stronger.
    pub fn of_pack(mut self, pack: u8) -> Enemy {
        self.pack = pack;
        if self.leads() {
            self.max_health = self.max_health.max(50.0) * 4.5;
            self.health = self.max_health;
        }
        self
    }

    pub fn leads(&self) -> bool {
        self.pack == LEADER
    }

    /// Half of its width.
    pub fn size(&self) -> f32 {
        self.foe.stats().size * if self.leads() { LEADER_SIZE } else { 1.0 }
    }

    /// The ground one of its attacks covers.
    pub fn zone(&self, shape: Shape) -> Zone {
        self.foe.zone_as(shape, self.leads())
    }

    pub fn damage(&self) -> f32 {
        (0.6 + 0.4 * self.long)
            * self.foe.stats().damage.max(if self.leads() { 16.0 } else { 0.0 })
            * if self.leads() { 1.25 } else { 1.0 }
    }

    pub fn next_shape(&self) -> Shape {
        if let Some(shape) = self.learned {
            return shape;
        }
        let p = self.foe.stats().pattern;
        // A leader knows one attack more than its kind.
        if self.leads() && self.step % 3 == 2 {
            return if p[0] == Shape::Slam { Shape::Rush } else { Shape::Slam };
        }
        p[self.step % p.len()]
    }

    /// The big ones speed up once at half health.
    pub fn enraged(&self) -> bool {
        self.foe.heavy() && self.health < self.max_health * 0.5
    }

    pub fn windup(&self, shape: Shape) -> f32 {
        let t = match shape {
            Shape::Rush => 0.75,
            Shape::Bolt => 0.65,
            Shape::Slam => 0.95,
        };
        match self.foe {
            // Every fourth one hangs in the air for longer.
            Foe::Stook if self.step % 4 == 3 => t * 1.5,
            Foe::Warden | Foe::Stook if self.enraged() => t * 0.8,
            Foe::Sheaf => t * 0.75,
            // Three quick blows, of which only the first takes its time.
            Foe::Nodder if shape == Shape::Rush && !self.step.is_multiple_of(3) => t * 0.6,
            _ => t,
        }
    }

    /// Distance at which this enemy starts its next attack.
    pub fn reach(&self) -> f32 {
        match self.next_shape() {
            Shape::Rush => 5.0,
            Shape::Bolt => 7.5,
            Shape::Slam => self.foe.slam_radius() * 0.75,
        }
    }

    /// How far away it waits for its turn.
    pub fn ring(&self) -> f32 {
        match self.foe {
            Foe::Crow => 3.4,
            Foe::Nodder => 2.6,
            Foe::Spitter | Foe::Notekeeper => 6.0,
            Foe::Even => 3.4,
            _ => 4.6,
        }
    }

    /// What follows a charge that hit nothing hard.
    pub fn after_rush(&self) -> Mood {
        // An angry boar turns round and comes straight back.
        let angry = self.foe == Foe::Boar && self.health < self.max_health * 0.5;
        let again = self.foe == Foe::Nodder && !self.step.is_multiple_of(3);
        // Out of its cloud, it needs a while to make a new one.
        let bare = self.foe == Foe::Flourling;
        Mood::Recover {
            t: if angry || again {
                0.2
            } else if bare {
                1.6
            } else {
                0.9
            },
        }
    }

    /// Whether it has to be beaten before the fight on a road is over. Some never begin one.
    pub fn opposes(&self) -> bool {
        match self.foe {
            Foe::Cart | Foe::Nadir => false,
            _ if self.pack > 0 => true,
            // Bees calm down when one stands still.
            Foe::Bees | Foe::Giftbearer | Foe::Notekeeper | Foe::Stook | Foe::Later => {
                self.in_fight()
            }
            _ => true,
        }
    }

    pub fn in_fight(&self) -> bool {
        self.mood != Mood::Idle
    }
}
