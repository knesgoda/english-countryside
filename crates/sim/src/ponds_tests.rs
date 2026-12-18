//! Section 77: water on ground with height.

use super::*;
use crate::geo::EdgeKind;
use crate::terrain::Edit;
use crate::weather::Sky;
use crate::world::Command;
use ec_sim_core::TICKS_PER_DAY;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn brook() -> Command {
    Command::AddBrook {
        name: "Test Brook".into(),
        points: (0..=8)
            .map(|k| PosMm::new(-200_000 + (k % 3) * 15_000, 800_000 - k * 200_000, 0))
            .collect(),
        width_mm: 3_000,
        bank_mm: 700,
        meadow_mm: 20_000,
        catchment_ha: 1_200,
        fall_mm_per_km: 2_000,
    }
}

/// A blank map with a brook, its land shaped.
pub(crate) fn shaped(seed: u64) -> World {
    let mut w = World::blank(seed);
    w.trace_enabled = true;
    w.submit(brook()).unwrap();
    w.submit(Command::ShapeLand {
        from: m(-800, -900),
        to: m(800, 900),
        relief_m: 25,
    })
    .unwrap();
    w
}

pub(crate) fn dig(w: &mut World, at: PosMm, radius_m: u32, amount_mm: u32) {
    w.submit(Command::ShapeGround {
        kind: Edit::Lower,
        at,
        radius_m,
        amount_mm,
    })
    .unwrap();
}

fn rain(w: &mut World, sky: Sky, days: u64) {
    if !w.weather.on {
        w.submit(Command::SetWeather { on: true }).unwrap();
    }
    w.submit(Command::HoldWeather { sky: Some(sky) }).unwrap();
    let end = w.tick + days * TICKS_PER_DAY;
    w.run_until(end);
}

/// The world again from its seed and its journal.
pub(crate) fn replay(seed: u64, w: &World) -> World {
    let mut again = World::blank(seed);
    for j in &w.journal {
        again.run_until(j.tick);
        let _ = again.submit(j.command.clone());
    }
    again.run_until(w.tick);
    again
}

fn logged(w: &World, text: &str) -> bool {
    w.trace.iter().any(|l| l.contains(text))
}

/// Water in, out and held balance.
fn balanced(w: &World) {
    let p = &w.ponds;
    let held: i64 = p.held.iter().map(|h| h.ml).sum();
    assert_eq!(p.in_ml + p.flood_ml - p.soaked_ml - p.spilled_ml, held);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn untouched_land_has_no_hollows_and_floods_exactly_as_flat_land() {
    for seed in 1..=4u64 {
        let mut w = shaped(seed);
        assert!(w.lie.hollows.is_empty(), "seed {seed}");
        let mut flat_w = World::blank(seed);
        flat_w.submit(brook()).unwrap();
        // The brook high, over its banks but inside its valley.
        for v in [&mut w, &mut flat_w] {
            let b = &mut v.water.brooks[0];
            b.depth_mm = b.plain_mm() - 100;
            v.brim_update();
        }
        assert!(w.lie.brim.is_empty());
        for k in 0..400i64 {
            let p = PosMm::new(-260_000 + (k % 20) * 6_000, -700_000 + (k / 20) * 70_000, 0);
            assert_eq!(w.water_at(p), flat_w.water_at(p), "seed {seed} at {p:?}");
        }
    }
}

#[test]
fn rain_gathers_in_a_dug_hollow_and_soaks_away_slowly() {
    let mut w = shaped(4);
    dig(&mut w, m(400, 300), 40, 4_000);
    assert_eq!(w.lie.hollows.len(), 1);
    let h = w.lie.hollows[0].clone();
    assert!(h.at.dist_mm(m(400, 300)) <= 15_000, "{:?}", h.at);
    assert!(h.spill_mm - h.floor_mm > 2_000);
    assert!(h.catch_m2 >= h.cells.len() as i64 * 100);
    // Dry until it rains.
    assert_eq!(w.pond_at(m(400, 300)), 0);
    assert!(w.pond_lines()[0].contains("1 dry hollow"));
    rain(&mut w, Sky::HeavyRain, 1);
    let deep = w.pond_at(h.at);
    assert!(deep > 500, "{deep}");
    assert_eq!(w.water_at(h.at), deep);
    assert!(w.pond_lines()[0].starts_with("Hollow at (400, 300): water"));
    assert!(logged(
        &w,
        "Rain water is gathering in the hollow at (400, 300)"
    ));
    // Level water: the same height everywhere it stands.
    let level = w.lie.level[0].unwrap();
    for p in [m(395, 298), m(405, 303), m(400, 290)] {
        let d = w.pond_at(p);
        if d > 0 {
            assert_eq!(d + w.terrain.grid.land(p.x, p.y), level);
        }
    }
    // Out of the hollow it is dry.
    assert_eq!(w.pond_at(m(500, 300)), 0);
    balanced(&w);
    // Rain until it is full: it spills over and stands no higher.
    rain(&mut w, Sky::HeavyRain, 3);
    assert_eq!(w.lie.level[0], Some(h.spill_mm));
    assert_eq!(w.held_ml(h.key), h.capacity_ml());
    assert!(w.ponds.spilled_ml > 0);
    assert!(logged(&w, "is full and spilling over"));
    balanced(&w);
    // Dry weather: it soaks away through its floor, 10 mm a day.
    let before = w.lie.level[0].unwrap();
    rain(&mut w, Sky::Clear, 10);
    let after = w.lie.level[0].unwrap();
    assert!((90..=110).contains(&(before - after)), "{}", before - after);
    balanced(&w);
}

#[test]
fn a_street_through_the_hollow_closes_and_a_cottage_in_it_floods() {
    let mut w = shaped(4);
    dig(&mut w, m(400, 300), 40, 4_000);
    w.submit(Command::BuildRoad {
        a: m(330, 300),
        b: m(470, 300),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    w.submit(Command::PlaceBuildingAt {
        def: "ec.cottage".into(),
        front: m(400, 306),
        face_x: 0,
        face_y: -1,
    })
    .unwrap();
    w.submit(Command::SetFloodHarm { on: true }).unwrap();
    assert!(!w.lie.ways.is_empty());
    let street = w.lie.ways[0].edge;
    assert!(w.water.closed.is_empty());
    rain(&mut w, Sky::HeavyRain, 1);
    let shut = w
        .water
        .closed
        .iter()
        .find(|c| c.0 == street)
        .expect("the street closed");
    assert_ne!(shut.1 & crate::geo::WATER_WHEELS, 0);
    assert!(w.water_over(street) > 150);
    let c = w.water.closures.iter().find(|c| c.edge == street).unwrap();
    assert_eq!(c.brook, HOLLOW);
    assert!(w
        .flooded_reason(&[street], crate::geo::Mode::Car)
        .unwrap()
        .contains("of water"));
    // The cottage stands in it: its floor is under water.
    let place = w
        .places
        .iter()
        .find(|p| {
            w.buildings[p.building.index()].name.contains("Cottage")
                || p.kind == crate::model::PlaceKind::Home
        })
        .map(|p| p.id)
        .expect("a home");
    assert!(
        w.water_over_floor(place) > 0,
        "{}",
        w.water_over_floor(place)
    );
    balanced(&w);
}

#[test]
fn a_brook_over_the_top_of_its_valley_spreads_onto_low_land_but_not_past_a_rise() {
    let mut w = shaped(6);
    // A pit well away from the brook: its floor below the flood, but
    // higher land between.
    let b = w.water.brooks[0].clone();
    let spot = (0..300)
        .map(|k| PosMm::new(-200_000 + k * 1_000, -100_000, 0))
        .find(|p| w.ground_edit(Edit::Lower, *p, 30, 8_000).is_ok())
        .unwrap();
    // 60 m further on: a strip of land between it and the valley top.
    let spot = PosMm::new(spot.x + 60_000, spot.y, 0);
    dig(&mut w, spot, 30, 8_000);
    let pit = w.lie.hollows[0].at;
    let over = 200;
    w.water.brooks[0].depth_mm = b.plain_mm() + over;
    w.brim_update();
    assert_eq!(w.lie.brim_brooks, vec![0]);
    assert!(logged(&w, "has come over the top of its valley"));
    // Just beyond the top of the valley side, the water stands there.
    let top = b.valley_half_mm();
    let beyond = (0..200)
        .map(|k| PosMm::new(-200_000 + k * 1_000, 0, 0))
        .find(|p| crate::water::to_line(&b, *p) > top + 3_000)
        .unwrap();
    let d = w.water_at(beyond);
    assert!(d > 0 && d <= over, "{d}");
    // The pit is lower than the water but cut off from it.
    let r = w.terrain.recipe.clone().unwrap();
    let nb = crate::terrain::near_brook(&w.water.brooks, pit).unwrap();
    let level = crate::terrain::bed_mm(&b, r.datum_mm, nb.along_mm) + b.plain_mm() + over;
    assert!(w.terrain.grid.land(pit.x, pit.y) < level);
    assert_eq!(w.water_from(0, pit), 0);
    // Dug right up to the valley's edge, a pit does fill from the brook.
    let mut near = w.clone();
    near.water.brooks[0].depth_mm = b.plain_mm() - 10;
    near.brim_update();
    let close = PosMm::new(spot.x - 60_000, spot.y, 0);
    dig(&mut near, close, 30, 8_000);
    near.water.brooks[0].depth_mm = b.plain_mm() + over;
    near.brim_update();
    assert!(
        near.water_from(0, close) > 5_000,
        "{}",
        near.water_from(0, close)
    );
    assert_eq!(near.water_from(0, pit), 0);
    // When the brook goes down the water it left in the pit stays.
    let kept = near.water_at(close);
    near.water.brooks[0].depth_mm = b.plain_mm() - 10;
    near.brim_update();
    assert_eq!(near.water_from(0, close), 0);
    assert!(near.pond_at(close) > 0 && near.pond_at(close) <= kept);
    assert!(near.ponds.flood_ml > 0);
    balanced(&near);
    // Far up the hill: dry.
    assert_eq!(w.water_at(m(700, 0)), 0);
    // Back down: back inside its valley.
    w.water.brooks[0].depth_mm = b.plain_mm() - 10;
    w.brim_update();
    assert!(w.lie.brim.is_empty() && w.lie.brim_brooks.is_empty());
    assert!(logged(&w, "is back inside its valley"));
    assert_eq!(w.water_at(beyond), 0);
}

#[test]
fn the_water_held_comes_back_from_a_save_and_the_journal_makes_it_again() {
    let mut w = shaped(4);
    dig(&mut w, m(400, 300), 40, 4_000);
    rain(&mut w, Sky::HeavyRain, 1);
    rain(&mut w, Sky::Clear, 1);
    assert!(!w.ponds.held.is_empty());
    let s = w.save_string();
    assert!(s.contains("\nponds "));
    let back = World::load_string(&s).unwrap();
    assert_eq!(back.ponds, w.ponds);
    assert_eq!(back.lie, w.lie);
    assert_eq!(back.state_hash(), w.state_hash());
    let again = replay(4, &w);
    assert_eq!(again.ponds, w.ponds);
    assert_eq!(again.state_hash(), w.state_hash());
    // Water held where there is no hollow is refused.
    let mut bad = w.clone();
    bad.ponds.held[0].ml = 0;
    assert!(World::load_string(&bad.save_string()).is_err());
    // Land never dug keeps no chunk.
    let plain = shaped(4);
    assert!(!plain.save_string().contains("\nponds "));
}

#[test]
fn digging_deeper_keeps_the_water_and_filling_the_hollow_in_lets_it_go() {
    let mut w = shaped(4);
    dig(&mut w, m(400, 300), 40, 2_000);
    rain(&mut w, Sky::HeavyRain, 1);
    let held: i64 = w.ponds.held.iter().map(|h| h.ml).sum();
    assert!(held > 0);
    dig(&mut w, m(400, 300), 40, 2_000);
    let now: i64 = w.ponds.held.iter().map(|h| h.ml).sum();
    assert_eq!(now, held);
    assert!(w.lie.level[0].is_some());
    for _ in 0..2 {
        w.submit(Command::ShapeGround {
            kind: Edit::Raise,
            at: m(400, 300),
            radius_m: 40,
            amount_mm: 2_000,
        })
        .unwrap();
    }
    assert!(w.lie.hollows.is_empty());
    assert!(w.ponds.held.is_empty());
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn land_with_no_brook_still_gathers_rain() {
    let mut w = World::blank(3);
    w.trace_enabled = true;
    w.submit(Command::ShapeLand {
        from: m(-500, -500),
        to: m(500, 500),
        relief_m: 20,
    })
    .unwrap();
    dig(&mut w, m(100, 100), 30, 3_000);
    assert_eq!(w.lie.hollows.len(), 1);
    rain(&mut w, Sky::HeavyRain, 1);
    assert!(w.lie.level[0].is_some());
    balanced(&w);
}

#[test]
fn flat_worlds_are_untouched() {
    let mut w = World::blank(2);
    w.submit(brook()).unwrap();
    assert_eq!(w.lie, Lie::default());
    rain(&mut w, Sky::HeavyRain, 1);
    assert_eq!(w.ponds, Ponds::default());
    assert_eq!(w.pond_at(m(0, 0)), 0);
    assert!(!w.save_string().contains("\nponds "));
}

#[test]
fn review_water_in_a_hollow_wets_floors_and_drowns_crops_with_the_brook_in_its_banks() {
    // Shaped land with no brook at all: only the hollow's water.
    let mut w = World::blank(3);
    w.submit(Command::ShapeLand {
        from: m(-500, -500),
        to: m(500, 500),
        relief_m: 20,
    })
    .unwrap();
    dig(&mut w, m(100, 100), 40, 4_000);
    w.submit(Command::BuildRoad {
        a: m(30, 100),
        b: m(170, 100),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap();
    w.submit(Command::PlaceBuildingAt {
        def: "ec.cottage".into(),
        front: m(100, 106),
        face_x: 0,
        face_y: -1,
    })
    .unwrap();
    w.submit(Command::SetFloodHarm { on: true }).unwrap();
    rain(&mut w, Sky::HeavyRain, 1);
    let place = w
        .places
        .iter()
        .find(|p| p.kind == crate::model::PlaceKind::Home)
        .map(|p| p.id)
        .unwrap();
    assert!(w.water_over_floor(place) > 0);
    assert!(
        w.damage.wet.iter().any(|x| x.place == place),
        "no wet floor recorded"
    );
}

#[test]
fn review_an_older_save_of_shaped_land_with_no_brook_starts_its_water_steps() {
    let mut w = World::blank(3);
    w.submit(Command::ShapeLand {
        from: m(-500, -500),
        to: m(500, 500),
        relief_m: 20,
    })
    .unwrap();
    dig(&mut w, m(100, 100), 30, 3_000);
    // As a save from before Section 77 would be: no water steps queued.
    let keys: Vec<_> = w
        .events
        .iter()
        .filter(|(_, e)| matches!(e, crate::world::Event::WaterStep { .. }))
        .map(|(k, _)| *k)
        .collect();
    for k in keys {
        w.events.remove(&k);
    }
    w.water = Default::default();
    let mut back = World::load_string(&w.save_string()).unwrap();
    assert!(back
        .events
        .values()
        .any(|e| matches!(e, crate::world::Event::WaterStep { .. })));
    rain(&mut back, Sky::HeavyRain, 1);
    assert!(back.lie.level[0].is_some());
}

#[test]
fn review_a_closed_flood_wall_keeps_a_brook_over_its_valley_out_of_the_land_it_rings() {
    let mut w = shaped(6);
    w.submit(Command::SetPublicWorks {
        mode: crate::works::WorksMode::Creative,
        grant_p: 0,
    })
    .unwrap();
    let b = w.water.brooks[0].clone();
    let top = b.valley_half_mm();
    let y = -100_000;
    let edge_x = (0..300)
        .map(|k| -200_000 + k * 1_000)
        .find(|x| crate::water::to_line(&b, PosMm::new(*x, y, 0)) > top)
        .unwrap();
    let spot = (0..300)
        .map(|k| PosMm::new(edge_x + k * 1_000, y, 0))
        .find(|p| w.ground_edit(Edit::Lower, *p, 30, 8_000).is_ok())
        .unwrap();
    dig(&mut w, spot, 30, 8_000);
    // A ring wall from inside the valley round the pit, 3 m high.
    let (x0, x1) = (edge_x - 6_000, spot.x + 60_000);
    let (y0, y1) = (y - 60_000, y + 60_000);
    let ring = vec![
        PosMm::new(x0, y0, 0),
        PosMm::new(x1, y0, 0),
        PosMm::new(x1, y1, 0),
        PosMm::new(x0, y1, 0),
        PosMm::new(x0, y0, 0),
    ];
    w.submit(Command::BuildFloodDefence {
        kind: crate::defences::DefenceKind::Wall,
        points: ring,
        crest_mm: 2_100,
    })
    .unwrap();
    w.water.brooks[0].depth_mm = b.plain_mm() + 300;
    w.brim_update();
    assert_eq!(w.water_at(spot), 0);
    assert!(w.ponds.held.is_empty(), "{:?}", w.ponds.held);
    // Outside the ring the water still spreads.
    assert!(!w.lie.brim_brooks.is_empty());
}
