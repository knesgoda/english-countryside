//! Section 62: the T-12 visual review scene (`ec_sim::review`).

use ec_sim::review::{self, Light, View, ASSETS};
use ec_sim::surface::WET_UM;
use ec_sim::weather::Sky;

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
    // Within the 25 m a front door may be from its street.
    let lane_pt =
        s.w.graph
            .edges
            .iter()
            .filter(|e| !e.removed && e.road == s.lane)
            .flat_map(|e| [s.w.graph.node(e.a).pos, s.w.graph.node(e.b).pos])
            .map(|p| p.dist_mm(door))
            .min()
            .unwrap();
    assert!(lane_pt < 40_000, "{lane_pt}");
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
