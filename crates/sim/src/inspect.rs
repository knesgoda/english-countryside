//! Section 56: inspecting a street, path or lane (G3 "integrated
//! construction and inspection"). Before this section a street could be
//! built, named, zoned, closed for works and flooded, but not clicked on:
//! the player could not ask what a street is, what it joins, who may use
//! it, which addresses are on it, or why it is shut. The panel puts the
//! cause first: a closed way says why before anything else.

use crate::geo::{EdgeKind, Mode};
use crate::world::World;
use ec_sim_core::ids::EdgeId;
use ec_sim_core::time::fmt_hm;
use ec_sim_core::PosMm;

/// How a way's kind reads.
pub fn kind_label(k: EdgeKind) -> &'static str {
    match k {
        EdgeKind::Street => "street",
        EdgeKind::Footpath => "footpath",
        EdgeKind::ServiceLane => "service lane",
        EdgeKind::Yard => "yard",
        EdgeKind::TemporaryServiceAccess => "temporary access",
        EdgeKind::Stair => "stair",
    }
}

fn mode_label(m: Mode) -> &'static str {
    match m {
        Mode::Walk => "on foot",
        Mode::Cart => "handcarts",
        Mode::Car => "cars and vans",
    }
}

const MODES: [Mode; 3] = [Mode::Walk, Mode::Cart, Mode::Car];

/// The distance from `p` to the segment `a`..`b`, in millimetres.
fn to_segment(p: PosMm, a: PosMm, b: PosMm) -> i64 {
    let (dx, dy) = ((b.x - a.x) as i128, (b.y - a.y) as i128);
    let (px, py) = ((p.x - a.x) as i128, (p.y - a.y) as i128);
    let len2 = dx * dx + dy * dy;
    let (cx, cy) = if len2 == 0 {
        (0, 0)
    } else {
        let t = (px * dx + py * dy).clamp(0, len2);
        (dx * t / len2, dy * t / len2)
    };
    let (ex, ey) = (px - cx, py - cy);
    ((ex * ex + ey * ey) as f64).sqrt() as i64
}

impl World {
    /// The way (street, footpath, lane) nearest `p`, if one is within
    /// `within_mm`: stairs and removed pieces are not picked.
    pub fn way_at(&self, p: PosMm, within_mm: i64) -> Option<EdgeId> {
        self.graph
            .edges
            .iter()
            .filter(|e| !e.removed && e.kind != EdgeKind::Stair)
            .map(|e| {
                let d = to_segment(p, self.graph.node(e.a).pos, self.graph.node(e.b).pos);
                (d, e.id)
            })
            .filter(|(d, _)| *d <= within_mm)
            .min_by_key(|(d, id)| (*d, id.0))
            .map(|(_, id)| id)
    }

    /// Why a way cannot be used now, by whom: works first, then water or
    /// snow, each reason once.
    pub fn way_closures(&self, e: EdgeId) -> Vec<String> {
        let ed = self.graph.edge(e);
        let mut v = Vec::new();
        if ed.removed {
            v.push("Removed: it is no longer there".to_string());
            return v;
        }
        if let Some(rid) = ed.closed_by {
            let r = &self.repairs[rid.index()];
            v.push(format!(
                "Closed for works: {}, until {}",
                r.label,
                fmt_hm(r.end)
            ));
        }
        let mut by: Vec<(String, Vec<&str>)> = Vec::new();
        for m in MODES.into_iter().filter(|m| ed.kind.allows(*m)) {
            if !self.graph.flooded_for(e, m) {
                continue;
            }
            let why = self
                .flooded_reason(&[e], m)
                .unwrap_or_else(|| "it is under water".into());
            match by.iter_mut().find(|(w, _)| *w == why) {
                Some((_, ms)) => ms.push(mode_label(m)),
                None => by.push((why, vec![mode_label(m)])),
            }
        }
        for (why, ms) in by {
            v.push(format!("Closed to {}: {why}", ms.join(" and ")));
        }
        v
    }

    /// The way's panel: why it is closed first (cause before metric), then
    /// its name and kind, length, ends, who may use it, the limit, the
    /// addresses along it and its surface.
    pub fn way_lines(&self, e: EdgeId) -> Vec<String> {
        // An id from a stale panel or a QA variable: say so, do not panic.
        let Some(ed) = self.graph.edges.get(e.index()).filter(|x| !x.removed) else {
            return vec!["That way is not there now.".to_string()];
        };
        let mut v = self.way_closures(e);
        let road = ed.road.map(|r| &self.roads[r.index()]);
        let name = road
            .map(|r| r.name.as_str())
            .filter(|n| !n.is_empty())
            .unwrap_or(ed.label.as_str());
        v.push(format!("{name} (a {})", kind_label(ed.kind)));
        let length = (ed.length_mm + 500) / 1000;
        v.push(match ed.road {
            Some(r) => {
                let pieces = self
                    .graph
                    .edges
                    .iter()
                    .filter(|x| x.road == Some(r) && !x.removed)
                    .count();
                format!(
                    "{r} has {pieces} piece{}; this one ({e}) is {length} m long",
                    if pieces == 1 { "" } else { "s" }
                )
            }
            None => format!("{e}: {length} m long"),
        });
        // Its cross-section (streets, Section 79).
        if let Some(l) = ed.road.and_then(|r| self.design_line(r)) {
            v.push(l);
        }
        // How it lies on the land (shaped maps only, Section 73).
        if let Some((steepest, rise)) = self.way_gradient(e) {
            v.push(if steepest < crate::terrain::LEVEL_PM {
                "Lies level".into()
            } else {
                format!(
                    "{} {:.1} m from one end to the other; steepest {}",
                    if rise >= 0 { "Climbs" } else { "Falls" },
                    rise.abs() as f64 / 1000.0,
                    crate::terrain::gradient_words(steepest)
                )
            });
        }
        for (end, n) in [("One end", ed.a), ("The other end", ed.b)] {
            let meets = self
                .graph
                .edges
                .iter()
                .filter(|x| x.id != e && !x.removed && (x.a == n || x.b == n))
                .count();
            let j = self
                .junctions
                .junctions
                .iter()
                .find(|j| !j.removed && j.node == n);
            let what = match (j, meets) {
                (Some(j), _) => format!("junction {}", j.id),
                (None, 0) => "a dead end".to_string(),
                (None, 1) => "carries on into one more piece".to_string(),
                (None, k) => format!("meets {k} other ways"),
            };
            let gateway = self.gateway_place().map(|g| self.place(g).node) == Some(n);
            v.push(format!(
                "{end}: {what}{}",
                if gateway {
                    " (the road to the region)"
                } else {
                    ""
                }
            ));
        }
        let open: Vec<&str> = MODES
            .into_iter()
            .filter(|m| ed.usable(*m) && !self.graph.flooded_for(e, *m))
            .map(mode_label)
            .collect();
        v.push(if open.is_empty() {
            "Open to: nobody now".into()
        } else {
            format!("Open to: {}", open.join(", "))
        });
        if ed.kind == EdgeKind::Street {
            v.push("Speed limit: 30 mph".into());
        }
        if let Some(r) = ed.road {
            let mut numbers: Vec<u32> = Vec::new();
            let mut built = 0;
            for z in self.zoning.zones.iter().filter(|z| z.road == r) {
                for p in z.plots.iter().filter(|p| !p.removed) {
                    numbers.push(p.number);
                    built += p.building.is_some() as usize;
                }
            }
            numbers.sort_unstable();
            if let (Some(lo), Some(hi)) = (numbers.first(), numbers.last()) {
                v.push(format!(
                    "Addresses: {lo} to {hi} {name} ({} plots, {built} built)",
                    numbers.len()
                ));
            }
        }
        use crate::winter::Surface;
        let surface = match self.edge_surface(e) {
            Surface::Dry => None,
            Surface::Wet => Some("wet"),
            Surface::Ice => Some("icy"),
            Surface::Slush => Some("slush"),
            Surface::Snow => Some("snow"),
            Surface::Deep => Some("deep snow"),
        };
        if let Some(s) = surface {
            let salted = match self.edge_salted(e) {
                Some(true) => ", salted",
                Some(false) => ", not salted",
                None => "",
            };
            v.push(format!("Surface: {s}{salted}"));
        }
        v
    }
}
