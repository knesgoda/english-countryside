//! Structural audits of a built world (T-22 G1, SYS-02/04/21): ways meet
//! only where the network has a node for it, upper floors are reached only
//! by timed stairs, and the units of a mixed building keep their own doors,
//! occupants and books.
//!
//! Each audit reads the world and lists what it found wrong in plain words;
//! an empty list is a pass. The audits never change the world.

use crate::construction::{CLEARANCE_MM, STAIR_MM_PER_STOREY, STOREY_MM};
use crate::geo::{EdgeKind, Mode};
use crate::model::{AccessKind, ResState, UnitUse};
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::PosMm;
use ec_sim_economy::ledger::{Account, Ledger};
use ec_sim_geography::junction::vehicle_arm;
use std::collections::{BTreeMap, BTreeSet};

/// Size of the plan grid used to find ways near each other.
const CELL_MM: i64 = 50_000;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct CrossingAudit {
    /// Ways checked (stairs are checked by the vertical audit).
    pub ways: usize,
    /// Pairs of ways that cross or touch in plan away from a node they share.
    pub plan_crossings: usize,
    /// Of those, the pairs that pass at least the clearance apart (bridges).
    pub grade_separated: usize,
    /// Ground nodes where three or more vehicle ways meet.
    pub vehicle_junctions: usize,
    pub problems: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct VerticalAudit {
    /// Units above the ground floor with a door of their own.
    pub upper_units: usize,
    pub stairs: usize,
    /// Escalators down to underground platforms (Section 46).
    pub escalators: usize,
    pub highest_floor: u32,
    pub problems: Vec<String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MixedUseAudit {
    /// Buildings with a shop and at least one home.
    pub mixed_buildings: usize,
    /// Households living in those buildings.
    pub households_over_shops: usize,
    /// People working in the shop below their own home.
    pub living_over_the_shop: usize,
    /// Ledger entries between a shop's books and a household's, by reason:
    /// (entries, total amount).
    pub flows: BTreeMap<String, (u64, i64)>,
    /// Homes, doors and occupants.
    pub problems: Vec<String>,
    /// The books.
    pub book_problems: Vec<String>,
}

fn cross(ax: i128, ay: i128, bx: i128, by: i128) -> i128 {
    ax * by - ay * bx
}

/// Where segments p and q meet in plan, inclusive of their ends, with each
/// one's height there. Collinear overlaps report their first shared point.
fn plan_meet(p1: PosMm, p2: PosMm, q1: PosMm, q2: PosMm) -> Option<(PosMm, i64, i64)> {
    let (rx, ry) = ((p2.x - p1.x) as i128, (p2.y - p1.y) as i128);
    let (sx, sy) = ((q2.x - q1.x) as i128, (q2.y - q1.y) as i128);
    let (wx, wy) = ((q1.x - p1.x) as i128, (q1.y - p1.y) as i128);
    let den = cross(rx, ry, sx, sy);
    let z_on = |a: PosMm, b: PosMm, num: i128, den: i128| -> i64 {
        a.z + ((b.z - a.z) as i128 * num / den) as i64
    };
    if den == 0 {
        if cross(wx, wy, rx, ry) != 0 {
            return None;
        }
        // Collinear: the first end of one that lies on the other.
        let on = |a: PosMm, b: PosMm, c: PosMm| -> Option<i64> {
            let (dx, dy) = ((b.x - a.x) as i128, (b.y - a.y) as i128);
            let l2 = dx * dx + dy * dy;
            let t = (c.x - a.x) as i128 * dx + (c.y - a.y) as i128 * dy;
            (l2 > 0 && (0..=l2).contains(&t)).then(|| z_on(a, b, t, l2))
        };
        for c in [q1, q2] {
            if let Some(z) = on(p1, p2, c) {
                return Some((c, z, c.z));
            }
        }
        for c in [p1, p2] {
            if let Some(z) = on(q1, q2, c) {
                return Some((c, c.z, z));
            }
        }
        return None;
    }
    let (mut den, mut t, mut u) = (den, cross(wx, wy, sx, sy), cross(wx, wy, rx, ry));
    if den < 0 {
        den = -den;
        t = -t;
        u = -u;
    }
    if t < 0 || t > den || u < 0 || u > den {
        return None;
    }
    let pt = PosMm::new(
        p1.x + (rx * t / den) as i64,
        p1.y + (ry * t / den) as i64,
        0,
    );
    Some((pt, z_on(p1, p2, t, den), z_on(q1, q2, u, den)))
}

fn metres(p: PosMm) -> String {
    format!("({}, {})", p.x / 1000, p.y / 1000)
}

impl World {
    /// Ways that cross in plan either share a node there (and a junction
    /// record where three or more vehicle ways meet) or pass at least the
    /// clearance apart, one over the other. Nothing passes through a
    /// building.
    pub fn crossing_audit(&self) -> CrossingAudit {
        let g = &self.graph;
        let mut out = CrossingAudit::default();
        let live: Vec<&ec_sim_geography::graph::Edge> = g
            .edges
            .iter()
            .filter(|e| !e.removed && e.kind != EdgeKind::Stair)
            .collect();
        out.ways = live.len();
        let mut cells: BTreeMap<(i64, i64), Vec<usize>> = BTreeMap::new();
        for (i, e) in live.iter().enumerate() {
            let (p, q) = (g.node(e.a).pos, g.node(e.b).pos);
            let (x0, x1) = (
                p.x.min(q.x).div_euclid(CELL_MM),
                p.x.max(q.x).div_euclid(CELL_MM),
            );
            let (y0, y1) = (
                p.y.min(q.y).div_euclid(CELL_MM),
                p.y.max(q.y).div_euclid(CELL_MM),
            );
            for cx in x0..=x1 {
                for cy in y0..=y1 {
                    cells.entry((cx, cy)).or_default().push(i);
                }
            }
        }
        let mut seen: BTreeSet<(usize, usize)> = BTreeSet::new();
        for list in cells.values() {
            for (k, &i) in list.iter().enumerate() {
                for &j in &list[k + 1..] {
                    if !seen.insert((i.min(j), i.max(j))) {
                        continue;
                    }
                    let (a, b) = (live[i], live[j]);
                    if [a.a, a.b].iter().any(|n| *n == b.a || *n == b.b) {
                        continue;
                    }
                    let (p1, p2) = (g.node(a.a).pos, g.node(a.b).pos);
                    let (q1, q2) = (g.node(b.a).pos, g.node(b.b).pos);
                    let Some((pt, za, zb)) = plan_meet(p1, p2, q1, q2) else {
                        continue;
                    };
                    out.plan_crossings += 1;
                    if (za - zb).abs() >= CLEARANCE_MM {
                        out.grade_separated += 1;
                    } else {
                        out.problems.push(format!(
                            "{} and {} meet at {} without a junction ({} m apart in height)",
                            a.label,
                            b.label,
                            metres(pt),
                            (za - zb).abs() / 1000
                        ));
                    }
                }
            }
        }
        // Where three or more vehicle ways meet on the ground, a junction
        // record says who gives way.
        for n in &g.nodes {
            if n.pos.z != 0 {
                continue;
            }
            let arms = g.adjacency[n.id.index()]
                .iter()
                .filter(|e| {
                    let e = g.edge(**e);
                    !e.removed && vehicle_arm(e.kind)
                })
                .count();
            if arms < 3 {
                continue;
            }
            out.vehicle_junctions += 1;
            if self.junctions.junction_at(n.id).is_none_or(|j| j.removed) {
                out.problems.push(format!(
                    "{arms} roads meet at {} with no junction record",
                    metres(n.pos)
                ));
            }
        }
        // No way runs through a building.
        for e in &live {
            let (p, q) = (g.node(e.a).pos, g.node(e.b).pos);
            for f in &g.footprints {
                if ec_sim_geography::graph::bbox_overlaps(p, q, f) && f.blocks_segment(p, q) {
                    out.problems.push(format!(
                        "{} runs through {}",
                        e.label,
                        self.buildings[f.building.index()].name
                    ));
                }
            }
        }
        out
    }

    /// Every stair is one storey, straight up, and takes a storey's time;
    /// landings lead only to stairs; every unit above the ground has its
    /// door on its own floor, reached from the street by exactly that many
    /// flights.
    pub fn vertical_audit(&self) -> VerticalAudit {
        let g = &self.graph;
        let mut out = VerticalAudit::default();
        for e in g
            .edges
            .iter()
            .filter(|e| !e.removed && e.kind == EdgeKind::Stair)
        {
            let (p, q) = (g.node(e.a).pos, g.node(e.b).pos);
            // Down to an underground platform: escalators and passages,
            // straight down, timed (Section 46).
            if p.z.min(q.z) < 0 {
                out.escalators += 1;
                if p.x != q.x || p.y != q.y || (p.z - q.z).abs() != crate::lines::METRO_DEPTH_MM {
                    out.problems.push(format!(
                        "{} does not go straight down to the platform ({} to {})",
                        e.label,
                        metres(p),
                        metres(q)
                    ));
                }
                if e.length_mm != crate::lines::access_walk_mm() {
                    out.problems.push(format!(
                        "{} takes {} s, not {} s",
                        e.label,
                        crate::lines::walk_ticks(e.length_mm),
                        crate::lines::walk_ticks(crate::lines::access_walk_mm())
                    ));
                }
                continue;
            }
            out.stairs += 1;
            if p.x != q.x || p.y != q.y || (p.z - q.z).abs() != STOREY_MM {
                out.problems.push(format!(
                    "{} is not one storey straight up ({} to {})",
                    e.label,
                    metres(p),
                    metres(q)
                ));
            }
            if e.length_mm != STAIR_MM_PER_STOREY {
                out.problems.push(format!(
                    "{} takes {} s, not {} s",
                    e.label,
                    e.length_mm / crate::folk::WALK_MM_PER_TICK,
                    STAIR_MM_PER_STOREY / crate::folk::WALK_MM_PER_TICK
                ));
            }
        }
        for n in &g.nodes {
            if n.pos.z < 0 {
                // An underground platform joins nothing but its escalators.
                let other = g.adjacency[n.id.index()]
                    .iter()
                    .map(|e| g.edge(*e))
                    .any(|e| !e.removed && e.kind != EdgeKind::Stair);
                if other {
                    out.problems.push(format!(
                        "{} at {} is underground and joined to something other than escalators",
                        n.label,
                        metres(n.pos)
                    ));
                }
                continue;
            }
            if n.pos.z == 0 {
                continue;
            }
            // A landing is any raised node a stair reaches, whatever order
            // its edges were added in; it may join nothing but stairs.
            let kinds: Vec<EdgeKind> = g.adjacency[n.id.index()]
                .iter()
                .map(|e| g.edge(*e))
                .filter(|e| !e.removed)
                .map(|e| e.kind)
                .collect();
            if kinds.contains(&EdgeKind::Stair) && kinds.iter().any(|k| *k != EdgeKind::Stair) {
                out.problems.push(format!(
                    "{} at {} is a landing joined to something other than stairs",
                    n.label,
                    metres(n.pos)
                ));
            }
        }
        for p in &self.places {
            let u = &self.units[p.unit.index()];
            if u.floor == 0 {
                continue;
            }
            out.upper_units += 1;
            out.highest_floor = out.highest_floor.max(u.floor);
            let at = g.node(p.node).pos;
            if at.z != u.floor as i64 * STOREY_MM {
                out.problems.push(format!(
                    "{} is on floor {} but its door is {} m up",
                    p.name,
                    u.floor,
                    at.z / 1000
                ));
                continue;
            }
            // Down the stairs only, to the ground.
            let mut n = p.node;
            let mut flights = 0u32;
            let mut stair_mm = 0i64;
            while g.node(n).pos.z > 0 && flights <= u.floor {
                let down = g.adjacency[n.index()].iter().map(|e| g.edge(*e)).find(|e| {
                    !e.removed
                        && e.kind == EdgeKind::Stair
                        && g.node(e.other(n)).pos.z < g.node(n).pos.z
                });
                let Some(e) = down else { break };
                flights += 1;
                stair_mm += e.length_mm;
                n = e.other(n);
            }
            if g.node(n).pos.z != 0 || flights != u.floor {
                out.problems.push(format!(
                    "{} (floor {}) has no stair down to the ground",
                    p.name, u.floor
                ));
                continue;
            }
            if stair_mm != u.floor as i64 * STAIR_MM_PER_STOREY {
                out.problems
                    .push(format!("{} has stairs of the wrong length", p.name));
            }
            // The stair door at the bottom opens onto a way out.
            let out_door = g.adjacency[n.index()]
                .iter()
                .map(|e| g.edge(*e))
                .any(|e| !e.removed && e.kind != EdgeKind::Stair && e.kind.allows(Mode::Walk));
            if !out_door {
                out.problems.push(format!(
                    "{}: the stair door at the bottom leads nowhere",
                    p.name
                ));
            }
        }
        out
    }

    /// In every building with a shop and homes: households live only in
    /// homes, one household to a home; shop and homes have their own doors;
    /// and nothing passes between the shop's books and a household's except
    /// sales, wages and an owner's money in or out.
    pub fn mixed_use_audit(&self) -> MixedUseAudit {
        let mut out = MixedUseAudit::default();
        // Households in homes, one to a home.
        let mut homes: BTreeMap<PlaceId, HouseholdId> = BTreeMap::new();
        for h in &self.households {
            let live = h
                .members
                .iter()
                .any(|r| self.resident(*r).state != ResState::Gone);
            if !live {
                continue;
            }
            let u = &self.units[self.place(h.home).unit.index()];
            if u.usage != UnitUse::Dwelling {
                out.problems.push(format!(
                    "{} lives in {}, which is not a home",
                    h.name,
                    self.place(h.home).name
                ));
            }
            if let Some(o) = homes.insert(h.home, h.id) {
                out.problems.push(format!(
                    "{} and {} share {}",
                    self.households[o.index()].name,
                    h.name,
                    self.place(h.home).name
                ));
            }
        }
        for s in &self.shops {
            if self.units[s.unit.index()].usage != UnitUse::Retail {
                out.problems
                    .push(format!("{} is not in a shop unit", s.name));
            }
        }
        // Mixed buildings: separate doors.
        for b in &self.buildings {
            let places: Vec<&crate::model::Place> =
                self.places.iter().filter(|p| p.building == b.id).collect();
            let shops: Vec<&ec_sim_economy::ledger::Shop> = self
                .shops
                .iter()
                .filter(|s| self.units[s.unit.index()].building == b.id)
                .collect();
            let dwellings: Vec<&&crate::model::Place> = places
                .iter()
                .filter(|p| self.units[p.unit.index()].usage == UnitUse::Dwelling)
                .collect();
            if shops.is_empty() || dwellings.is_empty() {
                continue;
            }
            out.mixed_buildings += 1;
            for s in &shops {
                let front = self.place(s.place).node;
                let goods = self.access(s.service_access).node;
                if self.access(s.service_access).kind != AccessKind::Service {
                    out.problems
                        .push(format!("{}: deliveries do not use a goods door", s.name));
                }
                if front == goods {
                    out.problems
                        .push(format!("{}: goods come in by the shop door", s.name));
                }
                for d in &dwellings {
                    if d.node == front || d.node == goods {
                        out.problems
                            .push(format!("{} shares a door with {}", d.name, s.name));
                    }
                    // From home to the shop, out of one door and in by the
                    // other: the way passes along the street, not through.
                    match self.graph.route_open(d.node, front, Mode::Walk) {
                        Some(r) => {
                            // Out onto the street: some point of the way is on one.
                            let via_street = r.nodes.iter().any(|n| {
                                self.graph.adjacency[n.index()].iter().any(|e| {
                                    let e = self.graph.edge(*e);
                                    !e.removed && e.kind == EdgeKind::Street
                                })
                            });
                            let via_goods = r.nodes.contains(&goods);
                            if !via_street || via_goods {
                                out.problems.push(format!(
                                    "{} reaches {} without going out to the street",
                                    d.name, s.name
                                ));
                            }
                        }
                        None => out
                            .problems
                            .push(format!("{} cannot walk to {}", d.name, s.name)),
                    }
                    let Some(&h) = homes.get(&d.id) else { continue };
                    out.households_over_shops += 1;
                    out.living_over_the_shop += self.households[h.index()]
                        .members
                        .iter()
                        .filter(|r| {
                            self.resident(**r)
                                .job
                                .is_some_and(|j| self.jobs[j.index()].place == s.place)
                        })
                        .count();
                }
            }
        }
        // Books: what passes between a shop's accounts and a household's.
        let shop_side = |a: &Account| matches!(a, Account::ShopTill(_) | Account::Shelf(_));
        let home_side = |a: &Account| matches!(a, Account::Household(_) | Account::Pantry(_));
        let mut sales: BTreeMap<(u64, ShopId, HouseholdId), (i64, i64)> = BTreeMap::new();
        for e in &self.ledger {
            let (from_shop, to_shop) = (shop_side(&e.from), shop_side(&e.to));
            let (from_home, to_home) = (home_side(&e.from), home_side(&e.to));
            if !((from_shop && to_home) || (from_home && to_shop)) {
                continue;
            }
            let f = out.flows.entry(e.reason.clone()).or_default();
            f.0 += 1;
            f.1 += e.amount;
            let ok = match (&e.ledger, &e.from, &e.to, e.reason.as_str()) {
                (Ledger::Stock, Account::Shelf(s), Account::Pantry(h), "retail sale") => {
                    sales.entry((e.tick, *s, *h)).or_default().0 += e.amount;
                    true
                }
                (Ledger::Money, Account::Household(h), Account::ShopTill(s), "retail sale") => {
                    sales.entry((e.tick, *s, *h)).or_default().1 += e.amount;
                    true
                }
                // Bought at the shop's market stall (Section 68).
                (Ledger::Money, Account::Household(_), Account::ShopTill(_), "market sale") => true,
                (
                    Ledger::Money,
                    Account::ShopTill(_),
                    Account::Household(_),
                    crate::demolition::CLOSING_MONEY,
                ) => true,
                (Ledger::Money, Account::ShopTill(_), Account::Household(_), "wages")
                | (
                    Ledger::Money,
                    Account::ShopTill(_),
                    Account::Household(_),
                    "owner's drawings",
                )
                | (
                    Ledger::Money,
                    Account::Household(_),
                    Account::ShopTill(_),
                    "owner's investment",
                ) => true,
                _ => false,
            };
            if !ok {
                out.book_problems.push(format!(
                    "{:?} {} from {:?} to {:?} ({}) at tick {}",
                    e.ledger, e.amount, e.from, e.to, e.reason, e.tick
                ));
            }
        }
        for ((t, s, h), (units, pence)) in sales {
            if (units > 0) != (pence > 0) || units < 0 || pence < 0 {
                out.book_problems.push(format!(
                    "{} took {units} from {} for {pence}p at tick {t}",
                    self.households[h.index()].name,
                    self.shops[s.index()].name
                ));
            }
        }
        out
    }
}
