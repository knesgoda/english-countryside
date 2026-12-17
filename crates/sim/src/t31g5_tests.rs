//! Section 70 (T-31 at G5): the lapse setting and the fixes the long runs
//! found, each on a small scene where one can be made.

use super::*;
use crate::model::ResState;
use ec_sim_core::time::at;

#[test]
fn per_bn_miles_scales_back_from_every_gap() {
    // 1 hurt per 1,000 km at one in 20, scaled to 1 in 2,500.
    let v = per_bn_miles(100, 100_000, ONE_IN_20, 400);
    assert!((v - 12_874.752).abs() < 0.01, "{v}");
    assert_eq!(per_bn_miles(5, 0, ONE_IN_20, 400), 0.0);
}

#[test]
fn the_lapse_setting_is_a_journalled_command_that_is_saved() {
    let mut w = crate::t31::build(crate::t31::T31_SEED).w;
    assert_eq!(w.safety.per_million, 0, "old and blank worlds: no lapses");
    assert!(!w.save_string().contains("\nsafety"), "no part until used");
    assert!(w
        .submit(Command::SetLapses {
            per_million: LAPSE_MAX + 1
        })
        .is_err());
    let msg = w
        .submit(Command::SetLapses { per_million: 400 })
        .expect("in range");
    assert!(msg.contains("1 in 2,500"), "{msg}");
    let again = w.submit(Command::SetLapses { per_million: 400 }).unwrap();
    assert!(again.contains("already"), "{again}");
    let last = w.journal.last().unwrap();
    assert_eq!(last.command, Command::SetLapses { per_million: 400 });
    // Saved, and back the same.
    let s = w.save_string();
    let b = World::load_string(&s).expect("reopens");
    assert_eq!(b.safety, w.safety);
    assert_eq!(b.state_hash(), w.state_hash());
    // Off again.
    let off = w.submit(Command::SetLapses { per_million: 0 }).unwrap();
    assert!(off.contains("always wait"), "{off}");
    assert_eq!(odds(0), "none");
    assert_eq!(odds(LAPSE_MAX), "every time");
    assert_eq!(odds(40), "1 in 25,000");
}

#[test]
fn a_lapse_is_drawn_from_who_and_when_and_only_while_on() {
    let mut w = crate::t31::build(crate::t31::T31_SEED).w;
    let rid = ResidentId(0);
    // Off: no draw, nothing counted.
    assert!(!w.lapse_now(rid));
    assert_eq!(w.safety.stats.chances, 0);
    // Every time.
    w.safety.per_million = LAPSE_MAX;
    assert!(w.lapse_now(rid));
    assert_eq!(w.safety.stats.chances, 1);
    // One in two: the same person at the same moment draws the same,
    // whatever else is going on (two copies, one watching them).
    w.safety.per_million = 500_000;
    let mut a = w.clone();
    let mut b = w.clone();
    let _ = b.submit(Command::Watch { resident: rid });
    let da: Vec<bool> = (0..64)
        .map(|i| {
            a.tick = 1_000 + i;
            a.lapse_now(ResidentId(i as u32 % 5))
        })
        .collect();
    let db: Vec<bool> = (0..64)
        .map(|i| {
            b.tick = 1_000 + i;
            b.lapse_now(ResidentId(i as u32 % 5))
        })
        .collect();
    assert_eq!(da, db);
    let yes = da.iter().filter(|x| **x).count();
    assert!((16..=48).contains(&yes), "{yes} of 64 at one in two");
}

#[test]
fn new_games_start_with_lapses_at_the_calibrated_rate() {
    assert!(
        crate::scale::new_game_systems().contains(&Command::SetLapses {
            per_million: LAPSE_PER_MILLION
        })
    );
    // One gap wait in 1,600 (see the report and the section doc).
    assert_eq!(LAPSE_PER_MILLION, 625);
    assert_eq!(odds(LAPSE_PER_MILLION), "1 in 1,600");
}

/// The worst jump in one walk plan: the furthest apart on the ground two
/// knots in a row at the same distance along the way are (a walker there
/// would be in one place and then, without moving on, in another).
fn worst_jump(knots: &[(i64, ec_sim_core::PosMm)]) -> i64 {
    knots
        .windows(2)
        .filter(|k| k[0].0 == k[1].0)
        .map(|k| k[0].1.dist_mm(k[1].1))
        .max()
        .unwrap_or(0)
}

#[test]
fn walkers_never_jump_back_where_a_short_way_meets_a_junction() {
    // Section 70: a node a few metres from a junction put a knot at the
    // end of the crossing, 2.8 m back into the road; a car released as the
    // walker reached the kerb hit them there. Every walk in seed 52's
    // region from 06:00 to 20:00: no walker is in two places at once.
    let mut w = crate::t30g5::settled_region();
    let day = w.tick;
    let mut seen = std::collections::BTreeSet::new();
    let mut worst = (0, ResidentId(0), 0);
    for q in 24..80 {
        w.run_until(day + q * 15 * TICKS_PER_MINUTE);
        for r in &w.residents {
            let ResState::Walking(t) = &r.state else {
                continue;
            };
            if !seen.insert((r.id, t.route.edges.clone())) {
                continue;
            }
            let j = worst_jump(&w.walker_plan(r.id, &t.route).knots);
            if j > worst.0 {
                worst = (j, r.id, w.tick);
            }
        }
    }
    assert!(seen.len() > 100, "{} walks", seen.len());
    assert!(worst.0 <= 1, "{worst:?} over {} walks", seen.len());
}

#[test]
fn a_queue_held_for_a_scene_is_not_stranded_until_well_after_it_clears() {
    use crate::controls::Broke;
    use crate::t30::{self, Control};
    use crate::t31g2d::{self, Scn, Split};
    use crate::traffic::STRANDED;
    // T-31 G2d: someone hit on the crossing at JCT-0000; the scene holds
    // the queue from Road 2 for about an hour (the junction is kept clear),
    // while the one at the line also waits at the lights and gives way in
    // turn. The check used to go by what the head last waited for.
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
        end: at(1, 5, 0),
    };
    let mut w = t31g2d::play(&f, &base, &s, &Split::Jump).w;
    let j = f.j.index();
    let waited = |w: &World| {
        w.traffic.junctions[j]
            .queues
            .iter()
            .flat_map(|q| q.waiting.iter())
            .filter_map(|id| w.traffic.mover(*id))
            .map(|m| w.tick.saturating_sub(m.line_at))
            .max()
            .unwrap_or(0)
    };
    let stranded = |w: &World| {
        w.traffic_violations()
            .into_iter()
            .filter(|v| v.contains(" has waited at JCT-"))
            .collect::<Vec<_>>()
    };
    assert!(w.emergency.cases[0].open(), "scene still there at 05:00");
    assert!(
        waited(&w) > STRANDED,
        "the queue has waited {} s",
        waited(&w)
    );
    assert!(w.scene_held_lately(j));
    assert!(stranded(&w).is_empty(), "{:?}", stranded(&w));
    // The same queue with the scene long gone is stranded.
    let mut gone = w.clone();
    gone.emergency.cases[0].scene.cleared = Some(gone.tick - STRANDED - 1);
    assert!(!gone.scene_held_lately(j));
    assert!(
        !stranded(&gone).is_empty(),
        "a stranded queue is still found"
    );
    // After it clears the queue drains well inside the grace, and nobody
    // is stranded after it.
    while w.emergency.cases[0].open() {
        w.run_until(w.tick + 60);
        assert!(stranded(&w).is_empty(), "{:?}", stranded(&w));
    }
    let cleared = w.emergency.cases[0].scene.cleared.unwrap();
    while w.tick <= cleared + STRANDED + 60 {
        w.run_until(w.tick + 60);
        assert!(stranded(&w).is_empty(), "{:?}", stranded(&w));
    }
    assert!(!w.scene_held_lately(j));
    assert!(waited(&w) < STRANDED, "drained: {} s", waited(&w));
}

/// Is a vehicle's body over the street crossing at kerb `k` now (within
/// the crossing's zone either side of where it crosses)?
fn vehicle_over(w: &World, k: &ec_sim_logistics::walkers::Kerb) -> Option<String> {
    use crate::crossings::{node_mm_on, STREET_ZONE_MM};
    let qa = w.queue_ahead();
    for m in &w.traffic.movers {
        let Some((route, _)) = w.mover_route_ref(m.id) else {
            continue;
        };
        if !route.nodes.contains(&k.node) || !w.mover_on_road_in(m.id, w.tick, &qa) {
            continue;
        }
        let Some(front) = w.mover_mm_at_in(m.id, w.tick, &qa) else {
            continue;
        };
        let rear = front - w.body_len(m.id);
        let Some(at) = node_mm_on(&w.graph, route, k.node, rear - STREET_ZONE_MM) else {
            continue;
        };
        if front >= at - STREET_ZONE_MM && rear <= at + STREET_ZONE_MM {
            return Some(w.mover_name(m.id));
        }
    }
    None
}

#[test]
fn a_lapse_skips_only_the_gap_wait_not_a_car_over_the_crossing() {
    // Review of PR 76: the kerb checks stop at the first reason to wait, so
    // when that was a gap in the traffic, a lapse took people across past
    // whatever came after it. In seed 52's region on Day 2 at 08:33 people
    // reach a kerb on Pump Lane while a car is over the crossing there
    // (the first vehicle looked at is still coming); with every gap wait a
    // lapse, they walked into it.
    let g = crate::regiongen::generate(crate::t30g5::SEED).expect("region");
    let mut w = g.w;
    w.run_until(at(2, 8, 33));
    w.submit(Command::SetLapses {
        per_million: LAPSE_MAX,
    })
    .unwrap();
    let mut on: std::collections::BTreeSet<(ResidentId, usize)> = Default::default();
    let mut stepped = 0;
    let lapses0 = w.safety.stats.lapses;
    while w.tick < at(2, 22, 0) {
        w.run_until(w.tick + 1);
        let now = w.tick;
        let mut next = std::collections::BTreeSet::new();
        for x in &w.walkers.walkers {
            for (ki, k) in x.kerbs.iter().enumerate() {
                if k.junction.is_some() || !x.on_crossing(ki, now) {
                    continue;
                }
                next.insert((x.who, ki));
                if on.contains(&(x.who, ki)) {
                    continue;
                }
                stepped += 1;
                assert!(
                    vehicle_over(&w, k).is_none(),
                    "{} {} stepped onto {} with {} over the crossing",
                    fmt_tick(now),
                    w.resident(x.who).name,
                    w.street_name(k),
                    vehicle_over(&w, k).unwrap()
                );
            }
        }
        on = next;
    }
    assert!(stepped >= 5, "{stepped} crossings watched");
    assert!(w.safety.stats.lapses > lapses0, "lapses still happen");
}

#[test]
fn people_on_foot_wait_only_for_vehicles_whose_way_crosses_theirs() {
    use crate::geo::Turn;
    // Review of PR 76: since this section people at a junction waited for
    // any vehicle inside it (one turning right on a tight T crosses the
    // third arm), so where traffic goes straight through on the main road
    // nobody crossed the side road. A vehicle going straight on never
    // passes over the crossings on the other arms: nobody waits for one
    // there. Seed 52's region, the Day 2 morning.
    let g = crate::regiongen::generate(crate::t30g5::SEED).expect("region");
    let mut w = g.w;
    w.run_until(at(2, 7, 0));
    let (mut waits, mut wrong) = (0, Vec::new());
    let mut last: std::collections::BTreeMap<ResidentId, String> = Default::default();
    while w.tick < at(2, 10, 0) {
        w.run_until(w.tick + 1);
        let now = w.tick;
        for x in &w.walkers.walkers {
            let Some(k) = x.kerb() else {
                continue;
            };
            let Some(j) = k.junction else {
                continue;
            };
            if !(x.held
                && x.why.starts_with("waiting for a vehicle to clear")
                && last.get(&x.who) != Some(&x.why))
            {
                continue;
            }
            waits += 1;
            let inside: Vec<_> = w
                .traffic
                .at(j)
                .map(|t| t.inside.iter().filter(|i| i.until > now).cloned().collect())
                .unwrap_or_default();
            let crosses = inside.iter().any(|i| {
                let mv = &w.junctions.movements[i.movement.index()];
                mv.turn != Turn::Straight || k.legs.iter().any(|l| *l == mv.from || *l == mv.to)
            });
            if !crosses && !inside.is_empty() {
                wrong.push(format!(
                    "{} {}: {}",
                    fmt_tick(now),
                    w.resident(x.who).name,
                    x.why
                ));
            }
        }
        last = w
            .walkers
            .walkers
            .iter()
            .map(|x| (x.who, x.why.clone()))
            .collect();
    }
    assert!(waits > 0, "nobody waited for a vehicle in a junction");
    assert!(
        wrong.is_empty(),
        "{} of {waits}: {:?}",
        wrong.len(),
        &wrong[..wrong.len().min(5)]
    );
}

#[test]
fn a_van_without_blue_lights_waits_where_the_road_ahead_is_queued_back() {
    use ec_sim_logistics::traffic::MoverId;
    // Review of PR 76: everything let through first (on blue lights, or a
    // responder on its way to an open scene without them, such as an animal
    // rescue van) passed a road queued back to the junction, as if
    // overtaking the queue. Only blue lights do that; one without them
    // waits like anyone, unless the queue is held for a scene (the police
    // there wave it through). The 3,000 town with everyone careless, until
    // a responder is on its way with a junction ahead whose road out ends
    // at another junction; then that road is queued back and the
    // responder's lights are taken off.
    let mut w = crate::t30g5::settled_town(crate::t30g5::TOWN_SIZE);
    w.submit(Command::SetLapses {
        per_million: LAPSE_MAX,
    })
    .unwrap();
    let start = w.tick;
    let (van, c) = loop {
        assert!(w.tick < start + 2 * TICKS_PER_DAY, "nobody sent");
        w.run_until(w.tick + 10);
        let found = w.emergency.responders.iter().find_map(|r| {
            let v = MoverId::Service(r.id);
            let c = w.traffic.mover(v)?.control()?.clone();
            let to_scene = r.job.as_ref().is_some_and(|t| {
                !t.home
                    && w.emergency
                        .cases
                        .get(t.case.index())
                        .is_some_and(|c| c.open())
            });
            (to_scene && w.exit_queue_room(&c).is_some()).then_some((v, c))
        });
        if let Some(x) = found {
            break x;
        }
    };
    let MoverId::Service(u) = van else {
        unreachable!()
    };
    w.emergency.responders[u.index()].blue = false;
    assert!(w.goes_first(van), "on its way to an open scene");
    let (k, a2, room) = w.exit_queue_room(&c).unwrap();
    let cars: Vec<MoverId> = w
        .traffic
        .movers
        .iter()
        .map(|m| m.id)
        .filter(|id| matches!(id, MoverId::Car(_)))
        .collect();
    let mut used = 0;
    for id in cars.iter().cycle() {
        if used > room {
            break;
        }
        used += w.traffic.mover(*id).unwrap().length_mm;
        w.traffic.at_mut(k).queue_mut(a2).push(*id);
    }
    let held = w
        .traffic
        .at(k)
        .and_then(|t| t.queue(a2).first().copied())
        .and_then(|h| Some((h, w.traffic.mover(h)?.control()?.clone())))
        .is_some_and(|(h, hc)| w.scene_holds(h, &hc).is_some());
    assert!(!held, "the queue is not held for a scene");
    let why = w.queued_back(van, &c).map(|b| b.1);
    assert_eq!(
        why.as_deref(),
        Some("the road ahead is queued back to the junction"),
        "without blue lights it waits"
    );
    let mut blue = w.clone();
    blue.emergency.responders[u.index()].blue = true;
    assert!(blue.queued_back(van, &c).is_none(), "blue lights pass");
}
