//! Ice and snow on the roads (SYS-13 part 5): each way coloured by its
//! surface, the parish gritting route, and the roads closed by snow.

use bevy::prelude::*;
use ec_sim::winter::Surface;
use ec_sim::World as SimWorld;
use ec_sim_core::ids::EdgeId;
use ec_sim_core::PosMm;

fn mmz(p: PosMm, lift: f32) -> Vec3 {
    Vec3::new(
        p.x as f32 / 1000.0,
        p.z as f32 / 1000.0 + lift,
        -(p.y as f32) / 1000.0,
    )
}

/// A way's colour with the weather on it.
pub fn tint(w: &SimWorld, e: EdgeId, base: Color) -> Color {
    if !w.winter.on {
        return base;
    }
    surface_colour(w.edge_surface(e), base)
}

/// Wet roads darker; ice pale blue; slush grey-brown; snow white.
pub fn surface_colour(s: Surface, base: Color) -> Color {
    match s {
        Surface::Dry => base,
        Surface::Wet => {
            let c = base.to_srgba();
            Color::srgb(c.red * 0.6, c.green * 0.62, c.blue * 0.7)
        }
        Surface::Ice => Color::srgb(0.62, 0.82, 0.98),
        Surface::Slush => Color::srgb(0.6, 0.57, 0.5),
        Surface::Snow => Color::srgb(0.9, 0.91, 0.94),
        Surface::Deep => Color::WHITE,
    }
}

/// The gritting route (an amber dashed centre line: bright while salt is
/// down) and the roads closed by snow (red bars across them).
pub fn draw(w: &SimWorld, gizmos: &mut Gizmos) {
    if !w.winter.on {
        return;
    }
    // Each road's own council's salt (Section 37: councils grit apart).
    let colour = |salted: bool| {
        if salted {
            Color::srgb(1.0, 0.68, 0.12)
        } else {
            Color::srgb(0.62, 0.46, 0.22)
        }
    };
    let closed = Color::srgb(0.9, 0.12, 0.1);
    for e in w.graph.edges.iter().filter(|e| !e.removed) {
        let route = w.edge_salted(e.id);
        let gritted = route.is_some();
        let salt = colour(route == Some(true));
        let shut = w.winter.closed.binary_search(&e.id).is_ok();
        if !gritted && !shut {
            continue;
        }
        let (a, b) = (
            mmz(w.graph.node(e.a).pos, 0.3),
            mmz(w.graph.node(e.b).pos, 0.3),
        );
        let len = a.distance(b);
        if len < 0.1 {
            continue;
        }
        let dir = (b - a) / len;
        if gritted {
            // 2 m dashes, 2 m apart.
            let mut s = 0.0;
            while s < len {
                gizmos.line(a + dir * s, a + dir * (s + 2.0).min(len), salt);
                s += 4.0;
            }
        }
        if shut {
            // A bar across the road every 10 m.
            let side = dir.cross(Vec3::Y) * 3.0;
            let mut s = 5.0f32.min(len / 2.0);
            while s < len {
                let p = a + dir * s + Vec3::Y * 0.1;
                gizmos.line(p - side, p + side, closed);
                s += 10.0;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_surface_has_its_own_colour() {
        let base = Color::srgb(0.25, 0.25, 0.27);
        let mut seen: Vec<[u8; 3]> = Vec::new();
        for s in Surface::ALL {
            let c = surface_colour(s, base).to_srgba();
            let k = [
                (c.red * 255.0) as u8,
                (c.green * 255.0) as u8,
                (c.blue * 255.0) as u8,
            ];
            assert!(!seen.contains(&k), "{s:?} looks like another surface");
            seen.push(k);
        }
        assert_eq!(surface_colour(Surface::Dry, base), base);
    }
}
