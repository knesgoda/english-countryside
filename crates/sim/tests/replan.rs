//! G1 decision 8: someone on foot who has waited a minute to cross a street
//! between junctions gives up and walks round to the nearest junction to
//! cross there. Run on the T-30 crossroads with traffic lights and a
//! green-man stage, where a queue at the lights stands over the place two
//! people cross to reach their doors.

use ec_sim::crossings::REPLAN_WAIT;
use ec_sim::folk::WALK_MM_PER_TICK;
use ec_sim::model::*;
use ec_sim::t30::{self, Control};
use ec_sim::World;
use ec_sim_core::ids::*;
use ec_sim_core::time::TICKS_PER_MINUTE;
use ec_sim_core::Tick;

const MIN: Tick = TICKS_PER_MINUTE;

fn fixture() -> t30::Fixture {
    t30::crossroads_on_foot(t30::T30_SEED)
}

/// The first walker to walk round, and when they were first seen doing so.
fn first_round(f: &t30::Fixture) -> (t30::Outcome, ResidentId, Tick) {
    let (o, _) = t30::run_world(f, Control::OnFootLights, None, None);
    let (rid, t) = *o.round_at.first().expect("someone walks round");
    (o, rid, t)
}

#[test]
fn stuck_behind_the_queue_they_walk_round_to_the_lights() {
    let f = fixture();
    let (o, _, _) = first_round(&f);
    assert_eq!(o.walked, o.walkers, "everyone on foot arrived");
    assert!(o.walked_round >= 1);
    assert!(
        o.street_worst <= REPLAN_WAIT,
        "nobody waited over a minute between junctions: {} s",
        o.street_worst
    );
    assert_eq!(
        o.legs_planned, o.legs_crossed,
        "every road crossed was counted"
    );
    assert!(
        o.walk_worst < 222,
        "the worst walk lost less than before (222 s): {} s",
        o.walk_worst
    );
    assert!(o.violations.is_empty(), "{:?}", o.violations);
}

#[test]
fn the_walk_round_crosses_at_the_junction_without_a_jump() {
    let f = fixture();
    let (_, rid, seen) = first_round(&f);
    let (_, w) = t30::run_world(&f, Control::OnFootLights, None, Some(seen));
    let x = w.walkers.walker(rid).expect("still walking").clone();
    let rp = x.replan.clone().expect("re-planned");
    assert_eq!(rp.junction, f.j);
    assert_eq!(rp.at, seen - 1, "seen the second after");
    // Ahead of them: no more crossings between junctions, and a crossing
    // at the lights.
    let ahead = &x.kerbs[x.next as usize..];
    assert!(ahead.iter().all(|k| k.junction.is_some()), "{ahead:?}");
    assert!(ahead.iter().any(|k| k.junction == Some(f.j)));
    // Where they stood when they gave up is where they were standing.
    let (_, before) = t30::run_world(&f, Control::OnFootLights, None, Some(rp.at));
    assert_eq!(before.walker_body_at(rid, rp.at), Some(rp.from_pos));
    assert_eq!(w.walker_body_at(rid, rp.at), Some(rp.from_pos));
    // The person panel and their note say what they are doing.
    let line = w.walker_replan_line(rid).expect("panel line");
    assert!(line.contains("walking round to cross at"), "{line}");
    assert!(w
        .resident(rid)
        .last_note
        .contains("gave up waiting to cross"));
    // From there they walk on at walking pace all the way, with no jump.
    // (Stepping off a kerb after a wait can put someone up to one second's
    // walk on, as it always has: a whole-second clock.)
    let mut w = w;
    let mut p = w.walker_body_at(rid, w.tick).unwrap();
    let end = w.tick + 10 * MIN;
    while w.tick < end && matches!(w.resident(rid).state, ResState::Walking(_)) {
        let t = w.tick + 1;
        w.run_until(t);
        let Some(q) = w.walker_body_at(rid, t) else {
            break;
        };
        assert!(
            p.dist_mm(q) <= 2 * WALK_MM_PER_TICK,
            "a jump of {} mm at {t}",
            p.dist_mm(q)
        );
        p = q;
    }
    assert!(matches!(w.resident(rid).state, ResState::At(_)), "arrived");
}

#[test]
fn a_walk_round_survives_a_save() {
    let f = fixture();
    let (_, rid, seen) = first_round(&f);
    let (_, mut a) = t30::run_world(&f, Control::OnFootLights, None, Some(seen + 5));
    let text = a.save_string();
    assert!(text.contains("Walker3"));
    let mut b = World::load_string(&text).expect("load");
    assert_eq!(b.state_hash(), a.state_hash());
    assert_eq!(b.walkers.walker(rid), a.walkers.walker(rid));
    let end = a.tick + 10 * MIN;
    a.run_until(end);
    b.run_until(end);
    assert_eq!(b.state_hash(), a.state_hash());
    assert_eq!(a.resident(rid).state, b.resident(rid).state);
    assert!(matches!(a.resident(rid).state, ResState::At(_)));
}

#[test]
fn people_walking_together_walk_round_together() {
    let f0 = fixture();
    let (_, rid, _) = first_round(&f0);
    let mut f = f0.clone();
    let i = f.walks.iter().position(|x| x.rid == rid).unwrap();
    let me = f.walks[i].clone();
    // A neighbour from the same arm calls round first, then walks with them.
    let c = f
        .walks
        .iter()
        .position(|x| x.arm == me.arm && x.rid != rid && x.depart > me.depart)
        .expect("a neighbour");
    let friend = f.walks[c].rid;
    f.walks.remove(c);
    let home = f.w.resident(rid).home;
    f.walks.push(t30::OnFoot {
        rid: friend,
        arm: me.arm,
        to_arm: me.arm,
        dest: home,
        depart: me.depart - 10 * MIN,
        with: Vec::new(),
    });
    let i = f.walks.iter().position(|x| x.rid == rid).unwrap();
    f.walks[i].with = vec![friend];
    f.walks.sort_by_key(|x| (x.depart, x.rid));
    let (o, w) = t30::run_world(&f, Control::OnFootLights, None, None);
    assert!(o.violations.is_empty(), "{:?}", o.violations);
    let (_, t) = *o
        .round_at
        .iter()
        .find(|(r, _)| *r == rid)
        .expect("they still walk round");
    let (_, mid) = t30::run_world(&f, Control::OnFootLights, None, Some(t));
    let a = mid.walkers.walker(rid).unwrap();
    let b = mid
        .walkers
        .walker(friend)
        .expect("the friend walks with them");
    assert!(b.replan.is_some(), "the friend walks round too");
    assert_eq!(a.kerbs[a.next as usize..], b.kerbs[b.next as usize..]);
    assert_eq!(a.party, b.party);
    let route = |r: ResidentId| match &mid.resident(r).state {
        ResState::Walking(t) => t.route.clone(),
        s => panic!("{s:?}"),
    };
    assert_eq!(route(rid), route(friend));
    // Both arrive.
    assert_eq!(w.resident(rid).state, ResState::At(me.dest));
    assert_eq!(w.resident(friend).state, ResState::At(me.dest));
}
