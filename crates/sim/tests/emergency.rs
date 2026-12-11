//! Injuries and the emergency response (SYS-27 COL-02/03, T-31 G2 part 1).

use ec_sim::emergency::Hurt;
use ec_sim::t31g2;

#[test]
#[ignore]
fn explore_minor() {
    for l in t31g2::explore(Hurt::Minor, 1) {
        println!("{l}");
    }
}

#[test]
#[ignore]
fn explore_report() {
    let rep = t31g2::report(t31g2::SEED);
    println!("{}", t31g2::markdown(&rep, "dev", "-"));
}

