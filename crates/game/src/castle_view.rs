//! Castles in the view (Section 58, T-03): the map's ruin and castles built
//! from pieces, drawn as they stand: old stone darker, new stone paler,
//! roofs on what has them, battlements on top, and an orange ring round
//! anything unsafe. The castle panel shows its survey, its record and the
//! restoration plan's preview; the castle tool lays out pieces.
//!
//! Keys: 5 takes up the castle tool (again: the next kind of piece); a
//! tower is one click, battlements a click on the piece they go on, any
//! other piece two clicks (its door end, then its far end). [ and ] make
//! the next piece lower or higher, Shift+[ and Shift+] narrower or wider.
//! Enter builds the pieces laid out; with a castle's panel open they are
//! added to it. On a castle's panel: 5 drafts a restoration plan (again:
//! the next plan), Shift+5 begins it, Ctrl+Shift+5 does it at once
//! (Creative).

use bevy::prelude::*;
use ec_sim::castle::{Castle, Job, Kind, Plan, Spec, Work};
use ec_sim::landmark::Use;
use ec_sim::world::World as SimWorld;
use ec_sim_core::PosMm;

/// Old stone, new stone, roofs, and the ring round anything unsafe.
pub const OLD_STONE: Color = Color::srgb(0.42, 0.40, 0.37);
pub const NEW_STONE: Color = Color::srgb(0.88, 0.80, 0.62);
pub const ROOF: Color = Color::srgb(0.30, 0.31, 0.34);
pub const UNSAFE: Color = Color::srgb(1.0, 0.45, 0.05);
pub const DRAFT: Color = Color::srgb(0.95, 0.85, 0.2);

/// Default (width, height) of each kind of piece, in `Kind::ALL` order.
pub const SIZES: [(i64, i64); 6] = [
    (12_000, 18_000),
    (8_000, 12_000),
    (2_500, 8_000),
    (12_000, 12_000),
    (8_000, 9_000),
    (0, 1_800),
];

fn v3(p: PosMm, y: f32) -> Vec3 {
    Vec3::new(p.x as f32 / 1000.0, y, -(p.y as f32) / 1000.0)
}

/// The castle and piece under `c`, if any.
pub fn piece_at(w: &SimWorld, c: PosMm) -> Option<(u32, usize)> {
    w.castles.list.iter().find_map(|k| {
        let specs: Vec<Spec> = k.pieces.iter().map(|p| p.spec.clone()).collect();
        draft_at(&specs, c).map(|i| (k.id, i))
    })
}

/// The castle a laid-out draft joins, if any: one of its pieces ends in
/// one of the castle's, or one of the castle's ends in one of its. Enter
/// adds the draft to that castle; otherwise it builds a new one.
pub fn draft_target(w: &SimWorld, draft: &[Spec]) -> Option<u32> {
    let inside = |s: &Spec, p: PosMm| s.footprint().is_some_and(|f| f.contains(p));
    w.castles
        .list
        .iter()
        .find(|k| {
            draft
                .iter()
                .filter(|d| d.kind != Kind::Battlements)
                .any(|d| {
                    k.pieces
                        .iter()
                        .filter(|p| p.spec.kind != Kind::Battlements)
                        .any(|p| {
                            inside(&p.spec, d.a)
                                || inside(&p.spec, d.b)
                                || inside(d, p.spec.a)
                                || inside(d, p.spec.b)
                        })
                })
        })
        .map(|k| k.id)
}

/// Walls end inside towers and gatehouses, and battlements sit on their
/// piece: where footprints share ground, the piece a player means wins.
fn pick_rank(k: Kind) -> u8 {
    match k {
        Kind::Wall => 1,
        Kind::Battlements => 2,
        _ => 0,
    }
}

/// The piece of the laid-out draft under `c`.
pub fn draft_at(draft: &[Spec], c: PosMm) -> Option<usize> {
    draft
        .iter()
        .enumerate()
        .filter(|(_, s)| s.footprint().is_some_and(|f| f.contains(c)))
        .min_by_key(|(i, s)| (pick_rank(s.kind), *i))
        .map(|(i, _)| i)
}

/// A changing number for what the view shows: redrawn when it changes.
pub fn signature(w: &SimWorld) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut mix = |x: i64| {
        h ^= x as u64;
        h = h.wrapping_mul(0x100_0000_01b3);
    };
    for c in &w.castles.list {
        mix(c.id as i64);
        for p in &c.pieces {
            mix(p.old_mm);
            mix(p.new_mm);
            mix(p.roofed as i64 + 2 * p.unsafe_ as i64);
            mix(p.spec.a.x ^ p.spec.b.y);
        }
    }
    h
}

/// The restoration plans the 5 key goes through on a castle's panel.
pub const PLANS: [&str; 3] = [
    "make it safe as a ruin",
    "make it safe, and restore the keep and the gatehouse with their battlements",
    "restore it whole",
];

/// Plan `n` for castle `c`: only the work each piece can take.
pub fn plan_for(c: &Castle, n: usize) -> Plan {
    let jobs = c
        .pieces
        .iter()
        .enumerate()
        .filter_map(|(i, p)| {
            let key = matches!(p.spec.kind, Kind::Keep | Kind::Gatehouse)
                || p.spec.on.is_some_and(|o| {
                    matches!(c.pieces[o as usize].spec.kind, Kind::Keep | Kind::Gatehouse)
                });
            let want = match n % PLANS.len() {
                0 => Work::Consolidate,
                1 if key => Work::Restore,
                1 => Work::Consolidate,
                _ => Work::Restore,
            };
            // Only what it can take: nothing to make safe on a lost piece.
            let work = [want, Work::Repair, Work::Consolidate]
                .into_iter()
                .filter(|w| *w <= want)
                .find(|w| ec_sim::castle::estimate(c, i, *w).total_p() > 0)?;
            Some(Job {
                piece: i as u32,
                work,
            })
        })
        .collect();
    Plan {
        castle: c.id,
        jobs,
        instant: false,
    }
}

/// A phase line names every piece it touches; on the panel a count is
/// enough (the survey above already lists the pieces).
fn short_phase(l: &str) -> String {
    let phase = ["Making safe:", "Repairs:", "Restoring:"]
        .iter()
        .any(|p| l.starts_with(p));
    match l.split_once(" days: ").or_else(|| l.split_once(" day: ")) {
        Some((head, list)) if phase => {
            let n = list.split(", ").count();
            let unit = if head.ends_with(" 1") { "day" } else { "days" };
            format!("{head} {unit}, {n} piece{}", if n == 1 { "" } else { "s" })
        }
        _ => l.to_string(),
    }
}

/// What a castle would reopen as (Alt+5 on its panel), worked out once when
/// asked: the castle, which use, and the preview's lines or why it cannot.
#[derive(Clone, Debug, PartialEq)]
pub struct ReopenPreview {
    pub castle: u32,
    pub n: usize,
    pub lines: Result<Vec<String>, String>,
}

impl ReopenPreview {
    pub fn new(w: &SimWorld, castle: u32, n: usize) -> ReopenPreview {
        let u = Use::ALL[n % Use::ALL.len()];
        ReopenPreview {
            castle,
            n,
            lines: w.reopen_preview(castle, u, u.usual_admission_p()),
        }
    }

    pub fn opening(&self) -> Use {
        Use::ALL[self.n % Use::ALL.len()]
    }
}

/// The castle panel: the survey, the latest of its record, the plan's
/// preview, and the keys.
pub fn castle_text(
    w: &SimWorld,
    id: u32,
    plan: Option<(&Plan, usize)>,
    reopen: Option<&ReopenPreview>,
) -> String {
    let mut s = String::new();
    let survey = w.castle_survey(id);
    if let Some(head) = survey.first() {
        s.push_str(head);
        s.push('\n');
    }
    // One short line a piece; the costs are in the plan's preview.
    if let Some(c) = w.castles.list.get(id as usize) {
        for p in &c.pieces {
            let mut l = format!(
                " {}: {}, {:.1} of {:.1} m",
                p.spec.name,
                p.state().label(),
                p.standing_mm() as f64 / 1000.0,
                p.spec.height_mm as f64 / 1000.0
            );
            if p.new_mm > 0 {
                l.push_str(&format!(" ({:.1} m new)", p.new_mm as f64 / 1000.0));
            }
            if p.unsafe_ {
                l.push_str(", UNSAFE");
            }
            s.push_str(&l);
            s.push('\n');
        }
    }
    for l in survey
        .iter()
        .filter(|l| l.starts_with("Way in") || l.starts_with("Uses") || l.starts_with("Works"))
    {
        s.push_str(l);
        s.push('\n');
    }
    // Open to visitors (Section 59): who is there, what it has earned.
    let open = w.opening_of(id).is_some();
    for l in w.landmark_lines(id) {
        s.push_str(&format!("{l}\n"));
    }
    if open {
        s.push_str("[ ] admission £1 lower or higher\n");
        // Markets and fêtes in its grounds (Section 68).
        if let Some(o) = w.opening_of(id) {
            for l in crate::calendar_view::panel_lines(w, o.place) {
                s.push_str(&format!("{l}\n"));
            }
        }
    }
    let choosing = reopen.filter(|r| r.castle == id && !open);
    if let Some(r) = choosing {
        s.push_str(&format!(
            "REOPEN: as {} (Alt+5 the next use, Alt+Shift+5 reopens it):\n",
            r.opening().label()
        ));
        match &r.lines {
            Ok(lines) => {
                for l in lines {
                    s.push_str(&format!(" {l}\n"));
                }
            }
            Err(e) => s.push_str(&format!(" Cannot reopen so: {e}\n")),
        }
    }
    let hist = w.castle_history(id);
    let planning = plan.is_some_and(|(p, _)| p.castle == id);
    // While a plan or a reopening is shown its preview takes the room; the
    // record returns when it is put away (Esc). Once open, the latest two.
    let hist = if planning || choosing.is_some() {
        Vec::new()
    } else {
        hist
    };
    if !hist.is_empty() {
        s.push_str("Record:\n");
    }
    let (first, last) = if open { (0, 2) } else { (2, 3) };
    for (i, l) in hist.iter().enumerate() {
        if i < first || i + last >= hist.len() {
            s.push_str(&format!(" {l}\n"));
        } else if i == first {
            s.push_str(" ...\n");
        }
    }
    match plan.filter(|(p, _)| p.castle == id) {
        Some((p, n)) => {
            s.push_str(&format!(
                "PLAN: {} (5 the next plan, Shift+5 begins it, Ctrl+Shift+5 at once in Creative):\n",
                PLANS[n % PLANS.len()]
            ));
            let pv = w.restoration_preview(p);
            for (i, l) in pv.lines.iter().enumerate() {
                // The first line names the castle again: the header has it.
                let l = match l.split_once("): ") {
                    Some((_, rest)) if i == 0 => format!("In all: {rest}"),
                    _ => short_phase(l),
                };
                if !l.starts_with("Its record keeps") {
                    s.push_str(&format!(" {l}\n"));
                }
            }
            if let Some(r) = pv.refusal {
                s.push_str(&format!(" Cannot go ahead: {r}\n"));
            }
        }
        None if open => s.push_str("5 a restoration plan to preview\n"),
        None => s.push_str(
            "5 a restoration plan to preview; Alt+5 reopen it to visitors; the castle tool (5 away from a castle) adds pieces\n",
        ),
    }
    s
}

/// What the castle tool will lay next.
pub fn tool_words(k: usize, size: (i64, i64), first: bool) -> String {
    let kind = Kind::ALL[k % Kind::ALL.len()];
    let how = match kind {
        Kind::Tower => "click where it stands".to_string(),
        Kind::Battlements => "click the piece they go on".to_string(),
        _ if first => "click where its far end goes".to_string(),
        _ => "click its door end (a wall: either end)".to_string(),
    };
    let size = match kind {
        Kind::Battlements => format!("{:.1} m high", size.1 as f64 / 1000.0),
        Kind::Tower => format!(
            "{:.1} m across, {:.1} m high",
            size.0 as f64 / 1000.0,
            size.1 as f64 / 1000.0
        ),
        Kind::Wall => format!(
            "{:.1} m thick, {:.1} m high",
            size.0 as f64 / 1000.0,
            size.1 as f64 / 1000.0
        ),
        _ => format!(
            "{:.1} m wide, {:.1} m high",
            size.0 as f64 / 1000.0,
            size.1 as f64 / 1000.0
        ),
    };
    format!(
        "Castle tool: a {} ({size}): {how}; [ ] height, Shift+[ ] width, Enter builds, 5 the next piece",
        kind.label()
    )
}

/// The draft's outlines, and the first click of a two-click piece.
pub fn draw_draft(gizmos: &mut Gizmos, draft: &[Spec], first: Option<PosMm>) {
    for s in draft {
        if let Some(q) = s.quad() {
            for i in 0..4 {
                gizmos.line(v3(q[i], 0.3), v3(q[(i + 1) % 4], 0.3), DRAFT);
            }
            gizmos.line(v3(s.a, 0.3), v3(s.a, s.height_mm as f32 / 1000.0), DRAFT);
        }
    }
    if let Some(p) = first {
        gizmos.sphere(Isometry3d::from_translation(v3(p, 0.6)), 0.8, DRAFT);
    }
}

/// An orange ring round each unsafe piece.
pub fn draw_unsafe(gizmos: &mut Gizmos, w: &SimWorld) {
    for c in &w.castles.list {
        for p in c.pieces.iter().filter(|p| p.unsafe_) {
            if let Some(f) = p.spec.footprint() {
                let g = f.grown(1_500).corners();
                for i in 0..4 {
                    gizmos.line(v3(g[i], 1.0), v3(g[(i + 1) % 4], 1.0), UNSAFE);
                }
            }
        }
    }
}

/// One box to draw: its centre, size and turn, and its colour.
pub struct Block {
    pub centre: Vec3,
    pub size: Vec3,
    pub yaw: f32,
    pub round: bool,
    pub colour: Color,
}

/// The blocks a castle is drawn with.
pub fn blocks(c: &Castle) -> Vec<Block> {
    let mut out = Vec::new();
    for p in &c.pieces {
        let s = &p.spec;
        let old = p.old_mm as f32 / 1000.0;
        let new = p.new_mm as f32 / 1000.0;
        let (len, wid) = (s.len_mm() as f32 / 1000.0, s.width_mm as f32 / 1000.0);
        let yaw = ((s.b.y - s.a.y) as f32).atan2((s.b.x - s.a.x) as f32);
        let mid = s.centre();
        let mut stack = |y0: f32, h: f32, colour: Color| {
            if h <= 0.0 {
                return;
            }
            let (size, round, at) = match s.kind {
                Kind::Tower => (Vec3::new(wid, h, wid), true, s.a),
                _ => (Vec3::new(len, h, wid), false, mid),
            };
            out.push(Block {
                centre: v3(at, y0 + h / 2.0),
                size,
                yaw,
                round,
                colour,
            });
        };
        match s.kind {
            Kind::Battlements => {
                let Some(under) = s.on.and_then(|o| c.pieces.get(o as usize)) else {
                    continue;
                };
                let top = under.standing_mm() as f32 / 1000.0;
                for b in merlons(&under.spec, p.standing_mm(), p.old_mm, top) {
                    out.push(b);
                }
            }
            _ => {
                stack(0.0, old, OLD_STONE);
                stack(old, new, NEW_STONE);
                if p.roofed && p.full() {
                    let top = (p.standing_mm() as f32) / 1000.0;
                    let pitched = s.kind == Kind::Hall;
                    let h = if pitched { 2.5 } else { 0.4 };
                    let (size, round, at) = match s.kind {
                        Kind::Tower => (Vec3::new(wid * 0.9, h, wid * 0.9), true, s.a),
                        _ => (Vec3::new(len * 0.96, h, wid * 0.96), false, mid),
                    };
                    out.push(Block {
                        centre: v3(at, top + h / 2.0 + 0.05),
                        size,
                        yaw,
                        round,
                        colour: ROOF,
                    });
                }
            }
        }
    }
    out
}

/// Merlons along the top of a piece: 0.6 m stones every 1.2 m.
fn merlons(s: &Spec, standing: i64, old: i64, top: f32) -> Vec<Block> {
    let mut v = Vec::new();
    if standing <= 0 {
        return v;
    }
    let h = standing as f32 / 1000.0;
    let colour = if old >= standing {
        OLD_STONE
    } else {
        NEW_STONE
    };
    let mut edge = |a: Vec3, b: Vec3| {
        let d = b - a;
        let len = d.length();
        let n = (len / 1.2).floor() as i32;
        let yaw = (-d.z).atan2(d.x);
        for k in 0..n {
            let at = a + d * ((k as f32 + 0.25) / n.max(1) as f32);
            v.push(Block {
                centre: Vec3::new(at.x, top + h / 2.0, at.z),
                size: Vec3::new(0.6, h, 0.6),
                yaw,
                round: false,
                colour,
            });
        }
    };
    match s.kind {
        Kind::Tower => {
            let r = s.width_mm as f32 / 2000.0;
            let c = v3(s.a, 0.0);
            let n = ((std::f32::consts::TAU * r) / 1.2).floor().max(6.0) as i32;
            for k in 0..n {
                let t = k as f32 / n as f32 * std::f32::consts::TAU;
                v.push(Block {
                    centre: Vec3::new(c.x + r * t.cos(), top + h / 2.0, c.z + r * t.sin()),
                    size: Vec3::new(0.6, h, 0.6),
                    yaw: -t,
                    round: false,
                    colour,
                });
            }
        }
        Kind::Wall => {
            // Along its outer face.
            if let Some(q) = s.quad() {
                edge(v3(q[0], 0.0), v3(q[1], 0.0));
            }
        }
        _ => {
            if let Some(q) = s.quad() {
                for i in 0..4 {
                    edge(v3(q[i], 0.0), v3(q[(i + 1) % 4], 0.0));
                }
            }
        }
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use ec_sim::castle_report::{ruin_world, RUIN_AT};
    use ec_sim::playtest::Preset;

    #[test]
    fn the_ruin_is_drawn_old_stone_with_no_roofs_and_a_restored_keep_new_on_old() {
        let mut w = ruin_world(Preset::Creative);
        let c = &w.castles.list[0];
        let b = blocks(c);
        assert!(b.iter().all(|x| x.colour != ROOF), "no roofs on the ruin");
        assert!(b.iter().all(|x| x.colour == OLD_STONE));
        let sig = signature(&w);
        let mut p = plan_for(&w.castles.list[0], 1);
        p.instant = true;
        w.submit(ec_sim::world::Command::RestoreCastle { plan: p })
            .expect("at once");
        assert_ne!(signature(&w), sig);
        let b = blocks(&w.castles.list[0]);
        assert!(b.iter().any(|x| x.colour == ROOF));
        assert!(b.iter().any(|x| x.colour == NEW_STONE));
        // The keep: 15.4 m of old stone under 4.6 m of new.
        let keep: Vec<&Block> = b
            .iter()
            .filter(|x| (x.size.x - 14.0).abs() < 0.01 && (x.size.z - 16.0).abs() < 0.01)
            .collect();
        assert_eq!(keep.len(), 2, "old and new");
        assert!((keep[0].size.y - 15.4).abs() < 0.01);
        assert!((keep[1].size.y - 4.6).abs() < 0.01);
        assert_eq!(piece_at(&w, RUIN_AT), None, "the courtyard is open");
        assert_eq!(
            piece_at(&w, PosMm::new(RUIN_AT.x, RUIN_AT.y - 20_000, 0)),
            Some((0, 9)),
            "the gatehouse"
        );
    }

    #[test]
    fn each_plan_takes_only_the_work_each_piece_can_take() {
        let w = ruin_world(Preset::Management);
        let c = &w.castles.list[0];
        for n in 0..PLANS.len() {
            let p = plan_for(c, n);
            let pv = w.restoration_preview(&p);
            // Management cannot afford the whole; the others go ahead.
            if n == 2 {
                assert!(pv
                    .refusal
                    .as_deref()
                    .is_some_and(|r| r.contains("cannot afford it")));
            } else {
                assert!(pv.refusal.is_none(), "{n}: {:?}", pv.refusal);
            }
        }
        // No work on what is lost, but for restoring.
        let safe = plan_for(c, 0);
        assert!(!safe.jobs.iter().any(|j| j.piece == 11 || j.piece == 12));
    }
}
