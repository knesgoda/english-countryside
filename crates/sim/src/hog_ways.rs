//! Hedgehog highways (register L1: GP-010A; Section 85).
//!
//! PRD: "Residential houses with private gardens should support optional
//! hedgehog highways: small pass-through gaps or routes in fences, walls
//! or garden boundaries so hedgehogs can move between neighboring gardens
//! and nearby green space. Residential boundary assets, garden-layout
//! tools and wildlife pathing should recognize these as valid traversal
//! links."
//!
//! - A fence (the "fence" prop, close-board panels) is a barrier to a
//!   hedgehog; a hedge is not (they go under).Panels that meet end to end
//!   //! - `HedgehogGap` ("hoggap") cuts a 13 cm square hole at the foot of a
//!   fence panel, the size Hedgehog Street (PTES and the British Hedgehog
//!   Preservation Society) asks for; again, it is filled in. A boundary
//!   with a gap in it is a hedgehog highway: a hedgehog crosses a fence
//!   only within a metre of a gap, and makes for the gaps it knows.
//! - `FenceGardens` ("gardenfence") is the garden-layout tool: it fences
//!   the back gardens of a zoned frontage's built plots (each side behind
//!   the house and the back), skipping lines already fenced, and (asked)
//!   cuts a hedgehog gap in each new boundary's middle panel.
//! - Wildlife pathing: a hedgehog's way may not cross a boundary without a
//!   gap; where it crosses one with a gap, its round goes through the gap.
//!   Rounds are planned each night, so a new fence or gap counts from the
//!   next night.

use crate::props::{kind_named, KINDS};
use crate::works::{Quote, WorksMode};
use crate::world::World;
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, PosMm};

/// The hole, mm square (Hedgehog Street: 13 cm by 13 cm).
pub const GAP_MM: i64 = 130;
/// Cutting and edging one, pence (2026 tuning: a ready-made hedgehog
/// highway plate fitted).
pub const GAP_P: i64 = 1_500;
/// `FenceGardens` stops each line this short of a corner, so the panels of
/// two lines meeting there do not stand in each other, mm (half a panel's
/// depth and a little).
pub const CORNER_MM: i64 = 60;
/// A panel closes this much more at each end: an opening narrower than a
/// hedgehog's gap is no way through, mm.
pub const CLOSE_MM: i64 = GAP_MM;
/// Shortest garden boundary fenced by `FenceGardens`, mm.
pub const MIN_LINE_MM: i64 = 1_000;

/// Fence panels with a hedgehog gap cut in them, by prop number, sorted.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HogGaps {
    pub panels: Vec<u32>,
}
persist_struct!(HogGaps { panels });

pub(crate) fn wanted(w: &World) -> bool {
    !w.hog_gaps.panels.is_empty()
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.hog_gaps);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<HogGaps, DecodeError> {
    let g: HogGaps = Dec::new(s).get()?;
    if g.panels.windows(2).any(|x| x[0] >= x[1]) {
        return Err(DecodeError("hedgehog gaps out of order".into()));
    }
    Ok(g)
}

/// One fence panel as a barrier: its line along the ground.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Panel {
    pub prop: u32,
    pub a: PosMm,
    pub b: PosMm,
}

/// A hedgehog gap: where it is, and a step through it (mm, across the
/// fence) so a hedgehog can make for either side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Gap {
    pub prop: u32,
    pub at: PosMm,
    pub across: (i64, i64),
}

/// Every fence as hedgehogs meet it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Barriers {
    pub panels: Vec<Panel>,
    pub gaps: Vec<Gap>,
}

/// A fence crossed this near a gap is crossed by the gap, mm.
pub const GAP_REACH_MM: i64 = 1_000;
/// How far either side of a gap a hedgehog makes for, mm.
pub const GAP_SIDE_MM: i64 = 1_500;

fn fence_kind() -> u32 {
    kind_named("fence").expect("fence is a prop kind")
}

fn cross(o: PosMm, a: PosMm, b: PosMm) -> i128 {
    (a.x - o.x) as i128 * (b.y - o.y) as i128 - (a.y - o.y) as i128 * (b.x - o.x) as i128
}

/// Do segments p-q and a-b meet (touching counts)?
pub fn meets(p: PosMm, q: PosMm, a: PosMm, b: PosMm) -> bool {
    let (d1, d2) = (cross(a, b, p), cross(a, b, q));
    let (d3, d4) = (cross(p, q, a), cross(p, q, b));
    if d1 == 0 && d2 == 0 {
        // In line: only if they overlap.
        let within = |x: PosMm, s: PosMm, t: PosMm| {
            x.x >= s.x.min(t.x) && x.x <= s.x.max(t.x) && x.y >= s.y.min(t.y) && x.y <= s.y.max(t.y)
        };
        return within(a, p, q) || within(b, p, q) || within(p, a, b);
    }
    d1.signum() * d2.signum() <= 0 && d3.signum() * d4.signum() <= 0
}

/// Where along p→q (thousandths) it meets the line a-b, and the point.
fn meet_at(p: PosMm, q: PosMm, a: PosMm, b: PosMm) -> (i64, PosMm) {
    let d1 = cross(a, b, p);
    let d2 = cross(a, b, q);
    let den = d1 - d2;
    let t = if den == 0 {
        0
    } else {
        (d1 * 1_000 / den).clamp(0, 1_000) as i64
    };
    (
        t,
        PosMm::new(
            p.x + (q.x - p.x) * t / 1_000,
            p.y + (q.y - p.y) * t / 1_000,
            0,
        ),
    )
}

impl Barriers {
    pub fn is_empty(&self) -> bool {
        self.panels.is_empty()
    }

    /// The gap a crossing at `x` goes by, if one is in reach.
    fn gap_near(&self, x: PosMm) -> Option<&Gap> {
        self.gaps
            .iter()
            .filter(|g| g.at.dist_mm(x) <= GAP_REACH_MM)
            .min_by_key(|g| (g.at.dist_mm(x), g.prop))
    }

    /// The fences p→q crosses: (how far along, where, the gap by it).
    fn crossings(&self, p: PosMm, q: PosMm) -> Vec<(i64, PosMm, Option<&Gap>)> {
        self.panels
            .iter()
            .filter(|f| meets(p, q, f.a, f.b))
            .map(|f| {
                let (t, x) = meet_at(p, q, f.a, f.b);
                (t, x, self.gap_near(x))
            })
            .collect()
    }

    /// May a hedgehog go straight from p to q? Only across a fence by a
    /// gap.
    pub fn clear(&self, p: PosMm, q: PosMm) -> bool {
        self.crossings(p, q).iter().all(|c| c.2.is_some())
    }

    /// The gaps it goes through on the way from p to q, in order.
    pub fn via(&self, p: PosMm, q: PosMm) -> Vec<PosMm> {
        let mut v: Vec<(i64, PosMm)> = self
            .crossings(p, q)
            .into_iter()
            .filter_map(|c| c.2.map(|g| (c.0, g.at)))
            .collect();
        v.sort_by_key(|x| (x.0, x.1.x, x.1.y));
        let mut out: Vec<PosMm> = v.into_iter().map(|x| x.1).collect();
        out.dedup();
        out.retain(|g| *g != p && *g != q);
        out
    }

    /// Spots either side of each gap within `reach` of `p`, for a hedgehog
    /// making its way from garden to garden.
    pub fn gap_sides(&self, p: PosMm, reach: i64) -> Vec<PosMm> {
        let mut v = vec![];
        for g in &self.gaps {
            if g.at.dist_mm(p) <= reach {
                for s in [1, -1] {
                    v.push(PosMm::new(
                        g.at.x + s * g.across.0,
                        g.at.y + s * g.across.1,
                        0,
                    ));
                }
            }
        }
        v
    }
}

impl World {
    /// A standing fence panel's line along the ground.
    pub fn fence_line(&self, prop: u32) -> Option<(PosMm, PosMm)> {
        let p = self.props.list.get(prop as usize)?;
        if p.removed || p.kind != fence_kind() {
            return None;
        }
        let k = KINDS[p.kind as usize];
        let len = ec_sim_core::isqrt(
            (p.face_x as i128 * p.face_x as i128 + p.face_y as i128 * p.face_y as i128) as u128,
        ) as i64;
        if len == 0 {
            return None;
        }
        let (wx, wy) = (-p.face_y * k.w_mm / 2 / len, p.face_x * k.w_mm / 2 / len);
        Some((
            PosMm::new(p.at.x - wx, p.at.y - wy, 0),
            PosMm::new(p.at.x + wx, p.at.y + wy, 0),
        ))
    }

    /// Does fence panel `prop` have a hedgehog gap?
    pub fn hog_gap(&self, prop: u32) -> bool {
        self.hog_gaps.panels.binary_search(&prop).is_ok() && self.fence_line(prop).is_some()
    }

    /// Every standing fence, with its gaps.
    pub fn hog_barriers(&self) -> Barriers {
        let mut bar = Barriers::default();
        for i in 0..self.props.list.len() as u32 {
            let Some((a, b)) = self.fence_line(i) else {
                continue;
            };
            // Closed a gap's width further at each end, so panels meeting
            // at a corner leave no way through.
            let len = a.dist_mm(b).max(1);
            let (ex, ey) = ((b.x - a.x) * CLOSE_MM / len, (b.y - a.y) * CLOSE_MM / len);
            let (a, b) = (
                PosMm::new(a.x - ex, a.y - ey, 0),
                PosMm::new(b.x + ex, b.y + ey, 0),
            );
            bar.panels.push(Panel { prop: i, a, b });
            if self.hog_gaps.panels.binary_search(&i).is_ok() {
                let p = &self.props.list[i as usize];
                let len = ec_sim_core::isqrt(
                    (p.face_x as i128 * p.face_x as i128 + p.face_y as i128 * p.face_y as i128)
                        as u128,
                )
                .max(1) as i64;
                bar.gaps.push(Gap {
                    prop: i,
                    at: p.at,
                    across: (p.face_x * GAP_SIDE_MM / len, p.face_y * GAP_SIDE_MM / len),
                });
            }
        }
        bar
    }

    /// Fence panels standing, and how many have a hedgehog gap.
    pub fn hog_links(&self) -> (usize, usize) {
        let b = self.hog_barriers();
        (b.panels.len(), b.gaps.len())
    }

    /// `HedgehogGap`: cut a gap in fence panel `prop` (or fill it in).
    pub(crate) fn cmd_hog_gap(&mut self, prop: u32, on: bool) -> Result<String, String> {
        if self.fence_line(prop).is_none() {
            return Err("only a standing fence panel can have a hedgehog gap".into());
        }
        let name = self.prop_name(prop);
        match (self.hog_gaps.panels.binary_search(&prop), on) {
            (Ok(_), true) => Err(format!("{name} has a hedgehog gap already")),
            (Err(_), false) => Err(format!("{name} has no hedgehog gap to fill")),
            (Err(i), true) => {
                self.hog_gaps.panels.insert(i, prop);
                Ok(format!(
                    "cut a 13 cm hedgehog gap at the foot of {name}: a hedgehog highway"
                ))
            }
            (Ok(i), false) => {
                self.hog_gaps.panels.remove(i);
                Ok(format!("filled in the hedgehog gap in {name}"))
            }
        }
    }

    /// The back-garden boundaries of plot `p` of zone `z`: each side behind
    /// the house, and the back.
    pub fn garden_lines(&self, z: usize, p: usize) -> Vec<(PosMm, PosMm)> {
        let Some(plot) = self.zoning.zones.get(z).and_then(|x| x.plots.get(p)) else {
            return vec![];
        };
        if plot.removed || plot.building.is_none() || plot.house.len() != 4 {
            return vec![];
        }
        let q = plot.quad();
        let (fl, fr, br, bl) = (q[0], q[1], q[2], q[3]);
        let h = &plot.house;
        let proj = |x: PosMm, a: PosMm, b: PosMm| {
            let (dx, dy) = ((b.x - a.x) as i128, (b.y - a.y) as i128);
            let l2 = (dx * dx + dy * dy).max(1);
            let t = (((x.x - a.x) as i128 * dx + (x.y - a.y) as i128 * dy) * 1_000 / l2)
                .clamp(0, 1_000) as i64;
            PosMm::new(
                a.x + (b.x - a.x) * t / 1_000,
                a.y + (b.y - a.y) * t / 1_000,
                0,
            )
        };
        [(proj(h[2], fr, br), br), (br, bl), (bl, proj(h[3], fl, bl))]
            .into_iter()
            .filter(|(a, b)| a.dist_mm(*b) >= MIN_LINE_MM)
            .map(|(a, b)| {
                let len = a.dist_mm(b).max(1);
                let (ex, ey) = ((b.x - a.x) * CORNER_MM / len, (b.y - a.y) * CORNER_MM / len);
                (
                    PosMm::new(a.x + ex, a.y + ey, 0),
                    PosMm::new(b.x - ex, b.y - ey, 0),
                )
            })
            .collect()
    }

    /// Is the line a-b fenced already (a fence panel along its middle)?
    fn fenced_along(&self, a: PosMm, b: PosMm) -> bool {
        let mid = PosMm::new((a.x + b.x) / 2, (a.y + b.y) / 2, 0);
        (0..self.props.list.len() as u32).any(|i| {
            self.fence_line(i).is_some_and(|(x, y)| {
                crate::props::pt_seg(mid, x, y) <= 300
                    && crate::props::pt_seg(x, a, b) <= 300
                    && crate::props::pt_seg(y, a, b) <= 300
            })
        })
    }

    /// `FenceGardens`: fence the back gardens of zone `zone`'s built plots,
    /// with a hedgehog gap in each new boundary if `gaps`.
    pub(crate) fn cmd_fence_gardens(&mut self, zone: u32, gaps: bool) -> Result<String, String> {
        let z = zone as usize;
        let n_plots = self
            .zoning
            .zones
            .get(z)
            .ok_or("no such frontage")?
            .plots
            .len();
        let fence = fence_kind();
        let spacing = crate::prop_lines::default_spacing(fence);
        let mut w = self.clone();
        let (mut lines, mut panels, mut cut, mut skipped, mut left) = (0, 0, 0, 0, 0);
        for p in 0..n_plots {
            for (a, b) in w.garden_lines(z, p) {
                if w.fenced_along(a, b) {
                    skipped += 1;
                    continue;
                }
                let first = w.props.list.len() as u32;
                let asked = w
                    .preview_prop_line(fence, a, b, None, spacing)
                    .map_or(0, |s| s.len());
                if w.cmd_prop_line(fence, a, b, None, spacing).is_err() {
                    left += asked;
                    continue;
                }
                left += asked - (w.props.list.len() as u32 - first) as usize;
                let last = w.props.list.len() as u32;
                lines += 1;
                panels += (last - first) as usize;
                if gaps {
                    let mid = PosMm::new((a.x + b.x) / 2, (a.y + b.y) / 2, 0);
                    if let Some(g) =
                        (first..last).min_by_key(|&i| (w.props.list[i as usize].at.dist_mm(mid), i))
                    {
                        if let Err(i) = w.hog_gaps.panels.binary_search(&g) {
                            w.hog_gaps.panels.insert(i, g);
                            cut += 1;
                        }
                    }
                }
            }
        }
        if lines == 0 {
            return Err(if skipped > 0 {
                "the back gardens here are fenced already".into()
            } else {
                "no built plot here has a back garden to fence".into()
            });
        }
        *self = w;
        let mut msg = format!("fenced {lines} back-garden boundaries ({panels} panels)");
        if gaps {
            msg.push_str(&format!(", each with a 13 cm hedgehog gap ({cut})"));
        }
        if skipped > 0 {
            msg.push_str(&format!("; {skipped} fenced already"));
        }
        if left > 0 {
            msg.push_str(&format!(
                "; {left} panels left out where something stood in the way (hedgehogs can get through there)"
            ));
        }
        Ok(msg)
    }

    /// What `HedgehogGap` or `FenceGardens` costs in Management.
    pub(crate) fn hog_quote(&self, c: &crate::world::Command) -> Option<Quote> {
        use crate::world::Command;
        if self.works.mode != WorksMode::Management {
            return None;
        }
        let (what, p, at) = match c {
            Command::HedgehogGap { prop, on: true } => {
                let at = self.props.list.get(*prop as usize)?.at;
                ("a hedgehog gap cut".to_string(), GAP_P, at)
            }
            Command::FenceGardens { zone, gaps } => {
                let mut w = self.clone();
                w.works.mode = WorksMode::Creative;
                let before = (w.props.list.len(), w.hog_gaps.panels.len());
                w.cmd_fence_gardens(*zone, *gaps).ok()?;
                let n = (w.props.list.len() - before.0) as i64;
                let g = (w.hog_gaps.panels.len() - before.1) as i64;
                let at = w.props.list.last()?.at;
                (
                    format!("{n} fence panels and {g} hedgehog gaps put in"),
                    n * KINDS[fence_kind() as usize].price_p + g * GAP_P,
                    at,
                )
            }
            _ => return None,
        };
        Some(Quote {
            what,
            p,
            lights: None,
            crossings: vec![],
            payer: self.council_at(at),
            grant: None,
        })
    }

    /// Lines for a fence panel's panel.
    pub fn hog_lines(&self, prop: u32) -> Vec<String> {
        let Some(p) = self.props.list.get(prop as usize) else {
            return vec![];
        };
        if self.fence_line(prop).is_none() {
            return vec![];
        }
        let b = self.hog_barriers();
        let mut v = vec![];
        if self.hog_gap(prop) {
            v.push("Hedgehog highway: a 13 cm gap at its foot (Alt+H fills it in)".into());
        } else {
            v.push("Alt+H cut a 13 cm hedgehog gap at its foot".into());
            v.push(match b.gaps.iter().map(|g| g.at.dist_mm(p.at)).min() {
                Some(d) => format!("Nearest hedgehog gap: {} m away", d / 1_000),
                None => "No hedgehog gap in any fence yet: hedgehogs cannot get past it".into(),
            });
        }
        v
    }

    pub(crate) fn hog_violations(&self) -> Vec<String> {
        let mut v = vec![];
        if self.hog_gaps.panels.windows(2).any(|x| x[0] >= x[1]) {
            v.push("gaps out of order".into());
        }
        for &p in &self.hog_gaps.panels {
            match self.props.list.get(p as usize) {
                None => v.push(format!("a gap in prop {p}, which was never placed")),
                Some(x) if x.kind != fence_kind() => {
                    v.push(format!("a gap in prop {p}, which is not a fence"))
                }
                _ => {}
            }
        }
        v
    }
}

#[cfg(test)]
#[path = "hog_ways_tests.rs"]
mod tests;
