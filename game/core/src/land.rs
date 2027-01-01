//! The places of the game: what stands in them, who waits there, where to rest.
//!
//! All places lie in one world, far enough apart never to see each other. The
//! towns and the roads between them come from Ondrej's maps: `scripts/towns.py`
//! reads the maps and writes `data/`. Only the test level is made by hand.

use crate::enemy::Foe;
use crate::errands::waiting;
use crate::healer::HEALER_SIZE;
use crate::items::{Kind, Rarity};
use crate::math::{V2, v2};
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub enum Prop {
    Tree,
    Rock,
    /// One post of a fence, with a rail to the next one.
    Fence,
    /// An ordinary one, with both arms out.
    Scarecrow,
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

/// Everything about one place. What a map cannot show comes from `OWN` in `towns.py`.
pub struct Land {
    pub id: String,
    pub mid: V2,
    /// Half of its width and depth.
    pub half: V2,
    /// Where one rests, if there is a fire, and where one appears.
    pub camp: V2,
    pub fire: bool,
    pub healers: Vec<V2>,
    pub people: Vec<Person>,
    pub pond: Option<(V2, f32)>,
    pub props: Vec<(Prop, V2, f32)>,
    /// Round things and boxes that stand in the way.
    pub rounds: Vec<Round>,
    pub boxes: Vec<Block>,
    pub bridges: Vec<Bridge>,
    pub foes: Vec<(Foe, V2)>,
    /// Which group each of them belongs to, on a dangerous road. 99 is its leader.
    pub packs: Vec<u8>,
    /// 1 on an overgrown road, 2 on a forbidden one, and 0 everywhere else.
    pub danger: u8,
    pub chests: Vec<(V2, Kind, Rarity)>,
    pub exits: Vec<Exit>,
    /// A road between two towns, and not a town.
    pub road: bool,
    /// How many roads away from the start it lies.
    pub hops: u32,
    pub drawn: Drawn,
    /// Height of the ground, and distances to the nearest water and the nearest cliff.
    grids: Option<[&'static [u8]; 3]>,
}

#[derive(Clone, Copy, Debug)]
pub struct Round {
    pub at: V2,
    pub r: f32,
    pub tall: f32,
}

/// A box turned around its middle.
#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub at: V2,
    pub half: V2,
    pub turn: f32,
    pub tall: f32,
}

#[derive(Clone, Debug)]
pub struct Bridge {
    pub from: V2,
    pub to: V2,
    half: f32,
    /// Heights of the deck from one end to the other.
    deck: [f32; 9],
}

impl Bridge {
    /// How far along the bridge, from 0 to 1, and how far beside its middle.
    fn across(&self, p: V2) -> (f32, f32) {
        let (long, off) = (self.to - self.from, p - self.from);
        (off.dot(long) / long.dot(long), off.dot(v2(-long.y, long.x).norm()))
    }
}

/// Where a road leaves.
#[derive(Clone, Debug)]
pub struct Exit {
    /// The town or road it leads to.
    pub to: String,
    pub at: V2,
    /// Where one stands after coming in this way.
    pub come: V2,
}

/// Somebody who lives here and talks.
#[derive(Clone, Debug, Deserialize)]
pub struct Person {
    pub who: String,
    pub at: V2,
    /// One line for each talk. The last one tells what they know.
    pub talk: Vec<String>,
    /// The road they can tell the way to, if that is what they know.
    #[serde(default)]
    pub road: String,
    /// The part of the town whose name they know.
    #[serde(default)]
    pub part: String,
    /// They only come once nothing is left on the road that bites.
    #[serde(default)]
    pub after: bool,
}

/// What the picture needs and the rules do not.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct Drawn {
    #[serde(default)]
    pub shade: [f32; 3],
    #[serde(default)]
    pub sun: [f32; 3],
    /// Kinds of paint, each with five colours from shade to light.
    #[serde(default)]
    pub paints: Vec<(String, [String; 5])>,
    #[serde(default)]
    pub things: Vec<Thing>,
    /// Kind, paint, place and size.
    #[serde(default)]
    pub trees: Vec<(u8, usize, f32, f32, f32)>,
    /// Trees that close the view around the place.
    #[serde(default)]
    pub border: Vec<(u8, usize, f32, f32, f32)>,
    /// Plants: paint, size, middle and places around it.
    #[serde(default)]
    pub grow: Vec<(usize, f32, f32, f32, Spots)>,
    /// Every bush, its place, size and paint, where somebody has placed them by hand.
    #[serde(default)]
    pub bushes: Option<Vec<(f32, f32, f32, usize)>>,
}

/// Places around a plant, in tenths of a metre, one letter for each number.
#[derive(Clone, Debug, Deserialize)]
#[serde(from = "String")]
pub struct Spots(pub Vec<f32>);

impl From<String> for Spots {
    fn from(all: String) -> Spots {
        Spots(all.chars().map(|c| ((c as i32 & 0x3ff) - 80) as f32 / 10.0).collect())
    }
}

#[derive(Clone, Debug, Deserialize)]
pub struct Thing {
    pub at: V2,
    /// Its zero in metres, where that is not the ground below it.
    pub level: Option<f32>,
    /// How far up its middle is. The map draws high things further north.
    pub lift: f32,
    /// Lies flat, such as a bridge.
    pub flat: bool,
    /// Numbers of its parts, eleven each.
    pub parts: Vec<f32>,
}

const HALF: V2 = v2(72.0, 450.0 / 7.0);
/// How far the middles of two places are apart, and how many lie in a row.
const APART: f32 = 500.0;
const ROW: usize = 9;
const COLS: usize = 145;
const ROWS: usize = 130;

fn middle(i: usize) -> V2 {
    v2((i % ROW) as f32 * APART, (i / ROW) as f32 * APART)
}

/// One place as `towns.py` writes it. All positions count from its middle.
#[derive(Deserialize)]
struct Raw {
    id: String,
    hops: u32,
    road: bool,
    fire: bool,
    camp: V2,
    healers: Vec<V2>,
    people: Vec<Person>,
    foes: Vec<(Foe, f32, f32)>,
    packs: Vec<u8>,
    danger: u8,
    chests: Vec<(V2, Kind, Rarity)>,
    props: Vec<(Prop, f32, f32, f32)>,
    exits: Vec<(String, V2, V2)>,
    rounds: Vec<[f32; 4]>,
    boxes: Vec<[f32; 6]>,
    bridges: Vec<(f32, f32, f32, f32, f32, [f32; 9])>,
    #[serde(flatten)]
    drawn: Drawn,
}

impl Raw {
    fn place(mut self, i: usize, grids: &'static [u8]) -> Land {
        let mid = middle(i);
        self.people.extend(waiting(&self.id));
        self.people.iter_mut().for_each(|p| p.at += mid);
        self.drawn.things.iter_mut().for_each(|t| t.at += mid);
        let (high, rest) = grids.split_at(COLS * ROWS);
        let (water, cliff) = rest.split_at(COLS * ROWS);
        let mut land = Land {
            id: self.id,
            mid,
            half: HALF,
            camp: mid + self.camp,
            fire: self.fire,
            healers: self.healers.iter().map(|h| mid + *h).collect(),
            people: self.people,
            pond: None,
            props: self.props.iter().map(|p| (p.0, mid + v2(p.1, p.2), p.3)).collect(),
            rounds: self
                .rounds
                .iter()
                .map(|&[x, y, r, tall]| Round { at: mid + v2(x, y), r, tall })
                .collect(),
            boxes: self
                .boxes
                .iter()
                .map(|&[x, y, w, d, turn, tall]| Block {
                    at: mid + v2(x, y),
                    half: v2(w, d),
                    turn,
                    tall,
                })
                .collect(),
            bridges: self
                .bridges
                .iter()
                .map(|&(ax, ay, bx, by, half, deck)| Bridge {
                    from: mid + v2(ax, ay),
                    to: mid + v2(bx, by),
                    half,
                    deck,
                })
                .collect(),
            foes: self.foes.iter().map(|f| (f.0, mid + v2(f.1, f.2))).collect(),
            packs: self.packs,
            danger: self.danger,
            chests: self.chests.iter().map(|c| (mid + c.0, c.1, c.2)).collect(),
            exits: self
                .exits
                .into_iter()
                .map(|(to, at, come)| Exit { to, at: mid + at, come: mid + come })
                .collect(),
            road: self.road,
            hops: self.hops,
            drawn: self.drawn,
            grids: Some([high, water, cliff]),
        };
        crate::tower::build(&mut land);
        land
    }
}

/// Both files are packed, which takes megabytes off the download.
fn unpack(file: &[u8]) -> Vec<u8> {
    miniz_oxide::inflate::decompress_to_vec_zlib(file).expect("towns.py packs them")
}

static GRIDS: LazyLock<Vec<u8>> = LazyLock::new(|| unpack(include_bytes!("../data/towns.bin.z")));

/// Every place, the test level first.
static LANDS: LazyLock<Vec<Land>> = LazyLock::new(|| {
    let raw: Vec<Raw> = serde_json::from_slice(&unpack(include_bytes!("../data/towns.json.z")))
        .expect("the places are part of the game");
    let grids = GRIDS.as_chunks::<{ COLS * ROWS * 3 }>().0;
    let places = raw.into_iter().zip(grids).enumerate().map(|(i, (r, g))| r.place(i + 1, g));
    std::iter::once(meadow()).chain(places).collect()
});

pub fn lands() -> &'static [Land] {
    &LANDS
}

/// The Warden's meadow. It is no part of the story, only a place to test fighting.
pub static MEADOW: LazyLock<&'static Land> = LazyLock::new(|| &LANDS[0]);
/// Where every journey begins.
pub static NOONSTEAD: LazyLock<&'static Land> = LazyLock::new(|| &LANDS[1]);

fn meadow() -> Land {
    Land {
        id: "meadow".into(),
        mid: v2(0.0, 0.0),
        half: v2(24.0, 18.0),
        camp: v2(-17.0, 4.0),
        fire: true,
        healers: vec![v2(6.5, 15.8), v2(2.5, -15.8)],
        people: vec![],
        pond: Some((v2(4.0, 8.5), 5.0)),
        props: MEADOW_PROPS.to_vec(),
        rounds: vec![],
        boxes: vec![],
        bridges: vec![],
        foes: vec![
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
        packs: vec![],
        danger: 0,
        chests: vec![
            (v2(-16.5, -8.0), Kind::Greatsword, Rarity::Uncommon),
            (v2(18.5, 10.5), Kind::Bow, Rarity::Uncommon),
        ],
        exits: vec![],
        road: false,
        hops: 0,
        drawn: Drawn::default(),
        grids: None,
    }
}

impl Land {
    /// The place that holds this point, or the nearest one.
    pub fn at(p: V2) -> &'static Land {
        let cell = |v: f32| (v / APART).round().max(0.0) as usize;
        &LANDS[(cell(p.x).min(ROW - 1) + cell(p.y) * ROW).min(LANDS.len() - 1)]
    }

    /// Whether the trees stand so close here that one needs a torch.
    pub fn dark(&self) -> bool {
        const WOODS: [&str; 6] =
            ["tenley", "lowbrook", "tangle", "ochrelle", "highcrown", "eavesdeep"];
        self.id.split('-').any(|town| WOODS.contains(&town))
    }

    pub fn named(id: &str) -> Option<&'static Land> {
        LANDS.iter().find(|l| l.id == id)
    }

    /// Its number in the list of all places.
    pub fn index(&self) -> usize {
        LANDS.iter().position(|l| l.id == self.id).unwrap_or(0)
    }

    pub fn inside(&self, p: V2) -> bool {
        let off = p - self.mid;
        off.x.abs() <= self.half.x && off.y.abs() <= self.half.y
    }

    /// Where a healer stands, or far off if there is none.
    pub fn healer(&self, who: usize) -> V2 {
        self.healers.get(who).copied().unwrap_or(v2(-1e4, -1e4))
    }

    pub fn holds(&self, p: V2) -> bool {
        std::ptr::eq(Land::at(p), self)
    }

    /// Reads a grid between its points. Beyond the edge the place goes on as in a mirror.
    fn read(&self, which: usize, p: V2) -> f32 {
        let Some(grids) = self.grids else { return 128.0 };
        let fold = |v: f32| 1.0 - (v.rem_euclid(2.0) - 1.0).abs();
        let off = p - self.mid;
        let x = fold(off.x / (2.0 * self.half.x) + 0.5) * (COLS - 1) as f32;
        let y = fold(off.y / (2.0 * self.half.y) + 0.5) * (ROWS - 1) as f32;
        let (i, j) = ((x as usize).min(COLS - 2), (y as usize).min(ROWS - 2));
        let (u, v) = (x - i as f32, y - j as f32);
        let g = |i: usize, j: usize| grids[which][j * COLS + i] as f32;
        (g(i, j) * (1.0 - u) + g(i + 1, j) * u) * (1.0 - v)
            + (g(i, j + 1) * (1.0 - u) + g(i + 1, j + 1) * u) * v
    }

    /// How high the ground lies here, in metres.
    pub fn high(&self, p: V2) -> f32 {
        if self.grids.is_some() { self.read(0, p) / 10.0 - 5.0 + self.slopes(p) } else { 0.0 }
    }

    /// Beyond the edge the ground rises and closes the view. Rivers keep their valley, and
    /// the south stays low, because one looks over it from above.
    fn slopes(&self, p: V2) -> f32 {
        let off = p - self.mid;
        let out = v2(off.x.abs() - self.half.x, off.y.abs() - self.half.y);
        let far = v2(out.x.max(0.0), out.y.max(0.0)).len() - 3.0;
        if far <= 0.0 {
            return 0.0;
        }
        let soft = |t: f32| t.clamp(0.0, 1.0).powi(2) * (3.0 - 2.0 * t.clamp(0.0, 1.0));
        let tall = match self.id.as_str() {
            "goldmere" => 34.0,
            "larkspire" | "highcrown" => 20.0,
            _ => 11.0,
        };
        let south = 1.0 - 0.6 * soft(off.y / self.half.y);
        let wave = (off.x * 0.071 + off.y * 0.043).sin() + (off.y * 0.097 - off.x * 0.031).sin();
        let dry = soft(self.free(p) / 5.0);
        tall * south * dry * (0.8 + 0.2 * wave) * soft(far / 48.0)
    }

    /// How high somebody stands here, who may be on a bridge.
    pub fn floor(&self, p: V2) -> f32 {
        let deck = self.bridges.iter().filter_map(|b| {
            let long = b.to - b.from;
            let along = (p - b.from).dot(long) / long.dot(long);
            let off = (p - b.from - long * along).len();
            let inside = (-0.01..=1.01).contains(&along) && off < b.half + 0.4;
            inside.then(|| {
                let t = (along * 8.0).clamp(0.0, 7.999);
                let (i, part) = (t as usize, t.fract());
                b.deck[i] * (1.0 - part) + b.deck[i + 1] * part
            })
        });
        deck.fold(self.high(p).max(-0.3), f32::max)
    }

    /// How far it is to water or a cliff. Negative inside them.
    pub(crate) fn free(&self, p: V2) -> f32 {
        self.water(p).min(self.cliff(p))
    }

    fn water(&self, p: V2) -> f32 {
        if self.grids.is_some() { (self.read(1, p) - 128.0) / 20.0 } else { 6.0 }
    }

    fn cliff(&self, p: V2) -> f32 {
        if self.grids.is_some() { (self.read(2, p) - 128.0) / 20.0 } else { 6.0 }
    }

    /// How far into the water this is, in metres from the bank. Nothing on land and on bridges.
    pub fn wade(&self, p: V2) -> f32 {
        let on = |b: &Bridge| {
            let (along, side) = b.across(p);
            (0.0..=1.0).contains(&along) && side.abs() < b.half + 0.1
        };
        if self.bridges.iter().any(on) { 0.0 } else { (-self.water(p)).max(0.0) }
    }

    /// How deep the water looks: metres from the bank, under bridges too.
    pub fn depth(&self, p: V2) -> f32 {
        let out = -self.water(p);
        if out < 0.1 && self.grids.is_some() && self.high(p) < -0.6 { 2.0 } else { out.max(0.0) }
    }

    /// Right beside water.
    pub fn wet(&self, p: V2) -> bool {
        self.grids.is_some() && self.free(p) < 1.2 && self.high(p) < 1.0
    }

    /// Round things in the way: where and how wide.
    fn around(&self) -> impl Iterator<Item = (V2, f32)> {
        let props = self.props.iter().map(|o| (o.1, o.2 * foot(o.0)));
        props.chain(self.rounds.iter().map(|r| (r.at, r.r)))
    }
}

/// The way out of a box for something round, if it is inside.
fn out_of(block: &Block, p: V2, size: f32) -> Option<V2> {
    let far = p - block.at;
    if far.len() > block.half.len() + size {
        return None;
    }
    let (s, c) = block.turn.sin_cos();
    let off = v2(far.x * c + far.y * s, far.y * c - far.x * s);
    let back = |o: V2| block.at + v2(o.x * c - o.y * s, o.x * s + o.y * c);
    let half = block.half;
    let near = v2(off.x.clamp(-half.x, half.x), off.y.clamp(-half.y, half.y));
    let away = off - near;
    if away.len() > 1e-4 {
        return (away.len() < size).then(|| back(near + away.norm() * size));
    }
    // The middle is inside: leave through the nearest wall.
    let deep = v2(half.x - off.x.abs(), half.y - off.y.abs());
    let sign = |v: f32| if v < 0.0 { -1.0 } else { 1.0 };
    Some(back(if deep.x < deep.y {
        v2(sign(off.x) * (half.x + size), off.y)
    } else {
        v2(off.x, sign(off.y) * (half.y + size))
    }))
}

/// Whether something hard stands here.
pub fn hard(p: V2, size: f32) -> bool {
    let land = Land::at(p);
    land.around().any(|(at, r)| at.dist(p) < r + size)
        || land.boxes.iter().any(|b| out_of(b, p, size).is_some())
}

/// Trees are large, and one walks under their leaves.
fn foot(prop: Prop) -> f32 {
    if prop == Prop::Tree { 0.75 } else { 1.0 }
}

/// Water is ankle-deep this far from the bank. Further out it drowns whoever goes there.
pub const SHALLOW: f32 = 1.2;

/// Like `keep_out` for somebody who came from `was` and may walk into the water. The rails
/// of a bridge hold from both sides.
pub fn go(was: V2, p: V2, size: f32) -> V2 {
    let land = Land::at(p);
    let mut p = clear(p, size, |p| land.cliff(p));
    for b in &land.bridges {
        let ((along, side), (_, old)) = (b.across(p), b.across(was));
        if !(0.02..=0.98).contains(&along) || land.water(p) > b.half + 0.5 {
            continue;
        }
        let edge = if old.abs() < b.half {
            side.clamp(size * 0.5 - b.half, b.half - size * 0.5)
        } else if side.abs() < b.half + size || side * old < 0.0 {
            (b.half + size).copysign(old)
        } else {
            side
        };
        let long = b.to - b.from;
        p += v2(-long.y, long.x).norm() * (edge - side);
    }
    p
}

/// Moves a point out of everything that stands, out of water and back from the
/// edge of the place.
pub fn keep_out(p: V2, size: f32) -> V2 {
    let land = Land::at(p);
    clear(p, size, |p| land.free(p))
}

fn clear(mut p: V2, size: f32, free: impl Fn(V2) -> f32) -> V2 {
    let land = Land::at(p);
    let folk = land.healers.iter().copied().chain(land.people.iter().map(|p| p.at));
    for (c, r) in land.around().chain(land.pond).chain(folk.map(|h| (h, HEALER_SIZE))) {
        let away = p - c;
        if away.len() < r + size {
            let dir = if away.len() > 1e-3 { away.norm() } else { v2(0.0, 1.0) };
            p = c + dir * (r + size);
        }
    }
    for block in &land.boxes {
        p = out_of(block, p, size).unwrap_or(p);
    }
    for _ in 0..3 {
        let short = size - free(p);
        if short <= 0.0 {
            break;
        }
        let slope = v2(
            free(p + v2(0.5, 0.0)) - free(p - v2(0.5, 0.0)),
            free(p + v2(0.0, 0.5)) - free(p - v2(0.0, 0.5)),
        );
        p += slope.norm() * short;
    }
    let (off, room) = (p - land.mid, land.half - v2(size, size));
    land.mid + v2(off.x.clamp(-room.x, room.x), off.y.clamp(-room.y, room.y))
}

/// How high whatever stands here reaches, in metres. The 3D camera stays out of it.
pub fn top(p: V2) -> f32 {
    let land = Land::at(p);
    let ground = land.high(p);
    let mut high: f32 = ground;
    for &(prop, at, size) in &land.props {
        let (tall, wide) = match prop {
            Prop::Tree => (3.4 * size, 1.3 * size),
            Prop::Rock => (1.3 * size, size),
            _ => (0.0, 0.0),
        };
        if at.dist(p) < wide {
            high = high.max(tall);
        }
    }
    for r in land.rounds.iter().filter(|r| r.tall > 0.0) {
        if r.at.dist(p) < r.r + 0.5 {
            high = high.max(ground + r.tall);
        }
    }
    for b in &land.boxes {
        if out_of(b, p, 0.6).is_some() {
            high = high.max(land.high(b.at) + b.tall);
        }
    }
    high
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nobody_and_nothing_stands_inside_something_else() {
        for land in lands() {
            let mut spots = vec![land.camp, land.camp + v2(1.8, 0.6)];
            spots.extend(land.foes.iter().map(|f| f.1));
            spots.extend(land.chests.iter().map(|c| c.0));
            spots.extend(land.exits.iter().map(|e| e.come));
            for p in spots {
                assert!(!hard(p, 0.5), "{} {:?}", land.id, p - land.mid);
                assert!(land.free(p) > 0.3, "{} in water {:?}", land.id, p - land.mid);
            }
            for &h in land.healers.iter().chain(land.people.iter().map(|p| &p.at)) {
                assert!(!hard(h, 0.35), "{} {:?}", land.id, h - land.mid);
            }
        }
    }

    #[test]
    fn every_road_can_be_walked_both_ways() {
        for land in lands() {
            for e in &land.exits {
                let there = Land::named(&e.to).expect("it leads somewhere");
                assert!(there.exits.iter().any(|b| b.to == land.id), "{} {}", land.id, e.to);
                assert!(e.come.dist(e.at) > 5.0, "{} {}", land.id, e.to);
            }
        }
    }
}
