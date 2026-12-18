//! The masterplan in the game (Section 67): while planning (Ctrl+P), the
//! roads, buildings and zoned frontage the tools draw go on the plan
//! instead of the map. Drafts are drawn as blue outlines with a cross
//! through each building (the group chosen in yellow), so the plan never
//! looks like what is built; kept land is outlined always and, while
//! planning, hatched with its own pattern (green belt one way, land kept
//! free both ways, conservation areas level), so the kinds can be told
//! apart without colour. Placeholder look: lines only.

use bevy::prelude::*;
use ec_sim::construction::road_points;
use ec_sim::masterplan::{self, PlanPreview, ReserveKind, PHASES};
use ec_sim::world::Command;
use ec_sim::World as SimWorld;
use ec_sim_core::PosMm;

/// Planning: the phase and group new drafts go in (group 0: a new one),
/// and the preview last asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanUi {
    pub phase: u32,
    pub group: u32,
    pub preview: Option<Previewed>,
}

impl Default for PlanUi {
    fn default() -> Self {
        PlanUi {
            phase: 1,
            group: 0,
            preview: None,
        }
    }
}

/// A preview, and what the plan was when it was made: Enter builds the
/// phase only if the plan and the day are still what was previewed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Previewed {
    pub phase: u32,
    pub day: u64,
    pub draft: masterplan::Draft,
    pub preview: PlanPreview,
}

impl PlanUi {
    /// Is the preview still for this plan, this phase and this day?
    pub fn fresh(&self, w: &SimWorld) -> bool {
        self.preview.as_ref().is_some_and(|p| {
            p.phase == self.phase
                && p.day == ec_sim_core::time::day_of(w.tick)
                && p.draft == w.masterplan.draft
        })
    }
}

pub fn kind_of(i: usize) -> ReserveKind {
    ReserveKind::ALL[i % ReserveKind::ALL.len()]
}

/// The phase after (or before) `p`, round from 9 to 1.
pub fn step_phase(p: u32, up: bool) -> u32 {
    match (up, p) {
        (true, p) if p >= PHASES => 1,
        (true, p) => p + 1,
        (false, p) if p <= 1 => PHASES,
        (false, p) => p - 1,
    }
}

/// The next group with anything in it after `g` (built groups too: they
/// can be copied as templates), then 0 (a new group), then round again.
pub fn next_group(w: &SimWorld, g: u32) -> u32 {
    let d = &w.masterplan.draft;
    let open: Vec<u32> = d
        .groups
        .iter()
        .filter(|x| d.items.iter().any(|i| i.group == x.id))
        .map(|x| x.id)
        .collect();
    match open.iter().position(|x| *x == g) {
        Some(i) if i + 1 < open.len() => open[i + 1],
        Some(_) => 0,
        None if g == 0 => open.first().copied().unwrap_or(0),
        None => open.iter().copied().find(|x| *x > g).unwrap_or(0),
    }
}

/// The point a group is copied from: the sim's pivot of the points of
/// everything in it, built or not (a copy takes the whole group).
pub fn group_pivot(w: &SimWorld, g: u32) -> Option<PosMm> {
    let pts: Vec<PosMm> = w
        .masterplan
        .draft
        .items
        .iter()
        .filter(|i| i.group == g)
        .flat_map(|i| masterplan::points(&i.work))
        .collect();
    (!pts.is_empty()).then(|| masterplan::pivot(&pts))
}

/// The live kept land under a point (the last drawn, if they overlap).
pub fn reserve_at(w: &SimWorld, p: PosMm) -> Option<u32> {
    w.masterplan
        .draft
        .reserves
        .iter()
        .rev()
        .find(|r| r.live() && masterplan::inside(&r.area, p))
        .map(|r| r.id)
}

/// The lines a draft is drawn with.
pub fn draft_lines(w: &SimWorld, c: &Command) -> Vec<(PosMm, PosMm)> {
    match c {
        Command::BuildRoad {
            a, b, bend, raised, ..
        } => road_points(*a, *b, *bend, *raised)
            .windows(2)
            .map(|s| (s[0], s[1]))
            .collect(),
        Command::PlaceBuilding { .. }
        | Command::PlaceBuildingAt { .. }
        | Command::PlaceBuildingFree { .. } => {
            let (Command::PlaceBuilding { def, .. }
            | Command::PlaceBuildingAt { def, .. }
            | Command::PlaceBuildingFree { def, .. }) = c
            else {
                return vec![];
            };
            let Some(pose) = crate::placing::pose_of(c) else {
                return vec![];
            };
            let Some(d) = w.find_def(def) else {
                return vec![];
            };
            let q = pose.corners(&d);
            let mut v: Vec<(PosMm, PosMm)> = (0..4).map(|i| (q[i], q[(i + 1) % 4])).collect();
            // A cross through it: planned, not built.
            v.push((q[0], q[2]));
            v.push((q[1], q[3]));
            v
        }
        Command::ZoneFrontage { a, b, .. } => {
            // The frontage, with a short post at each end.
            let (dx, dy) = ((b.x - a.x) as f64, (b.y - a.y) as f64);
            let len = (dx * dx + dy * dy).sqrt().max(1.0);
            let (nx, ny) = (
                (-dy / len * 3_000.0).round() as i64,
                (dx / len * 3_000.0).round() as i64,
            );
            let post = |p: PosMm| {
                (
                    PosMm::new(p.x - nx, p.y - ny, 0),
                    PosMm::new(p.x + nx, p.y + ny, 0),
                )
            };
            vec![(*a, *b), post(*a), post(*b)]
        }
        _ => vec![],
    }
}

/// Stripes across an outline, `spacing_mm` apart, at `angle` (radians
/// from east): the pieces of each stripe inside it.
pub fn hatch(area: &[PosMm], angle: f64, spacing_mm: f64) -> Vec<(PosMm, PosMm)> {
    let n = area.len();
    if n < 3 || spacing_mm <= 0.0 {
        return vec![];
    }
    let (dx, dy) = (angle.cos(), angle.sin());
    let (nx, ny) = (-dy, dx);
    let proj = |p: PosMm, ux: f64, uy: f64| p.x as f64 * ux + p.y as f64 * uy;
    let (lo, hi) = area.iter().fold((f64::MAX, f64::MIN), |(lo, hi), p| {
        let s = proj(*p, nx, ny);
        (lo.min(s), hi.max(s))
    });
    // At most 400 stripes: wider land gets them further apart.
    let spacing_mm = spacing_mm.max((hi - lo) / 400.0);
    let mut out = Vec::new();
    let mut s = lo + spacing_mm / 2.0;
    let mut guard = 0;
    while s < hi && guard < 401 {
        guard += 1;
        let mut cuts: Vec<(f64, f64, f64)> = Vec::new();
        for i in 0..n {
            let (a, b) = (area[i], area[(i + 1) % n]);
            let (sa, sb) = (proj(a, nx, ny) - s, proj(b, nx, ny) - s);
            if (sa < 0.0) != (sb < 0.0) {
                let t = sa / (sa - sb);
                let x = a.x as f64 + (b.x - a.x) as f64 * t;
                let y = a.y as f64 + (b.y - a.y) as f64 * t;
                cuts.push((x * dx + y * dy, x, y));
            }
        }
        cuts.sort_by(|p, q| p.0.total_cmp(&q.0));
        for pair in cuts.chunks(2) {
            if let [p, q] = pair {
                out.push((
                    PosMm::new(p.1.round() as i64, p.2.round() as i64, 0),
                    PosMm::new(q.1.round() as i64, q.2.round() as i64, 0),
                ));
            }
        }
        s += spacing_mm;
    }
    out
}

/// The hatching of a kind of kept land: its own pattern.
pub fn pattern(area: &[PosMm], kind: ReserveKind) -> Vec<(PosMm, PosMm)> {
    use std::f64::consts::FRAC_PI_4;
    match kind {
        ReserveKind::GreenBelt => hatch(area, FRAC_PI_4, 12_000.0),
        ReserveKind::Kept => {
            let mut v = hatch(area, FRAC_PI_4, 12_000.0);
            v.extend(hatch(area, -FRAC_PI_4, 12_000.0));
            v
        }
        ReserveKind::Conservation => hatch(area, 0.0, 8_000.0),
    }
}

pub fn reserve_colour(kind: ReserveKind) -> Color {
    match kind {
        ReserveKind::GreenBelt => Color::srgb(0.2, 0.75, 0.25),
        ReserveKind::Kept => Color::srgb(0.95, 0.6, 0.15),
        ReserveKind::Conservation => Color::srgb(0.7, 0.45, 0.9),
    }
}

pub const DRAFT: Color = Color::srgb(0.35, 0.55, 1.0);
pub const CHOSEN: Color = Color::srgb(1.0, 0.9, 0.2);

fn at(p: PosMm, y: f32) -> Vec3 {
    Vec3::new(p.x as f32 / 1000.0, y, -(p.y as f32) / 1000.0)
}

/// Kept land (always), and the drafts (while planning). Each kind's
/// pattern shows while planning, and always in high contrast (`patterns`),
/// so the kinds are told apart without their colours.
pub fn draw(w: &SimWorld, ui: Option<&PlanUi>, patterns: bool, gizmos: &mut Gizmos) {
    for r in w.masterplan.draft.reserves.iter().filter(|r| r.live()) {
        let c = reserve_colour(r.kind);
        let n = r.area.len();
        for i in 0..n {
            gizmos.line(at(r.area[i], 0.3), at(r.area[(i + 1) % n], 0.3), c);
        }
        if ui.is_some() || patterns {
            for (a, b) in pattern(&r.area, r.kind) {
                gizmos.line(at(a, 0.2), at(b, 0.2), c.with_alpha(0.45));
            }
        }
    }
    let Some(ui) = ui else { return };
    for it in w
        .masterplan
        .draft
        .items
        .iter()
        .filter(|i| i.built.is_none())
    {
        let mut c = if it.group == ui.group { CHOSEN } else { DRAFT };
        if it.phase != ui.phase {
            c = c.with_alpha(0.45);
        }
        for (a, b) in draft_lines(w, &it.work) {
            gizmos.line(at(a, 0.5), at(b, 0.5), c);
        }
    }
}

/// The plan panel.
pub fn panel_text(w: &SimWorld, ui: &PlanUi) -> String {
    let mut s = String::from(
        "MASTERPLAN (planning: what you draw goes on the plan; nothing is built or paid for)\n",
    );
    let group = if ui.group == 0 {
        "a new group".to_string()
    } else {
        w.plan_group_name(ui.group)
    };
    let left = w.phase_drafts(ui.phase).len();
    s.push_str(&format!(
        "Drawing into phase {} ({left} to build), {group}\n",
        ui.phase
    ));
    for l in w.plan_lines() {
        s.push_str(&l);
        s.push('\n');
    }
    if let Some(p) = &ui.preview {
        s.push_str(&format!(
            "\nPreview up to phase {}{}:\n",
            p.phase,
            if ui.fresh(w) {
                " (Enter again builds it)"
            } else {
                " (out of date: Enter for a new one)"
            }
        ));
        for l in p.preview.lines(w) {
            s.push_str(&l);
            s.push('\n');
        }
    }
    s.push_str(
        "\nPageUp/PageDown phase  Tab next group  Shift+Tab new group\n\
         Alt+arrows move group (Shift: 10 m)  Alt+X turn  Alt+C copy to cursor  Delete take off\n\
         Enter preview, Enter again build  Shift+Enter build tomorrow (again: not)\n\
         G keep land (green belt, kept free, conservation)  Shift+Delete lift land under cursor\n\
         Ctrl+Z / Ctrl+Shift+Z undo / redo  Ctrl+P stop planning\n",
    );
    s
}

#[cfg(test)]
mod tests {
    use super::*;
    use ec_sim::masterplan::{inside, PlanEdit};

    fn m(x: i64, y: i64) -> PosMm {
        PosMm::new(x * 1000, y * 1000, 0)
    }

    #[test]
    fn hatching_stays_inside_its_outline() {
        let l = vec![
            m(0, 0),
            m(100, 0),
            m(100, 50),
            m(50, 50),
            m(50, 100),
            m(0, 100),
        ];
        for kind in ReserveKind::ALL {
            let lines = pattern(&l, kind);
            assert!(lines.len() > 5, "{kind:?}");
            for (a, b) in &lines {
                let mid = PosMm::new((a.x + b.x) / 2, (a.y + b.y) / 2, 0);
                assert!(inside(&l, mid), "{kind:?} {a:?}-{b:?}");
            }
        }
        // The notch of the L has no stripes through it.
        let lines = pattern(&l, ReserveKind::Conservation);
        assert!(lines.iter().all(|(a, b)| !(a.y > 55_000 && b.x > 55_000)));
        // Each kind draws its own way.
        assert_ne!(
            pattern(&l, ReserveKind::GreenBelt),
            pattern(&l, ReserveKind::Kept)
        );
    }

    #[test]
    fn wide_kept_land_is_hatched_right_across() {
        // A conservation area 10 km from south to north, 100 m wide.
        let l = vec![m(0, 0), m(100, 0), m(100, 10_000), m(0, 10_000)];
        let lines = pattern(&l, ReserveKind::Conservation);
        let top = lines.iter().map(|(a, _)| a.y).max().unwrap();
        assert!(top > 9_500_000, "stripes stop at {} m", top / 1000);
        assert!(lines.len() <= 402);
    }

    #[test]
    fn phases_and_groups_go_round() {
        assert_eq!(step_phase(1, true), 2);
        assert_eq!(step_phase(9, true), 1);
        assert_eq!(step_phase(1, false), 9);
        let (mut w, _) = ec_sim::villages_report::brookside_managed();
        assert_eq!(next_group(&w, 0), 0, "no groups yet");
        for x in [0, 1, 2] {
            w.submit(Command::PlanWork {
                group: 0,
                phase: 1,
                work: Box::new(Command::BuildRoad {
                    a: m(400 + x * 50, 100),
                    b: m(400 + x * 50, 150),
                    kind: ec_sim::geo::EdgeKind::Street,
                    bend: None,
                    raised: false,
                }),
            })
            .unwrap();
        }
        assert_eq!(next_group(&w, 0), 1);
        assert_eq!(next_group(&w, 1), 2);
        assert_eq!(next_group(&w, 3), 0);
        w.submit(Command::EditPlan {
            edit: PlanEdit::Remove { group: 2 },
        })
        .unwrap();
        assert_eq!(next_group(&w, 1), 3, "a group taken off is skipped");
        assert_eq!(group_pivot(&w, 1), Some(m(400, 100)));
        assert_eq!(group_pivot(&w, 2), None);
    }

    #[test]
    fn drafts_are_drawn_as_outlines_with_a_cross() {
        let (w, _) = ec_sim::villages_report::brookside_managed();
        let house = Command::PlaceBuilding {
            def: "ec.cottage".into(),
            front: m(10, 10),
            rot: 0,
        };
        assert_eq!(draft_lines(&w, &house).len(), 6);
        let road = Command::BuildRoad {
            a: m(0, 0),
            b: m(100, 0),
            kind: ec_sim::geo::EdgeKind::Street,
            bend: Some(m(50, 40)),
            raised: false,
        };
        assert!(draft_lines(&w, &road).len() > 2, "a curve in pieces");
        let zone = Command::ZoneFrontage {
            a: m(0, 0),
            b: m(50, 0),
            left: true,
            kind: ec_sim::zoning::ZoneKind::Terrace,
        };
        assert_eq!(draft_lines(&w, &zone).len(), 3);
    }
}
