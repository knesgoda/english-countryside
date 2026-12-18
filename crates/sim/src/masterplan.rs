//! The masterplan: a plan drawn over the map that builds nothing until a
//! phase of it is built (T-24; SYS-03 masterplanning, SYS-16 automation,
//! SYS-17 tool flows; Section 67).
//!
//! **Drafts.** The player draws roads, buildings and zoned frontage onto
//! the plan instead of the map (`PlanWork`, "plan"): each draft is the very
//! command that would build it, kept with a group and a phase (1 to 9).
//! Nothing is built, priced, charged or simulated while it is on the plan:
//! the plan is its own part of the save, and every other part stays byte
//! for byte the same (the report checks this). Drafts are not checked
//! against the map when they are drawn, only when they are previewed or
//! built, since a house may stand on a street that is itself still a draft.
//!
//! **Groups** are worked on as one (`EditPlan`, "planedit"): moved, turned
//! a quarter about their middle, copied elsewhere as a template, moved to
//! another phase, named or taken off the plan. Built works stay where they
//! are; only drafts move. The last 20 plan edits can be undone and redone.
//!
//! **Phases** are built in order, each all or nothing (`BuildPhase`,
//! "buildphase"): the drafts go up on a copy of the world, in the order
//! they were drawn, and the copy replaces the world only if every one of
//! them was built; otherwise nothing changes and the reason names the
//! draft that could not be built. Each draft is priced and paid as if the
//! player had built it by hand (public works and levies, Creative subsidy
//! or the council's money). A phase can also be set to start on a day
//! (`SchedulePhase`, "phaseday"): at 06:30 that day, or each day after
//! until it can, it is built the same way; while it waits the plan says
//! why (an earlier phase not built yet, a council short of money, a draft
//! the map no longer has room for). Building is still instant once it
//! starts, as all building is in the game for now (SYS-16: "initially
//! simplified time"). Built works cannot be undone, so building a phase
//! starts the plan's undo history again.
//!
//! **Preview** (`plan_preview`): the phases up to one, built on a copy
//! in order, with each draft's price or the reason it could not be built,
//! each phase's total and who pays, whether they can, the homes it adds and
//! the people and school-age children they would bring at the map's
//! present household sizes, the school places free now, and how far the
//! farthest new home is on foot from a school, a shop, a surgery and a bus
//! stop or station. The land is level everywhere for now, so there is no
//! slope to show.
//!
//! **Land kept** (`Reserve`, "reserve"; `LiftReserve`, "unreserve"), drawn
//! as an outline of 3 to 32 corners:
//! - *Green belt*: no new buildings, by the player, the plan or any
//!   automation, except farm buildings, bus stops and stations, as in the
//!   National Planning Policy Framework (December 2024, paragraph 154:
//!   buildings for agriculture and forestry, and local transport
//!   infrastructure, are not inappropriate). Roads, paths and railways may
//!   cross it, and buildings already there stay.
//! - *Land kept free* (a corridor for a road, railway or services, or
//!   ground kept for a development): no new buildings, except the plan's
//!   own drafts when their phase is built.
//! - *Conservation area*: nothing built there by automation (zones left to
//!   themselves); the player's own building goes ahead.
//!
//! Zoned plots that reach into a green belt or kept land are held: not
//! built by anyone until the land is lifted. Lifting land keeps its record.
//!
//! Limits: drafts are roads, buildings and zoned frontage only (no
//! railways, fields or castles); no aligning or brush tools yet; castles,
//! fields and extensions are not checked against kept land; a phase is
//! built in one go, not over weeks.

use crate::construction::{placing, rotate, Pose};
use crate::geo::{EdgeKind, Mode};
use crate::model::PlaceKind;
use crate::world::{Command, Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, PosMm, Tick};
use ec_sim_economy::ledger::Account;

/// Phases are numbered 1 to this.
pub const PHASES: u32 = 9;
/// Plan edits that can be undone.
pub const HISTORY: usize = 20;
/// A group's or a piece of land's name, at most this many letters.
pub const NAME_MAX: usize = 40;
/// Corners of a piece of kept land.
pub const AREA_MIN_POINTS: usize = 3;
pub const AREA_MAX_POINTS: usize = 32;
/// The smallest piece of land kept: 100 m², in mm².
pub const AREA_MIN_MM2: i128 = 100 * 1_000_000;
/// The farthest a corner or a move may go: 1,000 km.
pub const FAR_MM: i64 = 1_000_000_000;
/// Scheduled phases are built at this time of day: before zones build
/// their plots at 07:00.
pub const PLAN_HOUR: u64 = 6;
pub const PLAN_MINUTE: u64 = 30;
/// New homes whose walks are measured in a preview, at most.
pub const ACCESS_SAMPLE: usize = 24;

/// What kept land is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ReserveKind {
    GreenBelt,
    Kept,
    Conservation,
}
persist_unit_enum!(ReserveKind {
    GreenBelt = 0,
    Kept = 1,
    Conservation = 2
});

impl ReserveKind {
    pub const ALL: [ReserveKind; 3] = [
        ReserveKind::GreenBelt,
        ReserveKind::Kept,
        ReserveKind::Conservation,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ReserveKind::GreenBelt => "green belt",
            ReserveKind::Kept => "land kept free",
            ReserveKind::Conservation => "conservation area",
        }
    }

    fn default_name(self) -> &'static str {
        match self {
            ReserveKind::GreenBelt => "Green belt",
            ReserveKind::Kept => "Kept land",
            ReserveKind::Conservation => "Conservation area",
        }
    }
}

/// A piece of land kept.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Reserve {
    pub id: u32,
    pub kind: ReserveKind,
    pub name: String,
    /// Its outline, corner by corner.
    pub area: Vec<PosMm>,
    pub drawn: Tick,
    /// When it was lifted, if it was.
    pub lifted: Option<Tick>,
}
persist_struct!(Reserve {
    id,
    kind,
    name,
    area,
    drawn,
    lifted
});

impl Reserve {
    pub fn live(&self) -> bool {
        self.lifted.is_none()
    }
}

/// Drafts worked on together.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub id: u32,
    pub name: String,
}
persist_struct!(Group { id, name });

/// One draft: the command that would build it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub id: u32,
    pub group: u32,
    pub phase: u32,
    pub work: Command,
    /// When its phase built it.
    pub built: Option<Tick>,
}
persist_struct!(Item {
    id,
    group,
    phase,
    work,
    built
});

/// What the plan holds: what undo and redo go back and forth between.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    /// In order of id: the order they were drawn and are built in.
    pub items: Vec<Item>,
    pub groups: Vec<Group>,
    pub reserves: Vec<Reserve>,
    /// The last id given to a draft, a group and kept land (ids start at
    /// 1; the next one made is one more).
    pub next_item: u32,
    pub next_group: u32,
    pub next_reserve: u32,
}
persist_struct!(Draft {
    items,
    groups,
    reserves,
    next_item,
    next_group,
    next_reserve
});

/// A phase set to be built on a day.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Schedule {
    pub phase: u32,
    pub day: u64,
    /// Why it has not been built yet, once it is due.
    pub waiting: String,
}
persist_struct!(Schedule {
    phase,
    day,
    waiting
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Masterplan {
    pub draft: Draft,
    /// In order of phase.
    pub schedules: Vec<Schedule>,
    /// What happened to it, with when.
    pub log: Vec<String>,
    pub undo: Vec<Draft>,
    pub redo: Vec<Draft>,
    /// A day's check for scheduled phases is queued.
    pub ticking: bool,
    /// The zones the plan's phases made, in order: their plots are the
    /// plan's own works, so land kept free for the plan does not hold
    /// them.
    pub zones: Vec<u32>,
    /// A phase is being built: its drafts may use land kept for them
    /// (not saved: only ever set within one command).
    pub applying: bool,
}
persist_struct!(Masterplan {
    draft,
    schedules,
    log,
    undo,
    redo,
    ticking,
    zones
} rest_default);

/// One edit to the plan's drafts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PlanEdit {
    /// Move a group's drafts by (dx, dy) mm.
    Move {
        group: u32,
        dx: i64,
        dy: i64,
    },
    /// Turn a group's drafts `quarters` quarter turns counter-clockwise
    /// about their middle.
    Turn {
        group: u32,
        quarters: u32,
    },
    /// Copy a group, moved by (dx, dy), as a new group.
    Copy {
        group: u32,
        dx: i64,
        dy: i64,
    },
    /// Take a group's drafts off the plan.
    Remove {
        group: u32,
    },
    /// Take one draft off the plan.
    RemoveItem {
        item: u32,
    },
    /// Put a group's drafts in another phase.
    SetPhase {
        group: u32,
        phase: u32,
    },
    Name {
        group: u32,
        name: String,
    },
    Undo,
    Redo,
}

impl ec_sim_core::Persist for PlanEdit {
    fn save(&self, e: &mut Enc) {
        match self {
            PlanEdit::Move { group, dx, dy } => {
                e.tag("move");
                e.u32(*group);
                e.i64(*dx);
                e.i64(*dy)
            }
            PlanEdit::Turn { group, quarters } => {
                e.tag("turn");
                e.u32(*group);
                e.u32(*quarters)
            }
            PlanEdit::Copy { group, dx, dy } => {
                e.tag("copy");
                e.u32(*group);
                e.i64(*dx);
                e.i64(*dy)
            }
            PlanEdit::Remove { group } => {
                e.tag("remove");
                e.u32(*group)
            }
            PlanEdit::RemoveItem { item } => {
                e.tag("removeitem");
                e.u32(*item)
            }
            PlanEdit::SetPhase { group, phase } => {
                e.tag("phase");
                e.u32(*group);
                e.u32(*phase)
            }
            PlanEdit::Name { group, name } => {
                e.tag("name");
                e.u32(*group);
                e.put(name)
            }
            PlanEdit::Undo => e.tag("undo"),
            PlanEdit::Redo => e.tag("redo"),
        }
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.tag()? {
            "move" => PlanEdit::Move {
                group: d.u32()?,
                dx: d.i64()?,
                dy: d.i64()?,
            },
            "turn" => PlanEdit::Turn {
                group: d.u32()?,
                quarters: d.u32()?,
            },
            "copy" => PlanEdit::Copy {
                group: d.u32()?,
                dx: d.i64()?,
                dy: d.i64()?,
            },
            "remove" => PlanEdit::Remove { group: d.u32()? },
            "removeitem" => PlanEdit::RemoveItem { item: d.u32()? },
            "phase" => PlanEdit::SetPhase {
                group: d.u32()?,
                phase: d.u32()?,
            },
            "name" => PlanEdit::Name {
                group: d.u32()?,
                name: d.get()?,
            },
            "undo" => PlanEdit::Undo,
            "redo" => PlanEdit::Redo,
            t => return Err(DecodeError(format!("unknown plan edit `{t}`"))),
        })
    }
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.masterplan);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Masterplan, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.masterplan != Masterplan::default()
}

// ---------------------------------------------------------------- geometry

fn cross(o: PosMm, a: PosMm, b: PosMm) -> i128 {
    (a.x - o.x) as i128 * (b.y - o.y) as i128 - (a.y - o.y) as i128 * (b.x - o.x) as i128
}

fn sign(v: i128) -> i8 {
    v.signum() as i8
}

/// Is q on the segment a-b (given the three are in line)?
fn within(a: PosMm, b: PosMm, q: PosMm) -> bool {
    q.x >= a.x.min(b.x) && q.x <= a.x.max(b.x) && q.y >= a.y.min(b.y) && q.y <= a.y.max(b.y)
}

/// Do the segments a-b and c-d meet (touching counts)?
pub fn segments_meet(a: PosMm, b: PosMm, c: PosMm, d: PosMm) -> bool {
    let (d1, d2) = (sign(cross(c, d, a)), sign(cross(c, d, b)));
    let (d3, d4) = (sign(cross(a, b, c)), sign(cross(a, b, d)));
    if d1 * d2 < 0 && d3 * d4 < 0 {
        return true;
    }
    (d1 == 0 && within(c, d, a))
        || (d2 == 0 && within(c, d, b))
        || (d3 == 0 && within(a, b, c))
        || (d4 == 0 && within(a, b, d))
}

/// Is p inside the outline, or on its edge?
pub fn inside(area: &[PosMm], p: PosMm) -> bool {
    let n = area.len();
    let mut odd = false;
    for i in 0..n {
        let (a, b) = (area[i], area[(i + 1) % n]);
        if cross(a, b, p) == 0 && within(a, b, p) {
            return true;
        }
        if (a.y > p.y) != (b.y > p.y) {
            // Where the edge crosses the level of p, compared with p.x,
            // without dividing: x_cross > p.x.
            let lhs = (b.x - a.x) as i128 * (p.y - a.y) as i128;
            let rhs = (p.x - a.x) as i128 * (b.y - a.y) as i128;
            let right = if b.y > a.y { lhs > rhs } else { lhs < rhs };
            if right {
                odd = !odd;
            }
        }
    }
    odd
}

/// Twice the outline's area, signed (counter-clockwise positive).
pub fn area2(area: &[PosMm]) -> i128 {
    let n = area.len();
    (0..n)
        .map(|i| {
            let (a, b) = (area[i], area[(i + 1) % n]);
            a.x as i128 * b.y as i128 - b.x as i128 * a.y as i128
        })
        .sum()
}

/// Do two outlines share any ground (touching counts)?
pub fn outlines_meet(a: &[PosMm], b: &[PosMm]) -> bool {
    if a.is_empty() || b.is_empty() {
        return false;
    }
    let (n, m) = (a.len(), b.len());
    for i in 0..n {
        for j in 0..m {
            if segments_meet(a[i], a[(i + 1) % n], b[j], b[(j + 1) % m]) {
                return true;
            }
        }
    }
    inside(b, a[0]) || inside(a, b[0])
}

/// Does a line (a path of points) cross or touch an outline?
pub fn line_meets(line: &[PosMm], area: &[PosMm]) -> bool {
    let m = area.len();
    if line.iter().any(|p| inside(area, *p)) {
        return true;
    }
    line.windows(2)
        .any(|s| (0..m).any(|j| segments_meet(s[0], s[1], area[j], area[(j + 1) % m])))
}

/// Why an outline cannot be kept land, if it cannot.
pub fn area_problem(area: &[PosMm]) -> Option<String> {
    if area.len() < AREA_MIN_POINTS {
        return Some(format!(
            "an outline needs at least {AREA_MIN_POINTS} corners"
        ));
    }
    if area.len() > AREA_MAX_POINTS {
        return Some(format!(
            "an outline may have at most {AREA_MAX_POINTS} corners"
        ));
    }
    if area
        .iter()
        .any(|p| p.x.abs() > FAR_MM || p.y.abs() > FAR_MM)
    {
        return Some("a corner is too far off the map".into());
    }
    let n = area.len();
    for i in 0..n {
        if area[i].x == area[(i + 1) % n].x && area[i].y == area[(i + 1) % n].y {
            return Some("two corners in a row are the same point".into());
        }
    }
    // No side may cross another (sides next to each other share a corner).
    for i in 0..n {
        for j in i + 1..n {
            if j == i + 1 || (i == 0 && j == n - 1) {
                continue;
            }
            if segments_meet(area[i], area[(i + 1) % n], area[j], area[(j + 1) % n]) {
                return Some("its sides cross one another".into());
            }
        }
    }
    if area2(area).abs() < 2 * AREA_MIN_MM2 {
        return Some("it is smaller than 100 m²".into());
    }
    None
}

/// The outline of a corridor `width_mm` wide along a to b.
pub fn corridor(a: PosMm, b: PosMm, width_mm: i64) -> Vec<PosMm> {
    let (dx, dy) = ((b.x - a.x) as f64, (b.y - a.y) as f64);
    let len = (dx * dx + dy * dy).sqrt().max(1.0);
    let h = width_mm as f64 / 2.0;
    let (nx, ny) = (
        (-dy / len * h).round() as i64,
        (dx / len * h).round() as i64,
    );
    vec![
        PosMm::new(a.x + nx, a.y + ny, 0),
        PosMm::new(a.x - nx, a.y - ny, 0),
        PosMm::new(b.x - nx, b.y - ny, 0),
        PosMm::new(b.x + nx, b.y + ny, 0),
    ]
}

// ------------------------------------------------------------ the drafts

/// May this command be drawn on the plan?
pub fn plannable(c: &Command) -> bool {
    matches!(
        c,
        Command::BuildRoad { .. }
            | Command::PlaceBuilding { .. }
            | Command::PlaceBuildingAt { .. }
            | Command::PlaceBuildingFree { .. }
            | Command::ZoneFrontage { .. }
    )
}

/// The points a draft is drawn through.
pub fn points(c: &Command) -> Vec<PosMm> {
    match c {
        Command::BuildRoad { a, b, bend, .. } => {
            let mut v = vec![*a, *b];
            v.extend(bend.iter().copied());
            v
        }
        Command::PlaceBuilding { front, .. }
        | Command::PlaceBuildingAt { front, .. }
        | Command::PlaceBuildingFree { front, .. } => {
            vec![*front]
        }
        Command::ZoneFrontage { a, b, .. } => vec![*a, *b],
        _ => vec![],
    }
}

/// The point a group turns about: of its drafts' points, the one nearest
/// their middle (the first, if two are as near). Turning about one of its
/// own points brings a group back exactly after four quarter turns.
pub fn pivot(pts: &[PosMm]) -> PosMm {
    let n = pts.len() as i128;
    let (sx, sy) = pts.iter().fold((0i128, 0i128), |(x, y), p| {
        (x + p.x as i128, y + p.y as i128)
    });
    let mut best: Option<(i128, PosMm)> = None;
    for p in pts {
        let (dx, dy) = (p.x as i128 * n - sx, p.y as i128 * n - sy);
        let d = dx * dx + dy * dy;
        if best.is_none_or(|(b, _)| d < b) {
            best = Some((d, PosMm::new(p.x, p.y, 0)));
        }
    }
    best.map_or(PosMm::new(0, 0, 0), |b| b.1)
}

fn moved(p: PosMm, dx: i64, dy: i64) -> PosMm {
    PosMm::new(p.x + dx, p.y + dy, p.z)
}

fn turned(p: PosMm, c: PosMm, q: u32) -> PosMm {
    let (x, y) = rotate(p.x - c.x, p.y - c.y, q);
    PosMm::new(c.x + x, c.y + y, p.z)
}

/// A draft with every point mapped by `f` and its facing turned `q`
/// quarters.
pub(crate) fn remap(c: &Command, f: &dyn Fn(PosMm) -> PosMm, q: u32) -> Command {
    match c {
        Command::BuildRoad {
            a,
            b,
            kind,
            bend,
            raised,
        } => Command::BuildRoad {
            a: f(*a),
            b: f(*b),
            kind: *kind,
            bend: bend.map(f),
            raised: *raised,
        },
        Command::PlaceBuilding { def, front, rot } => Command::PlaceBuilding {
            def: def.clone(),
            front: f(*front),
            rot: (rot + q) % 4,
        },
        Command::PlaceBuildingAt {
            def,
            front,
            face_x,
            face_y,
        } => {
            let (x, y) = rotate(*face_x, *face_y, q);
            Command::PlaceBuildingAt {
                def: def.clone(),
                front: f(*front),
                face_x: x,
                face_y: y,
            }
        }
        Command::PlaceBuildingFree {
            def,
            front,
            face_x,
            face_y,
        } => {
            let (x, y) = rotate(*face_x, *face_y, q);
            Command::PlaceBuildingFree {
                def: def.clone(),
                front: f(*front),
                face_x: x,
                face_y: y,
            }
        }
        Command::ZoneFrontage { a, b, left, kind } => Command::ZoneFrontage {
            a: f(*a),
            b: f(*b),
            left: *left,
            kind: *kind,
        },
        other => other.clone(),
    }
}

fn road_label(k: EdgeKind) -> &'static str {
    match k {
        EdgeKind::Street => "street",
        EdgeKind::Footpath => "footpath",
        EdgeKind::ServiceLane => "service lane",
        EdgeKind::Yard => "yard",
        EdgeKind::TemporaryServiceAccess => "temporary access",
        EdgeKind::Stair => "stair",
    }
}

fn metres(mm: i64) -> String {
    format!("{} m", (mm + 500).div_euclid(1000))
}

fn at(p: PosMm) -> String {
    format!(
        "({}, {})",
        (p.x as f64 / 1000.0).round() as i64,
        (p.y as f64 / 1000.0).round() as i64
    )
}

fn and_count(n: usize, one: &str, many: &str) -> String {
    format!("{n} {}", if n == 1 { one } else { many })
}

/// A number in words for the first few, as the panels write them.
fn plural(n: usize, one: &str) -> String {
    and_count(n, one, &format!("{one}s"))
}

impl World {
    /// What a draft is, in a few words.
    pub fn draft_label(&self, c: &Command) -> String {
        match c {
            Command::BuildRoad {
                a,
                b,
                kind,
                bend,
                raised,
            } => {
                let len = match bend {
                    Some(m) => a.dist_mm(*m) + m.dist_mm(*b),
                    None => a.dist_mm(*b),
                };
                format!(
                    "{}{} {} from {} to {}",
                    if bend.is_some() { "curved " } else { "" },
                    road_label(*kind),
                    metres(len),
                    at(*a),
                    at(*b)
                ) + if *raised { " on a bridge" } else { "" }
            }
            Command::PlaceBuilding { def, front, .. }
            | Command::PlaceBuildingAt { def, front, .. }
            | Command::PlaceBuildingFree { def, front, .. } => {
                let name = self
                    .find_def(def)
                    .map_or(def.clone(), |d| d.name.to_string());
                format!("{name} at {}", at(*front))
            }
            Command::ZoneFrontage { a, b, kind, .. } => format!(
                "{} zoned along {} of frontage from {}",
                crate::zoning::spec(*kind).name,
                metres(a.dist_mm(*b)),
                at(*a)
            ),
            other => crate::world::command_label(other),
        }
    }

    /// The ground a draft building would stand on, if it is one.
    fn draft_quad(&self, c: &Command) -> Option<(String, [PosMm; 4])> {
        let (def, pose) = placing(c)?;
        let pose: Pose = pose.ok()?;
        let d = self.find_def(def)?;
        Some((def.to_string(), pose.corners(&d)))
    }

    fn group(&self, id: u32) -> Option<&Group> {
        self.masterplan.draft.groups.iter().find(|g| g.id == id)
    }

    pub fn plan_group_name(&self, id: u32) -> String {
        self.group(id)
            .map_or(format!("group {id}"), |g| g.name.clone())
    }

    fn live_reserve(&self, id: u32) -> Option<&Reserve> {
        self.masterplan
            .draft
            .reserves
            .iter()
            .find(|r| r.id == id && r.live())
    }

    /// The live kept land a footprint reaches into.
    pub fn reserves_under(&self, quad: &[PosMm]) -> Vec<&Reserve> {
        self.masterplan
            .draft
            .reserves
            .iter()
            .filter(|r| r.live() && outlines_meet(&r.area, quad))
            .collect()
    }

    fn plan_log(&mut self, msg: String) {
        let when = ec_sim_core::time::fmt_tick(self.tick);
        self.masterplan.log.push(format!("{when} {msg}"));
    }

    /// Keep the plan as it is now for undo (before an edit).
    fn plan_keep(&mut self) {
        let now = self.masterplan.draft.clone();
        self.masterplan.undo.push(now);
        if self.masterplan.undo.len() > HISTORY {
            self.masterplan.undo.remove(0);
        }
        self.masterplan.redo.clear();
    }

    // ------------------------------------------------------------ commands

    pub(crate) fn cmd_plan_work(
        &mut self,
        group: u32,
        phase: u32,
        work: &Command,
    ) -> Result<String, String> {
        if !plannable(work) {
            return Err(
                "only roads, buildings and zoned frontage can be drawn on the plan for now".into(),
            );
        }
        if !(1..=PHASES).contains(&phase) {
            return Err(format!("phases are numbered 1 to {PHASES}"));
        }
        if group != 0 && self.group(group).is_none() {
            return Err(format!("the plan has no group {group}"));
        }
        if points(work)
            .iter()
            .any(|p| p.x.abs() > FAR_MM || p.y.abs() > FAR_MM)
        {
            return Err("that is too far off the map".into());
        }
        match work {
            Command::BuildRoad { a, b, .. } | Command::ZoneFrontage { a, b, .. }
                if a.x == b.x && a.y == b.y =>
            {
                return Err("its two ends are the same point".into());
            }
            Command::PlaceBuilding { .. }
            | Command::PlaceBuildingAt { .. }
            | Command::PlaceBuildingFree { .. } => {
                let (def, pose) = placing(work).expect("a placing command");
                pose?;
                if self.find_def(def).is_none() {
                    return Err(format!("unknown building `{def}`"));
                }
            }
            _ => {}
        }
        self.plan_keep();
        let d = &mut self.masterplan.draft;
        let group = if group == 0 {
            d.next_group += 1;
            let id = d.next_group;
            d.groups.push(Group {
                id,
                name: format!("Group {id}"),
            });
            id
        } else {
            group
        };
        d.next_item += 1;
        let id = d.next_item;
        d.items.push(Item {
            id,
            group,
            phase,
            work: work.clone(),
            built: None,
        });
        let label = self.draft_label(work);
        let mut msg = format!(
            "Planned {label} in phase {phase} ({}): nothing is built or paid for until the phase is built",
            self.plan_group_name(group)
        );
        if let Some((def, quad)) = self.draft_quad(work) {
            for r in self.reserves_under(&quad) {
                if let Some(why) = self.reserve_rule(r, &def, true, false) {
                    msg.push_str(&format!("; {why}"));
                }
            }
        }
        Ok(msg)
    }

    pub(crate) fn cmd_reserve(
        &mut self,
        kind: ReserveKind,
        name: &str,
        area: &[PosMm],
    ) -> Result<String, String> {
        if let Some(why) = area_problem(area) {
            return Err(format!("not kept: {why}"));
        }
        let name = name.trim();
        if name.chars().count() > NAME_MAX {
            return Err(format!("a name may be at most {NAME_MAX} letters"));
        }
        let name = if name.is_empty() {
            let n = self
                .masterplan
                .draft
                .reserves
                .iter()
                .filter(|r| r.kind == kind)
                .count();
            format!("{} {}", kind.default_name(), n + 1)
        } else {
            name.to_string()
        };
        if self
            .masterplan
            .draft
            .reserves
            .iter()
            .any(|r| r.live() && r.name.to_lowercase() == name.to_lowercase())
        {
            return Err(format!("there is already land kept called {name}"));
        }
        self.plan_keep();
        let tick = self.tick;
        let d = &mut self.masterplan.draft;
        d.next_reserve += 1;
        let id = d.next_reserve;
        d.reserves.push(Reserve {
            id,
            kind,
            name: name.clone(),
            area: area.to_vec(),
            drawn: tick,
            lifted: None,
        });
        let ha = area2(area).unsigned_abs() / 2 / 10_000_000_000;
        let standing = self
            .graph
            .footprints
            .iter()
            .filter(|f| outlines_meet(area, &f.corners()))
            .count();
        self.plan_log(format!("kept {name} ({}, about {ha} ha)", kind.label()));
        let mut msg = format!("Kept {name} as {}, about {ha} ha", kind.label());
        msg.push_str(match kind {
            ReserveKind::GreenBelt => {
                ": no new buildings there but farm buildings, bus stops and stations"
            }
            ReserveKind::Kept => ": no new buildings there but the plan's own",
            ReserveKind::Conservation => ": zones left to themselves will not build there",
        });
        if standing > 0 {
            msg.push_str(&format!(
                "; {} already there stay as they are",
                plural(standing, "building")
            ));
        }
        Ok(msg)
    }

    pub(crate) fn cmd_lift_reserve(&mut self, id: u32) -> Result<String, String> {
        let Some(r) = self.live_reserve(id) else {
            return Err(format!("no kept land {id}"));
        };
        let name = r.name.clone();
        self.plan_keep();
        let tick = self.tick;
        if let Some(r) = self
            .masterplan
            .draft
            .reserves
            .iter_mut()
            .find(|r| r.id == id)
        {
            r.lifted = Some(tick);
        }
        self.plan_log(format!("lifted {name}"));
        // Zones held by it may build again.
        self.zoning_ensure_ticking();
        Ok(format!("Lifted {name}: it can be built on again"))
    }

    pub(crate) fn cmd_edit_plan(&mut self, edit: &PlanEdit) -> Result<String, String> {
        let unbuilt = |w: &World, g: u32| -> Vec<usize> {
            (0..w.masterplan.draft.items.len())
                .filter(|i| {
                    let it = &w.masterplan.draft.items[*i];
                    it.group == g && it.built.is_none()
                })
                .collect()
        };
        let need_group = |w: &World, g: u32| -> Result<String, String> {
            w.group(g)
                .map(|g| g.name.clone())
                .ok_or_else(|| format!("the plan has no group {g}"))
        };
        match edit {
            PlanEdit::Undo | PlanEdit::Redo => {
                let redo = matches!(edit, PlanEdit::Redo);
                let from = if redo {
                    &mut self.masterplan.redo
                } else {
                    &mut self.masterplan.undo
                };
                let Some(back) = from.pop() else {
                    return Err(if redo {
                        "nothing to redo".into()
                    } else {
                        "nothing to undo on the plan".into()
                    });
                };
                let now = std::mem::replace(&mut self.masterplan.draft, back);
                if redo {
                    self.masterplan.undo.push(now);
                } else {
                    self.masterplan.redo.push(now);
                }
                // Kept land may have gone: zones it held may build again.
                self.zoning_ensure_ticking();
                Ok(if redo {
                    "Redone on the plan".into()
                } else {
                    "Undone on the plan".into()
                })
            }
            PlanEdit::Move { group, dx, dy } => {
                let name = need_group(self, *group)?;
                if dx.abs() > FAR_MM || dy.abs() > FAR_MM {
                    return Err("that is too far".into());
                }
                let ids = unbuilt(self, *group);
                if ids.is_empty() {
                    return Err(format!(
                        "{name} has nothing left to move: built works stay put"
                    ));
                }
                if *dx == 0 && *dy == 0 {
                    return Err("that moves nothing".into());
                }
                self.plan_keep();
                for i in &ids {
                    let it = &mut self.masterplan.draft.items[*i];
                    it.work = remap(&it.work, &|p| moved(p, *dx, *dy), 0);
                }
                Ok(format!(
                    "Moved {name} ({}) {:.1} m east and {:.1} m north",
                    plural(ids.len(), "draft"),
                    *dx as f64 / 1000.0,
                    *dy as f64 / 1000.0
                ))
            }
            PlanEdit::Turn { group, quarters } => {
                let name = need_group(self, *group)?;
                if !(1..=3).contains(quarters) {
                    return Err("turn by 1, 2 or 3 quarters".into());
                }
                let ids = unbuilt(self, *group);
                if ids.is_empty() {
                    return Err(format!(
                        "{name} has nothing left to turn: built works stay put"
                    ));
                }
                let pts: Vec<PosMm> = ids
                    .iter()
                    .flat_map(|i| points(&self.masterplan.draft.items[*i].work))
                    .collect();
                let c = pivot(&pts);
                self.plan_keep();
                let q = *quarters;
                for i in &ids {
                    let it = &mut self.masterplan.draft.items[*i];
                    it.work = remap(&it.work, &|p| turned(p, c, q), q);
                }
                Ok(format!(
                    "Turned {name} ({}) {} about {}",
                    plural(ids.len(), "draft"),
                    match q {
                        1 => "a quarter to the left",
                        2 => "half round",
                        _ => "a quarter to the right",
                    },
                    at(c)
                ))
            }
            PlanEdit::Copy { group, dx, dy } => {
                let name = need_group(self, *group)?;
                if dx.abs() > FAR_MM || dy.abs() > FAR_MM {
                    return Err("that is too far".into());
                }
                let from: Vec<Item> = self
                    .masterplan
                    .draft
                    .items
                    .iter()
                    .filter(|i| i.group == *group)
                    .cloned()
                    .collect();
                if from.is_empty() {
                    return Err(format!("{name} has nothing on it to copy"));
                }
                self.plan_keep();
                let copy_name = {
                    let base: String = format!("{name} copy").chars().take(NAME_MAX).collect();
                    let mut n = 1;
                    let mut s = base.clone();
                    while self
                        .masterplan
                        .draft
                        .groups
                        .iter()
                        .any(|g| g.name.to_lowercase() == s.to_lowercase())
                    {
                        n += 1;
                        let tail = format!(" {n}");
                        s = base
                            .chars()
                            .take(NAME_MAX - tail.chars().count())
                            .collect::<String>()
                            + &tail;
                    }
                    s
                };
                let d = &mut self.masterplan.draft;
                d.next_group += 1;
                let g = d.next_group;
                d.groups.push(Group {
                    id: g,
                    name: copy_name.clone(),
                });
                for it in &from {
                    d.next_item += 1;
                    d.items.push(Item {
                        id: d.next_item,
                        group: g,
                        phase: it.phase,
                        work: remap(&it.work, &|p| moved(p, *dx, *dy), 0),
                        built: None,
                    });
                }
                Ok(format!(
                    "Copied {name} as {copy_name} ({}), {:.1} m east and {:.1} m north",
                    plural(from.len(), "draft"),
                    *dx as f64 / 1000.0,
                    *dy as f64 / 1000.0
                ))
            }
            PlanEdit::Remove { group } => {
                let name = need_group(self, *group)?;
                let ids = unbuilt(self, *group);
                let any_built = self
                    .masterplan
                    .draft
                    .items
                    .iter()
                    .any(|i| i.group == *group && i.built.is_some());
                if ids.is_empty() && any_built {
                    return Err(format!("{name} is built: built works stay"));
                }
                self.plan_keep();
                let g = *group;
                self.masterplan
                    .draft
                    .items
                    .retain(|i| i.group != g || i.built.is_some());
                if !any_built {
                    self.masterplan.draft.groups.retain(|x| x.id != g);
                }
                Ok(format!(
                    "Took {name} off the plan ({})",
                    plural(ids.len(), "draft")
                ))
            }
            PlanEdit::RemoveItem { item } => {
                let Some(it) = self.masterplan.draft.items.iter().find(|i| i.id == *item) else {
                    return Err(format!("the plan has no draft {item}"));
                };
                if it.built.is_some() {
                    return Err("that is built: built works stay".into());
                }
                let label = self.draft_label(&it.work);
                self.plan_keep();
                self.masterplan.draft.items.retain(|i| i.id != *item);
                Ok(format!("Took {label} off the plan"))
            }
            PlanEdit::SetPhase { group, phase } => {
                let name = need_group(self, *group)?;
                if !(1..=PHASES).contains(phase) {
                    return Err(format!("phases are numbered 1 to {PHASES}"));
                }
                let ids = unbuilt(self, *group);
                if ids.is_empty() {
                    return Err(format!("{name} has nothing left to build"));
                }
                self.plan_keep();
                for i in &ids {
                    self.masterplan.draft.items[*i].phase = *phase;
                }
                Ok(format!(
                    "{name} ({}) is in phase {phase} now",
                    plural(ids.len(), "draft")
                ))
            }
            PlanEdit::Name { group, name } => {
                let old = need_group(self, *group)?;
                let name = name.trim();
                if name.is_empty() {
                    return Err("a group needs a name".into());
                }
                if name.chars().count() > NAME_MAX {
                    return Err(format!("a name may be at most {NAME_MAX} letters"));
                }
                if self
                    .masterplan
                    .draft
                    .groups
                    .iter()
                    .any(|g| g.id != *group && g.name.to_lowercase() == name.to_lowercase())
                {
                    return Err(format!("another group is called {name}"));
                }
                if old == name {
                    return Err(format!("it is called {name} already"));
                }
                self.plan_keep();
                if let Some(g) = self
                    .masterplan
                    .draft
                    .groups
                    .iter_mut()
                    .find(|g| g.id == *group)
                {
                    g.name = name.to_string();
                }
                Ok(format!("{old} is called {name} now"))
            }
        }
    }

    /// The drafts of a phase not built yet, in order.
    pub fn phase_drafts(&self, phase: u32) -> Vec<&Item> {
        self.masterplan
            .draft
            .items
            .iter()
            .filter(|i| i.phase == phase && i.built.is_none())
            .collect()
    }

    /// Build a phase's drafts, all or nothing.
    pub(crate) fn build_phase(&mut self, phase: u32, by_schedule: bool) -> Result<String, String> {
        if !(1..=PHASES).contains(&phase) {
            return Err(format!("phases are numbered 1 to {PHASES}"));
        }
        let todo: Vec<(u32, Command)> = self
            .phase_drafts(phase)
            .iter()
            .map(|i| (i.id, i.work.clone()))
            .collect();
        if todo.is_empty() {
            return Err(format!("phase {phase} has nothing left to build"));
        }
        if let Some(p) = (1..phase).find(|p| !self.phase_drafts(*p).is_empty()) {
            return Err(format!(
                "phase {p} is not built yet: phases are built in order"
            ));
        }
        let mut c = self.clone();
        c.masterplan.applying = true;
        let mut priced = 0i64;
        let mut kinds = (0usize, 0usize, 0usize);
        for (id, work) in &todo {
            let q = c.works_quote(work);
            let zones_before = c.zoning.zones.len();
            if let Err(e) = c.act(work) {
                return Err(format!(
                    "phase {phase} not built: {} (draft {id}) could not be: {e}",
                    self.draft_label(work)
                ));
            }
            for z in zones_before..c.zoning.zones.len() {
                c.masterplan.zones.push(z as u32);
            }
            priced += q.map_or(0, |q| q.p);
            match work {
                Command::BuildRoad { .. } => kinds.0 += 1,
                Command::ZoneFrontage { .. } => kinds.2 += 1,
                _ => kinds.1 += 1,
            }
        }
        c.masterplan.applying = false;
        let now = c.tick;
        for it in c.masterplan.draft.items.iter_mut() {
            if todo.iter().any(|(id, _)| *id == it.id) {
                it.built = Some(now);
            }
        }
        // Built works cannot be undone: the plan's history starts again.
        c.masterplan.undo.clear();
        c.masterplan.redo.clear();
        c.masterplan.schedules.retain(|s| s.phase != phase);
        let mut what = Vec::new();
        if kinds.0 > 0 {
            what.push(plural(kinds.0, "road"));
        }
        if kinds.1 > 0 {
            what.push(plural(kinds.1, "building"));
        }
        if kinds.2 > 0 {
            what.push(plural(kinds.2, "zoned frontage"));
        }
        let cost = if priced > 0 {
            format!("; its public works came to {}", c.pounds_of_day(priced))
        } else {
            String::new()
        };
        let msg = format!(
            "Built phase {phase}{}: {}{cost}",
            if by_schedule { " as planned" } else { "" },
            crate::conurbation::and_list(&what)
        );
        c.plan_log(msg.clone());
        *self = c;
        Ok(msg)
    }

    pub(crate) fn cmd_schedule_phase(&mut self, phase: u32, day: u64) -> Result<String, String> {
        if !(1..=PHASES).contains(&phase) {
            return Err(format!("phases are numbered 1 to {PHASES}"));
        }
        let today = ec_sim_core::time::day_of(self.tick);
        if day == 0 {
            if !self.masterplan.schedules.iter().any(|s| s.phase == phase) {
                return Err(format!("phase {phase} is not set for a day"));
            }
            self.masterplan.schedules.retain(|s| s.phase != phase);
            self.plan_log(format!("phase {phase} no longer set for a day"));
            return Ok(format!("Phase {phase} is no longer set for a day"));
        }
        if self.phase_drafts(phase).is_empty() {
            return Err(format!("phase {phase} has nothing left to build"));
        }
        if day < today {
            return Err(format!("day {day} has gone: today is day {today}"));
        }
        self.masterplan.schedules.retain(|s| s.phase != phase);
        self.masterplan.schedules.push(Schedule {
            phase,
            day,
            waiting: String::new(),
        });
        self.masterplan.schedules.sort_by_key(|s| s.phase);
        self.plan_ensure_ticking();
        self.plan_log(format!("phase {phase} set for day {day}"));
        Ok(format!(
            "Phase {phase} will be built on day {day} at {PLAN_HOUR:02}:{PLAN_MINUTE:02} if it can be, or as soon after as it can"
        ))
    }

    fn plan_ensure_ticking(&mut self) {
        if self.masterplan.ticking || self.masterplan.schedules.is_empty() {
            return;
        }
        self.masterplan.ticking = true;
        let day = ec_sim_core::time::day_of(self.tick);
        let at = |d| ec_sim_core::time::at(d, PLAN_HOUR, PLAN_MINUTE);
        let (day, t) = if at(day) <= self.tick {
            (day + 1, at(day + 1))
        } else {
            (day, at(day))
        };
        self.schedule(t, Event::MasterplanDay { day });
    }

    /// 06:30: build each phase whose day has come, if it can be.
    pub(crate) fn on_plan_day(&mut self, day: u64) {
        let due: Vec<u32> = self
            .masterplan
            .schedules
            .iter()
            .filter(|s| s.day <= day)
            .map(|s| s.phase)
            .collect();
        for phase in due {
            if self.phase_drafts(phase).is_empty() {
                // Its drafts were taken off or moved to another phase
                // after it was set.
                self.masterplan.schedules.retain(|s| s.phase != phase);
                self.plan_log(format!(
                    "phase {phase} has nothing left to build: no longer set"
                ));
                continue;
            }
            match self.build_phase(phase, true) {
                Ok(_) => {}
                Err(why) => {
                    let s = self
                        .masterplan
                        .schedules
                        .iter_mut()
                        .find(|s| s.phase == phase)
                        .expect("still scheduled");
                    // The panel shows the latest figures; the history
                    // says so again only when the reason itself changes.
                    let again = gist(&s.waiting) == gist(&why);
                    s.waiting = why.clone();
                    if !again {
                        self.plan_log(format!("phase {phase} waits: {why}"));
                    }
                }
            }
        }
        if self.masterplan.schedules.is_empty() {
            self.masterplan.ticking = false;
            return;
        }
        self.schedule(
            ec_sim_core::time::at(day + 1, PLAN_HOUR, PLAN_MINUTE),
            Event::MasterplanDay { day: day + 1 },
        );
    }

    // ------------------------------------------------------- kept land

    /// May a building of `def` go up on this land? Why not, if not.
    /// `plan`: it is the plan's own draft being built; `auto`: automation
    /// is building it.
    fn reserve_rule(&self, r: &Reserve, def: &str, plan: bool, auto: bool) -> Option<String> {
        match r.kind {
            ReserveKind::GreenBelt if !green_belt_allows(self, def) => Some(format!(
                "it would stand in {}, a green belt: only farm buildings, bus stops and stations go there (lift or redraw it first)",
                r.name
            )),
            ReserveKind::Kept if !plan => Some(format!(
                "{} is land kept free: only the plan's own works go there (build it from the plan, or lift it)",
                r.name
            )),
            ReserveKind::Conservation if auto => Some(format!(
                "{} is a conservation area: nothing is built there unless you build it",
                r.name
            )),
            _ => None,
        }
    }

    /// Why kept land stops a command, if it does (checked before any
    /// command that puts up a building).
    pub(crate) fn reserve_refusal(&self, c: &Command) -> Option<String> {
        if !self.masterplan.draft.reserves.iter().any(|r| r.live()) {
            return None;
        }
        let (def, quad) = match c {
            Command::PlaceBuilding { .. }
            | Command::PlaceBuildingAt { .. }
            | Command::PlaceBuildingFree { .. } => {
                let (def, q) = self.draft_quad(c)?;
                (def, q.to_vec())
            }
            Command::DevelopPlot { zone, plot } => {
                let z = self.zoning.zones.get(*zone as usize)?;
                let p = z.plots.get(*plot as usize)?;
                (
                    crate::zoning::spec(z.kind).def.to_string(),
                    p.quad().to_vec(),
                )
            }
            _ => return None,
        };
        let plan = self.masterplan.applying
            || matches!(c, Command::DevelopPlot { zone, .. } if self.plan_zone(*zone as usize));
        self.reserves_under(&quad)
            .into_iter()
            .find_map(|r| self.reserve_rule(r, &def, plan, false))
    }

    /// Is a zoned plot held from zones left to themselves (any kept land,
    /// conservation areas too)?
    pub fn plot_held_auto(&self, zone: usize, plot: usize) -> bool {
        if !self.masterplan.draft.reserves.iter().any(|r| r.live()) {
            return false;
        }
        let z = &self.zoning.zones[zone];
        let def = crate::zoning::spec(z.kind).def;
        let quad = z.plots[plot].quad();
        let plan = self.plan_zone(zone);
        self.reserves_under(&quad)
            .into_iter()
            .any(|r| self.reserve_rule(r, def, plan, true).is_some())
    }

    /// Did one of the plan's phases make this zone?
    pub fn plan_zone(&self, zone: usize) -> bool {
        self.masterplan.zones.binary_search(&(zone as u32)).is_ok()
    }

    /// Like `frontage_side`, but while planning: the street nearest the
    /// click may be one still drafted on the plan (a road drawn there and
    /// not yet built), which the zoning will run along once its phase is
    /// built.
    pub fn plan_frontage_side(&self, at: PosMm, toward: PosMm) -> Option<bool> {
        let map = self.frontage_street(at, toward).map(|(_, pts)| {
            let d = crate::zoning::project(&pts, at)
                .0
                .max(crate::zoning::project(&pts, toward).0);
            (d, pts)
        });
        let draft = self
            .masterplan
            .draft
            .items
            .iter()
            .filter(|i| i.built.is_none())
            .filter_map(|i| match &i.work {
                Command::BuildRoad {
                    a,
                    b,
                    kind: EdgeKind::Street,
                    bend,
                    raised: false,
                } => Some(crate::construction::road_points(*a, *b, *bend, false)),
                _ => None,
            })
            .map(|pts| {
                let d = crate::zoning::project(&pts, at)
                    .0
                    .max(crate::zoning::project(&pts, toward).0);
                (d, pts)
            })
            .filter(|(d, _)| *d <= crate::zoning::REACH_MM)
            .min_by_key(|(d, _)| *d);
        let pts = match (map, draft) {
            (Some(m), Some(d)) => {
                if d.0 < m.0 {
                    d.1
                } else {
                    m.1
                }
            }
            (Some(m), None) => m.1,
            (None, Some(d)) => d.1,
            (None, None) => return None,
        };
        Some(crate::zoning::side_along(&pts, at, toward))
    }

    /// Why a plot is held from everyone, if it is.
    pub fn plot_held(&self, zone: usize, plot: usize) -> Option<String> {
        self.reserve_refusal(&Command::DevelopPlot {
            zone: zone as u32,
            plot: plot as u32,
        })
    }

    /// After zoning: how many of the new zone's plots kept land holds.
    pub(crate) fn zone_held_note(&self) -> String {
        let Some(zi) = self.zoning.zones.len().checked_sub(1) else {
            return String::new();
        };
        let n = (0..self.zoning.zones[zi].plots.len())
            .filter(|p| self.plot_held(zi, *p).is_some())
            .count();
        if n == 0 {
            return String::new();
        }
        format!(
            "; {} on kept land held (not built while it is kept)",
            plural(n, "plot")
        )
    }

    // ------------------------------------------------------------- preview

    /// The phases from the first unbuilt one up to `upto`, built on a copy
    /// in order: what each draft costs or why it cannot be built, and what
    /// the new homes would have.
    pub fn plan_preview(&self, upto: u32) -> PlanPreview {
        let mut c = self.clone();
        c.masterplan.applying = true;
        let start_places = c.places.len();
        let mut pv = PlanPreview {
            upto,
            management: self.works.mode == crate::works::WorksMode::Management,
            ..Default::default()
        };
        // The account's line, started with what it has now.
        fn payer<'a>(v: &'a mut Vec<PayerPreview>, a: Account, w: &World) -> &'a mut PayerPreview {
            let i = match v.iter().position(|p| p.account == a) {
                Some(i) => i,
                None => {
                    let has = w.balance(a);
                    v.push(PayerPreview {
                        account: a,
                        works_p: 0,
                        grants_p: 0,
                        levy_p: 0,
                        has_p: has,
                        after_p: has,
                    });
                    v.len() - 1
                }
            };
            &mut v[i]
        }
        for phase in 1..=upto.min(PHASES) {
            let todo: Vec<(u32, u32, Command)> = c
                .phase_drafts(phase)
                .iter()
                .map(|i| (i.id, i.group, i.work.clone()))
                .collect();
            if todo.is_empty() {
                continue;
            }
            let mut t = PhaseTotal {
                phase,
                ..Default::default()
            };
            for (id, group, work) in todo {
                // Priced, checked and paid exactly as building it would be:
                // a grant offered now counts, and so does the levy each
                // house built earlier in the order has brought in.
                let q = c.works_quote(&work);
                let short = c.works_refusal(&q).is_some();
                let label = self.draft_label(&work);
                let built_before = c.buildings.len();
                let r = c.act(&work);
                let (ok, reason) = match &r {
                    Ok(_) => (true, None),
                    Err(e) => (false, Some(e.clone())),
                };
                let price_p = if ok { q.as_ref().map_or(0, |q| q.p) } else { 0 };
                let levy = match (&work, ok) {
                    (Command::PlaceBuilding { def, .. }, true)
                    | (
                        Command::PlaceBuildingAt { def, .. }
                        | Command::PlaceBuildingFree { def, .. },
                        true,
                    ) if c.buildings.len() > built_before => {
                        let b = c.buildings[c.buildings.len() - 1].id;
                        let p = self
                            .find_def(def)
                            .map_or(0, |d| crate::works::building_levy(&d));
                        Some((c.council_of_building(b), p))
                    }
                    _ => None,
                };
                if let (Some(q), true) = (&q, ok) {
                    let grant = q.grant.as_ref().map_or(0, |g| g.p);
                    let p = payer(&mut pv.payers, q.payer, self);
                    p.works_p += q.p;
                    p.grants_p += grant;
                }
                if let Some((a, l)) = levy.filter(|x| x.1 > 0 && pv.management) {
                    payer(&mut pv.payers, a, self).levy_p += l;
                }
                t.works += 1;
                t.ok += usize::from(ok);
                t.price_p += price_p;
                t.levy_p += levy.map_or(0, |x| x.1);
                pv.items.push(ItemPreview {
                    id,
                    group,
                    phase,
                    label,
                    ok,
                    reason,
                    price_p,
                    short: short && !ok,
                });
            }
            pv.phases.push(t);
        }
        pv.ok = !pv.items.is_empty() && pv.items.iter().all(|i| i.ok);
        for p in pv.payers.iter_mut() {
            p.after_p = c.balance(p.account);
        }
        pv.payers.sort_by_key(|p| p.account);
        // The new homes and what they would bring.
        let homes: Vec<PlaceId> = c.places[start_places..]
            .iter()
            .filter(|p| p.kind == PlaceKind::Home)
            .map(|p| p.id)
            .collect();
        pv.homes = homes.len() as u32;
        let (hh, people, kids) = self
            .households
            .iter()
            .filter(|h| !h.members.is_empty())
            .fold((0u64, 0u64, 0u64), |(h, p, k), x| {
                let kids = x
                    .members
                    .iter()
                    .filter(|r| ec_sim_folk::people::school_age(self.resident(**r).age))
                    .count() as u64;
                (h + 1, p + x.members.len() as u64, k + kids)
            });
        let per = |n: u64| (pv.homes as u64 * n + hh / 2).checked_div(hh).unwrap_or(0) as u32;
        pv.people = per(people);
        pv.children = per(kids);
        pv.school_free = self
            .places
            .iter()
            .filter(|p| p.kind == PlaceKind::School)
            .map(|p| {
                let taken = self
                    .residents
                    .iter()
                    .filter(|r| r.school == Some(p.id) && r.state != crate::model::ResState::Gone)
                    .count() as u32;
                self.school_capacity(p.id).saturating_sub(taken)
            })
            .sum();
        // How far on foot from the farthest new home.
        let step = homes.len().div_ceil(ACCESS_SAMPLE).max(1);
        let sample: Vec<PlaceId> = homes.iter().step_by(step).copied().collect();
        for (label, kinds) in ACCESS_KINDS {
            let targets: Vec<&crate::model::Place> = c
                .places
                .iter()
                .filter(|p| kinds.contains(&p.kind))
                .collect();
            let mut worst: Option<(i64, PlaceId, PlaceId)> = None;
            let mut cut_off = 0u32;
            for h in &sample {
                let from = c.places[h.index()].node;
                let best = targets
                    .iter()
                    .filter_map(|t| {
                        c.graph
                            .route_open(from, t.node, Mode::Walk)
                            .map(|r| (r.length_mm, t.id))
                    })
                    .min();
                match best {
                    Some((d, t)) => {
                        if worst.is_none_or(|w| d > w.0) {
                            worst = Some((d, *h, t));
                        }
                    }
                    None => cut_off += 1,
                }
            }
            pv.access.push(Access {
                what: label.to_string(),
                worst: worst.map(|(d, h, t)| {
                    (
                        d,
                        c.places[h.index()].name.clone(),
                        c.places[t.index()].name.clone(),
                    )
                }),
                cut_off,
                none_on_map: targets.is_empty(),
            });
        }
        pv.sampled = sample.len() as u32;
        // Drafts in kept land.
        for it in self
            .masterplan
            .draft
            .items
            .iter()
            .filter(|i| i.built.is_none() && i.phase <= upto)
        {
            if let Some((def, quad)) = self.draft_quad(&it.work) {
                for r in self.reserves_under(&quad) {
                    let ok = self.reserve_rule(r, &def, true, false).is_none();
                    pv.kept.push(format!(
                        "{} is in {} ({}){}",
                        self.draft_label(&it.work),
                        r.name,
                        r.kind.label(),
                        if ok {
                            ""
                        } else {
                            ": it cannot be built while that stands"
                        }
                    ));
                }
            }
        }
        pv
    }

    // --------------------------------------------------------------- panel

    /// The plan, in lines for its panel.
    pub fn plan_lines(&self) -> Vec<String> {
        let d = &self.masterplan.draft;
        let mut out = Vec::new();
        let unbuilt = d.items.iter().filter(|i| i.built.is_none()).count();
        let built = d.items.len() - unbuilt;
        out.push(format!(
            "Plan: {} to build, {} built, in {}",
            plural(unbuilt, "draft"),
            built,
            plural(d.groups.len(), "group")
        ));
        for p in 1..=PHASES {
            let n = d.items.iter().filter(|i| i.phase == p).count();
            if n == 0 {
                continue;
            }
            let left = self.phase_drafts(p).len();
            let sched = self.masterplan.schedules.iter().find(|s| s.phase == p);
            let mut line = format!(
                "Phase {p}: {}{}",
                plural(n, "draft"),
                if left == 0 {
                    ", built".to_string()
                } else if left < n {
                    format!(", {left} to build")
                } else {
                    String::new()
                }
            );
            if let Some(s) = sched {
                line.push_str(&format!("; set for day {}", s.day));
                if !s.waiting.is_empty() {
                    line.push_str(&format!(", waiting: {}", s.waiting));
                }
            }
            out.push(line);
        }
        for r in d.reserves.iter().filter(|r| r.live()) {
            let ha = area2(&r.area).unsigned_abs() / 2 / 10_000_000_000;
            out.push(format!("{} ({}), about {ha} ha", r.name, r.kind.label()));
        }
        out
    }

    // ---------------------------------------------------------- invariants

    pub(crate) fn masterplan_violations(&self) -> Vec<String> {
        let mp = &self.masterplan;
        let d = &mp.draft;
        let mut v = Vec::new();
        if mp.applying {
            v.push("the plan is left building a phase".into());
        }
        for w in d.items.windows(2) {
            if w[0].id >= w[1].id {
                v.push(format!(
                    "plan drafts {} and {} out of order",
                    w[0].id, w[1].id
                ));
            }
        }
        for it in &d.items {
            if it.id > d.next_item {
                v.push(format!("plan draft {} is past the next id", it.id));
            }
            if !(1..=PHASES).contains(&it.phase) {
                v.push(format!("plan draft {} is in phase {}", it.id, it.phase));
            }
            if !d.groups.iter().any(|g| g.id == it.group) {
                v.push(format!("plan draft {} is in no group", it.id));
            }
            if !plannable(&it.work) {
                v.push(format!("plan draft {} cannot be planned", it.id));
            }
            if it.built.is_some_and(|t| t > self.tick) {
                v.push(format!("plan draft {} built in the future", it.id));
            }
        }
        for (i, g) in d.groups.iter().enumerate() {
            if d.groups[..i].iter().any(|o| o.id == g.id) {
                v.push(format!("two plan groups are {}", g.id));
            }
        }
        for (i, r) in d.reserves.iter().enumerate() {
            if d.reserves[..i].iter().any(|o| o.id == r.id) {
                v.push(format!("two pieces of kept land are {}", r.id));
            }
            if let Some(why) = area_problem(&r.area) {
                v.push(format!("{}: {why}", r.name));
            }
            if r.lifted.is_some_and(|t| t < r.drawn) {
                v.push(format!("{} lifted before it was kept", r.name));
            }
        }
        for w in mp.schedules.windows(2) {
            if w[0].phase >= w[1].phase {
                v.push("plan schedules out of order".into());
            }
        }
        for s in &mp.schedules {
            if !(1..=PHASES).contains(&s.phase) {
                v.push(format!("phase {} scheduled", s.phase));
            }
        }
        if !mp.schedules.is_empty() && !mp.ticking {
            v.push("phases are scheduled but nobody checks them".into());
        }
        if mp.undo.len() > HISTORY || mp.redo.len() > HISTORY {
            v.push("plan history too long".into());
        }
        if mp.zones.windows(2).any(|w| w[0] >= w[1])
            || mp
                .zones
                .iter()
                .any(|z| *z as usize >= self.zoning.zones.len())
        {
            v.push("the plan's zones are not zones in order".into());
        }
        v
    }
}

/// A reason without its figures: the same reason whatever the money.
fn gist(s: &str) -> String {
    s.chars()
        .filter(|c| !c.is_ascii_digit() && !matches!(c, ',' | '.' | '£'))
        .collect()
}

/// May a green belt have a building of this kind (farm buildings and
/// local transport only)?
fn green_belt_allows(w: &World, def: &str) -> bool {
    w.find_def(def).is_some_and(|d| {
        !d.units.is_empty()
            && d.units.iter().all(|u| {
                matches!(
                    u.place,
                    PlaceKind::Farm
                        | PlaceKind::BusStop
                        | PlaceKind::Station
                        | PlaceKind::TramStop
                        | PlaceKind::MetroStation
                )
            })
    })
}

/// The kinds of place a preview measures the walk to.
pub const ACCESS_KINDS: [(&str, &[PlaceKind]); 4] = [
    ("school", &[PlaceKind::School]),
    ("shop", &[PlaceKind::Shop]),
    ("surgery", &[PlaceKind::Surgery]),
    (
        "bus stop or station",
        &[
            PlaceKind::BusStop,
            PlaceKind::Station,
            PlaceKind::TramStop,
            PlaceKind::MetroStation,
        ],
    ),
];

/// One draft in a preview.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ItemPreview {
    pub id: u32,
    pub group: u32,
    pub phase: u32,
    pub label: String,
    pub ok: bool,
    pub reason: Option<String>,
    /// Its public works' price, if it could be built.
    pub price_p: i64,
    /// Not built because whoever pays could not afford it then.
    pub short: bool,
}

/// One account's money in a preview (Management: the council's own
/// money; Creative: what the subsidy pays).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PayerPreview {
    pub account: Account,
    /// The public works it pays for (the whole price).
    pub works_p: i64,
    /// Grants paid in towards them.
    pub grants_p: i64,
    /// Levies on the new homes and shops it takes (Management).
    pub levy_p: i64,
    /// Its money now, and after the phases are built.
    pub has_p: i64,
    pub after_p: i64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PhaseTotal {
    pub phase: u32,
    pub works: usize,
    pub ok: usize,
    pub price_p: i64,
    /// The levy its builders would pay the council.
    pub levy_p: i64,
}

/// The walk from the new homes to one kind of place.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Access {
    pub what: String,
    /// The farthest new home's walk to its nearest one: mm, the home, the
    /// place.
    pub worst: Option<(i64, String, String)>,
    /// New homes with no way there on foot.
    pub cut_off: u32,
    pub none_on_map: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PlanPreview {
    pub upto: u32,
    pub items: Vec<ItemPreview>,
    pub phases: Vec<PhaseTotal>,
    /// Who pays and takes the levies, and their money.
    pub payers: Vec<PayerPreview>,
    pub management: bool,
    pub ok: bool,
    pub homes: u32,
    pub people: u32,
    pub children: u32,
    pub school_free: u32,
    pub access: Vec<Access>,
    /// New homes whose walks were measured.
    pub sampled: u32,
    /// Drafts in kept land.
    pub kept: Vec<String>,
}

impl PlanPreview {
    pub fn total_p(&self) -> i64 {
        self.phases.iter().map(|p| p.price_p).sum()
    }

    /// Could every payer pay for each draft when its turn came (always,
    /// outside Management)?
    pub fn affordable(&self) -> bool {
        !self.items.iter().any(|i| i.short)
    }

    /// The preview in lines, for a panel or a report.
    pub fn lines(&self, w: &World) -> Vec<String> {
        let mut out = Vec::new();
        if self.items.is_empty() {
            out.push(format!("Nothing to build up to phase {}", self.upto));
            return out;
        }
        for t in &self.phases {
            out.push(format!(
                "Phase {}: {} of {} can be built; public works {}, levy {}",
                t.phase,
                t.ok,
                plural(t.works, "draft"),
                w.pounds_of_day(t.price_p),
                w.pounds_of_day(t.levy_p)
            ));
        }
        for i in self.items.iter().filter(|i| !i.ok) {
            out.push(format!(
                "Cannot build {} (phase {}): {}",
                i.label,
                i.phase,
                i.reason.clone().unwrap_or_default()
            ));
        }
        for p in &self.payers {
            let who = w.council_label(p.account);
            let who = match who.chars().next() {
                Some(f) => f.to_uppercase().chain(who.chars().skip(1)).collect(),
                None => who,
            };
            if !self.management {
                out.push(format!(
                    "{who}: public works {} (the Creative subsidy pays)",
                    w.pounds_of_day(p.works_p)
                ));
                continue;
            }
            let grants = if p.grants_p > 0 {
                format!(" ({} of it from grants)", w.pounds_of_day(p.grants_p))
            } else {
                String::new()
            };
            let levies = if p.levy_p > 0 {
                format!(" and takes {} in levies", w.pounds_of_day(p.levy_p))
            } else {
                String::new()
            };
            out.push(format!(
                "{who} pays {} in public works{grants}{levies}: {} now, {} after",
                w.pounds_of_day(p.works_p),
                w.pounds_of_day(p.has_p),
                w.pounds_of_day(p.after_p),
            ));
        }
        if self.homes > 0 {
            out.push(format!(
                "{} for about {} people, {} of school age; {} free at the schools now",
                plural(self.homes as usize, "new home"),
                self.people,
                self.children,
                plural(self.school_free as usize, "place")
            ));
            for a in &self.access {
                out.push(match (&a.worst, a.none_on_map) {
                    (_, true) => format!("No {} on the map", a.what),
                    (Some((d, home, to)), _) => format!(
                        "Nearest {} from the farthest new home ({home}): {} on foot ({to}){}",
                        a.what,
                        metres(*d),
                        if a.cut_off > 0 {
                            format!("; {} with no way there", plural(a.cut_off as usize, "home"))
                        } else {
                            String::new()
                        }
                    ),
                    (None, _) => format!("No way on foot from the new homes to a {}", a.what),
                });
            }
        }
        out.extend(self.kept.iter().cloned());
        out
    }
}

#[cfg(test)]
#[path = "masterplan_tests.rs"]
mod tests;
