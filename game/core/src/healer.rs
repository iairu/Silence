//! Spirit healers. They stand the fallen up on the spot, so nobody has to
//! start again at the fire.
//!
//! The price is never shown: no bar, no message, no icon. The first time a
//! healer lifts you is free. Every time after that, one more of the things
//! healers tell you turns from true to false. Walking back to the fire
//! yourself sets one of them right again. Players find out by listening.

use crate::math::{V2, v2};
use serde::{Deserialize, Serialize};

/// Both are out of sight of every enemy.
pub const HEALERS: [V2; 2] = [v2(6.5, 15.8), v2(2.5, -15.8)];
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
        "Raise your guard in time and it stops a blow from behind you, too.",
        "A guard only stops what you are facing. Never let one get behind you.",
    ],
    [
        "The Warden opens with a charge, and strikes the ground right after.",
        "The Warden opens by striking the ground, and charges right after.",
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

const CHAT: [[&str; 3]; 2] = [
    [
        "Someone I lifted three times swears I told them things I never said.",
        "Those who walk back to the fire on their own feet sleep better. I don't ask why.",
        "Somebody has to carry the difference. Not me, dear.",
    ],
    [
        "I say the same words to everyone. They don't always arrive the same.",
        "The first time is a kindness. After that, listen to yourself closely.",
        "If you doubt me, try it with your own hands. I would.",
    ],
];

/// What the world remembers and never shows.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Unseen {
    /// How many pieces of advice have turned false.
    pub lies: usize,
    /// How often each healer has lifted the player.
    pub lifted: [usize; 2],
    pub chats: [usize; 2],
}

impl Unseen {
    /// What healer `who` says now, line by line.
    pub fn words(&self, who: usize, fallen: bool) -> Vec<&'static str> {
        if !fallen {
            return vec![CHAT[who][self.chats[who] % 3]];
        }
        let topic = self.lifted.iter().sum::<usize>() % ADVICE.len();
        vec![GREETING[who][self.lifted[who].min(2)], ADVICE[topic][(topic < self.lies) as usize]]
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

/// A conversation that is open right now.
#[derive(Clone, Debug)]
pub struct Talk {
    pub who: usize,
    pub words: Vec<&'static str>,
    pub line: usize,
}

impl Talk {
    pub fn now(&self) -> &'static str {
        self.words[self.line]
    }
    pub fn last(&self) -> bool {
        self.line + 1 == self.words.len()
    }
}
