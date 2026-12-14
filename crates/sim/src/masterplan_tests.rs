use super::*;
use crate::geo::EdgeKind;
use crate::villages_report::brookside_managed;
use crate::world::Command;
use ec_sim_core::time::at as at_time;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn rect(x0: i64, y0: i64, x1: i64, y1: i64) -> Vec<PosMm> {
    vec![m(x0, y0), m(x1, y0), m(x1, y1), m(x0, y1)]
}

fn road(a: (i64, i64), b: (i64, i64)) -> Command {
    Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    }
}

fn cottage(x: i64, y: i64, rot: u32) -> Command {
    Command::PlaceBuilding {
        def: "ec.cottage".into(),
        front: m(x, y),
        rot,
    }
}

fn plan(w: &mut World, group: u32, phase: u32, work: Command) -> Result<String, String> {
    w.submit(Command::PlanWork {
        group,
        phase,
        work: Box::new(work),
    })
}

fn edit(w: &mut World, e: PlanEdit) -> Result<String, String> {
    w.submit(Command::EditPlan { edit: e })
}

/// The map as built and simulated: everything but the plan and the
/// journal of commands.
fn map_hash(w: &World) -> u64 {
    w.hash_without(&["masterplan", "journal"])
}

/// Brookside with a two-phase plan: North Lane (a street up from the end
/// of Road 1 and three cottages along it) and East Row (a street east from
/// it and three cottages along that).
fn planned() -> World {
    let (mut w, _) = brookside_managed();
    plan(&mut w, 0, 1, road((280, 40), (280, 160))).expect("road");
    for y in [60, 72, 84] {
        plan(&mut w, 1, 1, cottage(273, y, 1)).expect("cottage");
    }
    plan(&mut w, 0, 2, road((280, 100), (380, 100))).expect("road");
    for x in [300, 312, 324, 360] {
        plan(&mut w, 2, 2, cottage(x, 106, 0)).expect("cottage");
    }
    edit(
        &mut w,
        PlanEdit::Name {
            group: 1,
            name: "North Lane".into(),
        },
    )
    .expect("name");
    edit(
        &mut w,
        PlanEdit::Name {
            group: 2,
            name: "East Row".into(),
        },
    )
    .expect("name");
    w
}

#[test]
fn outlines_points_and_crossings() {
    let sq = rect(0, 0, 10, 10);
    assert!(inside(&sq, m(5, 5)));
    assert!(inside(&sq, m(10, 5)), "on an edge counts");
    assert!(inside(&sq, m(0, 0)), "on a corner counts");
    assert!(!inside(&sq, m(11, 5)));
    assert!(!inside(&sq, m(-1, -1)));
    // An L shape: the notch is outside.
    let l = vec![m(0, 0), m(20, 0), m(20, 10), m(10, 10), m(10, 20), m(0, 20)];
    assert!(inside(&l, m(5, 15)));
    assert!(!inside(&l, m(15, 15)));
    assert!(outlines_meet(&sq, &rect(9, 9, 30, 30)));
    assert!(outlines_meet(&sq, &rect(10, 0, 20, 10)), "sharing a side");
    assert!(
        outlines_meet(&rect(-5, -5, 50, 50), &sq),
        "one inside the other"
    );
    assert!(outlines_meet(&sq, &rect(-5, -5, 50, 50)));
    assert!(!outlines_meet(&sq, &rect(11, 0, 20, 10)));
    assert!(
        line_meets(&[m(-5, 5), m(15, 5)], &sq),
        "a line straight through"
    );
    assert!(!line_meets(&[m(-5, 15), m(15, 15)], &sq));
}

#[test]
fn only_a_proper_outline_can_be_kept() {
    assert!(area_problem(&rect(0, 0, 10, 10)).is_none());
    assert!(area_problem(&[m(0, 0), m(10, 0)]).is_some(), "two corners");
    let bow = vec![m(0, 0), m(10, 10), m(10, 0), m(0, 10)];
    assert_eq!(
        area_problem(&bow).as_deref(),
        Some("its sides cross one another")
    );
    assert_eq!(
        area_problem(&rect(0, 0, 9, 11)).as_deref(),
        Some("it is smaller than 100 m²")
    );
    assert!(
        area_problem(&rect(0, 0, 10, 10)).is_none(),
        "100 m² exactly"
    );
    let dup = vec![m(0, 0), m(0, 0), m(10, 0), m(10, 10)];
    assert!(area_problem(&dup).is_some());
    let many: Vec<PosMm> = (0..33)
        .map(|i| {
            let a = i as f64 / 33.0 * std::f64::consts::TAU;
            PosMm::new((a.cos() * 50_000.0) as i64, (a.sin() * 50_000.0) as i64, 0)
        })
        .collect();
    assert!(area_problem(&many).is_some(), "33 corners");
    let c = corridor(m(0, 0), m(100, 0), 20_000);
    assert_eq!(c, vec![m(0, 10), m(0, -10), m(100, -10), m(100, 10)]);
    assert!(area_problem(&c).is_none());
}

#[test]
fn drawing_editing_and_previewing_the_plan_leave_the_map_as_it_was() {
    let (mut w, _) = brookside_managed();
    let before = map_hash(&w);
    let save_parts = |w: &World| {
        crate::persist::chunks(w)
            .into_iter()
            .filter(|(n, _)| *n != "masterplan" && *n != "journal")
            .collect::<Vec<_>>()
    };
    let parts = save_parts(&w);
    let mut w2 = planned();
    assert_eq!(map_hash(&w2), before, "drafting");
    w = w2.clone();
    edit(
        &mut w,
        PlanEdit::Move {
            group: 2,
            dx: 3_000,
            dy: 0,
        },
    )
    .unwrap();
    edit(
        &mut w,
        PlanEdit::Turn {
            group: 2,
            quarters: 1,
        },
    )
    .unwrap();
    edit(
        &mut w,
        PlanEdit::Copy {
            group: 1,
            dx: -400_000,
            dy: 0,
        },
    )
    .unwrap();
    edit(&mut w, PlanEdit::SetPhase { group: 3, phase: 3 }).unwrap();
    edit(&mut w, PlanEdit::Undo).unwrap();
    edit(&mut w, PlanEdit::Redo).unwrap();
    edit(&mut w, PlanEdit::Remove { group: 3 }).unwrap();
    w.submit(Command::Reserve {
        kind: ReserveKind::GreenBelt,
        name: String::new(),
        area: rect(400, 0, 600, 200),
    })
    .unwrap();
    w.submit(Command::LiftReserve { reserve: 1 }).unwrap();
    let pv = w.plan_preview(PHASES);
    assert!(!pv.items.is_empty());
    assert_eq!(map_hash(&w), before, "editing, keeping land and previewing");
    assert_eq!(save_parts(&w), parts, "every part of the save but the plan");
    // And a day later the simulation has gone the same way as without it.
    let (mut bare, _) = brookside_managed();
    let t = w.tick + 86_400;
    w.run_until(t);
    bare.run_until(t);
    assert_eq!(map_hash(&w), map_hash(&bare));
    w2.run_until(t);
    assert_eq!(map_hash(&w2), map_hash(&bare));
}

#[test]
fn a_phase_is_built_whole_and_costs_what_the_preview_said() {
    let mut w = planned();
    let pv = w.plan_preview(1);
    assert!(pv.ok, "{:?}", pv.lines(&w));
    assert_eq!(pv.items.len(), 4);
    assert_eq!(pv.homes, 3, "{:?}", pv.lines(&w));
    let total = pv.total_p();
    assert!(total > 0);
    let levy: i64 = pv.phases.iter().map(|p| p.levy_p).sum();
    assert!(levy > 0);
    assert_eq!(pv.payers.len(), 1);
    assert!(pv.affordable());
    assert!(
        pv.access.iter().all(|a| a.worst.is_some() || a.none_on_map),
        "{:?}",
        pv.access
    );
    let payer = pv.payers[0].account;
    assert_eq!(pv.payers[0].works_p, total);
    assert_eq!(pv.payers[0].levy_p, levy);
    assert_eq!(pv.payers[0].grants_p, 0);
    let has = w.balance(payer);
    assert_eq!(pv.payers[0].has_p, has);
    assert_eq!(pv.payers[0].after_p, has - total + levy);
    let (roads, buildings) = (w.roads.len(), w.buildings.len());
    let msg = w.submit(Command::BuildPhase { phase: 1 }).expect("built");
    assert!(
        msg.starts_with("Built phase 1: 1 road and 3 buildings"),
        "{msg}"
    );
    assert_eq!(w.roads.len(), roads + 1);
    assert_eq!(w.buildings.len(), buildings + 3);
    assert_eq!(
        has - w.balance(payer),
        total - levy,
        "works paid, levy taken"
    );
    assert!(w.phase_drafts(1).is_empty());
    assert!(w.masterplan.draft.items[..4]
        .iter()
        .all(|i| i.built == Some(w.tick)));
    assert!(w.masterplan.undo.is_empty(), "built works cannot be undone");
    assert_eq!(
        w.submit(Command::BuildPhase { phase: 1 }).unwrap_err(),
        "phase 1 has nothing left to build"
    );
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn a_phase_with_one_draft_that_cannot_be_built_builds_nothing() {
    let mut w = planned();
    // Someone builds where the second cottage of North Lane was to go
    // (after the street is there).
    w.submit(road((280, 40), (280, 160)))
        .expect("street by hand");
    plan(&mut w, 1, 1, cottage(273, 96, 1)).unwrap();
    w.submit(cottage(273, 72, 1)).expect("cottage by hand");
    let before = w.save_string();
    let hash = map_hash(&w);
    let e = w.submit(Command::BuildPhase { phase: 1 }).unwrap_err();
    assert!(e.starts_with("phase 1 not built: street 120 m"), "{e}");
    // The street drawn on the plan now overlaps the one built by hand;
    // move it off and try again: now the cottage is in the way.
    edit(&mut w, PlanEdit::RemoveItem { item: 1 }).unwrap();
    let e = w.submit(Command::BuildPhase { phase: 1 }).unwrap_err();
    assert!(
        e.starts_with("phase 1 not built: Cottage at (273, 72) (draft 3) could not be"),
        "{e}"
    );
    assert_eq!(map_hash(&w), hash, "nothing built, nothing paid");
    assert_ne!(
        w.save_string(),
        before,
        "only the plan and journal moved on"
    );
    let pv = w.plan_preview(1);
    assert!(!pv.ok);
    assert_eq!(pv.items.iter().filter(|i| !i.ok).count(), 1, "{pv:?}");
    // Take it off and the rest go up.
    edit(&mut w, PlanEdit::RemoveItem { item: 3 }).unwrap();
    w.submit(Command::BuildPhase { phase: 1 }).expect("now");
}

#[test]
fn phases_are_built_in_order() {
    let mut w = planned();
    assert_eq!(
        w.submit(Command::BuildPhase { phase: 2 }).unwrap_err(),
        "phase 1 is not built yet: phases are built in order"
    );
    // The preview of phase 2 builds phase 1 first.
    let pv = w.plan_preview(2);
    assert_eq!(pv.phases.len(), 2);
    assert!(pv.ok, "{:?}", pv.lines(&w));
    assert_eq!(pv.homes, 7);
}

/// The council's money set to `p` (pence).
fn council_has(w: &mut World, p: i64) {
    let has = w.balance(Account::Parish);
    if has > p {
        w.move_money(Account::Parish, Account::External, has - p, "test", None);
    } else {
        w.move_money(Account::External, Account::Parish, p - has, "test", None);
    }
    assert_eq!(w.balance(Account::Parish), p);
}

#[test]
fn the_preview_counts_levies_as_they_come_in_and_says_when_a_council_cannot_pay() {
    let mut w = planned();
    let pv = w.plan_preview(2);
    let price = |pv: &PlanPreview, phase: u32| {
        pv.items
            .iter()
            .find(|i| i.phase == phase && i.label.contains("street"))
            .map(|i| i.price_p)
            .unwrap()
    };
    let (r1, r2) = (price(&pv, 1), price(&pv, 2));
    let levy1 = pv.phases[0].levy_p;
    assert!(r1 > 0 && r2 > 0 && levy1 > 0, "{:?}", pv.lines(&w));
    let one_levy = levy1 / 3;
    // Enough for the first street and, with the first houses' levies, the
    // second; not enough for both streets from what it has now.
    let money = r1 + r2 - one_levy;
    council_has(&mut w, money);
    let pv = w.plan_preview(2);
    assert!(pv.ok && pv.affordable(), "{:?}", pv.lines(&w));
    let p = &pv.payers[0];
    assert_eq!((p.has_p, p.works_p), (money, r1 + r2));
    assert_eq!(p.after_p, money - r1 - r2 + p.levy_p);
    let lines = pv.lines(&w).join("\n");
    assert!(lines.contains("The parish pays "), "{lines}");
    assert!(lines.contains(" in levies: "), "{lines}");
    // And so it is: both phases build.
    let mut b = w.clone();
    b.submit(Command::BuildPhase { phase: 1 }).expect("phase 1");
    b.submit(Command::BuildPhase { phase: 2 }).expect("phase 2");
    assert_eq!(b.balance(Account::Parish), p.after_p);

    // A penny short of the first street: the preview says so, and building
    // it is refused the same way, leaving the map as it was.
    council_has(&mut w, r1 - 1);
    let pv = w.plan_preview(1);
    assert!(!pv.ok && !pv.affordable());
    let short: Vec<&ItemPreview> = pv.items.iter().filter(|i| i.short).collect();
    assert_eq!(short.len(), 1, "{:?}", pv.lines(&w));
    let why = short[0].reason.clone().unwrap();
    assert!(why.contains("cannot afford it"), "{why}");
    let lines = pv.lines(&w).join("\n");
    assert!(
        lines.contains(&format!("Cannot build {}", short[0].label)),
        "{lines}"
    );
    let before = map_hash(&w);
    let e = w.submit(Command::BuildPhase { phase: 1 }).unwrap_err();
    assert!(e.contains(&why), "{e}");
    assert_eq!(map_hash(&w), before);
    // Refused only for money: a house that could not stand is not short.
    assert!(pv
        .items
        .iter()
        .filter(|i| !i.ok)
        .all(|i| i.short || !i.reason.as_ref().unwrap().contains("afford")));
}

#[test]
fn a_phase_set_for_a_day_waits_until_it_can_be_built() {
    let mut w = planned();
    let day = ec_sim_core::time::day_of(w.tick);
    w.submit(Command::SchedulePhase {
        phase: 2,
        day: day + 1,
    })
    .unwrap();
    w.run_until(at_time(day + 1, 12, 0));
    let s = &w.masterplan.schedules[0];
    assert_eq!(
        s.waiting,
        "phase 1 is not built yet: phases are built in order"
    );
    let waits = |w: &World| {
        w.masterplan
            .log
            .iter()
            .filter(|l| l.contains("waits"))
            .count()
    };
    assert_eq!(waits(&w), 1);
    w.run_until(at_time(day + 2, 12, 0));
    assert_eq!(waits(&w), 1, "said once, not every day");
    w.submit(Command::BuildPhase { phase: 1 }).unwrap();
    let roads = w.roads.len();
    w.run_until(at_time(day + 3, 6, 29));
    assert_eq!(w.roads.len(), roads);
    w.run_until(at_time(day + 3, 6, 31));
    assert_eq!(w.roads.len(), roads + 1, "{:?}", w.masterplan.log);
    assert!(w.masterplan.schedules.is_empty());
    assert!(!w.masterplan.ticking);
    assert!(w
        .masterplan
        .log
        .last()
        .unwrap()
        .contains("Built phase 2 as planned: 1 road and 4 buildings"));
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn green_belt_keeps_new_buildings_out_but_not_roads_or_farms() {
    let mut w = planned();
    let standing = w.buildings.len();
    w.submit(road((280, 40), (280, 160))).unwrap();
    let msg = w
        .submit(Command::Reserve {
            kind: ReserveKind::GreenBelt,
            name: "Brook Fields".into(),
            area: rect(240, 50, 330, 300),
        })
        .unwrap();
    assert!(msg.starts_with("Kept Brook Fields as green belt"), "{msg}");
    let e = w.submit(cottage(273, 60, 1)).unwrap_err();
    assert!(e.contains("Brook Fields, a green belt"), "{e}");
    assert_eq!(w.buildings.len(), standing);
    // The plan cannot build there either: phase 1's cottages wait.
    edit(&mut w, PlanEdit::RemoveItem { item: 1 }).unwrap();
    let e = w.submit(Command::BuildPhase { phase: 1 }).unwrap_err();
    assert!(e.contains("a green belt"), "{e}");
    // A road across it, and a farmyard in it, are fine.
    w.submit(road((280, 160), (280, 220))).expect("road");
    w.submit(Command::PlaceBuilding {
        def: "ec.farmyard".into(),
        front: m(295, 190),
        rot: 3,
    })
    .expect("farmyard");
    // Lifted, the cottage can go up.
    w.submit(Command::LiftReserve { reserve: 1 }).unwrap();
    w.submit(cottage(273, 60, 1)).expect("after lifting");
    assert!(!w.masterplan.draft.reserves[0].live());
}

#[test]
fn kept_land_is_for_the_plan_s_own_works() {
    let mut w = planned();
    w.submit(Command::Reserve {
        kind: ReserveKind::Kept,
        name: String::new(),
        area: rect(250, 50, 279, 100),
    })
    .unwrap();
    assert_eq!(w.masterplan.draft.reserves[0].name, "Kept land 1");
    w.submit(road((280, 40), (280, 160))).unwrap();
    let e = w.submit(cottage(273, 60, 1)).unwrap_err();
    assert!(e.contains("Kept land 1 is land kept free"), "{e}");
    edit(&mut w, PlanEdit::RemoveItem { item: 1 }).unwrap();
    w.submit(Command::BuildPhase { phase: 1 })
        .expect("the plan's own cottages go up on it");
    // Drafts inside land kept are flagged in a preview only when they
    // cannot be built.
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn zones_leave_plots_on_kept_land_and_in_conservation_areas_alone() {
    let (mut w, _) = brookside_managed();
    w.submit(road((280, 40), (280, 200))).unwrap();
    w.submit(Command::Reserve {
        kind: ReserveKind::Conservation,
        name: "Old Lane".into(),
        area: rect(230, 40, 279, 90),
    })
    .unwrap();
    w.submit(Command::Reserve {
        kind: ReserveKind::GreenBelt,
        name: "Top Fields".into(),
        area: rect(230, 150, 279, 260),
    })
    .unwrap();
    let side = w.frontage_side(m(276, 45), m(276, 195)).unwrap();
    let msg = w
        .submit(Command::ZoneFrontage {
            a: m(276, 45),
            b: m(276, 195),
            left: side,
            kind: crate::zoning::ZoneKind::Detached,
        })
        .unwrap();
    assert!(msg.contains("on kept land held"), "{msg}");
    let z = w.zoning.zones.len() - 1;
    let n = w.zoning.zones[z].plots.len();
    let held: Vec<usize> = (0..n).filter(|p| w.plot_held(z, *p).is_some()).collect();
    let auto_held: Vec<usize> = (0..n).filter(|p| w.plot_held_auto(z, *p)).collect();
    assert!(!held.is_empty());
    assert!(auto_held.len() > held.len(), "conservation plots too");
    assert!(held.iter().all(|p| auto_held.contains(p)));
    // By hand: a conservation plot builds; a green belt plot does not.
    let cons = *auto_held.iter().find(|p| !held.contains(p)).unwrap();
    w.submit(Command::DevelopPlot {
        zone: z as u32,
        plot: cons as u32,
    })
    .expect("the player builds in a conservation area");
    let e = w
        .submit(Command::DevelopPlot {
            zone: z as u32,
            plot: held[0] as u32,
        })
        .unwrap_err();
    assert!(e.contains("Top Fields, a green belt"), "{e}");
    // Building the whole zone builds the rest and leaves the held plots.
    let msg = w.submit(Command::DevelopZone { zone: z as u32 }).unwrap();
    assert!(msg.contains("not built"), "{msg}");
    for p in &held {
        assert!(w.zoning.zones[z].plots[*p].free());
    }
}

#[test]
fn groups_move_turn_and_copy_as_one_and_undo_puts_them_back() {
    let mut w = planned();
    let start = w.masterplan.draft.clone();
    edit(
        &mut w,
        PlanEdit::Move {
            group: 2,
            dx: 5_000,
            dy: -2_000,
        },
    )
    .unwrap();
    let moved_pts: Vec<PosMm> = w.masterplan.draft.items[4..]
        .iter()
        .flat_map(|i| points(&i.work))
        .collect();
    let start_pts: Vec<PosMm> = start.items[4..]
        .iter()
        .flat_map(|i| points(&i.work))
        .collect();
    for (a, b) in moved_pts.iter().zip(&start_pts) {
        assert_eq!((a.x - b.x, a.y - b.y), (5_000, -2_000));
    }
    assert_eq!(
        w.masterplan.draft.items[..4],
        start.items[..4],
        "group 1 untouched"
    );
    for _ in 0..4 {
        edit(
            &mut w,
            PlanEdit::Turn {
                group: 2,
                quarters: 1,
            },
        )
        .unwrap();
    }
    let after_move = {
        let mut x = w.clone();
        for _ in 0..4 {
            edit(&mut x, PlanEdit::Undo).unwrap();
        }
        x.masterplan.draft
    };
    assert_eq!(
        w.masterplan.draft, after_move,
        "four quarter turns: as it was"
    );
    // A half turn: each cottage faces the other way.
    edit(
        &mut w,
        PlanEdit::Turn {
            group: 2,
            quarters: 2,
        },
    )
    .unwrap();
    assert!(w.masterplan.draft.items[5..]
        .iter()
        .all(|i| matches!(i.work, Command::PlaceBuilding { rot: 2, .. })));
    edit(
        &mut w,
        PlanEdit::Copy {
            group: 1,
            dx: 0,
            dy: 200_000,
        },
    )
    .unwrap();
    let copy = w.masterplan.draft.groups.last().unwrap().clone();
    assert_eq!(copy.name, "North Lane copy");
    let n = w
        .masterplan
        .draft
        .items
        .iter()
        .filter(|i| i.group == copy.id)
        .count();
    assert_eq!(n, 4);
    edit(
        &mut w,
        PlanEdit::Copy {
            group: 1,
            dx: 0,
            dy: 400_000,
        },
    )
    .unwrap();
    assert_eq!(
        w.masterplan.draft.groups.last().unwrap().name,
        "North Lane copy 2"
    );
    for _ in 0..5 {
        edit(
            &mut w,
            PlanEdit::Move {
                group: 1,
                dx: 1_000,
                dy: 0,
            },
        )
        .unwrap();
    }
    for _ in 0..HISTORY + 5 {
        let _ = edit(&mut w, PlanEdit::Undo);
    }
    assert!(w.masterplan.undo.is_empty());
    assert_eq!(w.masterplan.redo.len(), HISTORY);
    assert_ne!(
        w.masterplan.draft, start,
        "only the last 20 edits come back"
    );
    assert_eq!(
        edit(&mut w, PlanEdit::Undo).unwrap_err(),
        "nothing to undo on the plan"
    );
    edit(&mut w, PlanEdit::Redo).unwrap();
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn names_and_wrong_numbers_are_refused() {
    let mut w = planned();
    assert_eq!(
        plan(&mut w, 0, 10, road((0, 0), (10, 0))).unwrap_err(),
        "phases are numbered 1 to 9"
    );
    assert_eq!(
        plan(&mut w, 9, 1, road((0, 0), (10, 0))).unwrap_err(),
        "the plan has no group 9"
    );
    assert!(plan(&mut w, 0, 1, Command::SetHarm { on: true }).is_err());
    assert!(plan(&mut w, 0, 1, cottage(0, 0, 5)).is_err(), "turn 5");
    assert!(plan(
        &mut w,
        0,
        1,
        Command::PlaceBuilding {
            def: "ec.palace".into(),
            front: m(0, 0),
            rot: 0
        }
    )
    .is_err());
    assert_eq!(
        edit(
            &mut w,
            PlanEdit::Name {
                group: 2,
                name: "north lane".into()
            }
        )
        .unwrap_err(),
        "another group is called north lane"
    );
    w.submit(Command::Reserve {
        kind: ReserveKind::GreenBelt,
        name: "Green Gap".into(),
        area: rect(400, 0, 600, 200),
    })
    .unwrap();
    assert!(w
        .submit(Command::Reserve {
            kind: ReserveKind::Kept,
            name: "GREEN GAP".into(),
            area: rect(700, 0, 800, 200),
        })
        .is_err());
    assert!(w.submit(Command::LiftReserve { reserve: 7 }).is_err());
    assert!(
        w.submit(Command::SchedulePhase { phase: 5, day: 99 })
            .is_err(),
        "nothing in phase 5"
    );
    let day = ec_sim_core::time::day_of(w.tick);
    assert!(w
        .submit(Command::SchedulePhase {
            phase: 1,
            day: day - 1
        })
        .is_err());
    assert!(w
        .submit(Command::SchedulePhase { phase: 1, day: 0 })
        .is_err());
}

#[test]
fn the_plan_comes_back_from_a_save_and_carries_on() {
    let mut w = planned();
    w.submit(Command::Reserve {
        kind: ReserveKind::Conservation,
        name: "Church End".into(),
        area: rect(-100, 0, 0, 60),
    })
    .unwrap();
    let day = ec_sim_core::time::day_of(w.tick);
    w.submit(Command::SchedulePhase {
        phase: 1,
        day: day + 1,
    })
    .unwrap();
    edit(
        &mut w,
        PlanEdit::Move {
            group: 2,
            dx: 1_000,
            dy: 0,
        },
    )
    .unwrap();
    let s = w.save_string();
    let mut back = World::load_string(&s).expect("loads");
    assert_eq!(back.masterplan, w.masterplan);
    assert_eq!(back.save_string(), s);
    let t = at_time(day + 2, 0, 0);
    w.run_until(t);
    back.run_until(t);
    assert_eq!(back.state_hash(), w.state_hash());
    assert!(w.phase_drafts(1).is_empty(), "{:?}", w.masterplan.log);
    // A save from before the plan has no plan part.
    let (bare, _) = brookside_managed();
    assert!(!bare.save_string().contains("\nmasterplan "));
}

/// A street north of Brookside's lane, zoned for detached houses on its
/// west side and left to build itself; the zone.
fn zoned_lane(w: &mut World) -> usize {
    w.submit(road((280, 40), (280, 200))).unwrap();
    let side = w.frontage_side(m(276, 45), m(276, 195)).unwrap();
    w.submit(Command::ZoneFrontage {
        a: m(276, 45),
        b: m(276, 195),
        left: side,
        kind: crate::zoning::ZoneKind::Detached,
    })
    .unwrap();
    let z = w.zoning.zones.len() - 1;
    w.submit(Command::SetZoneAuto {
        zone: z as u32,
        on: true,
    })
    .unwrap();
    z
}

#[test]
fn zones_held_by_kept_land_build_again_once_it_is_lifted_or_undone() {
    let (mut w, _) = brookside_managed();
    let z = zoned_lane(&mut w);
    let n = w.zoning.zones[z].plots.len();
    let keep = |w: &mut World| {
        w.submit(Command::Reserve {
            kind: ReserveKind::GreenBelt,
            name: String::new(),
            area: rect(200, 30, 279, 260),
        })
        .unwrap();
        w.masterplan.draft.next_reserve
    };
    let id = keep(&mut w);
    assert!((0..n).all(|p| !w.zoning.zones[z].plots[p].free() || w.plot_held_auto(z, p)));
    let day = ec_sim_core::time::day_of(w.tick);
    w.run_until(at_time(day + 1, 8, 0));
    assert!(
        !w.zoning.ticking,
        "nothing open: the daily zone check stops"
    );
    w.submit(Command::LiftReserve { reserve: id }).unwrap();
    assert!(w.zoning.ticking, "lifting the land starts it again");
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );

    // Kept again, stopped again, then the keeping undone.
    keep(&mut w);
    w.run_until(at_time(day + 2, 8, 0));
    assert!(!w.zoning.ticking);
    w.submit(Command::EditPlan {
        edit: PlanEdit::Undo,
    })
    .unwrap();
    assert!(
        w.masterplan
            .draft
            .reserves
            .iter()
            .filter(|r| r.live())
            .count()
            == 0
    );
    assert!(w.zoning.ticking, "undoing the land starts it again");
}

#[test]
fn a_phase_set_for_a_day_with_nothing_left_to_build_is_no_longer_set() {
    let mut w = planned();
    w.submit(Command::BuildPhase { phase: 1 }).unwrap();
    let day = ec_sim_core::time::day_of(w.tick);
    w.submit(Command::SchedulePhase {
        phase: 2,
        day: day + 1,
    })
    .unwrap();
    // Phase 2's only group taken off the plan after it was set.
    w.submit(Command::EditPlan {
        edit: PlanEdit::Remove { group: 2 },
    })
    .unwrap();
    w.run_until(at_time(day + 1, 12, 0));
    assert!(
        w.masterplan.schedules.is_empty(),
        "{:?}",
        w.masterplan.schedules
    );
    assert!(!w.masterplan.ticking);
    let last = w.masterplan.log.last().unwrap();
    assert!(
        last.contains("phase 2 has nothing left to build: no longer set"),
        "{last}"
    );
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn frontage_the_plan_zones_on_its_own_kept_land_can_be_built() {
    let (mut w, _) = brookside_managed();
    w.submit(Command::Reserve {
        kind: ReserveKind::Kept,
        name: "North Lane site".into(),
        area: rect(200, 30, 279, 260),
    })
    .unwrap();
    plan(&mut w, 0, 1, road((280, 40), (280, 200))).unwrap();
    let side = w.plan_frontage_side(m(276, 45), m(276, 195)).unwrap();
    plan(
        &mut w,
        1,
        1,
        Command::ZoneFrontage {
            a: m(276, 45),
            b: m(276, 195),
            left: side,
            kind: crate::zoning::ZoneKind::Detached,
        },
    )
    .unwrap();
    let msg = w.submit(Command::BuildPhase { phase: 1 }).unwrap();
    assert!(!msg.contains("held"), "{msg}");
    let z = w.zoning.zones.len() - 1;
    let n = w.zoning.zones[z].plots.len();
    assert!(n > 3);
    // The plan's own zone: its plots are the plan's works.
    assert!((0..n).all(|p| w.plot_held(z, p).is_none() && !w.plot_held_auto(z, p)));
    w.submit(Command::DevelopPlot {
        zone: z as u32,
        plot: 0,
    })
    .expect("the plan's own zone builds on its kept land");
    // Frontage zoned by hand on the same land is still held.
    w.submit(road((240, 40), (240, 200))).unwrap();
    let side = w.frontage_side(m(236, 45), m(236, 195)).unwrap();
    w.submit(Command::ZoneFrontage {
        a: m(236, 45),
        b: m(236, 195),
        left: side,
        kind: crate::zoning::ZoneKind::Detached,
    })
    .unwrap();
    let z2 = w.zoning.zones.len() - 1;
    assert!(w.plot_held(z2, 0).is_some());
    // And it comes back from a save.
    let back = World::load_string(&w.save_string()).unwrap();
    assert_eq!(back.masterplan, w.masterplan);
    assert!(back.plot_held(z, 1).is_none());
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn zoning_beside_a_draft_street_picks_the_side_clicked() {
    let (mut w, _) = brookside_managed();
    // A street drawn east to west on the plan, north of the lane.
    plan(&mut w, 0, 1, road((400, 120), (300, 120))).unwrap();
    let mut built = w.clone();
    built.submit(road((400, 120), (300, 120))).unwrap();
    for (at, toward) in [
        (m(390, 116), m(310, 116)),
        (m(390, 124), m(310, 124)),
        (m(310, 116), m(390, 116)),
        (m(310, 124), m(390, 124)),
    ] {
        assert_eq!(
            w.plan_frontage_side(at, toward),
            built.frontage_side(at, toward),
            "{at:?} -> {toward:?}"
        );
    }
    // South and north of it are different sides.
    assert_ne!(
        w.plan_frontage_side(m(390, 116), m(310, 116)),
        w.plan_frontage_side(m(390, 124), m(310, 124))
    );
    // Away from any draft, the map's own streets as before.
    assert_eq!(
        w.plan_frontage_side(m(150, -4), m(100, -4)),
        w.frontage_side(m(150, -4), m(100, -4))
    );
}
