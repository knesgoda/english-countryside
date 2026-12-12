use ec_sim::t09e;
use ec_sim_core::time::{at, TICKS_PER_HOUR};
#[test]
fn show() {
    for hours in [36u64, 60, 84, 120] {
        let lane = t09e::lane_world();
        let mut w = lane.w;
        t09e::rain(&mut w, t09e::STORM_DAY, hours);
        let mut peak = 0;
        let mut t = w.tick;
        let end = at(t09e::STORM_DAY + 6, 0, 0);
        while t < end { t += TICKS_PER_HOUR / 2; w.run_until(t); peak = peak.max(w.water.brooks[0].depth_mm); }
        println!("hours {hours} peak {peak}");
    }
}
