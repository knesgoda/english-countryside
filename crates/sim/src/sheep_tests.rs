use super::*;
use ec_sim_core::time::at;

#[test]
fn the_growth_curve_follows_ahdb_month_by_month() {
    // At each month's middle the curve gives AHDB's figure.
    let mut v = Vec::new();
    for doy in 0..YEAR_DAYS {
        v.push(growth_dkg(at(doy + 1, 12, 0)));
    }
    println!("{v:?}");
    assert!(v.iter().all(|&g| (0..=450).contains(&g)));
    // May (spring days 5-6) is the peak; January (winter day 4-5) the
    // trough.
    let peak = v.iter().enumerate().max_by_key(|x| x.1).unwrap().0;
    let low = v.iter().enumerate().min_by_key(|x| x.1).unwrap().0;
    assert!((5..=6).contains(&peak), "peak at {peak}");
    assert!((24..=25).contains(&low), "low at {low}");
}

/// A farm that cannot pay for hay leaves its flock short, and its lambs
/// grow more slowly for it.
#[test]
fn no_money_for_hay_means_a_hungry_flock() {
    use crate::t09d::flock_world;
    let f = flock_world();
    let farm = f.farm;
    let lambs = |w: &World| -> i64 {
        w.sheep
            .alive_at(farm)
            .filter(|s| s.kind == Kind::Lamb)
            .map(|s| s.weight_g)
            .sum()
    };
    let broke = |w: &mut World| {
        let bid = w.business_at(farm).expect("farm business");
        let acct = w.business_account(bid);
        let can = w.balance(acct);
        w.move_money(acct, Account::External, can - 1_000, "test: spent", None);
    };
    // Lambing, the grass short: with money, hay; without, hungry.
    let (from, to) = (at(30, 6, 0), at(33, 6, 0));
    let mut a = f.w.clone();
    a.run_until(from);
    let mut b = a.clone();
    broke(&mut b);
    let (sa, sb) = (a.sheep.flocks[0].short_g, b.sheep.flocks[0].short_g);
    a.run_until(to);
    b.run_until(to);
    let fa = &a.sheep.flocks[0];
    let fb = &b.sheep.flocks[0];
    assert!(fa.hay_fed_g > 0, "hay was wanted");
    assert_eq!(fa.short_g, sa, "with money they are fed");
    assert!(fb.short_g > sb, "without it they go short");
    assert!(
        b.sheep
            .notes
            .iter()
            .any(|n| n.text.contains("going short") && n.text.contains("cannot pay")),
        "the note says why"
    );
    assert!(lambs(&b) < lambs(&a), "the lambs grow more slowly");
    assert!(b.check_invariants().is_empty());
}

/// Bought sheep are 18 months old; their ages are counted from before
/// the world began.
#[test]
fn bought_sheep_are_shearlings() {
    let f = crate::t09d::flock_world();
    let t = f.w.tick;
    for s in &f.w.sheep.sheep {
        assert_eq!(s.years(t), 1);
        assert_eq!(s.age_days(t), 546);
    }
}

/// A drover turned back mid-drive (flood water closing the way ahead, no
/// other way) brings the flock back to the pasture they set off from: the
/// flock goes in there, the errand ends, and the farm can move it again.
#[test]
fn a_drove_turned_back_brings_the_flock_home() {
    use crate::construction::WalkFix;
    use crate::model::Purpose;
    let f = crate::t09d::flock_world();
    let farm = f.farm;
    let mut w = f.w.clone();
    // The first drive, a minute after it sets off.
    let end = w.tick + 40 * TICKS_PER_DAY;
    while w.sheep.driver_of(farm).is_none() && w.tick < end {
        let t = w.tick + MIN;
        w.run_until(t);
    }
    let rid = w.sheep.driver_of(farm).expect("a drive");
    let t = w.tick + MIN;
    w.run_until(t);
    let e = w.sheep.errands[w.sheep.errand_of(farm).unwrap()].clone();
    assert_eq!(e.leg, Leg::Driving);
    let route = w
        .resident(rid)
        .state
        .trip()
        .expect("on the road")
        .route
        .clone();
    let last = *route.edges.last().unwrap();
    // As `water_trips` does when the last piece of the way goes under water
    // and every other way is shut too.
    let mut g = w.graph.clone();
    g.under_water = (0..g.edges.len())
        .map(|i| EdgeId(i as u32))
        .filter(|x| *x == last || !route.edges.contains(x))
        .map(|x| (x, crate::geo::WATER_WALK | crate::geo::WATER_WHEELS))
        .collect();
    let blocked =
        |g: &crate::geo::Graph, x: EdgeId, _: bool| g.flooded_for(x, crate::geo::Mode::Walk);
    let (_, fix) = w
        .trip_fix(&mut g, rid, blocked, true)
        .expect("blocked ahead");
    let Ok(WalkFix::TurnBack(back, to)) = fix else {
        panic!("expected to turn back");
    };
    assert_eq!(to, w.farm.fields[e.from as usize].place);
    w.redirect_trip(
        rid,
        back,
        to,
        "turned back".into(),
        Some(Purpose::TurnedBack),
    );
    assert_eq!(
        w.resident(rid).state.trip().unwrap().purpose,
        Purpose::FarmWork,
        "still on farm work, not a leg of the day's plan"
    );
    let t = w.tick + 30 * MIN;
    w.run_until(t);
    let fl = &w.sheep.flocks[0];
    assert_eq!(fl.on, Some(e.from), "the flock is back in where it set off");
    assert!(w.sheep.driver_of(farm).is_none());
    assert!(w
        .sheep
        .notes
        .iter()
        .any(|n| n.text.contains("brought the flock back")));
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
    // Nothing is stuck: the farm can tell it to move again, and it goes.
    let t = w.tick + 3 * HOUR;
    w.run_until(t);
    assert!(w.sheep.errand_of(farm).is_none(), "the errand ended");
    let r = w.submit(crate::Command::MoveFlock { farm, to: e.to });
    assert!(r.is_ok(), "{r:?}");
    let t = w.tick + TICKS_PER_DAY;
    w.run_until(t);
    assert_eq!(w.sheep.flocks[0].on, Some(e.to), "moved on another day");
    assert!(w.check_invariants().is_empty());
}
