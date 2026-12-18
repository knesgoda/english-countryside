//! Section 74: each building its own (GP-005 colours, GP-006 mirroring,
//! GP-007 protection).

use super::*;
use crate::condition::Part as Fabric;
use crate::redevelop::WorkKind;
use crate::redevelop_report::{ask, delegate, house, street_world, DETACHED, MARKET, TERRACE};
use crate::world::Command;
use ec_sim_core::PosMm;

fn paint(b: BuildingId, part: Part, colour: &str) -> Command {
    Command::PaintBuilding {
        building: b,
        part,
        colour: colour_named(colour).unwrap_or(u32::MAX),
        force: false,
    }
}

fn ok(w: &World) {
    let v = w.check_invariants();
    assert!(v.is_empty(), "{v:?}");
}

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

/// A blank village of commands only (for the journal): a street, a
/// terrace pair, a shop and a cottage, in Creative.
fn small_world(seed: u64) -> World {
    let mut w = World::blank(seed);
    w.submit(Command::BuildRoad {
        a: m(0, 0),
        b: m(200, 0),
        kind: crate::geo::EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    for (def, x) in [
        ("ec.terrace_pair", 20),
        ("ec.shop_with_flat", 60),
        ("ec.cottage", 100),
        ("ec.semi_house", 140),
    ] {
        w.submit(Command::PlaceBuilding {
            def: def.into(),
            front: m(x, 6),
            rot: 0,
        })
        .unwrap_or_else(|e| panic!("{def}: {e}"));
    }
    w
}

fn by_def(w: &World, def: &str) -> BuildingId {
    BuildingId(
        w.building_defs
            .iter()
            .position(|d| d == def)
            .unwrap_or_else(|| panic!("no {def}")) as u32,
    )
}

#[test]
fn every_building_shows_colours_that_suit_it_and_the_seed_picks_them() {
    let w = small_world(7);
    for b in &w.buildings {
        let s = w.look_of(b.id);
        // Every chosen-able colour as built suits what the part is made of.
        for p in PARTS {
            if let Some(i) = s.part(p).and_then(|sw| sw.paint) {
                let ok = w.paint_choices(b.id, p).unwrap();
                assert!(
                    ok.contains(&i),
                    "{} {}: {}",
                    b.name,
                    p.label(),
                    s.part(p).unwrap().name
                );
            }
        }
    }
    let pair = w.look_of(by_def(&w, "ec.terrace_pair"));
    assert_eq!(pair.made, (Walls::Brick, Roof::Slate));
    assert!(pair.walls.name.contains("brick"), "{:?}", pair.walls);
    assert_eq!(pair.windows.as_ref().unwrap().name, "white");
    let cottage = w.look_of(by_def(&w, "ec.cottage"));
    assert_eq!(cottage.made, (Walls::Stone, Roof::StoneSlate));
    assert_eq!(cottage.walls.name, "Cotswold limestone");
    assert_eq!(cottage.walls.paint, None);
    let semi = w.look_of(by_def(&w, "ec.semi_house"));
    assert_eq!(semi.made, (Walls::Render, Roof::ClayTile));
    // Nothing chosen: nothing kept, and the save has no looks part.
    assert!(w.looks.list.is_empty());
    assert!(!w.save_string().contains("\nlooks"));
    // The same seed paints the same doors; across seeds the doors differ.
    let again = small_world(7);
    let doors = |w: &World| -> Vec<&'static str> {
        w.buildings
            .iter()
            .map(|b| w.look_of(b.id).door.map_or("-", |d| d.name))
            .collect()
    };
    assert_eq!(doors(&w), doors(&again));
    let differ = (8..20).any(|s| doors(&small_world(s)) != doors(&w));
    assert!(differ, "seeds should vary the doors");
}

#[test]
fn painting_a_council_home_is_priced_paid_and_written_into_its_history() {
    let mut w = street_world();
    let b = house(&w, TERRACE, 0);
    let council = w.council_of_building(b);
    let before = w.balance(council);
    let job = w
        .paint_job(b, Part::Door, colour_named("Oxford blue").unwrap(), false)
        .unwrap();
    assert_eq!(job.p, DOOR_P * w.front_doors(b));
    w.submit(paint(b, Part::Door, "Oxford blue")).unwrap();
    assert_eq!(w.balance(council), before - job.p, "paid from the council");
    assert_eq!(w.look_of(b).door.unwrap().name, "Oxford blue");
    let rec = w.condition_record(b).unwrap();
    assert!(
        rec.history.iter().any(|e| e.text.contains("Oxford blue")),
        "{:?}",
        rec.history
    );
    assert!(w.look_lines(b).iter().any(|l| l.contains("Oxford blue")));
    // The same colour again is refused; so is an unknown one.
    let e = w.submit(paint(b, Part::Door, "Oxford blue")).unwrap_err();
    assert!(e.contains("already"), "{e}");
    let e = w
        .submit(Command::PaintBuilding {
            building: b,
            part: Part::Door,
            colour: 9_999,
            force: false,
        })
        .unwrap_err();
    assert!(e.contains("no colour"), "{e}");
    // Windows, walls (brick: tinted) and roof: each priced its own way.
    let n = w.windows_on(b);
    let j = w
        .paint_job(b, Part::Windows, colour_named("black").unwrap(), false)
        .unwrap();
    assert_eq!(j.p, WINDOW_P * n);
    let j = w
        .paint_job(b, Part::Walls, colour_named("buff brick").unwrap(), false)
        .unwrap();
    assert_eq!(j.p, BRICK_TINT_P_PER_M2 * w.wall_m2(b));
    assert!(j.what.contains("tinted"), "{}", j.what);
    let roof_before = w
        .condition_record(b)
        .unwrap()
        .part(Fabric::Roof)
        .unwrap()
        .replaced;
    w.submit(paint(b, Part::Roof, "green slate")).unwrap();
    let roof = w.condition_record(b).unwrap().part(Fabric::Roof).unwrap();
    assert_eq!(roof.replaced, roof_before + 1, "a new roof is a new roof");
    ok(&w);
}

#[test]
fn a_colour_that_does_not_suit_is_refused_and_stone_keeps_its_own() {
    let mut w = small_world(3);
    let pair = by_def(&w, "ec.terrace_pair");
    let e = w.submit(paint(pair, Part::Walls, "cream")).unwrap_err();
    assert!(e.contains("not a colour for"), "{e}");
    assert!(e.contains("red brick"), "names the choices: {e}");
    let e = w
        .submit(paint(pair, Part::Roof, "red clay tile"))
        .unwrap_err();
    assert!(e.contains("not a colour for"), "{e}");
    let cottage = by_def(&w, "ec.cottage");
    let e = w.submit(paint(cottage, Part::Walls, "cream")).unwrap_err();
    assert!(e.contains("stone keeps its own colour"), "{e}");
    // Render takes paint, and the price is by the square metre.
    let semi = by_def(&w, "ec.semi_house");
    let j = w
        .paint_job(
            semi,
            Part::Walls,
            colour_named("Suffolk pink").unwrap(),
            false,
        )
        .unwrap();
    assert_eq!(j.p, RENDER_P_PER_M2 * w.wall_m2(semi));
    w.submit(paint(semi, Part::Walls, "Suffolk pink")).unwrap();
    assert_eq!(w.look_of(semi).walls.name, "Suffolk pink");
    ok(&w);
}

#[test]
fn in_management_only_a_buildings_keeper_paints_it_and_creative_paints_anything() {
    let mut w = street_world();
    let owned = house(&w, MARKET, 0);
    let e = w.submit(paint(owned, Part::Door, "black")).unwrap_err();
    assert!(
        e.contains("in Management only they could repaint it"),
        "{e}"
    );
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Creative,
        grant_p: 0,
    })
    .unwrap();
    let door = if w.look_of(owned).door.unwrap().name == "black" {
        "burgundy"
    } else {
        "black"
    };
    w.submit(paint(owned, Part::Door, door)).unwrap();
    assert_eq!(w.look_of(owned).door.unwrap().name, door);
    ok(&w);
}

/// Makes building `b`'s part due for renewal at the next night survey.
fn wear_out(w: &mut World, b: BuildingId, part: Fabric) {
    let i = w.record_index(b).unwrap();
    let now = w.tick as i64;
    let f = w.condition.records[i]
        .parts
        .iter_mut()
        .find(|f| f.part == part)
        .unwrap();
    f.installed = now - f.life - 1;
}

#[test]
fn upkeep_renews_in_the_usual_colours_unless_the_building_is_protected() {
    let mut w = street_world();
    let plain = house(&w, TERRACE, 0);
    let kept = house(&w, TERRACE, 1);
    for b in [plain, kept] {
        w.submit(paint(b, Part::Door, "mustard")).unwrap();
        w.submit(paint(b, Part::Roof, "purple-grey slate")).unwrap();
        wear_out(&mut w, b, Fabric::Windows);
        wear_out(&mut w, b, Fabric::Roof);
    }
    w.submit(Command::ProtectBuilding {
        building: kept,
        on: true,
    })
    .unwrap();
    let d = ec_sim_core::time::day_of(w.tick);
    crate::redevelop_report::to_day(&mut w, d + 1);
    // Unprotected: new windows, doors and roof in the usual colours.
    let s = w.look_of(plain);
    assert_ne!(s.door.as_ref().unwrap().name, "mustard");
    assert_eq!(s.roof.as_ref().unwrap().name, "blue-grey slate");
    let hist = &w.condition_record(plain).unwrap().history;
    assert!(
        hist.iter().any(|e| e.text.contains("in the usual colours")),
        "{hist:?}"
    );
    // Protected: like for like.
    let s = w.look_of(kept);
    assert_eq!(s.door.as_ref().unwrap().name, "mustard");
    assert_eq!(s.roof.as_ref().unwrap().name, "purple-grey slate");
    let hist = &w.condition_record(kept).unwrap().history;
    assert!(
        hist.iter().any(|e| e.text.contains("like for like")),
        "{hist:?}"
    );
    ok(&w);
}

#[test]
fn a_protected_building_is_changed_only_by_the_player_and_only_on_purpose() {
    let mut w = street_world();
    let b = house(&w, DETACHED, 0);
    w.submit(Command::ProtectBuilding {
        building: b,
        on: true,
    })
    .unwrap();
    let e = w
        .submit(Command::ProtectBuilding {
            building: b,
            on: true,
        })
        .unwrap_err();
    assert!(e.contains("already protected"), "{e}");
    assert!(w.automation_may_change(b).is_err());
    // A delegate cannot start works on it; nor can the player until the
    // protection is lifted.
    w.submit(delegate(crate::delegation::EVERY_POWER)).unwrap();
    let mut a = ask(b, WorkKind::Extend);
    a.delegate = true;
    let e = w.submit(Command::StartProject { ask: a }).unwrap_err();
    assert!(
        e.contains("protected") && e.contains("not a delegate"),
        "{e}"
    );
    let e = w
        .submit(Command::StartProject {
            ask: ask(b, WorkKind::Extend),
        })
        .unwrap_err();
    assert!(e.contains("lift its protection"), "{e}");
    // Painting needs an explicit override, written into its history.
    let e = w.submit(paint(b, Part::Windows, "black")).unwrap_err();
    assert!(e.contains("protected"), "{e}");
    w.submit(Command::PaintBuilding {
        building: b,
        part: Part::Windows,
        colour: colour_named("black").unwrap(),
        force: true,
    })
    .unwrap();
    let notes = &w.look_record(b).unwrap().notes;
    assert!(notes.last().unwrap().text.contains("override"), "{notes:?}");
    assert!(w.protected(b), "still protected after the override");
    // Lifted: works can begin.
    w.submit(Command::ProtectBuilding {
        building: b,
        on: false,
    })
    .unwrap();
    w.submit(Command::StartProject {
        ask: ask(b, WorkKind::Extend),
    })
    .unwrap();
    // And a building under works is not painted until they finish.
    let e = w.submit(paint(b, Part::Door, "sage")).unwrap_err();
    assert!(e.contains("works are under way"), "{e}");
    ok(&w);
}

#[test]
fn a_mirrored_building_has_its_doors_on_the_other_side_and_works() {
    let mut w = small_world(5);
    w.submit(Command::PlaceBuilding {
        def: format!("ec.shop_with_flat{MIRRORED}"),
        front: m(180, 6),
        rot: 0,
    })
    .unwrap();
    let plain = by_def(&w, "ec.shop_with_flat");
    let mirror = BuildingId(w.buildings.len() as u32 - 1);
    assert_eq!(w.building_defs[mirror.index()], "ec.shop_with_flat");
    assert!(w.mirrored(mirror) && !w.mirrored(plain));
    // Doors relative to each front: across the front, the other way.
    let across = |b: BuildingId, front: PosMm| -> Vec<(String, i64)> {
        let mut v: Vec<(String, i64)> = w.buildings[b.index()]
            .accesses
            .iter()
            .map(|a| {
                let a = w.access(*a);
                let p = w.graph.node(a.node).pos;
                let name = &w.buildings[b.index()].name;
                let label = a.label.strip_prefix(name.as_str()).unwrap_or(&a.label);
                let label = label.trim().to_string();
                (label, p.x - front.x)
            })
            .collect();
        v.sort();
        v
    };
    let a = across(plain, m(60, 6));
    let b = across(mirror, m(180, 6));
    assert_eq!(a.len(), b.len());
    for ((la, xa), (lb, xb)) in a.iter().zip(&b) {
        assert_eq!(la, lb);
        assert_eq!(*xa, -*xb, "{la}");
    }
    // The same footprint, so the same collisions.
    let fp = |b: BuildingId| {
        let f = w.graph.footprints.iter().find(|f| f.building == b).unwrap();
        (f.max.x - f.min.x, f.max.y - f.min.y)
    };
    assert_eq!(fp(plain), fp(mirror));
    // A building the same both ways round is refused.
    let e = w
        .submit(Command::PlaceBuilding {
            def: format!("ec.terrace_pair{MIRRORED}"),
            front: m(40, -10),
            rot: 0,
        })
        .unwrap_err();
    assert!(e.contains("nothing to mirror"), "{e}");
    let e = w
        .submit(Command::PlaceBuilding {
            def: format!("ec.no_such{MIRRORED}"),
            front: m(40, -10),
            rot: 0,
        })
        .unwrap_err();
    assert!(e.contains("unknown building"), "{e}");
    // It is lived in and trades like any other.
    let d = ec_sim_core::time::day_of(w.tick);
    w.run_until(ec_sim_core::time::at(d + 2, 12, 0));
    ok(&w);
    assert!(w.look_lines(mirror).iter().any(|l| l == "Built mirrored"));
}

#[test]
fn looks_come_back_from_a_save_and_a_damaged_part_is_refused() {
    let mut w = small_world(9);
    let pair = by_def(&w, "ec.terrace_pair");
    w.submit(paint(pair, Part::Door, "duck-egg blue")).unwrap();
    w.submit(Command::ProtectBuilding {
        building: by_def(&w, "ec.cottage"),
        on: true,
    })
    .unwrap();
    let s = w.save_string();
    let back = World::load_string(&s).unwrap();
    assert_eq!(back.looks, w.looks);
    assert_eq!(back.state_hash(), w.state_hash());
    assert!(save_chunk(&w).len() < 600, "{} bytes", save_chunk(&w).len());
    let mut bad = w.clone();
    bad.looks.list[0].door = Some(COLOURS.len() as u32);
    let e = World::load_string(&bad.save_string()).unwrap_err();
    assert!(e.0.contains("does not know"), "{e:?}");
    let mut bad = w.clone();
    bad.looks.list.swap(0, 1);
    let e = World::load_string(&bad.save_string()).unwrap_err();
    assert!(e.0.contains("building order"), "{e:?}");
}

#[test]
fn the_journal_paints_protects_and_mirrors_the_same_again() {
    let mut w = small_world(4);
    w.submit(paint(by_def(&w, "ec.semi_house"), Part::Walls, "ochre"))
        .unwrap();
    w.submit(Command::ProtectBuilding {
        building: by_def(&w, "ec.shop_with_flat"),
        on: true,
    })
    .unwrap();
    w.submit(Command::PlaceBuilding {
        def: format!("ec.pub{MIRRORED}"),
        front: m(60, -6),
        rot: 2,
    })
    .unwrap();
    let again = crate::regiongen_report::replay(4, &w);
    assert_eq!(again.looks, w.looks);
    assert_eq!(again.state_hash(), w.state_hash());
}

#[test]
fn lifting_protection_twice_is_refused_and_a_bare_look_is_not_kept() {
    let mut w = small_world(2);
    let b = by_def(&w, "ec.cottage");
    let e = w
        .submit(Command::ProtectBuilding {
            building: b,
            on: false,
        })
        .unwrap_err();
    assert!(e.contains("not protected"), "{e}");
    w.submit(Command::ProtectBuilding {
        building: b,
        on: true,
    })
    .unwrap();
    w.submit(Command::ProtectBuilding {
        building: b,
        on: false,
    })
    .unwrap();
    // Its history of being protected is kept.
    assert_eq!(w.look_record(b).unwrap().notes.len(), 2);
    assert!(!w.protected(b));
}

/// Review: with a historical calendar the preview of a mirrored building
/// was refused ("has no era metadata": the era check was asked about the
/// id with `~mirrored` on it) while placing it worked. The preview and
/// the build agree.
#[test]
fn a_mirrored_building_is_previewed_as_it_is_built_in_a_historical_year() {
    let mut w = small_world(3);
    w.submit(Command::SetCalendar {
        start_year: 2016,
        mode: crate::eras::EraMode::Historical,
    })
    .expect("calendar");
    let id = format!("ec.shop_with_flat{MIRRORED}");
    let pose = crate::construction::Pose::quarter(m(200, 6), 0);
    let p = w.preview_building_at(&id, pose);
    assert!(p.ok, "{:?}", p.reason);
    w.submit(Command::PlaceBuilding {
        def: id,
        front: m(200, 6),
        rot: 0,
    })
    .expect("built mirrored");
}
