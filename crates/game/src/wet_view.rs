//! Rain you can see (Section 60, G4): road surfaces that darken and turn
//! glossy as the village's paving takes up water (`World::paving_wet_pm`),
//! puddles in the dips of the streets, the brooks' water moving downstream
//! at the speed the simulation gives (`Brook::channel_speed_mm_s`), and
//! rings where rain lands on water. Everything here only reads the
//! simulation; puddle places and rings are decoration from fixed hashes,
//! so the same village always shows its puddles in the same places.

use bevy::asset::RenderAssetUsages;
use bevy::image::{ImageAddressMode, ImageSampler, ImageSamplerDescriptor};
use bevy::math::Affine2;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
use ec_placeholder_view::{EdgeLook, EdgeVisual, P3};
use ec_sim::surface::{PAVING_STORE_UM, WET_UM};
use ec_sim::weather::Sky;
use ec_sim::World as SimWorld;

/// The road surfaces sit just above the ground's top (-0.05 m), under the
/// brooks' water (-0.02 m) so a ford shows its water over the road.
pub const ROAD_Y: f32 = -0.04;
/// Gravel paths sit a little lower, so where a path meets a street the
/// street lies over it (Section 62: at the same height they flickered
/// through each other).
pub const PATH_Y: f32 = -0.045;

/// How high a surface is drawn.
pub fn paving_y(p: Paving) -> f32 {
    match p {
        Paving::Tarmac => ROAD_Y,
        Paving::Gravel => PATH_Y,
    }
}
/// Puddles lie on the road.
pub const PUDDLE_Y: f32 = -0.03;
/// One repeat of the moving-water pattern covers this many metres of brook.
pub const FLOW_TILE_M: f32 = 3.0;
/// Rings are drawn only while the camera is this close (beyond, a ring a
/// few centimetres across cannot be seen).
pub const RING_DIST_M: f32 = 260.0;

/// What a way is surfaced with in the view.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Paving {
    /// Streets, service lanes and yards: tarmac.
    Tarmac,
    /// Footpaths: rolled gravel.
    Gravel,
}

impl Paving {
    pub const ALL: [Paving; 2] = [Paving::Tarmac, Paving::Gravel];
}

/// The surface and half width (m) a way is drawn with; None for ways
/// drawn only as lines (stairs, temporary and closed ways).
pub fn paving_of(look: EdgeLook) -> Option<(Paving, f32)> {
    match look {
        EdgeLook::Street => Some((Paving::Tarmac, ec_sim::bodies::KERB_EDGE_MM as f32 / 1000.0)),
        EdgeLook::ServiceLane => Some((Paving::Tarmac, 0.6)),
        EdgeLook::Yard => Some((Paving::Tarmac, 1.5)),
        EdgeLook::Footpath => Some((Paving::Gravel, 0.75)),
        EdgeLook::Temporary | EdgeLook::Stair | EdgeLook::Closed | EdgeLook::Removed => None,
    }
}

fn v3(p: P3, y: f32) -> Vec3 {
    // Bridges keep their height; ground-level ways sit at `y`.
    Vec3::new(p.x, p.z.max(0.0) + y, -p.y)
}

/// A signature of the ways drawn with `paving`: a new mesh only when it
/// changes (a way built, moved, closed or taken away).
pub fn network_sig(edges: &[EdgeVisual], paving: Paving) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut mix = |x: u64| {
        h ^= x;
        h = h.wrapping_mul(0x0100_0000_01b3);
    };
    for e in edges {
        if paving_of(e.look).map(|x| x.0) != Some(paving) {
            continue;
        }
        mix(e.id.0 as u64);
        mix(e.look as u64);
        for p in [e.a, e.b] {
            for c in [p.x, p.y, p.z] {
                mix((c * 100.0).round() as i64 as u64);
            }
        }
    }
    h
}

/// The surface of every way drawn with `paving`: a quad along each way and
/// a disc at each end (filling bends and junctions), once per place.
pub fn road_mesh(edges: &[EdgeVisual], paving: Paving) -> Mesh {
    let mut pos: Vec<[f32; 3]> = Vec::new();
    let mut idx: Vec<u32> = Vec::new();
    let mut ends: std::collections::HashSet<(i64, i64, i64, i64)> = Default::default();
    for e in edges {
        let Some((p, half)) = paving_of(e.look) else {
            continue;
        };
        if p != paving {
            continue;
        }
        let y = paving_y(p);
        let (a, b) = (v3(e.a, y), v3(e.b, y));
        let side = (b - a).cross(Vec3::Y).normalize_or_zero() * half;
        let n = pos.len() as u32;
        pos.extend([a + side, a - side, b - side, b + side].map(|p| p.to_array()));
        idx.extend([n, n + 2, n + 1, n, n + 3, n + 2]);
        for c in [a, b] {
            let key = (
                (c.x * 100.0).round() as i64,
                (c.y * 100.0).round() as i64,
                (c.z * 100.0).round() as i64,
                (half * 100.0).round() as i64,
            );
            if !ends.insert(key) {
                continue;
            }
            disc(&mut pos, &mut idx, c, half, half, Vec3::X);
        }
    }
    flat_mesh(pos, idx)
}

/// A flat ellipse (radii `rx` along `along`, `rz` across) as a fan.
fn disc(pos: &mut Vec<[f32; 3]>, idx: &mut Vec<u32>, c: Vec3, rx: f32, rz: f32, along: Vec3) {
    const K: u32 = 12;
    let across = along.cross(Vec3::Y).normalize_or_zero();
    let n = pos.len() as u32;
    pos.push(c.to_array());
    for k in 0..=K {
        let t = k as f32 / K as f32 * std::f32::consts::TAU;
        pos.push((c + along * (t.cos() * rx) + across * (t.sin() * rz)).to_array());
    }
    for k in 0..K {
        idx.extend([n, n + 2 + k, n + 1 + k]);
    }
}

fn flat_mesh(pos: Vec<[f32; 3]>, idx: Vec<u32>) -> Mesh {
    let normals = vec![[0.0, 1.0, 0.0]; pos.len()];
    Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    )
    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, pos)
    .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, normals)
    .with_inserted_indices(Indices::U32(idx))
}

fn mix3(a: (f32, f32, f32), b: (f32, f32, f32), t: f32) -> Color {
    let t = t.clamp(0.0, 1.0);
    Color::srgb(
        a.0 + (b.0 - a.0) * t,
        a.1 + (b.1 - a.1) * t,
        a.2 + (b.2 - a.2) * t,
    )
}

/// How wet the roads look, 0 to 1000: the village's paving, or for a
/// cosmetic sky preview a look to match it (rain wets the roads at once).
pub fn shown_wet_pm(w: &SimWorld, preview: Option<Sky>) -> i64 {
    match preview {
        Some(Sky::Drizzle | Sky::Rain | Sky::HeavyRain) => 1000,
        Some(Sky::Snow) => 600,
        Some(_) => 0,
        None => w.paving_wet_pm(),
    }
}

/// How full the puddles look, 0 to 1000: as wet as the roads, but none
/// while snow lies or falls (or in the snow preview).
pub fn shown_puddle_pm(w: &SimWorld, preview: Option<Sky>) -> i64 {
    let snow = match preview {
        Some(p) => p == Sky::Snow,
        None => w.weather.snow_um > 0 || w.weather_now().is_some_and(|n| n.sky == Sky::Snow),
    };
    if snow {
        0
    } else {
        shown_wet_pm(w, preview)
    }
}

/// A step of the wet look, so the material changes only when it shows.
pub fn wet_step(wet_pm: i64) -> i64 {
    wet_pm.clamp(0, 1000) / 50
}

/// A surface's colour and roughness at `wet_pm`: wet tarmac is much darker
/// and glossy; wet gravel darkens but stays rough.
pub fn surface_look(paving: Paving, wet_pm: i64) -> (Color, f32) {
    // The look comes in over the first part of the dips filling: a damp
    // road already darkens, a wet one is nearly as dark as it gets.
    let t = (wet_pm.clamp(0, 1000) as f32 / 1000.0).sqrt();
    match paving {
        Paving::Tarmac => (
            mix3((0.36, 0.36, 0.37), (0.15, 0.15, 0.17), t),
            0.92 - 0.72 * t,
        ),
        Paving::Gravel => (
            mix3((0.62, 0.57, 0.47), (0.40, 0.36, 0.29), t),
            0.95 - 0.4 * t,
        ),
    }
}

/// A repeatable number in 0..1 for `i`, salt `k` (as for the rain).
fn h(i: u32, k: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65_535.0
}

/// A dip in a street or yard where a puddle collects.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dip {
    pub centre: Vec3,
    /// Along the way (unit, flat).
    pub along: Vec3,
    /// Full size radii, m.
    pub rx: f32,
    pub rz: f32,
}

/// Metres of street per dip.
pub const DIP_EVERY_M: f32 = 9.0;

/// The dips along the streets and yards: one every [`DIP_EVERY_M`] or so,
/// placed by a hash of the way and its count, so a street keeps its dips.
pub fn dips(edges: &[EdgeVisual]) -> Vec<Dip> {
    let mut out = Vec::new();
    for e in edges {
        let Some((Paving::Tarmac, half)) = paving_of(e.look) else {
            continue;
        };
        if e.look == EdgeLook::ServiceLane {
            continue;
        }
        let (a, b) = (v3(e.a, PUDDLE_Y), v3(e.b, PUDDLE_Y));
        let len = (b - a).length();
        let along = (b - a).normalize_or_zero();
        if len < 1.0 || along == Vec3::ZERO {
            continue;
        }
        let across = along.cross(Vec3::Y);
        let n = (len / DIP_EVERY_M).floor() as u32;
        for k in 0..n {
            let id = e.id.0.wrapping_mul(97).wrapping_add(k);
            let t = (k as f32 + 0.2 + 0.6 * h(id, 1)) / n as f32;
            let rx = 0.6 + 1.1 * h(id, 3);
            let rz = (0.35 + 0.6 * h(id, 4)).min(rx);
            // Most collect by the kerb, some in the wheel tracks.
            let off = if h(id, 5) < 0.6 {
                (half - rz - 0.2).max(0.0) * if h(id, 2) < 0.5 { -1.0 } else { 1.0 }
            } else {
                let room = (half - rz - 0.2).max(0.0);
                ((h(id, 2) - 0.5) * half).clamp(-room, room)
            };
            out.push(Dip {
                centre: a.lerp(b, t) + across * off,
                along,
                rx,
                rz,
            });
        }
    }
    out
}

/// How full the dips look, 0 (no standing water) to 1 (full): puddles show
/// once the roads are wet and grow until the dips are full ("puddles").
pub fn puddle_fill(wet_pm: i64) -> f32 {
    let wet = WET_UM * 1000 / PAVING_STORE_UM;
    if wet_pm < wet {
        return 0.0;
    }
    (0.35 + 0.65 * (wet_pm - wet) as f32 / (1000 - wet) as f32).clamp(0.0, 1.0)
}

/// The dips found along the streets and how full they look now.
#[derive(Resource, Default, Clone, Debug)]
pub struct Puddles {
    /// The streets the dips were found for (None: not yet).
    pub sig: Option<u64>,
    pub dips: Vec<Dip>,
    pub fill: f32,
}

impl Puddles {
    /// Finds the dips again if the streets changed (true if it did) and
    /// sets how full they look for `wet_pm`.
    pub fn refresh(&mut self, edges: &[EdgeVisual], wet_pm: i64) -> bool {
        let sig = network_sig(edges, Paving::Tarmac);
        let again = self.sig != Some(sig);
        if again {
            self.dips = dips(edges);
            self.sig = Some(sig);
        }
        self.fill = puddle_fill(wet_pm);
        again
    }
}

/// Most rings drawn in a frame.
pub const MAX_RINGS: usize = 1_500;

/// The puddles at `fill` as one mesh.
pub fn puddle_mesh(dips: &[Dip], fill: f32) -> Mesh {
    let mut pos = Vec::new();
    let mut idx = Vec::new();
    for d in dips {
        disc(
            &mut pos,
            &mut idx,
            d.centre,
            d.rx * fill,
            d.rz * fill,
            d.along,
        );
    }
    flat_mesh(pos, idx)
}

/// How far the moving-water pattern has moved at `secs` for water running
/// at `speed_mm_s`, as a fraction of a repeat. It decreases with time, so
/// the pattern moves towards the brook's later points (downstream).
pub fn flow_offset(speed_mm_s: i64, secs: f64) -> f32 {
    // In f64 and wrapped only at the end, so the pattern never jumps.
    let m = speed_mm_s as f64 / 1000.0 * secs;
    (-(m / FLOW_TILE_M as f64)).rem_euclid(1.0) as f32
}

/// A step of the pattern's place (1/1024 of a repeat), so a brook's
/// material changes only when the water has moved.
pub fn flow_step(offset: f32) -> i64 {
    (offset * 1024.0) as i64
}

/// The transform for the brook's pattern at `offset`.
pub fn flow_transform(offset: f32) -> Affine2 {
    Affine2::from_translation(Vec2::new(0.0, offset))
}

/// Size of the moving-water pattern: across, along.
pub const FLOW_TEX: (u32, u32) = (32, 64);

/// The moving-water pattern: light streaks of foam and reflection on the
/// water, longer along the flow, repeating both ways (white is the
/// water's own colour, the streaks lighter than the rest).
pub fn flow_pixels() -> Vec<u8> {
    let (w, hgt) = FLOW_TEX;
    let mut out = Vec::with_capacity((w * hgt * 4) as usize);
    for y in 0..hgt {
        for x in 0..w {
            let (u, v) = (x as f32 / w as f32, y as f32 / hgt as f32);
            let mut s: f32 = 0.0;
            for i in 0..14u32 {
                let (cu, cv) = (h(i, 11), h(i, 12));
                let du = (u - cu + 1.5).rem_euclid(1.0) - 0.5;
                let dv = (v - cv + 1.5).rem_euclid(1.0) - 0.5;
                let (wu, wv) = (0.025 + 0.03 * h(i, 13), 0.12 + 0.18 * h(i, 14));
                let g = (-(du * du) / (wu * wu) - (dv * dv) / (wv * wv)).exp();
                s = s.max(g * (0.6 + 0.4 * h(i, 15)));
            }
            let c = (0.78 + 0.22 * s).clamp(0.0, 1.0);
            let b = (c * 255.0).round() as u8;
            out.extend([b, b, b, 255]);
        }
    }
    out
}

/// The moving-water pattern as an image that repeats both ways.
pub fn flow_image() -> Image {
    let (w, hgt) = FLOW_TEX;
    let mut img = Image::new(
        Extent3d {
            width: w,
            height: hgt,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        flow_pixels(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::default(),
    );
    img.sampler = ImageSampler::Descriptor(ImageSamplerDescriptor {
        address_mode_u: ImageAddressMode::Repeat,
        address_mode_v: ImageAddressMode::Repeat,
        ..ImageSamplerDescriptor::linear()
    });
    img
}

/// How many rings a second land on a square metre of water in this sky,
/// for the drawing (not a rainfall rate).
pub fn rings_per_m2(sky: Sky) -> f32 {
    match sky {
        Sky::Drizzle => 0.6,
        Sky::Rain => 1.6,
        Sky::HeavyRain => 3.2,
        _ => 0.0,
    }
}

/// A ring now: where, how big, how faint; or None between rings. Ring `i`
/// lands once every `period` seconds at a place from `place`, the place
/// changing each time.
fn ring_at(i: u32, secs: f32, period: f32, place: impl Fn(u32) -> Vec3) -> (Vec3, f32, f32) {
    let t = secs / period + h(i, 21);
    let cycle = t.floor() as u32;
    let p = t - t.floor();
    let c = place(i.wrapping_mul(7919).wrapping_add(cycle));
    (c, 0.04 + 0.32 * p, (1.0 - p) * 0.7)
}

/// A ring of rain on water now: its middle, radius and how faint.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    pub at: Vec3,
    pub r: f32,
    pub alpha: f32,
}

/// Rings where rain lands on the brooks and the puddles near the camera's
/// focus (decoration only).
#[allow(clippy::too_many_arguments)]
pub fn ring_spots(
    w: &SimWorld,
    dips: &[Dip],
    fill: f32,
    focus: Vec3,
    dist: f32,
    secs: f32,
    sky: Sky,
) -> Vec<Ring> {
    let mut out = Vec::new();
    let rate = rings_per_m2(sky);
    if rate <= 0.0 || dist > RING_DIST_M {
        return out;
    }
    let near = (dist * 0.9).clamp(30.0, 200.0);
    // Rings last 0.6 s; so many are showing at once on an area.
    const LIFE: f32 = 0.6;
    for (bi, b) in w.water.brooks.iter().enumerate() {
        let pts: Vec<Vec3> = b
            .points
            .iter()
            .map(|p| Vec3::new(p.x as f32 / 1000.0, 0.0, -(p.y as f32) / 1000.0))
            .collect();
        // Over the meadow when the brook is out of its banks.
        let over = b.depth_mm > b.bank_mm;
        let (half, y) = if over {
            (
                crate::water_view::reach_mm(b) as f32 / 1000.0,
                crate::water_view::MEADOW_Y,
            )
        } else {
            (b.width_mm as f32 / 2000.0, crate::water_view::CHANNEL_Y)
        };
        for s in pts.windows(2) {
            let (a, c) = (s[0], s[1]);
            let mid = (a + c) / 2.0;
            let len = (c - a).length();
            if len < 0.1 || mid.distance(focus.with_y(0.0)) > near + len {
                continue;
            }
            let along = (c - a) / len;
            let across = along.cross(Vec3::Y);
            let n = (len * half * 2.0 * rate * LIFE).ceil().min(400.0) as u32;
            let seg = (bi as u32).wrapping_mul(10_007) ^ ((a.x * 10.0) as i32 as u32);
            for i in 0..n {
                if out.len() >= MAX_RINGS {
                    return out;
                }
                let key = seg.wrapping_mul(131).wrapping_add(i);
                let (p, r, alpha) = ring_at(key, secs, LIFE, |k| {
                    a + along * (h(k, 22) * len)
                        + across * ((h(k, 23) - 0.5) * 1.7 * half)
                        + Vec3::Y * (y + 0.01)
                });
                // Out of its banks the water's edge follows the ground and
                // the defences: no ring where it is dry.
                let on_water = !over
                    || w.water_from(
                        bi,
                        ec_sim_core::PosMm::new((p.x * 1000.0) as i64, (-p.z * 1000.0) as i64, 0),
                    ) > 0;
                if on_water {
                    out.push(Ring { at: p, r, alpha });
                }
            }
        }
    }
    if fill <= 0.0 {
        return out;
    }
    for (di, d) in dips.iter().enumerate() {
        if d.centre.distance(focus.with_y(d.centre.y)) > near {
            continue;
        }
        let area = std::f32::consts::PI * d.rx * d.rz * fill * fill;
        let n = (area * rate * LIFE).ceil() as u32;
        let across = d.along.cross(Vec3::Y);
        for i in 0..n {
            if out.len() >= MAX_RINGS {
                return out;
            }
            let key = (di as u32).wrapping_mul(613).wrapping_add(i) ^ 0x5bd1;
            let (p, r, alpha) = ring_at(key, secs, LIFE, |k| {
                let ang = h(k, 24) * std::f32::consts::TAU;
                let rad = h(k, 25).sqrt() * 0.8 * fill;
                d.centre
                    + d.along * (ang.cos() * rad * d.rx)
                    + across * (ang.sin() * rad * d.rz)
                    + Vec3::Y * 0.01
            });
            out.push(Ring {
                at: p,
                r: r.min(d.rz * fill),
                alpha,
            });
        }
    }
    out
}

/// Draws the rings (see [`ring_spots`]).
#[allow(clippy::too_many_arguments)]
pub fn draw_rings(
    gizmos: &mut Gizmos,
    w: &SimWorld,
    dips: &[Dip],
    fill: f32,
    focus: Vec3,
    dist: f32,
    secs: f32,
    sky: Sky,
) {
    let flat = Quat::from_rotation_x(std::f32::consts::FRAC_PI_2);
    for r in ring_spots(w, dips, fill, focus, dist, secs, sky) {
        gizmos.circle(
            Isometry3d::new(r.at, flat),
            r.r,
            Color::srgba(0.85, 0.9, 0.95, r.alpha),
        );
    }
}

/// The roads in words for the clock: ", roads wet" (nothing without
/// weather; the preview shows only its sky).
pub fn roads_words(w: &SimWorld, preview: Option<Sky>) -> String {
    if preview.is_some() {
        return String::new();
    }
    match w.paving_label() {
        Some("puddles") => ", puddles on the roads".into(),
        Some(l) => format!(", roads {l}"),
        None => String::new(),
    }
}

/// Lines for the village panel: the roads and how fast each brook runs.
pub fn panel_lines(w: &SimWorld) -> Vec<String> {
    let mut v = Vec::new();
    if let Some(l) = w.paving_label() {
        v.push(format!(
            "Roads: {l} ({} µm of water held in the dips, {} µm when full)",
            w.surface.paving_um, PAVING_STORE_UM
        ));
    }
    v.extend(w.water_speed_lines());
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use ec_sim_core::ids::EdgeId;

    fn edge(id: u32, a: (f32, f32), b: (f32, f32), look: EdgeLook) -> EdgeVisual {
        EdgeVisual {
            id: EdgeId(id),
            a: P3 {
                x: a.0,
                y: a.1,
                z: 0.0,
            },
            b: P3 {
                x: b.0,
                y: b.1,
                z: 0.0,
            },
            look,
            label: String::new(),
        }
    }

    #[test]
    fn the_flat_layers_keep_their_order_5_mm_apart() {
        // Review finding: paths only 5 mm over the ground might flicker
        // from 320 m up. The depth buffer (32-bit float, reverse Z, near
        // 0.1 m) tells apart well under a millimetre at that distance,
        // so 5 mm is enough; this keeps the order and the gaps.
        let layers = [
            ("ground's top", -0.05),
            ("gravel path", PATH_Y),
            ("tarmac", ROAD_Y),
            ("crop", crate::field_view::FIELD_Y),
            ("puddle", PUDDLE_Y),
            ("brook", crate::water_view::CHANNEL_Y),
        ];
        for w in layers.windows(2) {
            assert!(
                w[1].1 - w[0].1 >= 0.0049,
                "{} {} not 5 mm over {} {}",
                w[1].0,
                w[1].1,
                w[0].0,
                w[0].1
            );
        }
        // At 320 m one step of the depth buffer is about 0.03 mm.
        let (near, d) = (0.1_f64, 320.0_f64);
        let ndc = (near / d) as f32;
        let ulp = (f32::from_bits(ndc.to_bits() + 1) - ndc) as f64;
        assert!(d * d / near * ulp < 0.0001);
    }

    #[test]
    fn a_path_meeting_a_street_lies_under_it_not_in_it() {
        // Section 62 review shots: a doorstep path drawn at the street's
        // height flickered through it in shards where they overlapped.
        let edges = vec![
            edge(1, (0.0, 0.0), (40.0, 0.0), EdgeLook::Street),
            edge(2, (20.0, 0.0), (20.0, 12.0), EdgeLook::Footpath),
        ];
        let ys = |m: &Mesh| -> Vec<f32> {
            match m.attribute(Mesh::ATTRIBUTE_POSITION) {
                Some(bevy::mesh::VertexAttributeValues::Float32x3(v)) => {
                    v.iter().map(|p| p[1]).collect()
                }
                _ => panic!("positions"),
            }
        };
        let tar = ys(&road_mesh(&edges, Paving::Tarmac));
        let grav = ys(&road_mesh(&edges, Paving::Gravel));
        let top_gravel = grav.iter().cloned().fold(f32::MIN, f32::max);
        let low_tarmac = tar.iter().cloned().fold(f32::MAX, f32::min);
        assert!(
            top_gravel + 0.003 <= low_tarmac,
            "gravel {top_gravel} under tarmac {low_tarmac}"
        );
        // Still above the ground's top (-0.05 m).
        assert!(grav.iter().all(|y| *y > -0.05 + 0.003));
    }

    #[test]
    fn wet_tarmac_is_darker_and_glossier_than_dry() {
        let (dry, r_dry) = surface_look(Paving::Tarmac, 0);
        let (wet, r_wet) = surface_look(Paving::Tarmac, 1000);
        let lum = |c: Color| {
            let s = c.to_srgba();
            s.red + s.green + s.blue
        };
        assert!(lum(wet) < lum(dry) * 0.6, "wet tarmac clearly darker");
        assert!(r_wet < 0.3 && r_dry > 0.85, "wet tarmac glossy, dry rough");
        let (_, g_wet) = surface_look(Paving::Gravel, 1000);
        assert!(g_wet > r_wet, "gravel stays rougher than tarmac when wet");
        // Damp already shows a little.
        let (damp, _) = surface_look(Paving::Tarmac, 100);
        assert!(lum(damp) < lum(dry));
    }

    #[test]
    fn puddles_show_from_wet_and_are_full_size_at_puddles() {
        assert_eq!(puddle_fill(0), 0.0);
        assert_eq!(puddle_fill(299), 0.0);
        assert!(puddle_fill(300) > 0.3 && puddle_fill(300) < 0.4);
        assert_eq!(puddle_fill(1000), 1.0);
        assert!(puddle_fill(650) < puddle_fill(900));
    }

    #[test]
    fn dips_are_fixed_by_the_way_and_lie_on_the_street() {
        let edges = vec![
            edge(4, (0.0, 0.0), (40.0, 0.0), EdgeLook::Street),
            edge(5, (40.0, 0.0), (40.0, 30.0), EdgeLook::Footpath),
            edge(6, (0.0, 0.0), (0.0, 30.0), EdgeLook::ServiceLane),
        ];
        let d = dips(&edges);
        assert_eq!(
            d.len(),
            4,
            "one dip each 9 m of street; none on paths or lanes"
        );
        assert_eq!(d, dips(&edges), "the same street, the same dips");
        for p in &d {
            assert!(p.centre.x > 0.0 && p.centre.x < 40.0);
            // Within the carriageway (3.5 m each side), puddle and all.
            assert!(p.centre.z.abs() + p.rz <= 3.5 + 1e-3, "{p:?}");
        }
        // Another street number moves them.
        let other = dips(&[edge(9, (0.0, 0.0), (40.0, 0.0), EdgeLook::Street)]);
        assert_ne!(d[0].centre, other[0].centre);
    }

    #[test]
    fn the_road_mesh_covers_each_way_once_with_discs_at_shared_ends() {
        let edges = vec![
            edge(1, (0.0, 0.0), (20.0, 0.0), EdgeLook::Street),
            edge(2, (20.0, 0.0), (40.0, 5.0), EdgeLook::Street),
            edge(3, (0.0, 0.0), (0.0, 10.0), EdgeLook::Footpath),
            edge(7, (5.0, 5.0), (6.0, 6.0), EdgeLook::Stair),
        ];
        let m = road_mesh(&edges, Paving::Tarmac);
        // Two quads (4 points) and three ends (13 + 1 points each).
        assert_eq!(m.count_vertices(), 2 * 4 + 3 * 14);
        let g = road_mesh(&edges, Paving::Gravel);
        assert_eq!(g.count_vertices(), 4 + 2 * 14);
        // The signature moves when a street does, not when a path does.
        let s = network_sig(&edges, Paving::Tarmac);
        let mut moved = edges.clone();
        moved[2].b.x = 3.0;
        assert_eq!(s, network_sig(&moved, Paving::Tarmac));
        assert_ne!(
            network_sig(&moved, Paving::Gravel),
            network_sig(&edges, Paving::Gravel)
        );
        moved[1].b.y = 6.0;
        assert_ne!(s, network_sig(&moved, Paving::Tarmac));
    }

    #[test]
    fn the_water_pattern_moves_downstream_at_the_brooks_speed() {
        // 0.6 m/s: in 1 s the pattern moves 0.6 m, a fifth of a 3 m repeat.
        let a = flow_offset(600, 10.0);
        let b = flow_offset(600, 11.0);
        let moved = (a - b).rem_euclid(1.0);
        assert!((moved - 0.2).abs() < 1e-3, "{moved}");
        // Still water does not move.
        assert_eq!(flow_offset(0, 50.0), 0.0);
        // Faster water moves further.
        let fast = (flow_offset(1200, 10.0) - flow_offset(1200, 11.0)).rem_euclid(1.0);
        assert!(fast > moved);
        // The pattern repeats both ways and has streaks lighter than the rest.
        let px = flow_pixels();
        assert_eq!(px.len(), (FLOW_TEX.0 * FLOW_TEX.1 * 4) as usize);
        let lo = px.chunks(4).map(|c| c[0]).min().unwrap();
        let hi = px.chunks(4).map(|c| c[0]).max().unwrap();
        assert!(lo >= 195 && hi >= 240, "{lo}..{hi}");
    }

    #[test]
    fn the_water_pattern_does_not_jump_on_the_hour() {
        // Review finding: wrapping the seconds at an hour made every brook's
        // pattern jump back once an hour.
        for speed in [437, 600, 1187] {
            for edge in [600.0, 3600.0, 7200.0] {
                let a = flow_offset(speed, edge - 0.1);
                let b = flow_offset(speed, edge);
                let step = (a - b).rem_euclid(1.0);
                let want = speed as f32 / 1000.0 * 0.1 / FLOW_TILE_M;
                assert!(
                    (step - want).abs() < 1e-3,
                    "{speed} at {edge}: {step} vs {want}"
                );
            }
        }
    }

    #[test]
    fn the_road_mesh_is_quick_for_a_big_town() {
        // Review finding: joining the ends compared each end with every other.
        let mut edges = Vec::new();
        let mut id = 0;
        for i in 0..200 {
            for j in 0..100 {
                let (x, y) = (i as f32 * 20.0, j as f32 * 20.0);
                edges.push(edge(id, (x, y), (x + 20.0, y), EdgeLook::Street));
                edges.push(edge(id + 1, (x, y), (x, y + 20.0), EdgeLook::Street));
                id += 2;
            }
        }
        let t = std::time::Instant::now();
        let m = road_mesh(&edges, Paving::Tarmac);
        let took = t.elapsed();
        assert!(m.count_vertices() > 40_000 * 4);
        assert!(took.as_secs_f32() < 1.0, "{took:?} for 40,000 streets");
    }

    #[test]
    fn puddles_in_a_yard_stay_in_the_yard() {
        // Review finding: a puddle in the wheel tracks could reach past a
        // yard's edge (only the kerb ones were kept inside).
        let edges: Vec<EdgeVisual> = (0..400)
            .map(|i| {
                edge(
                    i,
                    (0.0, i as f32 * 5.0),
                    (30.0, i as f32 * 5.0),
                    EdgeLook::Yard,
                )
            })
            .collect();
        let d = dips(&edges);
        assert!(d.len() > 1000);
        for p in &d {
            let y = -p.centre.z;
            let off = y - (y / 5.0).round() * 5.0;
            assert!(off.abs() + p.rz <= 1.5 + 1e-3, "{p:?} off {off}");
        }
    }

    #[test]
    fn dips_are_found_once_until_the_streets_change() {
        // Review finding: with no street long enough for a dip the dips were
        // looked for again every frame.
        let paths = vec![edge(1, (0.0, 0.0), (30.0, 0.0), EdgeLook::Footpath)];
        let mut p = Puddles::default();
        assert!(p.refresh(&paths, 0));
        assert!(!p.refresh(&paths, 0), "nothing changed");
        assert!(p.dips.is_empty());
        let streets = vec![edge(2, (0.0, 0.0), (30.0, 0.0), EdgeLook::Street)];
        assert!(p.refresh(&streets, 1000));
        assert_eq!(p.dips.len(), 3);
        assert_eq!(p.fill, 1.0);
        assert!(!p.refresh(&streets, 1000));
    }

    #[test]
    fn rings_on_a_flood_fall_only_on_water_and_are_capped() {
        // Review finding: on a flood the rings were spread the full reach both
        // sides, over ground a bank keeps dry, up to 400 for each stretch.
        let (mut w, _) = ec_sim::defences_report::field_world(true);
        let b = &mut w.water.brooks[0];
        b.depth_mm = b.bank_mm + 300;
        let focus = Vec3::new(123.0, 0.0, 146.0);
        let rings = ring_spots(&w, &[], 0.0, focus, 120.0, 12.3, Sky::HeavyRain);
        assert!(!rings.is_empty());
        assert!(rings.len() <= MAX_RINGS, "{}", rings.len());
        let dry: Vec<&Ring> = rings
            .iter()
            .filter(|r| {
                let p =
                    ec_sim_core::PosMm::new((r.at.x * 1000.0) as i64, (-r.at.z * 1000.0) as i64, 0);
                w.water_at(p) == 0
            })
            .collect();
        assert!(
            dry.is_empty(),
            "{} of {} rings on dry ground",
            dry.len(),
            rings.len()
        );
    }

    #[test]
    fn no_puddles_under_snow() {
        // Review finding (with the simulation's): snow showed puddles, in
        // the village and in the snow preview.
        let mut w = ec_sim::wet_report::wet_world(1, 2);
        let hold = |w: &mut SimWorld, sky| {
            w.submit(ec_sim::Command::HoldWeather { sky: Some(sky) })
                .expect("hold")
        };
        hold(&mut w, Sky::Snow);
        let t = w.tick + 3 * 3600;
        w.run_until(t);
        assert!(w.weather.snow_um > 0);
        assert!(shown_wet_pm(&w, None) > 0, "the road under the snow is wet");
        assert_eq!(puddle_fill(shown_puddle_pm(&w, None)), 0.0);
        assert_eq!(puddle_fill(shown_puddle_pm(&w, Some(Sky::Snow))), 0.0);
        assert!(puddle_fill(shown_puddle_pm(&w, Some(Sky::Rain))) > 0.0);
        // Rain on top of the snow: the snow lies, the puddles stay hidden.
        hold(&mut w, Sky::HeavyRain);
        let t = w.tick + 3600;
        w.run_until(t);
        if w.weather.snow_um == 0 {
            assert!(puddle_fill(shown_puddle_pm(&w, None)) > 0.0);
        } else {
            assert_eq!(puddle_fill(shown_puddle_pm(&w, None)), 0.0);
        }
    }

    #[test]
    fn rings_only_in_rain() {
        assert_eq!(rings_per_m2(Sky::Clear), 0.0);
        assert_eq!(rings_per_m2(Sky::Snow), 0.0);
        assert!(rings_per_m2(Sky::HeavyRain) > rings_per_m2(Sky::Rain));
        assert!(rings_per_m2(Sky::Rain) > rings_per_m2(Sky::Drizzle));
        // A ring grows and fades through its life, at a new place each time.
        let place = |k: u32| Vec3::new(k as f32, 0.0, 0.0);
        let (p1, r1, a1) = ring_at(3, 0.0, 0.6, place);
        let (p2, r2, a2) = ring_at(3, 0.25, 0.6, place);
        if p1 == p2 {
            assert!(r2 > r1 && a2 < a1);
        }
        let (p3, ..) = ring_at(3, 0.6, 0.6, place);
        assert_ne!(p1, p3);
    }
}
