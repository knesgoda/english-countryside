//! Brookside: the T-09 part 2 village (SYS-13 floods). The paired G1
//! village's kind of layout, with a brook running north to south through
//! the middle of it and no houses in its valley:
//!
//! - the village street crosses it at a ford (the Splash), with a
//!   footbridge beside it for people on foot;
//! - the rear service lanes cross it at fords too (the carriers' carts);
//! - Bridge Lane goes round the south of the village and over the brook on
//!   a stone bridge, its approaches low on the meadow either side.
//!
//! Everything is built with ordinary commands on a blank map, and the
//! village filled by newcomers, as the paired worlds are.

use crate::geo::EdgeKind;
use crate::town::{town_commands, Mix};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of, TICKS_PER_DAY};
use ec_sim_core::PosMm;

pub const BROOKSIDE_SEED: u64 = 0xEC00_0009_0002;
pub const BROOKSIDE_HOMES: usize = 50;
pub const BROOK_NAME: &str = "Hazel Brook";
/// Where the brook crosses the village street (x, m).
pub const BROOK_X: i64 = 100;
/// Its land: 12 km² of limestone hills above the village.
pub const CATCHMENT_HA: u32 = 1_200;
/// Households on the west side who drive to work in the towns.
pub const DRIVERS: usize = 6;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn way(w: &mut World, a: (i64, i64), b: (i64, i64), kind: EdgeKind, raised: bool) {
    w.submit(Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind,
        bend: None,
        raised,
    })
    .unwrap_or_else(|e| panic!("brookside: way {a:?}-{b:?}: {e}"));
}

/// A straight way in sections of at most 200 m.
fn long_way(w: &mut World, a: (i64, i64), b: (i64, i64), kind: EdgeKind) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let n = (dx.abs().max(dy.abs()) + 199) / 200;
    for i in 0..n {
        let p = (a.0 + dx * i / n, a.1 + dy * i / n);
        let q = (a.0 + dx * (i + 1) / n, a.1 + dy * (i + 1) / n);
        way(w, p, q, kind, false);
    }
}

/// The brook's command (its line runs well beyond the village).
pub fn brook_command() -> Command {
    Command::AddBrook {
        name: BROOK_NAME.into(),
        points: vec![m(BROOK_X, 400), m(BROOK_X, -400)],
        width_mm: 2_500,
        bank_mm: 600,
        meadow_mm: 20_000,
        catchment_ha: CATCHMENT_HA,
        fall_mm_per_km: 2_000,
    }
}

#[derive(Clone)]
pub struct Brookside {
    pub w: World,
    /// The first weekday after the village filled.
    pub day: u64,
    /// The village street's section over the ford.
    pub ford: EdgeId,
    /// The footbridge's deck.
    pub footbridge: EdgeId,
    /// Bridge Lane's bridge.
    pub bridge: EdgeId,
    pub rejected: Vec<String>,
}

/// The edge of road `name` whose ends are either side of the brook.
fn edge_over_brook(w: &World, kind: EdgeKind, y: i64, raised: bool) -> EdgeId {
    let x = BROOK_X * 1000;
    w.graph
        .edges
        .iter()
        .find(|e| {
            let (a, b) = (w.graph.node(e.a).pos, w.graph.node(e.b).pos);
            !e.removed
                && e.kind == kind
                && a.y == y * 1000
                && b.y == y * 1000
                && a.x.min(b.x) < x
                && a.x.max(b.x) > x
                && e.road
                    .and_then(|r| w.roads.get(r.index()))
                    .is_some_and(|r| r.raised == raised)
        })
        .map(|e| e.id)
        .unwrap_or_else(|| panic!("brookside: no {kind:?} over the brook at y {y}"))
}

/// Lay Brookside out, add the brook, and fill it with newcomers.
pub fn village() -> Brookside {
    village_with(true)
}

/// Brookside, with or without its brook (the same village otherwise: for
/// showing that with flood harm off the brook changes nobody's day).
pub fn village_with(brook: bool) -> Brookside {
    village_seeded(brook, BROOKSIDE_SEED)
}

/// The same village grown from another seed: the same streets and
/// buildings, different newcomers (T-19's multi-seed runs).
pub fn village_seeded(brook: bool, seed: u64) -> Brookside {
    let mut w = World::blank(seed);
    let mut rejected = Vec::new();
    // No house in the brook's valley (a building's front within 46 m of
    // it: the valley is 34 m either side, a house up to 12 m wide).
    let cmds: Vec<Command> = town_commands(BROOKSIDE_HOMES, Mix::Village, 600)
        .into_iter()
        .filter(|c| match c {
            Command::PlaceBuilding { front, .. } => (front.x / 1000 - BROOK_X).abs() >= 46,
            _ => true,
        })
        .collect();
    for c in &cmds {
        if let Err(e) = w.submit(c.clone()) {
            rejected.push(format!("{}: {e}", crate::world::command_label(c)));
        }
    }
    // The footbridge beside the ford.
    way(&mut w, (75, 0), (80, -6), EdgeKind::Footpath, false);
    way(&mut w, (80, -6), (120, -6), EdgeKind::Footpath, true);
    way(&mut w, (120, -6), (125, 0), EdgeKind::Footpath, false);
    // Bridge Lane, round the south of the village, over a longer bridge.
    way(&mut w, (280, -40), (280, -80), EdgeKind::Street, false);
    long_way(&mut w, (280, -80), (130, -80), EdgeKind::Street);
    way(&mut w, (130, -80), (70, -80), EdgeKind::Street, true);
    long_way(&mut w, (70, -80), (-330, -80), EdgeKind::Street);
    way(&mut w, (-330, -80), (-330, 0), EdgeKind::Street, false);
    way(&mut w, (-330, 0), (-320, 0), EdgeKind::Street, false);
    if brook {
        w.submit(brook_command()).expect("brookside: the brook");
        w.submit(Command::SetFloodHarm { on: true })
            .expect("brookside: flood harm");
    }
    w.submit(Command::SetSettlement {
        enabled: true,
        max_households: u32::MAX,
    })
    .expect("brookside: newcomers");
    let mut days = 0;
    while !w.vacant_homes().is_empty() && days < 10 {
        days += 1;
        w.run_until(days * TICKS_PER_DAY);
    }
    let mut day = day_of(w.tick);
    if w.tick > at(day, 0, 0) {
        day += 1;
    }
    while (day - 1) % 7 == 6 {
        day += 1;
    }
    // A few households on the west side came with savings for a car, and
    // the adults looking for work take posts in the towns, driving there
    // (so there is traffic to cross the ford).
    let mut drivers = 0;
    let west: Vec<ResidentId> = w
        .residents
        .iter()
        .filter(|r| r.seeking_work && w.graph.node(w.place(r.home).node).pos.x < BROOK_X * 1000)
        .map(|r| r.id)
        .collect();
    for rid in west {
        if drivers >= DRIVERS {
            break;
        }
        let h = w.resident(rid).household;
        if w.transport.cars_of(h).next().is_some() {
            continue;
        }
        w.move_money(
            crate::model::Account::External,
            crate::model::Account::Household(h),
            crate::transport::CAR_PRICE_P + crate::transport::CAR_BUFFER_P,
            "savings brought with them",
            None,
        );
        if w.take_regional_post(rid).is_some() {
            drivers += 1;
        }
    }
    let ford = edge_over_brook(&w, EdgeKind::Street, 0, false);
    let footbridge = edge_over_brook(&w, EdgeKind::Footpath, -6, true);
    let bridge = edge_over_brook(&w, EdgeKind::Street, -80, true);
    Brookside {
        w,
        day,
        ford,
        footbridge,
        bridge,
        rejected,
    }
}
