//! Weapons that somebody carried before. They remember, and it comes out while they are used.
//!
//! Nothing explains any of it. One sees a sign on the weapon, and later what people
//! call it. A past never changes the blows of a kind, it only comes on top.

use crate::items::{Kind, Rarity};
use crate::math::{Rng, V2};
use crate::player::{Act, PACE};
use crate::world::{Event, World};
use serde::{Deserialize, Serialize};

/// After so many fights a habit shows, then what it was good at, and then it turns.
const HABIT: u16 = 3;
const GOOD: u16 = 10;
const TURN: u16 = 20;
/// Used the other way in so many fights, it turns again.
const BACK: i16 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Story {
    // Small ones, on any weapon.
    Dropped,
    Cards,
    Buried,
    First,
    Cut,
    Given,
    Bed,
    // Large ones, each on a legendary weapon of its own.
    ThirdTime,
    Early,
    Sunday,
}
use Story::*;

const SMALL: [Story; 7] = [Dropped, Cards, Buried, First, Cut, Given, Bed];

/// Whoever leads the monsters here had one of these. It is the road, its weapon, and the story.
const CARRIED: [(&str, Kind, Story); 3] = [
    ("honeyfold-noonstead", Kind::Pot, Sunday),
    ("kingsrest-twain", Kind::Greatsword, ThirdTime),
    ("mirrim-sift", Kind::Bow, Early),
];

impl Story {
    pub fn name(self) -> &'static str {
        match self {
            Dropped => "Dropped in a hurry",
            Cards => "Won at cards",
            Buried => "Buried with honours",
            First => "Somebody’s first",
            Cut => "Cut down from something longer",
            Given => "Given back",
            Bed => "Kept under a bed",
            ThirdTime => "Third Time",
            Early => "Sixty Years Early",
            Sunday => "Sunday",
        }
    }

    /// What anybody can see who looks at it.
    pub fn sign(self) -> &'static str {
        match self {
            Dropped => "A scratch from a fall",
            Cards => "A card, still tied to it",
            Buried => "Earth in the grip",
            First => "Far too much leather round the handle",
            Cut => "A clean edge where it goes on",
            Given => "A ribbon with a knot that was undone",
            Bed => "Dust, and one small sock",
            ThirdTime => "A notch for every duel, and then none for a long while",
            Early => "Beautiful, and never used",
            Sunday => "A dent in the shape of a head",
        }
    }

    pub fn large(self) -> bool {
        !SMALL.contains(&self)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Past {
    pub story: Story,
    #[serde(default)]
    pub fights: u16,
    /// How often it was used in a way of one's own, less how often in the old one.
    #[serde(default)]
    pub way: i16,
    /// Once it has turned: whether it lets go of the past.
    #[serde(default)]
    pub free: Option<bool>,
}

impl Past {
    pub fn new(story: Story) -> Past {
        Past { story, fights: 0, way: 0, free: None }
    }

    /// Every second good weapon has one, and one worn-out piece in twenty.
    pub(crate) fn roll(rarity: Rarity, junk: bool, rng: &mut Rng) -> Option<Past> {
        let chance = match rarity {
            _ if junk => 0.05,
            Rarity::Rare | Rarity::Epic => 0.5,
            _ => return None,
        };
        rng.chance(chance).then(|| Past::new(*rng.pick(&SMALL)))
    }

    /// Whether it is known by its name yet.
    pub fn told(&self) -> bool {
        self.story.large() || self.fights >= HABIT
    }

    /// One more fight. `way` is above nought if it was fought differently from back then.
    fn learn(&mut self, way: i16) {
        self.fights = self.fights.saturating_add(1);
        if !self.story.large() {
            return;
        }
        match self.free {
            None => {
                self.way += way.signum();
                if self.fights >= TURN {
                    (self.free, self.way) = (Some(self.way > 0), 0);
                }
            }
            Some(free) if way != 0 && (way > 0) != free => {
                self.way += 1;
                if self.way >= BACK {
                    (self.free, self.way) = (Some(!free), 0);
                }
            }
            _ => {}
        }
    }

    /// Lent out and taken back, it has to get used to this hand again.
    pub(crate) fn put_away(&mut self) {
        if self.story == Given {
            self.fights = 0;
        }
    }
}

/// What has happened in the fight that is going on, as far as a weapon cares.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Deeds {
    on: bool,
    way: i16,
    slipped: bool,
    coins: u32,
    /// Who was hit last, how often in a row, and who has been hit at all.
    last: u32,
    row: u32,
    hit: Vec<u32>,
    /// The blow on its way counts so much more.
    pub(crate) more: f32,
}

impl World {
    /// The story of the weapon in hand, if it has come so far.
    fn past(&self, fights: u16) -> Option<Story> {
        let p = self.hero.weapon.past.as_ref()?;
        (p.fights >= fights).then_some(p.story)
    }

    fn turned(&self, story: Story, free: bool) -> bool {
        self.hero.weapon.past.as_ref().is_some_and(|p| p.story == story && p.free == Some(free))
    }

    /// It cannot be put away in the middle of a fight.
    pub(crate) fn clings(&self) -> bool {
        let old = self.hero.weapon.past.as_ref().is_some_and(|p| p.free == Some(false));
        old && self.body.fight > 0.0
    }

    /// Watches where a fight begins and ends.
    pub(crate) fn remember(&mut self) {
        if self.body.fight > 0.0 || !self.deeds.on {
            self.tremble();
            return;
        }
        let deeds = std::mem::take(&mut self.deeds);
        let hurt = |f: &&crate::enemy::Enemy| f.health < f.max_health && !f.foe.straw();
        let spared = self.foes.iter().filter(hurt).count() > 0;
        if spared && self.past(HABIT) == Some(Given) {
            self.body.stamina = 100.0;
        }
        let way = match self.hero.weapon.past.as_ref().map(|p| p.story) {
            Some(ThirdTime) => {
                if spared {
                    1
                } else {
                    -1
                }
            }
            _ => deeds.way,
        };
        if let Some(p) = &mut self.hero.weapon.past {
            p.learn(way);
        }
    }

    /// Before something big, it shakes. Left alone, one of them turns north.
    fn tremble(&mut self) {
        let calm = self.body.act == Act::Free && self.body.moving < 0.1 && self.talk.is_none();
        if !calm || self.body.fight > 0.0 {
            return;
        }
        match self.past(HABIT) {
            Some(First) if self.past(GOOD).is_some() && self.big_one_near() => {
                let turn = 0.05 * (self.still * 30.0).sin();
                self.body.facing = V2::from_angle(self.body.facing.angle() + turn);
            }
            Some(Early) => {
                let (way, north) = (self.body.facing, crate::math::v2(0.0, -1.0));
                self.body.facing = (way + north * 0.02).norm();
            }
            _ => {}
        }
    }

    fn big_one_near(&self) -> bool {
        self.foes.iter().any(|f| f.foe.heavy() && f.at.dist(self.body.at) < 14.0)
    }

    /// How much further the big ones see whoever trembles.
    pub(crate) fn seen_from(&self) -> f32 {
        if self.past(GOOD) == Some(First) { 3.0 } else { 0.0 }
    }

    /// A blow lands on this enemy. How much harder is it?
    pub(crate) fn past_blow(&mut self, i: usize) -> f32 {
        let (id, at, straw) = (self.foes[i].id, self.body.at, self.foes[i].foe.straw());
        if straw {
            return 1.0;
        }
        let d = &mut self.deeds;
        d.on = true;
        d.row = if d.last == id { d.row + 1 } else { 0 };
        let first = !d.hit.contains(&id);
        if first {
            d.hit.push(id);
        }
        let same = d.last == id;
        d.last = id;
        let more = if d.more > 0.0 { d.more } else { 1.0 };
        if self.hero.weapon.past.as_ref().is_some_and(|p| p.story == Sunday) {
            self.deeds.way += if same { -1 } else { 2 };
            if self.turned(Sunday, false) && self.deeds.row >= 5 && self.body.health > 1.0 {
                self.body.health -= 1.0;
                self.events.push(Event::Puff { at });
            }
            if first && self.past(GOOD).is_some() && self.rng.chance(0.25) {
                self.hero.meals = (self.hero.meals + 1).min(self.hero.max_meals());
                self.events.push(Event::Got { text: "something with onions".into() });
            }
        }
        let caught = self.past(GOOD).is_some();
        let small = match self.past(HABIT) {
            Some(Buried) if self.land().dark() => 1.18,
            Some(Buried) if caught => 0.95,
            Some(Bed) if self.in_company() => 1.18,
            Some(Bed) if caught => 0.93,
            _ => 1.0,
        };
        more * small
    }

    /// Somebody peaceful is close.
    fn in_company(&self) -> bool {
        let (land, at) = (self.land(), self.body.at);
        let near = |o: &V2| o.dist(at) < 14.0;
        land.healers.iter().any(near)
            || (0..land.people.len()).any(|i| self.there(i) && near(&land.people[i].at))
    }

    /// How fast one runs right after a hit.
    pub(crate) fn past_speed(&self) -> f32 {
        let fresh = self.body.pace > 0.0 && self.body.pace < PACE - 0.07;
        if fresh && self.past(HABIT) == Some(Dropped) { 1.25 } else { 1.0 }
    }

    pub(crate) fn past_parry(&self) -> f32 {
        if self.past(HABIT) == Some(First) { 1.25 } else { 1.0 }
    }

    /// Once in a fight that goes badly, it slips.
    pub(crate) fn slip(&mut self) {
        let bad = self.body.health < 0.3 * self.hero.max_health();
        if bad && !self.deeds.slipped && self.past(GOOD) == Some(Dropped) {
            self.deeds.slipped = true;
            self.body.act = Act::Hurt { t: 0.7 };
            self.events.push(Event::Puff { at: self.body.at + self.body.facing });
        }
    }

    /// How many coins lie there instead of one.
    pub(crate) fn past_coins(&mut self) -> u32 {
        self.deeds.coins += 1;
        match (self.deeds.coins, self.past(HABIT)) {
            (1, Some(Cards)) => 2,
            (2, Some(Cards)) if self.past(GOOD).is_some() && self.rng.chance(0.4) => 0,
            _ => 1,
        }
    }

    /// Whether the third blow is still to come. Whoever is free of it holds it back as they like.
    pub(crate) fn late(&self, waited: f32, held: bool) -> bool {
        match self.past(HABIT) {
            Some(ThirdTime) if self.turned(ThirdTime, true) => held && waited < 1.2,
            Some(ThirdTime) => waited < 0.12,
            _ => false,
        }
    }

    /// What the late blow counts, having waited so long.
    pub(crate) fn late_blow(&self, waited: f32) -> f32 {
        match self.past(GOOD) {
            Some(ThirdTime) if self.turned(ThirdTime, true) => 2.0 + waited.min(1.2),
            Some(ThirdTime) => 2.0,
            _ => 1.0,
        }
    }

    /// It strikes once more, whether one wants it to or not.
    pub(crate) fn once_more(&self) -> bool {
        self.turned(ThirdTime, false) && self.body.fight > 0.0
    }

    /// How long one has to aim at least.
    pub(crate) fn aims(&self, least: f32) -> f32 {
        if self.turned(Early, false) { 2.0 } else { least }
    }

    /// An arrow leaves, aimed for so long. The longer the harder, without an end.
    pub(crate) fn aimed(&mut self, t: f32, least: f32) -> f32 {
        if t > 1.5 && self.past(0) == Some(Early) {
            self.deeds.way -= 2;
        }
        if self.past(GOOD) == Some(Early) { 1.0 + 0.5 * (t - least).max(0.0) } else { 1.0 }
    }

    /// A quick one, on the run.
    pub(crate) fn on_the_run(&mut self) -> f32 {
        let runs = self.body.moving > 3.0;
        if runs && self.past(0) == Some(Early) {
            self.deeds.way += 1;
        }
        if runs && self.turned(Early, true) { 1.5 } else { 1.0 }
    }

    /// Two meals at the same time.
    pub(crate) fn meal(&self) -> f32 {
        if self.turned(Sunday, true) { 2.0 } else { 1.0 }
    }

    /// What the leader of this road had.
    pub(crate) fn carried_here(&self) -> Option<(Kind, Story)> {
        CARRIED.iter().find(|c| c.0 == self.land().id).map(|c| (c.1, c.2))
    }
}
