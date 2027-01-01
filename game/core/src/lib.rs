//! The rules of the game. No graphics, no browser, no clock: the same inputs
//! always give the same result, so every rule here can be tested on its own.

pub mod abilities;
pub mod combat;
pub mod enemy;
pub mod errands;
pub mod fish;
pub mod forks;
pub mod healer;
pub mod hunter;
pub mod items;
pub mod land;
pub mod laws;
pub mod leaving;
pub mod math;
pub mod night;
pub mod past;
pub mod player;
pub mod quest;
pub mod seeds;
pub mod skills;
pub mod stook;
pub mod swarm;
pub mod talk;
pub mod thirds;
pub mod tower;
pub mod tuning;
pub mod weapons;
pub mod who;
pub mod world;
pub mod yard;
pub mod zones;

pub use math::V2;
pub use world::{Command, Event, Input, Save, World};

/// The rules advance in fixed steps of this many seconds.
pub const STEP: f32 = 1.0 / 60.0;
