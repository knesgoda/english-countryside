//! Occupied redevelopment (T-23; SYS-03, 04, 09, 14, 17, 21, 22; Section
//! 54).
//!
//! **Parcels.** `SplitPlot` divides a zoned plot in two along a line
//! square to its front (in proportion along its back, so the line follows
//! the plot's own fan on a curve). A plot with its house is divided only
//! where the line misses the house: the house keeps its number and the
//! new plot takes the next letter ("5A"). `JoinPlots` puts two plots that
//! share a side back together as one; both may not be built on. The house,
//! its people, its history and every id stay as they were: only the land
//! changes, and the change is written in the parcel's history and the
//! house's.
//!
//! **Projects.** `StartProject` begins building works on a house of one
//! home with one door, while people live in it:
//! - a **two-storey rear extension**, 2 to 6 m deep, along the house's own
//!   side lines (party walls stay on their lines), leaving at least 5 m of
//!   garden on a plot. The household stays; it adds a bedroom.
//! - a **shop below, rooms above**: the ground floor becomes a shop with
//!   its own staff, stock and books, and the household lives upstairs. With
//!   `door_first` the builders first put in a door and stair of the
//!   household's own (the household stays in throughout); the fit-out then
//!   closes only the ground floor. Without it, the fit-out closes the only
//!   way upstairs, so it needs an explicit rehousing plan (`rehouse`): the
//!   council's tenants move to an empty council home nearby, held for them
//!   from the start, and come back to the rooms above when it is done.
//!
//! The preview (`project_preview`) shows, phase by phase, what stays in
//! service and what closes (rooms, doors, water and power), the temporary
//! access or move, the cost and who pays, before anything is committed.
//!
//! **Over time.** Each phase orders its materials (40% of its price) and
//! waits a day for them; then it waits for the council's one builders'
//! crew, which works one project at a time; then it takes its days, paying
//! the labour at 16:00 each day. The whole price is reserved at the start;
//! spent, materials used and what is left are recorded. A project can be
//! paused (its closures stay, the crew goes), resumed, or cancelled:
//! finished phases stay built, the phase under way is made good (the
//! ground floor back in use, a rehoused household home again), money spent
//! stays spent, unused materials are written off, and the rest of the
//! reservation is released. All of it is in the save, so a project
//! reopened halfway goes on exactly as it would have.
//!
//! **Authority** (a design call for PRD O-05). In Management a council
//! may work only on its own council homes (with tenure off every home is
//! the council's); a home someone owns, or a landlord lets, is refused
//! with the reason: only its owner could build there. Creative overrides
//! that (and pays by subsidy), but only the council can move its own
//! tenants out. A council's delegate may start, pause, resume or cancel
//! a project only if it holds the building-works power, and start one
//! only within its limits; otherwise it is refused with the reason and
//! nothing changes.
//!
//! **Figures** (sources in `docs/sections/t23_redevelopment.md`): a
//! two-storey extension £2,400 a square metre of floor (Checkatrade, 2026:
//! £1,800 to £3,000), 3 to 6 months (8 village days at 13 real days to
//! one); a shop fit-out £970 a square metre (£90 a square foot, a medium
//! specification), about 8 weeks (4 days); a door and stair of their own
//! £12,000 and 3 weeks (2 days), a design call.

use crate::construction::{
    join_at, nearest_on_edges, DOOR_REACH_MM, STAIR_MM_PER_STOREY, STOREY_MM,
};
use crate::geo::{EdgeKind, Footprint};
use crate::model::*;
use crate::works::WorksMode;
use crate::world::{Event, World};
use crate::zoning::{convex, cross, lerp, spec, step, unit, MIN_SIDE_MM};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of, TICKS_PER_DAY};
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, PosMm, Tick};
use ec_sim_economy::finance::BusinessKind;

/// A rear extension's depth: from, to, in steps of (mm).
pub const EXTEND_MIN_MM: i64 = 2_000;
pub const EXTEND_MAX_MM: i64 = 6_000;
pub const EXTEND_STEP_MM: i64 = 500;
/// Garden kept behind an extension on a plot.
pub const GARDEN_MIN_MM: i64 = 5_000;
/// A two-storey extension, a square metre of floor (pence).
pub const EXTEND_P_PER_M2: i64 = 240_000;
/// A shop fit-out, a square metre (pence).
pub const FITOUT_P_PER_M2: i64 = 97_000;
/// A door and stair of their own (pence).
pub const DOOR_P: i64 = 1_200_000;
pub const EXTEND_DAYS: u32 = 8;
pub const DOOR_DAYS: u32 = 2;
pub const FITOUT_DAYS: u32 = 4;
/// Materials, of a phase's price, paid when they are ordered.
pub const MATERIALS_PCT: i64 = 40;
/// Days materials take to come.
pub const LEAD_DAYS: u64 = 1;
/// The hour the builders' day is reckoned.
pub const WORK_HOUR: u64 = 16;
/// A divided plot's parts: at least this much front each, and a house at
/// least this wide.
pub const PART_MIN_MM: i64 = 4_000;
pub const HOUSE_MIN_MM: i64 = 3_000;
/// Where a converted shop's staff and opening stock come from.
pub const SHOP_DEF: &str = "ec.shop_with_flat";

/// "building works", the delegate power (Section 49's list).
pub use crate::delegation::REDEVELOP;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum WorkKind {
    /// A two-storey rear extension.
    #[default]
    Extend,
    /// The ground floor made a shop, the household upstairs.
    ShopBelow,
}
persist_unit_enum!(WorkKind {
    Extend = 0,
    ShopBelow = 1
});

impl WorkKind {
    pub fn label(self) -> &'static str {
        match self {
            WorkKind::Extend => "a two-storey rear extension",
            WorkKind::ShopBelow => "a shop below, rooms above",
        }
    }
}

/// What a phase does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Step {
    #[default]
    Extend,
    /// A door and stair of the household's own.
    Door,
    /// The shop fitted out below, the household upstairs.
    FitOut,
    /// Door, stair and shop at once, the house closed.
    Whole,
}
persist_unit_enum!(Step {
    Extend = 0,
    Door = 1,
    FitOut = 2,
    Whole = 3
});

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ProjState {
    #[default]
    Running,
    Paused,
    Done,
    Cancelled,
}
persist_unit_enum!(ProjState {
    Running = 0,
    Paused = 1,
    Done = 2,
    Cancelled = 3
});

/// What the player asks for (the `StartProject` command).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ask {
    pub building: BuildingId,
    pub work: WorkKind,
    /// An extension's depth (mm); 0 for a conversion.
    pub size_mm: i64,
    /// A conversion: build the household's own door and stair first.
    pub door_first: bool,
    /// Move the household out while their only way upstairs is closed.
    pub rehouse: bool,
    /// The council's delegate decides, within its powers and limits.
    pub delegate: bool,
}
persist_struct!(Ask {
    building,
    work,
    size_mm,
    door_first,
    rehouse,
    delegate
});

impl Default for Ask {
    fn default() -> Self {
        Ask {
            building: BuildingId(0),
            work: WorkKind::Extend,
            size_mm: 0,
            door_first: false,
            rehouse: false,
            delegate: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Phase {
    pub step: Step,
    pub days: u32,
    pub cost_p: i64,
}
persist_struct!(Phase { step, days, cost_p });

impl Phase {
    pub fn name(&self) -> &'static str {
        match self.step {
            Step::Extend => "rear extension",
            Step::Door => "own door and stair",
            Step::FitOut => "shop fit-out",
            Step::Whole => "shop fit-out with a new door and stair",
        }
    }

    pub fn materials_p(&self) -> i64 {
        self.cost_p * MATERIALS_PCT / 100
    }

    /// Labour for work day `d` (from 0): the rest of the price, evenly,
    /// the last day taking what is over.
    pub fn labour_p(&self, d: u32) -> i64 {
        let all = self.cost_p - self.materials_p();
        let each = all / self.days.max(1) as i64;
        if d + 1 >= self.days {
            all - each * (self.days.max(1) as i64 - 1)
        } else {
            each
        }
    }
}

/// Building works on one house.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    pub id: u32,
    pub ask: Ask,
    pub phases: Vec<Phase>,
    /// The council whose authority it is under, and who pays.
    pub council: Account,
    pub payer: Account,
    pub state: ProjState,
    /// The phase now (== phases.len() when done).
    pub phase: u32,
    /// The phase now has begun: its closures are in force.
    pub begun: bool,
    /// The builders are working on it now.
    pub on_site: bool,
    /// The phase's materials, ordered, are due then.
    pub due: Option<Tick>,
    /// Days of the phase done.
    pub days_done: u32,
    pub reserved_p: i64,
    pub spent_p: i64,
    /// Of spent: materials bought, and labour.
    pub materials_p: i64,
    pub labour_p: i64,
    /// Materials built in.
    pub used_p: i64,
    /// Given back at the end.
    pub released_p: i64,
    /// Bought and not built in (a cancel).
    pub left_over_p: i64,
    pub crew_days: u32,
    /// The home, and its door and node when the works began.
    pub home: PlaceId,
    pub old_access: AccessId,
    pub old_node: NodeId,
    /// The household's own door and landing, once built.
    pub door: Option<(AccessId, AccessId)>,
    /// The household rehoused (its id now), and the home held for it.
    pub household: Option<HouseholdId>,
    pub temp: Option<PlaceId>,
    /// The household is living in the held home now.
    pub away: bool,
    pub started_at: Tick,
    pub ended_at: Option<Tick>,
    /// What it waits for, if anything.
    pub wait: String,
    pub log: Vec<String>,
    /// What a delegate's decision counted against its year's budget, and
    /// which villager year: a cancel gives back only that, to that year.
    pub counted_p: i64,
    pub counted_year: u64,
}
persist_struct!(Project {
    id,
    ask,
    phases,
    council,
    payer,
    state,
    phase,
    begun,
    on_site,
    due,
    days_done,
    reserved_p,
    spent_p,
    materials_p,
    labour_p,
    used_p,
    released_p,
    left_over_p,
    crew_days,
    home,
    old_access,
    old_node,
    door,
    household,
    temp,
    away,
    started_at,
    ended_at,
    wait,
    log,
    counted_p,
    counted_year
});

impl Default for Project {
    fn default() -> Self {
        Project {
            id: 0,
            ask: Ask::default(),
            phases: vec![],
            council: Account::Parish,
            payer: Account::Parish,
            state: ProjState::Running,
            phase: 0,
            begun: false,
            on_site: false,
            due: None,
            days_done: 0,
            reserved_p: 0,
            spent_p: 0,
            materials_p: 0,
            labour_p: 0,
            used_p: 0,
            released_p: 0,
            left_over_p: 0,
            crew_days: 0,
            home: PlaceId(0),
            old_access: AccessId(0),
            old_node: NodeId(0),
            door: None,
            household: None,
            temp: None,
            away: false,
            started_at: 0,
            ended_at: None,
            wait: String::new(),
            log: vec![],
            counted_p: 0,
            counted_year: 0,
        }
    }
}

impl Project {
    pub fn active(&self) -> bool {
        matches!(self.state, ProjState::Running | ProjState::Paused)
    }

    /// The house is still to be shut whole (or is shut now): nobody new
    /// may move in until that phase is over.
    pub fn shut_ahead(&self) -> bool {
        self.phases
            .iter()
            .skip(self.phase as usize)
            .any(|x| x.step == Step::Whole)
    }

    pub fn current(&self) -> Option<&Phase> {
        self.phases.get(self.phase as usize)
    }
}

/// A plot's letter after its number ("5A").
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Letter {
    pub zone: u32,
    pub plot: u32,
    pub letter: u8,
}
persist_struct!(Letter { zone, plot, letter });

/// A line of a parcel's history.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ParcelNote {
    pub at: Tick,
    pub zone: u32,
    pub plot: u32,
    pub text: String,
}
persist_struct!(ParcelNote {
    at,
    zone,
    plot,
    text
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Redevelop {
    pub projects: Vec<Project>,
    pub letters: Vec<Letter>,
    pub parcels: Vec<ParcelNote>,
    /// Bedrooms added to a house by its works.
    pub rooms: Vec<(BuildingId, u32)>,
    /// The builders' day is scheduled.
    pub ticking: bool,
}
persist_struct!(Redevelop {
    projects,
    letters,
    parcels,
    rooms,
    ticking
});

pub(crate) fn wanted(w: &World) -> bool {
    w.redevelop != Redevelop::default()
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.redevelop);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Redevelop, DecodeError> {
    let r: Redevelop = Dec::new(s).get()?;
    for (i, p) in r.projects.iter().enumerate() {
        if p.id as usize != i {
            return Err(DecodeError(format!("project {i} is listed as {}", p.id)));
        }
        if p.phase as usize > p.phases.len() {
            return Err(DecodeError(format!(
                "project {i} is at phase {} of {}",
                p.phase,
                p.phases.len()
            )));
        }
    }
    Ok(r)
}

/// What a preview shows.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Preview {
    /// Why it cannot go ahead, if it cannot.
    pub refusal: Option<String>,
    pub lines: Vec<String>,
    pub cost_p: i64,
}

fn metres(mm: i64) -> String {
    format!("{:.1} m", mm as f64 / 1000.0)
}

fn quad(v: &[PosMm]) -> [PosMm; 4] {
    let mut q = [PosMm::default(); 4];
    for (i, p) in v.iter().take(4).enumerate() {
        q[i] = *p;
    }
    q
}

/// The house a free part of a plot gets: across its front (in by the
/// kind's gap), as deep as the kind's house, along the part's sides.
fn part_house(sp: &crate::zoning::Spec, part: &[PosMm; 4]) -> [PosMm; 4] {
    let (f0, f1) = (part[0], part[1]);
    let len = f0.dist_mm(f1).max(1) as i128;
    let g = sp.gap_mm as i128;
    let (h0f, h1f) = if g == 0 {
        (f0, f1)
    } else {
        (lerp(f0, f1, g, len), lerp(f1, f0, g, len))
    };
    let in0 = unit((part[3].x - f0.x) as i128, (part[3].y - f0.y) as i128);
    let in1 = unit((part[2].x - f1.x) as i128, (part[2].y - f1.y) as i128);
    [
        h0f,
        h1f,
        step(h1f, in1, sp.house_mm),
        step(h0f, in0, sp.house_mm),
    ]
}

/// Which side of the line p-q `x` is on: positive, negative, or about on
/// it (within `tol` mm).
fn side_of(p: PosMm, q: PosMm, x: PosMm, tol: i64) -> i32 {
    let (dx, dy) = ((q.x - p.x) as i128, (q.y - p.y) as i128);
    let len = ec_sim_core::isqrt((dx * dx + dy * dy) as u128).max(1) as i128;
    let k = cross(dx, dy, (x.x - p.x) as i128, (x.y - p.y) as i128);
    if k.abs() <= tol as i128 * len {
        0
    } else if k > 0 {
        1
    } else {
        -1
    }
}

fn dist_to_segment(p: PosMm, a: PosMm, b: PosMm) -> i64 {
    let (q, _, _) = crate::geo::closest_on_segment(p, a, b);
    q.dist_mm(p)
}

impl World {
    // ------------------------------------------------------------ parcels

    /// A plot's letter after its number, if it has one.
    pub fn plot_letter(&self, zone: usize, plot: usize) -> Option<char> {
        self.redevelop
            .letters
            .iter()
            .find(|l| l.zone as usize == zone && l.plot as usize == plot)
            .map(|l| l.letter as char)
    }

    /// The history of plot `plot` of zone `zone`.
    pub fn parcel_history(&self, zone: usize, plot: usize) -> Vec<String> {
        self.redevelop
            .parcels
            .iter()
            .filter(|n| n.zone as usize == zone && n.plot as usize == plot)
            .map(|n| format!("{}: {}", self.when(n.at), n.text))
            .collect()
    }

    fn parcel_note(&mut self, zone: usize, plot: usize, text: String) {
        let at = self.tick;
        self.redevelop.parcels.push(ParcelNote {
            at,
            zone: zone as u32,
            plot: plot as u32,
            text,
        });
    }

    /// The next free letter for number `n` on one side of a street.
    fn next_letter(&self, zi: usize, n: u32) -> Option<u8> {
        let z = &self.zoning.zones[zi];
        let mut used = Vec::new();
        for (zj, oz) in self.zoning.zones.iter().enumerate() {
            if oz.road != z.road || oz.left != z.left {
                continue;
            }
            for (pj, p) in oz.plots.iter().enumerate() {
                if p.number == n && !p.removed {
                    if let Some(c) = self.plot_letter(zj, pj) {
                        used.push(c as u8);
                    }
                }
            }
        }
        (b'A'..=b'Z').find(|c| !used.contains(c))
    }

    fn plot_of(&self, zone: u32, plot: u32) -> Result<(usize, usize), String> {
        let (zi, pi) = (zone as usize, plot as usize);
        let Some(z) = self.zoning.zones.get(zi) else {
            return Err(format!("no zone {zone}"));
        };
        let Some(p) = z.plots.get(pi) else {
            return Err(format!("zone {zone} has no plot {plot}"));
        };
        if p.removed {
            return Err(format!("plot {plot} of zone {zone} is no longer zoned"));
        }
        Ok((zi, pi))
    }

    /// Where `SplitPlot` would divide a plot: the two parts (the one
    /// keeping the plot first) and their houses, or why not.
    #[allow(clippy::type_complexity)]
    pub fn split_layout(
        &self,
        zone: u32,
        plot: u32,
        at_mm: i64,
    ) -> Result<([[PosMm; 4]; 2], [[PosMm; 4]; 2], bool), String> {
        let (zi, pi) = self.plot_of(zone, plot)?;
        let z = &self.zoning.zones[zi];
        let p = &z.plots[pi];
        let at = self.address(zi, pi);
        let c = p.quad();
        let front = c[0].dist_mm(c[1]);
        if at_mm < PART_MIN_MM || front - at_mm < PART_MIN_MM {
            return Err(format!(
                "{at}: each part needs at least {} of front, and its front is {}",
                metres(PART_MIN_MM),
                metres(front)
            ));
        }
        let fp_ = lerp(c[0], c[1], at_mm as i128, front.max(1) as i128);
        let bq = lerp(c[3], c[2], at_mm as i128, front.max(1) as i128);
        let left = [c[0], fp_, bq, c[3]];
        let right = [fp_, c[1], c[2], bq];
        if !convex(&left) || !convex(&right) {
            return Err(format!("{at}: the parts would not be proper plots"));
        }
        let sp = spec(z.kind);
        let (parts, houses, kept_left) = match p.building {
            Some(b) => {
                let house = self.house_quad(b).unwrap_or(p.house_quad());
                let sides: Vec<i32> = house
                    .iter()
                    .map(|h| side_of(fp_, bq, *h, crate::geo::TOUCH_MM))
                    .collect();
                let on_left = side_of(fp_, bq, c[0], 0);
                let name = &self.buildings[b.index()].name;
                if sides.contains(&on_left) && sides.contains(&-on_left) {
                    return Err(format!("{at}: the line would run through {name}"));
                }
                if sides.contains(&on_left) {
                    ([left, right], [house, part_house(&sp, &right)], true)
                } else {
                    ([right, left], [house, part_house(&sp, &left)], false)
                }
            }
            None => (
                [left, right],
                [part_house(&sp, &left), part_house(&sp, &right)],
                true,
            ),
        };
        for (i, h) in houses.iter().enumerate() {
            if i == 0 && p.building.is_some() {
                continue;
            }
            if h[0].dist_mm(h[1]) < HOUSE_MIN_MM || !convex(h) {
                return Err(format!(
                    "{at}: a house on a part that narrow would be under {} wide",
                    metres(HOUSE_MIN_MM)
                ));
            }
        }
        Ok((parts, houses, kept_left))
    }

    pub(crate) fn cmd_split_plot(
        &mut self,
        zone: u32,
        plot: u32,
        at_mm: i64,
    ) -> Result<String, String> {
        let (zi, pi) = self.plot_of(zone, plot)?;
        if !self.zone_street_open(zi) {
            return Err(format!("{}: its street is gone", self.address(zi, pi)));
        }
        let (parts, houses, _) = self.split_layout(zone, plot, at_mm)?;
        let old = self.address(zi, pi);
        let number = self.zoning.zones[zi].plots[pi].number;
        let letter = self.next_letter(zi, number).ok_or_else(|| {
            format!("{old}: every letter from A to Z is taken for number {number} on this street")
        })?;
        let building = self.zoning.zones[zi].plots[pi].building;
        {
            let p = &mut self.zoning.zones[zi].plots[pi];
            p.corners = parts[0].to_vec();
            p.house = houses[0].to_vec();
        }
        let ni = self.zoning.zones[zi].plots.len();
        self.zoning.zones[zi].plots.push(crate::zoning::Plot {
            corners: parts[1].to_vec(),
            house: houses[1].to_vec(),
            number,
            building: None,
            removed: false,
        });
        self.redevelop.letters.push(Letter {
            zone,
            plot: ni as u32,
            letter,
        });
        let new = self.address(zi, ni);
        let front = parts[1][0].dist_mm(parts[1][1]);
        self.parcel_note(zi, pi, format!("divided: {new} taken off its side"));
        self.parcel_note(zi, ni, format!("made from part of {old}"));
        if let Some(b) = building {
            self.condition_note(
                b,
                format!("its plot was divided: {new} was taken off its side"),
            );
        }
        Ok(format!(
            "Divided {old}: {new} is a new plot with {} of front",
            metres(front)
        ))
    }

    /// The two plots as one, left then right as seen from the street, if
    /// they share a side.
    fn joined_quad(&self, zi: usize, a: usize, b: usize) -> Option<[PosMm; 4]> {
        let (pa, pb) = (
            self.zoning.zones[zi].plots[a].quad(),
            self.zoning.zones[zi].plots[b].quad(),
        );
        if pa[1] == pb[0] && pa[2] == pb[3] {
            Some([pa[0], pb[1], pb[2], pa[3]])
        } else if pb[1] == pa[0] && pb[2] == pa[3] {
            Some([pb[0], pa[1], pa[2], pb[3]])
        } else {
            None
        }
    }

    pub(crate) fn cmd_join_plots(
        &mut self,
        zone: u32,
        plot: u32,
        other: u32,
    ) -> Result<String, String> {
        let (zi, pi) = self.plot_of(zone, plot)?;
        let (_, oi) = self.plot_of(zone, other)?;
        if pi == oi {
            return Err("a plot cannot be joined to itself".into());
        }
        let (an, bn) = (self.address(zi, pi), self.address(zi, oi));
        let Some(joined) = self.joined_quad(zi, pi, oi) else {
            return Err(format!("{an} and {bn} do not share a side"));
        };
        if !convex(&joined) {
            return Err(format!("{an} and {bn} would not make a proper plot"));
        }
        let (ba, bb) = (
            self.zoning.zones[zi].plots[pi].building,
            self.zoning.zones[zi].plots[oi].building,
        );
        if ba.is_some() && bb.is_some() {
            return Err(format!(
                "{an} and {bn} both have houses: one would have to come down first"
            ));
        }
        // The built one keeps its slot, its number and its house.
        let (keep, gone) = if bb.is_some() { (oi, pi) } else { (pi, oi) };
        let sp = spec(self.zoning.zones[zi].kind);
        let house = match self.zoning.zones[zi].plots[keep].building {
            Some(b) => self
                .house_quad(b)
                .unwrap_or(self.zoning.zones[zi].plots[keep].house_quad()),
            None => part_house(&sp, &joined),
        };
        let (kn, gn) = (self.address(zi, keep), self.address(zi, gone));
        {
            let p = &mut self.zoning.zones[zi].plots[keep];
            p.corners = joined.to_vec();
            p.house = house.to_vec();
        }
        self.zoning.zones[zi].plots[gone].removed = true;
        self.parcel_note(zi, keep, format!("joined with {gn}"));
        self.parcel_note(zi, gone, format!("joined into {kn}"));
        if let Some(b) = self.zoning.zones[zi].plots[keep].building {
            self.condition_note(b, format!("its plot was joined with {gn}"));
        }
        Ok(format!(
            "Joined {gn} into {kn}: one plot with {} of front",
            metres(joined[0].dist_mm(joined[1]))
        ))
    }

    // ------------------------------------------------------------ houses

    /// The zone and plot a building stands on.
    pub fn plot_of_building(&self, b: BuildingId) -> Option<(usize, usize)> {
        for (zi, z) in self.zoning.zones.iter().enumerate() {
            if let Some(pi) = z
                .plots
                .iter()
                .position(|p| p.building == Some(b) && !p.removed)
            {
                return Some((zi, pi));
            }
        }
        None
    }

    /// A house's corners, front left, front right, back right, back left.
    pub fn house_quad(&self, b: BuildingId) -> Option<[PosMm; 4]> {
        if let Some((zi, pi)) = self.plot_of_building(b) {
            return Some(self.zoning.zones[zi].plots[pi].house_quad());
        }
        if let Some(p) = self.placement.placed.iter().find(|p| p.building == b) {
            return Some(quad(&p.corners));
        }
        let f = self.graph.footprints.iter().find(|f| f.building == b)?;
        let c = f.corners();
        // Its front is the side its first door is on.
        let door = self
            .buildings
            .get(b.index())?
            .accesses
            .first()
            .map(|a| self.graph.node(self.accesses[a.index()].node).pos)?;
        let i = (0..4).min_by_key(|i| dist_to_segment(door, c[*i], c[(*i + 1) % 4]))?;
        Some([c[i], c[(i + 1) % 4], c[(i + 2) % 4], c[(i + 3) % 4]])
    }

    /// A building's history lines (from its heritage record).
    pub fn building_history(&self, b: BuildingId) -> Vec<String> {
        self.condition
            .records
            .iter()
            .find(|r| r.building == b)
            .map(|r| r.history.iter().map(|e| e.text.clone()).collect())
            .unwrap_or_default()
    }

    /// Bedrooms works have added to a house.
    pub fn rooms_added(&self, b: BuildingId) -> u32 {
        self.redevelop
            .rooms
            .iter()
            .find(|r| r.0 == b)
            .map_or(0, |r| r.1)
    }

    /// A home or house held by works: closed for them, or held for a
    /// household moved out by them. Nobody new moves in.
    pub fn redevelop_holds(&self, home: PlaceId) -> bool {
        self.redevelop.projects.iter().any(|p| {
            p.active() && (p.temp == Some(home) || (p.home == home && (p.away || p.shut_ahead())))
        })
    }

    /// The active project on building `b`.
    pub fn project_on(&self, b: BuildingId) -> Option<&Project> {
        self.redevelop
            .projects
            .iter()
            .find(|p| p.active() && p.ask.building == b)
    }

    /// The house's home and door, if it can have works: one home, one door.
    fn works_house(&self, b: BuildingId) -> Result<(PlaceId, AccessId), String> {
        let Some(bld) = self.buildings.get(b.index()) else {
            return Err(format!("no building {b}"));
        };
        let name = &bld.name;
        let one_home = bld.units.len() == 1
            && self.units[bld.units[0].index()].usage == UnitUse::Dwelling
            && self.units[bld.units[0].index()].floor == 0;
        if !one_home || bld.accesses.len() != 1 {
            return Err(format!(
                "{name} is not a house of one home with one door: only those can be extended or converted"
            ));
        }
        let Some(home) = self
            .places
            .iter()
            .find(|p| p.unit == bld.units[0] && p.kind == PlaceKind::Home)
        else {
            return Err(format!("{name} has no home in it"));
        };
        if let Some(p) = self.project_on(b) {
            return Err(format!(
                "{name} has works under way already ({})",
                p.ask.work.label()
            ));
        }
        Ok((home.id, bld.accesses[0]))
    }

    /// An extension's corners, or why it cannot be built.
    pub fn extended_quad(&self, b: BuildingId, size_mm: i64) -> Result<[PosMm; 4], String> {
        let name = self.buildings[b.index()].name.clone();
        if !(EXTEND_MIN_MM..=EXTEND_MAX_MM).contains(&size_mm) || size_mm % EXTEND_STEP_MM != 0 {
            return Err(format!(
                "an extension is {} to {} deep, in {} cm steps",
                metres(EXTEND_MIN_MM),
                metres(EXTEND_MAX_MM),
                EXTEND_STEP_MM / 10
            ));
        }
        let q = self
            .house_quad(b)
            .ok_or(format!("{name} has no footprint"))?;
        let s1 = unit((q[2].x - q[1].x) as i128, (q[2].y - q[1].y) as i128);
        let s0 = unit((q[3].x - q[0].x) as i128, (q[3].y - q[0].y) as i128);
        let n = [q[0], q[1], step(q[2], s1, size_mm), step(q[3], s0, size_mm)];
        if !convex(&n) {
            return Err(format!(
                "{name}: the extended house would not be a proper shape"
            ));
        }
        let fp = Footprint::from_corners(b, n);
        if let Some(o) = self
            .graph
            .footprints
            .iter()
            .find(|f| f.building != b && f.overlaps(&fp))
        {
            return Err(format!(
                "{name}: it would run into {}",
                self.buildings[o.building.index()].name
            ));
        }
        let own_nodes: Vec<NodeId> = self.buildings[b.index()]
            .accesses
            .iter()
            .map(|a| self.accesses[a.index()].node)
            .collect();
        for e in &self.graph.edges {
            if e.removed || own_nodes.contains(&e.a) || own_nodes.contains(&e.b) {
                continue;
            }
            let (p, r) = (self.graph.node(e.a).pos, self.graph.node(e.b).pos);
            if crate::geo::bbox_overlaps(p, r, &fp) && fp.blocks_segment(p, r) {
                return Err(format!("{name}: {} runs there", e.label));
            }
        }
        if let Some(why) = self.castle_under(&fp) {
            return Err(format!("{name}: it {why}"));
        }
        if let Some(why) = self.annexe_under(&fp) {
            return Err(format!("{name}: it {why}"));
        }
        if let Some(why) = self
            .brook_under(&fp)
            .or_else(|| self.field_under(&fp))
            .or_else(|| self.defence_under(&fp))
        {
            return Err(format!("{name}: {why} is there"));
        }
        if let Some(why) = self.rail_under(&fp) {
            return Err(format!("{name}: {why}"));
        }
        let own = self.plot_of_building(b).map(|(z, p)| (z as u32, p as u32));
        if let Some(why) = self.plot_under(&fp, own) {
            return Err(format!("{name}: {why}"));
        }
        if let Some((zi, pi)) = self.plot_of_building(b) {
            let plot = self.zoning.zones[zi].plots[pi].quad();
            let pf = Footprint::from_corners(b, plot);
            for c in [n[2], n[3]] {
                if !pf.contains(c) {
                    return Err(format!("{name}: it would run out of its own plot"));
                }
                if dist_to_segment(c, plot[2], plot[3]) < GARDEN_MIN_MM {
                    return Err(format!(
                        "{name}: it would leave less than {} of garden",
                        metres(GARDEN_MIN_MM)
                    ));
                }
            }
        }
        Ok(n)
    }

    /// Where the household's own door would go, and whether a street is
    /// near enough to reach it.
    fn own_door_spot(&self, b: BuildingId) -> Result<PosMm, String> {
        let q = self.house_quad(b).ok_or("no footprint")?;
        let p = lerp(q[0], q[1], 15, 100);
        nearest_on_edges(
            &self.graph,
            p,
            DOOR_REACH_MM,
            |k| k == EdgeKind::Street,
            &self.graph.footprints,
        )
        .map(|_| p)
        .ok_or_else(|| {
            format!(
                "{}: no street within {} m for a door of their own",
                self.buildings[b.index()].name,
                DOOR_REACH_MM / 1000
            )
        })
    }

    /// The phases `ask` takes, priced (nothing when public works are off).
    fn phases_for(&self, ask: &Ask) -> Result<Vec<Phase>, String> {
        let b = ask.building;
        let free = self.works.mode == WorksMode::Off;
        let price = |p: i64| if free { 0 } else { p };
        Ok(match ask.work {
            WorkKind::Extend => {
                let n = self.extended_quad(b, ask.size_mm)?;
                let old = self.house_quad(b).ok_or("no footprint")?;
                let added = Footprint::from_corners(b, n).area_mm2()
                    - Footprint::from_corners(b, old).area_mm2();
                vec![Phase {
                    step: Step::Extend,
                    days: self.phase_days(EXTEND_DAYS),
                    cost_p: price((added * 2 * EXTEND_P_PER_M2 as i128 / 1_000_000) as i64),
                }]
            }
            WorkKind::ShopBelow => {
                self.own_door_spot(b)?;
                let q = self.house_quad(b).ok_or("no footprint")?;
                let floor = Footprint::from_corners(b, q).area_mm2();
                let fit = (floor * FITOUT_P_PER_M2 as i128 / 1_000_000) as i64;
                if q[0].dist_mm(q[1]) < 2 * MIN_SIDE_MM {
                    return Err(format!(
                        "{} is too narrow for a shop and a door of its own",
                        self.buildings[b.index()].name
                    ));
                }
                if ask.door_first {
                    vec![
                        Phase {
                            step: Step::Door,
                            days: self.phase_days(DOOR_DAYS),
                            cost_p: price(DOOR_P),
                        },
                        Phase {
                            step: Step::FitOut,
                            days: self.phase_days(FITOUT_DAYS),
                            cost_p: price(fit),
                        },
                    ]
                } else {
                    vec![Phase {
                        step: Step::Whole,
                        days: self.phase_days(DOOR_DAYS + FITOUT_DAYS),
                        cost_p: price(DOOR_P + fit),
                    }]
                }
            }
        })
    }

    /// Money a council has promised to works not yet paid for.
    pub fn works_held_p(&self, payer: Account) -> i64 {
        self.redevelop
            .projects
            .iter()
            .filter(|p| p.active() && p.payer == payer)
            .map(|p| p.reserved_p - p.spent_p)
            .sum()
    }

    /// An empty council home near `home` for `n` people, not held already.
    fn home_to_hold(&self, home: PlaceId, n: usize) -> Option<PlaceId> {
        let b = self.place(home).building;
        let council = self.council_of_building(b);
        let at = self.graph.node(self.place(home).node).pos;
        self.vacant_homes()
            .into_iter()
            .filter(|h| *h != home)
            .filter(|h| !self.tenure.on || self.is_council_home(*h))
            .filter(|h| self.council_of_building(self.place(*h).building) == council)
            .filter(|h| self.dwelling_capacity(*h) as usize >= n)
            .min_by_key(|h| (self.graph.node(self.place(*h).node).pos.dist_mm(at), *h))
    }

    /// Who may authorize `ask`, who pays, and how; or why not.
    fn project_authority(
        &self,
        ask: &Ask,
        home: PlaceId,
        cost: i64,
    ) -> Result<(Account, Account, Vec<String>), String> {
        let b = ask.building;
        let name = self.buildings[b.index()].name.clone();
        // A protected building (Section 74): no delegate starts works on
        // it, and the player lifts the protection first.
        if ask.delegate {
            self.automation_may_change(b)
                .map_err(|e| format!("{e}, not a delegate"))?;
        } else if self.protected(b) {
            return Err(format!(
                "{name} is protected: lift its protection to start works there"
            ));
        }
        let council = self.council_of_building(b);
        let who = self.council_label(council);
        let mut notes = Vec::new();
        let lived = self.household_at(home);
        let closes_stair = ask.work == WorkKind::ShopBelow && !ask.door_first;
        if self.tenure.on && !self.is_council_home(home) {
            let owner = match self.holding_at(home) {
                Some(h) if h.kind == crate::tenure::Hold::Owned => {
                    format!("the {} household own it", self.surname_of(h.household))
                }
                Some(_) => "a landlord in the towns lets it".to_string(),
                None => "it is for sale on the market".to_string(),
            };
            if self.works.mode == WorksMode::Management {
                return Err(format!(
                    "{name} is not a council home ({owner}): in Management only its owner could build there"
                ));
            }
            if closes_stair && lived.is_some() {
                return Err(format!(
                    "{name} is not a council home ({owner}): only a council can move its own tenants out; build their own door first"
                ));
            }
            notes.push(format!("Creative override: {owner}"));
        }
        if ask.delegate {
            let Some(a) = self.delegate_of(council) else {
                return Err(format!("{who} has no delegate to decide it"));
            };
            let d = self.delegate_label(council);
            if a.powers & REDEVELOP == 0 {
                return Err(format!(
                    "{d} cannot authorize it: {} is not one of its powers (it has {})",
                    crate::delegation::power_label(REDEVELOP),
                    crate::delegation::powers_label(a.powers)
                ));
            }
            if self.works.mode == WorksMode::Management {
                if cost > a.item_limit_p {
                    return Err(format!(
                        "{d} cannot authorize it: it costs {}, over its limit of {} for one decision",
                        self.pounds_of_day(cost),
                        self.pounds_of_day(a.item_limit_p)
                    ));
                }
                let spent = self.delegate_spent(council);
                if spent + cost > a.year_limit_p {
                    return Err(format!(
                        "{d} cannot authorize it: it has spent {} of its {} this year",
                        self.pounds_of_day(spent),
                        self.pounds_of_day(a.year_limit_p)
                    ));
                }
            }
            notes.push(format!("Authorized by {d}"));
        } else {
            notes.push(format!("Authorized by you for {who}"));
        }
        if self.works.mode == WorksMode::Management {
            let free = self.balance(council) - self.works_held_p(council);
            if cost > free {
                return Err(format!(
                    "{who} cannot afford it: it costs {} and {who} has {} free",
                    self.pounds_of_day(cost),
                    self.pounds_of_day(free.max(0))
                ));
            }
        }
        Ok((council, council, notes))
    }

    /// What `ask` would do, phase by phase, and why it cannot if it
    /// cannot.
    pub fn project_preview(&self, ask: &Ask) -> Preview {
        let mut pv = Preview::default();
        let (home, _door) = match self.works_house(ask.building) {
            Ok(x) => x,
            Err(e) => {
                pv.refusal = Some(e);
                return pv;
            }
        };
        let name = self.buildings[ask.building.index()].name.clone();
        let phases = match self.phases_for(ask) {
            Ok(p) => p,
            Err(e) => {
                pv.refusal = Some(e);
                return pv;
            }
        };
        let cost: i64 = phases.iter().map(|p| p.cost_p).sum();
        pv.cost_p = cost;
        let lived = self.household_at(home);
        let family = lived.map(|h| {
            format!(
                "the {} household ({})",
                self.surname_of(h),
                self.households[h.index()].members.len()
            )
        });
        let people = family.clone().unwrap_or("nobody lives there".to_string());
        pv.lines
            .push(format!("{name}: {} ({people})", ask.work.label()));
        let utilities = if self.utilities.on {
            "water and power"
        } else {
            "water and heat"
        };
        let mut day = 0;
        for (i, ph) in phases.iter().enumerate() {
            let price = if self.works.mode == WorksMode::Off {
                "no cost: public works are off".to_string()
            } else {
                self.pounds_of_day(ph.cost_p)
            };
            pv.lines.push(format!(
                "Phase {}: {} ({} days of work from about day {}, {price})",
                i + 1,
                ph.name(),
                ph.days,
                day + LEAD_DAYS + 1
            ));
            day += LEAD_DAYS + ph.days as u64;
            let (stays, closes, access) = match ph.step {
                Step::Extend => (
                    format!("the home and its front door, {utilities}"),
                    "the garden behind while the builders are in".to_string(),
                    format!(
                        "none needed; it then sleeps {}",
                        self.dwelling_capacity(home) + 1
                    ),
                ),
                Step::Door => (
                    format!("the home and its front door, {utilities}"),
                    "nothing".to_string(),
                    "a second front door and a stair are built".to_string(),
                ),
                Step::FitOut => (
                    format!("the rooms upstairs, {utilities} upstairs"),
                    "the ground floor and the old front door".to_string(),
                    "upstairs by the household's own door and stair".to_string(),
                ),
                Step::Whole => (
                    "nothing in the house".to_string(),
                    format!("the whole house, its only door and stair, its {utilities}"),
                    match (lived, ask.rehouse) {
                        (None, _) => "none needed: nobody lives there".to_string(),
                        (Some(_), false) => "none planned".to_string(),
                        (Some(h), true) => {
                            let n = self.households[h.index()].members.len();
                            match self.home_to_hold(home, n) {
                                Some(t) => format!(
                                    "{} move to {} (held for them from the start) and come back to the rooms above",
                                    family.clone().unwrap_or_default(),
                                    self.place(t).name
                                ),
                                None => "no empty council home to move them to".to_string(),
                            }
                        }
                    },
                ),
            };
            pv.lines.push(format!("  stays in service: {stays}"));
            pv.lines.push(format!("  closes: {closes}"));
            pv.lines.push(format!("  access or move: {access}"));
        }
        if ask.work == WorkKind::ShopBelow {
            pv.lines.push(format!(
                "Then: a shop on the ground floor, its staff and opening stock; {} upstairs",
                people
            ));
        }
        if let Err(e) = self.start_check(ask, home, cost) {
            pv.refusal = Some(e);
            return pv;
        }
        if let Ok((_, payer, notes)) = self.project_authority(ask, home, cost) {
            pv.lines.extend(notes);
            if self.works.mode != WorksMode::Off {
                pv.lines.push(format!(
                    "{} reserved now: {} pays{}",
                    self.pounds_of_day(cost),
                    self.council_label(payer),
                    if self.works.mode == WorksMode::Creative {
                        " (Creative: the subsidy pays)"
                    } else {
                        ""
                    }
                ));
            }
        }
        pv
    }

    /// Everything that must hold before `ask` starts.
    fn start_check(&self, ask: &Ask, home: PlaceId, cost: i64) -> Result<(), String> {
        let lived = self.household_at(home);
        if ask.work == WorkKind::ShopBelow && !ask.door_first {
            if let Some(h) = lived {
                let name = &self.buildings[ask.building.index()].name;
                if !ask.rehouse {
                    return Err(format!(
                        "{name}: the works would close the only way upstairs while the {} household live there: build their own door first, or rehouse them",
                        self.surname_of(h)
                    ));
                }
                let n = self.households[h.index()].members.len();
                if self.home_to_hold(home, n).is_none() {
                    return Err(format!(
                        "{name}: there is no empty council home nearby for the {} household ({n})",
                        self.surname_of(h)
                    ));
                }
            }
        }
        self.project_authority(ask, home, cost).map(|_| ())
    }

    // ------------------------------------------------------------ commands

    pub(crate) fn cmd_start_project(&mut self, ask: &Ask) -> Result<String, String> {
        let (home, door) = self.works_house(ask.building)?;
        let phases = self.phases_for(ask)?;
        let cost: i64 = phases.iter().map(|p| p.cost_p).sum();
        self.start_check(ask, home, cost)?;
        let (council, payer, _) = self.project_authority(ask, home, cost)?;
        let lived = self.household_at(home);
        let temp = match (ask.work, ask.door_first, lived) {
            (WorkKind::ShopBelow, false, Some(h)) => {
                self.home_to_hold(home, self.households[h.index()].members.len())
            }
            _ => None,
        };
        let id = self.redevelop.projects.len() as u32;
        let name = self.buildings[ask.building.index()].name.clone();
        let mut log = vec![format!(
            "{}: {} begun, {} reserved",
            self.when(self.tick),
            ask.work.label(),
            self.pounds_of_day(cost)
        )];
        if let Some(t) = temp {
            log.push(format!(
                "{} held for the {} household",
                self.place(t).name,
                lived.map(|h| self.surname_of(h)).unwrap_or_default()
            ));
        }
        self.redevelop.projects.push(Project {
            id,
            ask: *ask,
            phases,
            council,
            payer,
            state: ProjState::Running,
            home,
            old_access: door,
            old_node: self.accesses[door.index()].node,
            household: if temp.is_some() { lived } else { None },
            temp,
            reserved_p: cost,
            started_at: self.tick,
            wait: "materials to order".into(),
            log,
            ..Default::default()
        });
        if ask.delegate && self.works.mode == WorksMode::Management {
            self.add_spent(council, cost);
            let year = self.villager_year();
            let p = &mut self.redevelop.projects[id as usize];
            p.counted_p = cost;
            p.counted_year = year;
        }
        self.condition_note(ask.building, format!("works begun: {}", ask.work.label()));
        self.projects_ensure_ticking();
        let begun = format!(
            "Works begun at {name}: {} ({}, {} days of work)",
            ask.work.label(),
            if cost > 0 {
                self.pounds_of_day(cost)
            } else {
                "no cost".to_string()
            },
            self.redevelop.projects[id as usize]
                .phases
                .iter()
                .map(|p| p.days)
                .sum::<u32>()
        );
        // Instant building works (Section 93): finished as soon as begun.
        if self.speeds.speed == crate::build_speed::BuildSpeed::Instant {
            return Ok(match self.finish_at_once(id as usize) {
                Ok(m) => format!("{begun}; {m}"),
                Err(e) => format!("{begun}; not finished at once ({e}), so they go on day by day"),
            });
        }
        Ok(begun)
    }

    fn project_index(&self, project: u32, delegate: bool) -> Result<usize, String> {
        let Some(p) = self.redevelop.projects.get(project as usize) else {
            return Err(format!("no project {project}"));
        };
        if !p.active() {
            return Err(format!(
                "the works at {} are {}",
                self.buildings[p.ask.building.index()].name,
                if p.state == ProjState::Done {
                    "finished"
                } else {
                    "cancelled"
                }
            ));
        }
        if delegate {
            let Some(a) = self.delegate_of(p.council) else {
                return Err(format!("{} has no delegate", self.council_label(p.council)));
            };
            if a.powers & REDEVELOP == 0 {
                return Err(format!(
                    "{} cannot do that: {} is not one of its powers (it has {})",
                    self.delegate_label(p.council),
                    crate::delegation::power_label(REDEVELOP),
                    crate::delegation::powers_label(a.powers)
                ));
            }
        }
        Ok(project as usize)
    }

    pub(crate) fn cmd_pause_project(
        &mut self,
        project: u32,
        on: bool,
        delegate: bool,
    ) -> Result<String, String> {
        let pi = self.project_index(project, delegate)?;
        let name = self.buildings[self.redevelop.projects[pi].ask.building.index()]
            .name
            .clone();
        let when = self.when(self.tick);
        let p = &mut self.redevelop.projects[pi];
        match (on, p.state) {
            (true, ProjState::Paused) => Err(format!("the works at {name} are paused already")),
            (false, ProjState::Running) => Err(format!("the works at {name} are not paused")),
            (true, _) => {
                p.state = ProjState::Paused;
                p.on_site = false;
                p.wait = "paused".into();
                p.log.push(format!("{when}: paused"));
                let still = if p.begun {
                    match p.current().map(|x| x.step) {
                        Some(Step::FitOut) => "; the ground floor stays closed, the household upstairs by their own door",
                        Some(Step::Whole) => "; the house stays closed, the household where they were moved",
                        _ => "",
                    }
                } else {
                    ""
                };
                Ok(format!("Works at {name} paused{still}"))
            }
            (false, _) => {
                p.state = ProjState::Running;
                p.wait = "the builders to come back".into();
                p.log.push(format!("{when}: resumed"));
                self.projects_ensure_ticking();
                Ok(format!("Works at {name} resumed"))
            }
        }
    }

    pub(crate) fn cmd_cancel_project(
        &mut self,
        project: u32,
        delegate: bool,
    ) -> Result<String, String> {
        let pi = self.project_index(project, delegate)?;
        let (b, step, begun) = {
            let p = &self.redevelop.projects[pi];
            (p.ask.building, p.current().map(|x| x.step), p.begun)
        };
        let name = self.buildings[b.index()].name.clone();
        let mut undone = String::new();
        if begun {
            match step {
                Some(Step::FitOut) => {
                    self.home_downstairs(pi);
                    undone = "; the ground floor is made good and back in use".into();
                }
                Some(Step::Whole) if self.redevelop.projects[pi].away => {
                    self.household_back(pi, "came home: the works were cancelled");
                    undone = "; the household have moved back in".into();
                }
                _ => {}
            }
        }
        let when = self.when(self.tick);
        let done_phases = self.redevelop.projects[pi].phase;
        let year_now = self.villager_year();
        let p = &mut self.redevelop.projects[pi];
        p.state = ProjState::Cancelled;
        p.on_site = false;
        p.begun = false;
        p.temp = None;
        p.left_over_p = p.materials_p - p.used_p;
        p.released_p = p.reserved_p - p.spent_p;
        p.ended_at = Some(self.tick);
        p.wait = String::new();
        let (spent, released, left) = (p.spent_p, p.released_p, p.left_over_p);
        let council = p.council;
        let refund = if p.counted_p > 0 && p.counted_year == year_now {
            released.min(p.counted_p)
        } else {
            0
        };
        let kept = match (done_phases, p.phases.first().map(|x| x.step)) {
            (0, _) => "nothing finished".to_string(),
            (_, Some(Step::Door)) => "their own door and stair stay".to_string(),
            _ => "finished phases stay".to_string(),
        };
        p.log.push(format!(
            "{when}: cancelled; {kept}; spent {}, released {}, materials written off {}",
            crate::works::pounds(spent),
            crate::works::pounds(released),
            crate::works::pounds(left)
        ));
        if refund > 0 {
            self.add_spent(council, -refund);
        }
        self.condition_note(b, "works cancelled".to_string());
        Ok(format!(
            "Works at {name} cancelled: {kept}{undone}; spent {}, {} released",
            self.pounds_of_day(spent),
            self.pounds_of_day(released)
        ))
    }

    // ------------------------------------------------------------ daily

    fn projects_ensure_ticking(&mut self) {
        if self.redevelop.ticking
            || !self
                .redevelop
                .projects
                .iter()
                .any(|p| p.state == ProjState::Running)
        {
            return;
        }
        self.redevelop.ticking = true;
        let day = day_of(self.tick);
        let (day, t) = if at(day, WORK_HOUR, 0) <= self.tick {
            (day + 1, at(day + 1, WORK_HOUR, 0))
        } else {
            (day, at(day, WORK_HOUR, 0))
        };
        self.schedule(t, Event::ProjectDay { day });
    }

    /// Is `council`'s crew free for project `pi`?
    fn crew_at(&self, council: Account, pi: usize) -> Option<usize> {
        self.redevelop
            .projects
            .iter()
            .position(|q| q.id as usize != pi && q.council == council && q.on_site && q.active())
    }

    /// 16:00: each running project's day.
    pub(crate) fn on_project_day(&mut self, day: u64) {
        if !self
            .redevelop
            .projects
            .iter()
            .any(|p| p.state == ProjState::Running)
        {
            self.redevelop.ticking = false;
            return;
        }
        self.schedule(
            at(day + 1, WORK_HOUR, 0),
            Event::ProjectDay { day: day + 1 },
        );
        for pi in 0..self.redevelop.projects.len() {
            if self.redevelop.projects[pi].state != ProjState::Running {
                continue;
            }
            self.project_day(pi);
        }
    }

    /// One step of project `pi` with no time passing (`FinishProject`,
    /// Section 84): materials ordered are here now; otherwise as its day.
    pub(crate) fn project_step_now(&mut self, pi: usize) {
        let p = &self.redevelop.projects[pi];
        if !p.begun && p.due.is_some_and(|t| t > self.tick) {
            self.redevelop.projects[pi].due = Some(self.tick);
        }
        self.project_day(pi);
    }

    fn project_wait(&mut self, pi: usize, why: String) {
        self.redevelop.projects[pi].wait = why;
    }

    fn project_day(&mut self, pi: usize) {
        let (begun, on_site, council) = {
            let p = &self.redevelop.projects[pi];
            (p.begun, p.on_site, p.council)
        };
        if begun {
            if !on_site {
                match self.crew_at(council, pi) {
                    Some(o) => {
                        let w = self.crew_wait(o);
                        self.project_wait(pi, w);
                    }
                    None => {
                        let when = self.when(self.tick);
                        let p = &mut self.redevelop.projects[pi];
                        p.on_site = true;
                        p.wait = String::new();
                        p.log.push(format!("{when}: the builders are back"));
                    }
                }
                return;
            }
            self.work_a_day(pi);
            return;
        }
        self.phase_ready(pi);
    }

    fn crew_wait(&self, other: usize) -> String {
        format!(
            "waiting for the builders: they are at {}",
            self.buildings[self.redevelop.projects[other].ask.building.index()].name
        )
    }

    /// A phase not yet begun: order its materials, or begin it once they
    /// are here and the crew is free.
    fn phase_ready(&mut self, pi: usize) {
        let (due, council, cost, what) = {
            let p = &self.redevelop.projects[pi];
            let Some(ph) = p.current() else {
                return;
            };
            (
                p.due,
                p.council,
                ph.materials_p(),
                format!(
                    "{}, materials for the {}",
                    self.buildings[p.ask.building.index()].name,
                    ph.name()
                ),
            )
        };
        match due {
            None => match self.project_pay(pi, cost, &what) {
                Ok(paid) => {
                    let t = self.tick + LEAD_DAYS * TICKS_PER_DAY;
                    let when = self.when(t);
                    let now = self.when(self.tick);
                    let p = &mut self.redevelop.projects[pi];
                    p.materials_p += paid;
                    p.due = Some(t);
                    p.wait = format!("materials ordered, due {when}");
                    p.log.push(format!(
                        "{now}: materials ordered ({})",
                        crate::works::pounds(paid)
                    ));
                }
                Err(why) => self.project_wait(pi, why),
            },
            Some(t) if self.tick < t => {}
            Some(_) => match self.crew_at(council, pi) {
                Some(o) => {
                    let w = self.crew_wait(o);
                    self.project_wait(pi, w);
                }
                None => {
                    if let Err(why) = self.phase_begin(pi) {
                        self.project_wait(pi, why);
                    }
                }
            },
        }
    }

    /// Pays `p` for a project: the subsidy in Creative, the council in
    /// Management (or it waits for the money).
    fn project_pay(&mut self, pi: usize, p: i64, what: &str) -> Result<i64, String> {
        if p <= 0 || self.works.mode == WorksMode::Off {
            return Ok(0);
        }
        let payer = self.redevelop.projects[pi].payer;
        let creative = self.works.mode == WorksMode::Creative;
        if !creative && self.balance(payer) < p {
            return Err(format!(
                "waiting for money: {} has {} and needs {}",
                self.council_label(payer),
                self.pounds_of_day(self.balance(payer).max(0)),
                self.pounds_of_day(p)
            ));
        }
        if creative {
            self.move_money(
                Account::External,
                payer,
                p,
                &format!("Creative subsidy for building works: {what}"),
                None,
            );
        }
        let paid = self.move_money(
            payer,
            Account::External,
            p,
            &format!("building works: {what}"),
            None,
        );
        let sub = if creative { paid } else { 0 };
        for bk in [&mut self.works.week, &mut self.works.total] {
            bk.spent_p += paid;
            bk.subsidy_p += sub;
        }
        self.works.projects.push(crate::works::Project {
            at: self.tick,
            what: what.to_string(),
            p: paid,
            levy: false,
            subsidised: creative,
        });
        self.redevelop.projects[pi].spent_p += paid;
        Ok(paid)
    }

    /// The phase begins: its closures come into force.
    fn phase_begin(&mut self, pi: usize) -> Result<(), String> {
        let step = self.redevelop.projects[pi].current().map(|x| x.step);
        let name = self.buildings[self.redevelop.projects[pi].ask.building.index()]
            .name
            .clone();
        let mut note = format!(
            "{} begun",
            self.redevelop.projects[pi]
                .current()
                .map_or("", |x| x.name())
        );
        match step {
            Some(Step::FitOut) => {
                self.home_upstairs(pi)?;
                note.push_str(
                    "; the ground floor closed, the household upstairs by their own door",
                );
            }
            Some(Step::Whole) => {
                // Whoever lives there now, not whoever did at the start.
                let (home, temp) = {
                    let p = &self.redevelop.projects[pi];
                    (p.home, p.temp)
                };
                match (self.household_at(home), temp) {
                    (Some(h), Some(t)) => {
                        let nh = self.move_household(
                            h,
                            t,
                            &format!("moved out while {name} is converted"),
                        );
                        let p = &mut self.redevelop.projects[pi];
                        p.household = Some(nh);
                        p.away = true;
                        note.push_str(&format!(
                            "; the house closed, the household moved to {}",
                            self.place(t).name
                        ));
                    }
                    (Some(h), None) => {
                        return Err(format!(
                            "the {} household live at {name} and have nowhere to go while it is shut",
                            self.surname_of(h)
                        ));
                    }
                    (None, _) => {
                        // Nobody to move: a home held for them is let go.
                        let p = &mut self.redevelop.projects[pi];
                        p.household = None;
                        p.temp = None;
                        note.push_str("; the house closed (nobody lives there)");
                    }
                }
            }
            _ => {}
        }
        let when = self.when(self.tick);
        let p = &mut self.redevelop.projects[pi];
        p.begun = true;
        p.on_site = true;
        p.wait = String::new();
        p.log.push(format!("{when}: {note}"));
        Ok(())
    }

    /// Whether the phase's last day could finish it: what it builds still
    /// fits. Checked before the last day is paid for.
    fn finish_check(&self, pi: usize) -> Result<(), String> {
        let p = &self.redevelop.projects[pi];
        let b = p.ask.building;
        match p.current().map(|x| x.step) {
            Some(Step::Extend) => self.extended_quad(b, p.ask.size_mm).map(|_| ()),
            Some(Step::Door) | Some(Step::Whole) if p.door.is_none() => {
                self.own_door_spot(b).map(|_| ())
            }
            _ => Ok(()),
        }
    }

    fn work_a_day(&mut self, pi: usize) {
        {
            let p = &self.redevelop.projects[pi];
            if p.current().is_some_and(|ph| p.days_done >= ph.days) {
                // Every day is worked and paid; only the finishing waits.
                self.finish_phase(pi);
                return;
            }
        }
        if self.redevelop.projects[pi]
            .current()
            .is_some_and(|ph| self.redevelop.projects[pi].days_done + 1 >= ph.days)
        {
            if let Err(why) = self.finish_check(pi) {
                self.project_wait(pi, format!("cannot finish: {why}"));
                return;
            }
        }
        let (labour, what, d, days, mat) = {
            let p = &self.redevelop.projects[pi];
            let Some(ph) = p.current() else {
                return;
            };
            (
                ph.labour_p(p.days_done),
                format!(
                    "{}, {} day {}",
                    self.buildings[p.ask.building.index()].name,
                    ph.name(),
                    p.days_done + 1
                ),
                p.days_done,
                ph.days,
                ph.materials_p(),
            )
        };
        let paid = match self.project_pay(pi, labour, &what) {
            Ok(x) => x,
            Err(why) => {
                self.project_wait(pi, why);
                return;
            }
        };
        {
            let p = &mut self.redevelop.projects[pi];
            p.labour_p += paid;
            p.crew_days += 1;
            p.days_done = d + 1;
            // Materials go in day by day, the last day taking the rest.
            let share = if d + 1 >= days {
                mat - mat * d as i64 / days.max(1) as i64
            } else {
                mat * (d as i64 + 1) / days as i64 - mat * d as i64 / days as i64
            };
            p.used_p += share;
            p.wait = String::new();
        }
        if d + 1 < days {
            return;
        }
        self.finish_phase(pi);
    }

    /// Every day of the phase is worked: it is finished, and the next one
    /// ordered, or it waits, saying why, with nothing more to pay.
    fn finish_phase(&mut self, pi: usize) {
        if let Err(why) = self.phase_done(pi) {
            self.redevelop.projects[pi].wait = format!("cannot finish: {why}");
            return;
        }
        let p = &mut self.redevelop.projects[pi];
        p.phase += 1;
        p.begun = false;
        p.on_site = false;
        p.due = None;
        p.days_done = 0;
        if p.phase as usize >= p.phases.len() {
            p.state = ProjState::Done;
            p.released_p = p.reserved_p - p.spent_p;
            p.ended_at = Some(self.tick);
            p.temp = None;
            p.wait = String::new();
            let b = p.ask.building;
            let label = p.ask.work.label();
            self.condition_note(b, format!("works finished: {label}"));
        } else {
            // The next phase's materials are ordered at once.
            self.phase_ready(pi);
        }
    }

    /// The phase's work is done: what it built comes into use.
    fn phase_done(&mut self, pi: usize) -> Result<(), String> {
        let (step, b) = {
            let p = &self.redevelop.projects[pi];
            (p.current().map(|x| x.step), p.ask.building)
        };
        let name = self.buildings[b.index()].name.clone();
        let note = match step {
            Some(Step::Extend) => {
                self.extend_now(pi)?;
                format!("{name} extended at the back; it sleeps one more")
            }
            Some(Step::Door) => {
                self.build_own_door(pi)?;
                "their own door and stair are in".to_string()
            }
            Some(Step::FitOut) => {
                self.open_shop(pi);
                format!("the shop below {name} is open")
            }
            Some(Step::Whole) => {
                self.build_own_door(pi)?;
                self.home_upstairs(pi)?;
                self.open_shop(pi);
                if self.redevelop.projects[pi].away {
                    self.household_back(pi, "moved back to the rooms above the new shop");
                }
                format!("the shop below {name} is open, the rooms above lived in")
            }
            None => return Ok(()),
        };
        let when = self.when(self.tick);
        self.redevelop.projects[pi]
            .log
            .push(format!("{when}: {note}"));
        Ok(())
    }

    fn extend_now(&mut self, pi: usize) -> Result<(), String> {
        let (b, size) = {
            let p = &self.redevelop.projects[pi];
            (p.ask.building, p.ask.size_mm)
        };
        let n = self.extended_quad(b, size)?;
        let fp = Footprint::from_corners(b, n);
        if let Some(f) = self.graph.footprints.iter_mut().find(|f| f.building == b) {
            *f = fp.clone();
        }
        // A bigger house may bring two villages within reach (Section 66).
        self.conurb_catch_up();
        if let Some(p) = self.placement.placed.iter_mut().find(|p| p.building == b) {
            p.corners = n.to_vec();
        } else if fp.turn.is_some() {
            let front = lerp(n[0], n[1], 1, 2);
            let face = crate::zoning::outward(&n);
            let i = self.placement.placed.partition_point(|p| p.building < b);
            self.placement.placed.insert(
                i,
                crate::placement::Placed {
                    building: b,
                    front,
                    face,
                    corners: n.to_vec(),
                },
            );
        }
        if let Some((zi, pi2)) = self.plot_of_building(b) {
            self.zoning.zones[zi].plots[pi2].house = n.to_vec();
        }
        match self.redevelop.rooms.iter_mut().find(|r| r.0 == b) {
            Some(r) => r.1 += 1,
            None => {
                let i = self.redevelop.rooms.partition_point(|r| r.0 < b);
                self.redevelop.rooms.insert(i, (b, 1));
            }
        }
        self.network_changed();
        Ok(())
    }

    /// A door of the household's own at the front, and a stair to a
    /// landing above it.
    fn build_own_door(&mut self, pi: usize) -> Result<(), String> {
        if self.redevelop.projects[pi].door.is_some() {
            return Ok(());
        }
        let (b, home) = {
            let p = &self.redevelop.projects[pi];
            (p.ask.building, p.home)
        };
        let at = self.own_door_spot(b)?;
        let name = self.buildings[b.index()].name.clone();
        let mut g = self.graph.clone();
        let fps = g.footprints.clone();
        let (e, q) = nearest_on_edges(&g, at, DOOR_REACH_MM, |k| k == EdgeKind::Street, &fps)
            .ok_or_else(|| format!("{name}: no street near enough for their own door"))?;
        let s = join_at(&mut g, e, q, "doorstep")?;
        let n = g.add_node(at, "own door");
        g.add_edge(n, s, EdgeKind::Footpath, &format!("{name} side path"));
        let up = g.add_node(PosMm::new(at.x, at.y, STOREY_MM), "floor 1 landing");
        g.add_timed_edge(
            n,
            up,
            EdgeKind::Stair,
            &format!("{name} stair"),
            STAIR_MM_PER_STOREY,
        );
        self.graph = g;
        let unit = self.place(home).unit;
        let mut ids = Vec::new();
        for (node, label) in [(n, "own door"), (up, "landing")] {
            let id = AccessId(self.accesses.len() as u32);
            self.accesses.push(AccessPoint {
                id,
                building: b,
                unit,
                kind: AccessKind::Residential,
                node,
                label: format!("{name} {label}"),
            });
            self.buildings[b.index()].accesses.push(id);
            ids.push(id);
        }
        self.redevelop.projects[pi].door = Some((ids[0], ids[1]));
        self.condition_note(
            b,
            "a door and stair of its own put in for the rooms above".into(),
        );
        self.network_changed();
        Ok(())
    }

    /// The household lives upstairs, by their own door.
    fn home_upstairs(&mut self, pi: usize) -> Result<(), String> {
        let (home, door) = {
            let p = &self.redevelop.projects[pi];
            (p.home, p.door)
        };
        let Some((_, landing)) = door else {
            return Err("their own door and stair are not built".into());
        };
        let node = self.accesses[landing.index()].node;
        let unit = self.place(home).unit;
        let pl = &mut self.places[home.index()];
        pl.access = landing;
        pl.node = node;
        self.units[unit.index()].floor = 1;
        self.network_changed();
        Ok(())
    }

    /// The household back on the ground floor, by the old front door.
    fn home_downstairs(&mut self, pi: usize) {
        let (home, access, node) = {
            let p = &self.redevelop.projects[pi];
            (p.home, p.old_access, p.old_node)
        };
        let unit = self.place(home).unit;
        let pl = &mut self.places[home.index()];
        pl.access = access;
        pl.node = node;
        self.units[unit.index()].floor = 0;
        self.network_changed();
    }

    fn household_back(&mut self, pi: usize, why: &str) {
        let (h, home) = {
            let p = &self.redevelop.projects[pi];
            (p.household, p.home)
        };
        if let Some(h) = h {
            if !self.households[h.index()].members.is_empty() {
                let nh = self.move_household(h, home, why);
                self.redevelop.projects[pi].household = Some(nh);
            }
        }
        let p = &mut self.redevelop.projects[pi];
        p.away = false;
        p.temp = None;
    }

    /// The ground floor opens as a shop: its own unit, place, staff, stock
    /// and business; the old front door is the shop's.
    fn open_shop(&mut self, pi: usize) {
        let (b, front, front_node) = {
            let p = &self.redevelop.projects[pi];
            (p.ask.building, p.old_access, p.old_node)
        };
        let Some(def) = self.find_def(SHOP_DEF) else {
            return;
        };
        let name = self.buildings[b.index()].name.clone();
        let uid = UnitId(self.units.len() as u32);
        self.units.push(Unit {
            id: uid,
            building: b,
            floor: 0,
            usage: UnitUse::Retail,
            label: "Shop".into(),
        });
        self.buildings[b.index()].units.push(uid);
        {
            let a = &mut self.accesses[front.index()];
            a.unit = uid;
            a.kind = AccessKind::Public;
            a.label = format!("{name} shop front");
        }
        // Goods in at the other end of the front, by a yard to the street.
        let q = self.house_quad(b).unwrap_or_default();
        let at = lerp(q[0], q[1], 85, 100);
        let mut g = self.graph.clone();
        let n = g.add_node(at, "goods-in");
        let fps = g.footprints.clone();
        if let Some((e, qq)) = nearest_on_edges(
            &g,
            at,
            DOOR_REACH_MM,
            |k| matches!(k, EdgeKind::Street | EdgeKind::ServiceLane | EdgeKind::Yard),
            &fps,
        ) {
            if let Ok(s) = join_at(&mut g, e, qq, "doorstep") {
                g.add_edge(n, s, EdgeKind::Yard, &format!("{name} yard"));
            }
        }
        self.graph = g;
        let goods = AccessId(self.accesses.len() as u32);
        self.accesses.push(AccessPoint {
            id: goods,
            building: b,
            unit: uid,
            kind: AccessKind::Service,
            node: n,
            label: format!("{name} goods-in"),
        });
        self.buildings[b.index()].accesses.push(goods);
        let pid = PlaceId(self.places.len() as u32);
        let pname = format!("{name} shop");
        self.places.push(Place {
            id: pid,
            name: pname.clone(),
            kind: PlaceKind::Shop,
            building: b,
            unit: uid,
            access: front,
            node: front_node,
        });
        let jobs: Vec<&crate::content::JobDef> = def.jobs.iter().filter(|j| j.unit == 0).collect();
        let sid = ShopId(self.shops.len() as u32);
        self.shops.push(Shop {
            id: sid,
            name: pname,
            place: pid,
            unit: uid,
            service_access: goods,
            shelf_units: 0,
            till_p: 0,
            price_p: if self.finance.enabled {
                crate::economy::OPENING_PRICE_P
            } else {
                240
            },
            opens: jobs
                .iter()
                .map(|j| j.start)
                .min()
                .unwrap_or(7 * ec_sim_core::TICKS_PER_HOUR),
            closes: jobs
                .iter()
                .map(|j| j.end)
                .max()
                .unwrap_or(19 * ec_sim_core::TICKS_PER_HOUR),
            sales_units: 0,
            unmet_visits: 0,
            last_unmet: None,
        });
        if def.opening_stock > 0 {
            self.shops[sid.index()].shelf_units = def.opening_stock;
            self.transfer(
                Ledger::Stock,
                Account::External,
                Account::Shelf(sid),
                def.opening_stock,
                "opening stock",
                None,
            );
        }
        let mut first = None;
        for j in &jobs {
            let id = JobId(self.jobs.len() as u32);
            first.get_or_insert(id);
            self.jobs.push(Job {
                id,
                place: pid,
                title: j.title.to_string(),
                holder: None,
                start_tod: j.start,
                end_tod: j.end,
                days: j.days,
            });
        }
        if self.finance.enabled {
            self.open_business(pid, BusinessKind::Shop, Some(sid), first);
        }
        self.condition_note(
            b,
            "its ground floor opened as a shop, the home above it".into(),
        );
        self.network_changed();
    }

    // ------------------------------------------------------------ reading

    /// The building panel's lines about works.
    pub fn project_lines(&self, b: BuildingId) -> Vec<String> {
        let mut v = Vec::new();
        for p in self
            .redevelop
            .projects
            .iter()
            .filter(|p| p.ask.building == b)
        {
            let state = match p.state {
                ProjState::Running => "under way",
                ProjState::Paused => "paused",
                ProjState::Done => "finished",
                ProjState::Cancelled => "cancelled",
            };
            v.push(format!("Works {}: {} ({state})", p.id, p.ask.work.label()));
            if p.active() {
                if let Some(ph) = p.current() {
                    v.push(format!(
                        " Phase {} of {}: {}, day {} of {}{}",
                        p.phase + 1,
                        p.phases.len(),
                        ph.name(),
                        p.days_done,
                        ph.days,
                        if p.begun { "" } else { " (not begun)" }
                    ));
                }
                if !p.wait.is_empty() {
                    v.push(format!(" {}", p.wait));
                }
                if p.begun {
                    match p.current().map(|x| x.step) {
                        Some(Step::FitOut) => v.push(
                            " Ground floor closed; the household upstairs by their own door".into(),
                        ),
                        Some(Step::Whole) if p.away => v.push(format!(
                            " House closed; the household living at {}",
                            p.temp
                                .map(|t| self.place(t).name.clone())
                                .unwrap_or_default()
                        )),
                        _ => {}
                    }
                }
            }
            if self.works.mode != WorksMode::Off {
                v.push(format!(
                    " Reserved {}, spent {} (materials {}, labour {}), materials used {}{}",
                    self.pounds_of_day(p.reserved_p),
                    self.pounds_of_day(p.spent_p),
                    self.pounds_of_day(p.materials_p),
                    self.pounds_of_day(p.labour_p),
                    self.pounds_of_day(p.used_p),
                    if p.active() {
                        String::new()
                    } else {
                        format!(
                            ", released {}, written off {}",
                            self.pounds_of_day(p.released_p),
                            self.pounds_of_day(p.left_over_p)
                        )
                    }
                ));
            }
        }
        v
    }

    /// Every project's one-line state, for the village panel.
    pub fn projects_lines(&self) -> Vec<String> {
        self.redevelop
            .projects
            .iter()
            .filter(|p| p.active())
            .map(|p| {
                format!(
                    "Works {} at {}: {}{}",
                    p.id,
                    self.buildings[p.ask.building.index()].name,
                    p.current().map_or("", |x| x.name()),
                    if p.wait.is_empty() {
                        format!(", day {}", p.days_done)
                    } else {
                        format!(", {}", p.wait)
                    }
                )
            })
            .collect()
    }

    pub(crate) fn redevelop_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        let mut on_site: Vec<Account> = Vec::new();
        for (i, p) in self.redevelop.projects.iter().enumerate() {
            let name = self
                .buildings
                .get(p.ask.building.index())
                .map_or("?".to_string(), |b| b.name.clone());
            if p.id as usize != i {
                v.push(format!("project {i} is listed as {}", p.id));
            }
            if p.spent_p != p.materials_p + p.labour_p {
                v.push(format!(
                    "works at {name}: spent is not materials and labour"
                ));
            }
            if p.used_p > p.materials_p {
                v.push(format!("works at {name}: more materials used than bought"));
            }
            if p.active() {
                if p.spent_p > p.reserved_p {
                    v.push(format!("works at {name}: spent more than reserved"));
                }
                if self
                    .redevelop
                    .projects
                    .iter()
                    .any(|q| q.id != p.id && q.active() && q.ask.building == p.ask.building)
                {
                    v.push(format!("{name} has two projects under way"));
                }
                if p.on_site {
                    if on_site.contains(&p.council) {
                        v.push(format!("one crew is on two sites ({name})"));
                    }
                    on_site.push(p.council);
                }
            } else if p.released_p + p.spent_p != p.reserved_p {
                v.push(format!(
                    "works at {name}: the reservation does not reconcile"
                ));
            }
            if p.away {
                let ok = p.temp.is_some()
                    && p.household.is_some_and(|h| {
                        self.households[h.index()].members.is_empty()
                            || Some(self.households[h.index()].home) == p.temp
                    });
                if !ok {
                    v.push(format!(
                        "the household moved out of {name} is not where it was moved"
                    ));
                }
            }
            if p.active() && p.begun && p.current().map(|x| x.step) == Some(Step::FitOut) {
                let up = p.door.map(|d| self.accesses[d.1.index()].node);
                if up != Some(self.place(p.home).node) {
                    v.push(format!(
                        "{name}'s home is not upstairs while its ground floor is closed"
                    ));
                }
            }
        }
        v
    }
}
