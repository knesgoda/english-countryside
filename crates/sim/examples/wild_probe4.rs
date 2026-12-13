use ec_sim::wildlife::*;
use ec_sim::wildlife_report::{village, WILD_SEED};
use ec_sim_core::time::{day_of, fmt_tick, TICKS_PER_DAY};
fn main() {
    let (mut w, said) = village(WILD_SEED);
    println!("{said} start day {} doy {}", day_of(w.tick), (day_of(w.tick)-1)%28);
    let mut seen = 0;
    let start = w.tick;
    for d in 0..56 {
        w.run_until(start + (d+1) * TICKS_PER_DAY);
        for h in &w.wildlife.log[seen..] {
            let a = w.animal(h.animal).unwrap();
            if a.species == Species::Fox { println!("{} {} {:?} {} {}", fmt_tick(h.at), h.animal, a.fate, if a.female {"F"} else {"M"}, h.what); }
        }
        seen = w.wildlife.log.len();
    }
    for a in &w.wildlife.animals { if a.species == Species::Fox { println!("{} {:?} {:?} born {} f={} why={}", a.id, a.came, a.fate, a.born_day, a.female, a.why);} }
}
