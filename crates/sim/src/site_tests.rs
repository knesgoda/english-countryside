//! Section 84: watching building works (GP-010).

use super::*;
use crate::placement::EditHistory;
use crate::redevelop::WorkKind;
use crate::redevelop_report::{ask, house, street_world, TERRACE};
use crate::world::Command;
use ec_sim_core::time::at;

fn day_hour(w: &mut World, day: u64, hour: u64) {
    w.run_until(at(day, hour, 0));
}

fn extending() -> (World, BuildingId) {
    let mut w = street_world();
    let b = house(&w, TERRACE, 1);
    w.submit(Command::StartProject {
        ask: ask(b, WorkKind::Extend),
    })
    .unwrap();
    (w, b)
}

#[test]
fn an_extension_rises_in_scaffolding_with_its_builders_by_day() {
    let (mut w, b) = extending();
    // Ordered: a pallet, nothing else yet.
    day_hour(&mut w, 1, 17);
    let s = w.works_site(b).unwrap();
    assert!(s.stage.contains("materials on order"), "{}", s.stage);
    assert!(s.kit.iter().any(|(k, _)| *k == Kit::Pallet));
    assert!(s.workers.is_empty() && s.scaffold.is_empty());
    // Days on: walls rising inside scaffolding, three builders at 10:00.
    let mut heights = vec![];
    for d in 3..9 {
        day_hour(&mut w, d, 10);
        let s = w.works_site(b).unwrap();
        if let Some((_, h)) = s.shell {
            heights.push(h);
            assert_eq!(s.scaffold.len(), 3);
            assert_eq!(s.workers.len(), 3, "{}", s.stage);
            assert!(s.kit.iter().any(|(k, _)| *k == Kit::Mixer));
            assert!(s.kit.iter().any(|(k, _)| *k == Kit::Van));
            assert!(s.kit.iter().any(|(k, _)| *k == Kit::Skip));
        }
    }
    assert!(heights.len() >= 3, "{heights:?}");
    assert!(heights.windows(2).all(|h| h[0] <= h[1]), "{heights:?}");
    assert!(heights.last() > heights.first(), "{heights:?}");
    // Evening: the site stands, nobody on it, no van.
    day_hour(&mut w, 8, 20);
    let s = w.works_site(b).unwrap();
    assert!(s.workers.is_empty());
    assert!(!s.kit.iter().any(|(k, _)| *k == Kit::Van));
    // Finished: no site.
    day_hour(&mut w, 20, 17);
    assert!(w.works_site(b).is_none());
}

#[test]
fn nothing_on_site_stands_in_a_house_and_builders_go_home_when_paused() {
    let (mut w, b) = extending();
    day_hour(&mut w, 5, 11);
    let s = w.works_site(b).unwrap();
    for p in s.workers.iter().chain(s.kit.iter().map(|(_, p)| p)) {
        assert!(
            !w.graph.footprints.iter().any(|f| f.contains(*p)),
            "{p:?} inside a building"
        );
    }
    let id = s.project;
    w.submit(Command::PauseProject {
        project: id,
        on: true,
        delegate: false,
    })
    .unwrap();
    let s = w.works_site(b).unwrap();
    assert!(s.paused && s.workers.is_empty(), "{}", s.stage);
    assert!(s.stage.contains("paused"), "{}", s.stage);
}

#[test]
fn a_new_door_gets_a_scaffold_at_the_front_and_a_fit_out_none() {
    let mut w = street_world();
    let b = house(&w, TERRACE, 2);
    w.submit(Command::StartProject {
        ask: ask(b, WorkKind::ShopBelow),
    })
    .unwrap();
    let mut saw_door = false;
    let mut saw_fit = false;
    for d in 2..20 {
        day_hour(&mut w, d, 10);
        let Some(s) = w.works_site(b) else {
            break;
        };
        if s.stage.starts_with("own door") && s.workers.len() == 2 {
            saw_door = true;
            assert_eq!(s.scaffold.len(), 1);
            assert!(s.shell.is_none());
        }
        if s.stage.starts_with("shop fit-out") && s.workers.len() == 2 {
            saw_fit = true;
            assert!(s.scaffold.is_empty() && s.shell.is_none());
        }
    }
    assert!(saw_door && saw_fit);
}

/// The works at `b` on a Creative street, run to the end by days or at
/// once: the same end.
fn ended(at_once: bool) -> World {
    let mut w = street_world();
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Creative,
        grant_p: 0,
    })
    .unwrap();
    let b = house(&w, TERRACE, 2);
    w.submit(Command::StartProject {
        ask: ask(b, WorkKind::ShopBelow),
    })
    .unwrap();
    if at_once {
        let id = w.redevelop.projects.last().unwrap().id;
        w.submit(Command::FinishProject { project: id }).unwrap();
    } else {
        day_hour(&mut w, 30, 17);
    }
    w
}

#[test]
fn finished_at_once_ends_as_the_days_would() {
    let (slow, fast) = (ended(false), ended(true));
    let (p, q) = (
        slow.redevelop.projects.last().unwrap(),
        fast.redevelop.projects.last().unwrap(),
    );
    assert_eq!(p.state, ProjState::Done);
    assert_eq!(q.state, ProjState::Done);
    assert_eq!(p.spent_p, q.spent_p);
    assert_eq!(
        (p.materials_p, p.labour_p, p.used_p),
        (q.materials_p, q.labour_p, q.used_p)
    );
    assert_eq!(p.crew_days, q.crew_days);
    let b = p.ask.building;
    assert_eq!(slow.house_quad(b), fast.house_quad(b));
    assert_eq!(slow.places_of(b).len(), fast.places_of(b).len());
    let kinds = |w: &World| {
        w.places_of(b)
            .iter()
            .map(|x| w.place(*x).kind)
            .collect::<Vec<_>>()
    };
    assert_eq!(kinds(&slow), kinds(&fast));
    assert!(fast.check_invariants().is_empty());
    assert!(fast.works_site(b).is_none());
}

#[test]
fn finishing_at_once_is_for_creative_running_works_and_undoes() {
    let (mut w, b) = extending();
    let id = w.redevelop.projects.last().unwrap().id;
    let e = w
        .submit(Command::FinishProject { project: id })
        .unwrap_err();
    assert!(e.contains("only in Creative"), "{e}");
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Creative,
        grant_p: 0,
    })
    .unwrap();
    w.submit(Command::PauseProject {
        project: id,
        on: true,
        delegate: false,
    })
    .unwrap();
    let e = w
        .submit(Command::FinishProject { project: id })
        .unwrap_err();
    assert!(e.contains("paused"), "{e}");
    w.submit(Command::PauseProject {
        project: id,
        on: false,
        delegate: false,
    })
    .unwrap();
    let before = w.state_hash();
    let mut h = EditHistory::new();
    let msg = h
        .submit(&mut w, Command::FinishProject { project: id })
        .unwrap();
    assert!(msg.contains("finished at once"), "{msg}");
    assert!(w.works_site(b).is_none());
    h.undo(&mut w).unwrap();
    assert_eq!(w.state_hash(), before);
    // Journal replay.
    w.submit(Command::FinishProject { project: id }).unwrap();
    let mut again = World::blank(w.seed);
    for j in &w.journal {
        again.run_until(j.tick);
        let _ = again.submit(j.command.clone());
    }
    again.run_until(w.tick);
    assert_eq!(again.state_hash(), w.state_hash());
}

#[test]
fn finished_at_once_replays_from_the_journal_and_reloads() {
    let w = ended(true);
    assert!(w
        .journal
        .iter()
        .any(|j| matches!(j.command, Command::FinishProject { .. })));
    let again = crate::ground_paint::tests::replayed(&w);
    assert_eq!(again.state_hash(), w.state_hash());
    let back = World::load_string(&w.save_string()).unwrap();
    assert_eq!(back.state_hash(), w.state_hash());
    // Its journal entry survives the save.
    assert!(back
        .journal
        .iter()
        .any(|j| matches!(j.command, Command::FinishProject { .. })));
}

#[test]
fn finishing_at_once_borrows_the_crew_from_another_site() {
    // Review: the second works waited for the builders at the first, so
    // Shift+8 refused; instant mode should still reach the end.
    let mut w = crate::site_report::mid_works();
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Creative,
        grant_p: 0,
    })
    .unwrap();
    let waiting = w
        .redevelop
        .projects
        .iter()
        .find(|p| p.wait.contains("waiting for the builders"))
        .map(|p| p.id)
        .expect("a works waiting for the crew");
    let other_on_site: Vec<bool> = w.redevelop.projects.iter().map(|p| p.on_site).collect();
    let msg = w
        .submit(Command::FinishProject { project: waiting })
        .unwrap();
    assert!(msg.contains("finished at once"), "{msg}");
    let p = &w.redevelop.projects[waiting as usize];
    assert_eq!(p.state, crate::redevelop::ProjState::Done);
    // The crew is back at the other site as it was.
    for (i, q) in w.redevelop.projects.iter().enumerate() {
        if q.id != waiting {
            assert_eq!(q.on_site, other_on_site[i]);
        }
    }
}
