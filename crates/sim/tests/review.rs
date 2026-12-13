//! Section 62: the T-12 visual review scene (`ec_sim::review`).

use ec_sim::geo::{closest_on_segment, EdgeKind, Mode};
use ec_sim::review::{self, Light, View, ASSETS};
use ec_sim::review_report;
use ec_sim::surface::WET_UM;
use ec_sim::weather::Sky;
use ec_sim::Command;

#[test]
fn the_scene_is_the_region_with_waterside_added_and_nothing_refused() {
    let s = review::scene();
    assert!(s.refused.is_empty(), "{:?}", s.refused);
    let lane = s.lane.expect("Waterside built");
    assert_eq!(
        s.w.roads
            .iter()
            .find(|r| r.id == lane)
            .map(|r| r.name.as_str()),
        Some(review::LANE)
    );
    assert!(s.cottage.is_some() && s.by_water.is_some());
    // The same every time.
    let again = review::scene();
    assert_eq!(again.w.state_hash(), s.w.state_hash());
    assert_eq!(again.shots, s.shots);
    // The region underneath is seed 52's (Brackford and Alderfield).
    assert_eq!(s.plan.seed, review::SEED);
    assert_eq!(s.w.place(s.station).name, "Alderfield station");
}

#[test]
fn the_cottage_by_the_water_is_clear_of_floods_and_reached_from_the_lane() {
    let s = review::scene();
    let b = s.by_water.unwrap();
    assert!(!s.w.at_flood_risk(b));
    let door = review::door(&s.w, b).unwrap();
    assert!(s
        .w
        .graph
        .edges
        .iter()
        .any(|e| !e.removed && e.road == s.lane));
    // Its door is within the 25 m a front door may be from its street,
    // walked along its path from the lane (review finding: this measured
    // straight to the nearest lane corner, against 40 m).
    let door_node =
        s.w.places
            .iter()
            .find(|p| p.building == b)
            .map(|p| p.node)
            .unwrap();
    assert_eq!(s.w.graph.node(door_node).pos, door);
    let walk =
        s.w.graph
            .edges
            .iter()
            .filter(|e| !e.removed && e.road == s.lane)
            .flat_map(|e| [e.a, e.b])
            .filter_map(|n| s.w.graph.route_open(n, door_node, Mode::Walk))
            .map(|r| r.length_mm)
            .min()
            .unwrap();
    assert!(walk <= 25_000, "{walk}");
}

/// Where the station shot's camera stands.
fn station_stand(s: &review::Scene) -> ec_sim_core::PosMm {
    match s
        .shots
        .iter()
        .find(|x| x.id == "station_street")
        .unwrap()
        .view
    {
        View::Street { stand, .. } => stand,
        ref v => panic!("{v:?}"),
    }
}

#[test]
fn the_station_check_fails_once_the_stations_street_is_cut_off() {
    // Review finding: check 7 measured from whichever street corner was
    // nearest the station, so a station street cut off from everything
    // else still passed (its own corner is 5 m from the door).
    let s = review::scene();
    let (ok, detail) = review_report::station_walk(&s.w, &s);
    assert!(ok, "{detail}");
    let stand = station_stand(&s);
    let mut cut = review::scene();
    let w = &cut.w;
    let road = w
        .graph
        .edges
        .iter()
        .filter(|e| !e.removed && e.kind == EdgeKind::Street && e.road.is_some())
        .min_by_key(|e| {
            let (a, b) = (w.graph.node(e.a).pos, w.graph.node(e.b).pos);
            closest_on_segment(stand, a, b).0.dist_mm(stand)
        })
        .and_then(|e| e.road)
        .unwrap();
    // Every other road that meets it, taken away: an island.
    let nodes: Vec<_> = w
        .graph
        .edges
        .iter()
        .filter(|e| !e.removed && e.road == Some(road))
        .flat_map(|e| [e.a, e.b])
        .collect();
    let mut others: Vec<_> = w
        .graph
        .edges
        .iter()
        .filter(|e| !e.removed && e.kind == EdgeKind::Street)
        .filter(|e| e.road.is_some() && e.road != Some(road))
        .filter(|e| nodes.contains(&e.a) || nodes.contains(&e.b))
        .filter_map(|e| e.road)
        .collect();
    others.sort();
    others.dedup();
    assert!(!others.is_empty());
    for r in others {
        let res = cut.w.submit(Command::RemoveRoad { road: r });
        assert!(res.is_ok(), "{r:?}: {res:?}");
    }
    let (ok, detail) = review_report::station_walk(&cut.w, &cut);
    assert!(!ok, "still passes: {detail}");
}

#[test]
fn each_light_has_its_sky_its_roads_and_a_train_at_the_platform() {
    let s = review::scene();
    for light in Light::ALL {
        let w = review::world_at(&s, light);
        assert_eq!(w.tick, light.when());
        assert_eq!(w.weather.now.sky, light.sky());
        let wet = w.surface.paving_um >= WET_UM;
        assert_eq!(wet, light == Light::WetDusk, "{light:?}");
        assert_eq!(
            ec_sim::weather::dark_at(w.tick),
            light == Light::WetDusk,
            "{light:?}"
        );
        let standing = w.rail.runs.iter().any(|r| {
            r.phase == ec_sim::rail::TrainPhase::AtStation
                && r.calls.get(r.next as usize).map(|c| c.station) == Some(s.station)
        });
        assert!(standing, "{light:?}: a train at Alderfield");
    }
    // The scene itself holds an overcast sky from the start.
    assert_eq!(s.w.weather.now.sky, Sky::Overcast);
}

#[test]
fn every_street_level_camera_stands_on_open_ground() {
    let s = review::scene();
    let mut streets = 0;
    for sh in &s.shots {
        if let View::Street { stand, look_at } = &sh.view {
            streets += 1;
            assert!(!review::inside_building(&s.w, *stand), "{}", sh.id);
            assert!(stand.dist_mm(*look_at) > 5_000, "{}", sh.id);
        }
    }
    assert!(streets >= 5);
    assert_eq!(
        s.shots
            .iter()
            .filter(|x| matches!(x.view, View::Ride { .. }))
            .count(),
        1
    );
}

#[test]
fn no_asset_is_called_production_until_it_is_approved() {
    assert!(ASSETS.iter().all(|a| !a.readiness.production()));
    assert!(review::Readiness::FounderApproved.production());
    assert!(!review::Readiness::VisuallyValidated.production());
    assert!(ASSETS
        .iter()
        .all(|a| !a.provenance.is_empty() && !a.target.is_empty()));
}

#[test]
fn the_review_report_passes() {
    let r = ec_sim::review_report::run();
    for c in &r.checks {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
    assert_eq!(r.checks.len(), 11);
    assert_eq!(r.lights.len(), 2);
}
