//! Placing a building precisely (SYS-03, Section 50): its heading in tenths
//! of a degree, nudges, facing the street with a setback, and the command
//! that places it. The game works in degrees; the command it sends carries
//! whole numbers only, so the journal replays exactly.

use ec_sim::construction::{street_pose, Pose};
use ec_sim::geo::Graph;
use ec_sim::world::Command;
use ec_sim_core::PosMm;

/// A full turn in tenths of a degree.
pub const FULL: i32 = 3_600;
/// A quarter turn in tenths of a degree.
pub const QUARTER: i32 = 900;
/// How far a street may be for the ghost to turn to face it, mm.
pub const STREET_REACH_MM: i64 = 40_000;
/// Setback limits, mm: half a carriageway at least, and within a door's
/// reach of the street.
pub const SETBACK_MIN_MM: i64 = 3_000;
pub const SETBACK_MAX_MM: i64 = 20_000;

/// A heading kept within one turn.
pub fn wrap(h: i32) -> i32 {
    h.rem_euclid(FULL)
}

/// The facing for a heading: 0 faces south, 900 east, 1800 north, 2700
/// west (counter-clockwise from south, as the quarter turns go). Quarter
/// turns give exact unit facings.
pub fn face_of(heading: i32) -> (i64, i64) {
    match wrap(heading) {
        0 => (0, -1),
        900 => (1, 0),
        1800 => (0, 1),
        2700 => (-1, 0),
        h => {
            let r = (h as f64 / 10.0).to_radians();
            (
                (r.sin() * 1_000_000.0).round() as i64,
                (-r.cos() * 1_000_000.0).round() as i64,
            )
        }
    }
}

/// The heading of a facing, to the nearest tenth of a degree.
pub fn heading_of(face: (i64, i64)) -> i32 {
    let a = (face.0 as f64).atan2(-(face.1 as f64)).to_degrees();
    wrap((a * 10.0).round() as i32)
}

/// The quarter turn a heading is, if it is one.
pub fn quarter_of(heading: i32) -> Option<u32> {
    let h = wrap(heading);
    (h % QUARTER == 0).then_some((h / QUARTER) as u32)
}

/// Words for a heading, for the panel ("front south", "front 30.0°").
pub fn heading_words(heading: i32) -> String {
    match quarter_of(heading) {
        Some(q) => ["front south", "front east", "front north", "front west"][q as usize].into(),
        None => format!("front {:.1}° from south", wrap(heading) as f64 / 10.0),
    }
}

/// The command that places `def` at this pose: the old quarter-turn
/// command when the pose is a quarter turn, so such builds replay as
/// before.
pub fn place_command(def: &str, pose: Pose) -> Command {
    let (x, y) = pose.face;
    let axis = if x == 0 || y == 0 {
        (x.signum(), y.signum())
    } else {
        (x, y)
    };
    match axis {
        (0, -1) => quarter(def, pose.front, 0),
        (1, 0) => quarter(def, pose.front, 1),
        (0, 1) => quarter(def, pose.front, 2),
        (-1, 0) => quarter(def, pose.front, 3),
        _ => Command::PlaceBuildingAt {
            def: def.into(),
            front: pose.front,
            face_x: x,
            face_y: y,
        },
    }
}

/// The command that builds `def` at `pose`, in freedom mode when `free`
/// (GP-001: always at an angle, so the mode travels with it).
pub fn place_command_as(def: &str, pose: Pose, free: bool) -> Command {
    if !free {
        return place_command(def, pose);
    }
    Command::PlaceBuildingFree {
        def: def.into(),
        front: pose.front,
        face_x: pose.face.0,
        face_y: pose.face.1,
    }
}

fn quarter(def: &str, front: PosMm, rot: u32) -> Command {
    Command::PlaceBuilding {
        def: def.into(),
        front,
        rot,
    }
}

/// The pose a placing command asks for.
pub fn pose_of(c: &Command) -> Option<Pose> {
    match c {
        Command::PlaceBuilding { front, rot, .. } => Some(Pose::quarter(*front, *rot)),
        Command::PlaceBuildingAt {
            front,
            face_x,
            face_y,
            ..
        }
        | Command::PlaceBuildingFree {
            front,
            face_x,
            face_y,
            ..
        } => Some(Pose {
            front: *front,
            face: (*face_x, *face_y),
        }),
        _ => None,
    }
}

/// A placing command turned by `by` tenths of a degree about its front
/// centre.
pub fn turned(c: &Command, by: i32) -> Option<Command> {
    let pose = pose_of(c)?;
    let def = c.placed_def()?;
    let h = heading_of(pose.face) + by;
    Some(place_command_as(
        def,
        Pose {
            front: pose.front,
            face: face_of(h),
        },
        c.placed_free(),
    ))
}

/// Where the ghost stands: facing the nearest street with the setback if
/// asked (and a street is near), else at `at` with the heading.
pub fn ghost_pose(g: &Graph, at: PosMm, heading: i32, face_street: bool, setback: i64) -> Pose {
    if face_street {
        if let Some(p) = street_pose(g, at, setback, STREET_REACH_MM) {
            return p;
        }
    }
    Pose {
        front: at,
        face: face_of(heading),
    }
}
