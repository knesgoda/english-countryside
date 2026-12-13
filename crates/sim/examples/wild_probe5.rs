use ec_sim::wildlife::*;
use ec_sim::wildlife_report::{village, WILD_SEED};
use ec_sim_core::time::{at, day_of, fmt_tick};
fn main() {
    let (mut w, _) = village(WILD_SEED);
    let born_day = (day_of(w.tick)+1..).find(|d| (d-1)%28 == 1).unwrap();
    for d in 0..8 {
        w.run_until(at(born_day + d, 12, 0) + 1);
        for a in w.wildlife.animals.iter().filter(|a| a.species == Species::Fox && a.came == Came::Born && a.born_day == born_day as i64 && a.here_at(w.tick)) {
            println!("{} age {} round {:?}", a.id, a.age_days(born_day + d), a.round.iter().take(4).map(|s| format!("{:?} {}-{}", s.kind, fmt_tick(s.arrive), fmt_tick(s.leave))).collect::<Vec<_>>());
        }
    }
}
