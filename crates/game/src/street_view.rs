//! Street level and riding (Section 61, G4): walk the village at eye
//! height, and ride a train or the county bus from a window seat. The PRD
//! asks for "street-level exploration, follow resident/vehicle and
//! passenger train view" with "no camera-radius dependence in authoritative
//! simulation", and "Ride/follow train or bus and observe correct route;
//! camera does not affect schedule". Everything here reads the simulation
//! (`&World`) and moves only the camera: an observer, not an avatar.

use bevy::prelude::*;
use ec_placeholder_view::{bus_visuals, rail_visuals, P3};
use ec_sim::model::PlaceKind;
use ec_sim::World as SimWorld;
use ec_sim_core::ids::BusId;
use ec_sim_core::time::fmt_clock;
use ec_sim_core::{PosMm, TICKS_PER_DAY};

/// Eye height when walking, m.
pub const EYE_M: f32 = 1.65;
/// Walking and hurrying (Shift), m a second.
pub const WALK_M_S: f32 = 1.4;
pub const RUN_M_S: f32 = 4.5;
/// Turning (Q/E), radians a second; looking up and down (+/-).
pub const TURN_RAD_S: f32 = 1.4;
pub const TILT_RAD_S: f32 = 0.9;
/// How far up or down one can look, radians.
pub const TILT_MAX: f32 = 1.2;
/// A move between views takes this long, s.
pub const BLEND_S: f32 = 0.9;
/// A window seat on a train: above the rail (a car's floor about 1.1 m up,
/// a seated eye 1.2 m above it) and to the right of the middle.
pub const TRAIN_SEAT_UP_M: f32 = 2.3;
pub const TRAIN_SEAT_SIDE_M: f32 = 0.8;
/// On the bus: a seat behind the driver's side window.
pub const BUS_SEAT_UP_M: f32 = 2.0;
pub const BUS_SEAT_SIDE_M: f32 = 0.6;
/// While walking or riding, the camera's distance for the rain, rings and
/// mist drawn round the eye, m.
pub const NEAR_DIST: f32 = 25.0;
/// Looking out of a seat at first: this far right of straight ahead (out of
/// the window, a little forward), radians.
pub const SEAT_LOOK: f32 = 1.1;

/// What one can ride.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Vehicle {
    /// A train, by its run.
    Train(u32),
    Bus(BusId),
}

/// How the village is seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The usual camera above the village.
    Aerial,
    /// Walking at eye height.
    Street,
    Ride(Vehicle),
}

/// Someone walking: where they stand on the ground, which way they face
/// (as the aerial camera's yaw: 0 looks north) and how far up they look.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Walker {
    pub at: Vec3,
    pub yaw: f32,
    pub pitch: f32,
}

impl Default for Walker {
    fn default() -> Self {
        Walker {
            at: Vec3::ZERO,
            yaw: 0.0,
            pitch: -0.05,
        }
    }
}

/// The view: the mode, the walker, how one looks round from a seat, and a
/// move between views under way.
#[derive(Resource, Clone, Debug)]
pub struct Viewer {
    pub mode: Mode,
    pub walker: Walker,
    /// From a seat: radians right of straight ahead, and up or down.
    pub look: f32,
    pub look_pitch: f32,
    /// Where the camera was when a move began, and how far through it is
    /// (0 to 1).
    pub blend: Option<(Transform, f32)>,
    /// Where the seat was last (to step off, or come back up, when the
    /// vehicle goes).
    pub last_seat: Option<(Vec3, Vec3)>,
    /// QA: ride the nearest train or bus as soon as one is on the map.
    pub want_ride: bool,
    /// How far out the aerial camera was, to go back to.
    pub aerial_dist: f32,
    /// The world this view was of (the game's count of worlds opened):
    /// when a save is opened or another region made the view goes back up.
    pub world_no: u32,
}

impl Viewer {
    /// A different world (a save opened, another region): walking and
    /// riding were in the old one, so the view goes back up and forgets
    /// the seat.
    pub fn new_world(&mut self, world_no: u32) {
        self.world_no = world_no;
        self.mode = Mode::Aerial;
        self.walker = Walker::default();
        self.blend = None;
        self.last_seat = None;
    }
}

impl Default for Viewer {
    fn default() -> Self {
        Viewer {
            mode: Mode::Aerial,
            walker: Walker::default(),
            look: SEAT_LOOK,
            look_pitch: -0.08,
            blend: None,
            last_seat: None,
            want_ride: false,
            aerial_dist: 150.0,
            world_no: 0,
        }
    }
}

/// The ground point under a view position.
pub fn to_mm(v: Vec3) -> PosMm {
    PosMm::new(
        (v.x * 1000.0).round() as i64,
        (-v.z * 1000.0).round() as i64,
        0,
    )
}

fn v3(p: P3) -> Vec3 {
    Vec3::new(p.x, p.z, -p.y)
}

/// The direction a yaw faces on the ground (0: north, -z).
pub fn facing(yaw: f32) -> Vec3 {
    Vec3::new(-yaw.sin(), 0.0, -yaw.cos())
}

/// The yaw that faces `dir` on the ground.
pub fn yaw_of(dir: Vec3) -> f32 {
    (-dir.x).atan2(-dir.z)
}

/// The aerial camera's place and aim: behind and above its focus, as the
/// game has always had it.
pub fn aerial_transform(focus: Vec3, dist: f32, yaw: f32) -> Transform {
    let (s, c) = yaw.sin_cos();
    let eye = focus + Vec3::new(s, 0.0, c) * dist * 0.75 + Vec3::Y * dist * 0.75;
    Transform::from_translation(eye).looking_at(focus, Vec3::Y)
}

/// The walker's eye.
pub fn walker_transform(w: &Walker) -> Transform {
    Transform::from_translation(w.at.with_y(0.0) + Vec3::Y * EYE_M).with_rotation(Quat::from_euler(
        EulerRot::YXZ,
        w.yaw,
        w.pitch,
        0.0,
    ))
}

/// Coming down from above: standing where the camera looked (or, if that
/// is inside a building, just outside it), facing the same way.
pub fn walker_from_aerial(focus: Vec3, yaw: f32, blocked: impl Fn(Vec3) -> bool) -> Walker {
    Walker {
        at: clear_of(focus, blocked),
        yaw,
        ..Walker::default()
    }
}

/// The nearest open ground to `p`: `p` itself if it is not inside a
/// building, else the first open point on rings half a metre apart (16
/// ways round), out to 60 m; `p` if there is none.
pub fn clear_of(p: Vec3, blocked: impl Fn(Vec3) -> bool) -> Vec3 {
    let p = p.with_y(0.0);
    if !blocked(p) {
        return p;
    }
    for ring in 1..=120 {
        let r = ring as f32 * 0.5;
        for k in 0..16 {
            let a = k as f32 * std::f32::consts::TAU / 16.0;
            let q = p + Vec3::new(a.cos(), 0.0, a.sin()) * r;
            if !blocked(q) {
                return q;
            }
        }
    }
    p
}

/// Is `p` (on the ground) inside a building? Station platforms can be
/// walked on.
pub fn walk_blocked(w: &SimWorld, p: Vec3) -> bool {
    let at = to_mm(p);
    w.graph.footprints.iter().any(|f| {
        f.inside(at)
            && !w
                .places
                .iter()
                .any(|pl| pl.building == f.building && pl.kind == PlaceKind::Station)
    })
}

/// One frame's walking: `fwd` and `side` from -1 to 1, `turn` (left +),
/// `tilt` (up +). A step into a building is refused; the walker slides
/// along its wall if they can. One already inside a building (one was
/// raised where they stood) may walk, to get out.
#[allow(clippy::too_many_arguments)]
pub fn walk(
    mut wk: Walker,
    fwd: f32,
    side: f32,
    turn: f32,
    tilt: f32,
    hurry: bool,
    dt: f32,
    blocked: impl Fn(Vec3) -> bool,
) -> Walker {
    wk.yaw += turn * TURN_RAD_S * dt;
    wk.pitch = (wk.pitch + tilt * TILT_RAD_S * dt).clamp(-TILT_MAX, TILT_MAX);
    let f = facing(wk.yaw);
    let right = f.cross(Vec3::Y);
    let mv = f * fwd + right * side;
    if mv.length_squared() < 1e-6 {
        return wk;
    }
    let speed = if hurry { RUN_M_S } else { WALK_M_S };
    let step = mv.normalize() * speed * dt;
    let inside = blocked(wk.at);
    for s in [
        step,
        Vec3::new(step.x, 0.0, 0.0),
        Vec3::new(0.0, 0.0, step.z),
    ] {
        if s.length_squared() > 1e-9 && (inside || !blocked(wk.at + s)) {
            wk.at += s;
            break;
        }
    }
    wk
}

/// A seat on `v` now (`alpha` of the way through the tick): the eye and the
/// way the vehicle faces; None once it is off the map.
pub fn seat(w: &SimWorld, v: Vehicle, alpha: f32) -> Option<(Vec3, Vec3)> {
    let (centre, heading, up, side) = match v {
        Vehicle::Train(run) => {
            let (_, trains) = rail_visuals(w, w.tick, w.tick + 1, alpha);
            let t = trains.into_iter().find(|t| t.run == run)?;
            let (p, h) = *t.cars.first()?;
            (p, h, TRAIN_SEAT_UP_M, TRAIN_SEAT_SIDE_M)
        }
        Vehicle::Bus(id) => {
            let b = bus_visuals(w, alpha).into_iter().find(|b| b.id == id)?;
            (b.pos, b.heading, BUS_SEAT_UP_M, BUS_SEAT_SIDE_M)
        }
    };
    let fwd = Vec3::new(heading.0, 0.0, -heading.1).normalize_or_zero();
    let right = fwd.cross(Vec3::Y);
    Some((v3(centre) + Vec3::Y * up + right * side, fwd))
}

/// The eye in a seat, looking `look` right of ahead and `pitch` up.
pub fn seat_transform(eye: Vec3, fwd: Vec3, look: f32, pitch: f32) -> Transform {
    let dir = Quat::from_rotation_y(-look) * fwd;
    Transform::from_translation(eye).with_rotation(Quat::from_euler(
        EulerRot::YXZ,
        yaw_of(dir),
        pitch,
        0.0,
    ))
}

/// Stepping off: on the ground beside the seat's side of the train or bus
/// (clear of it), or the other side if a building stands there, or the
/// nearest open ground; facing the way one was looking.
pub fn step_off(eye: Vec3, fwd: Vec3, look: f32, blocked: impl Fn(Vec3) -> bool) -> Walker {
    let ground = eye.with_y(0.0);
    let right = fwd.cross(Vec3::Y);
    // The seat is right of the middle: 2.5 m out on its side, 4 m across
    // on the other.
    let window = ground + right * 2.5;
    let at = [window, ground - right * 4.0]
        .into_iter()
        .find(|p| !blocked(*p))
        .unwrap_or_else(|| clear_of(window, &blocked));
    Walker {
        at,
        yaw: yaw_of(Quat::from_rotation_y(-look) * fwd),
        pitch: -0.05,
    }
}

/// The train or bus on the map nearest `near` (on the ground).
pub fn nearest_vehicle(w: &SimWorld, alpha: f32, near: Vec3) -> Option<Vehicle> {
    let (_, trains) = rail_visuals(w, w.tick, w.tick + 1, alpha);
    let near = near.with_y(0.0);
    let d = |p: P3| v3(p).with_y(0.0).distance(near);
    trains
        .iter()
        .filter_map(|t| t.cars.first().map(|c| (d(c.0), Vehicle::Train(t.run))))
        .chain(
            bus_visuals(w, alpha)
                .iter()
                .map(|b| (d(b.pos), Vehicle::Bus(b.id))),
        )
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|x| x.1)
}

/// Eases a move between views: slow out, slow in.
pub fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Part way (`k`, 0 to 1) from one camera to another.
pub fn blend(a: &Transform, b: &Transform, k: f32) -> Transform {
    let k = ease(k);
    Transform::from_translation(a.translation.lerp(b.translation, k))
        .with_rotation(a.rotation.slerp(b.rotation, k))
}

/// What the rider sees on the clock line.
pub fn ride_line(w: &SimWorld, v: Vehicle) -> String {
    match v {
        Vehicle::Train(id) => {
            let Some(r) = w.rail.runs.iter().find(|r| r.id == id) else {
                return "On a train".into();
            };
            let standing = r.phase == ec_sim::rail::TrainPhase::AtStation;
            let next = r
                .calls
                .get(r.next as usize)
                .map(|c| match (standing, c.arrived) {
                    (true, Some(a)) => format!(
                        "standing at {} since {}",
                        w.place(c.station).name,
                        fmt_clock(a)
                    ),
                    _ => format!("next {} at {}", w.place(c.station).name, fmt_clock(c.due)),
                })
                .unwrap_or_else(|| "on to the towns".into());
            format!(
                "RIDING the {} from the towns: {next}; {} on board",
                fmt_clock(r.leaves),
                r.riders.len()
            )
        }
        Vehicle::Bus(id) => {
            let n = w
                .bus
                .runs
                .iter()
                .find(|r| r.bus == id)
                .map(|r| r.riders.len())
                .unwrap_or(0);
            format!("RIDING the county bus: {n} on board")
        }
    }
}

/// Why there is nothing to ride, and when the next train leaves the towns.
pub fn nothing_to_ride(w: &SimWorld) -> String {
    let next = if w.rail.sections.is_empty() {
        None
    } else {
        w.rail_departures(w.tick).first().copied()
    };
    match next {
        Some(t) => {
            let when = match t / TICKS_PER_DAY - w.tick / TICKS_PER_DAY {
                0 => format!("at {}", fmt_clock(t)),
                1 => format!("tomorrow at {}", fmt_clock(t)),
                _ => format!("on day {} at {}", t / TICKS_PER_DAY + 1, fmt_clock(t)),
            };
            format!("No train or bus is on the map now; the next train leaves the towns {when}.")
        }
        None => "No train or bus is on the map now.".into(),
    }
}

/// The help line for the mode.
pub fn mode_help(m: Mode) -> &'static str {
    match m {
        Mode::Aerial => "",
        Mode::Street => {
            "STREET LEVEL: WASD/arrows walk (Shift hurries), Q/E turn, +/- look up/down, ` back up, Shift+` ride the nearest train or bus"
        }
        Mode::Ride(_) => "Q/E look round, +/- up/down, ` step off, Shift+` back up",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ec_sim::Command;
    use ec_sim_core::ids::BuildingId;
    use ec_sim_core::time::at;

    /// Map millimetres to the view's metres on the ground.
    fn ground(p: PosMm) -> Vec3 {
        Vec3::new(p.x as f32 / 1000.0, 0.0, -(p.y as f32) / 1000.0)
    }

    #[test]
    fn the_walker_sees_from_eye_height_the_way_they_face() {
        let wk = Walker {
            at: Vec3::new(10.0, 0.0, -20.0),
            yaw: 0.0,
            pitch: 0.0,
        };
        let t = walker_transform(&wk);
        assert_eq!(t.translation, Vec3::new(10.0, EYE_M, -20.0));
        assert!(
            (t.forward().as_vec3() - Vec3::NEG_Z).length() < 1e-5,
            "north"
        );
        let east = walker_transform(&Walker {
            yaw: -std::f32::consts::FRAC_PI_2,
            ..wk
        });
        assert!((east.forward().as_vec3() - Vec3::X).length() < 1e-5, "east");
        // Coming down from above faces the way the aerial camera looked.
        let cam = aerial_transform(Vec3::new(5.0, 0.0, 5.0), 80.0, 0.7);
        let down = walker_from_aerial(Vec3::new(5.0, 0.0, 5.0), 0.7, |_| false);
        let a = cam.forward().as_vec3().with_y(0.0).normalize();
        let b = walker_transform(&down)
            .forward()
            .as_vec3()
            .with_y(0.0)
            .normalize();
        assert!((a - b).length() < 1e-4, "{a} {b}");
        assert_eq!(down.at, Vec3::new(5.0, 0.0, 5.0));
    }

    #[test]
    fn walking_hurrying_turning_and_looking() {
        let free = |_: Vec3| false;
        let mut wk = Walker::default();
        for _ in 0..60 {
            wk = walk(wk, 1.0, 0.0, 0.0, 0.0, false, 1.0 / 60.0, free);
        }
        assert!(
            (wk.at.z + WALK_M_S).abs() < 1e-3,
            "a second north: {}",
            wk.at
        );
        let mut run = Walker::default();
        for _ in 0..60 {
            run = walk(run, 1.0, 0.0, 0.0, 0.0, true, 1.0 / 60.0, free);
        }
        assert!((run.at.z + RUN_M_S).abs() < 1e-3);
        // Sideways to the right is east when facing north.
        let s = walk(Walker::default(), 0.0, 1.0, 0.0, 0.0, false, 1.0, free);
        assert!(s.at.x > 1.3 && s.at.z.abs() < 1e-4);
        // Turning left raises the yaw; looking up is limited.
        let t = walk(Walker::default(), 0.0, 0.0, 1.0, 10.0, false, 1.0, free);
        assert!(t.yaw > 1.3);
        assert_eq!(t.pitch, TILT_MAX);
    }

    #[test]
    fn walls_stop_the_walker_and_platforms_do_not() {
        let (mut w, _) = ec_sim::t05::build(ec_sim::t05::T05_SEED);
        let f = w.graph.footprints[0].clone();
        let mid = Vec3::new(
            (f.min.x + f.max.x) as f32 / 2000.0,
            0.0,
            -((f.min.y + f.max.y) as f32 / 2000.0),
        );
        assert!(walk_blocked(&w, mid), "inside a building");
        // Start south of it and walk north into it for half a minute.
        let mut wk = Walker {
            at: Vec3::new(mid.x + 0.3, 0.0, -(f.min.y as f32 / 1000.0) + 4.0),
            yaw: 0.0,
            pitch: 0.0,
        };
        for _ in 0..(30 * 30) {
            wk = walk(wk, 1.0, 0.2, 0.0, 0.0, false, 1.0 / 30.0, |p| {
                walk_blocked(&w, p)
            });
            assert!(
                !walk_blocked(&w, wk.at),
                "walked into a building at {}",
                wk.at
            );
        }
        // Sliding along the wall it moved on to the east.
        assert!(wk.at.x > mid.x + 2.0, "{}", wk.at);
        // A station platform is walked on.
        w.run_until(at(1, 3, 0));
        let g = ec_sim::regiongen::generate(52).expect("plan");
        let st =
            g.w.places
                .iter()
                .find(|p| p.kind == PlaceKind::Station)
                .expect("a station");
        let fp =
            g.w.graph
                .footprints
                .iter()
                .find(|f| f.building == st.building)
                .expect("its platform");
        let on = Vec3::new(
            (fp.min.x + fp.max.x) as f32 / 2000.0,
            0.0,
            -((fp.min.y + fp.max.y) as f32 / 2000.0),
        );
        assert!(!walk_blocked(&g.w, on));
        let _ = BuildingId(0);
    }

    #[test]
    fn a_walker_inside_a_building_can_walk_out() {
        // Review finding: one put down inside a building (from above, off a
        // train, or a building raised where they stood) could never move.
        let (w, _) = ec_sim::t05::build(ec_sim::t05::T05_SEED);
        let f = w.graph.footprints[0].clone();
        let mid = Vec3::new(
            (f.min.x + f.max.x) as f32 / 2000.0,
            0.0,
            -((f.min.y + f.max.y) as f32 / 2000.0),
        );
        assert!(walk_blocked(&w, mid));
        let mut wk = Walker {
            at: mid,
            yaw: 0.0,
            pitch: 0.0,
        };
        for _ in 0..(20 * 30) {
            wk = walk(wk, 1.0, 0.0, 0.0, 0.0, false, 1.0 / 30.0, |p| {
                walk_blocked(&w, p)
            });
        }
        assert!(wk.at.distance(mid) > 5.0, "stuck at {}", wk.at);
        assert!(!walk_blocked(&w, wk.at), "walked out: {}", wk.at);
    }

    #[test]
    fn coming_down_onto_a_building_lands_just_outside_it() {
        // Review finding: ` over a building put the walker inside it.
        let (w, _) = ec_sim::t05::build(ec_sim::t05::T05_SEED);
        for f in w.graph.footprints.iter().take(12) {
            let mid = Vec3::new(
                (f.min.x + f.max.x) as f32 / 2000.0,
                0.0,
                -((f.min.y + f.max.y) as f32 / 2000.0),
            );
            if !walk_blocked(&w, mid) {
                continue;
            }
            let wk = walker_from_aerial(mid, 0.3, |p| walk_blocked(&w, p));
            assert!(!walk_blocked(&w, wk.at), "inside at {}", wk.at);
            assert!(wk.at.distance(mid) < 30.0, "far off at {}", wk.at);
            assert_eq!(wk.yaw, 0.3);
        }
        // Open ground stays where it is.
        let open = Vec3::new(0.0, 0.0, 400.0);
        assert!(!walk_blocked(&w, open));
        assert_eq!(
            walker_from_aerial(open, 0.0, |p| walk_blocked(&w, p)).at,
            open
        );
    }

    #[test]
    fn stepping_off_beside_a_building_lands_clear_of_it() {
        // Review finding: the spot beside the seat was never checked.
        let (w, id) = region_with_a_train();
        let (eye, fwd) = seat(&w, Vehicle::Train(id), 0.0).expect("on board");
        let ground = eye.with_y(0.0);
        let right = fwd.cross(Vec3::Y);
        // A building along the window side.
        let wall = |p: Vec3| (p - ground).dot(right) > 1.0;
        let wk = step_off(eye, fwd, SEAT_LOOK, wall);
        assert!(!wall(wk.at), "{}", wk.at);
        let off = (wk.at - ground).dot(right);
        assert!(off < -3.0, "the other side: {off}");
        // Buildings both sides for 20 m: the nearest open ground.
        let both = |p: Vec3| (p - ground).dot(right).abs() > 1.0 && p.distance(ground) < 20.0;
        let wk = step_off(eye, fwd, SEAT_LOOK, both);
        assert!(!both(wk.at), "{}", wk.at);
        assert!(wk.at.distance(ground) < 4.0, "{}", wk.at);
    }

    #[test]
    fn a_new_world_brings_the_view_back_up() {
        // Review finding: a ride or a walk carried on into a save just
        // opened or another region.
        let mut view = Viewer {
            mode: Mode::Ride(Vehicle::Train(3)),
            last_seat: Some((Vec3::ONE, Vec3::X)),
            blend: Some((Transform::IDENTITY, 0.5)),
            ..Viewer::default()
        };
        view.new_world(2);
        assert_eq!(view.mode, Mode::Aerial);
        assert_eq!(view.world_no, 2);
        assert!(view.last_seat.is_none() && view.blend.is_none());
    }

    #[test]
    fn after_the_last_train_the_next_is_tomorrow() {
        // Review finding: late at night the message gave tomorrow's first
        // train as if it were today's.
        let mut w = ec_sim::regiongen::generate(52).expect("plan").w;
        w.run_until(at(1, 23, 50));
        assert_eq!(nearest_vehicle(&w, 0.0, Vec3::ZERO), None);
        let m = nothing_to_ride(&w);
        assert!(m.contains("leaves the towns tomorrow at "), "{m}");
        // In the day it is today's.
        let mut w = ec_sim::regiongen::generate(52).expect("plan").w;
        w.run_until(at(1, 9, 50));
        let m = nothing_to_ride(&w);
        assert!(m.contains("leaves the towns at 10:"), "{m}");
    }

    #[test]
    fn moves_between_views_ease_in_and_out() {
        let a = Transform::from_xyz(0.0, 100.0, 0.0);
        let b = Transform::from_xyz(10.0, 1.65, 0.0).with_rotation(Quat::from_rotation_y(1.0));
        assert_eq!(blend(&a, &b, 0.0).translation, a.translation);
        assert_eq!(blend(&a, &b, 1.0).translation, b.translation);
        let m = blend(&a, &b, 0.5);
        assert!((m.translation.y - 50.825).abs() < 1e-3);
        assert!(ease(0.1) < 0.1 && ease(0.9) > 0.9, "slow at both ends");
    }

    /// The seed-52 region run on to its first train on the map.
    fn region_with_a_train() -> (SimWorld, u32) {
        let mut w = ec_sim::regiongen::generate(52).expect("plan").w;
        assert_eq!(nearest_vehicle(&w, 0.0, Vec3::ZERO), None);
        let none = nothing_to_ride(&w);
        assert!(none.contains("next train leaves the towns at "), "{none}");
        for _ in 0..(24 * 60) {
            let t = w.tick + 60;
            w.run_until(t);
            if let Some(Vehicle::Train(id)) = nearest_vehicle(&w, 0.0, Vec3::ZERO) {
                return (w, id);
            }
        }
        panic!("no train in a day");
    }

    #[test]
    fn a_train_ride_follows_the_line_and_calls_in_timetable_order() {
        let (mut w, id) = region_with_a_train();
        let line = w.line_points();
        let calls: Vec<_> = w
            .rail
            .runs
            .iter()
            .find(|r| r.id == id)
            .unwrap()
            .calls
            .clone();
        let near_line = |p: Vec3| {
            let at = to_mm(p);
            line.windows(2)
                .map(|s| {
                    let (a, b) = (ground(s[0]), ground(s[1]));
                    let ab = b - a;
                    let k = ((ground(at) - a).dot(ab) / ab.length_squared()).clamp(0.0, 1.0);
                    (a + ab * k).distance(ground(at))
                })
                .fold(f32::MAX, f32::min)
        };
        let mut passed = Vec::new();
        let mut seats = 0;
        while let Some((eye, fwd)) = seat(&w, Vehicle::Train(id), 0.5) {
            seats += 1;
            assert!((fwd.length() - 1.0).abs() < 1e-3);
            let d = near_line(eye);
            assert!(d <= TRAIN_SEAT_SIDE_M + 0.6, "{d} m from the line");
            // Seated above the rail, which climbs onto a bridge here and
            // there.
            let top = line.iter().map(|p| p.z as f32 / 1000.0).fold(0.0, f32::max);
            assert!(
                eye.y >= TRAIN_SEAT_UP_M - 0.01 && eye.y <= TRAIN_SEAT_UP_M + top + 0.01,
                "seated height {}",
                eye.y
            );
            // Standing at a call: the seat is at that call's platform.
            let r = w.rail.runs.iter().find(|r| r.id == id).unwrap();
            if r.phase == ec_sim::rail::TrainPhase::AtStation {
                let i = r.next as usize;
                let platform = w.rail_times().pos(calls[i].chain_mm);
                let d = ground(platform).distance(eye.with_y(0.0));
                assert!(d < 25.0, "{d} m from {}", w.place(calls[i].station).name);
                if passed.last() != Some(&i) {
                    passed.push(i);
                }
            }
            let t = w.tick + 5;
            w.run_until(t);
            assert!(seats < 10_000);
        }
        assert_eq!(
            passed,
            (0..calls.len()).collect::<Vec<_>>(),
            "every call, in timetable order"
        );
        // Gone off the map to the towns: the ride is over.
        assert_eq!(seat(&w, Vehicle::Train(id), 0.0), None);
    }

    #[test]
    fn riding_never_changes_the_timetable_or_anything_else() {
        let (a, id) = region_with_a_train();
        let mut ridden = a.clone();
        let mut alone = a.clone();
        let end = a.tick + 20 * 60;
        let mut lines = 0;
        while ridden.tick < end {
            let t = ridden.tick + 1;
            ridden.run_until(t);
            alone.run_until(t);
            if seat(&ridden, Vehicle::Train(id), 0.3).is_some() {
                lines += ride_line(&ridden, Vehicle::Train(id)).len();
                let _ = nearest_vehicle(&ridden, 0.3, Vec3::ZERO);
            }
        }
        assert!(lines > 0);
        assert_eq!(ridden.state_hash(), alone.state_hash());
        assert_eq!(ridden.rail.runs, alone.rail.runs);
    }

    #[test]
    fn stepping_off_lands_clear_of_the_train_facing_where_one_looked() {
        let (w, id) = region_with_a_train();
        let (eye, fwd) = seat(&w, Vehicle::Train(id), 0.0).expect("on board");
        let wk = step_off(eye, fwd, SEAT_LOOK, |p| walk_blocked(&w, p));
        assert_eq!(wk.at.y, 0.0, "on the ground");
        let (_, trains) = rail_visuals(&w, w.tick, w.tick + 1, 0.0);
        let car = v3(trains.iter().find(|t| t.run == id).unwrap().cars[0].0).with_y(0.0);
        // Out of the car's 2.8 m width, on the window side.
        let off = (wk.at - car).dot(fwd.cross(Vec3::Y));
        assert!(off > 1.4 && off < 4.0, "{off}");
        let looked = seat_transform(eye, fwd, SEAT_LOOK, 0.0).forward().as_vec3();
        let now = walker_transform(&wk).forward().as_vec3();
        assert!((looked.with_y(0.0).normalize() - now.with_y(0.0).normalize()).length() < 0.1);
    }

    #[test]
    fn the_seat_looks_out_of_the_window_and_round() {
        let fwd = Vec3::NEG_Z;
        let eye = Vec3::new(0.0, 2.3, 0.0);
        let t = seat_transform(eye, fwd, SEAT_LOOK, 0.0);
        let f = t.forward().as_vec3();
        assert!(
            f.x > 0.8 && f.z < 0.0,
            "out of the right window, a little ahead: {f}"
        );
        let ahead = seat_transform(eye, fwd, 0.0, 0.0).forward().as_vec3();
        assert!((ahead - fwd).length() < 1e-5);
    }

    #[test]
    fn the_bus_can_be_ridden_too() {
        let (mut w, _) = ec_sim::t05::build(ec_sim::t05::T05_SEED);
        w.run_until(at(1, 3, 0));
        w.submit(Command::PlaceBuilding {
            def: "ec.bus_stop".into(),
            front: PosMm::new(-40_000, -4_000, 0),
            rot: 2,
        })
        .expect("bus stop");
        let mut found = None;
        for _ in 0..(20 * 60) {
            let t = w.tick + 60;
            w.run_until(t);
            if let Some(Vehicle::Bus(b)) = nearest_vehicle(&w, 0.0, Vec3::ZERO) {
                found = Some(b);
                break;
            }
        }
        let b = found.expect("the bus comes");
        let (eye, fwd) = seat(&w, Vehicle::Bus(b), 0.0).expect("a seat");
        let bus = bus_visuals(&w, 0.0)
            .into_iter()
            .find(|x| x.id == b)
            .unwrap();
        assert!((eye.with_y(0.0) - v3(bus.pos).with_y(0.0)).length() < BUS_SEAT_SIDE_M + 0.01);
        assert!(fwd.length() > 0.99);
        assert!(ride_line(&w, Vehicle::Bus(b)).starts_with("RIDING the county bus"));
    }
}
