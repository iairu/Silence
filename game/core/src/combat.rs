//! Attacks, parries and echoes.
//!
//! The rule the fighting is built on: a parry stores an *echo* of the attack
//! you parried, and your next full heavy attack lets every stored echo out in
//! the shape of the attack it came from. Which enemies you parry, and in what
//! order, decides what your heavy attack does.

use crate::math::V2;
use serde::{Deserialize, Serialize};

/// The three shapes an enemy attack can have. Each one is also an echo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Shape {
    /// A charge in a straight line. Its echo is a piercing wave.
    Rush,
    /// A thrown bolt. Its echo is three bolts that seek enemies.
    Bolt,
    /// A blow on the ground around the attacker. Its echo is a shockwave.
    Slam,
}

impl Shape {
    pub fn name(self) -> &'static str {
        match self {
            Shape::Rush => "Wave",
            Shape::Bolt => "Seekers",
            Shape::Slam => "Shockwave",
        }
    }
}

/// Seconds an echo is held before it fades.
pub const ECHO_LIFE: f32 = 10.0;
/// Seconds after a parry in which the next attack is a full heavy at once.
pub const PRIMED: f32 = 2.0;
/// Seconds between two raises of the guard that both count as parries.
pub const PARRY_REST: f32 = 0.45;
/// Different moves in a row until the next charged blow counts double.
pub const FLOW: u8 = 4;
/// Blows in a row that the whole picture feels.
pub const MILESTONES: [u32; 4] = [10, 25, 50, 100];
pub const DODGE_TIME: f32 = 0.38;
/// Part of the dodge, from its start, in which nothing can hit you.
pub const DODGE_SAFE: f32 = 0.28;
pub const SLAM_RADIUS: f32 = 3.0;
pub const BOLT_RADIUS: f32 = 0.28;
pub const ECHO_SLAM_RADIUS: f32 = 4.2;

/// How much of an enemy attack is felt `off` the way from its middle to its
/// edge: all of it at 0, nothing at 1. The picture fades by the same curve, so
/// what the player sees is exactly what they get.
pub fn strength(off: f32) -> f32 {
    (1.0 - off * off).max(0.0)
}

/// The ground an enemy attack covers: everything within `reach` of a line that
/// starts at the enemy and runs `long` ahead. Measured to the player's middle.
#[derive(Clone, Copy, Debug)]
pub struct Zone {
    pub long: f32,
    pub reach: f32,
}

impl Zone {
    /// How far `target` is on the way from the middle of the zone to its edge.
    pub fn off(self, from: V2, facing: V2, target: V2) -> f32 {
        let to = target - from;
        let along = to.dot(facing).clamp(0.0, self.long);
        to.dist(facing * along) / self.reach
    }
}

/// Something flying through the air.
#[derive(Clone, Debug)]
pub struct Shot {
    pub id: u32,
    pub at: V2,
    pub vel: V2,
    pub radius: f32,
    pub damage: f32,
    pub left: f32,
    pub friendly: bool,
    pub pierce: bool,
    pub seek: bool,
    /// How many more enemies it jumps to.
    pub bounces: u8,
    /// `None` for a plain arrow.
    pub shape: Option<Shape>,
    pub already_hit: Vec<u32>,
}

/// How a weapon behaves, apart from its power.
pub struct Moves {
    pub light_time: f32,
    pub light_reach: f32,
    pub light_mult: f32,
    pub heavy_reach: f32,
    pub heavy_mult: f32,
    pub charge_time: f32,
    /// Half the opening angle of a swing, in radians.
    pub arc: f32,
    pub ranged: bool,
    /// Can hold the guard up to block, not only parry.
    pub blocks: bool,
}

use crate::items::Kind;

pub fn moves(kind: Kind) -> Moves {
    match kind {
        Kind::Greatsword => Moves {
            light_time: 0.44,
            light_reach: 2.6,
            light_mult: 1.0,
            heavy_reach: 3.3,
            heavy_mult: 2.8,
            charge_time: 0.9,
            arc: 1.2,
            ranged: false,
            blocks: false,
        },
        Kind::Bow => Moves {
            light_time: 0.36,
            light_reach: 11.0,
            light_mult: 1.0,
            heavy_reach: 15.0,
            heavy_mult: 2.4,
            charge_time: 0.7,
            arc: 0.0,
            ranged: true,
            blocks: false,
        },
        _ => Moves {
            light_time: 0.28,
            light_reach: 2.0,
            light_mult: 1.0,
            heavy_reach: 2.5,
            heavy_mult: 2.2,
            charge_time: 0.65,
            arc: 1.0,
            ranged: false,
            blocks: true,
        },
    }
}

/// Whether `target` (with its own size) is inside a swing.
pub fn in_arc(from: V2, facing: V2, reach: f32, arc: f32, target: V2, size: f32) -> bool {
    let to = target - from;
    let d = to.len();
    d <= reach + size && (d < size + 0.3 || to.norm().dot(facing) >= arc.cos())
}
