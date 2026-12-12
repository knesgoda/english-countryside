//! A second village and its parish council (SYS-01 part 1; G2 two
//! settlements).

use ec_sim::brookside;
use ec_sim::geo::EdgeKind;
use ec_sim::model::Account;
use ec_sim::region::FIRST;
use ec_sim::villages_report::{self as vr, brookside_managed, build_netherby, found_netherby};
use ec_sim::works::{WorksMode, START_GRANT_P};
use ec_sim::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::at;
use ec_sim_core::PosMm;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

#[test]
fn one_village_by_default_and_nothing_saved() {
    let (w, _) = brookside_managed();
    assert!(w.region.villages.is_empty());
    assert!(!w.save_string().contains("\nregion"));
    assert!(w.region_lines().is_empty());
    for h in &w.households {
        assert_eq!(w.council_of_place(h.home), Account::Parish);
    }
    assert_eq!(w.council_label(Account::Parish), "the parish");
}

#[test]
fn founding_keeps_the_first_village_whole_and_refuses_bad_names_and_places() {
    let (mut w, _) = brookside_managed();
    let (nb, nr) = (w.buildings.len(), w.roads.len());
    let msgs = found_netherby(&mut w);
    assert!(!msgs[0].starts_with("REFUSED"), "{msgs:?}");
    assert_eq!(w.region.villages.len(), 2);
    assert_eq!(w.region.villages[0].name, "Brookside");
    assert_eq!(w.region.building_of, vec![FIRST; nb]);
    assert_eq!(w.region.road_of, vec![FIRST; nr]);
    assert_eq!(w.council_of(VillageId(1)), Account::Council(1));
    assert_eq!(w.council_name(FIRST), "Brookside Parish Council");
    // Too near, the same name, no name, and renaming nobody are refused.
    for c in [
        Command::FoundVillage {
            name: "Close".into(),
            centre: m(vr::NETHERBY.0 + 100, vr::NETHERBY.1),
            own_council: false,
        },
        Command::FoundVillage {
            name: "netherby".into(),
            centre: m(-600, 600),
            own_council: false,
        },
        Command::FoundVillage {
            name: "  ".into(),
            centre: m(-600, 600),
            own_council: false,
        },
        Command::RenameVillage {
            village: VillageId(9),
            name: "Nowhere".into(),
        },
    ] {
        assert!(w.submit(c).is_err());
    }
    assert!(w.region_violations().is_empty());
}

#[test]
fn a_council_with_no_money_cannot_build_and_the_other_council_does_not_pay() {
    let p = brookside::village_with(false);
    let mut w = p.w;
    w.run_until(at(p.day, 0, 0));
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: 0,
    })
    .unwrap();
    found_netherby(&mut w);
    let nb = w.council_of(VillageId(1));
    assert_eq!(w.balance(nb), 0, "no start-up grant without the first one");
    let parish = w.balance(Account::Parish);
    let e = w
        .submit(Command::BuildRoad {
            a: m(280, 400),
            b: m(80, 400),
            kind: EdgeKind::Street,
            bend: None,
            raised: false,
        })
        .unwrap_err();
    assert!(
        e.starts_with("Netherby Parish Council cannot afford it"),
        "{e}"
    );
    assert_eq!(w.balance(Account::Parish), parish, "Brookside paid nothing");
    // The county's grant reaches both councils.
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: START_GRANT_P,
    })
    .unwrap();
    assert_eq!(w.balance(nb), START_GRANT_P);
    assert_eq!(w.balance(Account::Parish), parish + START_GRANT_P);
    assert!(build_netherby(&mut w).is_empty());
    assert!(w.balance(nb) < START_GRANT_P);
    // Only the first 180 m of the link road lies nearer Brookside: its
    // council pays for that stretch (£145,620) and nothing else.
    assert_eq!(
        parish + START_GRANT_P - w.balance(Account::Parish),
        14_562_000
    );
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn the_report_passes() {
    let rep = vr::run();
    for c in &rep.checks {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
}

#[test]
fn villages_survive_a_save_and_their_commands_are_journaled() {
    let (mut w, day) = brookside_managed();
    found_netherby(&mut w);
    build_netherby(&mut w);
    w.run_until(at(day + 4, 12, 0));
    let mut b = World::load_string(&w.save_string()).unwrap();
    assert_eq!(b.region, w.region);
    assert_eq!(b.journal, w.journal, "the commands decode as saved");
    let end = at(day + 9, 0, 0);
    w.run_until(end);
    b.run_until(end);
    assert_eq!(w.state_hash(), b.state_hash());
    let ours = w
        .journal
        .iter()
        .filter(|j| {
            j.accepted
                && matches!(
                    j.command,
                    Command::FoundVillage { .. } | Command::RenameVillage { .. }
                )
        })
        .count();
    assert_eq!(ours, 2);
    // Netherby's council took rent from its homes, Brookside's none of it.
    let nb = w.council_of(VillageId(1));
    let rents: Vec<_> = w
        .ledger
        .iter()
        .filter(|e| e.reason == "rent" && e.to == nb)
        .collect();
    assert!(!rents.is_empty());
    for e in rents {
        let Account::Household(h) = e.from else {
            panic!("rent from {:?}", e.from)
        };
        assert_eq!(w.village_of_household(h), VillageId(1));
    }
}

/// Section 37 (ten-year soak): every council grits its own roads, so a
/// Netherby street goes on Netherby's route, not the first council's.
#[test]
fn each_council_puts_its_own_roads_on_its_gritting_route() {
    let (mut w, _) = brookside_managed();
    w.submit(Command::SetWinterRoads { on: true }).unwrap();
    found_netherby(&mut w);
    build_netherby(&mut w);
    let road = RoadId(w.roads.len() as u32 - 1);
    assert_eq!(w.village_of_road(road), VillageId(1));
    let said = w.submit(Command::GritRoad { road, on: true }).unwrap();
    let theirs = format!(
        "{}'s gritting route",
        w.council_label(w.council_of(VillageId(1)))
    );
    assert!(said.contains(&theirs), "{said}");
    // Brookside's own roads still go on the first council's.
    let mine = RoadId(0);
    assert_eq!(w.village_of_road(mine), FIRST);
    w.submit(Command::GritRoad {
        road: mine,
        on: true,
    })
    .unwrap();
}

/// Review finding: a council founded while public works were not in
/// Management still gets its start-up grant when they go back to it.
#[test]
fn a_council_founded_outside_management_gets_its_grant_on_return() {
    let (mut w, _) = brookside_managed();
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Creative,
        grant_p: 0,
    })
    .unwrap();
    found_netherby(&mut w);
    let nb = w.council_of(VillageId(1));
    assert_eq!(w.balance(nb), 0, "no grant in Creative");
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: START_GRANT_P,
    })
    .unwrap();
    assert_eq!(w.balance(nb), START_GRANT_P);
    // Only once, however often the mode changes.
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: START_GRANT_P,
    })
    .unwrap();
    assert_eq!(w.balance(nb), START_GRANT_P);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}
