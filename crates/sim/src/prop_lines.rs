//! Lines of props: runs of trees, hedges, fences or lamps drawn straight or
//! curved (register L1: GP-004 prop line tool; Section 81).
//!
//! PRD: "Draw straight/curved runs of trees, hedges, fences or lights with
//! spacing and preview; undo as a batch."
//!
//! `PropLine` ("propline") takes a kind, the line's two ends, an optional
//! bend (a quadratic curve, as roads have) and a spacing. Props are set
//! along the line every `spacing_mm`, from the first end, each facing out
//! of the line to its left (a fence panel or hedge lies along it). Fences
//! and hedges are spaced to meet end to end by default, lamps 30 m apart
//! (a usual spacing for a residential street), trees 10 m.
//!
//! Each prop is checked as if placed alone (Section 80). Those that may
//! not stand are left out, saying where and why ("3 left out: at 12 m, it
//! would block the footpath"); a hedge gets a gap where a path crosses it.
//! The line fails only if not one could stand. It is one build: one entry
//! in the journal, one undo, one quote in Management (the props' prices
//! added up). The same preview drives the game's ghost.

use crate::geo::Footprint;
use crate::props::{clash, footprint, KINDS};
use crate::works::{Quote, WorksMode};
use crate::world::{Command, World};
use ec_sim_core::PosMm;

/// At most this many props in one line.
pub const MAX_PROPS: usize = 500;
/// Spacing limits, mm.
pub const MIN_SPACING_MM: i64 = 200;
pub const MAX_SPACING_MM: i64 = 50_000;

/// The usual spacing for a kind, mm: fences and hedges end to end over a
/// post, lamps 30 m, trees 10 m, others 3 m.
pub fn default_spacing(kind: u32) -> i64 {
    let Some(k) = KINDS.get(kind as usize) else {
        return 3_000;
    };
    match k.id {
        "fence" | "hedge" => k.w_mm - 100,
        "lamp" => 30_000,
        "tree" => 10_000,
        "bollard" => 1_500,
        _ => 3_000,
    }
}

/// One spot along a line: where, which way it faces, how far along (mm),
/// and why it cannot stand there (None: it can).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Spot {
    pub at: PosMm,
    pub face: (i64, i64),
    pub along_mm: i64,
    pub refused: Option<String>,
}

/// The line's spots: every `spacing` along it, from `a`. For a run
/// (fences, hedges: `run_w` is the panel's length) the panels start and
/// end flush with the ends, evenly spaced and never further apart than
/// `spacing`; a run shorter than a panel takes one in the middle. At most
/// `MAX_PROPS + 1` spots are made (one more says the line is too long).
pub fn spots_along(
    a: PosMm,
    b: PosMm,
    bend: Option<PosMm>,
    spacing: i64,
    run_w: Option<i64>,
) -> Vec<(PosMm, (i64, i64), i64)> {
    let pts = crate::construction::road_points(a, b, bend, false);
    let total: i64 = pts.windows(2).map(|w| w[0].dist_mm(w[1])).sum();
    let spacing = spacing.max(1);
    // Distances along the line, as (first, step numerator, step
    // denominator, count): spot i is at first + i * num / den.
    let (first, num, den, count) = match run_w {
        Some(w) if total <= w => (total / 2, 0, 1, 1),
        Some(w) => {
            let inner = total - w;
            let gaps = (inner + spacing - 1) / spacing;
            (w / 2, inner, gaps, gaps + 1)
        }
        None => (0, spacing, 1, total / spacing + 1),
    };
    let count = count.min(MAX_PROPS as i64 + 1);
    let mut out = Vec::new();
    let mut walked = 0i64;
    let mut i = 0i64;
    for w in pts.windows(2) {
        let (p, q) = (w[0], w[1]);
        let len = p.dist_mm(q);
        if len == 0 {
            continue;
        }
        // Facing: out of the line to its left, scaled to 1,000.
        let face = (-(q.y - p.y) * 1_000 / len, (q.x - p.x) * 1_000 / len);
        let face = if face == (0, 0) { (0, 1) } else { face };
        while i < count {
            let next = first + i * num / den;
            if next > walked + len {
                break;
            }
            let t = next - walked;
            let at = PosMm::new(p.x + (q.x - p.x) * t / len, p.y + (q.y - p.y) * t / len, 0);
            out.push((at, face, next));
            i += 1;
        }
        walked += len;
    }
    out
}

impl World {
    /// What a line would place, spot by spot (or why it cannot be drawn at
    /// all).
    pub fn preview_prop_line(
        &self,
        kind: u32,
        a: PosMm,
        b: PosMm,
        bend: Option<PosMm>,
        spacing_mm: i64,
    ) -> Result<Vec<Spot>, String> {
        let Some(k) = KINDS.get(kind as usize) else {
            return Err("no such prop".into());
        };
        if !(MIN_SPACING_MM..=MAX_SPACING_MM).contains(&spacing_mm) {
            return Err(format!(
                "spacing is {} m to {} m",
                MIN_SPACING_MM as f64 / 1000.0,
                MAX_SPACING_MM / 1000
            ));
        }
        let far = crate::blank::MAP_HALF_X.max(crate::blank::MAP_HALF_Y) * 4;
        for p in [Some(a), Some(b), bend].into_iter().flatten() {
            if p.x.abs() > far || p.y.abs() > far {
                return Err("that is off the map".into());
            }
        }
        if a.dist_mm(b) < MIN_SPACING_MM {
            return Err("draw the line longer".into());
        }
        let spots = spots_along(a, b, bend, spacing_mm, k.run.then_some(k.w_mm));
        if spots.len() > MAX_PROPS {
            return Err(format!(
                "that would be more than {MAX_PROPS} {}s: draw it shorter or space them wider",
                k.name.to_lowercase()
            ));
        }
        // Checked one after another, each against the world and those of
        // the line before it (no copy of the world: the game draws this
        // preview every frame).
        let mut ours: Vec<(PosMm, Footprint)> = Vec::new();
        let mut out = Vec::new();
        for (at, face, along) in spots {
            let mut refused = self.prop_refusal(kind, at, face.0, face.1, None);
            let f = footprint(kind, at, face.0, face.1);
            // A run's own panels are laid end to end along the line, closing
            // up a little to finish flush: they never stand in each other's
            // way.
            if refused.is_none() && !k.run {
                if let Some(f) = &f {
                    if ours
                        .iter()
                        .any(|(oat, of)| clash(kind, at, f, kind, *oat, of))
                    {
                        refused = Some(format!(
                            "too close to the one before (one every {:.1} m)",
                            spacing_mm as f64 / 1000.0
                        ));
                    }
                }
            }
            if let (None, Some(f)) = (&refused, f) {
                ours.push((at, f));
            }
            out.push(Spot {
                at,
                face,
                along_mm: along,
                refused,
            });
        }
        Ok(out)
    }

    /// `PropLine`.
    pub(crate) fn cmd_prop_line(
        &mut self,
        kind: u32,
        a: PosMm,
        b: PosMm,
        bend: Option<PosMm>,
        spacing_mm: i64,
    ) -> Result<String, String> {
        let spots = self.preview_prop_line(kind, a, b, bend, spacing_mm)?;
        let k = KINDS[kind as usize];
        let placed: Vec<&Spot> = spots.iter().filter(|s| s.refused.is_none()).collect();
        let left: Vec<&Spot> = spots.iter().filter(|s| s.refused.is_some()).collect();
        if placed.is_empty() {
            return Err(format!(
                "not one {} could stand along that line: {}",
                k.name.to_lowercase(),
                left.first()
                    .and_then(|s| s.refused.clone())
                    .unwrap_or_default()
            ));
        }
        let first = self.props.list.len() as u32;
        for s in &placed {
            self.props.list.push(crate::props::Prop {
                kind,
                at: s.at,
                face_x: s.face.0,
                face_y: s.face.1,
                placed: self.tick,
                removed: false,
            });
        }
        let mut msg = format!(
            "placed {} × {} ({} to {})",
            placed.len(),
            k.name,
            self.prop_name(first),
            self.prop_name(self.props.list.len() as u32 - 1)
        );
        if !left.is_empty() {
            let why = |s: &&Spot| {
                format!(
                    "at {} m, {}",
                    s.along_mm / 1000,
                    s.refused.clone().unwrap_or_default()
                )
            };
            msg.push_str(&format!(
                "; {} left out: {}",
                left.len(),
                left.iter().take(3).map(why).collect::<Vec<_>>().join("; ")
            ));
            if left.len() > 3 {
                msg.push_str(" ...");
            }
        }
        Ok(msg)
    }

    pub(crate) fn prop_line_quote(&self, c: &Command) -> Option<Quote> {
        let Command::PropLine {
            kind,
            a,
            b,
            bend,
            spacing_mm,
        } = c
        else {
            return None;
        };
        if self.works.mode != WorksMode::Management {
            return None;
        }
        let spots = self
            .preview_prop_line(*kind, *a, *b, *bend, *spacing_mm)
            .ok()?;
        let n = spots.iter().filter(|s| s.refused.is_none()).count() as i64;
        if n == 0 {
            return None;
        }
        let k = KINDS[*kind as usize];
        Some(Quote {
            what: format!("{n} × {} put in", k.name),
            p: n * k.price_p,
            lights: None,
            crossings: vec![],
            payer: self.council_at(*a),
            grant: None,
        })
    }
}

#[cfg(test)]
#[path = "prop_lines_tests.rs"]
mod tests;
