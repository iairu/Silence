//! What makes each kind of weapon its own: what its charged and its sprinting attack do
//! besides the damage, and the one thing that only it can. How it swings is in
//! `data/weapons.json`. The third blow belongs to the character, and is in `thirds.rs`.

use crate::combat::{Home, Moves, Shape, Shot};
use crate::enemy::{Enemy, Mood};
use crate::items::{Kind, WEAPONS};
use crate::math::V2;
use crate::world::{Event, World};
use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Deserialize)]
pub struct Weapon {
    pub name: String,
    /// What it feels like to fight with it, and how it strikes.
    pub idea: String,
    pub normal: String,
    pub charged: String,
    pub sprinting: String,
    pub base: f32,
    #[serde(flatten)]
    pub moves: Moves,
}

static ALL: LazyLock<Vec<Weapon>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../data/weapons.json")).expect("it is part of the game")
});

/// Nothing but weapons has moves. Whatever else one asks for strikes like a blade.
pub fn weapon(kind: Kind) -> &'static Weapon {
    &ALL[WEAPONS.iter().position(|k| *k == kind).unwrap_or(0)]
}

/// An attack at a run: how fast, how long, how wide, and how hard.
pub fn run(kind: Kind) -> (f32, f32, f32, f32) {
    match kind {
        Kind::Greatsword => (8.0, 0.45, 1.7, 1.7),
        Kind::Staff => (13.0, 0.34, 0.8, 1.1),
        Kind::Chain => (15.0, 0.3, 0.9, 1.2),
        Kind::Hammer => (7.0, 0.6, 1.9, 1.6),
        Kind::Pot => (11.0, 0.5, 1.0, 1.2),
        Kind::Bell => (9.0, 0.45, 1.5, 1.5),
        Kind::Masks => (12.0, 0.28, 0.95, 1.2),
        Kind::Spear => (11.0, 0.42, 0.9, 1.5),
        Kind::Scythe => (9.0, 0.5, 1.8, 1.3),
        Kind::Knives => (15.0, 0.2, 0.9, 1.6),
        _ => (10.0, 0.28, 0.95, 1.2),
    }
}

/// Stops somebody for a while. The big ones shake it off sooner.
fn stop(f: &mut Enemy, t: f32) {
    let big = f.foe.heavy() || f.leads();
    f.mood = Mood::Staggered { t: if big { t * 0.4 } else { t } };
}

impl World {
    fn holds(&self) -> Kind {
        self.hero.weapon.kind
    }

    /// Half the angle of a charged blow. Some go all the way round.
    pub(crate) fn charged_arc(&self, m: &Moves) -> f32 {
        match self.holds() {
            Kind::Staff | Kind::Hammer | Kind::Bell | Kind::Scythe => std::f32::consts::PI,
            _ => m.arc * 1.2,
        }
    }

    /// How much harder a blow lands on this enemy, and how far it pushes.
    pub(crate) fn lands(&mut self, i: usize, reach: f32, heavy: bool) -> (f32, f32) {
        let f = &self.foes[i];
        let to = f.at - self.body.at;
        match self.holds() {
            // The tip of a spear, the back of an enemy, a hard shell.
            Kind::Spear if to.len() > 0.68 * reach => (2.0, 1.0),
            Kind::Knives if f.facing.dot(to.norm()) > 0.3 => (1.5, 1.0),
            Kind::Hammer if f.foe.heavy() || f.leads() => (1.35, 1.0),
            Kind::Smith => {
                let hot = self.body.hot > 0 && !heavy;
                self.body.hot -= hot as u8;
                let tenth = self.body.combo % 10 == 9;
                (if tenth { 2.2 } else { 1.0 } * if hot { 1.6 } else { 1.0 }, 1.0)
            }
            Kind::Staff => (1.0, 1.7),
            Kind::Chain => (1.0, if heavy { 0.0 } else { -0.6 }),
            _ => (1.0, 1.0),
        }
    }

    /// Whether the other end of a staff reaches somebody behind the player.
    pub(crate) fn behind(&self, f: &Enemy, reach: f32) -> bool {
        let to = f.at - self.body.at;
        self.holds() == Kind::Staff && to.len() < 0.8 * reach + f.size()
    }

    /// What a charged blow does to everybody it has hit, the nearest first.
    pub(crate) fn after_charged(&mut self, reach: f32, mut hit: Vec<usize>) {
        let at = self.body.at;
        hit.sort_by(|a, b| self.foes[*a].at.dist(at).total_cmp(&self.foes[*b].at.dist(at)));
        let first = hit.first().copied();
        let ring = |radius| Event::Ring { at, radius, friendly: true };
        match self.holds() {
            Kind::Staff => {
                self.events.push(ring(reach));
                for i in hit {
                    let f = &mut self.foes[i];
                    if !f.foe.heavy() {
                        f.push = (f.at - at).norm() * 15.0;
                    }
                }
            }
            Kind::Chain => {
                if let Some(i) = first {
                    let f = &mut self.foes[i];
                    stop(f, 1.5);
                    if !f.foe.heavy() {
                        f.push = (at - f.at) * 4.5;
                    }
                }
            }
            Kind::Hammer => {
                self.events.push(ring(reach));
                hit.into_iter().for_each(|i| stop(&mut self.foes[i], 1.2));
            }
            Kind::Smith => self.body.hot = 3,
            Kind::Pot => first.into_iter().for_each(|i| stop(&mut self.foes[i], 3.0)),
            Kind::Bell => {
                self.events.extend([Event::Toll, ring(reach)]);
                hit.into_iter().for_each(|i| stop(&mut self.foes[i], 1.0));
                self.make_noise(16.0);
            }
            Kind::Masks => {
                // The player slips past, and they go on looking where the other face was.
                self.body.push = self.body.facing * 15.0;
                let near = self.foes.iter_mut().filter(|f| f.at.dist(at) < 6.0);
                near.for_each(|f| stop(f, 1.1));
            }
            Kind::Spear => first.into_iter().for_each(|i| stop(&mut self.foes[i], 2.6)),
            _ => {}
        }
    }

    /// Somebody has been run into.
    pub(crate) fn ran_into(&mut self, i: usize) {
        let facing = self.body.facing;
        let kind = self.holds();
        let f = &mut self.foes[i];
        match kind {
            Kind::Chain | Kind::Masks => stop(f, 0.9),
            Kind::Pot | Kind::Bell if !f.foe.heavy() => f.push = facing * 11.0,
            _ => {}
        }
    }

    /// The smith's hammer flies out, and comes back to the hand.
    pub(crate) fn throw_hammer(&mut self, dir: V2, damage: f32) {
        let id = self.id();
        self.events.push(Event::Swing { heavy: true, round: false });
        self.shots.push(Shot {
            id,
            at: self.body.at + dir * 0.6,
            vel: dir * 15.0,
            radius: 0.35,
            damage,
            left: 0.42,
            friendly: true,
            pierce: true,
            seek: false,
            bounces: 0,
            home: Home::Later,
            shape: None,
            already_hit: vec![],
        });
    }

    /// Small shots land in the pot, and fly back out.
    pub(crate) fn caught(&mut self, vel: V2, damage: f32) -> bool {
        let guards = matches!(self.body.act, crate::player::Act::Guard { .. });
        if !guards || self.holds() != Kind::Pot || self.body.facing.dot(vel.norm()) > -0.2 {
            return false;
        }
        let id = self.id();
        let at = self.body.at;
        self.events.push(Event::Parried { at, shape: Shape::Bolt });
        self.shots.push(Shot {
            id,
            at: at - vel.norm() * 0.7,
            vel: vel * -1.3,
            radius: 0.3,
            damage: damage.max(self.hero.strength()),
            left: 1.2,
            friendly: true,
            pierce: false,
            seek: false,
            bounces: 0,
            home: Home::Never,
            shape: None,
            already_hit: vec![],
        });
        true
    }

    /// Whoever wears the face of the one who struck makes the others hesitate.
    pub(crate) fn after_parry(&mut self) {
        if self.holds() == Kind::Masks {
            let at = self.body.at;
            let near = self.foes.iter_mut().filter(|f| f.at.dist(at) < 8.0);
            near.for_each(|f| {
                if !matches!(f.mood, Mood::Staggered { .. }) {
                    stop(f, 0.9);
                }
            });
        }
    }
}
