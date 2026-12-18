//! Section 78: replacing buildings like for like (GP-095).

use super::*;
use crate::looks::Part;
use crate::placement::EditHistory;
use ec_sim_core::time::TICKS_PER_DAY;

use crate::replace_report::{cottage, lane, lived_lane, m, STONE};

fn named(w: &World, name: &str) -> BuildingId {
    w.buildings.iter().find(|b| b.name == name).unwrap().id
}

fn whole() -> (PosMm, PosMm) {
    (m(100, -50), m(300, 50))
}

fn replace(from: &str, to: &str) -> Command {
    let (a, b) = whole();
    Command::ReplaceBuildings {
        from: from.into(),
        to: to.into(),
        a,
        b,
    }
}

#[test]
fn only_like_for_like_inside_may_replace() {
    let w = lane();
    let def = |id: &str| w.def_or_reason(id).unwrap();
    assert_eq!(unlike(&def("ec.cottage"), &def(STONE)), None);
    assert_eq!(
        unlike(
            &def("ec.shop_with_flat"),
            &def("ec.shop_with_flat~mirrored")
        ),
        None
    );
    let why = unlike(&def("ec.cottage"), &def("ec.terrace_pair")).unwrap();
    assert!(why.contains("not like for like"), "{why}");
    assert!(why.contains("1 home") && why.contains("2 homes"), "{why}");
    let mut w = lane();
    let e = w
        .submit(replace("ec.cottage", "ec.terrace_pair"))
        .unwrap_err();
    assert!(e.contains("not like for like"), "{e}");
    let e = w.submit(replace("ec.cottage", "ec.cottage")).unwrap_err();
    assert!(e.contains("same building"), "{e}");
    let e = w.submit(replace("ec.cottage", "ec.nonsense")).unwrap_err();
    assert!(e.contains("unknown building"), "{e}");
    // The panel offers only like for like.
    let offers = w.replacements_for(named(&w, "Cottage 1"));
    let ids: Vec<&str> = offers.iter().map(|o| o.0.as_str()).collect();
    assert!(ids.contains(&STONE), "{ids:?}");
    assert!(!ids.contains(&"ec.terrace_pair") && !ids.contains(&"ec.cottage"));
}

#[test]
fn a_swap_keeps_each_building_its_people_and_its_place() {
    let mut w = lived_lane();
    let before: Vec<(BuildingId, String, Vec<PlaceId>, PosMm)> = (1..=6)
        .map(|i| {
            let b = BuildingId(i);
            let p = w.placement.placed.iter().find(|p| p.building == b).unwrap();
            (
                b,
                w.buildings[i as usize].name.clone(),
                w.places_of(b),
                p.front,
            )
        })
        .collect();
    let homes: Vec<(HouseholdId, PlaceId, usize)> = w
        .households
        .iter()
        .enumerate()
        .filter(|(_, h)| !h.members.is_empty())
        .map(|(i, h)| (HouseholdId(i as u32), h.home, h.members.len()))
        .collect();
    assert!(homes.len() >= 5);
    let msg = w.submit(replace("ec.cottage", STONE)).unwrap();
    assert!(
        msg.starts_with("Replaced 6 × Cottage with Stone cottage"),
        "{msg}"
    );
    for (b, name, places, front) in &before {
        assert_eq!(w.building_defs[b.index()], STONE);
        assert_eq!(&w.buildings[b.index()].name, name);
        assert_eq!(&w.places_of(*b), places);
        let p = w
            .placement
            .placed
            .iter()
            .find(|p| p.building == *b)
            .unwrap();
        assert_eq!(p.front, *front);
        // Its new size: 9 m across.
        let f = w
            .graph
            .footprints
            .iter()
            .find(|f| f.building == *b)
            .unwrap();
        assert_eq!(f.max.x - f.min.x, 9_000);
        // Its door is on its new front, joined to the street.
        let door = w.accesses[w.buildings[b.index()].accesses[0].index()].node;
        assert!(w.graph.adjacency[door.index()]
            .iter()
            .any(|e| !w.graph.edge(*e).removed));
        assert!(w
            .record_lines(*b)
            .iter()
            .any(|l| l.contains("rebuilt as a Stone cottage (was a Cottage)")));
    }
    for (h, home, n) in &homes {
        let hh = &w.households[h.index()];
        assert_eq!(hh.home, *home);
        assert_eq!(hh.members.len(), *n);
    }
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
    // Life goes on: a few days later everyone still gets about.
    let end = w.tick + 3 * TICKS_PER_DAY;
    w.run_until(end);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
    for (h, home, _) in &homes {
        assert_eq!(w.households[h.index()].home, *home);
    }
}

#[test]
fn what_cannot_be_swapped_is_left_and_named_with_the_reason() {
    let mut w = lane();
    // A cottage squeezed in 8 m from Cottage 6: a 9 m wide one will not fit.
    w.submit(cottage(213)).unwrap();
    w.submit(Command::ProtectBuilding {
        building: named(&w, "Cottage 2"),
        on: true,
    })
    .unwrap();
    let pv = w
        .preview_replace("ec.cottage", STONE, whole().0, whole().1)
        .unwrap();
    let why = |n: &str| {
        pv.exceptions
            .iter()
            .find(|x| x.0 == named(&w, n))
            .map(|x| x.1.clone())
    };
    assert!(why("Cottage 2").unwrap().contains("protected"));
    let squeezed: Vec<_> = pv
        .exceptions
        .iter()
        .filter(|x| x.1.contains("overlaps"))
        .collect();
    // Each of the pair would overlap the other.
    assert_eq!(squeezed.len(), 2, "{:?}", pv.exceptions);
    assert_eq!(pv.swapped.len(), 4);
    let msg = w.submit(replace("ec.cottage", STONE)).unwrap();
    assert!(msg.contains("left as they were: "), "{msg}");
    assert!(msg.contains("Cottage 2 (protected"), "{msg}");
    assert_eq!(
        w.building_defs[named(&w, "Cottage 2").index()],
        "ec.cottage"
    );
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
    // A box with nothing that can go fails, saying why.
    let e = w
        .submit(Command::ReplaceBuildings {
            from: "ec.cottage".into(),
            to: STONE.into(),
            a: m(140, -20),
            b: m(150, 20),
        })
        .unwrap_err();
    assert!(
        e.starts_with("Nothing replaced: Cottage 2 (protected"),
        "{e}"
    );
    let e = w
        .submit(Command::ReplaceBuildings {
            from: "ec.cottage".into(),
            to: STONE.into(),
            a: m(0, 200),
            b: m(50, 250),
        })
        .unwrap_err();
    assert!(e.contains("No Cottage stands"), "{e}");
}

#[test]
fn someone_on_the_way_there_holds_a_swap_back() {
    let mut w = lived_lane();
    // Mid-morning: people coming and going.
    let mut held = None;
    for _ in 0..96 {
        let t = w.tick + 900;
        w.run_until(t);
        let pv = w
            .preview_replace("ec.cottage", STONE, whole().0, whole().1)
            .unwrap();
        if let Some(x) = pv.exceptions.iter().find(|x| x.1.contains("on their way")) {
            held = Some(x.0);
            break;
        }
    }
    let b = held.expect("someone on the move at some point");
    let msg = w.submit(replace("ec.cottage", STONE)).unwrap();
    assert!(msg.contains(&w.buildings[b.index()].name), "{msg}");
    assert_eq!(w.building_defs[b.index()], "ec.cottage");
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn mirrored_is_a_swap_too() {
    let mut w = lane();
    w.submit(Command::PlaceBuildingAt {
        def: "ec.shop_with_flat".into(),
        front: m(250, 8),
        face_x: 0,
        face_y: -1,
    })
    .unwrap();
    let b = BuildingId(w.buildings.len() as u32 - 1);
    let doors = |w: &World| -> Vec<i64> {
        w.buildings[b.index()]
            .accesses
            .iter()
            .map(|a| w.graph.node(w.accesses[a.index()].node).pos.x)
            .collect()
    };
    let before = doors(&w);
    let swap = |from: &str, to: &str| Command::ReplaceBuildings {
        from: from.into(),
        to: to.into(),
        a: m(245, -10),
        b: m(255, 10),
    };
    assert!(w
        .replacements_for(b)
        .iter()
        .any(|o| o.0 == "ec.shop_with_flat~mirrored"));
    w.submit(swap("ec.shop_with_flat", "ec.shop_with_flat~mirrored"))
        .unwrap();
    assert!(w.mirrored(b));
    let after = doors(&w);
    for (x0, x1) in before.iter().zip(&after) {
        assert_eq!(x1 - 250_000, 250_000 - x0);
    }
    // The shop goes on trading.
    assert!(w.shops.iter().any(|s| w.place(s.place).building == b));
    // And back: no longer mirrored.
    w.submit(swap("ec.shop_with_flat~mirrored", "ec.shop_with_flat"))
        .unwrap();
    assert!(!w.mirrored(b));
    assert_eq!(doors(&w), before);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn undo_save_and_replay_give_the_same_world() {
    let mut w = lived_lane();
    let mut h = EditHistory::new();
    let before = w.state_hash();
    h.submit(&mut w, replace("ec.cottage", STONE)).unwrap();
    assert_ne!(w.state_hash(), before);
    let after = w.state_hash();
    let back = World::load_string(&w.save_string()).unwrap();
    assert_eq!(back.state_hash(), after);
    h.undo(&mut w).unwrap();
    assert_eq!(w.state_hash(), before);
    h.redo(&mut w).unwrap();
    assert_eq!(w.state_hash(), after);
    // The journal makes it again.
    let mut again = World::blank(78);
    for j in &w.journal {
        again.run_until(j.tick);
        let _ = again.submit(j.command.clone());
    }
    again.run_until(w.tick);
    assert_eq!(again.state_hash(), w.state_hash());
}

#[test]
fn management_pays_for_rebuilding_what_the_parish_keeps() {
    let mut w = lane();
    // Under tenure the homes are their owners' to rebuild.
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: 0,
    })
    .unwrap();
    let pv = w
        .preview_replace("ec.cottage", STONE, whole().0, whole().1)
        .unwrap();
    assert!(pv.swapped.is_empty());
    assert!(pv.exceptions[0].1.contains("only they could rebuild it"));
    // With no tenure (every home the parish's) the parish pays.
    let mut w = World::blank(78);
    w.submit(Command::BuildRoad {
        a: m(300, 0),
        b: m(100, 0),
        kind: crate::geo::EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    for x in [130, 145] {
        w.submit(cottage(x)).unwrap();
    }
    w.submit(Command::UsePack {
        text: crate::packs_report::EXAMPLE.into(),
    })
    .unwrap();
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: 0,
    })
    .unwrap();
    let pv = w
        .preview_replace("ec.cottage", STONE, whole().0, whole().1)
        .unwrap();
    assert_eq!(pv.swapped, vec![BuildingId(1), BuildingId(2)]);
    let stone = w.def_or_reason(STONE).unwrap();
    let one = w.demolish_p(BuildingId(1)) + rebuild_p(&stone);
    assert_eq!(pv.cost_p, one * pv.swapped.len() as i64);
    assert!(pv.cost_p > 0, "{:?}", pv);
    let q = w.replace_quote(&replace("ec.cottage", STONE)).unwrap();
    assert_eq!(q.p, pv.cost_p);
}

/// Review 3: in Management one council pays for a replace; buildings in
/// another council's village are left, saying why.
#[test]
fn a_replace_is_paid_by_one_council_only() {
    let mut w = World::blank(78);
    w.submit(Command::BuildRoad {
        a: m(300, 0),
        b: m(100, 0),
        kind: crate::geo::EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    for x in [130, 145] {
        w.submit(cottage(x)).unwrap();
    }
    w.submit(Command::FoundVillage {
        name: "Westcote".into(),
        centre: m(295, 70),
        own_council: true,
    })
    .unwrap();
    w.submit(cottage(285)).unwrap();
    let theirs = w.buildings[w.buildings.len() - 1].id;
    w.submit(Command::UsePack {
        text: crate::packs_report::EXAMPLE.into(),
    })
    .unwrap();
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: 0,
    })
    .unwrap();
    let ours = BuildingId(1);
    assert_ne!(w.council_of_building(ours), w.council_of_building(theirs));
    let pv = w
        .preview_replace("ec.cottage", STONE, whole().0, whole().1)
        .unwrap();
    let payer = w.council_of_building(pv.swapped[0]);
    assert!(pv
        .swapped
        .iter()
        .all(|b| w.council_of_building(*b) == payer));
    assert!(
        pv.exceptions
            .iter()
            .any(|(_, why)| why.contains("another council")),
        "{:?}",
        pv.exceptions
    );
}

/// Review 4: a fire being dealt with holds a swap back (the engine is
/// on its way to the door).
#[test]
fn a_fire_there_holds_a_swap_back() {
    let mut w = lived_lane();
    let b = named(&w, "Cottage 3");
    let home = w
        .places_of_building(b)
        .into_iter()
        .find(|p| w.place(*p).kind == PlaceKind::Home)
        .unwrap();
    w.start_fire_now(home).unwrap();
    let pv = w
        .preview_replace("ec.cottage", STONE, whole().0, whole().1)
        .unwrap();
    let why = &pv.exceptions.iter().find(|(x, _)| *x == b).unwrap().1;
    assert!(why.contains("fire"), "{why}");
}

/// Review 5: colours the new building cannot take go with the old walls,
/// and its record says so.
#[test]
fn colours_that_do_not_suit_the_new_building_go() {
    let mut w = lane();
    w.submit(replace("ec.cottage", "ec.terrace_house")).unwrap();
    let b = named(&w, "Cottage 1");
    let colour = w.paint_choices(b, Part::Walls).unwrap()[0];
    w.submit(Command::PaintBuilding {
        building: b,
        part: Part::Walls,
        colour,
        force: false,
    })
    .unwrap();
    w.submit(replace("ec.terrace_house", "ec.cottage")).unwrap();
    assert!(
        w.looks_violations().is_empty(),
        "{:?}",
        w.looks_violations()
    );
    assert!(w
        .looks
        .list
        .iter()
        .all(|l| l.building != b || l.walls.is_none()));
}

/// Review 2: a box of just a building's front picks that one alone, so
/// "this one" never takes a close neighbour with it.
#[test]
fn a_box_of_its_front_picks_one_alone() {
    let mut w = lane();
    // Terraced houses (5 m wide) close together.
    w.submit(replace("ec.cottage", "ec.terrace_house")).unwrap();
    let b = named(&w, "Cottage 3");
    let f = w.front_of(b).unwrap();
    let pv = w
        .preview_replace("ec.terrace_house", "ec.cottage", f, f)
        .unwrap();
    assert_eq!(pv.swapped, vec![b]);
}
