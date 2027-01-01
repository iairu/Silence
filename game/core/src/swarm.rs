//! Cartbees. They live in an old apple cart and chase whatever moves fastest,
//! whoever that is. Blades only scatter them. Walk, and they leave you alone;
//! the cart is what ends them.

use crate::STEP;
use crate::enemy::{Foe, Mood};
use crate::player::Act;
use crate::world::World;

/// Slower than this, nothing bothers them. Walking is slower.
const QUICK: f32 = 6.5;
const NOTICE: f32 = 8.0;
const INTEREST: f32 = 2.5;
const FAR: f32 = 16.0;

impl World {
    /// Bees that are not in the middle of an attack. `taken`: somebody else attacks.
    pub(crate) fn swarm(&mut self, i: usize, taken: bool) {
        let body = &self.body;
        let pace = match body.act {
            Act::Dodge { .. } | Act::Dash { .. } | Act::Follow { .. } => 12.0,
            _ => body.moving,
        };
        // The player is number 0.
        let all = (!body.spirit).then_some((0, body.at, pace)).into_iter().chain(
            self.foes
                .iter()
                .filter(|f| !matches!(f.foe, Foe::Bees | Foe::Cart))
                .map(|f| (f.id, f.at, f.pace)),
        );
        let all: Vec<_> = all.collect();
        let f = &mut self.foes[i];
        let (speed, home) = (f.foe.stats().speed, f.home);
        let near = all.iter().filter(|a| a.2 > QUICK && a.1.dist(f.at) < NOTICE);
        if let Some(&(id, ..)) = near.max_by(|a, b| a.2.total_cmp(&b.2)) {
            (f.prey, f.wait) = (Some(id), INTEREST);
        }
        f.wait = (f.wait - STEP).max(0.0);
        let prey = f.prey.filter(|_| f.wait > 0.0 && f.at.dist(home) < FAR);
        let Some(&(id, at, _)) = prey.and_then(|p| all.iter().find(|a| a.0 == p)) else {
            f.mood = Mood::Idle;
            f.prey = None;
            let back = home - f.at;
            f.at += back.norm() * (speed * STEP).min(back.len());
            return;
        };
        let to = at - f.at;
        f.mood = Mood::Chase;
        f.facing = to.norm();
        if id == 0 && to.len() < f.reach() {
            self.body.fight = self.body.fight.max(1.0);
            if !taken {
                f.mood = Mood::Windup { shape: f.next_shape(), t: 0.0 };
            }
        } else if id != 0 && to.len() < 1.0 {
            f.wait = 0.0;
            if let Some(stung) = self.foes.iter_mut().find(|o| o.id == id) {
                stung.health -= 5.0;
                stung.mood = Mood::Staggered { t: 1.0 };
            }
        } else {
            f.at += f.facing * (speed * STEP).min(to.len());
        }
    }
}
