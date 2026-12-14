//! Section 66 report (T-21 at G5): the two settlements of the seeded
//! region grow until their built-up areas touch, and in a parallel version
//! keep green space between them: `ec_headless conurbation`.
//!
//! Seed 52 (Brackford and Alderfield, Section 52) is lived in for two days.
//! Then, one step a day at 09:00, the player extends roads and zones and
//! builds houses along them: Brackford west along the lane and down a new
//! street; Alderfield east along the lane; a new street on the line
//! between the two villages; the lane down to the bridge; a cottage placed
//! by hand, off any grid and turned; then the joined villages are given a
//! name. After each step the gap between the villages' nearest buildings
//! is measured. The world is lived in to day 16: every hour its invariants
//! are checked (they include the record of conurbations agreeing with the
//! ground), the conurbation's totals are added up against the villages'
//! and the map's, and who is where is noted (people at places in the other
//! village); every day it is saved and reopened and goes on from the
//! reopened copy, while a twin goes on without. The green-gap version
//! starts from the same two days and takes the same first steps but
//! leaves the last 300 m either side of the brook open.

use crate::acceptance::Check;
use crate::construction::street_pose;
use crate::conurbation::LINK_MM;
use crate::geo::EdgeKind;
use crate::model::*;
use crate::region::Village;
use crate::regiongen::Plan;
use crate::world::{Command, World};
use crate::zoning::ZoneKind;
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of, fmt_tick, TICKS_PER_DAY, TICKS_PER_HOUR};
use ec_sim_core::{PosMm, Tick};

pub const SEED: u64 = 52;
/// Days lived before anything is added.
pub const SETTLE_DAYS: u64 = 2;
/// The last day lived.
pub const END_DAY: u64 = 16;
/// The name the player gives the joined villages (invented).
pub const METRO_NAME: &str = "Linnet Vale";

/// One thing the player does.
#[derive(Clone, Debug)]
pub enum Act {
    /// Name a section of the lane between the villages (if a name is
    /// given), zone both sides of it and build the houses.
    Lane {
        section: usize,
        name: Option<&'static str>,
        kind: ZoneKind,
    },
    /// A new street from a corner of the lane, `to` metres from it; named,
    /// zoned both sides and built.
    Street {
        corner: usize,
        to: (i64, i64),
        name: &'static str,
        kind: ZoneKind,
    },
    /// A new street from where a lane section crosses the line halfway
    /// between the two villages' centres, `len_m` along that line
    /// northwards; named, zoned both sides and built.
    LineStreet {
        section: usize,
        len_m: i64,
        name: &'static str,
        kind: ZoneKind,
    },
    /// A cottage placed by hand just beyond the far end of the newest
    /// street, turned off square and moved off any whole metre.
    Cottage,
    /// Name the joined villages.
    Name(&'static str),
}

/// A step: its day, what it is, what the player does.
#[derive(Clone, Debug)]
pub struct Step {
    pub day: u64,
    pub what: &'static str,
    pub acts: Vec<Act>,
}

/// What a step did.
#[derive(Clone, Debug, Default)]
pub struct Done {
    pub day: u64,
    pub what: String,
    pub said: Vec<Result<String, String>>,
    /// Between the villages' nearest buildings after it, m.
    pub gap_m: i64,
    pub joined: bool,
    pub homes: (usize, usize),
    /// The ledger's length before and after it.
    pub ledger: (usize, usize),
}

/// The growth that joins them.
pub fn growth() -> Vec<Step> {
    vec![
        Step {
            day: 3,
            what: "Brackford grows west along Alderfield Road",
            acts: vec![Act::Lane {
                section: 0,
                name: None,
                kind: ZoneKind::Semi,
            }],
        },
        Step {
            day: 4,
            what: "Brackford: a new street, Linnet Rise, south off the lane",
            acts: vec![Act::Street {
                corner: 1,
                to: (-6, -130),
                name: "Linnet Rise",
                kind: ZoneKind::Terrace,
            }],
        },
        Step {
            day: 5,
            what: "Brackford: houses along the lane towards the brook (Withy Lane)",
            acts: vec![Act::Lane {
                section: 1,
                name: Some("Withy Lane"),
                kind: ZoneKind::Semi,
            }],
        },
        Step {
            day: 6,
            what: "Alderfield grows east along the lane (Hayward Row, Long Meadow)",
            acts: vec![
                Act::Lane {
                    section: 5,
                    name: Some("Hayward Row"),
                    kind: ZoneKind::Semi,
                },
                Act::Lane {
                    section: 4,
                    name: Some("Long Meadow"),
                    kind: ZoneKind::Detached,
                },
            ],
        },
        Step {
            day: 7,
            what: "A new street, Meadow Way, north off the lane along the line halfway between the villages",
            acts: vec![Act::LineStreet {
                section: 3,
                len_m: 125,
                name: "Meadow Way",
                kind: ZoneKind::Semi,
            }],
        },
        Step {
            day: 8,
            what: "Houses along the lane down to the bridge (Brackford Road)",
            acts: vec![Act::Lane {
                section: 3,
                name: Some("Brackford Road"),
                kind: ZoneKind::Semi,
            }],
        },
        Step {
            day: 9,
            what: "A cottage placed by hand beyond the end of Meadow Way, turned 17 degrees",
            acts: vec![Act::Cottage],
        },
        Step {
            day: 10,
            what: "The player names the joined villages",
            acts: vec![Act::Name(METRO_NAME)],
        },
    ]
}

/// The green-gap version: the same first steps, the last 300 m either
/// side of the brook left open.
pub fn green_gap() -> Vec<Step> {
    growth()
        .into_iter()
        .filter(|s| [3, 4, 6].contains(&s.day))
        .collect()
}

fn m(p: (i64, i64)) -> PosMm {
    PosMm::new(p.0 * 1000, p.1 * 1000, 0)
}

fn lerp(a: PosMm, b: PosMm, num: i64, den: i64) -> PosMm {
    PosMm::new(
        a.x + (b.x - a.x) * num / den,
        a.y + (b.y - a.y) * num / den,
        0,
    )
}

/// The road built for a section of the plan's lane.
fn lane_road(w: &World, plan: &Plan, section: usize) -> Option<RoadId> {
    let (a, b, _) = plan.link.get(section)?;
    w.roads
        .iter()
        .find(|r| !r.removed && r.a == m(*a) && r.b == m(*b))
        .map(|r| r.id)
}

/// The command that joined the villages: what was there before it and
/// after it.
#[derive(Clone, Debug)]
pub struct Join {
    pub before: Snap,
    pub after: Snap,
    pub step: String,
    pub command: String,
    pub at: Tick,
}

/// Submits the player's commands, watching (if asked) for the one that
/// joins the villages.
pub struct Player<'a> {
    pub w: &'a mut World,
    pub join: Option<&'a mut Option<Join>>,
    pub step: &'a str,
}

impl Player<'_> {
    pub fn go(&mut self, c: Command) -> Result<String, String> {
        let watching = self.join.as_ref().is_some_and(|j| j.is_none());
        let before = watching.then(|| snap(self.w));
        let records = self.w.conurbs.list.len();
        let command = crate::world::command_label(&c);
        let r = self.w.submit(c);
        if let (Some(before), Some(j)) = (before, self.join.as_mut()) {
            if self.w.conurbs.list.len() > records {
                **j = Some(Join {
                    before,
                    after: snap(self.w),
                    step: self.step.to_string(),
                    command,
                    at: self.w.tick,
                });
            }
        }
        r
    }
}

/// Zone both sides of a straight road (its ends left clear) and build.
fn zone_and_build(
    p: &mut Player,
    road: RoadId,
    kind: ZoneKind,
    said: &mut Vec<Result<String, String>>,
) {
    let (a, b) = (p.w.roads[road.index()].a, p.w.roads[road.index()].b);
    let (a, b) = (lerp(a, b, 1, 12), lerp(a, b, 11, 12));
    for left in [true, false] {
        let before = p.w.zoning.zones.len();
        said.push(p.go(Command::ZoneFrontage { a, b, left, kind }));
        if p.w.zoning.zones.len() > before {
            let zone = before as u32;
            said.push(p.go(Command::DevelopZone { zone }));
        }
    }
}

/// The far end of the newest street (for the cottage).
fn newest_street_end(w: &World) -> Option<(PosMm, PosMm)> {
    w.roads
        .iter()
        .rev()
        .find(|r| !r.removed && r.kind == EdgeKind::Street)
        .map(|r| (r.a, r.b))
}

/// Where a lane section crosses the line halfway between the two
/// villages' centres, and the way along that line northwards (length
/// 1000).
pub fn on_the_line(w: &World, plan: &Plan, section: usize) -> Option<(PosMm, (i64, i64))> {
    let (a, b, _) = plan.link.get(section)?;
    let (p, q) = (m(*a), m(*b));
    let (ca, cb) = (
        w.region.villages.first()?.centre,
        w.region.villages.get(1)?.centre,
    );
    // Equally far from both centres: 2 x.(cb - ca) = |cb|^2 - |ca|^2,
    // with x = p + t (q - p).
    let (dx, dy) = ((cb.x - ca.x) as i128, (cb.y - ca.y) as i128);
    let sq = |c: PosMm| (c.x as i128).pow(2) + (c.y as i128).pow(2);
    let k = sq(cb) - sq(ca);
    let (rx, ry) = ((q.x - p.x) as i128, (q.y - p.y) as i128);
    let num = k - 2 * (p.x as i128 * dx + p.y as i128 * dy);
    let den = 2 * (rx * dx + ry * dy);
    if den == 0 || num.signum() * den.signum() < 0 || num.abs() > den.abs() {
        return None;
    }
    let x = PosMm::new(
        p.x + (rx * num / den) as i64,
        p.y + (ry * num / den) as i64,
        0,
    );
    let len = ec_sim_core::isqrt((dx * dx + dy * dy) as u128) as i128;
    let (mut ux, mut uy) = (-dy * 1000 / len, dx * 1000 / len);
    if uy < 0 {
        (ux, uy) = (-ux, -uy);
    }
    Some((x, (ux as i64, uy as i64)))
}

/// A new street from `from` to `to`, named, zoned and built.
fn new_street(
    p: &mut Player,
    from: PosMm,
    to: PosMm,
    name: &str,
    kind: ZoneKind,
    said: &mut Vec<Result<String, String>>,
) {
    let before = p.w.roads.len();
    said.push(p.go(Command::BuildRoad {
        a: from,
        b: to,
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    }));
    if p.w.roads.len() > before {
        let road = RoadId(before as u32);
        said.push(p.go(Command::NameStreet {
            road,
            name: name.to_string(),
        }));
        zone_and_build(p, road, kind, said);
    }
}

/// Do one act.
pub fn act(p: &mut Player, plan: &Plan, a: &Act) -> Vec<Result<String, String>> {
    let mut said = Vec::new();
    match a {
        Act::Lane {
            section,
            name,
            kind,
        } => {
            let Some(road) = lane_road(p.w, plan, *section) else {
                said.push(Err(format!("no lane section {section}")));
                return said;
            };
            if let Some(n) = name {
                said.push(p.go(Command::NameStreet {
                    road,
                    name: n.to_string(),
                }));
            }
            zone_and_build(p, road, *kind, &mut said);
        }
        Act::Street {
            corner,
            to,
            name,
            kind,
        } => {
            let from = plan.link[*corner].0;
            let end = (from.0 + to.0, from.1 + to.1);
            new_street(p, m(from), m(end), name, *kind, &mut said);
        }
        Act::LineStreet {
            section,
            len_m,
            name,
            kind,
        } => {
            let Some((from, (ux, uy))) = on_the_line(p.w, plan, *section) else {
                said.push(Err(format!(
                    "lane section {section} does not cross the line"
                )));
                return said;
            };
            let to = PosMm::new(from.x + ux * len_m, from.y + uy * len_m, 0);
            new_street(p, from, to, name, *kind, &mut said);
        }
        Act::Cottage => {
            let Some((a, b)) = newest_street_end(p.w) else {
                said.push(Err("no street".into()));
                return said;
            };
            // Just beyond the street's end, a little to the east, a few
            // millimetres off the whole metre, facing the end of the street.
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let len = a.dist_mm(b).max(1);
            let near = PosMm::new(
                b.x + dx * 12_000 / len + 9_337,
                b.y + dy * 12_000 / len - 1_211,
                0,
            );
            match street_pose(&p.w.graph, near, 9_413, 30_000) {
                Some(pose) => {
                    // Turned 17 degrees from square to the street.
                    let (c, s) = (956, 292);
                    let face = (
                        (pose.face.0 * c - pose.face.1 * s) / 1000,
                        (pose.face.0 * s + pose.face.1 * c) / 1000,
                    );
                    said.push(p.go(Command::PlaceBuildingAt {
                        def: "ec.cottage".into(),
                        front: pose.front,
                        face_x: face.0,
                        face_y: face.1,
                    }));
                }
                None => said.push(Err("no street near".into())),
            }
        }
        Act::Name(n) => {
            let id = p.w.live_conurbations().first().copied().unwrap_or(u32::MAX);
            said.push(p.go(Command::NameConurbation {
                conurbation: id,
                name: n.to_string(),
            }));
        }
    }
    said
}

/// What was there, to see that it stays as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snap {
    pub buildings: Vec<(String, String, VillageId, Option<String>)>,
    pub places: Vec<(String, PlaceKind, VillageId)>,
    pub households: Vec<(String, PlaceId, Vec<ResidentId>)>,
    pub roads: Vec<(String, VillageId)>,
    pub villages: Vec<Village>,
    pub councils: Vec<(String, VillageId)>,
    pub cash: Vec<i64>,
    pub ledger: usize,
}

pub fn snap(w: &World) -> Snap {
    Snap {
        buildings: w
            .buildings
            .iter()
            .map(|b| {
                (
                    b.name.clone(),
                    w.building_defs[b.id.index()].clone(),
                    w.village_of_building(b.id),
                    w.building_address(b.id),
                )
            })
            .collect(),
        places: w
            .places
            .iter()
            .map(|p| (p.name.clone(), p.kind, w.village_of_place(p.id)))
            .collect(),
        households: w
            .households
            .iter()
            .map(|h| (h.name.clone(), h.home, h.members.clone()))
            .collect(),
        roads: w
            .roads
            .iter()
            .map(|r| (r.name.clone(), w.village_of_road(r.id)))
            .collect(),
        villages: w.region.villages.clone(),
        councils: w
            .region
            .councils
            .iter()
            .map(|c| (c.name.clone(), c.village))
            .collect(),
        cash: w
            .council_accounts()
            .into_iter()
            .map(|a| w.balance(a))
            .collect(),
        ledger: w.ledger.len(),
    }
}

/// What differs between what was there before and is there after (the
/// later snapshot may have more of everything).
pub fn differences(a: &Snap, b: &Snap, names_too: bool) -> Vec<String> {
    let mut v = Vec::new();
    for (i, x) in a.buildings.iter().enumerate() {
        match b.buildings.get(i) {
            Some(y) if y == x => {}
            y => v.push(format!("building {i}: {x:?} then {y:?}")),
        }
    }
    for (i, x) in a.places.iter().enumerate() {
        match b.places.get(i) {
            Some(y) if y == x => {}
            y => v.push(format!("place {i}: {x:?} then {y:?}")),
        }
    }
    for (i, x) in a.roads.iter().enumerate() {
        match b.roads.get(i) {
            Some(y) if y == x || (!names_too && y.1 == x.1) => {}
            y => v.push(format!("road {i}: {x:?} then {y:?}")),
        }
    }
    if a.villages != b.villages {
        v.push(format!("villages {:?} then {:?}", a.villages, b.villages));
    }
    if a.councils != b.councils {
        v.push(format!("councils {:?} then {:?}", a.councils, b.councils));
    }
    v
}

#[derive(Clone, Debug, Default)]
pub struct ConurbReport {
    pub checks: Vec<Check>,
    pub growth: Vec<Done>,
    pub green: Vec<Done>,
    pub panels: Vec<(String, Vec<String>)>,
}

impl ConurbReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(r: &mut ConurbReport, name: &str, pass: bool, detail: String) {
    r.checks.push(Check {
        name: name.into(),
        pass,
        detail,
    });
}

fn gap_m(w: &World) -> i64 {
    w.village_gap_mm(VillageId(0), VillageId(1)).unwrap_or(0) / 1000
}

fn homes_of(w: &World) -> (usize, usize) {
    (
        w.village_tally(VillageId(0)).homes,
        w.village_tally(VillageId(1)).homes,
    )
}

/// Who is at a place in the other village, this hour.
#[derive(Clone, Debug, Default)]
pub struct Crossing {
    /// Distinct people from Brackford seen at Alderfield's places, and the
    /// other way.
    pub east_west: std::collections::BTreeSet<ResidentId>,
    pub west_east: std::collections::BTreeSet<ResidentId>,
    /// Of them, people living in the houses built in the growth.
    pub from_new: std::collections::BTreeSet<ResidentId>,
    /// Where they were seen (place kinds).
    pub kinds: std::collections::BTreeMap<String, usize>,
}

fn note_crossings(w: &World, new_from: usize, c: &mut Crossing) {
    for r in &w.residents {
        let ResState::At(p) = r.state else {
            continue;
        };
        let home = w.households[r.household.index()].home;
        let (hv, pv) = (w.village_of_place(home), w.village_of_place(p));
        // Homes are visits between neighbours; the towns' places (the
        // regional road's end) are not in either village.
        let kind = w.places[p.index()].kind;
        if hv == pv
            || matches!(
                kind,
                PlaceKind::Home | PlaceKind::Region | PlaceKind::Gateway
            )
        {
            continue;
        }
        if hv == VillageId(0) {
            c.east_west.insert(r.id);
        } else {
            c.west_east.insert(r.id);
        }
        if w.places[home.index()].building.index() >= new_from {
            c.from_new.insert(r.id);
        }
        *c.kinds
            .entry(format!("{:?}", w.places[p.index()].kind))
            .or_default() += 1;
    }
}

/// The conurbation's totals against its villages' and the map's: what
/// does not add up ("" if all does).
pub fn totals_problem(w: &World) -> Option<String> {
    for id in w.live_conurbations() {
        let t = w.conurbation_totals(id)?;
        let mut sum = crate::conurbation::Tally::default();
        for (_, p) in &t.parts {
            sum.people += p.people;
            sum.households += p.households;
            sum.homes += p.homes;
            sum.buildings += p.buildings;
            sum.jobs += p.jobs;
        }
        if sum != t.sum {
            return Some(format!("parts {sum:?} but sum {:?}", t.sum));
        }
        let all_in = w.region.villages.len() == t.parts.len();
        if all_in && t.sum != w.map_tally() {
            return Some(format!("sum {:?} but map {:?}", t.sum, w.map_tally()));
        }
        let mut accs: Vec<_> = t.parts.iter().map(|(v, _)| w.council_of(*v)).collect();
        accs.sort();
        accs.dedup();
        let cash: i64 = accs.iter().map(|a| w.balance(*a)).sum();
        if cash != t.council_cash_p || accs.len() != t.councils.len() {
            return Some(format!(
                "councils {accs:?} hold {cash} but the totals say {} in {}",
                t.council_cash_p,
                t.councils.len()
            ));
        }
    }
    None
}

/// A world lived in, saved and reopened each day, with a twin.
struct Run {
    w: World,
    twin: World,
    done: Vec<Done>,
    problems: Vec<String>,
    problem_count: u64,
    totals_bad: Vec<String>,
    hours: u64,
    reopened: u64,
    reopen_bad: Vec<String>,
    crossing: Crossing,
    /// The command that joined them.
    join: Option<Join>,
    new_from: usize,
}

impl Run {
    fn hour(&mut self, to: Tick) {
        while self.w.tick < to {
            let next = ((self.w.tick / TICKS_PER_HOUR) + 1) * TICKS_PER_HOUR;
            let next = next.min(to);
            self.w.run_until(next);
            self.hours += 1;
            let p = self.w.check_invariants();
            if !p.is_empty() {
                self.problem_count += p.len() as u64;
                if self.problems.len() < 6 {
                    self.problems
                        .push(format!("{}: {}", fmt_tick(self.w.tick), p.join("; ")));
                }
            }
            if let Some(t) = totals_problem(&self.w) {
                if self.totals_bad.len() < 6 {
                    self.totals_bad
                        .push(format!("{}: {t}", fmt_tick(self.w.tick)));
                }
            }
            note_crossings(&self.w, self.new_from, &mut self.crossing);
        }
    }

    fn day_end(&mut self) {
        let t = self.w.tick;
        self.twin.run_until(t);
        let h = self.w.state_hash();
        match World::load_string(&self.w.save_string()) {
            Ok(again) if again.state_hash() == h => self.w = again,
            Ok(_) => self
                .reopen_bad
                .push(format!("{}: reopened differently", fmt_tick(t))),
            Err(e) => self
                .reopen_bad
                .push(format!("{}: did not open: {e:?}", fmt_tick(t))),
        }
        self.reopened += 1;
    }

    /// Live from now to the end of the end day, doing the steps on their
    /// days.
    fn go(&mut self, plan: &Plan, steps: &[Step]) {
        let first = day_of(self.w.tick);
        for day in first..=END_DAY {
            for s in steps.iter().filter(|s| s.day == day) {
                self.hour(at(day, 9, 0));
                self.twin.run_until(self.w.tick);
                let l0 = self.w.ledger.len();
                let mut said = Vec::new();
                for a in &s.acts {
                    let mut p = Player {
                        w: &mut self.w,
                        join: Some(&mut self.join),
                        step: s.what,
                    };
                    said.extend(act(&mut p, plan, a));
                    let mut t = Player {
                        w: &mut self.twin,
                        join: None,
                        step: s.what,
                    };
                    let _ = act(&mut t, plan, a);
                }
                self.done.push(Done {
                    day,
                    what: s.what.to_string(),
                    said,
                    gap_m: gap_m(&self.w),
                    joined: !self.w.live_conurbations().is_empty(),
                    homes: homes_of(&self.w),
                    ledger: (l0, self.w.ledger.len()),
                });
            }
            self.hour(at(day + 1, 0, 0));
            self.day_end();
        }
    }
}

fn settled() -> (World, Plan) {
    let g = crate::regiongen::generate(SEED).expect("seed 52 makes a region");
    let mut w = g.w;
    w.run_until(SETTLE_DAYS * TICKS_PER_DAY);
    (w, g.plan)
}

pub fn run() -> ConurbReport {
    let mut r = ConurbReport::default();
    let (start, plan) = settled();
    let base = snap(&start);
    let n0 = start.buildings.len();
    let start_lines = start.conurbation_lines();
    let start_areas = start.built_up_areas();
    let start_parts: Vec<&str> = crate::persist::chunks(&start).iter().map(|c| c.0).collect();
    let start_gap = gap_m(&start);

    // ---- 1. Two settlements, apart.
    check(
        &mut r,
        "Two separate settlements on one map: two built-up areas, well apart, and no conurbation",
        start.region.villages.len() == 2
            && start_areas.len() == 2
            && start_gap * 1000 >= LINK_MM
            && start.joined_villages().is_empty()
            && start.conurbs.list.is_empty()
            && !start_parts.contains(&"conurbations"),
        format!(
            "{} and {}: {} built-up areas ({} and {} buildings), {start_gap} m apart at their nearest buildings (one area below {} m, the ONS rule); no conurbation on record and none in the save",
            start.village_name(VillageId(0)),
            start.village_name(VillageId(1)),
            start_areas.len(),
            start_areas.first().map_or(0, |a| a.buildings.len()),
            start_areas.get(1).map_or(0, |a| a.buildings.len()),
            LINK_MM / 1000
        ),
    );

    // ---- The growth, lived.
    let mut run = Run {
        w: start.clone(),
        twin: start.clone(),
        done: Vec::new(),
        problems: Vec::new(),
        problem_count: 0,
        totals_bad: Vec::new(),
        hours: 0,
        reopened: 0,
        reopen_bad: Vec::new(),
        crossing: Crossing::default(),
        join: None,
        new_from: n0,
    };
    let lived = std::time::Instant::now();
    run.go(&plan, &growth());
    let secs = lived.elapsed().as_secs_f64();
    let w = &run.w;

    // ---- 2. They grow until they touch.
    let joined_at = run.done.iter().position(|d| d.joined);
    let rec = w.conurbs.list.first();
    let steps_ok = run.done.iter().all(|d| d.said.iter().all(|s| s.is_ok()));
    let gaps: Vec<String> = run
        .done
        .iter()
        .map(|d| format!("day {} {} m", d.day, d.gap_m))
        .collect();
    check(
        &mut r,
        "Roads extended and streets zoned and built until the built-up areas touch",
        steps_ok
            && joined_at.is_some()
            && rec.is_some_and(|c| c.villages == vec![VillageId(0), VillageId(1)] && c.parted.is_none())
            && run.done.last().is_some_and(|d| d.gap_m * 1000 < LINK_MM),
        format!(
            "{} steps, every command accepted: {}. Gap between the nearest buildings after each: {}. They became one built-up area at {} ({}), recorded then",
            run.done.len(),
            if steps_ok { "yes" } else { "no" },
            gaps.join(", "),
            rec.map_or("never".into(), |c| fmt_tick(c.formed)),
            joined_at.map_or("-".into(), |i| run.done[i].what.clone())
        ),
    );

    // ---- 3. Placement is free.
    let meadow = w
        .roads
        .iter()
        .find(|x| x.name == "Meadow Way")
        .map(|x| x.id);
    let on_meadow: Vec<VillageId> = w
        .zoning
        .zones
        .iter()
        .filter(|z| Some(z.road) == meadow)
        .flat_map(|z| z.plots.iter().filter_map(|p| p.building))
        .map(|b| w.village_of_building(b))
        .collect();
    let meadow_e = on_meadow.iter().filter(|v| **v == VillageId(0)).count();
    let meadow_w = on_meadow.len() - meadow_e;
    let cottage_step = run.done.iter().find(|d| d.what.starts_with("A cottage"));
    let cottage = cottage_step.and_then(|d| d.said.first().cloned());
    let turned = w
        .graph
        .footprints
        .iter()
        .rev()
        .find(|f| w.building_defs[f.building.index()] == "ec.cottage")
        .and_then(|f| f.turn.map(|c| (f.building, c[0])));
    let off_metre = turned.is_some_and(|(_, p)| p.x % 1000 != 0 || p.y % 1000 != 0);
    // What placing it cost: only the levy every new home pays, to the
    // council of the village it stands in; nothing for the ground.
    let paid: Vec<String> = cottage_step
        .map(|d| &w.ledger[d.ledger.0..d.ledger.1])
        .unwrap_or(&[])
        .iter()
        .map(|e| format!("{} {:?} -> {:?}", e.reason, e.from, e.to))
        .collect();
    let only_levy = cottage_step.is_some_and(|d| {
        let es = &w.ledger[d.ledger.0..d.ledger.1];
        es.len() == 1
            && es[0].reason.starts_with("infrastructure levy")
            && turned.is_some_and(|(b, _)| es[0].to == w.council_of_building(b))
    });
    check(
        &mut r,
        "No tile wall or square to buy: one street holds houses of both villages, and a cottage stands off the grid at an angle",
        meadow_e > 0 && meadow_w > 0 && cottage.as_ref().is_some_and(|c| c.is_ok()) && off_metre && only_levy,
        format!(
            "Meadow Way runs along the line halfway between the villages' centres: {meadow_e} of its houses belong to Brackford and {meadow_w} to Alderfield, facing each other across it (each belongs to the village whose centre is nearer). The hand-placed cottage: {} (a corner at {:?} mm, turned off square, in {}); the money that moved when it was placed: {} (there is no ground to buy and no map square to unlock)",
            cottage.map_or("not tried".into(), |c| c.unwrap_or_else(|e| format!("refused: {e}"))),
            turned.map(|(_, p)| (p.x, p.y)),
            turned.map_or("-".into(), |(b, _)| w.village_name(w.village_of_building(b))),
            paid.join("; ")
        ),
    );

    // ---- 4. Joining changed nothing that was there.
    if let Some(Join {
        before,
        after,
        step: what,
        command,
        at: t,
    }) = &run.join
    {
        let diff = differences(before, after, true);
        let new_entries = &w.ledger[before.ledger..after.ledger];
        let levies_ok = new_entries.iter().all(|e| {
            e.from == Account::External
                && e.reason.starts_with("infrastructure levy: ")
                && e.reason
                    .strip_prefix("infrastructure levy: ")
                    .and_then(|s| s.split(" (").next())
                    .and_then(|addr| w.buildings.iter().find(|b| b.name == addr))
                    .is_some_and(|b| {
                        b.id.index() >= before.buildings.len()
                            && w.council_of_building(b.id) == e.to
                    })
        });
        let kept_households = before
            .households
            .iter()
            .zip(&after.households)
            .all(|(a, b)| a == b);
        let by_council: Vec<String> = w
            .council_accounts()
            .iter()
            .enumerate()
            .map(|(i, a)| {
                let got: i64 = new_entries
                    .iter()
                    .filter(|e| e.to == *a)
                    .map(|e| e.amount)
                    .sum();
                let moved = after.cash[i] - before.cash[i];
                format!(
                    "{} {} levies, cash +{}",
                    w.council_label(*a),
                    crate::works::pounds(got),
                    crate::works::pounds(moved)
                )
            })
            .collect();
        let cash_ok = w.council_accounts().iter().enumerate().all(|(i, a)| {
            let got: i64 = new_entries
                .iter()
                .filter(|e| e.to == *a)
                .map(|e| e.amount)
                .sum();
            after.cash[i] - before.cash[i] == got
        });
        check(
            &mut r,
            "Joining moved nothing: every building, place, road, household, village and council as it was, and no money but each new house's levy to its own council",
            diff.is_empty() && kept_households && levies_ok && cash_ok,
            format!(
                "The command that joined them (`{command}`, in the step: {what}, {}): {} buildings, {} places, {} roads and {} households before it all unchanged after it (names, addresses, villages, homes, members): {}; villages and councils unchanged: {}. Money it moved: {} ledger entries, each an infrastructure levy from outside to the council of the village where that new house stands: {} ({})",
                fmt_tick(*t),
                before.buildings.len(),
                before.places.len(),
                before.roads.len(),
                before.households.len(),
                if diff.is_empty() && kept_households { "yes".to_string() } else { diff.iter().take(3).cloned().collect::<Vec<_>>().join("; ") },
                before.villages == after.villages && before.councils == after.councils,
                new_entries.len(),
                levies_ok && cash_ok,
                by_council.join("; ")
            ),
        );
    } else {
        check(
            &mut r,
            "Joining moved nothing",
            false,
            "they never joined".into(),
        );
    }

    // ---- 5. Over the following days, nothing changed hands.
    let end = snap(w);
    let diff = differences(&base, &end, false);
    let between_councils = w.ledger[base.ledger..]
        .iter()
        .filter(|e| {
            matches!(e.from, Account::Parish | Account::Council(_))
                && matches!(e.to, Account::Parish | Account::Council(_))
        })
        .count();
    let (mut same_home, mut moved) = (0, 0);
    for (i, (_, home, _)) in base.households.iter().enumerate() {
        let h = &w.households[i];
        if h.members.is_empty() {
            continue;
        }
        if h.home == *home {
            same_home += 1;
        } else {
            moved += 1;
        }
    }
    check(
        &mut r,
        "Afterwards each village keeps what was its own: buildings, places, roads, councils, and no money between councils",
        diff.is_empty() && between_councils == 0 && w.region.councils.len() == 1,
        format!(
            "From day {SETTLE_DAYS} to day {END_DAY}: the {} original buildings, {} places and {} roads still belong to the villages they did, with their names and addresses (roads named by the player since: {}): {}; the two villages (ids, names, founding days, centres) and Alderfield's own council as they were; {same_home} households still in their first home (their village with them) and {moved} moved house of their own accord; ledger entries from one council to another: {between_councils}",
            base.buildings.len(),
            base.places.len(),
            base.roads.len(),
            base.roads.iter().zip(&end.roads).filter(|(a, b)| a.0 != b.0).count(),
            if diff.is_empty() { "yes".to_string() } else { diff.iter().take(3).cloned().collect::<Vec<_>>().join("; ") }
        ),
    );

    // ---- 6. Totals add up.
    let t = w.conurbation_totals(0);
    let parts: Vec<String> = t
        .iter()
        .flat_map(|t| t.parts.iter())
        .map(|(v, p)| {
            format!(
                "{} {} people in {} homes",
                w.village_name(*v),
                p.people,
                p.homes
            )
        })
        .collect();
    let map = w.map_tally();
    check(
        &mut r,
        "The conurbation's totals are its villages' added up, nobody counted twice, every hour",
        run.totals_bad.is_empty() && t.as_ref().is_some_and(|t| t.sum == map),
        format!(
            "Checked {} hours: {}. At the end: {} = {} people in {} households and {} homes, {} buildings, {} jobs, the same as the whole map ({} people, {} households); councils' money {} ({} councils, each once)",
            run.hours,
            if run.totals_bad.is_empty() { "all add up".to_string() } else { run.totals_bad.join("; ") },
            parts.join(" + "),
            t.as_ref().map_or(0, |t| t.sum.people),
            t.as_ref().map_or(0, |t| t.sum.households),
            t.as_ref().map_or(0, |t| t.sum.homes),
            t.as_ref().map_or(0, |t| t.sum.buildings),
            t.as_ref().map_or(0, |t| t.sum.jobs),
            map.people,
            map.households,
            crate::works::pounds(t.as_ref().map_or(0, |t| t.council_cash_p)),
            t.as_ref().map_or(0, |t| t.councils.len())
        ),
    );

    // ---- 7. Each council governs its own.
    let join_tick = rec.map_or(Tick::MAX, |c| c.formed);
    let mut tax: std::collections::BTreeMap<(String, String), usize> = Default::default();
    let mut tax_wrong = 0;
    for e in w.ledger.iter().filter(|e| e.tick >= join_tick) {
        let Account::Household(h) = e.from else {
            continue;
        };
        if e.reason != "council tax" && !e.reason.starts_with("rent") {
            continue;
        }
        let Some(hh) = w.households.get(h.index()) else {
            continue;
        };
        if w.places[hh.home.index()].building.index() < n0 {
            continue;
        }
        let v = w.village_of_household(h);
        if !matches!(e.to, Account::Parish | Account::Council(_)) {
            continue;
        }
        if e.to != w.council_of(v) {
            tax_wrong += 1;
        }
        *tax.entry((w.village_name(v), w.council_label(e.to)))
            .or_default() += 1;
    }
    let both_paid = tax
        .keys()
        .map(|(v, _)| v.clone())
        .collect::<std::collections::BTreeSet<_>>()
        .len()
        == 2;
    check(
        &mut r,
        "Two councils go on governing after the join: households in the new houses pay their own village's council",
        tax_wrong == 0 && both_paid && w.region.villages[1].council == Some(1),
        format!(
            "Rent and council tax from households in the new houses since they joined: {}; paid to another village's council: {tax_wrong}. No council was merged: Brackford's parish council and Alderfield Parish Council each keep their own villages and books",
            tax.iter().map(|((v, c), n)| format!("{n} from {v} to {c}")).collect::<Vec<_>>().join(", ")
        ),
    );

    // ---- 8. People cross the old line.
    let c = &run.crossing;
    check(
        &mut r,
        "People cross from one village to the other, including from the new houses",
        !c.east_west.is_empty() && !c.west_east.is_empty() && !c.from_new.is_empty(),
        format!(
            "Seen at a place in the other village during the run (hourly): {} people from Brackford at Alderfield's places, {} from Alderfield at Brackford's; {} of them live in the new houses. Where: {}",
            c.east_west.len(),
            c.west_east.len(),
            c.from_new.len(),
            c.kinds.iter().map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", ")
        ),
    );

    // ---- 9. A name of its own, the villages keeping theirs.
    let named = run
        .done
        .iter()
        .find(|d| d.what.contains("names"))
        .and_then(|d| d.said.first().cloned());
    let mut probe = w.clone();
    let refused_unknown = probe
        .submit(Command::NameConurbation {
            conurbation: 9,
            name: "Nowhere".into(),
        })
        .is_err();
    let refused_long = probe
        .submit(Command::NameConurbation {
            conurbation: 0,
            name: "x".repeat(crate::conurbation::NAME_MAX + 1),
        })
        .is_err();
    let off = probe.submit(Command::NameConurbation {
        conurbation: 0,
        name: " ".into(),
    });
    let label_off = probe.conurbation_name(0);
    check(
        &mut r,
        "The player may name the joined villages; the villages keep their own names",
        named.as_ref().is_some_and(|n| n.is_ok())
            && w.conurbation_name(0) == METRO_NAME
            && w.village_name(VillageId(0)) == base.villages[0].name
            && w.village_name(VillageId(1)) == base.villages[1].name
            && refused_unknown
            && refused_long
            && off.is_ok()
            && label_off == "Brackford and Alderfield",
        format!(
            "Named: {}; called {} on the panel; villages still {} and {}. Refused: an unknown conurbation ({refused_unknown}), a name over {} letters ({refused_long}). Taking the name off: {} (then called {label_off})",
            named.map_or("not tried".into(), |n| n.unwrap_or_else(|e| format!("refused: {e}"))),
            w.conurbation_name(0),
            w.village_name(VillageId(0)),
            w.village_name(VillageId(1)),
            crate::conurbation::NAME_MAX,
            off.unwrap_or_else(|e| format!("refused: {e}"))
        ),
    );

    // ---- 10. A third village grows in; a council looking after two is
    // counted once.
    let mut third = w.clone();
    // Upwick: a lane on from Meadow Way's end to the north-west, two
    // cottages beside it, the village's centre beyond them.
    let meadow_end = third
        .roads
        .iter()
        .find(|x| x.name == "Meadow Way")
        .map(|x| x.b);
    let mut third_said = Vec::new();
    if let Some(b) = meadow_end {
        let end = PosMm::new(b.x - 45_000, b.y + 75_000, 0);
        third_said.push(third.submit(Command::FoundVillage {
            name: "Upwick".into(),
            centre: PosMm::new(b.x - 60_000, b.y + 115_000, 0),
            own_council: false,
        }));
        third_said.push(third.submit(Command::BuildRoad {
            a: b,
            b: end,
            kind: EdgeKind::Street,
            bend: None,
            raised: false,
        }));
        for k in [2, 4] {
            let on = lerp(b, end, k, 5);
            let near = PosMm::new(on.x - 11_000, on.y - 6_000, 0);
            if let Some(p) = street_pose(&third.graph, near, 8_000, 30_000) {
                third_said.push(third.submit(Command::PlaceBuildingAt {
                    def: "ec.cottage".into(),
                    front: p.front,
                    face_x: p.face.0,
                    face_y: p.face.1,
                }));
            }
        }
    }
    let t3 = third.conurbation_totals(0);
    let rec3 = third.conurbs.list.first();
    check(
        &mut r,
        "A third village growing in joins the same conurbation, and a council that looks after two villages is counted once",
        third_said.iter().all(|s| s.is_ok())
            && rec3.is_some_and(|c| c.villages.len() == 3 && Some(c.formed) == rec.map(|x| x.formed) && c.name == METRO_NAME)
            && t3.as_ref().is_some_and(|t| t.councils.len() == 2 && t.sum == third.map_tally())
            && totals_problem(&third).is_none()
            && third.conurbation_violations().is_empty(),
        format!(
            "Upwick founded beyond Meadow Way, looked after by Brackford's council, a lane and two cottages built: {}. The record: {:?} since {} named {}; its councils: {} (Upwick's and Brackford's are one council, counted once); totals equal the map's: {}",
            third_said.iter().map(|s| match s { Ok(_) => "ok".to_string(), Err(e) => format!("refused: {e}") }).collect::<Vec<_>>().join(", "),
            rec3.map(|c| c.villages.iter().map(|v| third.village_name(*v)).collect::<Vec<_>>()),
            rec3.map_or("-".into(), |c| fmt_tick(c.formed)),
            rec3.map_or("-".into(), |c| c.name.clone()),
            t3.as_ref().map_or(0, |t| t.councils.len()),
            t3.as_ref().is_some_and(|t| t.sum == third.map_tally())
        ),
    );

    // ---- 11. Saved and reopened.
    let twin_same = run.twin.state_hash() == w.state_hash();
    let replay_same = crate::regiongen_report::replay(SEED, w).state_hash() == w.state_hash();
    let parts: Vec<&str> = crate::persist::chunks(w).iter().map(|c| c.0).collect();
    let again = World::load_string(&w.save_string());
    let kept = again.as_ref().is_ok_and(|a| {
        a.conurbs == w.conurbs && a.region == w.region && a.ledger.len() == w.ledger.len()
    });
    check(
        &mut r,
        "Saved and reopened, both villages' histories and the conurbation are kept",
        run.reopen_bad.is_empty() && twin_same && replay_same && parts.contains(&"conurbations") && kept,
        format!(
            "Saved and reopened every day ({} times), going on from the reopened copy: {}; the same world as a twin never reopened: {twin_same}; as the journal replayed on a blank map: {replay_same}. The save has a `conurbations` part; reopened, the record (formed {}, {} lines of history), both villages (founded on day {} and day {}, as the region was made), their councils' books and the ledger ({} entries) are the same: {kept}",
            run.reopened,
            if run.reopen_bad.is_empty() { "all the same".to_string() } else { run.reopen_bad.join("; ") },
            rec.map_or("-".into(), |c| fmt_tick(c.formed)),
            rec.map_or(0, |c| c.log.len()),
            day_of(w.region.villages[0].founded),
            day_of(w.region.villages[1].founded),
            w.ledger.len()
        ),
    );

    // ---- 12. Invariants.
    check(
        &mut r,
        "Every hour the world's invariants hold, the record of conurbations agreeing with the ground",
        run.problem_count == 0,
        format!(
            "{} hours checked (people, children's care, cars, money, villages and conurbations): {} problems{}. Lived {:.1} s",
            run.hours,
            run.problem_count,
            if run.problems.is_empty() { String::new() } else { format!(": {}", run.problems.join("; ")) },
            secs
        ),
    );

    // ---- 13. The green gap.
    let mut green = Run {
        w: start.clone(),
        twin: start.clone(),
        done: Vec::new(),
        problems: Vec::new(),
        problem_count: 0,
        totals_bad: Vec::new(),
        hours: 0,
        reopened: 0,
        reopen_bad: Vec::new(),
        crossing: Crossing::default(),
        join: None,
        new_from: n0,
    };
    green.go(&plan, &green_gap());
    let gw = &green.w;
    let g_parts: Vec<&str> = crate::persist::chunks(gw).iter().map(|c| c.0).collect();
    let (h0, h1) = homes_of(&start);
    let (g0, g1) = homes_of(gw);
    let g_gaps: Vec<String> = green
        .done
        .iter()
        .map(|d| format!("day {} {} m", d.day, d.gap_m))
        .collect();
    check(
        &mut r,
        "The green-gap version: both villages grow, the land by the brook is kept open, and they stay two places",
        green.done.iter().all(|d| d.said.iter().all(|s| s.is_ok()))
            && gw.conurbs.list.is_empty()
            && !g_parts.contains(&"conurbations")
            && gap_m(gw) * 1000 >= LINK_MM
            && g0 > h0
            && g1 > h1
            && green.problem_count == 0
            && green.reopen_bad.is_empty()
            && green.twin.state_hash() == gw.state_hash(),
        format!(
            "The same first steps ({}); gap after each: {}; at day {END_DAY} still {} m of open land between them, two built-up areas, no conurbation on record or in the save. Brackford {h0} -> {g0} homes, Alderfield {h1} -> {g1}; invariants every hour: {} problems; saved and reopened daily: {}",
            green.done.iter().map(|d| d.what.clone()).collect::<Vec<_>>().join("; "),
            g_gaps.join(", "),
            gap_m(gw),
            green.problem_count,
            if green.reopen_bad.is_empty() { "the same" } else { "differs" }
        ),
    );

    // ---- 14. One village: nothing new.
    let (one, _) = crate::fixture::build(crate::fixture::ACCEPTANCE_SEED);
    let one_parts: Vec<&str> = crate::persist::chunks(&one).iter().map(|c| c.0).collect();
    check(
        &mut r,
        "A map of one village, or of two still apart, has nothing new in it or its save",
        !one_parts.contains(&"conurbations")
            && one.conurbation_lines().is_empty()
            && one.joined_villages().is_empty()
            && !start_parts.contains(&"conurbations"),
        format!(
            "The 100-resident fixture: no conurbation part, no panel lines; seed 52 as generated and lived two days: no conurbation part (its panel says only: {})",
            start_lines.join(" / ")
        ),
    );

    r.panels.push(("The village panel at the end".into(), {
        let mut l = w.region_lines();
        l.extend(w.conurbation_lines());
        l
    }));
    r.panels.push((
        "The conurbation's history".into(),
        w.conurbs.list.iter().flat_map(|c| c.log.clone()).collect(),
    ));
    r.panels.push((
        "The green-gap version's panel at the end".into(),
        gw.conurbation_lines(),
    ));
    let steps = |d: &[Done]| -> Vec<String> {
        d.iter()
            .map(|d| {
                format!(
                    "Day {}: {} -> gap {} m, joined {}, homes {}/{}; {}",
                    d.day,
                    d.what,
                    d.gap_m,
                    d.joined,
                    d.homes.0,
                    d.homes.1,
                    d.said
                        .iter()
                        .map(|s| match s {
                            Ok(m) => m.clone(),
                            Err(e) => format!("REFUSED {e}"),
                        })
                        .collect::<Vec<_>>()
                        .join(" | ")
                )
            })
            .collect()
    };
    r.panels
        .push(("The growth, step by step".into(), steps(&run.done)));
    r.panels.push((
        "The green-gap version, step by step".into(),
        steps(&green.done),
    ));
    r.growth = run.done;
    r.green = green.done;
    r
}

pub fn markdown(r: &ConurbReport, build: &str, wall: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 66: two settlements grow until they touch (T-21 at G5)\n\nBuild {build}, {wall}. {pass}/{} checks pass.\n\n",
        r.checks.len()
    );
    for c in &r.checks {
        s.push_str(&format!(
            "- [{}] {}: {}\n",
            if c.pass { "x" } else { " " },
            c.name,
            c.detail
        ));
    }
    for (title, lines) in &r.panels {
        s.push_str(&format!("\n## {title}\n\n```\n{}\n```\n", lines.join("\n")));
    }
    s
}
