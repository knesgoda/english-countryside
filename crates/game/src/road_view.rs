//! Streets as designed (GP-002, Section 79): each street's cross-section
//! drawn on the ground (kerbs, cycle lanes, parking bays, verges with
//! their trees, pavements, a median, the centre line or double yellow
//! lines, the surface's colour), and the designer's keys on a street's
//! panel.

use bevy::prelude::*;
use ec_sim::geo::EdgeKind;
use ec_sim::road_design::{self, Band, Section};
use ec_sim::World as SimWorld;
use ec_sim_core::ids::RoadId;
use ec_sim_core::PosMm;

/// Lines are drawn this high above the ground, m.
const LIFT: f32 = 0.17;

fn at(p: PosMm, along: (f64, f64), off_mm: f64, s_mm: f64, lift: f32) -> Vec3 {
    // Left of the way is (-dy, dx).
    let x = p.x as f64 + along.0 * s_mm - along.1 * off_mm;
    let y = p.y as f64 + along.1 * s_mm + along.0 * off_mm;
    Vec3::new(
        (x / 1000.0) as f32,
        p.z as f32 / 1000.0 + lift,
        -(y / 1000.0) as f32,
    )
}

/// The carriageway's colour by surface.
pub fn surface_colour(surface: u32) -> Color {
    match surface {
        road_design::SETTS => Color::srgb(0.45, 0.42, 0.38),
        road_design::GRAVEL => Color::srgb(0.66, 0.6, 0.48),
        road_design::CONCRETE => Color::srgb(0.62, 0.62, 0.6),
        _ => Color::srgb(0.25, 0.25, 0.27),
    }
}

fn band_colour(b: Band) -> Color {
    match b {
        Band::Carriageway => Color::srgb(0.85, 0.85, 0.85),
        Band::Cycle => Color::srgb(0.2, 0.6, 0.3),
        Band::Parking => Color::srgb(0.95, 0.95, 0.95),
        Band::Verge => Color::srgb(0.3, 0.55, 0.2),
        Band::Pavement => Color::srgb(0.7, 0.68, 0.62),
    }
}

/// Every street's cross-section.
pub fn draw(w: &SimWorld, gizmos: &mut Gizmos) {
    // One pass over the network for every street (review: a scan per
    // street each frame stalls a large town).
    let all = w.road_pieces_all();
    for (road, pieces) in w.roads.iter().zip(all) {
        if road.removed || road.kind != EdgeKind::Street {
            continue;
        }
        draw_one(w.road_section(road.id), &pieces, gizmos);
    }
}

fn draw_one(s: Section, pieces: &[(PosMm, PosMm)], gizmos: &mut Gizmos) {
    for &(p, q) in pieces {
        let (dx, dy) = ((q.x - p.x) as f64, (q.y - p.y) as f64);
        let len = (dx * dx + dy * dy).sqrt();
        if len < 1.0 {
            continue;
        }
        let u = (dx / len, dy / len);
        let line = |g: &mut Gizmos, off: f64, c: Color| {
            g.line(at(p, u, off, 0.0, LIFT), at(p, u, off, len, LIFT), c);
        };
        for (side, sign) in [(true, 1.0), (false, -1.0)] {
            let mut inner = 0.0;
            for (band, edge) in s.bands(side) {
                let edge = edge as f64;
                line(gizmos, sign * edge, band_colour(band));
                match band {
                    Band::Parking => {
                        // A tick between bays.
                        let mut k = 0.0;
                        while k <= len {
                            gizmos.line(
                                at(p, u, sign * inner, k, LIFT),
                                at(p, u, sign * edge, k, LIFT),
                                band_colour(band),
                            );
                            k += road_design::BAY_MM as f64;
                        }
                    }
                    Band::Verge
                        if s.tree_m > 0 && edge - inner >= road_design::TREE_VERGE_MM as f64 =>
                    {
                        let step = s.tree_m as f64 * 1000.0;
                        let mut k = step / 2.0;
                        while k < len {
                            let mid = at(p, u, sign * (inner + edge) / 2.0, k, 0.0);
                            gizmos.line(mid, mid + Vec3::Y * 3.0, Color::srgb(0.4, 0.28, 0.15));
                            gizmos.sphere(
                                Isometry3d::from_translation(mid + Vec3::Y * 4.5),
                                1.6,
                                Color::srgb(0.2, 0.45, 0.15),
                            );
                            k += step;
                        }
                    }
                    _ => {}
                }
                inner = edge;
            }
        }
        if s.median_mm > 0 {
            let h = s.median_mm as f64 / 2.0;
            line(gizmos, h, Color::srgb(0.3, 0.55, 0.2));
            line(gizmos, -h, Color::srgb(0.3, 0.55, 0.2));
        }
        let surface = surface_colour(s.surface);
        line(gizmos, 0.0, surface);
        match s.marks {
            road_design::CENTRE_LINE if s.lanes > 1 && s.median_mm == 0 => {
                // Dashes: 4 m painted, 5 m gap.
                let mut k = 0.0;
                while k < len {
                    let e = (k + 4_000.0).min(len);
                    gizmos.line(
                        at(p, u, 0.0, k, LIFT + 0.01),
                        at(p, u, 0.0, e, LIFT + 0.01),
                        Color::WHITE,
                    );
                    k += 9_000.0;
                }
            }
            road_design::DOUBLE_YELLOW => {
                let half = s.carriageway_half() as f64;
                for sign in [1.0, -1.0] {
                    for d in [250.0, 450.0] {
                        line(gizmos, sign * (half - d), Color::srgb(0.95, 0.8, 0.1));
                    }
                }
            }
            _ => {}
        }
    }
}

/// The designer's line for the panel: the part chosen and what it is.
pub fn designer_line(w: &SimWorld, r: RoadId, part: usize) -> String {
    let s = w.road_section(r);
    let now = match part % road_design::PARTS.len() {
        0 => format!("{}", s.lanes),
        1 => format!("{:.2} m", s.lane_mm as f64 / 1000.0),
        2 => format!("{:.1} m", s.pave_l as f64 / 1000.0),
        3 => format!("{:.1} m", s.pave_r as f64 / 1000.0),
        4 => format!("{:.1} m", s.verge_l as f64 / 1000.0),
        5 => format!("{:.1} m", s.verge_r as f64 / 1000.0),
        6 => sides(s.cycle_l, s.cycle_r),
        7 => sides(s.park_l, s.park_r),
        8 => {
            if s.tree_m == 0 {
                "none".into()
            } else {
                format!("every {} m", s.tree_m)
            }
        }
        9 => format!("{:.0} m", s.median_mm as f64 / 1000.0),
        10 => road_design::SURFACES[s.surface as usize % 4].into(),
        _ => road_design::MARKINGS[s.marks as usize % 3].into(),
    };
    format!(
        "Design: {} is {now} (Tab: next part; PageUp/PageDown: change it)",
        road_design::PARTS[part % road_design::PARTS.len()]
    )
}

fn sides(l: bool, r: bool) -> String {
    match (l, r) {
        (false, false) => "none",
        (true, false) => "left",
        (false, true) => "right",
        (true, true) => "both sides",
    }
    .into()
}
