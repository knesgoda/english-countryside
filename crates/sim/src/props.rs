//! Props: benches, bins, planters, signs, fences, lamps, bollards, picnic
//! tables, trees and hedges placed one at a time (register L1: GP-003
//! individual prop placement; Section 80).
//!
//! PRD: "Place, rotate, move and delete benches, bins, pots, signs, fences,
//! lights and furniture independently."
//!
//! A prop has a kind (its place in [`KINDS`]), a middle, and a facing (a
//! whole-number direction, like a building's, so any angle is kept exactly
//! and every machine turns it the same). It stands on its own small
//! footprint, `w` across and `d` deep. `PlaceProp` ("prop"), `MoveProp`
//! ("moveprop", to a new spot and facing) and `RemoveProp` ("unprop") are
//! builds like any other: undoable while paused, in the journal, and paid
//! for by the council in Management.
//!
//! Where a prop may stand: not in a building, a brook, a field, a flood
//! defence, on the railway or a castle's walls (as a building), not on
//! another prop (fences and hedges may meet end to end), not in a street's
//! carriageway (as designed, Section 79) and not across a footpath, lane or
//! yard (it would block the way). Buildings and roads keep off props in
//! turn: they say which prop is in the way ("would stand on Bench 3: move
//! or remove it first"). The bulldozer's area clearing can pick props.
//!
//! Saved in the chunk "props" (only once a prop has been placed). A removed
//! prop keeps its number (its slot is marked removed), so the journal and
//! the undo history name props by number safely.
//!
//! What props do: for now they are the village's street furniture, counted
//! and drawn. Lamps lighting the way at night, benches for walkers to rest
//! on and bins for litter come with the systems that use them.

use crate::geo::{EdgeKind, Footprint};
use crate::works::{Quote, WorksMode};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, PosMm, Tick};

/// A kind of prop.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PropKind {
    pub id: &'static str,
    pub name: &'static str,
    /// Across and deep, mm.
    pub w_mm: i64,
    pub d_mm: i64,
    /// Height for drawing, mm.
    pub h_mm: i64,
    /// Bought and put in, pence (2026 tuning values in UK supplier and
    /// council ranges).
    pub price_p: i64,
    /// Fences and hedges: may meet another of a run end to end.
    pub run: bool,
}

const fn k(
    id: &'static str,
    name: &'static str,
    w_mm: i64,
    d_mm: i64,
    h_mm: i64,
    price_p: i64,
    run: bool,
) -> PropKind {
    PropKind {
        id,
        name,
        w_mm,
        d_mm,
        h_mm,
        price_p,
        run,
    }
}

/// Every kind, append-only (saves name them by place).
pub const KINDS: [PropKind; 10] = [
    k("bench", "Bench", 1_800, 600, 800, 60_000, false),
    k("bin", "Litter bin", 600, 600, 1_000, 40_000, false),
    k("planter", "Planter", 1_200, 1_200, 700, 35_000, false),
    k("sign", "Fingerpost", 300, 300, 2_500, 120_000, false),
    k("fence", "Fence panel", 1_830, 100, 1_800, 12_000, true),
    k("lamp", "Street lamp", 400, 400, 6_000, 250_000, false),
    k("bollard", "Bollard", 250, 250, 1_000, 25_000, false),
    k("picnic", "Picnic table", 1_800, 1_500, 750, 70_000, false),
    k("tree", "Tree", 1_500, 1_500, 8_000, 150_000, false),
    k("hedge", "Hedge (2 m)", 2_000, 600, 1_500, 6_000, true),
];

/// Taking one away costs this share of its price, per cent.
pub const REMOVE_PER_CENT: i64 = 25;
/// Keep this far off a footpath, lane or yard's line (it would block the
/// way), mm.
pub const WAY_CLEAR_MM: i64 = 750;

/// A facing's parts are at most this (larger ones are refused).
pub const FACE_MAX: i64 = 1_000_000;
/// Fences and hedges of a run may overlap end to end by at most this, mm.
pub const POST_MM: i64 = 200;

/// The kind called `id` ("bench").
pub fn kind_named(id: &str) -> Option<u32> {
    KINDS.iter().position(|k| k.id == id).map(|i| i as u32)
}

/// A placed prop.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prop {
    pub kind: u32,
    pub at: PosMm,
    /// Which way its front faces (any whole-number direction).
    pub face_x: i64,
    pub face_y: i64,
    pub placed: Tick,
    pub removed: bool,
}
persist_struct!(Prop {
    kind,
    at,
    face_x,
    face_y,
    placed,
    removed
});

/// Every prop ever placed, by number.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Props {
    pub list: Vec<Prop>,
}
persist_struct!(Props { list });

pub(crate) fn wanted(w: &World) -> bool {
    !w.props.list.is_empty()
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.props);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Props, DecodeError> {
    let p: Props = Dec::new(s).get()?;
    if p.list.iter().any(|x| x.kind as usize >= KINDS.len()) {
        return Err(DecodeError("a prop of a kind not known".into()));
    }
    if p.list.iter().any(|x| x.face_x == 0 && x.face_y == 0) {
        return Err(DecodeError("a prop facing nowhere".into()));
    }
    Ok(p)
}

/// The footprint of a `kind` with its middle at `at` facing (fx, fy).
pub fn footprint(kind: u32, at: PosMm, fx: i64, fy: i64) -> Option<Footprint> {
    let k = KINDS.get(kind as usize)?;
    // Out of range (a damaged journal or save): no footprint, never an
    // overflow (review).
    let far = i64::MAX / 4;
    if fx.abs() > FACE_MAX || fy.abs() > FACE_MAX || at.x.abs() > far || at.y.abs() > far {
        return None;
    }
    let len =
        ec_sim_core::isqrt((fx as i128 * fx as i128 + fy as i128 * fy as i128) as u128) as i64;
    if len == 0 {
        return None;
    }
    // Front (depth) along the facing, across (width) to its left.
    let (dx, dy) = (fx * k.d_mm / 2 / len, fy * k.d_mm / 2 / len);
    let (wx, wy) = (-fy * k.w_mm / 2 / len, fx * k.w_mm / 2 / len);
    let c = |sx: i64, sy: i64| PosMm::new(at.x + sx * wx + sy * dx, at.y + sx * wy + sy * dy, 0);
    Some(Footprint::from_corners(
        BuildingId(u32::MAX),
        [c(-1, 1), c(1, 1), c(1, -1), c(-1, -1)],
    ))
}

/// Do a `kind` at `at` (footprint `f`) and an `other` at `oat` (footprint
/// `of`) get in each other's way? Fences and hedges of a run may meet end
/// to end, overlapping by a post: their middles nearly a whole panel apart
/// (review: not merely outside each other's footprint, which let two
/// panels lie along each other).
pub(crate) fn clash(
    kind: u32,
    at: PosMm,
    f: &Footprint,
    other: u32,
    oat: PosMm,
    of: &Footprint,
) -> bool {
    if !of.overlaps(f) {
        return false;
    }
    let (k, o) = (KINDS[kind as usize], KINDS[other as usize]);
    let apart = ec_sim_core::isqrt(
        ((oat.x - at.x) as i128 * (oat.x - at.x) as i128
            + (oat.y - at.y) as i128 * (oat.y - at.y) as i128) as u128,
    ) as i64;
    !(k.run && o.run && apart >= (k.w_mm + o.w_mm) / 2 - POST_MM)
}

/// Distance from `p` to the segment a-b, mm.
pub(crate) fn pt_seg(p: PosMm, a: PosMm, b: PosMm) -> i64 {
    let (dx, dy) = ((b.x - a.x) as i128, (b.y - a.y) as i128);
    let (px, py) = ((p.x - a.x) as i128, (p.y - a.y) as i128);
    let len2 = dx * dx + dy * dy;
    let (qx, qy) = if len2 == 0 {
        (0, 0)
    } else {
        let t = (px * dx + py * dy).clamp(0, len2);
        (dx * t / len2, dy * t / len2)
    };
    let (ex, ey) = (px - qx, py - qy);
    ec_sim_core::isqrt((ex * ex + ey * ey) as u128) as i64
}

/// Distance from a footprint to the segment a-b (0 if it crosses it).
pub(crate) fn fp_seg(f: &Footprint, a: PosMm, b: PosMm) -> i64 {
    if f.contains(a) || f.contains(b) || f.blocks_segment(a, b) {
        return 0;
    }
    let c = f.corners();
    let mut d = i64::MAX;
    for i in 0..4 {
        let (p, q) = (c[i], c[(i + 1) % 4]);
        d = d
            .min(pt_seg(p, a, b))
            .min(pt_seg(a, p, q))
            .min(pt_seg(b, p, q));
    }
    d
}

impl World {
    /// Prop `p`'s name ("Bench 3", numbered from 1).
    pub fn prop_name(&self, p: u32) -> String {
        match self.props.list.get(p as usize) {
            Some(x) => format!("{} {}", KINDS[x.kind as usize].name, p + 1),
            None => format!("prop {}", p + 1),
        }
    }

    /// Prop `p`'s footprint, if it stands.
    pub fn prop_footprint(&self, p: u32) -> Option<Footprint> {
        let x = self.props.list.get(p as usize).filter(|x| !x.removed)?;
        footprint(x.kind, x.at, x.face_x, x.face_y)
    }

    /// The props standing, with their footprints.
    pub fn props_standing(&self) -> Vec<(u32, &Prop, Footprint)> {
        self.props
            .list
            .iter()
            .enumerate()
            .filter(|(_, x)| !x.removed)
            .filter_map(|(i, x)| Some((i as u32, x, footprint(x.kind, x.at, x.face_x, x.face_y)?)))
            .collect()
    }

    /// A standing prop whose footprint overlaps `f` (more than touching).
    pub(crate) fn prop_under(&self, f: &Footprint) -> Option<String> {
        self.props_standing()
            .into_iter()
            .find(|(_, _, pf)| pf.overlaps(f))
            .map(|(i, _, _)| {
                format!(
                    "would stand on {}: move or remove it first",
                    self.prop_name(i)
                )
            })
    }

    /// A standing prop within `clear` mm of the line a-b (a flood wall,
    /// the railway), named.
    pub(crate) fn prop_near_line(&self, a: PosMm, b: PosMm, clear: i64) -> Option<String> {
        self.props_standing()
            .into_iter()
            .find(|(_, _, f)| fp_seg(f, a, b) < clear)
            .map(|(i, _, _)| {
                format!(
                    "would run through {}: move or remove it first",
                    self.prop_name(i)
                )
            })
    }

    /// A standing prop meeting the shape with corners `c` (a field).
    pub(crate) fn prop_in_shape(&self, c: &[PosMm]) -> Option<String> {
        self.props_standing()
            .into_iter()
            .find(|(_, _, f)| crate::farm::polys_meet(&f.corners(), c))
            .map(|(i, _, _)| {
                format!(
                    "{} stands there: move or remove it first",
                    self.prop_name(i)
                )
            })
    }

    /// The price of taking away props `ps` (Management), pence.
    pub fn props_removal_p(&self, ps: &[u32]) -> i64 {
        ps.iter()
            .filter_map(|p| self.props.list.get(*p as usize))
            .map(|x| KINDS[x.kind as usize].price_p * REMOVE_PER_CENT / 100)
            .sum()
    }

    /// A standing prop in the way of a new road's line a-b.
    pub(crate) fn prop_in_way(&self, a: PosMm, b: PosMm, kind: EdgeKind) -> Option<String> {
        let clear = match kind {
            EdgeKind::Street => crate::bodies::KERB_EDGE_MM,
            _ => WAY_CLEAR_MM,
        };
        self.props_standing()
            .into_iter()
            .find(|(_, _, f)| fp_seg(f, a, b) < clear)
            .map(|(i, _, _)| {
                format!(
                    "would run through {}: move or remove it first",
                    self.prop_name(i)
                )
            })
    }

    /// The prop nearest `p` within `within` mm (for clicking).
    pub fn prop_at(&self, p: PosMm, within: i64) -> Option<u32> {
        self.props_standing()
            .into_iter()
            .map(|(i, x, f)| {
                let d = if f.contains(p) {
                    0
                } else {
                    (x.at.x - p.x).abs().max((x.at.y - p.y).abs())
                };
                (d, i)
            })
            .filter(|(d, _)| *d <= within)
            .min()
            .map(|(_, i)| i)
    }

    /// Why a `kind` could not stand at `at` facing (fx, fy), leaving prop
    /// `skip` out (the one being moved). None: it can.
    pub fn prop_refusal(
        &self,
        kind: u32,
        at: PosMm,
        fx: i64,
        fy: i64,
        skip: Option<u32>,
    ) -> Option<String> {
        let Some(k) = KINDS.get(kind as usize) else {
            return Some("no such prop".into());
        };
        let half = crate::blank::MAP_HALF_X.max(crate::blank::MAP_HALF_Y) * 4;
        if at.x.abs() > half || at.y.abs() > half {
            return Some("that is off the map".into());
        }
        let Some(f) = footprint(kind, at, fx, fy) else {
            return Some(format!(
                "a prop must face some way (each part of its facing at most {FACE_MAX})"
            ));
        };
        let name = k.name.to_lowercase();
        for b in &self.graph.footprints {
            if !self.demolished(b.building) && b.overlaps(&f) {
                return Some(format!(
                    "a {name} cannot stand in {}",
                    self.buildings[b.building.index()].name
                ));
            }
        }
        for (i, x, pf) in self.props_standing() {
            if Some(i) == skip {
                continue;
            }
            if clash(kind, at, &f, x.kind, x.at, &pf) {
                return Some(format!("{} is in the way", self.prop_name(i)));
            }
        }
        for e in &self.graph.edges {
            if e.removed || e.kind == EdgeKind::Stair {
                continue;
            }
            let (p, q) = (self.graph.node(e.a).pos, self.graph.node(e.b).pos);
            if p.z != 0 || q.z != 0 {
                // A bridge's deck passes over it.
                continue;
            }
            let d = fp_seg(&f, p, q);
            match e.kind {
                EdgeKind::Street => {
                    let carriage = e
                        .road
                        .map(|r| self.road_section(r).carriageway_half())
                        .unwrap_or(crate::bodies::KERB_EDGE_MM);
                    if d < carriage {
                        return Some(format!("a {name} cannot stand in the road ({})", e.label));
                    }
                }
                _ => {
                    if d < WAY_CLEAR_MM {
                        return Some(format!(
                            "it would block the {} ({})",
                            e.kind.label(),
                            e.label
                        ));
                    }
                }
            }
        }
        [
            self.brook_under(&f)
                .map(|b| format!("a {name} cannot stand in {b}")),
            self.field_under(&f)
                .map(|x| format!("a {name} cannot stand in {x}")),
            self.defence_under(&f)
                .map(|x| format!("a {name} cannot stand on {x}")),
            self.rail_under(&f),
            self.castle_under(&f),
        ]
        .into_iter()
        .flatten()
        .next()
    }

    /// `PlaceProp`.
    pub(crate) fn cmd_place_prop(
        &mut self,
        kind: u32,
        at: PosMm,
        fx: i64,
        fy: i64,
    ) -> Result<String, String> {
        if let Some(why) = self.prop_refusal(kind, at, fx, fy, None) {
            return Err(why);
        }
        self.props.list.push(Prop {
            kind,
            at: PosMm::new(at.x, at.y, 0),
            face_x: fx,
            face_y: fy,
            placed: self.tick,
            removed: false,
        });
        Ok(format!(
            "placed {}",
            self.prop_name(self.props.list.len() as u32 - 1)
        ))
    }

    fn standing_prop(&self, p: u32) -> Result<&Prop, String> {
        match self.props.list.get(p as usize) {
            None => Err(format!("there is no prop {}", p + 1)),
            Some(x) if x.removed => Err(format!("{} has been taken away", self.prop_name(p))),
            Some(x) => Ok(x),
        }
    }

    /// `MoveProp`.
    pub(crate) fn cmd_move_prop(
        &mut self,
        p: u32,
        at: PosMm,
        fx: i64,
        fy: i64,
    ) -> Result<String, String> {
        let x = self.standing_prop(p)?.clone();
        if x.at == at && (x.face_x, x.face_y) == (fx, fy) {
            return Err(format!("{} is there already", self.prop_name(p)));
        }
        if let Some(why) = self.prop_refusal(x.kind, at, fx, fy, Some(p)) {
            return Err(why);
        }
        let y = &mut self.props.list[p as usize];
        y.at = PosMm::new(at.x, at.y, 0);
        y.face_x = fx;
        y.face_y = fy;
        Ok(format!("moved {}", self.prop_name(p)))
    }

    /// `RemoveProp`.
    pub(crate) fn cmd_remove_prop(&mut self, p: u32) -> Result<String, String> {
        self.standing_prop(p)?;
        self.props.list[p as usize].removed = true;
        Ok(format!("took away {}", self.prop_name(p)))
    }

    /// Props standing, by kind: (name, count), for the village panel.
    pub fn prop_counts(&self) -> Vec<(&'static str, u32)> {
        let mut n = [0u32; KINDS.len()];
        for (_, x, _) in self.props_standing() {
            n[x.kind as usize] += 1;
        }
        KINDS
            .iter()
            .zip(n)
            .filter(|(_, c)| *c > 0)
            .map(|(k, c)| (k.name, c))
            .collect()
    }

    pub(crate) fn props_quote(&self, c: &Command) -> Option<Quote> {
        if self.works.mode != WorksMode::Management {
            return None;
        }
        let (what, p, at) = match c {
            Command::PlaceProp {
                kind,
                at,
                face_x,
                face_y,
            } => {
                self.prop_refusal(*kind, *at, *face_x, *face_y, None)
                    .is_none()
                    .then_some(())?;
                let k = KINDS[*kind as usize];
                (format!("{} put in", k.name), k.price_p, *at)
            }
            Command::MoveProp {
                prop,
                at,
                face_x,
                face_y,
            } => {
                let x = self.standing_prop(*prop).ok()?;
                self.prop_refusal(x.kind, *at, *face_x, *face_y, Some(*prop))
                    .is_none()
                    .then_some(())?;
                (
                    format!("{} moved", self.prop_name(*prop)),
                    KINDS[x.kind as usize].price_p * REMOVE_PER_CENT / 100,
                    *at,
                )
            }
            Command::RemoveProp { prop } => {
                let x = self.standing_prop(*prop).ok()?;
                (
                    format!("{} taken away", self.prop_name(*prop)),
                    KINDS[x.kind as usize].price_p * REMOVE_PER_CENT / 100,
                    x.at,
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

    pub(crate) fn prop_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        for (i, x) in self.props.list.iter().enumerate() {
            if x.kind as usize >= KINDS.len() {
                v.push(format!("prop {} is of no known kind", i + 1));
            }
            if x.face_x == 0 && x.face_y == 0 {
                v.push(format!("prop {} faces nowhere", i + 1));
            }
        }
        v
    }
}

#[cfg(test)]
#[path = "props_tests.rs"]
mod tests;
