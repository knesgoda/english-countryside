//! Watching building works (GP-010, Section 84): each site drawn as the
//! sim works it out (ec_sim::site): scaffolding (standards, ledgers and
//! boards), an extension's walls rising inside it, the skip, pallet, mixer
//! and van, and the builders in hi-vis at their work.

use bevy::prelude::*;
use ec_sim::site::{Kit, Site};
use ec_sim::World as SimWorld;
use ec_sim_core::PosMm;

fn at(p: PosMm, y: f32) -> Vec3 {
    Vec3::new(p.x as f32 / 1000.0, y, -(p.y as f32) / 1000.0)
}

/// Scaffold poles stand about this far apart, m.
const BAY_M: f32 = 2.0;
/// Scaffold lifts (ledgers) every this many m.
const LIFT_M: f32 = 2.0;

pub const SCAFFOLD: Color = Color::srgb(0.62, 0.64, 0.66);
pub const SHELL: Color = Color::srgb(0.72, 0.45, 0.32);
pub const HI_VIS: Color = Color::srgb(1.0, 0.55, 0.05);

pub fn kit_colour(k: Kit) -> Color {
    match k {
        Kit::Skip => Color::srgb(0.95, 0.8, 0.1),
        Kit::Pallet => Color::srgb(0.6, 0.42, 0.25),
        Kit::Mixer => Color::srgb(0.85, 0.2, 0.15),
        Kit::Van => Color::srgb(0.92, 0.92, 0.95),
    }
}

/// A kit item's box: length, height, width, m.
pub fn kit_size(k: Kit) -> Vec3 {
    match k {
        Kit::Skip => Vec3::new(3.0, 1.2, 1.7),
        Kit::Pallet => Vec3::new(1.2, 1.0, 1.0),
        Kit::Mixer => Vec3::new(1.2, 1.3, 0.8),
        Kit::Van => Vec3::new(5.0, 2.2, 2.0),
    }
}

/// The scaffold's poles along one run, m apart no more than BAY_M.
pub fn poles(a: Vec3, b: Vec3) -> Vec<Vec3> {
    let n = ((b - a).length() / BAY_M).ceil().max(1.0) as usize;
    (0..=n).map(|i| a.lerp(b, i as f32 / n as f32)).collect()
}

fn draw_box(g: &mut Gizmos, centre: Vec3, size: Vec3, c: Color) {
    g.cube(
        Transform::from_translation(centre + Vec3::Y * size.y / 2.0).with_scale(size),
        c,
    );
}

pub fn draw_site(s: &Site, g: &mut Gizmos) {
    let h = s.scaffold_mm as f32 / 1000.0;
    for &(a, b) in &s.scaffold {
        let (a, b) = (at(a, 0.0), at(b, 0.0));
        for p in poles(a, b) {
            g.line(p, p + Vec3::Y * h, SCAFFOLD);
        }
        let mut y = LIFT_M.min(h);
        while y <= h + 0.01 {
            g.line(a + Vec3::Y * y, b + Vec3::Y * y, SCAFFOLD);
            y += LIFT_M;
        }
        // A brace across each run.
        g.line(a, b + Vec3::Y * h, SCAFFOLD);
    }
    if let Some((q, mm)) = s.shell {
        let top = mm as f32 / 1000.0;
        for i in 0..4 {
            let (a, b) = (at(q[i], 0.0), at(q[(i + 1) % 4], 0.0));
            g.line(a, b, SHELL);
            if top > 0.0 {
                g.line(a + Vec3::Y * top, b + Vec3::Y * top, SHELL);
                g.line(a, a + Vec3::Y * top, SHELL);
                // Courses of brick, every 0.5 m up.
                let mut y = 0.5;
                while y < top {
                    g.line(a + Vec3::Y * y, b + Vec3::Y * y, SHELL);
                    y += 0.5;
                }
            }
        }
    }
    for &(k, p) in &s.kit {
        draw_box(g, at(p, 0.0), kit_size(k), kit_colour(k));
    }
    for &p in &s.workers {
        let f = at(p, 0.0);
        g.line(f, f + Vec3::Y * 1.0, Color::srgb(0.2, 0.2, 0.3));
        g.line(f + Vec3::Y * 1.0, f + Vec3::Y * 1.55, HI_VIS);
        g.sphere(
            Isometry3d::from_translation(f + Vec3::Y * 1.72),
            0.14,
            Color::WHITE,
        );
    }
}

pub fn draw(w: &SimWorld, g: &mut Gizmos) {
    for s in w.sites() {
        draw_site(&s, g);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn poles_stand_no_more_than_a_bay_apart() {
        let p = poles(Vec3::ZERO, Vec3::new(7.0, 0.0, 0.0));
        assert_eq!(p.len(), 5);
        assert!(p.windows(2).all(|w| (w[1] - w[0]).length() <= BAY_M + 1e-4));
        assert_eq!(*p.last().unwrap(), Vec3::new(7.0, 0.0, 0.0));
    }

    #[test]
    fn site_line_says_stage_builders_and_kit() {
        let s = Site {
            building: ec_sim_core::ids::BuildingId(1),
            project: 0,
            stage: "rear extension, 3 of 8 days done".into(),
            progress_pm: 375,
            shell: None,
            scaffold: vec![],
            scaffold_mm: 0,
            kit: vec![(Kit::Skip, PosMm::new(0, 0, 0))],
            workers: vec![PosMm::new(0, 0, 0); 3],
            paused: false,
        };
        let l = crate::works_view::site_line(&s);
        assert!(l.contains("3 of 8 days done"), "{l}");
        assert!(l.contains("37% done"), "{l}");
        assert!(l.contains("3 builders"), "{l}");
        assert!(l.contains("skip"), "{l}");
    }
}
