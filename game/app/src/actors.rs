//! Everything that moves: the player, enemies, shots, loot and effects.

use crate::Game;
use crate::brushwork;
use crate::dress;
use crate::face;
use crate::fishing;
use crate::hunter;
use crate::look::{BlobMaterial, Look, Paint};
use crate::look::{Plain, Put};
use crate::props;
use crate::ripples::Wake;
use crate::stage::{Stands, ground};
use crate::tower;
use bevy::light::{NotShadowCaster, NotShadowReceiver};
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::platform::collections::{HashMap, HashSet};
use bevy::prelude::*;
use rpg_core::Event;
use rpg_core::abilities::{CAST_TIME, LEAP_TIME, MEND, SPIN, SPIN_REACH, SPIN_TIME, WARD};
use rpg_core::combat::{Shape, Zone, moves, strength};
use rpg_core::enemy::{Enemy, Foe, Gift, LEADER_SIZE, Mood};
use rpg_core::fish::Sign;
use rpg_core::hunter::Habit;
use rpg_core::items::{FIRST, Kind};
use rpg_core::land::Prop;
use rpg_core::math::V2;
use rpg_core::player::Act;
use rpg_core::thirds::RING;
use rpg_core::who::Who;
use rpg_core::world::{BODY, DROWN};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub struct ActorsPlugin;

impl Plugin for ActorsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Cast>().add_systems(Startup, prepare).add_systems(
            Update,
            (
                draw_player,
                draw_echoes,
                draw_foes,
                draw_shots,
                (crate::loot::draw, draw_chests),
                settle,
                draw_healers,
                draw_people,
                draw_glints,
                draw_ground,
                veil,
                start_effects,
                run_effects,
            ),
        );
    }
}

/// Shapes and see-through colours shared by everything here.
#[derive(Resource)]
pub struct Kit {
    ball: Handle<Mesh>,
    /// Eyes and other small things stay whole, so faces can be read.
    dot: Handle<Mesh>,
    mark: Handle<Mesh>,
    pill: Handle<Mesh>,
    cone: Handle<Mesh>,
    slab: Handle<Mesh>,
    /// The same two for what was made by hand, with clean edges.
    beam: Handle<Mesh>,
    pot: Handle<Mesh>,
    /// A smooth thin thing, such as the handle of a broom.
    stick: Handle<Mesh>,
    head: Handle<Mesh>,
    /// The part of a head a face is painted on.
    front: Handle<Mesh>,
    locks: Handle<Mesh>,
    /// The faces of everybody one can play.
    pub faces: HashMap<&'static str, Handle<Plain>>,
    disc: Handle<Mesh>,
    pub ring: Handle<Mesh>,
    fan: Handle<Mesh>,
    strip: Handle<Mesh>,
    warn_soft: Handle<Plain>,
    /// Takes its colours from the mesh.
    fade: Handle<Plain>,
    /// A round attack one metre wide, for blasts and bolts.
    blast: Handle<Mesh>,
    zones: HashMap<(Foe, Shape, bool), [Handle<Mesh>; 2]>,
    glow: Handle<Plain>,
    bar_back: Handle<Plain>,
    bar_fill: Handle<Plain>,
    /// The light over loot, by rarity.
    pub gleam: [Handle<Plain>; 5],
    paint: HashMap<&'static str, Handle<BlobMaterial>>,
}

const FOES: [Foe; 19] = [
    Foe::Boar,
    Foe::Spitter,
    Foe::Mauler,
    Foe::Warden,
    Foe::Crow,
    Foe::Listener,
    Foe::Nodder,
    Foe::Even,
    Foe::Flourling,
    Foe::Bees,
    Foe::Giftbearer,
    Foe::Notekeeper,
    Foe::Stook,
    Foe::Shock,
    Foe::Sheaf,
    Foe::Nadir,
    Foe::LongShadow,
    Foe::Later,
    Foe::ThereThere,
];

#[derive(Clone)]
struct Rig {
    root: Entity,
    /// Turns with the facing and squashes with the action.
    body: Entity,
    /// Whatever swings: a weapon, a jaw, an arm.
    arm: Entity,
    bar: Option<Entity>,
    /// For each of its attacks: the ground it covers, the filling, the outline.
    warn: Vec<(Shape, [Entity; 3])>,
}

#[derive(Resource, Default)]
pub struct Cast {
    player: Option<(Rig, Figure)>,
    foes: HashMap<u32, Rig>,
    shots: HashMap<u32, Entity>,
    pub loot: HashMap<u32, Entity>,
    echoes: Vec<(Shape, Entity)>,
    ward: Option<Entity>,
    chests: Vec<(Entity, Entity)>,
    /// Where one stands, the body that turns, and the light only spirits see.
    healers: Vec<(Entity, Entity, Entity)>,
    /// Where somebody stands, and the body that turns.
    people: Vec<(Entity, Entity)>,
    others: Vec<Entity>,
    /// Glints over what a quest wants looked at, and where they are.
    glints: Vec<(V2, [Entity; 2])>,
    /// What quests are about: where it stands, whose it is, and whether its lamp burns.
    props: Vec<(Entity, &'static str, usize, bool)>,
    /// What third blows left on the ground.
    ground: HashMap<u32, Entity>,
    /// The number of the place all these stand in.
    place: Option<usize>,
}

/// Things a map would not know about: enemies, loot and chests.
#[derive(Component)]
pub struct Secret;

/// Enemy health bars, shown only on request.
#[derive(Component)]
struct Gauge;

#[derive(Component)]
struct Effect {
    age: f32,
    life: f32,
    from: Vec3,
    to: Vec3,
}

/// The ground an attack covers, painted as a gradient: hot in the middle, clear
/// at the edge, by the same curve that decides the damage. It runs along local
/// up, once for each turn in `spread`. `from` is where the paint begins, as a
/// share of the way from the middle to the edge.
fn gradient(zone: Zone, spread: &[f32], from: f32, colour: fn(f32) -> Color) -> Mesh {
    const RINGS: u32 = 14;
    const ROUND: u32 = 48;
    let (mut points, mut colours, mut faces) = (vec![], vec![], vec![]);
    for turn in spread {
        let first = points.len() as u32;
        for ring in 0..=RINGS {
            let off = from + (1.0 - from) * ring as f32 / RINGS as f32;
            for step in 0..ROUND {
                // Half a step on, so that the two round ends never share a point.
                let side = Vec2::from_angle((step as f32 + 0.5) * TAU / ROUND as f32);
                let end = Vec2::Y * if side.y > 0.0 { zone.long } else { 0.0 };
                let at = Vec2::from_angle(-turn).rotate(end + side * off * zone.reach);
                points.push(at.extend(0.0));
                colours.push(colour(off).to_linear().to_f32_array());
                if ring < RINGS {
                    let next = (step + 1) % ROUND;
                    let [a, b] = [first + ring * ROUND + step, first + ring * ROUND + next];
                    faces.extend([a, a + ROUND, b, b, a + ROUND, b + ROUND]);
                }
            }
        }
    }
    Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, vec![Vec3::Z; points.len()])
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colours)
        .with_inserted_indices(Indices::U32(faces))
}

/// Pale yellow in the middle, through orange, to a dark ember that is clear.
fn heat(off: f32) -> Color {
    let s = strength(off);
    let (ember, orange, pale) =
        (Vec3::new(0.6, 0.06, 0.12), Vec3::new(1.0, 0.42, 0.08), Vec3::new(1.0, 0.9, 0.5));
    let c = if s < 0.6 { ember.lerp(orange, s / 0.6) } else { orange.lerp(pale, (s - 0.6) / 0.4) };
    Color::srgba(c.x, c.y, c.z, s * 0.6)
}

fn prepare(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut plain: ResMut<Assets<Plain>>,
    mut images: ResMut<Assets<Image>>,
    (paint, shapes): (Res<Paint>, Res<crate::places::Shapes>),
) {
    let faces = dress::heroes().map(|(who, d)| (who, plain.put(face(&mut images, d)))).collect();
    let mut see_through = |c: Color| {
        plain.put(StandardMaterial {
            base_color: c,
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            cull_mode: None,
            ..default()
        })
    };
    let kit = Kit {
        ball: meshes.add(brushwork::limb()),
        dot: meshes.add(Sphere::new(1.0).mesh().uv(16, 10)),
        mark: meshes.add(brushwork::mark()),
        pill: meshes.add(brushwork::pole(
            Capsule3d::new(0.5, 1.0).mesh().longitudes(12).latitudes(6).build(),
        )),
        cone: meshes.add(brushwork::pole(Cone { radius: 0.5, height: 1.0 }.into())),
        slab: meshes.add(brushwork::slab()),
        beam: shapes.slab.clone(),
        pot: shapes.parts[9].clone(),
        stick: meshes.add(Cylinder::new(0.5, 2.0).mesh().resolution(10).build()),
        head: meshes.add(face::head()),
        front: meshes.add(face::front()),
        locks: meshes.add(brushwork::locks()),
        faces,
        disc: meshes.add(Circle::new(1.0)),
        ring: meshes.add(Annulus::new(0.93, 1.0)),
        fan: meshes.add(CircularSector::new(1.0, 1.0)),
        strip: meshes.add(Rectangle::new(1.0, 1.0)),
        warn_soft: see_through(Color::srgba(1.0, 0.45, 0.1, 0.38)),
        fade: see_through(Color::WHITE),
        blast: meshes.add(gradient(Zone { long: 0.0, reach: 1.0 }, &[0.0], 0.0, heat)),
        zones: FOES
            .into_iter()
            .flat_map(|foe| foe.stats().pattern.iter().map(move |&shape| (foe, shape, false)))
            // Any of them may lead a road, and then it knows more.
            .chain(FOES.into_iter().flat_map(|foe| {
                [Shape::Rush, Shape::Bolt, Shape::Slam].map(move |shape| (foe, shape, true))
            }))
            .map(|(foe, shape, leads)| {
                let spread = if shape == Shape::Bolt { foe.spread() } else { &[0.0] };
                let paint =
                    |from, colour| gradient(foe.zone_as(shape, leads), spread, from, colour);
                let line = paint(0.95, |_| Color::srgb(0.2, 0.0, 0.05));
                ((foe, shape, leads), [meshes.add(paint(0.0, heat)), meshes.add(line)])
            })
            .collect(),
        glow: see_through(Color::srgba(0.92, 0.98, 1.0, 0.6)),
        bar_back: see_through(Color::srgba(0.05, 0.05, 0.1, 0.75)),
        bar_fill: see_through(Color::srgb(1.0, 0.85, 0.35)),
        gleam: [
            see_through(Color::srgba(0.95, 0.95, 0.95, 0.5)),
            see_through(Color::srgba(0.35, 0.85, 0.5, 0.5)),
            see_through(Color::srgba(0.62, 0.86, 1.0, 0.5)),
            see_through(Color::srgba(0.78, 0.45, 1.0, 0.5)),
            see_through(Color::srgba(1.0, 0.62, 0.2, 0.5)),
        ],
        paint: paint.by_name.clone(),
    };
    commands.insert_resource(kit);
}

/// A face as a sheet of paint that takes the light of the place.
fn face(images: &mut Assets<Image>, d: &dress::Person) -> StandardMaterial {
    StandardMaterial {
        base_color_texture: Some(images.add(face::paint(d))),
        alpha_mode: AlphaMode::Blend,
        perceptual_roughness: 0.9,
        reflectance: 0.1,
        depth_bias: 1.0,
        ..default()
    }
}

/// Puts everybody and everything that waits in a place where it belongs.
fn settle(
    mut commands: Commands,
    kit: Res<Kit>,
    game: Res<Game>,
    mut cast: ResMut<Cast>,
    mut images: ResMut<Assets<Image>>,
    mut plain: ResMut<Assets<Plain>>,
) {
    let land = game.rules.land();
    if cast.place == Some(land.index()) {
        return;
    }
    cast.place = Some(land.index());
    let healers = std::mem::take(&mut cast.healers);
    let chests = std::mem::take(&mut cast.chests);
    let others = std::mem::take(&mut cast.others);
    let roots = chests.iter().map(|c| c.0).chain(healers.iter().map(|h| h.0)).chain(others);
    for root in roots.chain(cast.people.drain(..).map(|p| p.0)) {
        commands.entity(root).despawn();
    }
    for &(at, _, _) in &land.chests {
        let mut lid = Entity::PLACEHOLDER;
        let root = commands
            .spawn((Stands(at), Secret))
            .with_children(|p| {
                p.spawn(kit.part("beam", "wood", [0.0, 0.3, 0.0], [1.0, 0.6, 0.7]));
                p.spawn(kit.part("beam", "steel", [0.0, 0.45, 0.36], [0.2, 0.25, 0.08]));
                lid = p.spawn(kit.part("beam", "wood", [0.0, 0.68, 0.0], [1.08, 0.18, 0.78])).id();
            })
            .id();
        cast.chests.push((root, lid));
    }
    for &at in &land.healers {
        let healer = spawn_healer(&mut commands, &kit, at);
        cast.healers.push(healer);
    }
    for person in &land.people {
        let d = dress::townsperson(&land.id, &person.who);
        let paint = plain.put(face(&mut images, &d));
        let size = Transform::from_scale(Vec3::splat(dress::tall(&d, person.at.x)));
        let mut body = Entity::PLACEHOLDER;
        let mut root = commands.spawn(Stands(person.at));
        root.with_children(|p| {
            let child = (Transform::default(), Visibility::default());
            body = p
                .spawn(child)
                .with_children(|p| {
                    p.spawn((size, Visibility::default())).with_children(|p| {
                        dress::figure(p, &kit, &d, Some(&paint), false, false);
                    });
                })
                .id();
        });
        cast.people.push((root.id(), body));
    }
    // Those who stand here only for something one comes across, or to watch somebody practise.
    let quests = rpg_core::quest::QUESTS.iter().filter(|q| q.place == land.id);
    let cast_of = quests.flat_map(|q| q.cast.iter().map(move |c| (&q.town, c.clone())));
    let yard = game.rules.yard.is_some();
    let bench = V2 { x: land.camp.x + 0.4, y: land.camp.y - 2.6 };
    let bertil = yard.then(|| (&land.id, ("Bertil".to_string(), bench.x + 1.5, bench.y + 0.3)));
    if yard {
        let mut root = commands.spawn(Stands(bench));
        root.with_children(|p| props::stand(p, &kit, "yard", 0, false));
        cast.others.push(root.id());
    }
    for (town, c) in cast_of.chain(bertil) {
        let d = dress::townsperson(town, &c.0);
        let paint = plain.put(face(&mut images, &d));
        let size = Transform::from_scale(Vec3::splat(dress::tall(&d, c.1)));
        let mut root = commands.spawn(Stands(V2 { x: c.1, y: c.2 }));
        root.with_children(|p| {
            p.spawn((size, Visibility::default())).with_children(|p| {
                dress::figure(p, &kit, &d, Some(&paint), false, false);
            });
        });
        cast.others.push(root.id());
    }
    for &(_, at, _) in land.props.iter().filter(|p| p.0 == Prop::Scarecrow) {
        let arms = ("slab", "tan", [0.0, 1.7, 0.0], [1.7, 0.16, 0.16]);
        let mut root = commands.spawn(Stands(at));
        root.with_children(|p| {
            for (mesh, paint, at, scale) in SCARECROW.into_iter().chain([arms]) {
                p.spawn(kit.part(mesh, paint, at, scale));
            }
        });
        cast.others.push(root.id());
    }
}

/// People look south until the player comes near, and then at them.
fn draw_people(
    game: Res<Game>,
    time: Res<Time>,
    look: Res<Look>,
    cast: Res<Cast>,
    mut transforms: Query<&mut Transform>,
) {
    let t = time.elapsed_secs();
    let ease = 1.0 - (-5.0 * time.delta_secs()).exp();
    for (i, ((_, body), person)) in cast.people.iter().zip(&game.rules.land().people).enumerate() {
        let Ok(mut m) = transforms.get_mut(*body) else { continue };
        if !game.rules.there(i) {
            m.scale = Vec3::ZERO;
            continue;
        }
        if m.scale.x == 0.0 {
            m.scale = Vec3::ONE;
        }
        let to = game.rules.body.at - person.at;
        let facing = if to.len() < 5.0 { to } else { V2 { x: person.at.x.sin() * 0.7, y: 1.0 } };
        m.rotation = m.rotation.slerp(yaw(facing), ease);
        let down = game.rules.down(i);
        if down > 0.0 {
            m.rotation = yaw(facing) * Quat::from_rotation_x(-1.45 * down);
        }
        if !look.calm {
            m.scale.y = 1.0 + 0.015 * (t * 1.8 + person.at.x).sin();
        }
    }
}

/// A small light over whatever a quest wants looked at.
fn draw_glints(
    mut commands: Commands,
    kit: Res<Kit>,
    game: Res<Game>,
    time: Res<Time>,
    look: Res<Look>,
    mut cast: ResMut<Cast>,
    mut transforms: Query<&mut Transform>,
) {
    let spots = game.rules.spots();
    // A lamp burns from the moment it was lit, so it is built anew.
    let old = std::mem::take(&mut cast.props);
    for (id, i, at) in rpg_core::quest::things(game.rules.land()) {
        let lit = game.rules.looks(id) > i;
        let same = old.iter().find(|p| (p.1, p.2, p.3) == (id, i, lit));
        let root = same.map_or_else(
            || {
                let mut root = commands.spawn(Stands(at));
                root.with_children(|p| props::stand(p, &kit, id, i, lit));
                root.id()
            },
            |p| p.0,
        );
        cast.props.push((root, id, i, lit));
    }
    for (gone, ..) in old.into_iter().filter(|o| !cast.props.iter().any(|p| p.0 == o.0)) {
        commands.entity(gone).despawn();
    }
    cast.glints.retain(|(at, [root, _])| {
        let keep = spots.contains(at);
        if !keep {
            commands.entity(*root).despawn();
        }
        keep
    });
    for at in spots {
        if let Some((_, [_, e])) = cast.glints.iter().find(|g| g.0 == at) {
            let Ok(mut m) = transforms.get_mut(*e) else { continue };
            let t = if look.calm { 0.0 } else { time.elapsed_secs() };
            m.scale = Vec3::splat(1.0 + 0.18 * (t * 2.6).sin());
            m.rotation = Quat::from_rotation_y(t * 0.8);
            continue;
        }
        let mut light = Entity::PLACEHOLDER;
        let mut root = commands.spawn(Stands(at));
        root.with_children(|p| {
            light = p
                .spawn((Transform::from_xyz(0.0, 1.6, 0.0), Visibility::default()))
                .with_children(|p| {
                    for (i, big) in [0.13, 0.09, 0.06].into_iter().enumerate() {
                        let (s, c) = (i as f32 * 2.1).sin_cos();
                        let at = [s * 0.16, 0.22 * i as f32, c * 0.16];
                        p.spawn((kit.part("dot", "wave", at, [big; 3]), NotShadowCaster));
                    }
                })
                .id();
        });
        cast.glints.push((at, [root.id(), light]));
    }
}

type Part = (Mesh3d, MeshMaterial3d<BlobMaterial>, Transform);

impl Kit {
    pub fn mesh(&self, name: &str) -> Handle<Mesh> {
        let mesh = match name {
            "ball" => &self.ball,
            "beam" => &self.beam,
            "pot" => &self.pot,
            "dot" => &self.dot,
            "mark" => &self.mark,
            "pill" => &self.pill,
            "cone" => &self.cone,
            "stick" => &self.stick,
            "head" => &self.head,
            "locks" => &self.locks,
            _ => &self.slab,
        };
        mesh.clone()
    }

    pub fn paint(&self, name: &str) -> Handle<BlobMaterial> {
        self.paint[name].clone()
    }

    pub fn part(&self, mesh: &str, paint: &str, at: [f32; 3], scale: [f32; 3]) -> Part {
        (
            Mesh3d(self.mesh(mesh)),
            MeshMaterial3d(self.paint[paint].clone()),
            Transform::from_translation(at.into()).with_scale(scale.into()),
        )
    }

    /// A painted face, to be put where a head is.
    pub fn face(&self, paint: &Handle<Plain>) -> impl Bundle + use<> {
        (Mesh3d(self.front.clone()), MeshMaterial3d(paint.clone()), NotShadowCaster)
    }

    fn flat(&self, mesh: &Handle<Mesh>, material: &Handle<Plain>) -> impl Bundle {
        (Mesh3d(mesh.clone()), MeshMaterial3d(material.clone()), NotShadowCaster, NotShadowReceiver)
    }
}

pub fn turned(mut part: Part, q: Quat) -> Part {
    part.2.rotation = q;
    part
}

/// Lays a flat shape on the ground. Its local up points along `angle`.
fn on_ground(at: V2, height: f32, angle: f32, scale: Vec2) -> Transform {
    Transform::from_translation(ground(at) + Vec3::Y * height)
        .with_rotation(
            Quat::from_rotation_y(-angle - FRAC_PI_2) * Quat::from_rotation_x(-FRAC_PI_2),
        )
        .with_scale(scale.extend(1.0))
}

/// Models look along +Z.
pub fn yaw(facing: V2) -> Quat {
    Quat::from_rotation_y(facing.x.atan2(facing.y))
}

// ---- player -----------------------------------------------------------------

/// Who it is, what they hold, whether it is still what they set out with, whether they
/// have fallen, whether they wear a borrowed hat, and whether it is dark here. Then what they
/// fish with, what of that they wear, and whether there is a fish in the basket. Any change
/// builds the figure anew.
type Figure = (Who, Kind, bool, bool, bool, bool, (Option<Kind>, Option<Kind>, bool));

fn spawn_player(commands: &mut Commands, kit: &Kit, figure: Figure, at: V2) -> Rig {
    let (who, weapon, own, spirit, lent, dark, (tool, gear, full)) = figure;
    let (tool, gear) = (tool.filter(|_| !spirit), gear.filter(|_| !spirit));
    let mut body = Entity::PLACEHOLDER;
    let mut arm = Entity::PLACEHOLDER;
    let root = commands
        .spawn(Stands(at))
        .with_children(|p| {
            body = p
                .spawn((Transform::default(), Visibility::default()))
                .with_children(|p| {
                    dress::clothes(p, kit, who, spirit, lent);
                    if dark && !spirit {
                        dress::torch(p, kit);
                    } else if !spirit && tool.is_none() {
                        match (who, weapon) {
                            (_, Kind::Pot) => dress::shield(p, kit, "steel", "dark"),
                            (Who::Fighter, Kind::Blade) => dress::shield(p, kit, "wood", "steel"),
                            (_, Kind::Blade) if !own => dress::shield(p, kit, "wood", "steel"),
                            _ => {}
                        }
                    }
                    if let Some(gear) = gear {
                        fishing::worn(p, kit, gear, full);
                    }
                    if tool.is_some() {
                        // The weapon hangs on the back meanwhile.
                        let back = Transform::from_xyz(0.3, 1.5, -0.34)
                            .with_rotation(
                                Quat::from_rotation_z(-0.5) * Quat::from_rotation_x(FRAC_PI_2),
                            )
                            .with_scale(Vec3::splat(0.62));
                        p.spawn((back, Visibility::default())).with_children(|p| {
                            if !(own && dress::tool_of(p, kit, who)) {
                                weapon_parts(p, kit, weapon, Some(who));
                            }
                        });
                    }
                    arm = p
                        .spawn((Transform::from_xyz(0.36, 0.85, 0.1), Visibility::default()))
                        .with_children(|p| {
                            if let Some(tool) = tool {
                                fishing::tool(p, kit, tool);
                                let hand = [0.0, 0.0, 0.05];
                                p.spawn(kit.part("dot", dress::hand(who), hand, [0.07; 3]));
                            } else if !spirit && !(own && dress::tool(p, kit, who)) {
                                weapon_parts(p, kit, weapon, Some(who));
                                p.spawn(kit.part(
                                    "dot",
                                    dress::hand(who),
                                    [0.0, 0.0, 0.1],
                                    [0.07; 3],
                                ));
                            }
                        })
                        .id();
                })
                .id();
        })
        .id();
    Rig { root, body, arm, bar: None, warn: vec![] }
}

/// Without `who`, it lies somewhere and no hand holds it.
pub fn weapon_parts(p: &mut ChildSpawnerCommands, kit: &Kit, weapon: Kind, who: Option<Who>) {
    // Whoever began with such a weapon carries the finest one. All others look like it.
    let like = match weapon {
        Kind::Staff => Some(Who::Helper),
        Kind::Chain => Some(Who::Linkbearer),
        Kind::Hammer => Some(Who::Reckoner),
        Kind::Smith => Some(Who::Smith),
        Kind::Pot => Some(Who::Hearthkeeper),
        Kind::Bell => Some(Who::Bellringer),
        Kind::Masks => Some(Who::Storyteller),
        _ => None,
    };
    if like.is_some_and(|w| dress::tool_of(p, kit, w)) {
        return;
    }
    let ahead = Quat::from_rotation_x(FRAC_PI_2);
    let pole = |p: &mut ChildSpawnerCommands, from: f32, to: f32| {
        let at = [0.0, 0.0, (from + to) / 2.0];
        p.spawn(turned(kit.part("pill", "wood", at, [0.09, (to - from) / 2.0, 0.09]), ahead));
    };
    match weapon {
        Kind::Spear => {
            pole(p, -0.9, 1.9);
            p.spawn(kit.part("slab", "dark", [0.0, 0.0, 1.85], [0.13, 0.13, 0.14]));
            let tip = kit.part("cone", "steel", [0.0, 0.0, 2.15], [0.22, 0.6, 0.08]);
            p.spawn(turned(tip, ahead));
        }
        Kind::Scythe => {
            pole(p, -0.7, 1.6);
            p.spawn(kit.part("slab", "wood", [0.0, 0.14, 0.35], [0.06, 0.24, 0.06]));
            // The blade bends back towards the one who mows.
            for (i, (x, z, a, w)) in
                [(0.28, 1.6, 0.1, 0.16), (0.68, 1.5, 0.42, 0.13), (1.0, 1.28, 0.8, 0.08)]
                    .into_iter()
                    .enumerate()
            {
                let long = 0.5 - 0.05 * i as f32;
                let part = kit.part("slab", "steel", [x, 0.0, z], [long, 0.04, w]);
                p.spawn(turned(part, Quat::from_rotation_y(a)));
            }
        }
        Kind::Knives => {
            // One in each hand.
            for x in [0.0, -0.72] {
                p.spawn(kit.part("slab", "wood", [x, 0.0, 0.08], [0.07, 0.07, 0.2]));
                p.spawn(kit.part("slab", "dark", [x, 0.0, 0.19], [0.18, 0.08, 0.05]));
                let blade = kit.part("cone", "steel", [x, 0.0, 0.46], [0.15, 0.52, 0.05]);
                p.spawn(turned(blade, ahead));
            }
            if let Some(who) = who {
                p.spawn(kit.part("dot", dress::hand(who), [-0.72, 0.0, 0.1], [0.07; 3]));
            }
        }
        Kind::Sling => {
            for x in [-0.06, 0.06] {
                let strap = kit.part("slab", "wood", [x, 0.0, 0.42], [0.025, 0.03, 0.7]);
                p.spawn(turned(strap, Quat::from_rotation_y(x)));
            }
            p.spawn(kit.part("ball", "wood", [0.0, -0.03, 0.8], [0.17, 0.07, 0.15]));
            p.spawn(kit.part("ball", "steel", [0.0, 0.04, 0.8], [0.1, 0.1, 0.1]));
        }
        Kind::Greatsword => {
            p.spawn(kit.part("slab", "wood", [0.0, 0.0, 0.1], [0.08, 0.08, 0.5]));
            p.spawn(kit.part("slab", "dark", [0.0, 0.0, 0.38], [0.5, 0.12, 0.1]));
            p.spawn(kit.part("slab", "steel", [0.0, 0.0, 1.25], [0.34, 0.07, 1.7]));
            p.spawn(turned(
                kit.part("cone", "steel", [0.0, 0.0, 2.25], [0.34, 0.35, 0.07]),
                Quat::from_rotation_x(FRAC_PI_2),
            ));
        }
        Kind::Bow => {
            for s in [-1.0, 1.0] {
                p.spawn(turned(
                    kit.part("pill", "wood", [0.0, 0.3 * s, 0.3], [0.09, 0.32, 0.09]),
                    Quat::from_rotation_x(-0.45 * s),
                ));
            }
            p.spawn(kit.part("slab", "bone", [0.0, 0.0, 0.17], [0.02, 1.0, 0.02]));
        }
        _ => {
            p.spawn(kit.part("slab", "wood", [0.0, 0.0, 0.1], [0.07, 0.07, 0.25]));
            p.spawn(kit.part("slab", "dark", [0.0, 0.0, 0.24], [0.3, 0.09, 0.07]));
            p.spawn(kit.part("slab", "steel", [0.0, 0.0, 0.72], [0.15, 0.05, 0.9]));
        }
    }
}

fn draw_player(
    mut commands: Commands,
    kit: Res<Kit>,
    game: Res<Game>,
    time: Res<Time>,
    look: Res<Look>,
    mut cast: ResMut<Cast>,
    mut stands: Query<&mut Stands>,
    mut transforms: Query<&mut Transform, Without<Wake>>,
    mut rings: Query<(&mut Transform, &mut Visibility), With<Wake>>,
) {
    let (hero, b) = (&game.rules.hero, &game.rules.body);
    let kind = hero.weapon.kind;
    let figure = (
        hero.who,
        kind,
        hero.weapon.id == FIRST,
        b.spirit,
        game.rules.borrowed_hat(),
        game.rules.land().dark(),
        (
            hero.tool.as_ref().map(|t| t.kind),
            hero.charm.as_ref().map(|c| c.kind).filter(|k| k.fishes()),
            !hero.catch.is_empty(),
        ),
    );
    if cast.player.as_ref().is_none_or(|p| p.1 != figure) {
        if let Some((old, _)) = cast.player.take() {
            commands.entity(old.root).despawn();
        }
        cast.player = Some((spawn_player(&mut commands, &kit, figure, b.at), figure));
        return;
    }
    let Some((rig, _)) = &cast.player else { return };
    if let Ok(mut s) = stands.get_mut(rig.root) {
        s.0 = b.at;
    }
    let t = time.elapsed_secs();
    let full = moves(kind);
    let step = if b.moving > 0.1 { (t * 11.0).sin() } else { 0.0 };
    let mut lean = Quat::from_rotation_z(step * 0.07);
    let mut squash = Vec3::ONE;
    let mut lift = step.abs() * 0.1;
    // The arm: `turn` swings it round the body, `raise` lifts the weapon.
    let (mut turn, mut raise) = (0.9, 0.35);
    match b.act {
        Act::Light { t, blow, .. } => {
            let k = (t / full.light_time).min(1.0);
            let sweep = 1.0 - (1.0 - k).powi(3);
            if full.ranged {
                (turn, raise) = (0.0, 0.0);
            } else {
                // There, back again, and then all the way round.
                turn = if blow == 1 { 3.0 * sweep - 1.5 } else { 1.5 - 3.0 * sweep };
                raise = 0.0;
                lean = Quat::from_rotation_x(0.16 * (PI * k).sin());
                if blow == 2 {
                    lean = Quat::from_rotation_y(-TAU * sweep);
                    lift = 0.22 * (PI * k).sin();
                }
            }
        }
        Act::Charging { t } => {
            let k = (t / hero.moves().charge_time).min(1.0);
            (turn, raise) = if full.ranged { (0.0, 0.0) } else { (0.3, 0.8 + 1.5 * k) };
            squash = Vec3::new(1.0 + 0.1 * k, 1.0 - 0.16 * k, 1.0 + 0.1 * k);
            if k >= 1.0 {
                lift += 0.03 * (game.rules.body.stamina + t * 50.0).sin();
            }
        }
        Act::Heavy { t, .. } => {
            let k = (t / 0.14).min(1.0);
            (turn, raise) = if full.ranged { (0.0, 0.0) } else { (0.3 - 0.3 * k, 2.3 - 2.5 * k) };
            squash = Vec3::new(1.05, 0.95, 1.12);
        }
        Act::Dash { .. } | Act::Follow { .. } => {
            lean = Quat::from_rotation_x(0.45);
            squash = Vec3::new(0.88, 0.92, 1.25);
            (turn, raise) = (0.1, 0.1);
            lift = 0.05;
        }
        Act::Dodge { t, .. } => {
            // Behind a raised guard, low and leaning into it.
            let k = (PI * (t / rpg_core::combat::DODGE_TIME).min(1.0)).sin();
            lean = Quat::from_rotation_x(0.22 * k);
            squash = Vec3::new(1.06, 0.92, 1.0 + 0.1 * k);
            (turn, raise) = (1.1, 0.4);
        }
        Act::Guard { .. } => {
            (turn, raise) = (1.1, 0.4);
            squash = Vec3::new(1.06, 0.92, 1.0);
        }
        Act::Spin { t } => {
            lean = Quat::from_rotation_y(-TAU * (t / SPIN_TIME).min(1.0));
            (turn, raise) = (0.2, 0.0);
        }
        Act::Leap { t, .. } => {
            let k = (t / LEAP_TIME).min(1.0);
            lift = 2.2 * (PI * k).sin();
            lean = Quat::from_rotation_x(0.5 * k);
            (turn, raise) = (0.2, 2.4 - 2.6 * k * k);
        }
        Act::Cast { t } => {
            let k = (PI * (t / CAST_TIME).min(1.0)).sin();
            squash = Vec3::new(1.0 - 0.08 * k, 1.0 + 0.14 * k, 1.0 - 0.08 * k);
            (turn, raise) = (0.2, 0.4 + 1.8 * k);
        }
        Act::Hurt { .. } => lean = Quat::from_rotation_x(-0.35),
        Act::Free => {}
    }
    if let Some(tool) = hero.tool.as_ref().map(|t| t.kind) {
        // Over the shoulder, and out over the water once there is a line in it.
        (turn, raise) = match &game.rules.line {
            Some(l) => fishing::pose(&l.now, tool, b.facing),
            None if tool == Kind::Net => (0.5, -0.5),
            None => (0.15, 1.25),
        };
        if let Some(rpg_core::fish::Now::Pull { .. }) = game.rules.line.as_ref().map(|l| l.now) {
            lean = Quat::from_rotation_x(-0.22);
        }
    }
    if b.air > 0.0 {
        lift += b.high();
        // Stretched on the way up, and the knees give on the way down.
        let up = 1.0 - 2.0 * b.air / rpg_core::combat::JUMP_TIME;
        squash *= Vec3::new(1.0 - 0.07 * up, 1.0 + 0.12 * up, 1.0 - 0.07 * up);
        if matches!(b.act, Act::Free) {
            raise += 0.5 * b.high();
        }
    }
    if b.bound.sits > 0.0 {
        // On the ground, whether they like it or not.
        (lean, squash, lift) = (Quat::from_rotation_x(-0.12), Vec3::new(1.1, 0.62, 1.1), 0.0);
    } else if b.bound.sorry && matches!(b.act, Act::Free) {
        lean *= Quat::from_rotation_x(0.35);
    }
    // No bar shows stamina: a tired body bends and pants instead.
    if b.stamina < 30.0 && matches!(b.act, Act::Free) && !b.spirit {
        lean *= Quat::from_rotation_x(0.3);
        if !look.calm {
            squash.y *= 1.0 + 0.06 * (t * 13.0).sin();
        }
    }
    if b.spirit {
        // Spirits do not walk; they drift.
        lean = Quat::from_rotation_x(b.moving * 0.03);
        lift = if look.calm { 0.3 } else { 0.3 + 0.08 * (t * 2.0).sin() };
    }
    // The ground is the water's surface, and the feet are under it.
    let land = game.rules.land();
    let wade = if b.spirit { 0.0 } else { land.wade(b.at) };
    if wade > 0.0 {
        let down = 0.22 * (wade * 2.5).min(1.0) + 1.5 * (b.sunk / DROWN).powf(1.5);
        lift += land.high(b.at) - land.floor(b.at) - down;
        if b.sunk > 0.0 {
            lean *= Quat::from_rotation_z(0.25 * (t * 9.0).sin());
            (turn, raise) = (0.3, 2.4);
        }
    }
    if let Ok((mut at, mut seen)) = rings.single_mut() {
        seen.set_if_neq(if wade > 0.0 { Visibility::Visible } else { Visibility::Hidden });
        at.translation = Vec3::new(b.at.x, land.high(b.at) + 0.06, b.at.y);
    }
    if let Ok(mut m) = transforms.get_mut(rig.body) {
        let goal = yaw(b.facing);
        let centre = Vec3::Y * 0.75;
        // Large enough to find on the map.
        let squash = squash * (1.0 + 2.0 * crate::flatness(&look));
        // Roll around the middle of the body, not around the feet.
        let spin = goal * lean;
        *m = Transform {
            translation: centre - spin * (centre * squash) + Vec3::Y * lift,
            rotation: spin,
            scale: squash,
        };
    }
    if let Ok(mut m) = transforms.get_mut(rig.arm) {
        m.scale = Vec3::splat(if b.bound.empty > 0.0 { 0.01 } else { 1.0 });
        let goal = Quat::from_rotation_y(turn) * Quat::from_rotation_x(-raise);
        m.rotation = m.rotation.slerp(goal, 1.0 - (-40.0 * time.delta_secs()).exp());
        // Flow shows only on the character: the weapon grows with every step.
        let size = Vec3::splat(1.0 + 0.07 * b.flow as f32);
        m.scale = m.scale.lerp(size, 1.0 - (-12.0 * time.delta_secs()).exp());
    }
}

/// Stored echoes circle the player, each in the shape of its attack. They
/// grow while a parry has the next blow ready.
fn draw_echoes(
    mut commands: Commands,
    kit: Res<Kit>,
    game: Res<Game>,
    look: Res<Look>,
    time: Res<Time>,
    mut cast: ResMut<Cast>,
    mut transforms: Query<&mut Transform>,
) {
    let b = &game.rules.body;
    // A ward lies around the feet for as long as it holds.
    let ward = *cast.ward.get_or_insert_with(|| {
        commands.spawn((kit.flat(&kit.disc, &kit.glow), Transform::default(), Secret)).id()
    });
    if let Ok(mut m) = transforms.get_mut(ward) {
        let wide = 1.1 * (b.ward * 4.0).min(1.0);
        *m = on_ground(b.at, 0.1, 0.0, Vec2::splat(wide.max(0.001)));
    }
    if !cast.echoes.iter().map(|e| e.0).eq(b.echoes.iter().map(|e| e.shape)) {
        for (_, e) in cast.echoes.drain(..) {
            commands.entity(e).despawn();
        }
        for e in &b.echoes {
            let part = match e.shape {
                Shape::Rush => kit.part("cone", "wave", [0.0; 3], [0.0; 3]),
                Shape::Bolt => kit.part("ball", "seeker", [0.0; 3], [0.0; 3]),
                Shape::Slam => kit.part("slab", "bone", [0.0; 3], [0.0; 3]),
            };
            cast.echoes.push((e.shape, commands.spawn((part, NotShadowCaster, Secret)).id()));
        }
        return;
    }
    let turn = if look.calm { 0.0 } else { time.elapsed_secs() * 1.6 };
    let count = b.echoes.len().max(1) as f32;
    for (i, (stored, &(shape, e))) in b.echoes.iter().zip(&cast.echoes).enumerate() {
        let Ok(mut m) = transforms.get_mut(e) else { continue };
        let a = turn + TAU * i as f32 / count;
        // An echo shrinks away in its last seconds.
        let size = (stored.left / 3.0).clamp(0.25, 1.0) * if b.primed > 0.0 { 1.5 } else { 1.0 };
        let form = match shape {
            Shape::Rush => Vec3::new(0.3, 0.6, 0.3),
            Shape::Bolt => Vec3::splat(0.2),
            Shape::Slam => Vec3::new(0.5, 0.12, 0.5),
        };
        let tilt = if shape == Shape::Rush { FRAC_PI_2 } else { 0.0 };
        m.translation = ground(b.at) + Vec3::new(a.cos() * 0.95, 1.15, a.sin() * 0.95);
        m.rotation = Quat::from_rotation_y(-a) * Quat::from_rotation_x(tilt);
        m.scale = form * size;
    }
}

/// Hides what a map does not show, and bars nobody asked for.
fn veil(
    look: Res<Look>,
    mut secrets: Query<&mut Visibility, (With<Secret>, Without<Gauge>)>,
    mut gauges: Query<&mut Visibility, With<Gauge>>,
) {
    let when = |yes| if yes { Visibility::Inherited } else { Visibility::Hidden };
    for mut v in &mut secrets {
        v.set_if_neq(when(look.flat < 0.3));
    }
    for mut v in &mut gauges {
        v.set_if_neq(when(look.bars));
    }
}

// ---- healers -----------------------------------------------------------------

/// Every healer looks alike, so that nothing about them can be told by looking.
fn spawn_healer(commands: &mut Commands, kit: &Kit, at: V2) -> (Entity, Entity, Entity) {
    let mut body = Entity::PLACEHOLDER;
    let mut light = Entity::PLACEHOLDER;
    let mut root = commands.spawn(Stands(at));
    root.with_children(|p| {
        body = p
            .spawn((Transform::default(), Visibility::default()))
            .with_children(|p| {
                p.spawn(kit.part("cone", "robe", [0.0, 0.95, 0.0], [1.25, 1.9, 1.05]));
                // A full hem, so the robe also reads when it is folded flat.
                p.spawn(kit.part("ball", "robe", [0.0, 0.32, 0.0], [0.62, 0.34, 0.52]));
                p.spawn(kit.part("ball", "robe", [0.0, 1.85, -0.06], [0.42, 0.46, 0.42]));
                p.spawn(kit.part("ball", "skin", [0.0, 1.8, 0.2], [0.26, 0.29, 0.2]));
                for x in [-0.1, 0.1] {
                    p.spawn(kit.part("dot", "bone", [x, 1.84, 0.39], [0.075, 0.12, 0.04]));
                    p.spawn(kit.part("dot", "dark", [x, 1.84, 0.425], [0.035, 0.085, 0.025]));
                }
                for s in [-1.0, 1.0] {
                    p.spawn(turned(
                        kit.part("pill", "robe", [0.3 * s, 1.15, 0.24], [0.24, 0.34, 0.24]),
                        Quat::from_rotation_z(0.7 * s) * Quat::from_rotation_x(-0.7),
                    ));
                }
                p.spawn(kit.part("dot", "skin", [0.0, 1.0, 0.5], [0.14, 0.09, 0.09]));
            })
            .id();
        light = p
            .spawn((
                kit.flat(&kit.strip, &kit.glow),
                Transform::from_xyz(0.0, 5.0, -0.3).with_scale(Vec3::new(0.35, 10.0, 1.0)),
                Visibility::Hidden,
            ))
            .id();
    });
    (root.id(), body, light)
}

fn draw_healers(
    game: Res<Game>,
    time: Res<Time>,
    mut look: ResMut<Look>,
    cast: Res<Cast>,
    mut parts: Query<(&mut Transform, &mut Visibility)>,
    mut flinch: Local<[f32; 2]>,
) {
    let b = &game.rules.body;
    for e in &game.events {
        if let Event::HealerHurt { who, .. } = e {
            flinch[*who] = 1.0;
        }
    }
    let goal = b.spirit as u32 as f32;
    if look.pale != goal {
        let step = if look.calm { 1.0 } else { time.delta_secs() * 1.8 };
        look.pale += (goal - look.pale).clamp(-step, step);
    }
    let ease = 1.0 - (-6.0 * time.delta_secs()).exp();
    let land = game.rules.land();
    for (who, (&at, &(_, body, light))) in land.healers.iter().zip(&cast.healers).enumerate() {
        let lives = game.rules.unseen.lives(who);
        flinch[who] = (flinch[who] - time.delta_secs() * 3.0).max(0.0);
        if let Ok((mut m, mut v)) = parts.get_mut(body) {
            let known = look.flat < 0.3 || b.spirit;
            v.set_if_neq(if known { Visibility::Inherited } else { Visibility::Hidden });
            let near = at.dist(b.at) < 6.0;
            let face = if near { yaw((b.at - at).norm()) } else { Quat::IDENTITY };
            // The hurt stoop, and the dead lie where they stood.
            let (pose, up) = if lives {
                let stoop = 0.3 * game.rules.unseen.wounds[who];
                let sway = if look.calm { 0.0 } else { flinch[who] * (flinch[who] * 18.0).sin() };
                (face * Quat::from_rotation_x(stoop) * Quat::from_rotation_z(0.2 * sway), 0.0)
            } else {
                (Quat::from_rotation_z(-1.45), 0.45)
            };
            m.rotation = m.rotation.slerp(pose, ease);
            m.translation.y += (up - m.translation.y) * ease;
        }
        if let Ok((_, mut v)) = parts.get_mut(light) {
            v.set_if_neq(if b.spirit && lives {
                Visibility::Inherited
            } else {
                Visibility::Hidden
            });
        }
    }
}

// ---- enemies ----------------------------------------------------------------

fn spawn_foe(commands: &mut Commands, kit: &Kit, f: &Enemy, brings: &[Habit]) -> Rig {
    let mut body = Entity::PLACEHOLDER;
    let mut arm = Entity::PLACEHOLDER;
    let mut bar = Entity::PLACEHOLDER;
    let size = f.size();
    let scale = if f.leads() { LEADER_SIZE } else { 1.0 };
    let tall = scale
        * match f.foe {
            Foe::Boar => 1.5,
            Foe::Spitter => 1.9,
            Foe::Mauler => 2.5,
            Foe::Warden => 4.2,
            Foe::Crow => 2.1,
            Foe::Listener => 2.9,
            Foe::Nodder => 2.2,
            Foe::Even => 2.1,
            Foe::Flourling => 1.8,
            Foe::Cart => 1.7,
            Foe::Bees | Foe::Giftbearer => 2.2,
            Foe::Notekeeper => 2.6,
            Foe::Stook | Foe::Shock | Foe::Sheaf => 3.0,
            Foe::Nadir => 2.2,
            Foe::LongShadow => 2.4,
            Foe::Later | Foe::ThereThere => 2.2,
        };
    let root = commands
        .spawn((Stands(f.at), Secret))
        .with_children(|p| {
            let whole = (Transform::from_scale(Vec3::splat(scale)), Visibility::default());
            p.spawn(whole).with_children(|p| {
                body = p
                    .spawn((Transform::default(), Visibility::default()))
                    .with_children(|p| {
                        arm = match f.foe {
                            Foe::Boar => boar(p, kit, "boar", 1.0),
                            Foe::Spitter => spitter(p, kit),
                            Foe::Mauler => mauler(p, kit),
                            Foe::Warden => warden(p, kit),
                            Foe::Crow => crow(p, kit),
                            Foe::Listener => listener(p, kit),
                            Foe::Nodder => nodder(p, kit),
                            Foe::Even => even(p, kit),
                            Foe::Flourling => flourling(p, kit),
                            Foe::Cart => cart(p, kit),
                            Foe::Bees => bees(p, kit),
                            Foe::Giftbearer => giftbearer(p, kit),
                            Foe::Notekeeper => notekeeper(p, kit),
                            Foe::Stook => stook(p, kit, 1.0),
                            Foe::Shock => stook(p, kit, 0.64),
                            Foe::Sheaf => stook(p, kit, 0.36),
                            Foe::LongShadow => long_shadow(p, kit),
                            Foe::Later => tower::later(p, kit),
                            Foe::ThereThere => tower::there_there(p, kit),
                            Foe::Nadir => hunter::nadir(p, kit, brings),
                        };
                    })
                    .id();
            });
            // The health of the big ones is shown by the page.
            if f.foe != Foe::Warden && !f.foe.straw() {
                p.spawn((
                    Gauge,
                    kit.flat(&kit.strip, &kit.bar_back),
                    Transform::from_xyz(0.0, tall, 0.0).with_scale(Vec3::new(1.08, 0.16, 1.0)),
                ));
                bar = p
                    .spawn((
                        Gauge,
                        kit.flat(&kit.strip, &kit.bar_fill),
                        Transform::from_xyz(0.0, tall, 0.02),
                    ))
                    .id();
            }
        })
        .id();
    let mut hidden = |mesh, material| {
        commands.spawn((kit.flat(mesh, material), Transform::default(), Visibility::Hidden)).id()
    };
    let warn = [Shape::Rush, Shape::Bolt, Shape::Slam]
        .into_iter()
        .filter_map(|shape| {
            let [heat, line] = kit.zones.get(&(f.foe, shape, f.leads()))?;
            Some((shape, [heat, heat, line].map(|mesh| hidden(mesh, &kit.fade))))
        })
        .collect();
    let bar = (size < 1.4).then_some(bar);
    Rig { root, body, arm, bar, warn }
}

fn eyes(p: &mut ChildSpawnerCommands, kit: &Kit, y: f32, z: f32, gap: f32, r: f32) {
    for s in [-1.0, 1.0] {
        p.spawn(kit.part("dot", "bone", [gap * s, y, z], [r, r, r * 0.6]));
        p.spawn(kit.part("dot", "dark", [gap * s, y, z + r * 0.45], [r * 0.5, r * 0.6, r * 0.4]));
    }
}

fn boar(p: &mut ChildSpawnerCommands, kit: &Kit, paint: &str, k: f32) -> Entity {
    p.spawn(kit.part("ball", paint, [0.0, 0.6 * k, -0.1], [0.5 * k, 0.48 * k, 0.72 * k]));
    p.spawn(kit.part("ball", "dark", [0.0, 0.95 * k, -0.2 * k], [0.14 * k, 0.24 * k, 0.55 * k]));
    for (x, z) in [(-0.28, 0.25), (0.28, 0.25), (-0.28, -0.45), (0.28, -0.45)] {
        p.spawn(kit.part("pill", "dark", [x * k, 0.18 * k, z * k], [0.18 * k; 3]));
    }
    p.spawn((Transform::from_xyz(0.0, 0.62 * k, 0.5 * k), Visibility::default()))
        .with_children(|p| {
            p.spawn(kit.part("ball", paint, [0.0, 0.0, 0.1 * k], [0.34 * k; 3]));
            p.spawn(kit.part(
                "ball",
                "skin",
                [0.0, -0.08 * k, 0.42 * k],
                [0.17 * k, 0.14 * k, 0.1 * k],
            ));
            eyes(p, kit, 0.12 * k, 0.36 * k, 0.15 * k, 0.07 * k);
            for s in [-1.0, 1.0] {
                p.spawn(turned(
                    kit.part(
                        "cone",
                        "bone",
                        [0.24 * k * s, -0.02, 0.45 * k],
                        [0.12 * k, 0.32 * k, 0.12 * k],
                    ),
                    Quat::from_rotation_x(0.5) * Quat::from_rotation_z(-0.35 * s),
                ));
            }
        })
        .id()
}

fn spitter(p: &mut ChildSpawnerCommands, kit: &Kit) -> Entity {
    p.spawn(kit.part("pill", "spitter", [0.0, 0.45, 0.0], [0.28, 0.45, 0.28]));
    for i in 0..5 {
        let a = TAU * i as f32 / 5.0;
        p.spawn(turned(
            kit.part("ball", "spitter", [a.sin() * 0.36, 0.1, a.cos() * 0.36], [0.14, 0.07, 0.3]),
            Quat::from_rotation_y(a),
        ));
    }
    p.spawn((Transform::from_xyz(0.0, 1.1, 0.0), Visibility::default()))
        .with_children(|p| {
            p.spawn(kit.part("ball", "spitter", [0.0, 0.0, 0.0], [0.46, 0.42, 0.42]));
            p.spawn(kit.part("ball", "dark", [0.0, -0.08, 0.34], [0.2, 0.16, 0.12]));
            eyes(p, kit, 0.2, 0.3, 0.2, 0.09);
            for s in [-1.0, 0.0, 1.0] {
                p.spawn(turned(
                    kit.part(
                        "cone",
                        "fire",
                        [0.22 * s, 0.44 - 0.06 * f32::abs(s), -0.05],
                        [0.16, 0.3, 0.16],
                    ),
                    Quat::from_rotation_z(-0.5 * s),
                ));
            }
        })
        .id()
}

fn mauler(p: &mut ChildSpawnerCommands, kit: &Kit) -> Entity {
    p.spawn(kit.part("ball", "mauler", [0.0, 1.0, 0.0], [0.85, 0.95, 0.65]));
    p.spawn(kit.part("ball", "mauler", [0.0, 1.85, 0.15], [0.42, 0.36, 0.38]));
    eyes(p, kit, 1.9, 0.5, 0.17, 0.08);
    for s in [-1.0, 1.0] {
        p.spawn(kit.part("pill", "dark", [0.35 * s, 0.22, 0.0], [0.38, 0.24, 0.42]));
    }
    fists(p, kit, "mauler", 1.35, 0.85, 1.0)
}

fn fists(p: &mut ChildSpawnerCommands, kit: &Kit, paint: &str, y: f32, x: f32, k: f32) -> Entity {
    p.spawn((Transform::from_xyz(0.0, y, 0.0), Visibility::default()))
        .with_children(|p| {
            for s in [-1.0, 1.0] {
                p.spawn(turned(
                    kit.part(
                        "pill",
                        paint,
                        [x * s, -0.2 * k, 0.3 * k],
                        [0.3 * k, 0.45 * k, 0.3 * k],
                    ),
                    Quat::from_rotation_x(-0.8),
                ));
                p.spawn(kit.part("ball", "dark", [x * s, -0.5 * k, 0.62 * k], [0.36 * k; 3]));
            }
        })
        .id()
}

/// Wings are the arm: they beat with it.
fn crow(p: &mut ChildSpawnerCommands, kit: &Kit) -> Entity {
    p.spawn(kit.part("ball", "dark", [0.0, 1.0, 0.0], [0.24, 0.22, 0.42]));
    p.spawn(kit.part("ball", "dark", [0.0, 1.16, 0.38], [0.18; 3]));
    p.spawn(turned(
        kit.part("cone", "gold", [0.0, 1.12, 0.62], [0.1, 0.26, 0.1]),
        Quat::from_rotation_x(FRAC_PI_2),
    ));
    eyes(p, kit, 1.22, 0.5, 0.1, 0.05);
    p.spawn(kit.part("slab", "navy", [0.0, 1.0, -0.5], [0.24, 0.05, 0.4]));
    p.spawn((Transform::from_xyz(0.0, 1.08, 0.0), Visibility::default()))
        .with_children(|p| {
            for s in [-1.0, 1.0] {
                p.spawn(turned(
                    kit.part("slab", "navy", [0.55 * s, 0.1, -0.05], [0.85, 0.05, 0.42]),
                    Quat::from_rotation_z(0.25 * s),
                ));
            }
        })
        .id()
}

/// A scarecrow on its post. An ordinary one holds out both arms.
const SCARECROW: [(&str, &str, [f32; 3], [f32; 3]); 7] = [
    ("slab", "wood", [0.0, 0.8, 0.0], [0.13, 1.6, 0.13]),
    ("ball", "tan", [0.0, 1.45, 0.0], [0.36, 0.48, 0.28]),
    ("ball", "cream", [0.0, 2.08, 0.05], [0.27, 0.27, 0.25]),
    ("slab", "brown", [0.0, 2.3, 0.02], [0.85, 0.07, 0.75]),
    ("cone", "brown", [0.0, 2.52, 0.0], [0.5, 0.45, 0.5]),
    ("dot", "dark", [-0.1, 2.12, 0.28], [0.05, 0.05, 0.03]),
    ("dot", "dark", [0.1, 2.12, 0.28], [0.05, 0.05, 0.03]),
];

/// The same, but for the eyes, which it does not have, and the hand at its ear.
fn listener(p: &mut ChildSpawnerCommands, kit: &Kit) -> Entity {
    for (mesh, paint, at, scale) in &SCARECROW[..5] {
        p.spawn(kit.part(mesh, paint, *at, *scale));
    }
    p.spawn(turned(
        kit.part("pill", "tan", [0.52, 1.78, 0.0], [0.15, 0.3, 0.15]),
        Quat::from_rotation_z(0.5),
    ));
    p.spawn(kit.part("ball", "cream", [0.38, 2.12, 0.05], [0.13, 0.17, 0.11]));
    p.spawn((Transform::from_xyz(-0.35, 1.7, 0.0), Visibility::default()))
        .with_children(|p| {
            p.spawn(kit.part("slab", "tan", [-0.15, -0.25, 0.1], [0.2, 0.7, 0.2]));
            p.spawn(kit.part("ball", "wood", [-0.15, -0.7, 0.14], [0.3; 3]));
        })
        .id()
}

/// Round and patient. Its heavy head nods at whatever it learns.
fn nodder(p: &mut ChildSpawnerCommands, kit: &Kit) -> Entity {
    p.spawn(kit.part("ball", "teal", [0.0, 0.7, 0.0], [0.62, 0.7, 0.55]));
    for s in [-1.0, 1.0] {
        p.spawn(kit.part("pill", "dark", [0.28 * s, 0.14, 0.05], [0.22, 0.16, 0.28]));
        p.spawn(kit.part("pill", "teal", [0.62 * s, 0.75, 0.15], [0.18, 0.3, 0.18]));
    }
    p.spawn((Transform::from_xyz(0.0, 1.3, 0.05), Visibility::default()))
        .with_children(|p| {
            p.spawn(kit.part("ball", "cream", [0.0, 0.25, 0.1], [0.48, 0.4, 0.42]));
            eyes(p, kit, 0.3, 0.46, 0.18, 0.09);
            p.spawn(kit.part("slab", "dark", [0.0, 0.08, 0.5], [0.3, 0.05, 0.05]));
        })
        .id()
}

/// A fence post that walks: two planks for arms on each side, and red shoes.
fn even(p: &mut ChildSpawnerCommands, kit: &Kit) -> Entity {
    p.spawn(kit.part("slab", "post", [0.0, 1.02, 0.0], [0.46, 1.1, 0.26]));
    p.spawn(kit.part("cone", "post", [0.0, 1.72, 0.0], [0.34, 0.36, 0.2]));
    for s in [-1.0, 1.0] {
        p.spawn(kit.part("slab", "dark", [0.12 * s, 0.32, 0.0], [0.1, 0.36, 0.1]));
        p.spawn(kit.part("ball", "crimson", [0.13 * s, 0.1, 0.08], [0.11, 0.1, 0.18]));
        p.spawn(kit.part("slab", "post", [0.33 * s, 0.68, 0.0], [0.24, 0.15, 0.14]));
    }
    eyes(p, kit, 1.38, 0.15, 0.1, 0.08);
    p.spawn(kit.part("slab", "dark", [0.0, 1.16, 0.15], [0.14, 0.03, 0.03]));
    p.spawn((Transform::from_xyz(0.0, 0.95, 0.0), Visibility::default()))
        .with_children(|p| {
            for s in [-1.0, 1.0] {
                p.spawn(kit.part("slab", "post", [0.33 * s, 0.0, 0.06], [0.24, 0.15, 0.2]));
            }
        })
        .id()
}

/// An old apple cart with a few apples left in it.
fn cart(p: &mut ChildSpawnerCommands, kit: &Kit) -> Entity {
    p.spawn(kit.part("slab", "wood", [0.0, 0.72, 0.0], [1.1, 0.12, 1.7]));
    for s in [-1.0, 1.0] {
        p.spawn(kit.part("slab", "wood", [0.55 * s, 0.95, 0.0], [0.1, 0.4, 1.7]));
        p.spawn(kit.part("slab", "wood", [0.0, 0.95, 0.85 * s], [1.1, 0.4, 0.1]));
        p.spawn(kit.part("slab", "brown", [0.4 * s, 0.6, 1.35], [0.09, 0.09, 1.1]));
        p.spawn(kit.part("ball", "brown", [0.68 * s, 0.52, -0.1], [0.09, 0.52, 0.52]));
        p.spawn(kit.part("ball", "wood", [0.74 * s, 0.52, -0.1], [0.07, 0.36, 0.36]));
    }
    for (i, paint) in ["crimson", "green", "crimson", "gold", "green"].into_iter().enumerate() {
        let (s, c) = (i as f32 * 1.3).sin_cos();
        p.spawn(kit.part("ball", paint, [s * 0.28, 0.94, c * 0.5], [0.17; 3]));
    }
    p.spawn((Transform::default(), Visibility::default())).id()
}

/// Bees strung along one loose stroke. The arm holds them all and turns.
fn bees(p: &mut ChildSpawnerCommands, kit: &Kit) -> Entity {
    p.spawn((Transform::from_xyz(0.0, 1.35, 0.0), Visibility::default()))
        .with_children(|p| {
            for i in 0..18 {
                let (s, c) = (i as f32 * 0.62).sin_cos();
                let far = 0.35 + 0.05 * i as f32;
                let at = [s * far, 0.35 * (i as f32 * 1.1).sin(), c * far];
                p.spawn(kit.part("dot", "gold", at, [0.1, 0.09, 0.14]));
                let back = [at[0], at[1], at[2] - 0.1];
                p.spawn(kit.part("dot", "dark", back, [0.08, 0.08, 0.07]));
                let wings = [at[0], at[1] + 0.1, at[2]];
                p.spawn(kit.part("slab", "bone", wings, [0.24, 0.02, 0.08]));
            }
        })
        .id()
}

/// A polite beetle. Its arms hold the parcel, and swing it.
fn giftbearer(p: &mut ChildSpawnerCommands, kit: &Kit) -> Entity {
    p.spawn(kit.part("ball", "ginger", [0.0, 0.85, 0.1], [0.42, 0.56, 0.36]));
    p.spawn(kit.part("ball", "crimson", [0.0, 0.9, -0.14], [0.5, 0.62, 0.38]));
    p.spawn(kit.part("ball", "violet", [0.0, 1.5, 0.18], [0.3, 0.28, 0.28]));
    eyes(p, kit, 1.54, 0.42, 0.11, 0.08);
    for s in [-1.0, 1.0] {
        p.spawn(turned(
            kit.part("slab", "dark", [0.16 * s, 1.88, 0.2], [0.05, 0.4, 0.05]),
            Quat::from_rotation_z(-0.35 * s),
        ));
        p.spawn(kit.part("pill", "violet", [0.2 * s, 0.22, 0.05], [0.13, 0.22, 0.13]));
        p.spawn(kit.part("ball", "dark", [0.2 * s, 0.07, 0.12], [0.14, 0.09, 0.2]));
    }
    p.spawn((Transform::from_xyz(0.0, 1.1, 0.0), Visibility::default()))
        .with_children(|p| {
            p.spawn(kit.part("slab", "cream", [0.0, 0.3, -0.62], [0.56, 0.44, 0.48]));
            p.spawn(kit.part("slab", "teal", [0.0, 0.3, -0.62], [0.59, 0.46, 0.11]));
            p.spawn(kit.part("slab", "teal", [0.0, 0.3, -0.62], [0.12, 0.47, 0.51]));
            p.spawn(kit.part("ball", "teal", [0.0, 0.58, -0.62], [0.2, 0.09, 0.1]));
            for s in [-1.0, 1.0] {
                p.spawn(kit.part("slab", "violet", [0.44 * s, -0.05, 0.2], [0.12, 0.12, 0.56]));
            }
        })
        .id()
}

/// A heap of straw, bound around the middle, `k` times as big as the whole one. What the
/// arm holds, a face and two fists of straw, only comes out when it wakes. The whole one
/// has a sword stuck in its back.
fn stook(p: &mut ChildSpawnerCommands, kit: &Kit, k: f32) -> Entity {
    let at = |x: f32, y: f32, z: f32| [x * k, y * k, z * k];
    p.spawn(kit.part("cone", "gold", at(0.0, 1.35, 0.0), at(2.7, 2.7, 2.7)));
    p.spawn(kit.part("ball", "tan", at(0.0, 0.5, 0.0), at(1.3, 0.62, 1.3)));
    p.spawn(kit.part("ball", "gold", at(0.0, 1.1, 0.0), at(1.02, 0.75, 1.02)));
    p.spawn(kit.part("ball", "brown", at(0.0, 1.42, 0.0), at(0.9, 0.1, 0.9)));
    // Loose stalks all around, and a tuft at the top.
    for i in 0..14 {
        let turn = Quat::from_rotation_y(i as f32 * 0.9);
        let (y, out, tip) =
            if i < 9 { (0.55, 1.15, 0.5) } else { (2.55, 0.16, 0.35 - 0.1 * (i % 3) as f32) };
        let place = turn * Vec3::new(0.0, y, out);
        let paint = ["ginger", "gold", "tan"][i % 3];
        p.spawn(turned(
            kit.part("slab", paint, at(place.x, place.y, place.z), at(0.16, 1.1, 0.07)),
            turn * Quat::from_rotation_x(if i < 9 { -tip } else { tip }),
        ));
    }
    if k == 1.0 {
        let lean = Quat::from_rotation_z(-0.5) * Quat::from_rotation_x(-0.35);
        for (paint, y, size) in [
            ("steel", 2.5, [0.3, 1.5, 0.08]),
            ("brown", 3.3, [0.95, 0.14, 0.18]),
            ("dark", 3.65, [0.13, 0.6, 0.13]),
            ("silver", 4.0, [0.24, 0.2, 0.2]),
        ] {
            let place = Vec3::new(0.0, 1.2, 0.0) + lean * Vec3::new(0.0, y - 1.2, 0.0);
            p.spawn(turned(kit.part("slab", paint, place.to_array(), size), lean));
        }
    }
    p.spawn((Transform::from_xyz(0.0, 1.3 * k, 0.0), Visibility::default()))
        .with_children(|p| {
            for s in [-1.0, 1.0] {
                p.spawn(kit.part("ball", "dark", at(0.3 * s, 0.35, 0.72), at(0.17, 0.2, 0.12)));
                p.spawn(kit.part("ball", "fire", at(0.3 * s, 0.35, 0.82), at(0.08, 0.1, 0.06)));
                p.spawn(turned(
                    kit.part("slab", "ginger", at(1.15 * s, 0.05, 0.45), at(0.3, 0.3, 1.1)),
                    Quat::from_rotation_y(0.35 * s),
                ));
                p.spawn(kit.part("ball", "gold", at(1.3 * s, 0.0, 1.05), at(0.34, 0.32, 0.34)));
            }
            p.spawn(kit.part("slab", "dark", at(0.0, -0.05, 0.92), at(0.6, 0.12, 0.1)));
        })
        .id()
}

/// A heron folded out of written pages. The arm is its neck.
/// Somebody's shadow, and nobody it belongs to. Close by it is the size of a cat.
fn long_shadow(p: &mut ChildSpawnerCommands, kit: &Kit) -> Entity {
    p.spawn((kit.part("cone", "dark", [0.0, 0.62, 0.0], [0.72, 1.24, 0.4]), NotShadowCaster));
    p.spawn((kit.part("pill", "dark", [0.0, 1.05, 0.0], [0.36, 0.3, 0.3]), NotShadowCaster));
    p.spawn((kit.part("ball", "dark", [0.0, 1.55, 0.0], [0.2, 0.21, 0.2]), NotShadowCaster));
    for s in [-1.0, 1.0] {
        p.spawn(kit.part("dot", "bone", [0.085 * s, 1.58, 0.17], [0.055, 0.03, 0.035]));
        let foot = kit.part("ball", "dark", [0.16 * s, 0.05, 0.14], [0.13, 0.05, 0.3]);
        p.spawn((foot, NotShadowCaster));
    }
    p.spawn((Transform::from_xyz(0.0, 1.15, 0.0), Visibility::default()))
        .with_children(|p| {
            for s in [-1.0, 1.0] {
                let arm = kit.part("pill", "dark", [0.34 * s, -0.3, 0.1], [0.07, 0.48, 0.07]);
                p.spawn(turned(arm, Quat::from_rotation_z(0.22 * s)));
                for k in [-1.0, 0.0, 1.0] {
                    let at = [0.45 * s + 0.05 * k, -0.84, 0.12];
                    p.spawn(kit.part("cone", "dark", at, [0.05, 0.26, 0.05]));
                }
            }
        })
        .id()
}

fn notekeeper(p: &mut ChildSpawnerCommands, kit: &Kit) -> Entity {
    p.spawn(turned(
        kit.part("slab", "cream", [0.0, 1.15, -0.1], [0.44, 0.42, 1.0]),
        Quat::from_rotation_x(0.2),
    ));
    p.spawn(kit.part("slab", "bone", [0.0, 1.0, -0.72], [0.3, 0.06, 0.6]));
    for s in [-1.0, 1.0] {
        p.spawn(turned(
            kit.part("slab", "bone", [0.3 * s, 1.2, -0.15], [0.07, 0.5, 1.05]),
            Quat::from_rotation_z(0.3 * s),
        ));
        for y in [1.05, 1.2, 1.35] {
            p.spawn(kit.part("slab", "dark", [0.37 * s, y, -0.15], [0.04, 0.03, 0.7]));
        }
        p.spawn(kit.part("slab", "dark", [0.13 * s, 0.48, 0.0], [0.05, 0.96, 0.05]));
        p.spawn(kit.part("slab", "dark", [0.13 * s, 0.03, 0.1], [0.14, 0.05, 0.34]));
    }
    p.spawn((Transform::from_xyz(0.0, 1.3, 0.34), Visibility::default()))
        .with_children(|p| {
            p.spawn(turned(
                kit.part("slab", "cream", [0.0, 0.35, 0.06], [0.16, 0.8, 0.16]),
                Quat::from_rotation_x(0.2),
            ));
            p.spawn(kit.part("ball", "bone", [0.0, 0.8, 0.18], [0.2, 0.18, 0.26]));
            eyes(p, kit, 0.86, 0.3, 0.11, 0.06);
            p.spawn(turned(
                kit.part("cone", "dark", [0.0, 0.76, 0.66], [0.13, 0.72, 0.13]),
                Quat::from_rotation_x(FRAC_PI_2),
            ));
        })
        .id()
}

/// A grinning heap of flour. The arm is its cloud, which grows out of it.
fn flourling(p: &mut ChildSpawnerCommands, kit: &Kit) -> Entity {
    p.spawn(kit.part("ball", "flour", [0.0, 0.62, 0.0], [0.5, 0.58, 0.44]));
    p.spawn(kit.part("ball", "flour", [0.0, 1.08, 0.0], [0.3, 0.34, 0.28]));
    p.spawn(turned(
        kit.part("cone", "flour", [0.1, 1.42, 0.0], [0.2, 0.4, 0.2]),
        Quat::from_rotation_z(-0.5),
    ));
    for s in [-1.0, 1.0] {
        p.spawn(kit.part("ball", "flour", [0.2 * s, 0.12, 0.05], [0.2, 0.14, 0.22]));
        p.spawn(turned(
            kit.part("pill", "flour", [0.55 * s, 0.72, 0.1], [0.16, 0.36, 0.16]),
            Quat::from_rotation_z(0.9 * s),
        ));
        p.spawn(kit.part("dot", "dark", [0.16 * s, 0.98, 0.33], [0.1, 0.14, 0.05]));
    }
    p.spawn(kit.part("slab", "dark", [0.0, 0.68, 0.43], [0.36, 0.1, 0.05]));
    p.spawn((Transform::from_xyz(0.0, 0.6, 0.0), Visibility::default()))
        .with_children(|p| {
            for i in 0..7 {
                let (s, c) = (i as f32 * 0.9).sin_cos();
                let big = 0.55 + 0.12 * (i % 3) as f32;
                let high = 0.25 * (i % 2) as f32;
                p.spawn(kit.part("ball", "flour", [s * 0.85, high, c * 0.85], [big; 3]));
            }
        })
        .id()
}

fn warden(p: &mut ChildSpawnerCommands, kit: &Kit) -> Entity {
    p.spawn(kit.part("ball", "warden", [0.0, 1.55, -0.1], [1.35, 1.35, 1.15]));
    p.spawn(kit.part("ball", "bone", [0.0, 2.5, 0.75], [0.62, 0.6, 0.42]));
    for s in [-1.0, 1.0] {
        p.spawn(kit.part("dot", "dark", [0.24 * s, 2.52, 1.1], [0.15, 0.2, 0.1]));
        p.spawn(kit.part("dot", "fire", [0.24 * s, 2.52, 1.18], [0.06, 0.08, 0.05]));
        p.spawn(turned(
            kit.part("cone", "bone", [0.85 * s, 3.05, 0.4], [0.36, 1.3, 0.36]),
            Quat::from_rotation_z(-0.7 * s),
        ));
        p.spawn(kit.part("pill", "dark", [0.65 * s, 0.35, 0.0], [0.6, 0.38, 0.7]));
        p.spawn(turned(
            kit.part("cone", "dark", [0.7 * s, 2.6, -0.6], [0.4, 0.9, 0.4]),
            Quat::from_rotation_x(-0.7),
        ));
    }
    fists(p, kit, "warden", 1.9, 1.4, 1.5)
}

fn draw_foes(
    mut commands: Commands,
    kit: Res<Kit>,
    game: Res<Game>,
    time: Res<Time>,
    look: Res<Look>,
    mut cast: ResMut<Cast>,
    mut stands: Query<&mut Stands>,
    mut transforms: Query<(&mut Transform, &mut Visibility)>,
) {
    let foes = &game.rules.foes;
    let alive: HashSet<u32> = foes.iter().map(|f| f.id).collect();
    cast.foes.retain(|id, rig| {
        let keep = alive.contains(id);
        if !keep {
            commands.entity(rig.root).despawn();
            for e in rig.warn.iter().flat_map(|w| w.1) {
                commands.entity(e).despawn();
            }
        }
        keep
    });
    let now = time.elapsed_secs();
    let ease = 1.0 - (-22.0 * time.delta_secs()).exp();
    for f in foes {
        let Some(rig) = cast.foes.get(&f.id) else {
            let brings = game.rules.hunter.as_ref().map_or(&[][..], |h| &h.brings);
            let rig = spawn_foe(&mut commands, &kit, f, brings);
            cast.foes.insert(f.id, rig);
            continue;
        };
        if let Ok(mut s) = stands.get_mut(rig.root) {
            s.0 = game.rules.seems(f);
        }
        let beat = now * 7.0 + f.id as f32;
        let mut squash = Vec3::ONE;
        let mut lean = 0.0;
        let mut arm = 0.0;
        let mut lift = 0.0;
        match f.mood {
            Mood::Idle => squash.y = 1.0 + 0.03 * (now * 2.0 + f.id as f32).sin(),
            Mood::Chase => lift = beat.sin().abs() * 0.12,
            Mood::Windup { shape, t } => {
                let k = (t / f.windup(shape)).min(1.0);
                (lean, arm) = match shape {
                    Shape::Rush => (-0.25 * k, 0.35 * k),
                    Shape::Bolt => (-0.2 * k, -0.5 * k),
                    Shape::Slam => (-0.15 * k, -2.2 * k),
                };
                squash = Vec3::new(1.0 + 0.08 * k, 1.0 - 0.1 * k, 1.0 + 0.08 * k);
            }
            Mood::Rushing { .. } => {
                (lean, arm) = (0.25, -0.2);
                squash = Vec3::new(0.92, 0.95, 1.2);
            }
            Mood::Recover { t } => {
                arm = 0.5 * t.min(1.0);
                lean = 0.12 * t.min(1.0);
            }
            Mood::Staggered { .. } => {
                lean = -0.45 + 0.06 * (now * 18.0).sin();
                squash.y = 0.9;
            }
            Mood::Flee { .. } => lift = 0.6,
        }
        match f.foe {
            // Always in the air, except when knocked down. Low when it swoops.
            Foe::Crow => {
                lift = match f.mood {
                    Mood::Flee { t } => (3.0 - t) * 1.6,
                    Mood::Rushing { .. } => -0.3,
                    Mood::Staggered { .. } => -0.75,
                    _ => 0.35 + 0.12 * (now * 3.0 + f.id as f32).sin(),
                };
                arm = if look.calm { 0.0 } else { 0.5 * (now * 16.0 + f.id as f32).sin() };
            }
            // It nods once it has learned something, and then knows it.
            Foe::Nodder if f.learned.is_some() && f.mood == Mood::Chase => {
                arm = 0.35 * (now * 5.0).sin().max(0.0);
            }
            // Until it hears something it is a scarecrow.
            Foe::Listener if f.mood == Mood::Idle => squash.y = 1.0,
            // A bow, with the coin on the ground between you.
            Foe::Giftbearer if f.gift == Gift::Laid && f.mood == Mood::Idle => lean = 0.35,
            // In step with the others.
            Foe::Even if f.mood == Mood::Chase && !f.loose => {
                lift = (now * 7.0).sin().abs() * 0.12;
            }
            // It does not walk. It only stands somewhere else, and is another length.
            Foe::LongShadow => {
                lift = 0.0;
                squash.y *= 0.55 + 0.85 * (f.long - 0.3);
                squash.x *= 0.85 + 0.12 * f.long;
            }
            // Only ever closer, and never on its way. Its arm comes down with the blow.
            Foe::Later => lift = 0.0,
            Foe::ThereThere => {
                lift = 0.0;
                arm *= 0.3;
            }
            Foe::Nadir => {
                // Flat on their back and laughing, or with the hat in their hand.
                if game.rules.hunter.as_ref().is_some_and(|h| !h.aware) {
                    // Sitting, with their back to everything.
                    (lift, squash.y) = (-0.28, 0.86);
                }
                let over = game.rules.hunter.as_ref().and_then(|h| Some((h.over?, h.beaten)));
                (lean, arm) = match over {
                    Some((t, true)) if t < 3.0 => (-1.45, 0.0),
                    Some((t, false)) if t < 3.0 => (0.4, -1.6),
                    _ => (lean, arm),
                };
            }
            Foe::Even if f.loose && f.mood == Mood::Chase => {
                arm = (now * 20.0).sin();
            }
            _ => {}
        }
        if f.bound.sits > 0.0 {
            (lean, squash.y) = (-0.12, 0.6);
        } else if f.bound.sorry && matches!(f.mood, Mood::Staggered { .. }) {
            lean = 0.6;
        }
        // No bar shows their health either: the badly hurt sag.
        if f.health < f.max_health * 0.35 {
            lean += 0.22;
            squash.y *= 0.9;
        }
        if let Ok((mut m, _)) = transforms.get_mut(rig.body) {
            m.rotation = m.rotation.slerp(yaw(f.facing) * Quat::from_rotation_x(lean), ease);
            m.scale = m.scale.lerp(squash, ease);
            m.translation.y = lift;
        }
        if let Ok((mut m, _)) = transforms.get_mut(rig.arm) {
            if f.foe == Foe::Bees {
                // The loose stroke tightens into a point. Scattered, it falls apart.
                let form = match f.mood {
                    Mood::Windup { .. } | Mood::Rushing { .. } => Vec3::new(0.3, 0.4, 1.5),
                    Mood::Staggered { .. } => Vec3::new(2.0, 1.6, 2.0),
                    _ => Vec3::ONE,
                };
                m.scale = m.scale.lerp(form, ease * 0.5);
                if form.x == 0.3 {
                    m.rotation = m.rotation.slerp(Quat::IDENTITY, ease);
                } else if !look.calm {
                    m.rotate_y(3.2 * time.delta_secs());
                }
            } else if f.foe.straw() {
                // Asleep it is only a haystack. Two that want to be one tremble.
                let awake = if f.mood == Mood::Idle { 0.01 } else { 1.0 };
                let shiver = if look.calm { 0.0 } else { 0.04 * f.knit * (now * 30.0).sin() };
                m.scale = m.scale.lerp(Vec3::splat(awake + shiver), ease);
                m.rotation = m.rotation.slerp(Quat::from_rotation_x(arm), ease);
            } else if f.foe == Foe::Flourling {
                // The cloud turns, faster when something is about to jump out of it.
                let hurry = matches!(f.mood, Mood::Windup { .. }) as u32 as f32;
                let big = if f.veiled { 1.0 } else { 0.01 };
                m.scale = m.scale.lerp(Vec3::splat(big), ease * 0.35);
                if !look.calm {
                    m.rotate_y((0.8 + 3.0 * hurry) * time.delta_secs());
                }
            } else {
                m.rotation = m.rotation.slerp(Quat::from_rotation_x(arm), ease);
                m.scale = Vec3::splat(if f.bound.empty > 0.0 { 0.01 } else { 1.0 });
            }
        }
        if let Some((mut m, _)) = rig.bar.and_then(|b| transforms.get_mut(b).ok()) {
            let k = (f.health / f.max_health).clamp(0.0, 1.0);
            m.scale = Vec3::new(k.max(0.001), 0.09, 1.0);
            m.translation.x = (k - 1.0) * 0.5;
        }
        draw_warning(f, rig, &look, &mut transforms);
    }
}

/// Shows where an attack will land and how hard: the paler the ground, the
/// more it hurts there. A second gradient grows out of the enemy and says when:
/// the blow falls as it covers the first. High contrast adds an outline.
fn draw_warning(
    f: &Enemy,
    rig: &Rig,
    look: &Look,
    transforms: &mut Query<(&mut Transform, &mut Visibility)>,
) {
    for (shape, layers) in &rig.warn {
        let k = match f.mood {
            Mood::Windup { shape: now, t } if now == *shape && look.flat < 0.3 => {
                Some((t / f.windup(now)).clamp(0.02, 1.0))
            }
            _ => None,
        };
        for (n, &layer) in layers.iter().enumerate() {
            let Ok((mut at, mut seen)) = transforms.get_mut(layer) else { continue };
            let k = k.filter(|_| n < 2 || look.contrast);
            seen.set_if_neq(if k.is_some() { Visibility::Inherited } else { Visibility::Hidden });
            if let Some(k) = k {
                let size = if n == 1 { k } else { 1.0 };
                let height = 0.06 + 0.01 * n as f32;
                *at = on_ground(f.at, height, f.facing.angle(), Vec2::splat(size));
            }
        }
    }
}

// ---- shots and loot ---------------------------------------------------------

fn draw_shots(
    mut commands: Commands,
    kit: Res<Kit>,
    game: Res<Game>,
    mut cast: ResMut<Cast>,
    mut transforms: Query<&mut Transform>,
) {
    let shots = &game.rules.shots;
    cast.shots.retain(|id, e| {
        let keep = shots.iter().any(|s| s.id == *id);
        if !keep {
            commands.entity(*e).despawn();
        }
        keep
    });
    for s in shots {
        let r = s.radius;
        let (mesh, paint, scale) = match (s.friendly, s.shape) {
            // A lid that jumps from one to the next, or an arrow through everybody.
            (true, None) if s.seek => ("ball", "steel", Vec3::new(0.38, 0.1, 0.38)),
            (true, None) if s.pierce => ("slab", "wave", Vec3::new(0.14, 0.14, 1.9)),
            (false, _) => ("ball", "fire", Vec3::splat(r * 1.15)),
            (true, Some(Shape::Rush)) => ("ball", "wave", Vec3::new(r, 0.55, 0.35)),
            (true, Some(_)) => ("ball", "seeker", Vec3::new(r * 0.7, r * 0.7, r * 1.3)),
            (true, None) => ("slab", "bone", Vec3::new(0.09, 0.09, 0.9)),
        };
        // High enough to stay above figures behind them.
        let at = Transform::from_translation(ground(s.at) + Vec3::Y * 0.8)
            .with_rotation(yaw(s.vel))
            .with_scale(scale);
        match cast.shots.get(&s.id) {
            Some(&e) => {
                if let Ok(mut t) = transforms.get_mut(e) {
                    *t = at;
                }
            }
            None => {
                let mut part = kit.part(mesh, paint, [0.0; 3], [1.0; 3]);
                part.2 = at;
                let shot = commands.spawn((part, NotShadowCaster, Secret)).id();
                if !s.friendly {
                    // Its glow on the ground is as wide as what it hits.
                    let size = (r + BODY) / scale.x;
                    commands.entity(shot).with_child((
                        kit.flat(&kit.blast, &kit.fade),
                        Transform::from_xyz(0.0, -0.72 / scale.y, 0.0)
                            .with_rotation(Quat::from_rotation_x(-FRAC_PI_2))
                            .with_scale(Vec3::splat(size)),
                    ));
                }
                cast.shots.insert(s.id, shot);
            }
        }
    }
}

/// A ring that heals, drawn as wide as it is, or an anvil.
fn draw_ground(
    mut commands: Commands,
    kit: Res<Kit>,
    game: Res<Game>,
    mut cast: ResMut<Cast>,
    mut transforms: Query<&mut Transform>,
) {
    let ground = &game.rules.ground;
    cast.ground.retain(|id, e| {
        let keep = ground.iter().any(|g| g.id == *id);
        if !keep {
            commands.entity(*e).despawn();
        }
        keep
    });
    for g in ground {
        if let Some(e) = cast.ground.get(&g.id) {
            // The ring closes in its last second.
            if !g.anvil
                && let Ok(mut m) = transforms.get_mut(*e)
            {
                m.scale = Vec3::splat(RING * g.left.min(1.0));
            }
            continue;
        }
        let e = if g.anvil {
            let mut root = commands.spawn((Stands(g.at), Secret));
            root.with_children(|p| {
                p.spawn(kit.part("slab", "dark", [0.0, 0.14, 0.0], [0.55, 0.28, 0.45]));
                p.spawn(kit.part("slab", "steel", [0.0, 0.38, 0.0], [0.34, 0.24, 0.28]));
                p.spawn(kit.part("slab", "steel", [0.0, 0.6, 0.0], [0.85, 0.24, 0.4]));
                p.spawn(turned(
                    kit.part("cone", "steel", [0.6, 0.6, 0.0], [0.24, 0.5, 0.24]),
                    Quat::from_rotation_z(-FRAC_PI_2),
                ));
            });
            root.id()
        } else {
            let at = on_ground(g.at, 0.08, 0.0, Vec2::splat(RING));
            commands.spawn((kit.flat(&kit.ring, &kit.glow), at)).id()
        };
        cast.ground.insert(g.id, e);
    }
}

fn draw_chests(game: Res<Game>, cast: Res<Cast>, mut transforms: Query<&mut Transform>) {
    let open: Vec<bool> = game.rules.chests().map(|c| c.1).collect();
    for ((_, lid), open) in cast.chests.iter().zip(open) {
        if let Ok(mut t) = transforms.get_mut(*lid) {
            let (at, tilt) = if open {
                (Vec3::new(0.0, 0.9, -0.42), -1.3)
            } else {
                (Vec3::new(0.0, 0.68, 0.0), 0.0)
            };
            t.translation = at;
            t.rotation = Quat::from_rotation_x(tilt);
        }
    }
}

// ---- effects ----------------------------------------------------------------

fn start_effects(mut commands: Commands, kit: Res<Kit>, game: Res<Game>) {
    let b = &game.rules.body;
    let angle = b.facing.angle();
    let mut put = |mesh: &Handle<Mesh>,
                   material: &Handle<_>,
                   at: V2,
                   turn: f32,
                   from: f32,
                   to: f32,
                   life: f32| {
        commands.spawn((
            kit.flat(mesh, material),
            on_ground(at, 0.12, turn, Vec2::splat(from)),
            Effect { age: 0.0, life, from: Vec3::splat(from), to: Vec3::splat(to) },
        ));
    };
    for e in &game.events {
        match e {
            Event::Swing { heavy, round } => {
                let m = game.rules.hero.moves();
                if !m.ranged {
                    let reach = if *heavy { m.heavy_reach } else { m.light_reach };
                    let life = 0.14 + 0.04 * b.flow as f32;
                    if *round {
                        put(&kit.disc, &kit.glow, b.at, 0.0, reach * 0.5, reach + 0.4, life);
                        put(&kit.ring, &kit.glow, b.at, 0.0, reach * 0.5, reach + 0.6, life + 0.1);
                    } else {
                        put(&kit.fan, &kit.glow, b.at, angle, reach * 0.7, reach, life);
                    }
                    // In flow every stroke leaves a second, brighter one behind.
                    if b.flow >= 2 {
                        put(&kit.fan, &kit.glow, b.at, angle, reach * 0.4, reach, life * 1.6);
                    }
                }
            }
            Event::Struck { at } => put(&kit.ring, &kit.glow, *at, 0.0, 0.3, 1.2, 0.25),
            Event::Dash => put(&kit.fan, &kit.glow, b.at, angle + PI, 0.5, 2.0, 0.3),
            Event::Flow => put(&kit.ring, &kit.glow, b.at, 0.0, 2.4, 0.5, 0.35),
            Event::Burst { at, .. } => {
                put(&kit.ring, &kit.glow, *at, 0.0, 0.3, 2.6, 0.35);
                put(&kit.disc, &kit.glow, *at, 0.0, 0.5, 1.1, 0.2);
            }
            Event::Fishing { at, sign } if *sign != Sign::Snapped => {
                let wide = match sign {
                    Sign::Nod => 0.6,
                    Sign::Cast | Sign::Tug | Sign::Right => 1.1,
                    _ => 2.0,
                };
                put(&kit.ring, &kit.glow, *at, 0.0, 0.1, wide, 0.5)
            }
            Event::Puff { at } => put(&kit.ring, &kit.glow, *at, 0.0, 0.4, 2.4, 0.4),
            Event::Crash { at } => {
                put(&kit.ring, &kit.glow, *at, 0.0, 0.5, 2.2, 0.35);
                put(&kit.disc, &kit.glow, *at, 0.0, 0.4, 1.2, 0.2);
            }
            Event::Hit { at, heavy, .. } => {
                put(&kit.ring, &kit.glow, *at, 0.0, 0.3, if *heavy { 1.8 } else { 1.0 }, 0.18)
            }
            Event::Hurt { at, .. } => put(&kit.ring, &kit.warn_soft, *at, 0.0, 0.4, 1.4, 0.25),
            Event::Parried { at, .. } => {
                put(&kit.ring, &kit.glow, *at, 0.0, 0.5, 3.0, 0.3);
                put(&kit.disc, &kit.glow, *at, 0.0, 0.4, 1.4, 0.2);
            }
            Event::Blocked { at } => put(&kit.ring, &kit.glow, *at, 0.0, BODY, 1.0, 0.15),
            Event::Ring { at, radius, friendly } => {
                if *friendly {
                    put(&kit.disc, &kit.glow, *at, 0.0, radius * 0.5, *radius, 0.25);
                    put(&kit.ring, &kit.glow, *at, 0.0, radius * 0.3, radius * 1.08, 0.35);
                } else {
                    put(&kit.blast, &kit.fade, *at, 0.0, radius * 0.6, *radius, 0.3);
                }
            }
            Event::Died { at, .. } => put(&kit.disc, &kit.glow, *at, PI, 0.9, 0.05, 0.3),
            Event::HealerHurt { who, .. } => {
                put(&kit.ring, &kit.warn_soft, game.rules.land().healer(*who), 0.0, 0.5, 1.8, 0.3)
            }
            Event::Lifted { at } => put(&kit.ring, &kit.glow, *at, 0.0, 3.0, 0.4, 0.5),
            Event::Cast { ability: SPIN, at } => {
                put(&kit.ring, &kit.glow, *at, 0.0, SPIN_REACH * 0.4, SPIN_REACH, 0.25)
            }
            Event::Cast { ability: WARD | MEND, at } => {
                put(&kit.ring, &kit.glow, *at, 0.0, 2.2, 0.5, 0.4)
            }
            Event::LevelUp { .. } => put(&kit.ring, &kit.glow, b.at, 0.0, 0.5, 5.0, 0.7),
            _ => {}
        }
    }
}

fn run_effects(
    mut commands: Commands,
    time: Res<Time>,
    mut effects: Query<(Entity, &mut Effect, &mut Transform)>,
) {
    for (e, mut fx, mut t) in &mut effects {
        fx.age += time.delta_secs();
        let k = (fx.age / fx.life).min(1.0);
        t.scale = fx.from.lerp(fx.to, 1.0 - (1.0 - k) * (1.0 - k)).with_z(1.0);
        if k >= 1.0 {
            commands.entity(e).despawn();
        }
    }
}
