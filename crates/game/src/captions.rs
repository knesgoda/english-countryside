//! Section 71 (T-18 at G5, SYS-17): captions for what would be heard.
//!
//! The game has no sound yet, so these are the only way to know of a
//! siren behind the houses or the church bell before a funeral. Each sound
//! comes from the world as it is drawn (nothing here changes it): a siren
//! is a responder on blue lights, a train is the train, a bang is a
//! collision that has just happened, the bell is a funeral about to begin.
//! Each is heard only near the eye (where the walker stands, or what the
//! aerial camera looks at), and said with how far and which way, and
//! whether a siren is coming closer or going away. A caption stays a few
//! seconds after its sound stops, so a quick one can still be read; when
//! the sound comes in, they will share these words.

use bevy::prelude::Resource;
use ec_placeholder_view::wildview::compass;
use ec_placeholder_view::{p3, ServiceVisual, TrainVisual, P3};
use ec_sim::emergency::Service;
use ec_sim::model::PlaceKind;
use ec_sim::world::World;
use ec_sim_core::time::TICKS_PER_MINUTE;

/// How far each sound carries (m).
pub const SIREN_M: f32 = 600.0;
pub const TRAIN_M: f32 = 400.0;
pub const BANG_M: f32 = 250.0;
pub const BELL_M: f32 = 1_000.0;
/// A collision is heard for this long after it (game time).
pub const BANG_FOR: u64 = TICKS_PER_MINUTE;
/// The bell tolls this long before a funeral (game time).
pub const BELL_FOR: u64 = 15 * TICKS_PER_MINUTE;
/// A caption stays this long after its sound stops (real seconds).
pub const HOLD_S: f32 = 5.0;
/// Most captions shown at once (the newest).
pub const MAX_LINES: usize = 4;
/// Nearer than this, a sound is "close by" (no distance or way).
pub const CLOSE_M: f32 = 20.0;
/// A moving sound is said to come closer or go away once it has done so by
/// this much (m), however many frames that takes.
pub const WAY_M: f32 = 1.0;
/// A sound that has not come or gone `WAY_M` in this long (real seconds) is
/// standing: neither coming nor going.
pub const STILL_S: f32 = 3.0;

/// A sound heard now.
#[derive(Clone, Debug, PartialEq)]
pub struct Cue {
    /// The same sound keeps the same key while it goes on.
    pub key: String,
    /// What it is: "Siren: ambulance".
    pub what: String,
    /// More about it: "standing at the platform".
    pub note: Option<String>,
    pub dist_m: f32,
    pub dir: &'static str,
    /// Moving: say whether it comes closer or goes away.
    pub moving: bool,
}

fn service_name(s: Service) -> &'static str {
    match s {
        Service::Ambulance | Service::Medical => "ambulance",
        Service::Police => "police car",
        Service::Fire => "fire engine",
        Service::AnimalRescue => "animal rescue van",
        Service::Recovery => "recovery truck",
    }
}

fn from(listener: P3, at: P3) -> (f32, &'static str) {
    let (dx, dy) = (at.x - listener.x, at.y - listener.y);
    (dx.hypot(dy), compass(dx, dy))
}

/// Every sound heard from `listener` now. `gentle` (collisions shown
/// gently) says only "sudden braking" for a collision.
pub fn heard(
    w: &World,
    listener: P3,
    services: &[ServiceVisual],
    trains: &[TrainVisual],
    gentle: bool,
) -> Vec<Cue> {
    let mut out = Vec::new();
    for s in services.iter().filter(|s| s.blue) {
        let (d, dir) = from(listener, s.pos);
        if d <= SIREN_M {
            out.push(Cue {
                key: format!("siren:{}", s.id.0),
                what: format!("Siren: {}", service_name(s.service)),
                note: None,
                dist_m: d,
                dir,
                moving: true,
            });
        }
    }
    for t in trains {
        let near = t
            .cars
            .iter()
            .map(|c| from(listener, c.0))
            .min_by(|a, b| a.0.total_cmp(&b.0));
        if let Some((d, dir)) = near.filter(|n| n.0 <= TRAIN_M) {
            out.push(Cue {
                key: format!("train:{}", t.run),
                what: "Train".into(),
                note: Some(if t.at_station {
                    "standing at the platform".into()
                } else {
                    "on the move".into()
                }),
                dist_m: d,
                dir,
                moving: !t.at_station,
            });
        }
    }
    for i in w
        .contact
        .incidents
        .iter()
        .filter(|i| i.at <= w.tick && w.tick - i.at <= BANG_FOR)
    {
        let (d, dir) = from(listener, p3(i.pos));
        if d <= BANG_M {
            out.push(Cue {
                key: format!("bang:{}", i.id.0),
                what: if gentle || i.harmless {
                    "Sudden braking".into()
                } else {
                    "Brakes and a thud".into()
                },
                note: None,
                dist_m: d,
                dir,
                moving: false,
            });
        }
    }
    for f in w
        .funerals
        .open
        .iter()
        .filter(|f| f.slot > w.tick && f.slot - w.tick <= BELL_FOR)
        // A funeral held in the towns tolls no bell here.
        .filter(|f| w.place(f.place).kind == PlaceKind::Church)
    {
        let place = w.place(f.place);
        let (d, dir) = from(listener, p3(w.graph.node(place.node).pos));
        if d <= BELL_M {
            out.push(Cue {
                key: format!("bell:{}", f.id),
                what: "Church bell tolling".into(),
                note: Some(format!("for a funeral at {}", place.name)),
                dist_m: d,
                dir,
                moving: false,
            });
        }
    }
    out
}

#[derive(Clone, Debug)]
struct Shown {
    cue: Cue,
    /// Real seconds when last heard.
    last: f32,
    /// Coming closer (true) or going away (false), for moving sounds.
    closer: Option<bool>,
    /// The distance (m) and time it is judged from: frames come many to a
    /// tick and a sound moves little between them, so the way it goes is
    /// judged once it has come or gone `WAY_M` since then.
    from_m: f32,
    from_s: f32,
}

/// The captions on screen.
#[derive(Resource, Default, Debug)]
pub struct Captions {
    shown: Vec<Shown>,
}

impl Captions {
    /// What is heard at real time `now` (seconds): new sounds join at the
    /// bottom; a sound not heard for `HOLD_S` goes.
    pub fn hear(&mut self, cues: Vec<Cue>, now: f32) {
        for c in cues {
            match self.shown.iter_mut().find(|s| s.cue.key == c.key) {
                Some(s) => {
                    let d = c.dist_m - s.from_m;
                    if !c.moving {
                        s.closer = None;
                        (s.from_m, s.from_s) = (c.dist_m, now);
                    } else if d.abs() >= WAY_M {
                        s.closer = Some(d < 0.0);
                        (s.from_m, s.from_s) = (c.dist_m, now);
                    } else if now - s.from_s > STILL_S {
                        s.closer = None;
                        (s.from_m, s.from_s) = (c.dist_m, now);
                    }
                    s.cue = c;
                    s.last = now;
                }
                None => self.shown.push(Shown {
                    from_m: c.dist_m,
                    from_s: now,
                    cue: c,
                    last: now,
                    closer: None,
                }),
            }
        }
        self.shown.retain(|s| now - s.last <= HOLD_S);
    }

    pub fn clear(&mut self) {
        self.shown.clear();
    }

    /// The lines to show, oldest first, at most `MAX_LINES` (the newest).
    pub fn lines(&self, now: f32) -> Vec<String> {
        let skip = self.shown.len().saturating_sub(MAX_LINES);
        self.shown
            .iter()
            .skip(skip)
            .map(|s| {
                let c = &s.cue;
                let mut l = format!("[{}]", c.what);
                if let Some(n) = &c.note {
                    l.push_str(&format!(" {n},"));
                }
                if c.dist_m < CLOSE_M {
                    l.push_str(" close by");
                } else {
                    l.push_str(&format!(" {:.0} m {}", c.dist_m, c.dir));
                }
                if now - s.last > 0.5 {
                    l.push_str(", stopped");
                } else if let Some(closer) = s.closer {
                    l.push_str(if closer {
                        ", coming closer"
                    } else {
                        ", going away"
                    });
                }
                l
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ec_sim_core::ids::ResponderId;

    fn at(x: f32, y: f32) -> P3 {
        P3 { x, y, z: 0.0 }
    }

    fn van(id: u32, service: Service, pos: P3, blue: bool) -> ServiceVisual {
        ServiceVisual {
            id: ResponderId(id),
            service,
            pos,
            heading: (1.0, 0.0),
            size: (6.0, 2.0),
            blue,
            at_scene: false,
            towing: false,
        }
    }

    #[test]
    fn a_siren_is_heard_near_with_its_distance_and_way_and_not_far_off() {
        let w = World::blank(1);
        let me = at(10.0, 10.0);
        let cues = heard(
            &w,
            me,
            &[
                van(1, Service::Ambulance, at(10.0 + 200.0, 10.0 + 200.0), true),
                van(2, Service::Police, at(10.0, 10.0 - 700.0), true),
                van(3, Service::AnimalRescue, at(20.0, 10.0), false),
            ],
            &[],
            false,
        );
        assert_eq!(cues.len(), 1, "{cues:?}");
        assert_eq!(cues[0].what, "Siren: ambulance");
        assert_eq!(cues[0].dir, "north-east");
        assert!((cues[0].dist_m - 282.8).abs() < 0.5);
        let mut c = Captions::default();
        c.hear(cues, 0.0);
        assert_eq!(c.lines(0.0), vec!["[Siren: ambulance] 283 m north-east"]);
    }

    #[test]
    fn a_moving_siren_says_closer_or_away_and_lingers_after_it_stops() {
        let w = World::blank(1);
        let me = at(0.0, 0.0);
        let mut c = Captions::default();
        for (t, x) in [(0.0, -300.0), (0.1, -250.0), (0.2, -200.0)] {
            let cues = heard(
                &w,
                me,
                &[van(7, Service::Fire, at(x, 0.0), true)],
                &[],
                false,
            );
            c.hear(cues, t);
        }
        assert_eq!(
            c.lines(0.2),
            vec!["[Siren: fire engine] 200 m west, coming closer"]
        );
        let cues = heard(
            &w,
            me,
            &[van(7, Service::Fire, at(-260.0, 0.0), true)],
            &[],
            false,
        );
        c.hear(cues, 0.3);
        assert_eq!(
            c.lines(0.3),
            vec!["[Siren: fire engine] 260 m west, going away"]
        );
        // The siren stops (off blue lights): the caption stays a while.
        c.hear(Vec::new(), 2.0);
        assert_eq!(
            c.lines(2.0),
            vec!["[Siren: fire engine] 260 m west, stopped"]
        );
        c.hear(Vec::new(), 0.3 + HOLD_S + 0.1);
        assert!(c.lines(6.0).is_empty());
    }

    #[test]
    fn a_siren_drawn_frame_by_frame_at_1x_still_says_which_way_it_goes() {
        // Review of PR 77: at 1x an ambulance at 15 m/s moves a quarter
        // of a metre between frames (positions are drawn between ticks),
        // so the way it goes must be judged over more than one frame.
        let w = World::blank(1);
        let me = at(0.0, 0.0);
        let mut c = Captions::default();
        let mut x = -300.0;
        for f in 0..120 {
            let cues = heard(
                &w,
                me,
                &[van(5, Service::Ambulance, at(x, 0.0), true)],
                &[],
                false,
            );
            c.hear(cues, f as f32 / 60.0);
            x += 0.25;
        }
        let now = 119.0 / 60.0;
        assert_eq!(
            c.lines(now),
            vec!["[Siren: ambulance] 270 m west, coming closer"]
        );
        // Then it stands (still on blue lights, at the scene): after a few
        // seconds it is neither coming nor going.
        for f in 120..(120 + 4 * 60) {
            let cues = heard(
                &w,
                me,
                &[van(5, Service::Ambulance, at(x, 0.0), true)],
                &[],
                false,
            );
            c.hear(cues, f as f32 / 60.0);
        }
        let now = (120 + 4 * 60 - 1) as f32 / 60.0;
        assert_eq!(c.lines(now), vec!["[Siren: ambulance] 270 m west"]);
    }

    #[test]
    fn only_the_newest_captions_show_and_close_sounds_say_close_by() {
        let w = World::blank(1);
        let me = at(0.0, 0.0);
        let mut c = Captions::default();
        let vans: Vec<ServiceVisual> = (0..6)
            .map(|i| van(i, Service::Police, at(5.0 + i as f32 * 50.0, 0.0), true))
            .collect();
        for (i, v) in vans.iter().enumerate() {
            c.hear(
                heard(&w, me, std::slice::from_ref(v), &[], false),
                i as f32 * 0.01,
            );
        }
        let lines = c.lines(0.05);
        assert_eq!(lines.len(), MAX_LINES);
        assert!(
            lines[3].starts_with("[Siren: police car] 255 m east"),
            "{lines:?}"
        );
        c.clear();
        c.hear(heard(&w, me, &vans[..1], &[], false), 1.0);
        assert_eq!(c.lines(1.0), vec!["[Siren: police car] close by"]);
    }

    #[test]
    fn a_train_is_heard_by_its_nearest_carriage() {
        let w = World::blank(1);
        let t = TrainVisual {
            run: 3,
            cars: vec![(at(500.0, 0.0), (1.0, 0.0)), (at(380.0, 0.0), (1.0, 0.0))],
            riders: 4,
            at_station: true,
        };
        let cues = heard(&w, at(0.0, 0.0), &[], &[t], false);
        assert_eq!(cues.len(), 1);
        let mut c = Captions::default();
        c.hear(cues, 0.0);
        assert_eq!(
            c.lines(0.0),
            vec!["[Train] standing at the platform, 380 m east"]
        );
    }
}
