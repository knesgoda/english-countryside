use super::*;
use crate::geo::EdgeKind;
use crate::region::FIRST;
use crate::world::Command;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

/// A footprint `w` by `d` mm with its south-west corner at `(x, y)` mm.
fn fp(b: u32, x: i64, y: i64, w: i64, d: i64) -> Footprint {
    Footprint {
        building: BuildingId(b),
        min: PosMm::new(x, y, 0),
        max: PosMm::new(x + w, y + d, 0),
        turn: None,
    }
}

fn areas_of(fps: Vec<Footprint>) -> Vec<Vec<BuildingId>> {
    let mut w = World::blank(1);
    w.graph.footprints = fps;
    w.built_up_areas()
        .into_iter()
        .map(|a| a.buildings)
        .collect()
}

#[test]
fn two_hundred_metres_apart_is_two_areas_and_a_millimetre_less_is_one() {
    // Side by side: 200 m between them exactly, then 199.999 m.
    let apart = areas_of(vec![
        fp(0, 0, 0, 10_000, 8_000),
        fp(1, 210_000, 0, 10_000, 8_000),
    ]);
    assert_eq!(apart.len(), 2, "{apart:?}");
    let one = areas_of(vec![
        fp(0, 0, 0, 10_000, 8_000),
        fp(1, 209_999, 0, 10_000, 8_000),
    ]);
    assert_eq!(one.len(), 1, "{one:?}");
    // Corner to corner: 141.422 m each way is just over 200 m; 141.421 m
    // just under.
    let over = areas_of(vec![
        fp(0, 0, 0, 10_000, 10_000),
        fp(1, 151_422, 151_422, 10_000, 10_000),
    ]);
    assert_eq!(over.len(), 2, "{over:?}");
    let under = areas_of(vec![
        fp(0, 0, 0, 10_000, 10_000),
        fp(1, 151_421, 151_421, 10_000, 10_000),
    ]);
    assert_eq!(under.len(), 1, "{under:?}");
    // Across the edge of a 200 m cell, and with negative positions.
    let neg = areas_of(vec![
        fp(0, -205_000, -5_000, 4_000, 4_000),
        fp(1, -10_000, -5_000, 4_000, 4_000),
    ]);
    assert_eq!(neg.len(), 1, "{neg:?}");
}

#[test]
fn buildings_link_through_the_ones_between() {
    // A and C are 300 m apart; B stands between, within reach of both.
    let chain = areas_of(vec![
        fp(0, 0, 0, 10_000, 10_000),
        fp(2, 310_000, 0, 10_000, 10_000),
        fp(1, 160_000, 0, 10_000, 10_000),
    ]);
    assert_eq!(
        chain,
        vec![vec![BuildingId(0), BuildingId(1), BuildingId(2)]]
    );
    // Without B, two.
    let two = areas_of(vec![
        fp(0, 0, 0, 10_000, 10_000),
        fp(2, 310_000, 0, 10_000, 10_000),
    ]);
    assert_eq!(two.len(), 2);
}

/// Brookside, and Netherby 400 m to its north (Section 31's two villages).
fn two_villages() -> World {
    let (mut w, _) = crate::villages_report::brookside_managed();
    crate::villages_report::found_netherby(&mut w);
    let bad = crate::villages_report::build_netherby(&mut w);
    assert!(bad.is_empty(), "{bad:?}");
    w
}

/// Cottages up the street between them, one at a time, until they join:
/// what each said, and the gap after it.
fn grow_together(w: &mut World) -> Vec<(Result<String, String>, i64, bool)> {
    let mut v = Vec::new();
    for y in (60..=380).step_by(20) {
        let r = w.submit(Command::PlaceBuilding {
            def: "ec.cottage".into(),
            front: m(273, y),
            rot: 1,
        });
        let gap = w.village_gap_mm(FIRST, VillageId(1)).unwrap_or(0);
        let joined = !w.live_conurbations().is_empty();
        v.push((r, gap, joined));
        if joined {
            break;
        }
    }
    v
}

#[test]
fn villages_join_when_their_buildings_come_within_200_m_and_nothing_else_changes() {
    let mut w = two_villages();
    let gap0 = w.village_gap_mm(FIRST, VillageId(1)).unwrap();
    assert!(gap0 >= LINK_MM, "they start {gap0} mm apart");
    assert!(w.conurbs.list.is_empty() && w.joined_villages().is_empty());
    assert!(!crate::persist::chunks(&w)
        .iter()
        .any(|c| c.0 == "conurbations"));
    let before: Vec<VillageId> = (0..w.buildings.len())
        .map(|i| w.village_of_building(BuildingId(i as u32)))
        .collect();
    let households: Vec<(PlaceId, Vec<ResidentId>)> = w
        .households
        .iter()
        .map(|h| (h.home, h.members.clone()))
        .collect();
    let steps = grow_together(&mut w);
    let (said, gap, joined) = steps.last().unwrap().clone();
    assert!(joined, "never joined: {steps:?}");
    // Joined exactly when the gap fell below 200 m.
    for (r, g, j) in &steps {
        assert!(r.is_ok(), "{r:?}");
        assert_eq!(*j, *g < LINK_MM, "gap {g} joined {j}");
    }
    assert!(gap < LINK_MM);
    let said = said.unwrap();
    assert!(
        said.contains("grew into one built-up area"),
        "the command says so: {said}"
    );
    let c = &w.conurbs.list[0];
    assert_eq!(c.villages, vec![FIRST, VillageId(1)]);
    assert_eq!(c.formed, w.tick);
    assert_eq!(c.parted, None);
    assert_eq!(c.log.len(), 1);
    assert!(w.conurbation_violations().is_empty());
    // Nothing that was there changed village, and nobody moved.
    for (i, v) in before.iter().enumerate() {
        assert_eq!(w.village_of_building(BuildingId(i as u32)), *v);
    }
    let after: Vec<(PlaceId, Vec<ResidentId>)> = w
        .households
        .iter()
        .take(households.len())
        .map(|h| (h.home, h.members.clone()))
        .collect();
    assert_eq!(after, households);
    assert_eq!(w.region.councils.len(), 1);
    assert!(crate::persist::chunks(&w)
        .iter()
        .any(|c| c.0 == "conurbations"));
}

#[test]
fn coming_apart_keeps_the_record_and_joining_again_makes_a_new_one() {
    let mut w = two_villages();
    grow_together(&mut w);
    assert_eq!(w.live_conurbations(), vec![0]);
    // Move the cottages between them far away (the ground changed
    // without a command), then bring the record up to date.
    let first_cottage = w
        .graph
        .footprints
        .iter()
        .position(|f| f.min.x > 260_000 && f.min.y > 50_000 && f.min.y < 390_000)
        .unwrap();
    let kept = w.graph.footprints.clone();
    // (Each far from the others too: some of them belong to Netherby.)
    for (k, f) in w.graph.footprints[first_cottage..].iter_mut().enumerate() {
        if f.min.x > 260_000 && f.min.y > 50_000 && f.min.y < 390_000 {
            let by = 5_000_000 * (k as i64 + 1);
            f.min.x += by;
            f.max.x += by;
        }
    }
    w.conurb_catch_up();
    let c = &w.conurbs.list[0];
    assert_eq!(c.parted, Some(w.tick), "{c:?}");
    assert!(c
        .log
        .last()
        .unwrap()
        .contains("no longer one built-up area"));
    assert!(w.live_conurbations().is_empty());
    assert!(w.conurbation_violations().is_empty());
    // A parted record cannot be named.
    assert!(w
        .submit(Command::NameConurbation {
            conurbation: 0,
            name: "Nethersby".into()
        })
        .is_err());
    // Back again: a new record; the old one stays as it was.
    w.graph.footprints = kept;
    w.conurb_catch_up();
    assert_eq!(w.conurbs.list.len(), 2);
    assert_eq!(w.live_conurbations(), vec![1]);
    assert!(w.conurbs.list[0].parted.is_some());
    assert!(w.conurbation_violations().is_empty());
}

#[test]
fn a_name_is_given_checked_shown_and_taken_off() {
    let mut w = two_villages();
    grow_together(&mut w);
    assert_eq!(w.conurbation_name(0), "Brookside and Netherby");
    assert!(w
        .submit(Command::NameConurbation {
            conurbation: 3,
            name: "Nowhere".into()
        })
        .is_err());
    let long = "x".repeat(NAME_MAX + 1);
    assert!(w
        .submit(Command::NameConurbation {
            conurbation: 0,
            name: long
        })
        .is_err());
    let said = w
        .submit(Command::NameConurbation {
            conurbation: 0,
            name: "  Brookby Vale ".into(),
        })
        .unwrap();
    assert!(said.contains("together called Brookby Vale"), "{said}");
    assert_eq!(w.conurbation_name(0), "Brookby Vale");
    assert_eq!(w.village_name(FIRST), "Brookside");
    let lines = w.conurbation_lines();
    assert!(
        lines[0].starts_with("Brookby Vale (Brookside and Netherby): one built-up area since"),
        "{lines:?}"
    );
    // Renaming a village is still the village's own business.
    w.submit(Command::RenameVillage {
        village: VillageId(1),
        name: "Upper Netherby".into(),
    })
    .unwrap();
    assert_eq!(w.conurbation_name(0), "Brookby Vale");
    w.submit(Command::NameConurbation {
        conurbation: 0,
        name: "".into(),
    })
    .unwrap();
    assert_eq!(w.conurbation_name(0), "Brookside and Upper Netherby");
    assert_eq!(w.conurbs.list[0].log.len(), 3);
    // The commands are journaled and come back from a save.
    let again = World::load_string(&w.save_string()).unwrap();
    assert_eq!(again.conurbs, w.conurbs);
    assert_eq!(again.journal.len(), w.journal.len());
    assert_eq!(again.state_hash(), w.state_hash());
}

#[test]
fn totals_add_up_and_a_council_with_two_villages_is_counted_once() {
    let mut w = two_villages();
    w.run_until(w.tick + 6 * ec_sim_core::time::TICKS_PER_HOUR);
    grow_together(&mut w);
    let t = w.conurbation_totals(0).unwrap();
    assert_eq!(t.sum, w.map_tally());
    assert_eq!(t.councils.len(), 2);
    assert_eq!(
        t.council_cash_p,
        w.balance(Account::Parish) + w.balance(Account::Council(1))
    );
    // Upcote, looked after by Brookside's council, grows in from the west.
    w.submit(Command::FoundVillage {
        name: "Upcote".into(),
        centre: m(-150, 420),
        own_council: false,
    })
    .unwrap();
    w.submit(Command::BuildRoad {
        a: m(80, 400),
        b: m(-60, 400),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    let r = w
        .submit(Command::PlaceBuilding {
            def: "ec.cottage".into(),
            front: m(-40, 406),
            rot: 0,
        })
        .unwrap();
    assert_eq!(
        w.village_of_building(BuildingId(w.buildings.len() as u32 - 1)),
        VillageId(2)
    );
    assert!(r.contains("Upcote grew into it"), "{r}");
    let c = &w.conurbs.list[0];
    assert_eq!(c.villages, vec![FIRST, VillageId(1), VillageId(2)]);
    let t = w.conurbation_totals(0).unwrap();
    assert_eq!(t.parts.len(), 3);
    assert_eq!(t.councils.len(), 2, "Upcote's council is Brookside's: once");
    assert_eq!(t.sum, w.map_tally());
    let parts: usize = t.parts.iter().map(|(_, p)| p.people).sum();
    assert_eq!(parts, t.sum.people);
    assert_eq!(
        t.council_cash_p,
        w.balance(Account::Parish) + w.balance(Account::Council(1))
    );
    assert!(w.conurbation_violations().is_empty());
}

#[test]
fn the_check_says_when_the_record_does_not_agree_with_the_ground() {
    let mut w = two_villages();
    assert!(w.conurbation_violations().is_empty());
    // A record of a joining that is not there.
    w.conurbs.list.push(Conurbation {
        id: 0,
        villages: vec![FIRST, VillageId(1)],
        formed: w.tick,
        name: String::new(),
        parted: None,
        log: vec![],
    });
    assert!(!w.conurbation_violations().is_empty());
    // And a joining with no record.
    let mut w = two_villages();
    grow_together(&mut w);
    w.conurbs.list.clear();
    assert!(!w.conurbation_violations().is_empty());
    w.conurb_catch_up();
    assert!(w.conurbation_violations().is_empty());
}

#[test]
fn one_village_never_has_a_record() {
    let (mut w, _) = crate::fixture::build(crate::fixture::ACCEPTANCE_SEED);
    w.conurb_catch_up();
    assert!(w.conurbs.list.is_empty());
    assert!(w.conurbation_lines().is_empty());
    assert!(w.joined_villages().is_empty());
    assert!(w.conurbation_violations().is_empty());
    assert!(!crate::persist::chunks(&w)
        .iter()
        .any(|c| c.0 == "conurbations"));
}

#[test]
fn a_finished_extension_brings_the_record_up_to_date() {
    // Seed 52's villages are far apart; a stale record says otherwise.
    let mut w = crate::regiongen::generate(52).unwrap().w;
    let house = w
        .zoning
        .zones
        .iter()
        .flat_map(|z| z.plots.iter().filter_map(|p| p.building))
        .find(|b| {
            let mut t = w.clone();
            t.submit(Command::StartProject {
                ask: crate::redevelop::Ask {
                    building: *b,
                    work: crate::redevelop::WorkKind::Extend,
                    size_mm: 3_000,
                    door_first: false,
                    rehouse: false,
                    delegate: false,
                },
            })
            .is_ok()
        })
        .unwrap();
    w.submit(Command::StartProject {
        ask: crate::redevelop::Ask {
            building: house,
            work: crate::redevelop::WorkKind::Extend,
            size_mm: 3_000,
            door_first: false,
            rehouse: false,
            delegate: false,
        },
    })
    .unwrap();
    w.conurbs.list.push(Conurbation {
        id: 0,
        villages: vec![FIRST, VillageId(1)],
        formed: w.tick,
        name: String::new(),
        parted: None,
        log: vec![],
    });
    let size = |w: &World| {
        let f = w
            .graph
            .footprints
            .iter()
            .find(|f| f.building == house)
            .unwrap();
        (f.max.x - f.min.x, f.max.y - f.min.y)
    };
    let small = size(&w);
    let mut day = 0;
    while size(&w) == small && day < 120 {
        day += 1;
        w.run_until(day * ec_sim_core::time::TICKS_PER_DAY);
    }
    assert_ne!(size(&w), small, "the extension was never finished");
    // Brought up to date when the house grew, without any command.
    assert!(w.conurbs.list[0].parted.is_some(), "{:?}", w.conurbs.list);
    assert!(w.conurbation_violations().is_empty());
}

// ------------------------------------------------------------ review

/// A blank map with villages V0.. and footprints, each with its village.
fn villages_world(n: u32, fps: &[(u32, i64)]) -> World {
    let mut w = World::blank(1);
    w.region.villages = (0..n)
        .map(|i| crate::region::Village {
            id: VillageId(i),
            name: format!("V{i}"),
            founded: 0,
            centre: m(i as i64 * 1000, 500),
            council: None,
        })
        .collect();
    set_footprints(&mut w, fps);
    w
}

/// Footprints (10 m square) at `x` metres, each belonging to its village.
fn set_footprints(w: &mut World, fps: &[(u32, i64)]) {
    w.region.building_of = fps.iter().map(|(v, _)| VillageId(*v)).collect();
    w.graph.footprints = fps
        .iter()
        .enumerate()
        .map(|(i, (_, x))| fp(i as u32, x * 1000, 0, 10_000, 10_000))
        .collect();
}

#[test]
fn two_conurbations_growing_together_merge_rather_than_come_apart() {
    // V0-V1 and V2-V3, each pair joined, each named.
    let pairs = [(0, 0), (1, 100), (2, 1000), (3, 1100)];
    let mut w = villages_world(4, &pairs);
    w.conurb_catch_up();
    assert_eq!(w.live_conurbations(), vec![0, 1]);
    w.cmd_name_conurbation(0, "Xvale").unwrap();
    w.cmd_name_conurbation(1, "Yvale").unwrap();
    // V0's houses fill the gap between them.
    let mut all = pairs.to_vec();
    all.extend([(0, 300), (0, 500), (0, 700), (0, 900)]);
    set_footprints(&mut w, &all);
    w.conurb_catch_up();
    assert_eq!(w.live_conurbations(), vec![0]);
    let kept = &w.conurbs.list[0];
    assert_eq!(
        kept.villages,
        vec![VillageId(0), VillageId(1), VillageId(2), VillageId(3)]
    );
    assert_eq!(kept.name, "Xvale");
    let merged = &w.conurbs.list[1];
    assert!(merged.parted.is_some());
    let said = merged.log.last().unwrap();
    assert!(
        !said.contains("no longer one built-up area") && said.contains("Xvale"),
        "{said}"
    );
    assert!(
        kept.log.last().unwrap().contains("V2 and V3"),
        "{:?}",
        kept.log
    );
    assert!(w.conurbation_violations().is_empty());
}

#[test]
fn a_conurbation_that_splits_stays_with_the_most_of_its_villages() {
    // V0-V1-V2 in a line, named; V4 far off.
    let mut w = villages_world(5, &[(0, 0), (1, 150), (2, 300), (4, 3000)]);
    w.conurb_catch_up();
    w.cmd_name_conurbation(0, "Vale").unwrap();
    // V0's house is now beside V4's, far from V1 and V2.
    set_footprints(&mut w, &[(0, 2850), (1, 150), (2, 300), (4, 3000)]);
    w.conurb_catch_up();
    let first = &w.conurbs.list[0];
    assert_eq!(
        first.villages,
        vec![VillageId(1), VillageId(2)],
        "{first:?}"
    );
    assert_eq!(first.name, "Vale");
    assert!(first.log.last().unwrap().contains("V0 came apart from it"));
    let second = &w.conurbs.list[1];
    assert_eq!(second.villages, vec![VillageId(0), VillageId(4)]);
    assert_eq!(second.name, "");
    assert!(w.conurbation_violations().is_empty());
}

#[test]
fn a_save_from_before_villages_were_recorded_as_joined_opens_with_the_record() {
    let mut w = two_villages();
    grow_together(&mut w);
    // As a save from before this section would have it: no record.
    w.conurbs.list.clear();
    let again = World::load_string(&w.save_string()).unwrap();
    assert_eq!(again.live_conurbations(), vec![0]);
    assert!(again.conurbation_violations().is_empty());
    assert!(
        again.conurbs.list[0].log[0].contains("opened"),
        "{:?}",
        again.conurbs.list[0].log
    );
    // Opened again, the same.
    let twice = World::load_string(&again.save_string()).unwrap();
    assert_eq!(twice.state_hash(), again.state_hash());
}

#[test]
fn naming_says_so_once() {
    let mut w = two_villages();
    grow_together(&mut w);
    let said = w
        .submit(Command::NameConurbation {
            conurbation: 0,
            name: "Brookby Vale".into(),
        })
        .unwrap();
    assert_eq!(said.matches("Brookby Vale").count(), 1, "{said}");
}

#[test]
fn a_conurbation_is_not_named_after_one_of_its_villages_in_any_case() {
    let mut w = two_villages();
    grow_together(&mut w);
    assert!(w
        .submit(Command::NameConurbation {
            conurbation: 0,
            name: "NETHERBY".into()
        })
        .is_err());
    w.submit(Command::RenameVillage {
        village: VillageId(1),
        name: "Ælfby".into(),
    })
    .unwrap();
    assert!(w
        .submit(Command::NameConurbation {
            conurbation: 0,
            name: "ælfby".into()
        })
        .is_err());
}

#[test]
fn the_gap_between_villages_is_the_nearest_pair_of_buildings() {
    // Against every pair worked out the long way.
    let mut fps = Vec::new();
    for i in 0..60i64 {
        let v = (i % 3) as u32;
        let x = (i * 7_919) % 900 - 450;
        let y = (i * 104_729) % 700 - 350;
        fps.push((v, x, y));
    }
    let mut w = villages_world(3, &[]);
    w.region.building_of = fps.iter().map(|(v, _, _)| VillageId(*v)).collect();
    w.graph.footprints = fps
        .iter()
        .enumerate()
        .map(|(i, (_, x, y))| {
            fp(
                i as u32,
                x * 1000,
                y * 1000,
                6_000 + (i as i64 % 5) * 3_000,
                8_000,
            )
        })
        .collect();
    for a in 0..3 {
        for b in 0..3 {
            if a == b {
                continue;
            }
            let long = w
                .graph
                .footprints
                .iter()
                .filter(|f| w.village_of_building(f.building) == VillageId(a))
                .flat_map(|x| {
                    w.graph
                        .footprints
                        .iter()
                        .filter(|f| w.village_of_building(f.building) == VillageId(b))
                        .map(move |y| gap_sq(x, y))
                })
                .min()
                .map(|g| ec_sim_core::isqrt(g as u128) as i64);
            assert_eq!(
                w.village_gap_mm(VillageId(a), VillageId(b)),
                long,
                "{a} {b}"
            );
        }
    }
}
