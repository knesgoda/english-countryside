//! T-31 G1: people, dogs and vehicles in the same space (SYS-27 COL-01).
//!
//! One village street built from a blank map with player commands, with
//! cottages along both sides, a road bridge over a footpath and a
//! footbridge over the road. A driver from the west end drives out to the towns
//! at the east end at 04:00, and the fixture makes things happen in front
//! of the car with the contact test hooks (someone steps out without
//! looking, a dog gets out of its garden). Each scenario starts from the
//! same world and is checked against what physics says should happen:
//!
//! - stepping out with no time to stop: a contact at full speed, between
//!   two of the simulation's one-second ticks (a check once a tick would
//!   miss it; the swept check sees it);
//! - stepping out further ahead: the driver brakes and stops short, waits,
//!   and drives on;
//! - in between: the driver brakes hard but still touches them, slower;
//! - a dog out of its garden;
//! - someone walking into the side of the car while it stands (harmless);
//! - someone stepping into the other lane as the car passes (no contact);
//! - under the road bridge and on the footbridge, a person and the car at
//!   the same spot on the map but at different heights (no contact);
//! - each run twice, through a save in the middle of the braking, and
//!   stepping a tick at a time against one jump.

use crate::acceptance::Check;
use crate::contact::{DECEL_MAX, HARMLESS_MM_S};
use crate::geo::EdgeKind;
use crate::model::*;
use crate::settlement::MemberSpec;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_tick};
use ec_sim_core::{PosMm, Tick};

pub const T31_SEED: u64 = 0xEC00_0031_0001;
pub const T31_NAME: &str = "t31-vehicle-contact";
pub const T31_VERSION: u32 = 1;

/// How long each scenario runs: the drive out of the village, and twenty
/// minutes on to the towns.
pub const RUN: Tick = 30 * 60;

/// Speeds of people and dogs going into the road (mm per tick).
pub const STEP_SPEED: i64 = 1_400;
pub const DOG_SPEED: i64 = 4_000;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

pub(crate) fn road(w: &mut World, a: (i64, i64), b: (i64, i64), kind: EdgeKind, raised: bool) {
    w.submit(Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind,
        bend: None,
        raised,
    })
    .unwrap_or_else(|e| panic!("T-31 road {a:?}-{b:?}: {e}"));
}

fn cottage(w: &mut World, x: i64, y: i64, rot: u32) -> PlaceId {
    w.submit(Command::PlaceBuilding {
        def: "ec.cottage".into(),
        front: m(x, y),
        rot,
    })
    .unwrap_or_else(|e| panic!("T-31 cottage at {x},{y}: {e}"));
    let b = BuildingId(w.buildings.len() as u32 - 1);
    w.places
        .iter()
        .find(|p| p.building == b)
        .map(|p| p.id)
        .expect("the cottage's door")
}

fn household(w: &mut World, home: PlaceId, surname: &str, given: &str) -> ResidentId {
    let first = w.residents.len() as u32;
    w.submit(Command::InviteHousehold {
        home,
        surname: surname.into(),
        // Past courting age, so nobody pairs off and moves house during the
        // fixture.
        members: vec![MemberSpec {
            given: given.into(),
            age: 62,
            job: None,
            sociable: Some(0),
        }],
        kin: None,
    })
    .expect("invite");
    ResidentId(first)
}

/// The street, its cottages and the people in them, at 04:00 on day 1. The
/// driver lives at the west end and drives east, out to the towns.
#[derive(Clone)]
pub struct Fixture {
    pub w: World,
    pub driver: ResidentId,
    pub car: VehicleId,
    pub dest: PlaceId,
    /// Cottages north and south of the street west of the bridge:
    /// (x in metres, the person living there).
    pub north: Vec<(i64, ResidentId)>,
    pub south: Vec<(i64, ResidentId)>,
    pub dog: DogId,
    /// The dog's cottage (north side).
    pub dog_x: i64,
    /// Under the road bridge and over the road: (walker, where they walk to).
    pub under: (ResidentId, PlaceId),
    pub over: (ResidentId, PlaceId),
    /// When the driver sets off.
    pub t0: Tick,
}

pub fn build(seed: u64) -> Fixture {
    let mut w = World::blank(seed);
    w.submit(Command::SetSettlement {
        enabled: false,
        max_households: 0,
    })
    .expect("no settlers");
    // The street: ground, a bridge over the footpath, ground again.
    road(&mut w, (-300, 0), (-60, 0), EdgeKind::Street, false);
    road(&mut w, (-60, 0), (60, 0), EdgeKind::Street, true);
    road(&mut w, (60, 0), (300, 0), EdgeKind::Street, false);
    // Under the bridge: a footpath between two little streets.
    road(&mut w, (-40, -40), (40, -40), EdgeKind::Street, false);
    road(&mut w, (-40, 40), (40, 40), EdgeKind::Street, false);
    road(&mut w, (0, -40), (0, 40), EdgeKind::Footpath, false);
    // Over the road: a footbridge between two more.
    road(&mut w, (110, -40), (190, -40), EdgeKind::Street, false);
    road(&mut w, (110, 40), (190, 40), EdgeKind::Street, false);
    road(&mut w, (150, -40), (150, 40), EdgeKind::Footpath, true);
    // Footpaths from the little streets back to the street.
    road(&mut w, (-40, -40), (-80, 0), EdgeKind::Footpath, false);
    road(&mut w, (-40, 40), (-80, 0), EdgeKind::Footpath, false);
    road(&mut w, (190, -40), (230, 0), EdgeKind::Footpath, false);
    road(&mut w, (190, 40), (230, 0), EdgeKind::Footpath, false);
    let home = cottage(&mut w, -280, 6, 0);
    let dest = w.region_place().expect("the towns");
    let driver = household(&mut w, home, "Driver", "Jo");
    // Cottages every 10 m on the north side, and on the south side 3 m
    // west of each (so one stands beside a car stopped short of the north
    // cottage's doorway).
    let mut north = Vec::new();
    let mut south = Vec::new();
    for (i, x) in (-250..=-110).step_by(10).enumerate() {
        let p = cottage(&mut w, x, 6, 0);
        north.push((
            x,
            household(&mut w, p, &format!("North {}", i + 1), "Robin"),
        ));
        let q = cottage(&mut w, x - 3, -6, 2);
        south.push((
            x - 3,
            household(&mut w, q, &format!("South {}", i + 1), "Kit"),
        ));
    }
    let under_from = cottage(&mut w, 0, -46, 2);
    let under_to = cottage(&mut w, 0, 46, 0);
    let over_from = cottage(&mut w, 150, -46, 2);
    let over_to = cottage(&mut w, 150, 46, 0);
    let under = household(&mut w, under_from, "Underwood", "Lee");
    household(&mut w, under_to, "Upton", "Max");
    let over = household(&mut w, over_from, "Overy", "Sol");
    household(&mut w, over_to, "Bridges", "Ash");
    w.run_until(at(1, 1, 0));
    let h = w.resident(driver).household;
    w.households[h.index()].cash_p += 400_000;
    w.ledger.push(ec_sim_economy::ledger::LedgerEntry {
        tick: w.tick,
        ledger: ec_sim_economy::ledger::Ledger::Money,
        from: ec_sim_economy::ledger::Account::External,
        to: ec_sim_economy::ledger::Account::Household(h),
        amount: 400_000,
        reason: "savings brought from the region".into(),
        reference: None,
    });
    let car = w.buy_car(h, home);
    // A dog in a cottage near the middle of the row.
    let (dog_x, owner) = north[9];
    let h = w.resident(owner).household;
    let dog = w.dog_at_home(h).unwrap_or_else(|| w.give_dog(h, "Biscuit"));
    let t0 = at(1, 4, 0);
    w.run_until(t0);
    Fixture {
        w,
        driver,
        car,
        dest,
        north,
        south,
        dog,
        dog_x,
        under: (under, under_to),
        over: (over, over_to),
        t0,
    }
}

/// The car's front at each tick of a drive with nothing in its way.
pub fn free_drive(f: &Fixture) -> Vec<(Tick, PosMm)> {
    let mut w = f.w.clone();
    w.drive_now(f.driver, f.dest).expect("the drive");
    let id = MoverId::Car(f.car);
    let mut v = Vec::new();
    while w.tick < f.t0 + RUN {
        if let Some((front, _, _)) = w.vehicle_body_at(id, w.tick) {
            v.push((w.tick, front));
        }
        let t = w.tick + 1;
        w.run_until(t);
        if matches!(w.resident(f.driver).state, ResState::At(_)) {
            break;
        }
    }
    v
}

/// The first tick at which the car's front is at or past `x` (mm), with
/// the car on the main street.
pub(crate) fn reaches(track: &[(Tick, PosMm)], x: i64) -> Tick {
    track
        .iter()
        .find(|(_, p)| p.x >= x && p.y.abs() < 5_000)
        .map(|(t, _)| *t)
        .expect("the car passes")
}

/// What one scenario did.
#[derive(Clone, Debug, Default)]
pub struct Outcome {
    pub name: String,
    pub what: String,
    pub incidents: Vec<Incident>,
    pub lines: Vec<String>,
    pub brakes: u32,
    pub stopped_short: u32,
    pub layer_apart: u64,
    pub pair_ticks: u64,
    pub arrived: Option<Tick>,
    pub hash: u64,
    pub violations: Vec<String>,
    /// People and dogs that took part, still there at the end.
    pub still_there: bool,
    /// Scenario 5: the neighbour who walks into the standing car.
    pub harmless_who: Option<ResidentId>,
    /// A save at the moment that shows the scenario (first contact, or
    /// the car standing short), for screenshots.
    pub snap: Option<(Tick, String)>,
}

type Setup<'a> = &'a dyn Fn(&mut World);

/// Run a scenario: the drive at 04:00, `setup` at `when`, on for half an
/// hour. `save_at`: saved then and the rest run from the loaded save.
/// `one_by_one`: a tick at a time (else one jump per stage).
pub fn run(
    f: &Fixture,
    name: &str,
    what: &str,
    when: Tick,
    setup: Setup,
    save_at: Option<Tick>,
    one_by_one: bool,
) -> (Outcome, World) {
    let mut w = f.w.clone();
    w.drive_now(f.driver, f.dest).expect("the drive");
    let end = f.t0 + RUN;
    let go = |w: &mut World, to: Tick| {
        if one_by_one {
            while w.tick < to {
                let t = w.tick + 1;
                w.run_until(t);
            }
        } else {
            w.run_until(to);
        }
    };
    go(&mut w, when);
    setup(&mut w);
    if let Some(s) = save_at {
        go(&mut w, s);
        let saved = w.save_string();
        w = World::load_string(&saved).expect("load");
    }
    let mut arrived = None;
    // Moments worth a screenshot, best first: first contact, the car
    // standing short, the two passing at different heights.
    let mut snaps: [Option<(Tick, String)>; 3] = [None, None, None];
    while w.tick < end {
        let t = (w.tick + 1).min(end);
        go(&mut w, t);
        if arrived.is_none() && matches!(w.resident(f.driver).state, ResState::At(_)) {
            arrived = Some(w.tick);
        }
        if !name.is_empty() {
            let c = &w.contact;
            let now = [
                !c.incidents.is_empty(),
                c.stats.stopped_short > 0,
                c.stats.layer_apart > 0,
            ];
            for (k, hit) in now.into_iter().enumerate() {
                if hit && snaps[k].is_none() {
                    snaps[k] = Some((w.tick, w.save_string()));
                }
            }
        }
    }
    let snap = snaps.into_iter().flatten().next();
    let mut out = Outcome {
        name: name.into(),
        what: what.into(),
        incidents: w.contact.incidents.clone(),
        lines: w.incident_lines(),
        brakes: w.contact.stats.brakes,
        stopped_short: w.contact.stats.stopped_short,
        layer_apart: w.contact.stats.layer_apart,
        pair_ticks: w.contact.stats.pair_ticks,
        arrived,
        hash: w.state_hash(),
        violations: w.check_invariants(),
        still_there: true,
        harmless_who: None,
        snap,
    };
    out.still_there = w.contact.incidents.iter().all(|i| match i.actor {
        Actor::Resident(r) => w.resident(r).state != ResState::Gone,
        Actor::Dog(d) => !w.dogs[d.index()].gone,
    }) && w.transport.vehicle(f.car).state != VehicleState::Gone;
    (out, w)
}

pub(crate) fn step_out(who: Actor, into: i64, speed: i64, dwell: Tick) -> impl Fn(&mut World) {
    move |w: &mut World| {
        w.fault_into_road(who, into, speed, dwell)
            .unwrap_or_else(|e| panic!("into the road: {e}"))
    }
}

fn walk_to(rid: ResidentId, dest: PlaceId, watch: PosMm) -> impl Fn(&mut World) {
    move |w: &mut World| {
        w.watch_area(watch, 10_000);
        w.walk_now(rid, dest, &[])
            .unwrap_or_else(|e| panic!("the walk: {e}"))
    }
}

#[derive(Clone, Debug, Default)]
pub struct T31Report {
    pub seed: u64,
    pub outcomes: Vec<Outcome>,
    pub checks: Vec<Check>,
    /// Scenario set-ups chosen by search, for the record.
    pub notes: Vec<String>,
}

impl T31Report {
    fn check(&mut self, name: &str, pass: bool, detail: impl Into<String>) {
        self.checks.push(Check {
            name: name.into(),
            pass,
            detail: detail.into(),
        });
    }
}

fn mph10(mm_s: i64) -> i64 {
    mm_s * 10 * 3600 / 1_609_344
}

fn mph(mm_s: i64) -> String {
    let v = mph10(mm_s);
    format!("{}.{} mph", v / 10, v % 10)
}

/// Lane middle, from the centre line, on the cottage's own side.
const NEAR_LANE: i64 = crate::bodies::LANE_MM;

pub fn report(seed: u64) -> T31Report {
    let f = build(seed);
    let mut rep = T31Report {
        seed,
        ..Default::default()
    };
    let track = free_drive(&f);
    let free_arrival = {
        let mut w = f.w.clone();
        w.drive_now(f.driver, f.dest).expect("the drive");
        while !matches!(w.resident(f.driver).state, ResState::At(_)) {
            let t = w.tick + 1;
            w.run_until(t);
        }
        w.tick
    };
    let speed = crate::transport::CAR_MM_PER_TICK;

    // 1. No time to stop: in the road a tick before the car gets there (too
    // late for the driver to react), at the first cottage where the car
    // passes them between two ticks.
    let mut s1 = None;
    for (x, rid) in &f.north {
        let t = reaches(&track, x * 1000);
        let set = step_out(Actor::Resident(*rid), NEAR_LANE, STEP_SPEED, 3);
        let (o, _) = run(&f, "", "", t - 3, &set, None, false);
        if o.incidents.first().is_some_and(|i| !i.sampled) {
            s1 = Some((*x, *rid, t));
            break;
        }
    }
    let (x1, r1, tc1) = s1.expect("a cottage where a once-a-tick check misses the car");
    let t1 = tc1 - 3;
    rep.notes.push(format!(
        "No time to stop: the cottage at {x1} m, stepping out at {} (the car reaches their doorway at {})",
        fmt_tick(t1),
        fmt_tick(tc1)
    ));
    let set1 = step_out(Actor::Resident(r1), NEAR_LANE, STEP_SPEED, 3);
    let (o1, _) = run(
        &f,
        "No time to stop",
        "Someone steps out without looking just before the car arrives",
        t1,
        &set1,
        None,
        false,
    );

    // 2 and 3. The same cottage, stepping out earlier, until the driver has
    // time to brake (and still touches them) and then to stop short.
    let mut lead_hard = None;
    let mut lead_stop = None;
    for lead in 4..16 {
        let set = step_out(Actor::Resident(r1), NEAR_LANE, STEP_SPEED, 12);
        let (o, _) = run(&f, "", "", tc1 - lead, &set, None, false);
        if o.brakes > 0 && !o.incidents.is_empty() && lead_hard.is_none() {
            lead_hard = Some(lead);
        }
        if o.brakes > 0 && o.incidents.is_empty() {
            lead_stop = Some(lead);
            break;
        }
    }
    let lead_hard = lead_hard.expect("a step-out the driver brakes for and still touches");
    let lead_stop = lead_stop.expect("a step-out the driver stops short of");
    rep.notes.push(format!(
        "Braking hard: stepping out {lead_hard} s before the car would reach the doorway; room to stop: {lead_stop} s before"
    ));
    let set2 = step_out(Actor::Resident(r1), NEAR_LANE, STEP_SPEED, 12);
    let t2 = tc1 - lead_stop;
    let (o2, _) = run(
        &f,
        "Room to stop",
        "The same, further ahead of the car: the driver brakes and stops short",
        t2,
        &set2,
        None,
        false,
    );
    let t3 = tc1 - lead_hard;
    let (o3, _) = run(
        &f,
        "Braking hard",
        "In between: the driver brakes as hard as a car can and still touches them",
        t3,
        &set2,
        None,
        false,
    );

    // 4. A dog out of its garden, no time to stop.
    let td = reaches(&track, f.dog_x * 1000) - 2;
    let set4 = step_out(Actor::Dog(f.dog), NEAR_LANE, DOG_SPEED, 3);
    let (o4, _) = run(
        &f,
        "Dog out of its garden",
        "A dog runs out of its garden into the road as the car arrives",
        td,
        &set4,
        None,
        false,
    );

    // 5. Harmless: while the car stands for the person in scenario 2, the
    // neighbour across the road walks out into its side.
    let t5 = t2 + 8;
    let o5 = {
        let mut w = f.w.clone();
        w.drive_now(f.driver, f.dest).expect("the drive");
        w.run_until(t2);
        set2(&mut w);
        w.run_until(t5);
        let (front, rear, _) = w
            .vehicle_body_at(MoverId::Car(f.car), t5 + 4)
            .expect("the car stands");
        let r5 = f
            .south
            .iter()
            .find(|(x, _)| x * 1000 > rear.x + 500 && x * 1000 < front.x - 500)
            .map(|(_, r)| *r)
            .expect("a cottage across from the stopped car");
        step_out(Actor::Resident(r5), -NEAR_LANE, STEP_SPEED, 1)(&mut w);
        let fx = Fixture { w, ..f.clone() };
        let mut o = run_from(&fx, f.driver, f.car, f.t0 + RUN);
        o.0.name = "Harmless".into();
        o.0.what = "While the car stands, someone from across the road walks into its side".into();
        o.0.harmless_who = Some(r5);
        o.0
    };

    // 6. The other lane: someone from across the road steps into their own
    // lane as the car passes in the far one.
    let (x6, r6) = f.south[4];
    let t6 = reaches(&track, x6 * 1000) - 2;
    let set6 = step_out(Actor::Resident(r6), NEAR_LANE, STEP_SPEED, 4);
    let (o6, _) = run(
        &f,
        "The other lane",
        "Someone steps into the near lane while the car passes in the far lane",
        t6,
        &set6,
        None,
        false,
    );

    // 7 and 8. Under the road bridge and over the road: set off so they
    // are under (or over) the car when it passes.
    let level = |rid: ResidentId, dest: PlaceId, x: i64, label: &str, what: &str| {
        let watch = m(x, 0);
        let t_car = reaches(&track, x * 1000);
        let mut best = None;
        for lead in 0..90 {
            let set = walk_to(rid, dest, watch);
            let (o, _) = run(&f, "", "", t_car.saturating_sub(lead), &set, None, false);
            if o.layer_apart > 0 {
                best = Some(lead);
                break;
            }
        }
        let lead = best.expect("a set-off time that puts them under or over the car");
        let set = walk_to(rid, dest, watch);
        let (o, _) = run(&f, label, what, t_car - lead, &set, None, false);
        (o, lead)
    };
    let (o7, lead7) = level(
        f.under.0,
        f.under.1,
        0,
        "Under the road bridge",
        "Someone walks the footpath under the bridge as the car crosses it",
    );
    let (o8, lead8) = level(
        f.over.0,
        f.over.1,
        150,
        "On the footbridge",
        "Someone crosses the footbridge as the car passes under it",
    );
    rep.notes.push(format!(
        "Under the bridge: setting off {lead7} s before the car reaches it; on the footbridge: {lead8} s before"
    ));

    // Repeats: twice, through a save mid-braking, a tick at a time.
    let (o3b, _) = run(&f, "", "", t3, &set2, None, false);
    let (o3s, _) = run(&f, "", "", t3, &set2, Some(t3 + 4), false);
    let (o3t, _) = run(&f, "", "", t3, &set2, None, true);
    let (o2s, _) = run(&f, "", "", t2, &set2, Some(t2 + 6), false);
    let (o1b, _) = run(&f, "", "", t1, &set1, None, false);
    let (o4b, _) = run(&f, "", "", td, &set4, None, true);

    // ---------------------------------------------------------- checks
    // mm per tick is mm per second.
    let full = speed;
    let first = |o: &Outcome| o.incidents.first().cloned();
    let i1 = first(&o1);
    rep.check(
        "No time to stop: the contact is found, at the car's full speed, between two ticks",
        i1.as_ref().is_some_and(|i| {
            !i.harmless && !i.sampled && i.vehicle_mm_s * 10 >= full * 9 && o1.brakes == 0
        }) && o1.incidents.len() == 1,
        match &i1 {
            Some(i) => format!(
                "{}; the car at {}; a check once a second would {}",
                o1.lines[0],
                mph(i.vehicle_mm_s),
                if i.sampled {
                    "have seen it too"
                } else {
                    "have missed it"
                }
            ),
            None => "no contact".into(),
        },
    );
    rep.check(
        "Room to stop: the driver brakes, stops short, waits and drives on",
        o2.incidents.is_empty()
            && o2.brakes == 1
            && o2.stopped_short == 1
            && o2.arrived.is_some_and(|t| t > free_arrival),
        format!(
            "braked {} time(s), stopped short {}; arrived {} against {} with nobody in the road",
            o2.brakes,
            o2.stopped_short,
            o2.arrived.map_or("never".into(), fmt_tick),
            fmt_tick(free_arrival)
        ),
    );
    let i3 = first(&o3);
    rep.check(
        "Braking hard: the driver brakes and touches them, but slower than at full speed",
        o3.brakes == 1
            && i3.as_ref().is_some_and(|i| {
                i.rel_mm_s < full && i1.as_ref().is_some_and(|a| i.rel_mm_s < a.rel_mm_s)
            }),
        match &i3 {
            Some(_) => format!(
                "{}; braking at up to {}.{} m/s²",
                o3.lines[0],
                DECEL_MAX / 1000,
                DECEL_MAX % 1000 / 100
            ),
            None => "no contact".into(),
        },
    );
    let i4 = first(&o4);
    rep.check(
        "Dog out of its garden: the contact with the dog is found",
        i4.as_ref()
            .is_some_and(|i| matches!(i.actor, Actor::Dog(_)) && !i.harmless),
        o4.lines.first().cloned().unwrap_or("no contact".into()),
    );
    let r5 = o5.harmless_who;
    let i5: Vec<&Incident> = o5
        .incidents
        .iter()
        .filter(|i| Some(i.actor) == r5.map(Actor::Resident))
        .collect();
    rep.check(
        "Harmless: walking into the side of a standing car is a contact, and harmless",
        i5.len() == 1
            && i5[0].harmless
            && i5[0].rel_mm_s <= HARMLESS_MM_S
            && o5.incidents.len() == 1,
        o5.lines.join("; "),
    );
    rep.check(
        "The other lane: a car in the far lane does not touch someone in the near lane",
        o6.incidents.is_empty() && o6.pair_ticks > 0 && o6.brakes == 0,
        format!(
            "{} close pairs checked, {} contacts, {} brakes",
            o6.pair_ticks,
            o6.incidents.len(),
            o6.brakes
        ),
    );
    for o in [&o7, &o8] {
        rep.check(
            &format!(
                "{}: the same spot on the map at different heights is no contact",
                o.name
            ),
            o.incidents.is_empty() && o.layer_apart > 0,
            format!(
                "{} time(s) the bodies overlapped on the map but were apart in height; {} contacts",
                o.layer_apart,
                o.incidents.len()
            ),
        );
    }
    rep.check(
        "Deterministic: the same scenario twice gives the same world",
        o3.hash == o3b.hash && o1.hash == o1b.hash,
        format!("{:016x} / {:016x}", o3.hash, o3b.hash),
    );
    rep.check(
        "A save in the middle of the braking, loaded and run on, gives the same world",
        o3.hash == o3s.hash && o2.hash == o2s.hash && o3.lines == o3s.lines,
        format!(
            "braking hard {:016x} / {:016x}; room to stop {:016x} / {:016x}",
            o3.hash, o3s.hash, o2.hash, o2s.hash
        ),
    );
    rep.check(
        "A tick at a time or one jump: the same contacts and the same world",
        o3.hash == o3t.hash && o4.hash == o4b.hash && o3.lines == o3t.lines,
        format!("{:016x} / {:016x}", o3.hash, o3t.hash),
    );
    let all = [&o1, &o2, &o3, &o4, &o5, &o6, &o7, &o8];
    rep.check(
        "Nobody and nothing disappears, and every check holds",
        all.iter().all(|o| o.still_there && o.violations.is_empty()),
        {
            let v: Vec<String> = all
                .iter()
                .flat_map(|o| o.violations.iter().map(|x| format!("{}: {x}", o.name)))
                .take(5)
                .collect();
            if v.is_empty() {
                "people, dogs and the car all still there; invariants pass in every scenario"
                    .to_string()
            } else {
                v.join("; ")
            }
        },
    );
    rep.outcomes = vec![o1, o2, o3, o4, o5, o6, o7, o8];
    rep
}

/// Run on from a world already set up, to `end`.
fn run_from(f: &Fixture, driver: ResidentId, car: VehicleId, end: Tick) -> (Outcome, World) {
    let mut w = f.w.clone();
    let mut arrived = None;
    let mut snap = None;
    while w.tick < end {
        let t = w.tick + 1;
        w.run_until(t);
        if arrived.is_none() && matches!(w.resident(driver).state, ResState::At(_)) {
            arrived = Some(w.tick);
        }
        if snap.is_none() && !w.contact.incidents.is_empty() {
            snap = Some((w.tick, w.save_string()));
        }
    }
    let mut out = Outcome {
        snap,
        incidents: w.contact.incidents.clone(),
        lines: w.incident_lines(),
        brakes: w.contact.stats.brakes,
        stopped_short: w.contact.stats.stopped_short,
        layer_apart: w.contact.stats.layer_apart,
        pair_ticks: w.contact.stats.pair_ticks,
        arrived,
        hash: w.state_hash(),
        violations: w.check_invariants(),
        still_there: true,
        ..Default::default()
    };
    out.still_there = w.contact.incidents.iter().all(|i| match i.actor {
        Actor::Resident(r) => w.resident(r).state != ResState::Gone,
        Actor::Dog(d) => !w.dogs[d.index()].gone,
    }) && w.transport.vehicle(car).state != VehicleState::Gone;
    (out, w)
}

pub fn markdown(rep: &T31Report, build: &str, wall: &str) -> String {
    let pass = rep.checks.iter().filter(|c| c.pass).count();
    let mut md = format!(
        "# T-31 G1: people, dogs and vehicles in the same space (SYS-27 COL-01)\n\n- Fixture: {T31_NAME} v{T31_VERSION}, seed 0x{:X}\n- Build: {build}\n- Wall time: {wall}\n- Checks: {pass} of {} pass\n\n",
        rep.seed,
        rep.checks.len()
    );
    md.push_str("A village street with cottages on both sides, a road bridge over a footpath and a footbridge over the road, built from a blank map with player commands. At 04:00 a driver sets off from the west end, east along the street at 30 mph (13 m/s) and out to the towns; each scenario starts from the same world and makes one thing happen in front of the car with the contact test hooks.\n\n");
    md.push_str("| Result | Check | Detail |\n|---|---|---|\n");
    for c in &rep.checks {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail.replace('|', "/")
        ));
    }
    md.push_str("\n## Scenarios\n\n| Scenario | What happens | Contacts | Drivers braked | Stopped short | Close pairs checked | Apart in height |\n|---|---|---|---|---|---|---|\n");
    for o in &rep.outcomes {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} |\n",
            o.name,
            o.what,
            o.incidents.len(),
            o.brakes,
            o.stopped_short,
            o.pair_ticks,
            o.layer_apart
        ));
    }
    md.push_str("\n## Incidents\n\n");
    for o in &rep.outcomes {
        for l in &o.lines {
            md.push_str(&format!("- {}: {l}\n", o.name));
        }
    }
    md.push_str("\n## How the scenarios were set up\n\n");
    for n in &rep.notes {
        md.push_str(&format!("- {n}\n"));
    }
    md.push_str("\n## Not in this run (G2 and later)\n\n- What a contact does to the person or dog (injury, a fall, getting up), and what happens next (ambulance, police, vet, the driver's accountability): G2. At G1 the incident is recorded with its speed and cause and nobody's state changes.\n- Car parks, barriers and kerbside parking: no such places exist yet.\n- Vehicles touching each other: vehicles queue behind each other and never overlap.\n");
    md
}
