//! Section 41: visitors and livestock over the county road (T-25 part 2).

use ec_sim::gateway::*;
use ec_sim::model::{Account, Ledger};
use ec_sim::sheep::Fate;
use ec_sim::visitors::*;
use ec_sim::visitors_report::*;
use ec_sim::world::{Command, World};
use ec_sim_core::time::{at, time_of_day, TICKS_PER_HOUR};
use std::sync::OnceLock;

/// The two villager years as they come.
fn base() -> &'static Run {
    static R: OnceLock<Run> = OnceLock::new();
    R.get_or_init(|| two_years(false))
}

/// The same two years with the county road shut three times.
fn twin() -> &'static Run {
    static R: OnceLock<Run> = OnceLock::new();
    R.get_or_init(|| two_years(true))
}

fn sheep_ledger(w: &World, from: usize, to: usize) -> (i64, i64, i64) {
    let mut bought = 0;
    let mut sold = 0;
    let mut hay = 0;
    for e in &w.ledger[from..to] {
        match e.ledger {
            Ledger::Sheep if e.from == Account::External && e.reason.starts_with("bought") => {
                bought += e.amount
            }
            Ledger::Sheep
                if e.to == Account::External
                    && (e.reason.starts_with("sold") || e.reason.starts_with("barren")) =>
            {
                sold += e.amount
            }
            Ledger::Hay if e.from == Account::External => hay += e.amount,
            _ => {}
        }
    }
    (bought, sold, hay)
}

#[test]
fn visits_come_at_the_survey_rate_and_twice_as_often_at_weekends() {
    // 293.8 million visits by 67.35 million people, in parties of two.
    let a_day = party_ppm_a_day();
    assert_eq!(a_day, 5_975, "parties a person a day, millionths");
    // Day 1 is a Monday: days 6 and 7 are the weekend.
    let weekday = visit_ppm(1, 3);
    let weekend = visit_ppm(1, 6);
    assert!(
        (weekend - 2 * weekday).abs() <= 1,
        "weekday {weekday}, weekend {weekend}"
    );
    let week: i64 = (1..=7).map(|d| visit_ppm(1, d)).sum();
    assert!(
        (week - 7 * a_day).abs() <= 7,
        "a week {week} vs {}",
        7 * a_day
    );
    assert!((visit_ppm(4, 3) - 4 * weekday).abs() <= 3);
    // Over the two years, the parties drawn match what the rate expects.
    let b = base();
    let drawn = b.w.visitors.book.drawn as i64;
    let mean = b.expected_ppm / 1_000_000;
    let sd = ((b.expected_ppm / 1_000_000) as f64).sqrt();
    assert!(
        ((drawn - mean) as f64).abs() <= 3.0 * sd,
        "{drawn} drawn vs {mean} expected"
    );
    assert!(drawn > 30, "{drawn} parties in two years");
}

#[test]
fn each_party_crosses_in_once_and_out_once_the_same_day() {
    let w = &base().w;
    let book = &w.visitors.book;
    assert!(book.parties_in > 30, "{book:?}");
    assert_eq!(book.people_in, book.people_out + w.visitors_here());
    let gone: Vec<&Visit> = w
        .visitors
        .visits
        .iter()
        .filter(|v| v.phase == VisitPhase::Gone)
        .collect();
    assert!(!gone.is_empty());
    for v in &gone {
        let i = v.crossed_in.expect("crossed in");
        let a = v.arrived.expect("arrived");
        let o = v.crossed_out.expect("crossed out");
        assert!(v.due_at <= i && i <= a && a < o, "visit {}: {v:?}", v.id);
        let tod = time_of_day(i);
        assert!(
            (11 * TICKS_PER_HOUR..15 * TICKS_PER_HOUR).contains(&tod),
            "visit {} crossed in at {tod}",
            v.id
        );
        assert!(o - i >= STAY_MIN, "visit {} stayed {}", v.id, o - i);
        assert_eq!(i / 86_400, o / 86_400, "visit {} stayed the night", v.id);
    }
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn a_visit_due_while_the_road_is_shut_never_crosses() {
    let t = twin();
    let (from, to) = t.windows[1];
    let due: Vec<&Visit> =
        t.w.visitors
            .visits
            .iter()
            .filter(|v| v.due_at >= from && v.due_at < to)
            .collect();
    assert!(!due.is_empty(), "no visits fell due while it was shut");
    for v in &due {
        assert_eq!(v.phase, VisitPhase::CalledOff, "visit {}: {v:?}", v.id);
        assert!(v.crossed_in.is_none());
        assert!(v.note.contains("the county road is shut"), "{}", v.note);
    }
    let (_, s0, s1) = &t.shuts[1];
    assert_eq!(s0.visits.parties_in, s1.visits.parties_in);
}

#[test]
fn visitors_here_when_it_shuts_stay_with_their_hosts_and_go_once_it_opens() {
    let t = twin();
    let (from, to) = t.windows[1];
    let (_, s0, s1) = &t.shuts[1];
    assert!(!s0.parties_here.is_empty(), "nobody was here when it shut");
    assert_eq!(s0.here, s1.here, "someone left while it was shut");
    assert_eq!(
        (s1.visits.held - s0.visits.held) as usize,
        s0.parties_here.len(),
        "each party held counts once"
    );
    for id in &s0.parties_here {
        let v = t.w.visitors.visits.iter().find(|v| v.id == *id).unwrap();
        let out = v.crossed_out.expect("went home in the end");
        assert!(out >= to, "visit {id} crossed out while shut");
        assert!(v.crossed_in.unwrap() < from);
    }
    assert!(
        s1.panel
            .iter()
            .any(|l| l.contains("cannot go home until the county road opens")),
        "{:?}",
        s1.panel
    );
}

#[test]
fn a_party_on_its_way_out_when_it_shuts_turns_back_to_its_hosts() {
    let mut w = start();
    // Find a party driving out to the boundary.
    let mut t = at(FIRST_DAY, 11, 0);
    let going = loop {
        w.run_until(t);
        if let Some(v) = w
            .visitors
            .visits
            .iter()
            .find(|v| v.phase == VisitPhase::Going)
        {
            break v.id;
        }
        t += 30;
        assert!(t < at(FIRST_DAY + 14, 0, 0), "nobody drove home");
    };
    let shut_at = w.tick;
    w.submit(Command::ShutCountyRoad { hours: 3 }).unwrap();
    let opens = shut_at + 3 * TICKS_PER_HOUR;
    w.run_until(opens - 1);
    let v = w.visitors.visits.iter().find(|v| v.id == going).unwrap();
    assert!(v.crossed_out.is_none(), "{v:?}");
    assert_ne!(v.phase, VisitPhase::Gone);
    let book = w.visitors.book.clone();
    assert!(book.held >= 1, "{book:?}");
    let h = v.host;
    let note = v.note.clone();
    assert!(
        note.contains("turned back at the county boundary")
            || note.contains("staying until the county road opens"),
        "{note}"
    );
    // Back with their hosts, waiting.
    assert_eq!(v.phase, VisitPhase::With, "{v:?}");
    assert_eq!(
        w.household_visitor_line(h).as_deref(),
        Some("Visitors: 2 from the towns, staying until the county road opens")
    );
    w.run_until(opens + 2 * TICKS_PER_HOUR);
    let v = w.visitors.visits.iter().find(|v| v.id == going).unwrap();
    assert!(v.crossed_out.is_some_and(|o| o >= opens), "{v:?}");
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn every_sheep_and_load_of_hay_crosses_with_a_receipt() {
    let b = base();
    let w = &b.w;
    let g = &w.gateway.stock;
    let (bought, sold, hay) = sheep_ledger(w, b.start.ledger, w.ledger.len());
    assert!(bought > 0 && sold > 0 && hay > 0, "{bought} {sold} {hay}");
    assert_eq!(bought, g.sheep_in as i64);
    assert_eq!(sold, g.sheep_out as i64);
    assert_eq!(hay, g.hay_kg_in);
    let sheep_in: i64 = b
        .crossings
        .iter()
        .filter(|r| r.freight == Freight::Livestock && r.from == "the livestock market")
        .map(|r| r.amount)
        .sum();
    let sheep_out: i64 = b
        .crossings
        .iter()
        .filter(|r| r.freight == Freight::Livestock && r.to == "the livestock market")
        .map(|r| r.amount)
        .sum();
    let hay_in: i64 = b
        .crossings
        .iter()
        .filter(|r| r.freight == Freight::Fodder)
        .map(|r| r.amount)
        .sum();
    assert_eq!((sheep_in, sheep_out, hay_in), (bought, sold, hay));
    assert_eq!(
        b.crossings
            .iter()
            .filter(|r| r.freight == Freight::Livestock)
            .count() as u32,
        g.sheep_trips
    );
    for r in &b.crossings {
        let lorry = match r.freight {
            Freight::Livestock => "the livestock haulier's lorry",
            _ => "the hay merchant's lorry",
        };
        assert!(r.vehicle.starts_with(lorry), "{r:?}");
    }
    // A sheep that left the flock left the books once.
    let left = w
        .ledger
        .iter()
        .filter(|e| e.ledger == Ledger::Sheep && e.to == Account::External)
        .count();
    let gone = w
        .sheep
        .sheep
        .iter()
        .filter(|s| s.fate != Fate::Alive)
        .count();
    assert_eq!(left, gone);
}

#[test]
fn no_sheep_can_be_bought_and_no_hay_comes_while_the_road_is_shut() {
    let t = twin();
    assert!(
        t.buy_refused
            .starts_with("REFUSED the livestock haulier cannot bring them"),
        "{}",
        t.buy_refused
    );
    for (i, (_, s0, s1)) in t.shuts.iter().enumerate() {
        assert_eq!(
            sheep_ledger(&t.w, s0.ledger, s1.ledger),
            (0, 0, 0),
            "shut {i}"
        );
    }
    let (from, to) = t.windows[0];
    assert!(!t
        .crossings
        .iter()
        .any(|r| r.crossed_at >= from && r.crossed_at < to));
    let (_, h0, h1) = &t.shuts[0];
    assert!(h1.hay_kg < h0.hay_kg || h0.hay_kg == 0);
    assert!(t
        .w
        .sheep
        .notes
        .iter()
        .any(|n| n.t >= from && n.t < to && n.text.contains("no hay can come")));
    assert!(t
        .crossings
        .iter()
        .any(|r| r.freight == Freight::Fodder && r.crossed_at >= to));
}

#[test]
fn fat_lambs_the_september_sale_and_scanning_wait_for_the_road() {
    let t = twin();
    let (from, to) = t.windows[1];
    let (_, _, s1) = &t.shuts[1];
    assert!(s1.fit_lambs > 0, "no lambs were fit while it was shut");
    assert!(t
        .crossings
        .iter()
        .filter(|r| r.freight == Freight::Livestock)
        .all(|r| r.crossed_at < from || r.crossed_at >= to));
    assert!(t.crossings.iter().any(|r| r.what.contains("lambs sold fit")
        && r.crossed_at >= to
        && r.crossed_at < to + 2 * 86_400));
    assert!(t
        .crossings
        .iter()
        .any(|r| r.what.contains("shearling") && r.crossed_at >= to));
    let (sfrom, sto) = t.windows[2];
    let (_, c0, c1) = &t.shuts[2];
    assert!(!c0.scanned && !c1.scanned);
    let scan =
        t.w.sheep
            .notes
            .iter()
            .find(|n| n.t >= sfrom && n.text.starts_with("scanned"))
            .expect("scanned in the end");
    assert!(scan.t >= sto);
    // As it comes, scanning was during that shut's hours.
    assert!(base()
        .w
        .sheep
        .notes
        .iter()
        .any(|n| n.t >= sfrom && n.t < sto && n.text.starts_with("scanned")));
}

#[test]
fn a_save_made_while_visitors_wait_for_the_road_replays_the_same() {
    let t = twin();
    assert!(t.mid_save.contains("\nvisitors"));
    assert!(t.shuts[1].1.here > 0);
    let l = replay_from_mid(t).expect("replays");
    assert_eq!(l.state_hash(), t.w.state_hash());
}

#[test]
fn visitors_need_the_county_roads_books_and_stay_on_while_any_are_here() {
    let mut w = ec_sim::soak::region(SEED, false).w;
    w.run_until(at(FIRST_DAY, 0, 0));
    assert!(!w.save_string().contains("\nvisitors"));
    let r = w.submit(Command::SetVisitors { on: true });
    assert!(r.is_err(), "{r:?}");
    w.submit(Command::SetGateways { on: true }).unwrap();
    w.submit(Command::SetVisitors { on: true }).unwrap();
    // Wait for a party to arrive.
    let mut t = at(FIRST_DAY, 11, 0);
    while w.visitors_here() == 0 {
        t += 15 * 60;
        w.run_until(t);
        assert!(t < at(FIRST_DAY + 14, 0, 0));
    }
    let r = w.submit(Command::SetVisitors { on: false });
    assert!(
        r.as_ref()
            .is_err_and(|e| e.contains("let them go home first")),
        "{r:?}"
    );
    // Nor can the county road stop keeping its books while visitors come.
    let r = w.submit(Command::SetGateways { on: false });
    assert!(
        r.as_ref()
            .is_err_and(|e| e.contains("visitors come over the county road")),
        "{r:?}"
    );
    // Once they have gone, it can be switched off; anyone still due is
    // called off and nobody else comes.
    while w.visitors_here() > 0 {
        t += 15 * 60;
        w.run_until(t);
    }
    w.submit(Command::SetVisitors { on: false }).unwrap();
    w.submit(Command::SetGateways { on: false }).unwrap();
    assert!(w.visitors.visits.iter().all(|v| v.phase != VisitPhase::Due));
    let came = w.visitors.book.parties_in;
    w.run_until(t + 7 * 86_400);
    assert_eq!(w.visitors.book.parties_in, came);
}

#[test]
fn the_report_passes() {
    let rep = ec_sim::visitors_report::run();
    for c in &rep.checks {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
    assert_eq!(rep.checks.len(), 11);
}

#[test]
fn a_flock_bought_after_the_september_sale_waits_for_next_years() {
    // With the county road's books, a market day missed while the road
    // was shut is made up once it opens; a flock bought after the day
    // must not be culled and topped up as soon as it arrives.
    let mut w = start();
    // Day 44 is the 16th of the second villager year: two days after the
    // September sale (the 14th).
    w.run_until(at(44, 8, 0));
    let said = ec_sim::soak::pasture_pub(&mut w);
    assert!(said.iter().all(|s| !s.contains("REFUSED")), "{said:?}");
    let trips = w.gateway.stock.sheep_trips;
    assert_eq!(trips, 1, "{said:?}");
    w.run_until(at(46, 8, 0));
    let g = &w.gateway.stock;
    assert_eq!((g.sheep_trips, g.sheep_out), (1, 0), "{:?}", w.gateway.log);
}

#[test]
fn a_save_from_section_40_with_the_county_roads_books_still_loads() {
    // Made by the Section 40 build: the county road's books on and the road
    // shut, before the books counted sheep and hay.
    let s = include_str!("fixtures/v9_s40_gateway.ecsave");
    let mut w = World::load_string(s).expect("a Section 40 save loads");
    assert!(w.gateway.on);
    assert!(w.gateway.shut_until.is_some());
    assert_eq!(w.gateway.book.crates_in, 4);
    assert_eq!(w.gateway.log.len(), 2);
    assert_eq!(w.gateway.receipts.len(), 4);
    assert!(!w.visitors.on);
    assert_eq!(w.gateway.stock, StockBook::default());
    let t = w.tick;
    w.run_until(t + 12 * TICKS_PER_HOUR);
    assert!(w.gateway.shut_until.is_none(), "the road opened");
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
    let again = World::load_string(&w.save_string()).expect("reloads");
    assert_eq!(again.state_hash(), w.state_hash());
}
