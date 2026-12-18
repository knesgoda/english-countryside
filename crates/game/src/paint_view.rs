//! Painted ground in the view (Section 82, GP-008): one mesh of flat 1 m
//! squares coloured by material, made again when the paint changes, and the
//! paint tool's outline while a stroke or box is being drawn.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use ec_sim::ground_paint::{cell_mid, cell_of, PaintPlan, CELL_MM, MATERIALS};
use ec_sim::World as SimWorld;
use ec_sim_core::PosMm;

/// Just above the ground's top (-0.05 m) and under every other flat layer:
/// paths, roads, crops, puddles and water lie over it (review: it was drawn
/// over them).
pub const PAINT_Y: f32 = -0.0475;

fn flat(p: PosMm, y: f32) -> Vec3 {
    Vec3::new(p.x as f32 / 1000.0, y, -(p.y as f32) / 1000.0)
}

/// The colour of material `m`.
pub fn colour(m: usize) -> Color {
    let [r, g, b] = MATERIALS.get(m).map_or([200, 200, 200], |x| x.rgb);
    Color::srgb_u8(r, g, b)
}

/// The painted ground's mesh, coloured per square (None: nothing painted).
pub fn mesh(w: &SimWorld) -> Option<Mesh> {
    if w.ground_paint.cells.is_empty() {
        return None;
    }
    let n = w.ground_paint.cells.len();
    let mut pos: Vec<[f32; 3]> = Vec::with_capacity(n * 4);
    let mut col: Vec<[f32; 4]> = Vec::with_capacity(n * 4);
    let mut idx: Vec<u32> = Vec::with_capacity(n * 6);
    let h = CELL_MM as f32 / 2000.0;
    let (u, v) = (Vec3::new(h, 0.0, 0.0), Vec3::new(0.0, 0.0, h));
    for (c, m) in &w.ground_paint.cells {
        let mid = flat(cell_mid(*c), PAINT_Y);
        let k = colour(*m as usize).to_linear().to_f32_array();
        let n0 = pos.len() as u32;
        pos.extend([mid - u - v, mid - u + v, mid + u + v, mid + u - v].map(|p| p.to_array()));
        col.extend([k; 4]);
        idx.extend([n0, n0 + 1, n0 + 2, n0, n0 + 2, n0 + 3]);
    }
    let normals = vec![[0.0, 1.0, 0.0]; pos.len()];
    Some(
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, col)
        .with_inserted_indices(Indices::U32(idx)),
    )
}

/// What the mesh shows depends on: every painted square and its material.
pub fn sig(w: &SimWorld) -> i64 {
    let mut s: i64 = w.ground_paint.cells.len() as i64;
    for (c, m) in &w.ground_paint.cells {
        s = s
            .wrapping_mul(1_000_003)
            .wrapping_add(c.0.wrapping_mul(7_919) ^ c.1)
            .wrapping_add(*m as i64);
    }
    s
}

/// Modules on public buildings (Section 83): each annexe as a solid box
/// 3.5 m high, in the stand-in style (one mesh for all).
pub fn modules_mesh(w: &SimWorld) -> Option<Mesh> {
    if w.modules.list.is_empty() {
        return None;
    }
    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut nor: Vec<[f32; 3]> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    let mut quad = |q: [Vec3; 4], n: Vec3| {
        let n0 = pos.len() as u32;
        pos.extend(q.map(|p| p.to_array()));
        nor.extend([n.to_array(); 4]);
        idx.extend([n0, n0 + 1, n0 + 2, n0, n0 + 2, n0 + 3]);
        idx.extend([n0, n0 + 2, n0 + 1, n0, n0 + 3, n0 + 2]);
    };
    for (i, m) in w.modules.list.iter().enumerate() {
        // Every other module on a building a little lower, so a stack of
        // them reads as separate blocks.
        let nth = w.modules.list[..i]
            .iter()
            .filter(|x| x.building == m.building)
            .count();
        let up = Vec3::new(0.0, if nth % 2 == 0 { 3.5 } else { 3.0 }, 0.0);
        let c: Vec<Vec3> = m.corners.iter().map(|p| flat(*p, 0.0)).collect();
        quad([c[0] + up, c[1] + up, c[2] + up, c[3] + up], Vec3::Y);
        let mid = (c[0] + c[1] + c[2] + c[3]) / 4.0;
        for i in 0..4 {
            let (a, b) = (c[i], c[(i + 1) % 4]);
            let n = ((a + b) / 2.0 - mid).normalize_or_zero();
            quad([a, b, b + up, a + up], n);
        }
    }
    Some(
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, nor)
        .with_inserted_indices(Indices::U32(idx)),
    )
}

/// What the modules' mesh shows depends on: each one's corners.
pub fn modules_sig(w: &SimWorld) -> i64 {
    let mut s: i64 = w.modules.list.len() as i64;
    for m in &w.modules.list {
        for c in &m.corners {
            s = s
                .wrapping_mul(1_000_003)
                .wrapping_add(c.x ^ c.y.wrapping_mul(31));
        }
    }
    s
}

/// What a preview depends on: the material, the start, the cursor's
/// square, the width, box or band, and the world's journal (anything
/// built since).
pub type PreviewKey = (usize, PosMm, (i64, i64), i64, bool, usize);

/// The preview for the tool, made again only when its key changes (review:
/// it was made every frame).
pub fn preview<'a>(
    cache: &'a mut Option<(PreviewKey, Result<PaintPlan, String>)>,
    w: &SimWorld,
    mat: usize,
    a: PosMm,
    c: PosMm,
    width_mm: i64,
    boxed: bool,
) -> &'a Result<PaintPlan, String> {
    let key = (mat, a, cell_of(c), width_mm, boxed, w.journal.len());
    if cache.as_ref().is_none_or(|(k, _)| *k != key) {
        let plan = w.preview_paint(mat as u32, a, c, width_mm, boxed);
        *cache = Some((key, plan));
    }
    &cache.as_ref().expect("just made").1
}

/// The tool's outline from `a` to the cursor `c`: a box, or a band
/// `width_mm` wide; green, or red where it cannot be painted, with the
/// squares that would be left out marked red (up to 400 of them).
pub fn draw_tool(
    plan: &Result<PaintPlan, String>,
    a: PosMm,
    c: PosMm,
    width_mm: i64,
    boxed: bool,
    gizmos: &mut Gizmos,
) {
    let ok = plan.as_ref().is_ok_and(|p| !p.paint.is_empty());

    let line = if ok {
        Color::srgb(0.3, 0.9, 0.4)
    } else {
        Color::srgb(0.95, 0.3, 0.25)
    };
    let y = 0.15;
    if boxed {
        let (lo, hi) = (
            PosMm::new(a.x.min(c.x), a.y.min(c.y), 0),
            PosMm::new(a.x.max(c.x), a.y.max(c.y), 0),
        );
        let k = [lo, PosMm::new(hi.x, lo.y, 0), hi, PosMm::new(lo.x, hi.y, 0)];
        for i in 0..4 {
            gizmos.line(flat(k[i], y), flat(k[(i + 1) % 4], y), line);
        }
    } else {
        let r = width_mm as f32 / 2000.0;
        let (p, q) = (flat(a, y), flat(c, y));
        let d = (q - p).normalize_or_zero();
        let side = Vec3::new(-d.z, 0.0, d.x) * r;
        gizmos.line(p + side, q + side, line);
        gizmos.line(p - side, q - side, line);
        for e in [p, q] {
            gizmos.circle(
                Isometry3d::new(e, Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
                r,
                line,
            );
        }
    }
    if let Ok(p) = plan.as_ref() {
        let h = CELL_MM as f32 / 2000.0 * 0.8;
        for cell in p.left_cells.iter().take(400) {
            let m = flat(cell_mid(*cell), y);
            let red = Color::srgb(0.95, 0.3, 0.25);
            gizmos.line(m + Vec3::new(-h, 0.0, -h), m + Vec3::new(h, 0.0, h), red);
            gizmos.line(m + Vec3::new(-h, 0.0, h), m + Vec3::new(h, 0.0, -h), red);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paint_lies_under_paths_roads_and_water() {
        // Review: it was drawn over them.
        assert!(PAINT_Y > -0.05 + 0.002);
        for over in [
            crate::wet_view::PATH_Y,
            crate::wet_view::ROAD_Y,
            crate::field_view::FIELD_Y,
            crate::wet_view::PUDDLE_Y,
            crate::water_view::CHANNEL_Y,
            crate::water_view::MEADOW_Y,
            crate::water_view::STANDING_Y,
        ] {
            assert!(over - PAINT_Y >= 0.002, "{over} not over the paint");
        }
    }
}
