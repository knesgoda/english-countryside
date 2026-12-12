//! Water, sewers, power, gas and broadband (T-22 G2 part 1; SYS-07).
//!
//! With utilities on (`SetUtilities`, journal tag "utilities"; off in every
//! world made before this section, on in a new game) every street carries
//! the five networks under it: a water main, a sewer, a low-voltage cable,
//! a gas main and fibre. They are fed from the county at the boundary (the
//! county road's end), and each building takes its supply from the street
//! its front door opens onto. Mains stay where they are when a road is
//! stopped up (the companies keep their rights to apparatus under a
//! highway), so taking a road away cuts nobody off. A building no street
//! links back to the boundary has no supply at all.
//!
//! - **Demand and supply**: what the buildings draw (peak power after
//!   diversity, water and sewage a day) against the county supply's
//!   rating. The companies have a duty to supply and to connect, so when
//!   demand nears the rating the supply is reinforced (a second feeder) at
//!   no cost to the village; each reinforcement is recorded.
//! - **Faults**: water mains burst and power cables fail at rates drawn
//!   each night from the industry's own figures (mains repairs per
//!   kilometre; power interruptions per customer). A burst cuts the
//!   section's own buildings (valves shut either side) and any that then
//!   have no other way back to the supply; the power network runs radially,
//!   so a fault cuts everything fed through it. `BreakMain` breaks one on
//!   purpose (journal tag "breakmain"), for scenarios and tests.
//! - **Repair**: the company is told (a burst is seen in the street after a
//!   while; the power network knows at once), its crew gets going, drives
//!   the county road to the boundary and the village roads to the fault.
//!   A crew that cannot get in (the county road shut, or no open road to
//!   the fault) waits at the boundary and says why. A burst main is dug up
//!   and mended with the street closed; a cable fault is mended at the
//!   pillar without closing it.
//! - **Payments**: the Guaranteed Standards. Water: £50 to a household
//!   (£100 to a business) when supply is not back within 12 hours of the
//!   company being told, and the same again for each further 12 hours.
//!   Power: £100 to a household (£180 to a business) after 12 hours, and
//!   £45 (£40) for each further 12 hours.
//! - **What a cut does**: a shop, pub, post office, school, surgery or
//!   workshop without power or water shuts (no tills, lights, toilets or
//!   hand-washing), and people are turned away saying why; a school
//!   without either at 03:59:59, when the head decides and before families
//!   plan, stays shut all that day even if the supply comes back. A home
//!   without power on a heating day has no heating (its boiler needs power)
//!   and is cold; a home without water for two hours or more is hard to
//!   live in. Both take from the household's wellbeing.
//! - **Bills**: each household pays its water and sewerage, electricity,
//!   gas and broadband weekly, after rent and council tax, at this winter's
//!   prices and the regulator's typical use for its size. What it cannot
//!   pay is owed (no company cuts a home off: water cannot be by law, and
//!   is not here for energy either) and paid off first when it can.

use crate::model::*;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::rng::SimRng;
use ec_sim_core::time::{at, day_of, fmt_clock, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Tick};
use ec_sim_economy::ledger::Account;
use ec_sim_geography::graph::EdgeKind;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::Arc;

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;

// ------------------------------------------------------------- sources

/// Water mains repairs a year per 1,000 km of main: Wessex Water 147.1
/// (2021/22), South East Water 168.6 (2025/26); 150 used.
pub const MAINS_REPAIRS_PER_1000_KM: i64 = 150;
/// Power interruptions a year per 100 customers, in tenths: 37.6 (UK Power
/// Networks, 2023/24, weighted across its three areas, exceptional events
/// excluded). Faults are drawn so that each customer sees this many.
pub const POWER_CI_PER_100_TENTHS: i64 = 376;

/// How long after a burst the company is told (water in the street, then a
/// call): design call.
pub const WATER_TOLD: Tick = 30 * MIN;
/// The power network's control room sees a fault almost at once.
pub const POWER_TOLD: Tick = 5 * MIN;
/// The crew getting going once told (design calls).
pub const WATER_MOBILISE: Tick = 60 * MIN;
pub const POWER_MOBILISE: Tick = 30 * MIN;
/// A crew at the boundary that cannot get in tries again this often.
pub const RETRY: Tick = 15 * MIN;

/// Mending a burst main on site, minutes: most take three to six hours, one
/// in ten (a large main, deep or difficult ground) eight to sixteen
/// (design call).
pub const WATER_FIX_MIN: (i64, i64) = (180, 360);
pub const WATER_FIX_LONG_MIN: (i64, i64) = (480, 960);
pub const WATER_FIX_LONG_PER_10: u64 = 1;
/// Mending a cable fault, minutes (fuse or joint at the pillar, or
/// switching round it): design call so that the average interruption comes
/// near UK Power Networks' 29.0 minutes lost per customer over 0.376
/// interruptions, about 77 minutes.
pub const POWER_FIX_MIN: (i64, i64) = (10, 30);

/// Guaranteed Standards: the hours within which supply must be back.
pub const GS_HOURS: Tick = 12;
/// Water (from 2 July 2025, Defra): £50 to a household and £100 to a
/// business, and the same for each further 12 hours.
pub const WATER_GS_HOME_P: i64 = 5_000;
pub const WATER_GS_BUSINESS_P: i64 = 10_000;
/// Power (Ofgem, normal weather): £100 to a household after 12 hours and
/// £45 for each further 12; a business £180 and £40 (UK Power Networks).
pub const POWER_GS_HOME_P: (i64, i64) = (10_000, 4_500);
pub const POWER_GS_BUSINESS_P: (i64, i64) = (18_000, 4_000);

/// Water and sewerage, the average household bill for 2026-27 in England
/// and Wales (Water UK): £639 a year.
pub const WATER_BILL_P_YEAR: i64 = 63_900;
/// The energy price cap, 1 October to 31 December 2026, direct debit
/// (Ofgem): electricity 26.32 p/kWh and 54.83 p a day (no VAT on
/// electricity this winter); gas 7.97 p/kWh and 29.68 p a day. In
/// hundredths of a penny.
pub const ELEC_UNIT_CP: i64 = 2_632;
pub const ELEC_DAY_CP: i64 = 5_483;
pub const GAS_UNIT_CP: i64 = 797;
pub const GAS_DAY_CP: i64 = 2_968;
/// Typical use a year, low / medium / high (Ofgem's 2026 typical domestic
/// consumption values): electricity 1,600 / 2,500 / 3,800 kWh, gas 6,000 /
/// 9,500 / 14,000 kWh. Here by household size: one person low, two or
/// three medium, four or more high (design call).
pub const ELEC_KWH: [i64; 3] = [1_600, 2_500, 3_800];
pub const GAS_KWH: [i64; 3] = [6_000, 9_500, 14_000];
/// Broadband: £26 a month (a 500 Mbps tariff in MoneySavingExpert's June
/// 2026 survey of 47,000 tariffs).
pub const BROADBAND_P_MONTH: i64 = 2_600;

/// Peak demand after diversity, watts: a home in a building of one dwelling
/// 1.4 kW, in a building of several 1.0 kW (Electricity North West, EPD283
/// LV design manual: non-electric detached and small non-detached).
pub const HOME_ADMD_W: (i64, i64) = (1_400, 1_000);
/// Water used at home: 136.9 litres a person a day (England, 2025-26,
/// Environment Agency), in tenths of a litre; and everything else (shops,
/// offices, schools) 2,715 Ml/d against households' 8,283.
pub const PCC_DL: i64 = 1_369;
pub const NON_HOUSEHOLD_SHARE: (i64, i64) = (2_715, 8_283);
/// Sewage is about what is used (design call: 95%).
pub const SEWAGE_PCT: i64 = 95;
/// The county supply's rating when utilities come on, and each
/// reinforcement: one 11 kV feeder, 5 MW (design call); reinforced when
/// peak demand passes 80% of it.
pub const FEEDER_KW: i64 = 5_000;
pub const REINFORCE_AT_PCT: i64 = 80;

// ------------------------------------------------------------- records

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Default)]
pub enum Utility {
    #[default]
    Water,
    Sewer,
    Power,
    Gas,
    Broadband,
}
persist_unit_enum!(Utility { Water = 0, Sewer = 1, Power = 2, Gas = 3, Broadband = 4 });

pub const ALL: [Utility; 5] = [
    Utility::Water,
    Utility::Sewer,
    Utility::Power,
    Utility::Gas,
    Utility::Broadband,
];

impl Utility {
    pub fn name(self) -> &'static str {
        match self {
            Utility::Water => "water",
            Utility::Sewer => "sewer",
            Utility::Power => "power",
            Utility::Gas => "gas",
            Utility::Broadband => "broadband",
        }
    }
    /// What breaks, in words.
    pub fn fault_name(self) -> &'static str {
        match self {
            Utility::Water => "burst water main",
            Utility::Power => "power cable fault",
            Utility::Sewer => "sewer blockage",
            Utility::Gas => "gas leak",
            Utility::Broadband => "broadband fault",
        }
    }
    fn company(self) -> &'static str {
        match self {
            Utility::Water | Utility::Sewer => "the water company",
            Utility::Power => "the power network",
            Utility::Gas => "the gas network",
            Utility::Broadband => "the broadband network",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Stage {
    /// Broken; the company not yet told.
    #[default]
    Broken,
    /// Told; the crew getting going and on the county road.
    Called,
    /// The crew at the boundary (waiting, if it cannot get in).
    AtBoundary,
    /// Driving the village roads to the fault.
    Coming,
    /// On site, mending it.
    OnSite,
    /// Mended: supply back.
    Fixed,
}
persist_unit_enum!(Stage { Broken = 0, Called = 1, AtBoundary = 2, Coming = 3, OnSite = 4, Fixed = 5 });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fault {
    pub id: u32,
    pub utility: Utility,
    pub edge: EdgeId,
    /// When it broke.
    pub at: Tick,
    /// Broken on purpose (`BreakMain`), not drawn.
    pub scripted: bool,
    /// The buildings it cut off, in ID order.
    pub cut: Vec<BuildingId>,
    pub stage: Stage,
    /// Bumped at each stage, so that a stale step does nothing.
    pub step: u32,
    /// When the company was told.
    pub told: Tick,
    pub at_boundary: Option<Tick>,
    pub on_site: Option<Tick>,
    pub fixed: Option<Tick>,
    /// Time to mend it once on site (drawn when it broke).
    pub fix_ticks: Tick,
    /// The street closed while it is dug up.
    pub repair: Option<RepairId>,
    /// Why the crew is waiting, while it is.
    pub waiting: String,
    /// Guaranteed Standards payments: how many and how much.
    pub payments: u32,
    pub paid_p: i64,
}
persist_struct!(Fault {
    id,
    utility,
    edge,
    at,
    scripted,
    cut,
    stage,
    step,
    told,
    at_boundary,
    on_site,
    fixed,
    fix_ticks,
    repair,
    waiting,
    payments,
    paid_p
});

impl Fault {
    pub fn open(&self) -> bool {
        self.stage != Stage::Fixed
    }
    /// Minutes the supply was (or has been, by `now`) off.
    pub fn minutes_off(&self, now: Tick) -> i64 {
        (self.fixed.unwrap_or(now).saturating_sub(self.at) / MIN) as i64
    }
}

/// A household's bills: last week's, and what it owes.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct HouseholdBills {
    /// Last week's bills (pence): water, electricity, gas and broadband.
    pub billed_p: i64,
    /// Last week paid (current bills and debt).
    pub paid_p: i64,
    /// Owed to the companies now.
    pub owed_p: i64,
}
persist_struct!(HouseholdBills {
    billed_p,
    paid_p,
    owed_p
});

/// The supply's rating and its reinforcements.
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Supply {
    /// Feeders from the county (5 MW each).
    pub feeders: u32,
    /// When each feeder after the first was added, and the peak then (kW).
    pub reinforced: Vec<(Tick, i64)>,
    /// The highest peak demand seen (kW), and when.
    pub peak_kw: i64,
    pub peak_at: Tick,
}
persist_struct!(Supply {
    feeders,
    reinforced,
    peak_kw,
    peak_at
});

#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Utilities {
    pub on: bool,
    pub faults: Vec<Fault>,
    /// Open faults, by ID.
    pub open: Vec<u32>,
    /// The last day faults were drawn.
    pub drawn: u64,
    /// Each household's bills, by household.
    pub bills: Vec<HouseholdBills>,
    /// Totals since utilities came on: billed, paid, compensation paid.
    pub billed_p: i64,
    pub paid_p: i64,
    pub gs_paid_p: i64,
    pub supply: Supply,
    /// The day of the last morning call, and the schools without power or
    /// water then: shut all that day, whenever the supply comes back.
    pub morning: u64,
    pub shut_today: Vec<(PlaceId, String)>,
}
persist_struct!(Utilities {
    on,
    faults,
    open,
    drawn,
    bills,
    billed_p,
    paid_p,
    gs_paid_p,
    supply,
    morning,
    shut_today
});

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.utilities);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Utilities, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.utilities != Utilities::default()
}

/// Kinds of place that need a supply.
pub fn consumer(kind: PlaceKind) -> bool {
    !matches!(
        kind,
        PlaceKind::Gateway | PlaceKind::Region | PlaceKind::BusStop | PlaceKind::Field
    )
}

/// Kinds of place that shut without power or water.
pub fn shuts(kind: PlaceKind) -> bool {
    matches!(
        kind,
        PlaceKind::Shop
            | PlaceKind::Pub
            | PlaceKind::PostOffice
            | PlaceKind::School
            | PlaceKind::Surgery
            | PlaceKind::Workshop
    )
}

/// Peak demand after diversity of a place other than a home, watts (design
/// calls: a small shop, a village pub, a primary school and so on).
pub fn place_admd_w(kind: PlaceKind) -> i64 {
    match kind {
        PlaceKind::Shop => 10_000,
        PlaceKind::Pub => 15_000,
        PlaceKind::PostOffice => 8_000,
        PlaceKind::School => 60_000,
        PlaceKind::Surgery => 15_000,
        PlaceKind::Workshop => 10_000,
        PlaceKind::Depot => 5_000,
        PlaceKind::Church => 5_000,
        PlaceKind::Farm => 10_000,
        PlaceKind::FireStation => 10_000,
        PlaceKind::Station => 5_000,
        _ => 0,
    }
}

/// The networks as built: worked out from the streets and buildings, not
/// saved.
#[derive(Debug, Default)]
pub struct Network {
    /// Each building's street node (None: not a consumer, or no street).
    pub service: Vec<Option<NodeId>>,
    /// Nodes the mains reach from the county.
    pub reach: Vec<bool>,
    /// The power network's feeding tree: each node's edge back toward the
    /// county, and the nodes in the order they are fed.
    pub parent: Vec<Option<EdgeId>>,
    pub order: Vec<NodeId>,
    /// Buildings by street node.
    pub at_node: BTreeMap<NodeId, Vec<BuildingId>>,
    /// Main length (mm) and the street edges that carry mains.
    pub main_mm: i64,
    pub mains: Vec<EdgeId>,
    /// Power: buildings fed through each node (itself and beyond).
    pub fed_through: Vec<u32>,
    /// Each building's places; whether it needs a supply; whether it needs
    /// one and the mains do not reach it.
    pub places_of: Vec<Vec<PlaceId>>,
    pub consumer: Vec<bool>,
    pub unserved: Vec<bool>,
    pub any_unserved: bool,
    /// Edges that carry mains, by edge.
    pub main_edge: Vec<bool>,
}

fn is_main(k: EdgeKind) -> bool {
    k == EdgeKind::Street
}

/// Whether a removed edge was split to take a junction: its main is now
/// the two later edges of the same road meeting at a new node between its
/// ends. (A stopped-up road's edges have no such replacement, and keep
/// their mains.)
fn superseded(g: &ec_sim_geography::graph::Graph, e: &ec_sim_geography::graph::Edge) -> bool {
    if !e.removed {
        return false;
    }
    let slack = e.length_mm / 1_000 + 1_000;
    let half = |from: NodeId, x: &ec_sim_geography::graph::Edge| {
        x.id > e.id && x.kind == e.kind && x.road == e.road && x.other(from) != e.other(from)
    };
    g.adjacency[e.a.index()].iter().any(|x| {
        let ex = g.edge(*x);
        if !half(e.a, ex) {
            return false;
        }
        let m = ex.other(e.a);
        g.adjacency[m.index()].iter().any(|y| {
            let ey = g.edge(*y);
            ey.id != ex.id
                && ey.id > e.id
                && ey.kind == e.kind
                && ey.road == e.road
                && ey.other(m) == e.b
                && ex.length_mm + ey.length_mm <= e.length_mm + slack
        })
    })
}

impl Network {
    fn build(w: &World) -> Network {
        let g = &w.graph;
        let n = g.nodes.len();
        let main_edge: Vec<bool> = g
            .edges
            .iter()
            .map(|e| is_main(e.kind) && !superseded(g, e))
            .collect();
        let street_node = |x: NodeId| g.adjacency[x.index()].iter().any(|e| main_edge[e.index()]);
        // Each building's street: the nearest street node to any of its
        // doors along paths, stairs and yards (at most 500 m).
        let mut service = vec![None; w.buildings.len()];
        let mut places_of: Vec<Vec<PlaceId>> = vec![Vec::new(); w.buildings.len()];
        let mut consumer_b = vec![false; w.buildings.len()];
        for p in &w.places {
            if let Some(v) = places_of.get_mut(p.building.index()) {
                v.push(p.id);
                consumer_b[p.building.index()] |= consumer(p.kind);
            }
        }
        for b in &w.buildings {
            if !consumer_b[b.id.index()] {
                continue;
            }
            let starts: Vec<NodeId> = b
                .accesses
                .iter()
                .map(|a| w.accesses[a.index()].node)
                .collect();
            service[b.id.index()] = nearest_street(w, &starts, &street_node);
        }
        // The mains from the county, over every street (stopped-up ones
        // too), shortest first: the power network's feeding tree.
        let sources: Vec<NodeId> = w
            .places
            .iter()
            .filter(|p| p.kind == PlaceKind::Gateway)
            .map(|p| p.node)
            .collect();
        let mut dist = vec![i64::MAX; n];
        let mut parent = vec![None; n];
        let mut order = Vec::new();
        let mut heap = std::collections::BinaryHeap::new();
        for s in &sources {
            dist[s.index()] = 0;
            heap.push(std::cmp::Reverse((0i64, s.0)));
        }
        let mut done = vec![false; n];
        while let Some(std::cmp::Reverse((d, x))) = heap.pop() {
            let x = NodeId(x);
            if done[x.index()] {
                continue;
            }
            done[x.index()] = true;
            order.push(x);
            for e in &g.adjacency[x.index()] {
                let ed = g.edge(*e);
                if !main_edge[e.index()] {
                    continue;
                }
                let y = ed.other(x);
                let nd = d + ed.length_mm;
                if nd < dist[y.index()] {
                    dist[y.index()] = nd;
                    parent[y.index()] = Some(*e);
                    heap.push(std::cmp::Reverse((nd, y.0)));
                }
            }
        }
        let reach = done;
        let mut at_node: BTreeMap<NodeId, Vec<BuildingId>> = BTreeMap::new();
        for (i, s) in service.iter().enumerate() {
            if let Some(s) = s {
                at_node.entry(*s).or_default().push(BuildingId(i as u32));
            }
        }
        let mut fed_through = vec![0u32; n];
        for (s, bs) in &at_node {
            fed_through[s.index()] += bs.len() as u32;
        }
        for x in order.iter().rev() {
            if let Some(e) = parent[x.index()] {
                let p = g.edge(e).other(*x);
                fed_through[p.index()] += fed_through[x.index()];
            }
        }
        let mains: Vec<EdgeId> = g
            .edges
            .iter()
            .filter(|e| main_edge[e.id.index()] && (reach[e.a.index()] || reach[e.b.index()]))
            .map(|e| e.id)
            .collect();
        let main_mm = mains.iter().map(|e| g.edge(*e).length_mm).sum();
        let unserved: Vec<bool> = (0..w.buildings.len())
            .map(|i| consumer_b[i] && service[i].is_none_or(|s: NodeId| !reach[s.index()]))
            .collect();
        let any_unserved = unserved.iter().any(|x| *x);
        Network {
            service,
            reach,
            parent,
            order,
            at_node,
            main_mm,
            mains,
            fed_through,
            places_of,
            consumer: consumer_b,
            unserved,
            any_unserved,
            main_edge,
        }
    }

    /// Buildings a fault on `e` cuts off.
    pub fn cut_by(&self, w: &World, u: Utility, e: EdgeId) -> Vec<BuildingId> {
        let g = &w.graph;
        let ed = g.edge(e);
        let mut cut: BTreeSet<BuildingId> = BTreeSet::new();
        match u {
            Utility::Power => {
                // Radial: everything fed through the far end of a feeding
                // edge.
                let child = if self.parent[ed.b.index()] == Some(e) {
                    Some(ed.b)
                } else if self.parent[ed.a.index()] == Some(e) {
                    Some(ed.a)
                } else {
                    None
                };
                if let Some(c) = child {
                    let mut stack = vec![c];
                    let mut kids: BTreeMap<NodeId, Vec<NodeId>> = BTreeMap::new();
                    for x in &self.order {
                        if let Some(pe) = self.parent[x.index()] {
                            kids.entry(g.edge(pe).other(*x)).or_default().push(*x);
                        }
                    }
                    while let Some(x) = stack.pop() {
                        if let Some(bs) = self.at_node.get(&x) {
                            cut.extend(bs.iter().copied());
                        }
                        if let Some(k) = kids.get(&x) {
                            stack.extend(k.iter().copied());
                        }
                    }
                }
            }
            _ => {
                // Meshed: the section's own buildings (valves shut either
                // side), and any with no other way back.
                for x in [ed.a, ed.b] {
                    if let Some(bs) = self.at_node.get(&x) {
                        cut.extend(bs.iter().copied());
                    }
                }
                let n = g.nodes.len();
                let mut seen = vec![false; n];
                let mut q = VecDeque::new();
                for p in w.places.iter().filter(|p| p.kind == PlaceKind::Gateway) {
                    if !seen[p.node.index()] {
                        seen[p.node.index()] = true;
                        q.push_back(p.node);
                    }
                }
                while let Some(x) = q.pop_front() {
                    for f in &g.adjacency[x.index()] {
                        let fe = g.edge(*f);
                        if *f == e || !self.main_edge[f.index()] {
                            continue;
                        }
                        let y = fe.other(x);
                        if !seen[y.index()] {
                            seen[y.index()] = true;
                            q.push_back(y);
                        }
                    }
                }
                for (s, bs) in &self.at_node {
                    if self.reach[s.index()] && !seen[s.index()] {
                        cut.extend(bs.iter().copied());
                    }
                }
            }
        }
        cut.into_iter().collect()
    }

    /// Power: buildings a fault on `e` cuts (fed through its far end).
    fn power_cut_count(&self, w: &World, e: EdgeId) -> u32 {
        let ed = w.graph.edge(e);
        if self.parent[ed.b.index()] == Some(e) {
            self.fed_through[ed.b.index()]
        } else if self.parent[ed.a.index()] == Some(e) {
            self.fed_through[ed.a.index()]
        } else {
            0
        }
    }
}

/// The nearest node with a street to any of `starts`, along paths, stairs,
/// yards and lanes (not more than 500 m).
fn nearest_street(
    w: &World,
    starts: &[NodeId],
    street_node: &dyn Fn(NodeId) -> bool,
) -> Option<NodeId> {
    let g = &w.graph;
    let mut best: BTreeMap<NodeId, i64> = BTreeMap::new();
    let mut heap = std::collections::BinaryHeap::new();
    for s in starts {
        best.insert(*s, 0);
        heap.push(std::cmp::Reverse((0i64, s.0)));
    }
    while let Some(std::cmp::Reverse((d, x))) = heap.pop() {
        let x = NodeId(x);
        if best.get(&x).is_some_and(|b| *b < d) {
            continue;
        }
        if street_node(x) {
            return Some(x);
        }
        if d > 500_000 {
            continue;
        }
        for e in &g.adjacency[x.index()] {
            let ed = g.edge(*e);
            if ed.removed || is_main(ed.kind) {
                continue;
            }
            let y = ed.other(x);
            let nd = d + ed.length_mm;
            if best.get(&y).is_none_or(|b| nd < *b) {
                best.insert(y, nd);
                heap.push(std::cmp::Reverse((nd, y.0)));
            }
        }
    }
    None
}

/// Weekly bills for a household of `people`: water, electricity, gas,
/// broadband (pence).
pub fn weekly_bills(people: usize) -> [i64; 4] {
    let band = match people {
        0 | 1 => 0,
        2 | 3 => 1,
        _ => 2,
    };
    let week = |year_cp: i64| (year_cp * 7 / 365 + 50) / 100;
    [
        week(WATER_BILL_P_YEAR * 100),
        week(ELEC_KWH[band] * ELEC_UNIT_CP + 365 * ELEC_DAY_CP),
        week(GAS_KWH[band] * GAS_UNIT_CP + 365 * GAS_DAY_CP),
        week(BROADBAND_P_MONTH * 12 * 100),
    ]
}

/// What a supply guarantee pays after `hours_off` (from being told).
pub fn guarantee_p(u: Utility, home: bool, off: Tick) -> i64 {
    let limit = GS_HOURS * HOUR;
    if off <= limit {
        return 0;
    }
    let more = ((off - limit - 1) / limit) as i64;
    match (u, home) {
        (Utility::Water, true) => WATER_GS_HOME_P * (1 + more),
        (Utility::Water, false) => WATER_GS_BUSINESS_P * (1 + more),
        (Utility::Power, true) => POWER_GS_HOME_P.0 + POWER_GS_HOME_P.1 * more,
        (Utility::Power, false) => POWER_GS_BUSINESS_P.0 + POWER_GS_BUSINESS_P.1 * more,
        _ => 0,
    }
}

impl World {
    /// The networks as now built.
    pub fn utility_network(&self) -> Arc<Network> {
        self.utility_net
            .get_or_init(|| Arc::new(Network::build(self)))
            .clone()
    }

    /// Is building `b` without `u` now?
    pub fn supply_off(&self, b: BuildingId, u: Utility) -> bool {
        if !self.utilities.on {
            return false;
        }
        let net = self.utility_network();
        if !net.consumer.get(b.index()).copied().unwrap_or(false) {
            return false;
        }
        if net.unserved[b.index()] {
            return true;
        }
        self.utilities.open.iter().any(|id| {
            let f = &self.utilities.faults[*id as usize];
            f.utility == u && f.cut.binary_search(&b).is_ok()
        })
    }

    /// The open fault cutting `b` off from `u`, if any.
    pub fn fault_cutting(&self, b: BuildingId, u: Utility) -> Option<&Fault> {
        self.utilities
            .open
            .iter()
            .map(|id| &self.utilities.faults[*id as usize])
            .find(|f| f.utility == u && f.cut.binary_search(&b).is_ok())
    }

    /// A place that shuts while its building has no power or water.
    pub fn utility_shut(&self, place: PlaceId) -> bool {
        if !self.utilities.on {
            return false;
        }
        let p = self.place(place);
        if !shuts(p.kind) {
            return false;
        }
        let now = self.tick;
        if p.kind == PlaceKind::School && self.utilities.morning == day_of(now) {
            // The head's call before families plan holds all day; while
            // families plan, it stands either way.
            if self.utilities.shut_today.iter().any(|s| s.0 == place) {
                return true;
            }
            if now % TICKS_PER_DAY < crate::daily::PLAN_END {
                return false;
            }
        }
        if self.utilities.open.is_empty() && !self.utility_network().any_unserved {
            return false;
        }
        self.supply_off(p.building, Utility::Power) || self.supply_off(p.building, Utility::Water)
    }

    /// Before families plan the day: each school without power or water
    /// is shut all day.
    pub(crate) fn on_utility_morning(&mut self, day: u64) {
        if !self.utilities.on || self.utilities.morning >= day {
            return;
        }
        let mut shut = vec![];
        if !self.utilities.open.is_empty() || self.utility_network().any_unserved {
            for p in &self.places {
                if p.kind != PlaceKind::School {
                    continue;
                }
                let why: Vec<String> = [Utility::Power, Utility::Water]
                    .into_iter()
                    .filter(|u| self.supply_off(p.building, *u))
                    .map(|u| match self.fault_cutting(p.building, u) {
                        Some(f) => format!(
                            "no {} ({} on {})",
                            u.name(),
                            u.fault_name(),
                            self.graph.edge(f.edge).label
                        ),
                        None => format!("no {}", u.name()),
                    })
                    .collect();
                if !why.is_empty() {
                    shut.push((p.id, why.join(", ")));
                }
            }
        }
        self.utilities.morning = day;
        self.utilities.shut_today = shut.clone();
        for (s, why) in shut {
            let msg = format!("{} shut for the day: {why}", self.place(s).name);
            self.log(msg);
        }
    }

    /// Why `place` is shut for want of a supply.
    pub fn utility_shut_reason(&self, place: PlaceId) -> Option<String> {
        if !self.utility_shut(place) {
            return None;
        }
        let p = self.place(place);
        for u in [Utility::Power, Utility::Water] {
            if !self.supply_off(p.building, u) {
                continue;
            }
            return Some(match self.fault_cutting(p.building, u) {
                Some(f) => format!(
                    "{} is shut: no {} ({} on {})",
                    p.name,
                    u.name(),
                    u.fault_name(),
                    self.graph.edge(f.edge).label
                ),
                None => format!("{} is shut: no {} reaches it", p.name, u.name()),
            });
        }
        // Shut for the day though the supply is back.
        self.utilities
            .shut_today
            .iter()
            .find(|s| s.0 == place)
            .map(|s| format!("{} is shut today: {} this morning", p.name, s.1))
    }

    /// Seconds `b` was without `u` in [from, to): all of it if no main
    /// reaches it, else the time any fault had it cut (faults that cut it
    /// at once counted once).
    pub fn seconds_off(&self, b: BuildingId, u: Utility, from: Tick, to: Tick) -> Tick {
        if !self.utilities.on || to <= from {
            return 0;
        }
        let net = self.utility_network();
        if !net.consumer.get(b.index()).copied().unwrap_or(false) {
            return 0;
        }
        if net.unserved[b.index()] {
            return to - from;
        }
        let mut spans: Vec<(Tick, Tick)> = self
            .utilities
            .faults
            .iter()
            .filter(|f| f.utility == u && f.at < to && f.fixed.is_none_or(|x| x > from))
            .filter(|f| f.cut.binary_search(&b).is_ok())
            .map(|f| (f.at.max(from), f.fixed.unwrap_or(self.tick).min(to)))
            .filter(|(x, y)| y > x)
            .collect();
        spans.sort_unstable();
        let mut off = 0;
        let mut open: Option<(Tick, Tick)> = None;
        for (x, y) in spans {
            match open {
                Some((ox, oy)) if x <= oy => open = Some((ox, oy.max(y))),
                Some((ox, oy)) => {
                    off += oy - ox;
                    open = Some((x, y));
                }
                None => open = Some((x, y)),
            }
        }
        if let Some((ox, oy)) = open {
            off += oy - ox;
        }
        off
    }

    /// Wellbeing taken from a home's household by yesterday's cuts: cold
    /// without power on a heating day, and hard to live in without water,
    /// each for two hours or more.
    pub(crate) fn utility_home_score(&self, home: PlaceId, day: u64) -> i64 {
        if !self.utilities.on || day == 0 {
            return 0;
        }
        let (from, to) = (at(day, 0, 0), at(day + 1, 0, 0));
        let b = self.place(home).building;
        let mut s = 0;
        if crate::condition::heating_day(day)
            && self.seconds_off(b, Utility::Power, from, to) >= 2 * HOUR
        {
            s += crate::condition::COLD_SCORE;
        }
        if self.seconds_off(b, Utility::Water, from, to) >= 2 * HOUR {
            s += NO_WATER_SCORE;
        }
        s
    }

    // ----------------------------------------------------------- commands

    pub(crate) fn cmd_set_utilities(&mut self, on: bool) -> Result<String, String> {
        if self.utilities.on == on {
            return Ok(if on {
                "Utilities are already on".into()
            } else {
                "Utilities are already off".into()
            });
        }
        if !on && !self.utilities.open.is_empty() {
            return Err("a fault is being mended: wait for it".into());
        }
        self.utilities.on = on;
        if on {
            if self.utilities.supply.feeders == 0 {
                self.utilities.supply.feeders = 1;
            }
            let day = (day_of(self.tick) + 1).max(self.utilities.drawn + 1);
            self.schedule(at(day, 0, 0) + 30, Event::UtilityDraw { day });
            // Today's morning call, if it is still to come.
            let today = day_of(self.tick);
            let morning = at(today, 0, 0) + crate::daily::PLAN_BASE - 1;
            if self.tick <= morning && self.utilities.morning < today {
                self.schedule(morning, Event::UtilityMorning { day: today });
            }
            let net = self.utility_network();
            let served = net
                .service
                .iter()
                .filter(|s| s.is_some_and(|s| net.reach[s.index()]))
                .count();
            Ok(format!(
                "Utilities on: {served} buildings on the mains, {:.1} km of street mains",
                net.main_mm as f64 / 1e6
            ))
        } else {
            Ok("Utilities off".into())
        }
    }

    pub(crate) fn cmd_break_main(&mut self, u: Utility, e: EdgeId) -> Result<String, String> {
        if !self.utilities.on {
            return Err("utilities are off".into());
        }
        if !matches!(u, Utility::Water | Utility::Power) {
            return Err(format!(
                "only water mains and power cables break here, not {}",
                u.name()
            ));
        }
        let Some(ed) = self.graph.edges.get(e.index()) else {
            return Err("no such street".into());
        };
        let net = self.utility_network();
        if !net.mains.contains(&e) {
            return Err(format!("{} carries no mains", ed.label));
        }
        if self.utilities.open.iter().any(|id| {
            self.utilities.faults[*id as usize].edge == e
                && self.utilities.faults[*id as usize].utility == u
        }) {
            return Err(format!(
                "the {} on {} is already broken",
                u.name(),
                ed.label
            ));
        }
        let id = self.start_fault(u, e, true);
        let f = &self.utilities.faults[id as usize];
        Ok(format!(
            "{} on {}: {} buildings cut off",
            u.fault_name(),
            self.graph.edge(e).label,
            f.cut.len()
        ))
    }

    // ------------------------------------------------------------- faults

    /// Each night: which mains break today.
    pub(crate) fn on_utility_draw(&mut self, day: u64) {
        if !self.utilities.on || day <= self.utilities.drawn {
            return;
        }
        self.utilities.drawn = day;
        self.schedule(at(day + 1, 0, 0) + 30, Event::UtilityDraw { day: day + 1 });
        let morning = at(day, 0, 0) + crate::daily::PLAN_BASE - 1;
        if self.tick <= morning {
            self.schedule(morning, Event::UtilityMorning { day });
        }
        self.utility_reinforce();
        let net = self.utility_network();
        if net.mains.is_empty() || net.main_mm == 0 {
            return;
        }
        let year_days = ec_sim_folk::life::YEAR_DAYS as i64;
        // Expected faults today, in millionths: repairs per 1,000 km
        // (1e9 mm) a year, a villager year's worth each villager year.
        let water_ppm = MAINS_REPAIRS_PER_1000_KM * net.main_mm / 1_000 / year_days;
        // Power: customers x interruptions each / buildings each fault cuts.
        let customers: i64 = net
            .service
            .iter()
            .filter(|s| s.is_some_and(|s| net.reach[s.index()]))
            .count() as i64;
        let (mut cut_mm, mut all_mm) = (0i64, 0i64);
        for e in &net.mains {
            let l = self.graph.edge(*e).length_mm;
            cut_mm += l * net.power_cut_count(self, *e) as i64;
            all_mm += l;
        }
        // Power: each customer's interruptions a year x customers, over
        // the buildings a fault cuts on average (by length).
        let power_ppm = if cut_mm > 0 {
            (POWER_CI_PER_100_TENTHS as i128 * 1_000 * customers as i128 * all_mm as i128
                / cut_mm as i128
                / year_days as i128) as i64
        } else {
            0
        };
        for (u, ppm, salt) in [
            (Utility::Water, water_ppm, 0u64),
            (Utility::Power, power_ppm, 1),
        ] {
            let mut rng = SimRng::stream(self.seed, "mains", (day << 4) | salt);
            let mut n = ppm / 1_000_000;
            if (rng.below(1_000_000) as i64) < ppm % 1_000_000 {
                n += 1;
            }
            for _ in 0..n {
                // Where: along the mains, by length.
                let mut pick = rng.below(all_mm.max(1) as u64) as i64;
                let mut edge = net.mains[0];
                for e in &net.mains {
                    let l = self.graph.edge(*e).length_mm;
                    if pick < l {
                        edge = *e;
                        break;
                    }
                    pick -= l;
                }
                let t = at(day, 0, 0) + rng.below(TICKS_PER_DAY);
                self.schedule(t.max(self.tick), Event::UtilityBreak { utility: u, edge });
            }
        }
    }

    pub(crate) fn on_utility_break(&mut self, u: Utility, e: EdgeId) {
        if !self.utilities.on {
            return;
        }
        let dup = self.utilities.open.iter().any(|id| {
            let f = &self.utilities.faults[*id as usize];
            f.edge == e && f.utility == u
        });
        if !dup {
            self.start_fault(u, e, false);
        }
    }

    fn start_fault(&mut self, u: Utility, e: EdgeId, scripted: bool) -> u32 {
        let id = self.utilities.faults.len() as u32;
        let net = self.utility_network();
        let cut = net.cut_by(self, u, e);
        let mut rng = SimRng::stream(self.seed, "mainfix", ((id as u64) << 4) | u as u64);
        let fix_min = match u {
            Utility::Water => {
                if rng.below(10) < WATER_FIX_LONG_PER_10 {
                    rng.range(WATER_FIX_LONG_MIN.0, WATER_FIX_LONG_MIN.1)
                } else {
                    rng.range(WATER_FIX_MIN.0, WATER_FIX_MIN.1)
                }
            }
            _ => rng.range(POWER_FIX_MIN.0, POWER_FIX_MIN.1),
        };
        let told = self.tick
            + match u {
                Utility::Water => WATER_TOLD,
                _ => POWER_TOLD,
            };
        let n = cut.len();
        self.utilities.faults.push(Fault {
            id,
            utility: u,
            edge: e,
            at: self.tick,
            scripted,
            cut,
            stage: Stage::Broken,
            step: 0,
            told,
            at_boundary: None,
            on_site: None,
            fixed: None,
            fix_ticks: fix_min as Tick * MIN,
            repair: None,
            waiting: String::new(),
            payments: 0,
            paid_p: 0,
        });
        self.utilities.open.push(id);
        self.log(format!(
            "{} on {}: {n} buildings without {}",
            u.fault_name(),
            self.graph.edge(e).label,
            u.name()
        ));
        self.schedule(told, Event::UtilityStep { fault: id, step: 0 });
        id
    }

    fn fault_next(&mut self, id: u32, stage: Stage, t: Tick) {
        let f = &mut self.utilities.faults[id as usize];
        f.stage = stage;
        f.step += 1;
        let step = f.step;
        self.schedule(t, Event::UtilityStep { fault: id, step });
    }

    pub(crate) fn on_utility_step(&mut self, id: u32, step: u32) {
        let Some(f) = self.utilities.faults.get(id as usize) else {
            return;
        };
        if f.step != step || !f.open() {
            return;
        }
        let (u, stage, at_boundary, edge, fix) =
            (f.utility, f.stage, f.at_boundary, f.edge, f.fix_ticks);
        let now = self.tick;
        match stage {
            Stage::Broken => {
                // Told: the crew gets going and drives the county road.
                let ready =
                    now + match u {
                        Utility::Water => WATER_MOBILISE,
                        _ => POWER_MOBILISE,
                    } + crate::transport::REGION_LEG;
                self.fault_next(id, Stage::Called, ready);
            }
            Stage::Called | Stage::AtBoundary => {
                if at_boundary.is_none() {
                    self.utilities.faults[id as usize].at_boundary = Some(now);
                }
                match self.crew_way_in(id) {
                    Ok(drive) => {
                        self.utilities.faults[id as usize].waiting.clear();
                        self.fault_next(id, Stage::Coming, now + drive);
                    }
                    Err(why) => {
                        let f = &mut self.utilities.faults[id as usize];
                        if f.waiting != why {
                            let msg = format!("{} crew waits at the boundary: {why}", u.company());
                            f.waiting = why;
                            self.log(msg);
                        }
                        self.fault_next(id, Stage::AtBoundary, now + RETRY);
                    }
                }
            }
            Stage::Coming => {
                self.utilities.faults[id as usize].on_site = Some(now);
                let e = edge;
                // A burst main is dug up with the street closed.
                if u == Utility::Water {
                    let ed = self.graph.edge(e);
                    if !ed.removed && ed.closed_by.is_none() {
                        let rid = RepairId(self.repairs.len() as u32);
                        self.repairs.push(ec_sim_geography::repair::Repair {
                            id: rid,
                            label: "Water main repair".into(),
                            edge: e,
                            start: now,
                            end: now + fix,
                            state: ec_sim_geography::repair::RepairState::Scheduled,
                        });
                        self.schedule(now + fix, Event::RepairEnd { repair: rid });
                        self.on_repair_start(rid);
                        self.utilities.faults[id as usize].repair = Some(rid);
                    }
                }
                self.fault_next(id, Stage::OnSite, now + fix);
            }
            Stage::OnSite => self.fault_fixed(id),
            Stage::Fixed => {}
        }
    }

    /// The drive from the boundary to the fault, or why the crew cannot
    /// get in.
    fn crew_way_in(&mut self, id: u32) -> Result<Tick, String> {
        if let Some(why) = self.road_shut_why() {
            return Err(why);
        }
        let Some(gw) = self.gateway_place().map(|g| self.place(g).node) else {
            return Err("there is no road in from the county".into());
        };
        let e = self.utilities.faults[id as usize].edge;
        let ed = self.graph.edge(e).clone();
        let mut best: Option<i64> = None;
        for end in [ed.a, ed.b] {
            if let Ok(r) = self.graph.route(gw, end, crate::geo::Mode::Car) {
                best = Some(best.map_or(r.length_mm, |b| b.min(r.length_mm)));
            }
        }
        match best {
            Some(mm) => Ok(crate::fire::drive_ticks(mm).max(1)),
            None => Err(format!("no open road to {}", ed.label)),
        }
    }

    fn fault_fixed(&mut self, id: u32) {
        let now = self.tick;
        let f = self.utilities.faults[id as usize].clone();
        {
            let f = &mut self.utilities.faults[id as usize];
            f.stage = Stage::Fixed;
            f.fixed = Some(now);
            f.step += 1;
        }
        self.utilities.open.retain(|x| *x != id);
        // The Guaranteed Standards, from when the company was told.
        let off = now.saturating_sub(f.told);
        let (mut n, mut paid) = (0u32, 0i64);
        if guarantee_p(f.utility, true, off) > 0 {
            let why = match f.utility {
                Utility::Water => "water supply guarantee",
                _ => "power supply guarantee",
            };
            let net = self.utility_network();
            for b in &f.cut {
                let places: Vec<(PlaceId, PlaceKind)> = net.places_of[b.index()]
                    .iter()
                    .map(|p| (*p, self.place(*p).kind))
                    .collect();
                for (p, kind) in places {
                    let to = if kind == PlaceKind::Home {
                        self.household_at(p).map(Account::Household)
                    } else {
                        self.business_at(p).map(|bz| self.business_account(bz))
                    };
                    let Some(to) = to else { continue };
                    let amount = guarantee_p(f.utility, kind == PlaceKind::Home, off);
                    paid += self.move_money(Account::External, to, amount, why, None);
                    n += 1;
                }
            }
        }
        let f2 = &mut self.utilities.faults[id as usize];
        f2.payments = n;
        f2.paid_p = paid;
        self.utilities.gs_paid_p += paid;
        self.log(format!(
            "{} on {} mended: {} back after {} min{}",
            f.utility.fault_name(),
            self.graph.edge(f.edge).label,
            f.utility.name(),
            (now - f.at) / MIN,
            if n > 0 {
                format!(", {n} guarantee payments")
            } else {
                String::new()
            }
        ));
    }

    // ------------------------------------------------------- demand, supply

    /// Peak power demand after diversity (kW) of everything on the mains.
    pub fn power_demand_kw(&self) -> i64 {
        let net = self.utility_network();
        let mut w_total = 0;
        for b in &self.buildings {
            let Some(s) = net.service[b.id.index()] else {
                continue;
            };
            if !net.reach[s.index()] {
                continue;
            }
            let kinds: Vec<PlaceKind> = net.places_of[b.id.index()]
                .iter()
                .map(|p| self.place(*p).kind)
                .collect();
            let homes = kinds.iter().filter(|k| **k == PlaceKind::Home).count() as i64;
            let each = if homes == 1 {
                HOME_ADMD_W.0
            } else {
                HOME_ADMD_W.1
            };
            w_total += homes * each;
            w_total += kinds
                .iter()
                .filter(|k| **k != PlaceKind::Home)
                .map(|k| place_admd_w(*k))
                .sum::<i64>();
        }
        w_total / 1_000
    }

    /// Water used a day (litres) by the people living here and everything
    /// else; and sewage.
    pub fn water_demand_l(&self) -> (i64, i64) {
        let people = self
            .households
            .iter()
            .map(|h| h.members.len() as i64)
            .sum::<i64>();
        let home = people * PCC_DL / 10;
        let all = home + home * NON_HOUSEHOLD_SHARE.0 / NON_HOUSEHOLD_SHARE.1;
        (all, all * SEWAGE_PCT / 100)
    }

    /// The county supply's rating (kW).
    pub fn power_rating_kw(&self) -> i64 {
        self.utilities.supply.feeders as i64 * FEEDER_KW
    }

    /// Nightly: note the peak, and reinforce the supply when demand nears
    /// its rating (the network's duty to connect; no cost to the village).
    fn utility_reinforce(&mut self) {
        let kw = self.power_demand_kw();
        let now = self.tick;
        let s = &mut self.utilities.supply;
        if kw > s.peak_kw {
            s.peak_kw = kw;
            s.peak_at = now;
        }
        while kw * 100 > self.power_rating_kw() * REINFORCE_AT_PCT {
            let s = &mut self.utilities.supply;
            s.feeders += 1;
            s.reinforced.push((now, kw));
            let n = s.feeders;
            self.log(format!(
                "the power network reinforces the county supply: feeder {n} for a peak of {kw} kW"
            ));
        }
    }

    // --------------------------------------------------------------- bills

    /// Weekly, after rent and council tax: the household's bills, out of
    /// what is left (`spare`), debt first. Returns what it paid.
    pub(crate) fn utility_bills(&mut self, h: HouseholdId, spare: i64) -> i64 {
        if !self.utilities.on {
            return 0;
        }
        let people = self.households[h.index()].members.len();
        let bills = weekly_bills(people);
        let due: i64 = bills.iter().sum();
        if self.utilities.bills.len() <= h.index() {
            self.utilities
                .bills
                .resize(h.index() + 1, HouseholdBills::default());
        }
        let owed = self.utilities.bills[h.index()].owed_p;
        let pay = (owed + due).min(spare.max(0));
        let paid = if pay > 0 {
            self.move_money(
                Account::Household(h),
                Account::External,
                pay,
                "utility bills",
                None,
            )
        } else {
            0
        };
        let a = &mut self.utilities.bills[h.index()];
        a.billed_p = due;
        a.paid_p = paid;
        a.owed_p = owed + due - paid;
        self.utilities.billed_p += due;
        self.utilities.paid_p += paid;
        paid
    }

    /// What a household owes the companies.
    pub fn utility_owed(&self, h: HouseholdId) -> i64 {
        self.utilities.bills.get(h.index()).map_or(0, |a| a.owed_p)
    }

    // ---------------------------------------------------------- inspector

    /// A building's supply, in words.
    pub fn supply_lines(&self, b: BuildingId) -> Vec<String> {
        if !self.utilities.on {
            return vec![];
        }
        let net = self.utility_network();
        let Some(s) = net.service.get(b.index()).copied().flatten() else {
            return vec![];
        };
        if !net.reach[s.index()] {
            return vec!["Supply: no mains reach this building".into()];
        }
        let mut v = vec![];
        let off: Vec<&str> = ALL
            .iter()
            .filter(|u| self.supply_off(b, **u))
            .map(|u| u.name())
            .collect();
        if off.is_empty() {
            v.push(format!(
                "Supply: water, sewer, power, gas and broadband from {}",
                self.graph.node(s).label
            ));
        }
        for u in [Utility::Water, Utility::Power] {
            if let Some(f) = self.fault_cutting(b, u) {
                v.push(format!(
                    "No {} since {}: {} on {}; {}",
                    u.name(),
                    fmt_clock(f.at),
                    u.fault_name(),
                    self.graph.edge(f.edge).label,
                    self.fault_progress(f)
                ));
            }
        }
        v
    }

    /// Where the mending of a fault has got to.
    pub fn fault_progress(&self, f: &Fault) -> String {
        match f.stage {
            Stage::Broken => format!("{} not told yet", f.utility.company()),
            Stage::Called => format!("{}'s crew on the way", f.utility.company()),
            Stage::AtBoundary if !f.waiting.is_empty() => {
                format!("the crew waits at the boundary: {}", f.waiting)
            }
            Stage::AtBoundary | Stage::Coming => "the crew on the village roads".into(),
            Stage::OnSite => format!(
                "the crew mending it, back by about {}",
                fmt_clock(f.on_site.unwrap_or(self.tick) + f.fix_ticks)
            ),
            Stage::Fixed => format!("mended at {}", fmt_clock(f.fixed.unwrap_or(self.tick))),
        }
    }

    /// The village's utilities, in words.
    pub fn utility_lines(&self) -> Vec<String> {
        if !self.utilities.on {
            return vec![];
        }
        let net = self.utility_network();
        let served = net
            .service
            .iter()
            .filter(|s| s.is_some_and(|s| net.reach[s.index()]))
            .count();
        let (water, sewage) = self.water_demand_l();
        let mut v = vec![format!(
            "Utilities: {served} buildings on {:.1} km of street mains; power peak {} kW of {} kW; water {:.1} m3 a day, sewage {:.1} m3",
            net.main_mm as f64 / 1e6,
            self.power_demand_kw(),
            self.power_rating_kw(),
            water as f64 / 1e3,
            sewage as f64 / 1e3
        )];
        for id in &self.utilities.open {
            let f = &self.utilities.faults[*id as usize];
            v.push(format!(
                "{} on {} since {}: {} buildings without {}; {}",
                f.utility.fault_name(),
                self.graph.edge(f.edge).label,
                fmt_clock(f.at),
                f.cut.len(),
                f.utility.name(),
                self.fault_progress(f)
            ));
        }
        let owing = self.utilities.bills.iter().filter(|a| a.owed_p > 0).count();
        v.push(format!(
            "Bills: {} billed, {} paid since utilities came on; {owing} households owe the companies; guarantee payments {}",
            self.money_of_day(self.utilities.billed_p),
            self.money_of_day(self.utilities.paid_p),
            self.money_of_day(self.utilities.gs_paid_p)
        ));
        v
    }
}

/// Wellbeing taken by a home without water for two hours or more in a day
/// (thousandths; design call, two thirds of a cold home's).
pub const NO_WATER_SCORE: i64 = -100;
