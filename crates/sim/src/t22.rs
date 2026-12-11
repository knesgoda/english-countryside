//! T-22 G1: shops with homes above them, in both reference worlds
//! (SYS-02, 04, 06, 07, 08, 10, 11, 21).
//!
//! The paired worlds (a village of about a hundred people and a dense
//! district of about three thousand, see `paired`) are each audited as
//! built and then watched through one ordinary weekday:
//!
//! - the shop and the homes above it keep separate occupants, doors and
//!   books (households live only in homes, one to a home; the shop, the
//!   flat door and the goods door are different doors; nothing passes
//!   between a shop's books and a household's except sales, wages and an
//!   owner's money in or out);
//! - upper floors are reached only by stairs, a storey at a time, and the
//!   stairs take time: every walk down from an upstairs home is watched on
//!   its way down and must reach each landing, and the street door, ten
//!   seconds a storey after setting off;
//! - nobody walks through a shop or a goods door to get somewhere else,
//!   and deliveries arrive at the goods door;
//! - ways meet only where the network has a junction (or a doorstep or
//!   landing) for them: anything else that crosses passes at least the
//!   clearance above or below.
//!
//! The audits are also run on copies with a fault put in by hand (each of
//! which the build commands would refuse), to show they can fail.

use crate::acceptance::Check;
use crate::audit::{CrossingAudit, MixedUseAudit, VerticalAudit};
use crate::construction::{STAIR_MM_PER_STOREY, STOREY_MM};
use crate::folk::WALK_MM_PER_TICK;
use crate::geo::EdgeKind;
use crate::model::*;
use crate::paired::{self, Paired};
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_tick};
use ec_sim_core::{PosMm, Tick};
use ec_sim_economy::ledger::{Account, Ledger, LedgerEntry};
use std::collections::{BTreeMap, BTreeSet};

pub const T22_NAME: &str = "t22-mixed-use";
pub const T22_VERSION: u32 = 1;

/// Seconds a storey of stairs takes at walking pace.
pub const STAIR_TICKS: Tick = (STAIR_MM_PER_STOREY / WALK_MM_PER_TICK) as Tick;

/// What one watched weekday showed.
#[derive(Clone, Debug, Default)]
pub struct Day {
    pub walks: u64,
    /// Walks that used stairs, and the flights they climbed or went down.
    pub stair_walks: u64,
    pub flights: u64,
    /// Walks down from upstairs, and landing-by-landing position checks made.
    pub walks_down: u64,
    pub landing_checks: u64,
    pub stair_misses: Vec<String>,
    /// Walks that passed through a shop door or a goods door on the way.
    pub through: Vec<String>,
    /// Sales at shops with homes above: (sales, units, pence).
    pub sales: BTreeMap<ShopId, (u64, i64, i64)>,
    /// Sales to a household living over that same shop: (sales, units).
    pub sales_upstairs: (u64, i64),
    /// Deliveries to shops with homes above: (shop, tick, units, at the goods door).
    pub deliveries: Vec<(ShopId, Tick, i64, bool)>,
    /// The followed shopkeeper's walks.
    pub followed: Vec<String>,
    /// Deliveries to the followed shop.
    pub followed_deliveries: Vec<String>,
}

#[derive(Clone, Debug)]
pub struct WorldResult {
    pub name: &'static str,
    pub seed: u64,
    pub day_no: u64,
    pub residents: usize,
    pub households: usize,
    pub buildings: usize,
    pub fill_days: u64,
    pub rejected: usize,
    /// Homes still empty once the town had filled.
    pub vacant: usize,
    pub crossing: CrossingAudit,
    pub vertical: VerticalAudit,
    pub mixed: MixedUseAudit,
    pub day: Day,
    pub invariants: Vec<String>,
    /// The followed shop and the people above it.
    pub case: Vec<String>,
    pub hash: u64,
}

#[derive(Clone, Debug)]
pub struct T22Report {
    pub worlds: Vec<WorldResult>,
    /// The same audits on the other fixture worlds: (world, ways audit,
    /// stairs audit).
    pub others: Vec<(&'static str, CrossingAudit, VerticalAudit)>,
    /// Faults put in by hand, and whether the audits caught them.
    pub controls: Vec<Check>,
    pub checks: Vec<Check>,
}

fn walk_summary(w: &World, t: &Trip) -> String {
    let (mut stairs, mut street, mut other) = (0, 0i64, 0i64);
    for e in &t.route.edges {
        let e = w.graph.edge(*e);
        match e.kind {
            EdgeKind::Stair => stairs += 1,
            EdgeKind::Street => street += e.length_mm,
            _ => other += e.length_mm,
        }
    }
    let mut parts = vec![];
    if stairs > 0 {
        parts.push(format!(
            "{stairs} flight(s) of stairs ({} s)",
            stairs as Tick * STAIR_TICKS
        ));
    }
    parts.push(format!("{} m of paths", other / 1000));
    parts.push(format!("{} m of street", street / 1000));
    format!(
        "{} sets off from {} for {}: {}; due {}",
        fmt_tick(t.depart),
        w.place(t.from).name,
        w.place(t.to).name,
        parts.join(", "),
        fmt_tick(t.arrive)
    )
}

/// Run the paired world through its watched weekday.
fn watch_day(p: &mut Paired) -> Day {
    let mut day = Day::default();
    let (start, end) = (at(p.day, 0, 0), at(p.day + 1, 0, 0));
    let followed = p.invited.first().map(|(_, people)| people[0]);
    let p_shop = p.shop;
    let w = &mut p.w;
    w.run_until(start);
    let retail: BTreeSet<NodeId> = w
        .places
        .iter()
        .filter(|pl| w.units[pl.unit.index()].usage == UnitUse::Retail)
        .map(|pl| pl.node)
        .collect();
    let goods: BTreeSet<NodeId> = w
        .accesses
        .iter()
        .filter(|a| a.kind == AccessKind::Service)
        .map(|a| a.node)
        .collect();
    let over_shop: BTreeMap<ShopId, BTreeSet<PlaceId>> = w
        .shops
        .iter()
        .filter_map(|s| {
            let b = w.units[s.unit.index()].building;
            let homes: BTreeSet<PlaceId> = w
                .places
                .iter()
                .filter(|pl| {
                    pl.building == b && w.units[pl.unit.index()].usage == UnitUse::Dwelling
                })
                .map(|pl| pl.id)
                .collect();
            (!homes.is_empty()).then_some((s.id, homes))
        })
        .collect();
    let mut seen: Vec<u64> = w.residents.iter().map(|r| r.trip_seq).collect();
    let mut ledger_seen = w.ledger.len();
    // Due landing checks: (resident, trip, height wanted, what it is).
    let mut due: BTreeMap<Tick, Vec<(ResidentId, u64, i64, String)>> = BTreeMap::new();
    while w.tick < end {
        let next_ev = w.events.keys().next().map(|k| k.0).unwrap_or(end);
        let next_ck = due.keys().next().copied().unwrap_or(end);
        let t = next_ev.min(next_ck).min(end);
        if t > w.tick {
            w.run_until(t);
            continue;
        }
        if let Some(list) = due.remove(&w.tick) {
            for (r, seq, want, what) in list {
                let res = w.resident(r);
                if res.trip_seq != seq || !matches!(res.state, ResState::Walking(_)) {
                    day.stair_misses.push(format!(
                        "{} {}: no longer on that walk at {}",
                        res.name,
                        what,
                        fmt_tick(w.tick)
                    ));
                    continue;
                }
                let z = w.resident_pos(r).z;
                day.landing_checks += 1;
                if z != want {
                    day.stair_misses.push(format!(
                        "{} {}: {} mm up at {}, not {} mm",
                        res.name,
                        what,
                        z,
                        fmt_tick(w.tick),
                        want
                    ));
                }
            }
        }
        if next_ev > w.tick {
            continue;
        }
        w.step();
        let now = w.tick - 1;
        // New walks.
        seen.resize(w.residents.len(), 0);
        for r in &w.residents {
            if r.trip_seq == seen[r.id.index()] {
                continue;
            }
            seen[r.id.index()] = r.trip_seq;
            let ResState::Walking(t) = &r.state else {
                continue;
            };
            if t.depart != now {
                continue;
            }
            day.walks += 1;
            let kinds: Vec<EdgeKind> = t
                .route
                .edges
                .iter()
                .map(|e| w.graph.edge(*e).kind)
                .collect();
            let flights = kinds.iter().filter(|k| **k == EdgeKind::Stair).count() as u64;
            if flights > 0 {
                day.stair_walks += 1;
                day.flights += flights;
            }
            let lead = kinds.iter().take_while(|k| **k == EdgeKind::Stair).count() as Tick;
            if lead > 0 {
                day.walks_down += 1;
                let z0 = w.graph.node(t.route.nodes[0]).pos.z;
                for j in 1..=lead {
                    let want = z0 - j as i64 * STOREY_MM;
                    due.entry(now + j * STAIR_TICKS).or_default().push((
                        r.id,
                        r.trip_seq,
                        want,
                        format!("{} s down the stairs", j * STAIR_TICKS),
                    ));
                }
                // A second before the bottom: still on the last flight.
                due.entry(now + lead * STAIR_TICKS - 1).or_default().push((
                    r.id,
                    r.trip_seq,
                    STOREY_MM * WALK_MM_PER_TICK / STAIR_MM_PER_STOREY,
                    "a second before the bottom".into(),
                ));
            }
            let n = t.route.nodes.len();
            if n > 2 {
                if let Some(x) = t.route.nodes[1..n - 1]
                    .iter()
                    .find(|x| retail.contains(x) || goods.contains(x))
                {
                    day.through.push(format!(
                        "{} on the way from {} to {} passes {}",
                        r.name,
                        w.place(t.from).name,
                        w.place(t.to).name,
                        w.graph.node(*x).label
                    ));
                }
            }
            if Some(r.id) == followed {
                day.followed.push(walk_summary(w, t));
            }
        }
        // New entries in the books.
        for e in &w.ledger[ledger_seen..] {
            match (&e.ledger, &e.from, &e.to, e.reason.as_str()) {
                (Ledger::Stock, Account::Shelf(s), Account::Pantry(h), "retail sale")
                    if over_shop.contains_key(s) =>
                {
                    let x = day.sales.entry(*s).or_default();
                    x.0 += 1;
                    x.1 += e.amount;
                    let home = w.households[h.index()].home;
                    if over_shop[s].contains(&home) {
                        day.sales_upstairs.0 += 1;
                        day.sales_upstairs.1 += e.amount;
                    }
                }
                (Ledger::Money, Account::Household(_), Account::ShopTill(s), "retail sale")
                    if over_shop.contains_key(s) =>
                {
                    day.sales.entry(*s).or_default().2 += e.amount;
                }
                (Ledger::Stock, Account::Payload(_), Account::Shelf(s), "delivery")
                    if over_shop.contains_key(s) =>
                {
                    let at_goods = e.reference.is_some_and(|sid| {
                        let sh = w.shipment(sid);
                        let goods_node = w.access(w.shops[sh.shop.index()].service_access).node;
                        w.carts[sh.cart.index()].node == goods_node
                            && w.cart_pos_at(sh.cart, e.tick) == w.graph.node(goods_node).pos
                    });
                    day.deliveries.push((*s, e.tick, e.amount, at_goods));
                    if *s == p_shop {
                        day.followed_deliveries.push(format!(
                            "{} {} units onto the shelf, the cart standing at {}",
                            fmt_tick(e.tick),
                            e.amount,
                            if at_goods {
                                "the goods door"
                            } else {
                                "the WRONG door"
                            }
                        ));
                    }
                }
                _ => {}
            }
        }
        ledger_seen = w.ledger.len();
    }
    day
}

/// The followed shop and who lives over it.
fn case_lines(p: &Paired) -> Vec<String> {
    let w = &p.w;
    let s = &w.shops[p.shop.index()];
    let b = &w.buildings[w.units[s.unit.index()].building.index()];
    let mut out = vec![format!(
        "{}: the shop ({}) on the ground floor, its goods door at the back ({})",
        b.name,
        w.place(s.place).name,
        w.access(s.service_access).label
    )];
    for home in &p.homes_above {
        let pl = w.place(*home);
        let floor = w.units[pl.unit.index()].floor;
        let hh = w.households.iter().find(|h| {
            h.home == *home
                && h.members
                    .iter()
                    .any(|r| w.resident(*r).state != ResState::Gone)
        });
        let who = match hh {
            Some(h) => {
                let people: Vec<String> = h
                    .members
                    .iter()
                    .map(|r| {
                        let r = w.resident(*r);
                        let job = r.job.map(|j| {
                            let j = &w.jobs[j.index()];
                            if j.place == s.place {
                                format!("{} here", j.title.to_lowercase())
                            } else {
                                format!("{} at {}", j.title.to_lowercase(), w.place(j.place).name)
                            }
                        });
                        format!(
                            "{} ({}{})",
                            r.name,
                            r.age,
                            job.map(|j| format!(", {j}")).unwrap_or_default()
                        )
                    })
                    .collect();
                format!("{}: {}", h.name, people.join(", "))
            }
            None => "empty".into(),
        };
        out.push(format!(
            "{} (floor {floor}, door {} m up, {} s of stairs from the street door): {who}",
            pl.name,
            w.graph.node(pl.node).pos.z / 1000,
            floor as Tick * STAIR_TICKS
        ));
    }
    let staff: Vec<String> = w
        .jobs
        .iter()
        .filter(|j| j.place == s.place)
        .map(|j| match j.holder {
            Some(r) => {
                let r = w.resident(r);
                let lives = if p.homes_above.contains(&r.home) {
                    "lives upstairs"
                } else {
                    "lives elsewhere"
                };
                format!("{} {} ({lives})", j.title, r.name)
            }
            None => format!("{} (vacant)", j.title),
        })
        .collect();
    out.push(format!("Staff: {}", staff.join("; ")));
    out
}

fn run_world(mut p: Paired) -> WorldResult {
    let vacant = p.w.vacant_homes().len();
    let crossing = p.w.crossing_audit();
    let vertical = p.w.vertical_audit();
    let day = watch_day(&mut p);
    let w = &p.w;
    WorldResult {
        name: p.name,
        seed: p.seed,
        day_no: p.day,
        residents: w.population(),
        households: w.live_households(),
        buildings: w.buildings.len() - 1,
        fill_days: p.build.days_to_fill,
        rejected: p.build.rejected.len(),
        vacant,
        crossing,
        vertical,
        mixed: w.mixed_use_audit(),
        invariants: w.check_invariants(),
        case: case_lines(&p),
        day,
        hash: w.state_hash(),
    }
}

/// Faults put in by hand on copies of the village, each something the
/// build commands refuse: does each audit catch its own?
fn controls(v: &World) -> Vec<Check> {
    let mut out = vec![];
    let mut c = |name: &str, caught: Vec<String>| {
        out.push(Check {
            name: name.into(),
            pass: !caught.is_empty(),
            detail: caught
                .first()
                .cloned()
                .unwrap_or_else(|| "not caught".into()),
        });
    };
    // A street laid straight across another, with no junction.
    let mut w = v.clone();
    let street = w
        .graph
        .edges
        .iter()
        .find(|e| !e.removed && e.kind == EdgeKind::Street && e.length_mm > 8_000)
        .cloned()
        .expect("a street");
    let (p, q) = (w.graph.node(street.a).pos, w.graph.node(street.b).pos);
    let mid = PosMm::new((p.x + q.x) / 2, (p.y + q.y) / 2, 0);
    let (dx, dy) = ((q.y - p.y).signum() * 10_000, (p.x - q.x).signum() * 10_000);
    let a = w
        .graph
        .add_node(PosMm::new(mid.x - dx, mid.y - dy, 0), "fault");
    let b = w
        .graph
        .add_node(PosMm::new(mid.x + dx, mid.y + dy, 0), "fault");
    w.graph
        .add_edge(a, b, EdgeKind::Street, "a street across with no junction");
    c(
        "A street across another with no junction is caught",
        w.crossing_audit().problems,
    );
    // A landing joined straight onto the street.
    let mut w = v.clone();
    let landing = w
        .graph
        .edges
        .iter()
        .find(|e| !e.removed && e.kind == EdgeKind::Stair)
        .map(|e| {
            if w.graph.node(e.a).pos.z > w.graph.node(e.b).pos.z {
                e.a
            } else {
                e.b
            }
        })
        .expect("a stair");
    let st = street.a;
    w.graph.add_edge(
        landing,
        st,
        EdgeKind::Footpath,
        "a path from the landing to the street",
    );
    c(
        "An upstairs landing joined straight to the street is caught",
        w.vertical_audit().problems,
    );
    // Stairs that take no time.
    let mut w = v.clone();
    if let Some(e) = w.graph.edges.iter_mut().find(|e| e.kind == EdgeKind::Stair) {
        e.length_mm = STOREY_MM;
    }
    c(
        "Stairs that take only 2 s are caught",
        w.vertical_audit().problems,
    );
    // Stock off the shelf into a pantry, unpaid.
    let mut w = v.clone();
    let (s, h) = (ShopId(0), HouseholdId(0));
    w.ledger.push(LedgerEntry {
        tick: w.tick,
        ledger: Ledger::Stock,
        from: Account::Shelf(s),
        to: Account::Pantry(h),
        amount: 3,
        reason: "retail sale".into(),
        reference: None,
    });
    c(
        "Stock taken from a shop unpaid is caught",
        w.mixed_use_audit().book_problems,
    );
    // The shop's takings paid into a household for no reason given.
    let mut w = v.clone();
    w.ledger.push(LedgerEntry {
        tick: w.tick,
        ledger: Ledger::Money,
        from: Account::ShopTill(s),
        to: Account::Household(h),
        amount: 500,
        reason: "help yourself".into(),
        reference: None,
    });
    c(
        "Takings moved into a household for no stated reason are caught",
        w.mixed_use_audit().book_problems,
    );
    // A household moved into the shop itself.
    let mut w = v.clone();
    let shop_place = w.shops[0].place;
    if let Some(hh) = w.households.iter_mut().find(|hh| !hh.members.is_empty()) {
        hh.home = shop_place;
    }
    c(
        "A household living in the shop is caught",
        w.mixed_use_audit().problems,
    );
    out
}

pub fn run() -> T22Report {
    let village = paired::village();
    let control_checks = controls(&village.w);
    let worlds = vec![run_world(village), run_world(paired::dense())];
    let others: Vec<(&'static str, CrossingAudit, VerticalAudit)> = [
        (
            "G0 acceptance village (100 people)",
            crate::fixture::build(crate::fixture::ACCEPTANCE_SEED).0,
        ),
        (
            "T-05 village (daily routine)",
            crate::t05::build(crate::t05::T05_SEED).0,
        ),
        (
            "T-30 crossroads",
            crate::t30::crossroads(crate::t30::T30_SEED).w,
        ),
        (
            "T-31 street with a road bridge and a footbridge",
            crate::t31::build(crate::t31::T31_SEED).w,
        ),
    ]
    .into_iter()
    .map(|(n, w)| (n, w.crossing_audit(), w.vertical_audit()))
    .collect();
    let mut checks = vec![];
    let mut check = |name: String, pass: bool, detail: String| {
        checks.push(Check { name, pass, detail });
    };
    for r in &worlds {
        let n = r.name;
        check(
            format!("{n}: built from a blank map with ordinary commands, every home filled"),
            r.rejected == 0 && r.residents > 0 && r.vacant == 0,
            format!(
                "{} people in {} households, {} buildings, filled in {} days; {} commands refused, {} homes empty",
                r.residents, r.households, r.buildings, r.fill_days, r.rejected, r.vacant
            ),
        );
        check(
            format!("{n}: ways cross only at a junction, or pass at least 4.5 m apart in height"),
            r.crossing.problems.is_empty() && r.crossing.grade_separated > 0,
            format!(
                "{} ways; {} pairs meet in plan away from a shared node, {} of them one over the other; {} road junctions all with records{}",
                r.crossing.ways,
                r.crossing.plan_crossings,
                r.crossing.grade_separated,
                r.crossing.vehicle_junctions,
                first(&r.crossing.problems)
            ),
        );
        check(
            format!("{n}: upstairs homes are reached only by stairs, 10 s a storey"),
            r.vertical.problems.is_empty() && r.vertical.upper_units > 0,
            format!(
                "{} upstairs units up to floor {}, {} flights of stairs{}",
                r.vertical.upper_units,
                r.vertical.highest_floor,
                r.vertical.stairs,
                first(&r.vertical.problems)
            ),
        );
        check(
            format!("{n}: shops and the homes above them keep separate occupants and doors"),
            r.mixed.problems.is_empty() && r.mixed.mixed_buildings > 0,
            format!(
                "{} buildings with a shop and homes; {} households live over a shop ({} people work in the shop below their home); shop front, home door and goods door are all different, and home to shop is by the street{}",
                r.mixed.mixed_buildings,
                r.mixed.households_over_shops,
                r.mixed.living_over_the_shop,
                first(&r.mixed.problems)
            ),
        );
        let flows: Vec<String> = r
            .mixed
            .flows
            .iter()
            .map(|(k, (n, amt))| format!("{k} x{n} ({amt})"))
            .collect();
        check(
            format!("{n}: only sales, wages and an owner's money pass between a shop's books and a household's"),
            r.mixed.book_problems.is_empty(),
            format!(
                "every entry between the two since the town was founded: {}{}",
                flows.join(", "),
                first(&r.mixed.book_problems)
            ),
        );
        check(
            format!("{n}: everyone walking down from upstairs reaches each landing, and the street door, 10 s a storey after setting off"),
            r.day.stair_misses.is_empty() && r.day.walks_down > 0,
            format!(
                "{} walks down watched with {} position checks; {} walks used stairs, {} flights in all{}",
                r.day.walks_down,
                r.day.landing_checks,
                r.day.stair_walks,
                r.day.flights,
                first(&r.day.stair_misses)
            ),
        );
        check(
            format!("{n}: nobody walks through a shop or a goods door to get somewhere else"),
            r.day.through.is_empty() && r.day.walks > 0,
            format!("{} walks{}", r.day.walks, first(&r.day.through)),
        );
        let sold: i64 = r.day.sales.values().map(|x| x.1).sum();
        let at_goods = r.day.deliveries.iter().filter(|d| d.3).count();
        check(
            format!("{n}: shops with homes above trade, and their deliveries come in at the goods door"),
            sold > 0 && at_goods == r.day.deliveries.len(),
            format!(
                "{} units sold in {} sales ({} units to people living over that shop); {} deliveries, {} at the goods door",
                sold,
                r.day.sales.values().map(|x| x.0).sum::<u64>(),
                r.day.sales_upstairs.1,
                r.day.deliveries.len(),
                at_goods
            ),
        );
        check(
            format!("{n}: every check on the world holds at the end of the day"),
            r.invariants.is_empty(),
            format!("{} problems{}", r.invariants.len(), first(&r.invariants)),
        );
    }
    let bad: Vec<String> = others
        .iter()
        .flat_map(|(n, c, v)| {
            c.problems
                .iter()
                .chain(&v.problems)
                .map(move |p| format!("{n}: {p}"))
        })
        .collect();
    check(
        "The same audits pass on every other fixture world".into(),
        bad.is_empty(),
        format!(
            "{}{}",
            others
                .iter()
                .map(|(n, c, v)| format!(
                    "{n}: {} ways, {} one over another, {} flights of stairs",
                    c.ways, c.grade_separated, v.stairs
                ))
                .collect::<Vec<_>>()
                .join("; "),
            first(&bad)
        ),
    );
    let caught = control_checks.iter().filter(|c| c.pass).count();
    check(
        "The audits catch faults put in by hand".into(),
        caught == control_checks.len(),
        format!("{caught} of {} caught", control_checks.len()),
    );
    T22Report {
        worlds,
        others,
        controls: control_checks,
        checks,
    }
}

fn first(v: &[String]) -> String {
    match v.first() {
        Some(x) if v.len() > 1 => format!("; {} problems, first: {x}", v.len()),
        Some(x) => format!("; {x}"),
        None => String::new(),
    }
}

pub fn markdown(rep: &T22Report, build: &str, wall: &str) -> String {
    let pass = rep.checks.iter().filter(|c| c.pass).count();
    let mut md = format!(
        "# T-22 G1: shops with homes above them, in both reference worlds\n\n- Fixture: {T22_NAME} v{T22_VERSION} on {} v{} (village seed 0x{:X}, dense district seed 0x{:X})\n- Build: {build}\n- Wall time: {wall}\n- Checks: {pass} of {} pass\n\n",
        paired::PAIRED_NAME,
        paired::PAIRED_VERSION,
        paired::VILLAGE_SEED,
        paired::DENSE_SEED,
        rep.checks.len()
    );
    md.push_str("Two towns laid out on a blank map with ordinary build commands and filled by arriving households: a village of cottages and terraces with two village shops (a flat over each), and a dense district of blocks of flats and corner shops (two flats over each). Each world is audited as built, then watched through one weekday. Stairs take 10 s a storey (13 m of level walking each; provisional).\n\n");
    md.push_str("| Result | Check | Detail |\n|---|---|---|\n");
    for c in &rep.checks {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail.replace('|', "/")
        ));
    }
    for r in &rep.worlds {
        md.push_str(&format!(
            "\n## {}\n\n- {} people in {} households, {} buildings; watched day: {} (day {})\n- Final state hash: {:016x}\n\n",
            r.name,
            r.residents,
            r.households,
            r.buildings,
            fmt_tick(at(r.day_no, 0, 0)).replace(" 00:00:00", ""),
            r.day_no,
            r.hash
        ));
        md.push_str("The followed shop:\n\n");
        for l in &r.case {
            md.push_str(&format!("- {l}\n"));
        }
        if !r.day.followed.is_empty() {
            md.push_str("\nThe shopkeeper living upstairs, on the watched day:\n\n");
            for l in &r.day.followed {
                md.push_str(&format!("- {l}\n"));
            }
        }
        if !r.day.followed_deliveries.is_empty() {
            md.push_str("\nDeliveries to the followed shop:\n\n");
            for l in &r.day.followed_deliveries {
                md.push_str(&format!("- {l}\n"));
            }
        }
    }
    md.push_str("\n## The same audits on the other fixture worlds\n\n| World | Ways | Meet in plan away from a node | One over another | Road junctions | Flights of stairs | Problems |\n|---|---|---|---|---|---|---|\n");
    for (n, c, v) in &rep.others {
        md.push_str(&format!(
            "| {n} | {} | {} | {} | {} | {} | {} |\n",
            c.ways,
            c.plan_crossings,
            c.grade_separated,
            c.vehicle_junctions,
            v.stairs,
            c.problems.len() + v.problems.len()
        ));
    }
    md.push_str("\n## Faults put in by hand\n\nEach is something the build commands refuse, written straight into a copy of the village to show the audit catches it.\n\n| Result | Fault | What the audit said |\n|---|---|---|\n");
    for c in &rep.controls {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            if c.pass { "CAUGHT" } else { "MISSED" },
            c.name,
            c.detail.replace('|', "/")
        ));
    }
    md.push_str("\n## Not in this run\n\n- Lifts, and stairs that are quicker down than up: every storey takes 10 s either way for now.\n- Utilities, underground and surface transit with transfers (T-22 G2).\n- Building work while people live upstairs (T-23, G3).\n");
    md
}
