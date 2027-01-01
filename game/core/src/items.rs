//! Items carry one power number and at most one trait. Few stats, each of
//! which changes how you play.

use crate::math::Rng;
use serde::{Deserialize, Serialize};

pub const BAG_SIZE: usize = 24;
/// The weapon a character sets out with. Everything found later has a higher number.
pub const FIRST: u32 = 0;
/// Scrap of one rarity needed to forge an item of that rarity.
pub const FORGE_COST: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Rarity {
    Common,
    Uncommon,
    Rare,
    Epic,
}
pub const RARITIES: [Rarity; 4] = [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Blade,
    Greatsword,
    Bow,
    Armor,
    Charm,
}
pub const KINDS: [Kind; 5] = [Kind::Blade, Kind::Greatsword, Kind::Bow, Kind::Armor, Kind::Charm];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Weapon,
    Armor,
    Charm,
}

impl Kind {
    pub fn slot(self) -> Slot {
        match self {
            Kind::Armor => Slot::Armor,
            Kind::Charm => Slot::Charm,
            _ => Slot::Weapon,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Kind::Blade => "Blade and shield",
            Kind::Greatsword => "Greatsword",
            Kind::Bow => "Bow",
            Kind::Armor => "Armour",
            Kind::Charm => "Charm",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Trait {
    LongMemory,
    SlipEcho,
    FirstBlood,
    Finisher,
    Feast,
    Magnet,
    SecondWind,
}
pub const TRAITS: [Trait; 7] = [
    Trait::LongMemory,
    Trait::SlipEcho,
    Trait::FirstBlood,
    Trait::Finisher,
    Trait::Feast,
    Trait::Magnet,
    Trait::SecondWind,
];

impl Trait {
    pub fn name(self) -> &'static str {
        match self {
            Trait::LongMemory => "Long memory",
            Trait::SlipEcho => "Slipstream",
            Trait::FirstBlood => "First strike",
            Trait::Finisher => "No mercy",
            Trait::Feast => "Feast",
            Trait::Magnet => "Magnet",
            Trait::SecondWind => "Second wind",
        }
    }
    pub fn text(self) -> &'static str {
        match self {
            Trait::LongMemory => "Echoes never fade.",
            Trait::SlipEcho => "Dodging through an attack stores its echo too.",
            Trait::FirstBlood => "Your first hit on an unhurt enemy deals double.",
            Trait::Finisher => "The weaker the enemy, the harder you hit, up to 40%.",
            Trait::Feast => "Food also refills your stamina and heals half again.",
            Trait::Magnet => "Loot flies to you from far away.",
            Trait::SecondWind => "A parry gives back 35 stamina.",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Item {
    pub id: u32,
    pub kind: Kind,
    pub rarity: Rarity,
    pub power: u32,
    pub special: Option<Trait>,
    /// Below common: found, not made, and worn out.
    #[serde(default)]
    pub junk: bool,
}

impl Item {
    pub fn make(id: u32, kind: Kind, rarity: Rarity, level: u32, rng: &mut Rng) -> Item {
        let base = match kind {
            Kind::Blade => 8.0,
            Kind::Greatsword => 13.0,
            Kind::Bow => 7.0,
            Kind::Armor => 6.0,
            Kind::Charm => 3.0,
        };
        let tier = 1.0 + 0.25 * rarity as u32 as f32;
        // A tiny spread only: an item is worth about what it looks like.
        let spread = 0.95 + 0.1 * rng.unit();
        let power = (base * tier * (1.0 + 0.08 * (level - 1) as f32) * spread).round() as u32;
        let special = (rarity >= Rarity::Uncommon).then(|| *rng.pick(&TRAITS));
        Item { id, kind, rarity, power: power.max(1), special, junk: false }
    }

    pub fn name(&self) -> String {
        match self.special {
            Some(t) => format!("{} of {}", self.kind.name(), t.name().to_lowercase()),
            None if self.junk => format!("Junk {}", self.kind.name().to_lowercase()),
            None => format!("Plain {}", self.kind.name().to_lowercase()),
        }
    }
}

/// Salvaging gives scrap of the item's rarity, and now and then a better one.
pub fn salvage(rarity: Rarity, rng: &mut Rng) -> Rarity {
    let roll = rng.unit();
    let up = if roll < 0.02 {
        2
    } else if roll < 0.14 {
        1
    } else {
        0
    };
    RARITIES[(rarity as usize + up).min(RARITIES.len() - 1)]
}
