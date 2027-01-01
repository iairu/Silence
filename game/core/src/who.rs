//! The twelve characters a player can choose. Each starts with what they carry;
//! gear found later can change how they fight.

use crate::items::Kind;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Who {
    #[default]
    Fighter,
    Helper,
    Traveller,
    Warden,
    Linkbearer,
    Reckoner,
    Smith,
    Mender,
    Hearthkeeper,
    Bellringer,
    Storyteller,
    Courier,
}

pub const ALL: [Who; 12] = [
    Who::Fighter,
    Who::Helper,
    Who::Traveller,
    Who::Warden,
    Who::Linkbearer,
    Who::Reckoner,
    Who::Smith,
    Who::Mender,
    Who::Hearthkeeper,
    Who::Bellringer,
    Who::Storyteller,
    Who::Courier,
];

impl Who {
    pub fn name(self) -> String {
        format!("{self:?}")
    }

    /// What they carry from the start: its name, how it moves, and its power.
    pub fn carries(self) -> (&'static str, Kind, u32) {
        use Who::*;
        match self {
            Fighter => ("Sword and shield", Kind::Blade, 8),
            Helper => ("Staff", Kind::Staff, 8),
            Traveller => ("Bow and tools", Kind::Bow, 7),
            Warden => ("Greatsword", Kind::Greatsword, 13),
            Linkbearer => ("Chain", Kind::Chain, 9),
            Reckoner => ("Hammer", Kind::Hammer, 15),
            Smith => ("Smith's hammer", Kind::Smith, 8),
            Mender => ("Staff", Kind::Staff, 8),
            Hearthkeeper => ("Iron pot and lid", Kind::Pot, 8),
            Bellringer => ("Great bell", Kind::Bell, 13),
            Storyteller => ("Masks", Kind::Masks, 8),
            Courier => ("Bow", Kind::Bow, 7),
        }
    }
}
