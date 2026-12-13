//! Section 54: redeveloping lived-in houses (T-23).

use ec_sim::delegation::{Assignment, ALL_POWERS, EVERY_POWER};
use ec_sim::geo::{EdgeKind, Footprint};
use ec_sim::model::*;
use ec_sim::redevelop::{Ask, ProjState, Step, WorkKind, PART_MIN_MM};
use ec_sim::redevelop_report::{
    ask, delegate, home_of, house, street_world, to_day, DETACHED, MARKET, SEED, TERRACE,
};
use ec_sim::works::WorksMode;
use ec_sim::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::PosMm;

fn start(w: &mut World, a: Ask) -> Result<String, String> {
    w.submit(Command::StartProject { ask: a })
}

fn ok(w: &World) {
    let v = w.check_invariants();
    assert!(v.is_empty(), "{v:?}");
}

/// Runs until project `p` is no longer running or `days` days pass.
fn run_out(w: &mut World, p: usize, days: u64) {
    let d0 = ec_sim_core::time::day_of(w.tick);
    for d in d0..d0 + days {
        to_day(w, d + 1);
        if w.redevelop.projects[p].state != ProjState::Running {
            break;
        }
    }
}

#[test]
fn free_plots_join_then_divide_into_two_with_houses_and_join_back() {
    let mut w = street_world();
    let (free, next) = (2usize, 3usize);
    let one = {
        let p = &w.zoning.zones[DETACHED as usize].plots[free];
        p.corners[0].dist_mm(p.corners[1])
    };
    // Too near an end; and halves of one detached plot are too narrow.
    let near = w.submit(Command::SplitPlot {
        zone: DETACHED,
        plot: free as u32,
        at_mm: PART_MIN_MM - 1,
    });
    assert!(near.is_err_and(|e| e.contains("at least")));
    let half = w.submit(Command::SplitPlot {
        zone: DETACHED,
        plot: free as u32,
        at_mm: one / 2,
    });
    assert!(half.is_err_and(|e| e.contains("narrow")));
    w.submit(Command::JoinPlots {
        zone: DETACHED,
        plot: free as u32,
        other: next as u32,
    })
    .expect("two free plots joined");
    assert!(w.zoning.zones[DETACHED as usize].plots[next].removed);
    let front = {
        let p = &w.zoning.zones[DETACHED as usize].plots[free];
        p.corners[0].dist_mm(p.corners[1])
    };
    assert!(front > one);
    w.submit(Command::SplitPlot {
        zone: DETACHED,
        plot: free as u32,
        at_mm: front / 2,
    })
    .expect("divided");
    let z = &w.zoning.zones[DETACHED as usize];
    let new = z.plots.len() - 1;
    for i in [free, new] {
        let h = z.plots[i].house_quad();
        assert!(h[0].dist_mm(h[1]) >= 3_000, "{i}: {h:?}");
        assert!(z.plots[i].free());
    }
    assert!(w.address(DETACHED as usize, new).contains('A'));
    ok(&w);
    w.submit(Command::DevelopPlot {
        zone: DETACHED,
        plot: new as u32,
    })
    .expect("a house on the new plot");
    ok(&w);
    // Built on one of them, they can still be joined: the house keeps its
    // slot.
    w.submit(Command::JoinPlots {
        zone: DETACHED,
        plot: free as u32,
        other: new as u32,
    })
    .expect("joined back");
    let z = &w.zoning.zones[DETACHED as usize];
    assert!(z.plots[free].removed);
    assert!(z.plots[new].building.is_some());
    let back = z.plots[new].corners[0].dist_mm(z.plots[new].corners[1]);
    assert!((back - front).abs() <= 2, "{back} vs {front}");
    ok(&w);
}

#[test]
fn plots_that_do_not_touch_or_are_both_built_are_not_joined() {
    let mut w = street_world();
    let far = w.submit(Command::JoinPlots {
        zone: TERRACE,
        plot: 0,
        other: 2,
    });
    assert!(far.is_err_and(|e| e.contains("do not share a side")));
    let built = w.submit(Command::JoinPlots {
        zone: TERRACE,
        plot: 0,
        other: 1,
    });
    assert!(built.is_err_and(|e| e.contains("both have houses")));
    // A terrace plot is too narrow to divide.
    let narrow = w.submit(Command::SplitPlot {
        zone: TERRACE,
        plot: 0,
        at_mm: 2_500,
    });
    assert!(narrow.is_err());
}

#[test]
fn an_extension_must_be_a_sensible_depth_and_stay_in_its_own_plot() {
    let mut w = street_world();
    let b = house(&w, TERRACE, 0);
    for mm in [1_500, 2_300, 6_500] {
        let mut a = ask(b, WorkKind::Extend);
        a.size_mm = mm;
        let r = start(&mut w, a);
        assert!(r.is_err_and(|e| e.contains("deep")), "{mm}");
    }
    // A shop is not a house of one home.
    let shop = w
        .buildings
        .iter()
        .find(|x| x.name == "The wider region")
        .map(|x| x.id);
    let r = start(&mut w, ask(shop.expect("gateway"), WorkKind::Extend));
    assert!(r.is_err_and(|e| e.contains("one home with one door")));
    assert!(w.redevelop.projects.is_empty());
}

#[test]
fn an_extended_house_keeps_its_party_walls_on_the_plot_lines() {
    let mut w = street_world();
    let b = house(&w, TERRACE, 3);
    let before = w.house_quad(b).expect("quad");
    start(&mut w, ask(b, WorkKind::Extend)).expect("begun");
    run_out(&mut w, 0, 20);
    assert_eq!(w.redevelop.projects[0].state, ProjState::Done);
    let after = w.house_quad(b).expect("quad");
    assert_eq!((after[0], after[1]), (before[0], before[1]));
    // The back corners moved 3 m along each side line.
    for (i, j) in [(1, 2), (0, 3)] {
        let d = after[i].dist_mm(after[j]) - before[i].dist_mm(before[j]);
        assert!((d - 3_000).abs() <= 2, "{d}");
    }
    let f = w
        .graph
        .footprints
        .iter()
        .find(|f| f.building == b)
        .expect("fp");
    assert_eq!(
        Footprint::from_corners(b, after).area_mm2(),
        f.area_mm2(),
        "the footprint is the extended house"
    );
    ok(&w);
}

#[test]
fn a_save_halfway_goes_on_exactly_as_the_world_it_came_from() {
    let mut w = street_world();
    let b = house(&w, TERRACE, 1);
    start(&mut w, ask(b, WorkKind::ShopBelow)).expect("begun");
    to_day(&mut w, 5);
    let p = &w.redevelop.projects[0];
    assert!(p.phase > 0 || p.begun, "{p:?}");
    let mut copy = World::load_string(&w.save_string()).expect("reopened");
    assert_eq!(copy.state_hash(), w.state_hash());
    to_day(&mut w, 12);
    to_day(&mut copy, 12);
    assert_eq!(copy.state_hash(), w.state_hash());
    assert_eq!(w.redevelop.projects[0].state, ProjState::Done);
    ok(&w);
}

#[test]
fn cancelling_while_materials_are_on_order_writes_them_off_and_releases_the_rest() {
    let mut w = street_world();
    let b = house(&w, TERRACE, 0);
    start(&mut w, ask(b, WorkKind::Extend)).expect("begun");
    let parish = w.balance(Account::Parish);
    to_day(&mut w, 1);
    let p = w.redevelop.projects[0].clone();
    assert!(p.due.is_some() && !p.begun, "{p:?}");
    w.submit(Command::CancelProject {
        project: 0,
        delegate: false,
    })
    .expect("cancelled");
    let p = &w.redevelop.projects[0];
    assert_eq!(p.state, ProjState::Cancelled);
    assert_eq!(p.used_p, 0);
    assert_eq!(p.left_over_p, p.materials_p);
    assert_eq!(p.released_p, p.reserved_p - p.materials_p);
    assert_eq!(parish - w.balance(Account::Parish), p.materials_p);
    // The house is as it was; a finished project cannot be cancelled again.
    assert_eq!(w.rooms_added(b), 0);
    let again = w.submit(Command::CancelProject {
        project: 0,
        delegate: false,
    });
    assert!(again.is_err_and(|e| e.contains("cancelled")));
    ok(&w);
}

#[test]
fn cancelling_a_rehoused_conversion_brings_the_household_home_and_frees_the_held_home() {
    let mut w = street_world();
    let b = house(&w, TERRACE, 3);
    let home = home_of(&w, TERRACE, 3);
    let mut a = ask(b, WorkKind::ShopBelow);
    a.door_first = false;
    a.rehouse = true;
    start(&mut w, a).expect("begun");
    let held = w.redevelop.projects[0].temp.expect("a home held");
    assert!(
        !w.vacant_homes().contains(&held),
        "the held home is not offered"
    );
    let mut d = 1;
    while !w.redevelop.projects[0].away && d < 10 {
        to_day(&mut w, d);
        d += 1;
    }
    let p = w.redevelop.projects[0].clone();
    assert!(p.away);
    assert!(
        !w.vacant_homes().contains(&home),
        "the closed house is not offered while they are away"
    );
    assert_eq!(
        p.household.map(|h| w.households[h.index()].home),
        Some(held)
    );
    w.submit(Command::CancelProject {
        project: 0,
        delegate: false,
    })
    .expect("cancelled");
    let back = w.household_at(home).expect("home again");
    assert!(w.households[back.index()].name.contains("Dunn"));
    assert!(w.vacant_homes().contains(&held));
    assert_eq!(w.units[w.place(home).unit.index()].floor, 0);
    ok(&w);
}

#[test]
fn a_delegate_over_its_limit_is_refused_and_nothing_changes() {
    let mut w = street_world();
    w.submit(Command::SetDelegate {
        village: VillageId(0),
        on: true,
        assignment: Some(Assignment {
            powers: EVERY_POWER,
            item_limit_p: 5_000_000,
            year_limit_p: 50_000_000,
        }),
    })
    .expect("delegate");
    let b = house(&w, TERRACE, 0);
    let mut a = ask(b, WorkKind::Extend);
    a.delegate = true;
    let ledger = w.ledger.len();
    let r = start(&mut w, a);
    assert!(r.is_err_and(|e| e.contains("over its limit")));
    assert!(w.redevelop.projects.is_empty());
    assert_eq!(w.ledger.len(), ledger);
    assert_eq!(w.delegate_spent(Account::Parish), 0);
}

#[test]
fn a_delegate_without_the_power_cannot_cancel_and_the_default_has_no_such_power() {
    let mut w = street_world();
    assert_eq!(ALL_POWERS & ec_sim::delegation::REDEVELOP, 0);
    let b = house(&w, TERRACE, 0);
    start(&mut w, ask(b, WorkKind::Extend)).expect("begun");
    to_day(&mut w, 3);
    w.submit(delegate(ALL_POWERS)).expect("delegate");
    let before = w.save_string();
    let r = w.submit(Command::CancelProject {
        project: 0,
        delegate: true,
    });
    assert!(r.is_err_and(|e| e.contains("building works is not one of its powers")));
    // Only the refusal itself is new: it is journaled.
    let mut b2 = World::load_string(&before).expect("load");
    b2.journal = w.journal.clone();
    assert_eq!(b2.state_hash(), w.state_hash());
    // With the power it may.
    w.submit(delegate(EVERY_POWER)).expect("power");
    w.submit(Command::CancelProject {
        project: 0,
        delegate: true,
    })
    .expect("cancelled by the delegate");
    ok(&w);
}

#[test]
fn a_council_that_cannot_afford_it_is_refused_and_works_wait_for_money() {
    let mut w = street_world();
    let b = house(&w, TERRACE, 0);
    // Money held for other works is not free to spend.
    w.finance.parish.cash_p = 10_000_000;
    let other = house(&w, TERRACE, 1);
    start(&mut w, ask(other, WorkKind::Extend)).expect("one");
    let pv = w.project_preview(&ask(b, WorkKind::Extend));
    assert!(
        pv.refusal
            .as_ref()
            .is_some_and(|e| e.contains("cannot afford")),
        "{:?}",
        pv.refusal
    );
    assert!(start(&mut w, ask(b, WorkKind::Extend)).is_err());
    // Money taken away after it began: the works wait, and say why.
    w.finance.parish.cash_p = 0;
    to_day(&mut w, 2);
    let p = &w.redevelop.projects[0];
    assert!(p.wait.contains("waiting for money"), "{}", p.wait);
    assert_eq!(p.spent_p, 0);
    w.finance.parish.cash_p = 10_000_000;
    run_out(&mut w, 0, 20);
    assert_eq!(w.redevelop.projects[0].state, ProjState::Done);
}

#[test]
fn in_creative_a_private_home_may_be_extended_but_its_people_not_moved() {
    let mut w = street_world();
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Creative,
        grant_p: 0,
    })
    .expect("creative");
    let b = house(&w, MARKET, 0);
    let pv = w.project_preview(&ask(b, WorkKind::Extend));
    assert!(pv.refusal.is_none(), "{:?}", pv.refusal);
    assert!(pv.lines.iter().any(|l| l.contains("Creative override")));
    let mut a = ask(b, WorkKind::ShopBelow);
    a.door_first = false;
    a.rehouse = true;
    let r = start(&mut w, a);
    assert!(r.is_err_and(|e| e.contains("only a council can move its own tenants")));
    start(&mut w, ask(b, WorkKind::Extend)).expect("extended in Creative");
    run_out(&mut w, 0, 20);
    let p = &w.redevelop.projects[0];
    assert_eq!(p.state, ProjState::Done);
    // The subsidy paid, so the parish is where it was.
    let sub: i64 = w
        .ledger
        .iter()
        .filter(|e| e.reason.starts_with("Creative subsidy for building works"))
        .map(|e| e.amount)
        .sum();
    assert_eq!(sub, p.spent_p);
    ok(&w);
}

#[test]
fn a_paused_project_releases_the_crew_to_the_next() {
    let mut w = street_world();
    let a = house(&w, TERRACE, 0);
    let b = house(&w, TERRACE, 1);
    start(&mut w, ask(a, WorkKind::Extend)).expect("first");
    start(&mut w, ask(b, WorkKind::Extend)).expect("second");
    to_day(&mut w, 3);
    assert!(w.redevelop.projects[0].on_site);
    assert!(!w.redevelop.projects[1].on_site);
    w.submit(Command::PauseProject {
        project: 0,
        on: true,
        delegate: false,
    })
    .expect("paused");
    to_day(&mut w, 4);
    assert!(
        w.redevelop.projects[1].on_site,
        "{:?}",
        w.redevelop.projects[1].wait
    );
    w.submit(Command::PauseProject {
        project: 0,
        on: false,
        delegate: false,
    })
    .expect("resumed");
    to_day(&mut w, 5);
    assert!(w.redevelop.projects[0]
        .wait
        .contains("waiting for the builders"));
    ok(&w);
}

#[test]
fn the_fit_out_closes_only_the_ground_floor_and_the_shop_opens_after() {
    let mut w = street_world();
    let b = house(&w, TERRACE, 1);
    let home = home_of(&w, TERRACE, 1);
    let front = w.place(home).node;
    start(&mut w, ask(b, WorkKind::ShopBelow)).expect("begun");
    let mut seen_upstairs = false;
    for d in 1..20 {
        to_day(&mut w, d);
        let p = &w.redevelop.projects[0];
        if p.begun && p.current().map(|x| x.step) == Some(Step::FitOut) {
            seen_upstairs = true;
            let n = w.place(home).node;
            assert_ne!(n, front);
            assert!(w.graph.node(n).pos.z > 0, "the home is upstairs");
            assert!(w.household_at(home).is_some(), "they still live there");
            // They can walk home from the street.
            let route = w.graph.route(front, n, ec_sim::geo::Mode::Walk);
            assert!(route.is_ok());
        }
        if p.state == ProjState::Done {
            break;
        }
    }
    assert!(seen_upstairs);
    let shop = w
        .shops
        .iter()
        .find(|s| w.place(s.place).building == b)
        .expect("a shop");
    assert_eq!(
        w.place(shop.place).node,
        front,
        "the old front door is the shop's"
    );
    assert_eq!(w.buildings[b.index()].units.len(), 2);
    assert!(w.buildings[b.index()].accesses.len() >= 4);
    ok(&w);
}

#[test]
fn the_chunk_round_trips_and_a_bad_one_is_refused() {
    let mut w = street_world();
    let b = house(&w, TERRACE, 0);
    start(&mut w, ask(b, WorkKind::Extend)).expect("begun");
    let s = w.save_string();
    let back = World::load_string(&s).expect("load");
    assert_eq!(back.redevelop, w.redevelop);
    let bad = s.replacen("Project", "Projekt", 1);
    assert!(bad == s || World::load_string(&bad).is_err());
    let _ = SEED;
}

// ------------------------------------------------------------ review

/// Review: a phase that cannot finish on its last day waits, saying why,
/// and pays nothing more until it can. No player action blocks an
/// extension today (roads, rail, walls, fields and buildings all keep out
/// of a built plot's garden), so a path is laid across the garden by hand
/// to stand for whatever might in future.
#[test]
fn a_phase_that_cannot_finish_waits_without_paying_again() {
    let mut w = street_world();
    let b = house(&w, TERRACE, 0);
    start(&mut w, ask(b, WorkKind::Extend)).expect("begun");
    let mut d = 1;
    while w.redevelop.projects[0].days_done < 7 && d < 20 {
        to_day(&mut w, d);
        d += 1;
    }
    assert_eq!(w.redevelop.projects[0].days_done, 7);
    // A path across the garden, 1.5 m behind the back wall.
    let q = w.house_quad(b).expect("quad");
    let back = |c: PosMm, o: PosMm| {
        let (dx, dy) = (c.x - o.x, c.y - o.y);
        let len = ((dx * dx + dy * dy) as f64).sqrt();
        PosMm::new(
            c.x + (dx as f64 * 1_500.0 / len) as i64,
            c.y + (dy as f64 * 1_500.0 / len) as i64,
            0,
        )
    };
    let (p3, p2) = (back(q[3], q[0]), back(q[2], q[1]));
    let n3 = w.graph.add_node(p3, "test path end");
    let n2 = w.graph.add_node(p2, "test path end");
    w.graph
        .add_edge(n3, n2, EdgeKind::Footpath, "a path across the garden");
    assert!(
        w.extended_quad(b, 3_000).is_err(),
        "the extension is blocked"
    );
    let spent = w.redevelop.projects[0].spent_p;
    for day in d..d + 4 {
        to_day(&mut w, day);
    }
    let p = &w.redevelop.projects[0];
    assert_eq!(p.state, ProjState::Running);
    assert_eq!(p.spent_p, spent, "nothing paid while it cannot finish");
    assert!(p.wait.contains("cannot finish"), "{}", p.wait);
    assert!(p.used_p <= p.materials_p);
    assert!(p.spent_p <= p.reserved_p);
    assert_eq!(p.crew_days, 7);
}

/// Review: an empty house shut for a conversion is not offered to
/// newcomers while the works are on, and nobody lives behind its closed
/// door.
#[test]
fn nobody_moves_into_a_house_shut_for_a_conversion() {
    let mut w = street_world();
    let (b, home) = (house(&w, TERRACE, 9), home_of(&w, TERRACE, 9));
    assert!(w.household_at(home).is_none(), "an empty council house");
    let mut a = ask(b, WorkKind::ShopBelow);
    a.door_first = false;
    start(&mut w, a).expect("begun with nobody to rehouse");
    assert!(
        !w.vacant_homes().contains(&home),
        "a house about to be shut is not offered"
    );
    for d in 1..6 {
        to_day(&mut w, d);
        assert!(!w.vacant_homes().contains(&home), "day {d}");
    }
    ok(&w);
}

/// Review: cancelling a delegate's project in a later villager year gives
/// nothing back to the new year's budget.
#[test]
fn a_cancel_in_a_later_year_does_not_refund_the_new_years_budget() {
    let mut w = street_world();
    w.submit(delegate(EVERY_POWER)).expect("delegate");
    let b = house(&w, TERRACE, 0);
    let mut a = ask(b, WorkKind::Extend);
    a.delegate = true;
    start(&mut w, a).expect("begun by the delegate");
    w.submit(Command::PauseProject {
        project: 0,
        on: true,
        delegate: false,
    })
    .expect("paused");
    // Into the next villager year (28 days).
    to_day(&mut w, 30);
    assert_eq!(w.delegate_spent(Account::Parish), 0, "a new year");
    w.submit(Command::CancelProject {
        project: 0,
        delegate: false,
    })
    .expect("cancelled");
    assert_eq!(w.delegate_spent(Account::Parish), 0);
    ok(&w);
}

/// Review: the shop a conversion opens is always in the catalogue.
#[test]
fn the_shop_a_conversion_opens_is_in_the_catalogue() {
    assert!(ec_sim::content::find_ref(ec_sim::redevelop::SHOP_DEF).is_some());
}

/// Review: when every letter is taken for a number, a divide is refused
/// instead of repeating Z.
#[test]
fn a_number_out_of_letters_is_not_divided_again() {
    let mut w = street_world();
    // Plots 2 and 3 joined make room for a divide.
    w.submit(Command::JoinPlots {
        zone: DETACHED,
        plot: 2,
        other: 3,
    })
    .expect("joined");
    let n = w.zoning.zones[DETACHED as usize].plots[2].number;
    // Pretend A to Z have all been used on this number before.
    let plots = w.zoning.zones[DETACHED as usize].plots.len() as u32;
    for (i, c) in (b'A'..=b'Z').enumerate() {
        let mut p = w.zoning.zones[DETACHED as usize].plots[3].clone();
        p.number = n;
        p.removed = false;
        p.building = None;
        // Far away so nothing overlaps: only the letters matter here.
        for k in p.corners.iter_mut() {
            k.y += 500_000 + 20_000 * i as i64;
        }
        w.zoning.zones[DETACHED as usize].plots.push(p);
        w.redevelop.letters.push(ec_sim::redevelop::Letter {
            zone: DETACHED,
            plot: plots + i as u32,
            letter: c,
        });
    }
    let front = {
        let p = &w.zoning.zones[DETACHED as usize].plots[2];
        p.corners[0].dist_mm(p.corners[1])
    };
    let r = w.submit(Command::SplitPlot {
        zone: DETACHED,
        plot: 2,
        at_mm: front / 2,
    });
    assert!(r.is_err_and(|e| e.contains("letter")));
}
