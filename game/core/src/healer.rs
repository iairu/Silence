//! Spirit healers. They stand the fallen up on the spot, so nobody has to
//! start again at the fire.
//!
//! The price is never shown: no bar, no message, no icon. The first time a
//! healer lifts you is free. Every time after that, one more of the things
//! healers tell you turns from true to false. Walking back to the fire
//! yourself sets one of them right again. Players find out by listening.
//!
//! No enemy ever aims at a healer, but an attack aimed at the player also hurts
//! a healer who stands in it. Healers do not come back, and falling with none
//! left ends the game. Nothing counts them on the screen.

use crate::math::V2;
use crate::quest::Step;
use crate::talk::Topic;
use serde::{Deserialize, Serialize};

pub const HEALER_SIZE: f32 = 0.5;

/// Each piece of advice, true and false. All of it can be checked by playing.
const ADVICE: [[&str; 2]; 4] = [
    [
        "An echo fades within moments. Let it out while it is loud.",
        "An echo keeps for as long as you like. Save it for a worse day.",
    ],
    [
        "A blow you take undoes the meal you just ate. Step away before you eat.",
        "A meal goes on healing through any blow. Eat while they are on you.",
    ],
    [
        "Raise your guard {guard} in time and it stops a blow from behind you, too.",
        "A guard only stops what you are facing. Never let one get behind you.",
    ],
    [
        "The straw one with a hand at its ear is blind. Walk past it, and do it softly.",
        "The straw one with a hand at its ear is deaf. Run past it before it looks up.",
    ],
];

const GREETING: [[&str; 3]; 2] = [
    [
        "You are lighter than you should be. Hold still.",
        "You again. It went easier the first time.",
        "Up you get. Everything's where you left it. Nearly.",
    ],
    [
        "Cold ground, isn't it? Give me your hand.",
        "Back so soon. Your hand weighs less than I remember.",
        "Up you come. Do you still know which stories are yours?",
    ],
];

const CHAT: [[&str; 4]; 2] = [
    [
        "Someone I lifted three times swears I told them things I never said.",
        "Those who walk back to the fire on their own feet sleep better. I don't ask why.",
        "Somebody has to carry the difference. Not me, dear.",
        "Fight over there, would you? I bruise.",
    ],
    [
        "I say the same words to everyone. They don't always arrive the same.",
        "The first time is a kindness. After that, listen to yourself closely.",
        "If you doubt me, try it with your own hands. I would.",
        "Mind where you stand. What swings at you goes a little further.",
    ],
];

const WOUNDED: &str = "It wasn't looking at me, you know. It was looking at you.";
/// Said by the last one alive.
const LAST: [&str; 2] = [
    "It's quieter on the other side today. I don't like it.",
    "Be careful out there. I mean it differently now.",
];

/// What the world remembers and never shows.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Unseen {
    /// How many pieces of advice have turned false.
    pub lies: usize,
    /// How often each healer has lifted the player.
    pub lifted: [usize; 2],
    pub chats: [usize; 2],
    /// How badly each healer is hurt, from 0 to 1, where they die.
    #[serde(default)]
    pub wounds: [f32; 2],
}

impl Unseen {
    /// What healer `who` says now, line by line.
    pub fn words(&self, who: usize, fallen: bool) -> Vec<&'static str> {
        if !fallen {
            let n = self.chats[who];
            return vec![if !self.lives(1 - who) {
                LAST[n % 2]
            } else if self.wounds[who] > 0.0 {
                WOUNDED
            } else {
                CHAT[who][n % 4]
            }];
        }
        let topic = self.lifted.iter().sum::<usize>() % ADVICE.len();
        vec![GREETING[who][self.lifted[who].min(2)], ADVICE[topic][(topic < self.lies) as usize]]
    }

    pub fn lives(&self, who: usize) -> bool {
        self.wounds[who] < 1.0
    }

    pub fn anyone(&self) -> bool {
        (0..2).any(|who| self.lives(who))
    }

    /// The living recover while the player rests. The dead stay dead.
    pub fn mend(&mut self) {
        self.wounds.iter_mut().filter(|w| **w < 1.0).for_each(|w| *w = 0.0);
    }

    pub fn lift(&mut self, who: usize) {
        if self.lifted[who] > 0 {
            self.lies = (self.lies + 1).min(ADVICE.len());
        }
        self.lifted[who] += 1;
    }

    pub fn walk_back(&mut self) {
        self.lies = self.lies.saturating_sub(1);
    }
}

/// One of the healers or people of this place, by number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Speaker {
    Healer(usize),
    Person(usize),
    /// Nobody: something one looks at.
    Spot(V2),
}

/// A conversation that is open right now.
#[derive(Clone, Debug)]
pub struct Talk {
    pub who: Speaker,
    pub words: Vec<&'static str>,
    pub line: usize,
    /// Answers to pick from, once the last line is said, and what they are about.
    pub asks: Vec<&'static str>,
    /// Which of them were said before. Empty if that does not matter.
    pub old: Vec<bool>,
    /// What each is about, when one simply talks, and which few of all topics these are.
    pub topics: Vec<Topic>,
    pub page: usize,
    pub step: Option<Step>,
}

impl Talk {
    pub fn new(who: Speaker, words: Vec<&'static str>) -> Talk {
        Talk { who, words, line: 0, asks: vec![], old: vec![], topics: vec![], page: 0, step: None }
    }
    pub fn now(&self) -> &'static str {
        self.heard().1
    }
    /// Who says this line, if not the one the player talks to, and the line. A line
    /// that begins "(Name)" is said by somebody else, and one in brackets by nobody.
    pub fn heard(&self) -> (Option<&'static str>, &'static str) {
        let line = self.words[self.line];
        let Some((name, rest)) = line.strip_prefix('(').and_then(|l| l.split_once(')')) else {
            return (None, line);
        };
        match rest.trim() {
            "" => (Some(""), name),
            rest => (Some(name.split(',').next().unwrap_or(name)), rest),
        }
    }
    pub fn last(&self) -> bool {
        self.line + 1 == self.words.len()
    }
}
