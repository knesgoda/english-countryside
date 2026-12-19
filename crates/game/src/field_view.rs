//! The farm's fields in the game view (SYS-12): each field a flat patch
//! coloured by its crop (bare stubble, brown sown earth, green wheat
//! darkening as it grows, yellowing as the grain fills, gold when ripe),
//! a hedge round it with its gate, and the squares standing water killed.
//! Placeholder look: flat colour on the flat ground, lines and posts.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use ec_sim::farm::{cells_of, Field, Stage, Task, CELL_MM, CREW_MAX, FLOWER_CD, RIPE_CD};
use ec_sim::World as SimWorld;
use ec_sim_core::ids::ResidentId;
use ec_sim_core::PosMm;

/// The crop's surface: just above the ground's top (-0.05 m), below the
/// brook's channel and its flooded meadow.
pub const FIELD_Y: f32 = -0.035;

fn flat(p: PosMm, y: f32) -> Vec3 {
    Vec3::new(p.x as f32 / 1000.0, y, -(p.y as f32) / 1000.0)
}

/// Twice the signed area of a triangle (positive when anticlockwise).
fn cross(a: PosMm, b: PosMm, c: PosMm) -> i128 {
    (b.x - a.x) as i128 * (c.y - a.y) as i128 - (b.y - a.y) as i128 * (c.x - a.x) as i128
}

/// Triangles covering a simple polygon (ear clipping; fields have 3 to 12
/// corners and may be any shape whose sides do not cross).
pub fn triangulate(c: &[PosMm]) -> Vec<[usize; 3]> {
    let n = c.len();
    if n < 3 {
        return Vec::new();
    }
    let twice_area: i128 = (0..n)
        .map(|i| cross(PosMm::default(), c[i], c[(i + 1) % n]))
        .sum();
    let ccw = twice_area > 0;
    let mut idx: Vec<usize> = (0..n).collect();
    if !ccw {
        idx.reverse();
    }
    let mut out = Vec::new();
    let mut guard = 0;
    while idx.len() > 3 && guard < 200 {
        guard += 1;
        let m = idx.len();
        let mut cut = None;
        for k in 0..m {
            let (i0, i1, i2) = (idx[(k + m - 1) % m], idx[k], idx[(k + 1) % m]);
            let (a, b, p) = (c[i0], c[i1], c[i2]);
            if cross(a, b, p) <= 0 {
                continue; // a reflex corner is no ear
            }
            let blocked = idx.iter().any(|&j| {
                j != i0
                    && j != i1
                    && j != i2
                    && cross(a, b, c[j]) >= 0
                    && cross(b, p, c[j]) >= 0
                    && cross(p, a, c[j]) >= 0
            });
            if !blocked {
                cut = Some(k);
                out.push([i0, i1, i2]);
                break;
            }
        }
        match cut {
            Some(k) => {
                idx.remove(k);
            }
            None => break,
        }
    }
    if idx.len() == 3 {
        out.push([idx[0], idx[1], idx[2]]);
    }
    out
}

/// A flat mesh of the field's shape at `y`.
pub fn field_mesh(c: &[PosMm], y: f32) -> Mesh {
    let pos: Vec<[f32; 3]> = c.iter().map(|p| flat(*p, y).to_array()).collect();
    let mut idx: Vec<u32> = Vec::new();
    for t in triangulate(c) {
        // Anticlockwise in the sim (x east, y north) is anticlockwise seen
        // from above in Bevy (x east, -z north): it faces up as it is.
        idx.extend(t.map(|i| i as u32));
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

fn mix(a: Vec3, b: Vec3, t: f32) -> Vec3 {
    a + (b - a) * t.clamp(0.0, 1.0)
}

/// The crop's colour now, and a small number that changes only when the
/// colour does visibly (so the material is touched only then).
pub fn crop_colour(f: &Field) -> (Color, u32) {
    let stubble = Vec3::new(0.74, 0.68, 0.50);
    let earth = Vec3::new(0.40, 0.31, 0.21);
    let young = Vec3::new(0.50, 0.62, 0.33);
    let green = Vec3::new(0.24, 0.47, 0.17);
    let turning = Vec3::new(0.58, 0.60, 0.25);
    let ripe = Vec3::new(0.86, 0.73, 0.36);
    let flower = (FLOWER_CD * ec_sim::farm::CD) as f32;
    let ripe_at = (RIPE_CD * ec_sim::farm::CD) as f32;
    let (c, step) = match f.stage {
        // (While it is sown or cut, the worked squares lie over it in
        // `worked_colour`.)
        Stage::Stubble => (stubble, 0),
        Stage::Sown => (earth, 200),
        Stage::Growing => {
            let t = f.dev as f32 / flower;
            (mix(young, green, t), 300 + (t * 8.0) as u32)
        }
        Stage::Flowering => {
            let t = (f.dev as f32 - flower) / (ripe_at - flower);
            (mix(green, turning, t), 400 + (t * 8.0) as u32)
        }
        Stage::Ripe => (ripe, 600),
    };
    (Color::srgb(c.x, c.y, c.z), step)
}

/// The colour of the squares worked so far: drilled earth while sowing,
/// stubble while cutting.
pub fn worked_colour(f: &Field) -> Color {
    if f.stage == Stage::Ripe {
        Color::srgb(0.74, 0.68, 0.50)
    } else {
        Color::srgb(0.40, 0.31, 0.21)
    }
}

/// Hedges round every field, its gate, and the squares the water killed
/// (dark) or is standing on now (blue).
pub fn draw(w: &SimWorld, gizmos: &mut Gizmos) {
    let hedge = Color::srgb(0.16, 0.33, 0.14);
    for (fi, f) in w.farm.fields.iter().enumerate() {
        // Gone with its farmyard (Section 101): hedges grubbed out.
        if !w.field_live(fi) {
            continue;
        }
        let n = f.corners.len();
        for i in 0..n {
            let (a, b) = (flat(f.corners[i], 0.6), flat(f.corners[(i + 1) % n], 0.6));
            gizmos.line(a, b, hedge);
            gizmos.line(a - Vec3::Y * 0.4, b - Vec3::Y * 0.4, hedge);
        }
        // The gate: two posts.
        let g = flat(w.graph.node(w.place(f.place).node).pos, 0.0);
        for dx in [-1.5_f32, 1.5] {
            let p = g + Vec3::new(dx, 0.0, 0.0);
            gizmos.line(p, p + Vec3::Y * 1.2, Color::srgb(0.85, 0.85, 0.80));
        }
        if f.dead.is_empty() && f.under.is_empty() {
            continue;
        }
        let cells = cells_of(&f.corners);
        let half = CELL_MM as f32 / 2000.0 * 0.9;
        let square = |gizmos: &mut Gizmos, i: u32, colour: Color| {
            if let Some(p) = cells.get(i as usize) {
                let c = flat(*p, 0.1);
                let k = [
                    c + Vec3::new(-half, 0.0, -half),
                    c + Vec3::new(half, 0.0, -half),
                    c + Vec3::new(half, 0.0, half),
                    c + Vec3::new(-half, 0.0, half),
                ];
                for j in 0..4 {
                    gizmos.line(k[j], k[(j + 1) % 4], colour);
                }
                gizmos.line(k[0], k[2], colour);
            }
        };
        for &i in &f.dead {
            square(gizmos, i, Color::srgb(0.25, 0.18, 0.10));
        }
        for &(i, _) in &f.under {
            square(gizmos, i, Color::srgb(0.30, 0.55, 0.85));
        }
    }
}

/// The field's 10 m squares in the order the work goes over them: row by
/// row from the south, back and forth as a drill or combine goes. The
/// path is split into [`CREW_MAX`] shares, one for each of the crew.
pub fn work_path(f: &Field) -> Vec<PosMm> {
    let mut cells = cells_of(&f.corners);
    cells.sort_by_key(|p| (p.y, p.x));
    let mut rows: Vec<Vec<PosMm>> = Vec::new();
    for p in cells {
        match rows.last_mut() {
            Some(r) if r[0].y == p.y => r.push(p),
            _ => rows.push(vec![p]),
        }
    }
    rows.into_iter()
        .enumerate()
        .flat_map(|(i, mut r)| {
            if i % 2 == 1 {
                r.reverse();
            }
            r
        })
        .collect()
}

/// How far the work under way has got (0 to 1), if any is under way.
pub fn work_done(f: &Field) -> Option<f64> {
    let target = match f.stage {
        Stage::Stubble => f.area_m2,
        Stage::Ripe => f.target_m2(Task::Harvest),
        _ => return None,
    };
    (f.done_m2 > 0).then(|| (f.done_m2 as f64 / target.max(1) as f64).clamp(0.0, 1.0))
}

/// The squares already sown (or cut) in the work under way: the start of
/// each share of the path, as far as the work has got.
pub fn worked(f: &Field) -> Vec<PosMm> {
    let Some(done) = work_done(f) else {
        return Vec::new();
    };
    let path = work_path(f);
    let share = path.len() as f64 / CREW_MAX as f64;
    (0..CREW_MAX)
        .flat_map(|k| {
            let a = (k as f64 * share) as usize;
            let b = ((k as f64 + done) * share) as usize;
            path[a..b.min(path.len())].to_vec()
        })
        .collect()
}

/// Where a hand at work in a field stands (view only: the sim has them
/// in the field, not where in it): at the head of their share of the work.
pub fn worker_pos(w: &SimWorld, rid: ResidentId) -> Option<PosMm> {
    let c = w.farm.crew.iter().find(|c| c.resident == rid)?;
    c.since?;
    let f = w.farm.fields.get(c.field as usize)?;
    let path = work_path(f);
    if path.is_empty() {
        return None;
    }
    let k = w
        .farm
        .crew
        .iter()
        .filter(|x| x.field == c.field && x.since.is_some())
        .position(|x| x.resident == rid)
        .unwrap_or(0)
        .min(CREW_MAX - 1);
    let share = path.len() as f64 / CREW_MAX as f64;
    let i = ((k as f64 + work_done(f).unwrap_or(0.0)) * share) as usize;
    path.get(i.min(path.len() - 1)).copied()
}

/// Flat 10 m squares at these centres, at `y`.
pub fn squares_mesh(centres: &[PosMm], y: f32) -> Mesh {
    let h = CELL_MM as f32 / 2000.0;
    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    for p in centres {
        let c = flat(*p, y);
        let n = pos.len() as u32;
        // South-west, south-east, north-east, north-west: anticlockwise.
        pos.extend(
            [
                c + Vec3::new(-h, 0.0, h),
                c + Vec3::new(h, 0.0, h),
                c + Vec3::new(h, 0.0, -h),
                c + Vec3::new(-h, 0.0, -h),
            ]
            .map(|v| v.to_array()),
        );
        idx.extend([n, n + 1, n + 2, n, n + 2, n + 3]);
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

/// A field's name nobody has used yet, from the names English fields
/// often carry.
pub fn next_name(w: &SimWorld) -> String {
    const NAMES: [&str; 16] = [
        "Home Close",
        "Long Acre",
        "Top Field",
        "Church Field",
        "Ten Acres",
        "Mill Field",
        "Barley Close",
        "Great Field",
        "Lower Piece",
        "Upper Piece",
        "Broad Leys",
        "Hill Ground",
        "Stony Field",
        "Pond Close",
        "Far Field",
        "Six Acres",
    ];
    let used = |n: &str| w.farm.fields.iter().any(|f| f.name == n);
    NAMES
        .iter()
        .find(|n| !used(n))
        .map(|n| n.to_string())
        .unwrap_or_else(|| {
            (1..)
                .map(|i| format!("Field {i}"))
                .find(|n| !used(n))
                .unwrap_or_default()
        })
}

/// The farmyard nearest a field drawn at these corners, if any.
pub fn nearest_farm(w: &SimWorld, c: &[PosMm]) -> Option<ec_sim_core::ids::PlaceId> {
    let n = c.len().max(1) as i64;
    let mid = PosMm::new(
        c.iter().map(|p| p.x).sum::<i64>() / n,
        c.iter().map(|p| p.y).sum::<i64>() / n,
        0,
    );
    w.places
        .iter()
        .filter(|p| p.kind == ec_sim::model::PlaceKind::Farm)
        .min_by_key(|p| (w.graph.node(p.node).pos.dist_mm(mid), p.id))
        .map(|p| p.id)
}

/// The field panel: its crop now, what it is waiting for, its notes and
/// harvests.
pub fn field_text(w: &SimWorld, i: usize) -> String {
    let Some(f) = w.farm.fields.get(i) else {
        return "FIELD\n(gone)\n".into();
    };
    let mut s = format!(
        "FIELD: {}\nWorked from {}\n{}\n",
        f.name,
        w.place(f.farm).name,
        w.field_line(i)
    );
    let crew: Vec<String> = w
        .farm
        .crew
        .iter()
        .filter(|c| c.field as usize == i)
        .map(|c| {
            format!(
                "{} ({})",
                w.resident(c.resident).name,
                if c.since.is_some() {
                    "at work in it"
                } else {
                    "walking out"
                }
            )
        })
        .collect();
    if !crew.is_empty() {
        s.push_str(&format!("Out here: {}\n", crew.join(", ")));
    }
    let notes: Vec<_> = w
        .farm
        .notes
        .iter()
        .filter(|n| n.field as usize == i)
        .collect();
    if !notes.is_empty() {
        s.push_str("Its year:\n");
        for n in notes.iter().rev().take(8).rev() {
            s.push_str(&format!(" {}  {}\n", w.when(n.t), n.text));
        }
    }
    for h in w
        .farm
        .harvests
        .iter()
        .filter(|h| h.field as usize == i)
        .rev()
        .take(3)
    {
        s.push_str(&format!(
            "Harvest {}: {:.1} t ({}), sold for {}\n",
            w.when(h.done_at),
            h.kg as f64 / 1000.0,
            ec_sim::farm::fmt_t_ha(h.kg, h.area_m2 - h.lost_m2),
            w.money_at(h.pence, h.done_at)
        ));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(x: i64, y: i64) -> PosMm {
        PosMm::new(x * 1000, y * 1000, 0)
    }

    fn covered(c: &[PosMm]) -> i128 {
        triangulate(c)
            .iter()
            .map(|t| cross(c[t[0]], c[t[1]], c[t[2]]).abs())
            .sum()
    }

    #[test]
    fn triangles_cover_the_field_either_way_round() {
        let l = [
            m(0, 0),
            m(100, 0),
            m(100, 40),
            m(40, 40),
            m(40, 100),
            m(0, 100),
        ];
        let want = 2 * (100 * 40 + 40 * 60) as i128 * 1_000_000;
        assert_eq!(triangulate(&l).len(), 4);
        assert_eq!(covered(&l), want);
        let mut back = l;
        back.reverse();
        assert_eq!(covered(&back), want);
    }
}
