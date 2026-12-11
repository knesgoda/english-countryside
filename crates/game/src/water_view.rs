//! The brooks in the game view (SYS-13 part 2): the water in its channel,
//! the meadow when it floods, and the ways the water is over or has closed.
//! Placeholder look: flat ribbons on the flat ground, lines and posts.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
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
/// each bend so the joins have no gaps.
pub fn ribbon(points: &[PosMm], half: f32, y: f32) -> Mesh {
    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    for s in points.windows(2) {
        let (a, b) = (flat(s[0], y), flat(s[1], y));
        let side = (b - a).cross(Vec3::Y).normalize_or_zero() * half;
        let n = pos.len() as u32;
        pos.extend([a + side, a - side, b - side, b + side].map(|p| p.to_array()));
        idx.extend([n, n + 2, n + 1, n, n + 3, n + 2]);
    }
    // A fan round each inner point fills the outside of the bend.
    for p in points.iter().skip(1).take(points.len().saturating_sub(2)) {
        let c = flat(*p, y);
        let n = pos.len() as u32;
        pos.push(c.to_array());
        const K: u32 = 12;
        for k in 0..=K {
            let t = k as f32 / K as f32 * std::f32::consts::TAU;
            pos.push((c + Vec3::new(t.cos() * half, 0.0, t.sin() * half)).to_array());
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

/// Banks, water over the ways that cross the valley, and a post where the
/// water has closed a way (amber: closed to people on foot; red: to
/// vehicles too).
pub fn draw(w: &SimWorld, gizmos: &mut Gizmos) {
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
