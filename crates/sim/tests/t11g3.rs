//! Section 57: the high-street session at G3 (T-11) and switching who pays
//! for public works through a preview.

use ec_sim::playtest::Preset;
use ec_sim::t11g3;
use ec_sim::works::{WorksMode, START_GRANT_P};
use ec_sim::world::{Command, World};
use ec_sim_economy::ledger::Account;

#[test]
fn the_g3_session_rehearsal_passes_in_both_presets() {
    let r = t11g3::run();
    for c in &r.checks {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
    assert!(r.all_pass());
}

fn creative() -> World {
    t11g3::start(Preset::Creative).0.w
}

#[test]
fn a_preview_changes_nothing_and_the_switch_matches_it() {
    let mut w = creative();
    let before = w.state_hash();
    let p = w
        .preview_public_works(WorksMode::Management, START_GRANT_P)
        .expect("a preview");
    assert_eq!(w.state_hash(), before, "previewing changes nothing");
    assert_eq!(p.from, WorksMode::Creative);
    assert_eq!(p.to, WorksMode::Management);
    assert_eq!(p.moves.len(), 1, "{:?}", p.moves);
    assert_eq!(p.moves[0].1, START_GRANT_P);
    assert!(p.consistent(), "{:?}", p.changed);
    assert_eq!(p.accounts[0].2 - p.accounts[0].1, START_GRANT_P);
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: START_GRANT_P,
    })
    .expect("switched");
    assert_eq!(w.state_hash(), p.after_hash);
    assert_eq!(w.balance(Account::Parish), p.accounts[0].2);
}

#[test]
fn a_preview_of_the_mode_already_in_force_is_refused() {
    let w = creative();
    let e = w
        .preview_public_works(WorksMode::Creative, 0)
        .expect_err("already Creative");
    assert!(e.contains("already Creative"), "{e}");
}

#[test]
fn a_world_with_no_parish_accounts_cannot_switch_and_says_why() {
    let mut w = World::blank(7);
    // As in worlds from before the village economy.
    w.finance.enabled = false;
    let e = w
        .preview_public_works(WorksMode::Management, START_GRANT_P)
        .expect_err("no accounts");
    assert!(e.contains("parish accounts"), "{e}");
}

#[test]
fn leaving_management_says_the_grant_stays_and_no_second_grant_is_previewed() {
    let mut w = t11g3::start(Preset::Management).0.w;
    let back = w
        .preview_public_works(WorksMode::Creative, 0)
        .expect("a preview");
    assert!(back.moves.is_empty());
    assert!(
        back.lines.iter().any(|l| l.contains("not taken back")),
        "{:?}",
        back.lines
    );
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Creative,
        grant_p: 0,
    })
    .expect("back to Creative");
    let again = w
        .preview_public_works(WorksMode::Management, START_GRANT_P)
        .expect("a preview");
    assert!(again.moves.is_empty(), "{:?}", again.moves);
    assert!(!again.lines.iter().any(|l| l.starts_with("Once only:")));
}

#[test]
fn the_g3_task_asks_for_a_save_and_reopen_and_the_g1_task_does_not() {
    for p in [Preset::Creative, Preset::Management] {
        assert!(p
            .task_at("G3")
            .contains("save the game (F5) and open your save again (F9)"));
        assert_eq!(p.task_at("G1"), p.task());
    }
}
