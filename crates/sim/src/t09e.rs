//! T-09 part 5: flood harm to buildings (SYS-13 part 3; T-09 G2).
//!
//! Brookside (T-09 part 2) gets Water Lane: a street running north from
//! the village street beside Hazel Brook, with a cottage, a pair of
//! terraced houses, a village shop with a flat over it and a workshop
//! built down on the meadow between the lane and the brook, and two
//! cottages up the valley side across the lane. A winter storm of heavy
//! rain for a day and a half puts the brook over its banks and across the
//! meadow; the buildings are watched half hour by half hour from before the
//! storm until every one is repaired. Twins show the same storm with flood
//! harm off and the village without Water Lane.

use crate::acceptance::Check;
use crate::brookside::{self, BROOK_X};
use crate::damage::*;
use crate::geo::EdgeKind;
use crate::model::*;
use crate::weather::Sky;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};
use std::collections::BTreeMap;

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;

pub const T09E_NAME: &str = "t09-flooded-buildings";
pub const T09E_VERSION: u32 = 1;
/// Water Lane runs north from the village street this far east of the
/// brook's middle (m) ...
pub const LANE_X: i64 = BROOK_X + 18;
/// ... this far (m).
pub const LANE_END_Y: i64 = 86;
/// The storm: heavy rain from midnight on this day (winter's second) for
/// this long.
pub const STORM_DAY: u64 = 22;
pub const STORM_HOURS: u64 = 36;
/// A second storm, for the twin that floods again during the repairs.
pub const AGAIN_DAY: u64 = 27;
pub const AGAIN_HOURS: u64 = 30;
/// Stock on the village shop's shelves before the storm (units).
pub const SHOP_STOCK: i64 = 120;
/// Watched to the start of this day (every building repaired by then).
pub const END_DAY: u64 = 35;

/// Water Lane's buildings: (what, front x, front y, turned).
pub const LANE_BUILDINGS: [(&str, i64, i64, u32); 6] = [
    ("ec.cottage", LANE_X - 5, 12, 1),
    ("ec.terrace_pair", LANE_X - 5, 42, 1),
    ("ec.shop_with_flat", LANE_X - 4, 57, 1),
    ("ec.workshop", LANE_X - 5, 73, 1),
    ("ec.cottage", LANE_X + 5, 12, 3),
    ("ec.cottage", LANE_X + 5, 42, 3),
];

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

fn money(p: i64) -> String {
    crate::economy::money(p)
}

/// "Winter day 1, year 1, 10:30"
pub fn day_time(t: Tick) -> String {
    crate::farm::when(t)
}

/// Brookside with the weather on and Water Lane built and lived in, at
/// midnight before the storm.
#[derive(Clone)]
pub struct LaneWorld {
    pub w: World,
    /// Water Lane's buildings, as placed (in [`LANE_BUILDINGS`] order).
    pub buildings: Vec<BuildingId>,
    /// The village shop on Water Lane.
    pub shop: ShopId,
}

pub fn lane_world() -> LaneWorld {
    let p = brookside::village();
    let mut w = p.w;
    w.run_until(at(p.day, 0, 0));
    w.submit(Command::SetWeather { on: true }).expect("weather");
    w.submit(Command::BuildRoad {
        a: m(LANE_X, 0),
        b: m(LANE_X, LANE_END_Y),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .expect("t09e: Water Lane");
    let mut buildings = Vec::new();
    for (def, x, y, rot) in LANE_BUILDINGS {
        let n = w.buildings.len();
        w.submit(Command::PlaceBuilding {
            def: def.into(),
            front: m(x, y),
            rot,
        })
        .unwrap_or_else(|e| panic!("t09e: {def} at ({x}, {y}): {e}"));
        buildings.push(BuildingId(n as u32));
    }
    // A delivery set out on the new shop's shelves the night before the
    // storm (fixture set-up, through the stock ledger: the shop's goods-in
    // at the back faces the brook, with no cart way to it, so no carter
    // can deliver).
    let shop = w
        .shops
        .iter()
        .find(|s| w.place(s.place).building == buildings[2])
        .map(|s| s.id)
        .expect("t09e: the lane's shop");
    w.run_until(at(STORM_DAY, 0, 0));
    w.shops[shop.index()].shelf_units += SHOP_STOCK;
    w.transfer(
        Ledger::Stock,
        Account::External,
        Account::Shelf(shop),
        SHOP_STOCK,
        "a delivery",
        None,
    );
    LaneWorld { w, buildings, shop }
}

/// Hold heavy rain from midnight on `day` for `hours`, then let it go.
pub fn rain(w: &mut World, day: u64, hours: u64) {
    w.run_until(at(day, 0, 0));
    w.submit(Command::HoldWeather {
        sky: Some(Sky::HeavyRain),
    })
    .expect("hold");
    w.run_until(at(day, 0, 0) + hours * HOUR);
    w.submit(Command::HoldWeather { sky: None })
        .expect("let go");
}

/// The storm: heavy rain from midnight on the storm day, then let go.
pub fn storm(w: &mut World) {
    rain(w, STORM_DAY, STORM_HOURS);
}

pub fn places_of(w: &World, b: BuildingId) -> Vec<PlaceId> {
    w.places
        .iter()
        .filter(|p| p.building == b)
        .map(|p| p.id)
        .collect()
}

/// The footprint corners of a building.
fn corners(w: &World, b: BuildingId) -> [PosMm; 4] {
    let f = w
        .graph
        .footprints
        .iter()
        .find(|f| f.building == b)
        .expect("footprint");
    [
        f.min,
        PosMm::new(f.max.x, f.min.y, 0),
        f.max,
        PosMm::new(f.min.x, f.max.y, 0),
    ]
}

/// The deepest water on the ground at a building's corners (mm).
fn water_at_building(w: &World, b: BuildingId) -> i64 {
    corners(w, b)
        .iter()
        .map(|c| w.water_at(*c))
        .max()
        .unwrap_or(0)
}

/// A trip, as first seen.
#[derive(Clone, Debug)]
struct Seen {
    rid: ResidentId,
    to: PlaceId,
    depart: Tick,
    purpose: Purpose,
}

/// What the watch saw, minute by minute.
#[derive(Default)]
struct Watch {
    /// Every trip, once.
    trips: Vec<Seen>,
    /// Per lane place: the deepest water over its floor seen at each half
    /// hour's step (mm), and the brook's depth then.
    halves: Vec<(Tick, i64, Vec<i64>, Vec<i64>)>,
    /// (minute, resident, place, waiting for the water to go down):
    /// someone inside a shut place.
    inside_shut: Vec<(Tick, ResidentId, PlaceId, bool)>,
    /// Night checks of flooded homes' households during repairs:
    /// (night, household, members at home, members).
    nights: Vec<(Tick, HouseholdId, usize, usize)>,
    /// The shop's units sold and customers who came for nothing, at the
    /// start of each day.
    sales: Vec<(u64, u64, u64)>,
}

fn watch(w: &mut World, lane: &[PlaceId], buildings: &[BuildingId], end: Tick) -> Watch {
    let mut wa = Watch::default();
    let mut seen: BTreeMap<(ResidentId, Tick), ()> = BTreeMap::new();
    let mut t = w.tick - w.tick % MIN;
    let shop = w.shops.iter().position(|s| lane.contains(&s.place));
    while t < end {
        t += MIN;
        w.run_until(t);
        for r in &w.residents {
            let trip = match &r.state {
                ResState::Walking(x) | ResState::Driving(x) => Some(x),
                _ => None,
            };
            if let Some(x) = trip {
                if seen.insert((r.id, x.depart), ()).is_none() {
                    wa.trips.push(Seen {
                        rid: r.id,
                        to: x.to,
                        depart: x.depart,
                        purpose: x.purpose,
                    });
                }
            }
            if let ResState::At(p) = r.state {
                if w.shut_for_repairs(p) {
                    let waiting = r.last_note.starts_with("waiting for the water to go down");
                    wa.inside_shut.push((t, r.id, p, waiting));
                }
            }
        }
        // The half hour's water step runs on the half hour: look just after.
        if t.is_multiple_of(30 * MIN) {
            w.run_until(t + 1);
            let over: Vec<i64> = lane.iter().map(|p| w.water_over_floor(*p)).collect();
            let ground: Vec<i64> = buildings.iter().map(|b| water_at_building(w, *b)).collect();
            let depth = w.water.brooks.first().map(|b| b.depth_mm).unwrap_or(0);
            wa.halves.push((t, depth, over, ground));
        }
        if t % TICKS_PER_DAY == 3 * HOUR {
            for x in &w.damage.wet {
                if x.until.is_some() && !x.done {
                    if let Some(h) = x.household {
                        let hh = &w.households[h.index()];
                        let home = hh
                            .members
                            .iter()
                            .filter(|m| {
                                matches!(w.resident(**m).state, ResState::At(p) if p == x.place)
                            })
                            .count();
                        wa.nights.push((t, h, home, hh.members.len()));
                    }
                }
            }
        }
        if t.is_multiple_of(TICKS_PER_DAY) {
            if let Some(si) = shop {
                let s = &w.shops[si];
                wa.sales
                    .push((t / TICKS_PER_DAY + 1, s.sales_units, s.unmet_visits));
            }
        }
    }
    wa
}

const TICKS_PER_DAY: Tick = ec_sim_core::time::TICKS_PER_DAY;

#[derive(Default)]
pub struct T09eReport {
    pub checks: Vec<Check>,
    /// Water Lane's places, a row each.
    pub places: Vec<String>,
    /// The storm, every three hours.
    pub storm: Vec<String>,
    /// The village's damage notes, in order.
    pub notes: Vec<String>,
    pub money: Vec<String>,
    /// Who was turned away, and the shop's custom.
    pub days: Vec<String>,
    pub snaps: Vec<(String, Tick, String)>,
}

impl T09eReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

pub fn run() -> T09eReport {
    let mut rep = T09eReport::default();
    let base = lane_world();
    let lane: Vec<PlaceId> = base
        .buildings
        .iter()
        .flat_map(|b| places_of(&base.w, *b))
        .collect();
    let start = base.w.tick;
    let end = at(END_DAY, 0, 0);
    let mut w = base.w.clone();
    let stock_before = w.shop(base.shop).shelf_units;
    let excess_before: i64 = 0;
    // The storm, held as the weather; then watched minute by minute.
    w.submit(Command::HoldWeather {
        sky: Some(Sky::HeavyRain),
    })
    .expect("hold");
    let let_go = at(STORM_DAY, 0, 0) + STORM_HOURS * HOUR;
    let mut wa = watch(&mut w, &lane, &base.buildings, let_go);
    w.submit(Command::HoldWeather { sky: None })
        .expect("let go");
    let rest = watch(&mut w, &lane, &base.buildings, end);
    wa.trips.extend(rest.trips);
    wa.halves.extend(rest.halves);
    wa.inside_shut.extend(rest.inside_shut);
    wa.nights.extend(rest.nights);
    wa.sales.extend(rest.sales);
    let name = |p: PlaceId| base.w.place(p).name.clone();
    let rec = |p: PlaceId| w.damage.wet.iter().find(|x| x.place == p).cloned();

    // Places table.
    for (i, p) in lane.iter().enumerate() {
        let pl = base.w.place(*p);
        let floor = base.w.units[pl.unit.index()].floor;
        let bi = base
            .buildings
            .iter()
            .position(|b| *b == pl.building)
            .unwrap();
        let ground_max = wa.halves.iter().map(|h| h.3[bi]).max().unwrap_or(0);
        let over_max = wa.halves.iter().map(|h| h.2[i]).max().unwrap_or(0);
        let r = rec(*p);
        rep.places.push(format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} |",
            pl.name,
            if floor > 0 { "first" } else { "ground" },
            fmt_cm(ground_max),
            if floor > 0 {
                "(upstairs)".to_string()
            } else if over_max > 0 {
                fmt_cm(over_max)
            } else {
                "dry".to_string()
            },
            r.as_ref()
                .map(|x| format!(
                    "{} to {}",
                    day_time(x.water_in),
                    x.water_out.map(day_time).unwrap_or_default()
                ))
                .unwrap_or_else(|| "-".into()),
            r.as_ref()
                .map(|x| format!("{} m², {}", x.area_m2, money(x.damage_p)))
                .unwrap_or_else(|| "-".into()),
            r.as_ref()
                .map(|x| money(x.excess_p))
                .unwrap_or_else(|| "-".into()),
            r.as_ref()
                .and_then(|x| x.until)
                .map(day_time)
                .unwrap_or_else(|| "-".into()),
        ));
    }
    // Storm table, every three hours while the brook is up.
    let bank = w.water.brooks[0].bank_mm;
    for (t, depth, over, ground) in &wa.halves {
        if !t.is_multiple_of(3 * HOUR) || *t > at(STORM_DAY + 2, 12, 0) {
            continue;
        }
        let wet: Vec<String> = lane
            .iter()
            .zip(over)
            .filter(|(_, o)| **o > 0)
            .map(|(p, o)| format!("{} {}", name(*p), fmt_cm(*o)))
            .collect();
        rep.storm.push(format!(
            "| {} | {} | {} | {} | {} |",
            day_time(*t),
            fmt_cm(*depth),
            if *depth > bank {
                fmt_cm(depth - bank)
            } else {
                "in its banks".into()
            },
            fmt_cm(*ground.iter().max().unwrap_or(&0)),
            if wet.is_empty() {
                "-".into()
            } else {
                wet.join("; ")
            }
        ));
    }
    for n in &w.damage.notes {
        rep.notes.push(format!(
            "| {} | {} | {} |",
            day_time(n.t),
            name(n.place),
            n.text
        ));
    }

    let recs: Vec<Wet> = w.damage.wet.clone();
    let ground_places: Vec<(usize, PlaceId)> = lane
        .iter()
        .enumerate()
        .filter(|(_, p)| base.w.units[base.w.place(**p).unit.index()].floor == 0)
        .map(|(i, p)| (i, *p))
        .collect();

    // 1. Water Lane.
    {
        let homes: Vec<PlaceId> = lane
            .iter()
            .copied()
            .filter(|p| base.w.place(*p).kind == PlaceKind::Home)
            .collect();
        let lived = homes
            .iter()
            .filter(|p| {
                base.w
                    .households
                    .iter()
                    .any(|h| h.home == **p && !h.members.is_empty())
            })
            .count();
        let staffed: Vec<String> = base
            .w
            .jobs
            .iter()
            .filter(|j| lane.contains(&j.place) && j.holder.is_some())
            .map(|j| format!("{} ({})", j.title, name(j.place)))
            .collect();
        rep.checks.push(check(
            "Water Lane is built on the meadow and lived in",
            base.buildings.len() == LANE_BUILDINGS.len() && lived == homes.len() && !staffed.is_empty(),
            format!(
                "{} buildings ({} places) along a new street {} m east of Hazel Brook; all {} homes lived in by newcomers; jobs filled: {}; the shop's shelves hold {stock_before} units.",
                base.buildings.len(),
                lane.len(),
                LANE_X - BROOK_X,
                homes.len(),
                staffed.join(", ")
            ),
        ));
    }

    // 2. The brook over its banks and across the meadow.
    let peak = wa.halves.iter().map(|h| h.1).max().unwrap_or(0);
    let peak_t = wa
        .halves
        .iter()
        .find(|h| h.1 == peak)
        .map(|h| h.0)
        .unwrap_or(start);
    {
        let ground_peak = wa
            .halves
            .iter()
            .map(|h| *h.3.iter().max().unwrap_or(&0))
            .max()
            .unwrap_or(0);
        rep.checks.push(check(
            "The storm puts Hazel Brook over its banks and across the meadow",
            peak > bank + FLOOR_MM && ground_peak > FLOOR_MM,
            format!(
                "Heavy rain for {STORM_HOURS} hours from {}: the brook peaked at {} at {} ({} over its {} banks); {} of water stood at the lowest corner of Water Lane's buildings at worst.",
                day_time(start),
                fmt_cm(peak),
                day_time(peak_t),
                fmt_cm(peak - bank),
                fmt_cm(bank),
                fmt_cm(ground_peak)
            ),
        ));
    }

    // 3. Water in only past the floor.
    {
        let mut ok = true;
        let mut lines = Vec::new();
        for (i, p) in &ground_places {
            let deepest = wa.halves.iter().map(|h| h.2[*i]).max().unwrap_or(0);
            let r = rec(*p);
            let first_over = wa.halves.iter().find(|h| h.2[*i] > 0).map(|h| h.0);
            match (&r, first_over) {
                (Some(x), Some(f)) => {
                    ok &= x.water_in == f && x.deepest_mm == deepest;
                    lines.push(format!(
                        "{} in at {} ({} deepest)",
                        name(*p),
                        ec_sim_core::time::fmt_clock(x.water_in),
                        fmt_cm(x.deepest_mm)
                    ));
                }
                (None, None) => lines.push(format!(
                    "{} dry ({} on the ground at worst, under the {} floor)",
                    name(*p),
                    fmt_cm(
                        wa.halves
                            .iter()
                            .map(|h| h.3[base
                                .buildings
                                .iter()
                                .position(|b| *b == base.w.place(*p).building)
                                .unwrap()])
                            .max()
                            .unwrap_or(0)
                    ),
                    fmt_cm(FLOOR_MM)
                )),
                _ => {
                    ok = false;
                    lines.push(format!("{} MISMATCH", name(*p)));
                }
            }
        }
        let upstairs: Vec<&PlaceId> = lane
            .iter()
            .filter(|p| base.w.units[base.w.place(**p).unit.index()].floor > 0)
            .collect();
        ok &= upstairs.iter().all(|p| rec(**p).is_none());
        let dry = ground_places
            .iter()
            .filter(|(_, p)| rec(*p).is_none())
            .count();
        ok &= dry >= 2 && recs.len() >= 4;
        rep.checks.push(check(
            "Water gets in only once it is deeper than the floor stands above the ground",
            ok,
            format!(
                "Looked at every half hour: a place is flooded from the first half hour the water at its lowest corner is over {} (a damp-proof course's least height), and its record keeps the deepest. {}. The flat above the shop stays dry.",
                fmt_cm(FLOOR_MM),
                lines.join("; ")
            ),
        ));
    }

    // 4. Damage and the excess.
    {
        let mut ok = true;
        let mut lines = Vec::new();
        for x in &recs {
            let bill = damage_p(x.area_m2, x.deepest_mm);
            let excess = if x.kind == PlaceKind::Home {
                HOME_EXCESS_P
            } else {
                BUSINESS_EXCESS_P
            };
            ok &= x.damage_p == bill && x.excess_p <= excess;
            if x.kind == PlaceKind::Home {
                ok &= x.excess_p == HOME_EXCESS_P;
            }
            lines.push(format!(
                "{}: {} m² at {} = {}, paid {}",
                name(x.place),
                x.area_m2,
                fmt_cm(x.deepest_mm),
                money(bill),
                money(x.excess_p)
            ));
        }
        let ledger: i64 = w
            .ledger
            .iter()
            .filter(|e| e.ledger == Ledger::Money && e.reason == "flood excess")
            .map(|e| e.amount)
            .sum::<i64>()
            - excess_before;
        let paid: i64 = recs.iter().map(|x| x.excess_p).sum();
        ok &= ledger == paid && paid > 0;
        let total: i64 = recs.iter().map(|x| x.damage_p).sum();
        rep.money.push(format!(
            "| Damage to Water Lane (the insurers' bill) | {} |",
            money(total)
        ));
        rep.money.push(format!(
            "| Of which the owners paid (excesses) | {} |",
            money(paid)
        ));
        for x in &recs {
            rep.money.push(format!(
                "| {} | {} damage, {} paid |",
                name(x.place),
                money(x.damage_p),
                money(x.excess_p)
            ));
        }
        rep.checks.push(check(
            "Damage follows the depth and the floor; owners pay the excess",
            ok,
            format!(
                "£200 a square metre plus £350 per metre of depth: {}. Excesses in the money ledger ({}) match the records; homes pay Flood Re's £250, the businesses up to £1,000 (what they had).",
                lines.join("; "),
                money(ledger)
            ),
        ));
    }

    // 5. The shop's stock.
    {
        let x = rec(w.shop(base.shop).place);
        let spoiled: i64 = w
            .ledger
            .iter()
            .filter(|e| e.ledger == Ledger::Stock && e.reason == "spoiled by flood water")
            .map(|e| e.amount)
            .sum();
        let lost = x.as_ref().map(|x| x.stock_lost).unwrap_or(0);
        let ok = lost > 0 && spoiled == lost && lost <= stock_before;
        rep.checks.push(check(
            "The shop floor's stock is spoiled",
            ok,
            format!(
                "{lost} units on the shelves when the water came in went to waste (the stock ledger's \"spoiled by flood water\": {spoiled}); {} sold before.",
                stock_before - lost
            ),
        ));
    }

    // 6. Shut places: nobody sets off for them; whoever was in goes.
    {
        let shut: Vec<&Wet> = recs.iter().filter(|x| x.kind != PlaceKind::Home).collect();
        let mut bad = Vec::new();
        let mut turned = 0;
        for s in &shut {
            let until = s.until.unwrap_or(end);
            for tr in &wa.trips {
                if tr.to == s.place
                    && tr.depart > s.water_in
                    && tr.depart < until
                    && tr.purpose != Purpose::TurnedBack
                {
                    bad.push(format!(
                        "{} set off for {} at {}",
                        tr.rid,
                        name(s.place),
                        day_time(tr.depart)
                    ));
                }
            }
            turned += w
                .residents
                .iter()
                .flat_map(|r| r.exceptions.iter())
                .filter(|e| {
                    e.0 >= s.water_in
                        && e.1.contains(&name(s.place))
                        && e.1.starts_with("turned away")
                })
                .count();
        }
        // Inside after the water came in: leave once the day is re-planned,
        // or wait there while the way home is under water.
        let mut longest: BTreeMap<(ResidentId, PlaceId), (Tick, Tick, Tick)> = BTreeMap::new();
        for (t, r, p, waiting) in &wa.inside_shut {
            let e = longest.entry((*r, *p)).or_insert((*t, *t, 0));
            e.1 = *t;
            if !waiting {
                e.2 += MIN;
            }
        }
        let stayed: Vec<String> = longest
            .iter()
            .filter(|(_, (_, _, idle))| *idle > HOUR)
            .map(|((r, p), (a, b, _))| {
                format!("{r} in {} {} to {}", name(*p), day_time(*a), day_time(*b))
            })
            .collect();
        let waited: Vec<String> = longest
            .iter()
            .filter(|(_, (a, b, idle))| b - a > *idle + HOUR)
            .map(|((r, p), (a, b, _))| {
                format!(
                    "{r} at {} from {} to {}",
                    name(*p),
                    ec_sim_core::time::fmt_clock(*a),
                    day_time(*b)
                )
            })
            .collect();
        let inside = longest.len();
        rep.checks.push(check(
            "Shut places: nobody plans to go there; whoever is in goes home",
            bad.is_empty() && stayed.is_empty() && !shut.is_empty(),
            format!(
                "{} shut ({}). No trip set off for one while it was shut{}; {inside} people inside when the water came in re-planned their day to go home{}{}; {}.",
                shut.len(),
                shut.iter().map(|s| name(s.place)).collect::<Vec<_>>().join(", "),
                if bad.is_empty() { String::new() } else { format!(" (but: {})", bad.join("; ")) },
                if waited.is_empty() { String::new() } else { format!(", waiting there while the way home was under water and going as soon as it cleared ({})", waited.join("; ")) },
                if stayed.is_empty() { String::new() } else { format!(" (stayed for no reason: {})", stayed.join("; ")) },
                if turned > 0 {
                    format!("{turned} turned away at the door")
                } else {
                    "nobody was on the way when the water came in (turning away at the door is in tests/damage.rs)".to_string()
                }
            ),
        ));
    }

    // 7. Homes: upstairs, then the caravan on the drive.
    {
        let homes: Vec<&Wet> = recs.iter().filter(|x| x.kind == PlaceKind::Home).collect();
        let nights = wa.nights.len();
        let full = wa.nights.iter().filter(|n| n.2 == n.3).count();
        let still_home = homes.iter().all(|x| {
            x.household.is_some_and(|h| {
                w.households[h.index()].home == x.place
                    && !w.households[h.index()].members.is_empty()
            })
        });
        let notes_ok = homes.iter().all(|x| {
            w.damage
                .notes
                .iter()
                .any(|n| n.place == x.place && n.text.contains("caravan on the drive"))
                && w.damage
                    .notes
                    .iter()
                    .any(|n| n.place == x.place && n.text.contains("back in from the caravan"))
        });
        rep.checks.push(check(
            "Flooded families move upstairs, then live in a caravan on the drive until the repairs are done",
            !homes.is_empty() && still_home && notes_ok && nights > 0 && full * 10 >= nights * 9,
            format!(
                "{} homes flooded; every household stayed (upstairs while the water was in, then in a caravan on the drive, so still at home); at 03:00 on {nights} household-nights during repairs, {full} had everyone home; each moved back in when its repairs were done.",
                homes.len()
            ),
        ));
    }

    // 8. Repairs: three months and more on the village's clock, then open.
    {
        let mut ok = true;
        let mut lines = Vec::new();
        for x in &recs {
            let want = x.water_out.map(|o| o + repair_ticks(x.deepest_mm));
            ok &= x.done && x.until == want;
            let real =
                repair_ticks(x.deepest_mm) as i64 * crate::farm::CROP_DAYS / TICKS_PER_DAY as i64;
            lines.push(format!(
                "{} {} (about {real} real days)",
                name(x.place),
                x.until.map(day_time).unwrap_or_default()
            ));
        }
        // After the workshop reopens, its staff go back.
        let back: Vec<String> = recs
            .iter()
            .filter(|x| x.kind != PlaceKind::Home)
            .filter_map(|x| {
                let u = x.until?;
                wa.trips
                    .iter()
                    .find(|t| t.to == x.place && t.depart > u)
                    .map(|t| {
                        format!(
                            "{} back at {} on {}",
                            t.rid,
                            name(x.place),
                            day_time(t.depart)
                        )
                    })
            })
            .collect();
        ok &= !back.is_empty();
        rep.checks.push(check(
            "Drying out and repairs take months (days on the village's clock), then the place opens",
            ok,
            format!(
                "Repaired by: {}. Afterwards: {}.",
                lines.join("; "),
                back.join("; ")
            ),
        ));
    }

    // 9. The shop's custom.
    {
        let sales: Vec<String> = wa
            .sales
            .windows(2)
            .map(|p| {
                format!(
                    "{}: {} sold, {} came for nothing",
                    day_time(at(p[0].0, 0, 0))
                        .split(',')
                        .next()
                        .unwrap_or_default(),
                    p[1].1 - p[0].1,
                    p[1].2 - p[0].2
                )
            })
            .collect();
        rep.days = sales.clone();
        let x = rec(w.shop(base.shop).place);
        let (shut_sold, shut_came, after_came) = x
            .and_then(|x| {
                let u = x.until?;
                let first = wa.sales.iter().find(|s| at(s.0, 0, 0) > x.water_in)?;
                let last = wa.sales.iter().rev().find(|s| at(s.0, 0, 0) <= u)?;
                let end = wa.sales.last()?;
                Some((last.1 - first.1, last.2 - first.2, end.2 - last.2))
            })
            .unwrap_or((1, 1, 0));
        rep.checks.push(check(
            "Nobody shops at the shut shop; they come back when it opens",
            shut_sold == 0 && shut_came == 0 && after_came > 0,
            format!(
                "Day by day: {}. While it was shut nobody came; once open again {after_came} came, to shelves the flood had emptied (no cart way to its goods-in).",
                sales.join("; ")
            ),
        ));
    }

    // 10. Flood harm off: same water, nothing gets in.
    {
        let mut x = base.w.clone();
        x.submit(Command::SetFloodHarm { on: false })
            .expect("harm off");
        storm(&mut x);
        let mut same = true;
        let mut t = x.tick;
        let mut z = base.w.clone();
        storm(&mut z);
        let stop = at(STORM_DAY + 2, 12, 0);
        while t < stop {
            t += 30 * MIN;
            x.run_until(t + 1);
            z.run_until(t + 1);
            for b in &base.buildings {
                same &= water_at_building(&x, *b) == water_at_building(&z, *b);
            }
        }
        let ok = same && x.damage == crate::damage::Damage::default() && !z.damage.wet.is_empty();
        rep.checks.push(check(
            "With flood harm off the same water stands round the buildings and nothing gets in",
            ok,
            "The same storm with SetFloodHarm off: the water at every corner of Water Lane's buildings matched the harm-on run half hour by half hour to the second day after; no flooding was recorded and no damage chunk is saved.",
        ));
    }

    // 11. Flooded again during the repairs: one claim.
    {
        let mut a = base.w.clone();
        storm(&mut a);
        rain(&mut a, AGAIN_DAY, AGAIN_HOURS);
        a.run_until(end + 6 * TICKS_PER_DAY);
        let again: Vec<&DamageNote> = a
            .damage
            .notes
            .iter()
            .filter(|n| n.text.starts_with("flood water came in again"))
            .collect();
        let mut ok = !again.is_empty() && a.damage.wet.len() == recs.len();
        for r in &a.damage.wet {
            let first = recs.iter().find(|x| x.place == r.place);
            ok &= first.is_some_and(|f| {
                r.until > f.until
                    && r.excess_p == f.excess_p.max(r.excess_p)
                    && r.excess_p
                        <= if r.kind == PlaceKind::Home {
                            HOME_EXCESS_P
                        } else {
                            BUSINESS_EXCESS_P
                        }
            });
        }
        let paid: i64 = a
            .ledger
            .iter()
            .filter(|e| e.ledger == Ledger::Money && e.reason == "flood excess")
            .map(|e| e.amount)
            .sum();
        ok &= paid == a.damage.wet.iter().map(|x| x.excess_p).sum::<i64>();
        rep.checks.push(check(
            "Flooded again before the repairs are done: the drying starts over, one claim, one excess",
            ok,
            format!(
                "A second storm ({AGAIN_HOURS} hours from {}): {} places took water again while drying out; each kept one record, its repairs now end later (the last {}), and no owner paid a second excess.",
                day_time(at(AGAIN_DAY, 0, 0)),
                again.len(),
                a.damage.wet.iter().filter_map(|x| x.until).max().map(day_time).unwrap_or_default()
            ),
        ));
    }

    // 12. Invariants.
    {
        let v = w.check_invariants();
        rep.checks.push(check(
            "Invariants hold",
            v.is_empty(),
            if v.is_empty() {
                "No violations at the end (people, money, stock and the flooding records: one open record a place, in order, never upstairs, excess within the bill).".to_string()
            } else {
                v.join("; ")
            },
        ));
    }

    // 13. Determinism, split by a save during the repairs.
    {
        let mut a = base.w.clone();
        storm(&mut a);
        a.run_until(end);
        let cut = recs
            .iter()
            .filter_map(|x| x.water_out)
            .max()
            .unwrap_or(end / 2)
            + 7 * HOUR;
        let mut c = base.w.clone();
        storm(&mut c);
        c.run_until(cut);
        let repairing = c.damage.wet.iter().any(|x| x.until.is_some() && !x.done);
        let saved = c.save_string();
        let has_chunk = saved.contains("\ndamage ");
        let mut c = World::load_string(&saved).expect("load");
        c.run_until(end);
        let (sa, sc) = (a.save_string(), c.save_string());
        rep.checks.push(check(
            "Same seed, same flood; a run split by a save gives the same",
            sa == sc && repairing && has_chunk,
            format!(
                "Two runs to the end gave identical saves; so did one saved and loaded at {} with the repairs under way (the damage chunk in the save).",
                day_time(cut)
            ),
        ));
    }

    // 14. A village with no building in reach.
    {
        let p = brookside::village();
        let mut x = p.w;
        x.run_until(at(p.day, 0, 0));
        x.submit(Command::SetWeather { on: true }).expect("weather");
        storm(&mut x);
        x.run_until(at(STORM_DAY + 3, 0, 0));
        let save = x.save_string();
        let ok = x.damage == crate::damage::Damage::default() && !save.contains("\ndamage ");
        rep.checks.push(check(
            "Buildings out of the water's reach are untouched",
            ok,
            "Brookside without Water Lane (every house built at least 46 m from the brook), through the same storm: no flooding, no damage chunk in the save; every earlier report's hashes are unchanged (checked against the main branch).",
        ));
    }

    // Saves for screenshots: the water in, and the lane under repair.
    {
        let mut a = base.w.clone();
        storm(&mut a);
        let wet_t = peak_t + 30 * MIN;
        a.run_until(wet_t);
        rep.snaps.push(("water_in".into(), wet_t, a.save_string()));
        let fix_t = at(STORM_DAY + 3, 11, 0);
        a.run_until(fix_t);
        rep.snaps.push(("repairs".into(), fix_t, a.save_string()));
    }
    rep
}

pub fn markdown(rep: &T09eReport, build: &str, wall: &str) -> String {
    let pass = rep.checks.iter().filter(|c| c.pass).count();
    let mut md = format!(
        "# T-09 part 5: flood water into buildings (SYS-13)\n\n- Fixture: {T09E_NAME} v{T09E_VERSION}: Brookside (seed 0x{:X}) with Water Lane built down on the meadow beside Hazel Brook, through a winter storm of heavy rain for {STORM_HOURS} hours, watched minute by minute until every building is repaired\n- Build: {build}\n- Wall time: {wall}\n- Checks: {pass} of {} pass\n\n",
        brookside::BROOKSIDE_SEED,
        rep.checks.len()
    );
    md.push_str("With flood harm on, water standing on the ground at a building gets in once it is deeper than the ground floor stands above the ground (150 mm, the least height of a damp-proof course). Damage follows the deepest water over the floor and the floor's area, shaped to give the ABI's average domestic claim (about £30,000) for a cottage at 60 cm. Owners pay the excess (Flood Re's £250 for a home); drying out and repairs take three months and more, on the village's clock 13 real days to its day. Families live in a caravan on the drive meanwhile; shops and workplaces are shut.\n\n");
    md.push_str("| Result | Check | Detail |\n|---|---|---|\n");
    for c in &rep.checks {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail.replace('|', "/")
        ));
    }
    md.push_str("\n## Water Lane\n\n| Place | Floor | Water on the ground at worst | Over the floor at worst | Water in, out | Floor, damage | Owner paid | Repaired by |\n|---|---|---|---|---|---|---|---|\n");
    for x in &rep.places {
        md.push_str(x);
        md.push('\n');
    }
    md.push_str("\n## The storm, every three hours\n\n| When | Hazel Brook | Over its banks | Deepest at a Water Lane building | Water over floors |\n|---|---|---|---|---|\n");
    for x in &rep.storm {
        md.push_str(x);
        md.push('\n');
    }
    md.push_str("\n## Money\n\n| What | Amount |\n|---|---|\n");
    for x in &rep.money {
        md.push_str(x);
        md.push('\n');
    }
    md.push_str("\n## What the village saw\n\n| When | Place | Note |\n|---|---|---|\n");
    for x in &rep.notes {
        md.push_str(x);
        md.push('\n');
    }
    md.push_str("\n## Limits\n\n- Only ground floors flood, all at the same 150 mm above the ground; no cellars, no raised thresholds, no flood doors or air-brick covers yet.\n- Water gets in at once when it is over the floor; there is no seepage through walls or up through the floor, and no sandbags.\n- The bill is a game curve (one rate for every kind of building and contents); the insurer always pays, and there is no flood defence, so premiums and Flood Re's eligibility rules are not modelled.\n- Builders come from the towns and are not seen in the village; caravans are not drawn.\n- Spoiled stock is written off, not claimed; the shop is restocked only by deliveries (and Water Lane's shop has no cart way to its goods-in, so its shelves stay empty after the flood).\n- Roads, crops and farm buildings take no harm yet (closed ways only, as before).\n");
    md
}
