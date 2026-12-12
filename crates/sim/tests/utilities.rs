//! Section 45: water, sewer, power, gas and broadband (T-22 G2 part 1,
//! SYS-07).

use ec_sim::paired::{self, Paired};
use ec_sim::utilities::*;
use ec_sim::utilities_report::*;
use ec_sim::world::{Command, World};
use ec_sim_core::time::{at, TICKS_PER_DAY, TICKS_PER_HOUR};
use ec_sim_geography::graph::EdgeKind;
use std::sync::OnceLock;

const HOUR: u64 = TICKS_PER_HOUR;

fn village() -> &'static Paired {
    static P: OnceLock<Paired> = OnceLock::new();
    P.get_or_init(|| with_utilities(paired::village()))
}

fn dense() -> &'static Paired {
    static P: OnceLock<Paired> = OnceLock::new();
    P.get_or_init(|| with_utilities(paired::dense()))
}

/// A burst at 09:00 on the shop's street, followed until mended.
fn burst() -> &'static Followed {
    static F: OnceLock<Followed> = OnceLock::new();
    F.get_or_init(|| {
        let v = village();
        follow(v.clone(), Utility::Water, at(v.day, 9, 0), 0).0
    })
}

/// The same burst with the county road shut for a day.
fn burst_road_shut() -> &'static Followed {
    static F: OnceLock<Followed> = OnceLock::new();
    F.get_or_init(|| {
        let v = village();
        follow(v.clone(), Utility::Water, at(v.day, 9, 0), 24).0
    })
}

#[test]
fn a_burst_cuts_its_section_and_shuts_the_shop_saying_why() {
    let f = burst();
    assert!(f.cut > 0 && f.shop_cut, "{f:?}");
    assert!(f.shut_after, "the shop shuts without water");
    assert!(
        f.shut_why.contains("no water") && f.shut_why.contains(&f.street),
        "{}",
        f.shut_why
    );
    assert!(f.turned_away > 0, "shoppers are turned away at the door");
    assert_eq!(f.off_elsewhere, 0, "nobody off the section loses water");
}

#[test]
fn the_crew_is_told_drives_in_and_digs_the_street_up() {
    let f = burst();
    assert_eq!(f.told, f.broke + WATER_TOLD);
    assert!(f.at_boundary >= f.told + WATER_MOBILISE, "{f:?}");
    assert!(f.on_site > f.at_boundary, "{f:?}");
    assert!(f.closed_while_mending, "the street is shut while dug up");
    assert_eq!(f.repair_label, "Water main repair");
    assert!(f.reopened && f.open_after && f.sales_after > 0, "{f:?}");
    // Mended within the day: no guarantee owed.
    assert!(f.fixed - f.told <= GS_HOURS * HOUR);
    assert_eq!((f.payments, f.ledger_n), (0, 0));
}

#[test]
fn a_shut_county_road_keeps_the_crew_at_the_boundary_saying_why() {
    let f = burst_road_shut();
    assert!(!f.waited.is_empty(), "the crew says why it waits");
    assert!(
        f.on_site >= f.broke + 24 * HOUR,
        "not in before the road opens: {f:?}"
    );
    assert!(f.fixed > f.on_site);
}

#[test]
fn over_twelve_hours_every_household_and_business_cut_is_paid() {
    let f = burst_road_shut();
    assert!(f.payments as usize >= f.cut && f.payments > 0, "{f:?}");
    assert_eq!(f.paid_p, f.expected_p);
    assert_eq!(f.ledger_p, f.paid_p, "the books show every payment");
    assert_eq!(f.ledger_n as u32, f.payments);
}

#[test]
fn the_guarantees_follow_the_published_rules() {
    let h = |x: u64| x * HOUR;
    // Within 12 hours nothing.
    assert_eq!(guarantee_p(Utility::Water, true, h(12)), 0);
    assert_eq!(guarantee_p(Utility::Power, true, h(12)), 0);
    // Water: £50 a home, £100 a business, again each further 12 hours.
    assert_eq!(guarantee_p(Utility::Water, true, h(12) + 1), 5_000);
    assert_eq!(guarantee_p(Utility::Water, true, h(24) + 1), 10_000);
    assert_eq!(guarantee_p(Utility::Water, false, h(30)), 20_000);
    // Power: £100 then £45 a home; £180 then £40 a business.
    assert_eq!(guarantee_p(Utility::Power, true, h(13)), 10_000);
    assert_eq!(guarantee_p(Utility::Power, true, h(25)), 14_500);
    assert_eq!(guarantee_p(Utility::Power, false, h(25)), 22_000);
    // Gas and broadband are not drawn here.
    assert_eq!(guarantee_p(Utility::Gas, true, h(48)), 0);
    assert_eq!(guarantee_p(Utility::Broadband, true, h(48)), 0);
}

#[test]
fn weekly_bills_follow_the_price_cap_and_household_size() {
    // Water, electricity, gas, broadband in pence a week.
    assert_eq!(weekly_bills(1), [1_225, 1_191, 1_125, 598]);
    assert_eq!(weekly_bills(2), [1_225, 1_646, 1_660, 598]);
    assert_eq!(weekly_bills(3), weekly_bills(2));
    assert_eq!(weekly_bills(5), [1_225, 2_302, 2_348, 598]);
}

#[test]
fn a_week_of_bills_is_paid_or_owed_and_nobody_is_cut_off() {
    let wk = week_of_bills(village());
    assert!(wk.households > 0 && wk.billed_p > 0);
    assert_eq!(wk.paid_p, wk.ledger_p, "what is paid is in the books");
    assert_eq!(
        wk.billed_households, wk.households,
        "every household billed"
    );
    // Nothing lost: billed is paid or owed.
    assert_eq!(wk.billed_p, wk.paid_p + wk.owed_p);
    assert_eq!(wk.off_for_debt, 0, "nobody is cut off for debt");
    let sizes: Vec<i64> = wk.by_size.iter().map(|x| x.1).collect();
    assert!(sizes.windows(2).all(|w| w[0] < w[1]), "{sizes:?}");
}

#[test]
fn a_winter_power_cut_leaves_the_homes_it_cut_cold_and_only_those() {
    let c = cold_evening(village());
    assert!(c.cut_homes > 0 && c.off_min >= 120, "{c:?}");
    assert_eq!(c.cold_households, c.households_cut);
    assert_eq!(c.twin_cold, 0);
}

#[test]
fn a_school_dark_at_the_morning_call_stays_shut_all_day_and_opens_the_next() {
    let s = school_shut(dense());
    assert!(s.pupils > 0);
    assert_eq!(s.at_school, 0, "{s:?}");
    assert!(s.twin_at_school > 0);
    // The power was back long before school.
    assert!(s.fixed % TICKS_PER_DAY < 8 * HOUR, "{s:?}");
    assert!(s.next_day > 0);
}

#[test]
fn a_school_cut_after_families_plan_is_not_shut_for_the_day() {
    // Power lost at 04:30 and back by six: the morning call found it lit.
    let d = dense();
    let mut a = d.clone();
    a.w.run_until(at(d.day, 4, 30));
    let school =
        a.w.places
            .iter()
            .find(|p| p.kind == ec_sim::model::PlaceKind::School)
            .map(|p| p.id)
            .unwrap();
    let e = feeder_of(&a.w, a.w.place(school).building).unwrap();
    a.w.submit(Command::BreakMain {
        utility: Utility::Power,
        edge: e,
    })
    .unwrap();
    assert!(a.w.utilities.shut_today.is_empty());
    assert!(
        !a.w.shut_now(school),
        "while families plan, the call stands"
    );
    a.w.run_until(at(d.day, 5, 0));
    assert!(a.w.supply_off(a.w.place(school).building, Utility::Power));
    assert!(
        a.w.shut_now(school),
        "once all have planned, no power shuts it"
    );
}

#[test]
fn saved_mid_burst_the_world_reloads_the_same() {
    let v = village();
    let (same, _, x, y) = save_and_reload(v, at(v.day, 9, 0));
    assert!(same, "{x:x} {y:x}");
}

#[test]
fn refused_with_a_reason_and_off_worlds_save_nothing() {
    let (rows, plain) = refusals(&paired::village());
    for (what, refused) in &rows {
        assert!(*refused, "{what} should be refused");
    }
    assert!(plain, "no utilities chunk without utilities");
}

/// A main that feeds nobody's power but has buildings on its water.
fn mesh_edge(w: &World) -> Option<ec_sim_core::ids::EdgeId> {
    let net = w.utility_network();
    net.mains.iter().copied().find(|e| {
        let ed = w.graph.edge(*e);
        ed.kind == EdgeKind::Street
            && !ed.removed
            && net.parent[ed.a.index()] != Some(*e)
            && net.parent[ed.b.index()] != Some(*e)
            && (net.at_node.contains_key(&ed.a) || net.at_node.contains_key(&ed.b))
    })
}

/// Join two street ends a short way apart with a new street, making a
/// loop (the reference worlds' streets branch like trees).
fn close_a_loop(w: &mut World) -> bool {
    let g = &w.graph;
    let live: Vec<_> = g
        .edges
        .iter()
        .filter(|e| e.kind == EdgeKind::Street && !e.removed)
        .collect();
    let mut nodes: Vec<_> = live.iter().flat_map(|e| [e.a, e.b]).collect();
    nodes.sort();
    nodes.dedup();
    // Ends on different roads (a new street along a road is refused).
    let roads = |n: ec_sim_core::ids::NodeId| {
        g.adjacency[n.index()]
            .iter()
            .filter_map(|e| g.edge(*e).road)
            .collect::<Vec<_>>()
    };
    let mut pairs = vec![];
    for (i, a) in nodes.iter().enumerate() {
        let ra = roads(*a);
        for b in &nodes[i + 1..] {
            let d = g.node(*a).pos.dist_mm(g.node(*b).pos);
            if (15_000..=60_000).contains(&d)
                && !g.connected_directly(*a, *b)
                && roads(*b).iter().all(|r| !ra.contains(r))
            {
                pairs.push((d, *a, *b));
            }
        }
    }
    pairs.sort();
    for (_, a, b) in pairs.into_iter().take(200) {
        let (pa, pb) = (w.graph.node(a).pos, w.graph.node(b).pos);
        if w.submit(Command::BuildRoad {
            a: pa,
            b: pb,
            kind: EdgeKind::Street,
            bend: None,
            raised: false,
        })
        .is_ok()
        {
            return true;
        }
    }
    false
}

#[test]
fn water_mains_are_meshed_and_power_runs_radially() {
    let mut w = dense().w.clone();
    assert!(
        mesh_edge(&w).is_none(),
        "the dense district's streets branch"
    );
    assert!(close_a_loop(&mut w), "somewhere to close a loop");
    let e = mesh_edge(&w).expect("a meshed section");
    let ends = {
        let ed = w.graph.edge(e);
        [ed.a, ed.b]
    };
    w.submit(Command::BreakMain {
        utility: Utility::Power,
        edge: e,
    })
    .unwrap();
    // An open point: a fault here cuts nobody.
    assert!(w.utilities.faults.last().unwrap().cut.is_empty());
    w.submit(Command::BreakMain {
        utility: Utility::Water,
        edge: e,
    })
    .unwrap();
    let net = w.utility_network();
    let cut = &w.utilities.faults.last().unwrap().cut;
    assert!(!cut.is_empty());
    // Fed round the other way: only the section's own ends lose water.
    for b in cut {
        let s = net.service[b.index()].unwrap();
        assert!(ends.contains(&s), "{b:?} is fed from elsewhere");
    }
}

#[test]
fn a_feeder_is_added_before_demand_reaches_the_rating() {
    let mut w = dense().w.clone();
    let kw = w.power_demand_kw();
    assert!(kw > 0);
    // With no feeder from the county, the nightly check adds one.
    w.utilities.supply.feeders = 0;
    let day = w.tick / TICKS_PER_DAY + 2;
    w.run_until(at(day, 0, 1));
    let s = &w.utilities.supply;
    assert_eq!(s.feeders, 1);
    assert_eq!(s.reinforced.len(), 1);
    assert!(kw * 100 <= w.power_rating_kw() * REINFORCE_AT_PCT);
}

#[test]
fn ten_years_of_faults_come_at_the_industry_rates_and_are_all_mended() {
    let y = years(village());
    let within = |n: usize, mean: f64| (n as f64 - mean).abs() <= 3.0 * mean.sqrt() + 1.0;
    assert!(within(y.bursts, y.bursts_expected), "{y:?}");
    assert!(within(y.power, y.power_expected), "{y:?}");
    assert!(y.open_at_end <= 1, "{y:?}");
    assert!((40.0..=150.0).contains(&y.mean_power_min), "{y:?}");
    assert!(y.longest_min <= LONGEST_WATER_CUT_MIN, "{y:?}");
    assert!(y.billed_p >= y.paid_bills_p && y.paid_bills_p > 0);
}

// ------------------------------------------------- Codex review of PR 48

/// A street split to take a new junction keeps its old edge as a
/// tombstone; its main is the two new halves, not three.
#[test]
fn a_street_split_for_a_junction_does_not_count_its_main_twice() {
    use ec_sim_core::PosMm;
    let mut w = village().w.clone();
    let before = w.utility_network().main_mm;
    let n0 = w.graph.edges.len();
    let removed0: Vec<bool> = w.graph.edges.iter().map(|e| e.removed).collect();
    // A short lane off the middle of the first street that will take one.
    let streets: Vec<_> = w
        .graph
        .edges
        .iter()
        .filter(|e| e.kind == EdgeKind::Street && !e.removed && e.length_mm > 60_000)
        .map(|e| e.id)
        .collect();
    let mut built = false;
    'outer: for e in streets {
        let (a, b) = {
            let ed = w.graph.edge(e);
            (w.graph.node(ed.a).pos, w.graph.node(ed.b).pos)
        };
        let mid = PosMm::new((a.x + b.x) / 2, (a.y + b.y) / 2, (a.z + b.z) / 2);
        let (dx, dy) = (b.x - a.x, b.y - a.y);
        let len = ((dx as f64).hypot(dy as f64)) as i64;
        for side in [1, -1] {
            let end = PosMm::new(
                mid.x - side * dy * 30_000 / len,
                mid.y + side * dx * 30_000 / len,
                mid.z,
            );
            let r = w.submit(Command::BuildRoad {
                a: mid,
                b: end,
                kind: EdgeKind::Street,
                bend: None,
                raised: false,
            });
            if r.is_ok() {
                built = true;
                break 'outer;
            }
        }
    }
    assert!(built, "somewhere to build a lane");
    let g = &w.graph;
    let newly_removed: i64 = g.edges[..n0]
        .iter()
        .zip(&removed0)
        .filter(|(e, was)| e.removed && !**was && e.kind == EdgeKind::Street)
        .map(|(e, _)| e.length_mm)
        .sum();
    assert!(newly_removed > 0, "a street was split");
    let added: i64 = g.edges[n0..]
        .iter()
        .filter(|e| e.kind == EdgeKind::Street && !e.removed)
        .map(|e| e.length_mm)
        .sum();
    let after = w.utility_network().main_mm;
    assert_eq!(after, before - newly_removed + added);
}

/// A home no main reaches is without water and power all day.
#[test]
fn a_home_no_main_reaches_is_without_supply_all_day() {
    let mut w = village().w.clone();
    // Take away the county's way in: the mains have nowhere to come from.
    let gws: Vec<_> = w
        .places
        .iter()
        .filter(|p| p.kind == ec_sim::model::PlaceKind::Gateway)
        .map(|p| p.id)
        .collect();
    assert!(!gws.is_empty());
    for g in &gws {
        w.places[g.index()].kind = ec_sim::model::PlaceKind::Field;
    }
    // Saved and loaded: the networks worked out afresh.
    let w = World::load_string(&w.save_string()).unwrap();
    let net = w.utility_network();
    let b = (0..w.buildings.len())
        .find(|i| net.consumer[*i])
        .map(|i| w.buildings[i].id)
        .unwrap();
    assert!(net.unserved[b.index()]);
    let day = w.tick / TICKS_PER_DAY + 1;
    let (from, to) = (at(day, 0, 0), at(day + 1, 0, 0));
    assert!(w.supply_off(b, Utility::Power));
    assert_eq!(w.seconds_off(b, Utility::Power, from, to), to - from);
    assert_eq!(w.seconds_off(b, Utility::Water, from, to), to - from);
}

/// Two power faults cutting one home at once are one cut, not two.
#[test]
fn overlapping_cuts_count_once() {
    let d = dense();
    let mut w = d.w.clone();
    let day = d.day;
    w.run_until(at(day, 10, 0));
    // A home two feeding sections from its street node.
    let net = w.utility_network();
    let (b, near, far) = (0..w.buildings.len())
        .filter(|i| net.consumer[*i] && !net.unserved[*i])
        .find_map(|i| {
            let s = net.service[i]?;
            let e1 = net.parent[s.index()]?;
            let up = w.graph.edge(e1).other(s);
            let e2 = net.parent[up.index()]?;
            Some((w.buildings[i].id, e1, e2))
        })
        .unwrap();
    for e in [far, near] {
        w.submit(Command::BreakMain {
            utility: Utility::Power,
            edge: e,
        })
        .unwrap();
        w.run_until(w.tick + 10 * 60);
    }
    w.run_until(at(day + 1, 0, 0));
    let faults: Vec<_> = w.utilities.faults.iter().rev().take(2).cloned().collect();
    assert!(faults
        .iter()
        .all(|f| f.cut.binary_search(&b).is_ok() && f.fixed.is_some()));
    let first = faults.iter().map(|f| f.at).min().unwrap();
    let last = faults.iter().map(|f| f.fixed.unwrap()).max().unwrap();
    let off = w.seconds_off(b, Utility::Power, at(day, 0, 0), at(day + 1, 0, 0));
    assert!(off <= last - first, "{off} > {}", last - first);
}
