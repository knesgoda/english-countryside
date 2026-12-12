//! Flood defences and flood guards (SYS-13 part 4).

use ec_sim::defences::*;
use ec_sim::defences_report::{storm_on, wall, wall_line, LOW_CREST_MM, WALL_CREST_MM};
use ec_sim::t09e::{self, LANE_X, STORM_DAY, STORM_HOURS};
use ec_sim::water::Under;
use ec_sim::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, TICKS_PER_HOUR};
use ec_sim_core::PosMm;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn corners(w: &World, b: BuildingId) -> [PosMm; 4] {
    let f = w.graph.footprints.iter().find(|f| f.building == b).unwrap();
    [
        f.min,
        PosMm::new(f.max.x, f.min.y, 0),
        f.max,
        PosMm::new(f.min.x, f.max.y, 0),
    ]
}

fn water_at_building(w: &World, b: BuildingId) -> i64 {
    corners(w, b).iter().map(|c| w.water_at(*c)).max().unwrap()
}

fn lane_road_edges(w: &World) -> Vec<EdgeId> {
    let rid = w
        .roads
        .iter()
        .find(|r| r.a == m(LANE_X, 0))
        .map(|r| r.id)
        .unwrap();
    w.graph
        .edges
        .iter()
        .filter(|e| !e.removed && e.road == Some(rid))
        .map(|e| e.id)
        .collect()
}

fn closed(w: &World, edges: &[EdgeId]) -> bool {
    w.water.closed.iter().any(|(e, _)| edges.contains(e))
}

/// Run the storm to its peak (no watching).
fn to_peak(w: &mut World) {
    t09e::storm(w);
    w.run_until(at(STORM_DAY + 1, 12, 0));
}

#[test]
fn off_by_default_and_nothing_saved() {
    let l = t09e::lane_world();
    assert_eq!(l.w.defences, Defences::default());
    assert!(!l.w.save_string().contains("\ndefences"));
    assert!(l.w.defence_lines().is_empty());
    assert!(l.w.water_ways.iter().all(|x| x.guard_mm == 0));
}

#[test]
fn building_and_taking_down_a_wall_mid_flood_moves_the_water_at_once() {
    let mut l = t09e::lane_world();
    to_peak(&mut l.w);
    let lane = lane_road_edges(&l.w);
    let cottage = l.buildings[0];
    assert!(water_at_building(&l.w, cottage) > 0);
    assert!(closed(&l.w, &lane), "Water Lane under water at the peak");
    l.w.submit(wall(true, WALL_CREST_MM)).unwrap();
    assert_eq!(water_at_building(&l.w, cottage), 0);
    assert!(!closed(&l.w, &lane), "open again behind the wall");
    // The ways behind it are guarded to its level; one across it is not.
    let level = l.w.defences.list[0].reaches[0].level_mm;
    for x in l.w.water_ways.iter().filter(|x| lane.contains(&x.edge)) {
        assert_eq!(x.guard_mm, level);
    }
    assert!(l
        .w
        .water_ways
        .iter()
        .any(|x| x.under == Under::Ground && x.guard_mm == 0));
    l.w.submit(Command::RemoveFloodDefence { defence: 0 })
        .unwrap();
    assert!(water_at_building(&l.w, cottage) > 0);
    assert!(closed(&l.w, &lane), "closed again with the wall gone");
    assert!(l.w.defence_lines().is_empty());
    assert!(l
        .w
        .submit(Command::RemoveFloodDefence { defence: 0 })
        .is_err());
}

#[test]
fn a_ring_round_one_building_keeps_it_dry_while_its_neighbours_flood() {
    let mut l = t09e::lane_world();
    let pair = l.buildings[1];
    let ring = vec![
        PosMm::new(103_600, 34_000, 0),
        m(115, 34),
        m(115, 50),
        PosMm::new(103_600, 50_000, 0),
        PosMm::new(103_600, 34_000, 0),
    ];
    l.w.submit(Command::BuildFloodDefence {
        kind: DefenceKind::Wall,
        points: ring,
        crest_mm: 600,
    })
    .unwrap();
    let d = &l.w.defences.list[0];
    assert!(d.closed());
    assert_eq!(d.reaches[0].level_mm, d.reaches[0].top_mm, "no open ends");
    let r = storm_on(&mut l, STORM_HOURS);
    let flooded: Vec<BuildingId> = r.flooded.iter().map(|x| l.w.place(x.0).building).collect();
    assert!(!flooded.contains(&pair));
    assert!(
        flooded.contains(&l.buildings[0]),
        "the cottage outside floods"
    );
    assert_eq!(flooded.len(), 3);
}

#[test]
fn flood_guards_keep_water_out_to_60_cm_then_it_comes_over() {
    let mut l = t09e::lane_world();
    // A bigger brook beside Hazel Brook, so the water gets deep enough.
    l.w.submit(Command::AddBrook {
        name: "Long Brook".into(),
        points: vec![m(96, 400), m(96, -400)],
        width_mm: 2_500,
        bank_mm: 600,
        meadow_mm: 20_000,
        catchment_ha: 5_000,
        fall_mm_per_km: 2_000,
    })
    .unwrap();
    let mut bare = l.clone();
    for b in l.buildings.clone() {
        l.w.submit(Command::FitFloodGuards { building: b }).unwrap();
    }
    assert_eq!(l.w.defences.guards.len(), 7);
    assert!(l
        .w
        .submit(Command::FitFloodGuards {
            building: l.buildings[0]
        })
        .unwrap_err()
        .contains("has flood guards already"));
    let r = storm_on(&mut l, STORM_HOURS);
    let b = storm_on(&mut bare, STORM_HOURS);
    assert!(!r.flooded.is_empty(), "deep enough to come over the guards");
    assert!(r.lane_water_mm > GUARD_MM);
    for (p, t_in, _, deepest) in &r.flooded {
        // In only once the water was over the guards: later than with none.
        assert!(*deepest > GUARD_MM - ec_sim::damage::FLOOR_MM);
        let bare_in = b.flooded.iter().find(|x| x.0 == *p).unwrap().1;
        assert!(*t_in > bare_in, "{p}");
    }
    assert!(b.flooded.len() > r.flooded.len());
}

#[test]
fn a_bank_needs_room_and_its_price_follows_its_earth() {
    let l = t09e::lane_world();
    let mut w = l.w;
    let e = w
        .submit(Command::BuildFloodDefence {
            kind: DefenceKind::Bank,
            points: wall_line(true),
            crest_mm: 1_000,
        })
        .unwrap_err();
    assert!(e.contains("needs 5.00 m clear"), "{e}");
    // 1 m high: 3 m top, sides 1 in 3: 6 m² of section.
    assert_eq!(bank_m3(1_000, 100_000), 600);
    assert_eq!(bank_m3(2_000, 1_000), 18);
    // Band by band: 500 m³ at £188 and 100 at £94 (2010 money).
    assert_eq!(
        defence_price_p(DefenceKind::Bank, 1_000, 100_000),
        ec_sim::eras::buys_in_base(500 * 18_800 + 100 * 9_400, PRICE_YEAR)
    );
    assert!(
        defence_price_p(DefenceKind::Wall, 1_199, 10_000)
            < defence_price_p(DefenceKind::Wall, 1_200, 10_000)
    );
}

#[test]
fn defences_and_guards_survive_a_save_and_their_commands_are_journaled() {
    let mut l = t09e::lane_world();
    l.w.submit(wall(true, LOW_CREST_MM)).unwrap();
    l.w.submit(Command::FitFloodGuards {
        building: l.buildings[3],
    })
    .unwrap();
    t09e::rain(&mut l.w, STORM_DAY, 120);
    let mut b = World::load_string(&l.w.save_string()).unwrap();
    assert_eq!(b.defences, l.w.defences);
    assert_eq!(b.journal, l.w.journal, "the commands decode as saved");
    assert_eq!(b.water_ways, l.w.water_ways);
    let end = at(STORM_DAY + 6, 0, 0);
    l.w.run_until(end);
    b.run_until(end);
    assert_eq!(l.w.state_hash(), b.state_hash());
    assert!(!l.w.defences.over.is_empty(), "the big storm came over");
    // Both commands went through the journal.
    let ours =
        l.w.journal
            .iter()
            .filter(|j| {
                matches!(
                    j.command,
                    Command::BuildFloodDefence { .. } | Command::FitFloodGuards { .. }
                ) && j.accepted
            })
            .count();
    assert_eq!(ours, 2);
}

#[test]
fn a_defence_holds_only_while_the_water_is_below_its_level() {
    let mut l = t09e::lane_world();
    l.w.submit(wall(true, LOW_CREST_MM)).unwrap();
    let level = l.w.defences.list[0].reaches[0].level_mm;
    let cottage = l.buildings[0];
    let start = at(STORM_DAY, 0, 0);
    t09e::rain(&mut l.w, STORM_DAY, 120);
    let mut t = l.w.tick;
    let mut over_seen = false;
    while t < start + 7 * 24 * TICKS_PER_HOUR {
        t += ec_sim::water::STEP;
        l.w.run_until(t);
        let depth = l.w.water.brooks[0].depth_mm;
        let wet = water_at_building(&l.w, cottage);
        if depth <= level {
            assert_eq!(wet, 0, "held at {t}");
        } else {
            over_seen = true;
            assert!(wet > 0, "over at {t}");
        }
    }
    assert!(over_seen);
}
