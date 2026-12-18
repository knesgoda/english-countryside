//! Section 83: modules for public buildings (GP-009).

use super::*;
use crate::placement::EditHistory;

use crate::world::World;

/// The lane with a school, a surgery and a fire station across from the
/// cottages.
pub(crate) fn services() -> (World, BuildingId, BuildingId, BuildingId) {
    crate::modules_report::services()
}

#[test]
fn a_classroom_block_adds_thirty_places_and_undoes() {
    let (mut w, school, _, _) = services();
    let s = w.facility(school).unwrap().0;
    assert_eq!(w.school_capacity(s), 120);
    let before = w.state_hash();
    let mut h = EditHistory::new();
    let msg = h
        .submit(&mut w, Command::AddModule { building: school })
        .unwrap();
    assert!(msg.starts_with("classroom block built behind"), "{msg}");
    assert!(msg.contains("150 places"), "{msg}");
    assert_eq!(w.school_capacity(s), 150);
    // Same school: same building, place and name.
    assert_eq!(w.place(s).building, school);
    h.submit(&mut w, Command::AddModule { building: school })
        .unwrap();
    assert_eq!(w.school_capacity(s), 180);
    let back = World::load_string(&w.save_string()).unwrap();
    assert_eq!(back.state_hash(), w.state_hash());
    assert_eq!(back.school_capacity(s), 180);
    h.undo(&mut w).unwrap();
    h.undo(&mut w).unwrap();
    assert_eq!(w.state_hash(), before);
    assert!(w.check_invariants().is_empty());
}

#[test]
fn a_consulting_room_and_a_crew_room_add_their_capacity() {
    let (mut w, _, surgery, fire) = services();
    let sp = w.facility(surgery).unwrap().0;
    let fp = w.facility(fire).unwrap().0;
    assert_eq!(w.surgery_rooms(sp), 1);
    assert_eq!(w.fire_posts(fp), crate::fire::POSTS);
    w.submit(Command::AddModule { building: surgery }).unwrap();
    w.submit(Command::AddModule { building: fire }).unwrap();
    assert_eq!(w.surgery_rooms(sp), 2);
    assert_eq!(w.fire_posts(fp), crate::fire::POSTS + 4);
    // Taken off again: as built.
    w.submit(Command::RemoveModule { building: fire }).unwrap();
    assert_eq!(w.fire_posts(fp), crate::fire::POSTS);
}

#[test]
fn modules_stack_behind_up_to_three_and_keep_their_ground() {
    let (mut w, school, _, _) = services();
    for _ in 0..3 {
        w.submit(Command::AddModule { building: school }).unwrap();
    }
    let e = w
        .submit(Command::AddModule { building: school })
        .unwrap_err();
    assert!(e.contains("as many as it can take"), "{e}");
    let ms = w.modules_on(school);
    // Each behind the one before, touching, none overlapping another's
    // inside.
    for p in ms.windows(2) {
        assert_eq!(p[0].corners[3], p[1].corners[0]);
    }
    // A cottage may not be built on the last one.
    let last = ms[2].footprint();
    let c = last.corners();
    let mid = PosMm::new((c[0].x + c[2].x) / 2, (c[0].y + c[2].y) / 2, 0);
    let e = w
        .submit(Command::PlaceBuildingAt {
            def: "ec.cottage".into(),
            front: mid,
            face_x: 0,
            face_y: 1,
        })
        .unwrap_err();
    assert!(e.contains("classroom block"), "{e}");
    // Nor a footpath through it.
    let e = w
        .submit(Command::BuildRoad {
            a: PosMm::new(mid.x - 30_000, mid.y, 0),
            b: PosMm::new(mid.x + 30_000, mid.y, 0),
            kind: crate::geo::EdgeKind::Footpath,
            bend: None,
            raised: false,
        })
        .unwrap_err();
    assert!(e.contains("classroom block"), "{e}");
}

#[test]
fn what_cannot_take_a_module_is_refused() {
    let (mut w, ..) = services();
    let cottage = BuildingId(0);
    let e = w
        .submit(Command::AddModule { building: cottage })
        .unwrap_err();
    assert!(e.contains("takes no modules"), "{e}");
    let e = w
        .submit(Command::RemoveModule { building: cottage })
        .unwrap_err();
    assert!(e.contains("no module to take off"), "{e}");
}

#[test]
fn a_full_school_keeps_its_classrooms() {
    let (mut w, school, _, _) = crate::modules_report::lived_services();
    let s = w.facility(school).unwrap().0;
    w.submit(Command::AddModule { building: school }).unwrap();
    assert!(!w.residents.is_empty());
    // 121 on the roll (copies of one villager, for the count).
    let mut one = w.residents[0].clone();
    one.school = Some(s);
    while w.residents.iter().filter(|r| r.school == Some(s)).count() < 121 {
        one.id = ResidentId(w.residents.len() as u32);
        w.residents.push(one.clone());
    }
    let e = w
        .submit(Command::RemoveModule { building: school })
        .unwrap_err();
    assert!(e.contains("121 pupils") && e.contains("120 places"), "{e}");
    w.residents.truncate(w.residents.len() - 10);
    assert!(w.submit(Command::RemoveModule { building: school }).is_ok());
}

#[test]
fn management_pays_for_the_floor_and_the_journal_replays() {
    let (mut w, school, surgery, _) = services();
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: 0,
    })
    .unwrap();
    let q = w
        .works_quote(&Command::AddModule { building: school })
        .unwrap();
    assert_eq!(q.p, 112 * 300_000);
    assert_eq!(q.what, "a classroom block built");
    // The parish cannot find £336,000 from its account.
    let e = w
        .submit(Command::AddModule { building: school })
        .unwrap_err();
    assert!(e.contains("cannot afford"), "{e}");
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Creative,
        grant_p: 0,
    })
    .unwrap();
    w.submit(Command::AddModule { building: school }).unwrap();
    w.submit(Command::AddModule { building: surgery }).unwrap();
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: 0,
    })
    .unwrap();
    let off = w
        .works_quote(&Command::RemoveModule { building: school })
        .unwrap();
    assert_eq!(off.p, 112 * 300_000 / 4);
    let mut again = World::blank(w.seed);
    for j in &w.journal {
        again.run_until(j.tick);
        let _ = again.submit(j.command.clone());
    }
    again.run_until(w.tick);
    assert_eq!(again.state_hash(), w.state_hash());
}

#[test]
fn a_consulting_room_lets_a_slot_take_two_and_stays_while_both_are_booked() {
    let (mut w, _, surgery, _) = services();
    let sp = w.facility(surgery).unwrap().0;
    let slot = 5 * ec_sim_core::time::TICKS_PER_DAY + 9 * 3_600;
    let booked = |id: u32| crate::health::Request {
        id,
        who: ResidentId(id),
        raised: 0,
        state: crate::health::ReqState::Booked {
            at: sp,
            slot,
            day_off: false,
        },
        tries: 0,
        why: String::new(),
        history: vec![],
    };
    w.health.open.push(booked(900));
    assert!(w.taken(sp, slot), "one room: one appointment a slot");
    w.submit(Command::AddModule { building: surgery }).unwrap();
    assert!(!w.taken(sp, slot), "two rooms: room for another");
    w.health.open.push(booked(901));
    assert!(w.taken(sp, slot));
    let e = w
        .submit(Command::RemoveModule { building: surgery })
        .unwrap_err();
    assert!(e.contains("2 appointments are booked at once"), "{e}");
}

// ---------------------------------------------------------------- review

fn school_back(w: &World, school: BuildingId) -> (PosMm, PosMm) {
    let q = w.house_quad(school).unwrap();
    (q[3], q[2])
}

#[test]
fn a_protected_building_takes_no_modules() {
    let (mut w, school, _, _) = services();
    w.submit(Command::AddModule { building: school }).unwrap();
    w.submit(Command::ProtectBuilding {
        building: school,
        on: true,
    })
    .unwrap();
    for c in [
        Command::AddModule { building: school },
        Command::RemoveModule { building: school },
    ] {
        let e = w.submit(c).unwrap_err();
        assert!(e.contains("protected"), "{e}");
    }
}

#[test]
fn kept_land_keeps_modules_off() {
    let (mut w, school, _, _) = services();
    let (bl, br) = school_back(&w, school);
    w.submit(Command::Reserve {
        kind: crate::masterplan::ReserveKind::Kept,
        name: "School field".into(),
        area: vec![
            PosMm::new(bl.x - 5_000, bl.y - 30_000, 0),
            PosMm::new(br.x + 5_000, br.y - 30_000, 0),
            PosMm::new(br.x + 5_000, br.y - 2_000, 0),
            PosMm::new(bl.x - 5_000, bl.y - 2_000, 0),
        ],
    })
    .unwrap();
    let e = w
        .submit(Command::AddModule { building: school })
        .unwrap_err();
    assert!(e.contains("School field"), "{e}");
}

#[test]
fn a_street_behind_keeps_its_kerb_clear_of_a_module() {
    let (mut w, school, _, _) = services();
    let (bl, br) = school_back(&w, school);
    // A street 9.5 m behind: the 8 m block ends short of its middle but
    // on its carriageway.
    w.submit(Command::BuildRoad {
        a: PosMm::new(bl.x - 40_000, bl.y - 9_500, 0),
        b: PosMm::new(br.x + 40_000, br.y - 9_500, 0),
        kind: crate::geo::EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    let e = w
        .submit(Command::AddModule { building: school })
        .unwrap_err();
    assert!(e.contains("Road"), "{e}");
}

#[test]
fn a_street_widened_and_ground_shaped_keep_off_an_annexe() {
    let (mut w, school, _, _) = services();
    let (bl, br) = school_back(&w, school);
    // A street 14 m behind: clear of a block 8 m deep.
    w.submit(Command::BuildRoad {
        a: PosMm::new(bl.x - 40_000, bl.y - 14_500, 0),
        b: PosMm::new(br.x + 40_000, br.y - 14_500, 0),
        kind: crate::geo::EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    w.submit(Command::AddModule { building: school }).unwrap();
    // Widened by pavements and verges toward it: refused, naming it.
    let road = w
        .graph
        .edges
        .iter()
        .filter_map(|e| e.road)
        .max_by_key(|r| r.0)
        .unwrap();
    let mut s = w.road_section(road);
    s.verge_l = 6_000;
    s.verge_r = 6_000;
    let e = w
        .submit(Command::DesignRoad { road, section: s })
        .unwrap_err();
    assert!(e.contains("classroom block"), "{e}");
    // A plot zoned over it: no.
    assert!(w
        .ground_taken(&w.modules.list[0].footprint(), None)
        .is_some_and(|x| x.contains("classroom block")));
}

#[test]
fn a_shared_schools_own_side_keeps_its_seats() {
    let (mut w, school, _, _) = crate::modules_report::lived_services();
    let s = w.facility(school).unwrap().0;
    w.submit(Command::AddModule { building: school }).unwrap();
    // 30 places promised to another village; 110 of its own pupils: 150
    // places now, 120 without the block, 90 of them its own.
    let host = w.council_of_place(s);
    w.shared.agreements.push(crate::shared::Agreement {
        school: s,
        host,
        partner: ec_sim_economy::ledger::Account::Council(77),
        seats: 30,
        charge_p: 0,
        since: 0,
        paid_p: 0,
        owed_p: 0,
    });
    let mut one = w.residents[0].clone();
    one.school = Some(s);
    while w.residents.iter().filter(|r| r.school == Some(s)).count() < 110 {
        one.id = ResidentId(w.residents.len() as u32);
        w.residents.push(one.clone());
    }
    let e = w
        .submit(Command::RemoveModule { building: school })
        .unwrap_err();
    assert!(
        e.contains("110 pupils") && e.contains("90 of them its own"),
        "{e}"
    );
}
