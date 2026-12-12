//! Tests of what the T-15 scale runs found, where they need the crate's
//! insides.

use super::*;
use crate::t30;

/// Turning traffic gives way to people waiting at a kerb to cross; it
/// must not give way to someone lying in the road after a collision, or
/// to whoever stays with them. That held turning cars, and the ambulance
/// queued behind them, for ever at the 3k region's main junction.
#[test]
fn someone_down_at_a_kerb_is_not_given_way_to_as_if_waiting_to_cross() {
    let f = t30::crossroads_on_foot(t30::T30_SEED);
    let (out, _) = t30::run_world(&f, t30::Control::OnFootUnmarked, None, None);
    let (t0, n) = out.yield_busiest;
    assert!(n > 0, "nobody gave way to people on foot");
    // A moment near the busiest when a turning vehicle waits for someone
    // at the kerb (not on the crossing).
    let waiting = |w: &World| -> Vec<ec_sim_logistics::traffic::Control> {
        w.traffic
            .movers
            .iter()
            .filter(|m| m.why.contains("waiting to cross"))
            .filter_map(|m| m.control().cloned())
            .collect()
    };
    let (t, mut w, held) = (0..1200)
        .map(|dt| t0.saturating_sub(600) + dt)
        .find_map(|t| {
            let (_, w) = t30::run_world(&f, t30::Control::OnFootUnmarked, None, Some(t));
            let held = waiting(&w);
            (w.tick == t && !held.is_empty()).then_some((t, w, held))
        })
        .expect("a vehicle waiting for someone at a kerb");
    let waits = |w: &World| {
        held.iter()
            .filter(|c| {
                w.walkers_block(c)
                    .is_some_and(|b| b.1.contains("waiting to cross"))
            })
            .count()
    };
    assert_eq!(waits(&w), held.len());
    // The same people, down in the road after a collision instead.
    for x in w.walkers.walkers.iter_mut().filter(|x| x.held) {
        x.down_mm = Some(x.mm_at(t));
    }
    assert_eq!(waits(&w), 0, "still giving way to people who are down");
}

/// Where a vehicle stands, worked out once per queue, is where it stands
/// worked out one vehicle at a time.
#[test]
fn queue_positions_worked_out_once_match_one_at_a_time() {
    let f = t30::crossroads(t30::T30_SEED);
    let (out, _) = t30::run_world(&f, t30::Control::Signs, None, None);
    let (t, n) = out.busiest;
    assert!(n > 2, "no queue to look at");
    let (_, w) = t30::run_world(&f, t30::Control::Signs, None, Some(t));
    let qa = w.queue_ahead();
    let mut queued = 0;
    for m in &w.traffic.movers {
        for dt in [0, 1, 5] {
            assert_eq!(
                w.mover_mm_at_in(m.id, t + dt, &qa),
                w.mover_mm_at(m.id, t + dt),
                "{:?} at +{dt}",
                m.id
            );
        }
        queued += usize::from(m.queued);
    }
    assert!(queued > 2, "only {queued} queued");
}

/// The game's frame loop, as modelled: what each frame runs and how much
/// of the chosen speed the game keeps.
#[test]
fn the_frame_model_keeps_speed_until_the_simulation_cannot() {
    let day = TICKS_PER_DAY as usize;
    // Nothing to do: every speed kept, every frame on time.
    for s in SPEEDS {
        let x = frames_at(&vec![0; day], s);
        assert_eq!(x.slow_frames, 0);
        assert!((x.kept_pct - 100.0).abs() < 0.1, "{s}x {x:?}");
    }
    // One second of 100 ms in a day at 1x: one slow frame, over its share.
    let mut one = vec![0; day];
    one[1000] = 100_000_000;
    let x = frames_at(&one, 1);
    assert_eq!((x.over_share, x.slow_frames), (1, 1));
    assert!((x.worst_ms - 100.0).abs() < 0.01);
    assert!(x.kept_pct > 99.9);
    // 2 ms a second at 300x: the frames run long (about 24 a second) but
    // the game catches up, so the speed holds.
    let x = frames_at(&vec![2_000_000; day], 300);
    assert!(x.slow_frames > x.frames * 9 / 10, "{x:?}");
    assert!(x.kept_pct > 99.0, "{x:?}");
    // 4 ms a second at 300x is more than a second's work each second:
    // frames reach the quarter-second cap and the game runs slower.
    let x = frames_at(&vec![4_000_000; day], 300);
    assert!(x.kept_pct > 70.0 && x.kept_pct < 90.0, "{x:?}");
}

/// The index of each pair's latest contact incident, kept as incidents are
/// recorded, says what searching them all says.
#[test]
fn the_incident_index_finds_what_a_search_finds() {
    // A child steps out in front of the T-31 car: a real contact incident,
    // then the crews and the drive on afterwards.
    use crate::t31g2::{self, Act, Plan, Split};
    let g = t31g2::build(t31g2::SEED);
    let (_, rid, tc) = g.hit;
    let p = Plan {
        name: "index",
        what: "",
        harm: true,
        scripted: vec![crate::emergency::Hurt::Minor],
        acts: vec![(
            tc - 3,
            Act::StepOut(vec![ec_sim_logistics::contact::Actor::Resident(rid)]),
        )],
        peek: None,
        end: tc + 2 * TICKS_PER_DAY,
    };
    let w = t31g2::play(&g, &p, &Split::Seconds).w;
    let inc = &w.contact.incidents;
    assert!(!inc.is_empty(), "no contact incidents to check");
    let index = w.incident_of_pair.as_ref().expect("the index was built");
    assert_eq!(
        index.len(),
        inc.iter()
            .map(|i| (i.vehicle, i.actor))
            .collect::<std::collections::BTreeSet<_>>()
            .len()
    );
    for (&(v, a), &i) in index {
        let last = inc.iter().rposition(|x| x.vehicle == v && x.actor == a);
        assert_eq!(last, Some(i));
    }
}

/// Who can reach someone stepping into the road, worked out from the
/// vehicles whose way passes there with queue places worked out once,
/// matches asking every vehicle one at a time.
#[test]
fn vehicles_near_a_crossing_match_asking_every_vehicle() {
    let f = t30::crossroads_on_foot(t30::T30_SEED);
    let (out, _) = t30::run_world(&f, t30::Control::Signs, None, None);
    let (t0, _) = out.busiest;
    let mut checked = 0;
    for dt in (0..600).step_by(20) {
        let (_, w) = t30::run_world(&f, t30::Control::Signs, None, Some(t0 - 300 + dt));
        let now = w.tick;
        let queued = w.traffic.movers.iter().filter(|m| m.queued).count();
        for e in &w.contact.exposures {
            let nodes = w.reach_nodes(e.node);
            let slow: Vec<_> = w
                .traffic
                .movers
                .iter()
                .filter(|m| m.start + m.waited <= e.until)
                .filter_map(|m| {
                    let (route, _) = w.mover_route_ref(m.id)?;
                    let front = w.mover_mm_at(m.id, now)?;
                    let from = front - w.body_len(m.id) - crate::contact::REACH_MM;
                    let mut cum = 0;
                    for (i, n) in route.nodes.iter().enumerate() {
                        if cum >= from && nodes.contains(n) {
                            return Some((m.id, cum));
                        }
                        if let Some(e) = route.edges.get(i) {
                            cum += w.graph.edge(*e).length_mm;
                        }
                    }
                    None
                })
                .collect();
            let fast: Vec<_> = w
                .near_all(e.node, now, e.until)
                .iter()
                .map(|n| (n.mover, n.at_mm))
                .collect();
            assert_eq!(fast, slow, "at {now}");
            if queued > 2 && !slow.is_empty() {
                checked += 1;
            }
        }
    }
    assert!(checked > 0, "no crossing with queued traffic near");
}

/// Who has a way out to the towns when a road goes, worked out once for
/// the town, matches a route search home by home: by car on roads open now,
/// by bus to a stop the bus reaches (closed roads counted), for every road
/// taken away in turn, and with one road closed for works.
#[test]
fn ways_out_worked_out_once_match_a_search_for_each_home() {
    use crate::construction::WaysOut;
    use crate::geo::Mode;
    use ec_sim_geography::built::PlaceKind;
    let mut w = crate::scale::region(300, crate::scale::SEED).w;
    let gw = w.place(w.gateway_place().expect("a gateway")).node;
    // One road closed for works, so open-now and as-built differ.
    let works = w
        .graph
        .edges
        .iter()
        .find(|e| !e.removed && e.kind == crate::geo::EdgeKind::Street && e.road.is_some())
        .map(|e| e.id)
        .expect("a street");
    w.submit(Command::ScheduleWorks {
        edge: works,
        minutes: 600,
        label: "test".into(),
    })
    .expect("works");
    w.run_until(w.tick + 120);
    assert!(
        w.graph.edges.iter().any(|e| e.closed_by.is_some()),
        "closed"
    );
    let homes: Vec<_> = w
        .places
        .iter()
        .filter(|p| p.kind == PlaceKind::Home)
        .map(|p| p.node)
        .collect();
    let (mut car_lost, mut bus_lost, mut cases) = (0, 0, 0);
    for r in 0..w.roads.len() {
        let mut g = w.graph.clone();
        for e in w.road_edges(RoadId(r as u32)) {
            g.edges[e.index()].removed = true;
        }
        let ways = WaysOut::new(&g, gw, &w.places);
        let b = crate::transport::kerb_path(&g, gw).map(|k| *k.nodes.last().unwrap());
        for &h in &homes {
            let car = crate::transport::drive_path(&mut g, gw, h).is_ok();
            assert_eq!(ways.by_car(&g, h), car, "car, road {r}");
            let walk = g.connected_from(h, Mode::Walk);
            let bus = b.is_some_and(|b| {
                w.places
                    .iter()
                    .filter(|p| p.kind == PlaceKind::BusStop && walk[p.node.index()])
                    .any(|p| {
                        crate::transport::kerb_path(&g, p.node)
                            .and_then(|k| {
                                g.route_through_closures(b, *k.nodes.last().unwrap(), Mode::Car)
                            })
                            .is_some()
                    })
            });
            assert_eq!(ways.by_bus(h), bus, "bus, road {r}");
            car_lost += (!car) as usize;
            bus_lost += (!bus) as usize;
            cases += 1;
        }
    }
    assert!(
        cases > 1000 && car_lost > 0 && bus_lost > 0,
        "{cases} {car_lost} {bus_lost}"
    );
}

/// A profiled run counts every sweep it makes, including those made while
/// fast-forwarding over ticks with no events: one contact sweep for each
/// tick passed a tick at a time while someone is in the road near a
/// vehicle, and the closing sweeps at the target.
#[test]
fn a_profile_counts_the_sweeps_made_while_fast_forwarding() {
    let mut w = region(300, SEED).w;
    let start = weekday_start(w.tick);
    w.run_until(start + 7 * 3_600);
    // A stretch of at least three ticks with nothing due, with someone in
    // the road near a vehicle at its start.
    let next_due = |w: &World| w.events.keys().next().map(|k| k.0);
    let mut found = None;
    for _ in 0..4 * 3_600 {
        if w.harm_watch() && next_due(&w).is_some_and(|t| t >= w.tick + 4) {
            found = Some(w.tick);
            break;
        }
        w.step();
    }
    let t0 = found.expect("a quiet stretch with someone near a vehicle");
    let k = 3;
    // The sweeps a stretch of k ticks makes, a tick at a time.
    let mut prof = w.clone();
    prof.profile = Some(Default::default());
    prof.run_until(t0 + k);
    let p = prof.profile.take().unwrap();
    let times = |what: &str| p.by.get(what).map(|v| v.0).unwrap_or(0);
    assert_eq!(times("contact sweep"), k + 1, "{:?}", p.by);
    assert_eq!(times("district sweep"), 1, "{:?}", p.by);
    // And with nobody near a vehicle, the jump itself: the closing sweeps.
    let mut quiet = w.clone();
    quiet.emergency.harm = false;
    quiet.profile = Some(Default::default());
    quiet.run_until(t0 + k);
    let p = quiet.profile.take().unwrap();
    assert_eq!(
        p.by.get("contact sweep").map(|v| v.0),
        Some(1),
        "{:?}",
        p.by
    );
    assert_eq!(
        p.by.get("district sweep").map(|v| v.0),
        Some(1),
        "{:?}",
        p.by
    );
    // Profiling changes nothing.
    w.run_until(t0 + k);
    assert_eq!(w.state_hash(), prof.state_hash());
}
