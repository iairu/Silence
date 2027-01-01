use crate::STEP;
use crate::abilities::{CAST_TIME, SPIN_TIME};
use crate::combat::*;
use crate::enemy::*;
use crate::errands::Run;
use crate::fish::{Line, Sign};
use crate::healer::*;
use crate::hunter::{Habit, Hunter, Order};
use crate::items::*;
use crate::land::{Land, MEADOW, NOONSTEAD, SHALLOW, go, hard, keep_out, lands};
use crate::laws::{Must, Nailed, Slip, Whoever};
use crate::leaving::Clue;
use crate::math::*;
use crate::night::Night;
use crate::past::{Deeds, Past};
use crate::player::*;
use crate::quest::{Progress, Step};
use crate::seeds::{Lob, Plant, Seed};
use crate::skills;
use crate::talk::{Anger, Blow};
use crate::thirds;
use crate::tuning::{NORMAL, Tuning};
use crate::weapons;
use crate::who::Who;
use crate::yard::{Bet, Yard};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub const BODY: f32 = 0.4;
/// Seconds in deep water until it is over.
pub const DROWN: f32 = 1.4;

/// Seconds before a finished game can be started again, so that nobody skips
/// past the end by accident.
const OVER_WAIT: f32 = 1.5;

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
    pub jump: bool,
    pub interact: bool,
    pub eat: bool,
    /// Throws the seed in hand.
    pub throw: bool,
    /// Which ability button went down on this step.
    pub ability: Option<usize>,
}

impl Input {
    /// A press counts for one step only.
    pub fn taken(&mut self) {
        (self.dodge, self.jump, self.interact, self.eat, self.throw) = Default::default();
        self.ability = None;
    }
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
    /// Two slips to nail up with the next charged blow, or none.
    Law {
        law: Option<(Whoever, Must)>,
    },
    /// Into the training yard from a fire, and back.
    Yard,
    /// A shadow to fight there, a second one, and a bet on it.
    Face {
        foe: Foe,
        #[serde(default)]
        other: Option<Foe>,
        #[serde(default)]
        bet: Option<(Bet, u32)>,
    },
    /// Sets the journey aside for the test level, and comes back to it.
    Demo,
    Return,
    /// Somebody comes across the test level, with an answer to one habit, or to two.
    Hunt {
        #[serde(default)]
        wish: Option<Habit>,
        #[serde(default)]
        two: bool,
    },
    /// A new journey from the very beginning.
    Begin {
        who: Who,
    },
    /// The next place is ready to be seen: go there.
    Arrive,
    /// It cannot be shown after all: stay.
    Stay,
    /// For testing: every way is known, and any place can be reached at once.
    KnowAll,
    Go {
        place: usize,
        /// Where to stand there, counted from its middle. Otherwise by the fire.
        #[serde(default)]
        at: Option<V2>,
    },
    /// A setting of the page: blows pass townsfolk by, even held ones.
    Gentle {
        on: bool,
    },
    /// Takes a seed to hand, eats it by a fire, or puts it into the ground.
    Hold {
        seed: Seed,
    },
    Taste {
        seed: Seed,
    },
    Plant {
        seed: Seed,
    },
    /// One of the answers in a conversation.
    Answer {
        n: usize,
    },
}

/// Something that happened, for the picture, the sound and the messages.
#[derive(Clone, Debug, PartialEq)]
pub enum Event {
    Swing {
        heavy: bool,
        /// It hits everything around.
        round: bool,
    },
    /// Into the water.
    Splash {
        deep: bool,
    },
    Drowned,
    /// Off the ground, and back on it.
    Jumped,
    Landed,
    /// Off in a straight line, cutting through.
    Dash,
    /// A blow on somebody peaceful.
    Struck {
        at: V2,
    },
    /// That many blows in a row.
    Combo {
        count: u32,
    },
    /// Flow is full: the next charged blow or echo counts double.
    Flow,
    /// A charge ended against something hard.
    Crash {
        at: V2,
    },
    Caw,
    /// A great bell rings out.
    Toll,
    /// A crow took a meal.
    Stole,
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
    /// A law hangs, or hangs no longer. Then the one that holds here, and somebody obeying.
    Nailed {
        at: V2,
    },
    Torn {
        at: V2,
    },
    Law {
        words: [&'static str; 2],
    },
    Obeyed {
        at: V2,
        words: &'static str,
    },
    /// In the training yard: time to pick a shadow.
    Yard,
    /// At the float, or at the net.
    Fishing {
        at: V2,
        sign: Sign,
    },
    /// Out of the water, and how long it is if it is a fish.
    Caught {
        text: String,
        long: u32,
    },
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
    /// Off to another place, by its number. The world waits for `Command::Arrive`.
    Leave {
        place: usize,
    },
    Arrived,
    /// Something small to read.
    Say {
        text: &'static str,
    },
    /// A seed has landed.
    Burst {
        at: V2,
        seed: Seed,
    },
    /// An errand was not done in time.
    TooLate,
    /// The player has found something out about a road, and that may be enough.
    Clue {
        opens: bool,
    },
    /// Somebody told the way to another town, or the name of a part of this one.
    Learned,
    /// Somebody taught an ability.
    Taught {
        ability: usize,
    },
    /// A cloud of flour goes up, or is blown away.
    Puff {
        at: V2,
    },
}

#[derive(Clone, Debug)]
pub enum Loot {
    Item(Item),
    Scrap(Rarity),
    /// The coin of the Giftbearer with this number.
    Coin(u32),
    /// Something a person said lies here, by the way in the talk that told of it.
    Find(String),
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
    #[serde(default)]
    pub rounds: u32,
    #[serde(default)]
    pub dashes: u32,
    pub chests: [bool; 2],
    pub warden: bool,
    /// The last stook is cut, and its sword is taken.
    #[serde(default)]
    pub stook: bool,
    #[serde(default)]
    pub sword: bool,
}

pub const SAVE_VERSION: u32 = 1;
/// How far two who talk stand from each other.
pub const APART: f32 = 2.3;
/// How close to the end of a road it leads on, and how far one has to walk
/// into a place before its ends count.
const EXIT_NEAR: f32 = 4.0;
const EXIT_FAR: f32 = 6.0;
/// On a dangerous road, how long it stays quiet between two groups, and how far the
/// next one hears a fight.
const NEXT_PACK: f32 = 5.0;
const HEARD: f32 = 34.0;
/// Whoever fights this near counts as part of the crowd.
const CROWD: f32 = 9.0;
/// Seconds between falling on a road and waking in a town.
const FADES: f32 = 1.4;

/// What stays behind in a place when the player leaves it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Left {
    unseen: Unseen,
    chests: [bool; 2],
}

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
    /// Whether that was on a road.
    #[serde(default)]
    pub far: bool,
    /// Where the player left the game.
    #[serde(default)]
    pub place: String,
    /// On a road, the end they came in by.
    #[serde(default)]
    pub side: usize,
    #[serde(flatten)]
    pub heard: Heard,
    #[serde(default)]
    pub afar: BTreeMap<String, Left>,
}

/// What people have told the player. Places go by their real key here, never by a name.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Heard {
    /// Roads the player can find.
    #[serde(default)]
    pub ways: Vec<String>,
    /// Parts of towns whose name somebody told, as "town/part".
    #[serde(default)]
    pub parts: Vec<String>,
    /// How often the player talked with each person, as "town/person".
    #[serde(default)]
    pub talks: BTreeMap<String, usize>,
    /// Quests the player took on.
    #[serde(default)]
    pub quests: BTreeMap<String, Progress>,
    /// What the player brought up before, as "town/person/topic".
    #[serde(default)]
    pub said: BTreeSet<String>,
    /// Forks in a talk that were taken since the player slept last, as "town/person/number".
    #[serde(default)]
    pub taken: BTreeSet<String>,
    /// Ways that have brought something already, and what still lies about in each town.
    #[serde(default)]
    pub given: BTreeSet<String>,
    #[serde(default)]
    pub lying: BTreeMap<String, BTreeSet<String>>,
    /// Towns in which the player struck somebody.
    #[serde(default)]
    pub anger: BTreeMap<String, Anger>,
    /// What the player knows about roads that are not open yet.
    #[serde(default)]
    pub clues: BTreeMap<String, BTreeSet<Clue>>,
    /// Towns that have thrown the player out, and for how many quests they stay shut.
    #[serde(default)]
    pub shut: BTreeMap<String, u32>,
    /// The town that has just done so, until the player has come through somewhere else.
    #[serde(default)]
    pub thrown: String,
    /// Where seeds were picked since the player slept last, as "road/number".
    #[serde(default)]
    pub picked: BTreeSet<String>,
    /// What the player planted.
    #[serde(default)]
    pub garden: Vec<Plant>,
    /// Who was defeated where. Nobody has to be beaten twice.
    #[serde(default)]
    pub beaten: BTreeMap<String, BTreeSet<String>>,
    /// What the player has fought with so far, and how many bets they made today.
    #[serde(default)]
    pub met: BTreeSet<Foe>,
    #[serde(default)]
    pub bets: u8,
    /// Slips one has found, and the laws that hang somewhere, oldest first.
    #[serde(default)]
    pub slips: BTreeSet<Slip>,
    #[serde(default)]
    pub nailed: Vec<Nailed>,
    /// The last blows, dodges and parries that somebody wrote down.
    #[serde(default)]
    pub watched: Vec<Habit>,
    /// Nights that are over for good, and what was said about them in the morning.
    #[serde(default)]
    pub nights: BTreeSet<String>,
    /// How far whoever is after the player has come.
    #[serde(default)]
    pub order: Order,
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
    pub heard: Heard,
    /// The other places, as the player left them.
    afar: BTreeMap<String, Left>,
    /// On a road, the end the player came in by.
    pub side: usize,
    /// A fight on this road has begun, and something of it is left. Until it is over the
    /// player cannot turn back.
    pub held: bool,
    /// Off to this place, where one will stand there, and by which end one comes in.
    pub(crate) leaving: Option<(usize, V2, usize)>,
    /// Ends of roads count once the player has been away from them.
    armed: bool,
    /// Seeds in the air, and an errand that has to be done in time.
    pub lobs: Vec<Lob>,
    pub(crate) run: Run,
    /// How long the player has stood still without a word.
    pub(crate) still: f32,
    /// Where a town is about to throw the player out to.
    pub(crate) expelled: Option<(usize, V2, usize)>,
    /// How long it has been quiet in a fight on a dangerous road.
    hush: f32,
    /// Why the player cannot go on here.
    pub notice: Option<&'static str>,
    /// The journey, while the player is in the test level.
    pub(crate) aside: Option<Box<World>>,
    /// Seconds since anybody last struck, and the law the player stands under.
    pub(crate) calm: f32,
    pub(crate) read: Option<usize>,
    /// A line in the water, how long the fish stay hidden, and what the page says about it.
    pub line: Option<Line>,
    pub(crate) scared: f32,
    pub(crate) tip: Option<(&'static str, f32)>,
    /// The training yard, while the player is there.
    pub yard: Option<Yard>,
    /// Whoever is after the player.
    pub hunter: Option<Hunter>,
    /// Here it is night, for as long as the player stays up.
    pub night: Option<Night>,
    /// The evening on which the hill comes for its tower.
    pub evening: Option<crate::tower::Evening>,
    /// Seconds since somebody was delivered, while that is being told.
    pub(crate) delivered: Option<f32>,
    /// The player has just rested here, and can close their eyes.
    pub(crate) rested: bool,
    /// What third blows left behind, and when the same blow lands again.
    pub ground: Vec<thirds::Left>,
    pub(crate) again: Vec<f32>,
    /// The last attack an enemy used.
    pub(crate) seen: Option<Shape>,
    /// The loudest thing the player did in this step: where, and how far it carries.
    pub(crate) noise: (V2, f32),
    /// The last way taken in this talk brought nothing but a face.
    pub(crate) cheered: bool,
    /// How long the attack is held beside somebody peaceful, and the last blow on one.
    pub(crate) hand: f32,
    /// Nothing is left on this road that bites, and people have come along.
    pub(crate) quiet: bool,
    pub(crate) deeds: Deeds,
    pub(crate) blow: Option<Blow>,
    /// A setting: nobody in a town can be struck.
    pub gentle: bool,
    /// Seconds since the game ended.
    ended: f32,
    next_id: u32,
    pub(crate) guard_was: bool,
    pub(crate) attack_was: bool,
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
            far: false,
            place: NOONSTEAD.id.clone(),
            side: 0,
            heard: Heard::default(),
            afar: BTreeMap::new(),
        })
    }

    pub fn from_save(mut s: Save) -> World {
        // What somebody set out with has had moves of its own since a later version.
        let (_, kind, power) = s.hero.who.carries();
        let own = std::iter::once(&mut s.hero.weapon).chain(&mut s.hero.bag);
        for i in own.filter(|i| i.id == FIRST) {
            (i.kind, i.power) = (kind, power);
        }
        let land = Land::named(&s.place).filter(|l| !l.exits.is_empty()).unwrap_or(&NOONSTEAD);
        let side = s.side.min(land.exits.len().saturating_sub(1));
        let at = if land.road { land.exits[side].come } else { land.camp + v2(1.8, 0.6) };
        let mut w = World {
            tuning: NORMAL,
            body: Body::new(at, s.hero.max_health()),
            hero: s.hero,
            goals: s.goals,
            foes: vec![],
            shots: vec![],
            drops: vec![],
            events: vec![],
            rng: s.rng,
            unseen: s.unseen,
            talk: None,
            heard: s.heard,
            afar: s.afar,
            side,
            held: false,
            leaving: None,
            armed: false,
            hush: 0.0,
            lobs: vec![],
            run: None,
            still: 0.0,
            expelled: None,
            notice: None,
            aside: None,
            calm: 9.0,
            read: None,
            line: None,
            scared: 0.0,
            tip: None,
            yard: None,
            hunter: None,
            delivered: None,
            night: None,
            evening: None,
            rested: false,
            ground: vec![],
            again: vec![],
            seen: None,
            noise: (V2::default(), 0.0),
            cheered: false,
            hand: 0.0,
            quiet: false,
            deeds: Deeds::default(),
            blow: None,
            gentle: false,
            ended: 0.0,
            next_id: s.next_id,
            guard_was: false,
            attack_was: false,
        };
        w.lay_out();
        w.fill();
        if let Some(at) = s.spirit.filter(|at| at.is_finite()) {
            // Older saves counted from somewhere else.
            let near = if land.road { w.body.at } else { land.healers[0] + v2(1.5, 0.0) };
            let at = if land.holds(at) { at } else { near };
            let gone = if s.far || land.road { FADES } else { 0.0 };
            w.body = Body { spirit: true, gone, ..Body::new(keep_out(at, BODY), 0.0) };
            if land.road {
                w.back_to_town();
                w.arrive();
                w.events.clear();
            }
        }
        w
    }

    /// The test level, with the same character and everything they have.
    pub fn demo(journey: World) -> World {
        let (rng, next_id) = (journey.rng.clone(), journey.next_id);
        let hero = journey.hero.clone();
        let mut w = World::from_save(Save { hero, rng, next_id, ..World::new(1).save() });
        w.aside = Some(journey.into());
        w.body.at = MEADOW.camp + v2(1.8, 0.6);
        w.fill();
        w
    }

    /// Where the player is.
    pub fn land(&self) -> &'static Land {
        Land::at(self.body.at)
    }

    pub fn in_demo(&self) -> bool {
        self.aside.is_some()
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
            far: self.body.gone > 0.0,
            place: self.land().id.clone(),
            side: self.side,
            heard: self.heard.clone(),
            afar: self.afar.clone(),
        }
    }

    pub(crate) fn id(&mut self) -> u32 {
        self.next_id += 1;
        self.next_id
    }

    /// The name of an enemy in its place: its number there, or where its quest puts it.
    pub(crate) fn mark(&self, foe: Foe, home: V2) -> String {
        let all = &self.land().foes;
        all.iter().position(|f| f.0 == foe && f.1.dist(home) < 0.01).map_or_else(
            || {
                let off = home - self.land().mid;
                format!("{:.0},{:.0}", off.x, off.y)
            },
            |i| i.to_string(),
        )
    }

    pub(crate) fn is_beaten(&self, foe: Foe, home: V2) -> bool {
        let here = self.heard.beaten.get(&self.land().id);
        here.is_some_and(|all| all.contains(&self.mark(foe, home)))
    }

    /// It is gone for good.
    fn strike_off(&mut self, foe: Foe, home: V2) {
        if foe != Foe::LongShadow && !self.in_demo() && self.lasts(foe, home) {
            let mark = self.mark(foe, home);
            self.heard.beaten.entry(self.land().id.clone()).or_default().insert(mark);
        }
    }

    /// Puts every enemy back that was not defeated yet. The test level starts anew.
    pub(crate) fn fill(&mut self) {
        self.hunter = None;
        (self.night, self.evening) = (None, None);
        self.foes.clear();
        self.shots.clear();
        self.ground.clear();
        let mut quests = self.quest_foes();
        quests.extend(self.tower_foes());
        let land = self.land();
        let packs = land.packs.iter().copied().chain(std::iter::repeat(0));
        for (&(foe, at), pack) in land.foes.iter().chain(&quests).zip(packs) {
            if self.wandered_off(foe, at) || self.is_beaten(foe, at) {
                continue;
            }
            let id = self.id();
            self.foes.push(Enemy::new(id, foe, at, self.tuning.enemy_health).of_pack(pack));
        }
        self.stack();
    }

    pub fn chests(&self) -> impl Iterator<Item = (V2, bool)> + '_ {
        self.land().chests.iter().zip(self.goals.chests).map(|(c, open)| (c.0, open))
    }

    /// The one thing to try next.
    pub fn goal(&self) -> &'static str {
        let land = self.land();
        if let Some(y) = &self.yard {
            return if y.on {
                "Beat the shadow"
            } else {
                "Pick a shadow by the fire, or open your eyes"
            };
        }
        if self.hunter.is_some() && self.in_demo() {
            return "";
        }
        if let Some((goal, done)) = self.quest_goal().filter(|_| !self.body.spirit) {
            if done && self.held {
                return "Beat what’s left on this road first";
            }
            return goal;
        }
        if self.body.spirit {
            if land.road {
                return "You fell";
            }
            if !self.in_demo() && land.id != NOONSTEAD.id {
                return match self.unseen.anyone() {
                    true if self.body.gone > 0.0 => "Find the healer in this town",
                    true => "Find a healer, or walk back to the fire",
                    false => "No healer is left to lift you",
                };
            }
            let town = !self.in_demo();
            if town && self.body.gone > 0.0 && self.unseen.anyone() {
                return match self.unseen.lives(0) {
                    true => "Find the healer in the square",
                    false => "Find the healer by the road east",
                };
            }
            return match [0, 1].map(|who| self.unseen.lives(who)) {
                [true, true] if town => {
                    "Find a healer, in the square or by the road east, or walk back to the fire"
                }
                [true, false] if town => "Find the healer in the square, or walk back to the fire",
                [false, true] if town => {
                    "Find the healer by the road east, or walk back to the fire"
                }
                [true, true] => {
                    "Find a healer, south of the pond or far north, or walk back to the fire"
                }
                [true, false] => "Find the healer south of the pond, or walk back to the fire",
                [false, true] => "Find the healer far north, or walk back to the fire",
                [false, false] => "No healer is left to lift you",
            };
        }
        let g = &self.goals;
        if land.road {
            return "Follow the road";
        }
        if !self.in_demo() && land.id != NOONSTEAD.id {
            return self.way_out();
        }
        if !self.in_demo() {
            return if self.foes.is_empty() {
                self.way_out()
            } else if g.kills == 0 {
                "Follow the road to the red tower. Something is in the way"
            } else if g.rounds == 0 {
                self.hero.who.third_goal()
            } else if g.dashes == 0 {
                "Dodge {dodge}, then attack at once {attack} to cut straight through"
            } else if g.parries == 0 {
                "Raise your guard {guard} just before an attack lands"
            } else if g.releases == 0 {
                "Attack {attack} after a parry to let the echo out"
            } else if self.heard.ways.is_empty() {
                self.way_out()
            } else if !g.chests[0] {
                "Find the greatsword in the far north-west"
            } else if !g.chests[1] {
                "Find the bow, south-east of the houses"
            } else {
                self.way_out()
            };
        }
        if g.kills == 0 {
            "Defeat a boar in the meadow"
        } else if g.parries == 0 {
            "Raise your guard {guard} just before an attack lands"
        } else if g.releases == 0 {
            "Attack {attack} after a parry to let the echo out"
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

    /// What to do in a town where nothing else is waiting.
    fn way_out(&self) -> &'static str {
        let closed = self.land().exits.iter().any(|e| !self.knows(&e.to));
        match (closed, self.guesses()) {
            (false, _) => "You know every way out of here",
            (_, true) => "You know one thing about a road. Find out another",
            _ => "Nobody here says how one leaves. Look around the arches, and listen",
        }
    }

    /// What the interact button would do here.
    pub fn nearby(&self) -> Option<&'static str> {
        let fallen = self.body.spirit;
        if self.over() {
            return (self.ended >= OVER_WAIT).then_some("Start a new game");
        }
        if let Some(t) = &self.talk {
            if t.last() && !t.asks.is_empty() {
                return None;
            }
            return Some(match (t.last(), fallen) {
                (false, _) => "Go on",
                _ if matches!(t.who, Speaker::Spot(_)) => "Go on",
                (true, true) => "Stand up",
                (true, false) => "Goodbye",
            });
        }
        if self.by_the_fire() {
            return Some(match (fallen, &self.yard) {
                (true, _) => "Wake at the fire",
                (_, Some(_)) => "Pick a shadow",
                _ if self.rested && !self.in_demo() => "Close your eyes and practise",
                _ => "Rest at the fire",
            });
        }
        if self.healer().is_some() {
            return Some("Talk to the healer");
        }
        if fallen {
            return None;
        }
        if let Some(does) = self.at_the_wall().or(self.at_the_tower()) {
            return Some(does);
        }
        if self.sign().is_some() {
            return Some("Look closer");
        }
        if let Some((_, spot)) = self.spot_first() {
            return Some(&spot.does);
        }
        if self.person().is_some() {
            return Some("Talk");
        }
        if self.shut_gate().is_some() {
            return Some("Talk through the gate");
        }
        if let Some((_, spot)) = self.spot() {
            return Some(&spot.does);
        }
        if self.slip_near().is_some() {
            return Some("Take the slip of paper");
        }
        if let Some(pick) = self.pickable() {
            return Some(pick);
        }
        self.chests()
            .any(|(at, open)| !open && self.body.at.dist(at) < 1.8)
            .then_some("Open the chest")
            .or_else(|| self.tool_use())
    }

    /// The living healer within reach.
    fn healer(&self) -> Option<usize> {
        let healers = &self.land().healers;
        let near = |who: &usize| healers[*who].dist(self.body.at) < 2.5;
        (0..healers.len()).filter(near).find(|who| self.unseen.lives(*who))
    }

    pub fn by_the_fire(&self) -> bool {
        // Whoever fell on a road needs a healer.
        let lifts = !self.body.spirit || self.body.gone == 0.0;
        let fire = self.land().fire.then_some(self.land().camp).or(self.tower_fire());
        lifts && self.evening.is_none() && fire.is_some_and(|f| f.dist(self.body.at) < 2.4)
    }

    /// Who is talking, and where they stand.
    pub fn speaker(&self) -> Option<(&'static str, V2)> {
        let land = self.land();
        self.talk.as_ref().map(|t| {
            let (name, at) = match t.who {
                Speaker::Healer(who) => ("Spirit healer", land.healers[who]),
                Speaker::Person(i) => (land.people[i].who.as_str(), land.people[i].at),
                Speaker::Spot(at) => ("", at),
            };
            (t.heard().0.unwrap_or(name), at)
        })
    }

    /// Whether a healer still lives in another town.
    fn help_in(&self, town: &str) -> bool {
        self.afar.get(town).is_none_or(|l| l.unseen.anyone())
    }

    /// Fallen, with nobody left who could help.
    pub fn over(&self) -> bool {
        let land = self.land();
        self.body.spirit
            && if land.road {
                // The last town is where a spirit wakes.
                !self.help_in(&land.exits[self.side].to)
            } else {
                !self.unseen.anyone()
            }
    }

    pub fn knows(&self, road: &str) -> bool {
        self.heard.ways.iter().any(|w| w == road)
    }

    /// The numbers of the places the player can go to from here.
    pub fn ways(&self) -> Vec<usize> {
        let land = self.land();
        let known = land.exits.iter().filter(|e| land.road || self.knows(&e.to));
        known.filter_map(|e| Land::named(&e.to)).map(Land::index).collect()
    }

    /// How much of the road lies behind the player, from 0 to 1.
    pub fn walked(&self) -> f32 {
        let exits = &self.land().exits;
        let (from, to) = (exits[self.side].at.x, exits[1 - self.side].at.x);
        (self.body.at.x - from) / (to - from)
    }

    /// Looks whether the player stands at the end of a road, and where it leads.
    fn watch_the_ways(&mut self) {
        self.notice = None;
        let land = self.land();
        let at = self.body.at;
        let near = |far: f32| land.exits.iter().position(|e| e.at.dist(at) < far);
        self.armed |= near(EXIT_FAR).is_none();
        if land.road && !self.body.spirit {
            let other = |f: &Enemy| f.foe == Foe::Bees && f.prey != Some(0);
            let begun =
                |f: &Enemy| !matches!(f.foe, Foe::Cart | Foe::Nadir) && f.in_fight() && !other(f);
            self.held =
                self.foes.iter().any(begun) || self.held && self.foes.iter().any(Enemy::opposes);
        }
        if land.road && self.body.spirit {
            // However far they came, whoever falls on a road wakes at the gate they left by.
            self.body.gone += STEP;
            if self.body.gone > FADES {
                self.back_to_town();
            }
            return;
        }
        let Some(exit) = near(EXIT_NEAR).filter(|_| self.armed).map(|i| &land.exits[i]) else {
            return;
        };
        let Some(there) = Land::named(&exit.to) else { return };
        if self.body.spirit {
            self.notice = Some("A spirit cannot go far. Find the healer first");
        } else if self.held && exit.to == land.exits[self.side].to {
            self.notice = Some("You can’t turn back while you’re in a fight");
        } else if self.shut(exit) {
            self.notice = Some("The gate is shut");
        } else if !land.road && !self.knows(&exit.to) {
            self.notice = Some("You don’t know this way, try asking around");
        } else if let Some(side) = there.exits.iter().position(|e| e.to == land.id) {
            self.leave(there.index(), there.exits[side].come, side);
        }
    }

    pub(crate) fn back_to_town(&mut self) {
        let land = self.land();
        let Some(town) = Land::named(&land.exits[self.side].to) else { return };
        let Some(side) = town.exits.iter().position(|e| e.to == land.id) else { return };
        self.leave(town.index(), town.exits[side].come, side);
    }

    pub(crate) fn leave(&mut self, place: usize, at: V2, side: usize) {
        self.leaving = Some((place, at, side));
        (self.talk, self.notice) = (None, None);
        self.events.push(Event::Leave { place });
    }

    /// The player enters another place. Everything there is as they left it, and
    /// whoever was defeated stays so.
    fn arrive(&mut self) {
        let Some((place, at, side)) = self.leaving.take() else { return };
        let here = Left { unseen: self.unseen.clone(), chests: self.goals.chests };
        self.afar.insert(self.land().id.clone(), here);
        let there = self.afar.remove(&lands()[place].id).unwrap_or_default();
        // Lies come along. Everything else belongs to the healers of a town.
        self.unseen = Unseen { lies: self.unseen.lies, ..there.unseen };
        self.goals.chests = there.chests;
        let facing = (lands()[place].mid - at).norm();
        let (health, spirit, gone) = (self.body.health, self.body.spirit, self.body.gone);
        self.body = Body { facing, spirit, gone, ..Body::new(keep_out(at, BODY), health) };
        (self.side, self.held, self.armed) = (side, false, false);
        if !lands()[place].road {
            self.heard.thrown.clear();
            self.heard.order.due = true;
        }
        (self.hand, self.blow, self.quiet) = (0.0, None, false);
        self.drops.clear();
        self.line = None;
        self.lay_out();
        self.fill();
        // Whoever comes back later comes back to this place, not to the last one.
        self.events.extend([Event::Arrived, Event::Saved]);
    }

    pub fn command(&mut self, c: Command) {
        self.obey(c);
        self.keep_out_of_saves();
    }

    /// Nothing that happens in the test level is ever saved.
    fn keep_out_of_saves(&mut self) {
        if self.in_demo() {
            self.events.retain(|e| *e != Event::Saved);
        }
    }

    fn obey(&mut self, c: Command) {
        match c {
            Command::Equip { id } => {
                let weapon = self.hero.bag.iter().any(|i| i.id == id && i.kind.fights());
                if weapon && self.clings() {
                    return;
                }
                self.hero.equip(id);
                self.body.act = Act::Free;
            }
            Command::Salvage { id } => {
                let at = |x: &Item| x.id == id && !x.kind.fishes();
                if let Some(i) = self.hero.bag.iter().position(at) {
                    let item = self.hero.bag.remove(i);
                    let r = salvage(item.rarity, &mut self.rng);
                    self.hero.scrap[r as usize] += 1;
                    self.got(format!("{r:?} scrap"));
                }
            }
            Command::Forge { rarity, kind } => {
                let Some(&r) = RARITIES.get(rarity) else { return };
                let k = match kind {
                    0 => self.hero.weapon.kind,
                    1 => *self.rng.pick(&WEAPONS),
                    2 => Kind::Armor,
                    _ => Kind::Charm,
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
            Command::Hold { seed } => self.hold_seed(seed),
            Command::Taste { seed } => self.eat_seed(seed),
            Command::Plant { seed } => self.plant(seed),
            Command::Gentle { on } => {
                self.gentle = on;
                return;
            }
            Command::Answer { n } => return self.answer(n),
            Command::Arrive => self.arrive(),
            Command::Stay => {
                if let Some((_, _, _)) = self.leaving.take() {
                    self.armed = false;
                }
            }
            Command::KnowAll => {
                let roads = lands().iter().filter(|l| l.road);
                self.heard.ways = roads.map(|l| l.id.clone()).collect();
            }
            Command::Go { place, at } => {
                if let Some(land) = lands().get(place).filter(|l| !l.exits.is_empty())
                    && !self.in_demo()
                {
                    let camp = land.camp + v2(1.8, 0.6);
                    let usual = if land.road { land.exits[0].come } else { camp };
                    self.leave(place, at.map_or(usual, |at| land.mid + at), 0);
                }
            }
            Command::Law { law } => self.put_together(law),
            Command::Yard => return self.close_eyes(),
            Command::Face { foe, other, bet } => return self.face(foe, other, bet),
            Command::Demo | Command::Return => {
                let rng = Rng::new(1);
                let fresh = World::new(1);
                let now = std::mem::replace(self, World { rng, ..fresh });
                *self = match now.aside {
                    Some(journey) => *journey,
                    None => World::demo(now),
                };
            }
            Command::Hunt { wish, two } => {
                if !self.in_demo() {
                    let watched = self.heard.watched.clone();
                    self.command(Command::Demo);
                    self.heard.watched = watched;
                }
                self.body.at = crate::land::keep_out(MEADOW.mid + v2(-9.0, 0.0), BODY);
                self.body.facing = v2(1.0, 0.0);
                self.hunt(wish, two);
            }
            Command::Begin { who } => return self.begin_again(who),
            Command::ForgetAll => {
                self.hero.known.clear();
                self.body.health = self.body.health.min(self.hero.max_health());
                self.body.echoes.truncate(self.hero.max_echoes());
            }
        }
        self.events.push(Event::Saved);
    }

    pub(crate) fn got(&mut self, text: String) {
        self.events.push(Event::Got { text });
    }

    // ---- one step -------------------------------------------------------

    pub fn step(&mut self, input: Input) {
        if self.leaving.is_some() {
            return;
        }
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
        self.move_lobs();
        self.move_foes();
        self.after_thirds();
        self.noise.1 = 0.0;
        self.move_shots();
        if !self.body.spirit {
            self.pick_up();
        }
        self.make_room();
        // Walking off or being attacked ends a conversation.
        if let Some((_, at)) = self.speaker()
            && (self.body.fight > 0.0 || at.dist(self.body.at) > 3.0)
        {
            self.talk = None;
        }
        if !self.over() {
            self.watch_the_ways();
            self.look_out();
            self.night_passes();
            self.evening_passes();
        }
        self.listen();
        self.come_along();
        self.remember();
        self.obey_laws();
        self.watch();
        let met = self.foes.iter().filter(|f| f.in_fight()).map(|f| f.foe);
        self.heard.met.extend(met);
        self.rested &= self.by_the_fire();
        self.expel();
        self.time_runs();
        self.notice =
            self.notice.or(self.hand_notice()).or(self.bag_notice()).or(self.tip.map(|t| t.0));
        self.blow_passes();
        self.guard_was = input.guard;
        self.attack_was = input.attack;
        self.keep_out_of_saves();
    }

    /// Two who talk stand a step apart. Whoever walked up too close steps back by themselves.
    fn make_room(&mut self) {
        if self.talk.as_ref().is_none_or(|t| matches!(t.who, Speaker::Spot(_))) {
            return;
        }
        let Some((_, other)) = self.speaker() else { return };
        let way = self.body.at - other;
        let short = APART - way.len();
        if short > 0.01 && self.body.fight == 0.0 {
            let way = if way.len() > 0.05 { way.norm() } else { self.body.facing * -1.0 };
            let was = self.body.at;
            self.body.at = go(was, was + way * short.min(2.2 * STEP), BODY);
            self.body.facing = way * -1.0;
            self.body.moving = 2.2;
        }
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
            .map(|f| (f.at.dist(self.body.at), self.seems(f)))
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
        let input = self.fish(input);
        let input = self.hunted(input);
        let m = self.hero.moves();
        // Beside somebody peaceful a press lowers the weapon. Only holding it strikes.
        let calm = matches!(self.body.act, Act::Free);
        let beside = self.beside().filter(|_| calm);
        match beside {
            Some(i) => {
                self.raise_hand(i, input.attack);
                self.body.queued = false;
            }
            None if !input.attack => self.hand = 0.0,
            None => {}
        }
        let pressed = input.attack && !self.attack_was && beside.is_none();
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
        b.wrote &= b.fight > 0.0;
        b.after_dodge = (b.after_dodge - STEP).max(0.0);
        b.after_kill = (b.after_kill - STEP).max(0.0);
        b.chain_left = (b.chain_left - STEP).max(0.0);
        if b.chain_left == 0.0 {
            b.chain = 0;
        }
        b.pace = (b.pace - STEP).max(0.0);
        b.flow_left = (b.flow_left - STEP).max(0.0);
        if b.flow_left == 0.0 {
            (b.flow, b.last, b.combo) = (0, None, 0);
        }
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
        if self.hero.supper == Some(Seed::WaterNut) && b.health < 0.4 * max_health {
            b.health += 2.5 * STEP;
        }
        if b.stamina_rest == 0.0 {
            let rate = if self.hero.knows("deep_breath") { 31.0 } else { 24.0 };
            let rate = if self.hero.supper == Some(Seed::Turnhead) { rate * 1.5 } else { rate };
            b.stamina = (b.stamina + rate * STEP).min(100.0);
        }

        if input.eat && self.hero.meals > 0 && self.body.health < max_health {
            self.hero.meals -= 1;
            let feast = self.hero.has(Trait::Feast);
            self.body.healing += if feast { 60.0 } else { 40.0 } * self.meal();
            if feast {
                self.body.stamina = 100.0;
            }
            self.events.push(Event::Ate);
        }
        if input.throw {
            self.throw_seed(self.aim(&input));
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
                self.body.queued = false;
                self.body.act = Act::Dodge { t: 0.0, dir };
                self.noted(Habit::Dodging);
                self.make_noise(3.0);
            }
        } else if raised && !locked {
            self.guard_up();
            let parry = self.body.parry_rest == 0.0;
            self.body.parry_rest = PARRY_REST;
            self.body.act = Act::Guard { t: 0.0, parry };
            // The guard goes up in a dash, as long as there is breath for it. Whoever stands
            // still before an enemy holds their ground instead of running into it.
            let steers = input.mv.len() > 0.1;
            let near = |f: &Enemy| f.in_fight() && f.at.dist(self.body.at) < 14.0;
            if (steers || !self.foes.iter().any(near)) && self.spend(GLIDE_COST) {
                let dir = if steers { input.mv.norm() } else { self.body.facing };
                self.body.push = dir * GLIDE;
                self.body.after_dodge = 0.5;
            }
        }

        let b = &mut self.body;
        if b.air > 0.0 {
            b.air += STEP;
            if b.air > JUMP_TIME {
                b.air = 0.0;
                self.events.push(Event::Landed);
            }
        } else if input.jump && !locked && b.sunk == 0.0 {
            b.air = STEP;
            self.events.push(Event::Jumped);
        }

        if let Some(i) = input.ability {
            // Leaps go where you walk; the rest turns to the enemy.
            let walk = i == crate::abilities::LEAP && input.mv.len() > 0.1;
            let aim = if walk { input.mv.norm() } else { self.aim(&input) };
            self.use_ability(i, aim);
        }

        // A press during a move is remembered and plays as soon as the move is over.
        if pressed && !matches!(self.body.act, Act::Free | Act::Charging { .. }) {
            self.body.queued = true;
        }
        let was = self.body.at;
        // Flow makes every blow quicker.
        self.body.at += self.body.push * STEP;
        self.body.push = self.body.push * 0.88;
        let quick = STEP * (1.0 + 0.08 * self.body.flow as f32);
        let running = input.sprint && input.mv.len() > 0.1;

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
                if pressed || self.body.queued {
                    self.body.queued = false;
                    self.attack(&input, running);
                }
            }
            Act::Light { t, landed, blow } => {
                // Only a courier shoots at full running speed.
                slow = if self.hero.who == Who::Courier && m.ranged { 1.0 } else { 0.35 };
                // Two knives are quicker with every blow.
                let more = if self.hero.weapon.kind == Kind::Knives { blow } else { 0 };
                let quick = quick * self.body.haste * (1.0 + 0.15 * more as f32);
                let round = blow == 2;
                let there = t >= m.light_time * 0.35;
                let late = round && there && !landed && self.late(self.body.late, input.attack);
                self.body.late = if late { self.body.late + STEP } else { self.body.late };
                let t = if late { t } else { t + quick };
                let mut landed = landed;
                // Each blow carries the body a little further, never into the enemy.
                let at = self.body.at;
                let ahead = at + self.body.facing * 0.9;
                let blocked = self.foes.iter().any(|f| f.at.dist(ahead) < f.size());
                if !landed && !m.ranged && !blocked {
                    self.body.at += self.body.facing * (0.6 * quick / (m.light_time * 0.35));
                }
                if !landed && !late && t >= m.light_time * 0.35 {
                    landed = true;
                    self.body.haste = 1.0;
                    self.noted(if m.ranged { Habit::Far } else { Habit::Normal });
                    self.make_noise(if self.hero.weapon.kind == Kind::Bell { 12.0 } else { 4.0 });
                    if round {
                        self.goals.rounds += 1;
                        self.body.now = Move::Round;
                        self.deeds.more = self.late_blow(self.body.late);
                        self.third(&m);
                        (self.deeds.more, self.body.late) = (0.0, 0.0);
                        self.body.queued |= self.once_more();
                    } else {
                        self.body.now = Move::Chain;
                        let more = self.on_the_run();
                        self.strike(m.light_mult * more, m.light_reach, m.arc, false);
                    }
                }
                self.body.act = if t < m.light_time {
                    Act::Light { t, landed, blow }
                } else if self.body.queued {
                    Act::Free
                } else if input.attack {
                    // Held at the end of a chain, the charge is half done already.
                    Act::Charging { t: if blow == 1 { m.charge_time * 0.5 } else { 0.0 } }
                } else {
                    Act::Free
                };
            }
            Act::Dash { t, dir, run } => {
                slow = 0.0;
                // A greatsword sweeps on for longer than a blade.
                let (speed, time, ..) = match run {
                    true => weapons::run(self.hero.weapon.kind),
                    false => (14.0, 0.22, 0.0, 0.0),
                };
                self.body.at += dir * (speed * STEP);
                let t = t + STEP;
                self.cut();
                self.body.act = if t < time { Act::Dash { t, dir, run } } else { Act::Free };
                if t >= time {
                    if run && self.hero.weapon.kind == Kind::Staff {
                        // Over them, and round again.
                        self.body.facing = dir * -1.0;
                    }
                    self.bury();
                }
            }
            Act::Follow { t, foe } => {
                slow = 0.0;
                let goal = self.foes.iter().find(|f| f.id == foe).map(|f| (f.at, f.foe));
                let t = t + STEP;
                self.body.act = Act::Follow { t, foe };
                match goal {
                    Some((at, kind)) if t < 0.4 => {
                        let to = at - self.body.at;
                        self.body.facing = to.norm();
                        if to.len() > kind.stats().size + BODY + 0.5 {
                            self.body.at += to.norm() * (16.0 * STEP);
                        } else {
                            self.start_attack();
                        }
                    }
                    _ => self.body.act = Act::Free,
                }
            }
            Act::Charging { t } => {
                slow = 0.45;
                self.body.facing = self.aim(&input);
                let t = t + quick;
                if input.attack {
                    self.body.act = Act::Charging { t };
                } else if t >= self.aims(m.charge_time) && self.spend(20.0) {
                    self.body.late = self.aimed(t, m.charge_time) - 1.0;
                    self.body.act = Act::Heavy { t: 0.0, landed: false };
                } else {
                    // Let go too early: a quick attack instead of nothing.
                    self.start_attack();
                }
            }
            Act::Heavy { t, landed } => {
                slow = 0.45;
                let t = t + STEP;
                let mut landed = landed;
                if !landed && t >= 0.12 {
                    landed = true;
                    self.make_noise(8.0);
                    self.nail_up();
                    let echo = !self.body.echoes.is_empty();
                    self.body.now = if echo { Move::Echo } else { Move::Charged };
                    self.noted(if m.ranged { Habit::Far } else { Habit::Charged });
                    self.body.finisher = self.body.flow == FLOW;
                    let arc = self.charged_arc(&m);
                    // Two knives at once, or the edge, the flat and the ground.
                    let times = match self.hero.weapon.kind {
                        Kind::Knives => 2,
                        Kind::Greatsword => 3,
                        _ => 1,
                    };
                    for _ in 0..times {
                        let more = 1.0 + std::mem::take(&mut self.body.late);
                        self.strike(m.heavy_mult * more / times as f32, m.heavy_reach, arc, true);
                    }
                    self.release(usize::MAX);
                    if std::mem::take(&mut self.body.finisher) {
                        (self.body.flow, self.body.last) = (0, None);
                    }
                }
                self.body.act = if t < 0.45 { Act::Heavy { t, landed } } else { Act::Free };
            }
            Act::Dodge { t, dir } => {
                slow = 0.0;
                let far = if self.tastes(Seed::DrumBean) { 14.0 } else { 11.5 };
                self.body.at += dir * (far * (1.0 - 0.6 * t / DODGE_TIME) * STEP);
                let t = t + STEP;
                self.body.act = if t < DODGE_TIME { Act::Dodge { t, dir } } else { Act::Free };
                if t >= DODGE_TIME {
                    self.body.after_dodge = 0.25;
                }
            }
            Act::Guard { t, parry } => {
                slow = 0.4;
                let t = t + STEP;
                let hold = if m.blocks { input.guard } else { t < 0.32 };
                self.body.act = if hold { Act::Guard { t, parry } } else { Act::Free };
                // Straight from a parry into the counter-attack.
                if pressed && self.body.primed > 0.0 {
                    self.body.queued = false;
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
        // Water pulls at the legs, and where it is deep there is no way back for long.
        let wade = if self.body.air > 0.0 { 0.0 } else { self.land().wade(was) };
        if wade > 0.0 {
            slow *= if wade > SHALLOW { 0.3 } else { 0.75 };
        }
        let slow = slow * self.past_speed();
        let mut speed = 5.0 * slow * self.body.tempo();
        if input.sprint && push > 0.1 && self.body.act == Act::Free {
            let in_fight = self.body.fight > 0.0;
            if !in_fight || self.body.stamina > 1.0 {
                speed = 7.5 * slow * self.body.tempo().max(1.0);
                self.make_noise(5.0);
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
        self.body.at = go(was, self.body.at, BODY);
        self.sink(wade);
        self.trip();
    }

    /// Nobody can swim. Whoever gets out of the deep at once is only wet.
    fn sink(&mut self, before: f32) {
        if self.body.air > 0.0 {
            return;
        }
        let wade = self.land().wade(self.body.at);
        if before == 0.0 && wade > 0.0 {
            self.events.push(Event::Splash { deep: false });
        }
        if wade <= SHALLOW {
            self.body.sunk = 0.0;
            return;
        }
        if self.body.sunk == 0.0 {
            self.events.push(Event::Splash { deep: true });
        }
        self.body.sunk += STEP;
        if self.body.sunk > DROWN {
            self.events.push(Event::Drowned);
            self.fall();
        }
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

    pub(crate) fn make_noise(&mut self, far: f32) {
        if far > self.noise.1 {
            self.noise = (self.body.at, far);
        }
    }

    /// The attack button went down: which blow fits the moment?
    fn attack(&mut self, input: &Input, running: bool) {
        let dodged = std::mem::take(&mut self.body.after_dodge) > 0.0;
        let aim = self.aim(input);
        if running && !dodged && self.hero.weapon.kind == Kind::Smith && self.body.primed == 0.0 {
            self.body.facing = aim;
            if self.body.chain_left < 0.3 {
                self.body.chain_left = 1.1;
                self.body.now = Move::Run;
                self.make_noise(4.0);
                self.throw_hammer(aim, self.hero.strength() * 1.2);
            }
            return;
        }
        if self.body.primed == 0.0 && !self.hero.moves().ranged && (dodged || running) {
            let walks = input.mv.len() > 0.1;
            let dir = if walks && !dodged { input.mv.norm() } else { aim };
            self.body.facing = dir;
            self.body.cut.clear();
            self.body.now = if dodged { Move::Dash } else { Move::Run };
            self.body.act = Act::Dash { t: 0.0, dir, run: !dodged };
            if !dodged {
                self.noted(Habit::Running);
            }
            self.goals.dashes += dodged as u32;
            self.make_noise(4.0);
            self.events.push(Event::Dash);
            return;
        }
        self.body.facing = aim;
        // A bow shoots at a full run, without slowing down.
        if running && self.hero.moves().ranged && self.body.primed == 0.0 {
            if self.body.chain_left < 0.75 {
                self.body.chain_left = 1.1;
                self.body.now = Move::Run;
                self.make_noise(4.0);
                let m = self.hero.moves();
                self.strike(m.light_mult, m.light_reach, 0.0, false);
            }
            return;
        }
        // On from one that fell to the next.
        if self.body.after_kill > 0.0 && !self.hero.moves().ranged {
            let at = self.body.at;
            let next = self
                .foes
                .iter()
                .filter(|f| (2.0..5.5).contains(&f.at.dist(at)))
                .filter(|f| (f.at - at).norm().dot(aim) > 0.7)
                .min_by(|a, b| a.at.dist(at).total_cmp(&b.at.dist(at)));
            if let Some(f) = next {
                self.body.act = Act::Follow { t: 0.0, foe: f.id };
                return;
            }
        }
        self.start_attack();
    }

    /// A dash hits everyone it passes, once.
    fn cut(&mut self) {
        let run = self.body.now == Move::Run;
        let (wide, mult) = match weapons::run(self.hero.weapon.kind) {
            (_, _, wide, mult) if run => (wide, mult),
            _ => (0.95, 1.2),
        };
        for i in 0..self.foes.len() {
            let (id, near) = {
                let f = &self.foes[i];
                (f.id, f.at.dist(self.body.at) < f.size() + wide)
            };
            if near && !self.body.cut.contains(&id) {
                self.body.cut.push(id);
                self.hit_foe(i, self.hero.strength() * mult, false, 0.5, Shape::Rush);
                if run {
                    self.ran_into(i);
                }
            }
        }
    }

    fn start_attack(&mut self) {
        if self.body.primed > 0.0 {
            self.body.primed = 0.0;
            self.body.act = Act::Heavy { t: 0.0, landed: false };
            return;
        }
        let blow = self.body.chain;
        self.body.chain = (blow + 1) % 3;
        self.body.chain_left = 1.1;
        self.body.act = Act::Light { t: 0.0, landed: false, blow };
    }

    pub(crate) fn strike(&mut self, mult: f32, reach: f32, arc: f32, heavy: bool) {
        let round = arc > 3.0;
        self.events.push(Event::Swing { heavy, round });
        // With nothing in the hands there are only the hands.
        let fists = if self.body.bound.empty > 0.0 { 0.3 } else { 1.0 };
        let damage = self.hero.strength() * mult * fists;
        let (from, facing) = (self.body.at, self.body.facing);
        self.strike_anvil(reach);
        if !heavy {
            self.tear_down();
        }
        self.strike_coin(reach, arc);
        if self.hero.moves().ranged {
            // A bow's third shot is three arrows.
            let fan: &[f32] = if round { &[-0.3, 0.0, 0.3] } else { &[0.0] };
            for turn in fan {
                let id = self.id();
                let dir = V2::from_angle(facing.angle() + turn);
                self.shots.push(Shot {
                    id,
                    at: from + dir * 0.6,
                    vel: dir * 17.0,
                    radius: 0.22,
                    damage,
                    left: reach / 17.0,
                    friendly: true,
                    pierce: heavy && self.hero.weapon.kind != Kind::Sling,
                    seek: heavy && self.hero.weapon.kind == Kind::Sling,
                    bounces: if heavy && self.hero.weapon.kind == Kind::Sling { 2 } else { 0 },
                    home: Home::Never,
                    shape: None,
                    already_hit: vec![],
                });
            }
            return;
        }
        let mut hit = vec![];
        for i in 0..self.foes.len() {
            let f = &self.foes[i];
            let ahead = in_arc(from, facing, reach, arc, f.at, f.size());
            if ahead || !heavy && !round && self.behind(f, reach) {
                hit.push(i);
                let (more, shove) = self.lands(i, reach, heavy);
                let damage = damage * more * if ahead { 1.0 } else { 0.6 };
                let (push, by) = match (heavy, round) {
                    (true, _) => (1.0, Shape::Slam),
                    (_, true) => (3.4, Shape::Slam),
                    _ => (1.0, Shape::Rush),
                };
                self.hit_foe(
                    i,
                    damage,
                    heavy,
                    push * if round && !heavy { 1.0 } else { shove },
                    by,
                );
                if round && self.hero.knows("wide_arc") && !self.foes[i].foe.heavy() {
                    self.foes[i].mood = Mood::Staggered { t: 0.9 };
                }
            }
        }
        if self.hero.weapon.kind == Kind::Scythe {
            // The more one cut meets, the faster the next.
            self.body.haste = 1.0 + 0.15 * hit.len().min(5) as f32;
        }
        if heavy {
            self.after_charged(reach, hit);
        }
        self.bury();
    }

    /// A coin that is struck flies back to whoever laid it.
    fn strike_coin(&mut self, reach: f32, arc: f32) {
        let (from, facing) = (self.body.at, self.body.facing);
        let hit = |d: &Drop| match d.loot {
            Loot::Coin(who) => in_arc(from, facing, reach.min(3.0), arc, d.at, 0.3).then_some(who),
            _ => None,
        };
        let Some(who) = self.drops.iter().find_map(hit) else { return };
        self.drops.retain(|d| !matches!(d.loot, Loot::Coin(w) if w == who));
        if let Some(f) = self.foes.iter_mut().find(|f| f.id == who) {
            (f.gift, f.mood) = (Gift::Refused, Mood::Staggered { t: 2.0 });
            self.events.push(Event::Crash { at: f.at });
        }
    }

    /// A blow landed. Only a move unlike the one before adds to the flow.
    fn flow(&mut self) {
        let b = &mut self.body;
        b.flow_left = 4.0;
        b.pace = PACE;
        b.combo += 1;
        if MILESTONES.contains(&b.combo) {
            self.events.push(Event::Combo { count: b.combo });
        }
        // Starting the same chain over is nothing new either.
        let again = b.last == Some(Move::Round) && b.now == Move::Chain;
        if again || b.last == Some(b.now) {
            return;
        }
        b.last = Some(b.now);
        if b.flow < FLOW && !b.finisher {
            b.flow += 1;
            if b.flow == FLOW {
                self.events.push(Event::Flow);
            }
        }
    }

    /// Lets out stored echoes, oldest first.
    pub(crate) fn release(&mut self, most: usize) {
        let count = most.min(self.body.echoes.len());
        let shapes: Vec<Shape> = self.body.echoes.drain(..count).map(|e| e.shape).collect();
        if shapes.is_empty() {
            return;
        }
        self.goals.releases += 1;
        let at = self.body.at;
        let loud = if self.hero.knows("loud") { 1.4 } else { 1.0 };
        self.release_as(&shapes, self.hero.strength() * loud);
        let all_three = [Shape::Rush, Shape::Bolt, Shape::Slam].iter().all(|s| shapes.contains(s));
        if all_three && self.hero.knows("chorus") {
            self.body.healing += 20.0;
        }
        self.events.push(Event::Released { at, shapes });
        self.bury();
    }

    /// Blows in the shapes of enemy attacks.
    pub(crate) fn release_as(&mut self, shapes: &[Shape], power: f32) {
        let (at, facing) = (self.body.at, self.body.facing);
        for &shape in shapes {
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
                        if self.foes[i].at.dist(at) < ECHO_SLAM_RADIUS + self.foes[i].size() {
                            self.hit_foe(i, power * 1.4, true, 2.5, Shape::Slam);
                        }
                    }
                }
            }
        }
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
            bounces: 0,
            home: Home::Never,
            shape: Some(shape),
            already_hit: vec![],
        });
    }

    /// `by` is the kind of blow, for those who learn from it.
    pub(crate) fn hit_foe(&mut self, i: usize, damage: f32, heavy: bool, push: f32, by: Shape) {
        self.flow();
        if std::mem::take(&mut self.body.bound.sorry) {
            // So sorry. It goes wide.
            self.events.push(Event::Blocked { at: self.foes[i].at });
            return;
        }
        if self.answered(i, by) {
            return;
        }
        let (spread, before) = (0.95 + 0.1 * self.rng.unit(), self.past_blow(i));
        let f = &mut self.foes[i];
        if f.foe == Foe::Bees {
            // Nothing to hit. They are only gone for a moment.
            f.mood = Mood::Staggered { t: 2.0 };
            return;
        }
        if f.foe == Foe::Notekeeper {
            f.mood = if f.mood == Mood::Idle { Mood::Chase } else { f.mood };
            let now = self.body.now;
            let known = f.notes.iter().position(|n| n.0 == now).unwrap_or_else(|| {
                f.notes.push((now, 0));
                f.notes.len() - 1
            });
            f.notes[known].1 += 1;
            if f.notes[known].1 > 3 {
                // It has read this one before.
                let at = f.at;
                f.at += v2(-f.facing.y, f.facing.x) * 0.5;
                self.events.push(Event::Blocked { at });
                return;
            }
        }
        let mut d = damage * spread * before;
        if self.body.finisher {
            d *= 2.0;
        }
        if f.health >= f.max_health && self.hero.has(Trait::FirstBlood) {
            d *= 2.0;
        }
        if f.health >= f.max_health && self.hero.supper == Some(Seed::Pepperpod) {
            d += 12.0;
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
        // Hard enough to throw somebody out of line, or a cloud off somebody.
        let knocks = heavy || push > 2.0 || matches!(self.body.act, Act::Dash { .. });
        let puff = f.veiled.then_some(f.at);
        if f.veiled {
            // Light blows only raise more dust.
            d *= if knocks { 1.0 } else { 0.15 };
            f.veiled = !knocks;
        }
        if f.foe == Foe::Even {
            d = self.share(i, d);
        }
        let f = &mut self.foes[i];
        let amount = (d / f.long).round().max(1.0);
        f.health -= amount;
        f.knit = 0.0;
        let dealt = amount;
        if !f.foe.heavy() && f.foe != Foe::Cart {
            f.push = (f.at - self.body.at).norm() * (if heavy { 6.0 } else { 2.5 } * push);
        }
        if f.mood == Mood::Idle && !matches!(f.foe, Foe::Listener | Foe::Cart) {
            f.mood = Mood::Chase;
        }
        if knocks && matches!(f.foe, Foe::Even | Foe::Flourling) {
            f.push = (f.at - self.body.at).norm() * 10.0;
            f.mood = Mood::Staggered { t: 1.3 };
            f.loose = true;
        }
        if f.foe == Foe::Nodder {
            f.learned = Some(by);
        }
        if std::mem::take(&mut f.loot) {
            self.hero.meals += 1;
            self.events.push(Event::Got { text: "the stolen meal".into() });
        }
        self.dealt(dealt);
        self.copy_blow(Some(i), dealt);
        self.body.tally += 1;
        self.events.extend(puff.map(|at| Event::Puff { at }));
        let f = &self.foes[i];
        self.body.fight = 4.0;
        self.events.push(Event::Hit { at: f.at, amount: amount as u32, heavy });
    }

    /// The Evens that stand in line with each other, from left to right.
    fn in_line(&self) -> Vec<usize> {
        let evens = (0..self.foes.len())
            .filter(|&k| self.foes[k].foe == Foe::Even && !self.foes[k].loose)
            .filter(|&k| self.foes[k].health > 0.0);
        evens.collect()
    }

    /// Evens in line take an equal part of every blow. Out of line, one takes it double.
    fn share(&mut self, i: usize, damage: f32) -> f32 {
        let line = self.in_line();
        if !line.contains(&i) || line.len() < 2 {
            return damage * 2.0;
        }
        let part = damage / line.len() as f32;
        for k in line.into_iter().filter(|k| *k != i) {
            self.foes[k].health -= part;
            if self.foes[k].mood == Mood::Idle {
                self.foes[k].mood = Mood::Chase;
            }
            self.events.push(Event::Hit { at: self.foes[k].at, amount: part as u32, heavy: false });
        }
        part
    }

    /// Removes the defeated and hands out what they carried.
    pub(crate) fn bury(&mut self) {
        let mut i = 0;
        while i < self.foes.len() {
            if self.foes[i].health <= 0.0 && self.foes[i].foe == Foe::Nadir {
                self.settle_hunt(true);
            }
            if self.foes[i].health > 0.0 {
                i += 1;
                continue;
            }
            let f = self.foes.remove(i);
            if self.yard.is_some() {
                // Only a shadow. It leaves nothing behind.
                self.events.push(Event::Died { at: f.at, foe: f.foe });
                if f.foe.straw() {
                    self.fall_apart(&f);
                }
                continue;
            }
            self.goals.kills += 1;
            if !f.foe.straw() {
                self.strike_off(f.foe, f.home);
            }
            self.body.after_kill = 1.0;
            self.body.stamina = (self.body.stamina + 15.0).min(100.0);
            if f.foe.straw() {
                self.fall_apart(&f);
                self.events.push(Event::Saved);
                continue;
            }
            // A crow without its partner has seen enough.
            if f.foe == Foe::Crow {
                for other in self.foes.iter_mut().filter(|o| o.foe == Foe::Crow) {
                    other.mood = Mood::Flee { t: 3.0 };
                }
            }
            if f.foe == Foe::Cart {
                let gone = |o: &&mut Enemy| o.foe == Foe::Bees && o.home.dist(f.home) < 1.0;
                self.foes.iter_mut().filter(gone).for_each(|o| o.mood = Mood::Flee { t: 3.0 });
            }
            self.drops.retain(|d| !matches!(d.loot, Loot::Coin(who) if who == f.id));
            self.events.push(Event::Died { at: f.at, foe: f.foe });
            if f.foe == Foe::Warden {
                self.goals.warden = true;
                self.shots.retain(|s| s.friendly);
                self.drop_item(f.at + v2(-0.8, 0.5), Kind::Charm, Rarity::Epic);
                self.drop_item(f.at + v2(0.8, 0.5), Kind::Armor, Rarity::Rare);
            } else if let Some((kind, story)) = self.carried_here().filter(|_| f.pack == LEADER) {
                self.drop_item(f.at, kind, Rarity::Legendary);
                if let Some(Loot::Item(i)) = self.drops.last_mut().map(|d| &mut d.loot) {
                    i.past = Some(Past::new(story));
                }
            } else if self.rng.chance(self.tuning.loot_chance) {
                let kind = Kind::any(&mut self.rng);
                let roll = self.rng.unit();
                let rarity = match roll {
                    r if r < 0.05 => Rarity::Rare,
                    r if r < 0.35 => Rarity::Uncommon,
                    _ => Rarity::Common,
                };
                self.drop_item(f.at, kind, rarity);
            } else {
                let id = self.id();
                for _ in 0..self.past_coins() {
                    self.drops.push(Drop { id, at: f.at, loot: Loot::Scrap(Rarity::Common) });
                }
            }
            self.gain(f.foe.stats().xp);
            self.settle();
            self.events.push(Event::Saved);
        }
    }

    pub(crate) fn gain(&mut self, xp: u32) {
        self.hero.xp += xp;
        while self.hero.xp >= self.hero.xp_needed() {
            self.hero.xp -= self.hero.xp_needed();
            self.hero.level += 1;
            if !self.body.spirit {
                self.body.health = self.hero.max_health();
            }
            self.events.push(Event::LevelUp { level: self.hero.level });
        }
    }

    pub(crate) fn drop_item(&mut self, at: V2, kind: Kind, rarity: Rarity) {
        let id = self.id();
        let item = Item::make(id, kind, rarity, self.hero.level, &mut self.rng);
        self.drops.push(Drop { id, at: keep_out(at, 0.3), loot: Loot::Item(item) });
    }

    fn interact(&mut self) {
        if let Some(mut t) = self.talk.take() {
            if !t.last() || !t.asks.is_empty() {
                // At the end somebody waits for an answer.
                t.line += !t.last() as usize;
                self.talk = Some(t);
                return;
            }
            if let Some(Step::Look(i)) = t.step {
                return self.looked(i);
            }
            let who = match t.who {
                Speaker::Healer(who) => who,
                Speaker::Person(_) | Speaker::Spot(_) => return,
            };
            if self.body.spirit {
                self.unseen.lift(who);
                self.stand_up(self.hero.max_health() * self.tuning.lifted_health);
                self.events.push(Event::Lifted { at: self.body.at });
                self.events.push(Event::Saved);
            } else {
                self.unseen.chats[who] += 1;
                self.events.push(Event::Saved);
            }
            return;
        }
        if self.by_the_fire() && !self.body.spirit {
            if self.yard.is_some() {
                return self.events.push(Event::Yard);
            }
            if self.rested && !self.in_demo() {
                self.close_eyes();
                return self.events.push(Event::Yard);
            }
        }
        if self.by_the_fire() {
            if self.body.spirit {
                self.unseen.walk_back();
                self.stand_up(self.hero.max_health());
            }
            self.rest();
            self.rested = true;
            self.events.push(Event::Rested);
            return;
        }
        if let Some(who) = self.healer() {
            self.body.facing = (self.land().healers[who] - self.body.at).norm();
            let words = self.unseen.words(who, self.body.spirit);
            self.talk = Some(Talk::new(Speaker::Healer(who), words));
            return;
        }
        if self.body.spirit {
            return;
        }
        if self.use_the_wall() || self.use_the_tower() {
            return;
        }
        if let Some(exit) = self.sign() {
            self.look_closer(exit);
            return;
        }
        let beside = self.spot_first();
        if let Some(i) = self.person().filter(|_| beside.is_none()) {
            self.body.facing = (self.land().people[i].at - self.body.at).norm();
            self.talk = Some(self.greet(i));
            self.events.push(Event::Saved);
            return;
        }
        if let Some(exit) = self.shut_gate() {
            self.talk = Some(self.at_the_gate(exit));
            return;
        }
        if let Some((i, spot)) = self.spot() {
            self.body.facing = (spot.at - self.body.at).norm();
            self.talk = Some(self.look_at(i, spot));
            return;
        }
        if let Some(slip) = self.slip_near() {
            self.take_slip(slip);
            return;
        }
        if let Some((n, seed)) = self.patch() {
            self.pick(n, seed);
            return;
        }
        if let Some(t) = self.remains() {
            self.talk = Some(t);
            return;
        }
        for (i, &(at, kind, rarity)) in self.land().chests.iter().enumerate() {
            if !self.goals.chests[i] && self.body.at.dist(at) < 1.8 {
                self.goals.chests[i] = true;
                self.drop_item(at + v2(0.0, 1.1), kind, rarity);
                return self.events.push(Event::Saved);
            }
        }
        if self.tool_use().is_some() {
            self.swap_tool();
        }
    }

    /// The key of something in this town.
    pub(crate) fn key(&self, of: &str) -> String {
        format!("{}/{of}", self.land().id)
    }

    fn stand_up(&mut self, health: f32) {
        self.body = Body { facing: self.body.facing, ..Body::new(self.body.at, health.ceil()) };
    }

    fn begin_again(&mut self, who: Who) {
        // The numbering goes on, so nothing new is taken for something old.
        let (rng, next_id) = (self.rng.clone(), self.next_id);
        if let Some(journey) = self.aside.take() {
            *self = World::demo(*journey);
            self.events.push(Event::Rested);
            return;
        }
        *self =
            World::from_save(Save { hero: Hero::new(who), rng, next_id, ..World::new(1).save() });
        self.events.extend([Event::Began, Event::Saved]);
    }

    /// Falling takes nothing away while a healer lives. Enemies lose interest and recover, and
    /// those already defeated stay so.
    fn fall(&mut self) {
        if let Some(y) = &mut self.yard {
            (y.down, self.body.health) = (true, 1.0);
            return;
        }
        if self.sleep_it_off() || self.lose_the_evening() {
            return;
        }
        self.stand_up(0.0);
        (self.body.spirit, self.body.gone) = (true, 0.0);
        self.talk = None;
        self.held = false;
        self.shots.clear();
        for f in &mut self.foes {
            f.mood = Mood::Idle;
            f.step = 0;
            f.health = f.max_health;
            f.learned = None;
        }
        self.events.push(if self.over() { Event::Over } else { Event::Fell });
        self.events.push(Event::Saved);
    }

    pub(crate) fn rest(&mut self) {
        self.body.health = self.hero.max_health();
        self.body.stamina = 100.0;
        self.body.healing = 0.0;
        self.body.fight = 0.0;
        self.hero.meals = self.hero.meals.max(self.hero.max_meals());
        self.cook();
        self.unseen.mend();
        self.sleep_on_it();
        self.grow();
        self.fill();
        self.events.push(Event::Saved);
    }

    // ---- enemies --------------------------------------------------------

    /// On a dangerous road a group attacks together, and the next one hears it.
    fn rouse(&mut self) {
        let danger = self.land().danger;
        if danger == 0 || self.body.spirit {
            return;
        }
        let awake = |f: &&Enemy| f.pack > 0 && f.in_fight();
        let up = self.foes.iter().filter(awake).count();
        let most = [0, 6, 9][danger as usize];
        let mut packs: Vec<u8> = self.foes.iter().filter(awake).map(|f| f.pack).collect();
        // Nearly done with one group, there is a moment to breathe before the next.
        self.hush = if self.held && up <= 1 { self.hush + STEP } else { 0.0 };
        if self.hush > NEXT_PACK {
            let here = self.body.at;
            let near = self.foes.iter().filter(|f| f.pack > 0 && !f.in_fight());
            let near = near.map(|f| (f.at.dist(here), f.pack)).filter(|f| f.0 < HEARD);
            packs.extend(near.min_by(|a, b| a.0.total_cmp(&b.0)).map(|f| f.1));
            self.hush = 0.0;
        }
        let here = self.body.at;
        let idle = self.foes.iter_mut().filter(|f| !f.in_fight() && f.foe != Foe::Cart);
        for f in idle.filter(|f| packs.contains(&f.pack)).take(most - up.min(most)) {
            f.mood = Mood::Chase;
            f.wait = 0.5 + 0.35 * (f.id % 5) as f32;
            if f.foe == Foe::Listener {
                (f.spot, f.wait) = (Some(here), 8.0);
            }
        }
    }

    fn move_foes(&mut self) {
        self.rouse();
        let mut i = 0;
        while i < self.foes.len() {
            let was = self.foes[i].at;
            self.move_foe(i);
            if self.foes[i].stuck > 0.0 {
                // A burr holds on to everything it touches.
                let f = &mut self.foes[i];
                f.stuck -= STEP;
                f.at = was + (f.at - was) * 0.45;
            }
            self.foes[i].pace = self.foes[i].at.dist(was) / STEP;
            i += 1;
        }
        // Who ran away does not come back either.
        let gone = |f: &Enemy| f.mood == Mood::Flee { t: 0.0 };
        let left: Vec<_> = self.foes.iter().filter(|f| gone(f)).map(|f| (f.foe, f.home)).collect();
        left.into_iter().for_each(|(foe, home)| self.strike_off(foe, home));
        self.foes.retain(|f| !gone(f));
        self.settle();
        self.knit();
        // Keep them from standing inside each other.
        for a in 0..self.foes.len() {
            for b in a + 1..self.foes.len() {
                let gap = self.foes[a].at - self.foes[b].at;
                let want = self.foes[a].size() + self.foes[b].size();
                let light = |k: usize| matches!(self.foes[k].foe, Foe::Bees | Foe::Cart);
                if gap.len() < want && !light(a) && !light(b) {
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
        // One attacks at a time, on dangerous roads two or three, and of a crowd half. The
        // others circle and wait for their turn.
        let busy = |f: &Enemy| matches!(f.mood, Mood::Windup { .. } | Mood::Rushing { .. });
        let around = |f: &&Enemy| f.in_fight() && f.at.dist(target) < CROWD;
        let crowd = self.foes.iter().filter(around).count() * 3 / 5;
        let at_once = crowd.max(1 + self.land().danger as usize);
        let taken =
            self.foes.iter().enumerate().filter(|(k, f)| *k != i && busy(f)).count() >= at_once;
        match (self.foes[i].foe, self.foes[i].mood) {
            (Foe::Cart, _) => return self.foes[i].mood = Mood::Idle,
            (Foe::Bees, Mood::Idle | Mood::Chase) => return self.swarm(i, taken),
            (Foe::Giftbearer, Mood::Idle) => self.offer(i),
            (Foe::Nadir, _) if self.stalk(i) => return,
            (Foe::LongShadow, _) if self.lengthen(i) => return,
            (Foe::Later, _) if self.put_off(i) => return,
            _ => {}
        }
        if self.foes[i].bound.sent > 0.0 {
            // Off home, as it says on the door. It will be back.
            let f = &mut self.foes[i];
            f.facing = (f.at - target).norm();
            let (at, size) = (f.at + f.facing * (f.foe.stats().speed * STEP), f.size());
            f.at = keep_out(at, size);
            return;
        }
        // On a road nobody gives up before the fight is over.
        let held = self.held;
        let noise = self.noise;
        let healers = [0, 1].map(|who| self.land().healer(who));
        let row = (self.foes[i].foe == Foe::Even).then(|| self.row(i, target));
        let wet = self.land().wet(self.foes[i].at);
        let twin = self.twin(i).map(|k| self.foes[k].at);
        let shaky = self.seen_from();
        let sad = 1.0 - self.body.health / self.hero.max_health();
        let f = &mut self.foes[i];
        let (mut stats, size, damage) = (f.foe.stats(), f.size(), f.damage());
        if f.foe == Foe::ThereThere {
            stats.speed += 3.2 * sad.clamp(0.0, 1.0);
        }
        if f.foe == Foe::Listener {
            // It sees nothing. It only ever goes to where a sound came from.
            if noise.1 > 0.0 && noise.0.dist(f.at) < noise.1 + size {
                f.spot = Some(noise.0);
                f.wait = 6.0;
            }
            f.wait = (f.wait - STEP).max(0.0);
        }
        let target = f.spot.filter(|_| f.foe == Foe::Listener).unwrap_or(target);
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
                if f.foe == Foe::Listener {
                    if f.spot.is_some() {
                        f.mood = Mood::Chase;
                    }
                } else if f.foe == Foe::Stook {
                    // Only a haystack, until somebody cuts it.
                } else if matches!(f.foe, Foe::Giftbearer | Foe::Notekeeper) {
                    // They only look, until something happens.
                    if dist < stats.sight {
                        f.facing = to.norm();
                    }
                } else if dist < stats.sight + if f.foe.heavy() { shaky } else { 0.0 } {
                    f.mood = Mood::Chase;
                }
            }
            Mood::Chase if f.foe == Foe::Listener => {
                f.facing = to.norm();
                if f.spot.is_none() || f.wait == 0.0 {
                    f.spot = None;
                    f.mood = Mood::Idle;
                } else if dist < 1.6 {
                    f.mood = Mood::Windup { shape: Shape::Slam, t: 0.0 };
                } else {
                    f.at += f.facing * (stats.speed * STEP);
                }
            }
            Mood::Chase => {
                f.facing = to.norm();
                f.wait = (f.wait - STEP).max(0.0);
                let bare = f.foe == Foe::Flourling && !f.veiled;
                if bare && f.wait == 0.0 && !wet && dist < stats.sight + 2.0 {
                    // Up goes the dust, and for a moment nothing else happens.
                    f.veiled = true;
                    f.wait = 1.4;
                    self.events.push(Event::Puff { at: f.at });
                }
                let ready = match f.foe {
                    Foe::Warden => true,
                    // It never starts. It gives back what it was shown.
                    Foe::Nodder if f.pack == 0 => f.learned.is_some() && !taken,
                    // The next from the left, and only out of the line.
                    Foe::Even => !taken && f.wait == 0.0 && !f.loose && row.is_some_and(|r| r.1),
                    _ => !taken && f.wait == 0.0,
                };
                let far = !f.foe.straw() || dist > stats.sight;
                if far
                    && (!held || f.foe.straw())
                    && f.home.dist(target) > stats.sight + 9.0
                    && f.gift != Gift::Taken
                {
                    // Gave up the chase: back home and whole again.
                    f.mood = Mood::Idle;
                    f.health = f.max_health;
                    f.step = 0;
                    (f.loose, f.veiled) = (false, false);
                } else if dist < f.reach() && ready {
                    f.mood = Mood::Windup { shape: f.next_shape(), t: 0.0 };
                    if f.foe == Foe::Crow {
                        self.events.push(Event::Caw);
                    }
                } else if let Some((place, _)) = row {
                    // Back to its place in the line, where it is safe.
                    let way = place - f.at;
                    let hurry = if f.loose { 1.8 } else { 1.0 };
                    f.at += way.norm() * (stats.speed * hurry * STEP).min(way.len());
                    f.loose &= way.len() > 0.6;
                } else if f.veiled && f.wait > 0.0 {
                    // Hidden, and waiting for the dust to settle.
                } else if let Some(twin) = twin.filter(|_| !ready) {
                    // Back to the other half, unless somebody is in the way.
                    f.facing = (twin - f.at).norm();
                    f.at += f.facing * (stats.speed * 0.75 * STEP).min(twin.dist(f.at));
                } else if !ready && dist < f.ring() + 1.0 {
                    // Round the player at a distance, always the same way.
                    let side = if f.id.is_multiple_of(2) { 1.0 } else { -1.0 };
                    let round = v2(-f.facing.y, f.facing.x) * side;
                    let out = f.facing * (dist - f.ring()).clamp(-1.0, 1.0);
                    f.at += (round * 0.7 + out).norm() * (stats.speed * 0.75 * STEP);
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
                    self.let_fall(i, shape);
                }
            }
            Mood::Flee { t } => {
                f.facing = (f.at - target).norm();
                if self.body.spirit {
                    f.facing = v2(1.0, 0.0);
                }
                f.at += f.facing * (stats.speed * 1.15 * STEP);
                // At the end it is gone, with whatever it carries.
                f.mood = Mood::Flee { t: (t - STEP).max(0.0) };
            }
            Mood::Rushing { t, landed, mut grazed } => {
                f.at += f.facing * (RUSH_SPEED * STEP);
                let t = t + STEP;
                let mut zone = f.zone(Shape::Rush);
                // Only what is left of the charge counts.
                zone.long = (RUSH_SPEED * (RUSH_TIME - t)).max(0.0);
                let (at, facing) = (f.at, f.facing);
                let met = [0, 1].map(|who| !grazed[who] && healers[who].dist(at) < zone.reach);
                grazed = [0, 1].map(|who| grazed[who] || met[who]);
                f.mood = if t < RUSH_TIME {
                    Mood::Rushing { t, landed, grazed }
                } else {
                    f.after_rush()
                };
                // A boar cannot turn. Whatever stands in its way stops it.
                let stuck = f.foe == Foe::Boar && hard(at, size + 0.05);
                if stuck {
                    f.mood = Mood::Staggered { t: 1.5 };
                    self.events.push(Event::Crash { at });
                }
                let mut parried = false;
                if !landed && dist < zone.reach {
                    if let Mood::Rushing { landed, .. } = &mut f.mood {
                        *landed = true;
                    }
                    let off = zone.off(at, facing, target);
                    let before = self.body.health;
                    parried = self.hit_player(damage, off, Shape::Rush, Some(i));
                    let thief = stats.name == Foe::Crow.stats().name;
                    if thief && self.body.health < before && self.hero.meals > 0 {
                        self.hero.meals -= 1;
                        self.foes[i].loot = true;
                        self.foes[i].mood = Mood::Flee { t: 3.0 };
                        self.events.push(Event::Stole);
                    }
                }
                if matches!(self.foes[i].foe, Foe::Boar | Foe::Stook | Foe::Shock) {
                    self.bowl_over(i);
                }
                for who in (0..2).filter(|who| met[*who] && !parried) {
                    self.hit_healer(who, damage, zone.off(at, facing, healers[who]));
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
        let room = size + BODY + 0.1;
        let passing = matches!(self.body.act, Act::Dash { .. });
        if gap.len() < room && !passing && !matches!(f.mood, Mood::Rushing { .. }) {
            f.at = target + gap.norm() * room;
        }
        let step = stats.speed * STEP;
        let was = f.at;
        f.at = keep_out(f.at, size);
        // Pushed straight back by a tree or a rock: go around it instead.
        if f.mood == Mood::Chase && (f.at - was).dot(to.norm()) < -0.7 * step {
            f.at = keep_out(f.at + v2(-to.y, to.x).norm() * step, size);
        }
    }

    /// A Giftbearer bows and lays a coin down. Left alone, it gives up after a while.
    fn offer(&mut self, i: usize) {
        let (at, hero) = (self.foes[i].at, self.body.at);
        let to = hero - at;
        let id = self.id();
        let f = &mut self.foes[i];
        f.wait = (f.wait - STEP).max(0.0);
        match f.gift {
            Gift::Kept if to.len() < 5.0 && !self.body.spirit => {
                (f.gift, f.wait) = (Gift::Laid, 9.0);
                let at = keep_out(at + to.norm() * 1.6, 0.3);
                self.drops.push(Drop { id, at, loot: Loot::Coin(f.id) });
            }
            Gift::Laid if f.wait == 0.0 => {
                f.gift = Gift::Refused;
                let who = f.id;
                self.drops.retain(|d| !matches!(d.loot, Loot::Coin(w) if w == who));
            }
            _ => {}
        }
    }

    /// Where this Even belongs in the line, and whether it is its turn.
    fn row(&self, i: usize, target: V2) -> (V2, bool) {
        let line: Vec<usize> = (0..self.foes.len())
            .filter(|&k| self.foes[k].foe == Foe::Even && self.foes[k].in_fight())
            .collect();
        // The others hold the line for whoever is out of it.
        let held = self.in_line();
        let held = if held.is_empty() { &line } else { &held };
        let sum = held.iter().fold(V2::default(), |a, &k| a + self.foes[k].at);
        let n = line.len().max(1) as f32;
        let to = (target - sum * (1.0 / held.len().max(1) as f32)).norm();
        let slot = line.iter().position(|k| *k == i).unwrap_or(0) as f32;
        let across = v2(-to.y, to.x);
        let (ring, aside) = (self.foes[i].ring(), (slot - (n - 1.0) * 0.5) * 1.5);
        let place = if n > 3.0 {
            // A long line bends, so that its ends reach the player too.
            let (s, c) = (aside / ring.max(1.0)).sin_cos();
            target - to * (ring * c) + across * (ring * s)
        } else {
            target - to * ring + across * aside
        };
        let before = |k: &&usize| (self.foes[**k].step, **k) < (self.foes[i].step, i);
        (place, line.iter().filter(before).count() < (line.len() / 3).max(1))
    }

    /// A charging boar knocks other enemies out of its way.
    fn bowl_over(&mut self, i: usize) {
        let (at, size) = (self.foes[i].at, self.foes[i].size());
        for k in (0..self.foes.len()).filter(|k| *k != i) {
            let f = &mut self.foes[k];
            let hit = f.at.dist(at) < size + f.size() + 0.1;
            let hit = hit && f.foe != Foe::Bees;
            if hit && !matches!(f.mood, Mood::Staggered { .. }) && !f.foe.heavy() {
                f.health -= 12.0;
                f.push = (f.at - at).norm() * 7.0;
                f.mood = Mood::Staggered { t: 1.2 };
            }
        }
    }

    /// The end of a windup: the attack happens.
    fn let_fall(&mut self, i: usize, shape: Shape) {
        let (at, facing, foe, enraged) = {
            let f = &self.foes[i];
            (f.at, f.facing, f.foe, f.enraged())
        };
        let more = if self.foes[i].gift == Gift::Taken { 1.5 } else { 1.0 };
        let damage = self.foes[i].damage() * more;
        self.seen = Some(shape);
        if foe == Foe::Nadir {
            self.followed(shape);
        }
        self.foes[i].mood = Mood::Recover { t: if enraged { 0.6 } else { 1.0 } };
        self.foes[i].wait = match foe {
            Foe::Crow => 1.5,
            Foe::Flourling => 0.8,
            _ => 0.6,
        };
        // It jumps out of its cloud, or out of the line, and can be met there.
        self.foes[i].veiled = false;
        if foe == Foe::Even {
            self.foes[i].loose = true;
            // The more there are, the faster they take turns.
            let evens = || self.foes.iter().filter(|f| f.foe == Foe::Even && f.in_fight());
            let wait = 2.2 * (3.0 / evens().count().max(1) as f32).min(1.0).powi(2);
            self.foes.iter_mut().filter(|f| f.foe == Foe::Even).for_each(|f| f.wait = wait);
        }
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
                        bounces: 0,
                        home: Home::Never,
                        shape: Some(shape),
                        already_hit: vec![],
                    });
                }
            }
            Shape::Slam => {
                let zone = self.foes[i].zone(shape);
                self.events.push(Event::Ring { at, radius: zone.reach, friendly: false });
                // Blind rage does not choose: whoever stands there is hit too.
                if foe == Foe::Listener {
                    self.foes[i].spot = None;
                    for k in (0..self.foes.len()).filter(|k| *k != i) {
                        let off = zone.off(at, facing, self.foes[k].at);
                        if off < 1.0 {
                            self.foes[k].health -= (damage * strength(off)).round();
                            self.foes[k].mood = Mood::Staggered { t: 1.2 };
                        }
                    }
                }
                let off = zone.off(at, facing, self.body.at);
                let parried = off < 1.0 && self.hit_player(damage, off, shape, Some(i));
                for who in (0..2).filter(|_| !parried) {
                    self.hit_healer(who, damage, zone.off(at, facing, self.land().healer(who)));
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
    pub(crate) fn hit_player(
        &mut self,
        damage: f32,
        off: f32,
        shape: Shape,
        by: Option<usize>,
    ) -> bool {
        let damage = damage * self.tuning.middle * strength(off);
        // The outermost edge is as good as a miss.
        if self.body.spirit || damage < 0.5 {
            return false;
        }
        self.body.fight = 4.0;
        self.line = None;
        let at = self.body.at;
        let mut window = self.tuning.parry_window;
        if self.hero.knows("open_ear") {
            window *= 1.4;
        }
        window *= self.past_parry();
        if let Some(i) = by.filter(|i| std::mem::take(&mut self.foes[*i].bound.sorry)) {
            self.events.push(Event::Blocked { at: self.foes[i].at });
            return false;
        }
        let harder = 1.0 + self.tuning.per_level * (self.hero.level - 1) as f32;
        let mut through = self.tuning.enemy_damage * harder * self.hero.softness();
        let warded = self.body.ward > 0.0;
        match self.body.act {
            Act::Leap { .. } => return false,
            // What runs along the ground passes beneath.
            _ if shape == Shape::Slam && self.body.high() > 0.45 => return false,
            Act::Dodge { t, .. } if t < DODGE_SAFE => {
                if self.hero.has(Trait::SlipEcho) {
                    self.store_echo(shape);
                }
                return false;
            }
            act if warded || matches!(act, Act::Guard { t, parry: true } if t <= window) => {
                self.body.ward = 0.0;
                self.met_blow(true, window);
                self.goals.parries += 1;
                self.noted(Habit::Parrying);
                self.store_echo(shape);
                self.body.primed = PRIMED;
                self.body.parry_rest = 0.0;
                if self.hero.has(Trait::SecondWind) {
                    self.body.stamina = (self.body.stamina + 35.0).min(100.0);
                }
                if let Some(i) = by {
                    let t = if self.foes[i].foe.heavy() { 1.0 } else { 1.8 };
                    self.foes[i].mood = Mood::Staggered { t };
                }
                self.events.push(Event::Parried { at, shape });
                self.after_parry();
                return true;
            }
            Act::Guard { .. } if self.hero.moves().blocks && self.body.stamina > 5.0 => {
                self.met_blow(false, window);
                through *= 0.3;
                self.body.stamina = (self.body.stamina - 18.0).max(0.0);
                self.body.stamina_rest = 0.8;
                self.events.push(Event::Blocked { at });
                self.body.haste = 1.5;
            }
            Act::Charging { .. } if self.hero.knows("steady") => {
                self.met_blow(false, window);
                through *= 0.7;
            }
            Act::Charging { .. } | Act::Heavy { .. } => self.met_blow(false, window),
            _ => {
                self.met_blow(false, window);
                self.body.act = Act::Hurt { t: 0.25 };
            }
        }
        let amount = (damage * through).round().max(1.0);
        self.body.health -= amount;
        let hugs = by.is_some_and(|i| self.foes[i].foe == Foe::ThereThere);
        if hugs && !matches!(self.body.act, Act::Guard { .. }) {
            self.body.netted = crate::hunter::HELD;
        }
        if self.hero.has(Trait::Notebook) && !std::mem::replace(&mut self.body.wrote, true) {
            self.store_echo(shape);
            if let Some(e) = self.body.echoes.last_mut() {
                e.left = 10.0;
            }
        }
        self.body.healing = 0.0;
        (self.body.flow, self.body.last, self.body.combo) = (0, None, 0);
        self.events.push(Event::Hurt { at, amount: amount as u32 });
        if self.body.bound.copies > 0.0 {
            self.copy_blow(None, amount);
        }
        if self.body.health <= 0.0 {
            if !self.settle_hunt(false) {
                self.fall();
            }
        } else {
            self.slip();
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
        if self.talk.as_ref().is_some_and(|t| t.who == Speaker::Healer(who)) {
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
                    .filter(|f| !s.already_hit.contains(&f.id))
                    .min_by(|a, b| a.at.dist(s.at).total_cmp(&b.at.dist(s.at)))
                    .map(|f| self.seems(f))
                    .filter(|at| at.dist(s.at) < 9.0);
                if let Some(at) = near {
                    let speed = s.vel.len();
                    s.vel = (s.vel + (at - s.at).norm() * (speed * 6.0 * STEP)).norm() * speed;
                }
            }
            s.at += s.vel * STEP;
            if s.home == Home::Later && s.left <= 0.0 {
                s.home = Home::Now;
                s.already_hit.clear();
            }
            if s.home == Home::Now {
                // Back to the hand, past everybody once more.
                let back = self.body.at - s.at;
                if back.len() < 0.8 {
                    return false;
                }
                (s.vel, s.left) = (back.norm() * 17.0, 1.0);
            }
            if s.left <= 0.0 || !Land::at(s.at).inside(s.at) {
                return false;
            }
            let wave = s.friendly && s.shape == Some(Shape::Rush);
            if !wave && hard(s.at, 0.0) {
                return false;
            }
            if !s.friendly {
                let reach = s.radius + BODY;
                if self.body.at.dist(s.at) < reach {
                    if self.caught(s.vel, s.damage) {
                        return false;
                    }
                    // What counts is how close to the player it would have passed.
                    let zone = Zone { long: reach, reach };
                    let off = zone.off(s.at, s.vel.norm(), self.body.at);
                    self.hit_player(s.damage, off, Shape::Bolt, None);
                    return false;
                }
                for (who, at) in Land::at(s.at).healers.iter().copied().enumerate() {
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
                let seems = self.seems(f);
                if seems.dist(f.at) > 0.9 && seems.dist(s.at) < s.radius + f.size() {
                    // Only the cloak.
                    self.events.push(Event::Puff { at: seems });
                    return false;
                }
                if f.health <= 0.0
                    || s.already_hit.contains(&f.id)
                    || f.at.dist(s.at) > s.radius + f.size()
                {
                    continue;
                }
                s.already_hit.push(f.id);
                // An arrow from far away falls harder.
                let arrow = s.shape.is_none() && self.hero.weapon.kind == Kind::Bow;
                let far = arrow && self.foes[i].at.dist(self.body.at) > 8.0;
                let damage = s.damage * if far { 1.5 } else { 1.0 };
                self.hit_foe(i, damage, s.pierce, 0.6, Shape::Bolt);
                if s.bounces > 0 {
                    s.bounces -= 1;
                    s.left = 0.7;
                } else if !s.pierce {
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

    /// Said beside loot for as long as there is no room for it.
    fn bag_notice(&self) -> Option<&'static str> {
        let full = self.hero.bag.len() >= BAG_SIZE;
        let lies = |d: &Drop| matches!(d.loot, Loot::Item(_)) && d.at.dist(self.body.at) < 4.0;
        (full && !self.body.spirit && self.drops.iter().any(lies))
            .then_some("Your bag is full. Salvage something first {bag}")
    }

    fn pick_up(&mut self) {
        let pull = if self.hero.has(Trait::Magnet) { 9.0 } else { 2.6 };
        let at = self.body.at;
        let mut drops = std::mem::take(&mut self.drops);
        drops.retain_mut(|d| {
            let full = matches!(d.loot, Loot::Item(_)) && self.hero.bag.len() >= BAG_SIZE;
            let dist = d.at.dist(at);
            // A coin has to be picked up on purpose.
            let pull = if matches!(d.loot, Loot::Coin(_)) { 0.8 } else { pull };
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
                    self.goals.sword |= item.junk;
                    self.hero.bag.push(item.clone());
                }
                Loot::Scrap(r) => {
                    self.got(format!("{r:?} scrap"));
                    self.hero.scrap[*r as usize] += 1;
                }
                Loot::Find(key) => self.found(key),
                Loot::Coin(from) => {
                    self.got("a shining coin, worth one Rare scrap".into());
                    self.hero.scrap[Rarity::Rare as usize] += 1;
                    if let Some(f) = self.foes.iter_mut().find(|f| f.id == *from) {
                        (f.gift, f.mood) = (Gift::Taken, Mood::Chase);
                    }
                }
            }
            self.events.push(Event::Saved);
            false
        });
        self.drops = drops;
    }
}
