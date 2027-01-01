use crate::STEP;
use crate::abilities::{CAST_TIME, SPIN_TIME};
use crate::combat::*;
use crate::enemy::*;
use crate::healer::*;
use crate::items::*;
use crate::math::*;
use crate::player::*;
use crate::skills;
use crate::tuning::{NORMAL, Tuning};
use crate::who::Who;
use serde::{Deserialize, Serialize};

pub const HALF_W: f32 = 24.0;
pub const HALF_H: f32 = 18.0;
pub const CAMP: V2 = v2(-17.0, 4.0);
pub const POND: (V2, f32) = (v2(4.0, 8.5), 5.0);
pub const BODY: f32 = 0.4;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Prop {
    Tree,
    Rock,
}

/// Things that stand in the way: what, where, how big. Few on purpose, so
/// that enemies always read clearly against the ground.
pub const PROPS: [(Prop, V2, f32); 16] = [
    (Prop::Tree, v2(-21.0, -2.0), 0.7),
    (Prop::Tree, v2(-19.0, 10.5), 0.8),
    (Prop::Tree, v2(-13.5, 13.5), 0.7),
    (Prop::Rock, v2(-12.0, -1.5), 0.8),
    (Prop::Tree, v2(-14.5, -11.0), 0.9),
    (Prop::Rock, v2(-6.5, -13.5), 1.0),
    (Prop::Tree, v2(-5.5, 13.5), 0.7),
    (Prop::Rock, v2(-2.5, 1.0), 0.7),
    (Prop::Tree, v2(1.5, -8.5), 0.8),
    (Prop::Rock, v2(5.0, -14.5), 1.0),
    (Prop::Tree, v2(11.5, 13.5), 0.9),
    (Prop::Rock, v2(12.5, 4.0), 0.8),
    (Prop::Tree, v2(20.5, 5.0), 0.8),
    (Prop::Rock, v2(9.0, -4.0), 0.9),
    (Prop::Rock, v2(21.5, -4.5), 1.0),
    (Prop::Tree, v2(21.5, 14.0), 0.8),
];

const FOES: [(Foe, V2); 10] = [
    (Foe::Boar, v2(-5.5, 3.5)),
    (Foe::Boar, v2(-8.0, -6.0)),
    (Foe::Spitter, v2(-4.0, 9.5)),
    (Foe::Spitter, v2(-3.0, -5.5)),
    (Foe::Mauler, v2(-13.5, -7.0)),
    (Foe::Boar, v2(4.0, -2.0)),
    (Foe::Mauler, v2(15.5, 9.0)),
    (Foe::Spitter, v2(17.5, 6.5)),
    (Foe::Boar, v2(10.0, 1.0)),
    (Foe::Warden, v2(15.0, -10.5)),
];

/// Seconds before a finished game can be started again, so that nobody skips
/// past the end by accident.
const OVER_WAIT: f32 = 1.5;

const CHESTS: [(V2, Kind, Rarity); 2] = [
    (v2(-16.5, -8.0), Kind::Greatsword, Rarity::Uncommon),
    (v2(18.5, 10.5), Kind::Bow, Rarity::Uncommon),
];

/// What the player wants to do during one step.
#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub mv: V2,
    /// Where to aim. Without it, attacks turn to the nearest enemy.
    pub aim: Option<V2>,
    pub attack: bool,
    pub guard: bool,
    pub sprint: bool,
    /// True only on the step the button went down.
    pub dodge: bool,
    pub interact: bool,
    pub eat: bool,
    /// Which ability button went down on this step.
    pub ability: Option<usize>,
}

/// Choices made in the menus.
#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum Command {
    Equip {
        id: u32,
    },
    Salvage {
        id: u32,
    },
    Forge {
        rarity: usize,
        kind: usize,
    },
    Learn {
        skill: String,
    },
    ForgetAll,
    /// Saves, as every other choice does too, and changes nothing.
    Save,
    /// A new journey from the very beginning.
    Begin {
        who: Who,
    },
}

/// Something that happened, for the picture, the sound and the messages.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Swing {
        heavy: bool,
    },
    Hit {
        at: V2,
        amount: u32,
        heavy: bool,
    },
    Hurt {
        at: V2,
        amount: u32,
    },
    Blocked {
        at: V2,
    },
    Parried {
        at: V2,
        shape: Shape,
    },
    Released {
        at: V2,
        shapes: Vec<Shape>,
    },
    Ring {
        at: V2,
        radius: f32,
        friendly: bool,
    },
    Died {
        at: V2,
        foe: Foe,
    },
    LevelUp {
        level: u32,
    },
    Got {
        text: String,
    },
    Rested,
    /// The player became a spirit where they stood.
    Fell,
    /// The player fell with no healer left. The game is over.
    Over,
    /// The player started again from the beginning.
    Began,
    /// An attack meant for the player reached a healer.
    HealerHurt {
        who: usize,
        died: bool,
    },
    /// A healer stood the player up again.
    Lifted {
        at: V2,
    },
    Ate,
    Cast {
        ability: usize,
        at: V2,
    },
    /// Still resting for `left` seconds, or 0 when something else is missing.
    NotReady {
        ability: usize,
        left: f32,
    },
    Saved,
}

#[derive(Clone, Debug)]
pub enum Loot {
    Item(Item),
    Scrap(Rarity),
}

#[derive(Clone, Debug)]
pub struct Drop {
    pub id: u32,
    pub at: V2,
    pub loot: Loot,
}

/// First-time goals. They double as the tutorial.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Goals {
    pub kills: u32,
    pub parries: u32,
    pub releases: u32,
    pub chests: [bool; 2],
    pub warden: bool,
}

pub const SAVE_VERSION: u32 = 1;
/// The only place there is so far. The page shows its painting, see `web/places.js`.
const PLACE: &str = "noonstead";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Save {
    pub version: u32,
    pub hero: Hero,
    pub goals: Goals,
    pub rng: Rng,
    pub next_id: u32,
    #[serde(default)]
    pub unseen: Unseen,
    /// Where the spirit is, if the player has fallen.
    #[serde(default)]
    pub spirit: Option<V2>,
    /// Where the player left the game.
    #[serde(default)]
    pub place: String,
}

pub struct World {
    pub tuning: Tuning,
    pub hero: Hero,
    pub body: Body,
    pub goals: Goals,
    pub foes: Vec<Enemy>,
    pub shots: Vec<Shot>,
    pub drops: Vec<Drop>,
    pub events: Vec<Event>,
    pub rng: Rng,
    pub unseen: Unseen,
    pub talk: Option<Talk>,
    /// Seconds since the game ended.
    ended: f32,
    next_id: u32,
    guard_was: bool,
    attack_was: bool,
}

impl World {
    pub fn new(seed: u32) -> World {
        World::from_save(Save {
            version: SAVE_VERSION,
            hero: Hero::default(),
            goals: Goals::default(),
            rng: Rng::new(seed),
            next_id: 1,
            unseen: Unseen::default(),
            spirit: None,
            place: PLACE.into(),
        })
    }

    pub fn from_save(s: Save) -> World {
        let mut w = World {
            tuning: NORMAL,
            body: Body::new(CAMP + v2(1.8, 0.6), s.hero.max_health()),
            hero: s.hero,
            goals: s.goals,
            foes: vec![],
            shots: vec![],
            drops: vec![],
            events: vec![],
            rng: s.rng,
            unseen: s.unseen,
            talk: None,
            ended: 0.0,
            next_id: s.next_id,
            guard_was: false,
            attack_was: false,
        };
        w.fill();
        if let Some(at) = s.spirit.filter(|at| at.is_finite()) {
            w.body = Body { spirit: true, ..Body::new(keep_out(at, BODY), 0.0) };
        }
        w
    }

    pub fn save(&self) -> Save {
        Save {
            version: SAVE_VERSION,
            hero: self.hero.clone(),
            goals: self.goals.clone(),
            rng: self.rng.clone(),
            next_id: self.next_id,
            unseen: self.unseen.clone(),
            spirit: self.body.spirit.then_some(self.body.at),
            place: PLACE.into(),
        }
    }

    fn id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }

    /// Puts every enemy back, the Warden included.
    fn fill(&mut self) {
        self.foes.clear();
        self.shots.clear();
        for (foe, at) in FOES {
            let id = self.id();
            let health = foe.stats().health * self.tuning.enemy_health;
            self.foes.push(Enemy {
                id,
                foe,
                at,
                home: at,
                facing: v2(0.0, 1.0),
                health,
                max_health: health,
                mood: Mood::Idle,
                step: 0,
                push: V2::default(),
            });
        }
    }

    pub fn chests(&self) -> impl Iterator<Item = (V2, bool)> + '_ {
        CHESTS.iter().zip(self.goals.chests).map(|(c, open)| (c.0, open))
    }

    /// The one thing to try next.
    pub fn goal(&self) -> &'static str {
        if self.body.spirit {
            return match [0, 1].map(|who| self.unseen.lives(who)) {
                [true, true] => {
                    "Find a healer, south of the pond or far north, or walk back to the fire"
                }
                [true, false] => "Find the healer south of the pond, or walk back to the fire",
                [false, true] => "Find the healer far north, or walk back to the fire",
                [false, false] => "No healer is left to lift you",
            };
        }
        let g = &self.goals;
        if g.kills == 0 {
            "Defeat a boar in the meadow"
        } else if g.parries == 0 {
            "Raise your guard just before an attack lands"
        } else if g.releases == 0 {
            "Attack after a parry to let the echo out"
        } else if !g.chests[0] {
            "Find the greatsword in the north-west"
        } else if !g.chests[1] {
            "Find the bow behind the pond"
        } else if !g.warden {
            "Defeat the Warden in the north-east"
        } else {
            "Meadow cleared. Rest at the fire to fight again"
        }
    }

    /// What the interact button would do here.
    pub fn nearby(&self) -> Option<&'static str> {
        let fallen = self.body.spirit;
        if self.over() {
            return (self.ended >= OVER_WAIT).then_some("Start a new game");
        }
        if let Some(t) = &self.talk {
            return Some(match (t.last(), fallen) {
                (false, _) => "Go on",
                (true, true) => "Stand up",
                (true, false) => "Goodbye",
            });
        }
        if self.body.at.dist(CAMP) < 2.4 {
            return Some(if fallen { "Wake at the fire" } else { "Rest at the fire" });
        }
        if self.healer().is_some() {
            return Some("Talk to the healer");
        }
        if fallen {
            return None;
        }
        self.chests()
            .any(|(at, open)| !open && self.body.at.dist(at) < 1.8)
            .then_some("Open the chest")
    }

    /// The living healer within reach.
    fn healer(&self) -> Option<usize> {
        let near = |who: &usize| HEALERS[*who].dist(self.body.at) < 2.2;
        (0..HEALERS.len()).filter(near).find(|who| self.unseen.lives(*who))
    }

    /// Fallen, with nobody left who could help.
    pub fn over(&self) -> bool {
        self.body.spirit && !self.unseen.anyone()
    }

    pub fn command(&mut self, c: Command) {
        match c {
            Command::Equip { id } => {
                self.hero.equip(id);
                self.body.act = Act::Free;
            }
            Command::Salvage { id } => {
                if let Some(i) = self.hero.bag.iter().position(|x| x.id == id) {
                    let item = self.hero.bag.remove(i);
                    let r = salvage(item.rarity, &mut self.rng);
                    self.hero.scrap[r as usize] += 1;
                    self.got(format!("{r:?} scrap"));
                }
            }
            Command::Forge { rarity, kind } => {
                let (Some(&r), Some(&k)) = (RARITIES.get(rarity), KINDS.get(kind)) else {
                    return;
                };
                if self.hero.scrap[rarity] >= FORGE_COST && self.hero.bag.len() < BAG_SIZE {
                    self.hero.scrap[rarity] -= FORGE_COST;
                    let id = self.id();
                    let item = Item::make(id, k, r, self.hero.level, &mut self.rng);
                    self.got(item.name());
                    self.hero.bag.push(item);
                }
            }
            Command::Learn { skill } => {
                if let Some(i) = skills::index(&skill)
                    && self.hero.points_left() > 0
                    && skills::open(i, &self.hero.known)
                {
                    self.hero.known.push(skill);
                }
            }
            Command::Save => {}
            Command::Begin { who } => return self.begin_again(who),
            Command::ForgetAll => {
                self.hero.known.clear();
                self.body.health = self.body.health.min(self.hero.max_health());
                self.body.echoes.truncate(self.hero.max_echoes());
            }
        }
        self.events.push(Event::Saved);
    }

    fn got(&mut self, text: String) {
        self.events.push(Event::Got { text });
    }

    // ---- one step -------------------------------------------------------

    pub fn step(&mut self, input: Input) {
        if self.over() {
            self.ended += STEP;
            if input.interact && self.ended >= OVER_WAIT {
                self.begin_again(self.hero.who);
            }
        } else if self.body.spirit {
            self.move_spirit(input);
        } else {
            self.move_player(input);
        }
        self.move_foes();
        self.move_shots();
        if !self.body.spirit {
            self.pick_up();
        }
        // Walking off or being attacked ends a conversation.
        if self
            .talk
            .as_ref()
            .is_some_and(|t| self.body.fight > 0.0 || HEALERS[t.who].dist(self.body.at) > 3.0)
        {
            self.talk = None;
        }
        self.guard_was = input.guard;
        self.attack_was = input.attack;
    }

    fn aim(&self, input: &Input) -> V2 {
        if let Some(a) = input.aim {
            let a = a.norm();
            if a != V2::default() {
                return a;
            }
        }
        let far = if self.hero.moves().ranged { 11.0 } else { 4.5 };
        let near = self
            .foes
            .iter()
            .map(|f| (f.at.dist(self.body.at), f.at))
            .filter(|f| f.0 < far)
            .min_by(|a, b| a.0.total_cmp(&b.0));
        match near {
            Some((_, at)) => (at - self.body.at).norm(),
            None if input.mv.len() > 0.1 => input.mv.norm(),
            None => self.body.facing,
        }
    }

    pub(crate) fn spend(&mut self, stamina: f32) -> bool {
        if self.body.stamina < stamina {
            return false;
        }
        self.body.stamina -= stamina;
        self.body.stamina_rest = 0.5;
        true
    }

    fn move_player(&mut self, input: Input) {
        let m = self.hero.moves();
        let pressed = input.attack && !self.attack_was;
        let raised = input.guard && !self.guard_was;

        // Things that wear off or refill.
        let long_memory = self.hero.has(Trait::LongMemory);
        let max_health = self.hero.max_health();
        let b = &mut self.body;
        b.primed = (b.primed - STEP).max(0.0);
        b.ward = (b.ward - STEP).max(0.0);
        b.rests.iter_mut().for_each(|r| *r = (*r - STEP).max(0.0));
        b.parry_rest = (b.parry_rest - STEP).max(0.0);
        b.fight = (b.fight - STEP).max(0.0);
        b.stamina_rest = (b.stamina_rest - STEP).max(0.0);
        if !long_memory {
            b.echoes.iter_mut().for_each(|e| e.left -= STEP);
            b.echoes.retain(|e| e.left > 0.0);
        }
        if b.healing > 0.0 {
            let h = (20.0 * STEP).min(b.healing);
            b.healing -= h;
            b.health = (b.health + h).min(max_health);
        }
        if b.stamina_rest == 0.0 {
            let rate = if self.hero.knows("deep_breath") { 31.0 } else { 24.0 };
            b.stamina = (b.stamina + rate * STEP).min(100.0);
        }

        if input.eat && self.hero.meals > 0 && self.body.health < max_health {
            self.hero.meals -= 1;
            let feast = self.hero.has(Trait::Feast);
            self.body.healing += if feast { 60.0 } else { 40.0 };
            if feast {
                self.body.stamina = 100.0;
            }
            self.events.push(Event::Ate);
        }
        if input.interact {
            self.interact();
        }

        // A dodge or a guard cancels anything but another dodge or a hit taken.
        let locked =
            matches!(self.body.act, Act::Dodge { .. } | Act::Hurt { .. } | Act::Leap { .. });
        if input.dodge && !locked {
            let cost = if self.hero.knows("light_feet") { 15.0 } else { 25.0 };
            if self.spend(cost) {
                let dir = if input.mv.len() > 0.1 { input.mv.norm() } else { self.body.facing };
                self.body.act = Act::Dodge { t: 0.0, dir };
            }
        } else if raised && !locked {
            let parry = self.body.parry_rest == 0.0;
            self.body.parry_rest = PARRY_REST;
            self.body.act = Act::Guard { t: 0.0, parry };
        }

        if let Some(i) = input.ability {
            // Leaps go where you walk; the rest turns to the enemy.
            let walk = i == crate::abilities::LEAP && input.mv.len() > 0.1;
            let aim = if walk { input.mv.norm() } else { self.aim(&input) };
            self.use_ability(i, aim);
        }

        let mut slow = 1.0;
        match self.body.act {
            Act::Spin { t } => {
                slow = 0.4;
                let t = t + STEP;
                self.body.act = if t < SPIN_TIME { Act::Spin { t } } else { Act::Free };
            }
            Act::Cast { t } => {
                slow = 0.6;
                let t = t + STEP;
                self.body.act = if t < CAST_TIME { Act::Cast { t } } else { Act::Free };
            }
            Act::Leap { t, dir } => {
                slow = 0.0;
                self.body.act = self.leap(t, dir);
            }
            Act::Free => {
                if pressed {
                    self.body.facing = self.aim(&input);
                    self.start_attack();
                }
            }
            Act::Light { t, landed, wide } => {
                slow = 0.35;
                let t = t + STEP;
                let mut landed = landed;
                if !landed && t >= m.light_time * 0.35 {
                    landed = true;
                    self.strike(m.light_mult, m.light_reach, if wide { 3.2 } else { m.arc }, false);
                }
                self.body.act = if t < m.light_time {
                    Act::Light { t, landed, wide }
                } else if input.attack {
                    Act::Charging { t: 0.0 }
                } else {
                    Act::Free
                };
            }
            Act::Charging { t } => {
                slow = 0.45;
                self.body.facing = self.aim(&input);
                let t = t + STEP;
                if input.attack {
                    self.body.act = Act::Charging { t };
                } else if t >= m.charge_time && self.spend(20.0) {
                    self.body.act = Act::Heavy { t: 0.0, landed: false };
                } else {
                    // Let go too early: a quick attack instead of nothing.
                    self.start_attack();
                }
            }
            Act::Heavy { t, landed } => {
                slow = 0.1;
                let t = t + STEP;
                let mut landed = landed;
                if !landed && t >= 0.12 {
                    landed = true;
                    self.strike(m.heavy_mult, m.heavy_reach, m.arc * 1.2, true);
                    self.release(usize::MAX);
                }
                self.body.act = if t < 0.45 { Act::Heavy { t, landed } } else { Act::Free };
            }
            Act::Dodge { t, dir } => {
                slow = 0.0;
                self.body.at += dir * (11.5 * (1.0 - 0.6 * t / DODGE_TIME) * STEP);
                let t = t + STEP;
                self.body.act = if t < DODGE_TIME { Act::Dodge { t, dir } } else { Act::Free };
            }
            Act::Guard { t, parry } => {
                slow = 0.4;
                let t = t + STEP;
                let hold = if m.blocks { input.guard } else { t < 0.32 };
                self.body.act = if hold { Act::Guard { t, parry } } else { Act::Free };
                // Straight from a parry into the counter-attack.
                if pressed && self.body.primed > 0.0 {
                    self.body.facing = self.aim(&input);
                    self.start_attack();
                }
            }
            Act::Hurt { t } => {
                slow = 0.3;
                self.body.act = if t > STEP { Act::Hurt { t: t - STEP } } else { Act::Free };
            }
        }

        // Walking. Sprinting is free outside a fight.
        let push = input.mv.len().min(1.0);
        let mut speed = 5.0 * slow;
        if input.sprint && push > 0.1 && self.body.act == Act::Free {
            let in_fight = self.body.fight > 0.0;
            if !in_fight || self.body.stamina > 1.0 {
                speed = 7.5;
                if in_fight {
                    self.body.stamina -= 14.0 * STEP;
                    self.body.stamina_rest = 0.4;
                }
            }
        }
        if push > 0.1 {
            let dir = input.mv.norm();
            self.body.at += dir * (speed * push * STEP);
            if self.body.act == Act::Free {
                self.body.facing = dir;
            }
        }
        self.body.moving = if push > 0.1 { speed * push } else { 0.0 };
        self.body.at = keep_out(self.body.at, BODY);
    }

    /// Spirits are quick, cannot fight, and no enemy sees them.
    fn move_spirit(&mut self, input: Input) {
        let push = input.mv.len().min(1.0);
        self.body.moving = if push > 0.1 { 7.5 * push } else { 0.0 };
        if push > 0.1 {
            self.body.facing = input.mv.norm();
            self.body.at += self.body.facing * (self.body.moving * STEP);
        }
        self.body.at = keep_out(self.body.at, BODY);
        if input.interact {
            self.interact();
        }
    }

    fn start_attack(&mut self) {
        if self.body.primed > 0.0 {
            self.body.primed = 0.0;
            self.body.act = Act::Heavy { t: 0.0, landed: false };
            return;
        }
        self.body.combo = (self.body.combo + 1) % 3;
        let wide = self.body.combo == 0 && self.hero.knows("wide_arc");
        self.body.act = Act::Light { t: 0.0, landed: false, wide };
    }

    fn strike(&mut self, mult: f32, reach: f32, arc: f32, heavy: bool) {
        self.events.push(Event::Swing { heavy });
        let damage = self.hero.strength() * mult;
        let (from, facing) = (self.body.at, self.body.facing);
        if self.hero.moves().ranged {
            let id = self.id();
            self.shots.push(Shot {
                id,
                at: from + facing * 0.6,
                vel: facing * 17.0,
                radius: 0.22,
                damage,
                left: reach / 17.0,
                friendly: true,
                pierce: heavy,
                seek: false,
                shape: None,
                already_hit: vec![],
            });
            return;
        }
        for i in 0..self.foes.len() {
            let f = &self.foes[i];
            if in_arc(from, facing, reach, arc, f.at, f.foe.stats().size) {
                self.hit_foe(i, damage, heavy, 1.0);
            }
        }
        self.bury();
    }

    /// Lets out stored echoes, oldest first.
    pub(crate) fn release(&mut self, most: usize) {
        let count = most.min(self.body.echoes.len());
        let shapes: Vec<Shape> = self.body.echoes.drain(..count).map(|e| e.shape).collect();
        if shapes.is_empty() {
            return;
        }
        self.goals.releases += 1;
        let (at, facing) = (self.body.at, self.body.facing);
        let loud = if self.hero.knows("loud") { 1.4 } else { 1.0 };
        let power = self.hero.strength() * loud;
        for &shape in &shapes {
            match shape {
                Shape::Rush => self.echo_shot(shape, facing, 14.0, 0.9, power * 1.6, 0.8),
                Shape::Bolt => {
                    for turn in [-0.6, 0.0, 0.6] {
                        let dir = V2::from_angle(facing.angle() + turn);
                        self.echo_shot(shape, dir, 9.0, 0.3, power * 0.7, 2.0);
                    }
                }
                Shape::Slam => {
                    self.events.push(Event::Ring { at, radius: ECHO_SLAM_RADIUS, friendly: true });
                    for i in 0..self.foes.len() {
                        if self.foes[i].at.dist(at)
                            < ECHO_SLAM_RADIUS + self.foes[i].foe.stats().size
                        {
                            self.hit_foe(i, power * 1.4, true, 2.5);
                        }
                    }
                }
            }
        }
        let all_three = [Shape::Rush, Shape::Bolt, Shape::Slam].iter().all(|s| shapes.contains(s));
        if all_three && self.hero.knows("chorus") {
            self.body.healing += 20.0;
        }
        self.events.push(Event::Released { at, shapes });
        self.bury();
    }

    fn echo_shot(
        &mut self,
        shape: Shape,
        dir: V2,
        speed: f32,
        radius: f32,
        damage: f32,
        left: f32,
    ) {
        let id = self.id();
        self.shots.push(Shot {
            id,
            at: self.body.at + dir * 0.6,
            vel: dir * speed,
            radius,
            damage,
            left,
            friendly: true,
            pierce: shape == Shape::Rush,
            seek: shape == Shape::Bolt,
            shape: Some(shape),
            already_hit: vec![],
        });
    }

    pub(crate) fn hit_foe(&mut self, i: usize, damage: f32, heavy: bool, push: f32) {
        let spread = 0.95 + 0.1 * self.rng.unit();
        let f = &mut self.foes[i];
        let mut d = damage * spread;
        if f.health >= f.max_health && self.hero.has(Trait::FirstBlood) {
            d *= 2.0;
        }
        if self.hero.has(Trait::Finisher) {
            d *= 1.0 + 0.4 * (1.0 - (f.health / f.max_health).max(0.0));
        }
        if let Mood::Staggered { .. } = f.mood {
            d *= 1.3;
            if heavy && self.hero.knows("sundering") {
                d *= 1.5;
            }
        }
        let amount = d.round().max(1.0);
        f.health -= amount;
        if f.foe != Foe::Warden {
            f.push = (f.at - self.body.at).norm() * (if heavy { 6.0 } else { 2.5 } * push);
        }
        if f.mood == Mood::Idle {
            f.mood = Mood::Chase;
        }
        self.body.fight = 4.0;
        self.events.push(Event::Hit { at: f.at, amount: amount as u32, heavy });
    }

    /// Removes the defeated and hands out what they carried.
    pub(crate) fn bury(&mut self) {
        let mut i = 0;
        while i < self.foes.len() {
            if self.foes[i].health > 0.0 {
                i += 1;
                continue;
            }
            let f = self.foes.remove(i);
            self.goals.kills += 1;
            self.events.push(Event::Died { at: f.at, foe: f.foe });
            if f.foe == Foe::Warden {
                self.goals.warden = true;
                self.shots.retain(|s| s.friendly);
                self.drop_item(f.at + v2(-0.8, 0.5), Kind::Charm, Rarity::Epic);
                self.drop_item(f.at + v2(0.8, 0.5), Kind::Armor, Rarity::Rare);
            } else if self.rng.chance(self.tuning.loot_chance) {
                let kind = *self.rng.pick(&KINDS);
                let roll = self.rng.unit();
                let rarity = match roll {
                    r if r < 0.05 => Rarity::Rare,
                    r if r < 0.35 => Rarity::Uncommon,
                    _ => Rarity::Common,
                };
                self.drop_item(f.at, kind, rarity);
            } else {
                let id = self.id();
                self.drops.push(Drop { id, at: f.at, loot: Loot::Scrap(Rarity::Common) });
            }
            self.hero.xp += f.foe.stats().xp;
            while self.hero.xp >= self.hero.xp_needed() {
                self.hero.xp -= self.hero.xp_needed();
                self.hero.level += 1;
                if !self.body.spirit {
                    self.body.health = self.hero.max_health();
                }
                self.events.push(Event::LevelUp { level: self.hero.level });
            }
            self.events.push(Event::Saved);
        }
    }

    fn drop_item(&mut self, at: V2, kind: Kind, rarity: Rarity) {
        let id = self.id();
        let item = Item::make(id, kind, rarity, self.hero.level, &mut self.rng);
        self.drops.push(Drop { id, at: keep_out(at, 0.3), loot: Loot::Item(item) });
    }

    fn interact(&mut self) {
        if let Some(mut t) = self.talk.take() {
            if !t.last() {
                t.line += 1;
                self.talk = Some(t);
            } else if self.body.spirit {
                self.unseen.lift(t.who);
                self.stand_up(self.hero.max_health() * self.tuning.lifted_health);
                self.events.push(Event::Lifted { at: self.body.at });
                self.events.push(Event::Saved);
            } else {
                self.unseen.chats[t.who] += 1;
                self.events.push(Event::Saved);
            }
            return;
        }
        if self.body.at.dist(CAMP) < 2.4 {
            if self.body.spirit {
                self.unseen.walk_back();
                self.stand_up(self.hero.max_health());
            }
            self.rest();
            self.events.push(Event::Rested);
            return;
        }
        if let Some(who) = self.healer() {
            self.body.facing = (HEALERS[who] - self.body.at).norm();
            let words = self.unseen.words(who, self.body.spirit);
            self.talk = Some(Talk { who, words, line: 0 });
            return;
        }
        if self.body.spirit {
            return;
        }
        for (i, (at, kind, rarity)) in CHESTS.into_iter().enumerate() {
            if !self.goals.chests[i] && self.body.at.dist(at) < 1.8 {
                self.goals.chests[i] = true;
                self.drop_item(at + v2(0.0, 1.1), kind, rarity);
                self.events.push(Event::Saved);
            }
        }
    }

    fn stand_up(&mut self, health: f32) {
        self.body = Body { facing: self.body.facing, ..Body::new(self.body.at, health.ceil()) };
    }

    fn begin_again(&mut self, who: Who) {
        // The numbering goes on, so nothing new is taken for something old.
        let (rng, next_id) = (self.rng.clone(), self.next_id);
        *self =
            World::from_save(Save { hero: Hero::new(who), rng, next_id, ..World::new(1).save() });
        self.events.extend([Event::Began, Event::Saved]);
    }

    /// Falling takes nothing away while a healer lives. Enemies lose interest and recover, and
    /// those already defeated stay so until the player rests.
    fn fall(&mut self) {
        self.stand_up(0.0);
        self.body.spirit = true;
        self.talk = None;
        self.shots.clear();
        for f in &mut self.foes {
            f.mood = Mood::Idle;
            f.step = 0;
            f.health = f.max_health;
        }
        self.events.push(if self.over() { Event::Over } else { Event::Fell });
        self.events.push(Event::Saved);
    }

    fn rest(&mut self) {
        self.body.health = self.hero.max_health();
        self.body.stamina = 100.0;
        self.body.healing = 0.0;
        self.body.fight = 0.0;
        self.hero.meals = self.hero.max_meals();
        self.unseen.mend();
        self.fill();
        self.events.push(Event::Saved);
    }

    // ---- enemies --------------------------------------------------------

    fn move_foes(&mut self) {
        let mut i = 0;
        while i < self.foes.len() {
            self.move_foe(i);
            i += 1;
        }
        // Keep them from standing inside each other.
        for a in 0..self.foes.len() {
            for b in a + 1..self.foes.len() {
                let gap = self.foes[a].at - self.foes[b].at;
                let want = self.foes[a].foe.stats().size + self.foes[b].foe.stats().size;
                if gap.len() < want {
                    let shift = gap.norm() * ((want - gap.len()) * 0.5);
                    self.foes[a].at += shift;
                    self.foes[b].at = self.foes[b].at - shift;
                }
            }
        }
    }

    fn move_foe(&mut self, i: usize) {
        // Nobody sees a spirit.
        let target = if self.body.spirit { v2(1e4, 1e4) } else { self.body.at };
        let f = &mut self.foes[i];
        let stats = f.foe.stats();
        let to = target - f.at;
        let dist = to.len();
        f.at += f.push * STEP;
        f.push = f.push * 0.88;
        if f.in_fight() {
            self.body.fight = self.body.fight.max(1.0);
        }

        match f.mood {
            Mood::Idle => {
                let home = f.home - f.at;
                if home.len() > 0.3 {
                    f.facing = home.norm();
                    f.at += f.facing * (stats.speed * STEP);
                }
                if dist < stats.sight {
                    f.mood = Mood::Chase;
                }
            }
            Mood::Chase => {
                f.facing = to.norm();
                if f.home.dist(target) > stats.sight + 9.0 {
                    // Gave up the chase: back home and whole again.
                    f.mood = Mood::Idle;
                    f.health = f.max_health;
                    f.step = 0;
                } else if dist < f.reach() {
                    f.mood = Mood::Windup { shape: f.next_shape(), t: 0.0 };
                } else {
                    f.at += f.facing * (stats.speed * STEP);
                }
            }
            Mood::Windup { shape, t } => {
                let full = f.windup(shape);
                let t = t + STEP;
                // The direction locks near the end, so stepping aside works.
                if t < full * 0.75 {
                    f.facing = to.norm();
                }
                f.mood = Mood::Windup { shape, t };
                if t >= full {
                    f.step += 1;
                    self.land(i, shape);
                }
            }
            Mood::Rushing { t, landed, mut grazed } => {
                f.at += f.facing * (RUSH_SPEED * STEP);
                let t = t + STEP;
                let mut zone = f.foe.zone(Shape::Rush);
                // Only what is left of the charge counts.
                zone.long = (RUSH_SPEED * (RUSH_TIME - t)).max(0.0);
                let (at, facing) = (f.at, f.facing);
                let met = [0, 1].map(|who| !grazed[who] && HEALERS[who].dist(at) < zone.reach);
                grazed = [0, 1].map(|who| grazed[who] || met[who]);
                f.mood = if t < RUSH_TIME {
                    Mood::Rushing { t, landed, grazed }
                } else {
                    Mood::Recover { t: 0.9 }
                };
                let mut parried = false;
                if !landed && dist < zone.reach {
                    if let Mood::Rushing { landed, .. } = &mut f.mood {
                        *landed = true;
                    }
                    let off = zone.off(at, facing, target);
                    parried = self.hit_player(stats.damage, off, Shape::Rush, Some(i));
                }
                for who in (0..2).filter(|who| met[*who] && !parried) {
                    self.hit_healer(who, stats.damage, zone.off(at, facing, HEALERS[who]));
                }
            }
            Mood::Recover { t } => {
                f.mood = if t > STEP { Mood::Recover { t: t - STEP } } else { Mood::Chase };
            }
            Mood::Staggered { t } => {
                f.mood = if t > STEP { Mood::Staggered { t: t - STEP } } else { Mood::Chase };
            }
        }
        let f = &mut self.foes[i];
        // Only a charge may run into the player; nobody stands on top of them.
        let gap = f.at - target;
        let room = stats.size + BODY + 0.1;
        if gap.len() < room && !matches!(f.mood, Mood::Rushing { .. }) {
            f.at = target + gap.norm() * room;
        }
        let step = stats.speed * STEP;
        let was = f.at;
        f.at = keep_out(f.at, stats.size);
        // Pushed straight back by a tree or a rock: go around it instead.
        if f.mood == Mood::Chase && (f.at - was).dot(to.norm()) < -0.7 * step {
            f.at = keep_out(f.at + v2(-to.y, to.x).norm() * step, stats.size);
        }
    }

    /// The end of a windup: the attack happens.
    fn land(&mut self, i: usize, shape: Shape) {
        let (at, facing, foe, enraged) = {
            let f = &self.foes[i];
            (f.at, f.facing, f.foe, f.enraged())
        };
        let damage = foe.stats().damage;
        self.foes[i].mood = Mood::Recover { t: if enraged { 0.6 } else { 1.0 } };
        match shape {
            Shape::Rush => {
                self.foes[i].mood = Mood::Rushing { t: 0.0, landed: false, grazed: [false; 2] }
            }
            Shape::Bolt => {
                for turn in foe.spread() {
                    let dir = V2::from_angle(facing.angle() + turn);
                    let id = self.id();
                    self.shots.push(Shot {
                        id,
                        at: at + dir * 0.7,
                        vel: dir * 7.5,
                        radius: BOLT_RADIUS,
                        damage: if foe == Foe::Warden { damage * 0.6 } else { damage },
                        left: 1.8,
                        friendly: false,
                        pierce: false,
                        seek: false,
                        shape: Some(shape),
                        already_hit: vec![],
                    });
                }
            }
            Shape::Slam => {
                let zone = foe.zone(shape);
                self.events.push(Event::Ring { at, radius: zone.reach, friendly: false });
                let off = zone.off(at, facing, self.body.at);
                let parried = off < 1.0 && self.hit_player(damage, off, shape, Some(i));
                for who in (0..2).filter(|_| !parried) {
                    self.hit_healer(who, damage, zone.off(at, facing, HEALERS[who]));
                }
            }
        }
    }

    fn store_echo(&mut self, shape: Shape) {
        if self.body.echoes.len() >= self.hero.max_echoes() {
            self.body.echoes.remove(0);
        }
        self.body.echoes.push(Echo { shape, left: ECHO_LIFE });
    }

    /// An enemy attack reaches the player, `off` the way from its middle to
    /// its edge. Parries work from every side, and stop the attack for everyone:
    /// then this is true.
    fn hit_player(&mut self, damage: f32, off: f32, shape: Shape, by: Option<usize>) -> bool {
        let damage = damage * self.tuning.middle * strength(off);
        // The outermost edge is as good as a miss.
        if self.body.spirit || damage < 0.5 {
            return false;
        }
        self.body.fight = 4.0;
        let at = self.body.at;
        let mut window = self.tuning.parry_window;
        if self.hero.knows("open_ear") {
            window *= 1.4;
        }
        let mut through = self.tuning.enemy_damage * self.hero.softness();
        let warded = self.body.ward > 0.0;
        match self.body.act {
            Act::Leap { .. } => return false,
            Act::Dodge { t, .. } if t < DODGE_SAFE => {
                if self.hero.has(Trait::SlipEcho) {
                    self.store_echo(shape);
                }
                return false;
            }
            act if warded || matches!(act, Act::Guard { t, parry: true } if t <= window) => {
                self.body.ward = 0.0;
                self.goals.parries += 1;
                self.store_echo(shape);
                self.body.primed = PRIMED;
                self.body.parry_rest = 0.0;
                if self.hero.has(Trait::SecondWind) {
                    self.body.stamina = (self.body.stamina + 35.0).min(100.0);
                }
                if let Some(i) = by {
                    let t = if self.foes[i].foe == Foe::Warden { 1.0 } else { 1.8 };
                    self.foes[i].mood = Mood::Staggered { t };
                }
                self.events.push(Event::Parried { at, shape });
                return true;
            }
            Act::Guard { .. } if self.hero.moves().blocks && self.body.stamina > 5.0 => {
                through *= 0.3;
                self.body.stamina = (self.body.stamina - 18.0).max(0.0);
                self.body.stamina_rest = 0.8;
                self.events.push(Event::Blocked { at });
            }
            Act::Charging { .. } if self.hero.knows("steady") => through *= 0.7,
            Act::Charging { .. } | Act::Heavy { .. } => {}
            _ => self.body.act = Act::Hurt { t: 0.25 },
        }
        let amount = (damage * through).round().max(1.0);
        self.body.health -= amount;
        self.body.healing = 0.0;
        self.events.push(Event::Hurt { at, amount: amount as u32 });
        if self.body.health <= 0.0 {
            self.fall();
        }
        false
    }

    /// The same attack reaches a healer. Enemies only ever aim at the player.
    fn hit_healer(&mut self, who: usize, damage: f32, off: f32) {
        let t = &self.tuning;
        let damage = damage * t.middle * strength(off) * t.enemy_damage;
        if damage < 0.5 || !self.unseen.lives(who) {
            return;
        }
        let wound = &mut self.unseen.wounds[who];
        *wound = (*wound + damage / t.healer_health).min(1.0);
        let died = *wound >= 1.0;
        if self.talk.as_ref().is_some_and(|t| t.who == who) {
            self.talk = None;
        }
        self.events.extend([Event::HealerHurt { who, died }, Event::Saved]);
    }

    // ---- everything in the air and on the ground ------------------------

    fn move_shots(&mut self) {
        let mut shots = std::mem::take(&mut self.shots);
        shots.retain_mut(|s| {
            s.left -= STEP;
            if s.seek {
                let near = self
                    .foes
                    .iter()
                    .min_by(|a, b| a.at.dist(s.at).total_cmp(&b.at.dist(s.at)))
                    .filter(|f| f.at.dist(s.at) < 9.0);
                if let Some(f) = near {
                    let speed = s.vel.len();
                    s.vel = (s.vel + (f.at - s.at).norm() * (speed * 6.0 * STEP)).norm() * speed;
                }
            }
            s.at += s.vel * STEP;
            if s.left <= 0.0 || s.at.x.abs() > HALF_W || s.at.y.abs() > HALF_H {
                return false;
            }
            let wave = s.friendly && s.shape == Some(Shape::Rush);
            if !wave && PROPS.iter().any(|p| p.1.dist(s.at) < p.2) {
                return false;
            }
            if !s.friendly {
                let reach = s.radius + BODY;
                if self.body.at.dist(s.at) < reach {
                    // What counts is how close to the player it would have passed.
                    let zone = Zone { long: reach, reach };
                    let off = zone.off(s.at, s.vel.norm(), self.body.at);
                    self.hit_player(s.damage, off, Shape::Bolt, None);
                    return false;
                }
                for (who, at) in HEALERS.into_iter().enumerate() {
                    if at.dist(s.at) < reach && self.unseen.lives(who) {
                        let off = Zone { long: reach, reach }.off(s.at, s.vel.norm(), at);
                        self.hit_healer(who, s.damage, off);
                        return false;
                    }
                }
                return true;
            }
            for i in 0..self.foes.len() {
                let f = &self.foes[i];
                if f.health <= 0.0
                    || s.already_hit.contains(&f.id)
                    || f.at.dist(s.at) > s.radius + f.foe.stats().size
                {
                    continue;
                }
                s.already_hit.push(f.id);
                self.hit_foe(i, s.damage, s.pierce, 0.6);
                if !s.pierce {
                    return false;
                }
            }
            true
        });
        // Falling clears the air, so drop hostile shots that outlived a reset.
        if self.body.spirit {
            shots.clear();
        }
        shots.append(&mut self.shots);
        self.shots = shots;
        self.bury();
    }

    fn pick_up(&mut self) {
        let pull = if self.hero.has(Trait::Magnet) { 9.0 } else { 2.6 };
        let at = self.body.at;
        let mut drops = std::mem::take(&mut self.drops);
        drops.retain_mut(|d| {
            let full = matches!(d.loot, Loot::Item(_)) && self.hero.bag.len() >= BAG_SIZE;
            let dist = d.at.dist(at);
            if full || dist > pull {
                return true;
            }
            if dist > 0.6 {
                d.at += (at - d.at).norm() * (7.0 * STEP);
                return true;
            }
            match &d.loot {
                Loot::Item(item) => {
                    self.got(item.name());
                    self.hero.bag.push(item.clone());
                }
                Loot::Scrap(r) => {
                    self.got(format!("{r:?} scrap"));
                    self.hero.scrap[*r as usize] += 1;
                }
            }
            self.events.push(Event::Saved);
            false
        });
        self.drops = drops;
    }
}

/// Moves a point out of the pond, the props and the edge of the map.
pub fn keep_out(mut p: V2, size: f32) -> V2 {
    let round = PROPS.iter().map(|o| (o.1, o.2)).chain([
        POND,
        (HEALERS[0], HEALER_SIZE),
        (HEALERS[1], HEALER_SIZE),
    ]);
    for (c, r) in round {
        let away = p - c;
        if away.len() < r + size {
            let dir = if away.len() > 1e-3 { away.norm() } else { v2(0.0, 1.0) };
            p = c + dir * (r + size);
        }
    }
    v2(p.x.clamp(-HALF_W + size, HALF_W - size), p.y.clamp(-HALF_H + size, HALF_H - size))
}
