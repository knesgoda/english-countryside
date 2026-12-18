//! Public works and what they cost the parish (SYS-09 municipal ledger,
//! SYS-16 modes; G1 decision 3: "Building costs money from G2, once the
//! parish has a budget: public works are paid by the parish; Creative stays
//! free").
//!
//! **Modes** (`SetPublicWorks`). Off, as every world made before this
//! section and every frozen fixture is: building costs nothing and nothing
//! is recorded. **Management**: the parish pays for its public works from
//! its own account, and a work it cannot afford is refused with the reason
//! before anything is built (no debt yet: borrowing is GP-039). The first
//! time a parish goes over to Management the county can give it a one-off
//! start-up grant. **Creative**: every work is priced and recorded the same
//! way, and an explicit Creative subsidy pays for it, so the player never
//! pays and the ledger still reconciles (SYS-16: "Unlimited, explicit
//! subsidy").
//!
//! **What the parish pays for**: roads, lanes and footpaths by length and
//! kind, bridges by deck area, zebra and signal-controlled crossings,
//! traffic lights at a junction, and the public buildings (village school,
//! doctors' surgery, bus stop). Homes, shops, the pub, workshops, yards and
//! farmyards are built by others, at no cost to the parish; their builders
//! pay the parish an infrastructure levy on new homes and shop floors (the
//! Community Infrastructure Levy at Cotswold District's 2025 rates).
//!
//! **Prices** (2024 to 2026 published figures; sources in
//! `docs/sections/sys09_public_works.md`):
//! - street (7.3 m carriageway, a 2 m footway each side, lighting): £809 a
//!   metre; service lane (3.5 m, lighting): £364; footpath (2 m): £124
//!   (Glasgow City Council's road bond rates for 2026/27);
//! - bridge deck: £3,000 a square metre of deck (provisional: Kent's 2017
//!   cost plan for a six-span road viaduct comes to about £2,000, put up by
//!   half for prices since), for a road's full width; the ramps up to it are
//!   priced as road;
//! - zebra crossing £59,000 (the middle of Cambridgeshire's £48,000 to
//!   £70,000); signal-controlled crossing £125,000 (Cambridgeshire's
//!   puffin or toucan, from); traffic lights at a junction £216,150 (a
//!   Wigan signal scheme's budget, 2024);
//! - village school £3,887 a square metre of floor (the National School
//!   Delivery Benchmarking 2025 median for new primary schools); doctors'
//!   surgery £3,740 (BCIS health centres median, 2024, as used by NHS
//!   Hampshire and Isle of Wight); bus stop with shelter £15,000
//!   (Hampshire's grant ceiling for a new shelter);
//! - levy: £98.36 a square metre of new home, £73.77 of shop floor,
//!   nothing on other buildings (Cotswold District Council's indexed CIL
//!   rates for 2025). All of it goes to the parish here: the parish stands
//!   for the whole local council until councils are split.
//!
//! **Fitted stays fitted.** Lights switched off, or a crossing set back to
//! unmarked, keep their poles and markings: putting them back costs
//! nothing. That holds for hardware put in before works were priced too
//! (it is remembered when works are switched on). Removing a road refunds
//! nothing and costs nothing.

use crate::content::BuildingDef;
use crate::geo::{CrossingKind, EdgeKind, Graph};
use crate::model::*;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, PosMm, Tick};

/// Who pays for public works.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum WorksMode {
    /// Building costs nothing and nothing is recorded (worlds made before
    /// this section, the frozen fixtures).
    #[default]
    Off,
    /// Priced and recorded; an explicit Creative subsidy pays.
    Creative,
    /// The parish pays from its own account, or the work is refused.
    Management,
}
persist_unit_enum!(WorksMode { Off = 0, Creative = 1, Management = 2 });

impl WorksMode {
    pub fn label(self) -> &'static str {
        match self {
            WorksMode::Off => "off",
            WorksMode::Creative => "Creative",
            WorksMode::Management => "Management",
        }
    }
}

/// Roads by length (pence a metre).
pub const STREET_P_PER_M: i64 = 80_900;
pub const LANE_P_PER_M: i64 = 36_400;
pub const FOOTPATH_P_PER_M: i64 = 12_400;
/// Bridge deck (pence a square metre) and the deck's width by kind (mm).
pub const DECK_P_PER_M2: i64 = 300_000;
pub const STREET_DECK_MM: i64 = 11_300;
pub const LANE_DECK_MM: i64 = 3_500;
pub const FOOTPATH_DECK_MM: i64 = 2_000;
/// Crossings and lights (pence).
pub const ZEBRA_P: i64 = 5_900_000;
pub const SIGNAL_CROSSING_P: i64 = 12_500_000;
pub const JUNCTION_LIGHTS_P: i64 = 21_615_000;
/// Public buildings (pence a square metre of floor; a bus stop whole).
pub const SCHOOL_P_PER_M2: i64 = 388_700;
pub const SURGERY_P_PER_M2: i64 = 374_000;
pub const BUS_STOP_P: i64 = 1_500_000;
/// Infrastructure levy on new floor (pence a square metre).
pub const LEVY_HOME_P_PER_M2: i64 = 9_836;
pub const LEVY_SHOP_P_PER_M2: i64 = 7_377;
/// The county's start-up grant to a new parish going over to Management
/// (pence): a game figure, about what a first street, a school, a surgery
/// and a bus stop cost (a G2 balance question).
pub const START_GRANT_P: i64 = 300_000_000;

/// The parish's public works money for a period.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WorksBook {
    /// Paid for public works.
    pub spent_p: i64,
    /// Of that, paid by the Creative subsidy.
    pub subsidy_p: i64,
    /// Infrastructure levy paid in by the builders of homes and shops.
    pub levy_p: i64,
    /// Grants from the county.
    pub grant_p: i64,
}
persist_struct!(WorksBook {
    spent_p,
    subsidy_p,
    levy_p,
    grant_p
});

/// One piece of public works paid for, or one levy paid in.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    pub at: Tick,
    pub what: String,
    /// Paid out (a work) or, for a levy, paid in.
    pub p: i64,
    pub levy: bool,
    pub subsidised: bool,
}
persist_struct!(Project {
    at,
    what,
    p,
    levy,
    subsidised
});

/// A crossing's fitted hardware: bit 0 zebra, bit 1 signals.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fitted {
    pub crossing: CrossingId,
    pub kinds: u32,
}
persist_struct!(Fitted { crossing, kinds });

/// All public works state. Default (no `works` chunk) until a world turns
/// it on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Works {
    pub mode: WorksMode,
    /// The start-up grant has been paid.
    pub granted: bool,
    pub week: WorksBook,
    pub last_week: WorksBook,
    /// Everything since works were turned on, this week included.
    pub total: WorksBook,
    pub projects: Vec<Project>,
    /// Junctions with traffic lights fitted (on or off now).
    pub lit: Vec<JunctionId>,
    pub fitted: Vec<Fitted>,
}
persist_struct!(Works {
    mode,
    granted,
    week,
    last_week,
    total,
    projects,
    lit,
    fitted
});

impl Works {
    fn fit_lights(&mut self, j: JunctionId) {
        if !self.lit.contains(&j) {
            self.lit.push(j);
        }
    }

    fn fit_crossing(&mut self, x: CrossingId, bit: u32) {
        match self.fitted.iter_mut().find(|f| f.crossing == x) {
            Some(f) => f.kinds |= bit,
            None => self.fitted.push(Fitted {
                crossing: x,
                kinds: bit,
            }),
        }
    }
}

/// The price of a command before it is carried out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Quote {
    /// What it is, for the ledger and the books ("Road 3, 120 m of street").
    pub what: String,
    pub p: i64,
    /// Hardware fitted by it, to remember.
    pub lights: Option<JunctionId>,
    pub crossings: Vec<(CrossingId, u32)>,
    /// The council that pays: the one for the village where it is built.
    pub payer: Account,
    /// A government grant toward it (GP-040), in Management.
    pub grant: Option<crate::grants::GrantOffer>,
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.works);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Works, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.works != Works::default()
}

/// The part of a command's message about its cost ("" if none).
pub fn tail(msg: &str) -> &str {
    msg.find("; public works ")
        .or_else(|| msg.find("; levy "))
        .map_or("", |i| &msg[i..])
}

/// Money for people: "£2,500,000" or "£14,163.84".
pub fn pounds(p: i64) -> String {
    let sign = if p < 0 { "-" } else { "" };
    let a = p.abs();
    let whole = (a / 100).to_string();
    let mut out = String::new();
    for (i, ch) in whole.chars().enumerate() {
        if i > 0 && (whole.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    if a % 100 == 0 {
        format!("{sign}£{out}")
    } else {
        format!("{sign}£{out}.{:02}", a % 100)
    }
}

fn kind_bit(k: CrossingKind) -> u32 {
    match k {
        CrossingKind::Unmarked => 0,
        CrossingKind::Zebra => 1,
        CrossingKind::Signal => 2,
    }
}

/// Pence for `len_mm` at `p_per_m`.
fn per_m(len_mm: i64, p_per_m: i64) -> i64 {
    ((len_mm as i128 * p_per_m as i128) / 1000) as i64
}

/// Pence for `area_mm2` at `p_per_m2`.
fn per_m2(area_mm2: i64, p_per_m2: i64) -> i64 {
    ((area_mm2 as i128 * p_per_m2 as i128) / 1_000_000) as i64
}

/// Whole metres, for the books.
fn metres(mm: i64) -> i64 {
    (mm + 500) / 1000
}

/// Storeys of a building: its highest unit's floor, and two for a house
/// (dwellings on the ground floor only).
pub fn storeys(def: &BuildingDef) -> u32 {
    let top = def.units.iter().map(|u| u.floor).max().unwrap_or(0) + 1;
    let house = top == 1 && def.units.iter().all(|u| u.usage == UnitUse::Dwelling);
    if house {
        2
    } else {
        top
    }
}

/// Floor area by use (mm²): homes, shop floor, other. Each floor's units
/// share the footprint; a floor with no unit of its own (a house's upstairs)
/// belongs to the units of the floor below.
pub fn floor_areas(def: &BuildingDef) -> (i64, i64, i64) {
    let foot = def.width_mm * def.depth_mm;
    let (mut homes, mut shops, mut other) = (0, 0, 0);
    let mut below: Vec<UnitUse> = Vec::new();
    for f in 0..storeys(def) {
        let on: Vec<UnitUse> = def
            .units
            .iter()
            .filter(|u| u.floor == f)
            .map(|u| u.usage)
            .collect();
        let on = if on.is_empty() { below.clone() } else { on };
        if on.is_empty() {
            other += foot;
            continue;
        }
        let share = foot / on.len() as i64;
        for u in &on {
            match u {
                UnitUse::Dwelling => homes += share,
                UnitUse::Retail => shops += share,
                _ => other += share,
            }
        }
        below = on;
    }
    (homes, shops, other)
}

/// A public building's price (pence), or None for one built by others.
pub fn building_price(def: &BuildingDef) -> Option<i64> {
    let kinds: Vec<PlaceKind> = def.units.iter().map(|u| u.place).collect();
    let floor = def.width_mm * def.depth_mm * storeys(def) as i64;
    if kinds.contains(&PlaceKind::School) {
        Some(per_m2(floor, SCHOOL_P_PER_M2))
    } else if kinds.contains(&PlaceKind::Surgery) {
        Some(per_m2(floor, SURGERY_P_PER_M2))
    } else if kinds.contains(&PlaceKind::BusStop) {
        Some(BUS_STOP_P)
    } else if kinds.contains(&PlaceKind::FireStation) {
        // The building at the surgery's rate (a small public building of
        // the same kind of build: a stand-in), and its fire engine.
        Some(per_m2(floor, SURGERY_P_PER_M2) + crate::fire::ENGINE_P)
    } else {
        None
    }
}

/// The infrastructure levy on a building built by others (pence).
pub fn building_levy(def: &BuildingDef) -> i64 {
    if building_price(def).is_some() {
        return 0;
    }
    let (homes, shops, _) = floor_areas(def);
    per_m2(homes, LEVY_HOME_P_PER_M2) + per_m2(shops, LEVY_SHOP_P_PER_M2)
}

/// The price of road `rid` as laid out on `g` (pence), and what it is.
pub fn road_price(g: &Graph, rid: RoadId, name: &str) -> (i64, String) {
    let (mut road_mm, mut deck_mm, mut p) = (0i64, 0i64, 0i64);
    let mut kind = EdgeKind::Street;
    for e in g.edges.iter().filter(|e| !e.removed && e.road == Some(rid)) {
        kind = e.kind;
        let (za, zb) = (g.node(e.a).pos.z, g.node(e.b).pos.z);
        let on_deck =
            za >= crate::construction::BRIDGE_Z_MM && zb >= crate::construction::BRIDGE_Z_MM;
        if on_deck {
            let width = match e.kind {
                EdgeKind::Street => STREET_DECK_MM,
                EdgeKind::ServiceLane => LANE_DECK_MM,
                _ => FOOTPATH_DECK_MM,
            };
            deck_mm += e.length_mm;
            p += per_m2(e.length_mm * width, DECK_P_PER_M2);
        } else {
            road_mm += e.length_mm;
            p += per_m(
                e.length_mm,
                match e.kind {
                    EdgeKind::Street => STREET_P_PER_M,
                    EdgeKind::ServiceLane => LANE_P_PER_M,
                    _ => FOOTPATH_P_PER_M,
                },
            );
        }
    }
    let kind_word = match kind {
        EdgeKind::Street => "street",
        EdgeKind::ServiceLane => "service lane",
        _ => "footpath",
    };
    let mut what = format!("{name}, {} m of {kind_word}", metres(road_mm));
    if deck_mm > 0 {
        what.push_str(&format!(" and {} m of bridge", metres(deck_mm)));
    }
    (p, what)
}

impl World {
    /// The price of a command, if it is public works and works are on.
    /// None for anything free (or a command that will fail anyway).
    pub fn works_quote(&self, c: &Command) -> Option<Quote> {
        let mut q = self.works_quote_base(c)?;
        q.grant = self.grant_offer(c, &q);
        Some(q)
    }

    fn works_quote_base(&self, c: &Command) -> Option<Quote> {
        if self.works.mode == WorksMode::Off {
            return None;
        }
        match c {
            Command::BuildRoad {
                a,
                b,
                kind,
                bend,
                raised,
            } => {
                let mut g = self.graph.clone();
                let rid = RoadId(self.roads.len() as u32);
                self.plan_road(&mut g, *a, *b, *kind, *bend, *raised, rid)
                    .ok()?;
                let name = self.road_name(*kind);
                let (p, what) = road_price(&g, rid, &name);
                let mid = PosMm::new((a.x + b.x) / 2, (a.y + b.y) / 2, 0);
                Some(Quote {
                    what,
                    p,
                    lights: None,
                    crossings: vec![],
                    payer: self.council_at(mid),
                    grant: None,
                })
            }
            Command::BuildCastle { .. } | Command::AddCastlePiece { .. } => self.castle_quote(c),
            Command::ShapeGround { .. } => self.ground_quote(c),
            Command::PaintBuilding { .. } => self.paint_quote(c),
            Command::Demolish { .. } | Command::ClearArea { .. } => self.demolition_quote(c),
            Command::ReplaceBuildings { .. } => self.replace_quote(c),
            Command::DesignRoad { .. } => self.design_quote(c),
            Command::PlaceProp { .. } | Command::MoveProp { .. } | Command::RemoveProp { .. } => {
                self.props_quote(c)
            }
            Command::PropLine { .. } => self.prop_line_quote(c),
            Command::PaintGround { .. } => self.paint_ground_quote(c),
            Command::AddModule { .. } | Command::RemoveModule { .. } => self.module_quote(c),
            Command::HedgehogGap { .. } | Command::FenceGardens { .. } => self.hog_quote(c),
            Command::PlaceBuilding { .. }
            | Command::PlaceBuildingAt { .. }
            | Command::PlaceBuildingFree { .. } => {
                let (def, pose) = crate::construction::placing(c)?;
                let d = self.find_def(def)?;
                let p = building_price(&d)?;
                let fp = pose.ok()?.footprint(&d, ec_sim_core::ids::BuildingId(0));
                let mid = PosMm::new((fp.min.x + fp.max.x) / 2, (fp.min.y + fp.max.y) / 2, 0);
                Some(Quote {
                    what: d.name.to_string(),
                    p,
                    lights: None,
                    crossings: vec![],
                    payer: self.council_at(mid),
                    grant: None,
                })
            }
            Command::SetCrossing { crossing, kind } => {
                let x = self
                    .junctions
                    .crossings
                    .get(crossing.index())
                    .filter(|x| !x.removed)?;
                let bit = kind_bit(*kind);
                let had = self
                    .works
                    .fitted
                    .iter()
                    .find(|f| f.crossing == *crossing)
                    .map_or(0, |f| f.kinds);
                if bit == 0 || had & bit != 0 || x.kind == *kind {
                    return None;
                }
                let (p, word) = if *kind == CrossingKind::Zebra {
                    (ZEBRA_P, "zebra crossing")
                } else {
                    (SIGNAL_CROSSING_P, "signal-controlled crossing")
                };
                Some(Quote {
                    what: format!("{word} at {}", self.junction_name(x.junction)),
                    p,
                    lights: None,
                    crossings: vec![(*crossing, bit)],
                    payer: self.council_at_junction(x.junction),
                    grant: None,
                })
            }
            Command::BuildFloodDefence {
                kind,
                points,
                crest_mm,
            } => {
                let d = self.plan_defence(*kind, points, *crest_mm).ok()?;
                Some(Quote {
                    what: World::defence_what(&d),
                    p: d.price_p,
                    lights: None,
                    crossings: vec![],
                    payer: self.council_at(points[0]),
                    grant: None,
                })
            }
            Command::FitFloodGuards { building } => {
                let n = self.guards_wanted(*building).len() as i64;
                if n == 0 {
                    return None;
                }
                let name = &self.buildings.get(building.index())?.name;
                Some(Quote {
                    what: format!("flood guards for {name}"),
                    p: n * crate::defences::guards_price_p(),
                    lights: None,
                    crossings: vec![],
                    payer: self.council_of_building(*building),
                    grant: None,
                })
            }
            Command::BuyCouncilHomes { building } => {
                let (n, p) = self.council_homes_price(*building)?;
                let name = &self.buildings.get(building.index())?.name;
                Some(Quote {
                    what: format!(
                        "{n} home{} at {name} for social rent",
                        if n == 1 { "" } else { "s" }
                    ),
                    p,
                    lights: None,
                    crossings: vec![],
                    payer: self.council_of_building(*building),
                    grant: None,
                })
            }
            Command::SetJunctionLights { junction, on: true } => {
                // Not a junction: no quote, and the command itself says why.
                self.junctions
                    .junctions
                    .get(junction.index())
                    .filter(|x| !x.removed)?;
                if self.works.lit.contains(junction) || self.traffic.lights(*junction).is_some() {
                    return None;
                }
                Some(Quote {
                    what: format!("traffic lights at {}", self.junction_name(*junction)),
                    p: JUNCTION_LIGHTS_P,
                    lights: Some(*junction),
                    crossings: vec![],
                    payer: self.council_at_junction(*junction),
                    grant: None,
                })
            }
            Command::EditJunction { plan } => self.plan_quote(plan),
            _ => None,
        }
    }

    /// The price of a junction plan: the lights and crossings it newly puts
    /// in that were never fitted there (fitted stays fitted).
    fn plan_quote(&self, plan: &crate::jedit::JunctionPlan) -> Option<Quote> {
        let j = plan.junction;
        let cur = self.junction_plan(j)?;
        let mut p = 0;
        let mut what: Vec<String> = Vec::new();
        let mut lights = None;
        if plan.lights
            && !cur.lights
            && !self.works.lit.contains(&j)
            && self.traffic.lights(j).is_none()
        {
            p += JUNCTION_LIGHTS_P;
            lights = Some(j);
            what.push("traffic lights".into());
        }
        let mut crossings = Vec::new();
        let (mut zebras, mut signals) = (0, 0);
        for (a, b) in cur.crossings.iter().zip(&plan.crossings) {
            if a.crossing != b.crossing || a.kind == b.kind {
                continue;
            }
            let bit = kind_bit(b.kind);
            let had = self
                .works
                .fitted
                .iter()
                .find(|f| f.crossing == b.crossing)
                .map_or(0, |f| f.kinds);
            if bit == 0 || had & bit != 0 {
                continue;
            }
            if b.kind == CrossingKind::Zebra {
                p += ZEBRA_P;
                zebras += 1;
            } else {
                p += SIGNAL_CROSSING_P;
                signals += 1;
            }
            crossings.push((b.crossing, bit));
        }
        let count = |n: u32, one: &str, many: &str| match n {
            0 => None,
            1 => Some(format!("a {one}")),
            n => Some(format!("{n} {many}")),
        };
        what.extend(count(zebras, "zebra crossing", "zebra crossings"));
        what.extend(count(
            signals,
            "signal-controlled crossing",
            "signal-controlled crossings",
        ));
        if p == 0 {
            return None;
        }
        Some(Quote {
            what: format!("{} at {}", what.join(" and "), self.junction_name(j)),
            p,
            lights,
            crossings,
            payer: self.council_at_junction(j),
            grant: None,
        })
    }

    /// "the junction of Road 1 and Road 2"
    pub fn junction_name(&self, j: JunctionId) -> String {
        let Some(jn) = self.junctions.junctions.get(j.index()) else {
            return format!("{j}");
        };
        let mut names: Vec<String> = Vec::new();
        for a in &jn.approaches {
            let n = self.approach_name(*a);
            if !names.contains(&n) {
                names.push(n);
            }
        }
        names.sort();
        match names.split_last() {
            None => format!("{j}"),
            Some((last, [])) => format!("the end of {last}"),
            Some((last, rest)) => format!("the junction of {} and {last}", rest.join(", ")),
        }
    }

    /// "would cost £X" for a preview, saying who pays (and any grant).
    pub fn works_price_note(
        &self,
        p: i64,
        payer: Account,
        grant: Option<&crate::grants::GrantOffer>,
    ) -> String {
        match (self.works.mode, grant) {
            (WorksMode::Creative, _) => {
                format!(
                    "would cost {}, paid by the Creative subsidy",
                    self.pounds_of_day(p)
                )
            }
            (_, Some(g)) => {
                let who = self.council_label(payer);
                format!(
                    "would cost {}, less a {} of {} from {} ({}): {who} pays {} and has {}",
                    self.pounds_of_day(p),
                    g.scheme.label(),
                    self.pounds_of_day(g.p),
                    g.scheme.funder(),
                    g.why,
                    self.pounds_of_day(p - g.p),
                    self.pounds_of_day(self.balance(payer))
                )
            }
            _ => format!(
                "would cost {} ({} has {})",
                self.pounds_of_day(p),
                self.council_label(payer),
                self.pounds_of_day(self.balance(payer))
            ),
        }
    }

    /// The council for the village a junction is in.
    pub fn council_at_junction(&self, j: JunctionId) -> Account {
        let node = self.junctions.junctions[j.index()].node;
        self.council_at(self.graph.node(node).pos)
    }

    /// The junction panel's price line, with public works on.
    pub fn works_price_line(&self) -> Option<String> {
        if self.works.mode == WorksMode::Off {
            return None;
        }
        Some(format!(
            "Prices: zebra {}, signal crossing {}, traffic lights {} (once fitted, free to put back){}",
            self.pounds_of_day(ZEBRA_P),
            self.pounds_of_day(SIGNAL_CROSSING_P),
            self.pounds_of_day(JUNCTION_LIGHTS_P),
            match self.works.mode {
                WorksMode::Creative => "; Creative: paid by the subsidy".to_string(),
                _ => format!("; the parish has {}", self.pounds_of_day(self.balance(Account::Parish))),
            }
        ))
    }

    /// Why a priced command cannot go ahead: the parish cannot afford it
    /// (Management only).
    pub(crate) fn works_refusal(&self, q: &Option<Quote>) -> Option<String> {
        let q = q.as_ref()?;
        let has = self.balance(q.payer);
        let grant = q.grant.as_ref().map_or(0, |g| g.p);
        (self.works.mode == WorksMode::Management && q.p - grant > has).then(|| {
            let who = self.council_label(q.payer);
            match &q.grant {
                Some(g) => format!(
                    "{who} cannot afford it: {} costs {}, a {} from {} pays {} of it, and {who} has {}",
                    q.what,
                    self.pounds_of_day(q.p),
                    g.scheme.label(),
                    g.scheme.funder(),
                    self.pounds_of_day(g.p),
                    self.pounds_of_day(has)
                ),
                None => format!(
                    "{who} cannot afford it: {} costs {} and {who} has {}",
                    q.what,
                    self.pounds_of_day(q.p),
                    self.pounds_of_day(has)
                ),
            }
        })
    }

    /// After a command went ahead: pay for its works, or take the levy on a
    /// new home or shop. Returns the note for its message.
    pub(crate) fn works_settle(&mut self, c: &Command, q: Option<Quote>) -> String {
        if self.works.mode == WorksMode::Off {
            return String::new();
        }
        if let Some(q) = q {
            return self.works_pay(q);
        }
        let plot_def = match c {
            Command::DevelopPlot { zone, .. } => self
                .zoning
                .zones
                .get(*zone as usize)
                .map(|z| crate::zoning::spec(z.kind).def),
            _ => None,
        };
        if let Some(def) = c.placed_def().or(plot_def) {
            let Some(d) = self.find_def(def) else {
                return String::new();
            };
            let levy = building_levy(&d);
            if levy > 0 {
                let name = self
                    .buildings
                    .last()
                    .map_or(d.name.to_string(), |b| b.name.clone());
                let what = format!("{name} ({})", d.name);
                let council = self
                    .buildings
                    .last()
                    .map_or(Account::Parish, |b| self.council_of_building(b.id));
                let got = self.move_money(
                    Account::External,
                    council,
                    levy,
                    &format!("infrastructure levy: {what}"),
                    None,
                );
                self.works.week.levy_p += got;
                self.works.total.levy_p += got;
                self.works.projects.push(Project {
                    at: self.tick,
                    what,
                    p: got,
                    levy: true,
                    subsidised: false,
                });
                return if self.region.villages.is_empty() {
                    format!(
                        "; levy {} paid to the parish by the builder (parish now {})",
                        self.pounds_of_day(got),
                        self.pounds_of_day(self.balance(council))
                    )
                } else {
                    format!(
                        "; levy {} paid to {} by the builder (now {})",
                        self.pounds_of_day(got),
                        self.council_label(council),
                        self.pounds_of_day(self.balance(council))
                    )
                };
            }
        }
        String::new()
    }

    pub(crate) fn works_pay(&mut self, q: Quote) -> String {
        let creative = self.works.mode == WorksMode::Creative;
        let payer = q.payer;
        // A grant is paid in first: the council pays the whole price.
        let grant_note = match &q.grant {
            Some(g) if !creative => self.grant_pay(g, &q.what, payer),
            _ => String::new(),
        };
        if creative {
            self.move_money(
                Account::External,
                payer,
                q.p,
                &format!("Creative subsidy for public works: {}", q.what),
                None,
            );
        }
        let paid = self.move_money(
            payer,
            Account::External,
            q.p,
            &format!("public works: {}", q.what),
            None,
        );
        debug_assert_eq!(paid, q.p, "public works paid in full or refused");
        let sub = if creative { paid } else { 0 };
        for b in [&mut self.works.week, &mut self.works.total] {
            b.spent_p += paid;
            b.subsidy_p += sub;
        }
        if let Some(j) = q.lights {
            self.works.fit_lights(j);
        }
        for (x, bit) in q.crossings {
            self.works.fit_crossing(x, bit);
        }
        self.works.projects.push(Project {
            at: self.tick,
            what: q.what,
            p: paid,
            levy: false,
            subsidised: creative,
        });
        let paid_note = if creative {
            format!(
                "; public works {} (Creative: paid by the subsidy)",
                self.pounds_of_day(paid)
            )
        } else if self.region.villages.is_empty() {
            format!(
                "; public works {} from the parish (parish now {})",
                self.pounds_of_day(paid),
                self.pounds_of_day(self.balance(payer))
            )
        } else {
            format!(
                "; public works {} from {} (now {})",
                self.pounds_of_day(paid),
                self.council_label(payer),
                self.pounds_of_day(self.balance(payer))
            )
        };
        grant_note + &paid_note
    }

    pub(crate) fn cmd_set_public_works(
        &mut self,
        mode: WorksMode,
        grant_p: i64,
    ) -> Result<String, String> {
        if !self.finance.enabled {
            return Err("the village keeps no parish accounts (its economy is off)".into());
        }
        if grant_p < 0 {
            return Err("a grant cannot be less than nothing".into());
        }
        self.works.mode = mode;
        if mode != WorksMode::Off {
            self.works_seed_fitted();
        }
        let mut msg = format!("public works: {}", mode.label());
        msg.push_str(match mode {
            WorksMode::Off => "; building costs nothing",
            WorksMode::Creative => "; priced and paid by the Creative subsidy",
            WorksMode::Management => "; the parish pays, or the work waits",
        });
        if mode == WorksMode::Management && !self.works.granted && grant_p > 0 {
            let got = self.move_money(
                Account::External,
                Account::Parish,
                grant_p,
                "county start-up grant for public works",
                None,
            );
            self.works.granted = true;
            self.works.week.grant_p += got;
            self.works.total.grant_p += got;
            msg.push_str(&format!(
                "; county start-up grant {}",
                self.pounds_of_day(got)
            ));
        }
        // Other villages' own councils get theirs too, whenever public works
        // are in Management: also a council founded while they were not
        // (once each).
        for n in 1..=self.region.councils.len() as u16 {
            if let Some(got) = self.council_start_up_grant(n) {
                msg.push_str(&format!(
                    "; {}'s start-up grant {}",
                    self.region.councils[n as usize - 1].name,
                    self.pounds_of_day(got)
                ));
            }
        }
        msg.push_str(&format!(
            "; parish account {}",
            self.pounds_of_day(self.balance(Account::Parish))
        ));
        Ok(msg)
    }

    /// Hardware fitted before public works were priced stays fitted: lights
    /// and crossings in place now, and any the journal shows were put in and
    /// later switched off or set back (they were free then, and their poles
    /// and markings are still there).
    fn works_seed_fitted(&mut self) {
        let mut lit: Vec<JunctionId> = self.traffic.lights.iter().map(|l| l.junction).collect();
        let mut fitted: Vec<(CrossingId, u32)> = self
            .junctions
            .crossings
            .iter()
            .enumerate()
            .filter(|(_, x)| !x.removed && kind_bit(x.kind) != 0)
            .map(|(i, x)| (CrossingId(i as u32), kind_bit(x.kind)))
            .collect();
        for e in self.journal.iter().filter(|e| e.accepted) {
            match &e.command {
                Command::SetJunctionLights { junction, on: true } => lit.push(*junction),
                Command::SetCrossing { crossing, kind } if kind_bit(*kind) != 0 => {
                    fitted.push((*crossing, kind_bit(*kind)))
                }
                Command::EditJunction { plan } => {
                    if plan.lights {
                        lit.push(plan.junction);
                    }
                    for x in &plan.crossings {
                        if kind_bit(x.kind) != 0 {
                            fitted.push((x.crossing, kind_bit(x.kind)));
                        }
                    }
                }
                _ => {}
            }
        }
        for j in lit {
            let gone = self
                .junctions
                .junctions
                .get(j.index())
                .is_none_or(|x| x.removed);
            if !gone {
                self.works.fit_lights(j);
            }
        }
        for (x, bit) in fitted {
            let gone = self
                .junctions
                .crossings
                .get(x.index())
                .is_none_or(|c| c.removed);
            if !gone {
                self.works.fit_crossing(x, bit);
            }
        }
    }

    /// The week's works book closes with the parish's (Friday payday).
    pub(crate) fn works_roll_week(&mut self) {
        self.works.last_week = std::mem::take(&mut self.works.week);
        self.grants_roll_week();
    }

    /// Public works lines for the village panel.
    pub fn works_lines(&self) -> Vec<String> {
        let w = &self.works;
        if w.mode == WorksMode::Off {
            return vec![];
        }
        let mut out = vec![format!(
            "Public works ({}): this week {}, last week {}, in all {} on {} job(s)",
            w.mode.label(),
            self.pounds_of_day(w.week.spent_p),
            self.pounds_of_day(w.last_week.spent_p),
            self.pounds_of_day(w.total.spent_p),
            w.projects.iter().filter(|p| !p.levy).count()
        )];
        if w.total.subsidy_p > 0 {
            out.push(format!(
                "Paid by the Creative subsidy: {}",
                self.pounds_of_day(w.total.subsidy_p)
            ));
        }
        if w.total.levy_p > 0 {
            out.push(format!(
                "Infrastructure levy from new homes and shops: this week {}, in all {}",
                self.pounds_of_day(w.week.levy_p),
                self.pounds_of_day(w.total.levy_p)
            ));
        }
        if w.total.grant_p > 0 {
            out.push(format!(
                "County start-up grant: {}",
                self.pounds_of_day(w.total.grant_p)
            ));
        }
        if let Some(p) = w.projects.iter().rev().find(|p| !p.levy) {
            out.push(format!(
                "Last job: {} for {}",
                p.what,
                // Paid then: in the money of that year.
                self.pounds_at(p.p, p.at)
            ));
        }
        if w.mode == WorksMode::Management {
            let has = self.balance(Account::Parish).max(0);
            out.push(format!(
                "The parish can afford about {} m of street now",
                has / STREET_P_PER_M
            ));
        }
        out.extend(self.grant_lines());
        out
    }
}
