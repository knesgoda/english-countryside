//! The T-12 review run (Section 62, G4): `ec_game --review` opens the
//! review scene (`ec_sim::review`), takes every shot in overcast daylight
//! and then in wet dusk, saves each picture to `out/review/` and writes a
//! manifest with what was drawn for each (meshes, triangles, materials)
//! and a blank verdict for the reviewer, then closes. The world is paused
//! throughout: the review only moves the camera.

use crate::street_view::{self, Vehicle, Walker};
use bevy::prelude::*;
use ec_sim::rail::TrainPhase;
use ec_sim::review::{Light, Shot, View, ASSETS};
use ec_sim::World as SimWorld;
use ec_sim_core::ids::PlaceId;
use ec_sim_core::time::fmt_hm;
use ec_sim_core::PosMm;
use std::path::PathBuf;

/// Frames to wait after the world changes (everything is drawn again),
/// before each other shot, and after a capture before moving on.
pub const WAIT_FIRST: u32 = 150;
pub const WAIT: u32 = 45;
pub const AFTER: u32 = 8;
/// Frames after the last capture before the manifest is written and the
/// game closes (the last picture is saved by then).
pub const CLOSE: u32 = 60;
/// Looking a little down at street level.
const STREET_PITCH: f32 = -0.03;

/// Where the camera goes for a shot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Cam {
    Aerial { focus: Vec3, dist: f32, yaw: f32 },
    Street(Walker),
    Ride(Vehicle, f32),
}

/// A point on the ground in the view's metres.
pub fn ground(p: PosMm) -> Vec3 {
    Vec3::new(p.x as f32 / 1000.0, 0.0, -(p.y as f32) / 1000.0)
}

/// The train standing at `station`, if one is.
pub fn train_at(w: &SimWorld, station: PlaceId) -> Option<u32> {
    w.rail
        .runs
        .iter()
        .find(|r| {
            r.phase == TrainPhase::AtStation
                && r.calls.get(r.next as usize).map(|c| c.station) == Some(station)
        })
        .map(|r| r.id)
}

/// The camera for a view, or None (a ride with no train at the platform).
pub fn camera_for(w: &SimWorld, view: &View) -> Option<Cam> {
    match view {
        View::Aerial {
            focus,
            toward,
            dist_m,
        } => Some(Cam::Aerial {
            focus: ground(*focus),
            dist: *dist_m as f32,
            yaw: street_view::yaw_of(ground(*toward) - ground(*focus)),
        }),
        View::Street { stand, look_at } => {
            let at = ground(*stand);
            Some(Cam::Street(Walker {
                at,
                yaw: street_view::yaw_of(ground(*look_at) - at),
                pitch: STREET_PITCH,
            }))
        }
        View::Ride { station, look_deg } => Some(Cam::Ride(
            Vehicle::Train(train_at(w, *station)?),
            (*look_deg as f32).to_radians(),
        )),
    }
}

/// Every shot in every light: the daylight ones first, then dusk.
pub fn steps(shots: usize) -> Vec<(Light, usize)> {
    Light::ALL
        .iter()
        .flat_map(|l| (0..shots).map(move |i| (*l, i)))
        .collect()
}

/// A shot's picture.
pub fn file_name(light: Light, shot: &Shot) -> String {
    format!("{}_{}.png", light.slug(), shot.id)
}

/// What was drawn for a shot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Drawn {
    /// Meshes in the scene, and those in view.
    pub meshes: usize,
    pub in_view: usize,
    /// Triangles of the meshes in view.
    pub triangles: u64,
    /// Different materials among them.
    pub materials: usize,
}

/// A mesh's triangles (from its indices, or its vertices if it has none).
pub fn triangles(m: &Mesh) -> u64 {
    match m.indices() {
        Some(i) => i.len() as u64 / 3,
        None => m.count_vertices() as u64 / 3,
    }
}

/// One picture taken.
#[derive(Clone, Debug)]
pub struct Row {
    pub light: Light,
    pub shot: Shot,
    pub file: String,
    pub when: String,
    pub drawn: Drawn,
    /// Why there is no picture (a ride with no train).
    pub missing: Option<String>,
}

/// The run under way.
#[derive(Resource)]
pub struct ReviewRun {
    pub shots: Vec<Shot>,
    pub steps: Vec<(Light, usize)>,
    pub i: usize,
    pub frames: u32,
    pub wait: u32,
    pub light: Light,
    /// The wet-dusk world, taken when its shots begin.
    pub dusk: Option<SimWorld>,
    pub out: PathBuf,
    pub rows: Vec<Row>,
}

impl ReviewRun {
    pub fn new(shots: Vec<Shot>, dusk: SimWorld, out: PathBuf) -> Self {
        let steps = steps(shots.len());
        ReviewRun {
            shots,
            steps,
            i: 0,
            frames: 0,
            wait: WAIT_FIRST,
            light: Light::Overcast,
            dusk: Some(dusk),
            out,
            rows: Vec::new(),
        }
    }
}

/// The manifest: every picture with its camera, what was drawn and a blank
/// verdict, then the asset register.
pub fn manifest(rows: &[Row], build: &str) -> String {
    let mut s = String::new();
    s.push_str("# T-12 review run: the pictures\n\n");
    s.push_str(&format!(
        "Build: {build}. Taken by `cargo run --release -p ec_game -- --review` (the window, 1600 x 900). Every asset in them is a simulation placeholder; see the register below. The scene and its checks: `ec_headless review`. The kit: `docs/playtest/T-12_G4_kit.md`.\n\n"
    ));
    s.push_str("Level of detail: none. Every placeholder mesh is drawn at one level whatever its distance (no LOD yet), so the triangle counts below are the whole cost of each view.\n\n");
    s.push_str("| Light | Shot | Picture | Game time | Meshes in view (of all) | Triangles in view | Materials |\n|---|---|---|---|---|---|---|\n");
    for r in rows {
        match &r.missing {
            Some(why) => s.push_str(&format!(
                "| {} | {} | none: {why} | {} | | | |\n",
                r.light.label(),
                r.shot.id,
                r.when
            )),
            None => s.push_str(&format!(
                "| {} | {} | `{}` | {} | {} ({}) | {} | {} |\n",
                r.light.label(),
                r.shot.id,
                r.file,
                r.when,
                r.drawn.in_view,
                r.drawn.meshes,
                r.drawn.triangles,
                r.drawn.materials
            )),
        }
    }
    s.push_str("\n## For the reviewer\n\nFor each picture: compare with the references named, then write Pass, Minor or Major and the defects seen (ART-02: inspect the actual image; a picture that was taken is not a picture that passed).\n\n");
    for r in rows {
        s.push_str(&format!(
            "### {} ({})\n\n- Picture: `{}`\n- Answers: {}\n- Look for: {}\n- Verdict: ____\n- Defects: ____\n\n",
            r.shot.title,
            r.light.label(),
            r.file,
            r.shot.refs,
            r.shot.look_for
        ));
    }
    s.push_str("## The asset register (ART-05)\n\n| Asset | Category | Readiness | Judged against |\n|---|---|---|---|\n");
    for a in ASSETS {
        s.push_str(&format!(
            "| {} | {} | {} | {} |\n",
            a.name,
            a.category,
            a.readiness.label(),
            a.target
        ));
    }
    s
}

/// When a picture was taken, in game time.
pub fn when(w: &SimWorld) -> String {
    fmt_hm(w.tick)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ec_sim::review;

    #[test]
    fn every_shot_is_taken_in_both_lights_daylight_first() {
        let s = steps(3);
        assert_eq!(
            s,
            vec![
                (Light::Overcast, 0),
                (Light::Overcast, 1),
                (Light::Overcast, 2),
                (Light::WetDusk, 0),
                (Light::WetDusk, 1),
                (Light::WetDusk, 2),
            ]
        );
    }

    #[test]
    fn each_shot_puts_the_camera_where_the_scene_says() {
        let sc = review::scene();
        let day = review::world_at(&sc, Light::Overcast);
        let mut names = std::collections::BTreeSet::new();
        for sh in &sc.shots {
            let cam = camera_for(&day, &sh.view).expect("a camera for every shot");
            assert!(names.insert(file_name(Light::Overcast, sh)));
            match (&sh.view, cam) {
                (View::Street { stand, look_at }, Cam::Street(wk)) => {
                    assert_eq!(wk.at, ground(*stand));
                    // Facing what it looks at.
                    let f = street_view::facing(wk.yaw);
                    let to = (ground(*look_at) - wk.at).normalize();
                    assert!(f.dot(to) > 0.999, "{}", sh.id);
                    assert!(!street_view::walk_blocked(&day, wk.at), "{}", sh.id);
                }
                (View::Aerial { dist_m, .. }, Cam::Aerial { dist, .. }) => {
                    assert_eq!(*dist_m as f32, dist);
                }
                (View::Ride { station, .. }, Cam::Ride(Vehicle::Train(id), look)) => {
                    assert_eq!(train_at(&day, *station), Some(id));
                    assert!((look - 1.1).abs() < 0.01);
                    // The seat is at the platform.
                    let (eye, _) = street_view::seat(&day, Vehicle::Train(id), 0.0).unwrap();
                    let p = ground(day.graph.node(day.place(*station).node).pos);
                    assert!(eye.with_y(0.0).distance(p) < 80.0, "{eye}");
                }
                (v, c) => panic!("{}: {v:?} gave {c:?}", sh.id),
            }
        }
        // And at dusk the train is there too.
        let dusk = review::world_at(&sc, Light::WetDusk);
        let ride = sc
            .shots
            .iter()
            .find(|s| matches!(s.view, View::Ride { .. }))
            .unwrap();
        assert!(matches!(
            camera_for(&dusk, &ride.view),
            Some(Cam::Ride(Vehicle::Train(_), _))
        ));
    }

    #[test]
    fn the_manifest_lists_every_picture_with_a_blank_verdict_and_the_register() {
        let sc = review::scene();
        let rows: Vec<Row> = steps(2)
            .into_iter()
            .map(|(light, i)| Row {
                light,
                shot: sc.shots[i].clone(),
                file: file_name(light, &sc.shots[i]),
                when: "Day 1 11:27".into(),
                drawn: Drawn {
                    meshes: 900,
                    in_view: 300,
                    triangles: 12_345,
                    materials: 40,
                },
                missing: (i == 1 && light == Light::WetDusk).then(|| "no train".into()),
            })
            .collect();
        let m = manifest(&rows, "test");
        assert!(m.contains("| overcast daylight | cottage_street | `day_cottage_street.png` | Day 1 11:27 | 300 (900) | 12345 | 40 |"), "{m}");
        assert!(m.contains("none: no train"));
        assert_eq!(m.matches("- Verdict: ____").count(), 4);
        assert!(m.contains("simulation placeholder"));
        assert!(m.contains("no LOD yet"));
    }

    #[test]
    fn triangles_are_counted_from_the_mesh() {
        let cube = Mesh::from(Cuboid::new(1.0, 1.0, 1.0));
        assert_eq!(triangles(&cube), 12);
    }
}
