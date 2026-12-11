use ec_sim::weather::*;
use ec_sim_core::time::{day_of, TICKS_PER_DAY};
fn main() {
    let thr = [29_000i64, 30_000, 30_500, 31_500];
    let mut work = vec![[0u64; 4]; 28];
    let mut light = vec![0u64; 28];
    let mut logged = vec![0u64; 28];
    let mut dry = vec![0u64; 28];
    let mut steps = vec![0u64; 28];
    let mut temp = vec![0i64; 28];
    let seeds = 40u64;
    for s in 0..seeds {
        let seed = 0xEC00_0000_0000 + s * 7919;
        let mut w = Weather::default();
        w.start(seed, 0);
        let mut t = STEP;
        while t <= 56 * TICKS_PER_DAY {
            w.advance(seed, t);
            let d = ((day_of(t) - 1) % 28) as usize;
            steps[d] += 1;
            temp[d] += w.now.temp_dc.max(0);
            if w.soil_um >= WATERLOGGED_UM { logged[d] += 1; }
            if w.soil_um < 12_000 { dry[d] += 1; }
            if !dark_at(t) {
                light[d] += 1;
                for (i, th) in thr.iter().enumerate() {
                    if !w.now.sky.wet() && w.snow_um == 0 && w.soil_um < *th { work[d][i] += 1; }
                }
            }
            t += STEP;
        }
    }
    let mut tt = 0i64;
    for d in 0..28 {
        tt += temp[d] * 13 / (steps[d] as i64 / 48).max(1);
        println!("doy {d:2}: light {:4} work% {:?} logged/day {:.2} dry/day {:.1} meanT {:.1} cumTT(from0) {}",
          light[d], work[d].iter().map(|x| x*100/light[d].max(1)).collect::<Vec<_>>(),
          logged[d] as f64 / (seeds*2) as f64, dry[d] as f64/(seeds*2) as f64,
          temp[d] as f64 / steps[d] as f64 / 10.0, tt/480);
    }
}
