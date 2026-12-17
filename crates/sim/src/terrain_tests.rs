//! Section 73: ground with height.

use super::*;
use crate::regiongen;
use crate::world::Command;
use ec_sim_core::TICKS_PER_DAY;

/// A blank map with one brook (as the region generator lays it), shaped.
fn shaped(seed: u64) -> World {
    let mut w = World::blank(seed);
    w.submit(brook()).unwrap();
    w.submit(land(-800, -900, 800, 900, 25)).unwrap();
    w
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

fn land(x0: i64, y0: i64, x1: i64, y1: i64, relief_m: u32) -> Command {
    Command::ShapeLand {
        from: PosMm::new(x0 * 1000, y0 * 1000, 0),
        to: PosMm::new(x1 * 1000, y1 * 1000, 0),
        relief_m,
    }
}

fn ground(kind: Edit, x: i64, y: i64, radius_m: u32, amount_mm: u32) -> Command {
    Command::ShapeGround {
        kind,
        at: PosMm::new(x * 1000, y * 1000, 0),
        radius_m,
        amount_mm,
    }
}

/// Open ground where an edit of this size could be made.
fn open_spot(w: &World, radius_m: u32) -> PosMm {
    crate::terrain_report::open_ground(w, radius_m).expect("open ground")
}

#[test]
fn the_same_seed_shapes_the_same_land_and_another_seed_other_land() {
    let (a, b, c) = (shaped(7), shaped(7), shaped(8));
    assert_eq!(a.terrain.grid.hash(), b.terrain.grid.hash());
    assert_eq!(a.terrain.heights_hash, a.terrain.grid.hash());
    assert_ne!(a.terrain.grid.hash(), c.terrain.grid.hash());
    // The recipe alone makes it again, exactly.
    let r = a.terrain.recipe.clone().unwrap();
    assert_eq!(generate(&r, &a.water.brooks).hash(), a.terrain.heights_hash);
    // Rolling, not flat: the land rises well above the brook.
    let (lo, hi) = a
        .terrain
        .grid
        .h
        .iter()
        .fold((i32::MAX, i32::MIN), |(l, h), v| (l.min(*v), h.max(*v)));
    assert!(hi - lo > 20_000, "{lo}..{hi}");
    assert!((DATUM_MIN_M * 1000..=DATUM_MAX_M * 1000).contains(&r.datum_mm));
}

#[test]
fn inside_the_valley_the_ground_is_the_brooks_own() {
    let w = shaped(7);
    let b = &w.water.brooks[0];
    let datum = w.terrain.recipe.as_ref().unwrap().datum_mm;
    let half = b.valley_half_mm();
    let mut checked = 0;
    // Across the brook every 25 m along it, out to the valley top.
    for seg in b.points.windows(2) {
        let (a, c) = (seg[0], seg[1]);
        for k in 0..8 {
            let on = a.lerp(c, k, 8);
            let n = near_brook(&w.water.brooks, on).unwrap();
            assert!(n.off_mm <= 1, "{n:?}");
            let bed = bed_mm(b, datum, n.along_mm);
            assert_eq!(w.ground_mm(on), bed, "the bed at {on:?}");
            // Square to the line (east), out to the top of the valley side.
            let (dx, dy) = (c.y - a.y, -(c.x - a.x));
            let len = flat(a).dist_mm(flat(c));
            for off in (0..half).step_by(1_000) {
                let p = PosMm::new(on.x + dx * off / len, on.y + dy * off / len, 0);
                let n = near_brook(&w.water.brooks, p).unwrap();
                let want = bed_mm(b, datum, n.along_mm) + b.ground_at(n.off_mm).unwrap();
                assert_eq!(w.ground_mm(p), want, "at {p:?}");
                checked += 1;
            }
            // Just over the valley top the land carries on from it (within
            // a few centimetres) and does not start lower.
            let inside = PosMm::new(
                on.x + dx * (half - 10) / len,
                on.y + dy * (half - 10) / len,
                0,
            );
            let out = PosMm::new(
                on.x + dx * (half + 10) / len,
                on.y + dy * (half + 10) / len,
                0,
            );
            let step = w.ground_mm(out) - w.ground_mm(inside);
            assert!((-50..=50).contains(&step), "step {step} at {out:?}");
        }
    }
    assert!(checked > 1000);
    // The bed falls downstream at the brook's own rate and meets the datum
    // at its lower end.
    let last = *b.points.last().unwrap();
    assert_eq!(w.ground_mm(last), datum);
    let first = b.points[0];
    assert_eq!(
        w.ground_mm(first) - datum,
        b.fall_mm_per_km * b.length_mm() / 1_000_000
    );
}

#[test]
fn rain_finds_a_way_down_from_everywhere_until_someone_digs_a_hollow() {
    for seed in 1..=6u64 {
        let w = shaped(seed);
        let d = w.drains();
        assert_eq!(d.len(), w.terrain.grid.len());
        assert!(
            !d.iter().any(|x| matches!(x, Drain::Hollow(..))),
            "seed {seed}: a hollow"
        );
        assert!(d.iter().any(|x| matches!(x, Drain::Brook(0, _))));
    }
    // A map with no brook drains off its edges.
    let mut w = World::blank(3);
    w.submit(land(-500, -500, 500, 500, 20)).unwrap();
    let d = w.drains();
    assert!(d.iter().all(|x| matches!(x, Drain::Edge(..))));
    // Dig a hole: rain gathers in it, and the panel says so.
    let mut w = shaped(4);
    w.submit(ground(Edit::Lower, 400, 300, 40, 4_000)).unwrap();
    let at = PosMm::new(410_000, 300_000, 0);
    match w.drain_from(at) {
        Some(Drain::Hollow(p, _)) => assert!(p.dist_mm(PosMm::new(400_000, 300_000, 0)) <= 15_000),
        other => panic!("{other:?}"),
    }
    assert!(w
        .ground_lines(at)
        .iter()
        .any(|l| l.contains("gathers in a hollow")));
    assert!(w.drains().iter().any(|x| matches!(x, Drain::Hollow(..))));
}

#[test]
fn the_heights_come_back_from_a_save_and_a_damaged_one_is_refused() {
    let mut w = shaped(5);
    w.submit(ground(Edit::Raise, 300, 200, 30, 2_000)).unwrap();
    w.submit(ground(Edit::Smooth, 320, 210, 40, 0)).unwrap();
    let s = w.save_string();
    let back = World::load_string(&s).unwrap();
    assert_eq!(back.terrain, w.terrain);
    assert_eq!(back.state_hash(), w.state_hash());
    assert_eq!(*back.terrain.grid.h, *w.terrain.grid.h);
    // The chunk is small: a recipe, the edits and a hash.
    let chunk = save_chunk(&w);
    assert!(chunk.len() < 400, "{} bytes", chunk.len());
    // A save whose heights do not come out the same is refused.
    let mut bad = w.clone();
    bad.terrain.heights_hash ^= 1;
    let e = World::load_string(&bad.save_string()).unwrap_err();
    assert!(e.0.contains("could not be made again"), "{e:?}");
    let mut bad = w.clone();
    bad.terrain.edits[0].moved_m3 += 1;
    let e = World::load_string(&bad.save_string()).unwrap_err();
    assert!(e.0.contains("moved"), "{e:?}");
    let mut bad = w.clone();
    bad.terrain.recipe.as_mut().unwrap().gen = GEN + 1;
    let e = World::load_string(&bad.save_string()).unwrap_err();
    assert!(e.0.contains("generator"), "{e:?}");
    // A world never shaped has no chunk and stays flat.
    let flat_w = World::blank(5);
    assert!(!flat_w.save_string().contains("\nterrain "));
    let back = World::load_string(&flat_w.save_string()).unwrap();
    assert!(!back.shaped());
    assert_eq!(back.ground_mm(PosMm::new(123_000, -45_000, 0)), 0);
    assert!(back.ground_lines(PosMm::new(0, 0, 0)).is_empty());
}

#[test]
fn land_is_shaped_once_before_building_and_brooks_come_first() {
    let mut w = World::blank(9);
    // Sizes and hills within bounds, on the grid.
    assert!(w.submit(land(-800, -900, 800, 900, 4)).is_err());
    assert!(w.submit(land(-800, -900, 800, 900, 81)).is_err());
    assert!(w.submit(land(0, 0, 100, 900, 20)).is_err());
    assert!(w.submit(land(-5000, 0, 3001, 900, 20)).is_err());
    assert!(w.submit(land(-800, -900, 805, 900, 20)).is_err());
    w.submit(brook()).unwrap();
    w.submit(land(-800, -900, 800, 900, 20)).unwrap();
    // Once only.
    let e = w.submit(land(-800, -900, 800, 900, 20)).unwrap_err();
    assert!(e.contains("already shaped"), "{e}");
    // A brook can no longer be added.
    let e = w.submit(brook()).unwrap_err();
    assert!(e.contains("already shaped"), "{e}");
    // Not once something stands.
    let g = regiongen::generate(52).unwrap();
    let mut built = g.w.clone();
    built.terrain = Terrain::default();
    let e = built.submit(land(-800, -900, 800, 900, 20)).unwrap_err();
    assert!(e.starts_with("Shape the land before building"), "{e}");
}

#[test]
fn ground_edits_reshape_only_their_circle_and_undo_exactly() {
    let mut w = shaped(6);
    let before = w.terrain.clone();
    let c = PosMm::new(400_000, 250_000, 0);
    let h0 = w.terrain.grid.land(c.x, c.y);
    let far = PosMm::new(400_000, 330_000, 0);
    let hf = w.ground_mm(far);
    w.submit(ground(Edit::Raise, 400, 250, 50, 3_000)).unwrap();
    assert_eq!(
        w.terrain.grid.land(c.x, c.y),
        h0 + 3_000,
        "all of it at the middle"
    );
    assert_eq!(w.ground_mm(far), hf, "nothing beyond the rim");
    let rim = PosMm::new(449_000, 250_000, 0);
    let rise = w.terrain.grid.land(rim.x, rim.y) - before.grid.land(rim.x, rim.y);
    assert!((0..60).contains(&rise), "fades out by the rim: {rise}");
    // The opposite edit puts every height back.
    w.submit(ground(Edit::Lower, 400, 250, 50, 3_000)).unwrap();
    assert_eq!(*w.terrain.grid.h, *before.grid.h);
    assert_eq!(w.terrain.heights_hash, before.heights_hash);
    assert_eq!(w.terrain.edits.len(), 2);
    // Levelling brings the middle's neighbours to its height.
    w.submit(ground(Edit::Level, 400, 250, 60, 0)).unwrap();
    let mid = w.terrain.grid.land(c.x, c.y);
    for (dx, dy) in [(10_000, 0), (0, -10_000), (-10_000, 10_000)] {
        let h = w.terrain.grid.land(c.x + dx, c.y + dy);
        assert!((h - mid).abs() < 200, "{h} vs {mid}");
    }
    // Smoothing makes the ground less rough than it was.
    let rough = |w: &World| -> i64 {
        let g = &w.terrain.grid;
        let mut s = 0;
        for iy in 40..60 {
            for ix in 100..120 {
                let lap = 4 * g.at(ix, iy)
                    - g.at(ix + 1, iy)
                    - g.at(ix - 1, iy)
                    - g.at(ix, iy + 1)
                    - g.at(ix, iy - 1);
                s += lap.abs();
            }
        }
        s
    };
    let mut w2 = shaped(6);
    w2.submit(ground(Edit::Raise, 300, -400, 12, 4_000))
        .unwrap();
    let r0 = rough(&w2);
    let g = &w2.terrain.grid;
    let p = g.pos(110, 50);
    w2.submit(Command::ShapeGround {
        kind: Edit::Smooth,
        at: p,
        radius_m: 150,
        amount_mm: 0,
    })
    .unwrap();
    assert!(rough(&w2) < r0, "{} vs {r0}", rough(&w2));
    // The earth moved is the change in height over each 10 m square.
    let mut w3 = shaped(6);
    let old = w3.terrain.grid.h.clone();
    w3.submit(ground(Edit::Raise, 400, 250, 30, 2_000)).unwrap();
    let sum: i64 = old
        .iter()
        .zip(w3.terrain.grid.h.iter())
        .map(|(a, b)| (*b as i64 - *a as i64).abs())
        .sum();
    assert_eq!(w3.terrain.edits[0].moved_m3, sum * 100 / 1000);
}

#[test]
fn earthworks_are_refused_where_things_stand_and_priced_where_they_are_not() {
    let g = regiongen::generate(52).unwrap();
    let mut w = g.w.clone();
    let refused = |w: &mut World, c: Command, want: &str| {
        let n = w.terrain.edits.len();
        let e = w.submit(c).unwrap_err();
        assert!(e.contains(want), "{e} (wanted {want})");
        assert_eq!(w.terrain.edits.len(), n);
    };
    // On a house.
    let f = w.graph.footprints.iter().find(|f| {
        w.buildings[f.building.index()]
            .name
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_digit())
    });
    let f = f.unwrap().clone();
    let mid = PosMm::new((f.min.x + f.max.x) / 2, (f.min.y + f.max.y) / 2, 0);
    refused(
        &mut w,
        ground(Edit::Raise, mid.x / 1000, mid.y / 1000, 10, 500),
        "would tilt it",
    );
    // On a street (a node of one, away from any house: the brush reaches
    // the street first).
    let e = w
        .graph
        .edges
        .iter()
        .find(|e| !e.removed && e.kind == crate::geo::EdgeKind::Street && e.road.is_some())
        .unwrap();
    let p = w.graph.node(e.a).pos;
    let c = ground(Edit::Raise, p.x / 1000, p.y / 1000, 10, 500);
    let why = w.submit(c).unwrap_err();
    assert!(
        why.contains("runs there") || why.contains("would tilt it"),
        "{why}"
    );
    // In the brook's valley.
    let b = w.water.brooks[0].points[4];
    refused(
        &mut w,
        ground(Edit::Lower, b.x / 1000, b.y / 1000, 20, 500),
        "shapes its own valley",
    );
    // Past the edge.
    let r = w.terrain.recipe.clone().unwrap();
    refused(
        &mut w,
        ground(
            Edit::Raise,
            r.from.x / 1000 + 20,
            r.from.y / 1000 + 200,
            30,
            500,
        ),
        "past the edge",
    );
    // Sizes.
    refused(&mut w, ground(Edit::Raise, 0, 0, 9, 500), "reach");
    refused(
        &mut w,
        ground(Edit::Raise, 0, 0, 30, 50),
        "raised or lowered",
    );
    refused(&mut w, ground(Edit::Level, 0, 0, 30, 50), "takes no height");
    // Not above any English hill, nor far below the sea.
    let mut hill = w.clone();
    hill.terrain.grid.h = std::sync::Arc::new(vec![995_000; hill.terrain.grid.len()]);
    let spot0 = open_spot(&hill, 25);
    let e = hill
        .submit(ground(
            Edit::Raise,
            spot0.x / 1000,
            spot0.y / 1000,
            25,
            6_000,
        ))
        .unwrap_err();
    assert!(e.contains("higher than any hill"), "{e}");
    let mut fen = w.clone();
    fen.terrain.grid.h = std::sync::Arc::new(vec![-8_000; fen.terrain.grid.len()]);
    let e = fen
        .submit(ground(
            Edit::Lower,
            spot0.x / 1000,
            spot0.y / 1000,
            25,
            3_000,
        ))
        .unwrap_err();
    assert!(e.contains("below the sea"), "{e}");
    // Open ground: find a spot clear of everything and dig it.
    let spot = (0..200)
        .map(|k| {
            let p = PosMm::new(
                r.from.x + 300_000 + (k % 20) * 60_000,
                r.from.y + 300_000 + (k / 20) * 150_000,
                0,
            );
            ground(Edit::Raise, p.x / 1000, p.y / 1000, 25, 1_500)
        })
        .find(|c| {
            let Command::ShapeGround {
                kind,
                at,
                radius_m,
                amount_mm,
            } = c
            else {
                unreachable!()
            };
            w.ground_edit(*kind, *at, *radius_m, *amount_mm).is_ok()
        })
        .expect("some open ground");
    let projects = w.works.projects.len();
    w.submit(spot).unwrap();
    let e = w.terrain.edits.last().unwrap().clone();
    assert!(e.moved_m3 > 0);
    let pr = &w.works.projects[projects];
    assert_eq!(pr.what, format!("earthworks ({} m³)", e.moved_m3));
    assert_eq!(pr.p, e.moved_m3 * EARTH_P_PER_M3);
}

#[test]
fn the_land_changes_nothing_else_yet() {
    let p = regiongen::plan(52).unwrap();
    let mut a = regiongen::build(p.clone());
    let mut b = regiongen::build_flat(p);
    assert!(a.w.shaped() && !b.w.shaped());
    assert!(
        a.refused.is_empty() && b.refused.is_empty(),
        "{:?} {:?}",
        a.refused,
        b.refused
    );
    let end = a.w.tick + TICKS_PER_DAY;
    a.w.run_until(end);
    b.w.run_until(end);
    assert_eq!(
        a.w.hash_without(&["terrain", "journal"]),
        b.w.hash_without(&["terrain", "journal"])
    );
    assert_ne!(a.w.state_hash(), b.w.state_hash());
}

#[test]
fn the_journal_makes_the_same_ground_again() {
    let mut g = regiongen::generate(52).unwrap();
    let r = g.w.terrain.recipe.clone().unwrap();
    // Some open ground to raise.
    let open = (0..400)
        .map(|k| {
            PosMm::new(
                r.from.x + 200_000 + (k % 20) * 70_000,
                r.from.y + 200_000 + (k / 20) * 90_000,
                0,
            )
        })
        .find(|p| g.w.ground_edit(Edit::Raise, *p, 20, 1_000).is_ok())
        .expect("open ground");
    g.w.submit(Command::ShapeGround {
        kind: Edit::Raise,
        at: open,
        radius_m: 20,
        amount_mm: 1_000,
    })
    .unwrap();
    let again = crate::regiongen_report::replay(52, &g.w);
    assert_eq!(again.terrain, g.w.terrain);
    assert_eq!(again.state_hash(), g.w.state_hash());
}

#[test]
fn the_panels_say_how_the_ground_lies() {
    let g = regiongen::generate(52).unwrap();
    let w = &g.w;
    // A house: its height, how much the ground falls across it, and where
    // the rain off it goes.
    let f = &w.graph.footprints[w.graph.footprints.len() / 2];
    let lines = w.building_ground_lines(f.building);
    assert!(
        lines[0].starts_with("Stands ") && lines[0].contains(" above sea level"),
        "{lines:?}"
    );
    assert!(lines[1].contains("Rye Brook"), "{lines:?}");
    // A street: how much it climbs and its steepest stretch.
    let e = w
        .graph
        .edges
        .iter()
        .find(|e| {
            !e.removed && e.road.is_some() && w.way_gradient(e.id).is_some_and(|g| g.0 >= LEVEL_PM)
        })
        .unwrap();
    let lines = w.way_lines(e.id);
    assert!(
        lines
            .iter()
            .any(|l| (l.starts_with("Climbs") || l.starts_with("Falls"))
                && l.contains("steepest 1 in ")),
        "{lines:?}"
    );
    // A bridge is off the ground: no gradient.
    let bridge = w
        .graph
        .edges
        .iter()
        .find(|e| !e.removed && (w.graph.node(e.a).pos.z > 0 || w.graph.node(e.b).pos.z > 0));
    if let Some(b) = bridge {
        assert!(w.way_gradient(b.id).is_none());
    }
    // Words.
    assert_eq!(gradient_words(40), "1 in 25");
    assert_eq!(gradient_words(3), "level");
    assert_eq!(gradient_words(-100), "1 in 10");
    // Flat maps say nothing.
    let flat_w = World::blank(1);
    assert!(flat_w.building_ground_lines(BuildingId(0)).is_empty());
}

/// Every height under anything built (building corners and middles, ways
/// and the railway every 2.5 m).
fn ground_under_everything(w: &World) -> Vec<i64> {
    let mut v = Vec::new();
    for f in &w.graph.footprints {
        let (a, b) = w.ground_under(f);
        v.push(a);
        v.push(b);
        for c in corners(f) {
            v.push(w.ground_mm(c));
        }
    }
    let mut lines: Vec<(PosMm, PosMm)> = w
        .graph
        .edges
        .iter()
        .filter(|e| !e.removed)
        .map(|e| (w.graph.node(e.a).pos, w.graph.node(e.b).pos))
        .collect();
    lines.extend(w.line_points().windows(2).map(|s| (s[0], s[1])));
    for (a, b) in lines {
        let len = flat(a).dist_mm(flat(b));
        let steps = (len / 2_500).max(1);
        for k in 0..=steps {
            v.push(w.ground_mm(flat(a).lerp(flat(b), k, steps)));
        }
    }
    v
}

#[test]
fn review_an_accepted_earthwork_moves_no_ground_under_anything_built() {
    // Heights between grid points are read off the four around them, so
    // a grid point raised inside the circle moves the ground up to a cell's
    // diagonal beyond it. Try edits just clear of houses, streets and the
    // railway: any accepted must leave the ground under them as it was.
    let g = regiongen::generate(52).unwrap();
    let base = g.w;
    let before = ground_under_everything(&base);
    let mut tried = 0;
    let mut accepted = 0;
    for f in base.graph.footprints.iter().step_by(7) {
        let mid = PosMm::new((f.min.x + f.max.x) / 2, (f.min.y + f.max.y) / 2, 0);
        let half = flat(f.min).dist_mm(flat(f.max)) / 2;
        for (dx, dy) in NEIGHBOURS {
            for (radius_m, past) in [10u32, 20]
                .into_iter()
                .flat_map(|r| [1_500, 8_000, REACH_MM + 500].map(|p| (r, p)))
            {
                let off = half + radius_m as i64 * 1000 + past;
                let len = if dx != 0 && dy != 0 { 1414 } else { 1000 };
                let at = PosMm::new(
                    mid.x + dx * off * 1000 / len,
                    mid.y + dy * off * 1000 / len,
                    0,
                );
                tried += 1;
                let mut w = base.clone();
                if w.submit(ground(
                    Edit::Raise,
                    at.x / 1000,
                    at.y / 1000,
                    radius_m,
                    5_000,
                ))
                .is_ok()
                {
                    accepted += 1;
                    assert_eq!(
                        ground_under_everything(&w),
                        before,
                        "a raise of {radius_m} m at {at:?} moved ground under something built"
                    );
                }
            }
        }
    }
    assert!(
        tried > 1_500 && accepted > 0,
        "{accepted} of {tried} accepted"
    );
}

#[test]
fn review_a_wider_valley_of_a_farther_brook_is_still_its_valley() {
    // Two brooks 150 m apart: a narrow one (2 m meadow) and a wide one
    // (60 m meadow). A point 60 m from the narrow one and 70 m from the
    // wide one is outside the narrow valley but inside the wide one.
    let mut w = World::blank(11);
    let line = |x: i64| -> Vec<PosMm> {
        (0..=4)
            .map(|k| PosMm::new(x, 400_000 - k * 200_000, 0))
            .collect()
    };
    w.submit(Command::AddBrook {
        name: "Narrow Brook".into(),
        points: line(-60_000),
        width_mm: 2_000,
        bank_mm: 500,
        meadow_mm: 2_000,
        catchment_ha: 300,
        fall_mm_per_km: 2_000,
    })
    .unwrap();
    w.submit(Command::AddBrook {
        name: "Wide Brook".into(),
        points: line(70_000),
        width_mm: 4_000,
        bank_mm: 800,
        meadow_mm: 60_000,
        catchment_ha: 2_000,
        fall_mm_per_km: 2_000,
    })
    .unwrap();
    w.submit(land(-600, -600, 600, 600, 25)).unwrap();
    let wide = &w.water.brooks[1];
    assert!(wide.valley_half_mm() > 70_000);
    let p = PosMm::new(0, 0, 0);
    let datum = w.terrain.recipe.as_ref().unwrap().datum_mm;
    let along = 400_000;
    let want = bed_mm(wide, datum, along) + wide.ground_at(70_000).unwrap();
    assert_eq!(w.valley_at(p), Some(1));
    assert_eq!(w.ground_mm(p), want);
    // And earthworks keep out of it.
    let e = w.submit(ground(Edit::Raise, 0, 0, 10, 1_000)).unwrap_err();
    assert!(e.contains("shapes its own valley"), "{e}");
    // Rain there runs into the wide brook's valley, with no hollow
    // anywhere.
    assert!(!w.drains().iter().any(|d| matches!(d, Drain::Hollow(..))));
}

#[test]
fn review_earthworks_keep_every_point_within_the_height_limits() {
    let mut w = shaped(6);
    let at = open_spot(&w, 25);
    // Sloping ground: the middle at -5 m, a grid point a cell away at -8 m.
    let n = w.terrain.grid.len();
    let mut h = vec![-5_000i32; n];
    let g = w.terrain.grid.clone();
    let ix = ((at.x - g.x0) / CELL_MM) as usize;
    let iy = ((at.y - g.y0) / CELL_MM) as usize;
    for (i, v) in h.iter_mut().enumerate() {
        let (x, y) = (i % g.nx, i / g.nx);
        if x.abs_diff(ix) <= 2 && y.abs_diff(iy) <= 2 && x.abs_diff(ix) + y.abs_diff(iy) >= 2 {
            *v = -8_000;
        }
    }
    let middle = flat(g.pos(ix, iy));
    w.terrain.grid.h = std::sync::Arc::new(h);
    assert_eq!(w.terrain.grid.land(middle.x, middle.y), -5_000);
    let e = w
        .submit(Command::ShapeGround {
            kind: Edit::Lower,
            at: middle,
            radius_m: 25,
            amount_mm: 5_000,
        })
        .unwrap_err();
    assert!(e.contains("below the sea"), "{e}");
    // The same for raising near the top: the middle ends at 999 m, a
    // point a cell's diagonal away past 1,000 m.
    let mut h = vec![995_000i32; n];
    for (i, v) in h.iter_mut().enumerate() {
        let (x, y) = (i % g.nx, i / g.nx);
        if x.abs_diff(ix) <= 2 && y.abs_diff(iy) <= 2 && x.abs_diff(ix) + y.abs_diff(iy) >= 2 {
            *v = 999_000;
        }
    }
    w.terrain.grid.h = std::sync::Arc::new(h);
    let e = w
        .submit(Command::ShapeGround {
            kind: Edit::Raise,
            at: middle,
            radius_m: 25,
            amount_mm: 4_000,
        })
        .unwrap_err();
    assert!(e.contains("higher than any hill"), "{e}");
}
