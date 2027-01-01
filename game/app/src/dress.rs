//! What people look like: their build, clothes, hair, and what they hold.
//!
//! `data/looks.json` describes everybody after their paintings, the twelve one can
//! play as well as the people of the towns. `scripts/looks.py` writes it.

use crate::actors::{Kit, turned};
use crate::flame::Burns;
use crate::look::Plain;
use bevy::platform::collections::HashMap;
use bevy::prelude::*;
use rpg_core::who::Who;
use serde::Deserialize;
use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::LazyLock;

#[derive(Deserialize)]
pub struct Looks {
    /// The colours of all cloth.
    pub cloths: Vec<String>,
    heroes: HashMap<String, Person>,
    towns: HashMap<String, HashMap<String, Person>>,
}

pub static LOOKS: LazyLock<Looks> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../data/looks.json")).expect("looks are part of the game")
});

#[derive(Deserialize, Clone)]
#[serde(default)]
pub struct Person {
    /// Large round eyes, as in a cartoon. Otherwise finer ones.
    pub toon: u8,
    pub male: f32,
    pub muscle: f32,
    pub weight: f32,
    wide: f32,
    /// How grown a child is, or 0.
    pub child: f32,
    pub old: u8,
    bald: u8,
    skin: String,
    hair: String,
    hc: String,
    gown: u8,
    bib: u8,
    belt: u8,
    // The number of a cloth.
    top: usize,
    skirt: usize,
    trousers: Option<usize>,
    apron: Option<usize>,
    vest: Option<usize>,
    scarf: Option<usize>,
    cape: Option<usize>,
    brace: Option<usize>,
    hat: Option<(String, usize)>,
    pub beard: String,
    pub glasses: u8,
    pub eye: String,
    pub brow: [f32; 2],
    pub gaze: [f32; 2],
    pub mouth: String,
    hold: String,
}

impl Default for Person {
    fn default() -> Self {
        let none = String::new;
        Person {
            toon: 0,
            male: 0.0,
            muscle: 0.4,
            weight: 0.5,
            wide: 1.0,
            child: 0.0,
            old: 0,
            bald: 0,
            skin: "rosy".into(),
            hair: "short".into(),
            hc: "brown".into(),
            gown: 0,
            bib: 0,
            belt: 0,
            top: 0,
            skirt: 0,
            trousers: None,
            apron: None,
            vest: None,
            scarf: None,
            cape: None,
            brace: None,
            hat: None,
            beard: none(),
            glasses: 0,
            eye: "#6a5a4a".into(),
            brow: [0.1, 0.1],
            gaze: [0.0, 0.0],
            mouth: none(),
            hold: none(),
        }
    }
}

/// Every skin, from its deepest shadow to its light.
pub const SKINS: [(&str, [&str; 5]); 7] = [
    ("fair", ["#64303a", "#a8646a", "#e0a88a", "#f8d2b0", "#ffe8d4"]),
    ("rosy", ["#5c2a36", "#a05a5c", "#dc9c7c", "#f6c8a4", "#ffe4cc"]),
    ("tan", ["#4c222a", "#8c4c48", "#c98a66", "#e8b088", "#f4caa0"]),
    ("olive", ["#44202a", "#7c4844", "#b88460", "#d8a87c", "#ecc49c"]),
    ("brown", ["#341624", "#562c38", "#8e583e", "#b47a56", "#d8a47e"]),
    ("deep", ["#28101e", "#3c1e30", "#6a4038", "#8e5c46", "#b88468"]),
    ("old", ["#5a2c36", "#946060", "#d09c7c", "#eec4a0", "#fbe0c4"]),
];

pub const HAIRS: [(&str, [&str; 4]); 10] = [
    ("copper", ["#5a2430", "#96482f", "#c8683a", "#f0a468"]),
    ("straw", ["#8a5a3c", "#c49a4c", "#ecc86a", "#fff0b0"]),
    ("brown", ["#2c1624", "#54322a", "#7a4c34", "#b07c50"]),
    ("dark", ["#180e1c", "#30202c", "#4a3440", "#7c6068"]),
    ("black", ["#100c1a", "#242030", "#3a3648", "#6a6884"]),
    ("grey", ["#4a4664", "#85819a", "#b8b4c4", "#f0ecf4"]),
    ("white", ["#8a84a0", "#c8c2d0", "#f4f0f4", "#ffffff"]),
    ("red", ["#4a1830", "#84302e", "#b8483a", "#e88a60"]),
    ("mint", ["#1c5a54", "#2f9a80", "#4fc49c", "#c0f4d8"]),
    ("plum", ["#241030", "#4a2450", "#74406e", "#b080a8"]),
];

fn of<T: Copy>(all: &[(&str, T)], name: &str) -> T {
    all.iter().find(|a| a.0 == name).unwrap_or(&all[2]).1
}

impl Person {
    pub fn hair_colours(&self) -> [&'static str; 3] {
        let [dark, _, mid, light] = of(&HAIRS, &self.hc);
        [dark, mid, light]
    }

    /// The shadow on this skin, and the light on it.
    pub fn skin_colours(&self) -> [&'static str; 2] {
        let all = of(&SKINS, &self.skin);
        [all[1], all[4]]
    }
}

/// How the looks call a hero.
fn key(who: Who) -> &'static str {
    let n = who as usize;
    [
        "fighter",
        "helper",
        "traveller",
        "warden",
        "linkbearer",
        "reckoner",
        "smith",
        "mender",
        "hearthkeeper",
        "bellringer",
        "storyteller",
        "courier",
    ][n]
}

pub fn hero(who: Who) -> &'static Person {
    &LOOKS.heroes[key(who)]
}

/// Somebody with a part in the story, whom nobody can play.
pub fn named(name: &str) -> &'static Person {
    &LOOKS.heroes[name]
}

pub fn heroes() -> impl Iterator<Item = (&'static str, &'static Person)> {
    LOOKS.heroes.iter().map(|(who, d)| (who.as_str(), d))
}

/// The paint of a hero's hands.
pub fn hand(who: Who) -> &'static str {
    let of = |n: &(&str, [&str; 5])| n.0 == hero(who).skin;
    const HANDS: [&str; 7] =
        ["skin-fair", "skin-rosy", "skin-tan", "skin-olive", "skin-brown", "skin-deep", "skin-old"];
    HANDS[SKINS.iter().position(of).unwrap_or(1)]
}

/// How tall somebody is, next to the player.
pub fn tall(d: &Person, seed: f32) -> f32 {
    let grown = if d.child > 0.0 { d.child } else { 1.0 - 0.05 * (d.old > 0) as u32 as f32 };
    grown * (1.0 + 0.05 * (seed * 7.3).sin())
}

/// Somebody who lives in a town. Who has no painting yet looks like an ordinary person.
pub fn townsperson(town: &str, who: &str) -> Person {
    LOOKS.towns.get(town).and_then(|t| t.get(who)).cloned().unwrap_or_default()
}

/// Everything about a figure that matters while it is put together.
struct Tailor<'a> {
    kit: &'a Kit,
    spirit: bool,
}

impl Tailor<'_> {
    fn put(
        &self,
        p: &mut ChildSpawnerCommands,
        mesh: &str,
        paint: &str,
        at: [f32; 3],
        size: [f32; 3],
    ) {
        self.turn(p, mesh, paint, at, size, Quat::IDENTITY);
    }

    fn turn(
        &self,
        p: &mut ChildSpawnerCommands,
        mesh: &str,
        paint: &str,
        at: [f32; 3],
        size: [f32; 3],
        q: Quat,
    ) {
        let paint = if self.spirit { "spirit" } else { paint };
        p.spawn(turned(self.kit.part(mesh, paint, at, size), q));
    }

    /// A rounded stick from one point to another, such as an arm.
    fn limb(&self, p: &mut ChildSpawnerCommands, mesh: &str, paint: &str, ends: [Vec3; 2], r: f32) {
        let [a, b] = ends;
        let q = Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::Y));
        // The stick is two units long with its caps.
        let size = [r * 2.0, a.distance(b) * 0.5 + r * 0.25, r * 2.0];
        self.turn(p, mesh, paint, ((a + b) / 2.0).into(), size, q);
    }
}

fn cloth(n: usize) -> String {
    format!("cloth{n}")
}

/// A figure two metres tall, looking along +z. `busy` leaves the right arm to the weapon.
pub fn figure(
    p: &mut ChildSpawnerCommands,
    kit: &Kit,
    d: &Person,
    face: Option<&Handle<Plain>>,
    spirit: bool,
    busy: bool,
) {
    let t = Tailor { kit, spirit };
    let skin = format!("skin-{}", d.skin);
    let (top, skirt) = (cloth(d.top), cloth(d.skirt));
    let old = d.old > 0;
    // Broad from weight, and broad in the shoulders from work.
    let girth = d.wide * (0.84 + 0.34 * d.weight);
    let chest = d.wide * (0.86 + 0.16 * d.weight + 0.16 * d.muscle);

    // Boots, and legs where one can see them.
    let trousers = d.trousers.map_or("dark".into(), cloth);
    for x in [-0.125, 0.125] {
        let x = x * girth;
        t.put(p, "ball", "boot", [x, 0.085, 0.05], [0.105, 0.09, 0.165]);
        t.limb(p, "pill", "boot", [Vec3::new(x, 0.08, 0.0), Vec3::new(x, 0.26, 0.0)], 0.088);
        if d.gown == 0 {
            t.limb(p, "pill", &trousers, [Vec3::new(x, 0.26, 0.0), Vec3::new(x, 0.62, 0.0)], 0.096);
        }
    }
    if d.gown > 0 {
        t.put(p, "cone", &skirt, [0.0, 0.57, 0.0], [0.84 * girth, 0.98, 0.72 * girth]);
    } else {
        // A tunic that ends above the knees.
        t.put(p, "cone", &skirt, [0.0, 0.76, 0.0], [0.80 * girth, 0.76, 0.66 * girth]);
    }
    t.put(p, "pill", &top, [0.0, 0.88, 0.0], [0.52 * chest, 0.35, 0.42 * girth]);
    if d.belt > 0 {
        let name = if d.belt > 1 { "crimson" } else { "belt" };
        t.put(p, "dot", name, [0.0, 0.74, 0.0], [0.272 * girth, 0.045, 0.235 * girth]);
        t.put(p, "dot", "gold", [0.0, 0.74, 0.232 * girth], [0.05, 0.045, 0.025]);
    }
    let front = 0.19 * girth;
    if let Some(vest) = d.vest {
        for x in [-0.14, 0.14] {
            let size = [0.13 * chest, 0.27, 0.16 * girth];
            t.put(p, "ball", &cloth(vest), [x * chest, 0.91, 0.09 * girth], size);
        }
    }
    if let Some(brace) = d.brace {
        for x in [-0.13, 0.13] {
            let ends =
                [Vec3::new(x, 0.72, front + 0.03), Vec3::new(x * 0.9, 1.13, front * 0.72 + 0.02)];
            t.limb(p, "stick", &cloth(brace), ends, 0.028);
        }
    }
    if let Some(apron) = d.apron {
        let lean = Quat::from_rotation_x(-0.25);
        let (y, tall) = if d.gown > 0 { (0.46, 0.33) } else { (0.56, 0.24) };
        let size = [0.25 * girth, tall, 0.045];
        t.turn(p, "ball", &cloth(apron), [0.0, y, 0.29 * girth], size, lean);
        if d.bib > 0 {
            let at = [0.0, 0.93, 0.205 * girth];
            t.put(p, "ball", &cloth(apron), at, [0.16 * chest, 0.17, 0.045]);
        }
    }
    if let Some(cape) = d.cape {
        t.put(p, "cone", &cloth(cape), [0.0, 0.70, -0.21], [0.9 * chest, 1.02, 0.34]);
        t.put(p, "ball", &cloth(cape), [0.0, 1.10, -0.05], [0.31 * chest, 0.10, 0.24]);
    }

    // Arms. What somebody holds is in the right hand.
    let wide = 0.24 * chest;
    let arm = 0.062 + 0.034 * d.muscle + 0.012 * d.weight;
    let hold = if busy || spirit { "" } else { d.hold.as_str() };
    for side in [-1.0, 1.0] {
        let shoulder = Vec3::new(wide * side, 1.06, 0.0);
        let hand = match (side > 0.0, hold) {
            (true, _) if busy => Vec3::new(0.36, 0.85, 0.12),
            (true, "") if d.weight > 0.6 => Vec3::new(0.30, 0.74, 0.14),
            (true, "") => Vec3::new(0.34, 0.66, 0.06),
            (_, "tray" | "pie" | "book" | "basket" | "sack" | "clock" | "paper" | "cup") => {
                Vec3::new(0.15 * side, 0.82, 0.34)
            }
            (true, _) => Vec3::new(0.38, 0.80, 0.22),
            (false, _) if busy => Vec3::new(-0.38, 0.84, 0.16),
            (false, _) if d.weight > 0.6 => Vec3::new(-0.30, 0.74, 0.14),
            _ => Vec3::new(-0.34, 0.66, 0.06),
        };
        let elbow = (shoulder + hand) / 2.0 + Vec3::new(0.07 * side, -0.05, -0.05);
        t.limb(p, "pill", &top, [shoulder, elbow], arm * 1.12);
        t.limb(p, "pill", &top, [elbow, hand.lerp(elbow, 0.18)], arm);
        if !(busy && side > 0.0) {
            t.put(p, "dot", &skin, hand.into(), [0.062, 0.066, 0.062]);
        }
    }
    if !hold.is_empty() {
        holds(&t, p, hold);
    }
    if let Some(scarf) = d.scarf {
        t.put(p, "ball", &cloth(scarf), [0.0, 1.16, 0.02], [0.245, 0.105, 0.22]);
        let end = [Vec3::new(0.09, 1.10, 0.17), Vec3::new(0.12, 0.86, 0.235)];
        t.limb(p, "pill", &cloth(scarf), end, 0.05);
    }

    // The head, a little larger on whoever has the large eyes, and on children.
    let big = if d.child > 0.0 {
        1.18
    } else if d.toon > 0 {
        1.05
    } else {
        0.97
    };
    let head = Vec3::new(0.0, 1.18 + 0.27 * big, if old { 0.06 } else { 0.03 });
    t.limb(p, "dot", &skin, [Vec3::new(0.0, 1.08, 0.0), Vec3::new(0.0, 1.24, 0.02)], 0.055);
    let at = Transform::from_translation(head).with_scale(Vec3::splat(0.315 * big));
    p.spawn((at, Visibility::default())).with_children(|p| top_of(&t, p, d, face, &skin));
}

/// The head and everything on it, measured in head sizes.
fn top_of(
    t: &Tailor,
    p: &mut ChildSpawnerCommands,
    d: &Person,
    face: Option<&Handle<Plain>>,
    skin: &str,
) {
    let hair = format!("hair-{}", d.hc);
    t.put(p, "head", skin, [0.0, 0.0, 0.0], [1.0; 3]);
    for x in [-0.95, 0.95] {
        t.put(p, "dot", skin, [x, -0.06, -0.05], [0.11, 0.19, 0.14]);
    }
    if let Some(face) = face {
        p.spawn(t.kit.face(face));
    }

    let covered = matches!(&d.hat, Some((h, _)) if h == "kerchief" || h == "hood" || h == "chef");
    let hat = d.hat.is_some();
    let lock = |p: &mut ChildSpawnerCommands, at: [f32; 3], size: [f32; 3]| {
        t.put(p, "locks", &hair, at, size);
    };
    // The cap of hair lies behind a line from the forehead to the ears.
    let high = if hat { 0.18 } else { 0.28 };
    match d.hair.as_str() {
        "none" => {}
        _ if d.bald > 0 => {}
        "crop" => lock(p, [0.0, 0.22, -0.12], [1.0, 0.92, 0.98]),
        _ => {
            lock(p, [0.0, high, -0.20], [1.03, 0.84, 0.94]);
            // The crown, so that no skin shows between the cap and the fringe.
            if !hat {
                lock(p, [0.0, 0.43, 0.0], [0.86, 0.73, 0.84]);
            }
            // A fringe, parted to one side.
            if !covered {
                t.turn(
                    p,
                    "locks",
                    &hair,
                    [0.34, 0.70, 0.46],
                    [0.56, 0.24, 0.42],
                    Quat::from_rotation_z(-0.5),
                );
                t.turn(
                    p,
                    "locks",
                    &hair,
                    [-0.42, 0.68, 0.44],
                    [0.44, 0.24, 0.40],
                    Quat::from_rotation_z(0.62),
                );
            }
        }
    }
    for x in [-1.0f32, 1.0] {
        match d.hair.as_str() {
            _ if d.bald > 0 => lock(p, [0.84 * x, 0.06, -0.30], [0.32, 0.42, 0.52]),
            "bob" => lock(p, [0.86 * x, -0.22, -0.10], [0.26, 0.66, 0.50]),
            "long" => {
                lock(p, [0.86 * x, -0.34, -0.14], [0.25, 0.86, 0.46]);
                lock(p, [0.58 * x, -1.05, -0.42], [0.34, 0.70, 0.30]);
            }
            "short" | "up" | "bun" | "braid" => {
                lock(p, [0.90 * x, 0.06, -0.10], [0.16, 0.36, 0.34])
            }
            _ => {}
        }
    }
    let round = |p: &mut ChildSpawnerCommands, count: usize, size: f32, lift: f32| {
        for i in 0..count {
            let a = i as f32 / count as f32 * TAU * 0.74 + 0.13 * TAU + FRAC_PI_2;
            let (s, c) = a.sin_cos();
            let up = lift + 0.34 * ((i * 7 % 5) as f32 / 4.0 - 0.5);
            lock(p, [c * 0.90, up, -0.12 + s * 0.86], [size, size * 1.05, size]);
        }
    };
    // The back of the head, down to the neck.
    if d.bald == 0 && d.hair != "none" {
        lock(p, [0.0, -0.14, -0.40], [0.94, 0.72, 0.66]);
    }
    match d.hair.as_str() {
        _ if d.bald > 0 => lock(p, [0.0, -0.02, -0.74], [0.84, 0.50, 0.40]),
        "bob" => lock(p, [0.0, -0.20, -0.56], [0.90, 0.66, 0.50]),
        "long" => lock(p, [0.0, -0.72, -0.66], [0.84, 1.08, 0.36]),
        "up" => lock(p, [0.0, 0.34, -1.02], [0.36, 0.34, 0.32]),
        "bun" => {
            let at = if hat { [0.0, -0.10, -1.04] } else { [0.0, 1.16, -0.34] };
            lock(p, at, [0.38, 0.34, 0.38]);
        }
        "braid" => {
            for i in 0..4 {
                let low = i as f32;
                lock(p, [0.52 + 0.07 * low, -0.62 - 0.34 * low, 0.10 + 0.10 * low], [0.20; 3]);
            }
        }
        "curl" => {
            round(p, 9, 0.38, 0.12);
            if !hat {
                for (x, z) in
                    [(-0.45, 0.25), (0.45, 0.25), (0.0, 0.42), (-0.25, -0.35), (0.3, -0.35)]
                {
                    lock(p, [x, 0.88, z], [0.40; 3]);
                }
            }
        }
        "wild" => {
            for i in 0..if hat { 6 } else { 10 } {
                // Tufts that stand off to all sides, but never before the face.
                let a = PI * (1.0 + i as f32 / if hat { 5.0 } else { 4.5 });
                let up = if i % 2 == 0 { 0.30 } else { 0.62 } - if hat { 0.3 } else { 0.0 };
                let to = Vec3::new(a.cos() * 0.86, up, a.sin() * 0.66 - 0.1);
                let q = Quat::from_rotation_arc(Vec3::Y, to.normalize());
                t.turn(p, "locks", &hair, to.into(), [0.22, 0.52, 0.22], q);
            }
        }
        _ => {}
    }
    match d.beard.as_str() {
        "long" => {
            lock(p, [0.0, -0.98, 0.40], [0.50, 0.44, 0.32]);
            lock(p, [0.0, -1.32, 0.46], [0.30, 0.44, 0.22]);
        }
        "short" => lock(p, [0.0, -0.90, 0.40], [0.44, 0.20, 0.32]),
        _ => {}
    }

    let Some((kind, colour)) = &d.hat else { return };
    let c = cloth(*colour);
    match kind.as_str() {
        "hood" => {
            t.put(p, "ball", &c, [0.0, 0.20, -0.30], [1.18, 1.16, 1.02]);
            t.put(p, "ball", &c, [0.0, -1.02, -0.10], [1.12, 0.40, 0.92]);
        }
        "brim" => {
            t.put(p, "dot", &c, [0.0, 0.66, -0.10], [1.56, 0.07, 1.46]);
            t.put(p, "ball", &c, [0.0, 0.92, -0.14], [0.88, 0.52, 0.86]);
            t.put(p, "dot", "belt", [0.0, 0.76, -0.14], [0.90, 0.09, 0.88]);
        }
        "top" => {
            t.put(p, "dot", &c, [0.0, 0.68, -0.08], [1.40, 0.07, 1.32]);
            t.put(p, "pill", &c, [0.0, 1.30, -0.12], [1.42, 0.66, 1.42]);
        }
        "helmet" => {
            t.put(p, "dot", &c, [0.0, 0.34, -0.08], [1.10, 0.90, 1.08]);
            t.put(p, "dot", "gold", [0.0, 0.42, -0.08], [1.13, 0.09, 1.11]);
            t.put(p, "dot", "gold", [0.0, 1.28, -0.08], [0.12; 3]);
        }
        "witch" => {
            t.put(p, "dot", &c, [0.0, 0.64, -0.10], [1.70, 0.08, 1.56]);
            let bent = Quat::from_rotation_x(-0.22);
            t.turn(p, "cone", &c, [0.0, 1.42, -0.28], [1.60, 1.80, 1.56], bent);
            t.put(p, "dot", "gold", [0.0, 0.76, -0.12], [0.86, 0.08, 0.84]);
        }
        "cap" => {
            t.put(p, "ball", &c, [0.0, 0.72, -0.12], [1.10, 0.38, 1.06]);
            t.put(p, "dot", &c, [0.0, 0.58, 0.72], [0.62, 0.06, 0.44]);
        }
        "round" => {
            t.put(p, "ball", &c, [0.08, 0.84, -0.12], [1.06, 0.36, 1.02]);
            t.put(p, "dot", &c, [0.0, 0.62, -0.06], [0.99, 0.11, 0.98]);
            t.put(p, "dot", &c, [0.08, 1.22, -0.12], [0.07, 0.10, 0.07]);
        }
        "kerchief" => {
            // Smooth, for a loose stroke on top would look like skin.
            t.put(p, "dot", &c, [0.0, 0.32, -0.16], [1.06, 0.80, 1.00]);
            t.put(p, "pill", &c, [0.0, 0.40, 0.02], [1.98, 0.09, 1.86]);
            t.put(p, "ball", &c, [0.0, -0.22, -1.06], [0.34, 0.24, 0.20]);
            t.put(p, "ball", &c, [0.16, -0.56, -1.04], [0.14, 0.32, 0.10]);
        }
        "chef" => {
            t.put(p, "pill", &c, [0.0, 0.78, -0.10], [1.62, 0.30, 1.60]);
            for (x, z) in [(-0.42, 0.10), (0.42, 0.06), (0.0, -0.50), (0.02, 0.34)] {
                t.put(p, "ball", &c, [x, 1.22, z - 0.1], [0.56, 0.42, 0.52]);
            }
        }
        "goggles" => {
            t.put(p, "dot", "belt", [0.0, 0.56, -0.02], [1.00, 0.08, 1.00]);
            for x in [-0.26, 0.26] {
                t.put(p, "dot", &c, [x, 0.62, 0.82], [0.24, 0.24, 0.12]);
                t.put(p, "dot", "bone", [x, 0.64, 0.90], [0.16, 0.16, 0.08]);
            }
        }
        "crown" => {
            t.put(p, "dot", &c, [0.0, 0.70, -0.06], [0.94, 0.14, 0.92]);
            for i in 0..7 {
                let (s, k) = (i as f32 * TAU / 7.0).sin_cos();
                t.put(p, "cone", &c, [s * 0.84, 0.98, k * 0.82 - 0.06], [0.34, 0.46, 0.16]);
            }
        }
        _ => {}
    }
}

/// What somebody has in the right hand, or between both.
fn holds(t: &Tailor, p: &mut ChildSpawnerCommands, what: &str) {
    let v = Vec3::new;
    let hand = v(0.38, 0.80, 0.22);
    // Long things stand on the ground, and lean a little.
    let pole = |p: &mut ChildSpawnerCommands, tall: f32| {
        t.limb(p, "stick", "wood", [v(0.42, 0.02, 0.26), v(0.37, tall, 0.20)], 0.026);
    };
    match what {
        "staff" => {
            pole(p, 1.72);
            t.put(p, "ball", "wood", [0.37, 1.72, 0.20], [0.06, 0.09, 0.06]);
        }
        "broom" => {
            pole(p, 1.58);
            t.put(p, "cone", "straw", [0.42, 0.18, 0.26], [0.30, 0.36, 0.20]);
            t.put(p, "dot", "crimson", [0.415, 0.35, 0.255], [0.06, 0.03, 0.05]);
        }
        "spade" => {
            pole(p, 1.36);
            t.put(p, "ball", "steel", [0.42, 0.18, 0.27], [0.11, 0.19, 0.03]);
            t.put(p, "ball", "wood", [0.37, 1.37, 0.20], [0.10, 0.03, 0.03]);
        }
        "scythe" => {
            pole(p, 1.66);
            let q = Quat::from_rotation_z(0.35);
            t.turn(p, "ball", "steel", [0.10, 1.66, 0.22], [0.34, 0.05, 0.02], q);
        }
        "oar" => {
            pole(p, 1.50);
            t.put(p, "ball", "wood", [0.37, 1.66, 0.19], [0.09, 0.26, 0.03]);
        }
        "net" => {
            pole(p, 1.52);
            t.put(p, "dot", "gold", [0.37, 1.70, 0.20], [0.19, 0.20, 0.025]);
            t.put(p, "ball", "bone", [0.37, 1.68, 0.14], [0.16, 0.18, 0.10]);
        }
        "ladder" => {
            for x in [0.34, 0.62] {
                t.limb(p, "stick", "wood", [v(x, 0.02, 0.16), v(x, 1.84, 0.10)], 0.028);
            }
            for i in 0..6 {
                let y = 0.24 + 0.28 * i as f32;
                t.limb(p, "stick", "wood", [v(0.34, y, 0.15), v(0.62, y, 0.15)], 0.02);
            }
        }
        "hammer" => {
            t.limb(p, "stick", "wood", [v(0.38, 0.72, 0.18), v(0.40, 1.16, 0.32)], 0.026);
            t.put(p, "ball", "steel", [0.40, 1.19, 0.33], [0.07, 0.06, 0.15]);
        }
        "brush" => {
            t.limb(p, "stick", "wood", [v(0.38, 0.76, 0.20), v(0.40, 1.08, 0.32)], 0.02);
            t.put(p, "ball", "straw", [0.405, 1.16, 0.35], [0.045, 0.10, 0.045]);
            t.put(p, "dot", "teal", [0.408, 1.22, 0.37], [0.035, 0.05, 0.035]);
        }
        "ladle" => {
            t.limb(p, "stick", "steel", [v(0.38, 0.74, 0.20), v(0.41, 1.20, 0.34)], 0.018);
            t.put(p, "dot", "steel", [0.41, 1.24, 0.37], [0.08, 0.06, 0.08]);
        }
        "scissors" => {
            for s in [-1.0, 1.0] {
                let ends = [v(0.38 + 0.02 * s, 0.84, 0.24), v(0.38 - 0.035 * s, 1.14, 0.32)];
                t.limb(p, "stick", "steel", ends, 0.014);
                t.put(p, "dot", "crimson", [0.38 + 0.04 * s, 0.79, 0.23], [0.035, 0.045, 0.02]);
            }
        }
        "horn" => {
            let q = Quat::from_rotation_x(-FRAC_PI_2);
            t.limb(p, "stick", "gold", [v(0.38, 0.82, 0.24), v(0.38, 1.0, 0.52)], 0.022);
            t.turn(p, "cone", "gold", [0.38, 1.03, 0.58], [0.20, 0.20, 0.20], q);
        }
        "lantern" => {
            t.limb(p, "stick", "dark", [hand, v(0.39, 0.66, 0.24)], 0.014);
            t.put(p, "dot", "dark", [0.39, 0.66, 0.24], [0.085, 0.03, 0.085]);
            t.put(p, "dot", "fire", [0.39, 0.56, 0.24], [0.07, 0.085, 0.07]);
            t.put(p, "dot", "dark", [0.39, 0.46, 0.24], [0.09, 0.025, 0.09]);
        }
        "bucket" => {
            t.limb(p, "stick", "dark", [hand, v(0.39, 0.62, 0.23)], 0.012);
            t.put(p, "pill", "wood", [0.39, 0.46, 0.23], [0.28, 0.13, 0.28]);
            t.put(p, "dot", "steel", [0.39, 0.54, 0.23], [0.148, 0.02, 0.148]);
            t.put(p, "dot", "wave", [0.39, 0.60, 0.23], [0.115, 0.02, 0.115]);
        }
        "fish" => {
            let q = Quat::from_rotation_z(0.2);
            t.turn(p, "ball", "steel", [0.40, 0.58, 0.24], [0.075, 0.22, 0.045], q);
            t.turn(p, "ball", "steel", [0.45, 0.36, 0.24], [0.10, 0.05, 0.02], q);
            t.put(p, "dot", "dark", [0.385, 0.70, 0.28], [0.014; 3]);
        }
        "flowers" => {
            for (i, name) in ["crimson", "gold", "violet", "cream", "crimson"].iter().enumerate() {
                let (s, c) = (i as f32 * 1.3).sin_cos();
                let end = v(0.38 + 0.09 * s, 1.08 + 0.03 * c, 0.28 + 0.07 * c);
                t.limb(p, "stick", "green", [hand, end], 0.012);
                t.put(p, "ball", name, end.into(), [0.055; 3]);
            }
        }
        "rope" => {
            for i in 0..4 {
                let y = 0.64 - 0.035 * i as f32;
                t.put(p, "dot", "straw", [0.40, y, 0.22], [0.14, 0.022, 0.14 + 0.01 * i as f32]);
            }
            t.limb(p, "stick", "straw", [hand, v(0.40, 0.62, 0.22)], 0.02);
        }
        "boot" => {
            t.put(p, "pill", "crimson", [0.40, 0.76, 0.26], [0.15, 0.15, 0.15]);
            t.put(p, "ball", "crimson", [0.40, 0.61, 0.33], [0.075, 0.06, 0.15]);
        }
        "basket" => {
            t.put(p, "ball", "straw", [0.0, 0.76, 0.42], [0.24, 0.13, 0.18]);
            for (i, x) in [-0.12, -0.02, 0.09, 0.15, -0.06].into_iter().enumerate() {
                let z = 0.38 + 0.05 * (i % 3) as f32;
                let name = if i % 3 == 0 { "green" } else { "crimson" };
                t.put(p, "dot", name, [x, 0.87, z], [0.055; 3]);
            }
        }
        "tray" => {
            t.put(p, "slab", "wood", [0.0, 0.84, 0.46], [0.54, 0.04, 0.34]);
            for (x, z) in [(-0.15, 0.40), (0.02, 0.40), (0.17, 0.42), (-0.07, 0.54), (0.11, 0.54)] {
                t.put(p, "ball", "crust", [x, 0.90, z], [0.085, 0.055, 0.065]);
            }
        }
        "pie" => pie(t.kit, p, v(0.0, 0.86, 0.44), 0.19),
        "book" => {
            for x in [-1.0, 1.0] {
                let q = Quat::from_rotation_x(-0.75) * Quat::from_rotation_z(0.16 * x);
                t.turn(p, "slab", "crimson", [0.10 * x, 0.88, 0.38], [0.20, 0.03, 0.27], q);
                t.turn(p, "slab", "bone", [0.095 * x, 0.905, 0.395], [0.18, 0.02, 0.24], q);
            }
        }
        "paper" => {
            let q = Quat::from_rotation_x(-0.65);
            t.turn(p, "slab", "bone", [0.0, 0.90, 0.40], [0.26, 0.012, 0.32], q);
            for i in 0..3 {
                let at = [0.0, 0.93 - 0.05 * i as f32, 0.37 + 0.06 * i as f32];
                t.turn(p, "dot", "dark", at, [0.085, 0.004, 0.007], q);
            }
        }
        "sack" => {
            t.put(p, "ball", "straw", [0.0, 0.84, 0.38], [0.20, 0.23, 0.15]);
            t.put(p, "dot", "crimson", [0.0, 1.03, 0.37], [0.075, 0.025, 0.065]);
            t.put(p, "ball", "straw", [0.0, 1.09, 0.37], [0.09, 0.06, 0.07]);
        }
        "clock" => {
            t.put(p, "dot", "gold", [0.0, 0.90, 0.38], [0.17, 0.17, 0.06]);
            t.put(p, "dot", "bone", [0.0, 0.90, 0.42], [0.14, 0.14, 0.035]);
            t.limb(p, "dot", "dark", [v(0.0, 0.90, 0.458), v(0.0, 0.99, 0.452)], 0.009);
            t.limb(p, "dot", "dark", [v(0.0, 0.90, 0.458), v(0.055, 0.87, 0.455)], 0.009);
            for x in [-0.09, 0.09] {
                t.put(p, "dot", "gold", [x, 1.08, 0.38], [0.05, 0.04, 0.05]);
            }
        }
        "cup" => {
            t.put(p, "pill", "bone", [0.0, 0.88, 0.38], [0.15, 0.08, 0.15]);
            t.put(p, "dot", "belt", [0.0, 0.94, 0.38], [0.062, 0.012, 0.062]);
        }
        _ => {}
    }
}

/// A pie in its dish, with a lattice on top.
pub fn pie(kit: &Kit, p: &mut ChildSpawnerCommands, at: Vec3, r: f32) {
    let part = |mesh, paint, up: f32, size: [f32; 3]| {
        kit.part(mesh, paint, (at + Vec3::Y * up).into(), size)
    };
    p.spawn(part("dot", "steel", -0.02, [r * 1.10, r * 0.34, r * 1.10]));
    p.spawn(part("dot", "crust", 0.04, [r * 1.06, r * 0.24, r * 1.06]));
    p.spawn(part("dot", "crimson", r * 0.20, [r * 0.86, r * 0.22, r * 0.86]));
    for i in 0..3 {
        let off = (i as f32 - 1.0) * r * 0.5;
        let long = (r * r * 0.86 - off * off).max(0.0).sqrt();
        let up = at + Vec3::Y * r * (0.40 - 0.10 * (i as f32 - 1.0).abs());
        for turn in [0.0, FRAC_PI_2] {
            let q = Quat::from_rotation_y(turn);
            let strip = kit.part(
                "dot",
                "crust",
                (up + q * Vec3::X * off).into(),
                [r * 0.10, r * 0.07, long],
            );
            p.spawn(turned(strip, q));
        }
    }
    for i in 0..14 {
        let (s, c) = (i as f32 * TAU / 14.0).sin_cos();
        let edge = at + Vec3::new(s, 0.19, c) * r;
        p.spawn(kit.part("dot", "crust", edge.into(), [r * 0.17, r * 0.13, r * 0.17]));
    }
}

/// The player, without a weapon. A spirit is the same person, all in one paint.
pub fn clothes(p: &mut ChildSpawnerCommands, kit: &Kit, who: Who, spirit: bool, lent: bool) {
    let mut d = hero(who).clone();
    if lent {
        // The old blacksmith's hat, for as long as it is borrowed.
        d.hat = Some(("brim".into(), d.cape.unwrap_or(0)));
    }
    figure(p, kit, &d, Some(&kit.faces[key(who)]), spirit, true);
    let paint = |name: &'static str| if spirit { "spirit" } else { name };
    match who {
        Who::Warden => {
            for x in [-0.30, 0.30] {
                p.spawn(kit.part("dot", paint("steel"), [x, 1.08, 0.0], [0.14, 0.12, 0.15]));
            }
        }
        // The courier's feather.
        Who::Courier if !lent => {
            let feather = kit.part("ball", paint("teal"), [0.26, 1.86, -0.06], [0.05, 0.22, 0.08]);
            p.spawn(turned(feather, Quat::from_rotation_z(-0.5)));
        }
        _ => {}
    }
}
/// A torch in the left hand. Its flame is real: see `flame.rs`.
pub fn torch(p: &mut ChildSpawnerCommands, kit: &Kit) {
    let (low, high) = (Vec3::new(-0.37, 0.62, 0.12), Vec3::new(-0.44, 1.34, 0.34));
    let q = Quat::from_rotation_arc(Vec3::Y, (high - low).normalize());
    let middle = ((low + high) / 2.0).into();
    p.spawn(turned(kit.part("stick", "wood", middle, [0.06, 0.37, 0.06]), q));
    p.spawn(turned(kit.part("ball", "dark", high.into(), [0.075, 0.11, 0.075]), q));
    let wick = Transform::from_translation(high + Vec3::Y * 0.08);
    p.spawn((Burns::new(0.3), wick, Visibility::default())).with_child((
        PointLight {
            color: Color::srgb(1.0, 0.62, 0.28),
            range: 16.0,
            radius: 0.1,
            shadow_maps_enabled: false,
            ..default()
        },
        Transform::from_xyz(0.0, 0.35, 0.0),
    ));
}

/// The round thing in the other hand.
pub fn shield(p: &mut ChildSpawnerCommands, kit: &Kit, main: &'static str, knob: &'static str) {
    p.spawn(turned(
        kit.part("ball", main, [-0.42, 0.85, 0.22], [0.38, 0.42, 0.1]),
        Quat::from_rotation_y(-0.4),
    ));
    p.spawn(kit.part("ball", knob, [-0.46, 0.85, 0.32], [0.12, 0.12, 0.08]));
}

/// What they set out with, held in the hand and pointing forward. False when it is an
/// ordinary weapon, which looks like any other of its kind.
pub fn tool(p: &mut ChildSpawnerCommands, kit: &Kit, who: Who) -> bool {
    let has = tool_of(p, kit, who);
    if has {
        p.spawn(kit.part("dot", hand(who), [0.0, 0.0, 0.1], [0.07; 3]));
    }
    has
}

/// The same without the hand that holds it.
pub fn tool_of(p: &mut ChildSpawnerCommands, kit: &Kit, who: Who) -> bool {
    let forward = Quat::from_rotation_x(FRAC_PI_2);
    let pole = |p: &mut ChildSpawnerCommands, from: f32, to: f32| {
        let part =
            kit.part("pill", "wood", [0.0, 0.0, (from + to) / 2.0], [0.1, (to - from) / 2.0, 0.1]);
        p.spawn(turned(part, forward));
    };
    match who {
        Who::Helper => pole(p, -0.6, 1.3),
        Who::Mender => {
            pole(p, -0.6, 1.25);
            for (x, z) in [(0.14, 1.2), (-0.12, 1.32), (0.06, 1.46), (0.2, 1.38)] {
                p.spawn(kit.part("ball", "green", [x, 0.0, z], [0.11, 0.07, 0.13]));
            }
        }
        Who::Reckoner => {
            pole(p, -0.4, 1.75);
            p.spawn(kit.part("slab", "dark", [0.0, 0.0, 1.8], [0.66, 0.36, 0.36]));
            for x in [-0.36, 0.36] {
                p.spawn(kit.part("slab", "gold", [x, 0.0, 1.8], [0.14, 0.42, 0.42]));
            }
        }
        Who::Smith => {
            pole(p, -0.1, 0.8);
            p.spawn(kit.part("slab", "steel", [0.0, 0.0, 0.84], [0.5, 0.24, 0.24]));
        }
        Who::Linkbearer => {
            for i in 0..10 {
                let size = if i % 2 == 0 { [0.1, 0.04, 0.14] } else { [0.04, 0.1, 0.14] };
                p.spawn(kit.part("ball", "gold", [0.0, 0.0, 0.15 + i as f32 * 0.22], size));
            }
            p.spawn(kit.part("ball", "steel", [0.0, 0.0, 2.4], [0.18, 0.18, 0.18]));
        }
        Who::Bellringer => {
            pole(p, -0.1, 0.7);
            let bell = kit.part("cone", "gold", [0.0, 0.0, 1.2], [0.95, 1.1, 0.95]);
            p.spawn(turned(bell, Quat::from_rotation_x(-FRAC_PI_2)));
            p.spawn(kit.part("ball", "dark", [0.0, 0.0, 1.8], [0.15, 0.15, 0.15]));
        }
        Who::Hearthkeeper => {
            pole(p, -0.1, 0.35);
            p.spawn(kit.part("ball", "dark", [0.0, 0.0, 0.62], [0.33, 0.26, 0.33]));
            p.spawn(kit.part("ball", "steel", [0.0, 0.2, 0.62], [0.3, 0.05, 0.3]));
        }
        Who::Storyteller => {
            pole(p, -0.1, 0.5);
            p.spawn(kit.part("ball", "bone", [0.0, 0.05, 0.75], [0.27, 0.08, 0.34]));
            for x in [-0.1, 0.1] {
                p.spawn(kit.part("dot", "dark", [x, 0.13, 0.82], [0.05, 0.03, 0.09]));
            }
        }
        Who::Fighter | Who::Traveller | Who::Warden | Who::Courier => return false,
    }
    true
}
