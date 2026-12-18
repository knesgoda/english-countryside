//! Cinematic camera routes (register L1: GP-090; Section 90).
//!
//! PRD: "Author, preview, save and replay camera paths with timing;
//! reduced-motion control."
//!
//! A route is a list of camera keys from above: where the camera looked,
//! how far out, which way, and when (seconds from the start). Alt+V adds
//! the camera as it is now to the route being made, timed by how long you
//! took since the last key (between one and thirty seconds), so a route is
//! paced as it is authored; Alt+Backspace takes the last key back. Alt+Shift+V
//! previews it; Ctrl+Alt+V saves it beside the saves (`routes.ecroutes`);
//! Ctrl+Alt+Shift+V replays this village's saved routes in turn. Playing
//! glides through the keys on a smooth curve; with reduced motion on (the
//! setting, Ctrl+Shift+F4) it cuts from key to key instead, holding each
//! for its time.

use std::path::{Path, PathBuf};

pub const FILE: &str = "routes.ecroutes";
pub const HEADER: &str = "ec-routes 1";
/// The time between two keys, seconds.
pub const MIN_GAP_S: f32 = 1.0;
pub const MAX_GAP_S: f32 = 30.0;
pub const MAX_KEYS: usize = 64;

/// One camera key: when, and the aerial camera's own terms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Key {
    /// Seconds from the start.
    pub t: f32,
    /// What it looks at, metres (x east, z south, as the game draws).
    pub focus: (f32, f32),
    pub dist: f32,
    /// Radians (0 looks north).
    pub yaw: f32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Route {
    pub id: u32,
    /// The village it is of.
    pub seed: u64,
    pub name: String,
    pub keys: Vec<Key>,
}

fn wrap(a: f32) -> f32 {
    let tau = std::f32::consts::TAU;
    let x = (a + std::f32::consts::PI).rem_euclid(tau) - std::f32::consts::PI;
    if x <= -std::f32::consts::PI {
        x + tau
    } else {
        x
    }
}

/// Catmull-Rom through p1 to p2 (p0 and p3 the keys either side).
fn cr(p0: f32, p1: f32, p2: f32, p3: f32, u: f32) -> f32 {
    let u2 = u * u;
    let u3 = u2 * u;
    0.5 * (2.0 * p1
        + (p2 - p0) * u
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * u2
        + (3.0 * p1 - p0 - 3.0 * p2 + p3) * u3)
}

impl Route {
    /// How long it plays, seconds.
    pub fn len_s(&self) -> f32 {
        self.keys.last().map_or(0.0, |k| k.t)
    }

    /// Adds a key `gap_s` after the last (the first is at 0). False when
    /// the route is full or the camera is not a real one.
    pub fn add(&mut self, focus: (f32, f32), dist: f32, yaw: f32, gap_s: f32) -> bool {
        if self.keys.len() >= MAX_KEYS
            || !(focus.0.is_finite() && focus.1.is_finite() && dist.is_finite() && yaw.is_finite())
            || dist <= 0.0
        {
            return false;
        }
        let t = match self.keys.last() {
            None => 0.0,
            Some(k) => {
                let g = if gap_s.is_finite() { gap_s } else { MIN_GAP_S };
                k.t + g.clamp(MIN_GAP_S, MAX_GAP_S)
            }
        };
        self.keys.push(Key {
            t,
            focus,
            dist,
            yaw: yaw.rem_euclid(std::f32::consts::TAU),
        });
        true
    }

    /// The camera `t` seconds in: gliding through the keys, or (`cut`,
    /// reduced motion) at the last key passed. Past the end: the last key.
    pub fn at(&self, t: f32, cut: bool) -> Option<Key> {
        let n = self.keys.len();
        let last = *self.keys.last()?;
        if n == 1 || t >= last.t {
            return Some(Key { t, ..last });
        }
        let t = t.max(0.0);
        let i = self
            .keys
            .iter()
            .rposition(|k| k.t <= t)
            .unwrap_or(0)
            .min(n - 2);
        let (a, b) = (self.keys[i], self.keys[i + 1]);
        if cut {
            return Some(Key { t, ..a });
        }
        let p0 = if i > 0 { self.keys[i - 1] } else { a };
        let p3 = if i + 2 < n { self.keys[i + 2] } else { b };
        let u = ((t - a.t) / (b.t - a.t).max(1e-3)).clamp(0.0, 1.0);
        // Turning the short way round, key to key in turn (review: the
        // key after next is turned against the next, not this one).
        let yb = a.yaw + wrap(b.yaw - a.yaw);
        let y0 = a.yaw - wrap(a.yaw - p0.yaw);
        let y3 = yb + wrap(p3.yaw - b.yaw);
        let ln = |k: Key| k.dist.max(0.1).ln();
        Some(Key {
            t,
            focus: (
                cr(p0.focus.0, a.focus.0, b.focus.0, p3.focus.0, u),
                cr(p0.focus.1, a.focus.1, b.focus.1, p3.focus.1, u),
            ),
            dist: cr(ln(p0), ln(a), ln(b), ln(p3), u).exp(),
            yaw: cr(y0, a.yaw, yb, y3, u).rem_euclid(std::f32::consts::TAU),
        })
    }
}

/// The routes kept beside the saves.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Routes {
    pub routes: Vec<Route>,
}

pub fn path(out_dir: &Path) -> PathBuf {
    out_dir.join(FILE)
}

impl Routes {
    pub fn parse(text: &str) -> Routes {
        let mut lines = text.lines();
        if lines.next().map(str::trim) != Some(HEADER) {
            return Routes::default();
        }
        let mut routes: Vec<Route> = Vec::new();
        for l in lines {
            let mut it = l.split(' ');
            match it.next() {
                Some("route") => {
                    let (Some(Ok(id)), Some(Ok(seed))) = (
                        it.next().map(str::parse::<u32>),
                        it.next().map(str::parse::<u64>),
                    ) else {
                        continue;
                    };
                    if id == u32::MAX || routes.iter().any(|r| r.id == id) {
                        continue;
                    }
                    let name = it.collect::<Vec<_>>().join(" ");
                    routes.push(Route {
                        id,
                        seed,
                        name,
                        keys: Vec::new(),
                    });
                }
                Some("key") => {
                    let nums: Option<Vec<f32>> =
                        it.clone().skip(1).map(|x| x.parse().ok()).collect();
                    let Some(Ok(id)) = it.next().map(str::parse::<u32>) else {
                        continue;
                    };
                    let Some([t, fx, fz, dist, yaw]) =
                        nums.as_deref().and_then(|n| <[f32; 5]>::try_from(n).ok())
                    else {
                        continue;
                    };
                    let Some(r) = routes.iter_mut().find(|r| r.id == id) else {
                        continue;
                    };
                    let ok = [t, fx, fz, dist, yaw].iter().all(|x| x.is_finite())
                        && dist > 0.0
                        && r.keys.len() < MAX_KEYS
                        && r.keys.last().is_none_or(|k| t > k.t)
                        && (r.keys.is_empty() || t - r.len_s() <= MAX_GAP_S + 0.01);
                    if ok {
                        r.keys.push(Key {
                            t,
                            focus: (fx, fz),
                            dist,
                            yaw,
                        });
                    }
                }
                _ => {}
            }
        }
        routes.retain(|r| r.keys.len() >= 2);
        Routes { routes }
    }

    pub fn text(&self) -> String {
        let mut s = format!("{HEADER}\n");
        for r in &self.routes {
            s.push_str(&format!(
                "route {} {} {}\n",
                r.id,
                r.seed,
                r.name.replace('\n', " ")
            ));
            for k in &r.keys {
                s.push_str(&format!(
                    "key {} {} {} {} {} {}\n",
                    r.id, k.t, k.focus.0, k.focus.1, k.dist, k.yaw
                ));
            }
        }
        s
    }

    /// The routes beside the saves: none there is none yet; a file that
    /// cannot be read (damaged, or from a later game) is reported and must
    /// not be written over (false).
    pub fn open(out_dir: &Path) -> (Routes, Option<String>, bool) {
        match std::fs::read_to_string(path(out_dir)) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Routes::default(), None, true),
            Err(e) => (
                Routes::default(),
                Some(format!(
                    "Camera routes: the file could not be read ({e}); left as it is"
                )),
                false,
            ),
            Ok(t) if t.lines().next().map(str::trim) == Some(HEADER) => {
                (Routes::parse(&t), None, true)
            }
            Ok(_) => (
                Routes::default(),
                Some(
                    "Camera routes: the file is from a later game or damaged; left as it is".into(),
                ),
                false,
            ),
        }
    }

    pub fn save(&self, out_dir: &Path) -> Result<(), String> {
        std::fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
        let p = path(out_dir);
        let tmp = p.with_extension("ecroutes.tmp");
        std::fs::write(&tmp, self.text()).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, &p).map_err(|e| e.to_string())
    }

    pub fn next_id(&self) -> u32 {
        self.routes
            .iter()
            .map(|r| r.id.saturating_add(1))
            .max()
            .unwrap_or(0)
    }

    /// Keeps `draft` as a new route of village `seed`, named "Route N"
    /// (N counting this village's routes). Its id.
    pub fn keep(&mut self, seed: u64, draft: &Route) -> u32 {
        let id = self.next_id();
        let n = self.routes.iter().filter(|r| r.seed == seed).count() + 1;
        self.routes.push(Route {
            id,
            seed,
            name: format!("Route {n}"),
            keys: draft.keys.clone(),
        });
        id
    }

    /// Village `seed`'s route after `now` (none: the first), or None after
    /// the last.
    pub fn next_of(&self, seed: u64, now: Option<u32>) -> Option<&Route> {
        let mine: Vec<&Route> = self.routes.iter().filter(|r| r.seed == seed).collect();
        match now {
            None => mine.first().copied(),
            Some(id) => {
                let i = mine.iter().position(|r| r.id == id)?;
                mine.get(i + 1).copied()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn route() -> Route {
        let mut r = Route::default();
        assert!(r.add((0.0, 0.0), 100.0, 0.0, 99.0));
        assert!(r.add((10.0, 0.0), 50.0, 0.5, 4.0));
        assert!(r.add((20.0, 10.0), 200.0, 6.0, 0.2));
        r
    }

    #[test]
    fn keys_are_timed_by_the_gap_and_kept_in_bounds() {
        let r = route();
        // The first at 0, then 4 s, then a gap under a second counts as one.
        let ts: Vec<f32> = r.keys.iter().map(|k| k.t).collect();
        assert_eq!(ts, vec![0.0, 4.0, 5.0]);
        assert_eq!(r.len_s(), 5.0);
        let mut r2 = route();
        assert!(r2.add((0.0, 0.0), 10.0, 0.0, 1000.0));
        assert_eq!(r2.len_s(), 5.0 + MAX_GAP_S);
        assert!(!r2.add((f32::NAN, 0.0), 10.0, 0.0, 1.0));
        assert!(!r2.add((0.0, 0.0), 0.0, 0.0, 1.0));
        let mut full = Route::default();
        for i in 0..MAX_KEYS {
            assert!(full.add((i as f32, 0.0), 10.0, 0.0, 1.0));
        }
        assert!(!full.add((0.0, 0.0), 10.0, 0.0, 1.0));
    }

    #[test]
    fn playing_passes_through_every_key_and_glides_between() {
        let r = route();
        for k in &r.keys {
            let at = r.at(k.t, false).unwrap();
            assert!((at.focus.0 - k.focus.0).abs() < 1e-3, "{at:?} {k:?}");
            assert!((at.dist - k.dist).abs() < 1e-2);
            assert!((wrap(at.yaw - k.yaw)).abs() < 1e-3);
        }
        // Between the first two: on the way, moving smoothly.
        let mid = r.at(2.0, false).unwrap();
        assert!(mid.focus.0 > 2.0 && mid.focus.0 < 8.0, "{mid:?}");
        assert!(mid.dist > 50.0 && mid.dist < 100.0);
        // 0.5 to 6.0 radians turns the short way, through 0 (not through
        // pi).
        let turn = r.at(4.5, false).unwrap();
        assert!(!(1.0..5.5).contains(&turn.yaw), "{turn:?}");
        // Past the end: the last key, held.
        assert_eq!(r.at(99.0, false).unwrap().focus, (20.0, 10.0));
    }

    #[test]
    fn turning_round_through_several_keys_keeps_going_one_way() {
        // Review: the key after next was turned against this key, not the
        // next, so the camera overshot and swung back.
        let mut r = Route::default();
        for (i, y) in [0.0f32, 3.0, 5.5, 1.5].iter().enumerate() {
            r.add((i as f32, 0.0), 50.0, *y, 2.0);
        }
        let mut was = 0.0f32;
        let mut turned = 0.0f32;
        for i in 1..=600 {
            let y = r.at(i as f32 * 0.01, false).unwrap().yaw;
            let d = wrap(y - was);
            assert!(
                d >= -1e-4,
                "swung back at {}: {was} to {y}",
                i as f32 * 0.01
            );
            turned += d;
            was = y;
        }
        // 0 to 3.0, on to 5.5, then on to 1.5 (+2.28): one way round.
        assert!(
            (turned - (3.0 + 2.5 + wrap(1.5 - 5.5))).abs() < 1e-2,
            "{turned}"
        );
    }

    #[test]
    fn a_route_number_at_the_end_of_the_range_is_passed_over() {
        // Review: an id of u32::MAX made the next id overflow.
        let t = "ec-routes 1\nroute 4294967295 1 A\nkey 4294967295 0 0 0 10 0\nkey 4294967295 2 0 0 10 0\n";
        let mut rs = Routes::parse(t);
        assert!(rs.routes.is_empty());
        rs.routes.push(Route {
            id: u32::MAX - 1,
            ..Route::default()
        });
        assert_eq!(rs.next_id(), u32::MAX);
    }

    #[test]
    fn with_reduced_motion_it_cuts_from_key_to_key() {
        let r = route();
        let a = r.at(3.9, true).unwrap();
        assert_eq!((a.focus, a.dist), ((0.0, 0.0), 100.0));
        let b = r.at(4.0, true).unwrap();
        assert_eq!((b.focus, b.dist), ((10.0, 0.0), 50.0));
        assert!(Route::default().at(1.0, true).is_none());
    }

    #[test]
    fn routes_read_back_as_written_and_per_village() {
        let mut rs = Routes::default();
        let r = route();
        assert_eq!(rs.keep(7, &r), 0);
        assert_eq!(rs.keep(8, &r), 1);
        assert_eq!(rs.keep(7, &r), 2);
        assert_eq!(rs.routes[2].name, "Route 2");
        let back = Routes::parse(&rs.text());
        assert_eq!(back, rs);
        assert_eq!(back.next_of(7, None).map(|r| r.id), Some(0));
        assert_eq!(back.next_of(7, Some(0)).map(|r| r.id), Some(2));
        assert!(back.next_of(7, Some(2)).is_none());
        // Damaged lines, keys out of order or too far apart, and a route
        // left with under two keys are passed over.
        let t = "ec-routes 1\nroute 0 1 A\nkey 0 0 0 0 10 0\nkey 0 0 1 1 10 0\nkey 0 99 1 1 10 0\nkey x\nroute 1 1 B\nkey 1 0 0 0 10 0\nkey 1 2 0 0 -5 0\n";
        assert!(Routes::parse(t).routes.is_empty());
        assert!(Routes::parse("nonsense").routes.is_empty());
        let junk = "ec-routes 1\nroute 0 1 A\nkey 0 0 0 0 10 0\nkey 0 2 x 0 0 10 0\n";
        assert!(Routes::parse(junk).routes.is_empty());
    }

    #[test]
    fn a_file_that_cannot_be_read_is_left_as_it_is() {
        let out = std::env::temp_dir().join(format!("ec_routes_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        let (rs, note, ok) = Routes::open(&out);
        assert!(rs.routes.is_empty() && note.is_none() && ok);
        let mut rs = Routes::default();
        rs.keep(3, &route());
        rs.save(&out).unwrap();
        assert_eq!(Routes::open(&out).0, rs);
        std::fs::write(path(&out), "ec-routes 9\n").unwrap();
        let (_, note, ok) = Routes::open(&out);
        assert!(note.is_some() && !ok);
        let _ = std::fs::remove_dir_all(&out);
    }
}
