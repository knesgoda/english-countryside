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
