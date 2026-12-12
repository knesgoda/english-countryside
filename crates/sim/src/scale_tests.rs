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
        acts: vec![(tc - 3, Act::StepOut(vec![ec_sim_logistics::contact::Actor::Resident(rid)]))],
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
