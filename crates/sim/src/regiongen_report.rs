//! Section 52 evidence: a seeded region (T-01, SYS-01). One number makes
//! two settlements with a brook between them, the lane between them over a
//! bridge and a branch railway with a station at each; the same number
//! makes the same region, every time and after a save, and other numbers
//! make other regions. See `regiongen`.
//!
//! The report builds the region `SEED` makes and checks it: the same
//! again from the seed and from its journal; twelve other seeds, each a
//! whole region with nothing refused; two villages, the second with its own
//! council; every home reachable by road and on foot from the county road
//! and from the other settlement; the brook crossed only on the bridge and
//! the viaduct, no home where it floods; both stations on the timetable;
//! households moving in and people going from one settlement to the other
//! on an ordinary weekday; a save and reload that carries on the same; and
//! edits after it is made that keep every id and undo exactly.

use crate::acceptance::Check;
use crate::geo::{EdgeKind, Mode};
use crate::model::PlaceKind;
use crate::placement::EditHistory;
use crate::regiongen::{self, Generated, Plan};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{Tick, TICKS_PER_DAY};
use ec_sim_core::PosMm;
use std::collections::BTreeSet;

/// The region the report looks at closely (and the game's `--region`
/// example).
pub const SEED: u64 = 52;
/// The other seeds made and checked.
pub const SEEDS: std::ops::RangeInclusive<u64> = 1..=12;
/// Days households are given to take the homes.
pub const FILL_DAYS: u64 = 12;

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

#[derive(Default)]
pub struct RegionReport {
    pub checks: Vec<Check>,
    /// The plan's preview lines.
    pub preview: Vec<String>,
    /// One line a seed.
    pub seeds: Vec<String>,
    /// Notes on the close look.
    pub log: Vec<String>,
    /// The region as made (before anyone moves in), for a screenshot.
    pub made_save: String,
    /// The region after its weekday.
    pub lived_save: String,
}

impl RegionReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

/// Replay a region's journal on a blank map.
pub fn replay(seed: u64, w: &World) -> World {
    let mut r = World::blank(seed);
    for j in &w.journal {
        r.run_until(j.tick);
        let _ = r.submit(j.command.clone());
    }
    r.run_until(w.tick);
    r
}

fn homes(w: &World) -> Vec<PlaceId> {
    w.places
        .iter()
        .filter(|p| p.kind == PlaceKind::Home)
        .map(|p| p.id)
        .collect()
}

/// A place of `kind` in village `v`.
fn place_in(w: &World, kind: PlaceKind, v: VillageId) -> Option<PlaceId> {
    w.places
        .iter()
        .find(|p| p.kind == kind && w.village_of_place(p.id) == v)
        .map(|p| p.id)
}

/// Where a trip by `mode` to or from a place starts: its door on foot,
/// the street outside it by car.
fn node_for(w: &World, p: PlaceId, mode: Mode) -> Option<NodeId> {
    match mode {
        Mode::Car | Mode::Cart => w.home_kerb(p),
        _ => Some(w.place(p).node),
    }
}

/// A route from one place to another by `mode`.
fn route(w: &World, a: PlaceId, b: PlaceId, mode: Mode) -> Option<crate::geo::Route> {
    let (x, y) = (node_for(w, a, mode)?, node_for(w, b, mode)?);
    w.graph.route_open(x, y, mode)
}

/// Homes that cannot be reached from `from` by `mode`.
fn unreachable(w: &World, from: PlaceId, mode: Mode) -> Vec<PlaceId> {
    homes(w)
        .into_iter()
        .filter(|h| route(w, from, *h, mode).is_none())
        .collect()
}

/// Ways across the brook on the ground: edges (roads, paths, the railway)
/// that cross its line without being raised.
fn ground_crossings(w: &World) -> Vec<String> {
    let mut v = Vec::new();
    for b in &w.water.brooks {
        for e in &w.graph.edges {
            if e.removed {
                continue;
            }
            let (p, q) = (w.graph.node(e.a).pos, w.graph.node(e.b).pos);
            let crosses = b
                .points
                .windows(2)
                .any(|s| crate::rail::pieces_meet(p, q, s[0], s[1]).is_some());
            if crosses && (p.z <= 0 || q.z <= 0) {
                v.push(format!("{} ({:?})", e.label, e.kind));
            }
        }
        let line = w.line_points();
        for s in line.windows(2) {
            let crosses = b
                .points
                .windows(2)
                .any(|t| crate::rail::pieces_meet(s[0], s[1], t[0], t[1]).is_some());
            if crosses && (s[0].z <= 0 || s[1].z <= 0) {
                v.push("the railway".into());
            }
        }
    }
    v
}

/// What every seed must make: a whole region, nothing refused.
fn seed_line(g: &Generated) -> (bool, String) {
    let w = &g.w;
    let p = &g.plan;
    let n_homes = homes(w).len();
    let gw = w.gateway_place();
    let (mut no_car, mut no_walk) = (0, 0);
    if let Some(gw) = gw {
        no_car = unreachable(w, gw, Mode::Car).len();
        no_walk = unreachable(w, gw, Mode::Walk).len();
    }
    let flood = homes(w)
        .iter()
        .filter(|h| w.at_flood_risk(w.place(**h).building))
        .count();
    let rt = w.rail_times();
    let calls = g
        .stations
        .iter()
        .filter(|s| rt.calls.iter().any(|c| c.0 == **s))
        .count();
    let ground = ground_crossings(w).len();
    let ok = g.refused.is_empty()
        && gw.is_some()
        && no_car == 0
        && no_walk == 0
        && flood == 0
        && g.stations.len() == 2
        && calls == 2
        && ground == 0
        && w.region.villages.len() == 2
        && n_homes >= 150;
    let line = format!(
        "| {} | {} | {} and {} | {} | {} | {} | {} | {}/{} | {} | {} | {} | {:016x} |",
        p.seed,
        p.attempt,
        p.east.name,
        p.west.name,
        p.brook_name,
        w.buildings.len(),
        n_homes,
        g.frontages_skipped.len(),
        no_car,
        no_walk,
        flood,
        calls,
        g.refused.len(),
        w.state_hash()
    );
    (ok, line)
}

pub fn run() -> RegionReport {
    let mut rep = RegionReport::default();
    let Some(plan) = regiongen::plan(SEED) else {
        rep.checks
            .push(check("The seed makes a plan", false, "no plan passed"));
        return rep;
    };
    rep.preview = regiongen::preview(&plan);
    let g = regiongen::build(plan.clone());
    let made = g.w.state_hash();
    rep.made_save = g.w.save_string();
    rep.log.push(format!(
        "Seed {SEED}: plan {} of {}, {} commands, {} buildings, {} homes, {} zones; {} frontage(s) with no room; refused: {}",
        g.plan.attempt,
        regiongen::MAX_ATTEMPTS,
        g.commands,
        g.w.buildings.len(),
        homes(&g.w).len(),
        g.w.zoning.zones.len(),
        g.frontages_skipped.len(),
        if g.refused.is_empty() {
            "nothing".to_string()
        } else {
            g.refused.join("; ")
        }
    ));
    for s in &g.frontages_skipped {
        rep.log.push(format!("No room: {s}"));
    }

    // 1. The same seed, the same region.
    let again = regiongen::generate(SEED).expect("same plan");
    rep.checks.push(check(
        "The same seed makes the same region",
        again.plan == g.plan && again.w.state_hash() == made,
        format!(
            "hash {made:016x} both times; plans equal: {}",
            again.plan == g.plan
        ),
    ));

    // 2. From its journal.
    let r = replay(SEED, &g.w);
    rep.checks.push(check(
        "Its journal rebuilds it exactly",
        r.state_hash() == made && g.w.journal.len() == g.built_journal,
        format!(
            "{} journal entries replayed on a blank map: {:016x}",
            g.w.journal.len(),
            r.state_hash()
        ),
    ));

    // 3. Other seeds, other regions, each whole.
    let mut hashes = BTreeSet::new();
    let mut bad = Vec::new();
    let mut redrawn = Vec::new();
    for seed in SEEDS {
        let Some(gs) = regiongen::generate(seed) else {
            bad.push(format!("seed {seed}: no plan"));
            continue;
        };
        let (ok, line) = seed_line(&gs);
        if !ok {
            bad.push(format!("seed {seed}"));
        }
        if gs.plan.attempt > 1 {
            let first = regiongen::draw_unchecked(seed, 1);
            redrawn.push(format!(
                "seed {seed} drew {} plan(s) (the first had {})",
                gs.plan.attempt,
                regiongen::plan_check(&first).err().unwrap_or("?")
            ));
        }
        hashes.insert(gs.w.state_hash());
        rep.seeds.push(line);
    }
    let n = SEEDS.count();
    rep.checks.push(check(
        "Twelve other seeds make twelve different, whole regions",
        bad.is_empty() && hashes.len() == n,
        format!(
            "{} distinct regions of {n}; each with nothing refused, every home reached by car and on foot, none at flood risk, both stations called at, the brook crossed only on a bridge{}{}",
            hashes.len(),
            if bad.is_empty() {
                String::new()
            } else {
                format!("; failing: {}", bad.join(", "))
            },
            if redrawn.is_empty() {
                String::new()
            } else {
                format!("; {}", redrawn.join("; "))
            }
        ),
    ));

    // 4. Two villages, the second with its own council.
    let w = &g.w;
    let vs = &w.region.villages;
    let east_homes = homes(w)
        .iter()
        .filter(|h| w.village_of_place(**h) == g.east_v)
        .count();
    let west_homes = homes(w)
        .iter()
        .filter(|h| w.village_of_place(**h) == g.west_v)
        .count();
    let named = vs.len() == 2
        && vs[g.east_v.index()].name == g.plan.east.name
        && vs[g.west_v.index()].name == g.plan.west.name;
    let council = vs.get(g.west_v.index()).and_then(|v| v.council).is_some();
    let sides_ok = homes(w).iter().all(|h| {
        let x = w.place(*h).node;
        let east = w.graph.node(x).pos.x > g.plan.viaduct_x * 1000;
        (w.village_of_place(*h) == g.east_v) == east
    });
    rep.checks.push(check(
        "Two villages, each with its own homes; the second has its own council",
        named && council && sides_ok && east_homes > 50 && west_homes > 50,
        format!(
            "{} ({east_homes} homes) and {} ({west_homes} homes, council {}); every home in the village on its side of the brook: {sides_ok}",
            g.plan.east.name,
            g.plan.west.name,
            if council { "its own" } else { "shared" }
        ),
    ));

    // 5. Routes: the county road to every home, and between them.
    let gw = w.gateway_place();
    let (e_pub, w_pub) = (
        place_in(w, PlaceKind::Pub, g.east_v),
        place_in(w, PlaceKind::Pub, g.west_v),
    );
    let mut route_ok = false;
    let mut detail = "no gateway or pubs".to_string();
    if let (Some(gw), Some(ep), Some(wp)) = (gw, e_pub, w_pub) {
        let car = unreachable(w, gw, Mode::Car).len();
        let walk = unreachable(w, gw, Mode::Walk).len();
        let from_w = unreachable(w, wp, Mode::Walk).len();
        let from_e = unreachable(w, ep, Mode::Car).len();
        let between = route(w, ep, wp, Mode::Car);
        let over_bridge = between
            .as_ref()
            .is_some_and(|r| r.nodes.iter().any(|n| w.graph.node(*n).pos.z > 0));
        let km = between.as_ref().map(|r| r.length_mm).unwrap_or(0);
        route_ok = car == 0 && walk == 0 && from_w == 0 && from_e == 0 && over_bridge;
        detail = format!(
            "homes not reached: from the county road {car} by car, {walk} on foot; from {}'s pub on foot {from_w}, from {}'s pub by car {from_e}; pub to pub {:.2} km by road, over the bridge: {over_bridge}",
            g.plan.west.name,
            g.plan.east.name,
            km as f64 / 1_000_000.0
        );
    }
    rep.checks.push(check(
        "Every home is reached from the county road and from the other settlement, the lane between them over the bridge",
        route_ok,
        detail,
    ));

    // 6. The brook: crossed only raised, no home where it floods.
    let ground = ground_crossings(w);
    let flood: Vec<String> = homes(w)
        .iter()
        .filter(|h| w.at_flood_risk(w.place(**h).building))
        .map(|h| w.place(*h).name.clone())
        .collect();
    let raised_roads = w.roads.iter().filter(|r| r.raised && !r.removed).count();
    let viaduct = w.rail.sections.iter().filter(|s| s.raised).count();
    rep.checks.push(check(
        "The brook is crossed only on the bridge and the viaduct, and no home is at risk from it",
        ground.is_empty() && flood.is_empty() && raised_roads == 1 && viaduct == 1,
        format!(
            "{} road bridge, {} railway viaduct; ground crossings: {}; homes at flood risk: {}",
            raised_roads,
            viaduct,
            if ground.is_empty() {
                "none".into()
            } else {
                ground.join(", ")
            },
            if flood.is_empty() {
                "none".into()
            } else {
                flood.join(", ")
            }
        ),
    ));

    // 7. The railway: both stations on the timetable, both ways.
    let rt = w.rail_times();
    let (es, ws) = (g.stations.first().copied(), g.stations.get(1).copied());
    let out = rt.board_off(es, ws).is_some();
    let back = rt.board_off(ws, es).is_some();
    let towns = rt.board_off(ws, None).is_some() && rt.board_off(None, es).is_some();
    rep.checks.push(check(
        "A station in each settlement, on the timetable both ways",
        g.stations.len() == 2 && out && back && towns,
        format!(
            "{} station(s), {} calls on each round trip; {} to {}: {out}, back: {back}; to and from the towns: {towns}; line {:.2} km",
            g.stations.len(),
            rt.calls.len(),
            g.plan.east.name,
            g.plan.west.name,
            rt.length() as f64 / 1_000_000.0
        ),
    ));

    // 8. Lived in: households take the homes, then an ordinary weekday.
    let mut lw = g.w.clone();
    let start = lw.tick;
    let n_homes = homes(&lw).len();
    let mut days = 0;
    while lw.vacant_homes().len() * 100 > n_homes && days < FILL_DAYS {
        days += 1;
        lw.run_until(start + days * TICKS_PER_DAY);
    }
    let vacant = lw.vacant_homes().len();
    let people = lw
        .residents
        .iter()
        .filter(|r| !matches!(r.state, crate::model::ResState::Gone))
        .count();
    rep.checks.push(check(
        "Households move in",
        vacant * 100 <= n_homes,
        format!(
            "{} of {n_homes} homes taken in {days} day(s), {people} residents",
            n_homes - vacant
        ),
    ));
    let day0 = crate::scale::weekday_start(lw.tick);
    let (trips0, town0) = (lw.rail.stats.village_trips, lw.rail.stats.town_trips);
    let mut visits: [BTreeSet<ResidentId>; 2] = [BTreeSet::new(), BTreeSet::new()];
    // Who was where: (direction, kind of place) -> people.
    let mut where_: std::collections::BTreeMap<(usize, String), BTreeSet<ResidentId>> =
        Default::default();
    let mut t: Tick = day0;
    while t < day0 + TICKS_PER_DAY {
        t += TICKS_PER_DAY / 144;
        lw.run_until(t);
        for r in &lw.residents {
            let crate::model::ResState::At(p) = r.state else {
                continue;
            };
            // At work in the towns, or at the county road's edge, is not
            // in either village (those places stand at the edge of the
            // first).
            if matches!(lw.place(p).kind, PlaceKind::Region | PlaceKind::Gateway) {
                continue;
            }
            let home_v = lw.village_of_place(r.home);
            let here = lw.village_of_place(p);
            if here != home_v {
                let dir = usize::from(home_v == g.west_v);
                visits[dir].insert(r.id);
                where_
                    .entry((dir, format!("{:?}", lw.place(p).kind)))
                    .or_default()
                    .insert(r.id);
            }
        }
    }
    for dir in 0..2 {
        let from = if dir == 0 {
            &g.plan.east.name
        } else {
            &g.plan.west.name
        };
        let parts: Vec<String> = where_
            .iter()
            .filter(|((d, _), _)| *d == dir)
            .map(|((_, k), who)| format!("{} {}", who.len(), k.to_lowercase()))
            .collect();
        rep.log.push(format!(
            "From {from} to the other village on the weekday, by kind of place (people): {}",
            parts.join(", ")
        ));
    }
    let rail_v = lw.rail.stats.village_trips - trips0;
    let rail_t = lw.rail.stats.town_trips - town0;
    rep.checks.push(check(
        "On a weekday people go from each settlement to the other",
        !visits[0].is_empty() && !visits[1].is_empty(),
        format!(
            "people seen at a place in the other village (every 10 minutes): from {} {}, from {} {}; by train that day: {rail_v} between the villages, {rail_t} to or from the towns",
            g.plan.east.name,
            visits[0].len(),
            g.plan.west.name,
            visits[1].len()
        ),
    ));
    let bad = lw.check_invariants();
    rep.checks.push(check(
        "Every invariant holds after the weekday",
        bad.is_empty(),
        if bad.is_empty() {
            "all checks pass".to_string()
        } else {
            bad.join("; ")
        },
    ));
    rep.log.push(format!(
        "Lived in: day {} at {}",
        lw.tick / TICKS_PER_DAY,
        lw.date_label(lw.tick / TICKS_PER_DAY)
    ));

    // 9. A save and reload, carrying on the same.
    let s = lw.save_string();
    let loaded = World::load_string(&s);
    let (mut a, same_now) = match &loaded {
        Ok(l) => (Some(l.clone()), l.state_hash() == lw.state_hash()),
        Err(_) => (None, false),
    };
    let mut twin = lw.clone();
    let until = twin.tick + TICKS_PER_DAY / 4;
    twin.run_until(until);
    let same_after = a.as_mut().is_some_and(|l| {
        l.run_until(until);
        l.state_hash() == twin.state_hash()
    });
    rep.checks.push(check(
        "Saved and reloaded, it is the same and carries on the same",
        same_now && same_after,
        format!(
            "reloaded hash equal: {same_now}; six hours on from both: {same_after} ({:016x})",
            twin.state_hash()
        ),
    ));
    rep.lived_save = s;

    // 10. Edits after it is made: ids kept, undone exactly.
    let mut ew = g.w.clone();
    let before: Vec<(BuildingId, String)> = ew
        .buildings
        .iter()
        .map(|b| (b.id, b.name.clone()))
        .collect();
    let roads_before: Vec<(RoadId, String)> =
        ew.roads.iter().map(|r| (r.id, r.name.clone())).collect();
    let mut h = EditHistory::new();
    let lane = &g.plan.east.lanes[0];
    let end = PosMm::new(lane.b.0 * 1000, lane.b.1 * 1000, 0);
    let dir = (lane.b.0 - lane.a.0, lane.b.1 - lane.a.1);
    let len = ec_sim_core::isqrt((dir.0 * dir.0 + dir.1 * dir.1) as u128).max(1) as i64;
    let far = PosMm::new(
        end.x + dir.0 * 60_000 / len,
        end.y + dir.1 * 60_000 / len,
        0,
    );
    let r1 = h.submit(
        &mut ew,
        Command::BuildRoad {
            a: end,
            b: far,
            kind: EdgeKind::Street,
            bend: None,
            raised: false,
        },
    );
    let pose = crate::construction::street_pose(
        &ew.graph,
        PosMm::new((end.x + far.x) / 2 + 14_000, (end.y + far.y) / 2, 0),
        6_000,
        30_000,
    );
    let r2 = match pose {
        Some(p) => h.submit(
            &mut ew,
            Command::PlaceBuildingAt {
                def: "ec.cottage".into(),
                front: p.front,
                face_x: p.face.0,
                face_y: p.face.1,
            },
        ),
        None => Err("no spot beside the new street".into()),
    };
    let kept = ew
        .buildings
        .iter()
        .zip(before.iter())
        .all(|(b, (id, name))| b.id == *id && &b.name == name)
        && ew
            .roads
            .iter()
            .zip(roads_before.iter())
            .all(|(r, (id, name))| r.id == *id && &r.name == name);
    let added = ew.buildings.len() - before.len();
    let u1 = h.undo(&mut ew);
    let u2 = h.undo(&mut ew);
    let back = ew.state_hash() == made;
    rep.checks.push(check(
        "Edits after it is made keep every id, and undo back to the region exactly",
        r1.is_ok() && r2.is_ok() && added == 1 && kept && u1.is_ok() && u2.is_ok() && back,
        format!(
            "a street off {} and a cottage on it: {} / {}; {} building(s) added, every earlier building and road kept its id and name: {kept}; two undos: {} / {}; hash back to {made:016x}: {back}",
            lane.name,
            fmt(&r1),
            fmt(&r2),
            added,
            fmt(&u1),
            fmt(&u2)
        ),
    ));

    // 11. The preview names what is built.
    let names_ok = g
        .plan
        .east
        .streets()
        .iter()
        .chain(g.plan.west.streets().iter())
        .all(|s| w.roads.iter().any(|r| r.name == s.name))
        && w.roads.iter().any(|r| r.name == g.plan.link_name)
        && w.water.brooks.iter().any(|b| b.name == g.plan.brook_name);
    rep.checks.push(check(
        "What the preview names is what is built",
        names_ok && !rep.preview.is_empty(),
        format!(
            "every street in the plan, {} and {} are on the map: {names_ok}",
            g.plan.link_name, g.plan.brook_name
        ),
    ));
    rep.log.extend(plan_lines(&g.plan));
    rep
}

fn fmt(r: &Result<String, String>) -> String {
    match r {
        Ok(m) => m.clone(),
        Err(e) => format!("refused: {e}"),
    }
}

fn plan_lines(p: &Plan) -> Vec<String> {
    let mut v = Vec::new();
    for s in [&p.east, &p.west] {
        let streets: Vec<String> = s
            .streets()
            .iter()
            .map(|st| format!("{} ({:?} to {:?})", st.name, st.a, st.b))
            .collect();
        v.push(format!("{}: {}", s.name, streets.join(", ")));
    }
    v.push(format!(
        "{}: {} sections from {:?} to {:?}; railway at y {} m, viaduct at x {} m",
        p.link_name,
        p.link.len(),
        p.link[0].0,
        p.link.last().map(|s| s.1).unwrap_or_default(),
        p.line_y,
        p.viaduct_x
    ));
    v
}

pub fn markdown(rep: &RegionReport, build: &str, wall: &str) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "# Section 52: a seeded region of two settlements, linked by road and rail\n\nBuild: {build}. Wall time: {wall}.\n\n"
    ));
    s.push_str("T-01 (G3), SYS-01 and SYS-02: create and reload a seeded region; two settlements linked by road and rail, with actual routes. Run it: `cargo run --release -p ec_headless -- region`.\n\n");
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
    s.push_str(&format!("\n## Seed {SEED}: the preview\n\n"));
    for l in &rep.preview {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str("\n## What was made\n\n");
    for l in &rep.log {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str("\n## Twelve other seeds\n\n");
    s.push_str("| Seed | Plan | Settlements | Brook | Buildings | Homes | Frontages with no room | Homes not reached (car/foot) | Homes at flood risk | Stations called at | Refused | Hash |\n|---|---|---|---|---|---|---|---|---|---|---|---|\n");
    for l in &rep.seeds {
        s.push_str(l);
        s.push('\n');
    }
    s
}
