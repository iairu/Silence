//! The training yard. Whoever has rested by a fire can close their eyes and is there: a fence,
//! a bench, and shadows of everything they have met. Nothing in it is real, apart from the
//! coins one bets against Bertil.

use crate::enemy::{Enemy, Foe, Mood};
use crate::items::Rarity;
use crate::land::MEADOW;
use crate::math::v2;
use crate::player::{Act, Body};
use crate::world::{Event, World};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

/// Bets for one day, and the most one can put on each.
pub const BETS: u8 = 3;
pub const STAKE: u32 = 50;
/// Not worth a shadow: parts of others, and those one cannot fight.
const NEVER: [Foe; 6] = [Foe::Shock, Foe::Sheaf, Foe::Bees, Foe::Cart, Foe::Nadir, Foe::LongShadow];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Bet {
    Scratch,
    Ten,
    OneHand,
    OtherWay,
    WithThat,
    Both,
    Blind,
}
pub const ALL_BETS: [Bet; 7] =
    [Bet::Scratch, Bet::Ten, Bet::OneHand, Bet::OtherWay, Bet::WithThat, Bet::Both, Bet::Blind];

impl Bet {
    /// What Bertil calls it, what one has to do, and how many times the stake it pays.
    pub fn about(self) -> (&'static str, &'static str, u32) {
        match self {
            Bet::Scratch => ("Not a scratch", "Beat it without being hit", 3),
            Bet::Ten => ("Ten coins says you can’t", "Beat it before I’ve finished my tea", 2),
            Bet::OneHand => ("One hand", "Only quick blows, nothing else", 2),
            Bet::OtherWay => ("The other way round", "Only with what a parry gives back", 4),
            Bet::WithThat => ("With that?", "Beat it with something off the rubbish heap", 3),
            Bet::Both => ("Both of them", "Two shadows at once", 4),
            Bet::Blind => ("Blind", "Without the red edges", 2),
        }
    }
}

/// How the last guard was timed, in seconds.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Beat {
    Early(f32),
    Right(f32),
    Late(f32),
}

#[derive(Clone, Debug, Default)]
pub struct Yard {
    /// What stands there now, or stood there last.
    pub shadow: Option<Foe>,
    pub time: f32,
    pub dealt: f32,
    pub hits: u32,
    pub beat: Option<Beat>,
    pub bet: Option<(Bet, u32)>,
    /// Seconds until the tea is finished.
    pub limit: f32,
    pub said: &'static str,
    /// A fight is going on.
    pub on: bool,
    /// Seconds since the last hit taken, and whether a charge was held on purpose.
    hurt: f32,
    charged: bool,
    /// Nobody falls here. It only ends.
    pub(crate) down: bool,
}

impl World {
    /// Everything that has been met and can be fought here.
    pub fn met(&self) -> BTreeSet<Foe> {
        let heard = self.aside.as_ref().map_or(&self.heard, |w| &w.heard);
        // Older journeys only know who was beaten.
        let beaten = heard.beaten.iter().flat_map(|(place, marks)| {
            let land = crate::land::Land::named(place);
            marks.iter().filter_map(move |m| land?.foes.get(m.parse::<usize>().ok()?).map(|f| f.0))
        });
        let all = heard.met.iter().copied().chain(beaten);
        all.filter(|f| !NEVER.contains(f)).collect()
    }

    /// Closes the eyes by a fire, or opens them again.
    pub(crate) fn close_eyes(&mut self) {
        if self.yard.is_some() || !self.in_demo() && self.by_the_fire() && !self.body.spirit {
            let inside = self.yard.is_some();
            self.command(crate::world::Command::Demo);
            if !inside {
                let said = "Back again? Sit down. Or don’t. Pick something and hit it.";
                self.yard = Some(Yard { said, ..Yard::default() });
                self.foes.clear();
            }
        }
    }

    /// Puts a shadow there, and with a bet on it if there is one.
    pub(crate) fn face(&mut self, foe: Foe, other: Option<Foe>, bet: Option<(Bet, u32)>) {
        let met = self.met();
        if self.yard.is_none() || !met.contains(&foe) || other.is_some_and(|o| !met.contains(&o)) {
            return;
        }
        let bet = match bet {
            Some((bet, stake)) if self.takes(bet, stake, other) => Some((bet, stake)),
            Some(_) => return,
            None => None,
        };
        if let (Some((_, stake)), Some(journey)) = (bet, &mut self.aside) {
            journey.hero.scrap[Rarity::Uncommon as usize] -= stake;
            journey.heard.bets += 1;
        }
        let health = self.hero.max_health();
        self.body = Body { facing: v2(1.0, 0.0), ..Body::new(MEADOW.mid + v2(-13.0, 6.0), health) };
        self.hero.meals = self.hero.max_meals();
        (self.shots, self.drops) = (vec![], vec![]);
        self.ground.clear();
        self.foes.clear();
        // Fence posts only ever come in threes.
        let many = |f: Foe| if f == Foe::Even { 3 } else { 1 };
        let all =
            (0..many(foe)).map(|_| foe).chain(other.into_iter().flat_map(|o| vec![o; many(o)]));
        for (n, foe) in all.enumerate() {
            let at = MEADOW.mid + v2(-6.6 + 0.4 * n as f32, 5.2 + 1.6 * n as f32);
            let mut shadow = Enemy::new(self.id(), foe, at, self.tuning.enemy_health);
            shadow.mood =
                if matches!(foe, Foe::Listener | Foe::Stook | Foe::Giftbearer | Foe::Notekeeper) {
                    Mood::Idle
                } else {
                    Mood::Chase
                };
            self.foes.push(shadow);
        }
        let tough: f32 = self.foes.iter().map(|f| f.health).sum();
        let limit = 6.0 + tough / (self.hero.strength() / self.hero.moves().light_time * 0.45);
        let said = match bet {
            Some((Bet::Ten, _)) => "The kettle’s off. Go.",
            Some((Bet::WithThat, _)) => "With THAT? Oh, this’ll be lovely.",
            Some(_) => "I’ve seen better. Go on.",
            None => "Nobody’s counting. Well, I am.",
        };
        self.yard = Some(Yard {
            shadow: Some(foe),
            bet,
            limit: limit.round(),
            said,
            on: true,
            hurt: 9.0,
            ..Yard::default()
        });
    }

    /// Whether Bertil takes this bet.
    fn takes(&self, bet: Bet, stake: u32, other: Option<Foe>) -> bool {
        let Some(journey) = &self.aside else { return false };
        let worn = self.hero.weapon.junk;
        (1..=STAKE).contains(&stake)
            && journey.hero.scrap[Rarity::Uncommon as usize] >= stake
            && journey.heard.bets < BETS
            && (bet != Bet::WithThat || worn)
            && (bet == Bet::Both) == other.is_some()
    }

    /// How many coins one has out there, and how many bets are left today.
    pub fn purse(&self) -> (u32, u8) {
        self.aside.as_ref().map_or((0, 0), |w| {
            (w.hero.scrap[Rarity::Uncommon as usize], BETS.saturating_sub(w.heard.bets))
        })
    }

    /// Watches the fight, and whether the bet still holds.
    pub(crate) fn watch(&mut self) {
        let act = self.body.act;
        let Some(y) = self.yard.as_mut().filter(|y| y.on) else { return };
        y.time += crate::STEP;
        y.hurt += crate::STEP;
        let heavy = matches!(act, Act::Heavy { .. });
        y.charged |= matches!(act, Act::Charging { .. });
        let other = heavy || matches!(act, Act::Dash { .. } | Act::Leap { .. });
        let broken = match y.bet.map(|b| b.0) {
            Some(Bet::Scratch) => y.hits > 0,
            Some(Bet::Ten) => y.time > y.limit,
            Some(Bet::OneHand) => other,
            Some(Bet::OtherWay) => {
                matches!(act, Act::Light { .. } | Act::Dash { .. }) || heavy && y.charged
            }
            _ => false,
        };
        if act == Act::Free {
            y.charged = false;
        }
        if broken || y.down {
            self.over_with(false);
        } else if self.foes.is_empty() {
            self.over_with(true);
        }
    }

    /// The fight is over. Bertil pays at once, and counts it out.
    fn over_with(&mut self, won: bool) {
        let Some(y) = self.yard.as_mut().filter(|y| y.on) else { return };
        y.on = false;
        let bet = y.bet.take();
        y.said = match (bet, won) {
            (Some(_), true) => "Hm. …Hm. There. Count it. And now show me that again.",
            (Some(_), false) => "That’s mine, then. I’ll put it with the others.",
            (None, true) if y.hits == 0 => "Not a scratch. I’ve seen it done faster, though.",
            (None, true) => "It’s down. So were you, nearly.",
            (None, false) => "Happens. It happened to me, too. Once.",
        };
        if let (Some((bet, stake)), true, Some(journey)) = (bet, won, &mut self.aside) {
            let coins = stake * bet.about().2;
            journey.hero.scrap[Rarity::Uncommon as usize] += coins;
            self.events.push(Event::Got { text: format!("{coins} coins") });
        }
        self.foes.clear();
        self.shots.clear();
        let at = self.body.at;
        self.body = Body { facing: self.body.facing, ..Body::new(at, self.hero.max_health()) };
        self.events.push(Event::Yard);
    }

    /// A blow of the shadow came through, or was met in time.
    pub(crate) fn met_blow(&mut self, parried: bool, window: f32) {
        let act = self.body.act;
        let Some(y) = &mut self.yard else { return };
        if !parried {
            y.hits += 1;
            y.hurt = 0.0;
        }
        if let Act::Guard { t, parry: true } = act {
            y.beat = Some(if parried { Beat::Right(t) } else { Beat::Early(t - window) });
        }
    }

    /// The guard goes up, perhaps a moment too late.
    pub(crate) fn guard_up(&mut self) {
        if let Some(y) = self.yard.as_mut().filter(|y| y.hurt < 0.45) {
            y.beat = Some(Beat::Late(y.hurt));
        }
    }

    pub(crate) fn dealt(&mut self, amount: f32) {
        if let Some(y) = &mut self.yard {
            y.dealt += amount;
        }
    }
}
