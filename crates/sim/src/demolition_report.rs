//! Section 76: demolition and selective clearing (GP-094).
//! `ec_headless demolition`.

use crate::acceptance::Check;
use crate::demolition::{ClearPreview, DEMOLISH_P_PER_M2, GONE_NODE, PICK_BUILDINGS, PICK_ROADS};
use crate::geo::EdgeKind;
use crate::model::PlaceKind;
use crate::placement::EditHistory;
use crate::redevelop_report::{house, street_world, DETACHED, MARKET, TERRACE};
use crate::world::{Command, World};
use ec_sim_core::ids::BuildingId;
use ec_sim_core::time::TICKS_PER_DAY;
use ec_sim_core::PosMm;

#[derive(Clone, Debug, Default)]
pub struct DemolitionReport {
    pub checks: Vec<Check>,
    /// What the game says, for the record.
    pub samples: Vec<String>,
}

impl DemolitionReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(rep: &mut DemolitionReport, name: &str, pass: bool, detail: impl Into<String>) {
    rep.checks.push(Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    });
}

pub fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

pub fn pounds(p: i64) -> String {
    let whole = (p / 100).to_string();
    let mut out = String::new();
    for (i, ch) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    format!("£{out}")
}

/// Market Street (Section 55's street) in Creative.
pub fn creative_street() -> World {
    let mut w = street_world();
    w.submit(Command::SetPublicWorks {
        mode: crate::works::WorksMode::Creative,
        grant_p: 0,
    })
    .expect("creative");
    w
}

fn err(r: Result<String, String>) -> String {
    match r {
        Ok(m) => format!("BUILT: {m}"),
        Err(e) => e,
    }
}

/// The box round a zone's plots `from` to `to` (inclusive), 1 m out.
pub fn plots_box(w: &World, zone: u32, from: u32, to: u32) -> (PosMm, PosMm) {
    let mut lo = PosMm::new(i64::MAX, i64::MAX, 0);
    let mut hi = PosMm::new(i64::MIN, i64::MIN, 0);
    for p in from..=to {
        let b = house(w, zone, p);
        let f = w
            .graph
            .footprints
            .iter()
            .find(|f| f.building == b)
            .expect("a footprint");
        lo = PosMm::new(lo.x.min(f.min.x), lo.y.min(f.min.y), 0);
        hi = PosMm::new(hi.x.max(f.max.x), hi.y.max(f.max.y), 0);
    }
    (
        PosMm::new(lo.x - 1000, lo.y - 1000, 0),
        PosMm::new(hi.x + 1000, hi.y + 1000, 0),
    )
}

pub fn run() -> DemolitionReport {
    let mut rep = DemolitionReport::default();

    // 1. Management: an empty council house, priced and paid for.
    let mut w = street_world();
    let b = house(&w, TERRACE, 8);
    let name = w.buildings[b.index()].name.clone();
    let council = w.council_of_building(b);
    let price = w.demolish_p(b);
    let council_homes = w.tenure.council.len();
    let before = w.balance(council);
    let r = w.submit(Command::Demolish { building: b });
    let paid = before - w.balance(council);
    let gone = w.demolished(b)
        && !w.graph.footprints.iter().any(|f| f.building == b)
        && w.places
            .iter()
            .filter(|p| p.building == b)
            .all(|p| p.kind == PlaceKind::Gone)
        && w.zoning.zones[TERRACE as usize].plots[8].building.is_none()
        && w.tenure.council.len() == council_homes - 1;
    check(
        &mut rep,
        "Management: the council takes down one of its empty homes, at £80 a m² of floor",
        r.is_ok() && gone && paid == price && price > 0,
        format!(
            "\"{}\"; {} paid by the council ({} m² at {}); its plot is free and the council has one home fewer",
            r.clone().unwrap_or_else(|e| e),
            pounds(paid),
            price / DEMOLISH_P_PER_M2,
            pounds(DEMOLISH_P_PER_M2)
        ),
    );
    rep.samples
        .push(format!("{}: {}", name, r.unwrap_or_else(|e| e)));

    // 2. What may not come down, and why.
    let mut w = street_world();
    let lived = err(w.submit(Command::Demolish {
        building: house(&w, TERRACE, 0),
    }));
    let owned = err(w.submit(Command::Demolish {
        building: house(&w, MARKET, 1),
    }));
    let empty = house(&w, TERRACE, 9);
    w.submit(Command::ProtectBuilding {
        building: empty,
        on: true,
    })
    .expect("protected");
    let locked = err(w.submit(Command::Demolish { building: empty }));
    let mut f = crate::freedom_report::street();
    f.submit(Command::PlaceBuilding {
        def: "ec.shop_with_flat".into(),
        front: m(100, 6),
        rot: 0,
    })
    .expect("a shop");
    let shop = f.buildings[f.buildings.len() - 1].id;
    let not_home = err(f.submit(Command::Demolish { building: shop }));
    let road_end = err(f.submit(Command::Demolish {
        building: BuildingId(0),
    }));
    check(
        &mut rep,
        "Refused with the reason: lived in, someone else's, protected, the road to the region (an empty new shop now comes down, its business closed: Section 94)",
        lived == "4 people live at 2 Market Street"
            && owned.starts_with("the owners of its homes keep 28 Market Street")
            && locked.starts_with("20 Market Street is protected")
            && not_home.contains("its business closed")
            && road_end == "the road to the wider region stays",
        format!("\"{lived}\"; \"{owned}\"; \"{locked}\"; \"{not_home}\"; \"{road_end}\""),
    );
    for s in [&lived, &owned, &locked] {
        rep.samples.push(format!("Refused: {s}"));
    }

    // 3. Creative: free, and the plot is built on again.
    let mut w = creative_street();
    let b = house(&w, TERRACE, 10);
    let r = w.submit(Command::Demolish { building: b });
    let rebuilt = w.submit(Command::DevelopPlot {
        zone: TERRACE,
        plot: 10,
    });
    let new = w.zoning.zones[TERRACE as usize].plots[10].building;
    check(
        &mut rep,
        "Creative: the subsidy pays, and the cleared plot takes a new house",
        r.is_ok() && rebuilt.is_ok() && new.is_some_and(|n| n != b) && w.demolished(b),
        format!(
            "\"{}\"; then \"{}\"",
            r.unwrap_or_else(|e| e),
            rebuilt.unwrap_or_else(|e| e)
        ),
    );

    // 4. Selective: clear buildings in a box over the terrace.
    let mut w = creative_street();
    let (a, b) = plots_box(&w, TERRACE, 5, 11);
    let pv: ClearPreview = w.preview_clear(a, b, PICK_BUILDINGS);
    let line = pv.line(&w);
    let r = w.submit(Command::ClearArea {
        a,
        b,
        pick: PICK_BUILDINGS,
    });
    let down = (5..=11)
        .filter(|p| {
            w.zoning.zones[TERRACE as usize].plots[*p]
                .building
                .is_none()
        })
        .count();
    check(
        &mut rep,
        "Clearing buildings in a box: the 5 empty houses come down, the 2 lived in stay and say why",
        pv.buildings.len() == 5 && pv.kept.len() == 2 && r.is_ok() && down == 5
            && pv.roads.is_empty(),
        format!("preview \"{line}\"; \"{}\"", r.unwrap_or_else(|e| e)),
    );
    rep.samples.push(format!("Preview: {line}"));

    // 5. Roads: a lane nobody needs goes; the street with homes on it stays.
    let mut w = creative_street();
    w.submit(Command::BuildRoad {
        a: m(300, -60),
        b: m(320, -60),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .expect("a spur");
    w.submit(Command::BuildRoad {
        a: m(320, -60),
        b: m(360, -60),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .expect("a lane");
    let pv_lane = w.preview_clear(m(318, -70), m(365, -50), PICK_ROADS);
    let pv_street = w.preview_clear(m(90, -30), m(310, 30), PICK_ROADS);
    let r = w.submit(Command::ClearArea {
        a: m(318, -70),
        b: m(365, -50),
        pick: PICK_ROADS,
    });
    check(
        &mut rep,
        "Clearing roads: a lane nobody needs goes; Market Street, with homes on it, stays",
        pv_lane.roads.len() == 1
            && r.is_ok()
            && pv_street.roads.is_empty()
            && pv_street
                .kept
                .iter()
                .any(|(n, why)| n == "Market Street" && why.contains("open onto it")),
        format!(
            "lane: \"{}\"; street: \"{}\"",
            pv_lane.line(&w),
            pv_street.line(&w)
        ),
    );
    rep.samples.push(format!("Preview: {}", pv_street.line(&w)));

    // 6. Buildings and roads together: a close of empty homes and its road.
    let mut w = crate::freedom_report::street();
    w.submit(Command::BuildRoad {
        a: m(150, 0),
        b: m(150, 60),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .expect("a close");
    for y in [20, 40] {
        w.submit(Command::PlaceBuilding {
            def: "ec.cottage".into(),
            front: m(156, y),
            rot: 3,
        })
        .expect("a cottage on the close");
    }
    let n_before = w.graph.footprints.len();
    let only_roads = w.preview_clear(m(145, -1), m(170, 65), PICK_ROADS);
    let r = w.submit(Command::ClearArea {
        a: m(145, -1),
        b: m(170, 65),
        pick: PICK_BUILDINGS | PICK_ROADS,
    });
    let road_gone = w.roads.iter().filter(|r| !r.removed).count() == 1;
    check(
        &mut rep,
        "Buildings and roads together: the close and its two cottages go in one step",
        only_roads.roads.is_empty()
            && r.is_ok()
            && w.graph.footprints.len() == n_before - 2
            && road_gone,
        format!(
            "roads alone: \"{}\"; both: \"{}\"",
            only_roads.line(&w),
            r.unwrap_or_else(|e| e)
        ),
    );

    // 7. Undo puts it all back exactly; redo takes it down again.
    let mut w = creative_street();
    let mut h = EditHistory::new();
    let (a, b) = plots_box(&w, TERRACE, 7, 11);
    let h0 = w.state_hash();
    let r = h.submit(
        &mut w,
        Command::ClearArea {
            a,
            b,
            pick: PICK_BUILDINGS,
        },
    );
    let h1 = w.state_hash();
    let u = h.undo(&mut w);
    let h2 = w.state_hash();
    let rr = h.redo(&mut w);
    let h3 = w.state_hash();
    check(
        &mut rep,
        "Undo puts the houses back exactly; redo clears them again",
        r.is_ok() && u.is_ok() && rr.is_ok() && h2 == h0 && h3 == h1 && h0 != h1,
        format!("before {h0:016x}, cleared {h1:016x}, undone {h2:016x}, redone {h3:016x}"),
    );

    // 8. The ground is clear: no road snaps to an old door, and a new
    //    building may stand where the old one stood.
    let mut w = crate::freedom_report::street();
    let c1 = crate::freedom_report::named(&w, "Cottage 1");
    let door = w.accesses[w.buildings[c1.index()].accesses[0].index()].node;
    let door_at = w.graph.node(door).pos;
    w.submit(Command::Demolish { building: c1 }).expect("down");
    let snap = w.road_snap(PosMm::new(door_at.x + 500, door_at.y + 500, 0));
    let again = w.submit(crate::freedom_report::cottage(
        m(50, 20),
        crate::freedom_report::SOUTH,
        false,
    ));
    check(
        &mut rep,
        "The ground is clear: no road joins the old door, and a cottage is built on the spot",
        w.graph.node(door).label == GONE_NODE && snap != door_at && again.is_ok(),
        format!(
            "a road end beside the old door stays where it is; \"{}\"",
            again.unwrap_or_else(|e| e)
        ),
    );

    // 9. Saved, loaded, replayed; newcomers never move into a gone home.
    let mut w = creative_street();
    let (a, b) = plots_box(&w, TERRACE, 7, 11);
    w.submit(Command::ClearArea {
        a,
        b,
        pick: PICK_BUILDINGS,
    })
    .expect("cleared");
    w.submit(Command::Demolish {
        building: house(&w, DETACHED, 0),
    })
    .expect("the detached house");
    w.submit(Command::SetSettlement {
        enabled: true,
        max_households: 40,
    })
    .expect("newcomers");
    let saved = w.save_string();
    let loaded = World::load_string(&saved);
    let same = loaded
        .as_ref()
        .is_ok_and(|l| l.state_hash() == w.state_hash());
    let end = w.tick + 3 * TICKS_PER_DAY;
    let replayed = crate::paired::replay(crate::redevelop_report::SEED, &w.journal, end);
    w.run_until(end);
    let mut l = loaded.unwrap_or_else(|_| World::blank(1));
    l.run_until(end);
    let v = w.check_invariants();
    let into_gone = w
        .households
        .iter()
        .filter(|h| !h.members.is_empty() && w.place(h.home).kind == PlaceKind::Gone)
        .count();
    let moved_in = w
        .households
        .iter()
        .filter(|h| !h.members.is_empty())
        .count();
    check(
        &mut rep,
        "Saved, loaded and replayed the same three days on; newcomers took other homes, none a gone one",
        same && l.state_hash() == w.state_hash()
            && replayed.state_hash() == w.state_hash()
            && v.is_empty()
            && into_gone == 0,
        format!(
            "hash {:016x} (loaded {:016x}, replayed {:016x}); {moved_in} households; {} problems",
            w.state_hash(),
            l.state_hash(),
            replayed.state_hash(),
            v.len()
        ),
    );

    // 10. Its record remembers.
    let mut w = creative_street();
    w.submit(Command::SetBuildingCondition {
        on: true,
        parish_repairs: false,
    })
    .ok();
    let b = house(&w, TERRACE, 11);
    w.submit(Command::Demolish { building: b }).expect("down");
    let lines = w.record_lines(b);
    let noted = lines.iter().any(|l| l.contains("demolished"));
    check(
        &mut rep,
        "Its building record keeps the day it came down",
        noted && w.demolished_at(b).is_some(),
        lines.last().cloned().unwrap_or_default(),
    );

    rep
}

/// The street for the game's pictures: Market Street in Creative with
/// four empty terrace houses cleared and the detached house down.
pub fn show_street() -> World {
    let mut w = creative_street();
    let (a, b) = plots_box(&w, TERRACE, 8, 11);
    w.submit(Command::ClearArea {
        a,
        b,
        pick: PICK_BUILDINGS,
    })
    .expect("cleared");
    w
}

pub fn markdown(r: &DemolitionReport, build: &str, wall: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 76: demolition and selective clearing (GP-094)\n\nBuild {build}, {wall}. {pass}/{} checks pass.\n\n",
        r.checks.len()
    );
    for c in &r.checks {
        s.push_str(&format!(
            "- [{}] {}: {}\n",
            if c.pass { "x" } else { " " },
            c.name,
            c.detail
        ));
    }
    s.push_str("\n## What the game says\n\n");
    for l in &r.samples {
        s.push_str(&format!("- {l}\n"));
    }
    s
}
