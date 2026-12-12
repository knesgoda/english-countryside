//! People on foot at junction crossings (SYS-10 with SYS-02, T-30 G2):
//! which roads someone walking through a junction crosses, waiting at the
//! kerb for a gap (and turning drivers giving way, Highway Code rule H2),
//! zebras, pedestrian lights with and without traffic lights, families
//! crossing together, and waits that survive a save or a change to the
//! roads. Every second of every run is checked: nobody is ever on a crossing
//! with a vehicle over it, and nobody waits at a kerb for ever.

use ec_sim::crossings::*;
use ec_sim::folk::WALK_MM_PER_TICK;
use ec_sim::geo::{CrossingKind, EdgeKind};
use ec_sim::model::*;
use ec_sim::settlement::MemberSpec;
use ec_sim::*;
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_tick, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};

const MIN: Tick = TICKS_PER_MINUTE;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn road(w: &mut World, a: (i64, i64), b: (i64, i64)) {
    w.submit(Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap_or_else(|e| panic!("road {a:?}-{b:?}: {e}"));
}

fn cottage(w: &mut World, x: i64, y: i64, rot: u32) -> PlaceId {
    w.submit(Command::PlaceBuilding {
        def: "ec.cottage".into(),
        front: m(x, y),
        rot,
    })
    .unwrap_or_else(|e| panic!("cottage at {x},{y}: {e}"));
    let b = BuildingId(w.buildings.len() as u32 - 1);
    w.places.iter().find(|p| p.building == b).unwrap().id
}

fn household(
    w: &mut World,
    home: PlaceId,
    surname: &str,
    people: &[(&str, u32)],
) -> Vec<ResidentId> {
    let first = w.residents.len() as u32;
    w.submit(Command::InviteHousehold {
        home,
        surname: surname.into(),
        members: people
            .iter()
            .map(|(g, a)| MemberSpec {
                given: (*g).into(),
                age: *a,
                job: None,
                sociable: Some(0),
            })
            .collect(),
        kin: None,
    })
    .unwrap();
    (0..people.len() as u32)
        .map(|i| ResidentId(first + i))
        .collect()
}

struct Cross {
    w: World,
    j: JunctionId,
    region: PlaceId,
    /// Pat Ford and her son Kit, on Main Street east (south side).
    pat: ResidentId,
    kit: ResidentId,
    /// Hal Hale, on South Lane.
    hal: ResidentId,
    /// Drivers: Lou Lowe on Main Street west, Max Moss on South Lane.
    lou: ResidentId,
    max: ResidentId,
    /// Homes to walk to: on Main Street west (south side), North Lane.
    west: PlaceId,
    north: PlaceId,
}

fn cross(seed: u64) -> Cross {
    let mut w = World::blank(seed);
    w.submit(Command::SetSettlement {
        enabled: false,
        max_households: 0,
    })
    .unwrap();
    road(&mut w, (300, 0), (0, 0));
    road(&mut w, (0, 0), (-300, 0));
    road(&mut w, (0, 0), (0, -250));
    road(&mut w, (0, 0), (0, 250));
    let east = cottage(&mut w, 40, -6, 2);
    let west = cottage(&mut w, -40, -6, 2);
    let lowe = cottage(&mut w, -60, 6, 0);
    let hale = cottage(&mut w, -6, -40, 1);
    let moss = cottage(&mut w, -6, -60, 1);
    let north = cottage(&mut w, -6, 40, 1);
    let f = household(&mut w, east, "Ford", &[("Pat", 35), ("Kit", 6)]);
    let hal = household(&mut w, hale, "Hale", &[("Hal", 40)])[0];
    let lou = household(&mut w, lowe, "Lowe", &[("Lou", 40)])[0];
    let max = household(&mut w, moss, "Moss", &[("Max", 40)])[0];
    household(&mut w, west, "West", &[("Wyn", 70)]);
    household(&mut w, north, "North", &[("Nia", 70)]);
    let region = w.region_place().expect("the towns");
    w.run_until(at(1, 1, 0));
    for (d, home) in [(lou, lowe), (max, moss)] {
        let h = w.resident(d).household;
        w.households[h.index()].cash_p += 400_000;
        w.ledger.push(LedgerEntry {
            tick: w.tick,
            ledger: Ledger::Money,
            from: Account::External,
            to: Account::Household(h),
            amount: 400_000,
            reason: "savings brought from the region".into(),
            reference: None,
        });
        w.buy_car(h, home);
    }
    let node = w.graph.nodes.iter().find(|n| n.pos == m(0, 0)).unwrap().id;
    let j = w.junctions.junction_at(node).unwrap().id;
    Cross {
        w,
        j,
        region,
        pat: f[0],
        kit: f[1],
        hal,
        lou,
        max,
        west,
        north,
    }
}

/// Run a second at a time to `t`, with every vehicle, junction and
/// crossing check holding every second.
fn run_checked(w: &mut World, t: Tick) {
    while w.tick < t {
        let next = w.tick + 1;
        w.run_until(next);
        let v = w.vehicle_violations();
        assert!(v.is_empty(), "{}: {v:?}", fmt_tick(w.tick));
    }
}

fn run_for(w: &mut World, dt: Tick) {
    let t = w.tick + dt;
    run_checked(w, t);
}

/// Run a second at a time until `pred` holds, up to `limit`.
fn run_until_that(w: &mut World, limit: Tick, pred: impl Fn(&World) -> bool) {
    while !pred(w) {
        assert!(w.tick < limit, "not by {}", fmt_tick(limit));
        let t = w.tick + 1;
        run_checked(w, t);
    }
}

/// The leg of `j` pointing that way: (1, 0) east, (0, -1) south...
fn leg(w: &World, j: JunctionId, dir: (i64, i64)) -> ApproachId {
    *w.junctions.junctions[j.index()]
        .approaches
        .iter()
        .find(|a| {
            let d = w.junctions.approach(**a).dir;
            d.0 * dir.0 + d.1 * dir.1 > 900
        })
        .expect("a leg that way")
}

fn crossing(w: &World, a: ApproachId) -> CrossingId {
    w.junctions.crossing_on(a).expect("a crossing").id
}

fn set_crossing(w: &mut World, a: ApproachId, kind: CrossingKind) {
    let c = crossing(w, a);
    w.submit(Command::SetCrossing { crossing: c, kind })
        .unwrap();
}

/// The household car `r` drives.
fn car(w: &World, r: ResidentId) -> MoverId {
    let h = w.resident(r).household;
    MoverId::Car(
        w.transport
            .vehicles
            .iter()
            .find(|v| v.owner == h)
            .expect("a car")
            .id,
    )
}

/// The legs `rid` would cross at `j` walking to `dest` now, and the ticks
/// from setting off until they reach the kerb there.
fn walk_plan(w: &World, rid: ResidentId, dest: PlaceId, j: JunctionId) -> (Vec<ApproachId>, Tick) {
    let mut c = w.clone();
    c.walk_now(rid, dest, &[]).unwrap();
    let ResState::Walking(t) = &c.resident(rid).state else {
        panic!("walking")
    };
    match c
        .walk_kerbs(&t.route)
        .into_iter()
        .find(|k| k.junction == Some(j))
    {
        Some(k) => (
            k.legs,
            ((k.kerb_mm + WALK_MM_PER_TICK - 1) / WALK_MM_PER_TICK) as Tick,
        ),
        None => (vec![], 0),
    }
}

/// Ticks from setting off for the towns until reaching the stop line at `j`.
fn drive_lead(w: &World, rid: ResidentId, dest: PlaceId, j: JunctionId) -> Tick {
    let mut c = w.clone();
    c.drive_now(rid, dest).unwrap();
    let mv = c.traffic.mover(car(&c, rid)).unwrap();
    let ctl = mv.controls.iter().find(|x| x.junction == j).unwrap();
    mv.time_to(ctl.stop_mm) - c.tick
}

/// How long `rid` takes to walk to `dest` with nobody about.
fn walk_alone(w: &World, rid: ResidentId, dest: PlaceId) -> Tick {
    let mut c = w.clone();
    let start = c.tick;
    c.walk_now(rid, dest, &[]).unwrap();
    let limit = c.tick + 10 * MIN;
    run_until_that(&mut c, limit, |c| {
        c.resident(rid).state == ResState::At(dest)
    });
    c.tick - start
}

/// When `rid`, walking, set off.
fn set_off(w: &World, rid: ResidentId) -> Tick {
    match &w.resident(rid).state {
        ResState::Walking(t) => t.depart,
        s => panic!("not walking: {s:?}"),
    }
}

/// Set `walker` off for `dest` and `driver` off for the towns so that the
/// walker reaches the kerb at `j` at `t0` and the car its stop line at
/// `t0 + offset` (offset may be negative). Returns `t0`; what happens at
/// `t0` is seen once the world has run to `t0 + 1`.
fn meet(walker: ResidentId, dest: PlaceId, driver: ResidentId, offset: i64, c: &mut Cross) -> Tick {
    let (legs, walk) = walk_plan(&c.w, walker, dest, c.j);
    assert!(!legs.is_empty(), "the walk crosses a road at the junction");
    let drive = drive_lead(&c.w, driver, c.region, c.j) as i64;
    let now = c.w.tick as i64;
    // Walker sets off at now + a, driver at now + b.
    let a = (drive - offset - walk as i64).max(0);
    let b = a + walk as i64 + offset - drive;
    let (a, b) = if b < 0 { (a - b, 0) } else { (a, b) };
    let mut order = [(a, true), (b, false)];
    order.sort();
    for (t, is_walker) in order {
        run_checked(&mut c.w, (now + t) as Tick);
        if is_walker {
            c.w.walk_now(walker, dest, &[]).unwrap();
        } else {
            c.w.drive_now(driver, c.region).unwrap();
        }
    }
    (now + a) as Tick + walk
}

/// What `rid` is waiting for at the kerb, if anything.
fn kerb_wait(w: &World, rid: ResidentId) -> Option<String> {
    w.walkers
        .walker(rid)
        .filter(|x| x.held)
        .map(|x| x.why.clone())
}

#[test]
fn people_cross_as_few_roads_as_they_can() {
    let c = cross(1);
    let w = &c.w;
    let (east, west, south, north) = (
        leg(w, c.j, (1, 0)),
        leg(w, c.j, (-1, 0)),
        leg(w, c.j, (0, -1)),
        leg(w, c.j, (0, 1)),
    );
    // Main Street is the main road through the crossroads.
    assert!(w.junctions.approach(east).priority && w.junctions.approach(west).priority);
    assert!(!w.junctions.approach(south).priority && !w.junctions.approach(north).priority);
    // Up South Lane and on up North Lane: over Main Street once.
    assert_eq!(walk_plan(w, c.hal, c.north, c.j).0, vec![west]);
    // Along Main Street from the east: over South Lane.
    assert_eq!(walk_plan(w, c.pat, c.west, c.j).0, vec![south]);
    // From the south side of Main Street east to a door on the west side of
    // North Lane: over Main Street once and a lane once, at the junction
    // (rather than over Main Street and then North Lane away from it). Of
    // the two equally short ways round, the first found is kept.
    assert_eq!(walk_plan(w, c.pat, c.north, c.j).0, vec![south, west]);
    // Round the corner from South Lane into Main Street west: no road.
    assert_eq!(walk_plan(w, c.hal, c.west, c.j).0, vec![]);
}

#[test]
fn nothing_is_kept_until_crossings_matter() {
    // A village with no vehicles, lights or signal crossings saves exactly
    // as before: no crossing records, no events.
    let (mut w, _) = ec_sim::t05::build(ec_sim::t05::T05_SEED);
    w.run_until(at(2, 0, 0));
    assert!(!w.walkers.tracking);
    assert_eq!(w.walkers, Walkers::default());
    assert!(!w.save_string().contains("walkers"));
    // Here too, until the first car moves; a walk takes exactly as long.
    let mut c = cross(2);
    let alone = c.w.tick + walk_alone(&c.w, c.hal, c.north);
    c.w.walk_now(c.hal, c.north, &[]).unwrap();
    assert!(!c.w.walkers.tracking && c.w.walkers.walkers.is_empty());
    let limit = c.w.tick + 10 * MIN;
    run_until_that(&mut c.w, limit, |w| {
        w.resident(c.hal).state == ResState::At(c.north)
    });
    assert_eq!(c.w.tick, alone);
    // The first car on the roads picks up everyone already walking.
    c.w.walk_now(c.pat, c.west, &[c.kit]).unwrap();
    run_for(&mut c.w, 20);
    c.w.drive_now(c.lou, c.region).unwrap();
    assert!(c.w.walkers.tracking);
    let pat = c.w.walkers.walker(c.pat).expect("Pat picked up");
    let kit = c.w.walkers.walker(c.kit).expect("Kit picked up");
    assert_eq!((pat.party, kit.party), (c.pat, c.pat), "walking together");
    assert_eq!(pat.mm_at(c.w.tick), 20 * WALK_MM_PER_TICK);
}

#[test]
fn at_an_unmarked_crossing_people_wait_for_a_gap() {
    let mut c = cross(3);
    let west = leg(&c.w, c.j, (-1, 0));
    // Hal reaches the kerb to cross Main Street just as Lou's car, going
    // straight on to the towns, is 2 s from the junction.
    let alone = walk_alone(&c.w, c.hal, c.north);
    let t0 = meet(c.hal, c.north, c.lou, 2, &mut c);
    let alone = set_off(&c.w, c.hal) + alone;
    run_checked(&mut c.w, t0 + 1);
    let why = kerb_wait(&c.w, c.hal).expect("Hal waits at the kerb");
    assert!(
        why.starts_with("waiting for a gap in the traffic on"),
        "{why}"
    );
    // He goes once the car is through, and arrives late by the wait.
    let limit = t0 + MIN;
    run_until_that(&mut c.w, limit, |w| kerb_wait(w, c.hal).is_none());
    let waited = c.w.walkers.walker(c.hal).unwrap().waited;
    assert!((2..=8).contains(&waited), "waited {waited}s");
    let car = c.w.traffic.mover(car(&c.w, c.lou)).unwrap();
    assert_eq!(car.waited, 0, "the car did not wait: {}", car.why);
    let limit = c.w.tick + 10 * MIN;
    run_until_that(&mut c.w, limit, |w| {
        w.resident(c.hal).state == ResState::At(c.north)
    });
    assert_eq!(c.w.tick, alone + waited, "late by exactly the wait");
    let s = c.w.walkers.stats(crossing(&c.w, west));
    assert_eq!((s.across, s.waited), (1, waited));
    assert!(
        c.w.walkers.walker(c.hal).is_none(),
        "record gone on arrival"
    );
}

#[test]
fn turning_drivers_give_way_to_people_crossing() {
    let mut c = cross(4);
    let south = leg(&c.w, c.j, (0, -1));
    // Max turns right out of South Lane for the towns and reaches the line
    // a second before Pat, walking along Main Street, reaches the kerb to
    // cross the lane. Under rule H2 he waits for her; she does not wait.
    let alone = walk_alone(&c.w, c.pat, c.west);
    let t0 = meet(c.pat, c.west, c.max, -1, &mut c);
    let alone = set_off(&c.w, c.pat) + alone;
    let limit = t0 + MIN;
    run_until_that(&mut c.w, limit, |w| {
        w.walkers
            .walker(c.pat)
            .is_some_and(|p| p.next == 1 && !p.on_crossing(0, w.tick))
    });
    let carm = c.w.traffic.mover(car(&c.w, c.max)).unwrap().clone();
    assert!(carm.waited > 0 || carm.queued, "Max waited for Pat");
    let s = c.w.walkers.stats(crossing(&c.w, south));
    assert_eq!((s.across, s.waited, s.gave_way), (1, 0, 1));
    let limit = c.w.tick + 10 * MIN;
    run_until_that(&mut c.w, limit, |w| {
        w.resident(c.pat).state == ResState::At(c.west)
    });
    assert_eq!(c.w.tick, alone, "Pat was not held up");
}

#[test]
fn drivers_stop_for_people_at_a_zebra() {
    let mut c = cross(5);
    let west = leg(&c.w, c.j, (-1, 0));
    set_crossing(&mut c.w, west, CrossingKind::Zebra);
    // As in the unmarked case, but over a zebra: Hal walks straight on and
    // Lou's car gives way.
    let alone = walk_alone(&c.w, c.hal, c.north);
    let t0 = meet(c.hal, c.north, c.lou, 1, &mut c);
    let alone = set_off(&c.w, c.hal) + alone;
    run_checked(&mut c.w, t0 + 2);
    assert_eq!(kerb_wait(&c.w, c.hal), None);
    let carm = c.w.traffic.mover(car(&c.w, c.lou)).unwrap();
    assert!(carm.why.starts_with(FOR_PEOPLE), "{}", carm.why);
    let limit = c.w.tick + 10 * MIN;
    run_until_that(&mut c.w, limit, |w| {
        w.resident(c.hal).state == ResState::At(c.north)
    });
    assert_eq!(c.w.tick, alone);
    let s = c.w.walkers.stats(crossing(&c.w, west));
    assert_eq!((s.across, s.waited, s.gave_way), (1, 0, 1));
}

#[test]
fn pedestrian_lights_stop_the_traffic_for_the_green_man() {
    let mut c = cross(6);
    let west = leg(&c.w, c.j, (-1, 0));
    set_crossing(&mut c.w, west, CrossingKind::Signal);
    assert!(c.w.walkers.tracking, "a signal crossing turns crossings on");
    assert_eq!(c.w.walkers.pelicans.len(), 1);
    run_for(&mut c.w, PEL_TRAFFIC);
    // Hal presses the button; Lou's car reaches the line 5 s later.
    let t0 = meet(c.hal, c.north, c.lou, 5, &mut c);
    run_checked(&mut c.w, t0 + 1);
    let why = kerb_wait(&c.w, c.hal).expect("waiting");
    assert!(why.starts_with("waiting for the green man"), "{why}");
    let p = |w: &World| w.walkers.pelican(c.j).unwrap().state;
    // Amber for traffic, then the green man.
    assert_eq!(p(&c.w), WalkLight::Amber);
    run_checked(&mut c.w, t0 + PEL_AMBER + 1);
    assert_eq!(p(&c.w), WalkLight::Walk);
    assert!(c.w.green_man(c.j));
    assert_eq!(kerb_wait(&c.w, c.hal), None, "Hal crosses on the green man");
    run_checked(&mut c.w, t0 + 6);
    let carm = c.w.traffic.mover(car(&c.w, c.lou)).unwrap();
    assert!(
        carm.queued
            && carm
                .why
                .starts_with("stopped at the pedestrian crossing lights"),
        "{}",
        carm.why
    );
    // Red man, then traffic again: the car goes.
    run_checked(&mut c.w, t0 + PEL_AMBER + PEL_WALK + 1);
    assert_eq!(p(&c.w), WalkLight::Clear);
    run_checked(&mut c.w, t0 + PEL_AMBER + PEL_WALK + PEL_CLEAR + 1);
    assert_eq!(p(&c.w), WalkLight::Traffic);
    let limit = c.w.tick + 5;
    run_until_that(&mut c.w, limit, |w| {
        w.traffic.mover(car(w, c.lou)).is_some_and(|m| !m.queued)
    });
    let s = c.w.walkers.stats(crossing(&c.w, west));
    assert_eq!((s.across, s.waited, s.walk_stages), (1, PEL_AMBER, 1));
    // Nobody else waiting: the lights rest with traffic going.
    run_for(&mut c.w, 2 * MIN);
    assert_eq!(p(&c.w), WalkLight::Traffic);
    assert!(!c.w.walkers.pelican(c.j).unwrap().pending);
}

#[test]
fn traffic_lights_give_people_their_own_stage() {
    let mut c = cross(7);
    let west = leg(&c.w, c.j, (-1, 0));
    c.w.submit(Command::SetJunctionLights {
        junction: c.j,
        on: true,
    })
    .unwrap();
    set_crossing(&mut c.w, west, CrossingKind::Signal);
    assert!(
        c.w.walkers.pelicans.is_empty(),
        "the traffic lights run the crossing"
    );
    run_for(&mut c.w, MIN);
    let t0 = meet(c.hal, c.north, c.lou, 3, &mut c);
    run_checked(&mut c.w, t0 + 1);
    assert!(kerb_wait(&c.w, c.hal).is_some_and(|w| w.starts_with("waiting for the green man")));
    let limit = t0 + MIN;
    run_until_that(&mut c.w, limit, |w| w.green_man(c.j));
    // Every approach on red while the green man shows.
    let aps = c.w.junctions.junctions[c.j.index()].approaches.clone();
    for a in &aps {
        assert_eq!(c.w.aspect(c.j, *a), Some(Aspect::Red));
    }
    assert_eq!(c.w.traffic.lights(c.j).unwrap().state, LightState::Walk);
    run_for(&mut c.w, 1);
    assert_eq!(kerb_wait(&c.w, c.hal), None);
    let limit = c.w.tick + 10 * MIN;
    run_until_that(&mut c.w, limit, |w| {
        w.resident(c.hal).state == ResState::At(c.north)
    });
    // Lou's car went through on its next green.
    let gone = |w: &World| {
        w.traffic.mover(car(w, c.lou)).is_none_or(|m| {
            m.controls
                .iter()
                .position(|x| x.junction == c.j)
                .is_none_or(|i| m.next as usize > i)
        })
    };
    let limit = c.w.tick + 2 * MIN;
    run_until_that(&mut c.w, limit, gone);
    let s = c.w.walkers.stats(crossing(&c.w, west));
    assert_eq!((s.across, s.walk_stages), (1, 1));
}

#[test]
fn a_wait_at_the_kerb_survives_a_save() {
    let mut c = cross(8);
    let west = leg(&c.w, c.j, (-1, 0));
    set_crossing(&mut c.w, west, CrossingKind::Signal);
    let t0 = meet(c.hal, c.north, c.lou, 2, &mut c);
    run_checked(&mut c.w, t0 + 2);
    assert!(kerb_wait(&c.w, c.hal).is_some());
    let text = c.w.save_string();
    assert!(text.contains("walkers"));
    let mut b = World::load_string(&text).expect("load");
    assert_eq!(b.state_hash(), c.w.state_hash());
    let end = t0 + 5 * MIN;
    run_checked(&mut c.w, end);
    run_checked(&mut b, end);
    assert_eq!(b.state_hash(), c.w.state_hash());
    assert_eq!(b.resident(c.hal).state, ResState::At(c.north));
}

#[test]
fn a_parent_and_child_wait_and_cross_together() {
    let mut c = cross(9);
    let south = leg(&c.w, c.j, (0, -1));
    set_crossing(&mut c.w, south, CrossingKind::Signal);
    run_for(&mut c.w, MIN);
    c.w.walk_now(c.pat, c.west, &[c.kit]).unwrap();
    let limit = c.w.tick + 2 * MIN;
    run_until_that(&mut c.w, limit, |w| kerb_wait(w, c.pat).is_some());
    assert!(
        kerb_wait(&c.w, c.kit).is_some(),
        "Kit waits with his mother"
    );
    let limit = c.w.tick + MIN;
    run_until_that(&mut c.w, limit, |w| kerb_wait(w, c.pat).is_none());
    assert_eq!(kerb_wait(&c.w, c.kit), None, "and crosses with her");
    let limit = c.w.tick + 10 * MIN;
    run_until_that(&mut c.w, limit, |w| {
        w.resident(c.pat).state == ResState::At(c.west)
    });
    assert_eq!(
        c.w.resident(c.kit).state,
        ResState::At(c.west),
        "arriving together"
    );
    let s = c.w.walkers.stats(crossing(&c.w, south));
    assert_eq!(s.across, 2);
}

#[test]
fn changes_to_the_roads_keep_or_release_people_waiting() {
    let mut c = cross(10);
    let west = leg(&c.w, c.j, (-1, 0));
    set_crossing(&mut c.w, west, CrossingKind::Signal);
    run_for(&mut c.w, MIN);
    // Hal presses the button just after a green man, so waits 20 s.
    c.w.walk_now(c.pat, c.north, &[]).unwrap();
    let limit = c.w.tick + 2 * MIN;
    run_until_that(&mut c.w, limit, |w| {
        w.walkers.walker(c.pat).is_some_and(|p| p.next == 1)
    });
    c.w.walk_now(c.hal, c.north, &[]).unwrap();
    let limit = c.w.tick + 2 * MIN;
    run_until_that(&mut c.w, limit, |w| kerb_wait(w, c.hal).is_some());
    let held_at = c.w.walkers.walker(c.hal).unwrap().held_at;
    // A road built elsewhere: he keeps his place at the kerb.
    road(&mut c.w, (-300, 0), (-300, -100));
    let h = c.w.walkers.walker(c.hal).unwrap();
    assert!(h.held && h.held_at == held_at, "{h:?}");
    // The signal crossing taken away: unmarked, nothing coming, he goes.
    set_crossing(&mut c.w, west, CrossingKind::Unmarked);
    assert!(c.w.walkers.pelicans.is_empty());
    run_for(&mut c.w, 1);
    assert_eq!(kerb_wait(&c.w, c.hal), None);
    let waited = c.w.walkers.walker(c.hal).unwrap().waited;
    assert!(waited > 0);
    let limit = c.w.tick + 10 * MIN;
    run_until_that(&mut c.w, limit, |w| {
        w.resident(c.hal).state == ResState::At(c.north)
    });
    // And with North Lane removed while someone waits to cross towards it,
    // they turn back, released from the kerb.
    let mut d = cross(11);
    let west = leg(&d.w, d.j, (-1, 0));
    set_crossing(&mut d.w, west, CrossingKind::Signal);
    d.w.walk_now(d.pat, d.north, &[]).unwrap();
    let limit = d.w.tick + 2 * MIN;
    run_until_that(&mut d.w, limit, |w| {
        w.walkers.walker(d.pat).is_some_and(|p| p.next == 1)
    });
    d.w.walk_now(d.hal, d.north, &[]).unwrap();
    let limit = d.w.tick + 2 * MIN;
    run_until_that(&mut d.w, limit, |w| kerb_wait(w, d.hal).is_some());
    let lane =
        d.w.roads
            .iter()
            .find(|r| !r.removed && (r.a == m(0, 250) || r.b == m(0, 250)))
            .map(|r| r.id)
            .expect("North Lane");
    d.w.submit(Command::RemoveRoad { road: lane }).unwrap();
    assert_eq!(
        kerb_wait(&d.w, d.hal),
        None,
        "nothing to cross on the way back"
    );
    let home = d.w.resident(d.hal).home;
    let limit = d.w.tick + 10 * MIN;
    run_until_that(&mut d.w, limit, |w| {
        w.resident(d.hal).state == ResState::At(home)
    });
}

/// The save as a build from before crossings acted on people would have
/// written it: no `walkers` chunk.
fn without_walkers(save: &str) -> String {
    let mut lines = save.split_inclusive('\n');
    let first = lines.next().unwrap();
    let mut f = first.split_ascii_whitespace();
    let (magic, version, n) = (
        f.next().unwrap(),
        f.next().unwrap(),
        f.next().unwrap().parse::<usize>().unwrap(),
    );
    let manifest: Vec<(String, usize, String)> = (0..n)
        .map(|_| {
            let l = lines.next().unwrap();
            let p: Vec<&str> = l.split_ascii_whitespace().collect();
            (p[0].to_string(), p[1].parse().unwrap(), p[2].to_string())
        })
        .collect();
    let mut at = first.len()
        + manifest
            .iter()
            .map(|m| format!("{} {} {}\n", m.0, m.1, m.2).len())
            .sum::<usize>();
    let mut head = String::new();
    let mut body = String::new();
    let kept: Vec<&(String, usize, String)> =
        manifest.iter().filter(|m| m.0 != "walkers").collect();
    for m in &manifest {
        let chunk = &save[at..at + m.1];
        at += m.1;
        if m.0 != "walkers" {
            body.push_str(chunk);
        }
    }
    head.push_str(&format!("{magic} {version} {}\n", kept.len()));
    for m in kept {
        head.push_str(&format!("{} {} {}\n", m.0, m.1, m.2));
    }
    head + &body
}

#[test]
fn signal_crossings_work_in_saves_from_before_crossings_acted() {
    // A crossroads with pedestrian lights on Main Street west and nobody
    // driving yet, saved by an older build (no `walkers` chunk).
    let mut c = cross(12);
    let west = leg(&c.w, c.j, (-1, 0));
    set_crossing(&mut c.w, west, CrossingKind::Signal);
    let old = without_walkers(&c.w.save_string());
    assert!(!old.contains("\nwalkers "));
    let mut w = World::load_string(&old).expect("load");
    // The signal crossing turns crossings on, with its lights.
    assert!(w.walkers.tracking);
    assert_eq!(w.walkers.pelicans.len(), 1);
    w.walk_now(c.hal, c.north, &[]).unwrap();
    let limit = w.tick + 2 * MIN;
    run_until_that(&mut w, limit, |w| kerb_wait(w, c.hal).is_some());
    let limit = w.tick + MIN;
    run_until_that(&mut w, limit, |w| kerb_wait(w, c.hal).is_none());
    let limit = w.tick + 10 * MIN;
    run_until_that(&mut w, limit, |w| {
        w.resident(c.hal).state == ResState::At(c.north)
    });
    // An older save with a car on the road and no signal crossings: the car
    // turns them on, and people already walking are picked up.
    let mut d = cross(13);
    d.w.walk_now(d.hal, d.north, &[]).unwrap();
    d.w.drive_now(d.lou, d.region).unwrap();
    let old = without_walkers(&d.w.save_string());
    let w = World::load_string(&old).expect("load");
    assert!(w.walkers.tracking && w.walkers.walker(d.hal).is_some());
    assert!(w.vehicle_violations().is_empty());
}

/// At a T-junction the pavement on the side with no road goes straight on.
/// Someone crossing an arm from there crosses its mouth, level with the
/// corner on the far side, not slant through the middle of the junction
/// where traffic turning between the other two arms goes (the T-15 scale
/// runs found people hit there, with neither side giving way: the turning
/// car's way does not use the arm being crossed).
#[test]
fn at_a_t_junction_people_cross_the_mouth_of_the_arm_not_the_junction() {
    let mut w = World::blank(7);
    w.submit(Command::SetSettlement {
        enabled: false,
        max_households: 0,
    })
    .unwrap();
    road(&mut w, (300, 0), (0, 0));
    road(&mut w, (0, 0), (-300, 0));
    road(&mut w, (0, 0), (0, -250));
    let from = cottage(&mut w, 40, 6, 0);
    let to = cottage(&mut w, 6, -40, 3);
    let who = household(&mut w, from, "Ford", &[("Pat", 35)])[0];
    household(&mut w, to, "Hale", &[("Hal", 40)]);
    w.run_until(at(1, 1, 0));
    let node = w.graph.nodes.iter().find(|n| n.pos == m(0, 0)).unwrap().id;
    let j = w.junctions.junction_at(node).unwrap().id;
    let east = leg(&w, j, (1, 0));
    let mut c = w.clone();
    c.walk_now(who, to, &[]).unwrap();
    let ResState::Walking(t) = &c.resident(who).state else {
        panic!("walking")
    };
    let k = c
        .walk_kerbs(&t.route)
        .into_iter()
        .find(|k| k.junction == Some(j))
        .expect("a crossing at the junction");
    assert_eq!(k.legs, vec![east], "over Main Street east, the one road");
    let (a, b) = (k.path[0], *k.path.last().unwrap());
    // Over the arm square: both ends as far along it as the far corner.
    assert_eq!(a.x, b.x, "square across the arm: {:?}", k.path);
    assert!(
        k.path.iter().all(|p| p.x >= 4_000),
        "clear of the junction's middle: {:?}",
        k.path
    );
    // Their body goes that way too.
    let mut c2 = c.clone();
    let mid = (k.kerb_mm + k.off_mm) / 2;
    let when = c2.tick + (mid / WALK_MM_PER_TICK) as Tick;
    let dt = when - c2.tick;
    run_for(&mut c2, dt);
    let body = c2.walker_body_at(who, c2.tick).expect("walking");
    assert!(body.x >= 4_000, "on the crossing at {body:?}");
}
