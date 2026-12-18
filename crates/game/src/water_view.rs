//! The brooks in the game view (SYS-13 part 2): the water in its channel,
//! the meadow when it floods, and the ways the water is over or has closed.
//! Placeholder look: flat ribbons on the flat ground, lines and posts.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use ec_sim::defences::{DefenceKind, BANK_SIDE, BANK_TOP_MM};
use ec_sim::geo::{WATER_WALK, WATER_WHEELS};
use ec_sim::water::{Brook, MEADOW_RISE, SIDE_MM, SIDE_RISE};
use ec_sim::World as SimWorld;
use ec_sim_core::PosMm;

/// The water's surface, just above the ground's top (-0.05 m).
pub const CHANNEL_Y: f32 = -0.02;
/// The flooded meadow, a little higher so it covers the channel's edges.
pub const MEADOW_Y: f32 = 0.0;

fn flat(p: PosMm, y: f32) -> Vec3 {
    Vec3::new(p.x as f32 / 1000.0, y, -(p.y as f32) / 1000.0)
}

/// A flat ribbon `half` m each side of the line through `points`, at
/// height `y`: one quad per stretch, with a round of extra triangles at
/// each bend so the joins have no gaps. Its texture coordinates run
/// across the water (u, 0 to 1) and along it (v, one per
/// `wet_view::FLOW_TILE_M` metres from the first point), for the
/// moving-water pattern.
pub fn ribbon(points: &[PosMm], half: f32, y: f32) -> Mesh {
    let tile = crate::wet_view::FLOW_TILE_M;
    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut uv: Vec<[f32; 2]> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    // Distance along the brook at each point, m.
    let mut along = vec![0.0f32];
    for s in points.windows(2) {
        let d = (flat(s[1], y) - flat(s[0], y)).length();
        along.push(along.last().copied().unwrap_or(0.0) + d);
    }
    for (i, s) in points.windows(2).enumerate() {
        let (a, b) = (flat(s[0], y), flat(s[1], y));
        let side = (b - a).cross(Vec3::Y).normalize_or_zero() * half;
        let n = pos.len() as u32;
        pos.extend([a + side, a - side, b - side, b + side].map(|p| p.to_array()));
        let (va, vb) = (along[i] / tile, along[i + 1] / tile);
        uv.extend([[0.0, va], [1.0, va], [1.0, vb], [0.0, vb]]);
        idx.extend([n, n + 2, n + 1, n, n + 3, n + 2]);
    }
    // A fan round each inner point fills the outside of the bend.
    for (i, p) in points
        .iter()
        .enumerate()
        .skip(1)
        .take(points.len().saturating_sub(2))
    {
        let c = flat(*p, y);
        let n = pos.len() as u32;
        pos.push(c.to_array());
        let v = along[i] / tile;
        uv.push([0.5, v]);
        // The pattern is laid flat over the bend along the way the water
        // turns (between the two stretches), so it meets both.
        let dir = ((c - flat(points[i - 1], y)).normalize_or_zero()
            + (flat(points[i + 1], y) - c).normalize_or_zero())
        .normalize_or_zero();
        let side = dir.cross(Vec3::Y);
        const K: u32 = 12;
        for k in 0..=K {
            let t = k as f32 / K as f32 * std::f32::consts::TAU;
            let o = Vec3::new(t.cos() * half, 0.0, t.sin() * half);
            pos.push((c + o).to_array());
            uv.push([
                0.5 - 0.5 * o.dot(side) / half.max(1e-3),
                v + o.dot(dir) / tile,
            ]);
        }
        for k in 0..K {
            idx.extend([n, n + 2 + k, n + 1 + k]);
        }
    }
    let normals = vec![[0.0, 1.0, 0.0]; pos.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_attribute(Mesh::ATTRIBUTE_UV_0, uv)
    .with_inserted_indices(Indices::U32(idx))
}

/// How far the water reaches from the middle of the brook now, mm: the
/// channel's half width within its banks, the meadow beyond them when it
/// floods (the same ground the sim uses, `Brook::ground_at`).
pub fn reach_mm(b: &Brook) -> i64 {
    let half = b.width_mm / 2;
    if b.depth_mm <= b.bank_mm {
        return half;
    }
    let meadow_top = b.bank_mm + b.meadow_mm * MEADOW_RISE / 1000;
    if b.depth_mm <= meadow_top {
        return half + (b.depth_mm - b.bank_mm) * 1000 / MEADOW_RISE;
    }
    let up = ((b.depth_mm - meadow_top) * 1000 / SIDE_RISE).min(SIDE_MM * 1000 / SIDE_RISE);
    half + b.meadow_mm + up
}

/// The water's colour by how full the channel is: clear and pale when low,
/// darker and browner (carrying mud) towards the top of the banks and over.
pub fn water_colour(b: &Brook) -> Color {
    let full = (b.depth_mm as f32 / b.bank_mm.max(1) as f32).clamp(0.0, 1.3) / 1.3;
    let low = Vec3::new(0.42, 0.58, 0.66);
    let high = Vec3::new(0.43, 0.40, 0.30);
    let c = low.lerp(high, full);
    Color::srgb(c.x, c.y, c.z)
}

/// A step of the colour (for changing the material only when it shows).
pub fn shade(b: &Brook) -> i64 {
    b.depth_mm * 20 / b.bank_mm.max(1)
}

/// A flood defence along `pts`, `h` m high: a wall as its top and foot
/// with posts every 2 m; a bank as its two crest lines and its two toes.
pub fn defence_lines(gizmos: &mut Gizmos, pts: &[PosMm], kind: DefenceKind, h: f32, colour: Color) {
    for s in pts.windows(2) {
        let (a, c) = (flat(s[0], 0.0), flat(s[1], 0.0));
        let side = (c - a).cross(Vec3::Y).normalize_or_zero();
        let up = Vec3::Y * h;
        match kind {
            DefenceKind::Wall => {
                for k in [-0.2f32, 0.2] {
                    gizmos.line(a + side * k + up, c + side * k + up, colour);
                }
                gizmos.line(a, c, colour.with_alpha(0.5));
                let n = ((c - a).length() / 2.0).ceil().max(1.0) as usize;
                for i in 0..=n {
                    let p = a.lerp(c, i as f32 / n as f32);
                    gizmos.line(p, p + up, colour);
                }
            }
            DefenceKind::Bank => {
                let top = BANK_TOP_MM as f32 / 2000.0;
                let toe = top + BANK_SIDE as f32 * h;
                for k in [-1.0f32, 1.0] {
                    gizmos.line(a + side * top * k + up, c + side * top * k + up, colour);
                    gizmos.line(
                        a + side * toe * k,
                        c + side * toe * k,
                        colour.with_alpha(0.6),
                    );
                    gizmos.line(
                        a + side * top * k + up,
                        a + side * toe * k,
                        colour.with_alpha(0.6),
                    );
                    gizmos.line(
                        c + side * top * k + up,
                        c + side * toe * k,
                        colour.with_alpha(0.6),
                    );
                }
            }
        }
    }
}

/// The meadow's flood water where it stands, square by square (2 m), when
/// a flood defence keeps it off some of the land; None with no defence
/// (the plain ribbon is drawn instead).
pub fn flood_cells(w: &SimWorld, bi: usize, y: f32) -> Option<Mesh> {
    w.defences.standing().next()?;
    let b = w.water.brooks.get(bi)?;
    let reach = reach_mm(b);
    const CELL: i64 = 2_000;
    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    for s in b.points.windows(2) {
        let (a, c) = (s[0], s[1]);
        let len = PosMm::new(a.x, a.y, 0).dist_mm(PosMm::new(c.x, c.y, 0));
        if len == 0 {
            continue;
        }
        let (ux, uy) = (
            (c.x - a.x) as f64 / len as f64,
            (c.y - a.y) as f64 / len as f64,
        );
        let (nx, ny) = (-uy, ux);
        let along = (len + CELL - 1) / CELL;
        let across = (reach + CELL - 1) / CELL;
        for i in 0..along {
            for j in -across..across {
                let (d, l) = ((i * CELL + CELL / 2) as f64, (j * CELL + CELL / 2) as f64);
                let p = PosMm::new(
                    a.x + (ux * d + nx * l) as i64,
                    a.y + (uy * d + ny * l) as i64,
                    0,
                );
                if w.water_from(bi, p) <= 0 {
                    continue;
                }
                let centre = flat(p, y);
                // Half a square along and across (1 m).
                let u = Vec3::new(ux as f32, 0.0, -(uy as f32));
                let n = Vec3::new(nx as f32, 0.0, -(ny as f32));
                let n0 = pos.len() as u32;
                // Wound as the ribbon is, so it faces up.
                pos.extend(
                    [
                        centre - u - n,
                        centre - u + n,
                        centre + u + n,
                        centre + u - n,
                    ]
                    .map(|p| p.to_array()),
                );
                idx.extend([n0, n0 + 2, n0 + 1, n0, n0 + 3, n0 + 2]);
            }
        }
    }
    let normals = vec![[0.0, 1.0, 0.0]; pos.len()];
    Some(
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_indices(Indices::U32(idx)),
    )
}

/// What the meadow's water shows depends on: how far it reaches (20 cm
/// steps), how many defences stand, and which of them hold the brook now.
pub fn meadow_sig(w: &SimWorld, bi: usize) -> i64 {
    let Some(b) = w.water.brooks.get(bi) else {
        return 0;
    };
    sig_fold(
        reach_mm(b) / 200,
        w.defences
            .standing()
            .map(|(i, d)| (i, d.reach(bi as u32).map(|r| b.depth_mm <= r.level_mm))),
    )
}

/// Folds the reach step and each standing defence (its index, and whether
/// it holds the brook where it reaches it) into one number. The fold wraps,
/// so any number of defences is fine, and both multipliers are odd so no
/// earlier part is ever shifted out: it only has to change when the picture
/// does.
fn sig_fold(reach_steps: i64, defences: impl Iterator<Item = (usize, Option<bool>)>) -> i64 {
    let mut sig = reach_steps;
    for (i, holds) in defences {
        sig = sig.wrapping_mul(31).wrapping_add(i as i64 + 1);
        if let Some(h) = holds {
            sig = sig.wrapping_mul(3).wrapping_add(h as i64);
        }
    }
    sig
}

/// The meadow's water: squares where it stands with a defence about,
/// else the plain ribbon out to its reach.
pub fn meadow_mesh(w: &SimWorld, bi: usize) -> Mesh {
    let b = &w.water.brooks[bi];
    flood_cells(w, bi, MEADOW_Y)
        .unwrap_or_else(|| ribbon(&b.points, reach_mm(b) as f32 / 1000.0, MEADOW_Y))
}

/// Standing water on shaped land (Section 77): rain in the hollows, and a
/// brook's water beyond the top of its valley. The land is still drawn
/// flat, so the water is drawn as flat squares (2 m) wherever it stands.
pub const STANDING_Y: f32 = 0.01;
const SQ: i64 = 2_000;

fn square(pos: &mut Vec<[f32; 3]>, idx: &mut Vec<u32>, p: PosMm) {
    let c = flat(p, STANDING_Y);
    let h = SQ as f32 / 2000.0;
    let (u, n) = (Vec3::new(h, 0.0, 0.0), Vec3::new(0.0, 0.0, h));
    let n0 = pos.len() as u32;
    pos.extend([c - u - n, c - u + n, c + u + n, c + u - n].map(|p| p.to_array()));
    idx.extend([n0, n0 + 1, n0 + 2, n0, n0 + 2, n0 + 3]);
}

/// The standing water's mesh (None: none stands).
pub fn standing_mesh(w: &SimWorld) -> Option<Mesh> {
    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    let g = &w.terrain.grid;
    let cell = ec_sim::terrain::CELL_MM;
    for (i, h) in w.lie.hollows.iter().enumerate() {
        if w.lie.level[i].is_none() {
            continue;
        }
        let mut y = h.lo.y - cell;
        while y <= h.hi.y + cell {
            let mut x = h.lo.x - cell;
            while x <= h.hi.x + cell {
                let p = PosMm::new(x + SQ / 2, y + SQ / 2, 0);
                if w.pond_at(p) > 0 {
                    square(&mut pos, &mut idx, p);
                }
                x += SQ;
            }
            y += SQ;
        }
    }
    if !w.lie.brim.is_empty() && g.nx > 1 && g.ny > 1 {
        for iy in 0..g.ny - 1 {
            for ix in 0..g.nx - 1 {
                let corners = [
                    g.idx(ix, iy),
                    g.idx(ix + 1, iy),
                    g.idx(ix, iy + 1),
                    g.idx(ix + 1, iy + 1),
                ];
                if corners.iter().all(|c| w.lie.brim[*c] == 0) {
                    continue;
                }
                let o = g.pos(ix, iy);
                for k in 0..(cell / SQ) * (cell / SQ) {
                    let p = PosMm::new(
                        o.x + (k % (cell / SQ)) * SQ + SQ / 2,
                        o.y + (k / (cell / SQ)) * SQ + SQ / 2,
                        0,
                    );
                    if w.water_at(p) > 0 {
                        square(&mut pos, &mut idx, p);
                    }
                }
            }
        }
    }
    if pos.is_empty() {
        return None;
    }
    let normals = vec![[0.0, 1.0, 0.0]; pos.len()];
    Some(
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_indices(Indices::U32(idx)),
    )
}

/// What the standing water shows depends on: each hollow's level (5 cm
/// steps) and each brook over its valley top (its depth in 5 cm steps).
pub fn standing_sig(w: &SimWorld) -> i64 {
    let mut sig: i64 = w.lie.hollows.len() as i64;
    for l in &w.lie.level {
        sig = sig
            .wrapping_mul(31)
            .wrapping_add(l.map_or(-1, |l| l.div_euclid(50)));
    }
    for &b in &w.lie.brim_brooks {
        sig = sig
            .wrapping_mul(37)
            .wrapping_add(w.water.brooks[b as usize].depth_mm / 50 + 7);
    }
    sig
}

/// Banks, water over the ways that cross the valley, and a post where the
/// water has closed a way (amber: closed to people on foot; red: to
/// vehicles too).
pub fn draw(w: &SimWorld, gizmos: &mut Gizmos) {
    // Flood defences: grey walls and green banks; red while the brook is
    // over them.
    for (i, d) in w.defences.standing() {
        let over = w
            .defences
            .over
            .iter()
            .any(|o| o.defence == i as u32 && o.to.is_none());
        let colour = if over {
            Color::srgb(0.9, 0.2, 0.15)
        } else if d.kind == DefenceKind::Wall {
            Color::srgb(0.72, 0.70, 0.66)
        } else {
            Color::srgb(0.35, 0.55, 0.25)
        };
        defence_lines(
            gizmos,
            &d.points,
            d.kind,
            d.crest_mm as f32 / 1000.0,
            colour,
        );
    }
    let bank = Color::srgb(0.25, 0.33, 0.18);
    for b in &w.water.brooks {
        let half = b.width_mm as f32 / 2000.0 + 0.3;
        for s in b.points.windows(2) {
            let (a, c) = (flat(s[0], 0.02), flat(s[1], 0.02));
            let side = (c - a).cross(Vec3::Y).normalize_or_zero() * half;
            gizmos.line(a + side, c + side, bank);
            gizmos.line(a - side, c - side, bank);
        }
    }
    // Water over a way: only where it stands on it (sampled every metre;
    // a raised deck is clear unless the water reaches it), and a post at
    // the deepest place when the water has closed it.
    let water = Color::srgb(0.35, 0.55, 0.85);
    let mut seen = Vec::new();
    for x in &w.water_ways {
        if seen.contains(&x.edge) || w.water_over(x.edge) == 0 {
            continue;
        }
        seen.push(x.edge);
        let e = w.graph.edge(x.edge);
        let (a, c) = (w.graph.node(e.a).pos, w.graph.node(e.b).pos);
        let (fa, fc) = (flat(a, 0.25), flat(c, 0.25));
        let side = (fc - fa).cross(Vec3::Y).normalize_or_zero();
        let n = (e.length_mm / 1000).max(1);
        let mut deepest: Option<(i64, PosMm)> = None;
        let mut run: Option<f32> = None;
        for i in 0..=n {
            let t = i as f32 / n as f32;
            let p = PosMm::new(a.x + (c.x - a.x) * i / n, a.y + (c.y - a.y) * i / n, 0);
            let deck = a.z + (c.z - a.z) * i / n;
            let over = w.water_at(p) - deck.max(0);
            if over > 0 && deepest.is_none_or(|(d, _)| over > d) {
                deepest = Some((over, p));
            }
            match (over > 0, run) {
                (true, None) => run = Some(t),
                (false, Some(t0)) | (true, Some(t0)) if over <= 0 || i == n => {
                    let (p0, p1) = (fa.lerp(fc, t0), fa.lerp(fc, t));
                    for k in [-1.5f32, -0.75, 0.0, 0.75, 1.5] {
                        gizmos.line(p0 + side * k, p1 + side * k, water);
                    }
                    run = None;
                }
                _ => {}
            }
        }
        let Some(&(_, bits)) = w.water.closed.iter().find(|(c, _)| *c == x.edge) else {
            continue;
        };
        let colour = if bits & WATER_WHEELS != 0 {
            Color::srgb(0.9, 0.12, 0.1)
        } else if bits & WATER_WALK != 0 {
            Color::srgb(1.0, 0.7, 0.1)
        } else {
            continue;
        };
        let mid = deepest.map(|(_, p)| p).unwrap_or(a);
        let foot = flat(mid, 0.0);
        let top = flat(mid, 3.0);
        gizmos.line(foot, top, colour);
        gizmos.sphere(Isometry3d::from_translation(top), 0.9, colour);
    }
}

#[cfg(test)]
mod tests {
    use super::{ribbon, sig_fold};
    use bevy::mesh::{Mesh, VertexAttributeValues};
    use ec_sim_core::PosMm;

    #[test]
    fn the_ribbon_runs_its_pattern_along_the_brook() {
        let m = |x: i64, y: i64| PosMm::new(x * 1000, y * 1000, 0);
        let mesh = ribbon(&[m(0, 0), m(6, 0), m(12, 3)], 1.25, 0.0);
        let Some(VertexAttributeValues::Float32x2(uv)) = mesh.attribute(Mesh::ATTRIBUTE_UV_0)
        else {
            panic!("the ribbon has texture coordinates");
        };
        assert_eq!(uv.len(), mesh.count_vertices());
        // The first stretch: across 0..1, along 0 to 6 m (two repeats of 3 m).
        assert_eq!(uv[0], [0.0, 0.0]);
        assert_eq!(uv[1], [1.0, 0.0]);
        assert!((uv[2][1] - 2.0).abs() < 1e-5 && uv[2][0] == 1.0);
        // The second starts where the first ended.
        assert!((uv[4][1] - 2.0).abs() < 1e-5);
        // The bend's middle is mid-stream at the bend.
        assert_eq!(uv[8], [0.5, 2.0]);
        // Every point of the bend lies within the water's width.
        for c in &uv[8..] {
            assert!((-0.01..=1.01).contains(&c[0]), "{c:?}");
        }
    }

    #[test]
    fn many_defences_fold_without_overflow() {
        // Twelve standing defences, every one reaching the brook: the
        // plain fold passes i64::MAX at about the tenth.
        let parts = (0..12).map(|i| (i, Some(i % 3 == 0)));
        let a = sig_fold(40, parts.clone());
        assert_eq!(a, sig_fold(40, parts.clone()));
        // Which defences hold still tells the states apart.
        let other = (0..12).map(|i| (i, Some(i % 3 != 0)));
        assert_ne!(a, sig_fold(40, other));
        // So does the water's reach.
        assert_ne!(a, sig_fold(41, parts));
    }
}
