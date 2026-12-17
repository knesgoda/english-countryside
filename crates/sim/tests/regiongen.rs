//! Section 52: a seeded region (T-01). See `ec_sim::regiongen`.

use ec_sim::geo::Mode;
use ec_sim::model::PlaceKind;
use ec_sim::regiongen::{self, Plan, Street};
use ec_sim::world::World;
use std::collections::BTreeSet;

fn plan(seed: u64) -> Plan {
    regiongen::plan(seed).expect("a plan")
}

fn homes(w: &World) -> usize {
    w.places
        .iter()
        .filter(|p| p.kind == PlaceKind::Home)
        .count()
}

#[test]
fn the_same_seed_makes_the_same_region() {
    let a = regiongen::generate(52).unwrap();
    let b = regiongen::generate(52).unwrap();
    assert_eq!(a.plan, b.plan);
    assert_eq!(a.w.state_hash(), b.w.state_hash());
    assert_eq!(a.w.save_string(), b.w.save_string());
}

#[test]
fn seed_52s_plan_is_pinned() {
    // If this changes, the same seed makes a different region: bump
    // GEN_VERSION and say so.
    // 2: the land has height (Section 73); the plan is otherwise the same.
    assert_eq!(regiongen::GEN_VERSION, 2);
    let p = plan(52);
    assert_eq!(p.attempt, 2);
    assert_eq!(
        (p.east.name.as_str(), p.west.name.as_str()),
        ("Brackford", "Alderfield")
    );
    assert_eq!(p.east.main[0].name, "Fore Street");
    assert_eq!(p.east.main[0].b, (166, 0));
    assert_eq!(p.brook_name, "Rye Brook");
    assert_eq!(p.link_name, "Alderfield Road");
    assert_eq!((p.line_y, p.viaduct_x), (-300, -218));
    assert_eq!(p.link.len(), 6);
    // And what it builds: every main street and lane zoned on both sides,
    // from a twelfth of the way along to a twelfth from the end. If this
    // changes, the same seed builds a different region: say why.
    let g = regiongen::build(p.clone());
    assert!(g.frontages_skipped.is_empty(), "{:?}", g.frontages_skipped);
    assert_eq!(g.w.zoning.zones.len(), 2 * (2 + 2) * 2);
    assert_eq!((g.w.buildings.len(), homes(&g.w)), (316, 307));
}

#[test]
fn other_seeds_make_other_whole_regions() {
    let mut plans = BTreeSet::new();
    let mut hashes = BTreeSet::new();
    for seed in 1..=20u64 {
        let g = regiongen::generate(seed).unwrap_or_else(|| panic!("seed {seed}: no plan"));
        assert!(g.refused.is_empty(), "seed {seed}: {:?}", g.refused);
        assert_eq!(g.w.region.villages.len(), 2, "seed {seed}");
        assert_eq!(g.stations.len(), 2, "seed {seed}");
        assert!(homes(&g.w) >= 150, "seed {seed}: {} homes", homes(&g.w));
        assert!(g.w.check_invariants().is_empty(), "seed {seed}");
        plans.insert(format!("{:?}", g.plan.east.main[0]));
        hashes.insert(g.w.state_hash());
    }
    assert_eq!(plans.len(), 20);
    assert_eq!(hashes.len(), 20);
}

#[test]
fn every_plan_drawn_passes_its_checks_and_names_stay_unique() {
    for seed in 1..=60u64 {
        let p = plan(seed);
        assert!(regiongen::plan_check(&p).is_ok());
        assert!((1..=regiongen::MAX_ATTEMPTS).contains(&p.attempt));
        // The attempt is the first that passes.
        for a in 1..p.attempt {
            assert!(regiongen::plan_check(&regiongen::draw_unchecked(seed, a)).is_err());
        }
        let mut names: Vec<&str> = p
            .east
            .streets()
            .iter()
            .chain(p.west.streets().iter())
            .map(|s| s.name.as_str())
            .collect();
        names.push(&p.link_name);
        let n = names.len();
        names.sort();
        names.dedup();
        assert_eq!(names.len(), n, "seed {seed}: a street name used twice");
        assert_ne!(p.east.name, p.west.name);
        for v in [&p.east.name, &p.west.name] {
            let low = v.to_lowercase();
            let (a, b) = low.split_at(low.len() / 2);
            assert!(a != b, "seed {seed}: {v}");
        }
    }
}

#[test]
fn every_plan_keeps_its_field_off_the_brook_and_its_settlements_apart() {
    for seed in 1..=60u64 {
        let p = plan(seed);
        let ((x0, y0), (x1, y1)) = regiongen::farm_land(&p);
        let field_x0 = x0;
        assert!(x1 - field_x0 >= 30 + 12 + 40, "seed {seed}");
        let gap = regiongen::field_water_gap(&p, field_x0, y0, y1);
        let need = regiongen::FIELD_WATER_M + p.brook_width_mm as i64 / 2000;
        assert!(gap >= need, "seed {seed}: the field {gap} m from the brook");
        // Each settlement's centre and station at least 200 m from the
        // brook on its own side, so 400 m apart (FoundVillage needs 150).
        assert!(
            p.east.centre().dist_mm(p.west.centre()) >= 400_000,
            "seed {seed}"
        );
        assert!(
            p.east.station_front().0 - p.west.station_front().0 >= 400,
            "seed {seed}"
        );
    }
}

#[test]
fn the_field_is_drawn_clear_of_a_brook_that_bends_towards_it() {
    let base = plan(52);
    let ((x0, y0), (_, y1)) = regiongen::farm_land(&base);
    // A bend of the brook right under the field's west side.
    let mut p = base.clone();
    p.brook.insert(4, (x0 + 4, (y0 + y1) / 2));
    p.brook.sort_by_key(|b| -b.1);
    let ((nx0, _), _) = regiongen::farm_land(&p);
    assert!(
        nx0 > x0 + 4,
        "the field moved east of the bend: {x0} -> {nx0}"
    );
    let need = regiongen::FIELD_WATER_M + p.brook_width_mm as i64 / 2000;
    assert!(regiongen::field_water_gap(&p, nx0, y0, y1) >= need);
}

/// Distance from a point to a polyline, worked here independently (m).
fn dist_to_brook(c: (i64, i64), brook: &[(i64, i64)]) -> f64 {
    let (px, py) = (c.0 as f64, c.1 as f64);
    brook
        .windows(2)
        .map(|s| {
            let (ax, ay, bx, by) = (s[0].0 as f64, s[0].1 as f64, s[1].0 as f64, s[1].1 as f64);
            let (dx, dy) = (bx - ax, by - ay);
            let t = (((px - ax) * dx + (py - ay) * dy) / (dx * dx + dy * dy)).clamp(0.0, 1.0);
            ((ax + t * dx - px).powi(2) + (ay + t * dy - py).powi(2)).sqrt()
        })
        .fold(f64::MAX, f64::min)
}

#[test]
fn the_field_keeps_clear_of_a_brook_slanting_past_its_corner() {
    let base = plan(52);
    let ((x0, y0), (_, y1)) = regiongen::farm_land(&base);
    // The brook comes in from the north-east above the field and turns
    // south just west of its corner: no bend within the field's length,
    // and 16 m off its side on the level, but nearer at a slant.
    let mut p = base.clone();
    p.brook = vec![
        (x0 + 40, y1 + 400),
        (x0 + 40, y1 + 40),
        (x0 - 16, y1 + 1),
        (x0 - 60, y0 - 50),
        (x0 - 60, y0 - 800),
    ];
    assert!(dist_to_brook((x0, y1), &p.brook) < 12.0);
    let ((nx0, ny0), (_, ny1)) = regiongen::farm_land(&p);
    let need = (regiongen::FIELD_WATER_M + p.brook_width_mm as i64 / 2000) as f64;
    for c in [(nx0, ny0), (nx0, ny1)] {
        let d = dist_to_brook(c, &p.brook);
        assert!(d >= need - 1.0, "corner {c:?} {d:.1} m from the brook");
    }
}

#[test]
fn the_branch_starts_where_the_main_line_is() {
    let mut w = World::blank(1);
    for c in ec_sim::scale::new_game_systems() {
        w.submit(c).unwrap();
    }
    let g = w.rail_gateway().unwrap();
    assert_eq!(
        (g.x / 1000, g.y / 1000),
        regiongen::RAIL_JUNCTION,
        "the plan's railway must start at the built world's rail gateway"
    );
}

#[test]
fn its_journal_and_its_save_rebuild_it() {
    let g = regiongen::generate(7).unwrap();
    assert_eq!(g.w.journal.len(), g.built_journal);
    let r = ec_sim::regiongen_report::replay(7, &g.w);
    assert_eq!(r.state_hash(), g.w.state_hash());
    let l = World::load_string(&g.w.save_string()).unwrap();
    assert_eq!(l.state_hash(), g.w.state_hash());
}

#[test]
fn the_second_settlement_is_its_own_village_with_its_own_council() {
    let g = regiongen::generate(3).unwrap();
    let w = &g.w;
    assert_eq!(w.region.villages[g.east_v.index()].name, g.plan.east.name);
    assert_eq!(w.region.villages[g.west_v.index()].name, g.plan.west.name);
    assert!(w.region.villages[g.west_v.index()].council.is_some());
    // Each station and each settlement's homes belong to its village.
    assert_eq!(w.village_of_place(g.stations[0]), g.east_v);
    assert_eq!(w.village_of_place(g.stations[1]), g.west_v);
    let in_west = w
        .places
        .iter()
        .filter(|p| p.kind == PlaceKind::Home && w.village_of_place(p.id) == g.west_v)
        .count();
    assert!(in_west > 50 && in_west < homes(w) - 50);
}

#[test]
fn the_lane_between_them_crosses_the_brook_on_its_bridge() {
    let g = regiongen::generate(9).unwrap();
    let w = &g.w;
    let pubs: Vec<_> = w
        .places
        .iter()
        .filter(|p| p.kind == PlaceKind::Pub)
        .collect();
    assert_eq!(pubs.len(), 2);
    let r = w
        .graph
        .route_open(pubs[0].node, pubs[1].node, Mode::Walk)
        .expect("a way between the pubs");
    assert!(r.nodes.iter().any(|n| w.graph.node(*n).pos.z > 0));
    let raised: Vec<_> = w.roads.iter().filter(|r| r.raised).collect();
    assert_eq!(raised.len(), 1);
    assert_eq!(w.rail.sections.iter().filter(|s| s.raised).count(), 1);
    // Nothing built in the brook's valley.
    for p in w.places.iter().filter(|p| p.kind == PlaceKind::Home) {
        assert!(!w.at_flood_risk(p.building), "{}", p.name);
    }
}

#[test]
fn both_stations_are_called_at() {
    let g = regiongen::generate(11).unwrap();
    let rt = g.w.rail_times();
    let (e, w) = (Some(g.stations[0]), Some(g.stations[1]));
    assert!(rt.board_off(e, w).is_some());
    assert!(rt.board_off(w, e).is_some());
    assert!(rt.board_off(None, w).is_some());
}

#[test]
fn a_plan_that_breaks_a_rule_is_refused() {
    let base = plan(52);
    assert_eq!(regiongen::plan_check(&base), Ok(()));
    let bx = base.brook[4].0;

    // A lane down into the brook's valley.
    let mut p = base.clone();
    p.east.lanes[1].b = (bx + 60, p.east.lanes[1].b.1);
    p.east.lanes[1].bend = None;
    assert_eq!(
        regiongen::plan_check(&p),
        Err("a street in the brook's valley")
    );

    // A lane right across the brook (and out of the valley beyond), from
    // either settlement.
    let mut p = base.clone();
    p.east.lanes[1].b = (bx - 400, p.east.lanes[1].b.1 + 400);
    p.east.lanes[1].bend = None;
    assert_eq!(
        regiongen::plan_check(&p),
        Err("a settlement across the brook")
    );
    let mut p = base.clone();
    p.west.lanes[1].b = (bx + 400, p.west.lanes[1].b.1 + 400);
    p.west.lanes[1].bend = None;
    assert_eq!(
        regiongen::plan_check(&p),
        Err("a settlement across the brook")
    );

    // Two lanes crossing.
    let mut p = base.clone();
    let (a0, b0) = (p.east.lanes[0].a, p.east.lanes[0].b);
    p.east.lanes[1].b = (a0.0 + (b0.0 - a0.0) / 2 + 40, a0.1 + (b0.1 - a0.1) / 2);
    p.east.lanes[1].a = (p.east.lanes[1].a.0, p.east.lanes[1].a.1);
    p.east.lanes[1].bend = None;
    let r = regiongen::plan_check(&p);
    assert!(
        r == Err("two lanes cross") || r == Err("a lane crosses the main street"),
        "{r:?}"
    );

    // A lane that does not start on the main street.
    let mut p = base.clone();
    p.west.lanes[0].a = (p.west.lanes[0].a.0 + 10, p.west.lanes[0].a.1 - 10);
    assert_eq!(
        regiongen::plan_check(&p),
        Err("a lane does not leave the main street")
    );

    // Two lanes too close for houses back to back.
    let mut p = base.clone();
    let l0 = p.west.lanes[0].clone();
    let mut twin = l0.clone();
    twin.name = "Twin Lane".into();
    twin.a = l0.a;
    twin.b = (l0.b.0 + 30, l0.b.1);
    twin.bend = None;
    p.west.lanes[0].bend = None;
    p.west.lanes.push(twin);
    let r = regiongen::plan_check(&p);
    assert!(
        r == Err("two lanes too close") || r == Err("two lanes cross"),
        "{r:?}"
    );

    // A station road too short.
    let mut p = base.clone();
    let foot = p.east.station_foot();
    p.east.station_road.truncate(1);
    p.east.station_road[0].b = (foot.0, p.east.station_road[0].a.1 - 30);
    assert_eq!(regiongen::plan_check(&p), Err("a station road too short"));

    // A curved lane hooking back over the main street, and a straight one
    // across its other section.
    let mut p = base.clone();
    p.east.lanes[0].bend = Some((150, 80));
    p.east.lanes[0].b = (120, -60);
    assert_eq!(
        regiongen::plan_check(&p),
        Err("a lane crosses the main street")
    );

    // A lane across the lane between the settlements.
    let mut p = base.clone();
    p.west.lanes[0].b = (-560, -75);
    p.west.lanes[0].bend = None;
    assert_eq!(
        regiongen::plan_check(&p),
        Err("the lane between crosses a street")
    );

    // The brook so near the farm that its field would be too narrow.
    let mut p = base.clone();
    for b in p.brook.iter_mut() {
        b.0 += 110;
    }
    assert_eq!(
        regiongen::plan_check(&p),
        Err("no room for the farm's field")
    );
    let mut p = base.clone();
    for b in p.brook.iter_mut() {
        b.0 += 90;
    }
    assert_eq!(regiongen::plan_check(&p), Ok(()));

    // The railway through a street.
    let mut p = base.clone();
    p.line_y = p.east.main[0].a.1 - 5;
    assert_eq!(
        regiongen::plan_check(&p),
        Err("the railway crosses a street")
    );

    // A lane curling round into the railway's first leg, south from the
    // main line (and clear of the rest of the line).
    let mut p = base.clone();
    p.east.lanes[0].bend = Some((520, -100));
    p.east.lanes[0].b = (380, -262);
    assert_eq!(
        regiongen::plan_check(&p),
        Err("the railway crosses a street")
    );

    // A station on the viaduct.
    let mut p = base.clone();
    p.viaduct_x = p.west.station_front().0 + 50;
    assert_eq!(regiongen::plan_check(&p), Err("a station on the viaduct"));

    // A street on the farm.
    let mut p = base.clone();
    let ((x0, y0), (x1, y1)) = regiongen::farm_land(&p);
    let l = p.east.lanes.len() - 1;
    let a = p.east.lanes[l].a;
    p.east.lanes[l].b = ((x0 + x1) / 2, (y0 + y1) / 2);
    p.east.lanes[l].a = a;
    p.east.lanes[l].bend = None;
    let r = regiongen::plan_check(&p);
    assert!(r.is_err(), "{r:?}");
}

#[test]
fn a_straight_lane_that_crosses_a_curved_main_street_again_is_caught() {
    let street = |a, b, bend| Street {
        a,
        b,
        bend,
        name: String::new(),
    };
    // A main street arching north, then straight on.
    let main = [
        street((0, 0), (100, 0), Some((50, 30))),
        street((100, 0), (200, 0), None),
    ];
    let pts = main[0].points();
    let start = pts[2];
    let from = (start.x / 1000, start.y / 1000);
    // A straight chord under the arch comes out through it again.
    assert!(regiongen::lane_crosses_main(
        &street(from, (120, 10), None),
        &main
    ));
    // Away from the arch, it does not.
    assert!(!regiongen::lane_crosses_main(
        &street(from, (from.0 - 30, -60), None),
        &main
    ));
    // A lane leaving from the corner between the sections, south.
    assert!(!regiongen::lane_crosses_main(
        &street((100, 0), (100, -80), None),
        &main
    ));
}

#[test]
fn edits_after_it_is_made_undo_exactly() {
    let g = regiongen::generate(4).unwrap();
    let made = g.w.state_hash();
    let mut w = g.w.clone();
    let mut h = ec_sim::placement::EditHistory::new();
    let lane = &g.plan.west.lanes[0];
    let b = ec_sim_core::PosMm::new(lane.b.0 * 1000, lane.b.1 * 1000, 0);
    let c = ec_sim_core::PosMm::new(b.x, b.y - 50_000, 0);
    h.submit(
        &mut w,
        ec_sim::world::Command::BuildRoad {
            a: b,
            b: c,
            kind: ec_sim::geo::EdgeKind::Street,
            bend: None,
            raised: false,
        },
    )
    .unwrap();
    assert_ne!(w.state_hash(), made);
    h.undo(&mut w).unwrap();
    assert_eq!(w.state_hash(), made);
}

#[test]
fn the_preview_says_what_will_be_built() {
    let p = plan(5);
    let lines = regiongen::preview(&p);
    assert_eq!(lines.len(), 4);
    assert!(lines[0].contains(&p.east.name) && lines[0].contains(&p.west.name));
    assert!(lines[3].contains(&p.brook_name) && lines[3].contains(&p.link_name));
    let g = regiongen::build(p.clone());
    for s in p.east.streets().iter().chain(p.west.streets().iter()) {
        assert!(g.w.roads.iter().any(|r| r.name == s.name), "{}", s.name);
    }
}

#[test]
fn a_region_can_start_in_an_earlier_year() {
    use ec_sim::eras::EraMode;
    for (year, mode) in [(2016, EraMode::Historical), (1995, EraMode::Relaxed)] {
        let g = regiongen::generate_in(52, year, mode).unwrap();
        assert_eq!(g.w.calendar.start_year, year);
        assert!(g.refused.is_empty(), "{year}: {:?}", g.refused);
        assert_eq!(homes(&g.w), 307, "{year}");
    }
}
