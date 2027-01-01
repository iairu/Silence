use rpg_core::abilities::*;
use rpg_core::combat::{Shape, moves};
use rpg_core::enemy::{Enemy, Foe, Gift, Mood};
use rpg_core::healer::Unseen;
use rpg_core::items::*;
use rpg_core::land::{Land, MEADOW, NOONSTEAD, SHALLOW, keep_out};
use rpg_core::math::{Rng, V2, v2};
use rpg_core::player::Act;
use rpg_core::quest::{Progress, QUESTS, Quest, Step};
use rpg_core::talk::Topic;
use rpg_core::who::Who;
use rpg_core::{Command, Event, Input, World};

/// A world with one enemy right next to the player, in open ground.
fn duel(foe: Foe) -> World {
    let mut w = World::demo(World::new(7));
    w.foes.retain(|f| f.foe == foe);
    w.foes.truncate(1);
    w.body.at = v2(-9.0, -3.0);
    // Shooters need some distance for their bolts to be seen coming.
    let gap = if foe == Foe::Spitter { 5.0 } else { 1.5 };
    w.foes[0].at = v2(-9.0 + gap, -3.0);
    w.foes[0].home = w.foes[0].at;
    w
}

/// Steps until the enemy's attack is about to land, then raises the guard.
fn parry(w: &mut World) -> Vec<Event> {
    for _ in 0..600 {
        let close = match w.foes[0].mood {
            Mood::Windup { shape: Shape::Rush, .. } => false,
            Mood::Windup { shape, t } => w.foes[0].windup(shape) - t < 0.1,
            Mood::Rushing { .. } => true,
            _ => false,
        };
        let bolt = w.shots.iter().any(|s| s.at.dist(w.body.at) < 1.4);
        let wait = matches!(w.foes[0].mood, Mood::Windup { shape: Shape::Bolt, .. });
        w.step(Input { guard: (close && !wait) || bolt, ..Default::default() });
        if w.events.iter().any(|e| matches!(e, Event::Parried { .. })) {
            return std::mem::take(&mut w.events);
        }
    }
    panic!("no parry in ten seconds");
}

#[test]
fn a_parry_stores_the_shape_it_stopped_and_costs_no_health() {
    for (foe, shape) in
        [(Foe::Boar, Shape::Rush), (Foe::Spitter, Shape::Bolt), (Foe::Mauler, Shape::Slam)]
    {
        let mut w = duel(foe);
        let health = w.body.health;
        parry(&mut w);
        assert_eq!(w.body.echoes.iter().map(|e| e.shape).collect::<Vec<_>>(), [shape]);
        assert_eq!(w.body.health, health);
    }
}

#[test]
fn the_attack_after_a_parry_is_a_heavy_that_lets_the_echo_out() {
    let mut w = duel(Foe::Mauler);
    parry(&mut w);
    assert!(matches!(w.foes[0].mood, Mood::Staggered { .. }));
    let before = w.foes[0].health;
    w.step(Input::default());
    w.step(Input { attack: true, ..Default::default() });
    assert!(matches!(w.body.act, Act::Heavy { .. }));
    for _ in 0..20 {
        w.step(Input::default());
    }
    assert!(w.events.iter().any(|e| matches!(e, Event::Released { .. })));
    assert!(w.body.echoes.is_empty());
    let hits = w.events.iter().filter(|e| matches!(e, Event::Hit { .. })).count();
    assert_eq!(hits, 2, "the blade and its shockwave each hit once");
    assert!(w.foes.is_empty() || w.foes[0].health < before);
}

#[test]
fn a_held_guard_blocks_but_does_not_parry() {
    let mut w = duel(Foe::Mauler);
    for _ in 0..240 {
        w.step(Input { guard: true, ..Default::default() });
    }
    assert!(w.events.iter().any(|e| matches!(e, Event::Blocked { .. })));
    assert!(!w.events.iter().any(|e| matches!(e, Event::Parried { .. })));
}

#[test]
fn only_the_blade_can_block() {
    assert!(moves(Kind::Blade).blocks);
    assert!(!moves(Kind::Greatsword).blocks && !moves(Kind::Bow).blocks);
}

#[test]
fn sprinting_is_free_outside_a_fight_and_costs_stamina_inside_one() {
    let mut w = World::new(1);
    w.foes.clear();
    let run = Input { mv: v2(1.0, 0.0), sprint: true, ..Default::default() };
    for _ in 0..30 {
        w.step(run);
    }
    assert_eq!(w.body.stamina, 100.0);
    w.body.fight = 4.0;
    for _ in 0..30 {
        w.step(run);
    }
    assert!(w.body.stamina < 95.0);
}

#[test]
fn a_healer_lifts_you_where_you_are_and_keeps_your_progress() {
    let mut w = duel(Foe::Mauler);
    w.body.health = 1.0;
    w.hero.scrap[0] = 5;
    for _ in 0..240 {
        w.step(Input::default());
    }
    assert_eq!(w.events.iter().filter(|e| **e == Event::Fell).count(), 1);
    assert!(w.body.spirit && w.body.at.dist(v2(-9.0, -3.0)) < 1.0, "a spirit where it fell");
    assert!(w.foes.iter().all(|f| f.mood == Mood::Idle), "no enemy sees a spirit");

    // A spirit stays one after a reload.
    let text = serde_json::to_string(&w.save()).unwrap();
    assert!(World::from_save(serde_json::from_str(&text).unwrap()).body.spirit);

    lift(&mut w, 0);
    assert_eq!(w.hero.scrap[0], 5);
    assert_eq!(w.foes.len(), 1, "the defeated stay defeated");
    assert_eq!(w.body.health, w.hero.max_health() * 0.5);
}

/// Talks a fallen player back onto their feet; returns what the healer said.
fn lift(w: &mut World, who: usize) -> Vec<&'static str> {
    w.body.spirit = true;
    w.body.at = MEADOW.healers[who] + v2(1.2, 0.0);
    let mut said = vec![];
    while w.body.spirit {
        w.step(Input { interact: true, ..Default::default() });
        said.extend(w.talk.as_ref().map(|t| t.now()));
        assert!(said.len() < 9);
    }
    said
}

#[test]
fn no_enemy_can_see_a_healer() {
    for f in World::new(1).foes.into_iter().chain(World::demo(World::new(1)).foes) {
        assert!(
            Land::at(f.home).healers.iter().all(|h| h.dist(f.home) > f.foe.stats().sight + 1.0)
        );
    }
}

/// One attack on the player with a healer standing `side` from its middle.
fn blow_near_healer(foe: Foe, shape: Shape, side: f32) -> World {
    let mut w = duel(foe);
    let ahead = if shape == Shape::Slam { 1.5 } else { 2.5 };
    w.foes[0].at = MEADOW.healers[0] + v2(ahead, side);
    w.foes[0].home = w.foes[0].at;
    w.body.at = w.foes[0].at + v2(-ahead - 1.6, 0.0);
    w.body.health = 1e4;
    w.foes[0].facing = v2(-1.0, 0.0);
    w.foes[0].mood = Mood::Windup { shape, t: w.foes[0].windup(shape) - 0.01 };
    for _ in 0..45 {
        w.step(Input::default());
    }
    w
}

#[test]
fn an_attack_on_the_player_also_hurts_a_healer_in_its_way() {
    for (foe, shape) in
        [(Foe::Boar, Shape::Rush), (Foe::Spitter, Shape::Bolt), (Foe::Mauler, Shape::Slam)]
    {
        let wound = blow_near_healer(foe, shape, 0.0).unseen.wounds;
        assert!(wound[0] > 0.1 && wound[0] < 0.6 && wound[1] == 0.0, "{foe:?} {wound:?}");
        let far = foe.zone(shape).reach + 0.1;
        assert_eq!(blow_near_healer(foe, shape, far).unseen.wounds, [0.0; 2], "{foe:?}");
    }
    // Resting mends the living, not the dead.
    let mut w = World::new(1);
    w.unseen.wounds = [0.5, 1.0];
    w.step(Input { interact: true, ..Default::default() });
    assert_eq!(w.unseen.wounds, [0.0, 1.0]);
}

#[test]
fn enemies_leave_healers_alone() {
    let mut w = World::new(1);
    for f in &mut w.foes {
        f.at = MEADOW.healers[0] + v2(1.5, 0.0);
        f.home = f.at;
    }
    for _ in 0..600 {
        w.step(Input::default());
    }
    assert!(w.foes.iter().all(|f| f.mood == Mood::Idle));
    assert_eq!(w.unseen.wounds, [0.0; 2]);
}

#[test]
fn falling_without_a_healer_left_ends_the_game() {
    let fall = |wounds| {
        let mut w = duel(Foe::Mauler);
        w.unseen.wounds = wounds;
        w.hero.level = 5;
        w.body.health = 1.0;
        for _ in 0..240 {
            w.step(Input::default());
        }
        w
    };
    let one = fall([1.0, 0.9]);
    assert!(one.body.spirit && !one.over() && one.events.contains(&Event::Fell));

    let w = fall([1.0, 1.0]);
    assert!(w.over() && w.events.contains(&Event::Over) && !w.events.contains(&Event::Fell));
    // A reload changes nothing, and the fire no longer helps.
    let text = serde_json::to_string(&w.save()).unwrap();
    let mut w = World::from_save(serde_json::from_str(&text).unwrap());
    w.body.at = MEADOW.camp + v2(1.5, 0.0);
    w.step(Input { interact: true, ..Default::default() });
    assert!(w.over() && w.nearby().is_none());
    for _ in 0..100 {
        w.step(Input::default());
    }
    assert_eq!(w.nearby(), Some("Start a new game"));
    w.step(Input { interact: true, ..Default::default() });
    assert!(!w.body.spirit && w.hero.level == 1 && w.unseen.anyone());
    assert_eq!(w.body.health, w.hero.max_health());
}

#[test]
fn a_new_journey_can_start_at_any_time() {
    let mut w = World::new(1);
    w.hero.level = 7;
    w.unseen.wounds = [1.0, 1.0];
    w.command(serde_json::from_str(r#"{"do":"begin","who":"courier"}"#).unwrap());
    assert!(w.hero.who == Who::Courier && w.hero.moves().ranged);
    assert!(w.hero.level == 1 && w.unseen.anyone() && w.events.contains(&Event::Saved));
}

#[test]
fn leaning_on_healers_turns_their_advice_and_the_fire_sets_it_right() {
    let mut w = World::new(1);
    let honest: Vec<_> =
        (0..4).map(|n| Unseen { lifted: [n, 0], ..Default::default() }.words(0, true)[1]).collect();
    // The first time with each of them is free.
    assert_eq!(lift(&mut w, 0)[1], honest[0]);
    assert_eq!(lift(&mut w, 1)[1], honest[1]);
    assert_eq!(w.unseen.lies, 0);
    for _ in 0..3 {
        lift(&mut w, 0);
    }
    assert_eq!(w.unseen.lies, 3);
    assert_ne!(lift(&mut w, 0)[1], honest[1], "advice heard before has changed");

    let lies = w.unseen.lies;
    w.body.spirit = true;
    w.body.at = MEADOW.camp + v2(1.5, 0.0);
    w.step(Input { interact: true, ..Default::default() });
    assert!(!w.body.spirit);
    assert_eq!(w.body.health, w.hero.max_health());
    assert_eq!(w.unseen.lies, lies - 1);
}

#[test]
fn saves_from_before_the_healers_still_load() {
    let mut old = serde_json::to_value(World::new(1).save()).unwrap();
    old.as_object_mut().unwrap().retain(|k, _| k != "unseen" && k != "spirit");
    let save: rpg_core::Save = serde_json::from_value(old).unwrap();
    assert!(!World::from_save(save).body.spirit);
}

#[test]
fn skills_follow_their_branch_and_can_be_taken_back() {
    let mut w = World::new(1);
    w.hero.level = 3;
    let learn = |w: &mut World, s: &str| w.command(Command::Learn { skill: s.into() });
    learn(&mut w, "loud");
    assert!(w.hero.known.is_empty(), "needs the two before it");
    for s in ["open_ear", "third_echo", "loud"] {
        learn(&mut w, s);
    }
    assert_eq!(w.hero.known, ["open_ear", "third_echo"], "only two points at level 3");
    w.command(Command::ForgetAll);
    assert_eq!(w.hero.points_left(), 2);
}

#[test]
fn gear_can_be_worn_salvaged_and_forged() {
    let mut w = World::new(3);
    let sword = Item::make(900, Kind::Greatsword, Rarity::Rare, 1, &mut Rng::new(2));
    w.hero.bag.push(sword);
    w.command(Command::Equip { id: 900 });
    assert_eq!(w.hero.weapon.kind, Kind::Greatsword);
    assert_eq!(w.hero.bag.len(), 1, "the old blade went into the bag");
    w.command(Command::Salvage { id: 0 });
    assert_eq!(w.hero.scrap.iter().sum::<u32>(), 1);
    w.command(Command::Forge { rarity: 0, kind: 2 });
    assert!(w.hero.bag.is_empty(), "not enough scrap");
    w.hero.scrap[0] = FORGE_COST;
    w.command(Command::Forge { rarity: 0, kind: 2 });
    assert_eq!(w.hero.bag[0].kind, Kind::Armor);
}

#[test]
fn the_same_inputs_give_the_same_game() {
    let play = || {
        let mut w = World::new(42);
        for i in 0..3000u32 {
            w.step(Input {
                mv: v2(if i % 200 < 150 { 1.0 } else { -0.3 }, (i as f32 * 0.01).sin()),
                attack: i % 30 < 5,
                guard: i % 90 > 80,
                dodge: i % 170 == 0,
                ..Default::default()
            });
        }
        (w.body.at, w.body.health, w.hero.xp, w.foes.len())
    };
    assert_eq!(play(), play());
}

/// A simple player that parries, counters and dodges can finish the meadow,
/// and one that only swings cannot beat the Warden.
#[test]
fn the_warden_can_be_beaten_by_parrying_but_not_by_mashing() {
    let fight = |parries: bool| {
        let mut w = World::demo(World::new(5));
        w.hero.level = 4;
        w.body.health = w.hero.max_health();
        w.foes.retain(|f| f.foe == Foe::Warden);
        w.body.at = w.foes[0].at + v2(-4.0, 1.0);
        for i in 0..60 * 180u32 {
            let Some(f) = w.foes.first() else { return true };
            let gap = f.at - w.body.at;
            let danger = match f.mood {
                Mood::Windup { shape: Shape::Slam, t } => f.windup(Shape::Slam) - t < 0.1,
                Mood::Rushing { .. } => gap.len() < 3.2,
                _ => w.shots.iter().any(|s| !s.friendly && s.at.dist(w.body.at) < 1.5),
            };
            let near = gap.len() < 3.2;
            w.step(Input {
                mv: if near { v2(0.0, 0.0) } else { gap.norm() },
                guard: parries && danger,
                attack: near && i % 24 < 4 && !(parries && danger),
                ..Default::default()
            });
            if w.events.contains(&Event::Fell) {
                return false;
            }
        }
        false
    };
    assert!(fight(true));
    assert!(!fight(false));
}

#[test]
fn enemies_walk_around_what_stands_in_their_way() {
    // Straight behind the tree in the south-east corner.
    for (foe, seconds) in [(Foe::Mauler, 12), (Foe::Boar, 9)] {
        let mut w = duel(foe);
        w.body.at = v2(23.6, 15.8);
        w.foes[0].at = v2(18.2, 11.17);
        w.foes[0].home = w.foes[0].at;
        for _ in 0..60 * seconds {
            w.step(Input::default());
        }
        assert!(w.events.iter().any(|e| matches!(e, Event::Hurt { .. })), "{foe:?} got stuck");
    }
}

fn press(w: &mut World, ability: usize) -> Vec<Event> {
    w.events.clear();
    w.step(Input { ability: Some(ability), ..Default::default() });
    std::mem::take(&mut w.events)
}

#[test]
fn every_ability_does_something_and_then_rests() {
    for (i, ability) in ABILITIES.iter().enumerate() {
        let mut w = duel(Foe::Mauler);
        w.body.health = 50.0;
        w.body.echoes.push(rpg_core::player::Echo { shape: Shape::Slam, left: 9.0 });
        assert!(
            press(&mut w, i).iter().any(|e| matches!(e, Event::Cast { .. })),
            "{}",
            ability.name
        );
        for _ in 0..45 {
            w.step(Input::default());
        }
        let hurt = w.foes.first().is_none_or(|f| f.health < f.max_health);
        match i {
            SPIN | LET_GO | LEAP | CHORUS => assert!(hurt, "{} hurts", ability.name),
            SHOUT => assert!(matches!(w.foes[0].mood, Mood::Staggered { .. })),
            WARD => assert!(w.body.ward > 0.0),
            _ => assert!(w.body.health > 60.0),
        }
        assert_eq!(w.body.echoes.len(), (i != LET_GO) as usize, "{} and echoes", ability.name);
        assert!(!press(&mut w, i).iter().any(|e| matches!(e, Event::Cast { .. })), "rests");
    }
}

#[test]
fn a_ward_parries_one_blow_and_stores_its_echo() {
    let mut w = duel(Foe::Mauler);
    w.foes[0].mood = Mood::Windup { shape: Shape::Slam, t: 0.5 };
    let health = w.body.health;
    press(&mut w, WARD);
    for _ in 0..60 {
        w.step(Input::default());
    }
    assert_eq!((w.body.health, w.body.echoes.len(), w.body.ward), (health, 1, 0.0));
}

#[test]
fn nothing_reaches_a_leaping_player() {
    let mut w = duel(Foe::Mauler);
    w.foes[0].mood = Mood::Windup { shape: Shape::Slam, t: 0.7 };
    let health = w.body.health;
    press(&mut w, LEAP);
    for _ in 0..25 {
        w.step(Input::default());
    }
    assert_eq!(w.body.health, health);
}

/// Health lost to one attack that is just about to land, standing `side` from
/// the middle of it.
fn blow(foe: Foe, shape: Shape, side: f32) -> f32 {
    let mut w = duel(foe);
    let from = w.foes[0].at;
    let ahead = if shape == Shape::Slam { 0.0 } else { 2.5 };
    w.body.at = from + v2(-ahead, side);
    w.foes[0].facing = v2(-1.0, 0.0);
    w.foes[0].mood = Mood::Windup { shape, t: w.foes[0].windup(shape) - 0.01 };
    let health = w.body.health;
    for _ in 0..45 {
        w.step(Input::default());
    }
    health - w.body.health
}

#[test]
fn an_attack_hurts_most_in_its_middle_and_not_at_all_at_its_edge() {
    for (foe, shape, near) in [
        (Foe::Boar, Shape::Rush, 0.0),
        (Foe::Spitter, Shape::Bolt, 0.0),
        (Foe::Mauler, Shape::Slam, 1.5),
    ] {
        let reach = foe.zone(shape).reach;
        let lost: Vec<f32> = [near, (near + reach) / 2.0, reach * 0.93, reach + 0.02]
            .map(|side| blow(foe, shape, side))
            .into();
        assert!(lost[0] > lost[1] && lost[1] > lost[2] && lost[2] > 0.0, "{foe:?} {lost:?}");
        assert_eq!(lost[3], 0.0, "{foe:?}");
        println!("{foe:?} {lost:?}");
    }
}

/// The journey with one enemy standing `gap` to the right of the player.
fn meet(foe: Foe, gap: f32) -> World {
    let mut w = World::new(7);
    w.foes.retain(|f| f.foe == foe);
    w.foes.truncate(1);
    w.body.at = v2(-9.0, -3.0);
    w.body.facing = v2(1.0, 0.0);
    w.foes[0].at = w.body.at + v2(gap, 0.0);
    w.foes[0].home = w.foes[0].at;
    w
}

fn swing(w: &mut World) {
    w.step(Input { attack: true, ..Default::default() });
    w.step(Input::default());
}

#[test]
fn the_start_is_calm_and_the_warden_waits_in_the_test_level() {
    let mut w = World::new(1);
    w.hero.meals = 2;
    w.step(Input::default());
    assert_eq!(w.foes.len(), 7);
    assert!(w.foes.iter().all(|f| f.foe != Foe::Warden && f.home.dist(NOONSTEAD.camp) > 10.0));
    let before = serde_json::to_string(&w.save()).unwrap();
    w.command(Command::Demo);
    assert!(w.in_demo() && w.foes.iter().any(|f| f.foe == Foe::Warden));
    w.hero.meals = 0;
    w.events.clear();
    w.command(Command::Save);
    assert!(w.events.is_empty(), "the test level is never saved");
    w.command(Command::Return);
    assert_eq!(serde_json::to_string(&w.save()).unwrap(), before);
}

#[test]
fn of_a_few_enemies_only_one_attacks_at_a_time() {
    let mut w = World::demo(World::new(3));
    w.foes.retain(|f| f.foe == Foe::Boar);
    w.foes.truncate(3);
    w.body.at = v2(-9.0, -3.0);
    for (i, f) in w.foes.iter_mut().enumerate() {
        f.at = w.body.at + v2(2.5, i as f32 - 1.0);
        f.home = f.at;
    }
    let mut attacks = 0;
    for _ in 0..60 * 12 {
        w.body.health = 100.0;
        w.step(Input::default());
        let busy = |m: &Mood| matches!(m, Mood::Windup { .. } | Mood::Rushing { .. });
        let now = w.foes.iter().filter(|f| busy(&f.mood)).count();
        assert!(now < 2);
        attacks += now;
    }
    assert!(attacks > 100);
}

#[test]
fn three_quick_presses_make_a_chain_that_ends_all_around() {
    let mut w = meet(Foe::Nodder, 2.0);
    (w.foes[0].health, w.foes[0].max_health) = (1e4, 1e4);
    w.foes[0].mood = Mood::Staggered { t: 99.0 };
    let mut rounds = vec![];
    for i in 0..70 {
        w.step(Input { attack: i % 10 < 2 && i < 40, ..Default::default() });
        for e in std::mem::take(&mut w.events) {
            if let Event::Swing { round, .. } = e {
                rounds.push(round);
            }
        }
    }
    assert_eq!(rounds[..3], [false, false, true], "{rounds:?}");
    assert!(w.foes[0].at.dist(w.body.at) > 2.3, "the third blow pushes");
}

#[test]
fn an_attack_out_of_a_dodge_cuts_through_and_ends_behind() {
    let mut w = meet(Foe::Nodder, 5.0);
    let health = w.foes[0].health;
    w.step(Input { mv: v2(1.0, 0.0), dodge: true, ..Default::default() });
    for _ in 0..10 {
        w.step(Input::default());
    }
    swing(&mut w);
    for _ in 0..40 {
        w.step(Input::default());
    }
    assert!(w.foes[0].health < health);
    assert!(w.body.at.x > w.foes[0].at.x);
}

#[test]
fn different_moves_build_flow_and_being_hit_ends_it() {
    let mut w = meet(Foe::Nodder, 1.5);
    (w.foes[0].health, w.foes[0].max_health) = (1e4, 1e4);
    w.foes[0].mood = Mood::Staggered { t: 99.0 };
    for i in 0..60 {
        w.step(Input { attack: i % 10 < 2, ..Default::default() });
    }
    assert_eq!(w.body.flow, 2, "chain blows, then the one all around");
    let mut w2 = meet(Foe::Boar, 1.5);
    w2.body.flow = 3;
    w2.body.flow_left = 9.0;
    for _ in 0..180 {
        w2.step(Input::default());
    }
    assert!(w2.body.health < w2.hero.max_health());
    assert_eq!(w2.body.flow, 0);
}

#[test]
fn a_charging_boar_gets_stuck_on_what_stands_in_its_way() {
    let mut w = meet(Foe::Boar, 3.0);
    // The rock at -12, -1.5 is between them.
    w.body.at = v2(-15.0, -1.5);
    w.foes[0].at = v2(-9.5, -1.5);
    w.foes[0].facing = v2(-1.0, 0.0);
    w.foes[0].mood = Mood::Rushing { t: 0.0, landed: false, grazed: [false; 2] };
    for _ in 0..30 {
        w.step(Input::default());
    }
    assert!(w.events.iter().any(|e| matches!(e, Event::Crash { .. })));
    assert!(matches!(w.foes[0].mood, Mood::Staggered { .. }));
    assert_eq!(w.body.health, w.hero.max_health());
}

#[test]
fn a_listener_hears_running_but_not_walking() {
    let pass = |sprint: bool| {
        let mut w = meet(Foe::Listener, 3.5);
        for _ in 0..50 {
            w.step(Input { mv: v2(0.0, 1.0), sprint, ..Default::default() });
        }
        w.foes[0].spot.is_some()
    };
    assert!(!pass(false));
    assert!(pass(true));
}

#[test]
fn a_crow_steals_a_meal_and_drops_it_when_hit() {
    let mut w = meet(Foe::Crow, 2.0);
    w.hero.meals = 2;
    for _ in 0..600 {
        w.step(Input::default());
        if w.foes.first().is_some_and(|f| f.loot) {
            break;
        }
    }
    assert_eq!(w.hero.meals, 1);
    w.foes[0].at = w.body.at + v2(1.2, 0.0);
    w.foes[0].health = 1e4;
    w.foes[0].mood = Mood::Staggered { t: 2.0 };
    swing(&mut w);
    for _ in 0..50 {
        w.step(Input::default());
    }
    assert_eq!(w.hero.meals, 2);
}

#[test]
fn a_nodder_gives_back_the_blow_it_was_hit_with() {
    let mut w = meet(Foe::Nodder, 1.5);
    for _ in 0..120 {
        w.step(Input::default());
    }
    assert!(w.foes[0].learned.is_none() && w.body.health == w.hero.max_health());
    w.step(Input { attack: true, ..Default::default() });
    for _ in 0..60 {
        w.step(Input { attack: true, ..Default::default() });
    }
    for _ in 0..30 {
        w.step(Input::default());
    }
    assert_eq!(w.foes[0].learned, Some(Shape::Slam), "a charged blow");
}

#[test]
fn blows_in_a_row_are_counted_and_never_stop_the_player() {
    let mut w = meet(Foe::Nodder, 1.5);
    (w.foes[0].health, w.foes[0].max_health) = (1e4, 1e4);
    w.foes[0].mood = Mood::Staggered { t: 99.0 };
    let mut told = vec![];
    for i in 0..900 {
        w.foes[0].at = w.body.at + w.body.facing * 1.2;
        w.step(Input { attack: i % 10 < 2, mv: v2(1.0, 0.0), ..Default::default() });
        assert!(w.body.moving > 0.5, "always on the move");
        for e in std::mem::take(&mut w.events) {
            if let Event::Combo { count } = e {
                told.push(count);
            }
        }
    }
    assert_eq!(told[..2], [10, 25]);
    for _ in 0..260 {
        w.step(Input::default());
    }
    assert_eq!(w.body.combo, 0, "it ends soon after the last blow");
}

const WALK: Input = Input {
    mv: v2(0.0, 0.0),
    aim: None,
    attack: false,
    guard: false,
    sprint: false,
    dodge: false,
    jump: false,
    interact: false,
    eat: false,
    throw: false,
    ability: None,
};

/// Puts the player near an end of this place and walks them to it.
fn walk_out(w: &mut World, exit: usize) -> Option<usize> {
    w.foes.clear();
    let e = &w.land().exits[exit];
    w.body.at = e.come;
    w.events.clear();
    for _ in 0..240 {
        w.step(Input { mv: (e.at - w.body.at).norm(), ..WALK });
    }
    w.events.iter().find_map(|e| if let Event::Leave { place } = e { Some(*place) } else { None })
}

/// Looks at what there is beside this arch.
fn look_at_sign(w: &mut World, exit: usize) {
    let to = &w.land().exits[exit].to;
    w.foes.clear();
    w.talk = None;
    let at = w.signs().find(|s| &s.0.to == to).unwrap().1;
    w.body.at = at;
    assert_eq!(w.nearby(), Some("Look closer"), "{to}");
    w.events.clear();
    w.step(Input { interact: true, ..WALK });
    assert!(w.talk.is_some());
}

#[test]
fn whoever_asked_for_something_asks_about_it_by_themselves() {
    for q in QUESTS.iter().filter(|q| !q.here && !q.giver.is_empty()) {
        let mut w = World::new(1);
        let town = Land::named(&q.town).unwrap();
        w.command(Command::Go { place: town.index(), at: None });
        w.command(Command::Arrive);
        w.command(Command::KnowAll);
        let done = Progress { seen: q.spots.len(), beaten: true, ..Progress::default() };
        w.heard.quests.insert(q.id.clone(), done);
        approach(&mut w, &q.giver);
        let t = w.talk.as_ref().unwrap();
        assert_eq!(t.words[0], q.back, "{}", q.id);
        assert!(!t.asks.is_empty(), "{}", q.id);
    }
}

#[test]
fn a_way_opens_once_the_player_knows_two_things() {
    let mut w = World::new(1);
    assert_eq!(walk_out(&mut w, 0), None);
    assert!(w.notice.unwrap().contains("try asking around"));

    let town = w.land();
    let road = town.exits[0].to.clone();
    let who = &town.people.iter().find(|p| p.road == road).unwrap().who;
    approach(&mut w, who);
    // They bite their tongue halfway through the name, and nobody has to ask.
    let said = w.talk.as_ref().unwrap().words.join(" ");
    assert!(said.contains('…') && !said.contains(road.split('-').next().unwrap()), "{said}");
    assert!(w.heard.clues[&road].len() == 1 && !w.knows(&road));
    assert!(!bring_up(&mut w, Topic::Way), "there is nothing left to ask");

    // Something beside the arch is the second clue.
    w.events.clear();
    look_at_sign(&mut w, 0);
    assert!(w.knows(&road) && w.events.contains(&Event::Learned));
    approach(&mut w, who);
    assert!(bring_up(&mut w, Topic::Way), "now they can tell it again");

    w.unseen.wounds = [1.0, 0.5];
    w.goals.chests[0] = true;
    let place = walk_out(&mut w, 0).expect("the way is known");
    w.command(Command::Arrive);
    assert!(w.land().road && w.land().index() == place && w.events.contains(&Event::Arrived));

    // A save on the road begins again at the end one came in by.
    let save = serde_json::to_string(&w.save()).unwrap();
    let again = World::from_save(serde_json::from_str(&save).unwrap());
    assert_eq!(again.body.at, w.body.at);

    // The far end always leads on, and the town left behind stays as it was.
    let (back, on) = (w.side, 1 - w.side);
    walk_out(&mut w, on).unwrap();
    w.command(Command::Arrive);
    assert!(w.land().id != town.id && w.unseen.wounds == [0.0; 2] && !w.goals.chests[0]);
    w.command(Command::Go { place, at: None });
    w.command(Command::Arrive);
    w.side = on;
    walk_out(&mut w, back).unwrap();
    w.command(Command::Arrive);
    assert!(w.land().id == town.id && w.unseen.wounds == [1.0, 0.5] && w.goals.chests[0]);
}

#[test]
fn one_can_turn_back_on_a_road_unless_a_fight_there_is_unfinished() {
    let mut w = World::new(1);
    w.command(Command::KnowAll);
    let road = rpg_core::land::lands().iter().position(|l| l.id == "ashmere-noonstead");
    w.command(Command::Go { place: road.unwrap(), at: None });
    w.command(Command::Arrive);
    let e = &w.land().exits[0];
    let far = w.land().mid;
    let tries_to_leave = |w: &mut World| {
        w.body.at = e.come;
        w.step(WALK);
        w.body.at = e.at;
        w.events.clear();
        w.step(WALK);
        w.events.iter().any(|e| matches!(e, Event::Leave { .. }))
    };
    // A fight begins far down the road. Until all of them are beaten there is no way back.
    w.foes.push(Enemy::new(900, Foe::Boar, far, 1.0));
    w.foes.push(Enemy::new(901, Foe::Boar, far + v2(40.0, 0.0), 1.0));
    w.body.at = far + v2(-3.0, 0.0);
    w.step(WALK);
    w.step(WALK);
    assert!(w.held && w.foes[0].in_fight() && !w.foes[1].in_fight());
    assert!(!tries_to_leave(&mut w));
    assert!(w.notice.is_some_and(|n| n.contains("fight")));
    w.foes.remove(0);
    assert!(!tries_to_leave(&mut w), "the other one is still there");
    w.foes.clear();
    assert!(tries_to_leave(&mut w));
}

#[test]
fn nobody_wakes_where_the_last_healer_is_gone() {
    let mut w = World::new(1);
    w.command(Command::KnowAll);
    w.unseen.wounds = [1.0; 2];
    walk_out(&mut w, 0).unwrap();
    w.command(Command::Arrive);
    (w.body.spirit, w.body.health) = (true, 0.0);
    assert!(w.over(), "nobody is left in the town behind");
    w.side = 1 - w.side;
    assert!(!w.over());
}

// ---- quests -----------------------------------------------------------------

fn go_to(w: &mut World, place: &str) {
    if place != w.land().id {
        w.command(Command::Go { place: Land::named(place).unwrap().index(), at: None });
        w.command(Command::Arrive);
    }
}

/// Walks up to somebody and begins a conversation.
fn approach(w: &mut World, who: &str) {
    let i = w.land().people.iter().position(|p| p.who == who).expect(who);
    let person = &w.land().people[i];
    if !w.there(i) {
        // They come along once everything here is beaten, while the player is far away.
        w.foes.iter_mut().for_each(|f| f.health = 0.0);
        w.step(WALK);
        let far = |e: &&rpg_core::land::Exit| e.come.dist(person.at) > 20.0;
        w.body.at = w.land().exits.iter().find(far).unwrap().come;
        w.step(WALK);
    }
    w.foes.clear();
    w.talk = None;
    w.body.fight = 0.0;
    w.body.at = person.at + v2(0.0, 1.2);
    w.step(Input { interact: true, ..WALK });
    assert!(w.talk.is_some(), "{who} says nothing");
}

/// Goes on until there is something to answer.
fn hear_out(w: &mut World) {
    while w.talk.as_ref().is_some_and(|t| !t.last() || t.asks.is_empty()) {
        w.step(Input { interact: true, ..WALK });
    }
}

/// Brings something up, wherever it is among the topics. False if it is not.
fn bring_up(w: &mut World, topic: Topic) -> bool {
    for _ in 0..8 {
        hear_out(w);
        let topics = w.talk.as_ref().map_or(vec![], |t| t.topics.clone());
        let n = topics.iter().position(|t| *t == topic);
        let on = |t: &Topic| matches!(t, Topic::More | Topic::Back);
        let Some(n) = n.or_else(|| topics.iter().position(on)) else {
            return false;
        };
        w.command(Command::Answer { n });
        if topics[n] == topic {
            return true;
        }
    }
    false
}

/// Walks up to somebody and brings up their quest, until they ask for an answer.
fn hear(w: &mut World, who: &str) {
    approach(w, who);
    // Whoever waits for an answer asks by themselves.
    let waits = matches!(w.talk.as_ref().unwrap().step, Some(Step::End(_)));
    assert!(waits || bring_up(w, Topic::Quest), "{who} asks for nothing");
    hear_out(w);
}

/// A journey that stands in the town of this quest and has just taken it on.
fn take_on(i: usize) -> World {
    let q = &QUESTS[i];
    let mut w = World::new(3);
    go_to(&mut w, &q.town);
    if q.giver.is_empty() {
        return w;
    }
    if q.side && q.place != q.town {
        if QUESTS.iter().filter(|o| o.giver == q.giver && o.town == q.town).count() == 1 {
            approach(&mut w, &q.giver);
            assert!(!bring_up(&mut w, Topic::Quest), "nobody has heard of that road yet");
        }
        w.heard.ways.push(q.place.clone());
    }
    // One thing at a time from each person.
    for before in QUESTS[..i].iter().filter(|b| b.giver == q.giver && b.town == q.town) {
        w.heard.quests.entry(before.id.clone()).or_default().said = Some(0);
    }
    hear(&mut w, &q.giver);
    w.command(Command::Answer { n: 0 });
    assert!(w.talk.is_none() && w.goal() == q.task, "{}", q.id);
    w
}

fn look_around(w: &mut World, quest: usize) {
    go_to(w, &QUESTS[quest].place);
    for spot in &QUESTS[quest].spots {
        w.foes.clear();
        w.body.at = spot.at;
        w.body.fight = 0.0;
        assert_eq!(w.nearby(), Some(spot.does.as_str()));
        w.step(Input { interact: true, ..WALK });
        assert!(w.talk.as_ref().expect(&spot.does).now().len() > 3);
        for _ in 0..spot.says.len().max(1) {
            if w.nearby().is_none() {
                break;
            }
            w.step(Input { interact: true, ..WALK });
        }
    }
    if !QUESTS[quest].here {
        go_to(w, &QUESTS[quest].town);
    }
}

#[test]
fn every_answer_without_a_price_of_its_own_pays_the_same() {
    std::thread::scope(|all| {
        for part in 0..4 {
            all.spawn(move || (part..QUESTS.len()).step_by(4).for_each(answers));
        }
    });
}

fn answers(i: usize) {
    let q = &QUESTS[i];
    let mut pay = vec![];
    for n in 0..q.choices.len() {
        let mut w = take_on(i);
        look_around(&mut w, i);
        if !q.here {
            assert_eq!(w.goal(), q.home);
            hear(&mut w, &q.giver);
        }
        assert_eq!(w.talk.as_ref().unwrap().asks.len(), q.choices.len());
        w.command(Command::Answer { n });
        assert_eq!(w.heard.quests[&q.id].said, Some(n));
        assert!(w.talk.is_some() && q.teaches.is_none_or(|a| w.can(a)));
        if q.choices[n].gets.is_none() {
            pay.push((w.hero.level, w.hero.xp, w.drops.len()));
        }

        // It is over, and stays over in the save.
        let save = serde_json::to_string(&w.save()).unwrap();
        let mut again = World::from_save(serde_json::from_str(&save).unwrap());
        assert!(!q.spots.iter().any(|s| again.spots().contains(&s.at)), "{}", q.id);
        go_to(&mut again, &q.town);
        if q.giver.is_empty() {
            again.foes.clear();
            again.body.at = q.spots.last().unwrap().at;
            again.step(Input { interact: true, ..WALK });
        } else {
            approach(&mut again, &q.giver);
            assert!(bring_up(&mut again, Topic::Quest));
        }
        // Somebody with one more thing on their mind comes to that first.
        let next = QUESTS[i + 1..].iter().find(|n| n.giver == q.giver && n.town == q.town);
        let known = |n: &&Quest| !n.side || n.place == n.town || again.knows(&n.place);
        let next = next.filter(|n| !q.giver.is_empty() && known(n));
        let words: Vec<&str> =
            next.map_or(vec![q.later.as_str()], |n| n.begin.iter().map(String::as_str).collect());
        assert_eq!(again.talk.unwrap().words, words);
    }
    assert!(pay.iter().all(|p| *p == pay[0]), "{}: {pay:?}", q.id);
}

/// Everybody always offers something to say, and every topic leads back to more.
#[test]
fn there_is_always_something_to_choose() {
    let mut met = 0;
    for land in rpg_core::land::lands().iter().filter(|l| !l.road && !l.exits.is_empty()) {
        let mut w = World::new(1);
        go_to(&mut w, &land.id);
        for p in &land.people {
            approach(&mut w, &p.who);
            hear_out(&mut w);
            let t = w.talk.as_ref().unwrap();
            assert!((2..=5).contains(&t.asks.len()), "{}/{}: {:?}", land.id, p.who, t.asks);
            assert_eq!(t.topics.last(), Some(&Topic::Off));
            assert!(bring_up(&mut w, Topic::Say(0)), "{}/{}", land.id, p.who);
            assert!(bring_up(&mut w, Topic::Say(2)) && bring_up(&mut w, Topic::Off));
            assert!(w.talk.is_none());
            met += 1;
        }
    }
    assert!(met > 200);
}

#[test]
fn a_direction_is_only_told_to_who_has_talked_for_a_while() {
    let mut w = World::new(1);
    approach(&mut w, "Cobbler");
    let clue = |w: &World| w.heard.clues.contains_key("highbrook-noonstead");
    assert!(bring_up(&mut w, Topic::Points) && !clue(&w));
    assert!(bring_up(&mut w, Topic::Say(0)) && bring_up(&mut w, Topic::Say(1)));
    assert!(bring_up(&mut w, Topic::Points) && !w.knows("highbrook-noonstead"));
    assert_eq!(w.heard.clues["highbrook-noonstead"].len(), 1);
}

/// What one overhears counts, and so does looking: every road out of every town can be found.
#[test]
fn every_way_out_can_be_found_by_looking_and_listening() {
    for land in rpg_core::land::lands().iter().filter(|l| !l.road && !l.exits.is_empty()) {
        let mut w = World::new(1);
        go_to(&mut w, &land.id);
        for (n, e) in land.exits.iter().enumerate() {
            look_at_sign(&mut w, n);
            assert!(!w.knows(&e.to));
            let Some(p) = land.people.iter().find(|p| p.road == e.to) else {
                panic!("{}: nobody knows {}", land.id, e.to);
            };
            // Somewhere around them there is a place to stand.
            for around in 0..12 {
                w.talk = None;
                w.body.at = p.at + V2::from_angle(around as f32) * (2.7 + (around % 2) as f32);
                (w.body.spirit, w.body.health) = (false, 100.0);
                for _ in 0..13 * 60 {
                    w.talk = None;
                    w.step(WALK);
                }
                if w.knows(&e.to) {
                    break;
                }
            }
            assert!(w.knows(&e.to), "{}: {} never opens", land.id, e.to);
        }
    }
}

#[test]
fn a_town_hit_three_times_throws_the_player_out() {
    for land in rpg_core::land::lands().iter().filter(|l| !l.road && !l.exits.is_empty()) {
        let mut w = World::new(1);
        go_to(&mut w, &land.id);
        for p in land.people.iter().take(12) {
            if w.expelled() {
                break;
            }
            w.talk = None;
            w.foes.clear();
            w.body.fight = 0.0;
            w.body.at = p.at + v2(0.0, 1.0);
            hold_attack(&mut w, 0.8);
        }
        assert!(w.expelled(), "{}: {:?}", land.id, w.heard.anger);
        while w.talk.is_some() {
            w.step(Input { interact: true, ..WALK });
        }
        w.step(WALK);
        w.command(Command::Arrive);
        assert!(w.land().road && w.land().danger > 0, "{} leads to {}", land.id, w.land().id);

        // The gate behind is shut, and nobody answers, until the player comes back from elsewhere.
        let Some(back) = w.land().exits.iter().position(|e| e.to == land.id) else { continue };
        assert_eq!(walk_out(&mut w, back), None);
        w.step(Input { interact: true, ..WALK });
        assert!(w.talk.take().unwrap().asks.is_empty());
        let road = w.land().id.clone();
        assert!(walk_out(&mut w, 1 - back).is_some(), "the way on is open");
        w.command(Command::Arrive);
        go_to(&mut w, &road);
        assert_eq!(walk_out(&mut w, back), None);
        w.step(Input { interact: true, ..WALK });
        w.command(Command::Answer { n: 0 });
        w.talk = None;
        assert!(w.heard.shut.is_empty() && walk_out(&mut w, back).is_some());
    }
}

fn hold_attack(w: &mut World, seconds: f32) {
    for _ in 0..(seconds * 60.0) as usize {
        w.step(Input { attack: true, ..WALK });
    }
    w.step(WALK);
}

#[test]
fn only_a_held_blow_strikes_townsfolk_and_they_remember_it() {
    let mut w = World::new(1);
    approach(&mut w, "Baker");
    let i = w.land().people.iter().position(|p| p.who == "Baker").unwrap();
    hold_attack(&mut w, 0.2);
    assert!(w.heard.anger.is_empty() && w.down(i) == 0.0);
    hold_attack(&mut w, 0.6);
    assert!(w.down(i) > 0.5 && w.heard.anger["noonstead"].blows == 1);
    for _ in 0..180 {
        w.step(WALK);
    }
    // Sorry, said soon enough, keeps it between the two.
    let mut sorry = World::from_save(w.save());
    sorry.body.at = w.body.at;
    w.step(Input { interact: true, ..WALK });
    assert_eq!(w.talk.as_ref().unwrap().asks.len(), 3);
    w.command(Command::Answer { n: 0 });
    assert_eq!(w.heard.anger["noonstead"].blows, 0);

    // Not said, they stay silent for two nights, and the town for two quests.
    sorry.foes.clear();
    sorry.step(Input { interact: true, ..WALK });
    assert_eq!(sorry.talk.as_ref().unwrap().asks.len(), 2);
    sorry.command(Command::Answer { n: 1 });
    for _ in 0..2 {
        // Whoever stays by the fire would close their eyes and practise instead.
        sorry.body.at = sorry.land().camp + v2(6.0, 0.0);
        sorry.step(WALK);
        sorry.body.at = sorry.land().camp;
        sorry.step(Input { interact: true, ..WALK });
    }
    approach(&mut sorry, "Baker");
    assert!(bring_up(&mut sorry, Topic::Way) && !sorry.heard.anger.is_empty());
}

#[test]
fn a_setting_keeps_everybody_safe() {
    let mut w = World::new(1);
    w.command(Command::Gentle { on: true });
    approach(&mut w, "Baker");
    hold_attack(&mut w, 1.0);
    assert!(w.heard.anger.is_empty());
}

#[test]
fn driving_off_the_boars_solves_the_furrows_too() {
    let i = QUESTS.iter().position(|q| q.id == "lines").unwrap();
    let mut w = take_on(i);
    w.command(Command::Save);
    let mut w = World::from_save(w.save());
    w.body.at = v2(33.0, -40.0) + w.land().mid;
    let boars: Vec<usize> = (0..w.foes.len()).filter(|k| w.foes[*k].foe == Foe::Boar).collect();
    assert_eq!(boars.len(), 3);
    for k in boars {
        w.foes[k].health = 0.0;
    }
    w.foes.retain(|f| f.foe == Foe::Boar);
    w.step(Input { attack: true, ..WALK });
    for _ in 0..60 {
        w.step(WALK);
    }
    assert_eq!(w.goal(), QUESTS[i].home);
    hear(&mut w, "Ploughman");
    // Without having listened to the ground, there is only one thing to say.
    assert_eq!(w.talk.as_ref().unwrap().asks, [QUESTS[i].choices[1].say.as_str()]);
}

#[test]
fn one_can_say_no_and_ask_again() {
    let mut w = World::new(3);
    hear(&mut w, "Ploughman");
    w.command(Command::Answer { n: 1 });
    assert!(w.heard.quests.is_empty() && w.talk.as_ref().unwrap().now() == QUESTS[2].no);
    hear(&mut w, "Ploughman");
}

/// The player in an open field with only these enemies around.
fn field(foe: Foe, n: usize) -> World {
    let mut w = duel(Foe::Boar);
    let at = w.body.at;
    w.foes = (0..n)
        .map(|k| Enemy::new(900 + k as u32, foe, at + v2(k as f32 * 1.5 - 1.5, -1.7), 1.0))
        .collect();
    w
}

#[test]
fn evens_share_every_blow_until_one_is_out_of_line() {
    let mut w = field(Foe::Even, 3);
    w.body.facing = v2(0.0, -1.0);
    swing(&mut w);
    for _ in 0..15 {
        w.step(WALK);
    }
    let left: Vec<f32> = w.foes.iter().map(|f| 30.0 - f.health).collect();
    assert!(left.iter().all(|d| *d > 0.0 && (d - left[0]).abs() <= 1.0), "{left:?}");

    // Each waits for its turn, from left to right.
    let mut w = field(Foe::Even, 3);
    let mut turns = vec![];
    for _ in 0..1800 {
        w.body.health = 80.0;
        w.step(WALK);
        // Straight and evenly spaced, whenever all three are in it.
        if w.foes.iter().all(|f| !f.loose && f.mood == Mood::Chase && f.wait < 0.1) {
            let [a, b, c] = [0, 1, 2].map(|k| w.foes[k].at);
            assert!(((a + c) * 0.5).dist(b) < 0.5, "{a:?} {b:?} {c:?}");
        }
        let now: Vec<u32> =
            w.foes.iter().filter(|f| matches!(f.mood, Mood::Windup { .. })).map(|f| f.id).collect();
        assert!(now.len() < 2);
        if let Some(id) = now.first().filter(|id| turns.last() != Some(*id)) {
            turns.push(*id);
        }
    }
    assert!(turns.len() >= 4, "{turns:?}");
    assert_eq!(turns[..4], [900, 901, 902, 900]);
}

#[test]
fn only_a_hard_blow_clears_the_cloud_of_a_flourling() {
    let mut w = field(Foe::Flourling, 1);
    w.foes[0].at = w.body.at + v2(0.0, -1.6);
    for _ in 0..30 {
        w.step(WALK);
    }
    assert!(w.foes[0].veiled);
    w.body.facing = v2(0.0, -1.0);
    w.step(Input { attack: true, aim: Some(v2(0.0, -1.0)), ..WALK });
    for _ in 0..20 {
        w.step(WALK);
    }
    assert!(w.foes[0].veiled && w.foes[0].health > 20.0, "{:?}", w.foes[0]);
    w.body.at = w.foes[0].at + v2(0.0, 1.6);
    press(&mut w, SPIN);
    assert!(!w.foes[0].veiled && w.foes[0].health < 20.0, "{:?}", w.foes[0]);
}

/// Every point one can walk to from the fire, on a grid of 40 cm.
fn walkable(land: &Land) -> std::collections::HashMap<(i32, i32), (i32, i32)> {
    let point = |c: (i32, i32)| land.camp + v2(1.8, 0.6) + v2(c.0 as f32, c.1 as f32) * 0.4;
    let mut from = std::collections::HashMap::from([((0, 0), (0, 0))]);
    let mut next = std::collections::VecDeque::from([(0, 0)]);
    while let Some(c) = next.pop_front() {
        for (x, y) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let to = (c.0 + x, c.1 + y);
            let p = point(to);
            if !from.contains_key(&to) && land.inside(p) && keep_out(p, 0.4).dist(p) < 0.15 {
                from.insert(to, c);
                next.push_back(to);
            }
        }
    }
    from
}

#[test]
fn everything_in_a_quest_can_be_walked_to() {
    let all = std::thread::scope(|s| {
        let parts = [0, 1, 2, 3].map(|part| s.spawn(move || out_of_reach(part)));
        parts.map(|p| p.join().unwrap()).concat()
    });
    assert!(all.is_empty(), "no way to {all:?}");
}

/// What a fourth of all places asks for and nobody can walk to.
fn out_of_reach(part: usize) -> Vec<String> {
    let mut lost = vec![];
    let mut known = std::collections::HashMap::new();
    for q in QUESTS.iter().filter(|q| Land::named(&q.place).unwrap().index() % 4 == part) {
        let land = Land::named(&q.place).unwrap();
        let ways = known.entry(&q.place).or_insert_with(|| walkable(land));
        let start = land.camp + v2(1.8, 0.6);
        let giver = land.people.iter().find(|p| p.who == q.giver).map(|p| p.at);
        let foes = q.foes.iter().map(|f| v2(f.1, f.2));
        for at in q.spots.iter().map(|s| s.at).chain(giver).chain(foes) {
            let near = |c: &(i32, i32)| (start + v2(c.0 as f32, c.1 as f32) * 0.4).dist(at) < 1.5;
            let end = ways.keys().find(|c| near(c));
            if end.is_none() {
                lost.push(format!("{}: {:?}", q.id, at - land.mid));
                continue;
            }
            if std::env::var("ROUTES").is_ok() {
                let (mut c, mut path) = (*end.unwrap(), vec![]);
                while c != (0, 0) {
                    path.push(c);
                    c = ways[&c];
                }
                let path = path.iter().rev().step_by(9).chain(end);
                let path = path.map(|c| start + v2(c.0 as f32, c.1 as f32) * 0.4 - land.mid);
                let path: Vec<_> = path.map(|p| format!("{:.1},{:.1}", p.x, p.y)).collect();
                println!("{} {:?} {}", q.id, at - land.mid, path.join(" "));
            }
        }
    }
    for (slip, place, at) in slips() {
        let land = Land::named(place).unwrap();
        if land.index() % 4 != part {
            continue;
        }
        let ways = known.entry(&land.id).or_insert_with(|| walkable(land));
        let start = land.camp + v2(1.8, 0.6);
        let near = |c: &(i32, i32)| (start + v2(c.0 as f32, c.1 as f32) * 0.4).dist(*at) < 1.5;
        if !ways.keys().any(near) {
            lost.push(format!("{slip:?} in {place}"));
        }
    }
    lost
}

// ---- the third blow of each character ----------------------------------------

/// The third blow of a chain by `who` has just landed, with maulers standing around.
fn chain_of(who: Who, around: &[(f32, f32)]) -> World {
    let mut w = field(Foe::Mauler, around.len());
    w.hero = rpg_core::player::Hero::new(who);
    w.body.health = 60.0;
    for (f, at) in w.foes.iter_mut().zip(around) {
        f.at = w.body.at + v2(at.0, at.1);
        (f.wait, f.home) = (9.0, f.at);
    }
    w.body.facing = v2(0.0, -1.0);
    (w.body.chain, w.body.chain_left) = (2, 1.0);
    for step in 0..40 {
        w.step(Input { attack: step == 0, aim: Some(v2(0.0, -1.0)), ..WALK });
        if matches!(w.body.act, Act::Light { landed: true, blow: 2, .. }) {
            return w;
        }
    }
    panic!("{who:?} never gets to the third blow");
}

#[test]
fn every_character_has_a_third_blow_of_their_own() {
    let close = [(0.0, -1.9), (0.0, -3.9)];
    let steps = |mut w: World, n: usize| {
        for _ in 0..n {
            w.step(WALK);
        }
        w
    };
    // Throws one into the other.
    let w = steps(chain_of(Who::Fighter, &close), 30);
    assert!(w.foes[1].health < w.foes[1].max_health);
    // A ring that heals.
    let w = chain_of(Who::Helper, &close[..1]);
    assert!(w.ground.len() == 1 && !w.ground[0].anvil);
    let mut w = steps(w, 1);
    w.foes.clear();
    let was = w.body.health;
    assert!(steps(w, 60).body.health > was + 3.0);
    // Rolls back.
    let w = chain_of(Who::Traveller, &close[..1]);
    let was = w.body.at;
    assert!(steps(w, 30).body.at.y > was.y + 1.2);
    // Lands three times.
    let w = chain_of(Who::Warden, &close[..1]);
    let once = w.foes[0].max_health - w.foes[0].health;
    let w = steps(w, 25);
    assert!(w.foes[0].max_health - w.foes[0].health > once * 1.9);
    // Pulls them together.
    let w = chain_of(Who::Linkbearer, &[(-4.0, -3.0), (4.0, -3.0)]);
    let w = steps(w, 35);
    assert!(w.foes[0].at.dist(w.foes[1].at) < 4.0, "{}", w.foes[0].at.dist(w.foes[1].at));
    // The anvil rings when struck.
    let mut w = chain_of(Who::Smith, &close[..1]);
    assert!(w.ground[0].anvil);
    w = steps(w, 30);
    w.events.clear();
    w.step(Input { attack: true, aim: Some(v2(0.0, -1.0)), ..WALK });
    w = steps(w, 15);
    assert!(w.ground.is_empty(), "{:?}", w.ground);
    // Heals for each it hits.
    assert!(chain_of(Who::Mender, &close[..1]).body.healing > 3.0);
    // The lid jumps on.
    let w = steps(chain_of(Who::Hearthkeeper, &[(0.0, -1.9), (3.0, -5.0)]), 90);
    assert!(w.foes[1].health < w.foes[1].max_health);
    // Everything near is staggered.
    let w = chain_of(Who::Bellringer, &[(0.0, -4.0)]);
    assert!(matches!(w.foes[0].mood, Mood::Staggered { .. }) && w.events.contains(&Event::Toll));
    // One arrow goes through both.
    let w = steps(chain_of(Who::Courier, &close), 20);
    assert!(w.foes.iter().all(|f| f.health < f.max_health));
}

#[test]
fn a_reckoner_counts_and_a_storyteller_copies() {
    let hit = |tally: u32| {
        let mut w = field(Foe::Mauler, 1);
        w.hero = rpg_core::player::Hero::new(Who::Reckoner);
        w.foes[0].at = w.body.at + v2(0.0, -1.9);
        (w.body.tally, w.body.chain, w.body.chain_left) = (tally, 2, 1.0);
        swing(&mut w);
        for _ in 0..12 {
            w.step(WALK);
        }
        w.foes[0].max_health - w.foes[0].health
    };
    assert!(hit(10) > hit(0) * 1.7, "{} {}", hit(10), hit(0));

    let mut w = duel(Foe::Spitter);
    w.hero = rpg_core::player::Hero::new(Who::Storyteller);
    for _ in 0..240 {
        w.step(WALK);
    }
    w.shots.clear();
    w.body.act = Act::Free;
    (w.body.chain, w.body.chain_left) = (2, 1.0);
    swing(&mut w);
    for _ in 0..8 {
        w.step(WALK);
    }
    assert_eq!(w.shots.iter().filter(|s| s.friendly && s.shape == Some(Shape::Bolt)).count(), 3);
}

#[test]
fn bees_follow_whoever_is_fastest_and_their_cart_ends_them() {
    let mut w = field(Foe::Bees, 1);
    w.foes.push(Enemy::new(950, Foe::Cart, w.foes[0].at, 1.0));
    let away = v2(0.0, 1.0);
    for _ in 0..60 {
        w.step(Input { mv: away * 0.4, ..WALK });
    }
    assert_eq!(w.foes[0].mood, Mood::Idle, "walking is safe");
    w.body.at = w.foes[0].at + v2(0.0, 2.5);
    for _ in 0..20 {
        w.step(Input { mv: away, sprint: true, ..WALK });
    }
    assert!(w.foes[0].in_fight(), "running is not");

    // A boar that charges past is faster still.
    let mut w = field(Foe::Bees, 1);
    let mut boar = Enemy::new(960, Foe::Boar, w.foes[0].at + v2(-4.0, -1.0), 1.0);
    boar.facing = v2(1.0, 0.0);
    boar.mood = Mood::Rushing { t: 0.0, landed: true, grazed: [false; 2] };
    w.foes.push(boar);
    let after = (0..25).filter_map(|_| {
        w.step(WALK);
        w.foes[0].prey
    });
    assert_eq!(after.last(), Some(960));

    // Blows only scatter them, and without the cart they leave.
    let mut w = field(Foe::Bees, 1);
    w.foes.push(Enemy::new(950, Foe::Cart, w.foes[0].at, 1.0));
    for _ in 0..8 {
        w.body.rests = [0.0; COUNT];
        w.body.stamina = 100.0;
        press(&mut w, SPIN);
        for _ in 0..40 {
            w.step(WALK);
        }
    }
    assert!(w.foes.iter().all(|f| f.foe != Foe::Cart));
    for _ in 0..240 {
        w.step(WALK);
    }
    assert!(w.foes.is_empty(), "{:?}", w.foes);
}

#[test]
fn a_giftbearer_is_only_as_bad_as_its_coin() {
    // Left alone, it gives up.
    let mut w = field(Foe::Giftbearer, 1);
    w.foes[0].at = w.body.at + v2(0.0, -4.0);
    w.step(WALK);
    w.step(WALK);
    assert_eq!((w.foes[0].gift, w.drops.len()), (Gift::Laid, 1));
    let coin = w.drops[0].at;
    for _ in 0..600 {
        w.step(WALK);
    }
    assert!(w.drops.is_empty() && !w.foes[0].in_fight());

    // Taken, it follows. Struck back, it reels.
    for take in [true, false] {
        let mut w = field(Foe::Giftbearer, 1);
        w.foes[0].at = w.body.at + v2(0.0, -4.0);
        w.step(WALK);
        w.step(WALK);
        w.body.at = coin + v2(0.0, if take { 0.0 } else { 1.5 });
        w.body.facing = v2(0.0, -1.0);
        if !take {
            w.step(Input { attack: true, aim: Some(v2(0.0, -1.0)), ..WALK });
        }
        for _ in 0..15 {
            w.step(WALK);
        }
        assert!(w.drops.is_empty());
        let expected = if take { Gift::Taken } else { Gift::Refused };
        assert_eq!(w.foes[0].gift, expected);
        assert_eq!(matches!(w.foes[0].mood, Mood::Staggered { .. }), !take);
        assert_eq!(w.hero.scrap[2], take as u32);
    }
}

#[test]
fn a_notekeeper_never_starts_and_learns_what_you_repeat() {
    let mut w = field(Foe::Notekeeper, 1);
    w.foes[0].at = w.body.at + v2(0.0, -1.5);
    for _ in 0..300 {
        w.step(WALK);
    }
    assert_eq!(w.foes[0].mood, Mood::Idle);
    let mut left = vec![];
    for _ in 0..5 {
        w.body.rests = [0.0; COUNT];
        w.body.stamina = 100.0;
        w.body.at = w.foes[0].at + v2(0.0, 1.5);
        w.foes[0].health = 60.0;
        press(&mut w, SPIN);
        left.push(w.foes[0].health < 60.0);
    }
    assert_eq!(left, [true, true, true, false, false]);
}

/// Next to the last stook, in its field.
fn field_of_the_stook() -> World {
    let mut w = World::new(3);
    go_to(&mut w, rpg_core::stook::PLACE);
    w.foes.retain(|f| f.foe.straw());
    w.body.at = w.foes[0].at + v2(0.0, 2.2);
    w.body.facing = v2(0.0, -1.0);
    w
}

fn count(w: &World, foe: Foe) -> usize {
    w.foes.iter().filter(|f| f.foe == foe).count()
}

/// Takes the last health of everything of this size.
fn cut_down(w: &mut World, foe: Foe) {
    while let Some(i) = w.foes.iter().position(|f| f.foe == foe) {
        w.body.health = w.hero.max_health();
        w.body.rests = [0.0; COUNT];
        w.body.stamina = 100.0;
        w.foes[i].health = 1.0;
        w.body.at = w.foes[i].at + v2(0.0, 1.2);
        press(w, SPIN);
        for _ in 0..40 {
            w.step(WALK);
        }
    }
}

#[test]
fn the_last_stook_sleeps_and_comes_back_as_two_and_then_four() {
    let mut w = field_of_the_stook();
    for _ in 0..300 {
        w.step(WALK);
    }
    assert_eq!(w.foes[0].mood, Mood::Idle);
    assert_eq!(w.straw_left(), None);
    swing(&mut w);
    for _ in 0..20 {
        w.step(WALK);
    }
    assert!(w.foes[0].in_fight() && w.straw_left().unwrap() > 0.9);
    w.foes[0].health = 1.0;
    w.body.rests = [0.0; COUNT];
    press(&mut w, SPIN);
    for _ in 0..20 {
        w.step(WALK);
    }
    assert_eq!((count(&w, Foe::Stook), count(&w, Foe::Shock)), (0, 2));
    w.foes.iter_mut().for_each(|f| f.sewn = true);
    cut_down(&mut w, Foe::Shock);
    assert_eq!(count(&w, Foe::Sheaf), 4);
    assert!(!w.goals.stook);
    cut_down(&mut w, Foe::Sheaf);
    assert!(w.goals.stook && w.foes.is_empty());

    // It always leaves the sword, and only once.
    for _ in 0..120 {
        if let Some(d) = w.drops.first() {
            w.body.at = d.at;
        }
        w.step(WALK);
    }
    assert_eq!(w.hero.bag.iter().filter(|i| i.junk).count(), 1);
    assert_eq!(w.hero.bag.iter().find(|i| i.junk).unwrap().name(), "Junk greatsword");
    let again = World::from_save(w.save());
    assert!(again.foes.iter().all(|f| !f.foe.straw()) && again.drops.is_empty());
}

#[test]
fn a_sword_that_was_left_behind_still_lies_there() {
    let mut w = World::new(3);
    w.goals.stook = true;
    go_to(&mut w, rpg_core::stook::PLACE);
    assert_eq!(w.drops.len(), 1);
}

#[test]
fn halves_grow_together_once_and_a_blow_stops_it() {
    let split = || {
        let mut w = field_of_the_stook();
        w.foes[0].health = 1.0;
        press(&mut w, SPIN);
        for _ in 0..60 {
            w.step(WALK);
        }
        assert_eq!(count(&w, Foe::Shock), 2);
        w.body.at = w.foes[0].home + v2(0.0, 12.0);
        w
    };
    let side_by_side = |w: &mut World| {
        let mid = w.foes[0].home;
        for (k, f) in w.foes.iter_mut().enumerate() {
            f.at = mid + v2(k as f32 * 1.8, 0.0);
            f.mood = Mood::Chase;
            f.wait = 9.0;
        }
    };
    let mut w = split();
    side_by_side(&mut w);
    w.foes[0].health = 20.0;
    w.foes[1].health = 30.0;
    for _ in 0..200 {
        w.step(WALK);
        w.body.health = 100.0;
    }
    assert_eq!((count(&w, Foe::Stook), count(&w, Foe::Shock)), (1, 0));
    assert_eq!(w.foes[0].health, 50.0);
    assert!(w.foes[0].sewn);

    let mut w = split();
    side_by_side(&mut w);
    for k in 0..300 {
        if k % 100 == 0 {
            w.foes[0].mood = Mood::Staggered { t: 0.3 };
        }
        w.foes.iter_mut().for_each(|f| f.wait = 9.0);
        w.step(WALK);
        w.body.health = 100.0;
    }
    assert_eq!(count(&w, Foe::Shock), 2);
}

#[test]
fn the_stook_is_whole_again_when_the_player_leaves_or_falls() {
    for fall in [false, true] {
        let mut w = field_of_the_stook();
        w.foes[0].health = 1.0;
        press(&mut w, SPIN);
        for _ in 0..20 {
            w.step(WALK);
        }
        assert_eq!(count(&w, Foe::Shock), 2);
        let home = w.foes[0].home;
        if fall {
            w.body.health = 1.0;
            for _ in 0..900 {
                w.step(WALK);
            }
            assert!(w.body.spirit);
        } else {
            w.body.at = home - v2(40.0, 0.0);
            for _ in 0..120 {
                w.step(WALK);
            }
        }
        assert_eq!(w.foes.len(), 1);
        assert_eq!((w.foes[0].foe, w.foes[0].mood), (Foe::Stook, Mood::Idle));
        assert_eq!(w.foes[0].health, w.foes[0].max_health);
    }
}

#[test]
fn halves_that_are_left_alone_find_each_other() {
    let mut w = field_of_the_stook();
    w.foes[0].health = 1.0;
    press(&mut w, SPIN);
    let home = w.foes[0].home;
    let grown = (0..60 * 20).find(|k| {
        // Round the field at a walk, without a blow.
        let turn = *k as f32 * 0.008;
        let goal = home + v2(turn.cos(), turn.sin()) * 8.0;
        w.body.health = 100.0;
        w.step(Input { mv: (goal - w.body.at).norm(), ..WALK });
        count(&w, Foe::Stook) == 1 && *k > 60
    });
    assert!(grown.is_some());
}

#[test]
fn rumours_end_with_what_they_are_about() {
    for r in rpg_core::quest::RUMOURS.iter() {
        for beaten in [false, true] {
            let mut w = World::new(5);
            go_to(&mut w, &r.town);
            w.goals.stook = beaten;
            approach(&mut w, &r.who);
            assert_eq!(bring_up(&mut w, Topic::Rumour), !beaten, "{}", r.who);
            if !beaten {
                assert_eq!(w.talk.unwrap().now(), r.line);
            }
        }
    }
}

/// From the last dry step towards deep water: where, and which way.
fn shore(land: &Land) -> (rpg_core::math::V2, rpg_core::math::V2) {
    let ways = [v2(1.0, 0.0), v2(-1.0, 0.0), v2(0.0, 1.0), v2(0.0, -1.0)];
    (-50..50)
        .flat_map(|x| (-45..45).map(move |y| v2(x as f32, y as f32)))
        .flat_map(|off| ways.map(|way| (land.mid + off, way)))
        .find(|&(at, way)| {
            let out = |far: f32| land.wade(at + way * far);
            keep_out(at, 0.5).dist(at) < 0.01
                && out(0.0) == 0.0
                && out(2.0) > 0.0
                && (4..9).all(|i| out(i as f32) > SHALLOW + 0.4)
        })
        .expect("a bank")
}

#[test]
fn shallow_water_slows_and_deep_water_drowns() {
    let mut w = World::new(5);
    go_to(&mut w, "lowbrook");
    w.foes.clear();
    let (at, way) = shore(w.land());
    w.body.at = at;
    let (mut splashes, mut wet) = (vec![], false);
    for _ in 0..900 {
        w.step(Input { mv: way, ..Default::default() });
        let wade = w.land().wade(w.body.at);
        if wade > 0.2 && wade < SHALLOW - 0.2 && !w.body.spirit {
            wet = true;
            assert!(w.body.moving < 4.0 && w.body.sunk == 0.0);
        }
        splashes.extend(
            w.events
                .drain(..)
                .filter(|e| matches!(e, Event::Splash { .. } | Event::Drowned | Event::Fell)),
        );
    }
    assert!(wet, "nobody was in the shallows");
    assert_eq!(
        splashes[..4],
        [Event::Splash { deep: false }, Event::Splash { deep: true }, Event::Drowned, Event::Fell]
    );
    assert!(w.body.spirit);
    assert_eq!(w.land().wade(w.body.at), 0.0, "a spirit stands on land again");
}

#[test]
fn whoever_turns_round_at_once_gets_out_of_the_deep() {
    let mut w = World::new(5);
    go_to(&mut w, "lowbrook");
    w.foes.clear();
    let (at, way) = shore(w.land());
    w.body.at = at;
    while w.body.sunk < 0.1 {
        w.step(Input { mv: way, ..Default::default() });
    }
    for _ in 0..240 {
        w.step(Input { mv: way * -1.0, ..Default::default() });
    }
    assert!(!w.body.spirit && w.land().wade(w.body.at) == 0.0);
}

#[test]
fn nobody_falls_off_a_bridge() {
    let mut w = World::new(5);
    go_to(&mut w, "lowbrook");
    w.foes.clear();
    let bridges: Vec<_> = w.land().bridges.iter().map(|b| (b.from, b.to)).collect();
    assert!(!bridges.is_empty());
    for (from, to) in bridges {
        let long = (to - from).norm();
        for side in [v2(-long.y, long.x), v2(long.y, -long.x)] {
            w.body.at = (from + to) * 0.5;
            for i in 0..180 {
                w.step(Input { mv: side, dodge: i % 60 == 30, ..Default::default() });
                // A bridge over a dry ditch has no rails: one may step off it.
                if w.body.at.dist((from + to) * 0.5) > 4.0 {
                    break;
                }
                assert_eq!(w.land().wade(w.body.at), 0.0);
            }
        }
    }
}

#[test]
fn whoever_is_beaten_stays_beaten() {
    let mut w = World::new(5);
    go_to(&mut w, "ashmere-tangle");
    let all = w.foes.len();
    assert!(all > 1);
    w.foes[0].health = 0.0;
    w.step(Input::default());
    w.step(Input::default());
    let left = w.foes.len();
    assert!(left < all);
    let homes = |w: &World| w.foes.iter().map(|f| (f.home.x, f.home.y)).collect::<Vec<_>>();
    let before = homes(&w);
    // Away and back again, and from a saved game.
    go_to(&mut w, "noonstead");
    go_to(&mut w, "ashmere-tangle");
    assert_eq!(homes(&w), before);
    let saved = w.save();
    let mut again = World::from_save(saved);
    go_to(&mut again, "noonstead");
    go_to(&mut again, "ashmere-tangle");
    assert_eq!(homes(&again), before);
}

#[test]
fn only_the_ploughmans_boars_come_back() {
    let beat = |w: &mut World| {
        w.foes.iter_mut().filter(|f| f.foe == Foe::Boar).for_each(|f| f.health = 0.0);
        w.step(Input::default());
        w.step(Input::default());
        go_to(w, "ashmere-noonstead");
        go_to(w, "noonstead");
        w.foes.iter().filter(|f| f.foe == Foe::Boar).count()
    };
    // Nobody has asked yet, so the two in the field are back. The third, elsewhere, is not.
    assert_eq!(beat(&mut World::new(5)), 2);
    let asked = QUESTS.iter().position(|q| q.id == "lines").unwrap();
    // Walking up to somebody has cleared the field in this test, so it is filled again first.
    assert_eq!(beat(&mut World::from_save(take_on(asked).save())), 0);
}

#[test]
fn two_who_talk_stand_apart() {
    let mut w = World::new(3);
    // Somebody with nothing standing around them.
    let who = w.land().people.iter().find(|p| p.who == "Clock mender").unwrap().at;
    w.body.at = who + v2(0.9, 0.0);
    w.step(Input { interact: true, ..Default::default() });
    assert!(w.talk.is_some());
    for _ in 0..90 {
        w.step(Input::default());
    }
    assert!(w.talk.is_some() && w.body.at.dist(who) > 2.0);
    // Still close enough to go on, and to start again.
    w.talk = None;
    w.step(Input { interact: true, ..Default::default() });
    assert!(w.talk.is_some());
}

// ---- two ways on --------------------------------------------------------------

/// Says something, until the two ways on are on the screen.
fn to_the_fork(w: &mut World, who: &str, n: usize) {
    approach(w, who);
    assert!(bring_up(w, Topic::Say(n)), "{who} {n}");
    hear_out(w);
    let t = w.talk.as_ref().unwrap();
    assert_eq!(t.topics[..2], [Topic::Fork(n, 0), Topic::Fork(n, 1)], "{who}");
}

#[test]
fn one_way_closes_the_other_until_the_player_has_slept() {
    let mut w = World::new(3);
    to_the_fork(&mut w, "Tailor", 1);
    w.command(Command::Answer { n: 0 });
    assert_eq!(w.hero.pockets, ["Red thread"]);
    // The same again brings no second fork, and it is so after loading, too.
    for mut w in [World::from_save(w.save()), w] {
        approach(&mut w, "Tailor");
        assert!(bring_up(&mut w, Topic::Say(1)));
        hear_out(&mut w);
        assert!(!w.talk.as_ref().unwrap().topics.iter().any(|t| matches!(t, Topic::Fork(..))));
        w.talk = None;
        w.body.at = w.land().camp + v2(0.8, 0.0);
        w.step(Input { interact: true, ..WALK });
        to_the_fork(&mut w, "Tailor", 1);
        w.command(Command::Answer { n: 0 });
        assert_eq!(w.hero.pockets.len(), 1, "it is given only once");
    }
}

#[test]
fn nobody_lets_one_leave_with_nothing() {
    let mut w = World::new(3);
    go_to(&mut w, "honeyfold");
    let mut called = 0;
    for p in &w.land().people {
        approach(&mut w, &p.who);
        for n in 0..3 {
            if !bring_up(&mut w, Topic::Say(n)) {
                break;
            }
            hear_out(&mut w);
            let topics = w.talk.as_ref().unwrap().topics.clone();
            if topics[0] != Topic::Fork(n, 0) {
                continue;
            }
            w.command(Command::Answer { n: 1 });
            hear_out(&mut w);
            let off = w.talk.as_ref().unwrap().topics.len() - 1;
            w.command(Command::Answer { n: off });
            called += w.talk.is_some() as u32;
            break;
        }
    }
    assert!(called > 0);
}

#[test]
fn what_people_say_lies_somewhere_can_be_found() {
    for (town, who) in [
        ("noonstead", "Ploughman"),
        ("honeyfold", "Child with a bucket"),
        ("highbrook", "Bricklayer"),
        ("ashmere", "Lamp trimmer"),
        ("ashmere", "Reed cutter"),
        ("tenley", "Mushroom gatherer"),
        ("tangle", "Swimmer"),
        ("sevenbridge", "Plank layer"),
        ("sift", "Rope puller"),
        ("cupfall", "Child jumping the stream"),
        ("larkspire", "Fountain keeper"),
        ("rootover", "Bark peeler"),
        ("oldthanks", "Man with a ladder"),
        ("highcrown", "Frog catcher"),
    ] {
        let mut w = World::new(3);
        if town != "noonstead" {
            go_to(&mut w, town);
        }
        w.drops.clear();
        'all: for n in 0..3 {
            for k in 0..2 {
                approach(&mut w, who);
                if !bring_up(&mut w, Topic::Say(n)) {
                    continue;
                }
                hear_out(&mut w);
                if w.talk.as_ref().unwrap().topics[0] != Topic::Fork(n, 0) {
                    continue;
                }
                w.command(Command::Answer { n: k });
                if !w.heard.lying.is_empty() {
                    break 'all;
                }
                w.heard.taken.clear();
            }
        }
        // It is still there after loading.
        let mut w = World::from_save(w.save());
        let find = |w: &World| {
            w.drops.iter().find(|d| matches!(d.loot, rpg_core::world::Loot::Find(_))).cloned()
        };
        let there = find(&w).unwrap_or_else(|| panic!("nothing lies in {town}")).at;
        let start = w.land().camp + v2(1.8, 0.6);
        let near = |c: &(i32, i32)| (start + v2(c.0 as f32, c.1 as f32) * 0.4).dist(there) < 1.5;
        assert!(walkable(w.land()).keys().any(near), "{who} in {town}");
        w.body.at = there;
        w.foes.clear();
        w.step(Input::default());
        assert!(find(&w).is_none(), "{who} in {town}");
        assert!(find(&World::from_save(w.save())).is_none());
    }
}

// ---- roads ------------------------------------------------------------------

#[test]
fn safe_roads_are_empty_and_dangerous_ones_are_full() {
    let roads = || rpg_core::land::lands().iter().filter(|l| l.road);
    assert_eq!(roads().filter(|l| l.danger > 0).count(), 18);
    for land in roads() {
        let beasts = land.foes.len() + 3 * (land.id == "honeyfold-noonstead") as usize;
        match land.danger {
            0 => assert!(land.foes.is_empty(), "{}", land.id),
            1 => assert!((12..=20).contains(&beasts), "{}: {beasts}", land.id),
            _ => assert!((24..=30).contains(&beasts), "{}: {beasts}", land.id),
        }
        assert_eq!(land.packs.len(), land.foes.len());
        assert_eq!(land.packs.iter().filter(|p| **p == 99).count(), (land.danger > 0) as usize);
    }
    // Nor does a quest bring any.
    for quest in rpg_core::quest::QUESTS.iter().filter(|q| !q.foes.is_empty()) {
        let land = Land::named(&quest.place).unwrap();
        assert!(!land.road || land.danger > 0, "{}", quest.id);
    }
}

#[test]
fn groups_on_a_dangerous_road_come_one_after_another() {
    let mut w = World::new(1);
    w.command(Command::KnowAll);
    go_to(&mut w, "highbrook-lowbrook");
    assert_eq!(w.foes.len(), 24);
    let first = w.foes[0].clone();
    w.body.at = first.at + v2(1.0, 0.0);
    w.foes[0].mood = Mood::Chase;
    let (mut met, mut together) = (std::collections::BTreeSet::new(), 0);
    for _ in 0..60 * 90 {
        w.body.health = w.hero.max_health();
        w.step(WALK);
        let awake: Vec<_> = w.foes.iter().filter(|f| f.in_fight()).collect();
        assert!(awake.len() <= 9);
        let busy = |f: &&&Enemy| matches!(f.mood, Mood::Windup { .. } | Mood::Rushing { .. });
        together = together.max(awake.iter().filter(busy).count());
        met.extend(awake.iter().map(|f| f.pack));
        // Somebody who wins: whoever wakes up falls after a while.
        if let Some(k) = w.foes.iter().position(|f| f.in_fight()).filter(|_| w.hero.xp < 9999) {
            w.foes[k].health -= 0.4;
        }
        w.body.at = first.at;
    }
    assert!(met.len() >= 2, "only {met:?}");
    assert!((2..=3).contains(&together), "{together} at once");
}

// ---- errands and seeds --------------------------------------------------------

/// Every metre of a place one can walk to from here.
fn reached(land: &Land, from: V2) -> std::collections::BTreeSet<(i32, i32)> {
    let (mut seen, mut open) = (std::collections::BTreeSet::new(), vec![metre(land, from)]);
    while let Some(c) = open.pop() {
        for d in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let next = (c.0 + d.0, c.1 + d.1);
            let p = land.mid + v2(next.0 as f32, next.1 as f32);
            let fits = || land.holds(p) && rpg_core::land::keep_out(p, 0.4).dist(p) < 0.5;
            if !seen.contains(&next) && fits() {
                seen.insert(next);
                open.push(next);
            }
        }
    }
    seen
}

fn metre(land: &Land, p: V2) -> (i32, i32) {
    ((p.x - land.mid.x).round() as i32, (p.y - land.mid.y).round() as i32)
}

#[test]
fn every_safe_road_has_somebody_with_an_errand_and_seeds_within_reach() {
    let roads = rpg_core::land::lands().iter().filter(|l| l.road && l.danger == 0);
    let (mut met, mut lost) = (0, vec![]);
    for land in roads {
        assert_eq!(land.people.len(), 2, "{}: {:?}", land.id, land.people);
        let seeds = rpg_core::seeds::patches(land);
        assert_eq!(seeds.len(), 6, "{}", land.id);
        let all = reached(land, land.exits[0].come);
        let asked =
            |who: &str| QUESTS.iter().find(|q| q.town == land.id && q.giver == who).unwrap();
        let spots = land.people.iter().flat_map(|p| asked(&p.who).spots.iter().map(|s| s.at));
        let people = land.people.iter().map(|p| p.at);
        for (n, to) in spots.chain(seeds.iter().map(|s| s.1)).chain(people).enumerate() {
            let (x, y) = metre(land, to);
            if !(-1..=1).any(|dx| (-1..=1).any(|dy| all.contains(&(x + dx, y + dy)))) {
                lost.push(format!("{} {n} {:?}", land.id, to - land.mid));
            }
        }
        met += 1;
    }
    assert!(met == 25 && lost.is_empty(), "nobody gets to {lost:#?}");
}

#[test]
fn somebody_comes_along_once_a_dangerous_road_is_quiet() {
    let mut met = 0;
    for land in rpg_core::land::lands().iter().filter(|l| l.road && l.danger > 0) {
        let late: Vec<usize> = (0..land.people.len()).filter(|i| land.people[*i].after).collect();
        let [late] = late[..] else { panic!("{}: {:?}", land.id, land.people) };
        let who = &land.people[late].who;
        let q = QUESTS.iter().find(|q| q.town == land.id && q.giver == *who).unwrap();
        // Somebody in a town wanted something from here while it was not.
        let asked = QUESTS.iter().find(|o| o.place == land.id && o.side).unwrap();
        assert!(asked.town != land.id && !q.side);
        met += 1;
    }
    assert_eq!(met, 18);

    let mut w = World::new(1);
    go_to(&mut w, "honeyfold-noonstead");
    let land = Land::named("honeyfold-noonstead").unwrap();
    // All but the last, and nobody is there yet.
    let last = land.foes[0].1;
    w.foes.iter_mut().filter(|f| f.home.dist(last) > 0.1).for_each(|f| f.health = 0.0);
    w.step(Input::default());
    w.body.at = land.exits[0].come;
    w.step(Input::default());
    assert!(!w.there(0));
    w.body.at = land.people[0].at + v2(1.5, 0.0);
    for f in &mut w.foes {
        f.health = 0.0;
    }
    w.step(Input::default());
    assert!(!w.there(0), "they came out of thin air");
    w.body.at = land.exits[0].come;
    w.step(Input::default());
    assert!(w.there(0));
    go_to(&mut w, "noonstead");
    go_to(&mut w, "honeyfold-noonstead");
    w.step(Input::default());
    assert!(w.there(0), "they are still there the next time");
}

#[test]
fn whoever_is_too_late_can_begin_an_errand_again() {
    let i = QUESTS.iter().position(|q| q.id == "hugo").unwrap();
    let mut w = take_on(i);
    let time = w.hurry().unwrap();
    for _ in 0..(time * 60.0) as usize + 2 {
        w.step(WALK);
    }
    assert!(w.events.contains(&Event::TooLate) && w.heard.quests.is_empty());
    hear(&mut w, "Hugo");

    // Somebody who runs without stopping makes it, with a little to spare.
    w.command(Command::Answer { n: 0 });
    let far: f32 = {
        let all = || std::iter::once(w.body.at).chain(QUESTS[i].spots.iter().map(|s| s.at));
        all().zip(all().skip(1)).map(|(a, b)| a.dist(b)).sum()
    };
    assert!(far / 5.0 < w.hurry().unwrap(), "{far} metres in {:?} s", w.hurry());
}

#[test]
fn seeds_are_picked_thrown_eaten_and_planted() {
    use rpg_core::seeds::Seed;
    let mut w = World::new(1);
    go_to(&mut w, "highbrook-honeyfold");
    let (_, seed, at) = w.ripe().next().unwrap();
    w.body.at = at;
    w.step(Input { interact: true, ..WALK });
    assert!(seed == Seed::Pepperpod && w.hero.seeds[&seed] == 2 && w.ripe().count() == 5);

    // Thrown: whoever stands there jumps back.
    w.foes = vec![Enemy::new(900, Foe::Boar, at + v2(4.0, 0.0), 1.0)];
    w.step(Input { throw: true, aim: Some(v2(1.0, 0.0)), ..WALK });
    for _ in 0..30 {
        w.step(WALK);
    }
    assert!(matches!(w.foes[0].mood, Mood::Staggered { .. }) && w.foes[0].at.x > at.x + 4.3);

    // Eaten: only by a fire, and until the next sleep.
    w.foes.clear();
    w.body.fight = 0.0;
    w.command(Command::Taste { seed });
    assert!(w.hero.supper.is_none() && w.hero.seeds[&seed] == 1);
    go_to(&mut w, "noonstead");
    w.body.at = w.land().camp;
    w.command(Command::Taste { seed });
    assert!(w.hero.supper == Some(seed) && w.hero.seeds.is_empty() && w.hero.hand.is_none());

    // Planted: it stays, grows overnight, and is in the save.
    w.hero.seeds.insert(Seed::Turnhead, 1);
    w.body.facing = v2(0.0, 1.0);
    let camp = w.land().camp;
    for turn in 0..12 {
        w.body.at = camp + V2::from_angle(turn as f32) * (4.0 + turn as f32);
        w.command(Command::Plant { seed: Seed::Turnhead });
    }
    assert_eq!(w.garden().count(), 1);
    w.body.at = camp;
    w.talk = None;
    w.step(Input { interact: true, ..WALK });
    let save = serde_json::to_string(&w.save()).unwrap();
    let again = World::from_save(serde_json::from_str(&save).unwrap());
    assert!(again.garden().next().unwrap().nights == 1 && again.hero.supper.is_none());
    assert!(again.heard.picked.is_empty(), "they have grown back");
}

// ---- weapons ------------------------------------------------------------------

/// Somebody with this weapon in front of one or more boars, in a quiet field.
fn armed(kind: Kind, foes: &[V2]) -> World {
    let mut w = field(Foe::Boar, 0);
    w.hero.weapon = Item::make(900, kind, Rarity::Common, 1, &mut Rng::new(3));
    w.body.facing = v2(0.0, -1.0);
    let at = w.body.at;
    let boar = |(k, p): (usize, &V2)| {
        let mut f = Enemy::new(900 + k as u32, Foe::Boar, at + *p, 40.0);
        (f.health, f.max_health) = (900.0, 900.0);
        f.mood = Mood::Staggered { t: 5.0 };
        f
    };
    w.foes = foes.iter().enumerate().map(boar).collect();
    w
}

fn charged(w: &mut World) {
    let m = w.hero.moves();
    let aim = Some(v2(0.0, -1.0));
    let held = (m.light_time + m.charge_time) * 60.0 + 45.0;
    for _ in 0..held as usize {
        w.step(Input { attack: true, aim, ..WALK });
    }
    for _ in 0..30 {
        w.step(Input { aim, ..WALK });
    }
}

fn stopped(w: &World, i: usize) -> f32 {
    if let Mood::Staggered { t } = w.foes[i].mood { t } else { 0.0 }
}

#[test]
fn every_weapon_has_moves_of_its_own_and_none_is_far_ahead() {
    use rpg_core::items::WEAPONS;
    use rpg_core::weapons::{run, weapon};
    let mut seen = std::collections::BTreeSet::new();
    for kind in WEAPONS {
        let w = weapon(kind);
        let m = w.moves;
        assert!(seen.insert(format!("{:?}", (m.light_time, m.light_reach, m.heavy_reach))));
        let pace = w.base / m.light_time;
        let fair = if m.ranged { 17.0..22.0 } else { 23.0..31.5 };
        assert!(fair.contains(&pace), "{}: {pace}", w.name);
        assert!(run(kind).0 * run(kind).1 > 2.5, "{} gets nowhere", w.name);
    }
    for who in rpg_core::who::ALL {
        let (_, kind, power) = who.carries();
        assert_eq!(power as f32, weapon(kind).base, "{who:?}");
    }
}

#[test]
fn a_charged_blow_does_what_only_this_weapon_does() {
    let ahead = v2(0.0, -1.8);
    let all_round = [ahead, v2(0.0, 1.4)];
    // These go all the way round, the others only ahead.
    for (kind, round) in [(Kind::Hammer, true), (Kind::Bell, true), (Kind::Blade, false)] {
        let mut w = armed(kind, &all_round);
        charged(&mut w);
        assert_eq!(w.foes[1].health < w.foes[1].max_health, round, "{kind:?}");
    }
    let mut w = armed(Kind::Pot, &[ahead]);
    w.foes[0].mood = Mood::Staggered { t: 1.6 };
    charged(&mut w);
    assert!(stopped(&w, 0) > 1.8, "the pot is over its head");

    // A staff pushes, a chain pulls.
    let gap = |kind| {
        let mut w = armed(kind, &[ahead]);
        charged(&mut w);
        (0..30).for_each(|_| w.step(WALK));
        w.foes[0].at.dist(w.body.at)
    };
    assert!(gap(Kind::Staff) > 3.0 && gap(Kind::Chain) < 1.8);

    // After a charged blow the smith's hammer burns for three more.
    let mut w = armed(Kind::Smith, &[ahead]);
    charged(&mut w);
    assert_eq!(w.body.hot, 3);
}

#[test]
fn the_tip_of_a_spear_and_the_back_of_an_enemy_count_more() {
    let hurt = |kind, far: f32, facing: V2| {
        let mut w = armed(kind, &[v2(0.0, -far)]);
        w.foes[0].facing = facing;
        swing(&mut w);
        (0..20).for_each(|_| w.step(WALK));
        w.foes[0].max_health - w.foes[0].health
    };
    let (to_me, away) = (v2(0.0, 1.0), v2(0.0, -1.0));
    assert!(hurt(Kind::Spear, 3.4, to_me) > 1.6 * hurt(Kind::Spear, 1.3, to_me));
    assert!(hurt(Kind::Knives, 1.3, away) > 1.25 * hurt(Kind::Knives, 1.3, to_me));
}

#[test]
fn a_thrown_hammer_comes_back() {
    let mut w = armed(Kind::Smith, &[v2(0.0, -3.0)]);
    let run = Input { mv: v2(0.0, -0.2), sprint: true, aim: Some(v2(0.0, -1.0)), ..WALK };
    w.step(Input { attack: true, ..run });
    let after = |w: &mut World, n: usize| {
        (0..n).for_each(|_| w.step(Input { aim: run.aim, ..WALK }));
        w.foes[0].max_health - w.foes[0].health
    };
    let out = after(&mut w, 20);
    let back = after(&mut w, 90);
    assert!(out > 0.0 && back > out && w.shots.is_empty(), "{out} {back} {:?}", w.shots);
}

// ---- names of places ------------------------------------------------------------

#[test]
fn parts_show_what_one_sees_until_somebody_tells_their_name() {
    use rpg_core::zones::zone;
    let mut w = World::new(1);
    let all = zone("noonstead").unwrap();
    let mid = w.land().mid;
    for p in &all.parts {
        w.body.at = mid + v2(p.x, p.y);
        assert_eq!(w.part(), Some(p.before.as_str()));
        w.heard.parts.push(format!("noonstead/{}", p.id));
        assert_eq!(w.part(), Some(p.name.as_str()));
    }
    // All but the test level.
    for land in rpg_core::land::lands().iter().filter(|l| l.id != "meadow") {
        let zone = zone(&land.id).unwrap_or_else(|| panic!("{} has no names", land.id));
        assert!(if land.road { zone.along.len() == 3 } else { zone.parts.len() > 3 });
        if land.road {
            w.body.at = land.exits[0].at;
            let near = w.part().expect("a road has parts").to_string();
            w.body.at = land.exits[1].at;
            assert_ne!(Some(near.as_str()), w.part(), "{}", land.id);
        }
    }
}

// ---- weapons that somebody carried before ------------------------------------------

use rpg_core::past::{Past, Story};

/// Somebody in front of something that never falls, with a weapon of this kind and story.
fn carrying(kind: Kind, story: Story, fights: u16) -> World {
    let mut w = field(Foe::Mauler, 1);
    w.hero.weapon.kind = kind;
    w.hero.weapon.past = Some(Past { fights, ..Past::new(story) });
    w.body.facing = v2(0.0, -1.0);
    (w.foes[0].health, w.foes[0].max_health) = (1e6, 1e6);
    w
}

/// One blow, and then quiet until the fight is over.
fn a_fight(w: &mut World, spare: bool) {
    w.foes[0].health = w.foes[0].max_health - 1.0;
    swing(w);
    for _ in 0..60 {
        w.step(Input::default());
    }
    // Either it limps off, or it is gone.
    let gone = Enemy { mood: Mood::Idle, ..w.foes[0].clone() };
    w.foes.clear();
    for _ in 0..300 {
        w.foes.extend(spare.then(|| Enemy { at: w.body.at + v2(0.0, -40.0), ..gone.clone() }));
        w.step(Input::default());
        w.foes.clear();
    }
    w.body.health = w.hero.max_health();
    w.foes.push(Enemy::new(gone.id, gone.foe, w.body.at + v2(0.0, -1.7), 1.0));
    (w.foes[0].health, w.foes[0].max_health) = (1e6, 1e6);
}

#[test]
fn what_a_weapon_wants_comes_out_while_it_is_used() {
    for spare in [false, true] {
        let mut w = carrying(Kind::Greatsword, Story::ThirdTime, 17);
        for _ in 0..3 {
            a_fight(&mut w, spare);
        }
        let past = w.hero.weapon.past.clone().unwrap();
        assert_eq!((past.fights, past.free), (20, Some(spare)));
        // Ten fights in the other way, and it turns.
        for _ in 0..10 {
            a_fight(&mut w, !spare);
        }
        assert_eq!(w.hero.weapon.past.unwrap().free, Some(!spare));
    }
}

#[test]
fn the_late_third_blow_counts_double() {
    let third = |fights| {
        let mut w = carrying(Kind::Greatsword, Story::ThirdTime, fights);
        w.body.chain = 2;
        w.body.chain_left = 1.0;
        let full = w.foes[0].health;
        w.step(Input { attack: true, ..Default::default() });
        for _ in 0..40 {
            w.step(Input::default());
        }
        full - w.foes[0].health
    };
    let (new, old) = (third(0), third(10));
    assert!(old > 1.7 * new && old < 2.3 * new, "{new} {old}");
}

#[test]
fn a_leader_had_a_weapon_that_remembers() {
    let mut w = World::new(1);
    go_to(&mut w, "honeyfold-noonstead");
    w.foes.iter_mut().for_each(|f| f.health = 0.0);
    w.step(Input::default());
    let found: Vec<_> = w
        .drops
        .iter()
        .filter_map(|d| match &d.loot {
            rpg_core::world::Loot::Item(i) if i.rarity == Rarity::Legendary => Some(i.name()),
            _ => None,
        })
        .collect();
    assert_eq!(found, ["Sunday"]);
}

#[test]
fn a_cursed_weapon_stays_in_the_hand_until_the_fight_is_over() {
    let mut w = carrying(Kind::Pot, Story::Sunday, 20);
    w.hero.weapon.past.as_mut().unwrap().free = Some(false);
    let other = Item::make(77, Kind::Blade, Rarity::Common, 1, &mut Rng::new(1));
    w.hero.bag.push(other);
    swing(&mut w);
    w.step(Input::default());
    assert!(w.body.fight > 0.0);
    w.command(Command::Equip { id: 77 });
    assert_eq!(w.hero.weapon.kind, Kind::Pot);
    // It burns a little, and never to death.
    w.body.health = 1.5;
    for _ in 0..12 {
        swing(&mut w);
        w.foes[0].mood = Mood::Staggered { t: 1.0 };
    }
    assert!(w.body.health > 0.0);
    w.foes.clear();
    w.body.fight = 0.0;
    w.command(Command::Equip { id: 77 });
    assert_eq!(w.hero.weapon.kind, Kind::Blade);
}

#[test]
fn small_pasts_help_first_and_ask_for_something_later() {
    // Quicker, and shorter by just as much.
    let cut = |fights| carrying(Kind::Blade, Story::Cut, fights).hero.moves();
    assert!(cut(3).light_time < cut(0).light_time && cut(3).light_reach < cut(0).light_reach);
    // Every second good weapon has one, and no plain one.
    let mut rng = Rng::new(4);
    let mut with = |rarity| {
        let all = (0..400).map(|i| Item::make(i, Kind::Spear, rarity, 1, &mut rng));
        all.filter(|i| i.past.is_some()).count()
    };
    assert_eq!(with(Rarity::Uncommon), 0);
    assert!((150..250).contains(&with(Rarity::Rare)));
    // Lent out, it has to get used to this hand again.
    let mut w = carrying(Kind::Blade, Story::Given, 9);
    w.hero.bag.push(Item::make(77, Kind::Bow, Rarity::Common, 1, &mut rng));
    w.hero.equip(77);
    assert_eq!(w.hero.bag[0].past.as_ref().unwrap().fights, 0);
}

// ---- the training yard ---------------------------------------------------------------

use rpg_core::yard::{BETS, Bet};

/// Rests by a fire, closes the eyes, and has met a boar, a crow and the fence posts.
fn in_the_yard() -> World {
    let mut w = World::new(2);
    w.heard.met.extend([Foe::Boar, Foe::Crow, Foe::Even]);
    w.hero.scrap[1] = 20;
    w.body.at = w.land().camp + v2(1.0, 0.5);
    for _ in 0..2 {
        w.step(Input { interact: true, ..Default::default() });
        w.step(Input::default());
    }
    assert!(w.yard.is_some() && w.foes.is_empty());
    w
}

fn bet(foe: Foe, other: Option<Foe>, bet: Bet, stake: u32) -> Command {
    Command::Face { foe, other, bet: Some((bet, stake)) }
}

#[test]
fn nothing_in_the_yard_is_real() {
    let mut w = in_the_yard();
    // A closed door: this one has not been met.
    w.command(Command::Face { foe: Foe::Mauler, other: None, bet: None });
    assert!(w.foes.is_empty());
    w.command(Command::Face { foe: Foe::Even, other: None, bet: None });
    assert_eq!(w.foes.len(), 3);
    w.foes.iter_mut().for_each(|f| f.health = 0.0);
    w.step(Input::default());
    w.step(Input::default());
    assert!(w.foes.is_empty() && w.drops.is_empty() && !w.yard.as_ref().unwrap().on);
    // Falling only opens a mouth, and never the eyes.
    w.command(Command::Face { foe: Foe::Boar, other: None, bet: None });
    w.body.health = 1.0;
    for _ in 0..60 * 20 {
        w.step(Input::default());
    }
    assert!(!w.body.spirit && w.body.health > 50.0 && !w.yard.as_ref().unwrap().on);
    w.command(Command::Yard);
    assert!(w.yard.is_none() && !w.in_demo() && w.hero.xp == 0 && w.hero.scrap[1] == 20);
}

#[test]
fn bertil_takes_three_bets_a_day_and_pays_at_once() {
    let mut w = in_the_yard();
    // Too many coins, no second shadow, and nothing off the rubbish heap.
    for no in [
        bet(Foe::Boar, None, Bet::Scratch, 21),
        bet(Foe::Boar, None, Bet::Both, 5),
        bet(Foe::Boar, None, Bet::WithThat, 5),
    ] {
        w.command(no);
        assert!(w.foes.is_empty() && w.purse() == (20, BETS));
    }
    w.command(bet(Foe::Boar, None, Bet::Scratch, 5));
    assert_eq!(w.purse(), (15, 2));
    w.foes[0].health = 0.0;
    w.step(Input::default());
    w.step(Input::default());
    assert_eq!(w.purse(), (30, 2));
    // One quick blow, and this one is lost.
    w.command(bet(Foe::Boar, Some(Foe::Crow), Bet::Both, 5));
    w.step(Input::default());
    assert!(w.yard.as_ref().unwrap().on);
    w.command(bet(Foe::Boar, None, Bet::OtherWay, 5));
    w.step(Input { attack: true, ..Default::default() });
    w.step(Input::default());
    assert!(!w.yard.as_ref().unwrap().on && w.purse() == (20, 0));
    w.command(bet(Foe::Boar, None, Bet::Scratch, 5));
    assert!(w.foes.is_empty());
    w.command(Command::Yard);
    assert_eq!((w.hero.scrap[1], w.heard.bets), (20, 3));
}

use rpg_core::fish::{BASKET, Now, places};

/// Stands at the nearest spot by the water from where the line flies, if there is one.
fn by_the_water(w: &mut World, near: V2, kind: Kind) -> bool {
    for i in 1..1200 {
        let at = near + V2::from_angle(i as f32 * 2.4) * (0.7 * (i as f32).sqrt());
        let land = w.land();
        let wade = land.wade(at);
        let dry = wade == 0.0 || kind == Kind::Net && wade <= SHALLOW;
        if !dry || keep_out(at, 0.5).dist(at) > 0.01 || at.dist(near) > 24.0 {
            continue;
        }
        let wet = |a: u8| land.wade(at + V2::from_angle(a as f32 * 1.05) * 3.0) > 0.0;
        for a in (0..6).filter(|a| wet(*a)) {
            w.body.at = at;
            let aim = Some(V2::from_angle(a as f32 * 1.05));
            w.step(Input { aim, attack: true, ..Default::default() });
            for _ in 0..50 {
                w.step(Input { attack: kind != Kind::Net, ..Default::default() });
            }
            w.step(Input::default());
            if w.line.as_ref().is_some_and(|l| matches!(l.now, Now::Wait { .. })) {
                return true;
            }
            w.step(Input { dodge: true, ..Default::default() });
            (w.body.act, w.line) = (Act::Free, None);
        }
    }
    false
}

/// Waits for the float to go under, holds against whatever pulls, and lands it.
fn land_one(w: &mut World) -> Option<String> {
    for _ in 0..60 * 60 {
        let input = match w.line.as_ref()?.now {
            Now::Bite { t } => Input { attack: t > 0.2, ..Default::default() },
            Now::Pull { way, t, .. } => {
                Input { mv: way * -1.0, attack: t > 0.05 && t < 0.07, ..Default::default() }
            }
            _ => Input::default(),
        };
        w.step(input);
        let caught = w.events.drain(..).find_map(|e| match e {
            Event::Caught { text, .. } => Some(text),
            _ => None,
        });
        if caught.is_some() {
            return caught;
        }
    }
    None
}

#[test]
fn whoever_lives_by_the_water_lends_what_it_takes_and_something_bites() {
    let mut fish = std::collections::BTreeSet::new();
    for (town, part, kind) in places() {
        let mut w = World::new(5);
        go_to(&mut w, town);
        let (who, at) = {
            let p = w.land().people.iter().find(|p| p.part == part);
            let p = p.unwrap_or_else(|| panic!("nobody at {town}/{part}"));
            (p.who.clone(), p.at)
        };
        approach(&mut w, &who);
        assert!(bring_up(&mut w, Topic::Fish), "{who} says nothing about it");
        assert_eq!(w.hero.tool.as_ref().map(|t| t.kind), Some(kind), "{town}/{part}");
        assert_eq!(w.hero.charm.as_ref().map(|t| t.kind), Some(Kind::Basket));
        w.talk = None;
        assert!(by_the_water(&mut w, at, kind), "no water to fish in at {town}/{part}");
        let here = w.body.at;
        for n in 0..4 {
            let got = land_one(&mut w);
            fish.insert(got.unwrap_or_else(|| panic!("nothing at {town}/{part}, {n}")));
            for _ in 0..200 {
                w.step(Input::default());
            }
            w.body.at = here;
            assert!(by_the_water(&mut w, here, kind) || by_the_water(&mut w, at, kind));
        }
        assert!(w.hero.catch.len() <= BASKET, "{town}");
        assert_eq!(w.hero.fished, 4, "{town} {:?}", w.hero.catch);
    }
    assert!(fish.len() > 6, "{fish:?}");
}

#[test]
fn a_fight_ends_fishing_and_the_catch_makes_meals() {
    let mut w = World::new(5);
    go_to(&mut w, "marrowby");
    let at = w.land().people.iter().find(|p| p.part == "river").unwrap().at;
    let rod = |id, kind| Item {
        id,
        kind,
        rarity: Rarity::Common,
        power: 0,
        special: None,
        junk: false,
        past: None,
    };
    w.hero.tool = Some(rod(900, Kind::Rod));
    w.foes.clear();
    w.hero.charm = Some(rod(901, Kind::Basket));
    assert!(by_the_water(&mut w, at, Kind::Rod));
    while w.hero.catch.is_empty() {
        if w.line.is_none() {
            assert!(by_the_water(&mut w, at, Kind::Rod));
        }
        land_one(&mut w);
        for _ in 0..150 {
            w.step(Input::default());
        }
    }
    assert!(by_the_water(&mut w, at, Kind::Rod));
    // The weapon is out with one press, and the rod lies on the ground.
    w.body.fight = 3.0;
    w.step(Input::default());
    assert!(w.line.is_none() && w.hero.tool.is_some());
    w.step(Input { attack: true, ..Default::default() });
    assert!(w.hero.tool.is_none() && w.drops.len() == 1);
    w.body.fight = 0.0;
    w.body.at = w.land().camp + v2(1.0, 0.5);
    w.step(Input::default());
    w.step(Input { interact: true, ..Default::default() });
    assert!(w.hero.meals > w.hero.max_meals() && w.hero.catch.is_empty());
}

#[test]
fn the_great_old_fish_wants_bait_and_comes_only_once() {
    let mut w = World::new(5);
    go_to(&mut w, "plumb");
    w.foes.clear();
    let at = w.land().people.iter().find(|p| p.part == "lake").unwrap().at;
    let thing = |id, kind| Item {
        id,
        kind,
        rarity: Rarity::Common,
        power: 0,
        special: None,
        junk: false,
        past: None,
    };
    w.hero.tool = Some(thing(900, Kind::Rod));
    let mut great = [0; 2];
    for n in 0..60 {
        w.hero.charm = (n >= 20).then(|| thing(901, Kind::Bait));
        w.talk = None;
        assert!(by_the_water(&mut w, at, Kind::Rod));
        let fish = land_one(&mut w);
        great[(n >= 20) as usize] += (fish.as_deref() == Some("Bell carp")) as u32;
        w.line = None;
    }
    assert_eq!(great, [0, 1]);
}

use rpg_core::laws::{MUST, Must, Nailed, WHO, Whoever, slips};

/// Drummer's Ditch with this law beside the player, and one enemy some steps east of them.
fn ruled(foe: Foe, who: Whoever, must: Must, gap: f32) -> World {
    let mut w = World::new(4);
    go_to(&mut w, "kingsrest-twain");
    w.foes.truncate(1);
    let at = (0..400)
        .map(|i| w.land().mid + V2::from_angle(i as f32 * 2.4) * (i as f32).sqrt())
        .find(|p| {
            (-4..8)
                .all(|k| keep_out(*p + v2(k as f32, 0.0), 1.2).dist(*p + v2(k as f32, 0.0)) < 0.01)
        })
        .expect("open ground");
    w.body.at = at;
    w.foes[0] = Enemy::new(1, foe, at + v2(gap, 0.0), 1.0);
    w.foes[0].mood = Mood::Chase;
    w.foes[0].facing = v2(-1.0, 0.0);
    w.body.facing = v2(1.0, 0.0);
    w.heard.nailed = vec![Nailed { place: w.land().id.clone(), at, who, must }];
    w
}

#[test]
fn a_law_needs_two_slips_a_nail_and_something_to_hang_on() {
    let mut w = World::new(4);
    for (slip, place, at) in slips() {
        go_to(&mut w, place);
        w.foes.clear();
        w.body.at = *at;
        assert_eq!(w.nearby(), Some("Take the slip of paper"), "{slip:?} in {place}");
        w.step(Input { interact: true, ..WALK });
        assert!(w.heard.slips.contains(slip));
    }
    assert_eq!(w.heard.slips.len(), 16);
    go_to(&mut w, "twain");
    let law = Some((Whoever::Runs, Must::Sit));
    w.command(Command::Law { law });
    // In the open there is nothing to hammer it to.
    w.body.at = w.land().camp + v2(3.0, 0.0);
    let tree = w.land().boxes[0].at;
    let side = (0..64).map(|i| V2::from_angle(i as f32 * 0.1));
    let (at, way) = side
        .flat_map(|d| (0..60).map(move |k| (tree + d * (0.25 * k as f32), d * -1.0)))
        .find(|(p, _)| keep_out(*p, 0.5).dist(*p) < 0.01)
        .unwrap();
    w.body.at = at;
    for i in 0..100 {
        w.step(Input { attack: i < 60, aim: Some(way), ..WALK });
    }
    assert!(w.hero.law.is_none() && w.laws().count() == 1, "{:?}", w.heard.nailed);
    // Another one takes the only nail.
    w.command(Command::Law { law: Some((Whoever::Tallest, Must::Jump)) });
    for i in 0..100 {
        w.step(Input { attack: i < 60, aim: Some(way), ..WALK });
    }
    assert_eq!(w.laws().map(|l| l.must).collect::<Vec<_>>(), [Must::Jump]);
    let mut w = World::from_save(w.save());
    assert_eq!(w.laws().count(), 1);
    w.body.at = at;
    for i in 0..30 {
        w.step(Input { attack: i == 0, aim: Some(way), ..WALK });
    }
    assert_eq!(w.laws().count(), 0);
}

#[test]
fn everybody_obeys_and_so_does_whoever_wrote_it() {
    // A boar that runs sits down in the middle of its charge.
    let mut w = ruled(Foe::Boar, Whoever::Runs, Must::Sit, 4.0);
    let health = w.body.health;
    let sat = (0..240).any(|_| {
        w.step(Input::default());
        matches!(w.foes[0].mood, Mood::Staggered { .. })
    });
    assert!(sat && w.body.health == health);
    // And so does the player.
    let mut w = ruled(Foe::Boar, Whoever::Runs, Must::Sit, 30.0);
    for _ in 0..5 {
        w.step(Input { mv: v2(0.0, 1.0), sprint: true, ..WALK });
    }
    assert!(matches!(w.body.act, Act::Hurt { .. }));
    // Elsewhere paper is only paper.
    let mut w = ruled(Foe::Boar, Whoever::Runs, Must::Sit, 30.0);
    w.heard.nailed[0].place = "noonstead".into();
    w.step(Input { mv: v2(0.0, 1.0), sprint: true, ..WALK });
    assert!(matches!(w.body.act, Act::Free));
}

#[test]
fn every_law_does_what_it_says() {
    for who in WHO {
        for must in MUST {
            for foe in [Foe::Boar, Foe::Mauler, Foe::Crow, Foe::Even] {
                let mut w = ruled(foe, who, must, 3.0);
                let mut obeyed = 0;
                for i in 0..60 * 12 {
                    let mv = v2(((i / 60) as f32).cos(), ((i / 60) as f32).sin());
                    w.body.health = 100.0;
                    w.step(Input { mv, attack: i % 90 < 3, sprint: i % 300 < 90, ..WALK });
                    assert!(w.body.at.x.is_finite());
                    obeyed +=
                        w.events.drain(..).filter(|e| matches!(e, Event::Obeyed { .. })).count();
                }
                assert!(obeyed < 30, "{who:?} {must:?} {foe:?}: {obeyed}");
                if who != Whoever::OutOfLine && foe == Foe::Mauler && who != Whoever::OnTheLeft {
                    assert!(obeyed > 0, "{who:?} {must:?} {foe:?}");
                }
            }
        }
    }
}

#[test]
fn a_blow_for_the_tallest_is_a_blow_for_the_next_one() {
    let mut w = ruled(Foe::Mauler, Whoever::Tallest, Must::Copy, 1.6);
    let at = w.foes[0].at + v2(2.5, 0.0);
    let mut small = Enemy::new(2, Foe::Crow, at, 1.0);
    small.mood = Mood::Chase;
    w.foes.push(small);
    let before = w.foes[1].health;
    w.step(WALK);
    w.step(Input { attack: true, aim: Some(v2(1.0, 0.0)), ..WALK });
    for _ in 0..20 {
        w.step(WALK);
    }
    assert!(w.foes.len() < 2 || w.foes[1].health < before);
}

#[test]
fn a_jump_clears_what_runs_along_the_ground_and_nothing_else() {
    let mut w = World::new(5);
    w.foes.clear();
    w.step(Input { jump: true, ..WALK });
    let mut high: f32 = 0.0;
    let mut steps = 1;
    while w.body.air > 0.0 {
        w.step(Input::default());
        high = high.max(w.body.high());
        steps += 1;
    }
    assert!((1.2..1.3).contains(&high) && (30..45).contains(&steps), "{high} {steps}");
    assert!(w.events.contains(&Event::Jumped) && w.events.contains(&Event::Landed));
    // Nobody jumps twice without coming down.
    w.step(Input { jump: true, ..WALK });
    let before = w.body.air;
    w.step(Input { jump: true, ..WALK });
    assert!(w.body.air > before);
}

#[test]
fn a_jump_in_time_lets_a_blow_on_the_ground_pass() {
    let after = |jumps: bool| {
        let mut w = field(Foe::Mauler, 1);
        for _ in 0..600 {
            let lands = matches!(w.foes[0].mood, Mood::Windup { shape: Shape::Slam, t }
                if t > w.foes[0].windup(Shape::Slam) - 0.25);
            let air = w.body.air;
            w.step(Input { jump: jumps && lands, ..WALK });
            if lands && !jumps || air > 0.0 && w.body.air == 0.0 {
                (0..20).for_each(|_| w.step(WALK));
                break;
            }
        }
        w.hero.max_health() - w.body.health
    };
    assert!(after(false) > 1.0, "nobody was hit");
    assert_eq!(after(true), 0.0);
}

/// Seconds until somebody who only stands there falls.
fn stands_for(foe: Foe, n: usize, level: u32) -> f32 {
    let mut w = field(foe, n);
    w.hero.level = level;
    if level > 1 {
        let mut worn = Item::make(77, Kind::Armor, Rarity::Uncommon, level, &mut Rng::new(1));
        worn.power = 10;
        w.hero.armor = Some(worn);
    }
    w.body.health = w.hero.max_health();
    for (k, f) in w.foes.iter_mut().enumerate() {
        let (s, c) = (k as f32 * 0.45).sin_cos();
        f.at = w.body.at + v2(c, s) * 4.0;
        f.mood = Mood::Chase;
    }
    let falls = |_: &i32| {
        w.step(WALK);
        w.body.spirit
    };
    (0..60 * 60).find(falls).map_or(60.0, |t| t as f32 / 60.0)
}

#[test]
fn seven_enemies_bring_down_whoever_stands_still_within_five_seconds() {
    for foe in [Foe::Boar, Foe::Crow, Foe::Spitter, Foe::Flourling, Foe::Even] {
        let times = [1, 3, 7].map(|n| [1, 12].map(|level| stands_for(foe, n, level)));
        println!("{foe:?}: {times:?}");
        assert!(times[2].iter().all(|t| *t < 5.0), "{foe:?}: {times:?}");
    }
}

#[test]
fn whoever_falls_on_a_road_wakes_at_the_gate_and_needs_the_healer() {
    for side in [0, 1] {
        let mut w = World::new(1);
        w.command(Command::KnowAll);
        go_to(&mut w, "ashmere-noonstead");
        let road = w.land();
        w.side = side;
        // Nearly through.
        w.body.at = road.exits[1 - side].come;
        w.foes = vec![Enemy::new(900, Foe::Boar, w.body.at + v2(1.0, 0.0), 1.0)];
        w.body.health = 0.5;
        w.foes[0].mood = Mood::Chase;
        for _ in 0..60 * 20 {
            w.step(WALK);
        }
        let town = Land::named(&road.exits[side].to).unwrap();
        assert!(w.events.contains(&Event::Fell));
        assert!(w.events.contains(&Event::Leave { place: town.index() }));
        // Closing the game now changes nothing.
        let text = serde_json::to_string(&w.save()).unwrap();
        let again = World::from_save(serde_json::from_str(&text).unwrap());
        w.command(Command::Arrive);
        for mut w in [w, again] {
            assert!(w.body.spirit && w.land().id == town.id && !w.over());
            let gate = town.exits.iter().position(|e| e.to == road.id).unwrap();
            assert!(w.body.at.dist(town.exits[gate].come) < 1.0);
            // Neither a gate nor the fire helps, only the healer.
            for exit in 0..town.exits.len() {
                assert_eq!(walk_out(&mut w, exit), None);
            }
            assert!(w.notice.is_some_and(|n| n.contains("healer")));
            w.body.at = town.camp + v2(1.0, 0.0);
            w.step(WALK);
            assert!(!w.by_the_fire());
            w.body.at = town.healers[0] + v2(1.0, 0.0);
            for _ in 0..8 {
                w.step(Input { interact: true, ..WALK });
                w.step(WALK);
            }
            assert!(!w.body.spirit && w.body.health > 0.0);
        }
    }
}

#[test]
fn a_full_bag_is_said_beside_loot() {
    let mut w = World::new(1);
    let at = w.body.at;
    w.drops = vec![rpg_core::world::Drop {
        id: 1,
        at,
        loot: rpg_core::world::Loot::Item(w.hero.weapon.clone()),
    }];
    w.hero.bag = vec![w.hero.weapon.clone(); 24];
    w.step(WALK);
    assert!(w.drops.len() == 1 && w.notice.is_some_and(|n| n.contains("full")));
    w.hero.bag.pop();
    w.step(WALK);
    assert!(w.drops.is_empty());
}
