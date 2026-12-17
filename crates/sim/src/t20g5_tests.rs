//! Section 72: the stress day's own pieces, on T-15's smallest region.

use super::*;
use crate::model::ResState;
use crate::scale;

fn small() -> Region {
    scale::region(100, scale::SEED)
}

#[test]
fn the_stress_falls_due_on_time_and_is_answered_every_time() {
    let mut reg = small();
    let day0 = weekday_start(reg.w.tick);
    reg.w.run_until(day0);
    let mut s = Stresser::new(&reg.w, day0);
    assert_eq!(s.next_due(), Some(day0 + RAIN.0), "the rain comes first");
    let x = run(
        &mut reg.w,
        Some(&mut s),
        day0,
        day0 + TICKS_PER_DAY,
        How::default(),
        &|| None,
    );
    let n = |k: Kind| s.log.iter().filter(|d| d.kind == k).count() as u64;
    assert_eq!(n(Kind::Build), (BUILD_TO - BUILD_FROM) / BUILD_EVERY);
    assert_eq!(n(Kind::Edit), (EDIT_TO - EDIT_FROM) / EDIT_EVERY);
    assert_eq!(n(Kind::Weather), 4);
    // Every command at its own time, and none after 10:00 but the snow.
    for d in &s.log {
        let t = d.t - day0;
        match d.kind {
            Kind::Build => {
                assert!(
                    (BUILD_FROM..BUILD_TO).contains(&t)
                        && (t - BUILD_FROM).is_multiple_of(BUILD_EVERY)
                )
            }
            Kind::Edit => {
                assert!(
                    (EDIT_FROM..EDIT_TO).contains(&t) && (t - EDIT_FROM).is_multiple_of(EDIT_EVERY)
                )
            }
            Kind::Weather => assert!(WEATHER.iter().any(|(w, _)| *w == t)),
        }
        assert!(
            d.ok || !d.said.trim().is_empty(),
            "{} refused without a reason",
            d.what
        );
    }
    // The estate: five streets laid and zoned, and homes built on them.
    let built = s
        .log
        .iter()
        .filter(|d| d.kind == Kind::Build && d.ok)
        .count();
    assert!(
        built * 100 >= s.log.iter().filter(|d| d.kind == Kind::Build).count() * 95,
        "{:?}",
        s.log.iter().filter(|d| !d.ok).take(3).collect::<Vec<_>>()
    );
    assert!(s.zones.len() == 10, "{} zones", s.zones.len());
    // Each minute counted once, each second timed.
    assert_eq!(x.samples.len(), 1440);
    assert_eq!(x.cost.len() as u64, TICKS_PER_DAY);
    assert!(x.cost.iter().any(|c| *c > 0));
}

#[test]
fn a_stressed_day_saved_in_the_middle_carries_on_to_the_same_midnight() {
    let mut reg = small();
    let day0 = weekday_start(reg.w.tick);
    reg.w.run_until(day0);
    let mut twin = reg.w.clone();
    let mut s = Stresser::new(&reg.w, day0);
    let how = How {
        check: true,
        saves: true,
        keep_at: Some(day0 + RESTORE_AT),
    };
    let end = day0 + TICKS_PER_DAY;
    let a = run(&mut reg.w, Some(&mut s), day0, end, how, &|| None);
    assert_eq!(a.hourly.len(), 24);
    assert!(a.hourly.iter().all(|h| h.loads));
    assert_eq!(a.checked, 144);
    assert!(a.problems.is_empty(), "{:?}", a.problems);
    let (text, s2) = a.kept.expect("kept at 08:30");
    let mut s2 = s2.expect("the stress kept with it");
    let mut back = World::load_string(&text).expect("loads");
    assert_eq!(back.tick, day0 + RESTORE_AT);
    let b = run(&mut back, Some(&mut s2), day0, end, How::default(), &|| {
        None
    });
    assert_eq!(b.hash, a.hash, "restored");
    assert_eq!(s2.log.len(), s.log.len());
    // The same stress from the start, with nothing kept or checked: the
    // same world (saving and checking change nothing).
    let mut s3 = Stresser::new(&twin, day0);
    let c = run(&mut twin, Some(&mut s3), day0, end, How::default(), &|| {
        None
    });
    assert_eq!(c.hash, a.hash, "checks and saves changed the world");
}

#[test]
fn an_hour_has_settled_when_near_the_unstressed_hour() {
    // Events waiting per household: within a quarter.
    assert!(settled(3.75, 3.0, 0, 0));
    assert!(!settled(3.8, 3.0, 0, 0));
    // The longest wait in a queue: within a quarter, or two minutes more.
    assert!(settled(3.0, 3.0, 120, 0));
    assert!(!settled(3.0, 3.0, 121, 0));
    assert!(settled(3.0, 3.0, 1250, 1000));
    assert!(!settled(3.0, 3.0, 1251, 1000));
}

#[test]
fn long_waits_are_judged_against_the_unstressed_day() {
    // Within a quarter, or two checks more.
    assert!(waits_no_worse(0, 0));
    assert!(waits_no_worse(2, 0));
    assert!(!waits_no_worse(3, 0));
    assert!(waits_no_worse(50, 40));
    assert!(!waits_no_worse(51, 40));
}

/// Found by the stress day at 1,000 people: a collision at 17:26 held the
/// county buses and a queue of cars for an hour; sixteen children waited
/// at school for parents on those buses (coming to fetch them) or in those
/// cars (driving home from the towns, to fetch them after), and when the
/// school's late care closed at 18:30 they were counted as left with no
/// one. The school keeps a child for a parent held up on the way to them,
/// but nobody held at a scene was counted as held up. Now everyone aboard
/// a vehicle held at a scene, held back from a junction by it, or queued
/// behind one held back, is.
#[test]
fn everyone_held_by_a_collision_scene_is_held_up_on_their_way() {
    use crate::controls::Broke;
    use crate::emergency::Hurt;
    use crate::model::{MoverId, VehicleState};
    use crate::t30::{self, Control};
    use crate::t31g2d::{self, Scn, Split};
    use crate::traffic::SCENE_HELD;
    let f = t30::crossroads_on_foot(t31g2d::SEED);
    let base = t31g2d::prepared(&f, Control::OnFootSignals);
    let (driver, delay) =
        t31g2d::find_driver(&f, &base, Control::OnFootSignals, Broke::PedLights, true)
            .expect("a driver");
    let s = Scn {
        control: Control::OnFootSignals,
        driver,
        delay,
        ignore: true,
        scripted: vec![Hurt::Serious],
        end: ec_sim_core::time::at(1, 5, 0),
    };
    let w = t31g2d::play(&f, &base, &s, &Split::Jump).w;
    let case = &w.emergency.cases[0];
    assert!(case.open(), "the scene is still there");
    let noted = |id: MoverId| -> Option<bool> {
        let MoverId::Car(v) = id else { return None };
        let VehicleState::Driven(r) = w.transport.vehicles[v.index()].state else {
            return None;
        };
        Some(w.resident(r).exceptions.iter().any(|(_, n)| {
            n.starts_with(&format!(
                "{}: a collision ahead on ",
                crate::folk::HELD_UP[1]
            ))
        }))
    };
    let held: Vec<bool> = case
        .scene
        .held
        .iter()
        .filter(|h| !h.bay)
        .filter_map(|h| noted(h.mover))
        .collect();
    let j = f.j.index();
    let gate: Vec<bool> = w.traffic.junctions[j]
        .queues
        .iter()
        .filter(|q| {
            q.waiting
                .first()
                .and_then(|id| w.traffic.mover(*id))
                .is_some_and(|m| m.why.starts_with(SCENE_HELD))
        })
        .flat_map(|q| q.waiting.iter())
        .filter_map(|id| noted(*id))
        .collect();
    assert!(
        !held.is_empty() && !gate.is_empty(),
        "held {held:?}, at the junction {gate:?}"
    );
    assert!(
        held.iter().chain(&gate).all(|x| *x),
        "held {held:?}, at the junction {gate:?}"
    );
}

/// Found by the stress day: while works closed the town's road out for
/// half an hour, taking away a short new street at the far end of the town
/// was refused because "32 people driving to or at work in the towns would
/// have no road home". The works, not the street, kept them from home; the
/// street goes, and taking away the road they would need still does not.
#[test]
fn a_street_that_strands_nobody_can_go_while_works_close_the_way_out() {
    let mut reg = scale::region(1_000, scale::SEED);
    let day0 = weekday_start(reg.w.tick);
    let w = &mut reg.w;
    w.run_until(day0 + 7 * HOUR);
    let x0 = SPINE_X - TOWN_STREET;
    let spur = RoadId(w.roads.len() as u32);
    w.submit(Command::BuildRoad {
        a: m(x0, 0),
        b: m(x0 - 40, 20),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .expect("a short street");
    // The town's only road out to the county (from its spine east to the
    // county road), shut for works.
    let out = w
        .graph
        .edges
        .iter()
        .find(|e| {
            let (a, b) = (w.graph.node(e.a).pos, w.graph.node(e.b).pos);
            !e.removed && e.road.is_some() && a.y == 0 && b.y == 0 && a.x.min(b.x) == SPINE_X * 1000
        })
        .map(|e| e.id)
        .expect("the road out");
    w.submit(Command::ScheduleWorks {
        edge: out,
        minutes: 30,
        label: "T-20 works".into(),
    })
    .expect("works");
    w.run_until(w.tick + 5 * MIN);
    let r = w.submit(Command::RemoveRoad { road: spur });
    assert!(r.is_ok(), "{r:?}");
    // Once the works are done, the road out itself still cannot go.
    w.run_until(w.tick + 30 * MIN);
    let road_out = w.graph.edge(out).road.unwrap();
    let r = w.submit(Command::RemoveRoad { road: road_out });
    assert!(
        r.as_ref().is_err_and(|e| e.contains("no road home")),
        "{r:?}"
    );
}

/// Found by the stress day at 3,000 people: each new house on the estate
/// set every vehicle on the roads off again from where it was, so each
/// driver's arrival was called off and booked afresh. By 10:00 the queue
/// held some 40,000 called-off arrivals. A vehicle whose way and junctions
/// the edit did not touch carries on as it was.
#[test]
fn a_new_house_leaves_drivers_elsewhere_on_their_way() {
    let mut reg = scale::region(1_000, scale::SEED);
    let day0 = weekday_start(reg.w.tick);
    reg.w.run_until(day0);
    let mut s = Stresser::new(&reg.w, day0);
    run(
        &mut reg.w,
        Some(&mut s),
        day0,
        day0 + 8 * HOUR + 40 * MIN,
        How::default(),
        &|| None,
    );
    let w = &mut reg.w;
    let (zone, plot) = w
        .zoning
        .zones
        .iter()
        .enumerate()
        .rev()
        .find_map(|(z, zz)| {
            zz.plots
                .iter()
                .position(|p| p.free())
                .map(|p| (z as u32, p as u32))
        })
        .expect("a free plot on the estate");
    let before: Vec<(ResidentId, u64, Vec<EdgeId>)> = w
        .residents
        .iter()
        .filter_map(|r| match &r.state {
            ResState::Driving(t) => Some((r.id, r.trip_seq, t.route.edges.clone())),
            _ => None,
        })
        .collect();
    let edges_before = w.graph.edges.len();
    w.submit(Command::DevelopPlot { zone, plot })
        .expect("a house on the estate");
    // Drivers on none of the edges the house's way in replaced.
    let elsewhere: Vec<_> = before
        .iter()
        .filter(|(_, _, es)| es.iter().all(|e| !w.graph.edge(*e).removed))
        .collect();
    assert!(
        elsewhere.len() >= 20,
        "{} drivers of {}",
        elsewhere.len(),
        before.len()
    );
    let set_off: Vec<_> = elsewhere
        .iter()
        .filter(|(id, seq, _)| w.resident(*id).trip_seq != *seq)
        .map(|(id, _, _)| *id)
        .collect();
    assert!(
        set_off.is_empty(),
        "{} of {} drivers set off again (edges {edges_before} -> {})",
        set_off.len(),
        elsewhere.len(),
        w.graph.edges.len()
    );
}

/// Review finding (Section 72): only the vehicles already queued when the
/// head of the queue was first held at the scene were noted as held up; a
/// car that joined the queue after that never was, so its driver's child
/// could still be counted as left alone at school. Every vehicle that
/// joins a queue held for a scene is held up on its way.
#[test]
fn a_car_joining_a_queue_held_for_a_scene_is_held_up_too() {
    use crate::controls::Broke;
    use crate::emergency::Hurt;
    use crate::model::{MoverId, VehicleState};
    use crate::t30::{self, Control};
    use crate::t31g2d::{self, Scn, Split};
    use crate::traffic::SCENE_HELD;
    let f = t30::crossroads_on_foot(t31g2d::SEED);
    let base = t31g2d::prepared(&f, Control::OnFootSignals);
    let (driver, delay) =
        t31g2d::find_driver(&f, &base, Control::OnFootSignals, Broke::PedLights, true)
            .expect("a driver");
    let s = Scn {
        control: Control::OnFootSignals,
        driver,
        delay,
        ignore: true,
        scripted: vec![Hurt::Serious],
        end: ec_sim_core::time::at(1, 5, 0),
    };
    let mut w = t31g2d::play(&f, &base, &s, &Split::Jump).w;
    let note = format!("{}: a collision ahead on ", crate::folk::HELD_UP[1]);
    let driver_of = |w: &World, id: MoverId| -> Option<ResidentId> {
        let MoverId::Car(v) = id else { return None };
        match w.transport.vehicles[v.index()].state {
            VehicleState::Driven(r) => Some(r),
            _ => None,
        }
    };
    // A queue whose head is held for the scene, and the last car in it.
    let j = f.j;
    let (approach, last) = w.traffic.junctions[j.index()]
        .queues
        .iter()
        .find(|q| {
            q.waiting.len() >= 2
                && q.waiting
                    .first()
                    .and_then(|id| w.traffic.mover(*id))
                    .is_some_and(|m| m.why.starts_with(SCENE_HELD))
                && driver_of(&w, *q.waiting.last().unwrap()).is_some()
        })
        .map(|q| (q.approach, *q.waiting.last().unwrap()))
        .expect("a queue held for the scene");
    let r = driver_of(&w, last).unwrap();
    // As if it had only now reached the back of the queue: not yet noted,
    // not yet in the queue, at its stop line now.
    w.residents[r.index()]
        .exceptions
        .retain(|(_, n)| !n.starts_with(&note));
    w.traffic
        .at_mut(j)
        .queue_mut(approach)
        .retain(|x| *x != last);
    w.traffic.mover_mut(last).unwrap().queued = false;
    let now = w.tick;
    w.traffic_step_at(last, now + 1);
    w.run_until(now + 30);
    let q = w.traffic.at(j).unwrap().queue(approach).to_vec();
    assert_eq!(q.last(), Some(&last), "back in the queue");
    assert!(
        w.resident(r)
            .exceptions
            .iter()
            .any(|(_, n)| n.starts_with(&note)),
        "joined a queue held for the scene, not held up: {:?}",
        w.resident(r).exceptions.last()
    );
}
