//! Three short branches. Points can be taken back at any time, for free.

pub struct Skill {
    pub id: &'static str,
    pub branch: &'static str,
    pub name: &'static str,
    pub text: &'static str,
}

const fn s(
    id: &'static str,
    branch: &'static str,
    name: &'static str,
    text: &'static str,
) -> Skill {
    Skill { id, branch, name, text }
}

/// Within a branch each skill needs the one before it.
pub const SKILLS: [Skill; 12] = [
    s("quick_draw", "Strike", "Quick draw", "Heavy attacks charge 25% faster."),
    s("wide_arc", "Strike", "Wide arc", "The third blow of a chain staggers everyone it hits."),
    s("steady", "Strike", "Steady", "Take 30% less damage while charging."),
    s("sundering", "Strike", "Sundering", "Heavy attacks deal 50% more to staggered enemies."),
    s("open_ear", "Echo", "Open ear", "The parry window is 40% longer."),
    s("third_echo", "Echo", "Third echo", "Hold three echoes instead of two."),
    s("loud", "Echo", "Loud", "Echoes deal 40% more damage."),
    s("chorus", "Echo", "Chorus", "Three different echoes together also heal you for 20."),
    s("hardy", "Body", "Hardy", "25 more health."),
    s("deep_breath", "Body", "Deep breath", "Stamina returns 30% faster."),
    s("light_feet", "Body", "Light feet", "Dodging costs 40% less stamina."),
    s("forager", "Body", "Forager", "Carry two more meals from every campfire."),
];

pub fn index(id: &str) -> Option<usize> {
    SKILLS.iter().position(|s| s.id == id)
}

/// Whether skill `i` can be learned, given the ones already known.
pub fn open(i: usize, known: &[String]) -> bool {
    let has = |i: usize| known.iter().any(|k| k == SKILLS[i].id);
    !has(i) && (i == 0 || SKILLS[i - 1].branch != SKILLS[i].branch || has(i - 1))
}
