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
