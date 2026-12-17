//! Section 73 report: ground with height (ADR-0003 phase 1, "terrain
//! first"): `ec_headless terrain`. Twenty seeded regions shaped and
//! measured (the brook's valley, drainage, streets, homes, the railway),
//! earthworks made and refused, saves, the flat twin, speed, and a picture
//! of seed 52's ground.

use crate::acceptance::Check;
use crate::geo::EdgeKind;
use crate::model::PlaceKind;
use crate::regiongen;
use crate::terrain::{self, bed_mm, gradient_words, near_brook, Drain, Edit, Recipe, CELL_MM};
use crate::water::flat;
use crate::world::{Command, World};
use ec_sim_core::time::TICKS_PER_DAY;
use ec_sim_core::PosMm;
use std::collections::BTreeSet;
use std::time::Instant;

/// Regions shaped and measured.
pub const SEEDS: std::ops::RangeInclusive<u64> = 1..=20;
/// The region pictured and played with.
pub const SEED: u64 = 52;
/// Design targets (see the module note in `terrain.rs` and the section
/// doc): the steepest stretch of a street (thousandths: 1 in 10; highway
/// guidance: 8 to 10% "can be incorporated successfully" into a
/// carriageway, Kirklees highways guidance on gradients; Active Travel
/// England: short slopes for people on foot "not exceed 1 in 10") ...
pub const STREET_MAX_PM: i64 = 100;
/// ... the desirable most for ground people walk on (1 in 20, the same
/// sources), reported as a share of street length ...
pub const WALK_PM: i64 = 50;
/// ... and the ground falling across a home (mm).
pub const HOME_FALL_MM: i64 = 1_000;
/// The valley top may step this much (mm) from the valley side to the land.
pub const STEP_MM: i64 = 50;
/// Budgets (this container): shaping seed 52's land, opening its save,
/// one ground height, and shaping the largest land allowed.
pub const SHAPE_MS: u128 = 1_000;
pub const LOAD_MS: u128 = 1_000;
pub const QUERY_NS: u128 = 2_000;
pub const LARGEST_MS: u128 = 5_000;
/// Metres a pixel in the picture.
pub const M_PER_PX: i64 = 2;

#[derive(Clone, Debug, Default)]
pub struct SeedRow {
    pub seed: u64,
    pub relief_m: i64,
    pub datum_m: i64,
    pub lo_mm: i64,
    pub hi_mm: i64,
    pub street_p95_pm: i64,
    pub street_max_pm: i64,
    /// Thousandths of street length steeper than 1 in 20.
    pub steep_share_pm: i64,
    pub home_fall_p95: i64,
    pub home_fall_max: i64,
    pub homes: usize,
    pub rail_max_pm: i64,
    pub rail_rise_mm: i64,
    pub filled: u32,
    pub fill_max_mm: i64,
    pub hollows: usize,
    /// Thousandths of the land draining to the brook (the rest runs off
    /// the edge).
    pub to_brook_pm: i64,
    pub valley_mismatches: usize,
    pub valley_samples: usize,
    pub valley_step_mm: i64,
    pub below_plain_mm: i64,
    /// Grid points.
    pub points: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Picture {
    pub width: u32,
    pub height: u32,
    pub rgb: Vec<u8>,
}

#[derive(Clone, Debug, Default)]
pub struct TerrainReport {
    pub checks: Vec<Check>,
    pub rows: Vec<SeedRow>,
    pub samples: Vec<String>,
    pub timings: Vec<String>,
    pub findings: Vec<String>,
    pub picture: Picture,
    pub caption: String,
}

impl TerrainReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(r: &mut TerrainReport, name: &str, pass: bool, detail: String) {
    r.checks.push(Check {
        name: name.into(),
        pass,
        detail,
    });
}

fn pct(pm: i64) -> String {
    format!("{}.{}%", pm / 10, pm % 10)
}

fn m1(mm: i64) -> String {
    format!("{:.1} m", mm as f64 / 1000.0)
}

/// Steepest stretch (thousandths, 5 m steps), length steeper than
/// `WALK_PM` and length on the ground (mm) of a line lying on the ground.
fn along(w: &World, a: PosMm, b: PosMm) -> (i64, i64, i64) {
    let len = flat(a).dist_mm(flat(b));
    let steps = (len / 5_000).max(1);
    let run = (len / steps).max(1);
    let (mut steepest, mut steep_len) = (0, 0);
    let mut prev = w.ground_mm(a);
    for k in 1..=steps {
        let g = w.ground_mm(flat(a).lerp(flat(b), k, steps));
        let pm = (g - prev).abs() * 1000 / run;
        steepest = steepest.max(pm);
        if pm > WALK_PM {
            steep_len += run;
        }
        prev = g;
    }
    (steepest, steep_len, len)
}

fn percentile(v: &mut [i64], p: usize) -> i64 {
    if v.is_empty() {
        return 0;
    }
    v.sort();
    v[(v.len() * p / 100).min(v.len() - 1)]
}

/// Measure one shaped region.
pub fn measure(seed: u64, w: &World) -> SeedRow {
    let r = w.terrain.recipe.clone().unwrap_or_default();
    let g = &w.terrain.grid;
    let (lo, hi) = g.h.iter().fold((i64::MAX, i64::MIN), |(l, h), v| {
        (l.min(*v as i64), h.max(*v as i64))
    });
    // Streets on the ground.
    let mut steepest = Vec::new();
    let (mut steep_len, mut total) = (0i64, 0i64);
    for e in w
        .graph
        .edges
        .iter()
        .filter(|e| !e.removed && e.kind == EdgeKind::Street)
    {
        let (a, b) = (w.graph.node(e.a).pos, w.graph.node(e.b).pos);
        if a.z != 0 || b.z != 0 {
            continue;
        }
        let (s, sl, len) = along(w, a, b);
        steepest.push(s);
        steep_len += sl;
        total += len;
    }
    let street_max = steepest.iter().copied().max().unwrap_or(0);
    let street_p95 = percentile(&mut steepest, 95);
    // Homes.
    let mut falls: Vec<i64> = w
        .places
        .iter()
        .filter(|p| p.kind == PlaceKind::Home)
        .filter_map(|p| w.graph.footprints.iter().find(|f| f.building == p.building))
        .map(|f| {
            let (a, b) = w.ground_under(f);
            b - a
        })
        .collect();
    let homes = falls.len();
    let fall_max = falls.iter().copied().max().unwrap_or(0);
    let fall_p95 = percentile(&mut falls, 95);
    // The railway, where it lies on the ground.
    let pts = w.line_points();
    let mut rail_max = 0;
    for s in pts.windows(2).filter(|s| s[0].z == 0 && s[1].z == 0) {
        rail_max = rail_max.max(along(w, s[0], s[1]).0);
    }
    let rail_rise = match (pts.first(), pts.last()) {
        (Some(a), Some(b)) => w.ground_mm(*b) - w.ground_mm(*a),
        _ => 0,
    };
    // Drainage.
    let d = w.drains();
    let hollows = d.iter().filter(|x| matches!(x, Drain::Hollow(..))).count();
    let brook = d.iter().filter(|x| matches!(x, Drain::Brook(..))).count();
    // The valley: every 20 m along the brook, every metre across it out to
    // the valley top both ways; then the step over the top and the land
    // beyond (to 300 m) against the plain.
    let (mut mism, mut samples, mut step, mut below) = (0, 0, 0i64, 0i64);
    for b in &w.water.brooks {
        let half = b.valley_half_mm();
        for seg in b.points.windows(2) {
            let (a, c) = (flat(seg[0]), flat(seg[1]));
            let len = a.dist_mm(c).max(1);
            let (dx, dy) = (c.y - a.y, -(c.x - a.x));
            for k in 0..(len / 20_000).max(1) {
                let on = a.lerp(c, k, (len / 20_000).max(1));
                for side in [1i64, -1] {
                    let at = |off: i64| {
                        PosMm::new(
                            on.x + side * dx * off / len,
                            on.y + side * dy * off / len,
                            0,
                        )
                    };
                    for off in (0..half).step_by(1_000) {
                        let p = at(off);
                        let Some(n) = near_brook(&w.water.brooks, p) else {
                            continue;
                        };
                        let nb = &w.water.brooks[n.brook];
                        if let Some(up) = nb.ground_at(n.off_mm) {
                            samples += 1;
                            if w.ground_mm(p) != bed_mm(nb, r.datum_mm, n.along_mm) + up {
                                mism += 1;
                            }
                        }
                    }
                    step =
                        step.max((w.ground_mm(at(half + 10)) - w.ground_mm(at(half - 10))).abs());
                    for off in (half + 1_000..half + 300_000).step_by(10_000) {
                        let p = at(off);
                        let Some(n) = near_brook(&w.water.brooks, p) else {
                            continue;
                        };
                        let nb = &w.water.brooks[n.brook];
                        if nb.ground_at(n.off_mm).is_some() || !inside(&r, p) {
                            continue;
                        }
                        let plain = bed_mm(nb, r.datum_mm, n.along_mm) + nb.plain_mm();
                        below = below.max(plain - w.ground_mm(p));
                    }
                }
            }
        }
    }
    SeedRow {
        seed,
        relief_m: r.relief_mm / 1000,
        datum_m: r.datum_mm / 1000,
        lo_mm: lo,
        hi_mm: hi,
        street_p95_pm: street_p95,
        street_max_pm: street_max,
        steep_share_pm: steep_len * 1000 / total.max(1),
        home_fall_p95: fall_p95,
        home_fall_max: fall_max,
        homes,
        rail_max_pm: rail_max,
        rail_rise_mm: rail_rise,
        filled: g.filled,
        fill_max_mm: g.fill_max_mm,
        hollows,
        to_brook_pm: brook as i64 * 1000 / d.len().max(1) as i64,
        valley_mismatches: mism,
        valley_samples: samples,
        valley_step_mm: step,
        below_plain_mm: below,
        points: g.len(),
    }
}

fn inside(r: &Recipe, p: PosMm) -> bool {
    p.x >= r.from.x && p.y >= r.from.y && p.x <= r.to.x && p.y <= r.to.y
}

fn edit(kind: Edit, at: PosMm, radius_m: u32, amount_mm: u32) -> Command {
    Command::ShapeGround {
        kind,
        at,
        radius_m,
        amount_mm,
    }
}

/// Open ground in a shaped world where an edit of this size can be made.
pub fn open_ground(w: &World, radius_m: u32) -> Option<PosMm> {
    let r = w.terrain.recipe.as_ref()?;
    let step = 40_000;
    let nx = (r.to.x - r.from.x) / step;
    let ny = (r.to.y - r.from.y) / step;
    (0..nx * ny)
        .map(|k| PosMm::new(r.from.x + (k % nx) * step, r.from.y + (k / nx) * step, 0))
        .find(|p| w.ground_edit(Edit::Raise, *p, radius_m, 1_000).is_ok())
}

pub fn run() -> TerrainReport {
    let mut rep = TerrainReport::default();
    // 1. Twenty regions, each made twice.
    let mut hashes = BTreeSet::new();
    let mut same = true;
    let mut remade = true;
    let base = regiongen::generate(SEED).expect("seed 52");
    for seed in SEEDS.chain([SEED]) {
        let a = regiongen::generate(seed).expect("a plan");
        let b = regiongen::generate(seed).expect("a plan");
        same &= a.w.terrain.heights_hash == b.w.terrain.heights_hash
            && a.w.state_hash() == b.w.state_hash();
        let r = a.w.terrain.recipe.clone().expect("shaped");
        remade &= terrain::generate(&r, &a.w.water.brooks).hash() == a.w.terrain.heights_hash;
        hashes.insert(a.w.terrain.heights_hash);
        rep.rows.push(measure(seed, &a.w));
    }
    let n = rep.rows.len();
    check(
        &mut rep,
        "The same seed shapes the same land; other seeds other land",
        same && remade && hashes.len() == n,
        format!(
            "{n} regions generated twice: same heights and same world each time ({}); made again from the saved recipe alone: {}; {} different lands",
            if same { "yes" } else { "NO" },
            if remade { "the same" } else { "DIFFERENT" },
            hashes.len()
        ),
    );
    // 2. The valley.
    let mism: usize = rep.rows.iter().map(|r| r.valley_mismatches).sum();
    let samples: usize = rep.rows.iter().map(|r| r.valley_samples).sum();
    let step = rep.rows.iter().map(|r| r.valley_step_mm).max().unwrap_or(0);
    let below = rep.rows.iter().map(|r| r.below_plain_mm).max().unwrap_or(0);
    check(
        &mut rep,
        "Inside the brook's valley the ground is the brook's own",
        samples > 10_000 && mism == 0 && step <= STEP_MM && below <= STEP_MM,
        format!(
            "{samples} points across the valleys (every 20 m along, every metre across): {mism} differ from the bed, banks, meadow and valley side the water model uses; the valley top steps at most {step} mm into the land (allowed {STEP_MM}); land within 300 m beyond the valley stands at most {below} mm below the top (the plain the water model never floods)"
        ),
    );
    // 3. Drainage.
    let hollows: usize = rep.rows.iter().map(|r| r.hollows).sum();
    let filled: u32 = rep.rows.iter().map(|r| r.filled).sum();
    let fill_max = rep.rows.iter().map(|r| r.fill_max_mm).max().unwrap_or(0);
    let to_brook: Vec<i64> = rep.rows.iter().map(|r| r.to_brook_pm).collect();
    let points: usize = rep.rows.iter().map(|r| r.points).sum();
    check(
        &mut rep,
        "Rain falling anywhere finds a way down to the brook or off the land",
        hollows == 0,
        format!(
            "{} grid points over {n} regions: {hollows} end in a hollow; to the brook {} to {} of the land (the rest runs off the edge); hollows the noise left filled at {filled} points, by at most {} (then rising 1 mm a step)",
            points,
            pct(*to_brook.iter().min().unwrap_or(&0)),
            pct(*to_brook.iter().max().unwrap_or(&0)),
            m1(fill_max)
        ),
    );
    // 4. Streets and homes.
    let street_max = rep.rows.iter().map(|r| r.street_max_pm).max().unwrap_or(0);
    let steep_share = rep.rows.iter().map(|r| r.steep_share_pm).max().unwrap_or(0);
    let p95 = rep.rows.iter().map(|r| r.street_p95_pm).max().unwrap_or(0);
    check(
        &mut rep,
        "Streets can be walked and driven",
        street_max <= STREET_MAX_PM,
        format!(
            "steepest 5 m of any street in {n} regions: {} (allowed {}); 95% of streets no steeper than {} at their steepest; at most {} of a region's street length steeper than {} (the desirable most for ground people walk on)",
            gradient_words(street_max),
            gradient_words(STREET_MAX_PM),
            gradient_words(p95),
            pct(steep_share),
            gradient_words(WALK_PM)
        ),
    );
    let homes: usize = rep.rows.iter().map(|r| r.homes).sum();
    let fall = rep.rows.iter().map(|r| r.home_fall_max).max().unwrap_or(0);
    let fall95 = rep.rows.iter().map(|r| r.home_fall_p95).max().unwrap_or(0);
    check(
        &mut rep,
        "Homes stand on gentle ground",
        homes > 0 && fall <= HOME_FALL_MM,
        format!(
            "{homes} homes in {n} regions: the ground falls at most {} across one (allowed {}); 95% fall less than {}",
            m1(fall),
            m1(HOME_FALL_MM),
            m1(fall95)
        ),
    );
    // 5. Saves.
    let mut g52 = regiongen::generate(SEED).expect("seed 52");
    let open = open_ground(&g52.w, 25).expect("open ground");
    g52.w
        .submit(edit(Edit::Raise, open, 25, 1_500))
        .expect("raise");
    g52.w
        .submit(edit(Edit::Smooth, open, 30, 0))
        .expect("smooth");
    let save = g52.w.save_string();
    let t = Instant::now();
    let back = World::load_string(&save);
    let load_ms = t.elapsed().as_millis();
    let back_ok = back.as_ref().is_ok_and(|b| {
        b.state_hash() == g52.w.state_hash() && *b.terrain.grid.h == *g52.w.terrain.grid.h
    });
    let chunk = terrain::save_chunk(&g52.w);
    let mut damaged = g52.w.clone();
    damaged.terrain.heights_hash ^= 1;
    let refused = World::load_string(&damaged.save_string()).is_err();
    let flat_w = World::blank(SEED);
    let flat_ok = !crate::wet_report::has_part(&flat_w.save_string(), "terrain")
        && World::load_string(&flat_w.save_string())
            .is_ok_and(|b| !b.shaped() && b.ground_mm(open) == 0);
    check(
        &mut rep,
        "The land is saved small and comes back the same",
        back_ok && refused && flat_ok && chunk.len() < 400,
        format!(
            "seed {SEED} with two edits: opened {}, same world and every height; the land's part of the save is {} bytes (recipe, {} edits, heights hash) of {} KB; a save whose heights hash differently is {}; a world never shaped saves no land part and opens flat: {}",
            if back.is_ok() { "fine" } else { "WITH AN ERROR" },
            chunk.len(),
            g52.w.terrain.edits.len(),
            save.len() / 1024,
            if refused { "refused" } else { "OPENED" },
            if flat_ok { "yes" } else { "NO" }
        ),
    );
    // 6. Earthworks.
    let mut w = regiongen::generate(SEED).expect("seed 52").w;
    let before = w.terrain.clone();
    let spot = open_ground(&w, 40).expect("open ground");
    let mut notes = Vec::new();
    let mut ok = true;
    let h0 = w.terrain.grid.land(spot.x, spot.y);
    let pr0 = w.works.projects.len();
    let raise = w.submit(edit(Edit::Raise, spot, 40, 2_000));
    ok &= raise.is_ok() && w.terrain.grid.land(spot.x, spot.y) == h0 + 2_000;
    let m3 = w.terrain.edits.last().map_or(0, |e| e.moved_m3);
    let priced = w
        .works
        .projects
        .get(pr0)
        .is_some_and(|p| p.p == m3 * terrain::EARTH_P_PER_M3 && p.what.contains("earthworks"));
    ok &= priced;
    notes.push(format!(
        "raised 2.0 m at the middle of a 40 m circle: {m3} m³, £{} in the works book ({})",
        m3 * terrain::EARTH_P_PER_M3 / 100,
        if priced { "recorded" } else { "NOT RECORDED" }
    ));
    let lower = w.submit(edit(Edit::Lower, spot, 40, 2_000));
    let undone = lower.is_ok() && *w.terrain.grid.h == *before.grid.h;
    ok &= undone;
    notes.push(format!(
        "lowered the same: every height back as it was ({})",
        if undone { "yes" } else { "NO" }
    ));
    let lev = w.submit(edit(Edit::Level, spot, 40, 0));
    let mid = w.terrain.grid.land(spot.x, spot.y);
    let flat_enough = (-1..=1).all(|i| {
        (-1..=1).all(|j| {
            (w.terrain
                .grid
                .land(spot.x + i * CELL_MM, spot.y + j * CELL_MM)
                - mid)
                .abs()
                < 300
        })
    });
    ok &= lev.is_ok() && flat_enough;
    notes.push(format!(
        "levelled: the ground 10 m around the middle within 0.3 m of it ({})",
        if flat_enough { "yes" } else { "NO" }
    ));
    let smooth = w.submit(edit(Edit::Smooth, spot, 40, 0));
    ok &= smooth.is_ok();
    notes.push(format!(
        "smoothed: {}",
        match &smooth {
            Ok(_) => "made".to_string(),
            Err(e) => format!("REFUSED, {e}"),
        }
    ));
    // Refusals.
    let house = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::Home)
        .and_then(|p| w.graph.footprints.iter().find(|f| f.building == p.building))
        .map(|f| PosMm::new((f.min.x + f.max.x) / 2, (f.min.y + f.max.y) / 2, 0))
        .expect("a home");
    // A stretch of street with nothing else near (the lane between the
    // villages, a station road).
    let street = w
        .graph
        .edges
        .iter()
        .filter(|e| !e.removed && e.kind == EdgeKind::Street && e.road.is_some())
        .map(|e| {
            let (a, b) = (w.graph.node(e.a).pos, w.graph.node(e.b).pos);
            flat(a).lerp(flat(b), 1, 2)
        })
        .find(|p| {
            w.ground_edit(Edit::Raise, *p, 10, 1_000)
                .err()
                .is_some_and(|e| e.contains("runs there") && !e.contains("railway"))
        })
        .expect("a street");
    let brook = flat(w.water.brooks[0].points[4]);
    let rail = w.line_points()[0];
    let r = w.terrain.recipe.clone().expect("shaped");
    let edge = PosMm::new(r.from.x + 10_000, (r.from.y + r.to.y) / 2, 0);
    let tries = [
        ("on a home", house, 10, "tilt it"),
        ("on a street", street, 10, "runs there"),
        ("in the brook's valley", brook, 20, "own valley"),
        ("on the railway", rail, 20, "railway runs there"),
        ("past the edge of the land", edge, 30, "past the edge"),
    ];
    let n_edits = w.terrain.edits.len();
    for (what, at, rad, want) in tries {
        match w.submit(edit(Edit::Raise, at, rad, 1_000)) {
            Ok(_) => {
                ok = false;
                notes.push(format!("{what}: MADE"));
            }
            Err(e) => {
                ok &= e.contains(want);
                notes.push(format!("{what}: refused, \"{e}\""));
            }
        }
    }
    ok &= w.terrain.edits.len() == n_edits;
    let again = crate::regiongen_report::replay(SEED, &w);
    let replay_ok = again.terrain == w.terrain && again.state_hash() == w.state_hash();
    ok &= replay_ok;
    notes.push(format!(
        "the journal played again on a blank map makes the same land and the same world ({})",
        if replay_ok { "yes" } else { "NO" }
    ));
    check(
        &mut rep,
        "Earthworks reshape open ground and nothing else",
        ok,
        notes.join("; "),
    );
    // 7. The flat twin.
    let plan = regiongen::plan(SEED).expect("seed 52");
    let mut a = regiongen::build(plan.clone());
    let mut b = regiongen::build_flat(plan);
    let end = a.w.tick + 2 * TICKS_PER_DAY;
    a.w.run_until(end);
    b.w.run_until(end);
    let skip = ["terrain", "journal"];
    let twin = a.w.shaped()
        && !b.w.shaped()
        && a.w.hash_without(&skip) == b.w.hash_without(&skip)
        && a.w.state_hash() != b.w.state_hash();
    check(
        &mut rep,
        "Nothing else changes yet",
        twin,
        format!(
            "seed {SEED} built on shaped land and on flat land, both lived in for two days: every part of the world but the land and the journal {} ({:016x} / {:016x})",
            if twin { "is the same" } else { "DIFFERS" },
            a.w.hash_without(&skip),
            b.w.hash_without(&skip)
        ),
    );
    // 8. The panels.
    let w52 = &base.w;
    let home = w52
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::Home)
        .map(|p| p.building)
        .expect("a home");
    let hl = w52.building_ground_lines(home);
    let way = w52
        .graph
        .edges
        .iter()
        .filter(|e| !e.removed && e.road.is_some())
        .max_by_key(|e| w52.way_gradient(e.id).map_or(0, |g| g.0))
        .map(|e| e.id)
        .expect("a street");
    let wl: Vec<String> = w52
        .way_lines(way)
        .into_iter()
        .filter(|l| l.starts_with("Climbs") || l.starts_with("Falls") || l.starts_with("Lies"))
        .collect();
    let gl = w52.ground_lines(open);
    let panels = hl.len() == 2 && wl.len() == 1 && gl.len() == 3;
    rep.samples.push(format!(
        "A home ({}): {}",
        w52.buildings[home.index()].name,
        hl.join(". ")
    ));
    let way_name = w52
        .graph
        .edge(way)
        .road
        .map(|r| w52.roads[r.index()].name.clone())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| w52.graph.edge(way).label.clone());
    rep.samples.push(format!(
        "The steepest piece of street ({way_name}): {}",
        wl.join(". ")
    ));
    rep.samples.push(format!(
        "Open ground at ({}, {}): {}",
        open.x / 1000,
        open.y / 1000,
        gl.join(". ")
    ));
    check(
        &mut rep,
        "The panels say how the ground lies",
        panels,
        format!(
            "a home: height, fall across it and where its rain goes ({} lines); a street: climb and steepest stretch ({}); open ground: height, slope and where rain goes ({}); examples below",
            hl.len(),
            wl.len(),
            gl.len()
        ),
    );
    // 9. Speed and size.
    let p52 = regiongen::plan(SEED).expect("seed 52");
    let (from, to) = regiongen::land_box(&p52);
    let mut bare = World::blank(SEED);
    let t = Instant::now();
    bare.submit(Command::AddBrook {
        name: "Test Brook".into(),
        points: p52
            .brook
            .iter()
            .map(|q| PosMm::new(q.0 * 1000, q.1 * 1000, 0))
            .collect(),
        width_mm: p52.brook_width_mm,
        bank_mm: 700,
        meadow_mm: 20_000,
        catchment_ha: p52.catchment_ha,
        fall_mm_per_km: 2_000,
    })
    .expect("brook");
    let t_shape = Instant::now();
    bare.submit(Command::ShapeLand {
        from,
        to,
        relief_m: p52.relief_m,
    })
    .expect("land");
    let shape_ms = t_shape.elapsed().as_millis();
    let _ = t;
    let t = Instant::now();
    let mut acc = 0i64;
    let k = 200_000i64;
    for i in 0..k {
        acc = acc.wrapping_add(bare.ground_mm(PosMm::new(
            from.x + (i * 7_919_003) % (to.x - from.x),
            from.y + (i * 104_729_007) % (to.y - from.y),
            0,
        )));
    }
    let query_ns = t.elapsed().as_nanos() / k as u128;
    let _ = acc;
    let mut big = World::blank(SEED);
    big.submit(Command::AddBrook {
        name: "Test Brook".into(),
        points: p52
            .brook
            .iter()
            .map(|q| PosMm::new(q.0 * 1000, q.1 * 1000, 0))
            .collect(),
        width_mm: p52.brook_width_mm,
        bank_mm: 700,
        meadow_mm: 20_000,
        catchment_ha: p52.catchment_ha,
        fall_mm_per_km: 2_000,
    })
    .expect("brook");
    let half = terrain::SIDE_MAX_MM / 2;
    let t = Instant::now();
    big.submit(Command::ShapeLand {
        from: PosMm::new(-half, -half, 0),
        to: PosMm::new(half, half, 0),
        relief_m: p52.relief_m,
    })
    .expect("largest land");
    let largest_ms = t.elapsed().as_millis();
    let fast = shape_ms <= SHAPE_MS
        && load_ms <= LOAD_MS
        && query_ns <= QUERY_NS
        && largest_ms <= LARGEST_MS;
    check(
        &mut rep,
        "Quick and small (this container)",
        fast,
        format!(
            "shaping seed {SEED}'s land ({} by {} km, {} points): {shape_ms} ms (budget {SHAPE_MS}); opening its save, heights made again: {load_ms} ms (budget {LOAD_MS}); one ground height: {query_ns} ns (budget {QUERY_NS}); the largest land allowed ({} km square, {} points, {:.1} MB): {largest_ms} ms (budget {LARGEST_MS})",
            (to.x - from.x) as f64 / 1e6,
            (to.y - from.y) as f64 / 1e6,
            bare.terrain.grid.len(),
            terrain::SIDE_MAX_MM / 1_000_000,
            big.terrain.grid.len(),
            big.terrain.grid.memory_bytes() as f64 / 1_048_576.0
        ),
    );
    rep.timings
        .push(format!("shape seed {SEED}: {shape_ms} ms"));
    rep.timings.push(format!("open save: {load_ms} ms"));
    rep.timings.push(format!("ground height: {query_ns} ns"));
    rep.timings.push(format!("largest land: {largest_ms} ms"));
    // Findings for later steps.
    let rail_max = rep.rows.iter().map(|r| r.rail_max_pm).max().unwrap_or(0);
    let station_fall = w52
        .graph
        .footprints
        .iter()
        .filter(|f| w52.buildings[f.building.index()].name.ends_with("station"))
        .map(|f| {
            let (a, b) = w52.ground_under(f);
            b - a
        })
        .max()
        .unwrap_or(0);
    rep.findings.push(format!(
        "The branch railway lies on the land as shaped: its steepest stretch over {n} regions is {} (seed {SEED}: {}), where a real branch line is held to about 1 in 100 or gentler by cuttings and embankments. Seed {SEED}'s station platforms fall up to {} along their length. Cuttings, embankments and level platforms come when ways read the ground.",
        gradient_words(rail_max),
        gradient_words(w52_row(&rep, SEED).map_or(0, |r| r.rail_max_pm)),
        m1(station_fall)
    ));
    rep.findings.push(
        "Larger buildings (farmyard, church, school, stations) stand on up to a metre or more of fall: real ones step their floors or sit on a levelled platform. Levelling under buildings comes with building on slopes.".into(),
    );
    // The picture.
    let (pic, caption) = picture(w52);
    rep.picture = pic;
    rep.caption = caption;
    rep
}

fn w52_row(r: &TerrainReport, seed: u64) -> Option<&SeedRow> {
    r.rows.iter().find(|x| x.seed == seed)
}

/// A picture of a shaped world's ground from above (north up,
/// `M_PER_PX` metres a pixel): shaded by its slopes, tinted by height,
/// contours every 2 m, the brook, ways, the railway and buildings. Drawn
/// for the report only (floating point is fine here: nothing in the
/// world reads it).
pub fn picture(w: &World) -> (Picture, String) {
    let Some(r) = &w.terrain.recipe else {
        return (Picture::default(), String::new());
    };
    let px = M_PER_PX * 1000;
    let wd = ((r.to.x - r.from.x) / px) as usize;
    let ht = ((r.to.y - r.from.y) / px) as usize;
    let at = |ix: usize, iy: usize| {
        PosMm::new(
            r.from.x + ix as i64 * px + px / 2,
            r.to.y - iy as i64 * px - px / 2,
            0,
        )
    };
    let mut h = vec![0i64; wd * ht];
    for iy in 0..ht {
        for ix in 0..wd {
            h[iy * wd + ix] = w.ground_mm(at(ix, iy));
        }
    }
    let lo = *h.iter().min().unwrap_or(&0);
    let hi = *h.iter().max().unwrap_or(&1);
    let mut rgb = vec![0u8; wd * ht * 3];
    let low = [104.0, 140.0, 76.0];
    let high = [190.0, 178.0, 122.0];
    // Light from the north-west, 45 degrees up.
    let (lx, ly, lz) = (-0.5f64, 0.5f64, std::f64::consts::FRAC_1_SQRT_2);
    for iy in 0..ht {
        for ix in 0..wd {
            let i = iy * wd + ix;
            let g = |x: usize, y: usize| h[y.min(ht - 1) * wd + x.min(wd - 1)] as f64 / 1000.0;
            let (x0, x1) = (ix.saturating_sub(1), ix + 1);
            let (y0, y1) = (iy.saturating_sub(1), iy + 1);
            let dzdx = (g(x1, iy) - g(x0, iy)) / ((x1.min(wd - 1) - x0) as f64 * M_PER_PX as f64);
            // Rows run southwards.
            let dzdy = (g(ix, y0) - g(ix, y1)) / ((y1.min(ht - 1) - y0) as f64 * M_PER_PX as f64);
            let (nx, ny, nz) = (-dzdx * 3.0, -dzdy * 3.0, 1.0);
            let len = (nx * nx + ny * ny + nz * nz).sqrt();
            let shade = ((nx * lx + ny * ly + nz * lz) / len).clamp(0.0, 1.0);
            let t = (h[i] - lo) as f64 / (hi - lo).max(1) as f64;
            let mut c = [0.0; 3];
            for k in 0..3 {
                c[k] = (low[k] + (high[k] - low[k]) * t) * (0.45 + 0.75 * shade);
            }
            let band = |v: i64| v.div_euclid(2_000);
            let contour = (ix + 1 < wd && band(h[i]) != band(h[i + 1]))
                || (iy + 1 < ht && band(h[i]) != band(h[i + wd]));
            if contour {
                for v in &mut c {
                    *v *= 0.72;
                }
            }
            let p = at(ix, iy);
            if let Some(n) = near_brook(&w.water.brooks, p) {
                let b = &w.water.brooks[n.brook];
                if n.off_mm <= b.width_mm / 2 {
                    c = [70.0, 112.0, 150.0];
                } else if n.off_mm <= b.width_mm / 2 + b.meadow_mm {
                    c[1] *= 1.08;
                }
            }
            for k in 0..3 {
                rgb[i * 3 + k] = c[k].clamp(0.0, 255.0) as u8;
            }
        }
    }
    let mut paint = |p: PosMm, rad: i64, col: [u8; 3]| {
        let cx = (p.x - r.from.x) / px;
        let cy = (r.to.y - p.y) / px;
        for dy in -rad..=rad {
            for dx in -rad..=rad {
                if dx * dx + dy * dy > rad * rad {
                    continue;
                }
                let (x, y) = (cx + dx, cy + dy);
                if x >= 0 && y >= 0 && (x as usize) < wd && (y as usize) < ht {
                    let i = (y as usize * wd + x as usize) * 3;
                    rgb[i..i + 3].copy_from_slice(&col);
                }
            }
        }
    };
    let line = |a: PosMm, b: PosMm| -> Vec<PosMm> {
        let len = flat(a).dist_mm(flat(b));
        let steps = (len / (px / 2)).max(1);
        (0..=steps)
            .map(|k| flat(a).lerp(flat(b), k, steps))
            .collect()
    };
    for (k, s) in w.line_points().windows(2).enumerate() {
        for (j, p) in line(s[0], s[1]).into_iter().enumerate() {
            let col = if (k + j / 6).is_multiple_of(2) {
                [30, 30, 30]
            } else {
                [235, 235, 235]
            };
            paint(p, 1, col);
        }
    }
    for e in w.graph.edges.iter().filter(|e| !e.removed) {
        let (a, b) = (w.graph.node(e.a).pos, w.graph.node(e.b).pos);
        if a.z < 0 || b.z < 0 || e.kind == EdgeKind::Stair {
            continue;
        }
        let (rad, col) = match e.kind {
            EdgeKind::Street if a.z > 0 || b.z > 0 => (2, [215, 210, 200]),
            EdgeKind::Street => (2, [72, 70, 68]),
            _ => (0, [120, 96, 70]),
        };
        for p in line(a, b) {
            paint(p, rad, col);
        }
    }
    for f in &w.graph.footprints {
        let x0 = ((f.min.x - r.from.x) / px).max(0) as usize;
        let x1 = (((f.max.x - r.from.x) / px).max(0) as usize).min(wd - 1);
        let y0 = (((r.to.y - f.max.y) / px).max(0) as usize).min(ht - 1);
        let y1 = (((r.to.y - f.min.y) / px).max(0) as usize).min(ht - 1);
        for y in y0..=y1 {
            for x in x0..=x1 {
                if f.contains(at(x, y)) {
                    let i = (y * wd + x) * 3;
                    rgb[i..i + 3].copy_from_slice(&[158, 74, 52]);
                }
            }
        }
    }
    let caption = format!(
        "Seed {} from above, north up, {} m a pixel ({} by {} m). Tinted from {} (green) to {} above sea level (buff), shaded with light from the north-west, contour lines every 2 m. Blue: {}'s channel. Dark lines: streets (pale where raised over the brook); thin brown: paths; black and white: the railway; red-brown: buildings.",
        w.seed,
        M_PER_PX,
        wd as i64 * M_PER_PX,
        ht as i64 * M_PER_PX,
        m1(lo),
        m1(hi),
        w.water.brooks.first().map_or("the brook", |b| b.name.as_str())
    );
    (
        Picture {
            width: wd as u32,
            height: ht as u32,
            rgb,
        },
        caption,
    )
}

/// The seeds' table as CSV.
pub fn csv(r: &TerrainReport) -> String {
    let mut s = String::from("seed,relief_m,datum_m,land_low_mm,land_high_mm,street_p95_pm,street_max_pm,street_steeper_than_1in20_pm,homes,home_fall_p95_mm,home_fall_max_mm,rail_max_pm,rail_rise_mm,filled_points,fill_max_mm,hollows,to_brook_pm,valley_samples,valley_mismatches,valley_step_mm,below_plain_mm\n");
    for x in &r.rows {
        s.push_str(&format!(
            "{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{},{}\n",
            x.seed,
            x.relief_m,
            x.datum_m,
            x.lo_mm,
            x.hi_mm,
            x.street_p95_pm,
            x.street_max_pm,
            x.steep_share_pm,
            x.homes,
            x.home_fall_p95,
            x.home_fall_max,
            x.rail_max_pm,
            x.rail_rise_mm,
            x.filled,
            x.fill_max_mm,
            x.hollows,
            x.to_brook_pm,
            x.valley_samples,
            x.valley_mismatches,
            x.valley_step_mm,
            x.below_plain_mm
        ));
    }
    s
}

pub fn markdown(r: &TerrainReport, build: &str, wall: &str, picture: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 73: ground with height (ADR-0003 phase 1, terrain first)\n\nBuild {build}, {wall}. {pass}/{} checks pass.\n\n",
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
    s.push_str(&format!(
        "\n## Seed {SEED}'s ground\n\n![seed {SEED} from above]({picture})\n\n{}\n",
        r.caption
    ));
    s.push_str("\n## What the panels say\n\n");
    for l in &r.samples {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str("\n## Twenty-one regions (seeds 1 to 20 and 52)\n\n| Seed | Hills | Land (m above sea level) | Street steepest (95% / all) | Street length steeper than 1 in 20 | Homes: fall across (95% / most) | Railway steepest | Filled points | To the brook |\n|---|---|---|---|---|---|---|---|---|\n");
    for x in &r.rows {
        s.push_str(&format!(
            "| {} | {} m | {} to {} | {} / {} | {} | {} / {} | {} | {} | {} |\n",
            x.seed,
            x.relief_m,
            m1(x.lo_mm),
            m1(x.hi_mm),
            gradient_words(x.street_p95_pm),
            gradient_words(x.street_max_pm),
            pct(x.steep_share_pm),
            m1(x.home_fall_p95),
            m1(x.home_fall_max),
            gradient_words(x.rail_max_pm),
            x.filled,
            pct(x.to_brook_pm)
        ));
    }
    s.push_str("\n## Found for later steps\n\n");
    for f in &r.findings {
        s.push_str(&format!("- {f}\n"));
    }
    s
}
