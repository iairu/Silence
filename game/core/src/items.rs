//! Items carry one power number and at most one trait. Few stats, each of
//! which changes how you play.

use crate::math::Rng;
use crate::past::Past;
use crate::weapons::weapon;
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
    /// Only ever found, and there is one of each.
    Legendary,
}
pub const RARITIES: [Rarity; 4] = [Rarity::Common, Rarity::Uncommon, Rarity::Rare, Rarity::Epic];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Kind {
    Blade,
    Greatsword,
    Bow,
    Armor,
    Charm,
    Staff,
    Chain,
    Hammer,
    Smith,
    Pot,
    Bell,
    Masks,
    Spear,
    Scythe,
    Knives,
    Sling,
    // For fishing. Nobody fights with these.
    Rod,
    Net,
    Pole,
    Basket,
    Bait,
}

/// Every kind of weapon, in the order of `data/weapons.json`.
pub const WEAPONS: [Kind; 14] = [
    Kind::Blade,
    Kind::Greatsword,
    Kind::Bow,
    Kind::Staff,
    Kind::Chain,
    Kind::Hammer,
    Kind::Smith,
    Kind::Pot,
    Kind::Bell,
    Kind::Masks,
    Kind::Spear,
    Kind::Scythe,
    Kind::Knives,
    Kind::Sling,
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Weapon,
    Armor,
    Charm,
    Tool,
}

impl Kind {
    /// Anything that can lie on the ground: a weapon three times out of five.
    pub fn any(rng: &mut Rng) -> Kind {
        match rng.unit() {
            r if r < 0.6 => *rng.pick(&WEAPONS),
            r if r < 0.8 => Kind::Armor,
            _ => Kind::Charm,
        }
    }
    pub fn fights(self) -> bool {
        WEAPONS.contains(&self)
    }

    /// Lent by somebody who fishes, and worth nothing but that.
    pub fn fishes(self) -> bool {
        matches!(self, Kind::Rod | Kind::Net | Kind::Pole | Kind::Basket | Kind::Bait)
    }

    pub fn slot(self) -> Slot {
        match self {
            Kind::Armor => Slot::Armor,
            Kind::Charm | Kind::Basket | Kind::Bait => Slot::Charm,
            Kind::Rod | Kind::Net | Kind::Pole => Slot::Tool,
            _ => Slot::Weapon,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            Kind::Armor => "Armour",
            Kind::Charm => "Charm",
            Kind::Rod => "Fishing rod",
            Kind::Net => "Hand net",
            Kind::Pole => "Long pole",
            Kind::Basket => "Fish basket",
            Kind::Bait => "Bait tin",
            _ => &weapon(self).name,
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
    /// Never found. Somebody hands it over.
    Notebook,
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
            Trait::Notebook => "Notebook",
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
            Trait::Notebook => {
                "Once in every fight, the blow that hits you becomes an echo for ten seconds."
            }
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
    /// Who had it before.
    #[serde(default)]
    pub past: Option<Past>,
}

impl Item {
    pub fn make(id: u32, kind: Kind, rarity: Rarity, level: u32, rng: &mut Rng) -> Item {
        let base = match kind {
            Kind::Armor => 6.0,
            Kind::Charm => 3.0,
            _ => weapon(kind).base,
        };
        let tier = 1.0 + 0.25 * rarity as u32 as f32;
        // A tiny spread only: an item is worth about what it looks like.
        let spread = 0.95 + 0.1 * rng.unit();
        let power = (base * tier * (1.0 + 0.08 * (level - 1) as f32) * spread).round() as u32;
        let special = (rarity >= Rarity::Uncommon).then(|| *rng.pick(&TRAITS));
        let past = Past::roll(rarity, false, rng).filter(|_| kind.fights());
        Item { id, kind, rarity, power: power.max(1), special, junk: false, past }
    }

    pub fn name(&self) -> String {
        if let Some(p) = self.past.as_ref().filter(|p| p.story.large()) {
            return p.story.name().into();
        }
        match self.special {
            Some(Trait::Notebook) => "Notebook".into(),
            Some(t) => format!("{} of {}", self.kind.name(), t.name().to_lowercase()),
            None if self.kind.fishes() => self.kind.name().into(),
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
