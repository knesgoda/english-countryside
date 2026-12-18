//! Section 77: water on ground with height (ADR-0003 phase 2).
//! `ec_headless ponds`.

use crate::acceptance::Check;
use crate::geo::EdgeKind;
use crate::model::PlaceKind;
use crate::ponds::HOLLOW;
use crate::regiongen;
use crate::terrain::Edit;
use crate::terrain_report::Picture;
use crate::water::fmt_m;
use crate::weather::Sky;
use crate::world::{Command, World};
use ec_sim_core::time::TICKS_PER_DAY;
use ec_sim_core::PosMm;
use std::time::Instant;

/// Regions compared with their flat twins.
pub const SEEDS: std::ops::RangeInclusive<u64> = 1..=10;
/// Budgets (this container): working the hollows out again for seed 52's
/// land and for the largest land allowed (8 by 8 km).
pub const LIE_MS: u128 = 1_000;
pub const LARGEST_MS: u128 = 15_000;

#[derive(Clone, Debug, Default)]
pub struct PondsReport {
    pub checks: Vec<Check>,
    pub samples: Vec<String>,
    pub timings: Vec<String>,
    pub picture: Picture,
    pub caption: String,
}

impl PondsReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(rep: &mut PondsReport, name: &str, pass: bool, detail: impl Into<String>) {
    rep.checks.push(Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    });
}

pub fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

/// The pit dug in the scenes below.
pub const PIT: (i64, i64) = (400, 300);

/// A blank map with a brook (as the region generator lays one), its land
/// shaped.
pub fn shaped(seed: u64) -> World {
    let mut w = World::blank(seed);
    w.trace_enabled = true;
    w.submit(Command::AddBrook {
        name: "Mill Brook".into(),
        points: (0..=8)
            .map(|k| PosMm::new(-200_000 + (k % 3) * 15_000, 800_000 - k * 200_000, 0))
            .collect(),
        width_mm: 3_000,
        bank_mm: 700,
        meadow_mm: 20_000,
        catchment_ha: 1_200,
        fall_mm_per_km: 2_000,
    })
    .expect("the brook");
    w.submit(Command::ShapeLand {
        from: m(-800, -900),
        to: m(800, 900),
        relief_m: 25,
    })
    .expect("the land");
    w
}

pub fn dig(w: &mut World, at: PosMm, radius_m: u32, amount_mm: u32) -> Result<String, String> {
    w.submit(Command::ShapeGround {
        kind: Edit::Lower,
        at,
        radius_m,
        amount_mm,
    })
}

pub fn weather(w: &mut World, sky: Sky, days: u64) {
    if !w.weather.on {
        w.submit(Command::SetWeather { on: true }).expect("weather");
    }
    w.submit(Command::HoldWeather { sky: Some(sky) })
        .expect("held");
    let end = w.tick + days * TICKS_PER_DAY;
    w.run_until(end);
}

/// A pit 80 m across dug 4 m deep, a street through it and a cottage in
/// it, flood harm on (dry).
pub fn pit_street() -> World {
    let mut w = shaped(4);
    dig(&mut w, m(PIT.0, PIT.1), 40, 4_000).expect("the pit");
    w.submit(Command::BuildRoad {
        a: m(PIT.0 - 70, PIT.1),
        b: m(PIT.0 + 70, PIT.1),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .expect("Pit Lane");
    w.submit(Command::PlaceBuildingAt {
        def: "ec.cottage".into(),
        front: m(PIT.0, PIT.1 + 6),
        face_x: 0,
        face_y: -1,
    })
    .expect("the cottage");
    w.submit(Command::SetFloodHarm { on: true })
        .expect("harm on");
    w
}

/// The scene for pictures: the pit street after a day of heavy rain.
pub fn show_pit() -> World {
    let mut w = pit_street();
    weather(&mut w, Sky::HeavyRain, 1);
    w.submit(Command::HoldWeather {
        sky: Some(Sky::Clear),
    })
    .expect("clear");
    w
}

/// The scene for pictures: Mill Brook 0.3 m over the top of its valley.
pub fn show_brim() -> World {
    let mut w = shaped(6);
    let b = &mut w.water.brooks[0];
    b.depth_mm = b.plain_mm() + 300;
    w.brim_update();
    w
}

fn replay(seed: u64, w: &World) -> World {
    let mut again = World::blank(seed);
    for j in &w.journal {
        again.run_until(j.tick);
        let _ = again.submit(j.command.clone());
    }
    again.run_until(w.tick);
    again
}

fn balance(w: &World) -> (i64, i64) {
    let p = &w.ponds;
    let held: i64 = p.held.iter().map(|h| h.ml).sum();
    (p.in_ml + p.flood_ml - p.soaked_ml - p.spilled_ml, held)
}

fn m3(ml: i64) -> String {
    format!("{} m³", ml / 1_000_000)
}

pub fn run() -> PondsReport {
    let mut rep = PondsReport::default();

    // 1. Untouched land: no hollows, and the water stands exactly where it
    //    stood on flat land.
    let (mut hollows, mut mismatches, mut points, mut beyond) = (0usize, 0usize, 0usize, 0usize);
    let mut slowest = 0u128;
    for seed in SEEDS {
        let Some(plan) = regiongen::plan(seed) else {
            continue;
        };
        let mut a = regiongen::build(plan.clone()).w;
        let mut b = regiongen::build_flat(plan).w;
        let t = Instant::now();
        a.lie_rebuild();
        slowest = slowest.max(t.elapsed().as_millis());
        hollows += a.lie.hollows.len();
        let r = a.terrain.recipe.clone().expect("shaped");
        for v in [&mut a, &mut b] {
            for k in 0..v.water.brooks.len() {
                let br = &mut v.water.brooks[k];
                br.depth_mm = br.plain_mm() - 100;
            }
            v.brim_update();
        }
        beyond += a.lie.brim.iter().filter(|c| **c != 0).count();
        for k in 0..2_500i64 {
            let p = PosMm::new(
                r.from.x + (k % 50) * (r.to.x - r.from.x) / 50,
                r.from.y + (k / 50) * (r.to.y - r.from.y) / 50,
                0,
            );
            points += 1;
            if a.water_at(p) != b.water_at(p) {
                mismatches += 1;
            }
        }
    }
    check(
        &mut rep,
        "Untouched land has no hollows and floods exactly as flat land did",
        hollows == 0 && mismatches == 0 && beyond == 0 && points > 0,
        format!(
            "{} regions, the brooks 0.1 m below the top of their valleys: {hollows} hollows, {mismatches} of {points} points with different water, {beyond} points flooded beyond a valley top"
            , SEEDS.count()
        ),
    );

    // 2. The shaped region and its flat twin run the same (rain included).
    let plan = regiongen::plan(52).expect("seed 52");
    let mut a = regiongen::build(plan.clone()).w;
    let mut b = regiongen::build_flat(plan).w;
    for v in [&mut a, &mut b] {
        if !v.weather.on {
            v.submit(Command::SetWeather { on: true }).expect("weather");
        }
        let end = v.tick + 7 * TICKS_PER_DAY;
        v.run_until(end);
    }
    let same = a.hash_without(&["terrain", "journal"]) == b.hash_without(&["terrain", "journal"]);
    check(
        &mut rep,
        "Seed 52 and its flat twin run a week of weather the same",
        same && a.ponds == Default::default(),
        format!(
            "hash without the land and the journal {}; no water held in hollows: {}",
            if same { "equal" } else { "DIFFERS" },
            a.ponds == Default::default()
        ),
    );
    let t = Instant::now();
    a.lie_rebuild();
    let lie_52 = t.elapsed().as_millis();

    // 3. Rain fills a dug pit.
    let mut w = pit_street();
    let h = w.lie.hollows.first().cloned().unwrap_or_default();
    let dry = w.pond_at(h.at) == 0;
    rep.samples.extend(w.pond_lines());
    weather(&mut w, Sky::HeavyRain, 1);
    let deep = w.pond_at(h.at);
    let level = w.lie.level.first().copied().flatten();
    let flat_level = [m(395, 298), m(405, 303), m(400, 290), m(410, 300)]
        .iter()
        .filter(|p| w.pond_at(**p) > 0)
        .all(|p| Some(w.pond_at(*p) + w.terrain.grid.land(p.x, p.y)) == level);
    rep.samples.extend(w.pond_lines());
    check(
        &mut rep,
        "A day of heavy rain gathers in a pit dug 4 m deep",
        w.lie.hollows.len() == 1 && dry && deep > 500 && flat_level,
        format!(
            "{} grid points, {} deep to its rim, {} of land draining to it, holding up to {}; dry before, {} deep at the bottom after a day of heavy rain ({} held), the water level wherever it stands",
            h.cells.len(),
            fmt_m(h.spill_mm - h.floor_mm),
            format_args!("{} m²", h.catch_m2),
            m3(h.capacity_ml()),
            fmt_m(deep),
            m3(w.held_ml(h.key))
        ),
    );

    // 4. The street through it closes and the cottage in it floods.
    let street = w.lie.ways.first().map(|x| x.edge);
    let shut = street.and_then(|e| w.water.closed.iter().find(|c| c.0 == e).copied());
    let closure = street.and_then(|e| w.water.closures.iter().find(|c| c.edge == e).cloned());
    let home = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::Home)
        .map(|p| p.id);
    let floor = home.map_or(0, |p| w.water_over_floor(p));
    let reason = street
        .and_then(|e| w.flooded_reason(&[e], crate::geo::Mode::Car))
        .unwrap_or_default();
    rep.samples.push(reason.clone());
    rep.samples
        .extend(w.water_lines().into_iter().filter(|l| l.contains("closed")));
    check(
        &mut rep,
        "The street through the pit closes and the cottage in it floods",
        shut.is_some_and(|c| c.1 & crate::geo::WATER_WHEELS != 0)
            && closure.is_some_and(|c| c.brook == HOLLOW)
            && floor > 0,
        format!(
            "{}; closed to everyone; {} of water over the cottage's floor",
            reason,
            fmt_m(floor)
        ),
    );

    // 5. Full, it spills over and stands no higher.
    weather(&mut w, Sky::HeavyRain, 3);
    let full = w.lie.level.first().copied().flatten() == Some(h.spill_mm)
        && w.held_ml(h.key) == h.capacity_ml();
    let logged = w
        .trace
        .iter()
        .any(|l| l.contains("is full and spilling over"));
    check(
        &mut rep,
        "Full to its rim it spills over and rises no higher",
        full && logged && w.ponds.spilled_ml > 0,
        format!(
            "after 3 more days: level at the rim ({} above its floor), {} spilled on downhill",
            fmt_m(h.spill_mm - h.floor_mm),
            m3(w.ponds.spilled_ml)
        ),
    );

    // 6. Dry weather: it soaks away 10 mm a day.
    let before = w.lie.level.first().copied().flatten().unwrap_or(0);
    weather(&mut w, Sky::Clear, 10);
    let after = w.lie.level.first().copied().flatten().unwrap_or(0);
    check(
        &mut rep,
        "Dry weather lets it soak away through its floor",
        (90..=110).contains(&(before - after)),
        format!(
            "10 dry days: down {} (10 mm a day under the water: no evaporation yet)",
            fmt_m(before - after)
        ),
    );
    let (acc, held) = balance(&w);
    let inv = w.check_invariants();
    check(
        &mut rep,
        "Every drop accounted for",
        acc == held && inv.is_empty(),
        format!(
            "ran in {}, soaked away {}, spilled {}, held {}; {} invariant breaches",
            m3(w.ponds.in_ml),
            m3(w.ponds.soaked_ml),
            m3(w.ponds.spilled_ml),
            m3(held),
            inv.len()
        ),
    );

    // 7. A brook over the top of its valley.
    let mut f = shaped(6);
    let b0 = f.water.brooks[0].clone();
    let spot = (0..300)
        .map(|k| PosMm::new(-200_000 + k * 1_000, -100_000, 0))
        .find(|p| f.ground_edit(Edit::Lower, *p, 30, 8_000).is_ok())
        .expect("room to dig");
    let far = PosMm::new(spot.x + 60_000, spot.y, 0);
    let _ = dig(&mut f, far, 30, 8_000);
    let mut near = f.clone();
    let _ = dig(&mut near, spot, 30, 8_000);
    let over = 200;
    for v in [&mut f, &mut near] {
        v.water.brooks[0].depth_mm = b0.plain_mm() + over;
        v.brim_update();
    }
    let top = b0.valley_half_mm();
    let edge = (0..200)
        .map(|k| PosMm::new(-200_000 + k * 1_000, 0, 0))
        .find(|p| crate::water::to_line(&b0, *p) > top + 3_000)
        .expect("beyond the top");
    let spread = f.lie.brim.iter().filter(|c| **c != 0).count();
    let edge_wet = f.water_at(edge);
    let far_dry = f.water_from(0, far) == 0;
    let near_wet = near.water_from(0, spot);
    check(
        &mut rep,
        "A brook over the top of its valley spreads onto low land, not past higher ground",
        spread > 0 && edge_wet > 0 && far_dry && near_wet > 5_000,
        format!(
            "{} over the valley top: {spread} grid points beyond it under water, {} just past the top; a pit 8 m deep behind 60 m of higher land stays dry, one dug at the valley's edge fills ({} deep)",
            fmt_m(over),
            fmt_m(edge_wet),
            fmt_m(near_wet)
        ),
    );
    rep.samples.extend(
        f.trace
            .iter()
            .filter(|l| l.contains("over the top"))
            .cloned(),
    );
    near.water.brooks[0].depth_mm = b0.plain_mm() - 10;
    near.brim_update();
    let left = near.pond_at(spot);
    check(
        &mut rep,
        "The flood leaves its water in the pit when the brook goes down",
        left > 5_000 && near.water_from(0, spot) == 0 && near.ponds.flood_ml > 0,
        format!(
            "back inside its valley: {} left standing in the pit ({} from the brook)",
            fmt_m(left),
            m3(near.ponds.flood_ml)
        ),
    );

    // 8. Saves and the journal.
    let s = w.save_string();
    let back = World::load_string(&s);
    let again = replay(4, &w);
    let ok = back
        .as_ref()
        .is_ok_and(|b| b.state_hash() == w.state_hash() && b.lie == w.lie)
        && again.state_hash() == w.state_hash();
    let chunk = crate::ponds::save_chunk(&w).len();
    check(
        &mut rep,
        "The water held comes back from a save, and the journal makes it again",
        ok && chunk < 200,
        format!(
            "same hash after loading and after replaying {} commands; the ponds chunk is {chunk} bytes",
            w.journal.len()
        ),
    );

    // 9. Speed.
    let mut big = World::blank(9);
    big.submit(Command::ShapeLand {
        from: m(-4_000, -4_000),
        to: m(4_000, 4_000),
        relief_m: 40,
    })
    .expect("8 km");
    let t = Instant::now();
    big.lie_rebuild();
    let largest = t.elapsed().as_millis();
    let mut stepper = pit_street();
    weather(&mut stepper, Sky::HeavyRain, 1);
    let t = Instant::now();
    let end = stepper.tick + 7 * TICKS_PER_DAY;
    stepper.run_until(end);
    let week = t.elapsed().as_millis();
    rep.timings.push(format!(
        "Working the hollows out again: seed 52 {lie_52} ms (slowest of {} regions {slowest} ms); the largest land (801 x 801 points) {largest} ms",
        SEEDS.count()
    ));
    rep.timings.push(format!(
        "A week of the pit street, heavy rain held: {week} ms"
    ));
    check(
        &mut rep,
        "Fast enough to work out again after every earthwork",
        lie_52 <= LIE_MS && slowest <= LIE_MS && largest <= LARGEST_MS,
        format!(
            "seed 52: {lie_52} ms, slowest region {slowest} ms (budget {LIE_MS}); 8 by 8 km: {largest} ms (budget {LARGEST_MS})"
        ),
    );

    let shown = show_pit();
    let (pic, caption) = picture(&shown, m(PIT.0, PIT.1), 120_000);
    rep.picture = pic;
    rep.caption = caption;
    rep
}

/// The ground round `centre` from above, `half` mm each way, half a
/// metre a pixel: green to brown by height, water blue (darker deeper),
/// ways grey, buildings red.
pub fn picture(w: &World, centre: PosMm, half: i64) -> (Picture, String) {
    let mm_px = 500;
    let n = (2 * half / mm_px) as u32;
    let mut rgb = Vec::with_capacity((n * n * 3) as usize);
    let (mut lo, mut hi) = (i64::MAX, i64::MIN);
    for py in 0..n as i64 {
        for px in 0..n as i64 {
            let p = PosMm::new(
                centre.x - half + px * mm_px,
                centre.y + half - py * mm_px,
                0,
            );
            let g = w.ground_mm(p);
            lo = lo.min(g);
            hi = hi.max(g);
        }
    }
    let span = (hi - lo).max(1);
    for py in 0..n as i64 {
        for px in 0..n as i64 {
            let p = PosMm::new(
                centre.x - half + px * mm_px,
                centre.y + half - py * mm_px,
                0,
            );
            let water = w.water_at(p);
            let on_way = w.graph.edges.iter().any(|e| {
                !e.removed && {
                    let (a, b) = (w.graph.node(e.a).pos, w.graph.node(e.b).pos);
                    let (q, _, _) = crate::geo::closest_on_segment(p, a, b);
                    q.dist_mm(p) < 2_500
                }
            });
            let in_building = w.graph.footprints.iter().any(|f| f.contains(p));
            let c = if in_building {
                [170, 60, 50]
            } else if water > 0 {
                let d = water.min(3_000);
                [
                    (70 - d * 40 / 3_000) as u8,
                    (110 - d * 50 / 3_000) as u8,
                    (140 - d * 40 / 3_000) as u8,
                ]
            } else if on_way {
                [120, 118, 110]
            } else {
                let t = (w.ground_mm(p) - lo) * 255 / span;
                [
                    (90 + t * 70 / 255) as u8,
                    (130 + t * 20 / 255) as u8,
                    (60 + t * 20 / 255) as u8,
                ]
            };
            rgb.extend_from_slice(&c);
        }
    }
    let caption = format!(
        "{} m square round ({}, {}), half a metre a pixel; ground {} to {} above sea level (darker is lower); water blue, darker deeper; ways grey; buildings red",
        2 * half / 1000,
        centre.x / 1000,
        centre.y / 1000,
        fmt_m(lo),
        fmt_m(hi)
    );
    (
        Picture {
            width: n,
            height: n,
            rgb,
        },
        caption,
    )
}

pub fn markdown(r: &PondsReport, build: &str, wall: &str, picture: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 77: water on ground with height (ADR-0003 phase 2)\n\nBuild {build}, {wall}. {pass}/{} checks pass.\n\n",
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
    s.push_str("\n## Timings (this container)\n\n");
    for t in &r.timings {
        s.push_str(&format!("- {t}\n"));
    }
    s.push_str("\n## What the game says\n\n");
    for l in &r.samples {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str(&format!(
        "\n## Picture\n\n![The pit after a day of heavy rain]({picture})\n\n{}\n",
        r.caption
    ));
    s
}
