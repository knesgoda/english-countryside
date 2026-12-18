//! Painting the ground: cobbles, gravel, brick, paving, mud and grass on
//! 1 m squares (register L1: GP-008 custom surface painting; Section 82).
//!
//! PRD: "Paint cobble, gravel, brick, paving, mud and grass on supported
//! terrain; persist/undo."
//!
//! The ground is painted in squares a metre across, kept only where they
//! are painted. `PaintGround` ("groundpaint") paints a stroke (a band `width_mm`
//! wide from `a` to `b`; `a` = `b` a round dab) or a box (`a` and `b` its
//! corners) with one material; material 0 lifts the paint back to the
//! ground as it was. A square is painted when its middle is inside the
//! shape.
//!
//! Supported ground: not under a standing building, in a street's
//! carriageway (as designed, Section 79), a brook, a field, a flood
//! defence, on the railway or a castle's walls; hard surfaces not on ground
//! steeper than they can be laid on (cobbles 1 in 4, gravel and brick 1 in
//! 8, slabs 1 in 10; grass and mud anywhere). Squares that cannot take it
//! are left out and counted with the reason. One stroke is one build: one
//! journal entry, one undo, one quote in Management (per square metre that
//! changes, at 2026 UK installed prices).
//!
//! Paint is the look and the record of the ground; nothing else reads it
//! yet (rain soaking into grass but running off slabs comes with the water
//! work).

use crate::geo::{EdgeKind, Footprint};
use crate::works::{Quote, WorksMode};
use crate::world::{Command, World};
use ec_sim_core::ids::BuildingId;
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, PosMm};
use std::collections::BTreeMap;

/// A painted square is this wide, mm.
pub const CELL_MM: i64 = 1_000;
/// A stroke is 1 m to 30 m wide.
pub const MIN_WIDTH_MM: i64 = 1_000;
pub const MAX_WIDTH_MM: i64 = 30_000;
/// At most this many squares in one stroke (a box 200 m square).
pub const MAX_CELLS: i64 = 40_000;
/// Half a square's diagonal, mm (rounded up): a square whose middle is
/// this far from a line does not reach it.
const HALF_DIAG_MM: i64 = 708;
/// Lifting paint back to the ground, pence per m².
pub const LIFT_P_PER_M2: i64 = 1_500;

/// One material.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Material {
    pub id: &'static str,
    /// As it reads in a sentence ("120 m² of cobbles").
    pub name: &'static str,
    /// Laid, pence per m² (2026 UK installed prices, tuning values).
    pub price_p: i64,
    /// Steepest ground it can be laid on, thousandths (None: any).
    pub max_slope_pm: Option<i64>,
    /// Drawing colour.
    pub rgb: [u8; 3],
}

/// The materials, append-only (a save names them by number). 0 is the
/// ground as it was: painting with it lifts the paint.
pub const MATERIALS: [Material; 7] = [
    Material {
        id: "ground",
        name: "natural ground",
        price_p: LIFT_P_PER_M2,
        max_slope_pm: None,
        rgb: [150, 185, 120],
    },
    Material {
        id: "grass",
        name: "grass",
        price_p: 1_800,
        max_slope_pm: None,
        rgb: [96, 150, 72],
    },
    Material {
        id: "mud",
        name: "mud",
        price_p: 800,
        max_slope_pm: None,
        rgb: [112, 88, 62],
    },
    Material {
        id: "gravel",
        name: "gravel",
        price_p: 4_500,
        max_slope_pm: Some(125),
        rgb: [196, 186, 160],
    },
    Material {
        id: "paving",
        name: "paving slabs",
        price_p: 11_000,
        max_slope_pm: Some(100),
        rgb: [178, 174, 166],
    },
    Material {
        id: "brick",
        name: "brick paviours",
        price_p: 9_500,
        max_slope_pm: Some(125),
        rgb: [160, 84, 62],
    },
    Material {
        id: "cobble",
        name: "cobbles",
        price_p: 18_000,
        max_slope_pm: Some(250),
        rgb: [98, 92, 86],
    },
];

/// The material named `id`.
pub fn material_named(id: &str) -> Option<u32> {
    MATERIALS.iter().position(|m| m.id == id).map(|i| i as u32)
}

/// The square holding `p`.
pub fn cell_of(p: PosMm) -> (i64, i64) {
    (p.x.div_euclid(CELL_MM), p.y.div_euclid(CELL_MM))
}

/// The middle of square `c`.
pub fn cell_mid(c: (i64, i64)) -> PosMm {
    PosMm::new(c.0 * CELL_MM + CELL_MM / 2, c.1 * CELL_MM + CELL_MM / 2, 0)
}

/// The painted squares (material 1 and up; unpainted squares are not kept).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GroundPaint {
    pub cells: BTreeMap<(i64, i64), u32>,
}

/// A row of squares of one material, as saved.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct Run {
    x: i64,
    y: i64,
    len: u32,
    mat: u32,
}
persist_struct!(Run { x, y, len, mat });

fn runs(g: &GroundPaint) -> Vec<Run> {
    let mut out: Vec<Run> = Vec::new();
    // BTreeMap order is by x then y: walk rows by y instead so a row of
    // squares saves as one run.
    let mut by_row: Vec<((i64, i64), u32)> = g.cells.iter().map(|(c, m)| (*c, *m)).collect();
    by_row.sort_by_key(|((x, y), _)| (*y, *x));
    for ((x, y), mat) in by_row {
        if let Some(r) = out.last_mut() {
            if r.y == y && r.mat == mat && r.x + r.len as i64 == x {
                r.len += 1;
                continue;
            }
        }
        out.push(Run { x, y, len: 1, mat });
    }
    out
}

pub(crate) fn wanted(w: &World) -> bool {
    !w.ground_paint.cells.is_empty()
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&runs(&w.ground_paint));
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<GroundPaint, DecodeError> {
    let rs: Vec<Run> = Dec::new(s).get()?;
    let mut g = GroundPaint::default();
    for r in rs {
        if r.mat == 0 || r.mat as usize >= MATERIALS.len() {
            return Err(DecodeError(
                "ground painted with a material not known".into(),
            ));
        }
        if r.len == 0 || r.len as i64 > MAX_CELLS {
            return Err(DecodeError("a row of painted ground of no length".into()));
        }
        for i in 0..r.len as i64 {
            if g.cells.insert((r.x + i, r.y), r.mat).is_some() {
                return Err(DecodeError("a square of ground painted twice".into()));
            }
        }
    }
    Ok(g)
}

/// What a stroke would do.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PaintPlan {
    /// Squares that change.
    pub paint: Vec<(i64, i64)>,
    /// Squares that are that already.
    pub same: usize,
    /// Squares left out, by reason (most first), and the squares.
    pub left: Vec<(String, usize)>,
    pub left_cells: Vec<(i64, i64)>,
}

impl PaintPlan {
    /// "8 m² left out: 6 m² under Cottage 1, 2 m² in the road (Road 1)".
    pub fn left_words(&self) -> Option<String> {
        if self.left_cells.is_empty() {
            return None;
        }
        let parts: Vec<String> = self
            .left
            .iter()
            .map(|(why, n)| format!("{n} m² {why}"))
            .collect();
        Some(format!(
            "{} m² left out: {}",
            self.left_cells.len(),
            parts.join(", ")
        ))
    }
}

/// The squares inside a stroke or box (None: more than `MAX_CELLS`).
pub fn cells_in(a: PosMm, b: PosMm, width_mm: i64, boxed: bool) -> Option<Vec<(i64, i64)>> {
    let r = if boxed { 0 } else { width_mm / 2 };
    let (lo, hi) = (
        cell_of(PosMm::new(a.x.min(b.x) - r, a.y.min(b.y) - r, 0)),
        cell_of(PosMm::new(a.x.max(b.x) + r, a.y.max(b.y) + r, 0)),
    );
    let span = (hi.0 - lo.0 + 1) as i128 * (hi.1 - lo.1 + 1) as i128;
    if span > 4 * MAX_CELLS as i128 {
        return None;
    }
    let mut out = Vec::new();
    for cy in lo.1..=hi.1 {
        for cx in lo.0..=hi.0 {
            let p = cell_mid((cx, cy));
            let inside = if boxed {
                p.x >= a.x.min(b.x)
                    && p.x <= a.x.max(b.x)
                    && p.y >= a.y.min(b.y)
                    && p.y <= a.y.max(b.y)
            } else {
                crate::props::pt_seg(p, a, b) <= r
            };
            if inside {
                out.push((cx, cy));
            }
        }
    }
    if out.len() as i64 > MAX_CELLS {
        return None;
    }
    Some(out)
}

impl World {
    /// What `PaintGround` would do (or why it cannot be painted at all).
    pub fn preview_paint(
        &self,
        mat: u32,
        a: PosMm,
        b: PosMm,
        width_mm: i64,
        boxed: bool,
    ) -> Result<PaintPlan, String> {
        let Some(m) = MATERIALS.get(mat as usize) else {
            return Err("no such material".into());
        };
        let far = crate::blank::MAP_HALF_X.max(crate::blank::MAP_HALF_Y) * 4;
        if [a, b].iter().any(|p| p.x.abs() > far || p.y.abs() > far) {
            return Err("that is off the map".into());
        }
        if !boxed && !(MIN_WIDTH_MM..=MAX_WIDTH_MM).contains(&width_mm) {
            return Err(format!(
                "a stroke is {} m to {} m wide",
                MIN_WIDTH_MM / 1000,
                MAX_WIDTH_MM / 1000
            ));
        }
        let Some(cells) = cells_in(a, b, width_mm, boxed) else {
            return Err(format!(
                "that is more than {} m² at once: paint it in parts",
                MAX_CELLS
            ));
        };
        if cells.is_empty() {
            return Err("draw the box bigger (at least one square metre)".into());
        }
        // Only what is near: buildings and streets whose box meets the
        // stroke's (no walk of the whole map per square).
        let (lo, hi) = (
            cells.iter().map(|c| c.0).min().unwrap_or(0),
            cells.iter().map(|c| c.0).max().unwrap_or(0),
        );
        let (ylo, yhi) = (
            cells.iter().map(|c| c.1).min().unwrap_or(0),
            cells.iter().map(|c| c.1).max().unwrap_or(0),
        );
        let (min, max) = (
            PosMm::new(lo * CELL_MM, ylo * CELL_MM, 0),
            PosMm::new((hi + 1) * CELL_MM, (yhi + 1) * CELL_MM, 0),
        );
        let area = Footprint::square(BuildingId(u32::MAX), min, max);
        let near_b: Vec<&Footprint> = self
            .graph
            .footprints
            .iter()
            .filter(|f| !self.demolished(f.building) && f.overlaps(&area))
            .collect();
        let mut near_s: Vec<(PosMm, PosMm, i64, String)> = Vec::new();
        for e in &self.graph.edges {
            if e.removed || e.kind != EdgeKind::Street {
                continue;
            }
            let (p, q) = (self.graph.node(e.a).pos, self.graph.node(e.b).pos);
            if p.z != 0 || q.z != 0 {
                continue;
            }
            let half = e
                .road
                .map(|r| self.road_section(r).carriageway_half())
                .unwrap_or(crate::bodies::KERB_EDGE_MM);
            let r = half + HALF_DIAG_MM;
            let fat = Footprint::square(
                BuildingId(u32::MAX),
                PosMm::new(p.x.min(q.x) - r, p.y.min(q.y) - r, 0),
                PosMm::new(p.x.max(q.x) + r, p.y.max(q.y) + r, 0),
            );
            if fat.overlaps(&area) {
                near_s.push((p, q, half, e.label.clone()));
            }
        }
        // The rarer things (rail, castles, fields, defences, brooks) are
        // asked once for the whole area; only if one is there is each
        // square asked (review: the railway's line was rebuilt per square,
        // every frame of the preview).
        let some_rail = self.rail_under(&area).is_some();
        let some_castle = self.castle_under(&area).is_some();
        let some_field = self.field_under(&area).is_some();
        let some_defence = self.defence_under(&area).is_some();
        let some_brook = self.brook_under(&area).is_some();
        let steep_words = |pm: i64| -> String {
            format!(
                "too steep for {} (1 in {})",
                m.name,
                if pm > 0 { 1000 / pm } else { 0 }
            )
        };
        let mut plan = PaintPlan::default();
        let mut why: BTreeMap<String, usize> = BTreeMap::new();
        for c in cells {
            let now = self.ground_paint.cells.get(&c).copied().unwrap_or(0);
            let p = cell_mid(c);
            let sq = Footprint::square(
                BuildingId(u32::MAX),
                PosMm::new(c.0 * CELL_MM + 1, c.1 * CELL_MM + 1, 0),
                PosMm::new((c.0 + 1) * CELL_MM - 1, (c.1 + 1) * CELL_MM - 1, 0),
            );
            let refused = if mat == 0 {
                // Lifting paint is always allowed.
                None
            } else if let Some(f) = near_b.iter().find(|f| f.contains(p)) {
                Some(format!("under {}", self.buildings[f.building.index()].name))
            } else if let Some((.., l)) = near_s.iter().find(|(s, e, half, _)| {
                // The whole square, not just its middle (review): its
                // middle at least half a square's diagonal clear.
                crate::props::pt_seg(p, *s, *e) < *half + HALF_DIAG_MM
            }) {
                Some(format!("in the road ({l})"))
            } else if let Some(x) = some_brook.then(|| self.brook_under(&sq)).flatten() {
                Some(format!("in {x}"))
            } else if let Some(x) = some_field.then(|| self.field_under(&sq)).flatten() {
                Some(format!("in {x}"))
            } else if let Some(x) = some_defence.then(|| self.defence_under(&sq)).flatten() {
                Some(format!("on {x}"))
            } else if let Some(x) = some_rail.then(|| self.rail_under(&sq)).flatten() {
                Some(x)
            } else if let Some(x) = some_castle.then(|| self.castle_under(&sq)).flatten() {
                Some(x)
            } else {
                match m.max_slope_pm {
                    Some(lim) if self.shaped() => {
                        let (pm, _) = self.slope_at(p);
                        (pm > lim).then(|| steep_words(lim))
                    }
                    _ => None,
                }
            };
            match refused {
                Some(r) => {
                    *why.entry(r).or_default() += 1;
                    plan.left_cells.push(c);
                }
                None if now == mat => plan.same += 1,
                None => plan.paint.push(c),
            }
        }
        let mut left: Vec<(String, usize)> = why.into_iter().collect();
        left.sort_by(|x, y| y.1.cmp(&x.1).then(x.0.cmp(&y.0)));
        plan.left = left;
        Ok(plan)
    }

    /// `PaintGround`.
    pub(crate) fn cmd_paint_ground(
        &mut self,
        mat: u32,
        a: PosMm,
        b: PosMm,
        width_mm: i64,
        boxed: bool,
    ) -> Result<String, String> {
        let plan = self.preview_paint(mat, a, b, width_mm, boxed)?;
        let m = MATERIALS[mat as usize];
        if plan.paint.is_empty() {
            return Err(match plan.left_words() {
                Some(w) if plan.same == 0 => format!("nowhere there can take {}: {w}", m.name),
                _ => format!("it is {} there already", m.name),
            });
        }
        for c in &plan.paint {
            if mat == 0 {
                self.ground_paint.cells.remove(c);
            } else {
                self.ground_paint.cells.insert(*c, mat);
            }
        }
        let mut msg = if mat == 0 {
            format!("lifted {} m² back to natural ground", plan.paint.len())
        } else {
            format!("painted {} m² of {}", plan.paint.len(), m.name)
        };
        if plan.same > 0 {
            msg.push_str(&format!(" ({} m² was {} already)", plan.same, m.name));
        }
        if let Some(w) = plan.left_words() {
            msg.push_str("; ");
            msg.push_str(&w);
        }
        Ok(msg)
    }

    /// The material painted at `p` (None: natural ground).
    pub fn ground_paint_at(&self, p: PosMm) -> Option<&'static Material> {
        self.ground_paint
            .cells
            .get(&cell_of(p))
            .and_then(|m| MATERIALS.get(*m as usize))
    }

    /// Square metres painted with each material (1 and up).
    pub fn ground_paint_counts(&self) -> Vec<(&'static str, usize)> {
        let mut n = [0usize; MATERIALS.len()];
        for m in self.ground_paint.cells.values() {
            if let Some(x) = n.get_mut(*m as usize) {
                *x += 1;
            }
        }
        MATERIALS
            .iter()
            .zip(n)
            .skip(1)
            .filter(|(_, n)| *n > 0)
            .map(|(m, n)| (m.name, n))
            .collect()
    }

    /// The bill for a stroke, in Management: the squares that change, at
    /// the material's price (lifting: `LIFT_P_PER_M2`).
    pub(crate) fn paint_ground_quote(&self, c: &Command) -> Option<Quote> {
        let Command::PaintGround {
            mat,
            a,
            b,
            width_mm,
            boxed,
        } = c
        else {
            return None;
        };
        if self.works.mode != WorksMode::Management {
            return None;
        }
        let plan = self.preview_paint(*mat, *a, *b, *width_mm, *boxed).ok()?;
        let n = plan.paint.len() as i64;
        if n == 0 {
            return None;
        }
        let m = MATERIALS[*mat as usize];
        Some(Quote {
            what: if *mat == 0 {
                format!("{n} m² lifted")
            } else {
                format!("{n} m² of {} laid", m.name)
            },
            p: n * m.price_p,
            lights: None,
            crossings: vec![],
            payer: self.council_at(*a),
            grant: None,
        })
    }

    pub(crate) fn ground_paint_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        for (c, m) in &self.ground_paint.cells {
            if *m == 0 || *m as usize >= MATERIALS.len() {
                v.push(format!(
                    "square ({}, {}) painted with material {m}",
                    c.0, c.1
                ));
            }
        }
        v
    }
}

#[cfg(test)]
#[path = "ground_paint_tests.rs"]
pub(crate) mod tests;
