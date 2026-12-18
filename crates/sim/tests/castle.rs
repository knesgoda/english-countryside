//! Section 58: a keep built from pieces, and the map's ruined castle
//! restored (T-03).

use ec_sim::castle::{Job, Kind, Plan, Spec, Work, STARTER_NAME};
use ec_sim::castle_report::{hamlet, plan, ruin_world, run, RUIN_AT};
use ec_sim::geo::EdgeKind;
use ec_sim::playtest::Preset;
use ec_sim::world::{Command, World};
use ec_sim_core::PosMm;

fn mm(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn job(piece: u32, work: Work) -> Job {
    Job { piece, work }
}

fn unchanged_after(w: &World, c: Command) -> (Result<String, String>, bool) {
    let mut t = w.clone();
    let r = t.submit(c);
    t.journal.clear();
    let mut u = w.clone();
    u.journal.clear();
    (r, t.save_string() == u.save_string())
}

#[test]
fn the_report_passes() {
    let r = run();
    for c in &r.checks {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
    assert!(r.all_pass());
}

#[test]
fn a_footpath_may_go_in_by_the_gatehouse_but_not_through_a_wall() {
    let mut w = ruin_world(Preset::Management);
    let gate = w.submit(Command::BuildRoad {
        a: mm(240, 0),
        b: mm(240, 40),
        kind: EdgeKind::Footpath,
        bend: None,
        raised: false,
    });
    assert!(gate.is_ok(), "{gate:?}");
    let (wall, same) = unchanged_after(
        &w,
        Command::BuildRoad {
            a: mm(290, 50),
            b: mm(250, 50),
            kind: EdgeKind::Footpath,
            bend: None,
            raised: false,
        },
    );
    let why = wall.expect_err("through the east wall");
    assert!(
        why.contains("would run through the east curtain wall of Ashendell Castle"),
        "{why}"
    );
    assert!(same);
}

#[test]
fn nothing_may_be_built_on_a_piece_and_a_ruin_may_not_be_put_on_a_road() {
    let w = ruin_world(Preset::Creative);
    let (r, same) = unchanged_after(
        &w,
        Command::PlaceBuildingAt {
            def: "ec.cottage".into(),
            front: mm(265, 73),
            face_x: 0,
            face_y: 1,
        },
    );
    let why = r.expect_err("on the north-east tower");
    assert!(why.contains("of Ashendell Castle"), "{why}");
    assert!(same);
    // Across the hamlet's road.
    let h = hamlet(Preset::Creative);
    let (r, same) = unchanged_after(&h, Command::FoundRuin { at: mm(240, 10) });
    let why = r.expect_err("on the road");
    assert!(
        why.contains("would sit on") || why.contains("would stand on"),
        "{why}"
    );
    assert!(same);
}

#[test]
fn the_ruin_goes_on_the_map_once() {
    let w = ruin_world(Preset::Management);
    let (r, same) = unchanged_after(&w, Command::FoundRuin { at: mm(240, -150) });
    assert_eq!(r, Err("the map already has its castle".to_string()));
    assert!(same);
}

#[test]
fn battlements_need_the_piece_under_them_at_full_height() {
    let w = ruin_world(Preset::Creative);
    // Battlements on the south wall (piece 13), the wall left as it is.
    let p = Plan {
        castle: 0,
        jobs: vec![job(13, Work::Restore)],
        instant: false,
    };
    let pv = w.restoration_preview(&p);
    assert_eq!(
        pv.refusal.as_deref(),
        Some("Battlements on the south curtain wall need the south curtain wall under them at full height: restore the south curtain wall too")
    );
    // With the wall restored too, they may be.
    let p = Plan {
        castle: 0,
        jobs: vec![job(13, Work::Restore), job(5, Work::Restore)],
        instant: false,
    };
    assert!(w.restoration_preview(&p).refusal.is_none());
    // New battlements on a ruined tower are refused, saying how it stands.
    let (r, same) = unchanged_after(
        &w,
        Command::AddCastlePiece {
            castle: 0,
            piece: Spec::battlements(3, 1_800),
        },
    );
    assert_eq!(
        r,
        Err("battlements need the north-east tower under them at full height: it stands 10.5 m of 14 m".to_string())
    );
    assert!(same);
    // On the roofless but whole south-west tower they are new work.
    let mut x = w.clone();
    let m = x
        .submit(Command::AddCastlePiece {
            castle: 0,
            piece: Spec::battlements(1, 1_800),
        })
        .expect("on the south-west tower");
    assert!(
        m.starts_with("added battlements on the south-west tower to Ashendell Castle"),
        "{m}"
    );
    assert!(x
        .castle_history(0)
        .last()
        .is_some_and(|h| h.ends_with("battlements on the south-west tower added (new work)")));
}

#[test]
fn work_already_done_is_refused_and_work_on_nothing_too() {
    let mut w = ruin_world(Preset::Creative);
    let p = Plan {
        castle: 0,
        jobs: vec![job(9, Work::Consolidate)],
        instant: true,
    };
    w.submit(Command::RestoreCastle { plan: p.clone() })
        .expect("made safe at once");
    assert!(!w.castles.list[0].pieces[9].unsafe_);
    let (r, same) = unchanged_after(&w, Command::RestoreCastle { plan: p });
    assert_eq!(r, Err("the gatehouse is already made safe".to_string()));
    assert!(same);
    let (r, _) = unchanged_after(
        &w,
        Command::RestoreCastle {
            plan: Plan {
                castle: 0,
                jobs: vec![job(11, Work::Consolidate)],
                instant: false,
            },
        },
    );
    assert_eq!(
        r,
        Err("nothing of battlements on the keep stands to work on".to_string())
    );
    let (r, _) = unchanged_after(
        &w,
        Command::RestoreCastle {
            plan: Plan {
                castle: 0,
                jobs: vec![job(1, Work::Leave)],
                instant: false,
            },
        },
    );
    assert_eq!(
        r,
        Err("the plan does nothing: choose work for at least one piece".to_string())
    );
    let (r, _) = unchanged_after(
        &w,
        Command::RestoreCastle {
            plan: Plan {
                castle: 0,
                jobs: vec![job(1, Work::Consolidate), job(1, Work::Repair)],
                instant: false,
            },
        },
    );
    assert_eq!(
        r,
        Err("the south-west tower is in the plan twice".to_string())
    );
}

#[test]
fn the_preview_warns_of_what_is_left_unsafe_and_of_new_work() {
    let w = ruin_world(Preset::Creative);
    // Restore the hall (footings) and leave the rest.
    let p = Plan {
        castle: 0,
        jobs: vec![job(10, Work::Restore)],
        instant: false,
    };
    let pv = w.restoration_preview(&p);
    assert!(pv.refusal.is_none(), "{:?}", pv.refusal);
    let all = pv.lines.join("\n");
    assert!(
        all.contains("Note: The hall is mostly new work: 91% of its height will be new stone"),
        "{all}"
    );
    assert!(
        all.contains("Note: The gatehouse is the only way in and stays unsafe"),
        "{all}"
    );
    assert!(
        all.contains("Note: The east curtain wall stays unsafe and fenced off"),
        "{all}"
    );
    assert!(all.contains("Roofed again: the hall"), "{all}");
}

#[test]
fn works_under_way_refuse_a_second_plan_and_more_pieces() {
    let mut w = ruin_world(Preset::Management);
    let p = plan(&w);
    w.submit(Command::RestoreCastle { plan: p.clone() })
        .expect("begin");
    let (r, same) = unchanged_after(&w, Command::RestoreCastle { plan: p });
    assert_eq!(
        r,
        Err("Ashendell Castle already has works under way (making safe)".to_string())
    );
    assert!(same);
    let (r, _) = unchanged_after(
        &w,
        Command::AddCastlePiece {
            castle: 0,
            piece: Spec::battlements(1, 1_800),
        },
    );
    assert_eq!(r, Err("Ashendell Castle has works under way".to_string()));
}

#[test]
fn a_castle_is_saved_and_loaded_whole_and_a_damaged_part_is_refused() {
    let mut w = ruin_world(Preset::Management);
    w.submit(Command::RestoreCastle { plan: plan(&w) })
        .expect("begin");
    let s = w.save_string();
    let back = World::load_string(&s).expect("loads");
    assert_eq!(back.castles, w.castles);
    assert_eq!(back.state_hash(), w.state_hash());
    // A castle whose works are at a phase there is not.
    let mut bad = w.clone();
    bad.castles.list[0].works.as_mut().expect("works").phase = 7;
    let err = World::load_string(&bad.save_string()).expect_err("refused");
    assert!(
        format!("{err:?}").contains("castle 0's works are at phase 7"),
        "{err:?}"
    );
}

#[test]
fn the_ruin_stands_where_it_was_put_and_its_way_in_faces_the_road() {
    let w = ruin_world(Preset::Management);
    let c = &w.castles.list[0];
    assert_eq!(c.name, STARTER_NAME);
    let gate = &c.pieces[c.entrance().expect("a way in")];
    assert_eq!(gate.spec.kind, Kind::Gatehouse);
    assert_eq!(gate.spec.a, PosMm::new(RUIN_AT.x, RUIN_AT.y - 26_000, 0));
    assert!(w.check_invariants().is_empty());
}

fn mote_tower(at: PosMm) -> Command {
    Command::BuildCastle {
        design: ec_sim::castle::Design {
            name: "Mote Tower".into(),
            pieces: vec![Spec::new(Kind::Tower, at, at, 8_000, 10_000)],
        },
    }
}

/// Review: fields and flood walls could be laid over a castle's pieces,
/// though nothing else may be built on them.
#[test]
fn no_field_or_flood_wall_goes_over_a_castle() {
    use ec_sim::defences::DefenceKind;
    use ec_sim::defences_report::wall_line;
    // A tower on the line the flood wall takes at its northern tie.
    let mut l = ec_sim::t09e::lane_world();
    l.w.submit(mote_tower(mm(109, 90))).expect("the tower");
    let (r, same) = unchanged_after(
        &l.w,
        Command::BuildFloodDefence {
            kind: DefenceKind::Wall,
            points: wall_line(true),
            crest_mm: 600,
        },
    );
    assert_eq!(
        r,
        Err("would run through the tower of Mote Tower".to_string())
    );
    assert!(same);
    // A tower where the farm's Top Field would go.
    let p = ec_sim::brookside::village();
    let mut w = p.w;
    w.run_until(ec_sim_core::time::at(p.day, 0, 0));
    w.submit(Command::SetWeather { on: true }).expect("weather");
    w.submit(Command::PlaceBuilding {
        def: "ec.farmyard".into(),
        front: mm(-60, -84),
        rot: 2,
    })
    .expect("farmyard");
    let farm = w
        .places
        .iter()
        .rev()
        .find(|p| p.kind == ec_sim::model::PlaceKind::Farm)
        .expect("farm")
        .id;
    w.submit(Command::BuildRoad {
        a: mm(-170, -110),
        b: mm(-170, -200),
        kind: EdgeKind::Footpath,
        bend: None,
        raised: false,
    })
    .expect("a footpath to the tower");
    w.submit(mote_tower(mm(-150, -150))).expect("the tower");
    let corners: Vec<PosMm> = ec_sim::t09c::TOP_FIELD
        .iter()
        .map(|c| mm(c.0, c.1))
        .collect();
    let (r, same) = unchanged_after(
        &w,
        Command::AddField {
            name: "Top Field".into(),
            corners,
            farm,
        },
    );
    assert_eq!(r, Err("it covers the tower of Mote Tower".to_string()));
    assert!(same);
}

/// Review: a save whose battlements stand on a piece the castle has not
/// loaded, then failed when the castle was looked at.
#[test]
fn battlements_on_a_piece_that_is_not_there_are_refused_on_load() {
    let w = ruin_world(Preset::Management);
    let mut bad = w.clone();
    bad.castles.list[0].pieces[11].spec.on = Some(99);
    let err = World::load_string(&bad.save_string()).expect_err("refused");
    assert!(
        format!("{err:?}").contains("castle 0's battlements on the keep stand on no piece it has"),
        "{err:?}"
    );
    // Nor on other battlements.
    let mut bad = w.clone();
    bad.castles.list[0].pieces[11].spec.on = Some(12);
    let err = World::load_string(&bad.save_string()).expect_err("refused");
    assert!(
        format!("{err:?}").contains("stand on no piece it has"),
        "{err:?}"
    );
}

/// Review: battlements on battlements were refused as if those had a
/// pitched roof.
#[test]
fn battlements_on_battlements_are_refused_for_what_they_are() {
    let w = ruin_world(Preset::Management);
    let (r, _) = unchanged_after(
        &w,
        Command::AddCastlePiece {
            castle: 0,
            piece: Spec::battlements(11, 1_800),
        },
    );
    let why = r.expect_err("refused");
    assert!(
        why.contains("battlements cannot stand on battlements"),
        "{why}"
    );
    assert!(!why.contains("pitched roof"), "{why}");
}

/// Review: the stone for battlements was half what they need. Restoring the
/// keep's lost battlements: its 60 m round, merlons 0.6 m thick over half
/// their run, 1.8 m high: 32.4 m³, about 73 t at 2.3 t a m³.
#[test]
fn battlements_need_their_full_run_of_stone() {
    let w = ruin_world(Preset::Management);
    let c = &w.castles.list[0];
    assert_eq!(c.pieces[11].spec.name, "battlements on the keep");
    let e = ec_sim::castle::estimate(c, 11, Work::Restore);
    assert_eq!(e.stone_t, 73, "{e:?}");
}

#[test]
fn castle_works_follow_the_building_speed_at_the_same_price() {
    use ec_sim::build_speed::BuildSpeed;
    let real = ruin_world(Preset::Management);
    let p = plan(&real);
    let pv_real = real.restoration_preview(&p);
    let mut fast = real.clone();
    fast.submit(Command::SetBuildSpeed {
        speed: BuildSpeed::Accelerated,
    })
    .expect("speed");
    let pv_fast = fast.restoration_preview(&p);
    assert_eq!(pv_fast.costs, pv_real.costs);
    for k in 0..3 {
        if pv_real.costs[k] > 0 {
            assert_eq!(
                pv_fast.days[k],
                pv_real.days[k].div_ceil(4).max(1),
                "phase {k}"
            );
        }
    }
    assert!(pv_fast.days.iter().sum::<u32>() < pv_real.days.iter().sum::<u32>());

    // Instant: done as soon as begun, paid in full, in Management too.
    let mut now = real.clone();
    now.submit(Command::SetBuildSpeed {
        speed: BuildSpeed::Instant,
    })
    .expect("speed");
    let pv_now = now.restoration_preview(&p);
    assert!(
        pv_now.lines[0].contains("done at once"),
        "{:?}",
        pv_now.lines
    );
    let spent = now.castles.list[0].spent_p;
    let m = now
        .submit(Command::RestoreCastle { plan: p })
        .expect("begin");
    assert!(m.contains("done at once"), "{m}");
    assert!(now.castles.list[0].works.is_none());
    assert_eq!(
        now.castles.list[0].spent_p - spent,
        pv_real.costs.iter().sum::<i64>()
    );
}
