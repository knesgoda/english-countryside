//! T-31 at G4 (Section 63): "non-graphic fall/recovery visuals and
//! responders match incident state". The G2 street's collisions (a minor
//! injury, a serious one, someone killed, a dog hurt, a dog killed, and the
//! minor one with harm off) are run a second at a time, and at every second
//! the scene as drawn (`crate::scene`, and the frame's people, dogs and
//! emergency vehicles) is checked against the case record: everyone at the
//! scene drawn once and no one else, each shown as their state says, crews
//! out only while they are at work, the tape only while the police are
//! there, lights and doors as the vehicle's stage says, nothing left once
//! the scene is cleared, and drawing never changing the world.

use crate::scene::{
    self, crew_of, Pose, Role, SceneVisual, APART_M, CLEAR_OF_VEHICLE_M, SPREAD_MAX_M, TAPE_HALF_MM,
};
use crate::{frame, p3, ResidentLook, VisualFrame};
use ec_sim::acceptance::Check;
use ec_sim::emergency::{CasState, Hurt, NeedState, Service, Stage, CORDON_MM, TREAT_SERIOUS};
use ec_sim::model::*;
use ec_sim::t31g2::{self, G2};
use ec_sim::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{fmt_tick, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::Tick;
use std::collections::BTreeMap;

pub const SEED: u64 = t31g2::SEED;
const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;
/// Watched this long after the scene is cleared.
const AFTER: Tick = 10 * MIN;
/// Never watched longer than this.
const LONGEST: Tick = 6 * HOUR;

/// A collision on the G2 street.
#[derive(Clone, Debug)]
pub struct Scenario {
    pub name: &'static str,
    pub slug: &'static str,
    pub what: &'static str,
    pub harm: bool,
    pub scripted: Vec<Hurt>,
    pub at: Tick,
    pub into_road: Vec<Actor>,
    /// Who was hit, and the poses they should be drawn in, in order.
    pub hit: Actor,
    pub poses: Vec<Pose>,
}

/// The seven scenes.
pub fn scenarios(g: &G2) -> Vec<Scenario> {
    let (_, robin, tc) = g.hit;
    let robin = Actor::Resident(robin);
    let parent = Actor::Resident(g.family[0]);
    let dog = Actor::Dog(g.f.dog);
    let t_hit = tc - 3;
    vec![
        Scenario {
            name: "Minor injury",
            slug: "minor",
            what: "Robin steps out with no time to stop and is hurt, not badly",
            harm: true,
            scripted: vec![Hurt::Minor],
            at: t_hit,
            into_road: vec![robin],
            hit: robin,
            poses: vec![Pose::Sitting],
        },
        Scenario {
            name: "Serious injury",
            slug: "serious",
            what: "The same step-out and a serious injury",
            harm: true,
            scripted: vec![Hurt::Serious],
            at: t_hit,
            into_road: vec![robin],
            hit: robin,
            poses: vec![Pose::Lying, Pose::OnStretcher],
        },
        Scenario {
            name: "Killed",
            slug: "killed",
            what: "A parent steps out with no time to stop and is killed",
            harm: true,
            scripted: vec![Hurt::Fatal],
            at: g.family_t,
            into_road: vec![parent],
            hit: parent,
            poses: vec![Pose::Lying, Pose::Covered],
        },
        Scenario {
            name: "Three hurt at once",
            slug: "three",
            what: "The family of three step out together and all three are badly hurt; the county has two ambulances",
            harm: true,
            scripted: vec![Hurt::Serious; 3],
            at: g.family_t,
            into_road: g.family.iter().map(|r| Actor::Resident(*r)).collect(),
            hit: parent,
            poses: vec![Pose::Lying, Pose::OnStretcher],
        },
        Scenario {
            name: "Dog hurt",
            slug: "dog_hurt",
            what: "A dog gets out of its garden as the car arrives and is badly hurt",
            harm: true,
            scripted: vec![Hurt::Serious],
            at: g.dog_t,
            into_road: vec![dog],
            hit: dog,
            poses: vec![Pose::Lying],
        },
        Scenario {
            name: "Dog killed",
            slug: "dog_killed",
            what: "The same, and the dog is killed",
            harm: true,
            scripted: vec![Hurt::Fatal],
            at: g.dog_t,
            into_road: vec![dog],
            hit: dog,
            poses: vec![Pose::Lying, Pose::Covered],
        },
        Scenario {
            name: "Harm off",
            slug: "harm_off",
            what: "The minor-injury step-out with harm off",
            harm: false,
            scripted: vec![],
            at: t_hit,
            into_road: vec![robin],
            hit: robin,
            poses: vec![],
        },
    ]
}

/// What a watched run saw.
#[derive(Clone, Debug, Default)]
pub struct Watch {
    /// Each change of how someone at a scene is drawn: (tick, who, pose).
    pub changes: Vec<(Tick, Actor, Option<Pose>)>,
    /// Problems found at each second, by kind (first few kept).
    pub problems: BTreeMap<&'static str, (u64, Vec<String>)>,
    pub seconds: u64,
    /// Most crew out at once, and the roles seen.
    pub crew_most: usize,
    pub roles: Vec<Role>,
    pub tapes_seen: u64,
    pub doors_seen: u64,
    /// Drawn again from a save at each change: (tick, same).
    pub reopened: Vec<(Tick, bool)>,
    /// Saves for pictures: (name, tick, save).
    pub moments: Vec<(String, Tick, String)>,
    /// After the scene: what the one hit was doing (their frame look), and
    /// when the scene was cleared.
    pub after: Option<String>,
    pub cleared: Option<Tick>,
    pub impact: Option<Tick>,
    pub hashes_checked: u64,
    pub hash: u64,
}

impl Watch {
    fn problem(&mut self, kind: &'static str, t: Tick, what: String) {
        let e = self.problems.entry(kind).or_default();
        e.0 += 1;
        if e.1.len() < 3 {
            e.1.push(format!("{}: {what}", fmt_tick(t)));
        }
    }
}

/// The kinds of problem checked at every second.
pub const KINDS: [&str; 8] = [
    "everyone at the scene drawn once, in one place near where they stopped, clear of the vehicle and of each other, and no one else",
    "each drawn as their state says",
    "nobody hurt also drawn standing or walking",
    "crews out only while at work, beside who they see to",
    "tape only while the police are there, across the road at the cordon",
    "lights and doors as each vehicle's stage says",
    "drawing changes nothing",
    "nothing left once a scene is cleared",
];

fn start(g: &G2, sc: &Scenario) -> World {
    let mut w = g.f.w.clone();
    if sc.harm {
        w.submit(Command::SetHarm { on: true }).expect("harm on");
        w.emergency.scripted = sc.scripted.clone();
    }
    w.drive_now(g.f.driver, g.f.dest).expect("the drive");
    w.run_until(sc.at);
    for a in &sc.into_road {
        let speed = match a {
            Actor::Resident(_) => ec_sim::t31::STEP_SPEED,
            Actor::Dog(_) => ec_sim::t31::DOG_SPEED,
        };
        w.fault_into_road(*a, ec_sim::bodies::LANE_MM, speed, 3)
            .expect("into the road");
    }
    w
}

/// Runs a scene a second at a time; with `draw`, draws it at every second
/// and checks the drawing against the case.
pub fn watch(g: &G2, sc: &Scenario, draw: bool) -> (World, Watch) {
    let mut w = start(g, sc);
    let mut out = Watch::default();
    let mut last: BTreeMap<Actor, Pose> = BTreeMap::new();
    // Where each is drawn: one place for as long as they are at the scene.
    let mut placed: BTreeMap<Actor, (crate::P3, (f32, f32))> = BTreeMap::new();
    let mut shot: Vec<&'static str> = Vec::new();
    let end_cap = sc.at + LONGEST;
    loop {
        w.run_until(w.tick + 1);
        let t = w.tick;
        out.seconds += 1;
        if out.impact.is_none() {
            out.impact = w.emergency.cases.first().map(|c| c.at);
        }
        if out.cleared.is_none() {
            out.cleared = w.emergency.cases.first().and_then(|c| c.scene.cleared);
        }
        if draw {
            let hashed = out.seconds.is_multiple_of(60);
            let before = hashed.then(|| w.state_hash());
            let s = scene::scenes(&w);
            let f = frame(&w, 0.0);
            if let Some(h) = before {
                out.hashes_checked += 1;
                if w.state_hash() != h {
                    out.problem(KINDS[6], t, "the world's hash changed while drawing".into());
                }
            }
            check_frame(&w, &s, &f, &mut out);
            let mut now_at = BTreeMap::new();
            for x in s.iter().flat_map(|s| s.casualties.iter()) {
                if placed
                    .get(&x.actor)
                    .is_some_and(|(p, al)| scene::apart(*p, x.pos) > 0.001 || *al != x.along)
                {
                    out.problem(
                        KINDS[0],
                        t,
                        format!("{:?} moved while at the scene", x.actor),
                    );
                }
                now_at.insert(x.actor, (x.pos, x.along));
            }
            placed = now_at;
            // Pose changes (and a reopened save drawn the same at each).
            let mut now: BTreeMap<Actor, Pose> = BTreeMap::new();
            for x in s.iter().flat_map(|s| s.casualties.iter()) {
                now.insert(x.actor, x.pose);
            }
            let mut changed = false;
            for (a, p) in &now {
                if last.get(a) != Some(p) {
                    out.changes.push((t, *a, Some(*p)));
                    changed = true;
                }
            }
            for a in last.keys() {
                if !now.contains_key(a) {
                    out.changes.push((t, *a, None));
                    changed = true;
                }
            }
            let crew_now: usize = s.iter().map(|s| s.crew.len()).sum();
            if crew_now != out.crew_most && crew_now > 0 && out.crew_most == 0 {
                changed = true;
            }
            if changed {
                let again = World::load_string(&w.save_string()).expect("reopen");
                out.reopened.push((t, scene::scenes(&again) == s));
            }
            last = now;
            out.crew_most = out.crew_most.max(crew_now);
            for c in s.iter().flat_map(|s| s.crew.iter()) {
                if !out.roles.contains(&c.role) {
                    out.roles.push(c.role);
                }
            }
            out.tapes_seen += s.iter().filter(|s| !s.tapes.is_empty()).count() as u64;
            out.doors_seen += s.iter().filter(|s| !s.doors_open.is_empty()).count() as u64;
            // Moments for pictures: a minute into each new look.
            moments(&w, sc, &s, &mut shot, &mut out);
        }
        let done = match out.cleared {
            Some(c) => t >= c + AFTER,
            None => !sc.harm && t >= sc.at + 30 * MIN,
        };
        if done || t >= end_cap {
            break;
        }
    }
    // After the scene: what became of the one hit.
    let f = frame(&w, 0.0);
    out.after = Some(match sc.hit {
        Actor::Resident(r) => format!("{:?}", f.residents[r.index()].look),
        Actor::Dog(d) => {
            if w.dogs[d.index()].gone {
                "gone".into()
            } else if w.dog_away(d) {
                "at the vet".into()
            } else {
                "home".into()
            }
        }
    });
    if draw && !scene::scenes(&w).is_empty() {
        out.problem(
            KINDS[7],
            w.tick,
            "a scene still drawn after it was cleared".into(),
        );
    }
    out.hash = w.state_hash();
    (w, out)
}

/// Keeps a save a little after each look first appears, for pictures.
fn moments(
    w: &World,
    sc: &Scenario,
    s: &[SceneVisual],
    shot: &mut Vec<&'static str>,
    out: &mut Watch,
) {
    let Some(sv) = s.first() else {
        return;
    };
    let pose = sv
        .casualties
        .iter()
        .find(|x| x.actor == sc.hit)
        .map(|x| x.pose);
    // A crew beside the one hit (not the police first stopping).
    let crew = sv.crew.iter().any(|c| c.kneeling && c.with == Some(sc.hit));
    let tape = !sv.tapes.is_empty();
    let looks: [(&'static str, bool); 4] = [
        ("down", pose.is_some() && !crew),
        (
            "crew",
            crew && matches!(pose, Some(Pose::Sitting | Pose::Lying)),
        ),
        ("stretcher", pose == Some(Pose::OnStretcher)),
        ("covered", pose == Some(Pose::Covered) && tape),
    ];
    for (name, now) in looks {
        if now && !shot.contains(&name) {
            shot.push(name);
            out.moments
                .push((format!("{}_{name}", sc.slug), w.tick, w.save_string()));
        }
    }
}

/// The checks made at every second.
fn check_frame(w: &World, s: &[SceneVisual], f: &VisualFrame, out: &mut Watch) {
    let t = w.tick;
    let mut drawn: Vec<Actor> = Vec::new();
    // 1, 2: everyone at an open scene drawn once, as their state says.
    for c in w.emergency.cases.iter() {
        let sv = s.iter().find(|x| x.case == c.id);
        if !c.open() {
            if sv.is_some() {
                out.problem(KINDS[7], t, format!("{} cleared but drawn", c.id));
            }
            continue;
        }
        let Some(sv) = sv else {
            out.problem(KINDS[0], t, format!("{} open but not drawn", c.id));
            continue;
        };
        for (k, x) in c.casualties.iter().enumerate() {
            let here = matches!(x.state, CasState::Down | CasState::Died);
            let v: Vec<_> = sv
                .casualties
                .iter()
                .filter(|y| y.actor == x.actor)
                .collect();
            match (here, v.len()) {
                (true, 1) => {}
                (false, 0) => continue,
                (h, n) => {
                    out.problem(
                        KINDS[0],
                        t,
                        format!("{} {:?}: at the scene {h}, drawn {n} times", c.id, x.actor),
                    );
                    continue;
                }
            }
            let y = v[0];
            drawn.push(x.actor);
            if y.stopped != p3(x.pos) || scene::apart(y.pos, y.stopped) > SPREAD_MAX_M {
                out.problem(
                    KINDS[0],
                    t,
                    format!("{:?} drawn away from where they stopped", x.actor),
                );
            }
            let dog = matches!(x.actor, Actor::Dog(_));
            let hit = x.incident.is_some();
            let amb = c
                .needs
                .iter()
                .find(|n| n.service == Service::Ambulance && n.for_who == Some(k as u32));
            let ok = match y.pose {
                Pose::Covered => x.state == CasState::Died,
                Pose::Lying => {
                    hit && (x.state == CasState::Died
                        || x.hurt == Hurt::Serious
                        || (dog && x.hurt == Hurt::Minor))
                }
                Pose::Sitting => hit && !dog && x.hurt == Hurt::Minor,
                Pose::Kneeling => !hit || x.hurt == Hurt::Unhurt,
                Pose::OnStretcher => {
                    !dog && x.hurt == Hurt::Serious
                        && amb.is_some_and(|n| {
                            n.state == NeedState::Working
                                && n.arrived.is_some_and(|a| t >= a + TREAT_SERIOUS / 2)
                        })
                }
            };
            // Someone who died is not covered before a crew has seen them.
            let early_cover =
                y.pose == Pose::Covered && !dog && !amb.is_some_and(|n| n.arrived.is_some());
            if !ok || early_cover {
                out.problem(
                    KINDS[1],
                    t,
                    format!(
                        "{:?} {:?} {:?} drawn {:?}",
                        x.actor, x.hurt, x.state, y.pose
                    ),
                );
            }
        }
        let car = w
            .vehicle_body_at(c.vehicle, t)
            .map(|(f, r, _)| (p3(f), p3(r)));
        // Lying the way the vehicle was going (as its hold records it).
        let held = c.scene.held.iter().find(|h| h.mover == c.vehicle);
        if let (Some(h), Some((f, r))) = (held, car) {
            let way = (f.x - r.x, f.y - r.y);
            for x in &sv.casualties {
                if way.0 * x.along.0 + way.1 * x.along.1 < 0.0 {
                    let what = format!(
                        "{:?} lying against the way it went ({})",
                        x.actor, h.forward
                    );
                    out.problem(KINDS[1], t, what);
                }
            }
        }
        for (i, a) in sv.casualties.iter().enumerate() {
            if car.is_some_and(|(f, r)| scene::from_segment(a.pos, f, r) < CLEAR_OF_VEHICLE_M) {
                out.problem(
                    KINDS[0],
                    t,
                    format!("{:?} drawn under the vehicle", a.actor),
                );
            }
            for b in &sv.casualties[i + 1..] {
                if scene::apart(a.pos, b.pos) < APART_M {
                    out.problem(
                        KINDS[0],
                        t,
                        format!("{:?} drawn on top of {:?}", a.actor, b.actor),
                    );
                }
            }
        }
        // 4: crews out only while at work.
        let mut per: BTreeMap<ResponderId, usize> = BTreeMap::new();
        for cr in &sv.crew {
            *per.entry(cr.unit).or_default() += 1;
            let r = &w.emergency.responders[cr.unit.index()];
            let working = c
                .needs
                .iter()
                .any(|n| n.unit == Some(cr.unit) && n.state == NeedState::Working);
            if !(working && r.phase == Stage::OnScene && !r.arriving) {
                out.problem(KINDS[3], t, format!("{} out but not at work", r.name));
            }
            if cr.kneeling {
                let near = cr
                    .with
                    .and_then(|a| sv.casualties.iter().find(|x| x.actor == a));
                let d = near
                    .map(|x| ((x.pos.x - cr.pos.x).powi(2) + (x.pos.y - cr.pos.y).powi(2)).sqrt());
                if !d.is_some_and(|d| d < 1.5) {
                    out.problem(KINDS[3], t, format!("{} kneeling away from anyone", r.name));
                }
            }
        }
        for n in c.needs.iter().filter(|n| n.state == NeedState::Working) {
            let Some(u) = n.unit else { continue };
            let r = &w.emergency.responders[u.index()];
            if r.phase == Stage::OnScene && !r.arriving {
                let want = crew_of(n.service);
                let got = per.get(&u).copied().unwrap_or(0);
                if want != got {
                    out.problem(
                        KINDS[3],
                        t,
                        format!("{} at work with {got} out, not {want}", r.name),
                    );
                }
            }
        }
        // 5: the tape.
        let police = c.needs.iter().any(|n| {
            n.service == Service::Police
                && n.state == NeedState::Working
                && n.unit.is_some_and(|u| {
                    let r = &w.emergency.responders[u.index()];
                    r.phase == Stage::OnScene && !r.arriving
                })
        });
        if police != !sv.tapes.is_empty() {
            out.problem(
                KINDS[4],
                t,
                format!("police at work {police}, tapes {}", sv.tapes.len()),
            );
        }
        for tp in &sv.tapes {
            let mid = ((tp.a.x + tp.b.x) / 2.0, (tp.a.y + tp.b.y) / 2.0);
            let d = ((mid.0 - sv.pos.x).powi(2) + (mid.1 - sv.pos.y).powi(2)).sqrt();
            let l = ((tp.a.x - tp.b.x).powi(2) + (tp.a.y - tp.b.y).powi(2)).sqrt();
            if d > (CORDON_MM as f32 + 1_000.0) / 1000.0
                || (l - 2.0 * TAPE_HALF_MM as f32 / 1000.0).abs() > 0.01
            {
                out.problem(
                    KINDS[4],
                    t,
                    format!("tape {d:.1} m from the scene, {l:.2} m long"),
                );
            }
        }
        // 6: doors open only on an ambulance whose crew are with someone.
        for u in &sv.doors_open {
            let r = &w.emergency.responders[u.index()];
            let with = sv
                .crew
                .iter()
                .any(|cr| cr.unit == *u && cr.role == Role::Paramedic && cr.kneeling);
            if r.service != Service::Ambulance || !with {
                out.problem(
                    KINDS[5],
                    t,
                    format!("{} doors open with no one seen to", r.name),
                );
            }
        }
    }
    // Nobody drawn at a scene that is not open.
    for sv in s {
        if !w
            .emergency
            .cases
            .iter()
            .any(|c| c.id == sv.case && c.open())
        {
            out.problem(KINDS[7], t, format!("{} drawn but not open", sv.case));
        }
    }
    // 3: nobody hurt also drawn standing or walking.
    for a in &drawn {
        match a {
            Actor::Resident(r) => {
                let look = f.residents[r.index()].look;
                if look.shown() {
                    out.problem(
                        KINDS[2],
                        t,
                        format!("{a:?} drawn at the scene and as {look:?}"),
                    );
                }
            }
            Actor::Dog(d) => {
                if f.dogs.iter().any(|x| x.id == *d && !x.down) {
                    out.problem(
                        KINDS[2],
                        t,
                        format!("{a:?} drawn at the scene and out walking"),
                    );
                }
            }
        }
    }
    for r in f.residents.iter().filter(|r| r.look == ResidentLook::Down) {
        if !drawn.contains(&Actor::Resident(r.id)) {
            out.problem(
                KINDS[0],
                t,
                format!("{} down but not drawn at a scene", r.id),
            );
        }
    }
    // 6: lights as each vehicle's stage says.
    for sv in &f.services {
        let r = &w.emergency.responders[sv.id.index()];
        let home = r.job.as_ref().is_some_and(|j| j.home);
        if sv.blue != r.blue || sv.at_scene != (r.phase == Stage::OnScene) || (home && sv.blue) {
            out.problem(
                KINDS[5],
                t,
                format!(
                    "{}: drawn blue {} at scene {}, stage {:?}",
                    r.name, sv.blue, sv.at_scene, r.phase
                ),
            );
        }
    }
}

/// The report.
#[derive(Clone, Debug, Default)]
pub struct G4Report {
    pub seed: u64,
    pub checks: Vec<Check>,
    pub runs: Vec<(String, String, Vec<String>)>,
    pub snaps: Vec<(String, Tick, String)>,
}

fn check(name: &str, pass: bool, detail: String) -> Check {
    Check {
        name: name.into(),
        pass,
        detail,
    }
}

fn mins(t: Tick) -> String {
    format!("{}:{:02}", t / MIN, (t % MIN) * 60 / MIN)
}

pub fn report(seed: u64) -> G4Report {
    let g = t31g2::build(seed);
    let mut rep = G4Report {
        seed,
        ..Default::default()
    };
    let scs = scenarios(&g);
    let mut all: Vec<(Scenario, World, Watch)> = Vec::new();
    for sc in &scs {
        let (w, o) = watch(&g, sc, true);
        all.push((sc.clone(), w, o));
    }
    // 1. Each scene drawn as the case went.
    for (sc, w, o) in &all {
        let seq: Vec<Pose> = o
            .changes
            .iter()
            .filter(|(_, a, p)| *a == sc.hit && p.is_some())
            .filter_map(|(_, _, p)| *p)
            .collect();
        let first = o
            .changes
            .iter()
            .find(|(_, a, p)| *a == sc.hit && p.is_some())
            .map(|(t, _, _)| *t);
        let gone = o
            .changes
            .iter()
            .rev()
            .find(|(_, a, p)| *a == sc.hit && p.is_none())
            .map(|(t, _, _)| *t);
        let from_impact = match (first, o.impact) {
            (Some(f), Some(i)) => f <= i + 1,
            (None, _) => sc.poses.is_empty(),
            _ => false,
        };
        let story: Vec<String> = o
            .changes
            .iter()
            .map(|(t, a, p)| {
                format!(
                    "{} {} {}",
                    fmt_tick(*t),
                    w.actor_name(*a),
                    p.map(|p| p.label()).unwrap_or("no longer at the scene")
                )
            })
            .collect();
        rep.checks.push(check(
            &format!(
                "{}: drawn from the moment of impact as the case goes ({})",
                sc.name, sc.what
            ),
            seq == sc.poses && from_impact,
            format!(
                "{}; the scene cleared {}; afterwards: {}; {} seconds watched",
                if seq.is_empty() {
                    "nothing drawn".to_string()
                } else {
                    seq.iter()
                        .map(|p| p.label())
                        .collect::<Vec<_>>()
                        .join(", then ")
                },
                o.cleared.map(fmt_tick).unwrap_or("never".into()),
                o.after.clone().unwrap_or_default(),
                o.seconds
            ),
        ));
        let _ = gone;
        rep.runs
            .push((sc.name.to_string(), sc.what.to_string(), story));
        for m in &o.moments {
            rep.snaps.push(m.clone());
        }
    }
    // 2. Each kind of problem, over every second of every scene.
    let seconds: u64 = all.iter().map(|(_, _, o)| o.seconds).sum();
    for kind in KINDS {
        let (n, ex): (u64, Vec<String>) = all
            .iter()
            .filter_map(|(_, _, o)| o.problems.get(kind))
            .fold((0, vec![]), |(n, mut v), (k, e)| {
                v.extend(e.iter().cloned());
                (n + k, v)
            });
        rep.checks.push(check(
            &format!("At every second: {kind}"),
            n == 0,
            if n == 0 {
                format!("{seconds} seconds checked across the seven scenes")
            } else {
                format!("{n} problem(s): {}", ex.join("; "))
            },
        ));
    }
    // 3. The crews and the tape were seen at all.
    let roles: Vec<Role> = {
        let mut r: Vec<Role> = all.iter().flat_map(|(_, _, o)| o.roles.clone()).collect();
        r.sort();
        r.dedup();
        r
    };
    let tapes: u64 = all.iter().map(|(_, _, o)| o.tapes_seen).sum();
    let doors: u64 = all.iter().map(|(_, _, o)| o.doors_seen).sum();
    rep.checks.push(check(
        "Paramedics, police and the animal rescue crew are seen out at work; the tape and open ambulance doors are seen",
        roles.contains(&Role::Paramedic)
            && roles.contains(&Role::Officer)
            && roles.contains(&Role::AnimalRescue)
            && tapes > 0
            && doors > 0,
        format!(
            "roles seen {roles:?}; seconds with tape {tapes}; seconds with doors open {doors}"
        ),
    ));
    // 4. Reopened at each change: drawn the same.
    let reopened: Vec<(Tick, bool)> = all
        .iter()
        .flat_map(|(_, _, o)| o.reopened.clone())
        .collect();
    rep.checks.push(check(
        "Saved and reopened at every change of the scene, it is drawn the same",
        !reopened.is_empty() && reopened.iter().all(|(_, s)| *s),
        format!(
            "{} reopenings, {} drawn differently",
            reopened.len(),
            reopened.iter().filter(|(_, s)| !*s).count()
        ),
    ));
    // 5. Drawing changes nothing: the killed scene run without drawing.
    let k = all
        .iter()
        .find(|(s, _, _)| s.slug == "killed")
        .expect("killed");
    let (_, plain) = watch(&g, &k.0, false);
    let hashes: u64 = all.iter().map(|(_, _, o)| o.hashes_checked).sum();
    rep.checks.push(check(
        "Drawing every second changes nothing: the same world as when nothing is drawn",
        plain.hash == k.2.hash && hashes > 0,
        format!(
            "killed scene drawn every second {:016x}, not drawn {:016x}; the hash also checked before and after drawing {hashes} times",
            k.2.hash, plain.hash
        ),
    ));
    // 6. After the scene: the minor injury walks on, the others are where
    // the case put them.
    let after = |slug: &str| {
        all.iter()
            .find(|(s, _, _)| s.slug == slug)
            .and_then(|(_, _, o)| o.after.clone())
            .unwrap_or_default()
    };
    let minor = all
        .iter()
        .find(|(s, _, _)| s.slug == "minor")
        .expect("minor");
    let walked = minor
        .2
        .changes
        .iter()
        .rev()
        .find(|(_, a, p)| *a == minor.0.hit && p.is_none())
        .map(|(t, _, _)| *t);
    let treated = minor.1.emergency.cases.first().and_then(|c| {
        c.needs
            .iter()
            .find(|n| n.service == Service::Ambulance)
            .and_then(|n| n.arrived)
    });
    rep.checks.push(check(
        "Recovery: the minor injury gets up when the crew are done and goes on; the serious one leaves in the ambulance; the killed are not drawn again",
        walked.zip(treated).is_some_and(|(w, a)| w >= a)
            && after("serious") != "Walking"
            && after("killed") == "Gone",
        format!(
            "minor: up and on at {} ({} after the ambulance pulled up), then {}; serious: {}; killed: {}; dog hurt: {}; dog killed: {}",
            walked.map(fmt_tick).unwrap_or("never".into()),
            walked.zip(treated).map(|(w, a)| mins(w.saturating_sub(a))).unwrap_or_default(),
            after("minor"),
            after("serious"),
            after("killed"),
            after("dog_hurt"),
            after("dog_killed")
        ),
    ));
    rep
}

pub fn markdown(rep: &G4Report, build: &str, wall: &str) -> String {
    let mut s = String::new();
    s.push_str("# T-31 at G4: the collision scene, drawn as the case goes\n\n");
    s.push_str(&format!(
        "Build {build}; seed {:#x}; {wall}. `cargo run --release -p ec_headless -- t31g4`. The G2 street's collisions run a second at a time; at every second the scene as drawn (`ec_placeholder_view::scene`, and the frame's people, dogs and emergency vehicles) is checked against the case record. Non-graphic: people sit, lie, kneel, go onto the stretcher or are covered; no injury is drawn.\n\n",
        rep.seed
    ));
    let pass = rep.checks.iter().filter(|c| c.pass).count();
    s.push_str(&format!(
        "**{pass} of {} checks pass.**\n\n",
        rep.checks.len()
    ));
    for c in &rep.checks {
        s.push_str(&format!(
            "- **{}** {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    s.push_str("\n## Each scene as drawn\n");
    for (name, what, story) in &rep.runs {
        s.push_str(&format!("\n### {name}\n\n{what}.\n\n"));
        if story.is_empty() {
            s.push_str("- Nothing drawn at any second.\n");
        }
        for l in story {
            s.push_str(&format!("- {l}\n"));
        }
    }
    s.push_str("\n## Saves for pictures\n\n");
    s.push_str("Open one with `EC_LOAD=<save> EC_PAUSED=1 EC_CAM=x,y,dist cargo run --release -p ec_game -- --blank` (the scene's place below; Ctrl+F6 for the gentle look).\n\n");
    for (name, t, save) in &rep.snaps {
        let at = World::load_string(save)
            .ok()
            .and_then(|w| w.emergency.cases.first().map(|c| c.scene.pos))
            .map(|p| {
                format!(
                    ", the scene at ({:.1}, {:.1}) m",
                    p.x as f64 / 1000.0,
                    p.y as f64 / 1000.0
                )
            })
            .unwrap_or_default();
        s.push_str(&format!(
            "- `t31g4_{name}.ecsave` at {}{at}\n",
            fmt_tick(*t)
        ));
    }
    s
}
