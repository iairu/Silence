//! The names that appear as one walks into a part of a town or of a road.

use crate::math::V2;
use crate::world::World;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Deserialize)]
pub struct Zone {
    /// The land a town lies in, or what people say of a road.
    pub under: String,
    #[serde(default)]
    pub parts: Vec<Part>,
    /// A road has three parts: near the town called `a`, the middle, and the far end.
    #[serde(default)]
    a: String,
    #[serde(default)]
    pub along: Vec<String>,
}

/// Part of a town. Its name has to be told. Until then one reads what one sees.
#[derive(Deserialize)]
pub struct Part {
    pub id: String,
    pub name: String,
    pub before: String,
    pub x: f32,
    pub y: f32,
    pub r: f32,
}

static ALL: LazyLock<HashMap<String, Zone>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../data/zones.json")).expect("it is part of the game")
});

pub fn zone(place: &str) -> Option<&'static Zone> {
    ALL.get(place)
}

impl World {
    /// What is written on the screen about the part the player stands in.
    pub fn part(&self) -> Option<&'static str> {
        let land = self.land();
        let zone = zone(&land.id)?;
        let at = self.body.at;
        if land.road {
            let to = |a: bool| {
                let end = land.exits.iter().find(|e| (e.to == zone.a) == a)?;
                Some(end.at.dist(at))
            };
            let (near, far) = (to(true)?, to(false)?);
            let third = (near / (near + far).max(0.1) * 3.0) as usize;
            return zone.along.get(third.min(2)).map(String::as_str);
        }
        let here = |p: &&Part| (land.mid + V2 { x: p.x, y: p.y }).dist(at) / p.r;
        let part = zone.parts.iter().min_by(|a, b| here(a).total_cmp(&here(b)))?;
        if here(&part) > 1.0 {
            return None;
        }
        let told = self.heard.parts.contains(&self.key(&part.id));
        Some(if told { &part.name } else { &part.before })
    }

    /// Whether somebody is after the player. Then nothing should lie over the view.
    pub fn pressed(&self) -> bool {
        self.foes.iter().any(|f| f.in_fight() && f.at.dist(self.body.at) < 14.0)
    }
}
