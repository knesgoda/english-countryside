//! Section 50 evidence: place a building at any angle, nudge it, undo and
//! redo (T-02 part 1; SYS-03, KD-13 exact transforms). See `placement`.
//!
//! On a blank map a high street runs in from the county road, and a side
//! street leaves it at thirty degrees. Cottages are set along the side
//! street facing it, with their doors joined to it: one a little apart from
//! the next (their boxes overlap, their walls do not), one wall to wall.
//! Overlaps, a cottage across the high street and nonsense facings are
//! refused. A cottage facing south placed the new way is the same as the
//! old way. The turned cottages survive a save, are lived in, and run on
//! the same as an unsaved twin. Undo puts the world back exactly, step by
//! step, redo builds again, a cottage just placed is nudged by 10 cm and
//! turned by a degree; once the clock moves, or anything else changes, undo
//! says no.

use crate::acceptance::Check;
use crate::construction::{street_pose, Pose};
use crate::geo::{EdgeKind, Footprint, Mode};
use crate::placement::{nudged, EditHistory};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::TICKS_PER_DAY;
use ec_sim_core::PosMm;

pub const SEED: u64 = 0xEC50_0001;
pub const COTTAGE: &str = "ec.cottage";
/// Where the side street leaves the high street, and where it ends: thirty
/// degrees up from due west (1 : 0.577).
pub const JOIN: (i64, i64) = (100_000, 0);
pub const SIDE_END: (i64, i64) = (-73_205, 100_000);
/// Front gardens: the cottages' fronts stand this far from the middle of
/// the side street.
pub const SETBACK_MM: i64 = 6_000;
/// The second cottage stands this far from the first.
pub const GAP_MM: i64 = 500;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x, y, 0)
}

fn metres(mm: i64) -> String {
    format!("{:.3} m", mm as f64 / 1000.0)
}

#[derive(Clone, Debug, Default)]
pub struct PlacementReport {
    pub checks: Vec<Check>,
    /// What was placed and where, line by line.
    pub log: Vec<String>,
    /// Undo, redo and nudges, as the player would see them.
    pub edits: Vec<String>,
    /// The village with its turned cottages, for a screenshot.
    pub panel_save: String,
    /// The size of one undo step in this village, bytes.
    pub step_bytes: usize,
}

impl PlacementReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }

    fn push(&mut self, name: &str, pass: bool, detail: impl Into<String>) {
        self.checks.push(Check {
            name: name.into(),
            pass,
            detail: detail.into(),
        });
    }
}

/// The along-street direction of the side street (towards its far end),
/// as a whole-number vector.
fn along() -> (i64, i64) {
    (SIDE_END.0 - JOIN.0, SIDE_END.1 - JOIN.1)
}

/// `p` moved `by` mm along the side street.
pub fn along_by(p: PosMm, by: i64) -> PosMm {
    let (dx, dy) = along();
    let len =
        ec_sim_core::isqrt((dx as i128 * dx as i128 + dy as i128 * dy as i128) as u128) as i64;
    PosMm::new(p.x + dx * by / len, p.y + dy * by / len, 0)
}

/// The blank map with the new-game systems, a high street and the side
/// street.
pub fn streets() -> World {
    let mut w = World::blank(SEED);
    for c in crate::scale::new_game_systems() {
        w.submit(c).expect("new game systems");
    }
    for (a, b) in [((300_000, 0), JOIN), (JOIN, SIDE_END)] {
        w.submit(Command::BuildRoad {
            a: m(a.0, a.1),
            b: m(b.0, b.1),
            kind: EdgeKind::Street,
            bend: None,
            raised: false,
        })
        .expect("streets");
    }
    w
}

/// The pose facing the side street half way along it, on its north-east
/// side.
pub fn first_pose(w: &World) -> Pose {
    let mid = m((JOIN.0 + SIDE_END.0) / 2, (JOIN.1 + SIDE_END.1) / 2);
    // 12 m off the street on its north-east side.
    let near = m(mid.x + 6_000, mid.y + 10_392);
    street_pose(&w.graph, near, SETBACK_MM, 30_000).expect("the side street is near")
}

pub fn at(pose: Pose) -> Command {
    Command::PlaceBuildingAt {
        def: COTTAGE.into(),
        front: pose.front,
        face_x: pose.face.0,
        face_y: pose.face.1,
    }
}

/// Distance from `p` to the side street's middle line, mm.
fn to_side_street(p: PosMm) -> i64 {
    let (a, b) = (m(JOIN.0, JOIN.1), m(SIDE_END.0, SIDE_END.1));
    let (q, _, _) = crate::geo::closest_on_segment(p, a, b);
    q.dist_mm(p)
}

fn footprint_of(w: &World, b: BuildingId) -> Footprint {
    w.graph
        .footprints
        .iter()
        .find(|f| f.building == b)
        .cloned()
        .expect("a footprint")
}

fn box_overlap_m2(a: &Footprint, b: &Footprint) -> f64 {
    let x = (a.max.x.min(b.max.x) - a.min.x.max(b.min.x)).max(0) as f64 / 1000.0;
    let y = (a.max.y.min(b.max.y) - a.min.y.max(b.min.y)).max(0) as f64 / 1000.0;
    x * y
}

/// The gap between two turned cottages side by side along the street: the
/// distance from the first's front-left corner to the second's front-right
/// (negative if they overlap), mm, measured along the street.
fn side_gap(a: &Footprint, b: &Footprint) -> i64 {
    let (dx, dy) = along();
    let len =
        ec_sim_core::isqrt((dx as i128 * dx as i128 + dy as i128 * dy as i128) as u128) as i128;
    let ca = a.corners();
    let cb = b.corners();
    let proj = |p: PosMm| (p.x as i128 * dx as i128 + p.y as i128 * dy as i128) / len;
    // Facing the street from the north-east, "left" is further along it.
    let a_far = ca.iter().map(|p| proj(*p)).max().unwrap();
    let b_near = cb.iter().map(|p| proj(*p)).min().unwrap();
    (b_near - a_far) as i64
}

fn new_building(w: &World, before: usize) -> Option<BuildingId> {
    (w.buildings.len() > before).then_some(BuildingId(before as u32))
}

pub fn run() -> PlacementReport {
    let mut rep = PlacementReport::default();
    let mut w = streets();
    let base = w.clone();
    let pose = first_pose(&w);

    // 1. A cottage facing the side street, its door joined to it.
    let n0 = w.buildings.len();
    let r = w.submit(at(pose));
    rep.log.push(format!(
        "Cottage at ({}, {}) facing ({}, {}): {}",
        metres(pose.front.x),
        metres(pose.front.y),
        pose.face.0,
        pose.face.1,
        r.clone().unwrap_or_else(|e| format!("refused: {e}"))
    ));
    let first = new_building(&w, n0);
    let mut detail = String::new();
    let mut ok = r.is_ok() && first.is_some();
    if let Some(b) = first {
        let f = footprint_of(&w, b);
        let c = f.corners();
        let front_d = [to_side_street(c[0]), to_side_street(c[1])];
        let back_d = [to_side_street(c[2]), to_side_street(c[3])];
        let door = w.buildings[b.index()].accesses[0];
        let door_node = w.accesses[door.index()].node;
        let county = w.accesses[0].node;
        let route = w.graph.route_open(door_node, county, Mode::Walk);
        let path = w
            .graph
            .edges
            .iter()
            .find(|e| !e.removed && (e.a == door_node || e.b == door_node))
            .map(|e| e.length_mm)
            .unwrap_or(0);
        ok &= f.turn.is_some()
            && front_d.iter().all(|d| (d - SETBACK_MM).abs() <= 1)
            && back_d.iter().all(|d| (d - SETBACK_MM - 9_000).abs() <= 1)
            && route.is_some()
            && (path - SETBACK_MM).abs() <= 1;
        detail = format!(
            "turned ({}); its front corners stand {} and {} from the middle of the side street, its back corners {} and {} (front 6 m, depth 9 m); its front path is {} long and the door has a walk to the county road ({})",
            if f.turn.is_some() { "true shape kept" } else { "NOT turned" },
            metres(front_d[0]),
            metres(front_d[1]),
            metres(back_d[0]),
            metres(back_d[1]),
            metres(path),
            route.map_or("none".to_string(), |r| metres(r.length_mm)),
        );
    }
    rep.push(
        "A cottage stands at thirty degrees facing its street, its door joined to it",
        ok,
        detail,
    );

    // 2. Next door, half a metre apart: the boxes overlap, the walls do not.
    let second_pose = Pose {
        front: along_by(pose.front, 8_000 + GAP_MM),
        face: pose.face,
    };
    let n1 = w.buildings.len();
    let r2 = w.submit(at(second_pose));
    let second = new_building(&w, n1);
    let (ok, detail) = match (first, second) {
        (Some(a), Some(b)) => {
            let (fa, fb) = (footprint_of(&w, a), footprint_of(&w, b));
            let boxes = box_overlap_m2(&fa, &fb);
            let gap = side_gap(&fa, &fb);
            (
                boxes > 0.0 && (gap - GAP_MM).abs() <= 2,
                format!(
                    "built ({}); their boxes overlap by {boxes:.1} m², which the old box test would have refused, but their walls are {} apart",
                    r2.clone().unwrap_or_default(),
                    metres(gap)
                ),
            )
        }
        _ => (false, format!("not built: {:?}", r2)),
    };
    rep.log.push(format!(
        "Second cottage {} along the street: {}",
        metres(8_000 + GAP_MM),
        r2.clone().unwrap_or_else(|e| format!("refused: {e}"))
    ));
    rep.push(
        "Turned neighbours half a metre apart are both built (exact shapes, not boxes)",
        ok,
        detail,
    );

    // 3. Wall to wall on the other side: a shared wall.
    let third_pose = Pose {
        front: along_by(pose.front, -8_000),
        face: pose.face,
    };
    let n2 = w.buildings.len();
    let r3 = w.submit(at(third_pose));
    let third = new_building(&w, n2);
    let (ok, detail) = match (first, third) {
        (Some(a), Some(c)) => {
            let gap = side_gap(&footprint_of(&w, c), &footprint_of(&w, a));
            (
                gap.abs() <= crate::geo::TOUCH_MM,
                format!(
                    "built ({}); the walls meet with {} between them (corners are whole millimetres; up to {} mm counts as one shared wall)",
                    r3.clone().unwrap_or_default(),
                    metres(gap),
                    crate::geo::TOUCH_MM
                ),
            )
        }
        _ => (false, format!("not built: {:?}", r3)),
    };
    rep.log.push(format!(
        "Third cottage wall to wall with the first: {}",
        r3.clone().unwrap_or_else(|e| format!("refused: {e}"))
    ));
    rep.push(
        "A turned cottage can share a wall with its neighbour",
        ok,
        detail,
    );

    // 4. Refusals: an overlap, across the high street, nonsense facings.
    let hash = w.state_hash();
    let n3 = w.buildings.len();
    let overlap = Pose {
        front: along_by(pose.front, 4_000),
        face: pose.face,
    };
    let pv = w.preview_building_at(COTTAGE, overlap);
    let r_over = w.submit(at(overlap));
    let across = Pose {
        front: m(200_000, -4_000),
        face: (1, -1),
    };
    let r_across = w.submit(at(across));
    let r_nil = w.submit(Command::PlaceBuildingAt {
        def: COTTAGE.into(),
        front: m(200_000, 30_000),
        face_x: 0,
        face_y: 0,
    });
    let r_big = w.submit(Command::PlaceBuildingAt {
        def: COTTAGE.into(),
        front: m(200_000, 30_000),
        face_x: 2_000_000_000,
        face_y: 1,
    });
    let said = |r: &Result<String, String>| r.clone().err().unwrap_or_else(|| "BUILT".into());
    let ok = !pv.ok
        && pv
            .reason
            .as_deref()
            .is_some_and(|x| x.starts_with("overlaps "))
        && r_over.as_ref().is_err_and(|e| e.starts_with("overlaps "))
        && r_across
            .as_ref()
            .is_err_and(|e| e.starts_with("would sit on "))
        && r_nil
            .as_ref()
            .is_err_and(|e| e.contains("must face some way"))
        && r_big.as_ref().is_err_and(|e| e.contains("too large"))
        && w.buildings.len() == n3;
    rep.push(
        "Overlaps, a cottage across the high street and nonsense facings are refused, and nothing is built",
        ok,
        format!(
            "half over the first cottage: \"{}\" (the preview said \"{}\"); across the high street: \"{}\"; facing nowhere: \"{}\"; facing with huge numbers: \"{}\"; buildings before {n3}, after {}",
            said(&r_over),
            pv.reason.clone().unwrap_or_default(),
            said(&r_across),
            said(&r_nil),
            said(&r_big),
            w.buildings.len()
        ),
    );
    let _ = hash;

    // 5. Facing south the new way is the old way.
    let mut old = base.clone();
    let mut new = base.clone();
    let spot = m(200_000, 8_000);
    let r_old = old.submit(Command::PlaceBuilding {
        def: COTTAGE.into(),
        front: spot,
        rot: 0,
    });
    let r_new = new.submit(Command::PlaceBuildingAt {
        def: COTTAGE.into(),
        front: spot,
        face_x: 0,
        face_y: -1,
    });
    let same = old.graph == new.graph
        && old.buildings == new.buildings
        && old.accesses == new.accesses
        && old.places == new.places
        && old.units == new.units;
    rep.push(
        "A cottage facing along an axis placed the new way is the same as the old quarter turn",
        r_old.is_ok() && r_new.is_ok() && same && new.graph.footprints.iter().all(|f| f.turn.is_none()),
        format!(
            "old: {}; new: {}; graph, buildings, doors and places {}; the new one keeps its facing on record ({} placement)",
            r_old.clone().unwrap_or_else(|e| e),
            r_new.clone().unwrap_or_else(|e| e),
            if same { "identical" } else { "DIFFER" },
            new.placement.placed.len()
        ),
    );

    // 6. Saved and loaded, then lived in.
    let s = w.save_string();
    let loaded = World::load_string(&s);
    let (ok, detail) = match loaded {
        Ok(mut l) => {
            let shapes = l.graph.footprints == w.graph.footprints;
            let h0 = (l.state_hash(), w.state_hash());
            let mut twin = w.clone();
            for x in [&mut l, &mut twin] {
                x.submit(Command::SetSettlement {
                    enabled: true,
                    max_households: u32::MAX,
                })
                .expect("settlement");
                x.run_until(x.tick + 2 * TICKS_PER_DAY);
            }
            let h1 = (l.state_hash(), twin.state_hash());
            let turned: Vec<BuildingId> = l
                .graph
                .footprints
                .iter()
                .filter(|f| f.turn.is_some())
                .map(|f| f.building)
                .collect();
            let lived = turned
                .iter()
                .filter(|b| l.residents.iter().any(|r| l.place(r.home).building == **b))
                .count();
            let bad = l.check_invariants();
            // The screenshot's world: on to midday.
            let mut noon = l.clone();
            noon.run_until(noon.tick + TICKS_PER_DAY / 2);
            rep.panel_save = noon.save_string();
            (
                shapes && h0.0 == h0.1 && h1.0 == h1.1 && lived == turned.len() && bad.is_empty(),
                format!(
                    "true shapes {} after loading; hash {:016x} both; two days on with newcomers: loaded {:016x}, unsaved twin {:016x}; {lived} of {} turned cottages lived in; invariants: {}",
                    if shapes { "the same" } else { "CHANGED" },
                    h0.0,
                    h1.0,
                    h1.1,
                    turned.len(),
                    if bad.is_empty() { "clean".to_string() } else { bad.join("; ") }
                ),
            )
        }
        Err(e) => (false, format!("did not load: {e}")),
    };
    rep.push(
        "Turned cottages keep their shape through a save, are lived in, and run on exactly as an unsaved twin",
        ok,
        detail,
    );

    // 7. Undo and redo, step by step.
    let mut u = base.clone();
    let mut hist = EditHistory::new();
    let h0 = u.state_hash();
    let step = hist.submit(&mut u, at(pose));
    let h1 = u.state_hash();
    rep.step_bytes = u.save_string().len();
    let road = hist.submit(
        &mut u,
        Command::BuildRoad {
            a: m(200_000, 0),
            b: m(200_000, 60_000),
            kind: EdgeKind::Street,
            bend: None,
            raised: false,
        },
    );
    let h2 = u.state_hash();
    let refused = hist.submit(&mut u, at(pose));
    let h2r = u.state_hash();
    let third_step = hist.submit(
        &mut u,
        Command::PlaceBuilding {
            def: COTTAGE.into(),
            front: m(206_000, 30_000),
            rot: 3,
        },
    );
    let h3 = u.state_hash();
    let mut said_undo = vec![];
    let mut hashes = vec![];
    for _ in 0..3 {
        said_undo.push(
            hist.undo(&mut u)
                .unwrap_or_else(|e| format!("refused: {e}")),
        );
        hashes.push(u.state_hash());
    }
    let none_left = hist.undo(&mut u);
    let r1 = hist.redo(&mut u);
    let hr1 = u.state_hash();
    let r2b = hist.redo(&mut u);
    let hr2 = u.state_hash();
    rep.edits.extend(said_undo.iter().cloned());
    rep.edits.push(format!(
        "Undo again: {}",
        none_left.clone().err().unwrap_or_default()
    ));
    rep.edits
        .push(r1.clone().unwrap_or_else(|e| format!("refused: {e}")));
    rep.edits
        .push(r2b.clone().unwrap_or_else(|e| format!("refused: {e}")));
    let ok = step.is_ok()
        && road.is_ok()
        && refused.is_err()
        && third_step.is_ok()
        && hashes == vec![h2r, h1, h0]
        && none_left.is_err()
        && r1.is_ok()
        && r2b.is_ok()
        && hr1 == h1
        && hr2 == h2
        && h3 != h2r
        && u.check_invariants().is_empty();
    rep.push(
        "Undo takes builds back one by one to exactly the world before; redo builds them again exactly",
        ok,
        format!(
            "a cottage, a road (and a refused cottage), a cottage: undo three times gives hashes {:016x}, {:016x}, {:016x} (expected the world after the road with its refusal, after the first cottage, before anything); a fourth undo says \"{}\"; redo twice gives the world after the cottage ({}) and after the road ({}); one undo step here keeps {} KB",
            hashes[0],
            hashes[1],
            hashes[2],
            none_left.err().unwrap_or_default(),
            if hr1 == h1 { "same" } else { "DIFFERENT" },
            if hr2 == h2 { "same" } else { "DIFFERENT" },
            rep.step_bytes / 1024
        ),
    );

    // 8. Nudge and turn the building just placed.
    let mut n = base.clone();
    let mut hist = EditHistory::new();
    let p = first_pose(&n);
    hist.submit(&mut n, at(p)).expect("first cottage");
    let b = BuildingId(n.buildings.len() as u32 - 1);
    let f0 = footprint_of(&n, b);
    let r_nudge = hist.amend(&mut n, |c| nudged(c, 100, 0));
    let f1 = footprint_of(&n, b);
    let moved = (0..4)
        .map(|i| {
            (
                f1.corners()[i].x - f0.corners()[i].x,
                f1.corners()[i].y - f0.corners()[i].y,
            )
        })
        .collect::<Vec<_>>();
    // A degree to the left: the facing turned by 87 in 5000 (0.997 degrees).
    let r_turn = hist.amend(&mut n, |c| match c {
        Command::PlaceBuildingAt {
            def,
            front,
            face_x,
            face_y,
        } => Some(Command::PlaceBuildingAt {
            def: def.clone(),
            front: *front,
            face_x: face_x * 5_000 - face_y * 87,
            face_y: face_y * 5_000 + face_x * 87,
        }),
        _ => None,
    });
    let f2 = footprint_of(&n, b);
    let placed = n
        .journal
        .iter()
        .filter(|j| j.accepted && j.command.placed_def().is_some())
        .count();
    let one_degree = {
        let c = f2.corners();
        let o = f1.corners();
        let ang = |p: PosMm, q: PosMm| ((q.y - p.y) as f64).atan2((q.x - p.x) as f64);
        (ang(c[0], c[1]) - ang(o[0], o[1])).to_degrees()
    };
    rep.edits.push(format!(
        "Nudged 10 cm east: {}",
        r_nudge.clone().unwrap_or_else(|e| format!("refused: {e}"))
    ));
    rep.edits.push(format!(
        "Turned a degree: {}",
        r_turn.clone().unwrap_or_else(|e| format!("refused: {e}"))
    ));
    let ok = r_nudge.is_ok()
        && moved.iter().all(|d| *d == (100, 0))
        && r_turn.is_ok()
        && (one_degree - 1.0).abs() < 0.01
        && n.buildings.len() == b.index() + 1
        && placed == 1
        && n.check_invariants().is_empty();
    rep.push(
        "A cottage just placed can be nudged by 10 cm and turned by a degree, and stays one cottage",
        ok,
        format!(
            "every corner moved by {:?} mm; then turned {one_degree:.3} degrees; still {} buildings, and the journal holds one placing of it (the last)",
            moved[0],
            n.buildings.len()
        ),
    );

    // 9. Once the clock moves, or anything else changes, no undo.
    let mut t = base.clone();
    let mut hist = EditHistory::new();
    hist.submit(&mut t, at(pose)).expect("cottage");
    t.run_until(t.tick + 1);
    let h = t.state_hash();
    let late = hist.undo(&mut t);
    let after_late = t.state_hash();
    let mut o = base.clone();
    let mut hist2 = EditHistory::new();
    hist2.submit(&mut o, at(pose)).expect("cottage");
    o.submit(Command::SetSettlement {
        enabled: true,
        max_households: 3,
    })
    .expect("settlement");
    let other = hist2.undo(&mut o);
    rep.edits.push(format!(
        "Undo after a second of time: {}",
        late.clone().err().unwrap_or_else(|| "UNDONE".into())
    ));
    rep.push(
        "Undo never rewinds the clock or reaches past another change",
        late.is_err() && h == after_late && other.is_err() && hist.undo_len() == 0,
        format!(
            "one second after building: \"{}\" (the world untouched); after turning settlement on: \"{}\"",
            late.err().unwrap_or_else(|| "UNDONE".into()),
            other.err().unwrap_or_else(|| "UNDONE".into())
        ),
    );

    // 10. Every world above is sound.
    let bad: Vec<String> = [&w, &u, &n, &t, &new, &old]
        .iter()
        .flat_map(|x| x.check_invariants())
        .collect();
    rep.push(
        "Invariants hold in every world here (each turned footprint matches its record)",
        bad.is_empty(),
        if bad.is_empty() {
            "clean".to_string()
        } else {
            bad.join("; ")
        },
    );
    rep
}

pub fn markdown(rep: &PlacementReport, build: &str, wall: &str) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "# Section 50: place a building at any angle, nudge it, undo and redo\n\nBuild: {build}. Wall time: {wall}.\n\n"
    ));
    s.push_str("T-02 (G3, part 1) and SYS-03 \"Plop\": a building can be placed at any angle and nudged precisely, its true shape is checked (not a box), and builds can be undone and redone while time stands still. Run it: `cargo run --release -p ec_headless -- placement`.\n\n");
    s.push_str(&format!(
        "## Checks: {} of {}\n\n",
        rep.checks.iter().filter(|c| c.pass).count(),
        rep.checks.len()
    ));
    for c in &rep.checks {
        s.push_str(&format!(
            "- **{}** {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    s.push_str("\n## What was placed\n\n");
    for l in &rep.log {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str("\n## Undo, redo and nudges, as the player sees them\n\n");
    for l in &rep.edits {
        s.push_str(&format!("- {l}\n"));
    }
    s
}
