use crate::combat::{Moves, Shape, moves};
use crate::fish::Caught;
use crate::items::{FIRST, Item, Rarity, Slot, Trait};
use crate::laws::{Bound, Must, Whoever};
use crate::math::{V2, v2};
use crate::past::{Past, Story};
use crate::seeds::Seed;
use crate::who::Who;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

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
    /// Abilities somebody taught, before their level.
    #[serde(default)]
    pub taught: Vec<usize>,
    /// Seeds in the bag, which of them comes to hand, and what was eaten before the last sleep.
    #[serde(default)]
    pub seeds: BTreeMap<Seed, u32>,
    #[serde(default)]
    pub hand: Option<Seed>,
    #[serde(default)]
    pub supper: Option<Seed>,
    /// Small things people gave away.
    #[serde(default)]
    pub pockets: Vec<String>,
    /// For fishing, held instead of the weapon.
    #[serde(default)]
    pub tool: Option<Item>,
    /// What is in the basket, and how often something came out of the water.
    #[serde(default)]
    pub catch: Vec<Caught>,
    #[serde(default)]
    pub fished: u32,
    /// Two slips put together, ready to be nailed up.
    #[serde(default)]
    pub law: Option<(Whoever, Must)>,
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
            weapon: Item {
                id: FIRST,
                kind,
                rarity: Rarity::Common,
                power,
                special: None,
                junk: false,
                past: None,
            },
            armor: None,
            charm: None,
            scrap: [0; 4],
            meals: 3,
            taught: vec![],
            seeds: BTreeMap::new(),
            hand: None,
            supper: None,
            pockets: vec![],
            tool: None,
            catch: vec![],
            fished: 0,
            law: None,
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
        if self.weapon.past.as_ref().is_some_and(|p| p.story == Story::Cut && p.told()) {
            m.light_time *= 0.85;
            (m.light_reach, m.heavy_reach) = (m.light_reach * 0.88, m.heavy_reach * 0.88);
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
        100.0 + 2.0 * (self.level - 1) as f32 + hardy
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
            Slot::Tool => self.tool.replace(new),
        };
        self.bag.extend(old.map(|mut i| {
            i.past.iter_mut().for_each(Past::put_away);
            i
        }));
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
        /// Which blow of the chain: 0, 1, or 2, which hits all around.
        blow: u8,
    },
    /// Cutting through in a straight line, after a dodge or while running.
    Dash {
        t: f32,
        dir: V2,
        run: bool,
    },
    /// On to the next enemy after one has fallen.
    Follow {
        t: f32,
        foe: u32,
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

/// What kind of blow it is. Variety makes flow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Move {
    Chain,
    Round,
    Charged,
    Dash,
    Run,
    Echo,
    Ability(usize),
}

#[derive(Clone, Copy, Debug)]
pub struct Echo {
    pub shape: Shape,
    pub left: f32,
}

/// How long a landed blow carries the player.
pub const PACE: f32 = 0.6;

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
    /// The next blow of the chain, and how long it can still go on.
    pub chain: u8,
    pub chain_left: f32,
    /// Attack was pressed during the move that plays now.
    pub queued: bool,
    /// Seconds in which an attack still counts as coming out of a dodge, or a kill.
    pub after_dodge: f32,
    pub after_kill: f32,
    /// Who the dash has hit.
    pub cut: Vec<u32>,
    /// Steps of flow, what built the last one, and how long it holds.
    pub flow: u8,
    pub flow_left: f32,
    pub now: Move,
    pub last: Option<Move>,
    /// Blows landed in a row. It ends with the flow.
    pub combo: u32,
    /// The next blow comes this much quicker, and how many of them still burn.
    pub haste: f32,
    pub hot: u8,
    /// Blows landed since the last third one.
    pub tally: u32,
    /// What a law has done to the player.
    pub bound: Bound,
    /// Leftover push from one's own kick.
    pub push: V2,
    /// Seconds of quicker movement after a landed blow. It starts with a tiny drag.
    pub pace: f32,
    /// The blow that plays now counts double.
    pub finisher: bool,
    /// How long the third blow has been held back.
    pub late: f32,
    pub echoes: Vec<Echo>,
    pub primed: f32,
    pub parry_rest: f32,
    pub healing: f32,
    /// Counts down after the last contact with an enemy.
    pub fight: f32,
    /// Fallen, and walking the meadow unseen until someone or the fire helps.
    pub spirit: bool,
    /// Seconds since falling on a road.
    pub gone: f32,
    /// Seconds until each ability is ready again.
    pub rests: [f32; crate::abilities::COUNT],
    /// Seconds in which the next blow is parried by itself.
    pub ward: f32,
    /// Seconds under water.
    pub sunk: f32,
    /// Seconds since the feet left the ground, or 0 on it.
    pub air: f32,
    /// Seconds left in a net.
    pub netted: f32,
    /// The notebook has already learned something in this fight.
    pub wrote: bool,
}

impl Body {
    /// How high the feet are in a jump.
    pub fn high(&self) -> f32 {
        let k = self.air / crate::combat::JUMP_TIME;
        crate::combat::JUMP_HIGH * 4.0 * k * (1.0 - k)
    }

    /// A blow never stops the player: it slows them a little, then speeds them up.
    pub fn tempo(&self) -> f32 {
        match self.pace {
            p if p > PACE - 0.07 => 0.7,
            p if p > 0.0 => 1.0 + 0.3 * p / PACE,
            _ => 1.0,
        }
    }

    pub fn new(at: V2, health: f32) -> Body {
        Body {
            at,
            facing: v2(0.0, 1.0),
            moving: 0.0,
            health,
            stamina: 100.0,
            stamina_rest: 0.0,
            act: Act::Free,
            chain: 0,
            chain_left: 0.0,
            queued: false,
            after_dodge: 0.0,
            after_kill: 0.0,
            cut: vec![],
            flow: 0,
            flow_left: 0.0,
            now: Move::Chain,
            last: None,
            combo: 0,
            tally: 0,
            bound: Bound::default(),
            netted: 0.0,
            wrote: false,
            haste: 1.0,
            hot: 0,
            push: V2::default(),
            pace: 0.0,
            finisher: false,
            late: 0.0,
            echoes: vec![],
            primed: 0.0,
            parry_rest: 0.0,
            healing: 0.0,
            fight: 0.0,
            spirit: false,
            gone: 0.0,
            rests: [0.0; crate::abilities::COUNT],
            ward: 0.0,
            sunk: 0.0,
            air: 0.0,
        }
    }
}
