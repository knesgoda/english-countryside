//! Section 63 (T-31 at G4; SYS-27 COL-01, COL-03, COL-06): collision
//! scenes in the view, from `ec_placeholder_view::scene`.
//!
//! The scene's state comes from the case record; this only shows it. A
//! person hit falls (or drops to sitting) over a moment of real time when
//! the collision is fresh, and someone helped up gets up before walking on;
//! a harmless bump is a stumble. Everyone at a scene is drawn life-size so
//! the crews fit beside them (the placeholder walkers on the map are drawn
//! larger than life). No injury is drawn, ever.
//!
//! Presentation (COL-06): Standard shows the fall; Gentle skips every fall,
//! stumble and getting up, and puts a blanket over anyone lying, so nobody
//! is seen lying in the road. Either way nothing in the world changes.

use bevy::prelude::*;
use ec_placeholder_view::scene::{CasualtyVisual, Pose, Role, SceneVisual};
use ec_placeholder_view::P3;
use ec_sim::emergency::Service;
use ec_sim::model::Actor;
use ec_sim_core::Tick;
use std::collections::BTreeMap;

/// How collisions are shown (a view setting).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Presentation {
    /// The fall, getting up and stumbles are shown; never any injury.
    #[default]
    Standard,
    /// No fall, getting up or stumble; anyone lying is under a blanket.
    Gentle,
}

impl Presentation {
    pub fn label(self) -> &'static str {
        match self {
            Presentation::Standard => "standard (the fall is shown; no injury ever is)",
            Presentation::Gentle => "gentle (no falls; anyone lying is under a blanket)",
        }
    }
    pub fn next(self) -> Self {
        match self {
            Presentation::Standard => Presentation::Gentle,
            Presentation::Gentle => Presentation::Standard,
        }
    }
}

/// Real seconds a fall, getting up and a stumble take on screen.
pub const FALL_S: f32 = 0.7;
pub const GETUP_S: f32 = 1.0;
pub const STUMBLE_S: f32 = 0.6;
/// A fall is shown only for a collision this recent (game ticks) when it is
/// first seen: a scene opened from a save, or come upon later, is shown as
/// it is, with nothing replayed.
pub const FRESH: Tick = 60;

/// Life-size figure at a scene: radius and standing height (m).
pub const RADIUS: f32 = 0.25;
pub const HEIGHT: f32 = 1.7;
pub const SIT_HEIGHT: f32 = 0.9;
pub const KNEEL_HEIGHT: f32 = 1.15;
/// The stretcher's bed is this high (m).
pub const STRETCHER_Y: f32 = 0.65;
/// The placeholder walker's capsule: radius 0.8, 3.0 m tall.
const WALKER: (f32, f32) = (0.8, 3.0);

/// What the view remembers between frames (never the world).
#[derive(Resource, Default, Debug)]
pub struct SceneAnim {
    /// The world this is for: None before the first frame, so that what is
    /// there then (a save opened at the start) is shown as it is.
    pub world_no: Option<u32>,
    /// Everyone seen at a scene, as and where they were last drawn.
    pub seen: BTreeMap<Actor, (Pose, P3)>,
    /// Real time a fall began.
    pub falls: BTreeMap<Actor, f32>,
    /// Real time someone began getting up (from sitting or kneeling), and
    /// where they were drawn.
    pub getups: BTreeMap<Actor, (f32, Pose, P3)>,
    /// Real time a stumble began.
    pub stumbles: BTreeMap<Actor, f32>,
    /// Contacts (harmless or not) already looked at, in order.
    pub contacts_seen: usize,
    /// The scenes this frame (worked out once, then drawn).
    pub scenes: Vec<SceneVisual>,
}

impl SceneAnim {
    /// Brings the view's memory up to date with the scenes now. `contacts`
    /// is how many contacts there have been; `new_bumps` who was in each
    /// harmless one since [`SceneAnim::contacts_seen`]. `now` is real
    /// seconds.
    #[allow(clippy::too_many_arguments)]
    pub fn update(
        &mut self,
        scenes: Vec<SceneVisual>,
        contacts: usize,
        new_bumps: &[Actor],
        tick: Tick,
        world_no: u32,
        now: f32,
        present: Presentation,
    ) {
        let gentle = present == Presentation::Gentle;
        // Another world (a save opened, another region), or the first
        // frame: what is there is shown as it is.
        if self.world_no != Some(world_no) {
            *self = SceneAnim {
                world_no: Some(world_no),
                contacts_seen: contacts,
                ..Default::default()
            };
            for x in scenes.iter().flat_map(|s| s.casualties.iter()) {
                self.seen.insert(x.actor, (x.pose, x.pos));
            }
            self.scenes = scenes;
            return;
        }
        let mut here: BTreeMap<Actor, (Pose, P3)> = BTreeMap::new();
        for x in scenes.iter().flat_map(|s| s.casualties.iter()) {
            here.insert(x.actor, (x.pose, x.pos));
            if !self.seen.contains_key(&x.actor)
                && x.pose != Pose::Kneeling
                && tick.saturating_sub(x.at) <= FRESH
            {
                self.falls.insert(x.actor, now);
            }
        }
        // Gone from the scene: up and on their way from sitting or
        // kneeling (lying, they were taken away).
        for (a, (p, at)) in &self.seen {
            if !here.contains_key(a) && matches!(p, Pose::Sitting | Pose::Kneeling) {
                self.getups.insert(*a, (now, *p, *at));
            }
        }
        self.seen = here;
        for a in new_bumps {
            self.stumbles.insert(*a, now);
        }
        self.contacts_seen = contacts;
        self.scenes = scenes;
        // Gentle: no motion at all, including any already under way.
        if gentle {
            self.falls.clear();
            self.getups.clear();
            self.stumbles.clear();
        }
        self.falls.retain(|_, t| now - *t < FALL_S);
        self.getups.retain(|_, (t, _, _)| now - *t < GETUP_S);
        self.stumbles.retain(|_, t| now - *t < STUMBLE_S);
    }

    /// How far through their fall someone is (0 to 1), if falling.
    pub fn fall(&self, a: Actor, now: f32) -> Option<f32> {
        self.falls
            .get(&a)
            .map(|t| ((now - t) / FALL_S).clamp(0.0, 1.0))
    }
}

/// A map direction (x east, y north) in the view (x, -z).
fn dir3(along: (f32, f32)) -> Vec3 {
    Vec3::new(along.0, 0.0, -along.1).normalize_or(Vec3::X)
}

/// The rotation that tips a standing figure over by `frac` of a right
/// angle toward `along` (negative: leaning back).
pub fn tip(along: (f32, f32), frac: f32) -> Quat {
    let d = dir3(along);
    let axis = Vec3::Y.cross(d).normalize_or(Vec3::Z);
    // Turned first so its local X points along `d`: tipped over, local X is
    // then upright (a cover is flattened along it).
    let yaw = Quat::from_rotation_arc(Vec3::X, d);
    Quat::from_axis_angle(axis, frac * std::f32::consts::FRAC_PI_2) * yaw
}

/// The placeholder walker's transform for someone at a scene, in their
/// pose, `fall` (0 to 1) of the way through falling into it: from the
/// walker's size to life-size as they go down. The bool: drawn under a
/// cover or blanket (the caller picks the material).
pub fn figure(x: &CasualtyVisual, fall: Option<f32>, present: Presentation) -> (Transform, bool) {
    // Falling under its own weight: slow, then quick; from where they
    // stopped to where they are drawn (apart from anyone hit with them).
    let p = fall.map(|f| f * f).unwrap_or(1.0);
    let feet = bevy_at(x.stopped).lerp(bevy_at(x.pos), p);
    let r = WALKER.0 + (RADIUS - WALKER.0) * p;
    let size = |h: f32| Vec3::new(r / WALKER.0, h / WALKER.1, r / WALKER.0);
    let lying = |lift: f32, flat: f32| {
        let h = WALKER.1 + (HEIGHT - WALKER.1) * p;
        let rot = tip(x.along, p);
        let up = (p * std::f32::consts::FRAC_PI_2).sin();
        let centre = feet + rot * Vec3::Y * (h / 2.0) + Vec3::Y * (r * up + lift * p);
        let mut s = size(h);
        // Its local X is upright once it lies: flattened under a cover.
        s.x *= 1.0 - (1.0 - flat) * p;
        s.z *= 1.0 + (1.0 - flat) * 0.4 * p;
        Transform::from_translation(centre)
            .with_rotation(rot)
            .with_scale(s)
    };
    let upright = |h: f32, lean: f32| {
        let hh = WALKER.1 + (h - WALKER.1) * p;
        let rot = tip(x.along, -lean * p);
        Transform::from_translation(feet + rot * Vec3::Y * (hh / 2.0))
            .with_rotation(rot)
            .with_scale(size(hh))
    };
    let gentle = present == Presentation::Gentle;
    match x.pose {
        Pose::Lying => (lying(0.0, if gentle { 0.6 } else { 1.0 }), gentle),
        Pose::OnStretcher => (lying(STRETCHER_Y, if gentle { 0.6 } else { 1.0 }), gentle),
        Pose::Covered => (lying(0.0, 0.6), true),
        Pose::Sitting => (upright(SIT_HEIGHT, 0.15), false),
        Pose::Kneeling => (upright(KNEEL_HEIGHT, 0.0), false),
    }
}

/// The map's point in the view (x east, y north, z up to Bevy's y up).
fn bevy_at(p: P3) -> Vec3 {
    Vec3::new(p.x, p.z, -p.y)
}

/// Getting up from `from` (0 to 1 of the way), from where they were drawn
/// (`was`) to standing at `feet`: from life-size sitting or kneeling back to
/// the walker's size.
pub fn getting_up(was: P3, feet: Vec3, from: Pose, p: f32) -> Transform {
    let feet = bevy_at(was).lerp(feet, p);
    let h0 = match from {
        Pose::Sitting => SIT_HEIGHT,
        _ => KNEEL_HEIGHT,
    };
    let h = h0 + (WALKER.1 - h0) * p;
    let r = RADIUS + (WALKER.0 - RADIUS) * p;
    let rot = tip((1.0, 0.0), -0.15 * (1.0 - p));
    Transform::from_translation(feet + rot * Vec3::Y * (h / 2.0))
        .with_rotation(rot)
        .with_scale(Vec3::new(r / WALKER.0, h / WALKER.1, r / WALKER.0))
}

/// A stumble: a small sway (0 to 1 of the way through), back upright.
pub fn stumble(p: f32) -> Quat {
    let a = (p * std::f32::consts::TAU).sin() * 0.18 * (1.0 - p);
    Quat::from_rotation_z(a)
}

/// Blue lights show on the way under blue lights and while pulled up at a
/// scene (as crews do at a road scene), and not otherwise.
/// Only crews that come on blue lights (ambulance and police) leave them
/// on at the scene; the animal rescue van and the recovery truck do not.
pub fn lights_on(service: Service, blue: bool, at_scene: bool) -> bool {
    blue || (at_scene && matches!(service, Service::Ambulance | Service::Police))
}

/// From above, a vehicle pulled up at a scene has a ring on the road (a
/// mark for the map, like the incident rings: not at street level).
pub fn pulled_up_ring(aerial: bool, at_scene: bool) -> bool {
    aerial && at_scene
}

/// A dog's marker at heel is drawn unless a scene draws the dog (hurt, or
/// kept there unhurt).
pub fn dog_marker(down: bool, dog: Actor, scenes: &[SceneVisual]) -> bool {
    !down
        && !scenes
            .iter()
            .any(|s| s.casualties.iter().any(|x| x.actor == dog))
}

/// The colours of a scene: none of them red (non-graphic).
pub fn crew_colour(r: Role) -> Color {
    match r {
        Role::Paramedic => Color::srgb(0.18, 0.5, 0.3),
        Role::Officer => Color::srgb(0.1, 0.12, 0.3),
        Role::AnimalRescue => Color::srgb(0.25, 0.4, 0.3),
        Role::Recovery => Color::srgb(0.95, 0.6, 0.1),
    }
}
/// Hi-vis on officers and recovery crews.
pub const HI_VIS: Color = Color::srgb(0.85, 0.95, 0.15);
pub const COVER: Color = Color::srgb(0.45, 0.5, 0.46);
pub const BLANKET: Color = Color::srgb(0.4, 0.48, 0.6);
pub const STRETCHER: Color = Color::srgb(0.9, 0.85, 0.3);
pub const TAPE: Color = Color::srgb(0.2, 0.35, 0.9);
pub const TAPE_LIGHT: Color = Color::srgb(0.95, 0.95, 0.95);
/// A dog lying or covered, in its own colour (never red).
pub const DOG_DOWN: Color = Color::srgb(0.45, 0.3, 0.15);

/// Is a colour red enough to read as blood (red well above green and blue)?
#[cfg(test)]
pub fn reads_red(c: Color) -> bool {
    let s = c.to_srgba();
    s.red > 0.5 && s.red > 2.0 * s.green && s.red > 2.0 * s.blue
}

/// A short notice when a collision happens: where, and that the services
/// are called, with no outcome in it (the panel has the case).
pub fn notice(road: &str) -> String {
    format!("A collision on {road}: the emergency services have been called (the village panel has the case)")
}

/// Draws the scene's crews, stretchers, tape, doors and dogs.
pub fn draw(gizmos: &mut Gizmos, scenes: &[SceneVisual], present: Presentation) {
    let to3 = |p: ec_placeholder_view::P3, y: f32| Vec3::new(p.x, p.z + y, -p.y);
    for s in scenes {
        for x in &s.casualties {
            let d = dir3(x.along);
            let side = d.cross(Vec3::Y);
            let c = to3(x.pos, 0.0);
            if x.pose == Pose::OnStretcher {
                // The stretcher under them: a bed on four legs.
                let mid = c + d * (HEIGHT / 2.0) + Vec3::Y * STRETCHER_Y;
                gizmos.cube(
                    Transform::from_translation(mid)
                        .with_rotation(Quat::from_rotation_arc(Vec3::X, d))
                        .with_scale(Vec3::new(2.0, 0.08, 0.6)),
                    STRETCHER,
                );
                for (a, b) in [(-0.9, -0.25), (-0.9, 0.25), (0.9, -0.25), (0.9, 0.25)] {
                    let foot = mid + d * a + side * b;
                    gizmos.line(foot, foot - Vec3::Y * STRETCHER_Y, STRETCHER);
                }
            }
            if let Actor::Dog(_) = x.actor {
                let iso = Isometry3d::new(
                    c + d * 0.35 + Vec3::Y * 0.2,
                    Quat::from_rotation_arc(Vec3::Y, d),
                );
                match x.pose {
                    Pose::Covered => {
                        gizmos.cube(
                            Transform::from_translation(c + d * 0.35 + Vec3::Y * 0.15)
                                .with_rotation(Quat::from_rotation_arc(Vec3::X, d))
                                .with_scale(Vec3::new(1.0, 0.3, 0.6)),
                            COVER,
                        );
                    }
                    Pose::Kneeling => {
                        gizmos.sphere(
                            Isometry3d::from_translation(c + Vec3::Y * 0.35),
                            0.3,
                            DOG_DOWN,
                        );
                    }
                    _ if present == Presentation::Gentle => {
                        gizmos.cube(
                            Transform::from_translation(c + d * 0.35 + Vec3::Y * 0.15)
                                .with_rotation(Quat::from_rotation_arc(Vec3::X, d))
                                .with_scale(Vec3::new(1.0, 0.3, 0.6)),
                            BLANKET,
                        );
                    }
                    _ => {
                        gizmos.primitive_3d(&Capsule3d::new(0.18, 0.5), iso, DOG_DOWN);
                    }
                }
            }
        }
        // The crews: life-size figures, kneeling beside who they see to.
        for cr in &s.crew {
            let h = if cr.kneeling { KNEEL_HEIGHT } else { HEIGHT };
            let at = to3(cr.pos, h / 2.0);
            let colour = crew_colour(cr.role);
            gizmos.primitive_3d(
                &Capsule3d::new(RADIUS, h - 2.0 * RADIUS),
                Isometry3d::from_translation(at),
                colour,
            );
            if matches!(cr.role, Role::Officer | Role::Recovery) {
                gizmos.circle(
                    Isometry3d::new(
                        at + Vec3::Y * (h * 0.15),
                        Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
                    ),
                    RADIUS + 0.02,
                    HI_VIS,
                );
            }
        }
        // The police tape: blue and white, on posts.
        for t in &s.tapes {
            let (a, b) = (to3(t.a, 1.0), to3(t.b, 1.0));
            let n = 8;
            for k in 0..n {
                let (p, q) = (
                    a.lerp(b, k as f32 / n as f32),
                    a.lerp(b, (k + 1) as f32 / n as f32),
                );
                gizmos.line(p, q, if k % 2 == 0 { TAPE } else { TAPE_LIGHT });
            }
            for p in [a, b] {
                gizmos.line(p, p - Vec3::Y, Color::srgb(0.3, 0.3, 0.3));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ec_placeholder_view::P3;
    use ec_sim_core::ids::{CaseId, DogId, ResidentId};

    fn who(i: u32) -> Actor {
        Actor::Resident(ResidentId(i))
    }

    /// As the game calls it: `bumps` are everyone in a harmless contact so
    /// far, in order.
    fn up(
        an: &mut SceneAnim,
        s: &[SceneVisual],
        bumps: &[Actor],
        tick: Tick,
        world: u32,
        now: f32,
        p: Presentation,
    ) {
        let from = an.contacts_seen.min(bumps.len());
        an.update(s.to_vec(), bumps.len(), &bumps[from..], tick, world, now, p);
    }

    /// A view already running (its first frame had no scene).
    fn running() -> SceneAnim {
        let mut an = SceneAnim::default();
        up(&mut an, &[], &[], 0, 0, 0.0, Presentation::Standard);
        an
    }

    fn at_scene(a: Actor, pose: Pose, at: Tick) -> SceneVisual {
        SceneVisual {
            case: CaseId(0),
            pos: P3::default(),
            road: "Fore Street".into(),
            casualties: vec![CasualtyVisual {
                case: CaseId(0),
                actor: a,
                pos: P3 {
                    x: 10.0,
                    y: 20.0,
                    z: 0.0,
                },
                stopped: P3 {
                    x: 8.0,
                    y: 20.0,
                    z: 0.0,
                },
                along: (1.0, 0.0),
                pose,
                at,
            }],
            crew: vec![],
            tapes: vec![],
            doors_open: vec![],
        }
    }

    #[test]
    fn a_fall_is_shown_once_for_a_fresh_collision_and_never_replayed() {
        let mut an = running();
        let s = [at_scene(who(1), Pose::Lying, 1000)];
        up(&mut an, &s, &[], 1001, 0, 5.0, Presentation::Standard);
        assert!((an.fall(who(1), 5.35).unwrap() - 0.5).abs() < 1e-4);
        // Seen already: not again.
        up(&mut an, &s, &[], 1002, 0, 5.5, Presentation::Standard);
        up(&mut an, &s, &[], 1003, 0, 6.0, Presentation::Standard);
        assert_eq!(an.fall(who(1), 6.0), None);
        // Come upon later (a minute and more after): shown as it is.
        let mut late = running();
        up(
            &mut late,
            &s,
            &[],
            1000 + FRESH + 1,
            0,
            1.0,
            Presentation::Standard,
        );
        assert_eq!(late.fall(who(1), 1.1), None);
        // Opened from a save mid-scene (another world): nothing replayed.
        let mut opened = running();
        up(&mut opened, &s, &[], 1001, 1, 1.0, Presentation::Standard);
        assert_eq!(opened.fall(who(1), 1.1), None);
        assert_eq!(opened.seen.get(&who(1)).map(|s| s.0), Some(Pose::Lying));
        // Gentle: no fall at all.
        let mut gentle = running();
        up(&mut gentle, &s, &[], 1001, 0, 1.0, Presentation::Gentle);
        assert_eq!(gentle.fall(who(1), 1.1), None);
    }

    #[test]
    fn someone_helped_up_gets_up_and_someone_taken_away_does_not() {
        let mut an = running();
        let s = [
            at_scene(who(1), Pose::Sitting, 0),
            at_scene(who(2), Pose::OnStretcher, 0),
        ];
        up(&mut an, &s, &[], 100, 0, 1.0, Presentation::Standard);
        // Both leave the scene: one walks on, one is aboard the ambulance.
        up(&mut an, &[], &[], 200, 0, 2.0, Presentation::Standard);
        let drawn = s[0].casualties[0].pos;
        assert_eq!(an.getups.get(&who(1)), Some(&(2.0, Pose::Sitting, drawn)));
        assert!(!an.getups.contains_key(&who(2)));
        // Over after a second, back to the walker's size.
        up(
            &mut an,
            &[],
            &[],
            201,
            0,
            2.0 + GETUP_S,
            Presentation::Standard,
        );
        assert!(an.getups.is_empty());
        let up = getting_up(drawn, Vec3::ZERO, Pose::Sitting, 1.0);
        assert!(up.scale.abs_diff_eq(Vec3::ONE, 1e-4));
        assert!((up.translation.y - WALKER.1 / 2.0).abs() < 1e-4);
        assert!(up.translation.x.abs() < 1e-4, "ends where they walk on");
        let start = getting_up(drawn, Vec3::ZERO, Pose::Sitting, 0.0);
        assert!(start.translation.y < 0.5);
        // Starts where they were drawn (not a jump to where they walk on).
        assert!((start.translation.x - drawn.x).abs() < 0.2, "{start:?}");
    }

    #[test]
    fn a_harmless_bump_is_a_stumble_unless_gentle() {
        let mut an = running();
        up(&mut an, &[], &[], 0, 0, 0.0, Presentation::Standard);
        up(&mut an, &[], &[who(3)], 1, 0, 1.0, Presentation::Standard);
        assert_eq!(an.stumbles.get(&who(3)), Some(&1.0));
        up(&mut an, &[], &[who(3)], 2, 0, 1.1, Presentation::Standard);
        assert_eq!(an.stumbles.len(), 1, "the same bump once");
        let mut g = running();
        up(&mut g, &[], &[who(3)], 1, 0, 1.0, Presentation::Gentle);
        assert!(g.stumbles.is_empty());
        // Swaying, then upright again.
        assert!(stumble(0.25).angle_between(Quat::IDENTITY) > 0.05);
        assert!(stumble(1.0).angle_between(Quat::IDENTITY) < 1e-4);
    }

    #[test]
    fn the_fall_tips_them_over_along_the_way_the_vehicle_went() {
        let x = &at_scene(who(1), Pose::Lying, 0).casualties[0];
        // Standing at the start of the fall, as the walker was drawn.
        let (t0, _) = figure(x, Some(0.0), Presentation::Standard);
        assert!((t0.rotation * Vec3::Y).abs_diff_eq(Vec3::Y, 1e-4));
        assert!((t0.translation.y - WALKER.1 / 2.0).abs() < 1e-4);
        assert!(t0.scale.abs_diff_eq(Vec3::ONE, 1e-4));
        // ...where they stopped (x 8), ending where they are drawn (x 10,
        // apart from anyone hit with them): no jump at the impact.
        assert!(
            (t0.translation.x - 8.0).abs() < 1e-4,
            "{:?}",
            t0.translation
        );
        // Lying at the end: their length along the way the car was going
        // (east, +x), resting on the ground.
        let (t1, blanket) = figure(x, Some(1.0), Presentation::Standard);
        assert!(
            (t1.rotation * Vec3::Y).abs_diff_eq(Vec3::X, 1e-4),
            "{:?}",
            t1.rotation * Vec3::Y
        );
        assert!((t1.translation.y - RADIUS).abs() < 1e-4);
        let feet = t1.translation - t1.rotation * Vec3::Y * (HEIGHT / 2.0);
        assert!((feet.x - 10.0).abs() < 1e-3, "{feet:?}");
        // Life-size: 1.7 m long.
        assert!((t1.scale.y * WALKER.1 - HEIGHT).abs() < 1e-4);
        assert!(!blanket);
        // Halfway through the time, less than halfway over (falling
        // quicker as it goes).
        let (th, _) = figure(x, Some(0.5), Presentation::Standard);
        let up = (th.rotation * Vec3::Y).y;
        assert!(up > std::f32::consts::FRAC_1_SQRT_2, "{up}");
        // No fall given: as they are.
        assert_eq!(figure(x, None, Presentation::Standard).0, t1);
        // On the stretcher: raised onto it.
        let mut on = x.clone();
        on.pose = Pose::OnStretcher;
        assert!(
            (figure(&on, None, Presentation::Standard).0.translation.y - RADIUS - STRETCHER_Y)
                .abs()
                < 1e-4
        );
    }

    #[test]
    fn covered_and_gentle_shapes_are_under_a_cover_and_flatter() {
        let mut x = at_scene(who(1), Pose::Covered, 0).casualties[0].clone();
        let (c, blanket) = figure(&x, None, Presentation::Standard);
        assert!(blanket);
        // Its upright axis (local X once lying) is flattened.
        assert!(
            (c.rotation * Vec3::X).abs_diff_eq(-Vec3::Y, 1e-4)
                || (c.rotation * Vec3::X).abs_diff_eq(Vec3::Y, 1e-4)
        );
        assert!(c.scale.x < RADIUS / WALKER.0);
        // Gentle: anyone lying is under a blanket too; sitting is not.
        x.pose = Pose::Lying;
        assert!(figure(&x, None, Presentation::Gentle).1);
        assert!(!figure(&x, None, Presentation::Standard).1);
        x.pose = Pose::Sitting;
        let (s, b) = figure(&x, None, Presentation::Gentle);
        assert!(!b);
        assert!(s.translation.y < HEIGHT / 2.0);
    }

    #[test]
    fn blue_lights_on_the_way_and_at_the_scene_only() {
        assert!(lights_on(Service::Ambulance, true, false));
        assert!(lights_on(Service::Ambulance, false, true));
        assert!(lights_on(Service::Police, false, true));
        assert!(
            !lights_on(Service::Ambulance, false, false),
            "on the way home, or back to base"
        );
        // Only crews that come on blue lights leave them on at the scene:
        // not the animal rescue van or the recovery truck.
        assert!(!lights_on(Service::AnimalRescue, false, true));
        assert!(!lights_on(Service::Recovery, false, true));
    }

    #[test]
    fn nothing_at_a_scene_is_drawn_in_red() {
        // Section 14 drew a dog down in dark red: read as blood.
        assert!(reads_red(Color::srgb(0.6, 0.1, 0.1)));
        for c in [
            COVER,
            BLANKET,
            STRETCHER,
            TAPE,
            TAPE_LIGHT,
            DOG_DOWN,
            HI_VIS,
            crew_colour(Role::Paramedic),
            crew_colour(Role::Officer),
            crew_colour(Role::AnimalRescue),
            crew_colour(Role::Recovery),
        ] {
            assert!(!reads_red(c), "{c:?}");
        }
        let _ = DogId(0);
    }

    #[test]
    fn the_notice_says_where_and_that_help_is_called_and_nothing_more() {
        let n = notice("Fore Street");
        assert!(n.contains("Fore Street") && n.contains("emergency services"));
        for w in ["killed", "died", "dead", "hurt", "injur", "blood"] {
            assert!(!n.to_lowercase().contains(w), "{n}");
        }
    }

    #[test]
    fn a_save_opened_at_the_start_replays_nothing() {
        // The first frame: whatever is there (a fresh collision, harmless
        // bumps long past) is shown as it is.
        let mut an = SceneAnim::default();
        let s = [at_scene(who(1), Pose::Lying, 1000)];
        up(
            &mut an,
            &s,
            &[who(2), who(3)],
            1001,
            0,
            1.0,
            Presentation::Standard,
        );
        assert_eq!(an.fall(who(1), 1.1), None);
        assert!(an.stumbles.is_empty(), "{:?}", an.stumbles);
        // A bump after that is new.
        up(
            &mut an,
            &s,
            &[who(2), who(3), who(4)],
            1002,
            0,
            1.2,
            Presentation::Standard,
        );
        assert_eq!(an.stumbles.len(), 1);
    }

    #[test]
    fn gentle_stops_a_fall_already_under_way() {
        let mut an = SceneAnim::default();
        up(&mut an, &[], &[], 999, 0, 0.0, Presentation::Standard);
        let s = [at_scene(who(1), Pose::Lying, 1000)];
        up(&mut an, &s, &[who(5)], 1001, 0, 1.0, Presentation::Standard);
        assert!(an.fall(who(1), 1.1).is_some());
        assert!(!an.stumbles.is_empty());
        // Ctrl+F6 within the fall: it stops (and so do stumbles and
        // getting up).
        up(&mut an, &s, &[who(5)], 1001, 0, 1.2, Presentation::Gentle);
        assert_eq!(an.fall(who(1), 1.3), None);
        assert!(an.stumbles.is_empty() && an.getups.is_empty());
    }

    #[test]
    fn a_vehicle_pulled_up_has_a_ring_from_above_only() {
        assert!(pulled_up_ring(true, true));
        assert!(!pulled_up_ring(false, true), "not across the street view");
        assert!(!pulled_up_ring(true, false));
    }

    #[test]
    fn a_dog_at_a_scene_is_drawn_once() {
        let dog = Actor::Dog(DogId(4));
        // Kept at the scene unhurt (its person taken to hospital): drawn by
        // the scene, sitting; no marker at heel as well.
        let s = [at_scene(dog, Pose::Kneeling, 0)];
        assert!(!dog_marker(false, dog, &s));
        // Hurt: drawn by the scene.
        assert!(!dog_marker(true, dog, &s));
        // Out on a walk: its marker.
        assert!(dog_marker(false, dog, &[]));
    }
}
