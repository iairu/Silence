//! What each of the twelve characters wears and carries, after their drawings.

use crate::actors::{Kit, turned};
use bevy::prelude::*;
use rpg_core::who::Who;
use std::f32::consts::FRAC_PI_2;

#[derive(Clone, Copy, PartialEq)]
enum Hat {
    None,
    Hood,
    Brim,
    Top,
    Helmet,
    Witch,
}

struct Dress {
    top: &'static str,
    skirt: &'static str,
    skin: &'static str,
    hair: &'static str,
    long: bool,
    hat: (Hat, &'static str),
    scarf: Option<&'static str>,
    cape: Option<&'static str>,
}

fn dress(who: Who) -> Dress {
    use Who::*;
    let plain = Dress {
        top: "cream",
        skirt: "cream",
        skin: "skin",
        hair: "brown",
        long: false,
        hat: (Hat::None, ""),
        scarf: None,
        cape: None,
    };
    match who {
        Fighter => plain,
        Helper => Dress { hat: (Hat::Hood, "cream"), ..plain },
        Traveller => Dress { skin: "tan", hair: "dark", hat: (Hat::Brim, "brown"), ..plain },
        Warden => Dress {
            skirt: "crimson",
            hair: "ginger",
            long: true,
            scarf: Some("crimson"),
            cape: Some("navy"),
            ..plain
        },
        Linkbearer => Dress {
            top: "navy",
            skirt: "violet",
            hair: "dark",
            hat: (Hat::Hood, "navy"),
            cape: Some("navy"),
            ..plain
        },
        Reckoner => {
            Dress { hair: "silver", hat: (Hat::Top, "violet"), scarf: Some("crimson"), ..plain }
        }
        Smith => {
            Dress { top: "navy", skirt: "brown", hair: "ginger", scarf: Some("crimson"), ..plain }
        }
        Mender => Dress { top: "green", skirt: "green", hair: "silver", long: true, ..plain },
        Hearthkeeper => {
            Dress { top: "crimson", hair: "teal", long: true, scarf: Some("gold"), ..plain }
        }
        Bellringer => Dress {
            skirt: "teal",
            hair: "dark",
            long: true,
            hat: (Hat::Helmet, "teal"),
            scarf: Some("gold"),
            cape: Some("crimson"),
            ..plain
        },
        Storyteller => Dress {
            skirt: "crimson",
            hair: "ginger",
            long: true,
            hat: (Hat::Witch, "violet"),
            scarf: Some("gold"),
            cape: Some("teal"),
            ..plain
        },
        Courier => Dress {
            top: "crimson",
            skirt: "crimson",
            skin: "tan",
            hat: (Hat::Brim, "cream"),
            scarf: Some("gold"),
            cape: Some("gold"),
            ..plain
        },
    }
}

/// Somebody who lives in a town. The same number always gives the same person.
pub fn townsfolk(p: &mut ChildSpawnerCommands, kit: &Kit, n: usize) {
    const CLOTH: [&str; 8] =
        ["cream", "navy", "crimson", "green", "violet", "teal", "gold", "brown"];
    const HAIR: [&str; 4] = ["brown", "dark", "ginger", "silver"];
    let pick = |of: &[&'static str], step: usize| of[(n * step + n / 3) % of.len()];
    let extra = pick(&CLOTH, 5);
    let hat = [Hat::None, Hat::Brim, Hat::None, Hat::Hood, Hat::None][n % 5];
    let d = Dress {
        top: pick(&CLOTH, 3),
        skirt: pick(&CLOTH, 1),
        skin: pick(&["skin", "tan"], 1),
        hair: pick(&HAIR, 1),
        long: n % 2 == 1,
        hat: (hat, extra),
        scarf: n.is_multiple_of(3).then_some(extra),
        cape: None,
    };
    figure(p, kit, d, false);
    if n % 4 == 2 {
        p.spawn(kit.part("slab", "cream", [0.0, 0.7, 0.3], [0.4, 0.62, 0.08]));
    }
}

/// The body without weapon. A spirit is the same person, all in one paint.
pub fn clothes(p: &mut ChildSpawnerCommands, kit: &Kit, who: Who, spirit: bool) {
    figure(p, kit, dress(who), spirit);
    let paint = |name: &'static str| if spirit { "spirit" } else { name };
    let mut put = |mesh, name, at, size| {
        p.spawn(kit.part(mesh, paint(name), at, size));
    };
    match who {
        Who::Warden => {
            for x in [-0.33, 0.33] {
                put("ball", "steel", [x, 1.02, 0.0], [0.17, 0.14, 0.17]);
            }
        }
        // Aprons, and the courier's feather.
        Who::Smith => put("slab", "brown", [0.0, 0.72, 0.29], [0.4, 0.62, 0.08]),
        Who::Hearthkeeper => put("slab", "gold", [0.0, 0.66, 0.31], [0.36, 0.6, 0.08]),
        Who::Courier => put("ball", "teal", [0.3, 1.94, -0.12], [0.07, 0.24, 0.1]),
        _ => {}
    }
}

fn figure(p: &mut ChildSpawnerCommands, kit: &Kit, d: Dress, spirit: bool) {
    let paint = |name: &'static str| if spirit { "spirit" } else { name };
    let mut put = |mesh, name, at, size| {
        p.spawn(kit.part(mesh, paint(name), at, size));
    };
    put("cone", d.skirt, [0.0, 0.56, 0.0], [0.86, 0.95, 0.74]);
    put("pill", d.top, [0.0, 0.84, 0.0], [0.56, 0.38, 0.48]);
    put("ball", d.skin, [0.0, 1.42, 0.04], [0.33, 0.33, 0.33]);
    put("ball", d.hair, [0.0, 1.64, -0.14], [0.34, 0.2, 0.3]);
    if d.long {
        put("pill", d.hair, [0.0, 1.22, -0.27], [0.46, 0.34, 0.2]);
    }
    if let Some(scarf) = d.scarf {
        put("ball", scarf, [0.0, 1.16, 0.04], [0.27, 0.11, 0.25]);
    }
    if let Some(cape) = d.cape {
        put("cone", cape, [0.0, 0.72, -0.24], [0.95, 1.1, 0.36]);
    }
    let hat = d.hat.1;
    match d.hat.0 {
        Hat::None => {}
        Hat::Hood => {
            put("ball", hat, [0.0, 1.54, -0.12], [0.4, 0.42, 0.34]);
            put("ball", hat, [0.0, 1.14, 0.0], [0.38, 0.15, 0.32]);
        }
        Hat::Brim => {
            put("ball", hat, [0.0, 1.74, -0.12], [0.47, 0.06, 0.42]);
            put("ball", hat, [0.0, 1.84, -0.14], [0.27, 0.2, 0.26]);
        }
        Hat::Top => {
            put("ball", hat, [0.0, 1.72, -0.02], [0.46, 0.05, 0.43]);
            put("pill", hat, [0.0, 1.95, -0.04], [0.46, 0.25, 0.46]);
        }
        Hat::Helmet => put("ball", hat, [0.0, 1.66, -0.02], [0.37, 0.24, 0.37]),
        Hat::Witch => {
            put("ball", hat, [0.0, 1.75, -0.14], [0.52, 0.06, 0.45]);
            put("cone", hat, [0.0, 2.06, -0.17], [0.5, 0.66, 0.48]);
        }
    }
    for x in [-0.12, 0.12] {
        // Tall eyes with a narrow pupil, as Ondrej draws them.
        p.spawn(kit.part("dot", "bone", [x, 1.53, 0.31], [0.095, 0.14, 0.05]));
        p.spawn(kit.part("dot", "dark", [x, 1.53, 0.36], [0.045, 0.1, 0.03]));
        p.spawn(kit.part("pill", paint("brown"), [x * 1.4, 0.2, 0.0], [0.2, 0.2, 0.26]));
    }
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
    p.spawn(kit.part("dot", "skin", [0.0, 0.0, 0.1], [0.12, 0.12, 0.12]));
    true
}
