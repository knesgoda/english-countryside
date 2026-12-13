//! Section 63 (T-31 at G4; SYS-27 COL-01, COL-03 and COL-06): what a
//! collision scene looks like, read from the case record.
//!
//! Non-graphic: someone hurt lies or sits where they were hit; someone
//! staying with them kneels beside them; a seriously hurt person is on the
//! stretcher once the ambulance crew have been at work long enough; someone
//! who died lies still and is covered once a crew has seen them. No injury
//! is ever drawn. Crews stand at their work only while the case says they
//! are at it, and the police tape runs across the road where the other
//! traffic is held, only while the police are there. When the scene is
//! cleared nothing of it is left. Nothing here changes the world.

use crate::{p3, vehicle_body, P3};
use ec_sim::bodies::LANE_MM;
use ec_sim::emergency::{
    CasState, Case, Hurt, NeedState, Service, Stage, CONFIRM_DEATH, CORDON_MM, TREAT_SERIOUS,
};
use ec_sim::geo::EdgeKind;
use ec_sim::model::*;
use ec_sim::World;
use ec_sim_core::ids::*;
use ec_sim_core::{PosMm, Tick};

/// How someone at a scene is shown.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Pose {
    /// Down where they were hit, lying along the way the vehicle was going.
    Lying,
    /// A minor injury: sitting up where they were hit.
    Sitting,
    /// Not hurt, staying with someone who is (or a dog left at the scene):
    /// kneeling (sitting, for a dog) beside them.
    Kneeling,
    /// A serious injury: on the ambulance's stretcher, the crew at work.
    OnStretcher,
    /// Died: lying under a cover, once a crew has seen them.
    Covered,
}

impl Pose {
    pub fn label(self) -> &'static str {
        match self {
            Pose::Lying => "lying where they fell",
            Pose::Sitting => "sitting up",
            Pose::Kneeling => "kneeling beside them",
            Pose::OnStretcher => "on the stretcher",
            Pose::Covered => "covered",
        }
    }
}

/// Someone hurt, or with someone hurt, at an open scene.
#[derive(Clone, Debug, PartialEq)]
pub struct CasualtyVisual {
    pub case: CaseId,
    pub actor: Actor,
    /// Where they are drawn: where they stopped, unless someone drawn before
    /// them at this scene stopped there too; then a little along the road
    /// (see [`spread`]), so each can be seen.
    pub pos: P3,
    /// Where they stopped.
    pub stopped: P3,
    /// Which way they lie (unit vector on the map, x east, y north): the
    /// way the vehicle was going.
    pub along: (f32, f32),
    pub pose: Pose,
    /// When the collision happened.
    pub at: Tick,
}

/// What a member of a crew is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    Paramedic,
    Officer,
    AnimalRescue,
    Recovery,
}

/// A crew member out of their vehicle at the scene.
#[derive(Clone, Debug, PartialEq)]
pub struct CrewVisual {
    pub unit: ResponderId,
    pub role: Role,
    pub pos: P3,
    /// Which way they face (unit vector on the map).
    pub facing: (f32, f32),
    /// Kneeling beside someone they are seeing to.
    pub kneeling: bool,
    /// Who they are seeing to.
    pub with: Option<Actor>,
}

/// Police tape across the road, from kerb side to kerb side.
#[derive(Clone, Debug, PartialEq)]
pub struct TapeVisual {
    pub a: P3,
    pub b: P3,
}

/// One open collision scene.
#[derive(Clone, Debug, PartialEq)]
pub struct SceneVisual {
    pub case: CaseId,
    pub pos: P3,
    pub road: String,
    pub casualties: Vec<CasualtyVisual>,
    pub crew: Vec<CrewVisual>,
    pub tapes: Vec<TapeVisual>,
    /// Ambulances at work here with their back doors open.
    pub doors_open: Vec<ResponderId>,
}

/// How many of a vehicle's crew get out at a scene.
pub fn crew_of(s: Service) -> usize {
    match s {
        Service::Ambulance | Service::Police => 2,
        Service::AnimalRescue | Service::Recovery => 1,
        Service::Fire | Service::Medical => 0,
    }
}

/// The crew's role for a service.
pub fn role_of(s: Service) -> Option<Role> {
    match s {
        Service::Ambulance => Some(Role::Paramedic),
        Service::Police => Some(Role::Officer),
        Service::AnimalRescue => Some(Role::AnimalRescue),
        Service::Recovery => Some(Role::Recovery),
        Service::Fire | Service::Medical => None,
    }
}

/// Half the width the tape spans: the road to its kerbs and the footway.
pub const TAPE_HALF_MM: i64 = ec_sim::bodies::KERB_EDGE_MM + 1_500;
/// People at one scene are drawn at least this far apart (centres).
pub const APART_M: f32 = 1.8;
/// ...and this far at least from the middle line of any lane on the road
/// (half a car's width and a person's), so wherever the vehicle that hit
/// them stops, or is moved, they are not under it.
pub const CLEAR_OF_VEHICLE_M: f32 = 1.5;
/// Steps along the road between people drawn apart (a little more than
/// [`APART_M`]), and the most steps taken.
const STEP_M: f32 = APART_M + 0.1;
const STEPS: i32 = 4;
/// ...and never further than this from where they stopped: the steps along
/// the road, and out of the lane to its kerb.
pub const SPREAD_MAX_M: f32 = 8.5;
/// Paramedics kneel this far either side of the person they see to.
pub const BESIDE_MM: i64 = 900;

/// How someone in a case is shown, if they are at the scene.
///
/// `hurt` and `state` are the case's; `dog` whether it is a dog; `hit`
/// whether they were hit (not someone staying with them); `worked` how long
/// their crew has been at work beside them (None: no crew at them yet);
/// `seen` whether a crew has finished with them (died: the death confirmed,
/// or for a dog the police there).
pub fn pose(
    hurt: Hurt,
    state: CasState,
    dog: bool,
    hit: bool,
    worked: Option<Tick>,
    seen: bool,
) -> Option<Pose> {
    match state {
        CasState::Down => Some(match (hit, hurt, dog) {
            (false, _, _) | (true, Hurt::Unhurt, _) => Pose::Kneeling,
            (true, Hurt::Minor, false) => Pose::Sitting,
            (true, Hurt::Serious, false) if worked.is_some_and(|t| t >= TREAT_SERIOUS / 2) => {
                Pose::OnStretcher
            }
            _ => Pose::Lying,
        }),
        CasState::Died if seen => Some(Pose::Covered),
        CasState::Died => Some(Pose::Lying),
        _ => None,
    }
}

/// The scene's road: (point, unit direction a to b, length) of its edge.
fn edge_line(w: &World, c: &Case) -> (PosMm, (f32, f32), i64) {
    let e = w.graph.edge(c.scene.edge);
    let (a, b) = (w.graph.node(e.a).pos, w.graph.node(e.b).pos);
    let (dx, dy) = ((b.x - a.x) as f32, (b.y - a.y) as f32);
    let l = (dx * dx + dy * dy).sqrt();
    let dir = if l > 1.0 {
        (dx / l, dy / l)
    } else {
        (1.0, 0.0)
    };
    (a, dir, l as i64)
}

/// `along_mm` further along `dir` from `p` and `side_mm` to its left.
fn at(p: P3, dir: (f32, f32), along_mm: f32, side_mm: f32) -> P3 {
    // Left of `dir` is (-dy, dx).
    P3 {
        x: p.x + (dir.0 * along_mm - dir.1 * side_mm) / 1000.0,
        y: p.y + (dir.1 * along_mm + dir.0 * side_mm) / 1000.0,
        z: p.z,
    }
}

/// Metres between two points on the map.
pub fn apart(a: P3, b: P3) -> f32 {
    ((a.x - b.x).powi(2) + (a.y - b.y).powi(2)).sqrt()
}

/// Metres from `p` to the segment `a`-`b` on the map.
pub fn from_segment(p: P3, a: P3, b: P3) -> f32 {
    let (dx, dy) = (b.x - a.x, b.y - a.y);
    let l2 = dx * dx + dy * dy;
    let t = if l2 > 1e-6 {
        (((p.x - a.x) * dx + (p.y - a.y) * dy) / l2).clamp(0.0, 1.0)
    } else {
        0.0
    };
    apart(
        p,
        P3 {
            x: a.x + dx * t,
            y: a.y + dy * t,
            z: p.z,
        },
    )
}

/// How far `p` is along the line from `a` in `dir`, and to its left (m).
fn along_left(p: P3, a: P3, dir: (f32, f32)) -> (f32, f32) {
    let (dx, dy) = (p.x - a.x, p.y - a.y);
    (dx * dir.0 + dy * dir.1, dx * -dir.1 + dy * dir.0)
}

/// Where someone who stopped `left` metres to the left of the road's
/// middle is drawn across it: out of the lanes (a street's lanes are
/// [`LANE_MM`] either side of the middle, a lane's or a track's in the
/// middle) to the nearer clear side, the kerb side unless they are nearer
/// the middle than any lane.
fn clear_across(left: f32, street: bool) -> f32 {
    let lane = if street { LANE_MM as f32 / 1000.0 } else { 0.0 };
    let side = if left < 0.0 { -1.0 } else { 1.0 };
    let off = left.abs();
    if street && off <= lane - CLEAR_OF_VEHICLE_M {
        return left;
    }
    side * off.max(lane + CLEAR_OF_VEHICLE_M)
}

/// People hit together stop at almost the same spot, and the vehicle that
/// hit them stops over or beside where they fell (and may later be moved).
/// So each of the case's people (by where they stopped, in the case's
/// order) is drawn out of the lanes ([`clear_across`]) and, if someone
/// before them in the case is there, a step along the road (one back, one
/// on, two back...) to the first clear spot. Only what never changes in a
/// case is used (where each stopped, their order, the road), so each is
/// drawn in one place for as long as they are at the scene, whoever else
/// has left.
fn spread(stopped: &[P3], a: P3, dir: (f32, f32), street: bool) -> Vec<P3> {
    let mut out: Vec<P3> = Vec::with_capacity(stopped.len());
    for p0 in stopped {
        let (s, left) = along_left(*p0, a, dir);
        let base = P3 {
            z: p0.z,
            ..at(a, dir, s * 1000.0, clear_across(left, street) * 1000.0)
        };
        let mut chosen = base;
        'steps: for k in 0..=STEPS {
            for p in [-k, k] {
                let q = at(base, dir, p as f32 * STEP_M * 1000.0, 0.0);
                if out.iter().all(|o| apart(*o, q) >= APART_M) {
                    chosen = q;
                    break 'steps;
                }
            }
        }
        out.push(chosen);
    }
    out
}

/// The way the vehicle that hit them was going: along the scene's edge
/// (from `a`) or against it. Vehicles keep to the left, so on a street it
/// is told by which side of the middle the first contact was, which never
/// changes; elsewhere (lanes and tracks are driven down the middle) by its
/// hold at the scene, while it is held.
fn going_forward(w: &World, c: &Case, a: P3, dir: (f32, f32)) -> bool {
    let street = w.graph.edge(c.scene.edge).kind == EdgeKind::Street;
    let contact = c
        .casualties
        .iter()
        .filter_map(|x| x.incident)
        .filter_map(|i| w.contact.incidents.iter().find(|n| n.id == i))
        .map(|n| along_left(p3(n.pos), a, dir).1)
        .next();
    match contact {
        Some(left) if street && left.abs() > 0.01 => left > 0.0,
        _ => c
            .scene
            .held
            .iter()
            .find(|h| h.mover == c.vehicle)
            .map(|h| h.forward)
            .unwrap_or(true),
    }
}

/// Every open collision scene, as it is now.
pub fn scenes(w: &World) -> Vec<SceneVisual> {
    let now = w.tick;
    let mut out = Vec::new();
    for c in w.emergency.cases.iter().filter(|c| c.open()) {
        let (a, dir, len) = edge_line(w, c);
        let forward = going_forward(w, c, p3(a), dir);
        let along = if forward { dir } else { (-dir.0, -dir.1) };
        // Each crew at work: the need, its responder, since when.
        let working: Vec<(usize, ResponderId, Tick)> = c
            .needs
            .iter()
            .enumerate()
            .filter(|(_, n)| n.state == NeedState::Working)
            .filter_map(|(k, n)| Some((k, n.unit?, n.arrived?)))
            .filter(|(_, u, _)| {
                let r = &w.emergency.responders[u.index()];
                r.phase == Stage::OnScene && !r.arriving
            })
            .collect();
        let police_here = working
            .iter()
            .any(|(k, _, _)| c.needs[*k].service == Service::Police);
        let police_seen = c
            .needs
            .iter()
            .any(|n| n.service == Service::Police && n.arrived.is_some());
        let van_at: Option<Tick> = working
            .iter()
            .find(|(k, _, _)| c.needs[*k].service == Service::AnimalRescue)
            .map(|(_, _, t)| now.saturating_sub(*t));
        let street = w.graph.edge(c.scene.edge).kind == EdgeKind::Street;
        let stopped: Vec<P3> = c.casualties.iter().map(|x| p3(x.pos)).collect();
        let placed = spread(&stopped, p3(a), dir, street);
        let mut casualties = Vec::new();
        for (k, x) in c.casualties.iter().enumerate() {
            let dog = matches!(x.actor, Actor::Dog(_));
            let amb = c
                .needs
                .iter()
                .enumerate()
                .find(|(_, n)| n.service == Service::Ambulance && n.for_who == Some(k as u32));
            let worked = if dog {
                van_at
            } else {
                amb.and_then(|(j, _)| {
                    working
                        .iter()
                        .find(|(i, _, _)| *i == j)
                        .map(|(_, _, t)| now.saturating_sub(*t))
                })
            };
            let seen = if dog {
                police_seen
            } else {
                amb.is_some_and(|(_, n)| {
                    n.state == NeedState::Done
                        || (n.state == NeedState::Working
                            && n.arrived.is_some_and(|t| now >= t + CONFIRM_DEATH))
                })
            };
            let Some(pose) = pose(x.hurt, x.state, dog, x.incident.is_some(), worked, seen) else {
                continue;
            };
            casualties.push(CasualtyVisual {
                case: c.id,
                actor: x.actor,
                pos: placed[k],
                stopped: p3(x.pos),
                along,
                pose,
                at: c.at,
            });
        }

        // The crews out of their vehicles.
        let mut crew = Vec::new();
        let mut doors_open = Vec::new();
        for (k, u, _) in &working {
            let n = &c.needs[*k];
            let Some(role) = role_of(n.service) else {
                continue;
            };
            let van = vehicle_body(w, MoverId::Service(*u), 0.0);
            // Beside whom: an ambulance's casualty, the van's dog (not once
            // they are covered: the crew have finished with them).
            let with: Option<&CasualtyVisual> = match n.service {
                Service::Ambulance => n.for_who.and_then(|k| {
                    let a = c.casualties.get(k as usize)?.actor;
                    casualties.iter().find(|x| x.actor == a)
                }),
                // One van sees to every dog of the case (the simulation
                // sends one a case): its driver beside a hurt dog first.
                Service::AnimalRescue => {
                    let dogs = || {
                        casualties
                            .iter()
                            .filter(|x| matches!(x.actor, Actor::Dog(_)))
                            .filter(|x| x.pose != Pose::Covered)
                    };
                    dogs()
                        .find(|x| x.pose == Pose::Lying)
                        .or_else(|| dogs().next())
                }
                _ => None,
            }
            .filter(|x| x.pose != Pose::Covered);
            let behind = |side: f32| -> P3 {
                match van {
                    Some((p, h, _)) => {
                        let back = p.x - h.0 * 3.5;
                        let back_y = p.y - h.1 * 3.5;
                        P3 {
                            x: back - h.1 * side,
                            y: back_y + h.0 * side,
                            z: p.z,
                        }
                    }
                    None => p3(c.scene.pos),
                }
            };
            for i in 0..crew_of(n.service) {
                let side = if i == 0 { 1.0 } else { -1.0 };
                let (pos, facing, kneeling, who) = match (n.service, with) {
                    // Kneeling either side of the person (or the dog).
                    (Service::Ambulance | Service::AnimalRescue, Some(x)) => {
                        let p = at(x.pos, x.along, 0.0, side * BESIDE_MM as f32);
                        let f = (x.along.1 * side, -x.along.0 * side);
                        (p, f, true, Some(x.actor))
                    }
                    // The police: one at the scene, one at the tape.
                    (Service::Police, _) => {
                        let off = if i == 0 {
                            -6_000.0
                        } else {
                            -CORDON_MM as f32 + 2_000.0
                        };
                        let p = at(p3(c.scene.pos), along, off, -(TAPE_HALF_MM as f32) + 500.0);
                        (p, along, false, None)
                    }
                    // Otherwise at the back of their vehicle.
                    _ => {
                        let p = behind(side * 0.8);
                        let f = van.map(|(_, h, _)| (-h.0, -h.1)).unwrap_or(along);
                        (p, f, false, None)
                    }
                };
                crew.push(CrewVisual {
                    unit: *u,
                    role,
                    pos,
                    facing,
                    kneeling,
                    with: who,
                });
            }
            if n.service == Service::Ambulance && with.is_some() {
                doors_open.push(*u);
            }
        }
        // The tape where the traffic is held, while the police are there.
        let mut tapes = Vec::new();
        if police_here {
            let off = c.scene.off_mm;
            for d in [-CORDON_MM, CORDON_MM] {
                let mid = at(p3(a), dir, (off + d).clamp(0, len) as f32, 0.0);
                tapes.push(TapeVisual {
                    a: at(mid, dir, 0.0, TAPE_HALF_MM as f32),
                    b: at(mid, dir, 0.0, -(TAPE_HALF_MM as f32)),
                });
            }
        }
        out.push(SceneVisual {
            case: c.id,
            pos: p3(c.scene.pos),
            road: c.scene.road.clone(),
            casualties,
            crew,
            tapes,
            doors_open,
        });
    }
    out
}
