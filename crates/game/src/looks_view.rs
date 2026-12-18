//! Building looks in the view (Section 74; GP-005, GP-006, GP-007): each
//! building's walls in their colour, a pitched roof in the roof's colour
//! (its gable ends in the walls'), its front doors where they stand, and
//! window frames with their glass on the front and back of every storey.
//! A mirrored building shows its doors on the other side because they are
//! drawn where its doors are.
//!
//! The building panel shows the look ("Look: ..."), whether it is
//! protected and its last change. Keys on a building's panel: Insert picks
//! the part (door, windows, walls, roof), Home and Shift+Home the next and
//! last colour it could be, End paints it (Ctrl+End: over its protection),
//! Shift+End protects it or lifts the protection. With the building tool
//! out, Shift+Insert builds the next ones mirrored (again: as drawn).
//!
//! Everything but the walls is merged into one mesh per colour and drawn
//! afresh when a look, a building or the world changes (`signature`).

use bevy::asset::RenderAssetUsages;
use bevy::mesh::{Indices, PrimitiveTopology};
use bevy::prelude::*;
use ec_placeholder_view::{BuildingVisual, P3};
use ec_sim::looks::{Part, COLOURS, PARTS};
use ec_sim::World as SimWorld;
use ec_sim_core::ids::BuildingId;
use std::hash::{Hash, Hasher};

/// Glass in the window frames.
pub const GLASS: [u8; 3] = [52, 64, 78];
/// A storey's height in the view, and what the box has above its top
/// storey, m (as `spawn_new` draws buildings).
pub const STOREY_M: f32 = 3.2;
pub const TOP_M: f32 = 1.5;
/// A roof's pitch (rise over half the depth: about 35 degrees) and its
/// tallest rise, m.
pub const PITCH: f32 = 0.7;
pub const RISE_MAX_M: f32 = 4.5;
/// A door, a window frame and its glass: width and height, m.
pub const DOOR_M: (f32, f32) = (1.0, 2.1);
pub const WINDOW_M: (f32, f32) = (1.0, 1.3);
pub const GLASS_M: (f32, f32) = (0.74, 1.04);
/// Windows are this far apart along a wall at most, m.
pub const WINDOW_EVERY_M: f32 = 3.0;
/// No window this near a door on the ground storey, m.
pub const CLEAR_OF_DOOR_M: f32 = 1.2;

/// A colour from its sRGB bytes.
pub fn colour(rgb: [u8; 3]) -> Color {
    Color::srgb_u8(rgb[0], rgb[1], rgb[2])
}

/// What the drawn looks show: redrawn when this changes. Where each
/// building stands and how tall it is are in it, so a building nudged,
/// turned or extended is drawn afresh.
pub fn signature(w: &SimWorld, world_no: u32) -> u64 {
    let mut h = std::collections::hash_map::DefaultHasher::new();
    world_no.hash(&mut h);
    w.buildings.len().hash(&mut h);
    w.accesses.len().hash(&mut h);
    w.units.len().hash(&mut h);
    for f in &w.graph.footprints {
        (f.building.0, f.min.x, f.min.y, f.max.x, f.max.y).hash(&mut h);
        for p in f.turn.iter().flatten() {
            (p.x, p.y).hash(&mut h);
        }
    }
    for l in &w.looks.list {
        (l.building.0, l.door, l.windows, l.walls, l.roof, l.mirrored).hash(&mut h);
    }
    h.finish()
}

/// The colour `b`'s walls are drawn: its look's, a shade off for houses in
/// a row on their plots so the party walls show. A railway platform is
/// drawn as before.
pub fn walls_colour(w: &SimWorld, b: &BuildingVisual) -> Color {
    if b.platform {
        return Color::srgb(0.80, 0.74, 0.62);
    }
    let rgb = w.look_of(b.id).walls.rgb;
    let k = if w.building_address(b.id).is_some() {
        [1.0, 0.92, 1.05, 0.96][b.id.index() % 4]
    } else {
        1.0
    };
    let c = |x: u8| (x as f32 / 255.0 * k).min(1.0);
    Color::srgb(c(rgb[0]), c(rgb[1]), c(rgb[2]))
}

/// Flat faces of one colour, merged into one mesh.
#[derive(Default)]
pub struct Batch {
    pub pos: Vec<[f32; 3]>,
    pub nor: Vec<[f32; 3]>,
    pub idx: Vec<u32>,
}

impl Batch {
    /// A flat face (three or four corners in order round it), facing
    /// `out`: wound so that side is its front.
    fn face(&mut self, pts: &[Vec3], out: Vec3) {
        let n = (pts[1] - pts[0]).cross(pts[2] - pts[0]);
        let mut p: Vec<Vec3> = pts.to_vec();
        if n.dot(out) < 0.0 {
            p.reverse();
        }
        let base = self.pos.len() as u32;
        let out = out.normalize_or_zero();
        for q in &p {
            self.pos.push(q.to_array());
            self.nor.push(out.to_array());
        }
        for k in 1..p.len() as u32 - 1 {
            self.idx.extend([base, base + k, base + k + 1]);
        }
    }

    /// How many faces it holds.
    #[cfg(test)]
    pub fn faces(&self) -> usize {
        self.idx.len() / 3
    }

    pub fn mesh(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.pos)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.nor)
        .with_inserted_indices(Indices::U32(self.idx))
    }
}

/// The batches of every colour, in the order first used.
#[derive(Default)]
pub struct Batches(pub Vec<([u8; 3], Batch)>);

impl Batches {
    fn of(&mut self, rgb: [u8; 3]) -> &mut Batch {
        let i = match self.0.iter().position(|(c, _)| *c == rgb) {
            Some(i) => i,
            None => {
                self.0.push((rgb, Batch::default()));
                self.0.len() - 1
            }
        };
        &mut self.0[i].1
    }

    /// Faces drawn in `rgb`.
    #[cfg(test)]
    pub fn faces_in(&self, rgb: [u8; 3]) -> usize {
        self.0
            .iter()
            .find(|(c, _)| *c == rgb)
            .map_or(0, |(_, b)| b.faces())
    }
}

/// A point of the plan at height `y`, in Bevy's axes.
fn at(p: P3, y: f32) -> Vec3 {
    Vec3::new(p.x, y, -p.y)
}

fn mid(a: P3, b: P3) -> P3 {
    P3 {
        x: (a.x + b.x) / 2.0,
        y: (a.y + b.y) / 2.0,
        z: 0.0,
    }
}

/// One wall of a building on the plan: from `a` to `b`, and the way out.
#[derive(Clone, Copy, Debug)]
pub struct Wall {
    pub a: P3,
    pub b: P3,
    /// Out of the building, a unit step on the plan (x east, y north).
    pub out: (f32, f32),
}

impl Wall {
    pub fn len(&self) -> f32 {
        ((self.b.x - self.a.x).powi(2) + (self.b.y - self.a.y).powi(2)).sqrt()
    }

    /// The point `t` of the way along it.
    pub fn along(&self, t: f32) -> P3 {
        P3 {
            x: self.a.x + (self.b.x - self.a.x) * t,
            y: self.a.y + (self.b.y - self.a.y) * t,
            z: 0.0,
        }
    }

    /// How far along it (0 to 1) `p` is nearest, and how far from it.
    pub fn nearest(&self, p: P3) -> (f32, f32) {
        let (dx, dy) = (self.b.x - self.a.x, self.b.y - self.a.y);
        let l2 = (dx * dx + dy * dy).max(1e-6);
        let t = (((p.x - self.a.x) * dx + (p.y - self.a.y) * dy) / l2).clamp(0.0, 1.0);
        let q = self.along(t);
        (t, ((p.x - q.x).powi(2) + (p.y - q.y).powi(2)).sqrt())
    }

    /// A panel on its face: centred `t` of the way along, `w` wide and `h`
    /// high from `y0`, standing `proud` m out from the wall.
    fn panel(&self, t: f32, w: f32, y0: f32, h: f32, proud: f32, into: &mut Batch) {
        let len = self.len().max(1e-6);
        let c = self.along(t);
        let (ux, uy) = ((self.b.x - self.a.x) / len, (self.b.y - self.a.y) / len);
        let (ox, oy) = (self.out.0 * proud, self.out.1 * proud);
        let p = |s: f32| P3 {
            x: c.x + ux * s + ox,
            y: c.y + uy * s + oy,
            z: 0.0,
        };
        let (l, r) = (p(-w / 2.0), p(w / 2.0));
        let out = Vec3::new(self.out.0, 0.0, -self.out.1);
        into.face(&[at(l, y0), at(r, y0), at(r, y0 + h), at(l, y0 + h)], out);
    }
}

/// `b`'s four walls in order (front, right side, back, left side), each
/// with its way out.
pub fn walls(b: &BuildingVisual) -> [Wall; 4] {
    let c = b.corners;
    let m = b.centre();
    std::array::from_fn(|i| {
        let (p, q) = (c[i], c[(i + 1) % 4]);
        let (dx, dy) = (q.x - p.x, q.y - p.y);
        let len = (dx * dx + dy * dy).sqrt().max(1e-6);
        let mut out = (dy / len, -dx / len);
        let mm = mid(p, q);
        if (mm.x - m.x) * out.0 + (mm.y - m.y) * out.1 < 0.0 {
            out = (-out.0, -out.1);
        }
        Wall { a: p, b: q, out }
    })
}

/// Where along its walls `b`'s doors are drawn: (wall, how far along).
pub fn doors(w: &SimWorld, b: &BuildingVisual) -> Vec<(usize, f32)> {
    let ws = walls(b);
    w.door_spots(b.id)
        .into_iter()
        .map(|p| {
            let p = ec_placeholder_view::p3(p);
            let (k, (t, _)) = ws
                .iter()
                .map(|x| x.nearest(p))
                .enumerate()
                .min_by(|a, b| a.1 .1.total_cmp(&b.1 .1))
                .expect("four walls");
            // The whole door on the wall.
            let half = DOOR_M.0 / 2.0 / ws[k].len().max(DOOR_M.0);
            (k, t.clamp(half, 1.0 - half))
        })
        .collect()
}

/// The windows drawn on `b`: (wall, how far along, storey). Front and
/// back, about every 3 m, every storey; none beside a door downstairs.
pub fn windows(b: &BuildingVisual, doors: &[(usize, f32)]) -> Vec<(usize, f32, u32)> {
    let ws = walls(b);
    let mut v = Vec::new();
    for k in [0, 2] {
        let len = ws[k].len();
        if len < WINDOW_M.0 * 1.5 {
            continue;
        }
        let n = ((len / WINDOW_EVERY_M).floor() as usize).max(1);
        for s in 0..b.storeys.max(1) {
            for i in 0..n {
                let t = (i as f32 + 0.5) / n as f32;
                let by_door = doors
                    .iter()
                    .any(|(dk, dt)| *dk == k && ((dt - t) * len).abs() < CLEAR_OF_DOOR_M);
                if s == 0 && by_door {
                    continue;
                }
                v.push((k, t, s));
            }
        }
    }
    v
}

/// Every building's roof, doors and windows, in their colours.
pub fn batches(w: &SimWorld, buildings: &[BuildingVisual]) -> Batches {
    let mut out = Batches::default();
    for b in buildings.iter().filter(|b| !b.platform) {
        if b.id.index() >= w.buildings.len() {
            continue;
        }
        let look = w.look_of(b.id);
        let h = STOREY_M * b.storeys as f32 + TOP_M;
        let ws = walls(b);
        if let Some(roof) = &look.roof {
            // The ridge runs from side to side, over the middle.
            let c = b.corners;
            let (l, r) = (mid(c[0], c[3]), mid(c[1], c[2]));
            let depth = ws[1].len().min(ws[3].len());
            let top = h + (depth / 2.0 * PITCH).min(RISE_MAX_M);
            let front = out.of(roof.rgb);
            let up_front = Vec3::new(ws[0].out.0, 1.0, -ws[0].out.1);
            front.face(
                &[at(c[0], h), at(c[1], h), at(r, top), at(l, top)],
                up_front,
            );
            let up_back = Vec3::new(ws[2].out.0, 1.0, -ws[2].out.1);
            front.face(&[at(c[2], h), at(c[3], h), at(l, top), at(r, top)], up_back);
            // The gable ends, in the walls' colour.
            let gable = out.of(look.walls.rgb);
            let side = |x: &Wall| Vec3::new(x.out.0, 0.0, -x.out.1);
            gable.face(&[at(c[3], h), at(c[0], h), at(l, top)], side(&ws[3]));
            gable.face(&[at(c[1], h), at(c[2], h), at(r, top)], side(&ws[1]));
        }
        let ds = doors(w, b);
        if let Some(door) = &look.door {
            let into = out.of(door.rgb);
            for (k, t) in &ds {
                ws[*k].panel(*t, DOOR_M.0, 0.0, DOOR_M.1, 0.03, into);
            }
        }
        if let Some(frame) = &look.windows {
            let spots = windows(b, &ds);
            let into = out.of(frame.rgb);
            for (k, t, s) in &spots {
                let y0 = STOREY_M * *s as f32 + 1.1;
                ws[*k].panel(*t, WINDOW_M.0, y0, WINDOW_M.1, 0.03, into);
            }
            let glass = out.of(GLASS);
            for (k, t, s) in &spots {
                let y0 = STOREY_M * *s as f32 + 1.1 + (WINDOW_M.1 - GLASS_M.1) / 2.0;
                ws[*k].panel(*t, GLASS_M.0, y0, GLASS_M.1, 0.045, glass);
            }
        }
    }
    out
}

/// A part chosen on a building's panel, and a colour for it (a place in
/// `COLOURS`) once one is chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Draft {
    pub building: BuildingId,
    pub part: Part,
    pub colour: Option<u32>,
}

/// The part after `p` (Insert).
pub fn next_part(p: Part) -> Part {
    let i = PARTS.iter().position(|x| *x == p).unwrap_or(0);
    PARTS[(i + 1) % PARTS.len()]
}

/// The colour after (or before) the one chosen, or else the one it has,
/// among those it could be (Home, Shift+Home).
pub fn step_colour(w: &SimWorld, d: &Draft, back: bool) -> Result<u32, String> {
    let choices = w.paint_choices(d.building, d.part)?;
    let now = d
        .colour
        .or_else(|| w.look_of(d.building).part(d.part).and_then(|s| s.paint));
    let n = choices.len();
    let i = match now.and_then(|c| choices.iter().position(|x| *x == c)) {
        Some(i) if back => (i + n - 1) % n,
        Some(i) => (i + 1) % n,
        None if back => n - 1,
        None => 0,
    };
    Ok(choices[i])
}

/// The panel's lines for a draft: the part, the colour chosen and what
/// painting it would cost (or why it cannot be), and the keys.
pub fn draft_text(w: &SimWorld, b: BuildingId, d: Option<&Draft>) -> String {
    let mut s = String::from(
        "Look: Insert part, Home colour, End paint, Shift+End protect;\n Ctrl+Insert rebuild as another like it\n",
    );
    let Some(d) = d.filter(|d| d.building == b) else {
        return s;
    };
    let now = w
        .look_of(b)
        .part(d.part)
        .map_or("none".to_string(), |x| x.name.to_string());
    s.push_str(&format!(" {}: {now}", d.part.label()));
    match d.colour {
        None => s.push_str(" (Home: choose a colour)\n"),
        Some(c) => {
            let name = COLOURS.get(c as usize).map_or("?", |x| x.name);
            s.push_str(&format!(" -> {name}"));
            match w.paint_job(b, d.part, c, w.protected(b)) {
                Ok(j) => s.push_str(&format!(
                    ", {}: End paints it{}\n",
                    w.pounds_of_day(j.p),
                    if j.forced {
                        " (Ctrl+End: over its protection)"
                    } else {
                        ""
                    }
                )),
                Err(e) => s.push_str(&format!(": {e}\n")),
            }
        }
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use ec_placeholder_view::scenery;
    use ec_sim::looks_report::{by_def, small_world};

    fn visual(w: &SimWorld, b: BuildingId) -> BuildingVisual {
        let (_, bs, _) = scenery(w);
        bs.into_iter().find(|x| x.id == b).expect("drawn")
    }

    /// Every wall's way out points away from the middle, and the front is
    /// the side its front corners are on.
    #[test]
    fn walls_face_out() {
        let w = small_world(52);
        for b in scenery(&w).1.iter().filter(|b| !b.platform) {
            let m = b.centre();
            for x in walls(b) {
                let c = mid(x.a, x.b);
                assert!(
                    (c.x - m.x) * x.out.0 + (c.y - m.y) * x.out.1 > 0.0,
                    "{}",
                    b.name
                );
            }
        }
    }

    /// A door is drawn on the wall its door stands at, and a mirrored
    /// building's door is on the other side of its front.
    #[test]
    fn doors_are_drawn_where_they_stand_and_mirrored_ones_swap_sides() {
        let w = small_world(52);
        let plain = by_def(&w, "ec.shop_with_flat");
        let ds = doors(&w, &visual(&w, plain));
        assert!(!ds.is_empty());
        assert!(
            ds.iter().all(|(k, _)| *k == 0),
            "front doors on the front: {ds:?}"
        );
        let mut m = w.clone();
        let pose =
            ec_sim::construction::Pose::quarter(ec_sim_core::PosMm::new(180_000, 6_000, 0), 0);
        let cmd = crate::placing::place_command(
            &format!("ec.shop_with_flat{}", ec_sim::looks::MIRRORED),
            pose,
        );
        m.submit(cmd).expect("mirrored shop");
        let mb = BuildingId(m.buildings.len() as u32 - 1);
        let mds = doors(&m, &visual(&m, mb));
        let side = |d: &[(usize, f32)]| d.iter().map(|x| x.1).sum::<f32>() / d.len() as f32;
        assert!(
            (side(&ds) - 0.5) * (side(&mds) - 0.5) < 0.0,
            "{ds:?} then mirrored {mds:?}"
        );
    }

    /// Windows front and back on every storey, none beside a door.
    #[test]
    fn windows_every_storey_clear_of_the_doors() {
        let w = small_world(52);
        let b = by_def(&w, "ec.shop_with_flat");
        let v = visual(&w, b);
        let ds = doors(&w, &v);
        let win = windows(&v, &ds);
        for s in 0..v.storeys {
            assert!(
                win.iter().any(|x| x.2 == s && x.0 == 0),
                "front, storey {s}"
            );
            assert!(win.iter().any(|x| x.2 == s && x.0 == 2), "back, storey {s}");
        }
        let len = walls(&v)[0].len();
        for (k, t, s) in &win {
            if *s == 0 {
                assert!(ds
                    .iter()
                    .all(|(dk, dt)| dk != k || ((dt - t) * len).abs() >= CLEAR_OF_DOOR_M));
            }
        }
    }

    /// Painting a door changes the colour it is drawn in, and the
    /// signature, so it is drawn afresh.
    #[test]
    fn a_painted_door_is_drawn_in_its_new_colour() {
        let mut w = small_world(52);
        let b = by_def(&w, "ec.shop_with_flat");
        let (_, bs, _) = scenery(&w);
        let before = batches(&w, &bs);
        let sig = signature(&w, 0);
        let was = w.look_of(b).door.expect("a door").rgb;
        let to = ec_sim::looks::colour_named("pillar-box red").expect("red");
        let to = if COLOURS[to as usize].rgb == was {
            ec_sim::looks::colour_named("Oxford blue").expect("blue")
        } else {
            to
        };
        let rgb = COLOURS[to as usize].rgb;
        w.submit(ec_sim::Command::PaintBuilding {
            building: b,
            part: Part::Door,
            colour: to,
            force: false,
        })
        .expect("painted");
        assert_ne!(signature(&w, 0), sig);
        let after = batches(&w, &bs);
        let n = doors(&w, &visual(&w, b)).len();
        assert_eq!(after.faces_in(rgb), before.faces_in(rgb) + 2 * n);
        assert_eq!(after.faces_in(was) + 2 * n, before.faces_in(was));
    }

    /// The walls are drawn in the look's colour; a pitched roof in the
    /// roof's.
    #[test]
    fn walls_and_roof_in_their_colours() {
        let w = small_world(52);
        let (_, bs, _) = scenery(&w);
        let all = batches(&w, &bs);
        for b in bs.iter().filter(|b| !b.platform) {
            let look = w.look_of(b.id);
            if w.building_address(b.id).is_none() {
                assert_eq!(walls_colour(&w, b), colour(look.walls.rgb));
            }
            if let Some(r) = look.roof {
                assert!(all.faces_in(r.rgb) >= 2, "{}", b.name);
            }
        }
    }

    /// Review: a building nudged or turned just after placing keeps every
    /// count, so its roof, doors and windows were left where it stood.
    /// Where each building stands is in the signature.
    #[test]
    fn a_building_moved_is_drawn_afresh() {
        let place = |x: i64| {
            let mut w = small_world(52);
            w.submit(ec_sim::Command::PlaceBuilding {
                def: "ec.pub".into(),
                front: ec_sim_core::PosMm::new(x, 6_000, 0),
                rot: 0,
            })
            .expect("the pub");
            w
        };
        let (a, b) = (place(230_000), place(231_000));
        assert_eq!(a.buildings.len(), b.buildings.len());
        assert_eq!(a.accesses.len(), b.accesses.len());
        assert_ne!(signature(&a, 0), signature(&b, 0));
    }

    /// Insert goes round the parts; Home round the colours a part could be,
    /// starting from the one it has; Shift+Home back.
    #[test]
    fn parts_and_colours_go_round() {
        let w = small_world(52);
        let b = by_def(&w, "ec.shop_with_flat");
        let mut p = Part::Door;
        for _ in 0..4 {
            p = next_part(p);
        }
        assert_eq!(p, Part::Door);
        let d = Draft {
            building: b,
            part: Part::Door,
            colour: None,
        };
        let choices = w.paint_choices(b, Part::Door).expect("choices");
        let first = step_colour(&w, &d, false).expect("a colour");
        assert!(choices.contains(&first));
        let d2 = Draft {
            colour: Some(first),
            ..d
        };
        let back = step_colour(&w, &d2, true).expect("back");
        let fwd = step_colour(
            &w,
            &Draft {
                colour: Some(back),
                ..d
            },
            false,
        )
        .expect("on");
        assert_eq!(fwd, first);
        let text = draft_text(&w, b, Some(&d2));
        assert!(text.contains("End paints it"), "{text}");
    }
}
