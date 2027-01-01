use crate::combat::{Moves, Shape, moves};
use crate::items::{FIRST, Item, Rarity, Slot, Trait};
use crate::math::{V2, v2};
use crate::who::Who;
use serde::{Deserialize, Serialize};

/// What the player keeps between visits.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Hero {
    /// Who the player chose to be.
    #[serde(default)]
    pub who: Who,
    pub level: u32,
    pub xp: u32,
    pub known: Vec<String>,
    pub bag: Vec<Item>,
    pub weapon: Item,
    pub armor: Option<Item>,
    pub charm: Option<Item>,
    /// Scrap by rarity, commonest first.
    pub scrap: [u32; 4],
    pub meals: u32,
}

impl Hero {
    pub fn new(who: Who) -> Hero {
        let (_, kind, power) = who.carries();
        Hero {
            who,
            level: 1,
            xp: 0,
            known: vec![],
            bag: vec![],
            weapon: Item { id: FIRST, kind, rarity: Rarity::Common, power, special: None },
            armor: None,
            charm: None,
            scrap: [0; 4],
            meals: 3,
        }
    }

    pub fn xp_needed(&self) -> u32 {
        30 + 25 * self.level
    }
    pub fn points_left(&self) -> u32 {
        (self.level - 1).saturating_sub(self.known.len() as u32)
    }
    pub fn knows(&self, skill: &str) -> bool {
        self.known.iter().any(|k| k == skill)
    }
    pub fn has(&self, t: Trait) -> bool {
        self.worn().any(|i| i.special == Some(t))
    }
    pub fn worn(&self) -> impl Iterator<Item = &Item> {
        std::iter::once(&self.weapon).chain(&self.armor).chain(&self.charm)
    }
    pub fn moves(&self) -> Moves {
        let mut m = moves(self.weapon.kind);
        if self.knows("quick_draw") {
            m.charge_time *= 0.75;
        }
        m
    }
    /// Damage of a plain light attack.
    pub fn strength(&self) -> f32 {
        let charm = self.charm.as_ref().map_or(0, |c| c.power);
        (self.weapon.power + charm) as f32 * (1.0 + 0.04 * (self.level - 1) as f32)
    }
    /// Share of incoming damage that gets through the armour.
    pub fn softness(&self) -> f32 {
        let armor = self.armor.as_ref().map_or(0, |a| a.power) as f32;
        100.0 / (100.0 + 4.0 * armor)
    }
    pub fn max_health(&self) -> f32 {
        let hardy = if self.knows("hardy") { 25.0 } else { 0.0 };
        100.0 + 4.0 * (self.level - 1) as f32 + hardy
    }
    pub fn max_meals(&self) -> u32 {
        if self.knows("forager") { 5 } else { 3 }
    }
    pub fn max_echoes(&self) -> usize {
        if self.knows("third_echo") { 3 } else { 2 }
    }
    /// Puts on item `id` from the bag; what was worn goes back in the bag.
    pub fn equip(&mut self, id: u32) -> bool {
        let Some(i) = self.bag.iter().position(|x| x.id == id) else {
            return false;
        };
        let new = self.bag.remove(i);
        let old = match new.kind.slot() {
            Slot::Weapon => Some(std::mem::replace(&mut self.weapon, new)),
            Slot::Armor => self.armor.replace(new),
            Slot::Charm => self.charm.replace(new),
        };
        self.bag.extend(old);
        true
    }
}

impl Default for Hero {
    fn default() -> Self {
        Hero::new(Who::default())
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Act {
    Free,
    Light {
        t: f32,
        landed: bool,
        wide: bool,
    },
    Charging {
        t: f32,
    },
    Heavy {
        t: f32,
        landed: bool,
    },
    Dodge {
        t: f32,
        dir: V2,
    },
    Guard {
        t: f32,
        parry: bool,
    },
    Hurt {
        t: f32,
    },
    Spin {
        t: f32,
    },
    /// Through the air, out of reach.
    Leap {
        t: f32,
        dir: V2,
    },
    Cast {
        t: f32,
    },
}

#[derive(Clone, Copy, Debug)]
pub struct Echo {
    pub shape: Shape,
    pub left: f32,
}

/// The player's body in the world, rebuilt on every visit.
#[derive(Clone, Debug)]
pub struct Body {
    pub at: V2,
    pub facing: V2,
    pub moving: f32,
    pub health: f32,
    pub stamina: f32,
    pub stamina_rest: f32,
    pub act: Act,
    pub combo: u8,
    pub echoes: Vec<Echo>,
    pub primed: f32,
    pub parry_rest: f32,
    pub healing: f32,
    /// Counts down after the last contact with an enemy.
    pub fight: f32,
    /// Fallen, and walking the meadow unseen until someone or the fire helps.
    pub spirit: bool,
    /// Seconds until each ability is ready again.
    pub rests: [f32; crate::abilities::COUNT],
    /// Seconds in which the next blow is parried by itself.
    pub ward: f32,
}

impl Body {
    pub fn new(at: V2, health: f32) -> Body {
        Body {
            at,
            facing: v2(0.0, 1.0),
            moving: 0.0,
            health,
            stamina: 100.0,
            stamina_rest: 0.0,
            act: Act::Free,
            combo: 0,
            echoes: vec![],
            primed: 0.0,
            parry_rest: 0.0,
            healing: 0.0,
            fight: 0.0,
            spirit: false,
            rests: [0.0; crate::abilities::COUNT],
            ward: 0.0,
        }
    }
}
