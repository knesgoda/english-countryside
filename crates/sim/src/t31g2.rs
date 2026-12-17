//! T-31 G2 part 1: injuries and the emergency response (SYS-27 COL-02/03).
//!
//! The T-31 street with harm on (COL-06). The G1 set-ups (someone steps out
//! with no time to stop, a dog gets out of its garden) now hurt people and
//! dogs, a 999 call goes in a minute later, and the county's vehicles come
//! from beyond the map edge along the village roads. Outcomes are scripted
//! per scenario (the fixture hook) so that every path is shown; the drawn
//! outcome is checked separately against the published curves.
//!
//! Added to the G1 street: a family of three in a cottage further east, a
//! neighbour east of the scene with a car (traffic the other way), and a
//! section of the main street between the scene and the county road that
//! can be closed for works.

use crate::acceptance::Check;
use crate::emergency::{risk, Hurt, NeedState, Service, REPORT};
use crate::geo::EdgeKind;
use crate::model::*;
use crate::responders::{mobilise, BLUE_LEG};
use crate::settlement::MemberSpec;
use crate::t31::{self, Fixture};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{fmt_tick, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};

pub const SEED: u64 = t31::T31_SEED;
const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;
const DAY: Tick = TICKS_PER_DAY;
/// Watched a second at a time for this long after the set-up (and while
/// any emergency vehicle is on the map).
const WATCH: Tick = 2 * HOUR;
/// How long the road is closed in the works scenario (minutes).
const WORKS_MIN: u32 = 30;

/// The G2 street: the G1 fixture and what was added to it.
#[derive(Clone)]
pub struct G2 {
    pub f: Fixture,
    /// The G1 no-time-to-stop cottage: (x m, who lives there, the tick the
    /// car reaches their doorway).
    pub hit: (i64, ResidentId, Tick),
    /// Two adults and a child, and their cottage's x (m).
    pub family: Vec<ResidentId>,
    pub family_x: i64,
    /// Stepping out this tick, the family have no time to get out of the
    /// way.
    pub family_t: Tick,
    /// A neighbour west of the scene who has driven to the towns, their
    /// car, and their home (they come home the other way).
    pub oncoming: ResidentId,
    pub oncoming_car: VehicleId,
    pub oncoming_home: PlaceId,
    /// The dog's step-out tick (G1 scenario 4).
    pub dog_t: Tick,
    /// A section of the main street between the county road and the scene.
    pub works_edge: EdgeId,
}

fn add_cash(w: &mut World, h: HouseholdId, pence: i64) {
    w.households[h.index()].cash_p += pence;
    w.ledger.push(ec_sim_economy::ledger::LedgerEntry {
        tick: w.tick,
        ledger: ec_sim_economy::ledger::Ledger::Money,
        from: ec_sim_economy::ledger::Account::External,
        to: ec_sim_economy::ledger::Account::Household(h),
        amount: pence,
        reason: "savings brought from the region".into(),
        reference: None,
    });
}

pub fn build(seed: u64) -> G2 {
    let mut f = t31::build(seed);
    let w = &mut f.w;
    // A family in a cottage east of the row.
    let family_x = -100;
    w.submit(Command::PlaceBuilding {
        def: "ec.cottage".into(),
        front: PosMm::new(family_x * 1000, 6_000, 0),
        rot: 0,
    })
    .expect("the family's cottage");
    let b = BuildingId(w.buildings.len() as u32 - 1);
    let home = w
        .places
        .iter()
        .find(|p| p.building == b)
        .map(|p| p.id)
        .expect("the family's door");
    let first = w.residents.len() as u32;
    let member = |given: &str, age| MemberSpec {
        given: given.into(),
        age,
        job: None,
        sociable: Some(0),
    };
    w.submit(Command::InviteHousehold {
        home,
        surname: "Fairley".into(),
        members: vec![member("Sam", 41), member("Alex", 39), member("Poppy", 9)],
        kin: None,
    })
    .expect("the family");
    let family: Vec<ResidentId> = (0..3).map(|k| ResidentId(first + k)).collect();
    // The neighbour at the west end of the row gets a car and drives to
    // the towns.
    let (_, oncoming) = f.north[0];
    let h = w.resident(oncoming).household;
    add_cash(w, h, 400_000);
    let oncoming_home = w.households[h.index()].home;
    let oncoming_car = w.buy_car(h, oncoming_home);
    w.drive_now(oncoming, f.dest).expect("to the towns");
    // On once the family are in and the neighbour is in the towns.
    let mut t = w.tick;
    while family
        .iter()
        .any(|r| w.resident(*r).state != ResState::At(home))
        || w.resident(oncoming).state != ResState::At(f.dest)
    {
        t += MIN;
        w.run_until(t);
        assert!(t < f.t0 + 3 * HOUR, "the family never got home");
    }
    // Start on the next quarter hour.
    let t0 = t.div_ceil(15 * MIN) * 15 * MIN;
    w.run_until(t0);
    f.t0 = t0;
    let works_edge = {
        let g = &f.w.graph;
        g.edges
            .iter()
            .find(|e| {
                let (a, b) = (g.node(e.a).pos, g.node(e.b).pos);
                !e.removed
                    && e.kind == EdgeKind::Street
                    && a.y.abs() < 1_000
                    && b.y.abs() < 1_000
                    && a.x.min(b.x) <= 200_000
                    && a.x.max(b.x) >= 200_000
            })
            .map(|e| e.id)
            .expect("the main street at 200 m")
    };
    let (hit, family_t, dog_t) = moments(&f, &family, family_x);
    G2 {
        f,
        hit,
        family,
        family_x,
        family_t,
        oncoming,
        oncoming_car,
        oncoming_home,
        dog_t,
        works_edge,
    }
}

/// When Robin, the family and the dog step out on the driver's way (for a
/// street that changed, work them out again).
pub fn moments(
    f: &Fixture,
    family: &[ResidentId],
    family_x: i64,
) -> ((i64, ResidentId, Tick), Tick, Tick) {
    let hit = no_time_to_stop(f);
    let track = t31::free_drive(f);
    let tf = t31::reaches(&track, family_x * 1000);
    let family_t = (1..8)
        .map(|lead| tf - lead)
        .find(|&t| {
            let set = step_out_all(family.iter().map(|r| Actor::Resident(*r)).collect());
            let (o, _) = t31::run(f, "", "", t, &set, None, false);
            o.incidents.len() == 3 && o.incidents.iter().all(|i| i.rel_mm_s > 11_000)
        })
        .expect("a moment the family have no time to get out of the way");
    let dog_t = t31::reaches(&track, f.dog_x * 1000) - 2;
    (hit, family_t, dog_t)
}

/// The cottage where the car reaches someone stepping out before the
/// driver can react: (x in metres, who lives there, when the car reaches
/// their doorway).
pub fn no_time_to_stop(f: &Fixture) -> (i64, ResidentId, Tick) {
    let track = t31::free_drive(f);
    for (x, rid) in &f.north {
        let t = t31::reaches(&track, x * 1000);
        let set = t31::step_out(
            Actor::Resident(*rid),
            crate::bodies::LANE_MM,
            t31::STEP_SPEED,
            3,
        );
        let (o, _) = t31::run(f, "", "", t - 3, &set, None, false);
        if o.incidents.first().is_some_and(|i| !i.sampled) {
            return (*x, *rid, t);
        }
    }
    panic!("a cottage where the car has no time to stop")
}

fn step_out_all(who: Vec<Actor>) -> impl Fn(&mut World) {
    move |w: &mut World| {
        for a in &who {
            let speed = match a {
                Actor::Resident(_) => t31::STEP_SPEED,
                Actor::Dog(_) => t31::DOG_SPEED,
            };
            w.fault_into_road(*a, crate::bodies::LANE_MM, speed, 3)
                .unwrap_or_else(|e| panic!("into the road: {e}"));
        }
    }
}

/// Something done to the world during a scenario.
#[derive(Clone, Debug)]
pub enum Act {
    /// Into the road without looking (people or a dog).
    StepOut(Vec<Actor>),
    /// Someone drives somewhere.
    Drive(ResidentId, PlaceId),
    /// A section of road closed for works for so many minutes.
    Works(EdgeId, u32),
    /// A car's driver goes at this speed (mm/s) for the rest of the drive.
    Speed(VehicleId, i64),
    /// A car's driver stops looking at the road.
    NotLooking(VehicleId),
}

pub(crate) fn apply_act(w: &mut World, a: &Act) {
    match a {
        Act::StepOut(who) => step_out_all(who.clone())(w),
        Act::Drive(r, p) => w.drive_now(*r, *p).expect("the drive"),
        Act::Speed(v, s) => w.speed_up(*v, *s).expect("faster"),
        Act::NotLooking(v) => w.stop_looking(*v),
        Act::Works(e, m) => {
            w.submit(Command::ScheduleWorks {
                edge: *e,
                minutes: *m,
                label: "Road closed".into(),
            })
            .expect("the works");
        }
    }
}

/// A scenario: the drive at `t0`, then the acts in order.
#[derive(Clone, Debug)]
pub struct Plan {
    pub name: &'static str,
    pub what: &'static str,
    pub harm: bool,
    pub scripted: Vec<Hurt>,
    pub acts: Vec<(Tick, Act)>,
    /// A copy of the world is kept at this tick (mid-stay checks).
    pub peek: Option<Tick>,
    pub end: Tick,
}

/// How a run is split up.
#[derive(Clone, Debug)]
pub enum Split {
    /// A second at a time while watched, else a minute at a time (with
    /// samples and checks at each step).
    Seconds,
    /// One jump from each act to the next.
    Jump,
    /// Jumps, saved and loaded at each of these ticks.
    Saves(Vec<Tick>),
}

pub struct Run {
    pub w: World,
    pub peek: Option<World>,
    /// Vehicles on the map at each watched second: (tick, mover, front).
    pub movers: Vec<(Tick, MoverId, PosMm)>,
    /// Where those hit are at each watched second (None: not on the map).
    pub bodies: Vec<(Tick, Actor, Option<PosMm>)>,
    /// The first broken invariant, if any.
    pub violations: Vec<String>,
    /// A save when the first crew get to work at the scene (an ambulance
    /// crew, when one comes).
    pub snap: Option<(Tick, String)>,
    snap_amb: Option<(Tick, String)>,
    pub hash: u64,
}

pub fn play(g: &G2, p: &Plan, split: &Split) -> Run {
    let mut w = g.f.w.clone();
    if p.harm {
        w.submit(Command::SetHarm { on: true }).expect("harm on");
        w.emergency.scripted = p.scripted.clone();
    }
    w.drive_now(g.f.driver, g.f.dest).expect("the drive");
    let watch_to = p.acts.first().map(|a| a.0).unwrap_or(0) + WATCH;
    let saves = match split {
        Split::Saves(v) => v.clone(),
        _ => vec![],
    };
    let mut run = Run {
        w: World::blank(0),
        peek: None,
        movers: vec![],
        bodies: vec![],
        violations: vec![],
        snap: None,
        snap_amb: None,
        hash: 0,
    };
    let (mut i, mut j) = (0, 0);
    loop {
        while i < p.acts.len() && p.acts[i].0 <= w.tick {
            apply_act(&mut w, &p.acts[i].1);
            i += 1;
        }
        while j < saves.len() && saves[j] <= w.tick {
            w = World::load_string(&w.save_string()).expect("load");
            j += 1;
        }
        if p.peek == Some(w.tick) {
            run.peek = Some(w.clone());
        }
        if w.tick >= p.end {
            break;
        }
        let mut to = p.end;
        if i < p.acts.len() {
            to = to.min(p.acts[i].0);
        }
        if j < saves.len() {
            to = to.min(saves[j]);
        }
        if let Some(k) = p.peek.filter(|k| *k > w.tick) {
            to = to.min(k);
        }
        match split {
            Split::Jump | Split::Saves(_) => w.run_until(to),
            Split::Seconds => {
                let busy = w
                    .emergency
                    .responders
                    .iter()
                    .any(|r| w.traffic.mover(MoverId::Service(r.id)).is_some());
                let step = if w.tick < watch_to || busy { 1 } else { MIN };
                let t = (w.tick + step).min(to);
                w.run_until(t);
                sample(&mut run, &w, step == 1);
            }
        }
    }
    run.hash = w.state_hash();
    if let Some(a) = run.snap_amb.take() {
        run.snap = Some(a);
    }
    if run.violations.is_empty() {
        run.violations = w.check_invariants();
    }
    run.w = w;
    run
}

fn sample(run: &mut Run, w: &World, fine: bool) {
    let t = w.tick;
    if run.violations.is_empty() {
        let v = w.check_invariants();
        if !v.is_empty() {
            run.violations = v
                .into_iter()
                .map(|x| format!("{}: {x}", fmt_tick(t)))
                .collect();
        }
    }
    // The picture: an ambulance crew at work if one comes, else the first
    // crew at work.
    let working = |s: Option<Service>| {
        w.emergency.cases.iter().any(|c| {
            c.needs
                .iter()
                .any(|n| n.state == NeedState::Working && s.is_none_or(|s| n.service == s))
        })
    };
    if run.snap_amb.is_none() && working(Some(Service::Ambulance)) {
        run.snap_amb = Some((t, w.save_string()));
    }
    if run.snap.is_none() && working(None) {
        run.snap = Some((t, w.save_string()));
    }
    if !fine {
        return;
    }
    for m in &w.traffic.movers {
        if let Some((front, _, _)) = w.vehicle_body_at(m.id, t) {
            run.movers.push((t, m.id, front));
        }
    }
    for c in &w.emergency.cases {
        for x in &c.casualties {
            if x.incident.is_some() {
                run.bodies.push((t, x.actor, w.actor_body_at(x.actor, t)));
            }
        }
    }
}

// ------------------------------------------------------------ helpers

pub(crate) fn note_at(w: &World, ci: usize, needle: &str) -> Option<Tick> {
    w.emergency
        .cases
        .get(ci)?
        .notes
        .iter()
        .find(|n| n.text.contains(needle))
        .map(|n| n.at)
}

pub(crate) fn mins(t: Tick) -> String {
    format!("{}:{:02}", t / MIN, t % MIN)
}

fn services(w: &World, ci: usize) -> Vec<Service> {
    w.emergency
        .cases
        .get(ci)
        .map(|c| c.needs.iter().map(|n| n.service).collect())
        .unwrap_or_default()
}

/// Rounded up, so that `mph10` of it is the whole mph again (rounded down
/// it read 19.9 mph for 20, a tenth of a mph off the curve's points).
fn mph_mm_s(mph: i64) -> i64 {
    (mph * 1_609_344 + 3599) / 3600
}

/// The fronts of `id` at watched seconds.
pub(crate) fn track_of(run: &Run, id: MoverId) -> Vec<(Tick, PosMm)> {
    run.movers
        .iter()
        .filter(|(_, m, _)| *m == id)
        .map(|(t, _, p)| (*t, *p))
        .collect()
}

/// It never jumps: from one watched second to the next it moves no further
/// than it can drive in a second. Also: always on the main street.
fn drives_smoothly(tr: &[(Tick, PosMm)]) -> Result<(), String> {
    for w in tr.windows(2) {
        let ((t0, p0), (t1, p1)) = (w[0], w[1]);
        if t1 == t0 + 1 && p0.dist_mm(p1) > crate::transport::CAR_MM_PER_TICK + 500 {
            return Err(format!(
                "moved {} mm in a second at {}",
                p0.dist_mm(p1),
                fmt_tick(t1)
            ));
        }
    }
    if let Some((t, p)) = tr.iter().find(|(_, p)| p.y.abs() > 4_000) {
        return Err(format!("off the street at {} ({:?})", fmt_tick(*t), p));
    }
    Ok(())
}

pub(crate) fn check(name: &str, pass: bool, detail: String) -> Check {
    Check {
        name: name.into(),
        pass,
        detail,
    }
}

// ------------------------------------------------------------ the report

/// Impact speed (mph), and the odds (per thousand) of serious injury or
/// worse and of death at age 30 and at age 70.
pub type OddsRow = (i64, (i64, i64), (i64, i64));

#[derive(Default)]
pub struct G2Report {
    pub seed: u64,
    pub checks: Vec<Check>,
    /// Each scenario: name, what happens, the case lines and notes.
    pub timelines: Vec<(String, String, Vec<String>)>,
    /// The odds table: mph, then (severe, death) per thousand at 30 and at
    /// 70.
    pub odds: Vec<OddsRow>,
    /// Saves for screenshots: (slug, tick, save).
    pub snaps: Vec<(String, Tick, String)>,
    pub notes: Vec<String>,
}

pub(crate) fn timeline(w: &World) -> Vec<String> {
    let mut v = Vec::new();
    for c in &w.emergency.cases {
        v.push(w.case_line(c));
        for n in &c.notes {
            v.push(format!("  {} {}", fmt_tick(n.at), n.text));
        }
    }
    v
}

pub(crate) fn keep(rep: &mut G2Report, bad: &mut Vec<String>, name: &str, what: &str, run: &Run) {
    rep.timelines
        .push((name.to_string(), what.to_string(), timeline(&run.w)));
    if let Some((t, s)) = &run.snap {
        let slug: String = name
            .to_lowercase()
            .chars()
            .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
            .collect();
        rep.snaps.push((slug, *t, s.clone()));
    }
    for v in &run.violations {
        bad.push(format!("{name}: {v}"));
    }
}

pub fn report(seed: u64) -> G2Report {
    let g = build(seed);
    let mut rep = G2Report {
        seed,
        ..Default::default()
    };
    let (hx, robin, tc) = g.hit;
    let robin_a = Actor::Resident(robin);
    let t_hit = tc - 3;
    let ambulance = MoverId::Service(ResponderId(0));
    rep.notes.push(format!(
        "Set-ups: the driver sets off at {}; Robin steps out at the cottage at {hx} m at {} (the car reaches their door at {}); the family at {} m step out at {}; the dog at {}; the road at 200 m is closed for {WORKS_MIN} min in the works scenario.",
        fmt_tick(g.f.t0),
        fmt_tick(t_hit),
        fmt_tick(tc),
        g.family_x,
        fmt_tick(g.family_t),
        fmt_tick(g.dog_t)
    ));
    let mut bad: Vec<String> = Vec::new();

    // ---------------------------------------------------------- A minor
    let plan_a = Plan {
        name: "Minor injury",
        what: "Robin steps out with no time to stop and is hurt, not badly; a neighbour drives home from the towns 5 minutes later, the other way along the street",
        harm: true,
        scripted: vec![Hurt::Minor],
        acts: vec![
            (t_hit, Act::StepOut(vec![robin_a])),
            (t_hit + 5 * MIN, Act::Drive(g.oncoming, g.oncoming_home)),
        ],
        peek: None,
        end: t_hit + 4 * HOUR,
    };
    let a = play(&g, &plan_a, &Split::Seconds);
    {
        let w = &a.w;
        let c = w.emergency.cases.first();
        let hurt: Vec<(Actor, Hurt)> = c
            .map(|c| {
                c.casualties
                    .iter()
                    .filter(|x| x.incident.is_some())
                    .map(|x| (x.actor, x.hurt))
                    .collect()
            })
            .unwrap_or_default();
        let call = c.and_then(|c| c.reported);
        let ok = w.emergency.cases.len() == 1
            && hurt == vec![(robin_a, Hurt::Minor)]
            && c.is_some_and(|c| call == Some(c.at + REPORT))
            && services(w, 0) == vec![Service::Ambulance];
        rep.checks.push(check(
            "Minor injury: one case, a 999 call a minute after the impact, an ambulance and nothing else",
            ok,
            format!(
                "{} case(s); hurt {:?}; impact {}, call {}; asked for {:?}",
                w.emergency.cases.len(),
                hurt.iter().map(|(_, h)| h.label()).collect::<Vec<_>>(),
                c.map(|c| fmt_tick(c.at)).unwrap_or_default(),
                call.map(fmt_tick).unwrap_or_default(),
                services(w, 0)
            ),
        ));
        // From beyond the edge, along the roads.
        let tr = track_of(&a, ambulance);
        let gate = w
            .bus_times()
            .boundary
            .map(|n| w.graph.node(n).pos)
            .expect("a boundary");
        let first = tr.first().map(|(_, p)| p.dist_mm(gate));
        let smooth = drives_smoothly(&tr);
        let driven = w.emergency.responders[0].driven_m;
        rep.checks.push(check(
            "The ambulance comes from beyond the map edge along the village roads, and never jumps",
            first.is_some_and(|d| d <= 15_000) && smooth.is_ok() && driven > 0,
            format!(
                "first seen {} m from the county road's end of the street; {} seconds on the map, {}; {} m driven in the village",
                first.unwrap_or(-1000) / 1000,
                tr.len(),
                smooth
                    .clone()
                    .err()
                    .unwrap_or_else(|| "on the street and at most a car's speed every second".into()),
                driven
            ),
        ));
        // Response time.
        let n = c.and_then(|c| c.needs.first());
        let arrived = n.and_then(|n| n.arrived);
        let resp = match (call, arrived) {
            (Some(c), Some(a)) => Some(a - c),
            _ => None,
        };
        let least = mobilise(Service::Ambulance) + BLUE_LEG;
        rep.checks.push(check(
            "Response time runs from the call to the ambulance pulling up at the scene",
            resp.is_some_and(|r| r >= least && r < least + 10 * MIN)
                && w.emergency.stats.response_ticks == resp.unwrap_or(0),
            format!(
                "{} min (getting going {} min, the county road on blue lights {} min, then the village roads); NHS England, April 2026: Category 1 mean 7:40, Category 2 mean 24:27",
                resp.map(mins).unwrap_or_default(),
                mobilise(Service::Ambulance) / MIN,
                BLUE_LEG / MIN
            ),
        ));
        // Held where they fell, then home on foot.
        let treated = note_at(w, 0, "treated");
        let hit_at = c.map(|c| c.at).unwrap_or(0);
        let held: Vec<PosMm> = a
            .bodies
            .iter()
            .filter(|(t, x, _)| *x == robin_a && *t > hit_at + 1 && Some(*t) < treated)
            .filter_map(|(_, _, p)| *p)
            .collect();
        let still = !held.is_empty() && held.iter().all(|p| *p == held[0]);
        let home = w.households[w.resident(robin).household.index()].home;
        let at_home = w.resident(robin).state == ResState::At(home);
        rep.checks.push(check(
            "The person hurt stays where they fell until the crew are done, then walks home",
            still && at_home && treated.is_some() && w.emergency.stats.admitted == 0,
            format!(
                "{} seconds in the road at {:?} m; treated {}; now {}",
                held.len(),
                held.first().map(|p| (p.x / 1000, p.y / 1000)),
                treated.map(fmt_tick).unwrap_or_default(),
                if at_home { "at home" } else { "not at home" }
            ),
        ));
        // The car stays, then drives on.
        let cleared = c.and_then(|c| c.scene.cleared);
        let car_tr = track_of(&a, MoverId::Car(g.f.car));
        let stood: Vec<&(Tick, PosMm)> = car_tr
            .iter()
            .filter(|(t, _)| *t > hit_at + 5 && Some(*t) < cleared)
            .collect();
        let car_still = !stood.is_empty() && stood.iter().all(|(_, p)| *p == stood[0].1);
        let moved_after = car_tr
            .iter()
            .any(|(t, p)| Some(*t) > cleared && stood.first().is_some_and(|s| *p != s.1));
        let arrived_towns = w.resident(g.f.driver).state == ResState::At(g.f.dest);
        rep.checks.push(check(
            "The car that hit them stays where it stopped until the scene is cleared, then drives on",
            car_still && moved_after && arrived_towns,
            format!(
                "stood {} seconds; scene cleared {}; the driver {}",
                stood.len(),
                cleared.map(fmt_tick).unwrap_or_default(),
                if arrived_towns {
                    "got to the towns"
                } else {
                    "did not get to the towns"
                }
            ),
        ));
        // The other way.
        let on_tr = track_of(&a, MoverId::Car(g.oncoming_car));
        let scene_x = c.map(|c| c.scene.pos.x).unwrap_or(0);
        // Standing on the village street (not while still on the county
        // road, where it is drawn at the street's end).
        let waited: Vec<(Tick, PosMm)> = on_tr
            .windows(2)
            .filter(|p| p[0].1 == p[1].1 && Some(p[1].0) < cleared && p[1].1.x.abs() < 290_000)
            .map(|p| p[1])
            .collect();
        let short = waited.first().map(|(_, p)| p.x - scene_x).unwrap_or(0);
        let on_after = on_tr.iter().any(|(t, _)| Some(*t) > cleared)
            && w.resident(g.oncoming).state == ResState::At(g.oncoming_home);
        let incidents = w.contact.incidents.len();
        rep.checks.push(check(
            "Traffic the other way stops short of the scene and goes on once it is cleared; nobody else is hit",
            waited.len() > 60
                && short >= crate::emergency::CORDON_MM - 1_000
                && on_after
                && incidents == 1,
            format!(
                "waited {} s with its front {} m from the scene; drove on home after it cleared: {}; {} contact(s) in all",
                waited.len(),
                short / 1000,
                if on_after { "yes" } else { "no" },
                incidents
            ),
        ));
    }
    keep(&mut rep, &mut bad, plan_a.name, plan_a.what, &a);

    // ---------------------------------------------------------- B serious
    let plan_b = Plan {
        name: "Serious injury",
        what: "The same step-out and a serious injury: ambulance and police, hospital, home again",
        harm: true,
        scripted: vec![Hurt::Serious],
        acts: vec![(t_hit, Act::StepOut(vec![robin_a]))],
        peek: Some(t_hit + 2 * DAY),
        end: t_hit + 12 * DAY,
    };
    let b = play(&g, &plan_b, &Split::Seconds);
    {
        let w = &b.w;
        let c = w.emergency.cases.first();
        let sv = services(w, 0);
        let both = c.is_some_and(|c| c.needs.iter().all(|n| n.arrived.is_some()));
        let took = note_at(w, 0, "to hospital");
        rep.checks.push(check(
            "Serious injury: an ambulance and the police come; the ambulance takes them to hospital",
            sv == vec![Service::Ambulance, Service::Police] && both && took.is_some(),
            format!(
                "{}; to hospital {}",
                c.map(|c| c
                    .needs
                    .iter()
                    .map(|n| format!(
                        "{} after {} min",
                        n.service.label(),
                        n.arrived
                            .zip(c.reported)
                            .map(|(a, r)| mins(a - r))
                            .unwrap_or_default()
                    ))
                    .collect::<Vec<_>>()
                    .join(", "))
                    .unwrap_or_default(),
                took.map(fmt_tick).unwrap_or_default()
            ),
        ));
        let p = b.peek.as_ref().expect("the mid-stay world");
        let h = p.resident(robin).household;
        let away = matches!(p.resident(robin).state, ResState::Care { .. });
        let not_counted = !p.present_members(h).contains(&robin);
        let off_map =
            p.care_pos_at(robin, p.tick).is_none() && p.actor_body_at(robin_a, p.tick).is_none();
        rep.checks.push(check(
            "In hospital they are away from home: not counted at home and not on the map",
            away && not_counted && off_map,
            format!(
                "at {}: {}; {}",
                fmt_tick(p.tick),
                p.care_line(robin_a).unwrap_or_default(),
                if not_counted {
                    "not counted at home"
                } else {
                    "still counted at home"
                }
            ),
        ));
        let admitted = note_at(w, 0, "admitted");
        let ready = note_at(w, 0, "ready to come home");
        let home_t = note_at(w, 0, "brought home");
        let home = w.households[w.resident(robin).household.index()].home;
        let days = ready
            .zip(admitted)
            .map(|(r, a)| (r - a) as f64 / DAY as f64);
        rep.checks.push(check(
            "Discharged at 10:00 after 3 to 10 days, brought home by ambulance, and home again",
            ready.is_some_and(|r| r % DAY == 10 * HOUR)
                && days.is_some_and(|d| (2.5..=10.5).contains(&d))
                && home_t.is_some()
                && w.resident(robin).state == ResState::At(home)
                && w.emergency.stats.home_again == 1,
            format!(
                "admitted {}, ready {} ({:.1} days), brought home {}",
                admitted.map(fmt_tick).unwrap_or_default(),
                ready.map(fmt_tick).unwrap_or_default(),
                days.unwrap_or(0.0),
                home_t.map(fmt_tick).unwrap_or_default()
            ),
        ));
    }
    keep(&mut rep, &mut bad, plan_b.name, plan_b.what, &b);

    // ---------------------------------------------------------- C killed
    let sam = g.family[0];
    let plan_c = Plan {
        name: "Killed",
        what: "A parent steps out with no time to stop and is killed",
        harm: true,
        scripted: vec![Hurt::Fatal],
        acts: vec![(g.family_t, Act::StepOut(vec![Actor::Resident(sam)]))],
        peek: None,
        end: g.family_t + DAY,
    };
    let cr = play(&g, &plan_c, &Split::Seconds);
    {
        let w = &cr.w;
        let n = w.life.archive.iter().filter(|x| x.who == sam).count();
        let why = w
            .life
            .archive
            .iter()
            .find(|x| x.who == sam)
            .map(|x| x.reason.clone())
            .unwrap_or_default();
        rep.checks.push(check(
            "Killed: the death is recorded once, as a road collision",
            n == 1
                && w.is_gone(sam)
                && why.contains("road collision")
                && w.emergency.stats.fatal == 1,
            format!("{n} archive record(s): {why}"),
        ));
        let name = w.resident(sam).name.clone();
        let told: Vec<String> = g.family[1..]
            .iter()
            .filter(|r| {
                w.resident(**r)
                    .exceptions
                    .iter()
                    .any(|(_, e)| e.contains(&name) && e.contains("killed"))
            })
            .map(|r| w.resident(*r).name.clone())
            .collect();
        let h = w.resident(g.family[1]).household;
        let left = w.households[h.index()].members.len();
        rep.checks.push(check(
            "Their family are told, and the household goes on without them",
            told.len() == 2 && left == 2,
            format!("told: {}; {left} left in the household", told.join(", ")),
        ));
        let c = w.emergency.cases.first();
        let pol = c.and_then(|c| c.needs.iter().find(|n| n.service == Service::Police));
        let done = note_at(w, 0, "police finished");
        let on_scene = pol.and_then(|p| p.arrived).zip(done).map(|(a, d)| d - a);
        let cleared = c.and_then(|c| c.scene.cleared);
        let hit_at = c.map(|c| c.at).unwrap_or(0);
        let no_body = cr
            .bodies
            .iter()
            .filter(|(t, x, _)| *x == Actor::Resident(sam) && *t > hit_at + 1)
            .all(|(_, _, p)| p.is_none());
        rep.checks.push(check(
            "The ambulance confirms the death and takes nobody to hospital; the police stay 90 minutes; then the scene clears",
            services(w, 0) == vec![Service::Ambulance, Service::Police]
                && w.emergency.stats.admitted == 0
                && on_scene.is_some_and(|d| d >= crate::emergency::POLICE_FATAL)
                && cleared.is_some_and(|c| Some(c) >= done)
                && no_body,
            format!(
                "police at the scene {} min; cleared {}; {}",
                on_scene.map(|d| d / MIN).unwrap_or(0),
                cleared.map(fmt_tick).unwrap_or_default(),
                if no_body {
                    "no body left in the road"
                } else {
                    "a body is still tracked"
                }
            ),
        ));
    }
    keep(&mut rep, &mut bad, plan_c.name, plan_c.what, &cr);

    // ---------------------------------------------------------- E dog hurt
    let dog = Actor::Dog(g.f.dog);
    let plan_e = Plan {
        name: "Dog hurt",
        what: "A dog gets out of its garden as the car arrives and is badly hurt",
        harm: true,
        scripted: vec![Hurt::Serious],
        acts: vec![(g.dog_t, Act::StepOut(vec![dog]))],
        peek: Some(g.dog_t + 12 * HOUR),
        end: g.dog_t + 7 * DAY,
    };
    let e = play(&g, &plan_e, &Split::Seconds);
    {
        let w = &e.w;
        let p = e.peek.as_ref().expect("mid-stay");
        let h = w.dogs[g.f.dog.index()].household;
        let dname = w.dogs[g.f.dog.index()].name.clone();
        let told = w.households[h.index()].members.iter().any(|m| {
            w.resident(*m)
                .exceptions
                .iter()
                .any(|(_, x)| x.contains(&dname))
        });
        let vet = note_at(w, 0, "vet");
        let home_now = w.dog_at_home(h) == Some(g.f.dog);
        rep.checks.push(check(
            "A dog hurt: the animal rescue van takes it to the vet, its people are told, and it comes home",
            services(w, 0) == vec![Service::AnimalRescue]
                && p.dog_away(g.f.dog)
                && !w.dog_away(g.f.dog)
                && home_now
                && told
                && vet.is_some(),
            format!(
                "asked for {:?}; at {}: {}; at the end {}",
                services(w, 0),
                fmt_tick(p.tick),
                p.care_line(dog).unwrap_or_default(),
                if home_now { "at home" } else { "not home" }
            ),
        ));
    }
    keep(&mut rep, &mut bad, plan_e.name, plan_e.what, &e);

    // ---------------------------------------------------------- F dog killed
    let plan_f = Plan {
        name: "Dog killed",
        what: "The same, and the dog is killed",
        harm: true,
        scripted: vec![Hurt::Fatal],
        acts: vec![(g.dog_t, Act::StepOut(vec![dog]))],
        peek: None,
        end: g.dog_t + DAY,
    };
    let fk = play(&g, &plan_f, &Split::Seconds);
    {
        let w = &fk.w;
        let h = w.dogs[g.f.dog.index()].household;
        let dname = w.dogs[g.f.dog.index()].name.clone();
        let told = w.households[h.index()].members.iter().any(|m| {
            w.resident(*m)
                .exceptions
                .iter()
                .any(|(_, x)| x.contains(&dname))
        });
        let c = w.emergency.cases.first();
        let pol = c.and_then(|c| c.needs.iter().find(|n| n.service == Service::Police));
        let done = note_at(w, 0, "police finished");
        let on_scene = pol.and_then(|p| p.arrived).zip(done).map(|(a, d)| d - a);
        rep.checks.push(check(
            "A dog killed: the police come, its people are told, and the dog is gone",
            services(w, 0) == vec![Service::Police]
                && on_scene.is_some_and(|d| d >= crate::emergency::POLICE_DOG)
                && w.dogs[g.f.dog.index()].gone
                && told,
            format!(
                "asked for {:?}; police at the scene {} min; {}",
                services(w, 0),
                on_scene.map(|d| d / MIN).unwrap_or(0),
                if told {
                    "the household was told"
                } else {
                    "nobody told"
                }
            ),
        ));
    }
    keep(&mut rep, &mut bad, plan_f.name, plan_f.what, &fk);

    // ---------------------------------------------------------- G busy
    let fam: Vec<Actor> = g.family.iter().map(|r| Actor::Resident(*r)).collect();
    let plan_g = Plan {
        name: "Three hurt at once",
        what: "The family of three step out together and all three are badly hurt; the county has two ambulances",
        harm: true,
        scripted: vec![Hurt::Serious; 3],
        acts: vec![(g.family_t, Act::StepOut(fam))],
        peek: None,
        end: g.family_t + 13 * DAY,
    };
    let gb = play(&g, &plan_g, &Split::Seconds);
    {
        let w = &gb.w;
        let c = w.emergency.cases.first();
        let amb: Vec<&crate::emergency::Need> = c
            .map(|c| {
                c.needs
                    .iter()
                    .filter(|n| n.service == Service::Ambulance)
                    .collect()
            })
            .unwrap_or_default();
        let call = c.and_then(|c| c.reported).unwrap_or(0);
        let late = amb
            .iter()
            .filter(|n| n.sent.is_some_and(|s| s > call))
            .count();
        // Sent by the next county once it had waited (Section 16).
        let helped = amb
            .iter()
            .filter(|n| n.unit.is_some_and(|u| w.is_aid(u)))
            .count();
        let waited_note = note_at(w, 0, "must wait");
        let all_home = g
            .family
            .iter()
            .all(|r| matches!(w.resident(*r).state, ResState::At(_)));
        rep.checks.push(check(
            "Three hurt at once: three ambulances asked for, two in the county; the third waits and says why, and after 10 minutes the next county sends one",
            amb.len() == 3
                && late == 1
                && helped == 1
                && w.emergency.stats.waited >= 1
                && waited_note.is_some()
                && w.emergency.stats.admitted == 3
                && w.emergency.stats.home_again == 3
                && all_home,
            format!(
                "{} ambulance(s) asked; sent at {}; there after {} min; {} admitted, {} home again",
                amb.len(),
                amb.iter()
                    .map(|n| n.sent.map(fmt_tick).unwrap_or_default())
                    .collect::<Vec<_>>()
                    .join(", "),
                amb.iter()
                    .map(|n| n.arrived.map(|a| mins(a - call)).unwrap_or_default())
                    .collect::<Vec<_>>()
                    .join(", "),
                w.emergency.stats.admitted,
                w.emergency.stats.home_again
            ),
        ));
    }
    keep(&mut rep, &mut bad, plan_g.name, plan_g.what, &gb);

    // ---------------------------------------------------------- H works
    let plan_h = Plan {
        name: "Road closed",
        what: "A minor injury, and the main street between the scene and the county road is closed for works just after",
        harm: true,
        scripted: vec![Hurt::Minor],
        acts: vec![
            (t_hit, Act::StepOut(vec![robin_a])),
            (t_hit + 30, Act::Works(g.works_edge, WORKS_MIN)),
        ],
        peek: None,
        end: t_hit + 4 * HOUR,
    };
    let hw = play(&g, &plan_h, &Split::Seconds);
    {
        let w = &hw.w;
        let held = note_at(w, 0, "held at the boundary");
        let opened = t_hit + 30 + WORKS_MIN as Tick * MIN;
        let arrived = w
            .emergency
            .cases
            .first()
            .and_then(|c| c.needs.first())
            .and_then(|n| n.arrived);
        let home = w.households[w.resident(robin).household.index()].home;
        rep.checks.push(check(
            "Road closed: the ambulance waits at the edge of the village, says why, and comes in once the road opens",
            held.is_some()
                && arrived.is_some_and(|a| {
                    a >= opened && a <= opened + crate::emergency::RETRY + 3 * MIN
                })
                && w.resident(robin).state == ResState::At(home),
            format!(
                "held {}; road open again {}; arrived {}",
                held.map(fmt_tick).unwrap_or_default(),
                fmt_tick(opened),
                arrived.map(fmt_tick).unwrap_or_default()
            ),
        ));
    }
    keep(&mut rep, &mut bad, plan_h.name, plan_h.what, &hw);

    // ---------------------------------------------------------- I splits
    let bj = play(&g, &plan_b, &Split::Jump);
    rep.checks.push(check(
        "A second at a time or one jump per stage: the same world (serious injury, 12 days)",
        bj.hash == b.hash,
        format!("{:016x} / {:016x}", b.hash, bj.hash),
    ));
    let bs = play(
        &g,
        &plan_b,
        &Split::Saves(vec![t_hit + 8 * MIN, t_hit + 3 * DAY]),
    );
    rep.checks.push(check(
        "Saved and loaded while the ambulance is on its way and again in hospital: the same world",
        bs.hash == b.hash,
        format!("{:016x} / {:016x}", b.hash, bs.hash),
    ));

    // ---------------------------------------------------------- J harm off
    let plan_j = Plan {
        name: "Harm off",
        what: "The minor-injury set-up with harm off",
        harm: false,
        scripted: vec![],
        acts: plan_a.acts.clone(),
        peek: None,
        end: plan_a.end,
    };
    let jo = play(&g, &plan_j, &Split::Seconds);
    {
        let w = &jo.w;
        rep.checks.push(check(
            "Harm off: the same contact is recorded as at G1, and nothing more happens",
            w.emergency == crate::emergency::Emergency::default()
                && w.contact.incidents.len() == 1
                && !w.save_string().lines().any(|l| l.starts_with("emergency ")),
            format!(
                "{} contact(s), {} case(s), no emergency record in the save",
                w.contact.incidents.len(),
                w.emergency.cases.len()
            ),
        ));
    }

    // ---------------------------------------------------------- L odds
    let pts_s = [(16, 100), (23, 250), (31, 500), (39, 750), (46, 900)];
    let pts_d = [
        (20, 10),
        (25, 30),
        (30, 90),
        (35, 240),
        (40, 500),
        (45, 760),
        (50, 910),
    ];
    let mut worst = 0;
    let mut l1 = Vec::new();
    for (mph, want) in pts_s {
        let got = risk(mph_mm_s(mph), Some(30)).0;
        worst = worst.max((got - want).abs());
        l1.push(format!("serious {mph} mph {}%", got / 10));
    }
    for (mph, want) in pts_d {
        let got = risk(mph_mm_s(mph), Some(30)).1;
        worst = worst.max((got - want).abs());
        l1.push(format!("killed {mph} mph {}%", got / 10));
    }
    rep.checks.push(check(
        "The odds of serious injury and of death follow the published curves (serious: Tefft 2011, AAA Foundation; killed: Richards 2010, DfT)",
        worst <= 5,
        format!("{} (at most {} per thousand off)", l1.join(", "), worst),
    ));
    let old = risk(mph_mm_s(25), Some(70));
    let young = risk(mph_mm_s(35), Some(30));
    rep.checks.push(check(
        "Age raises the odds: hit at 25 mph at 70 is like 35 mph at 30",
        (old.0 - young.0).abs() <= 5 && (old.1 - young.1).abs() <= 5,
        format!(
            "70 at 25 mph: serious {}%, killed {}%; 30 at 35 mph: serious {}%, killed {}%",
            old.0 / 10,
            old.1 / 10,
            young.0 / 10,
            young.1 / 10
        ),
    ));
    {
        // Many impacts like Robin's at 30 mph: the outcomes come out in the
        // proportions the curves give, and each impact's outcome is fixed.
        let inc = a.w.contact.incidents[0].clone();
        let mut counts = [0i64; 4];
        let n = 4000;
        let v = mph_mm_s(30);
        let mut fixed = true;
        for k in 0..n {
            let mut i = inc.clone();
            i.id = IncidentId(k as u32);
            i.rel_mm_s = v;
            let h = a.w.draw_hurt(&i);
            fixed &= a.w.draw_hurt(&i) == h;
            counts[h as usize] += 1;
        }
        let age = a.w.resident(robin).age;
        let (sev, death) = risk(v, Some(age));
        let got_sev = (counts[2] + counts[3]) * 1000 / n;
        let got_death = counts[3] * 1000 / n;
        rep.checks.push(check(
            "Each impact's outcome is drawn once from its own stream, and over many impacts matches the odds",
            fixed && (got_sev - sev).abs() <= 25 && (got_death - death).abs() <= 25,
            format!(
                "{n} impacts at 30 mph, aged {age}: serious or worse {}% (odds {}%), killed {}% (odds {}%)",
                got_sev / 10,
                sev / 10,
                got_death / 10,
                death / 10
            ),
        ));
        for mph in [10, 15, 20, 25, 30, 35, 40, 45, 50] {
            rep.odds.push((
                mph,
                risk(mph_mm_s(mph), Some(30)),
                risk(mph_mm_s(mph), Some(70)),
            ));
        }
    }

    // ---------------------------------------------------------- K
    for (name, r) in [
        ("serious, one jump per stage", &bj),
        ("serious, saved and loaded", &bs),
        ("harm off", &jo),
    ] {
        for v in &r.violations {
            bad.push(format!("{name}: {v}"));
        }
    }
    rep.checks.push(check(
        "Nothing duplicated and nobody lost: every check holds in every scenario, every step",
        bad.is_empty(),
        if bad.is_empty() {
            "10 runs; invariants (people, vehicles, dogs, cases, care) checked every watched second and every minute after".into()
        } else {
            bad.join("; ")
        },
    ));
    rep
}

pub fn markdown(rep: &G2Report, build: &str, wall: &str) -> String {
    markdown_titled(
        rep,
        build,
        wall,
        "T-31 G2 part 1: injuries and the emergency response",
        "the drawn outcome is checked against the curves separately",
    )
}

pub(crate) fn markdown_titled(
    rep: &G2Report,
    build: &str,
    wall: &str,
    title: &str,
    outcomes: &str,
) -> String {
    let mut md = String::new();
    md.push_str(&format!("# {title}\n\n"));
    md.push_str(&format!(
        "- Fixture: the T-31 street ({}), with a family of three, a neighbour's car and a section of road that can be closed\n- Seed: 0x{:X}\n- Build: {}\n- Wall time: {}\n- Outcomes are scripted per scenario (fixture hook); {outcomes}\n\n",
        t31::T31_NAME,
        rep.seed,
        build,
        wall
    ));
    for n in &rep.notes {
        md.push_str(&format!("{n}\n\n"));
    }
    let passed = rep.checks.iter().filter(|c| c.pass).count();
    md.push_str(&format!(
        "**{passed}/{} checks pass**\n\n",
        rep.checks.len()
    ));
    md.push_str("| Result | Check | Detail |\n|---|---|---|\n");
    for c in &rep.checks {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail.replace('|', "/")
        ));
    }
    if !rep.odds.is_empty() {
        md.push_str("\n## Odds by impact speed (per cent)\n\n| Impact speed | Serious or worse, age 30 | Killed, age 30 | Serious or worse, age 70 | Killed, age 70 |\n|---|---|---|---|---|\n");
        for (mph, y, o) in &rep.odds {
            md.push_str(&format!(
                "| {mph} mph | {} | {} | {} | {} |\n",
                y.0 / 10,
                y.1 / 10,
                o.0 / 10,
                o.1 / 10
            ));
        }
    }
    md.push_str("\n## What happened in each scenario\n");
    for (name, what, lines) in &rep.timelines {
        md.push_str(&format!("\n### {name}\n\n{what}.\n\n```\n"));
        for l in lines {
            md.push_str(l);
            md.push('\n');
        }
        md.push_str("```\n");
    }
    md
}

/// Exploration: one crash, run on for `days`, everything that happened.
pub fn explore(hurt: Hurt, days: u64) -> Vec<String> {
    let g = build(SEED);
    let (_, rid, tc) = g.hit;
    let p = Plan {
        name: "explore",
        what: "",
        harm: true,
        scripted: vec![hurt],
        acts: vec![(tc - 3, Act::StepOut(vec![Actor::Resident(rid)]))],
        peek: None,
        end: tc + days * DAY,
    };
    let r = play(&g, &p, &Split::Seconds);
    let mut v = timeline(&r.w);
    v.extend(r.violations);
    v
}
