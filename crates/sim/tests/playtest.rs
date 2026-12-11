//! T-11 G1: the first-session playtest. Road works as a journaled command,
//! the hamlet both presets start from, the rehearsal of both sessions and
//! the record the facilitator finishes by hand.

use ec_sim::geo::EdgeKind;
use ec_sim::model::ResState;
use ec_sim::paired;
use ec_sim::playtest::{self, Preset, Session, PLAYTEST_SEED};
use ec_sim::t11;
use ec_sim::*;
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, TICKS_PER_MINUTE};

/// A Main Street section in the middle of the hamlet (touching neither the
/// county road nor the end of the street).
fn main_street(w: &World) -> EdgeId {
    let gate = w
        .place(w.gateway_place().expect("the hamlet has a gateway"))
        .node;
    w.graph
        .edges
        .iter()
        .enumerate()
        .find(|(_, e)| e.kind == EdgeKind::Street && !e.removed && e.a != gate && e.b != gate)
        .map(|(i, _)| EdgeId(i as u32))
        .expect("Main Street has a section away from the county road")
}

fn works(edge: EdgeId, minutes: u32, label: &str) -> Command {
    Command::ScheduleWorks {
        edge,
        minutes,
        label: label.into(),
    }
}

#[test]
fn works_close_a_street_and_open_it_again_on_time() {
    let mut w = playtest::start(Preset::Creative).w;
    let e = main_street(&w);
    let t0 = w.tick;
    let msg = w.submit(works(e, 30, "Gas main repair")).expect("accepted");
    assert!(msg.starts_with("Gas main repair: "), "{msg}");
    assert!(w.graph.edge(e).closed_by.is_some(), "closed at once");
    let j = w.journal.last().unwrap();
    assert!(j.accepted && matches!(j.command, Command::ScheduleWorks { .. }));

    // Nobody routes over it while it is shut.
    let err = w.submit(works(e, 30, "Again")).unwrap_err();
    assert!(err.contains("already closed"), "{err}");

    w.run_until(t0 + 30 * TICKS_PER_MINUTE + 1);
    assert!(
        w.graph.edge(e).closed_by.is_none(),
        "open again after 30 minutes"
    );
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn works_are_refused_where_the_village_cannot_close_a_road() {
    let mut w = playtest::start(Preset::Creative).w;
    let gate = w.place(w.gateway_place().unwrap()).node;
    let at_gate = w
        .graph
        .edges
        .iter()
        .enumerate()
        .find(|(_, ed)| !ed.removed && (ed.a == gate || ed.b == gate))
        .map(|(i, _)| EdgeId(i as u32))
        .unwrap();
    let e = main_street(&w);
    let cases = [
        (works(at_gate, 60, "Works"), ""),
        (works(EdgeId(9_999), 60, "Works"), "no such"),
        (works(e, 5, "Works"), "ten minutes"),
        (works(e, 24 * 60 + 1, "Works"), "a day"),
        (works(e, 60, "   "), "short name"),
        (works(e, 60, &"x".repeat(61)), "short name"),
    ];
    for (c, want) in cases {
        let label = format!("{c:?}");
        let err = w.submit(c).expect_err(&label);
        assert!(err.contains(want), "{label}: {err}");
    }
    // Refusals are journaled but change nothing.
    assert!(w.journal.iter().rev().take(6).all(|j| !j.accepted));
    assert!(w.graph.edges.iter().all(|ed| ed.closed_by.is_none()));
}

#[test]
fn works_survive_a_save_and_the_journal_replays_them() {
    let mut w = playtest::start(Preset::Management).w;
    let e = main_street(&w);
    w.submit(works(e, 120, "Water main repair")).unwrap();
    w.run_until(w.tick + 10 * TICKS_PER_MINUTE);
    let saved = w.save_string();
    let mut back = World::load_string(&saved).unwrap();
    assert!(back
        .repairs
        .iter()
        .any(|r| r.label == "Water main repair" && r.edge == e));
    assert_eq!(back.save_string(), saved, "round trip");
    let end = at(2, 9, 0);
    w.run_until(end);
    back.run_until(end);
    assert_eq!(
        back.state_hash(),
        w.state_hash(),
        "loaded copy ends the same"
    );
    let replayed = paired::replay(PLAYTEST_SEED, &w.journal, end);
    assert_eq!(replayed.state_hash(), w.state_hash(), "journal replays");
}

#[test]
fn both_presets_start_from_the_same_hamlet_with_no_shop() {
    let c = playtest::start(Preset::Creative);
    let m = playtest::start(Preset::Management);
    assert_eq!(c.w.state_hash(), m.w.state_hash());
    assert_eq!(c.base, m.base);
    assert!(c.w.shops.is_empty(), "the player builds the only shop");
    assert_eq!(c.w.tick, at(1, 17, 0));
    assert!(c.w.residents.len() >= 11);
}

#[test]
fn the_rehearsal_passes_every_check() {
    let rep = t11::run();
    let failed: Vec<_> = rep
        .checks
        .iter()
        .filter(|c| !c.pass)
        .map(|c| format!("{}: {}", c.name, c.detail))
        .collect();
    assert!(rep.all_pass(), "{failed:#?}");
    assert_eq!(rep.runs.len(), 2);
}

#[test]
fn the_record_lists_the_tasks_and_leaves_room_for_the_facilitator() {
    let r = t11::rehearse(Preset::Management);
    let md = playtest::record_markdown(&r.session, &r.w, "test", r.wall);
    for want in [
        "Management preset",
        "| Village shop placed | ",
        "| The delivery is held, with a reason | ",
        "| The player's change after the hold | ",
        "| Stock delivered to the shelf | ",
        "Completed without help",
        "The cause the player named",
        "Coaching given",
    ] {
        assert!(md.contains(want), "missing {want:?}\n{md}");
    }
    assert!(!md.contains("not yet"), "every task reached\n{md}");

    // A fresh session has every task still open, and Creative leaves out
    // the Management tasks.
    let s = Session::new(&playtest::start(Preset::Creative));
    let fresh = playtest::record_markdown(&s, &playtest::start(Preset::Creative).w, "test", 0.0);
    assert!(fresh.contains("| Village shop placed | not yet"));
    assert!(!fresh.contains("The delivery is held"));
}

#[test]
fn a_session_that_loads_an_earlier_save_carries_on() {
    // The journal is shorter after loading an earlier save: observing must
    // not panic or re-count old commands.
    let start = playtest::start(Preset::Creative);
    let mut s = Session::new(&start);
    let mut w = start.w.clone();
    for c in t11::build_commands() {
        w.submit(c).unwrap();
    }
    let _ = s.observe(&w, 1.0);
    assert!(s.first_placement.is_some() && s.shop_placed.is_some());
    let _ = s.observe(&start.w, 2.0);
    let _ = s.observe(&w, 3.0);
    assert_eq!(s.first_placement.as_ref().unwrap().wall, 1.0);
}

#[test]
fn a_spur_joined_to_the_village_street_is_not_the_village_street() {
    // Joining a new street to the middle of the old one splits the old
    // section; people walking along the old street are not using the new.
    let start = playtest::start(Preset::Creative);
    let mut s = Session::new(&start);
    let mut w = start.w.clone();
    w.submit(Command::BuildRoad {
        a: ec_sim_core::PosMm::new(220_000, 0, 0),
        b: ec_sim_core::PosMm::new(220_000, 40_000, 0),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    let split = w.graph.edges.len() > start.base.edges + 1;
    assert!(split, "the village street was split at the join");
    let mut walked_through = false;
    for _ in 0..3_600 {
        w.step();
        let _ = s.observe(&w, 0.0);
        walked_through |= w.residents.iter().any(|r| match &r.state {
            ResState::Walking(t) => t.route.edges.iter().any(|e| e.index() >= start.base.edges),
            _ => false,
        });
    }
    assert!(walked_through, "someone walked over the split sections");
    assert!(s.first_use.is_none(), "{:?}", s.first_use);
    assert!(s.followed_on_new_street.is_none());
}

#[test]
fn loading_a_save_from_before_the_works_lets_them_happen_again() {
    let start = playtest::start(Preset::Management);
    let mut s = Session::new(&start);
    let mut w = start.w.clone();
    for c in t11::build_commands() {
        w.submit(c).unwrap();
    }
    let mut early: Option<String> = None;
    let mut works_at = None;
    while w.tick < at(4, 12, 0) && works_at.is_none() {
        w.step();
        if early.is_none() && w.tick >= at(3, 5, 0) {
            early = Some(w.save_string());
        }
        if let Some(c) = s.observe(&w, 0.0) {
            w.submit(c).unwrap();
            works_at = Some(w.tick);
        }
    }
    assert!(works_at.is_some() && s.works.is_some(), "works happened");

    // Load the save from before them: the session forgets the works, notes
    // the load, and the works come again when the crate sets off.
    let mut back = World::load_string(&early.unwrap()).unwrap();
    let _ = s.observe(&back, 1.0);
    assert!(s.works.is_none() && s.works_edge.is_none());
    assert!(s
        .ui
        .iter()
        .any(|m| m.what.contains("undone: ") && m.what.contains("road works")));
    let mut again = false;
    while back.tick < at(4, 12, 0) && !again {
        back.step();
        if let Some(c) = s.observe(&back, 2.0) {
            back.submit(c).unwrap();
            again = true;
        }
    }
    assert!(again && s.works.is_some());
    assert_eq!(
        back.repairs
            .iter()
            .filter(|r| r.label == playtest::WORKS_LABEL)
            .count(),
        1
    );

    // Loading a save made after the works keeps them as this session's.
    let later = back.save_string();
    let mut s2 = Session::new(&start);
    let loaded = World::load_string(&later).unwrap();
    assert!(s2.observe(&loaded, 3.0).is_none());
    assert!(s2.works.is_some());
}
