//! Zoning a street's frontage in the game (SYS-03, SYS-04, Section 51):
//! every plot's outline, the plots a frontage would get before it is
//! zoned, the zone panel, and houses that stand on footprints that are not
//! rectangles (a crescent's houses widen towards their gardens).
//! Placeholder look: lines on the ground and plain blocks.

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use ec_placeholder_view::P3;
use ec_sim::zoning::{spec, Layout, ZoneKind};
use ec_sim::World as SimWorld;
use ec_sim_core::ids::BuildingId;
use ec_sim_core::PosMm;

/// Plot lines sit just above the ground and the fields.
const LINE_Y: f32 = 0.06;

fn flat(p: PosMm, y: f32) -> Vec3 {
    Vec3::new(p.x as f32 / 1000.0, y, -(p.y as f32) / 1000.0)
}

/// The zoning tool's kinds, in the order Shift+Z goes through them.
pub fn kind(i: usize) -> ZoneKind {
    ZoneKind::ALL[i % ZoneKind::ALL.len()]
}

/// Words for the zoning tool in the panel and its message.
pub fn tool_words(i: usize) -> String {
    let sp = spec(kind(i));
    format!(
        "Zoning {}: plots {:.1} m wide{}, house {:.0} m deep, garden to {:.0} m",
        sp.name,
        sp.width_mm as f64 / 1000.0,
        if sp.pairs { " (in pairs)" } else { "" },
        sp.house_mm as f64 / 1000.0,
        sp.plot_mm as f64 / 1000.0
    )
}

/// The zone and plot at `c`, if it is on one still zoned.
pub fn plot_at(w: &SimWorld, c: PosMm) -> Option<(u32, u32)> {
    for (zi, z) in w.zoning.zones.iter().enumerate() {
        for (pi, p) in z.plots.iter().enumerate() {
            if !p.removed && ec_sim::farm::inside(&p.corners, c) {
                return Some((zi as u32, pi as u32));
            }
        }
    }
    None
}

/// The zone panel: the plot looked at, its zone, and the keys.
pub fn zone_text(w: &SimWorld, zone: u32, plot: u32, naming: Option<&str>) -> String {
    let (zi, pi) = (zone as usize, plot as usize);
    let Some(z) = w.zoning.zones.get(zi) else {
        return "That zone is gone\n".into();
    };
    let sp = spec(z.kind);
    let street = &w.roads[z.road.index()].name;
    let side = if z.left { "odd" } else { "even" };
    let mut s = format!("ZONE: {} along {street} ({side} numbers)\n", sp.name);
    if !w.zone_street_open(zi) {
        s.push_str(&format!(
            "{street} is gone: nothing more is built here (Shift+Backspace unzones)\n"
        ));
    }
    match z.plots.get(pi) {
        // Its number may be another plot's now.
        Some(p) if p.removed => s.push_str("This plot was unzoned\n"),
        Some(p) => {
            let addr = w.address(zi, pi);
            let state = match p.building {
                Some(b) => format!("{} stands here", w.buildings[b.index()].name),
                None => "free".into(),
            };
            let q = p.quad();
            let (front, back) = (q[0].dist_mm(q[1]), q[3].dist_mm(q[2]));
            s.push_str(&format!(
                "Plot {addr}: {state}\n  {:.2} m along the street, {:.2} m at the back\n",
                front as f64 / 1000.0,
                back as f64 / 1000.0
            ));
        }
        None => {}
    }
    let live: Vec<_> = z.plots.iter().filter(|p| !p.removed).collect();
    let built = live.iter().filter(|p| p.building.is_some()).count();
    s.push_str(&format!(
        "{} plots: {built} built, {} free\n",
        live.len(),
        live.len() - built
    ));
    if sp.raise_mm > 0 {
        s.push_str(&format!(
            "Houses built with the ground floor {:.1} m up\n",
            sp.raise_mm as f64 / 1000.0
        ));
    }
    s.push_str(&format!(
        "Builds a plot a day while homes are wanted: {}{}\n",
        if z.auto { "on" } else { "off" },
        if z.auto && built < live.len() {
            if w.homes_wanted(zi) {
                " (homes wanted now)"
            } else {
                " (enough empty homes for now)"
            }
        } else {
            ""
        }
    ));
    match naming {
        Some(text) => s.push_str(&format!(
            "Street name: {text}_\n(type, Enter keeps it, Esc lets it go)\n"
        )),
        None => s.push_str(
            "Enter build this plot   Shift+Enter every free plot\nTab build as wanted on/off   F2 name the street\nShift+Backspace unzone its free plots\n",
        ),
    }
    s
}

/// The building panel's lines on its plot: its address and its floor.
pub fn building_lines(w: &SimWorld, b: BuildingId) -> String {
    let mut s = String::new();
    if let Some(a) = w.building_address(b) {
        s.push_str(&format!("Address: {a}\n"));
    }
    let raise = w.floor_raise(b);
    if raise > 0 {
        s.push_str(&format!(
            "Ground floor {:.2} m above the ground\n",
            raise as f64 / 1000.0
        ));
    }
    // Where it stands on the land (shaped maps only, Section 73).
    for line in w.building_ground_lines(b) {
        s.push_str(&line);
        s.push('\n');
    }
    if w.building_address(b).is_some() || raise > 0 {
        s.push_str("PageUp/PageDown raise or lower the floor 15 cm (before anyone moves in)\n");
    }
    s
}

/// Every plot's outline (free plots bright, built ones faint, the zone
/// looked at brighter), the frontage being zoned and where it starts.
pub fn draw(
    w: &SimWorld,
    gizmos: &mut Gizmos,
    looked_at: Option<usize>,
    preview: Option<&Layout>,
    start: Option<PosMm>,
) {
    for (zi, z) in w.zoning.zones.iter().enumerate() {
        let lit = looked_at == Some(zi);
        for p in z.plots.iter().filter(|p| !p.removed) {
            let c = match (p.building.is_some(), lit) {
                (false, true) => Color::srgb(1.0, 0.85, 0.35),
                (false, false) => Color::srgb(0.85, 0.75, 0.45),
                (true, true) => Color::srgba(1.0, 0.85, 0.35, 0.7),
                (true, false) => Color::srgba(0.55, 0.5, 0.4, 0.5),
            };
            outline(gizmos, &p.quad(), LINE_Y, c);
            if p.building.is_none() {
                outline(gizmos, &p.house_quad(), LINE_Y, c.with_alpha(0.5));
            }
        }
    }
    if let Some(lay) = preview {
        let c = Color::srgb(1.0, 1.0, 0.3);
        for (plot, house) in &lay.plots {
            outline(gizmos, plot, LINE_Y + 0.02, c);
            outline(gizmos, house, LINE_Y + 0.02, c.with_alpha(0.6));
        }
    }
    if let Some(a) = start {
        gizmos.sphere(
            Isometry3d::from_translation(flat(a, 0.5)),
            0.8,
            Color::srgb(1.0, 1.0, 0.3),
        );
    }
}

fn outline(gizmos: &mut Gizmos, q: &[PosMm; 4], y: f32, c: Color) {
    for i in 0..4 {
        gizmos.line(flat(q[i], y), flat(q[(i + 1) % 4], y), c);
    }
}

/// The four corners make a rectangle (to a centimetre), so a turned box
/// draws them.
pub fn is_rect(c: &[P3; 4]) -> bool {
    let d = |a: P3, b: P3| ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt();
    (d(c[0], c[1]) - d(c[3], c[2])).abs() < 0.01
        && (d(c[0], c[3]) - d(c[1], c[2])).abs() < 0.01
        && (d(c[0], c[2]) - d(c[1], c[3])).abs() < 0.01
}

/// A block standing on four corners (any convex four-sided footprint),
/// `h` m high from the ground, in the world's own place (no transform).
pub fn prism(c: &[P3; 4], h: f32) -> Mesh {
    // Anticlockwise seen from above, so the roof faces up and the walls out.
    let area2: f32 = (0..4)
        .map(|i| {
            let (p, q) = (c[i], c[(i + 1) % 4]);
            p.x * q.y - q.x * p.y
        })
        .sum();
    let mut ring: Vec<P3> = c.to_vec();
    if area2 < 0.0 {
        ring.reverse();
    }
    let at = |p: P3, y: f32| [p.x, y, -p.y];
    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut normals: Vec<[f32; 3]> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    // The walls, each its own four corners so they shade flat.
    for i in 0..4 {
        let (p, q) = (ring[i], ring[(i + 1) % 4]);
        let (dx, dy) = (q.x - p.x, q.y - p.y);
        let len = (dx * dx + dy * dy).sqrt().max(1e-6);
        // Outward in the sim's plan (x east, y north), then Bevy's.
        let n = [dy / len, 0.0, dx / len];
        let base = pos.len() as u32;
        pos.extend([at(p, 0.0), at(q, 0.0), at(q, h), at(p, h)]);
        normals.extend([n; 4]);
        idx.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    // The roof.
    let base = pos.len() as u32;
    for p in &ring {
        pos.push(at(*p, h));
        normals.push([0.0, 1.0, 0.0]);
    }
    idx.extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_indices(Indices::U32(idx))
}
