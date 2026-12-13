//! Metro and tram lines with changes between them (T-22 G2 part 2,
//! Section 46): stations 20 m down reached by escalators, trams along the
//! streets, timetables, fares, journeys planned door to door with at most
//! one change on foot, riders who decide again when a line stops or a
//! tram is full, and nobody moved anywhere a train or tram did not take
//! them.

use ec_sim::geo::EdgeKind;
use ec_sim::lines::*;
use ec_sim::lines_report::{self as lr, Transit};
use ec_sim::model::*;
use ec_sim::paired;
use ec_sim::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, TICKS_PER_MINUTE};
use ec_sim_core::PosMm;

const MIN: u64 = TICKS_PER_MINUTE;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn north_home(t: &Transit) -> PlaceId {
    t.invited.0
}

/// A workshop at Westworks.
fn workshop(w: &World) -> PlaceId {
    w.places
        .iter()
        .find(|p| p.kind == PlaceKind::Workshop && w.graph.node(p.node).pos.x < -2_000_000)
        .map(|p| p.id)
        .expect("a Westworks workshop")
}

#[test]
fn the_report_passes() {
    let rep = lr::run();
    for c in &rep.checks {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
    assert!(rep.checks.len() >= 20);
}

#[test]
fn a_metro_station_has_its_platform_twenty_metres_down_reached_by_escalators() {
    let mut p = paired::dense();
    let w = &mut p.w;
    w.submit(Command::BuildRoad {
        a: m(-320, 0),
        b: m(-420, 0),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .expect("a street west");
    w.submit(Command::PlaceBuilding {
        def: METRO_DEF.into(),
        front: m(-345, 6),
        rot: 0,
    })
    .expect("a metro station at the west end");
    let st = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::MetroStation)
        .expect("its platform")
        .clone();
    let plat = w.graph.node(st.node).pos;
    let ways: Vec<_> = w.graph.adjacency[st.node.index()]
        .iter()
        .map(|e| w.graph.edge(*e).clone())
        .filter(|e| !e.removed)
        .collect();
    assert_eq!(ways.len(), 1, "the platform is reached one way only");
    assert_eq!(ways[0].kind, EdgeKind::Stair);
    assert_eq!(ways[0].length_mm, access_walk_mm());
    let top = w.graph.node(ways[0].other(st.node)).pos;
    assert_eq!((top.x, top.y), (plat.x, plat.y), "straight down");
    assert_eq!(top.z - plat.z, METRO_DEPTH_MM);
    // 40 m of escalator at 0.75 m/s and 50 m of passages: 93 s.
    assert_eq!(walk_ticks(access_walk_mm()), 93);
    let v = w.vertical_audit();
    assert_eq!(v.escalators, 1);
    assert!(v.problems.is_empty(), "{:?}", v.problems);
}

#[test]
fn lines_are_refused_where_they_cannot_work() {
    let t = lr::transit_city();
    let mut w = t.p.w.clone();
    let mut no = |c: Command, why: &str| {
        let e = w.submit(c).expect_err(why);
        assert!(e.contains(why), "{e}");
    };
    no(
        Command::BuildLine {
            mode: LineMode::Metro,
            name: "Wrong".into(),
            stops: vec![t.northfield_stop, t.westworks],
        },
        "is not a metro station",
    );
    no(
        Command::BuildLine {
            mode: LineMode::Tram,
            name: "Twice".into(),
            stops: vec![t.northfield_stop, t.northfield_stop],
        },
        "already serves",
    );
    no(
        Command::BuildLine {
            mode: LineMode::Metro,
            name: " ".into(),
            stops: vec![t.westworks, t.market],
        },
        "needs a name",
    );
    no(
        Command::SuspendLine {
            line: t.metro,
            minutes: MAX_SUSPEND_MIN + 1,
        },
        "at most 24 hours",
    );
}

#[test]
fn the_planner_takes_a_line_only_when_it_is_five_minutes_quicker() {
    let t = lr::transit_city();
    let w = &t.p.w;
    let dep = at(t.day, 8, 0);
    let (home, work) = (north_home(&t), workshop(w));
    let p = w
        .town_line(home, work, dep)
        .expect("Northfield to Westworks by line");
    assert!(p.arrive + LINE_MARGIN <= dep + w.walk_est(home, work));
    // Market station to the stop beside the district's bus stop: there is
    // a way by line (the metro to Spine North and a walk), but walking is
    // quicker, so nobody takes it.
    assert!(w.line_plan_from(t.market, t.market_cross, dep).is_some());
    assert!(w.town_line(t.market, t.market_cross, dep).is_none());
}

/// When the run on leg `i` of `p` reaches where they get off.
fn off_at(w: &World, p: &LinePlan, i: usize) -> u64 {
    let c = w.lines_cache();
    let leg = &p.legs[i];
    let l = w.line(leg.line);
    let order = c.geoms[leg.line as usize].order(leg.dir);
    let at = |s: PlaceId| order.iter().find(|q| l.stops[q.0] == s).unwrap().1;
    p.boards[i] - at(leg.board) + at(leg.alight)
}

fn change_walk(w: &World, p: &LinePlan) -> u64 {
    w.lines_cache()
        .interchanges
        .iter()
        .find(|i| i.1 == p.legs[0].alight && i.3 == p.legs[1].board)
        .expect("a change on foot")
        .4
}

fn street(w: &mut World, a: (i64, i64), b: (i64, i64)) {
    let n = ((b.0 - a.0).abs().max((b.1 - a.1).abs()) + 199) / 200;
    for i in 0..n {
        let p = (a.0 + (b.0 - a.0) * i / n, a.1 + (b.1 - a.1) * i / n);
        let q = (
            a.0 + (b.0 - a.0) * (i + 1) / n,
            a.1 + (b.1 - a.1) * (i + 1) / n,
        );
        w.submit(Command::BuildRoad {
            a: m(p.0, p.1),
            b: m(q.0, q.1),
            kind: EdgeKind::Street,
            bend: None,
            raised: false,
        })
        .expect("a street");
    }
}

#[test]
fn a_change_leaves_time_to_walk_between_the_stops() {
    let t = lr::transit_city();
    let w = &t.p.w;
    let (home, work) = (north_home(&t), workshop(w));
    for h in [7, 8, 12, 17] {
        let p = w
            .line_plan_from(home, work, at(t.day, h, 3))
            .expect("a journey by line");
        assert_eq!(p.legs.len(), 2, "tram, then metro");
        assert_eq!(p.legs[0].line, t.tram);
        assert_eq!(p.legs[1].line, t.metro);
        assert!(p.boards[1] >= off_at(w, &p, 0) + change_walk(w, &p));
    }
}

#[test]
fn a_change_late_in_the_timetable_waits_for_the_next_train() {
    // A long tram line from the east reaches the North Road late in each
    // ten minutes; the walk to the metro at Spine North then misses the
    // train leaving soon after, so the plan is for the one after.
    let t = lr::transit_city();
    let mut w = t.p.w.clone();
    street(&mut w, (280, 400), (5_000, 400));
    for x in [4_900, 2_600, 320] {
        w.submit(Command::PlaceBuilding {
            def: TRAM_DEF.into(),
            front: m(x, 405),
            rot: 0,
        })
        .expect("a tram stop on the east street");
    }
    let east: Vec<PlaceId> = w
        .places
        .iter()
        .filter(|p| p.kind == PlaceKind::TramStop && w.graph.node(p.node).pos.y > 300_000)
        .filter(|p| w.graph.node(p.node).pos.y < 500_000)
        .map(|p| p.id)
        .collect();
    assert_eq!(east.len(), 3);
    w.submit(Command::BuildLine {
        mode: LineMode::Tram,
        name: "Eastway".into(),
        stops: east.clone(),
    })
    .expect("the Eastway line");
    let mut binding = 0;
    for min in (0..60).step_by(5) {
        let p = w
            .line_plan_from(east[0], workshop(&w), at(t.day, 9, min))
            .expect("Eastway, then the metro");
        assert_eq!(p.legs.len(), 2);
        let (off, walk) = (off_at(&w, &p, 0), change_walk(&w, &p));
        assert!(
            p.boards[1] >= off + walk,
            "due {} off {} walk {}",
            p.boards[1],
            off,
            walk
        );
        // A train left before they could walk there: it is not the one
        // planned for.
        if p.boards[1] >= off + walk && p.boards[1] - off > 10 * MIN - walk {
            binding += 1;
        }
    }
    assert!(binding > 0, "the walk decided which tram they catch");
}

#[test]
fn children_and_people_with_shopping_walk() {
    let t = lr::transit_city();
    let w = &t.p.w;
    let (home, work) = (north_home(&t), workshop(w));
    let dep = at(t.day, 8, 0);
    let adult = t.invited.1[0];
    let child = w
        .residents
        .iter()
        .find(|r| r.age >= 8 && r.age < 17 && r.state != ResState::Gone)
        .expect("a child")
        .id;
    let act = Activity {
        depart_at: dep,
        dest: work,
        purpose: Purpose::Work,
        carry: vec![],
    };
    assert!(w.takes_town_line(adult, home, &act, dep).is_some());
    assert!(w.takes_town_line(child, home, &act, dep).is_none());
    let carrying = Activity {
        carry: vec![child],
        ..act.clone()
    };
    assert!(w.takes_town_line(adult, home, &carrying, dep).is_none());
}

#[test]
fn a_clean_day_runs_to_time_and_everyone_arrives_as_planned() {
    let t = lr::transit_city();
    let mut w = t.p.w.clone();
    let (start, end) = (at(t.day, 6, 0), at(t.day, 10, 0));
    w.run_until(end);
    let done: Vec<_> = w.lines.done.iter().filter(|d| d.set_off >= start).collect();
    assert!(done.len() > 50, "{} journeys", done.len());
    assert!(done.iter().all(|d| d.arrived == d.planned));
    assert!(done.iter().any(|d| d.rides.len() == 2));
    for r in w.lines.past.iter().filter(|r| r.ran()) {
        for c in &r.calls[1..] {
            assert_eq!(c.arrived, Some(c.due));
        }
    }
    assert!(w.check_invariants().is_empty());
}

#[test]
fn a_stopped_line_holds_its_trains_and_riders_decide_again() {
    let t = lr::transit_city();
    let mut w = t.p.w.clone();
    let from = at(t.day, 8, 10) + 20;
    w.run_until(from);
    let aboard: Vec<ResidentId> = w
        .lines
        .runs
        .iter()
        .filter(|r| r.line == t.metro)
        .flat_map(|r| r.riders.iter().map(|x| x.who))
        .collect();
    assert!(!aboard.is_empty(), "riders on the metro at 08:10");
    w.submit(Command::SuspendLine {
        line: t.metro,
        minutes: 40,
    })
    .expect("stop the metro");
    let s0 = w.lines.stats.clone();
    w.run_until(from + 39 * MIN);
    // Nobody boards a stopped line; held trains go nowhere.
    assert!(w
        .lines
        .runs
        .iter()
        .filter(|r| r.line == t.metro)
        .all(|r| r.riders.is_empty()
            && matches!(
                r.phase,
                ec_sim::lines::RunPhase::Waiting | ec_sim::lines::RunPhase::Held
            )));
    let s = &w.lines.stats;
    assert!(s.held > s0.held);
    // The 08:20, 08:30 and 08:40 each way do not run, and no train leaves
    // any station while the line is stopped.
    assert!(
        s.cancelled >= s0.cancelled + 6,
        "{} cancelled",
        s.cancelled - s0.cancelled
    );
    for r in w
        .lines
        .runs
        .iter()
        .chain(&w.lines.past)
        .filter(|r| r.line == t.metro)
    {
        for c in &r.calls {
            assert!(
                c.departed.is_none_or(|d| d < from || d >= from + 40 * MIN),
                "the {} left {:?} at {:?}",
                r.leaves,
                c.stop,
                c.departed
            );
        }
    }
    // Market to Westworks is about 25 minutes on foot: quicker than waiting.
    assert!(s.got_off >= aboard.len() as u64);
    w.run_until(at(t.day, 10, 0));
    assert!(w
        .lines
        .past
        .iter()
        .filter(|r| r.line == t.metro && r.leaves >= from + 70 * MIN)
        .all(|r| r.calls.iter().skip(1).all(|c| c.arrived == Some(c.due))));
    assert!(w.check_invariants().is_empty());
}

#[test]
fn people_far_back_in_a_queue_for_a_full_tram_walk() {
    let t = lr::transit_city();
    let mut w = t.p.w.clone();
    w.set_line_places(t.tram, 6);
    let start = at(t.day, 6, 0);
    w.run_until(at(t.day, 10, 0));
    let late: Vec<u64> = w
        .lines
        .done
        .iter()
        .filter(|d| d.set_off >= start && d.left_behind > 0)
        .map(|d| d.arrived - d.planned)
        .collect();
    assert!(!late.is_empty());
    assert!(w.lines.stats.walked > 0);
    let mean = late.iter().sum::<u64>() / late.len() as u64;
    assert!(
        mean < 20 * MIN,
        "left behind and {} min late on average",
        mean / MIN
    );
    assert!(w
        .lines
        .past
        .iter()
        .filter(|r| r.line == t.tram)
        .all(|r| r.peak <= 6));
}

#[test]
fn a_ride_with_a_change_pays_two_fares() {
    let t = lr::transit_city();
    let mut w = t.p.w.clone();
    let start = at(t.day, 0, 0);
    let ledger0 = w.ledger.len();
    w.run_until(at(t.day, 12, 0));
    let chidi = t.invited.1[0];
    let hh = w.resident(chidi).household;
    let j = w
        .lines
        .done
        .iter()
        .find(|d| d.who == chidi && d.set_off >= start && d.rides.len() == 2)
        .expect("Chidi's journey to work")
        .clone();
    // Each ride is paid for as it is boarded: the tram, then the metro.
    let modes: Vec<LineMode> = j.rides.iter().map(|r| w.line(r.line).mode).collect();
    assert_eq!(modes, vec![LineMode::Tram, LineMode::Metro]);
    for r in &j.rides {
        let mode = w.line(r.line).mode;
        let reason = format!("{} fare", mode.word());
        assert!(
            w.ledger[ledger0..].iter().any(|e| e.tick == r.on
                && e.from == ec_sim_economy::ledger::Account::Household(hh)
                && e.to == ec_sim_economy::ledger::Account::External
                && e.amount == mode.fare_p()
                && e.reason == reason),
            "no {reason} at {}",
            r.on
        );
    }
    assert_eq!(TRAM_FARE_P + METRO_FARE_P, 600);
}

#[test]
fn a_save_with_riders_aboard_loads_and_runs_on_the_same() {
    let t = lr::transit_city();
    let mut w = t.p.w.clone();
    w.run_until(at(t.day, 8, 10) + 30);
    assert!(w
        .residents
        .iter()
        .any(|r| matches!(r.state, ResState::Line { .. })));
    let mut l = World::load_string(&w.save_string()).expect("load");
    assert_eq!(l.state_hash(), w.state_hash());
    let end = at(t.day, 9, 0);
    w.run_until(end);
    l.run_until(end);
    assert_eq!(l.state_hash(), w.state_hash());
}

#[test]
fn an_overfull_run_or_a_lost_rider_is_caught() {
    let t = lr::transit_city();
    let mut w = t.p.w.clone();
    w.run_until(at(t.day, 8, 10) + 30);
    assert!(w.lines_violations().is_empty());
    let i = w
        .lines
        .runs
        .iter()
        .position(|r| r.riders.len() > 1)
        .expect("a run with riders");
    let mut over = w.clone();
    over.lines.runs[i].places = 1;
    assert!(over.lines_violations().iter().any(|v| v.contains("places")));
    let mut lost = w.clone();
    let who = lost.lines.runs[i].riders[0].who;
    lost.lines.runs[i].riders.remove(0);
    assert!(lost
        .lines_violations()
        .iter()
        .any(|v| v.contains(&format!("{who}")) && v.contains("not among its riders")));
}

#[test]
fn a_world_without_lines_saves_as_before() {
    let p = paired::dense();
    assert!(!p.w.save_string().contains("\nlines "));
    let old = include_str!("fixtures/v9_s40_gateway.ecsave");
    let w = World::load_string(old).expect("an older save loads");
    assert!(w.lines.lines.is_empty());
}

#[test]
fn a_road_the_trams_cannot_do_without_cannot_be_removed() {
    let t = lr::transit_city();
    let mut w = t.p.w.clone();
    w.run_until(at(t.day, 8, 10) + 30);
    assert!(w
        .lines
        .runs
        .iter()
        .any(|r| r.line == t.tram && !r.riders.is_empty()));
    // Every road the Northfield trams run along with no other way round.
    let mut refused = 0;
    for r in 0..w.roads.len() as u32 {
        let mut c = w.clone();
        let before = c.lines_cache().geoms[t.tram as usize].sec_mm.clone();
        match c.submit(Command::RemoveRoad { road: RoadId(r) }) {
            Err(e) if e.contains("Northfield line") => refused += 1,
            Err(_) => {}
            Ok(_) => {
                // Removed: the trams still have their way (perhaps a
                // longer one), and the day goes on.
                let g = c.lines_cache().geoms[t.tram as usize].clone();
                assert_eq!(g.sec_mm.len(), before.len(), "road {r} broke the line");
                c.run_until(at(t.day, 8, 40));
                assert!(c.check_invariants().is_empty());
            }
        }
    }
    assert!(refused > 0, "some roads carry the trams with no way round");
}
