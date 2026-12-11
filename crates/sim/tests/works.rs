//! Section 24: public works paid for by the parish (G1 decision 3).

use ec_sim::content;
use ec_sim::geo::EdgeKind;
use ec_sim::model::*;
use ec_sim::works::*;
use ec_sim::works_report::{build, village, WORKS_SEED};
use ec_sim::world::{Command, World};
use ec_sim_core::time::at;
use ec_sim_core::PosMm;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn fresh(mode: WorksMode, grant_p: i64) -> World {
    let mut w = World::blank(WORKS_SEED);
    w.run_until(at(1, 8, 0));
    w.submit(Command::SetPublicWorks { mode, grant_p })
        .expect("public works on");
    w
}

#[test]
fn off_by_default_building_is_free_and_unrecorded() {
    let (w, steps) = build(None);
    assert!(steps.iter().all(|s| s.ok));
    assert_eq!(w.works, Works::default());
    assert_eq!(w.finance.parish.cash_p, 0);
    assert!(!w.ledger.iter().any(
        |e| e.reason.starts_with("public works") || e.reason.starts_with("infrastructure levy")
    ));
}

#[test]
fn a_parish_that_cannot_pay_is_refused_and_nothing_changes() {
    let mut w = fresh(WorksMode::Management, 10_000_000);
    // A 200 m street costs £161,800; the parish has £100,000.
    let road = Command::BuildRoad {
        a: m(300, 0),
        b: m(100, 0),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    };
    let preview = w.preview_road(m(300, 0), m(100, 0), EdgeKind::Street, None, false);
    let (edges, roads, ledger, cash) = (
        w.graph.edges.len(),
        w.roads.len(),
        w.ledger.len(),
        w.finance.parish.cash_p,
    );
    let r = w.submit(road);
    let why = r.expect_err("refused");
    assert!(why.contains("cannot afford"), "{why}");
    assert_eq!(preview, Err(why.clone()));
    assert_eq!(w.graph.edges.len(), edges);
    assert_eq!(w.roads.len(), roads);
    assert_eq!(w.ledger.len(), ledger);
    assert_eq!(w.finance.parish.cash_p, cash);
    let last = w.journal.last().unwrap();
    assert!(!last.accepted && last.message == why);
    // A shorter one it can afford goes ahead, at the previewed price.
    let p = w
        .preview_road(m(300, 0), m(200, 0), EdgeKind::Street, None, false)
        .expect("affordable");
    assert!(p.contains("would cost £80,900"), "{p}");
    w.submit(Command::BuildRoad {
        a: m(300, 0),
        b: m(200, 0),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .expect("built");
    assert_eq!(w.finance.parish.cash_p, cash - 100 * STREET_P_PER_M);
    assert!(w.check_invariants().is_empty());
}

#[test]
fn creative_prices_everything_and_the_subsidy_pays() {
    let (w, steps) = build(Some(WorksMode::Creative));
    assert!(
        steps.iter().all(|s| s.ok),
        "everything is built in Creative"
    );
    let t = &w.works.total;
    assert!(t.spent_p > 0);
    assert_eq!(t.subsidy_p, t.spent_p);
    assert_eq!(
        w.finance.parish.cash_p, t.levy_p,
        "the parish keeps only the levy"
    );
    let sub: i64 = w
        .ledger
        .iter()
        .filter(|e| e.ledger == Ledger::Money && e.reason.starts_with("Creative subsidy"))
        .map(|e| e.amount)
        .sum();
    assert_eq!(sub, t.spent_p);
    assert!(w.check_invariants().is_empty());
}

#[test]
fn homes_and_shops_pay_the_levy_and_public_buildings_cost_the_parish() {
    let cottage = content::find("ec.cottage").unwrap();
    assert_eq!(storeys(&cottage), 2);
    assert_eq!(building_price(&cottage), None);
    assert_eq!(building_levy(&cottage), 144 * LEVY_HOME_P_PER_M2);
    let shop = content::find("ec.shop_with_flat").unwrap();
    assert_eq!(
        building_levy(&shop),
        144 * LEVY_HOME_P_PER_M2 + 144 * LEVY_SHOP_P_PER_M2
    );
    let school = content::find("ec.school").unwrap();
    assert_eq!(building_price(&school), Some(384 * SCHOOL_P_PER_M2));
    assert_eq!(building_levy(&school), 0);
    let pub_ = content::find("ec.pub").unwrap();
    assert_eq!((building_price(&pub_), building_levy(&pub_)), (None, 0));

    let mut w = fresh(WorksMode::Management, START_GRANT_P);
    for (_, c) in village().into_iter().take(1) {
        w.submit(c).unwrap();
    }
    let before = w.finance.parish.cash_p;
    let p = w.preview_building("ec.cottage", m(110, 6), 0);
    assert!(p.ok && p.cost_p == 0 && p.levy_p == 144 * LEVY_HOME_P_PER_M2);
    let msg = w
        .submit(Command::PlaceBuilding {
            def: "ec.cottage".into(),
            front: m(110, 6),
            rot: 0,
        })
        .unwrap();
    assert!(msg.contains("; levy £14,163.84"), "{msg}");
    assert_eq!(w.finance.parish.cash_p, before + p.levy_p);
}

#[test]
fn lights_and_crossings_once_fitted_are_free_to_put_back() {
    let (w, steps) = build(Some(WorksMode::Management));
    let cost = |l: &str| {
        steps
            .iter()
            .find(|s| s.label == l)
            .map(|s| (s.ok, s.cost_p))
    };
    assert_eq!(
        cost("Traffic lights at the junction"),
        Some((true, JUNCTION_LIGHTS_P))
    );
    assert_eq!(cost("Traffic lights on again"), Some((true, 0)));
    assert_eq!(cost("Zebra on Church Lane again"), Some((true, 0)));
    assert_eq!(w.works.lit.len(), 1);
    // The bridge is more than the parish has left.
    assert_eq!(
        steps.last().map(|s| (s.label.as_str(), s.ok)),
        Some(("Bridge over the High Street", false))
    );
}

#[test]
fn hardware_fitted_before_works_were_on_stays_free_to_put_back() {
    // Lights and crossings put in while building was free (works off).
    let (mut w, steps) = build(None);
    assert!(steps.iter().all(|s| s.ok));
    let lights = w
        .journal
        .iter()
        .find_map(|e| match e.command {
            Command::SetJunctionLights { junction, on: true } => Some(junction),
            _ => None,
        })
        .unwrap();
    let mut crossings: Vec<(ec_sim_core::ids::CrossingId, ec_sim::geo::CrossingKind)> = vec![];
    for e in &w.journal {
        if let Command::SetCrossing { crossing, kind } = e.command {
            if kind != ec_sim::geo::CrossingKind::Unmarked
                && !crossings.iter().any(|c| c.0 == crossing)
            {
                crossings.push((crossing, kind));
            }
        }
    }
    assert_eq!(crossings.len(), 2);
    // Still before works: the lights are switched off and the zebra's
    // markings left unused.
    w.submit(Command::SetJunctionLights {
        junction: lights,
        on: false,
    })
    .unwrap();
    w.submit(Command::SetCrossing {
        crossing: crossings[0].0,
        kind: ec_sim::geo::CrossingKind::Unmarked,
    })
    .unwrap();
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: START_GRANT_P,
    })
    .unwrap();
    assert_eq!(w.works.lit, vec![lights]);
    assert_eq!(w.works.fitted.len(), 2);
    let cash = w.finance.parish.cash_p;
    assert!(w
        .works_quote(&Command::SetJunctionLights {
            junction: lights,
            on: true,
        })
        .is_none());
    w.submit(Command::SetJunctionLights {
        junction: lights,
        on: true,
    })
    .unwrap();
    for (x, kind) in &crossings {
        w.submit(Command::SetCrossing {
            crossing: *x,
            kind: ec_sim::geo::CrossingKind::Unmarked,
        })
        .unwrap();
        w.submit(Command::SetCrossing {
            crossing: *x,
            kind: *kind,
        })
        .unwrap();
    }
    assert_eq!(w.finance.parish.cash_p, cash, "putting them back is free");
    assert_eq!(w.works.total.spent_p, 0);
}

#[test]
fn a_junction_that_is_not_there_is_refused_not_a_crash() {
    for mode in [WorksMode::Management, WorksMode::Creative] {
        let mut w = fresh(mode, START_GRANT_P);
        let j = ec_sim_core::ids::JunctionId(999);
        assert!(w
            .submit(Command::SetJunctionLights {
                junction: j,
                on: true
            })
            .is_err());
        assert!(w
            .submit(Command::SetCrossing {
                crossing: ec_sim_core::ids::CrossingId(999),
                kind: ec_sim::geo::CrossingKind::Zebra,
            })
            .is_err());
        assert_eq!(w.junction_name(j), format!("{j}"));
        assert_eq!(w.works.total.spent_p, 0);
    }
}

#[test]
fn public_works_survive_a_save_and_a_replay() {
    let (w, _) = build(Some(WorksMode::Management));
    let back = World::load_string(&w.save_string()).expect("load");
    assert_eq!(back.works, w.works);
    assert_eq!(back.state_hash(), w.state_hash());
    // The journal holds the command; replaying it gives the same world.
    let mut again = World::blank(WORKS_SEED);
    for j in &w.journal {
        again.run_until(j.tick);
        let _ = again.submit(j.command.clone());
    }
    again.run_until(w.tick);
    assert_eq!(again.state_hash(), w.state_hash());
    assert!(w.journal.iter().any(|j| matches!(
        j.command,
        Command::SetPublicWorks {
            mode: WorksMode::Management,
            ..
        }
    )));
}

#[test]
fn public_works_need_the_parish_accounts() {
    let (mut g0, _) = ec_sim::fixture::build(ec_sim::fixture::ACCEPTANCE_SEED);
    assert!(g0
        .submit(Command::SetPublicWorks {
            mode: WorksMode::Management,
            grant_p: START_GRANT_P,
        })
        .is_err());
    assert_eq!(g0.works, Works::default());
}

#[test]
fn money_reads_with_thousands() {
    assert_eq!(pounds(300_000_000), "£3,000,000");
    assert_eq!(pounds(1_416_384), "£14,163.84");
    assert_eq!(pounds(-500), "-£5");
    assert_eq!(pounds(99), "£0.99");
}
