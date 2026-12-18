//! Castles: a keep built from pieces, and a ruined castle restored (T-03;
//! SYS-04, SYS-14; Section 58).
//!
//! **Pieces.** A castle is built from pieces, each placed exactly: a keep,
//! towers, curtain walls, a gatehouse, a hall, and battlements on top of a
//! wall, tower, keep or gatehouse. A piece is a line from `a` to `b` with a
//! width and a height (a tower is round, `a` its centre and `width` its
//! diameter; a keep's, gatehouse's or hall's door is at its `a` end).
//! `BuildCastle` builds a whole design or nothing; `AddCastlePiece` adds
//! one piece to a castle, checked with the whole. Every refusal names the
//! piece and the rule it breaks:
//! - sizes: from the largest English keeps (Colchester's hall keep about
//!   46 by 33.5 m, Dover's 25.3 m high, Rochester's 38 m; Middleham's 32 by
//!   24 m and 15 m high) down to small towers; a keep stands at most twice
//!   as high as it is across, a tower three times, and a curtain wall at
//!   most six times as high as it is thick (design calls);
//! - joints: each end of a curtain wall stands in a tower, the keep or a
//!   gatehouse, or meets another wall's end; pieces may not run into one
//!   another except at those joints;
//! - a gatehouse stands in a curtain wall and faces out; walls need a
//!   gatehouse to be got through; battlements need a wall, tower, keep or
//!   gatehouse under them (not a hall's pitched roof), one set each;
//! - access: a new castle's way in (the gatehouse, or the keep's door) needs
//!   a street or footpath within 25 m, as a building's door does.
//!
//! Nothing else may be built on a castle's pieces: a road through a wall, a
//! house on a tower, is refused with the piece's name. A footpath may run
//! through a gatehouse (that is what a gatehouse is for).
//!
//! **A ruin.** `FoundRuin` puts the map's ruined castle in place (map
//! set-up, like the region's settlements: once, where nothing stands). Each
//! piece keeps its design and how much of it still stands: the original
//! fabric standing, any new fabric on top, whether it is roofed and
//! floored, whether loose masonry makes it unsafe, and its history. The
//! survey (`castle_survey`) is the restoration workflow's first step
//! (SYS-14): each piece's condition, what survives, access, the uses it
//! could take, and the cost and time of making it safe, repairing it or
//! restoring it whole.
//!
//! **Restoration** (`RestoreCastle`, previewed by `restoration_preview`
//! before anything is committed): each piece is left, consolidated (made
//! safe: loose masonry reset and wall tops capped, still a ruin), repaired
//! (its old stone repointed and the worst renewed in place) or restored
//! (rebuilt to its design height in new stone, roofed and floored). The
//! works run in three phases: making safe, repairs, restoring. Each phase
//! is paid as it begins, as public works are (from the parish account in
//! Management, by the Creative subsidy in Creative, nothing while public
//! works are off); in Management a plan the parish cannot pay for whole is
//! refused, and a later phase the parish can no longer pay for waits, and
//! says why, until it can. A phase takes the days its masons need. In
//! Creative the works may be done at once.
//!
//! **Its history is kept.** Restoration never resets when a castle was
//! built: its record keeps "built about 1280; slighted 1646", adds each
//! phase with its date, and tracks how much of what stands is original
//! fabric. New work is new fabric and is shown as new.
//!
//! **Figures** (sources in `docs/sections/t03_castle.md`): lime repointing
//! £60 a square metre of face (£40 to £80), capping wall tops and new
//! stone face £450 a square metre (heritage stone restoration £300 to
//! £600), stone wall repair £250 a square metre (£150 to £350), a
//! specialist stonemason £300 a day (£250 to £350) (MyBuilder, 2026); a
//! new roof £350 a square metre and a floor £400 a square metre (design
//! calls: natural slate £80 to £130 a square metre laid, trade2base, plus
//! the timbers); labour 60% of a price, 8 masons to a crew, 13 real days to
//! a village day. Prices are 2026 pounds at their full real price, as
//! public works are.

use crate::geo::{bbox_overlaps, EdgeKind, Footprint};
use crate::works::{Quote, WorksMode};
use crate::world::{Command, Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of};
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, PosMm, Tick};
use ec_sim_economy::ledger::Account;

/// A keep's, tower's, gatehouse's or hall's walls, for capping and stone
/// (a design call: curtain walls 1.5 to 4 m, Dover's keep up to 6.4 m).
pub const SHELL_MM: i64 = 3_000;
/// Two curtain walls meet where their ends are this close.
pub const JOINT_MM: i64 = 1_500;
/// At most this many pieces to a castle (a design call).
pub const MAX_PIECES: usize = 40;
/// Under this share of its height standing, a piece is footings.
pub const FOOTINGS_PCT: i64 = 15;
/// A storey of a keep, and of a tower (for floors).
pub const KEEP_STOREY_MM: i64 = 5_000;
pub const TOWER_STOREY_MM: i64 = 6_000;
/// Battlements: merlons this thick, and half the run is gaps.
pub const MERLON_MM: i64 = 600;

/// Prices, pence a square metre (2026).
pub const REPOINT_P_PER_M2: i64 = 6_000;
pub const CAP_P_PER_M2: i64 = 45_000;
pub const REPAIR_P_PER_M2: i64 = 25_000;
pub const REBUILD_P_PER_M2: i64 = 45_000;
pub const ROOF_P_PER_M2: i64 = 35_000;
pub const FLOOR_P_PER_M2: i64 = 40_000;
/// Repairs renew this much of a piece's old face (per mille; a design call).
pub const RENEW_PM: i64 = 50;
/// Labour, of a price (per cent); a mason's day (pence); masons in a crew.
pub const LABOUR_PCT: i64 = 60;
pub const MASON_DAY_P: i64 = 30_000;
pub const CREW: i64 = 8;
/// Real days to a village day (as condition and crops).
pub const REAL_DAYS: i64 = crate::condition::YEAR_SHARE;
/// The masons' day is reckoned at this hour.
pub const WORK_HOUR: u64 = 16;
/// Upkeep of a castle a real year, of its face at repair price (per mille;
/// a design call).
pub const UPKEEP_PM: i64 = 10;
/// Within this of a way, a castle's way in can be reached.
pub const REACH_MM: i64 = crate::construction::DOOR_REACH_MM;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    #[default]
    Keep,
    Tower,
    Wall,
    Gatehouse,
    Hall,
    Battlements,
}
persist_unit_enum!(Kind {
    Keep = 0,
    Tower = 1,
    Wall = 2,
    Gatehouse = 3,
    Hall = 4,
    Battlements = 5
});

impl Kind {
    pub const ALL: [Kind; 6] = [
        Kind::Keep,
        Kind::Tower,
        Kind::Wall,
        Kind::Gatehouse,
        Kind::Hall,
        Kind::Battlements,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Kind::Keep => "keep",
            Kind::Tower => "tower",
            Kind::Wall => "curtain wall",
            Kind::Gatehouse => "gatehouse",
            Kind::Hall => "hall",
            Kind::Battlements => "battlements",
        }
    }

    /// Can take a roof.
    pub fn roofable(self) -> bool {
        matches!(
            self,
            Kind::Keep | Kind::Tower | Kind::Gatehouse | Kind::Hall
        )
    }

    /// Can carry battlements.
    pub fn carries(self) -> bool {
        matches!(
            self,
            Kind::Keep | Kind::Tower | Kind::Wall | Kind::Gatehouse
        )
    }

    /// A curtain wall may end in it.
    pub fn joins(self) -> bool {
        matches!(self, Kind::Keep | Kind::Tower | Kind::Gatehouse)
    }

    /// (length, width, height) limits, mm. Length 0..0: a round piece.
    pub fn limits(self) -> [(i64, i64); 3] {
        match self {
            Kind::Keep => [(10_000, 46_000), (10_000, 34_000), (8_000, 40_000)],
            Kind::Tower => [(0, 0), (5_000, 16_000), (6_000, 30_000)],
            Kind::Wall => [(3_000, 80_000), (1_500, 4_000), (3_000, 14_000)],
            Kind::Gatehouse => [(8_000, 20_000), (8_000, 25_000), (6_000, 20_000)],
            Kind::Hall => [(10_000, 40_000), (6_000, 15_000), (5_000, 15_000)],
            Kind::Battlements => [(0, 0), (0, 0), (1_200, 2_400)],
        }
    }
}

/// A piece's design: where it stands and how big it is when whole.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Spec {
    pub kind: Kind,
    /// Its name ("the north-west tower"); empty: named when built.
    pub name: String,
    pub a: PosMm,
    pub b: PosMm,
    pub width_mm: i64,
    pub height_mm: i64,
    /// Battlements: the piece they stand on (its place in the list).
    pub on: Option<u32>,
}
persist_struct!(Spec {
    kind,
    name,
    a,
    b,
    width_mm,
    height_mm,
    on
});

impl Spec {
    pub fn new(kind: Kind, a: PosMm, b: PosMm, width_mm: i64, height_mm: i64) -> Spec {
        Spec {
            kind,
            name: String::new(),
            a,
            b,
            width_mm,
            height_mm,
            on: None,
        }
    }

    /// Battlements on piece `on`, `height_mm` high.
    pub fn battlements(on: u32, height_mm: i64) -> Spec {
        Spec {
            kind: Kind::Battlements,
            height_mm,
            on: Some(on),
            ..Default::default()
        }
    }

    pub fn len_mm(&self) -> i64 {
        self.a.dist_mm(self.b)
    }

    pub fn centre(&self) -> PosMm {
        PosMm::new((self.a.x + self.b.x) / 2, (self.a.y + self.b.y) / 2, 0)
    }

    /// Its four corners in plan (round it, in order). A tower is drawn as
    /// its square for clearances. Battlements have none of their own.
    pub fn quad(&self) -> Option<[PosMm; 4]> {
        match self.kind {
            Kind::Battlements => None,
            Kind::Tower => {
                let r = self.width_mm / 2;
                let c = self.a;
                Some([
                    PosMm::new(c.x - r, c.y - r, 0),
                    PosMm::new(c.x + r, c.y - r, 0),
                    PosMm::new(c.x + r, c.y + r, 0),
                    PosMm::new(c.x - r, c.y + r, 0),
                ])
            }
            _ => {
                let (dx, dy) = (self.b.x - self.a.x, self.b.y - self.a.y);
                let len = self.len_mm().max(1);
                let h = self.width_mm / 2;
                // Square to the line, to its left.
                let (nx, ny) = (-dy * h / len, dx * h / len);
                Some([
                    PosMm::new(self.a.x - nx, self.a.y - ny, 0),
                    PosMm::new(self.b.x - nx, self.b.y - ny, 0),
                    PosMm::new(self.b.x + nx, self.b.y + ny, 0),
                    PosMm::new(self.a.x + nx, self.a.y + ny, 0),
                ])
            }
        }
    }

    pub fn footprint(&self) -> Option<Footprint> {
        self.quad()
            .map(|q| Footprint::from_corners(BuildingId(u32::MAX), q))
    }

    /// Its plan area (mm²).
    pub fn plan_mm2(&self) -> i128 {
        match self.kind {
            Kind::Tower => {
                let d = self.width_mm as i128;
                355 * d * d / 452
            }
            Kind::Battlements | Kind::Wall => 0,
            _ => self.len_mm() as i128 * self.width_mm as i128,
        }
    }

    /// Its outer run of wall in plan (mm): round it, or a wall's length.
    pub fn perimeter_mm(&self) -> i64 {
        match self.kind {
            Kind::Wall => self.len_mm(),
            Kind::Tower => 355 * self.width_mm / 113,
            Kind::Battlements => 0,
            _ => 2 * (self.len_mm() + self.width_mm),
        }
    }

    /// Its floors above the ground.
    pub fn floors(&self) -> i64 {
        match self.kind {
            Kind::Keep => (self.height_mm / KEEP_STOREY_MM - 1).max(0),
            Kind::Tower => (self.height_mm / TOWER_STOREY_MM - 1).max(0),
            Kind::Gatehouse => 1,
            _ => 0,
        }
    }
}

/// How a ruined piece stands when the records begin.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RuinState {
    pub standing_mm: i64,
    pub roofed: bool,
    pub unsafe_: bool,
}

/// A piece as it stands.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Piece {
    pub spec: Spec,
    /// Original fabric standing (mm of its height).
    pub old_mm: i64,
    /// New fabric on top of it.
    pub new_mm: i64,
    /// Of the old face, renewed in place by repairs (per mille).
    pub renewed_pm: i64,
    pub roofed: bool,
    pub floored: bool,
    /// Loose masonry: fenced off until made safe.
    pub unsafe_: bool,
    /// Made safe: loose stone reset, the top capped.
    pub capped: bool,
    pub repaired: Option<Tick>,
    pub restored: Option<Tick>,
}
persist_struct!(Piece {
    spec,
    old_mm,
    new_mm,
    renewed_pm,
    roofed,
    floored,
    unsafe_,
    capped,
    repaired,
    restored
});

/// What a piece is like now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Whole,
    Roofless,
    Ruined,
    Footings,
    Lost,
}

impl State {
    pub fn label(self) -> &'static str {
        match self {
            State::Whole => "whole",
            State::Roofless => "roofless",
            State::Ruined => "ruined",
            State::Footings => "footings only",
            State::Lost => "lost",
        }
    }
}

impl Piece {
    pub fn standing_mm(&self) -> i64 {
        self.old_mm + self.new_mm
    }

    pub fn state(&self) -> State {
        let (s, h) = (self.standing_mm(), self.spec.height_mm);
        if s <= 0 {
            State::Lost
        } else if s * 100 < h * FOOTINGS_PCT {
            State::Footings
        } else if s < h {
            State::Ruined
        } else if self.spec.kind.roofable() && !self.roofed {
            State::Roofless
        } else {
            State::Whole
        }
    }

    /// At its full height.
    pub fn full(&self) -> bool {
        self.standing_mm() >= self.spec.height_mm
    }
}

/// A line in a castle's history.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Note {
    /// When, as the record has it ("about 1280", "Spring 2027").
    pub when: String,
    pub at: Tick,
    pub text: String,
}
persist_struct!(Note { when, at, text });

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Work {
    #[default]
    Leave,
    Consolidate,
    Repair,
    Restore,
}
persist_unit_enum!(Work {
    Leave = 0,
    Consolidate = 1,
    Repair = 2,
    Restore = 3
});

impl Work {
    pub fn label(self) -> &'static str {
        match self {
            Work::Leave => "left as it is",
            Work::Consolidate => "made safe as a ruin",
            Work::Repair => "repaired",
            Work::Restore => "restored whole",
        }
    }
}

/// The works' phases.
pub const PHASES: [&str; 3] = ["making safe", "repairs", "restoring"];

/// One piece's work in a plan.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Job {
    pub piece: u32,
    pub work: Work,
}
persist_struct!(Job { piece, work });

/// A restoration plan.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Plan {
    pub castle: u32,
    pub jobs: Vec<Job>,
    /// All at once (Creative only).
    pub instant: bool,
}
persist_struct!(Plan {
    castle,
    jobs,
    instant
});

/// A new castle's design.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Design {
    pub name: String,
    pub pieces: Vec<Spec>,
}
persist_struct!(Design { name, pieces });

/// Works under way.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Works {
    pub jobs: Vec<Job>,
    /// The phase under way (0..3).
    pub phase: u32,
    pub days_left: u32,
    /// The phase under way is paid for.
    pub paid: bool,
    /// Each phase's price and days.
    pub costs: Vec<i64>,
    pub days: Vec<u32>,
    pub began: Tick,
    /// Why the phase is waiting, if it is.
    pub waiting: String,
}
persist_struct!(Works {
    jobs,
    phase,
    days_left,
    paid,
    costs,
    days,
    began,
    waiting
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Castle {
    pub id: u32,
    pub name: String,
    /// When it was built, as its record has it.
    pub founded: String,
    /// Built in the game (in a medieval style), not an old castle.
    pub new_build: bool,
    pub pieces: Vec<Piece>,
    pub history: Vec<Note>,
    pub works: Option<Works>,
    /// Paid for its works so far (pence).
    pub spent_p: i64,
}
persist_struct!(Castle {
    id,
    name,
    founded,
    new_build,
    pieces,
    history,
    works,
    spent_p
});

impl Castle {
    /// Its pieces' designs.
    pub fn specs(&self) -> Vec<Spec> {
        self.pieces.iter().map(|p| p.spec.clone()).collect()
    }

    /// Of what stands, the share that is original fabric (per mille), by
    /// face.
    pub fn original_pm(&self) -> i64 {
        let specs = self.specs();
        let (mut old, mut all) = (0i128, 0i128);
        for (i, p) in self.pieces.iter().enumerate() {
            let run = run_mm(&specs, i) as i128;
            let o = run * p.old_mm as i128;
            old += o * (1000 - p.renewed_pm) as i128 / 1000;
            all += run * p.standing_mm() as i128;
        }
        if all == 0 {
            0
        } else {
            (old * 1000 / all) as i64
        }
    }

    /// Of the whole design, the share that stands (per mille), by face.
    pub fn standing_pm(&self) -> i64 {
        let specs = self.specs();
        let (mut s, mut all) = (0i128, 0i128);
        for (i, p) in self.pieces.iter().enumerate() {
            let run = run_mm(&specs, i) as i128;
            s += run * p.standing_mm().min(p.spec.height_mm) as i128;
            all += run * p.spec.height_mm as i128;
        }
        if all == 0 {
            0
        } else {
            (s * 1000 / all) as i64
        }
    }

    /// Its way in: the gatehouse, else the keep, the hall, a tower.
    pub fn entrance(&self) -> Option<usize> {
        entrance(&self.specs())
    }

    pub(crate) fn note(&mut self, when: String, at: Tick, text: String) {
        self.history.push(Note { when, at, text });
    }
}

/// The castles on the map.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Castles {
    pub list: Vec<Castle>,
    /// The masons' day is scheduled.
    pub ticking: bool,
}
persist_struct!(Castles { list, ticking });

pub(crate) fn wanted(w: &World) -> bool {
    w.castles != Castles::default()
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.castles);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Castles, DecodeError> {
    let c: Castles = Dec::new(s).get()?;
    for (i, k) in c.list.iter().enumerate() {
        if k.id as usize != i {
            return Err(DecodeError(format!("castle {i} is listed as {}", k.id)));
        }
        for p in &k.pieces {
            let under = p.spec.on.map(|o| k.pieces.get(o as usize));
            let bad = match (p.spec.kind, under) {
                (Kind::Battlements, Some(Some(u))) => !u.spec.kind.carries(),
                (Kind::Battlements, _) => true,
                (_, None) => false,
                (_, Some(_)) => true,
            };
            if bad {
                return Err(DecodeError(format!(
                    "castle {i}'s {} stand on no piece it has",
                    p.spec.name
                )));
            }
        }
        if let Some(w) = &k.works {
            if w.phase as usize >= PHASES.len() || w.costs.len() != 3 || w.days.len() != 3 {
                return Err(DecodeError(format!(
                    "castle {i}'s works are at phase {}",
                    w.phase
                )));
            }
            if w.jobs.iter().any(|j| j.piece as usize >= k.pieces.len()) {
                return Err(DecodeError(format!(
                    "castle {i}'s works name a piece it has not"
                )));
            }
        }
    }
    Ok(c)
}

/// "north-west", from the line dx, dy (y north).
pub fn compass(dx: i64, dy: i64) -> &'static str {
    let (ax, ay) = (dx.abs() as i128, dy.abs() as i128);
    if ay * 1000 > ax * 2414 {
        if dy > 0 {
            "north"
        } else {
            "south"
        }
    } else if ax * 1000 > ay * 2414 {
        if dx > 0 {
            "east"
        } else {
            "west"
        }
    } else {
        match (dx > 0, dy > 0) {
            (true, true) => "north-east",
            (false, true) => "north-west",
            (true, false) => "south-east",
            (false, false) => "south-west",
        }
    }
}

/// The run of wall face, both sides (mm), of piece `i`: what is priced by
/// the square metre of its height.
pub fn run_mm(specs: &[Spec], i: usize) -> i64 {
    let s = &specs[i];
    match s.kind {
        Kind::Battlements => {
            s.on.and_then(|p| specs.get(p as usize))
                .map_or(0, |p| p.perimeter_mm())
        }
        _ => 2 * s.perimeter_mm(),
    }
}

/// The top to cap (mm²) of piece `i`.
fn top_mm2(specs: &[Spec], i: usize) -> i128 {
    let s = &specs[i];
    match s.kind {
        Kind::Battlements => 0,
        Kind::Wall => s.len_mm() as i128 * s.width_mm as i128,
        _ => s.perimeter_mm() as i128 * SHELL_MM as i128,
    }
}

/// Its stone (mm³) for `h` mm of height.
fn stone_mm3(specs: &[Spec], i: usize, h: i64) -> i128 {
    let s = &specs[i];
    let thick = match s.kind {
        Kind::Wall => s.width_mm,
        Kind::Battlements => MERLON_MM / 2,
        _ => SHELL_MM,
    };
    // Two faces round a piece make one run of wall; battlements' run is
    // already one, and their thickness already allows for the gaps.
    let run = match s.kind {
        Kind::Battlements => run_mm(specs, i),
        _ => run_mm(specs, i) / 2,
    };
    run as i128 * thick as i128 * h as i128
}

/// The first piece (by place in the list) the line p-q runs through, if
/// any. A footpath may pass through a gatehouse, walls and all.
pub fn piece_in_way(specs: &[Spec], p: PosMm, q: PosMm, footpath: bool) -> Option<usize> {
    let fps: Vec<Option<Footprint>> = specs.iter().map(|s| s.footprint()).collect();
    let near: Vec<usize> = (0..specs.len())
        .filter(|i| fps[*i].as_ref().is_some_and(|f| bbox_overlaps(p, q, f)))
        .collect();
    if near.is_empty() {
        return None;
    }
    let gates: Vec<&Footprint> = near
        .iter()
        .filter(|i| specs[**i].kind == Kind::Gatehouse)
        .filter_map(|i| fps[*i].as_ref())
        .collect();
    let len = p.dist_mm(q).max(1);
    let steps = (len / 100).max(1);
    for k in 0..=steps {
        let s = p.lerp(q, k, steps);
        if footpath && gates.iter().any(|g| g.contains(s)) {
            continue;
        }
        if let Some(i) = near
            .iter()
            .find(|i| fps[**i].as_ref().is_some_and(|f| f.inside(s)))
        {
            return Some(*i);
        }
    }
    None
}

fn price(mm2: i128, p_per_m2: i64) -> i64 {
    (mm2 * p_per_m2 as i128 / 1_000_000) as i64
}

/// Its way in: the gatehouse, else the keep, the hall, a tower.
pub fn entrance(specs: &[Spec]) -> Option<usize> {
    for k in [Kind::Gatehouse, Kind::Keep, Kind::Hall, Kind::Tower] {
        if let Some(i) = specs.iter().position(|s| s.kind == k) {
            return Some(i);
        }
    }
    None
}

/// The door of a way in, outside the castle.
pub fn door_of(s: &Spec) -> PosMm {
    match s.kind {
        Kind::Tower => PosMm::new(s.a.x, s.a.y - s.width_mm / 2, 0),
        _ => s.a,
    }
}

fn centroid(specs: &[Spec]) -> PosMm {
    let with: Vec<PosMm> = specs
        .iter()
        .filter(|s| s.kind != Kind::Battlements)
        .map(|s| s.centre())
        .collect();
    let n = with.len().max(1) as i64;
    PosMm::new(
        with.iter().map(|p| p.x).sum::<i64>() / n,
        with.iter().map(|p| p.y).sum::<i64>() / n,
        0,
    )
}

/// Names the pieces that have none: "the keep", "the north-west tower",
/// "battlements on the gatehouse".
pub fn name_pieces(specs: &mut [Spec]) {
    let c = centroid(specs);
    for i in 0..specs.len() {
        if !specs[i].name.is_empty() || specs[i].kind == Kind::Battlements {
            continue;
        }
        let k = specs[i].kind;
        let many = specs.iter().filter(|s| s.kind == k).count() > 1;
        let base = if many {
            let m = specs[i].centre();
            format!("the {} {}", compass(m.x - c.x, m.y - c.y), k.label())
        } else {
            format!("the {}", k.label())
        };
        let mut name = base.clone();
        let mut n = 2;
        while specs
            .iter()
            .enumerate()
            .any(|(j, s)| j != i && s.name == name)
        {
            name = format!("{base} {n}");
            n += 1;
        }
        specs[i].name = name;
    }
    for i in 0..specs.len() {
        if specs[i].kind == Kind::Battlements && specs[i].name.is_empty() {
            let on = specs[i]
                .on
                .and_then(|p| specs.get(p as usize))
                .map_or("nothing".to_string(), |p| p.name.clone());
            specs[i].name = format!("battlements on {on}");
        }
    }
}

/// "1 day", "3 days".
pub fn days(n: u32) -> String {
    if n == 1 {
        "1 day".into()
    } else {
        format!("{n} days")
    }
}

fn m(mm: i64) -> String {
    if mm % 1000 == 0 {
        format!("{} m", mm / 1000)
    } else {
        format!("{:.1} m", mm as f64 / 1000.0)
    }
}

fn what(s: &Spec, i: usize) -> String {
    if s.name.is_empty() {
        format!("piece {} (a {})", i + 1, s.kind.label())
    } else {
        s.name.clone()
    }
}

/// Checks a design on its own: sizes, joints, battlements, the way in.
/// Pieces must be named first (`name_pieces`).
pub fn check_design(specs: &[Spec]) -> Result<(), String> {
    if specs.iter().all(|s| s.kind == Kind::Battlements) {
        return Err("a castle needs a keep, a tower, a wall, a gatehouse or a hall".into());
    }
    if specs.len() > MAX_PIECES {
        return Err(format!(
            "a castle has at most {MAX_PIECES} pieces; this one has {}",
            specs.len()
        ));
    }
    for (i, s) in specs.iter().enumerate() {
        let n = what(s, i);
        let [(l0, l1), (w0, w1), (h0, h1)] = s.kind.limits();
        let (len, w, h) = (s.len_mm(), s.width_mm, s.height_mm);
        match s.kind {
            Kind::Battlements => {}
            Kind::Tower => {
                if w < w0 || w > w1 {
                    return Err(format!(
                        "{n}: a tower is {} to {} across; this one is {}",
                        m(w0),
                        m(w1),
                        m(w)
                    ));
                }
            }
            _ => {
                if len < l0 || len > l1 {
                    return Err(format!(
                        "{n}: a {} is {} to {} long; this one is {}",
                        s.kind.label(),
                        m(l0),
                        m(l1),
                        m(len)
                    ));
                }
                let word = if s.kind == Kind::Wall {
                    "thick"
                } else {
                    "wide"
                };
                if w < w0 || w > w1 {
                    return Err(format!(
                        "{n}: a {} is {} to {} {word}; this one is {}",
                        s.kind.label(),
                        m(w0),
                        m(w1),
                        m(w)
                    ));
                }
            }
        }
        if h < h0 || h > h1 {
            return Err(if s.kind == Kind::Battlements {
                format!(
                    "{n}: battlements are {} to {} high; these are {}",
                    m(h0),
                    m(h1),
                    m(h)
                )
            } else {
                format!(
                    "{n}: a {} is {} to {} high; this one is {}",
                    s.kind.label(),
                    m(h0),
                    m(h1),
                    m(h)
                )
            });
        }
        let most = match s.kind {
            Kind::Wall => Some((6 * w, format!("a curtain wall {} thick", m(w)))),
            Kind::Keep => Some((2 * len.min(w), format!("a keep {} across", m(len.min(w))))),
            Kind::Tower => Some((3 * w, format!("a tower {} across", m(w)))),
            _ => None,
        };
        if let Some((most, of)) = most {
            if h > most {
                return Err(format!(
                    "{n}: {of} stands at most {} high; this one is {}",
                    m(most),
                    m(h)
                ));
            }
        }
        if s.kind == Kind::Battlements {
            let Some(p) = s.on.and_then(|p| specs.get(p as usize)) else {
                return Err(format!("{n}: battlements need a piece under them"));
            };
            if !p.kind.carries() {
                let why = match p.kind {
                    Kind::Battlements => "battlements cannot stand on battlements".to_string(),
                    _ => format!("{} has a pitched roof", p.name),
                };
                return Err(format!(
                    "{n}: battlements need a wall, tower, keep or gatehouse under them; {why}"
                ));
            }
            let pi = s.on.unwrap_or(0);
            if specs
                .iter()
                .take(i)
                .any(|o| o.kind == Kind::Battlements && o.on == Some(pi))
            {
                return Err(format!("{n}: {} already has battlements", p.name));
            }
        } else if s.on.is_some() {
            return Err(format!("{n}: only battlements stand on another piece"));
        }
    }
    // Pieces may not run into one another, but at the joints.
    let fps: Vec<Option<Footprint>> = specs.iter().map(|s| s.footprint()).collect();
    for i in 0..specs.len() {
        for j in i + 1..specs.len() {
            let (Some(fi), Some(fj)) = (&fps[i], &fps[j]) else {
                continue;
            };
            if !fi.overlaps(fj) {
                continue;
            }
            let (si, sj) = (&specs[i], &specs[j]);
            let joint = |w: &Spec, o: &Spec, fo: &Footprint| {
                w.kind == Kind::Wall
                    && o.kind.joins()
                    && (o.kind == Kind::Gatehouse || fo.contains(w.a) || fo.contains(w.b))
            };
            let walls = si.kind == Kind::Wall
                && sj.kind == Kind::Wall
                && [si.a, si.b]
                    .iter()
                    .any(|p| [sj.a, sj.b].iter().any(|q| p.dist_mm(*q) <= JOINT_MM));
            if joint(si, sj, fj) || joint(sj, si, fi) || walls {
                continue;
            }
            return Err(format!("{} runs into {}", cap(&what(si, i)), what(sj, j)));
        }
    }
    // Each end of a curtain wall stands in a tower, the keep or a
    // gatehouse, or meets another wall's end.
    for (i, s) in specs.iter().enumerate() {
        if s.kind != Kind::Wall {
            continue;
        }
        for (end, other) in [(s.a, s.b), (s.b, s.a)] {
            let held = specs.iter().enumerate().any(|(j, o)| {
                j != i
                    && ((o.kind.joins() && fps[j].as_ref().is_some_and(|f| f.contains(end)))
                        || (o.kind == Kind::Wall
                            && (o.a.dist_mm(end) <= JOINT_MM || o.b.dist_mm(end) <= JOINT_MM)))
            });
            if !held {
                return Err(format!(
                    "{}'s {} end stands free: a curtain wall ends at a tower, the keep, a gatehouse or another wall",
                    cap(&what(s, i)),
                    compass(end.x - other.x, end.y - other.y)
                ));
            }
        }
    }
    // A gatehouse stands in a wall and faces out.
    let c = centroid(specs);
    for (i, s) in specs.iter().enumerate() {
        if s.kind != Kind::Gatehouse {
            continue;
        }
        let in_wall = specs.iter().enumerate().any(|(j, o)| {
            o.kind == Kind::Wall
                && fps[j]
                    .as_ref()
                    .zip(fps[i].as_ref())
                    .is_some_and(|(a, b)| a.overlaps(b))
        });
        if !in_wall {
            return Err(format!(
                "{} stands in no curtain wall: a gatehouse is the way through a wall",
                cap(&what(s, i))
            ));
        }
        if s.a.dist_mm(c) <= s.b.dist_mm(c) {
            return Err(format!(
                "{} faces into the castle: its gate (where it starts) must face out",
                cap(&what(s, i))
            ));
        }
    }
    if specs.iter().any(|s| s.kind == Kind::Wall)
        && !specs.iter().any(|s| s.kind == Kind::Gatehouse)
    {
        return Err("the walls have no way in: add a gatehouse".into());
    }
    Ok(())
}

fn cap(s: &str) -> String {
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

/// The starter ruin's design, about `at` (the middle of its courtyard): a
/// keep, four towers, four curtain walls, a gatehouse to the south, a hall
/// against the west wall, and battlements on the keep, the gatehouse and
/// the south wall. And how each piece stands.
pub fn starter(at: PosMm) -> (Vec<Spec>, Vec<RuinState>) {
    let p = |x: i64, y: i64| PosMm::new(at.x + x * 1000, at.y + y * 1000, 0);
    let ruin = |standing_mm: i64, roofed: bool, unsafe_: bool| RuinState {
        standing_mm,
        roofed,
        unsafe_,
    };
    let mut s = vec![
        Spec::new(Kind::Keep, p(12, 1), p(12, 15), 16_000, 20_000),
        Spec::new(Kind::Tower, p(-25, -20), p(-25, -20), 8_000, 14_000),
        Spec::new(Kind::Tower, p(25, -20), p(25, -20), 8_000, 14_000),
        Spec::new(Kind::Tower, p(25, 20), p(25, 20), 8_000, 14_000),
        Spec::new(Kind::Tower, p(-25, 20), p(-25, 20), 8_000, 14_000),
        Spec::new(Kind::Wall, p(-25, -20), p(25, -20), 2_500, 9_000),
        Spec::new(Kind::Wall, p(25, -20), p(25, 20), 2_500, 9_000),
        Spec::new(Kind::Wall, p(25, 20), p(-25, 20), 2_500, 9_000),
        Spec::new(Kind::Wall, p(-25, 20), p(-25, -20), 2_500, 9_000),
        Spec::new(Kind::Gatehouse, p(0, -26), p(0, -14), 12_000, 13_000),
        Spec::new(Kind::Hall, p(-19, -9), p(-19, 9), 8_000, 10_000),
        Spec::battlements(0, 1_800),
        Spec::battlements(9, 1_800),
        Spec::battlements(5, 1_800),
    ];
    name_pieces(&mut s);
    let r = vec![
        ruin(15_400, false, false), // keep: roofless, three-quarters standing
        ruin(14_000, false, false), // south-west tower: roofless
        ruin(1_600, false, false),  // south-east tower: footings
        ruin(10_500, false, true),  // north-east tower: loose masonry
        ruin(12_000, false, false), // north-west tower
        ruin(6_500, false, false),  // south wall
        ruin(3_200, false, true),   // east wall: breached, loose
        ruin(8_000, false, false),  // north wall
        ruin(7_000, false, false),  // west wall
        ruin(11_000, false, true),  // gatehouse: the only way in, unsafe
        ruin(900, false, false),    // hall: footings
        ruin(0, false, false),      // battlements on the keep: lost
        ruin(0, false, false),      // battlements on the gatehouse: lost
        ruin(1_100, false, false),  // battlements on the south wall: some
    ];
    (s, r)
}

/// The map's ruined castle (fictional).
pub const STARTER_NAME: &str = "Ashendell Castle";

/// The survey's estimate of one kind of work on a piece.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Estimate {
    /// Price by phase (pence).
    pub costs: [i64; 3],
    pub days: [u32; 3],
    /// Stone and lime mortar (tonnes), masons' days (real).
    pub stone_t: i64,
    pub lime_t: i64,
    pub mason_days: i64,
}

impl Estimate {
    pub fn total_p(&self) -> i64 {
        self.costs.iter().sum()
    }
    pub fn total_days(&self) -> u32 {
        self.days.iter().sum()
    }
    fn add(&mut self, o: &Estimate) {
        for k in 0..3 {
            self.costs[k] += o.costs[k];
        }
        self.stone_t += o.stone_t;
        self.lime_t += o.lime_t;
        self.mason_days += o.mason_days;
    }
    fn finish(&mut self) {
        for k in 0..3 {
            self.days[k] = phase_days(self.costs[k]);
        }
        self.mason_days = self.costs.iter().map(|c| mason_days(*c)).sum();
    }
}

fn mason_days(p: i64) -> i64 {
    (p * LABOUR_PCT / 100 + MASON_DAY_P - 1) / MASON_DAY_P
}

/// Village days a phase costing `p` takes.
pub fn phase_days(p: i64) -> u32 {
    if p <= 0 {
        return 0;
    }
    let per = CREW * REAL_DAYS;
    ((mason_days(p) + per - 1) / per).max(1) as u32
}

/// What `work` on piece `i` costs, by phase, and needs.
pub fn estimate(c: &Castle, i: usize, work: Work) -> Estimate {
    let specs = c.specs();
    let p = &c.pieces[i];
    let s = &specs[i];
    let mut e = Estimate::default();
    let standing = p.standing_mm();
    let face = |h: i64| run_mm(&specs, i) as i128 * h as i128;
    let mut new_mm3 = 0i128;
    if work >= Work::Consolidate && standing > 0 && (p.unsafe_ || !p.capped) {
        e.costs[0] =
            price(face(standing), REPOINT_P_PER_M2) + price(top_mm2(&specs, i), CAP_P_PER_M2);
    }
    if work >= Work::Repair && p.old_mm > 0 && p.repaired.is_none() {
        e.costs[1] = price(face(p.old_mm), REPAIR_P_PER_M2);
        new_mm3 += stone_mm3(&specs, i, p.old_mm) * RENEW_PM as i128 / 1000 / 10;
    }
    if work == Work::Restore {
        let missing = (s.height_mm - standing).max(0);
        let mut r = price(face(missing), REBUILD_P_PER_M2);
        if missing > 0 {
            r += price(top_mm2(&specs, i), CAP_P_PER_M2);
        }
        if s.kind.roofable() && !p.roofed {
            let roof = if s.kind == Kind::Hall {
                s.plan_mm2() * 13 / 10
            } else {
                s.plan_mm2()
            };
            r += price(roof, ROOF_P_PER_M2);
        }
        if !p.floored && s.floors() > 0 {
            r += price(s.plan_mm2() * s.floors() as i128, FLOOR_P_PER_M2);
        }
        e.costs[2] = r;
        new_mm3 += stone_mm3(&specs, i, missing);
    }
    let m3 = new_mm3 / 1_000_000_000;
    e.stone_t = (m3 * 23 / 10) as i64;
    e.lime_t = (m3 * 18 / 40) as i64;
    e.finish();
    e
}

/// A whole piece built new: its price (pence).
pub fn new_price(specs: &[Spec], i: usize) -> i64 {
    let s = &specs[i];
    let face = run_mm(specs, i) as i128 * s.height_mm as i128;
    let mut p = price(face, REBUILD_P_PER_M2) + price(top_mm2(specs, i), CAP_P_PER_M2);
    if s.kind.roofable() {
        let roof = if s.kind == Kind::Hall {
            s.plan_mm2() * 13 / 10
        } else {
            s.plan_mm2()
        };
        p += price(roof, ROOF_P_PER_M2);
    }
    p + price(s.plan_mm2() * s.floors() as i128, FLOOR_P_PER_M2)
}

/// A restoration plan's preview: what it does, costs and takes, phase by
/// phase, and why it cannot go ahead, if it cannot.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RestorePreview {
    pub lines: Vec<String>,
    pub refusal: Option<String>,
    pub costs: [i64; 3],
    pub days: [u32; 3],
    /// Original fabric of what stands, before and after (per mille).
    pub original_before_pm: i64,
    pub original_after_pm: i64,
}

impl RestorePreview {
    pub fn total_p(&self) -> i64 {
        self.costs.iter().sum()
    }
}

/// A new piece, whole.
fn whole(spec: Spec) -> Piece {
    Piece {
        old_mm: 0,
        new_mm: spec.height_mm,
        roofed: spec.kind.roofable(),
        floored: true,
        capped: true,
        spec,
        ..Default::default()
    }
}

impl World {
    pub(crate) fn castle_payer(&self, c: &Castle) -> Account {
        let specs = c.specs();
        self.council_at(centroid(&specs))
    }

    /// Why nothing could be built where these pieces stand, if it could
    /// not (buildings, ways, water, fields, defences, the railway, plots,
    /// other castles). Checks only pieces from `from` on.
    fn castle_site(&self, specs: &[Spec], from: usize, skip: Option<u32>) -> Result<(), String> {
        for (i, s) in specs.iter().enumerate().skip(from) {
            let Some(fp) = s.footprint() else {
                continue;
            };
            let n = cap(&what(s, i));
            if let Some(why) = self.prop_under(&fp).or_else(|| self.annexe_under(&fp)) {
                return Err(format!("{n} {why}"));
            }
            if let Some(o) = self.graph.footprints.iter().find(|f| f.overlaps(&fp)) {
                return Err(format!(
                    "{n} would stand on {}",
                    self.buildings[o.building.index()].name
                ));
            }
            for e in &self.graph.edges {
                if e.removed {
                    continue;
                }
                let (p, q) = (self.graph.node(e.a).pos, self.graph.node(e.b).pos);
                if !bbox_overlaps(p, q, &fp) {
                    continue;
                }
                if piece_in_way(specs, p, q, e.kind == EdgeKind::Footpath) == Some(i) {
                    return Err(format!("{n} would sit on {}", e.label));
                }
            }
            if let Some(b) = self.brook_under(&fp) {
                return Err(format!("{n} would stand in {b}"));
            }
            if let Some(f) = self.field_under(&fp) {
                return Err(format!("{n} would stand in {f}"));
            }
            if let Some(d) = self.defence_under(&fp) {
                return Err(format!("{n} would stand on {d}"));
            }
            if let Some(why) = self.rail_under(&fp) {
                return Err(format!("{n} {why}"));
            }
            if let Some(why) = self.plot_under(&fp, None) {
                return Err(format!("{n} cannot stand there: {why}"));
            }
            for c in &self.castles.list {
                if Some(c.id) == skip {
                    continue;
                }
                for o in &c.pieces {
                    if o.spec.footprint().is_some_and(|f| f.overlaps(&fp)) {
                        return Err(format!("{n} would stand on {} of {}", o.spec.name, c.name));
                    }
                }
            }
        }
        Ok(())
    }

    /// Can the way in be reached from a street or footpath? The way that
    /// reaches it, if so.
    pub(crate) fn castle_reach(&self, specs: &[Spec]) -> Option<String> {
        let i = entrance(specs)?;
        let door = door_of(&specs[i]);
        let fps: Vec<Footprint> = specs.iter().filter_map(|s| s.footprint()).collect();
        let filter: fn(EdgeKind) -> bool = |k| matches!(k, EdgeKind::Street | EdgeKind::Footpath);
        crate::construction::nearest_on_edges(&self.graph, door, REACH_MM, filter, &[])
            .filter(|(_, q)| {
                !fps.iter()
                    .any(|f| bbox_overlaps(door, *q, f) && f.blocks_segment(door, *q))
                    || specs[i].kind == Kind::Gatehouse
            })
            .map(|(e, _)| self.graph.edge(e).label.clone())
    }

    /// A design named and checked, with the site, for building.
    fn castle_design(&self, d: &Design) -> Result<Vec<Spec>, String> {
        if d.name.trim().is_empty() || d.name.chars().count() > 40 {
            return Err("a castle's name is 1 to 40 letters".into());
        }
        let mut specs = d.pieces.clone();
        name_pieces(&mut specs);
        check_design(&specs)?;
        self.castle_site(&specs, 0, None)?;
        if self.castle_reach(&specs).is_none() {
            let i = entrance(&specs).unwrap_or(0);
            return Err(format!(
                "nobody could get in: {} needs a street or footpath within {} m",
                specs[i].name,
                REACH_MM / 1000
            ));
        }
        Ok(specs)
    }

    /// The price of a new castle or piece, for public works.
    pub(crate) fn castle_quote(&self, c: &Command) -> Option<Quote> {
        let (what, p, at) = match c {
            Command::BuildCastle { design } => {
                let specs = self.castle_design(design).ok()?;
                let p = (0..specs.len()).map(|i| new_price(&specs, i)).sum();
                (
                    format!("{}, a castle of {} pieces", design.name.trim(), specs.len()),
                    p,
                    centroid(&specs),
                )
            }
            Command::AddCastlePiece { castle, piece } => {
                let specs = self.castle_added(*castle, piece).ok()?;
                let k = &self.castles.list[*castle as usize];
                let i = specs.len() - 1;
                (
                    format!("{} at {}", specs[i].name, k.name),
                    new_price(&specs, i),
                    centroid(&specs),
                )
            }
            _ => return None,
        };
        Some(Quote {
            what,
            p,
            lights: None,
            crossings: vec![],
            payer: self.council_at(at),
            grant: None,
        })
    }

    pub(crate) fn cmd_build_castle(&mut self, d: &Design) -> Result<String, String> {
        let specs = self.castle_design(d)?;
        let id = self.castles.list.len() as u32;
        let when = self.date_label(day_of(self.tick));
        let mut c = Castle {
            id,
            name: d.name.trim().to_string(),
            founded: self.year_label(self.tick),
            new_build: true,
            pieces: specs.into_iter().map(whole).collect(),
            ..Default::default()
        };
        c.note(
            when,
            self.tick,
            "built new, in a medieval style (the style is a look, not a claim to age)".into(),
        );
        let n = c.pieces.len();
        let name = c.name.clone();
        self.castles.list.push(c);
        Ok(format!(
            "built {name}: {n} piece{}",
            if n == 1 { "" } else { "s" }
        ))
    }

    /// The castle's pieces with `piece` added, named and checked.
    fn castle_added(&self, castle: u32, piece: &Spec) -> Result<Vec<Spec>, String> {
        let c = self
            .castles
            .list
            .get(castle as usize)
            .ok_or_else(|| format!("there is no castle {castle}"))?;
        if c.works.is_some() {
            return Err(format!("{} has works under way", c.name));
        }
        let mut specs = c.specs();
        specs.push(piece.clone());
        name_pieces(&mut specs);
        check_design(&specs)?;
        // Visitors come in by the door it opened with.
        if self.opening_of(castle).is_some() && entrance(&specs) != entrance(&c.specs()) {
            return Err(format!(
                "it would move the way in of {}, which is open to visitors",
                c.name
            ));
        }
        let i = specs.len() - 1;
        if let Some(p) = piece.on {
            let under = &c.pieces[p as usize];
            if !under.full() {
                return Err(format!(
                    "battlements need {} under them at full height: it stands {} of {}",
                    under.spec.name,
                    m(under.standing_mm()),
                    m(under.spec.height_mm)
                ));
            }
        }
        self.castle_site(&specs, i, Some(castle))?;
        Ok(specs)
    }

    pub(crate) fn cmd_add_castle_piece(
        &mut self,
        castle: u32,
        piece: &Spec,
    ) -> Result<String, String> {
        let specs = self.castle_added(castle, piece)?;
        let s = specs[specs.len() - 1].clone();
        let when = self.date_label(day_of(self.tick));
        let t = self.tick;
        let c = &mut self.castles.list[castle as usize];
        c.pieces.push(whole(s.clone()));
        c.note(when, t, format!("{} added (new work)", s.name));
        Ok(format!("added {} to {}", s.name, c.name))
    }

    pub(crate) fn cmd_found_ruin(&mut self, at: PosMm) -> Result<String, String> {
        if !self.castles.list.is_empty() {
            return Err("the map already has its castle".into());
        }
        let (specs, ruin) = starter(at);
        self.castle_site(&specs, 0, None)?;
        let pieces = specs
            .into_iter()
            .zip(ruin)
            .map(|(spec, r)| Piece {
                old_mm: r.standing_mm,
                roofed: r.roofed,
                floored: r.roofed,
                unsafe_: r.unsafe_,
                spec,
                ..Default::default()
            })
            .collect();
        let mut c = Castle {
            id: 0,
            name: STARTER_NAME.into(),
            founded: "about 1280".into(),
            new_build: false,
            pieces,
            ..Default::default()
        };
        c.note(
            "about 1280".into(),
            0,
            "built of local stone: a keep, four towers, curtain walls, a gatehouse and a hall"
                .into(),
        );
        c.note(
            "1646".into(),
            0,
            "slighted after a siege: walls pulled down, the roofs stripped and the floors taken out".into(),
        );
        let pm = c.standing_pm();
        let when = self.date_label(day_of(self.tick));
        c.note(
            when,
            self.tick,
            format!(
                "surveyed when the records began: a ruin, {}% of it still standing, all of it original fabric",
                pm / 10
            ),
        );
        self.castles.list.push(c);
        Ok(format!(
            "{STARTER_NAME} stands in ruins at ({:.0}, {:.0})",
            at.x as f64 / 1000.0,
            at.y as f64 / 1000.0
        ))
    }

    /// The survey of a castle (SYS-14's first step).
    pub fn castle_survey(&self, castle: u32) -> Vec<String> {
        let Some(c) = self.castles.list.get(castle as usize) else {
            return vec!["That castle is not there.".into()];
        };
        let mut v = vec![
            format!(
                "{}: built {}; {}% of the design stands; {}% of what stands is original fabric",
                c.name,
                c.founded,
                c.standing_pm() / 10,
                c.original_pm() / 10
            ),
            "Each piece, and what it would take (each figure includes the work before it):".into(),
        ];
        for (i, p) in c.pieces.iter().enumerate() {
            let mut l = format!(
                "{}: {}, {} of {} standing",
                cap(&p.spec.name),
                p.state().label(),
                m(p.standing_mm()),
                m(p.spec.height_mm)
            );
            if p.new_mm > 0 {
                l.push_str(&format!(" ({} new)", m(p.new_mm)));
            }
            if p.unsafe_ {
                l.push_str("; unsafe: loose masonry, fenced off");
            } else if p.restored.is_none() && p.repaired.is_some() {
                l.push_str("; repaired");
            } else if p.restored.is_none() && p.capped {
                l.push_str("; made safe");
            }
            let mut ways = Vec::new();
            for wk in [Work::Consolidate, Work::Repair, Work::Restore] {
                let e = estimate(c, i, wk);
                if e.total_p() > 0 {
                    ways.push(format!(
                        "{} {} ({})",
                        match wk {
                            Work::Consolidate => "make safe",
                            Work::Repair => "repair",
                            _ => "restore",
                        },
                        self.pounds_of_day(e.total_p()),
                        days(e.total_days())
                    ));
                }
            }
            if !ways.is_empty() {
                l.push_str(&format!(": {}", ways.join(", ")));
            }
            v.push(l);
        }
        // Access and the uses it could take.
        let specs = c.specs();
        match (c.entrance(), self.castle_reach(&specs)) {
            (Some(i), Some(way)) => v.push(format!(
                "Way in: {}, reached from {way}{}",
                c.pieces[i].spec.name,
                if c.pieces[i].unsafe_ {
                    " (but unsafe: nobody can be let in until it is made safe)"
                } else {
                    ""
                }
            )),
            (Some(i), None) => v.push(format!(
                "Way in: {}, but no street or footpath comes within {} m of it",
                c.pieces[i].spec.name,
                REACH_MM / 1000
            )),
            _ => v.push("No way in".into()),
        }
        let roofed: Vec<&str> = c
            .pieces
            .iter()
            .filter(|p| p.roofed && p.full())
            .map(|p| p.spec.name.as_str())
            .collect();
        v.push(if roofed.is_empty() {
            "Uses: an open ruin to walk round once made safe; a museum or a venue needs a roofed piece (the keep, the gatehouse or the hall restored)".into()
        } else {
            format!(
                "Uses: a museum, a heritage attraction or a community venue in {}",
                roofed.join(", ")
            )
        });
        if let Some(w) = &c.works {
            v.push(self.works_line(c, w));
        }
        v
    }

    fn works_line(&self, c: &Castle, w: &Works) -> String {
        let ph = PHASES[w.phase as usize];
        if !w.waiting.is_empty() {
            format!("Works: {ph}, waiting: {}", w.waiting)
        } else {
            format!(
                "Works: {ph}, {} left; {} spent so far",
                days(w.days_left),
                self.pounds_of_day(c.spent_p)
            )
        }
    }

    /// The castle's record: its history, newest last.
    pub fn castle_history(&self, castle: u32) -> Vec<String> {
        self.castles
            .list
            .get(castle as usize)
            .map(|c| {
                c.history
                    .iter()
                    .map(|n| format!("{}: {}", n.when, n.text))
                    .collect()
            })
            .unwrap_or_default()
    }

    /// The jobs a plan does, each piece once.
    fn plan_check(&self, plan: &Plan) -> Result<(&Castle, Estimate, Vec<String>), String> {
        let c = self
            .castles
            .list
            .get(plan.castle as usize)
            .ok_or_else(|| format!("there is no castle {}", plan.castle))?;
        if let Some(w) = &c.works {
            return Err(format!(
                "{} already has works under way ({})",
                c.name, PHASES[w.phase as usize]
            ));
        }
        let mut seen = vec![false; c.pieces.len()];
        let mut total = Estimate::default();
        let mut warn = Vec::new();
        for j in &plan.jobs {
            let i = j.piece as usize;
            let p = c
                .pieces
                .get(i)
                .ok_or_else(|| format!("{} has no piece {}", c.name, i + 1))?;
            if std::mem::replace(&mut seen[i], true) {
                return Err(format!("{} is in the plan twice", p.spec.name));
            }
            if j.work == Work::Leave {
                continue;
            }
            let e = estimate(c, i, j.work);
            if e.total_p() == 0 {
                return Err(if p.standing_mm() == 0 && j.work != Work::Restore {
                    format!("nothing of {} stands to work on", p.spec.name)
                } else {
                    match j.work {
                        Work::Consolidate => format!("{} is already made safe", p.spec.name),
                        Work::Repair => format!("{} is already repaired", p.spec.name),
                        _ => format!("{} is already whole", p.spec.name),
                    }
                });
            }
            if j.work == Work::Restore && p.spec.kind == Kind::Battlements {
                let under = p.spec.on.unwrap_or(0) as usize;
                let u = &c.pieces[under];
                let restored = plan
                    .jobs
                    .iter()
                    .any(|o| o.piece as usize == under && o.work == Work::Restore);
                if !u.full() && !restored {
                    return Err(format!(
                        "{} need {} under them at full height: restore {} too",
                        cap(&p.spec.name),
                        u.spec.name,
                        u.spec.name
                    ));
                }
            }
            if j.work == Work::Restore && matches!(p.state(), State::Footings | State::Lost) {
                let new = (p.spec.height_mm - p.standing_mm()) * 100 / p.spec.height_mm.max(1);
                let (are, its) = if p.spec.kind == Kind::Battlements {
                    ("are", "their")
                } else {
                    ("is", "its")
                };
                warn.push(format!(
                    "{} {are} mostly new work: {new}% of {its} height will be new stone, and the record will say so",
                    cap(&p.spec.name)
                ));
            }
            total.add(&e);
        }
        if plan.instant && self.works.mode != WorksMode::Creative {
            return Err("only in Creative can the works be done at once".into());
        }
        total.finish();
        // Building works speed (Section 93): the same price, fewer days.
        for k in 0..3 {
            if total.costs[k] > 0 {
                total.days[k] = self.phase_days(total.days[k]);
            }
        }
        if total.total_p() == 0 {
            return Err("the plan does nothing: choose work for at least one piece".into());
        }
        if self.works.mode == WorksMode::Management {
            let payer = self.castle_payer(c);
            let has = self.balance(payer);
            if total.total_p() > has {
                let who = self.council_label(payer);
                return Err(format!(
                    "{who} cannot afford it: the plan costs {} and {who} has {}",
                    self.pounds_of_day(total.total_p()),
                    self.pounds_of_day(has)
                ));
            }
        }
        // Left unsafe, or no way in.
        for (i, p) in c.pieces.iter().enumerate() {
            let worked = plan
                .jobs
                .iter()
                .any(|j| j.piece as usize == i && j.work != Work::Leave);
            if p.unsafe_ && !worked {
                warn.push(if Some(i) == c.entrance() {
                    format!(
                        "{} is the only way in and stays unsafe: nobody can be let in until it is made safe",
                        cap(&p.spec.name)
                    )
                } else {
                    format!("{} stays unsafe and fenced off", cap(&p.spec.name))
                });
            }
        }
        if self.castle_reach(&c.specs()).is_none() {
            warn.push(format!(
                "no street or footpath comes within {} m of the way in yet",
                REACH_MM / 1000
            ));
        }
        Ok((c, total, warn))
    }

    /// The castle as it would be after the plan.
    fn castle_after(&self, c: &Castle, jobs: &[Job], phases: usize, t: Tick) -> Castle {
        let mut a = c.clone();
        for ph in 0..phases {
            apply_phase(&mut a, jobs, ph, t);
        }
        a
    }

    /// The preview of a restoration plan: changes nothing.
    pub fn restoration_preview(&self, plan: &Plan) -> RestorePreview {
        let mut pv = RestorePreview::default();
        let (c, total, warn) = match self.plan_check(plan) {
            Ok(x) => x,
            Err(why) => {
                pv.refusal = Some(why);
                if let Some(c) = self.castles.list.get(plan.castle as usize) {
                    pv.lines.push(format!("Restoring {}", c.name));
                }
                return pv;
            }
        };
        pv.costs = total.costs;
        pv.days = total.days;
        pv.lines.push(format!(
            "Restoring {} (built {}): {} in all, {}{}",
            c.name,
            c.founded,
            self.pounds_of_day(total.total_p()),
            days(total.total_days()),
            if plan.instant || self.speeds.speed == crate::build_speed::BuildSpeed::Instant {
                ", done at once"
            } else {
                ""
            }
        ));
        for (k, ph) in PHASES.iter().enumerate() {
            if total.costs[k] == 0 {
                continue;
            }
            let names: Vec<String> = plan
                .jobs
                .iter()
                .filter(|j| estimate(c, j.piece as usize, j.work).costs[k] > 0)
                .map(|j| c.pieces[j.piece as usize].spec.name.clone())
                .collect();
            pv.lines.push(format!(
                "{}: {}, {}: {}",
                cap(ph),
                self.pounds_of_day(total.costs[k]),
                days(total.days[k]),
                names.join(", ")
            ));
        }
        pv.lines.push(format!(
            "Needs about {} t of stone, {} t of lime mortar and {} masons' days (a crew of {CREW})",
            total.stone_t, total.lime_t, total.mason_days
        ));
        let who = self.council_label(self.castle_payer(c));
        pv.lines.push(match self.works.mode {
            WorksMode::Creative => "Paid by the Creative subsidy, each phase as it begins".into(),
            WorksMode::Management => format!("Paid by {who}, each phase as it begins"),
            WorksMode::Off => "Public works are off: the works cost nothing".into(),
        });
        let after = self.castle_after(c, &plan.jobs, 3, self.tick);
        pv.original_before_pm = c.original_pm();
        pv.original_after_pm = after.original_pm();
        pv.lines.push(format!(
            "Afterwards {}% of the design stands (now {}%), and {}% of what stands is original fabric (now {}%); new work is in new stone and is shown as new",
            after.standing_pm() / 10,
            c.standing_pm() / 10,
            pv.original_after_pm / 10,
            pv.original_before_pm / 10
        ));
        let roofed: Vec<&str> = after
            .pieces
            .iter()
            .filter(|p| p.roofed && p.full())
            .map(|p| p.spec.name.as_str())
            .collect();
        if !roofed.is_empty() {
            pv.lines
                .push(format!("Roofed again: {}", roofed.join(", ")));
        }
        pv.lines.push(format!(
            "Its record keeps: built {}; the works and their dates are added",
            c.founded
        ));
        pv.lines.push(format!(
            "Upkeep once it reopens: about {} a villager year",
            self.pounds_of_day(upkeep_p(&after))
        ));
        for w in warn {
            pv.lines.push(format!("Note: {w}"));
        }
        pv
    }

    pub(crate) fn cmd_restore_castle(&mut self, plan: &Plan) -> Result<String, String> {
        let (_, total, _) = self.plan_check(plan)?;
        let ci = plan.castle as usize;
        let mut jobs: Vec<Job> = plan
            .jobs
            .iter()
            .filter(|j| j.work != Work::Leave)
            .copied()
            .collect();
        jobs.sort_by_key(|j| j.piece);
        let name = self.castles.list[ci].name.clone();
        let when = self.date_label(day_of(self.tick));
        // Done at once: the Creative order, or building works set to
        // instant (paid in full; Management has already checked the purse).
        let at_once = !plan.instant && self.speeds.speed == crate::build_speed::BuildSpeed::Instant;
        if plan.instant || at_once {
            let how = if plan.instant {
                "all at once, Creative"
            } else {
                "all at once, building works instant"
            };
            for (k, &cost) in total.costs.iter().enumerate() {
                if cost > 0 {
                    self.castle_pay(ci, k, cost)?;
                }
            }
            let t = self.tick;
            let c = &mut self.castles.list[ci];
            for (k, &cost) in total.costs.iter().enumerate() {
                if cost > 0 {
                    let text = phase_note(c, &jobs, k);
                    apply_phase(c, &jobs, k, t);
                    c.note(when.clone(), t, format!("{text} ({how})"));
                }
            }
            return Ok(format!(
                "{name}: the works are done at once, {}",
                self.pounds_of_day(total.total_p())
            ));
        }
        let first = (0..3).find(|k| total.costs[*k] > 0).unwrap_or(0);
        let w = Works {
            jobs,
            phase: first as u32,
            days_left: total.days[first],
            paid: false,
            costs: total.costs.to_vec(),
            days: total.days.to_vec(),
            began: self.tick,
            waiting: String::new(),
        };
        let t = self.tick;
        let c = &mut self.castles.list[ci];
        c.works = Some(w);
        c.note(
            when,
            t,
            format!(
                "works began: {} in all, {}",
                crate::works::pounds(total.total_p()),
                days(total.total_days())
            ),
        );
        let paid = self.castle_try_pay(ci);
        self.castle_tick();
        let phases: Vec<String> = (0..3)
            .filter(|k| total.costs[*k] > 0)
            .map(|k| format!("{} ({})", PHASES[k], days(total.days[k])))
            .collect();
        Ok(format!(
            "began works on {name}: {}; {} in all{paid}",
            phases.join(", "),
            self.pounds_of_day(total.total_p())
        ))
    }

    /// Pays phase `k` of castle `ci`'s works, `p`.
    fn castle_pay(&mut self, ci: usize, k: usize, p: i64) -> Result<String, String> {
        if self.works.mode == WorksMode::Off || p == 0 {
            return Ok(String::new());
        }
        let payer = self.castle_payer(&self.castles.list[ci]);
        if self.works.mode == WorksMode::Management && self.balance(payer) < p {
            let who = self.council_label(payer);
            return Err(format!(
                "{who} has {} of the {} the {} need",
                self.pounds_of_day(self.balance(payer)),
                self.pounds_of_day(p),
                PHASES[k]
            ));
        }
        let name = self.castles.list[ci].name.clone();
        let note = self.works_pay(Quote {
            what: format!("{name}: {}", PHASES[k]),
            p,
            lights: None,
            crossings: vec![],
            payer,
            grant: None,
        });
        self.castles.list[ci].spent_p += p;
        Ok(note)
    }

    /// Pays the phase under way if it is not paid; notes why it waits if
    /// it cannot be. The payment's note.
    fn castle_try_pay(&mut self, ci: usize) -> String {
        let Some(w) = self.castles.list[ci].works.clone() else {
            return String::new();
        };
        if w.paid {
            return String::new();
        }
        let k = w.phase as usize;
        match self.castle_pay(ci, k, w.costs[k]) {
            Ok(note) => {
                let ww = self.castles.list[ci].works.as_mut().expect("works");
                ww.paid = true;
                ww.waiting.clear();
                note
            }
            Err(why) => {
                let when = self.date_label(day_of(self.tick));
                let t = self.tick;
                let c = &mut self.castles.list[ci];
                let ww = c.works.as_mut().expect("works");
                if ww.waiting != why {
                    ww.waiting = why.clone();
                    c.note(when, t, format!("the {} wait: {why}", PHASES[k]));
                }
                String::new()
            }
        }
    }

    fn castle_tick(&mut self) {
        if self.castles.ticking || !self.castles.list.iter().any(|c| c.works.is_some()) {
            return;
        }
        self.castles.ticking = true;
        let day = day_of(self.tick);
        let (day, t) = if at(day, WORK_HOUR, 0) <= self.tick {
            (day + 1, at(day + 1, WORK_HOUR, 0))
        } else {
            (day, at(day, WORK_HOUR, 0))
        };
        self.schedule(t, Event::CastleDay { day });
    }

    /// 16:00: the masons' day on each castle's works.
    pub(crate) fn on_castle_day(&mut self, day: u64) {
        if !self.castles.list.iter().any(|c| c.works.is_some()) {
            self.castles.ticking = false;
            return;
        }
        self.schedule(at(day + 1, WORK_HOUR, 0), Event::CastleDay { day: day + 1 });
        for ci in 0..self.castles.list.len() {
            let Some(w) = self.castles.list[ci].works.clone() else {
                continue;
            };
            if !w.paid {
                self.castle_try_pay(ci);
                continue;
            }
            let ww = self.castles.list[ci].works.as_mut().expect("works");
            ww.days_left = ww.days_left.saturating_sub(1);
            if ww.days_left > 0 {
                continue;
            }
            // The phase is done.
            let k = w.phase as usize;
            let when = self.date_label(day_of(self.tick));
            let t = self.tick;
            let c = &mut self.castles.list[ci];
            let text = phase_note(c, &w.jobs, k);
            apply_phase(c, &w.jobs, k, t);
            c.note(when.clone(), t, text);
            match (k + 1..3).find(|n| w.costs[*n] > 0) {
                Some(n) => {
                    let ww = c.works.as_mut().expect("works");
                    ww.phase = n as u32;
                    ww.days_left = w.days[n];
                    ww.paid = false;
                    self.castle_try_pay(ci);
                }
                None => {
                    let restored = w.jobs.iter().any(|j| j.work == Work::Restore);
                    let pm = c.original_pm();
                    c.works = None;
                    c.note(
                        when,
                        t,
                        format!(
                            "works finished: {}; {}% of what stands is original fabric",
                            if restored {
                                "restored"
                            } else {
                                "conserved as a ruin"
                            },
                            pm / 10
                        ),
                    );
                }
            }
        }
    }

    /// Why a building here cannot stand, if it is on a castle.
    pub(crate) fn castle_under(&self, fp: &Footprint) -> Option<String> {
        self.castles.list.iter().find_map(|c| {
            c.pieces.iter().find_map(|p| {
                p.spec
                    .footprint()
                    .filter(|f| f.overlaps(fp))
                    .map(|_| format!("would stand on {} of {}", p.spec.name, c.name))
            })
        })
    }

    /// Every castle piece's footprint, with what to call it ("the keep of
    /// Ashendell Castle").
    pub(crate) fn castle_footprints(&self) -> Vec<(String, Footprint)> {
        let mut v = Vec::new();
        for c in &self.castles.list {
            for p in &c.pieces {
                if let Some(f) = p.spec.footprint() {
                    v.push((format!("{} of {}", p.spec.name, c.name), f));
                }
            }
        }
        v
    }

    /// Why a way from p to q cannot run here, if it crosses a castle's
    /// piece (a footpath may pass through a gatehouse).
    pub(crate) fn castle_in_way(&self, p: PosMm, q: PosMm, kind: EdgeKind) -> Option<String> {
        self.castles.list.iter().find_map(|c| {
            piece_in_way(&c.specs(), p, q, kind == EdgeKind::Footpath)
                .map(|i| format!("would run through {} of {}", c.pieces[i].spec.name, c.name))
        })
    }

    pub fn castle_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        for (i, c) in self.castles.list.iter().enumerate() {
            if c.id as usize != i {
                v.push(format!("castle {i} is listed as {}", c.id));
            }
            for p in &c.pieces {
                if p.old_mm < 0 || p.new_mm < 0 || p.standing_mm() > p.spec.height_mm {
                    v.push(format!(
                        "{}: {} stands {} of {}",
                        c.name,
                        p.spec.name,
                        p.standing_mm(),
                        p.spec.height_mm
                    ));
                }
                if !(0..=1000).contains(&p.renewed_pm) {
                    v.push(format!(
                        "{}: {} renewed {}‰",
                        c.name, p.spec.name, p.renewed_pm
                    ));
                }
                if p.roofed && !p.spec.kind.roofable() {
                    v.push(format!(
                        "{}: {} has a roof it cannot take",
                        c.name, p.spec.name
                    ));
                }
            }
            if let Some(w) = &c.works {
                if w.phase as usize >= PHASES.len()
                    || w.costs.get(w.phase as usize).is_none_or(|p| *p == 0)
                {
                    v.push(format!("{}: its works are at an empty phase", c.name));
                }
                if !self.castles.ticking {
                    v.push(format!(
                        "{}: works under way but the masons' day is not kept",
                        c.name
                    ));
                }
            }
        }
        v
    }
}

/// What phase `k` of the jobs does to the castle.
fn apply_phase(c: &mut Castle, jobs: &[Job], k: usize, t: Tick) {
    for j in jobs {
        let i = j.piece as usize;
        let p = &mut c.pieces[i];
        match k {
            0 if j.work >= Work::Consolidate && p.standing_mm() > 0 => {
                p.unsafe_ = false;
                p.capped = true;
            }
            1 if j.work >= Work::Repair && p.old_mm > 0 && p.repaired.is_none() => {
                p.renewed_pm = (p.renewed_pm + RENEW_PM).min(1000);
                p.repaired = Some(t);
            }
            2 if j.work == Work::Restore => {
                p.new_mm = p.spec.height_mm - p.old_mm;
                p.roofed = p.spec.kind.roofable();
                p.floored = true;
                p.unsafe_ = false;
                p.capped = true;
                p.restored = Some(t);
            }
            _ => {}
        }
    }
}

/// What phase `k` of the jobs will do, said before it is done: "repaired:
/// the keep, the north curtain wall".
fn phase_note(c: &Castle, jobs: &[Job], k: usize) -> String {
    let names: Vec<&str> = jobs
        .iter()
        .filter(|j| estimate(c, j.piece as usize, j.work).costs[k] > 0)
        .map(|j| c.pieces[j.piece as usize].spec.name.as_str())
        .collect();
    let verb = ["made safe", "repaired", "restored"][k];
    format!("{verb}: {}", names.join(", "))
}

/// A castle's upkeep a villager year (pence).
pub fn upkeep_p(c: &Castle) -> i64 {
    let specs = c.specs();
    let face: i128 = c
        .pieces
        .iter()
        .enumerate()
        .map(|(i, p)| run_mm(&specs, i) as i128 * p.standing_mm() as i128)
        .sum();
    price(face, REPAIR_P_PER_M2) * UPKEEP_PM / 1000 / REAL_DAYS
}
