//! Section 51 evidence: zoning along a street's frontage, a Georgian
//! crescent with its own addresses, and raised floors (T-02 part 2;
//! SYS-03 zoning, SYS-04's crescent test). See `zoning`.
//!
//! A high street runs in from the county road and a crescent curves away
//! from its end. A Georgian terrace is zoned along the outside of the
//! curve and built all at once, as one speculative builder built the Royal
//! Crescent; the street is then named, and every house takes its address.
//! Neighbours share their party walls exactly and the gardens widen behind.
//! In a second village a bent lane with a side lane and a cottage on it is
//! zoned for semi-detached pairs on one side and detached houses on the
//! other: plots where something already stands are left out, and widths
//! vary. With newcomers welcome those zones build a plot a day while homes
//! are wanted. Zoned land is kept from other building, raised floors keep a
//! flood out, and the whole survives a save and undoes exactly.

use crate::acceptance::Check;
use crate::construction::street_pose;
use crate::geo::{EdgeKind, Footprint, Mode};
use crate::placement::EditHistory;
use crate::world::{Command, World};
use crate::zoning::{spec, ZoneKind};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, TICKS_PER_DAY, TICKS_PER_HOUR};
use ec_sim_core::PosMm;

pub const SEED: u64 = 0xEC51_0001;
/// The crescent's ends and the pull of its curve (m).
pub const CRESCENT_A: (i64, i64) = (0, 0);
pub const CRESCENT_B: (i64, i64) = (-116, 0);
pub const CRESCENT_BEND: (i64, i64) = (-58, -68);
pub const CRESCENT_NAME: &str = "Royal Crescent";
/// Church Lane: north from the high street, bending east (m).
pub const LANE_A: (i64, i64) = (200, 0);
pub const LANE_B: (i64, i64) = (200, 220);
pub const LANE_BEND: (i64, i64) = (260, 110);
/// Mill Lane leaves Church Lane half way along, east.
pub const MILL_A: (i64, i64) = (230, 110);
pub const MILL_B: (i64, i64) = (330, 110);
/// Days the second village is watched with newcomers welcome.
pub const WATCH_DAYS: u64 = 12;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn mp(p: (i64, i64)) -> PosMm {
    m(p.0, p.1)
}

fn metres(mm: i64) -> String {
    format!("{:.2} m", mm as f64 / 1000.0)
}

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

fn street(a: (i64, i64), b: (i64, i64), bend: Option<(i64, i64)>) -> Command {
    Command::BuildRoad {
        a: mp(a),
        b: mp(b),
        kind: EdgeKind::Street,
        bend: bend.map(mp),
        raised: false,
    }
}

fn base() -> World {
    let mut w = World::blank(SEED);
    for c in crate::scale::new_game_systems() {
        w.submit(c).expect("new game systems");
    }
    w.submit(street((300, 0), CRESCENT_A, None))
        .expect("high street");
    let high = w.street_near(m(150, 0)).expect("the high street");
    w.submit(Command::NameStreet {
        road: high,
        name: "High Street".into(),
    })
    .expect("high street's name");
    w
}

/// The high street and the crescent curving away from its end.
pub fn crescent_world() -> World {
    let mut w = base();
    w.submit(street(CRESCENT_A, CRESCENT_B, Some(CRESCENT_BEND)))
        .expect("crescent");
    w
}

/// The crescent's outside: on the left of the way it was drawn.
pub fn zone_crescent() -> Command {
    Command::ZoneFrontage {
        a: mp(CRESCENT_A),
        b: mp(CRESCENT_B),
        left: true,
        kind: ZoneKind::Georgian,
    }
}

/// A point on the crescent, to name it by.
pub fn on_crescent() -> PosMm {
    m(CRESCENT_BEND.0, CRESCENT_BEND.1 / 2)
}

/// The high street, Church Lane bending east with Mill Lane leaving it, and
/// a cottage on Church Lane's east side.
pub fn village_world() -> World {
    let mut w = base();
    w.submit(street(LANE_A, LANE_B, Some(LANE_BEND)))
        .expect("church lane");
    w.submit(street(MILL_A, MILL_B, None)).expect("mill lane");
    for (at, name) in [(m(222, 55), "Church Lane"), (m(300, 110), "Mill Lane")] {
        let road = w.street_near(at).expect("a lane");
        w.submit(Command::NameStreet {
            road,
            name: name.into(),
        })
        .expect("lane's name");
    }
    let pose = street_pose(&w.graph, m(250, 172), 6_000, 30_000).expect("near church lane");
    w.submit(Command::PlaceBuildingAt {
        def: "ec.cottage".into(),
        front: pose.front,
        face_x: pose.face.0,
        face_y: pose.face.1,
    })
    .expect("cottage on church lane");
    w
}

/// Semi-detached pairs on Church Lane's east side (the right going north)
/// and detached houses on its west.
pub fn zone_lane(kind: ZoneKind) -> Command {
    Command::ZoneFrontage {
        a: m(LANE_A.0, LANE_A.1 + 12),
        b: m(LANE_B.0, LANE_B.1 - 4),
        left: kind == ZoneKind::Detached,
        kind,
    }
}

fn footprint(w: &World, b: BuildingId) -> Option<Footprint> {
    w.graph.footprints.iter().find(|f| f.building == b).cloned()
}

fn area_mm2(c: &[PosMm; 4]) -> i64 {
    Footprint::from_corners(BuildingId(0), *c).area_mm2() as i64
}

#[derive(Clone, Debug, Default)]
pub struct ZoningReport {
    pub checks: Vec<Check>,
    /// What was zoned and built, line by line.
    pub log: Vec<String>,
    /// The second village day by day.
    pub days: Vec<String>,
    /// The crescent, built and named, for a screenshot.
    pub crescent_save: String,
    /// The second village after its days, for a screenshot.
    pub village_save: String,
}

impl ZoningReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

pub fn run() -> ZoningReport {
    let mut rep = ZoningReport::default();
    let mut w = crescent_world();
    let before = w.clone();

    // 1. The crescent zoned.
    let r = w.submit(zone_crescent());
    rep.log.push(format!("Zone the crescent: {}", fmt(&r)));
    let plots = w
        .zoning
        .zones
        .first()
        .map(|z| z.plots.clone())
        .unwrap_or_default();
    let n = plots.len();
    let fronts: Vec<i64> = plots
        .iter()
        .map(|p| p.corners[0].dist_mm(p.corners[1]))
        .collect();
    let backs: Vec<i64> = plots
        .iter()
        .map(|p| p.corners[2].dist_mm(p.corners[3]))
        .collect();
    let odd = plots
        .iter()
        .enumerate()
        .all(|(i, p)| p.number == 1 + 2 * i as u32);
    rep.checks.push(check(
        "A Georgian terrace is zoned along the outside of a curved street",
        r.is_ok() && (28..=32).contains(&n) && odd,
        format!(
            "{n} plots, numbered 1 to {} (odd: the left of the street's way); fronts {} to {}; Georgian houses 0.9 m up, plots {} deep with the house {} of it",
            plots.last().map_or(0, |p| p.number),
            metres(*fronts.iter().min().unwrap_or(&0)),
            metres(*fronts.iter().max().unwrap_or(&0)),
            metres(spec(ZoneKind::Georgian).plot_mm),
            metres(spec(ZoneKind::Georgian).house_mm),
        ),
    ));

    // 2. Built all at once, then named.
    let levy0 = w.works.total.levy_p;
    let r = w.submit(Command::DevelopZone { zone: 0 });
    rep.log.push(format!("Build them all: {}", fmt(&r)));
    let old = w.roads.last().map(|r| r.name.clone()).unwrap_or_default();
    let crescent = w.street_near(on_crescent()).expect("the crescent");
    let r2 = w.submit(Command::NameStreet {
        road: crescent,
        name: CRESCENT_NAME.into(),
    });
    rep.log.push(format!("Name it: {}", fmt(&r2)));
    let levy = w.works.total.levy_p - levy0;
    let plots = w.zoning.zones[0].plots.clone();
    let houses: Vec<BuildingId> = plots.iter().filter_map(|p| p.building).collect();
    let fps: Vec<Option<Footprint>> = houses.iter().map(|b| footprint(&w, *b)).collect();

    // Party walls: each plot's right-hand line is the next one's left.
    let mut shared = 0;
    let mut gaps = Vec::new();
    for k in 0..n.saturating_sub(1) {
        let (a, b) = (&plots[k], &plots[k + 1]);
        let plot_line = a.corners[1] == b.corners[0] && a.corners[2] == b.corners[3];
        let house_wall = a.house[1] == b.house[0] && a.house[2] == b.house[3];
        if plot_line && house_wall {
            shared += 1;
        } else {
            gaps.push(a.number);
        }
    }
    let mut overlaps = 0;
    for i in 0..fps.len() {
        for j in i + 1..fps.len() {
            if let (Some(a), Some(b)) = (&fps[i], &fps[j]) {
                if a.overlaps(b) {
                    overlaps += 1;
                }
            }
        }
    }
    let fitted = plots.iter().all(|p| {
        p.building
            .and_then(|b| footprint(&w, b))
            .is_some_and(|f| f.corners() == p.house_quad())
    });
    rep.checks.push(check(
        "Neighbours share their party walls exactly, with no gap and no overlap",
        houses.len() == n && shared + 1 == n && overlaps == 0 && fitted,
        format!(
            "{} houses; {shared} of {} party walls shared corner for corner (plot lines and house walls); {overlaps} pairs overlap; every house stands on its plot's own lines: {fitted}{}",
            houses.len(),
            n.saturating_sub(1),
            if gaps.is_empty() { String::new() } else { format!("; not shared after {gaps:?}") }
        ),
    ));

    // 3. The gardens widen behind.
    let gardens: Vec<i64> = plots
        .iter()
        .map(|p| (area_mm2(&p.quad()) - area_mm2(&p.house_quad())) / 1_000_000)
        .collect();
    let widen = fronts.iter().zip(&backs).all(|(f, b)| b > f);
    let gmin = *gardens.iter().min().unwrap_or(&0);
    rep.checks.push(check(
        "The rear gardens widen behind the crescent, each at least 100 m²",
        widen && gmin >= 100,
        format!(
            "fronts {} to {}, backs {} to {}; gardens {gmin} to {} m² (the Essex Design Guide asks 100 m² for larger houses)",
            metres(*fronts.iter().min().unwrap_or(&0)),
            metres(*fronts.iter().max().unwrap_or(&0)),
            metres(*backs.iter().min().unwrap_or(&0)),
            metres(*backs.iter().max().unwrap_or(&0)),
            gardens.iter().max().unwrap_or(&0)
        ),
    ));

    // 4. Addresses and front doors.
    let county = w.accesses[0].node;
    let mut named = 0;
    let mut reach = 0;
    let mut homes = 0;
    for (k, b) in houses.iter().enumerate() {
        let want = format!("{} {CRESCENT_NAME}", plots[k].number);
        let bld = &w.buildings[b.index()];
        if bld.name == want
            && w.building_address(*b).as_deref() == Some(want.as_str())
            && w.places.iter().any(|p| p.building == *b && p.name == want)
        {
            named += 1;
        }
        homes += w
            .places
            .iter()
            .filter(|p| p.building == *b && p.kind == crate::model::PlaceKind::Home)
            .count();
        let door = w.accesses[bld.accesses[0].index()].node;
        if w.graph.route_open(door, county, Mode::Walk).is_some() {
            reach += 1;
        }
    }
    rep.checks.push(check(
        "Every house has its own address, home and front door",
        r.is_ok() && r2.is_ok() && named == n && homes == n && reach == n,
        format!(
            "{old} named {CRESCENT_NAME}: {named} of {n} houses called by their address (\"1 {CRESCENT_NAME}\" to \"{} {CRESCENT_NAME}\"), places too; {homes} homes; {reach} front doors walk to the county road; levy paid by the builder {}",
            plots.last().map_or(0, |p| p.number),
            crate::works::pounds(levy)
        ),
    ));
    rep.crescent_save = w.save_string();

    // 5. Raised floors.
    rep.checks.push(raised_floors(&w, &houses, &mut rep.log));

    // 6. An irregular frontage.
    let mut v = village_world();
    let r_semi = v.submit(zone_lane(ZoneKind::Semi));
    let r_det = v.submit(zone_lane(ZoneKind::Detached));
    rep.log.push(format!("Church Lane, east: {}", fmt(&r_semi)));
    rep.log.push(format!("Church Lane, west: {}", fmt(&r_det)));
    rep.checks.push(irregular(&v, &r_semi, &r_det));

    // 7. Built a plot at a time as homes are wanted.
    let (c, save) = as_wanted(&mut v, &mut rep.days);
    rep.checks.push(c);
    rep.village_save = save;

    // 8. Zoned land is kept.
    rep.checks.push(kept(&w, &mut rep.log));

    // 9. Saved and loaded.
    rep.checks.push(saved(&w));

    // 10. Undo.
    rep.checks.push(undone(&before));

    // 11. Refusals.
    rep.checks.push(refusals(&before));
    rep
}

fn fmt(r: &Result<String, String>) -> String {
    match r {
        Ok(m) => m.clone(),
        Err(e) => format!("refused: {e}"),
    }
}

/// The Georgian houses' raised floors, and a cottage in Water Lane's
/// valley through a storm, raised and not.
fn raised_floors(w: &World, houses: &[BuildingId], log: &mut Vec<String>) -> Check {
    let up = houses
        .iter()
        .filter(|b| w.floor_raise(**b) == spec(ZoneKind::Georgian).raise_mm)
        .count();
    use crate::t09e::*;
    let mut l = lane_world();
    let r = l.w.submit(Command::PlaceBuilding {
        def: "ec.cottage".into(),
        front: m(LANE_X - 5, 20),
        rot: 1,
    });
    let b = BuildingId(l.w.buildings.len() as u32 - 1);
    let low = l.w.clone();
    let risk_low = l.w.at_flood_risk(b);
    let r2 = l.w.submit(Command::SetFloorRaise {
        building: b,
        mm: 1_200,
    });
    log.push(format!("Water Lane: {}; raised: {}", fmt(&r), fmt(&r2)));
    let risk_high = l.w.at_flood_risk(b);
    let place = l.w.ground_places(b).first().copied();
    // Through the storm, hour by hour.
    let worst = |mut x: World| -> i64 {
        let mut most = i64::MIN;
        let end = at(STORM_DAY + 2, 12, 0);
        let stop = at(STORM_DAY, 0, 0) + STORM_HOURS * TICKS_PER_HOUR;
        x.submit(Command::HoldWeather {
            sky: Some(crate::weather::Sky::HeavyRain),
        })
        .expect("storm");
        let mut held = true;
        while x.tick < end {
            let t = x.tick + TICKS_PER_HOUR;
            x.run_until(t);
            if held && x.tick >= stop {
                x.submit(Command::HoldWeather { sky: None })
                    .expect("let go");
                held = false;
            }
            if let Some(p) = place {
                most = most.max(x.water_over_floor(p));
            }
        }
        most
    };
    let (wet_low, wet_high) = (worst(low), worst(l.w.clone()));
    // Once lived in, no more raising.
    let mut later = l.w.clone();
    later.run_until(at(STORM_DAY + 3, 12, 0));
    let lived = !later.building_empty(b);
    let refused = later
        .submit(Command::SetFloorRaise { building: b, mm: 0 })
        .err();
    check(
        "Raised floors keep a flood out, and are set before anyone moves in",
        up == houses.len()
            && risk_low
            && !risk_high
            && wet_low > 0
            && wet_high <= 0
            && (!lived || refused.is_some()),
        format!(
            "{up} of {} Georgian houses 0.9 m up; a cottage in Water Lane's valley: at risk at ground level {risk_low}, raised 1.2 m {risk_high}; the storm's worst over its floor {} at ground level, {} raised; lived in two days on: {lived}, raising then: {}",
            houses.len(),
            cm(wet_low),
            cm(wet_high),
            refused.unwrap_or_else(|| "allowed".into())
        ),
    )
}

fn cm(mm: i64) -> String {
    if mm <= 0 {
        "none".into()
    } else {
        format!("{} cm", (mm + 5) / 10)
    }
}

/// Church Lane: plots left out where something stands, widths that vary,
/// pairs sharing a wall.
fn irregular(v: &World, r_semi: &Result<String, String>, r_det: &Result<String, String>) -> Check {
    let (semi, det) = (&v.zoning.zones[0], &v.zoning.zones[1]);
    let widths = |z: &crate::zoning::Zone| -> (i64, i64) {
        let w: Vec<i64> = z
            .plots
            .iter()
            .map(|p| p.corners[0].dist_mm(p.corners[1]))
            .collect();
        (*w.iter().min().unwrap_or(&0), *w.iter().max().unwrap_or(&0))
    };
    let (smin, smax) = widths(semi);
    let (dmin, dmax) = widths(det);
    // A pair's houses meet; pairs stand apart.
    let mut pairs_ok = true;
    let mut apart = i64::MAX;
    for k in 0..semi.plots.len().saturating_sub(1) {
        let (a, b) = (&semi.plots[k], &semi.plots[k + 1]);
        let joined = a.house[1] == b.house[0] || a.house[0] == b.house[1];
        let neighbours = a.corners[1] == b.corners[0] || a.corners[0] == b.corners[1];
        if !neighbours {
            continue;
        }
        if joined {
            continue;
        }
        let gap = a.house[0]
            .dist_mm(b.house[1])
            .min(a.house[1].dist_mm(b.house[0]));
        apart = apart.min(gap);
    }
    // Every joined pair is a pair (numbers 2k, 2k+2 within one pair).
    let joined_count = (0..semi.plots.len().saturating_sub(1))
        .filter(|k| {
            let (a, b) = (&semi.plots[*k], &semi.plots[*k + 1]);
            a.house[1] == b.house[0] || a.house[0] == b.house[1]
        })
        .count();
    if joined_count * 2 > semi.plots.len() {
        pairs_ok = false;
    }
    let even = semi.plots.iter().all(|p| p.number % 2 == 0);
    let odd = det.plots.iter().all(|p| p.number % 2 == 1);
    let left_out = |r: &Result<String, String>| {
        r.as_ref()
            .ok()
            .and_then(|m| m.split("; ").nth(1).map(str::to_string))
            .unwrap_or_default()
    };
    let semi_left = left_out(r_semi);
    check(
        "An irregular frontage: plots fit round what stands there, and vary",
        r_semi.is_ok()
            && r_det.is_ok()
            && semi_left.contains("left out")
            && smax > smin
            && dmax > dmin
            && pairs_ok
            && joined_count > 0
            && apart >= 2 * spec(ZoneKind::Semi).gap_mm - 10
            && even
            && odd,
        format!(
            "east (semi-detached, even numbers {even}): {} plots, {semi_left}, widths {} to {}, {joined_count} pairs sharing a wall, pairs at least {} apart; west (detached, odd {odd}): {} plots, widths {} to {}",
            semi.plots.len(),
            metres(smin),
            metres(smax),
            metres(if apart == i64::MAX { 0 } else { apart }),
            det.plots.len(),
            metres(dmin),
            metres(dmax)
        ),
    )
}

/// Newcomers welcome: the zones build a plot a day while fewer than two
/// homes stand empty.
fn as_wanted(v: &mut World, days: &mut Vec<String>) -> (Check, String) {
    v.submit(Command::SetSettlement {
        enabled: true,
        max_households: 200,
    })
    .expect("newcomers");
    let built = |x: &World| -> usize {
        x.zoning
            .zones
            .iter()
            .flat_map(|z| z.plots.iter())
            .filter(|p| p.building.is_some())
            .count()
    };
    let start = ec_sim_core::time::day_of(v.tick) + 1;
    let mut wrong = Vec::new();
    let mut most = 0;
    for d in start..start + WATCH_DAYS {
        v.run_until(at(d, 6, 59));
        let (empty, b0) = (v.vacant_homes().len(), built(v));
        v.run_until(at(d, 7, 1));
        let b1 = built(v);
        let new = b1 - b0;
        most = most.max(new);
        if (empty >= crate::zoning::EMPTY_WANTED && new > 0) || new > v.zoning.zones.len() {
            wrong.push(d);
        }
        days.push(format!(
            "Day {d}: {empty} empty home(s) at 06:59, {new} built at 07:00 ({b1} in all), {} households",
            v.live_households()
        ));
    }
    v.run_until(at(start + WATCH_DAYS, 0, 0));
    let total = built(v);
    let lived = v
        .zoning
        .zones
        .iter()
        .flat_map(|z| z.plots.iter())
        .filter_map(|p| p.building)
        .filter(|b| !v.building_empty(*b))
        .count();
    let inv = v.check_invariants();
    (
        check(
            "Left to itself, a zone builds a plot a day while homes are wanted",
            wrong.is_empty() && total > 0 && lived * 2 >= total && inv.is_empty(),
            format!(
                "{WATCH_DAYS} days with newcomers welcome: {total} houses built, at most {most} in a morning, none on a morning with {} or more empty homes{}; {lived} lived in; invariants: {}",
                crate::zoning::EMPTY_WANTED,
                if wrong.is_empty() { String::new() } else { format!(" (broken on days {wrong:?})") },
                if inv.is_empty() { "clean".to_string() } else { inv.join("; ") }
            ),
        ),
        v.save_string(),
    )
}

/// Zoned land is kept from other building; unzoning frees it.
fn kept(w: &World, log: &mut Vec<String>) -> Check {
    let mut x = crescent_world();
    x.submit(zone_crescent()).expect("zoned");
    let plot = x.zoning.zones[0].plots[4].clone();
    let mid = |c: &[PosMm]| {
        PosMm::new(
            c.iter().map(|p| p.x).sum::<i64>() / 4,
            c.iter().map(|p| p.y).sum::<i64>() / 4,
            0,
        )
    };
    // A cottage on a free plot.
    let face = crate::zoning::outward(&plot.house_quad());
    let cottage = Command::PlaceBuildingAt {
        def: "ec.cottage".into(),
        front: mid(&plot.house),
        face_x: face.0,
        face_y: face.1,
    };
    let on_free = x.submit(cottage.clone());
    // A footpath across the gardens of plots 3 to 7 (index 2 to 6) is
    // allowed while they are free; plot 9 (index 4) then cannot be built.
    let in_garden = |p: &crate::zoning::Plot, i: usize, j: usize| {
        PosMm::new(
            (p.house[i].x + p.corners[j].x) / 2,
            (p.house[i].y + p.corners[j].y) / 2,
            0,
        )
    };
    let plots = &x.zoning.zones[0].plots;
    let path = Command::BuildRoad {
        a: in_garden(&plots[2], 3, 3),
        b: in_garden(&plots[6], 2, 2),
        kind: EdgeKind::Footpath,
        bend: None,
        raised: false,
    };
    let mut y = x.clone();
    let path_free = y.submit(path.clone());
    let dev = y.submit(Command::DevelopPlot { zone: 0, plot: 4 });
    // Through a built garden: refused.
    let mut z = w.clone();
    let path_built = z.submit(path);
    // A field over the plots.
    let farm = z.submit(Command::PlaceBuilding {
        def: "ec.farmyard".into(),
        front: m(150, -8),
        rot: 2,
    });
    let field = z
        .places
        .iter()
        .rev()
        .find(|p| p.kind == crate::model::PlaceKind::Farm)
        .map(|p| p.id)
        .map(|farm| {
            z.preview_field(
                "Crescent Field",
                &[m(-100, -110), m(-20, -110), m(-20, -30), m(-100, -30)],
                farm,
            )
        });
    // Unzoned, the land is free again.
    let mut u = x.clone();
    let unzone = u.submit(Command::Unzone { zone: 0 });
    let after = u.submit(cottage);
    for (what, r) in [
        ("Cottage on free plot 9", &on_free),
        ("Footpath across free gardens 5 to 13", &path_free),
        ("Then build 9", &dev),
        ("Footpath through a built garden", &path_built),
        ("Unzone", &unzone),
        ("Cottage once unzoned", &after),
    ] {
        log.push(format!("{what}: {}", fmt(r)));
    }
    let field_ok = farm.is_err()
        || field
            .as_ref()
            .is_some_and(|f| f.as_ref().is_err_and(|e| e.contains("plot of")));
    check(
        "Zoned land is kept for its houses until it is unzoned",
        on_free.as_ref().is_err_and(|e| e.contains("zoned for "))
            && path_free.is_ok()
            && dev.as_ref().is_err_and(|e| e.contains("runs through it"))
            && path_built.as_ref().is_err_and(|e| e.contains("garden"))
            && field_ok
            && unzone.is_ok()
            && after.is_ok(),
        format!(
            "a cottage on a free plot: {}; a footpath across free plots' gardens: allowed, then building one: {}; across built gardens: {}; a field over the gardens: {}; unzoned: {}, then the cottage: {}",
            fmt(&on_free),
            fmt(&dev),
            fmt(&path_built),
            match &field {
                Some(f) => fmt(f),
                None => format!("no farm ({})", fmt(&farm)),
            },
            fmt(&unzone),
            fmt(&after)
        ),
    )
}

/// The crescent saved and loaded, then lived in beside an unsaved twin.
fn saved(w: &World) -> Check {
    let s = w.save_string();
    let Ok(mut l) = World::load_string(&s) else {
        return check(
            "The crescent survives a save and runs on as an unsaved twin",
            false,
            format!("{:?}", World::load_string(&s).err()),
        );
    };
    let same = l.zoning == w.zoning && l.graph.footprints == w.graph.footprints;
    let h0 = (l.state_hash(), w.state_hash());
    let mut twin = w.clone();
    for x in [&mut l, &mut twin] {
        x.submit(Command::SetSettlement {
            enabled: true,
            max_households: u32::MAX,
        })
        .expect("newcomers");
        x.run_until(x.tick + 2 * TICKS_PER_DAY);
    }
    let h1 = (l.state_hash(), twin.state_hash());
    let lived = l.zoning.zones[0]
        .plots
        .iter()
        .filter_map(|p| p.building)
        .filter(|b| !l.building_empty(*b))
        .count();
    let inv = l.check_invariants();
    check(
        "The crescent survives a save and runs on as an unsaved twin",
        same && h0.0 == h0.1 && h1.0 == h1.1 && lived > 0 && inv.is_empty(),
        format!(
            "plots and true shapes the same after loading: {same}; hash {:016x} both: {}; two days on with newcomers: loaded {:016x}, twin {:016x}; {lived} houses lived in; invariants: {}",
            h0.0,
            h0.0 == h0.1,
            h1.0,
            h1.1,
            if inv.is_empty() { "clean".to_string() } else { inv.join("; ") }
        ),
    )
}

/// Zoning, building and naming are undone step by step, exactly.
fn undone(before: &World) -> Check {
    let mut w = before.clone();
    let mut h = EditHistory::new();
    let h0 = w.state_hash();
    let crescent = w.street_near(on_crescent()).expect("the crescent");
    let steps = [
        zone_crescent(),
        Command::DevelopZone { zone: 0 },
        Command::NameStreet {
            road: crescent,
            name: CRESCENT_NAME.into(),
        },
    ];
    let mut hashes = vec![h0];
    let mut ok = true;
    for c in steps {
        ok &= h.submit(&mut w, c).is_ok();
        hashes.push(w.state_hash());
    }
    let mut back = Vec::new();
    for _ in 0..3 {
        ok &= h.undo(&mut w).is_ok();
        back.push(w.state_hash());
    }
    let exact = back == [hashes[2], hashes[1], hashes[0]];
    ok &= h.redo(&mut w).is_ok();
    let redo = w.state_hash() == hashes[1];
    check(
        "Undo takes back naming, building and zoning exactly; redo repeats",
        ok && exact && redo,
        format!(
            "three steps undone to the hashes before each: {exact}; redo of the zoning gives the same world: {redo}"
        ),
    )
}

fn refusals(before: &World) -> Check {
    let mut w = before.clone();
    let mut tries = vec![
        (
            "ends on two streets",
            w.submit(Command::ZoneFrontage {
                a: m(250, 0),
                b: mp(CRESCENT_B),
                left: true,
                kind: ZoneKind::Terrace,
            }),
        ),
        (
            "too short",
            w.submit(Command::ZoneFrontage {
                a: m(100, 0),
                b: m(104, 0),
                left: true,
                kind: ZoneKind::Detached,
            }),
        ),
        (
            "nowhere near a street",
            w.submit(Command::ZoneFrontage {
                a: m(100, 200),
                b: m(160, 200),
                left: true,
                kind: ZoneKind::Terrace,
            }),
        ),
    ];
    w.submit(zone_crescent()).expect("zoned");
    tries.push(("the same plots again", w.submit(zone_crescent())));
    w.submit(Command::DevelopPlot { zone: 0, plot: 0 })
        .expect("one house");
    let b = w.zoning.zones[0].plots[0].building.expect("built");
    tries.push((
        "built twice",
        w.submit(Command::DevelopPlot { zone: 0, plot: 0 }),
    ));
    tries.push((
        "a floor raised 1.55 m",
        w.submit(Command::SetFloorRaise {
            building: b,
            mm: 1_550,
        }),
    ));
    tries.push((
        "a floor raised 33 mm",
        w.submit(Command::SetFloorRaise {
            building: b,
            mm: 33,
        }),
    ));
    tries.push((
        "a street named twice",
        w.submit(Command::NameStreet {
            road: w.street_near(m(150, 0)).expect("the high street"),
            name: "Road 2".into(),
        }),
    ));
    let all = tries.iter().all(|(_, r)| r.is_err());
    check(
        "Zoning that cannot be done is refused with the reason, and changes nothing",
        all,
        tries
            .iter()
            .map(|(what, r)| format!("{what}: {}", fmt(r)))
            .collect::<Vec<_>>()
            .join("; "),
    )
}

pub fn markdown(rep: &ZoningReport, build: &str, wall: &str) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "# Section 51: zoning along a street, a crescent with its own addresses, raised floors\n\nBuild: {build}. Wall time: {wall}.\n\n"
    ));
    s.push_str("T-02 (G3, part 2), SYS-03 zoning and SYS-04's crescent test: plots laid along any street's frontage, a curved Georgian terrace with individually addressed houses, connected walls and widening rear gardens, and raised ground floors. Run it: `cargo run --release -p ec_headless -- zoning`.\n\n");
    s.push_str(&format!(
        "## Checks: {} of {}\n\n",
        rep.checks.iter().filter(|c| c.pass).count(),
        rep.checks.len()
    ));
    for c in &rep.checks {
        s.push_str(&format!(
            "- **{}** {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    s.push_str("\n## What was zoned and built\n\n");
    for l in &rep.log {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str("\n## Church Lane, morning by morning\n\n");
    for l in &rep.days {
        s.push_str(&format!("- {l}\n"));
    }
    s
}
