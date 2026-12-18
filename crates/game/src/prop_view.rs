//! Props drawn (GP-003, Section 80): each as a simple stand-in shape at its
//! size and facing (a box for benches, bins, planters, tables, fences and
//! hedges; a post for fingerposts, lamps and bollards; a trunk and crown
//! for trees), the one being placed as a ghost, and the inspected one
//! outlined. Its panel text.

use bevy::prelude::*;
use ec_sim::props::{footprint, KINDS, REMOVE_PER_CENT};
use ec_sim::World as SimWorld;
use ec_sim_core::PosMm;

/// Degrees clockwise from north to a whole-number facing.
pub fn face_of(deg: i32) -> (i64, i64) {
    let r = (deg.rem_euclid(360) as f64).to_radians();
    let (fx, fy) = (
        (r.sin() * 1000.0).round() as i64,
        (r.cos() * 1000.0).round() as i64,
    );
    if fx == 0 && fy == 0 {
        (0, 1)
    } else {
        (fx, fy)
    }
}

/// A facing to degrees clockwise from north, to the nearest degree.
pub fn deg_of(fx: i64, fy: i64) -> i32 {
    ((fx as f64).atan2(fy as f64).to_degrees().round() as i32).rem_euclid(360)
}

fn v3(p: PosMm, up: f32) -> Vec3 {
    Vec3::new(p.x as f32 / 1000.0, up, -(p.y as f32) / 1000.0)
}

fn colour(id: &str) -> Color {
    match id {
        "bench" | "picnic" => Color::srgb(0.55, 0.38, 0.2),
        "bin" => Color::srgb(0.15, 0.3, 0.2),
        "planter" => Color::srgb(0.6, 0.45, 0.35),
        "sign" => Color::srgb(0.95, 0.95, 0.9),
        "fence" => Color::srgb(0.5, 0.36, 0.22),
        "lamp" => Color::srgb(0.2, 0.2, 0.22),
        "bollard" => Color::srgb(0.25, 0.25, 0.25),
        "tree" | "hedge" => Color::srgb(0.2, 0.45, 0.15),
        _ => Color::WHITE,
    }
}

fn draw_one(kind: usize, at: PosMm, fx: i64, fy: i64, c: Color, gizmos: &mut Gizmos) {
    let Some(f) = footprint(kind as u32, at, fx, fy) else {
        return;
    };
    let k = KINDS[kind];
    let h = k.h_mm as f32 / 1000.0;
    let corners = f.corners();
    match k.id {
        "tree" => {
            let base = v3(at, 0.0);
            gizmos.line(base, base + Vec3::Y * h * 0.5, Color::srgb(0.4, 0.28, 0.15));
            gizmos.sphere(
                Isometry3d::from_translation(base + Vec3::Y * h * 0.7),
                2.2,
                c,
            );
        }
        "sign" | "lamp" | "bollard" => {
            let base = v3(at, 0.0);
            gizmos.line(base, base + Vec3::Y * h, c);
            if k.id == "lamp" {
                gizmos.sphere(
                    Isometry3d::from_translation(base + Vec3::Y * h),
                    0.3,
                    Color::srgb(1.0, 0.9, 0.6),
                );
            }
            if k.id == "sign" {
                let arm = v3(
                    PosMm::new(at.x + fx * 600 / 1000, at.y + fy * 600 / 1000, 0),
                    h * 0.85,
                );
                gizmos.line(base + Vec3::Y * h * 0.85, arm, c);
            }
        }
        _ => {
            // A box: its outline at the ground and at its height.
            for i in 0..4 {
                let (a, b) = (corners[i], corners[(i + 1) % 4]);
                gizmos.line(v3(a, 0.05), v3(b, 0.05), c);
                gizmos.line(v3(a, h), v3(b, h), c);
                gizmos.line(v3(a, 0.05), v3(a, h), c);
            }
        }
    }
}

/// Every standing prop, the ghost of the one being placed (kind, where,
/// facing degrees) and the inspected one outlined.
pub fn draw(
    w: &SimWorld,
    ghost: Option<(usize, PosMm, i32)>,
    inspected: Option<u32>,
    gizmos: &mut Gizmos,
) {
    for (i, x, f) in w.props_standing() {
        let k = KINDS[x.kind as usize];
        draw_one(
            x.kind as usize,
            x.at,
            x.face_x,
            x.face_y,
            colour(k.id),
            gizmos,
        );
        if inspected == Some(i) {
            let c = f.corners();
            for j in 0..4 {
                gizmos.line(
                    v3(c[j], 0.3),
                    v3(c[(j + 1) % 4], 0.3),
                    Color::srgb(1.0, 0.85, 0.1),
                );
            }
        }
    }
    // Hedgehog gaps: a dark arch at the foot of the panel, both sides.
    for g in w.hog_barriers().gaps {
        let (ax, ay) = (g.across.0 as f32 / 1500.0, g.across.1 as f32 / 1500.0);
        for side in [1.0f32, -1.0] {
            let c = v3(g.at, 0.0) + Vec3::new(ax, 0.0, -ay) * 0.06 * side;
            let x = Vec3::new(-ay, 0.0, -ax).normalize_or_zero() * 0.13 * 0.5;
            let up = Vec3::Y * 0.13;
            let dark = Color::srgb(0.08, 0.06, 0.04);
            gizmos.line(c - x, c - x + up, dark);
            gizmos.line(c + x, c + x + up, dark);
            gizmos.line(c - x + up, c + x + up, dark);
        }
        // A marker post so it can be seen from above.
        gizmos.circle(
            Isometry3d::new(
                v3(g.at, 0.05),
                Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
            ),
            0.6,
            Color::srgb(0.55, 0.85, 0.35),
        );
    }
    if let Some((k, at, deg)) = ghost {
        let (fx, fy) = face_of(deg);
        let ok = w.prop_refusal(k as u32, at, fx, fy, None).is_none();
        let c = if ok {
            Color::srgba(0.3, 0.9, 0.3, 0.8)
        } else {
            Color::srgba(0.95, 0.2, 0.2, 0.8)
        };
        draw_one(k, at, fx, fy, c, gizmos);
    }
}

/// A line being drawn: each spot as a ghost, green where it may stand and
/// red where it will be left out (the preview the line is built from).
pub fn draw_line(
    w: &SimWorld,
    k: usize,
    a: PosMm,
    b: PosMm,
    bend: Option<PosMm>,
    spacing: i64,
    gizmos: &mut Gizmos,
) {
    let Ok(spots) = w.preview_prop_line(k as u32, a, b, bend, spacing) else {
        gizmos.line(v3(a, 0.3), v3(b, 0.3), Color::srgb(0.95, 0.2, 0.2));
        return;
    };
    for s in spots {
        let c = if s.refused.is_none() {
            Color::srgba(0.3, 0.9, 0.3, 0.8)
        } else {
            Color::srgba(0.95, 0.2, 0.2, 0.8)
        };
        draw_one(k, s.at, s.face.0, s.face.1, c, gizmos);
    }
}

/// A prop's panel.
pub fn prop_text(w: &SimWorld, p: u32) -> String {
    let Some(x) = w.props.list.get(p as usize).filter(|x| !x.removed) else {
        return "That prop is not there now.\n".into();
    };
    let k = KINDS[x.kind as usize];
    format!(
        "{} ({})\n{:.1} by {:.1} m, {:.1} m high; at ({:.1}, {:.1}), facing {} degrees\nPlaced {}\nPrice {} (taking it away or moving it: {}%)\nAlt+arrows move 50 cm (Shift: 10 cm), [ ] turn 15 degrees,\nCtrl+Backspace take it away\nClick elsewhere to inspect something else\n",
        w.prop_name(p),
        k.id,
        k.w_mm as f64 / 1000.0,
        k.d_mm as f64 / 1000.0,
        k.h_mm as f64 / 1000.0,
        x.at.x as f64 / 1000.0,
        x.at.y as f64 / 1000.0,
        deg_of(x.face_x, x.face_y),
        ec_sim_core::time::fmt_clock(x.placed),
        ec_sim::economy::money(k.price_p),
        REMOVE_PER_CENT
    ) + &w
        .hog_lines(p)
        .into_iter()
        .map(|l| l + "\n")
        .collect::<String>()
}
