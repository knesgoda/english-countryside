//! Section 42: watching a distant resident (T-16).

use ec_sim::fidelity::*;
use ec_sim::fidelity_report::*;
use ec_sim::model::ResState;
use ec_sim::world::Command;
use std::sync::OnceLock;

/// The two days, watched and not.
fn run() -> &'static Run {
    static R: OnceLock<Run> = OnceLock::new();
    R.get_or_init(two_days)
}

#[test]
fn watching_and_unwatching_changes_nothing_about_the_person() {
    let r = run();
    assert!(r.changes.len() > 100, "{} changes", r.changes.len());
    for c in &r.changes {
        assert!(
            c.same_after && c.same_twin,
            "{} at {}: {} ({}): after {}, twin {}",
            c.who,
            c.at,
            if c.watch { "watched" } else { "let go" },
            c.kind,
            c.same_after,
            c.same_twin
        );
        assert!(!c.said.starts_with("REFUSED"), "{}", c.said);
    }
}

#[test]
fn the_watched_world_runs_exactly_as_the_unwatched() {
    let r = run();
    assert!(!r.compares.is_empty());
    for (t, same, _) in &r.compares {
        assert!(same, "the worlds differ at {t}");
    }
    let skip = ["journal", "fidelity"];
    assert_eq!(r.a.hash_without(&skip), r.b.hash_without(&skip));
    assert_eq!(r.a.fidelity, Fidelity::default());
    assert!(r.b.fidelity.promotions > 100);
    assert_eq!(r.b.fidelity.promotions, r.b.fidelity.demotions);
    assert!(r.b.fidelity.watched.is_empty());
}

#[test]
fn people_are_watched_in_every_state_they_pass_through() {
    let r = run();
    for want in [
        "walking",
        "driving",
        "in the towns, beyond the map",
        "at work",
        "at home",
        "at school",
        "on the bus",
    ] {
        assert!(
            r.changes.iter().any(|c| c.watch && c.kind == want),
            "nobody watched {want}"
        );
    }
}

#[test]
fn a_watched_person_is_shown_in_full_detail_and_it_is_true() {
    let r = run();
    let promoted: Vec<&Change> = r.changes.iter().filter(|c| c.watch).collect();
    for c in &promoted {
        assert!(c.detail_true, "{} {}: {:#?}", c.who, c.kind, c.detail);
        assert!(c.detail[0].contains("watched: shown in full detail"));
    }
    // Beyond the map they are not given a place on it.
    for c in promoted
        .iter()
        .filter(|c| c.kind.contains("beyond the map"))
    {
        let said = if c.kind.starts_with("driving") {
            "Position: beyond the map, on the road to and from the towns"
        } else {
            "Position: beyond the map, in the towns"
        };
        assert!(c.detail.iter().any(|l| l == said), "{:#?}", c.detail);
        assert!(
            !c.detail.iter().any(|l| l.starts_with("On ")),
            "{:#?}",
            c.detail
        );
    }
    // Walkers are told how far along they are.
    assert!(promoted.iter().filter(|c| c.kind == "walking").all(|c| c
        .detail
        .iter()
        .any(|l| l.starts_with("On ") && l.ends_with(" m done"))));
}

#[test]
fn a_villager_watched_for_two_days_stays_watched() {
    let r = run();
    assert_eq!(r.compares.len(), 24);
    for (t, _, pinned) in &r.compares {
        assert!(pinned, "the Thornley villager was not watched at {t}");
    }
    let first = r.changes.first().unwrap();
    assert_eq!(first.who, r.pinned);
    assert!(first.watch);
    let last_for_pinned = r.changes.iter().rev().find(|c| c.who == r.pinned).unwrap();
    assert!(!last_for_pinned.watch);
    assert_eq!(
        r.changes.iter().filter(|c| c.who == r.pinned).count(),
        2,
        "watched once and let go once"
    );
}

#[test]
fn a_save_made_while_people_are_watched_carries_on_the_same() {
    let r = run();
    assert!(r.mid_save.contains("\nfidelity"));
    let loaded = ec_sim::world::World::load_string(&r.mid_save).unwrap();
    assert!(loaded.fidelity.watched.contains(&r.pinned));
    assert!(loaded.fidelity.watched.len() > 1);
    let l = replay_from_mid(r).expect("replays");
    assert_eq!(l.state_hash(), r.b.state_hash());
}

#[test]
fn watching_someone_gone_unknown_or_ninth_is_refused() {
    let mut w = start();
    let alive: Vec<_> = w
        .residents
        .iter()
        .filter(|r| r.state != ResState::Gone)
        .map(|r| r.id)
        .take(MAX_WATCHED + 1)
        .collect();
    for r in &alive[..MAX_WATCHED] {
        w.submit(Command::Watch { resident: *r }).unwrap();
    }
    let r = w.submit(Command::Watch {
        resident: alive[MAX_WATCHED],
    });
    assert!(r.as_ref().is_err_and(|e| e.contains("at most 8")), "{r:?}");
    let r = w.submit(Command::Unwatch {
        resident: alive[MAX_WATCHED],
    });
    assert!(r.is_err(), "{r:?}");
    let r = w.submit(Command::Watch {
        resident: ec_sim_core::ids::ResidentId(9_999),
    });
    assert!(r.is_err(), "{r:?}");
    assert_eq!(w.tier_of(alive[0]), Tier::Micro);
    assert_eq!(w.tier_of(alive[MAX_WATCHED]), Tier::Meso);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
    let rep = ec_sim::fidelity_report::run();
    let c = rep
        .checks
        .iter()
        .find(|c| c.name.starts_with("watching someone who has gone"))
        .unwrap();
    assert!(c.pass, "{}", c.detail);
}

#[test]
fn the_report_passes() {
    let rep = ec_sim::fidelity_report::run();
    for c in &rep.checks {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
    assert_eq!(rep.checks.len(), 8);
}

/// Codex review of PR 45: a rider on the bus or train beyond the map was
/// shown at the boundary as if that were where they are.
#[test]
fn a_watched_rider_beyond_the_map_is_shown_beyond_the_map() {
    let mut w = start();
    let end = w.tick + 86_400;
    let mut found = None;
    while w.tick < end && found.is_none() {
        let next = w.tick + 60;
        w.run_until(next);
        found = w
            .residents
            .iter()
            .find(|r| match &r.state {
                ResState::Riding { bus, .. } => w.bus_pos_at(*bus, w.tick).is_none(),
                ResState::Train { run, .. } => w.train_pos_at(*run, w.tick).is_none(),
                _ => false,
            })
            .map(|r| r.id);
    }
    let rid = found.expect("someone rides beyond the map within a day");
    w.submit(Command::Watch { resident: rid }).unwrap();
    let d = w.watch_detail(rid);
    assert!(
        d.iter().any(|l| l.starts_with("Position: beyond the map")),
        "{d:?}"
    );
    assert!(
        !d.iter().any(|l| l.contains(" m east, ")),
        "a boundary placeholder shown as a position: {d:?}"
    );
}
