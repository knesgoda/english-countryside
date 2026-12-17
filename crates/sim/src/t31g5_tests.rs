//! Section 70 (T-31 at G5): the lapse setting and the fixes the long runs
//! found, each on a small scene where one can be made.

use super::*;
use crate::model::ResState;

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
    // One gap wait in 2,500 (see the report and the section doc).
    assert_eq!(LAPSE_PER_MILLION, 400);
    assert_eq!(odds(LAPSE_PER_MILLION), "1 in 2,500");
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
    use ec_sim_core::time::at;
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
