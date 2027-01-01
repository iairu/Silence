//! Every number that decides how hard the game is, in one place.
//! Easy and Hard are added as two more values here once Normal has been
//! play-tested and approved.

#[derive(Clone, Copy, Debug)]
pub struct Tuning {
    pub enemy_health: f32,
    pub enemy_damage: f32,
    /// How much harder they hit for each level the player has gained.
    pub per_level: f32,
    /// How much of its damage an attack does in its very middle. It fades to
    /// nothing at the edge.
    pub middle: f32,
    /// Seconds in which raising the guard still counts as a parry.
    pub parry_window: f32,
    /// Share of full health after a healer has lifted the player.
    pub lifted_health: f32,
    /// How much a healer can take before they die.
    pub healer_health: f32,
    /// Chance that an ordinary enemy drops an item.
    pub loot_chance: f32,
}

pub const NORMAL: Tuning = Tuning {
    enemy_health: 1.0,
    enemy_damage: 1.5,
    per_level: 0.08,
    middle: 1.3,
    parry_window: 0.2,
    lifted_health: 0.5,
    healer_health: 70.0,
    loot_chance: 0.3,
};
