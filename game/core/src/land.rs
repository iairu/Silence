//! The places of the game: what stands in them, who waits there, where to rest.
//!
//! All places lie in one world, far enough apart never to see each other.

use crate::enemy::Foe;
use crate::healer::HEALER_SIZE;
use crate::items::{Kind, Rarity};
use crate::math::{V2, v2};
use crate::noonstead;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Prop {
    Tree,
    Rock,
    /// One post of a fence, with a rail to the next one.
    Fence,
    /// An ordinary one, with both arms out.
    Scarecrow,
    /// Its leaves have turned.
    GoldTree,
    Tower,
    Well,
}

/// Things that stand in the way: what, where, how big.
const MEADOW_PROPS: [(Prop, V2, f32); 32] = [
    (Prop::Tree, v2(-21.0, -2.0), 0.7),
    (Prop::Tree, v2(-19.0, 10.5), 0.8),
    (Prop::Tree, v2(-13.5, 13.5), 0.7),
    (Prop::Rock, v2(-12.0, -1.5), 0.8),
    (Prop::Tree, v2(-14.5, -11.0), 0.9),
    (Prop::Rock, v2(-6.5, -13.5), 1.0),
    (Prop::Tree, v2(-5.5, 13.5), 0.7),
    (Prop::Rock, v2(-2.5, 1.0), 0.7),
    (Prop::Tree, v2(1.5, -8.5), 0.8),
    (Prop::Rock, v2(5.0, -14.5), 1.0),
    (Prop::Tree, v2(11.5, 13.5), 0.9),
    (Prop::Rock, v2(12.5, 4.0), 0.8),
    (Prop::Tree, v2(20.5, 5.0), 0.8),
    (Prop::Rock, v2(9.0, -4.0), 0.9),
    (Prop::Rock, v2(21.5, -4.5), 1.0),
    (Prop::Tree, v2(21.5, 14.0), 0.8),
    (Prop::Fence, v2(-11.4, 1.0), 0.35),
    (Prop::Fence, v2(-10.3, 0.9), 0.35),
    (Prop::Fence, v2(-9.2, 0.9), 0.35),
    (Prop::Fence, v2(-8.1, 1.0), 0.35),
    (Prop::Fence, v2(-5.6, -4.4), 0.35),
    (Prop::Fence, v2(-4.5, -4.5), 0.35),
    (Prop::Fence, v2(-3.4, -4.5), 0.35),
    (Prop::Fence, v2(-2.3, -4.4), 0.35),
    (Prop::Fence, v2(7.0, -9.6), 0.35),
    (Prop::Fence, v2(7.1, -10.7), 0.35),
    (Prop::Fence, v2(7.1, -11.8), 0.35),
    (Prop::Fence, v2(7.0, -12.9), 0.35),
    (Prop::Scarecrow, v2(-5.2, -8.4), 0.35),
    (Prop::Scarecrow, v2(-1.0, -12.8), 0.35),
    (Prop::Scarecrow, v2(4.2, -11.0), 0.35),
    (Prop::Scarecrow, v2(-9.4, -10.6), 0.35),
];

/// A house: a box with a pitched roof along its longer side.
#[derive(Clone, Copy, Debug)]
pub struct Home {
    pub at: V2,
    pub half: V2,
    /// Heights of the walls and of the roof on top of them.
    pub wall: f32,
    pub roof: f32,
    /// Names of the wall's and the roof's colour.
    pub paint: [&'static str; 2],
}

pub struct Land {
    pub id: &'static str,
    pub mid: V2,
    /// Half of its width and depth.
    pub half: V2,
    pub camp: V2,
    pub healers: [V2; 2],
    pub pond: Option<(V2, f32)>,
    /// Those the map shows, and those it does not.
    pub props: [&'static [(Prop, V2, f32)]; 2],
    pub homes: &'static [Home],
    pub foes: &'static [(Foe, V2)],
    pub chests: [(V2, Kind, Rarity); 2],
}

/// The Warden's meadow. It is no part of the story, only a place to test fighting.
pub static MEADOW: Land = Land {
    id: "meadow",
    mid: v2(0.0, 0.0),
    half: v2(24.0, 18.0),
    camp: v2(-17.0, 4.0),
    healers: [v2(6.5, 15.8), v2(2.5, -15.8)],
    pond: Some((v2(4.0, 8.5), 5.0)),
    props: [&MEADOW_PROPS, &[]],
    homes: &[],
    foes: &[
        (Foe::Boar, v2(-5.5, 3.5)),
        (Foe::Boar, v2(-8.0, -6.0)),
        (Foe::Spitter, v2(-4.0, 9.5)),
        (Foe::Spitter, v2(-3.0, -5.5)),
        (Foe::Mauler, v2(-13.5, -7.0)),
        (Foe::Boar, v2(4.0, -2.0)),
        (Foe::Mauler, v2(15.5, 9.0)),
        (Foe::Spitter, v2(17.5, 6.5)),
        (Foe::Boar, v2(10.0, 1.0)),
        (Foe::Warden, v2(15.0, -10.5)),
    ],
    chests: [
        (v2(-16.5, -8.0), Kind::Greatsword, Rarity::Uncommon),
        (v2(18.5, 10.5), Kind::Bow, Rarity::Uncommon),
    ],
};

const TOWN: V2 = v2(500.0, 0.0);

/// A point on a town's map sheet, which is 1440 by 900 and squeezed to 0.70 upwards.
pub const fn at(x: f32, y: f32) -> V2 {
    v2(TOWN.x + (x - 720.0) / 10.0, TOWN.y + (y - 450.0) / 7.0)
}

/// Where every journey begins. Enemies are few and only outside the town, each
/// kind met alone first.
pub static NOONSTEAD: Land = Land {
    id: "noonstead",
    mid: TOWN,
    half: v2(72.0, 450.0 / 7.0),
    camp: at(400.0, 715.0),
    healers: [at(765.0, 505.0), at(1180.0, 500.0)],
    pond: None,
    props: [
        &noonstead::PROPS,
        &[
            // The halfway stone, where people take their hats off.
            (Prop::Rock, at(775.0, 60.0), 1.1),
            (Prop::Scarecrow, at(860.0, 110.0), 0.35),
            (Prop::Scarecrow, at(1000.0, 90.0), 0.35),
            (Prop::Scarecrow, at(1035.0, 160.0), 0.35),
        ],
    ],
    homes: &noonstead::HOMES,
    foes: &[
        (Foe::Boar, at(530.0, 712.0)),
        (Foe::Listener, at(935.0, 145.0)),
        (Foe::Boar, at(1110.0, 250.0)),
        (Foe::Crow, at(1290.0, 185.0)),
        (Foe::Crow, at(1300.0, 196.0)),
        (Foe::Nodder, at(735.0, 75.0)),
    ],
    chests: [
        (at(190.0, 200.0), Kind::Greatsword, Rarity::Uncommon),
        (at(1260.0, 690.0), Kind::Bow, Rarity::Uncommon),
    ],
};

impl Land {
    /// The place that holds this point, or the nearest one.
    pub fn at(p: V2) -> &'static Land {
        if p.x < TOWN.x * 0.5 { &MEADOW } else { &NOONSTEAD }
    }

    pub fn inside(&self, p: V2) -> bool {
        let off = p - self.mid;
        off.x.abs() <= self.half.x && off.y.abs() <= self.half.y
    }

    pub fn holds(&self, p: V2) -> bool {
        std::ptr::eq(Land::at(p), self)
    }

    pub fn things(&self) -> impl Iterator<Item = (Prop, V2, f32)> {
        self.props.iter().flat_map(|some| some.iter().copied())
    }
}

/// The way out of a house for something round, if it is inside.
fn out_of(home: &Home, p: V2, size: f32) -> Option<V2> {
    let off = p - home.at;
    let near = v2(off.x.clamp(-home.half.x, home.half.x), off.y.clamp(-home.half.y, home.half.y));
    let away = off - near;
    if away.len() > 1e-4 {
        return (away.len() < size).then(|| home.at + near + away.norm() * size);
    }
    // The middle is inside: leave through the nearest wall.
    let deep = v2(home.half.x - off.x.abs(), home.half.y - off.y.abs());
    let sign = |v: f32| if v < 0.0 { -1.0 } else { 1.0 };
    Some(if deep.x < deep.y {
        v2(home.at.x + sign(off.x) * (home.half.x + size), p.y)
    } else {
        v2(p.x, home.at.y + sign(off.y) * (home.half.y + size))
    })
}

/// Whether something hard stands here.
pub fn hard(p: V2, size: f32) -> bool {
    let land = Land::at(p);
    land.things().any(|o| o.1.dist(p) < o.2 * foot(o.0) + size)
        || land.homes.iter().any(|h| out_of(h, p, size).is_some())
}

/// Trees in the town are large, and one walks under their leaves.
fn foot(prop: Prop) -> f32 {
    if matches!(prop, Prop::GoldTree | Prop::Tree) { 0.75 } else { 1.0 }
}

/// Moves a point out of everything that stands and the edge of the place.
pub fn keep_out(mut p: V2, size: f32) -> V2 {
    let land = Land::at(p);
    let round = land
        .things()
        .map(|o| (o.1, o.2 * foot(o.0)))
        .chain(land.pond)
        .chain(land.healers.map(|h| (h, HEALER_SIZE)));
    for (c, r) in round {
        let away = p - c;
        if away.len() < r + size {
            let dir = if away.len() > 1e-3 { away.norm() } else { v2(0.0, 1.0) };
            p = c + dir * (r + size);
        }
    }
    for home in land.homes {
        p = out_of(home, p, size).unwrap_or(p);
    }
    let (off, room) = (p - land.mid, land.half - v2(size, size));
    land.mid + v2(off.x.clamp(-room.x, room.x), off.y.clamp(-room.y, room.y))
}

/// How high whatever stands here reaches, in metres. The 3D camera stays out of it.
pub fn top(p: V2) -> f32 {
    let land = Land::at(p);
    let mut high: f32 = 0.0;
    for (prop, at, size) in land.things() {
        let (tall, wide) = match prop {
            Prop::Tree | Prop::GoldTree => (3.4 * size, 1.3 * size),
            Prop::Tower => (20.0, size + 0.5),
            Prop::Rock => (1.3 * size, size),
            _ => (0.0, 0.0),
        };
        if at.dist(p) < wide {
            high = high.max(tall);
        }
    }
    for h in land.homes {
        if out_of(h, p, 0.6).is_some() {
            high = high.max(h.wall + h.roof);
        }
    }
    high
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_and_nothing_stands_inside_something_else() {
        for land in [&MEADOW, &NOONSTEAD] {
            let mut spots = vec![land.camp, land.camp + v2(1.8, 0.6)];
            spots.extend(land.foes.iter().map(|f| f.1));
            spots.extend(land.chests.iter().map(|c| c.0));
            for p in spots {
                assert!(!hard(p, 0.6), "{} {p:?}", land.id);
            }
            for h in land.healers {
                assert!(!hard(h, 0.4), "{} {h:?}", land.id);
            }
        }
    }
}
