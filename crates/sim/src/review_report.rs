//! Section 62 report: the T-12 visual review scene and what can be checked
//! of it without eyes (`ec_headless review`). The shots themselves are
//! taken by the game (`ec_game --review`) and looked at by a person; see
//! `review` and `docs/playtest/T-12_G4_kit.md`.

use crate::acceptance::Check;
use crate::geo::{closest_on_segment, EdgeKind, Mode};
use crate::model::PlaceKind;
use crate::rail::TrainPhase;
use crate::review::{self, Light, View, ASSETS};
use crate::surface::WET_UM;
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::time::fmt_hm;
use ec_sim_core::PosMm;

#[derive(Clone, Debug, Default)]
pub struct ReviewReport {
    pub checks: Vec<Check>,
    /// One line per shot: id, light-independent view, refs.
    pub shots: Vec<String>,
    /// What each light shows at its shots' time.
    pub lights: Vec<String>,
}

impl ReviewReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(r: &mut ReviewReport, name: &str, pass: bool, detail: String) {
    r.checks.push(Check {
        name: name.into(),
        pass,
        detail,
    });
}

fn m(mm: i64) -> String {
    format!("{:.1} m", mm as f64 / 1000.0)
}

/// The nodes of a named street's edges.
fn street_nodes(w: &World, name: &str) -> Vec<NodeId> {
    let roads: Vec<RoadId> = w
        .roads
        .iter()
        .filter(|r| !r.removed && r.name == name)
        .map(|r| r.id)
        .collect();
    let mut v = Vec::new();
    for e in &w.graph.edges {
        if !e.removed && e.road.is_some_and(|r| roads.contains(&r)) {
            v.push(e.a);
            v.push(e.b);
        }
    }
    v.sort();
    v.dedup();
    v
}

/// The shortest walk from any of `from` to `to`.
fn walk_from(w: &World, from: &[NodeId], to: NodeId) -> Option<i64> {
    from.iter()
        .filter_map(|n| w.graph.route_open(*n, to, Mode::Walk))
        .map(|r| r.length_mm)
        .min()
}

/// A building's place (its door node).
fn place_of(w: &World, b: BuildingId) -> Option<PlaceId> {
    w.places.iter().find(|p| p.building == b).map(|p| p.id)
}

/// The corners of a building's footprint.
fn corners(w: &World, b: BuildingId) -> Vec<PosMm> {
    w.graph
        .footprints
        .iter()
        .find(|f| f.building == b)
        .map(|f| {
            f.turn.map(|t| t.to_vec()).unwrap_or_else(|| {
                vec![
                    f.min,
                    PosMm::new(f.max.x, f.min.y, 0),
                    f.max,
                    PosMm::new(f.min.x, f.max.y, 0),
                ]
            })
        })
        .unwrap_or_default()
}

/// The nearest a building's corner comes to the brook's line.
fn to_brook(w: &World, b: BuildingId) -> Option<i64> {
    let br = w.water.brooks.first()?;
    corners(w, b)
        .iter()
        .flat_map(|c| {
            br.points.windows(2).map(move |s| {
                let (q, _, _) = crate::geo::closest_on_segment(*c, s[0], s[1]);
                q.dist_mm(PosMm::new(c.x, c.y, q.z))
            })
        })
        .min()
}

/// How near another building comes to `b` (corner to corner).
fn nearest_other(w: &World, b: BuildingId) -> Option<i64> {
    let mine = corners(w, b);
    w.graph
        .footprints
        .iter()
        .filter(|f| f.building != b)
        .flat_map(|f| {
            let theirs = corners(w, f.building);
            let mine = &mine;
            theirs
                .into_iter()
                .flat_map(move |t| mine.iter().map(move |c| c.dist_mm(t)))
        })
        .min()
}

/// A train standing at `station`.
fn train_standing(w: &World, station: PlaceId) -> Option<u32> {
    w.rail
        .runs
        .iter()
        .find(|r| {
            r.phase == TrainPhase::AtStation
                && r.calls.get(r.next as usize).map(|c| c.station) == Some(station)
        })
        .map(|r| r.id)
}

/// Check 7: a walk from the road to Alderfield's platform. From the street
/// the station shot's camera stands beside (within 20 m of it) to the
/// station's door within 40 m, and that street joined to the rest of the
/// scene: the platform is reached on foot from Waterside.
pub fn station_walk(w: &World, s: &review::Scene) -> (bool, String) {
    let station_node = w.place(s.station).node;
    let stand = s
        .shots
        .iter()
        .find(|x| x.id == "station_street")
        .and_then(|x| match x.view {
            View::Street { stand, .. } => Some(stand),
            _ => None,
        });
    let Some(stand) = stand else {
        return (false, "no station_street shot".into());
    };
    // The street beside the camera, and how far off it stands.
    let street = w
        .graph
        .edges
        .iter()
        .filter(|e| !e.removed && e.kind == EdgeKind::Street)
        .map(|e| {
            let (a, b) = (w.graph.node(e.a).pos, w.graph.node(e.b).pos);
            (closest_on_segment(stand, a, b).0.dist_mm(stand), e.id)
        })
        .min();
    let Some((off, edge)) = street else {
        return (false, "no street at all".into());
    };
    let e = w.graph.edge(edge);
    let name = e
        .road
        .and_then(|r| w.roads.iter().find(|x| x.id == r))
        .map(|r| r.name.clone())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| "an unnamed street".into());
    let to_door = walk_from(w, &[e.a, e.b], station_node);
    let from_lane = walk_from(w, &street_nodes(w, review::LANE), station_node);
    (
        off <= 20_000 && to_door.is_some_and(|l| l <= 40_000) && from_lane.is_some(),
        format!(
            "the camera stands {} from {name}; from it to the station's door on foot: {}; from {} to the platform on foot: {}",
            m(off),
            to_door.map(m).unwrap_or("no route".into()),
            review::LANE,
            from_lane.map(m).unwrap_or("no route".into())
        ),
    )
}

pub fn run() -> ReviewReport {
    let mut r = ReviewReport::default();
    let s = review::scene();
    let again = review::scene();
    let w = &s.w;

    // 1. Built through the ordinary commands, the same every time.
    let hash = w.state_hash();
    check(
        &mut r,
        "The review scene is built through the ordinary commands, the same every time",
        s.refused.is_empty()
            && s.lane.is_some()
            && s.cottage.is_some()
            && s.by_water.is_some()
            && again.w.state_hash() == hash
            && again.shots == s.shots,
        format!(
            "seed {} region and the lane {}: {} commands in the journal, refused: {}; built twice: {:016x} both times: {}; {} buildings",
            review::SEED,
            review::LANE,
            w.journal.len(),
            if s.refused.is_empty() { "nothing".to_string() } else { s.refused.join("; ") },
            hash,
            again.w.state_hash() == hash,
            w.buildings.len()
        ),
    );

    // 2. The cottage beside the brook (COT-19).
    let lane = street_nodes(w, review::LANE);
    if let Some(b) = s.by_water {
        let door = place_of(w, b).map(|p| w.place(p).node);
        let path = door.and_then(|d| walk_from(w, &lane, d));
        let water = to_brook(w, b);
        let br = &w.water.brooks[0];
        let meadow = br.width_mm / 2 + br.bank_mm + br.meadow_mm;
        let risk = w.at_flood_risk(b);
        check(
            &mut r,
            "The cottage beside the brook stands above its meadow, with a path from the lane to its door",
            path.is_some_and(|p| p <= 25_000)
                && water.is_some_and(|d| d > meadow && d <= meadow + 20_000)
                && !risk,
            format!(
                "path from {} to the door {}; nearest corner {} from the brook's line (its water meadow reaches {}); at flood risk: {risk}",
                review::LANE,
                path.map(m).unwrap_or("none".into()),
                water.map(m).unwrap_or("?".into()),
                m(meadow)
            ),
        );
    }

    // 3. The cottage on its own (COT-01).
    if let Some(b) = s.cottage {
        let door = place_of(w, b).map(|p| w.place(p).node);
        let path = door.and_then(|d| walk_from(w, &lane, d));
        let near = nearest_other(w, b);
        check(
            &mut r,
            "The cottage on its own stands clear of every other building, with a path to its door",
            path.is_some_and(|p| p <= 25_000) && near.is_some_and(|d| d >= 15_000),
            format!(
                "path from {} to the door {}; the nearest other building {} away",
                review::LANE,
                path.map(m).unwrap_or("none".into()),
                near.map(m).unwrap_or("?".into())
            ),
        );
    }

    // 4. Every door reached on foot.
    let station_node = w.place(s.station).node;
    let homes: Vec<PlaceId> = w
        .places
        .iter()
        .filter(|p| p.kind == PlaceKind::Home)
        .map(|p| p.id)
        .collect();
    let unreached: Vec<String> = homes
        .iter()
        .filter(|h| {
            w.graph
                .route_open(station_node, w.place(**h).node, Mode::Walk)
                .is_none()
        })
        .map(|h| w.place(*h).name.clone())
        .collect();
    let doorless = w
        .buildings
        .iter()
        .filter(|b| !w.places.iter().any(|p| p.building == b.id))
        .count();
    check(
        &mut r,
        "Every home's door has a usable path: all are reached on foot from Alderfield's platform",
        unreached.is_empty() && doorless == 0,
        format!(
            "{} homes; not reached on foot: {}; buildings without a door: {doorless}",
            homes.len(),
            if unreached.is_empty() {
                "none".to_string()
            } else {
                unreached.join(", ")
            }
        ),
    );

    // 5. The curved row: West End's houses meet wall to wall.
    let row_name = s.plan.east.main[1].name.clone();
    let row_roads: Vec<RoadId> = w
        .roads
        .iter()
        .filter(|x| x.name == row_name)
        .map(|x| x.id)
        .collect();
    // Neighbours along the row either share a party wall (within 5 mm,
    // front and back) or stand apart where the row breaks (a lane joins or
    // a plot was left out: at least 3 m). Anything between is a defect.
    let (mut pairs, mut joined, mut breaks, mut raises) =
        (0, 0, 0, std::collections::BTreeSet::new());
    let mut defects = Vec::new();
    for z in w
        .zoning
        .zones
        .iter()
        .filter(|z| row_roads.contains(&z.road))
    {
        for k in z.plots.windows(2) {
            let (a, b) = (&k[0], &k[1]);
            if a.removed || b.removed || a.building.is_none() || b.building.is_none() {
                continue;
            }
            pairs += 1;
            // Left and right are as seen from the street, so which corners
            // meet depends on the side.
            let gap = |i: usize, j: usize, k: usize, l: usize| {
                a.house[i]
                    .dist_mm(b.house[j])
                    .max(a.house[k].dist_mm(b.house[l]))
            };
            let g = gap(1, 0, 2, 3).min(gap(0, 1, 3, 2));
            if g <= 5 {
                joined += 1;
            } else if g >= 3_000 {
                breaks += 1;
            } else {
                defects.push(format!("{} and {}: {g} mm", a.number, b.number));
            }
        }
        for p in z.plots.iter().filter_map(|p| p.building) {
            raises.insert(w.floor_raise(p));
        }
    }
    let road = w.roads.iter().find(|x| x.name == row_name);
    let bent = road.is_some_and(|x| x.bend.is_some());
    check(
        &mut r,
        "West End's row curves and its houses meet wall to wall, door sills level",
        bent && pairs >= 20 && joined >= pairs * 9 / 10 && defects.is_empty() && raises.len() == 1,
        format!(
            "{row_name} curved: {bent}; neighbouring houses {pairs}: sharing a party wall exactly (within 5 mm front and back) {joined}, apart where the row breaks (3 m or more) {breaks}, near but not meeting {}; ground floors raised by {:?} mm (one height: level sills)",
            if defects.is_empty() { "none".to_string() } else { defects.join("; ") },
            raises
        ),
    );

    // 6. The bridge.
    let brook = &w.water.brooks[0];
    let mut deck = Vec::new();
    let mut ground = Vec::new();
    for e in w.graph.edges.iter().filter(|e| !e.removed) {
        if !matches!(
            e.kind,
            EdgeKind::Street | EdgeKind::Footpath | EdgeKind::ServiceLane
        ) {
            continue;
        }
        let (p, q) = (w.graph.node(e.a).pos, w.graph.node(e.b).pos);
        let crosses = brook
            .points
            .windows(2)
            .any(|t| crate::rail::pieces_meet(p, q, t[0], t[1]).is_some());
        if crosses {
            if p.z > 0 && q.z > 0 {
                deck.push(p.z.min(q.z));
            } else {
                ground.push(e.label.clone());
            }
        }
    }
    let lowest = deck.iter().copied().min();
    check(
        &mut r,
        "Alderfield Road crosses Rye Brook on its bridge, the water passing under",
        !deck.is_empty() && ground.is_empty() && lowest.is_some_and(|z| z >= 4_000),
        format!(
            "ways crossing the brook's line on the bridge: {}, the deck {} above the ground there at its lowest; on the ground: {}",
            deck.len(),
            lowest.map(m).unwrap_or("?".into()),
            if ground.is_empty() { "none".into() } else { ground.join(", ") }
        ),
    );

    // 7. The station's walk from the road.
    let (ok, detail) = station_walk(w, &s);
    check(
        &mut r,
        "A walking route from the road to Alderfield's platform",
        ok,
        detail,
    );

    // 8. The two lights.
    let mut ok = true;
    let mut detail = Vec::new();
    let mut trains = Vec::new();
    for light in Light::ALL {
        let lw = review::world_at(&s, light);
        let sky = lw.weather.now.sky;
        let dark = crate::weather::dark_at(lw.tick);
        let wet = lw.surface.paving_um;
        let good = sky == light.sky()
            && match light {
                Light::Overcast => !dark && wet < WET_UM,
                Light::WetDusk => dark && wet >= WET_UM,
            };
        ok &= good;
        let (_, set) = crate::weather::sun_times(ec_sim_core::time::day_of(lw.tick));
        let line = format!(
            "{} at {}: sky {:?}, {} (sunset {}), the roads {} ({} µm of water)",
            light.label(),
            fmt_hm(lw.tick),
            sky,
            if dark { "after sunset" } else { "daylight" },
            ec_sim_core::time::fmt_clock(set),
            lw.paving_label().unwrap_or("dry"),
            wet
        );
        detail.push(line.clone());
        r.lights.push(line);
        trains.push((light, train_standing(&lw, s.station)));
        // Saved and reopened, the same.
        let back = World::load_string(&lw.save_string()).map(|x| x.state_hash());
        ok &= back == Ok(lw.state_hash());
    }
    check(
        &mut r,
        "Two lights: overcast daylight with dry roads, and wet dusk after sunset with the roads wet",
        ok,
        format!(
            "{}; each saved and reopened the same",
            detail.join("; ")
        ),
    );
    check(
        &mut r,
        "A train stands at Alderfield's platform at the shots' time in both lights, for the ride",
        trains.iter().all(|(_, t)| t.is_some()),
        trains
            .iter()
            .map(|(l, t)| {
                format!(
                    "{}: {}",
                    l.label(),
                    t.map(|t| format!("run {t}")).unwrap_or("none".into())
                )
            })
            .collect::<Vec<_>>()
            .join("; "),
    );

    // 9. Every shot's camera.
    let mut bad = Vec::new();
    for sh in &s.shots {
        let (ok, what) = match &sh.view {
            View::Street { stand, look_at } => {
                let d = stand.dist_mm(PosMm::new(look_at.x, look_at.y, stand.z));
                (
                    !review::inside_building(w, *stand) && (5_000..=120_000).contains(&d),
                    format!("street level, {} from what it looks at", m(d)),
                )
            }
            View::Aerial {
                dist_m,
                focus,
                toward,
            } => (
                (40..=400).contains(dist_m) && focus.dist_mm(*toward) > 0,
                format!("from above, {dist_m} m out"),
            ),
            View::Ride { station, look_deg } => (
                *station == s.station && (-180..=180).contains(look_deg),
                format!("from a window seat, {look_deg} degrees right of ahead"),
            ),
        };
        if !ok {
            bad.push(sh.id);
        }
        r.shots.push(format!(
            "| {} | {} | {} | {} | {} |",
            sh.id, sh.title, sh.refs, what, sh.look_for
        ));
    }
    let streets = s
        .shots
        .iter()
        .filter(|x| matches!(x.view, View::Street { .. }))
        .count();
    let aerials = s
        .shots
        .iter()
        .filter(|x| matches!(x.view, View::Aerial { .. }))
        .count();
    let rides = s.shots.len() - streets - aerials;
    let ids: std::collections::BTreeSet<&str> = s.shots.iter().map(|x| x.id).collect();
    check(
        &mut r,
        "Every shot's camera stands on open ground near what it shows, at street and aerial scale and on the train",
        bad.is_empty() && ids.len() == s.shots.len() && streets >= 5 && aerials >= 4 && rides == 1,
        format!(
            "{} shots ({streets} at street level, {aerials} from above, {rides} from the train), each taken in {} lights: {} pictures; cameras inside a building or too far off: {}",
            s.shots.len(),
            Light::ALL.len(),
            s.shots.len() * Light::ALL.len(),
            if bad.is_empty() { "none".into() } else { bad.join(", ") }
        ),
    );

    // 10. The asset register.
    let placeholders = ASSETS
        .iter()
        .filter(|a| a.readiness == review::Readiness::Placeholder)
        .count();
    let production = ASSETS.iter().filter(|a| a.readiness.production()).count();
    check(
        &mut r,
        "The asset register lists everything the shots show, with its readiness and provenance; nothing unapproved is called production",
        !ASSETS.is_empty()
            && ASSETS
                .iter()
                .all(|a| !a.provenance.is_empty() && !a.target.is_empty())
            && production == 0,
        format!(
            "{} assets: {placeholders} simulation placeholders, {production} production; T-12 itself waits for production assets",
            ASSETS.len()
        ),
    );
    r
}

pub fn markdown(r: &ReviewReport, build: &str, wall: &str) -> String {
    let mut s = String::new();
    s.push_str("# Section 62: the T-12 visual review scene\n\n");
    s.push_str(&format!("Build: {build}. Wall time: {wall}.\n\n"));
    s.push_str("T-12 (G4): review rain and the river, a train ride and dusk at street and aerial scales; the cottage, the curved row and the bridge against COT-01, COT-05 and COT-09 in overcast daylight and wet dusk. This report checks what can be checked without eyes. The pictures come from `cargo run --release -p ec_game -- --review`; the kit is `docs/playtest/T-12_G4_kit.md`.\n\n");
    let pass = r.checks.iter().filter(|c| c.pass).count();
    s.push_str(&format!("## Checks: {pass} of {}\n\n", r.checks.len()));
    for c in &r.checks {
        s.push_str(&format!(
            "- **{}** {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    s.push_str("\n## The lights\n\n");
    for l in &r.lights {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str("\n## The shots (each in both lights)\n\n| Shot | What | Answers | Camera | Look for |\n|---|---|---|---|---|\n");
    for l in &r.shots {
        s.push_str(l);
        s.push('\n');
    }
    s.push_str("\n## The asset register (ART-05)\n\n| Asset | Category | Readiness | Provenance | Judged against |\n|---|---|---|---|---|\n");
    for a in ASSETS {
        s.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            a.name,
            a.category,
            a.readiness.label(),
            a.provenance,
            a.target
        ));
    }
    s.push_str("\nT-12 cannot pass on these: every asset is still a simulation placeholder (ART-05 allows them before the production art gates). The scene, the shots and the checks are ready for when production assets come.\n");
    s
}
