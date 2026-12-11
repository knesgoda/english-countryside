use ec_sim::weather::*;
fn main() {
    let seed: u64 = std::env::args().nth(1).and_then(|s| s.parse().ok()).unwrap_or(0xEC00015EED);
    let years = 20;
    let w = run_alone(seed, 28 * years);
    let mut by = [[0i64; 12]; 4]; // n, tmean sum, min min, max max, fall, wet steps, snow steps, mist steps, soil sum, frost days, snow-lying days, runoff
    let mut minmin = [999i64; 4];
    let mut maxmax = [-999i64; 4];
    for d in &w.days {
        let s = season_of(d.day);
        let b = &mut by[s];
        b[0] += 1;
        b[1] += (d.min_dc + d.max_dc) / 2;
        b[2] += d.min_dc;
        b[3] += d.max_dc;
        b[4] += d.fall_um;
        b[5] += (d.skies[4] + d.skies[5] + d.skies[6] + d.skies[7]) as i64;
        b[6] += d.skies[7] as i64;
        b[7] += d.skies[3] as i64;
        b[8] += d.soil_um;
        b[9] += (d.min_dc <= 0) as i64;
        b[10] += (d.snow_um > 0) as i64;
        b[11] += d.runoff_um;
        minmin[s] = minmin[s].min(d.min_dc);
        maxmax[s] = maxmax[s].max(d.max_dc);
    }
    for s in 0..4 {
        let b = by[s];
        let n = b[0];
        let steps: i64 = w.days.iter().filter(|d| season_of(d.day) == s).map(|d| d.skies.iter().sum::<u32>() as i64).sum();
        println!(
            "{} days {} mean {:.1} low {:.1} high {:.1} (min {:.1} max {:.1}) rain {:.2} mm/day wet {:.1}% snow {:.2}% mist {:.1}% soil {:.0} mm frostdays {} snowdays {} runoff {:.2} mm/day",
            ["Spring", "Summer", "Autumn", "Winter"][s], n,
            b[1] as f64 / n as f64 / 10.0, b[2] as f64 / n as f64 / 10.0, b[3] as f64 / n as f64 / 10.0,
            minmin[s] as f64 / 10.0, maxmax[s] as f64 / 10.0,
            b[4] as f64 / n as f64 / 1000.0, b[5] as f64 * 100.0 / steps as f64, b[6] as f64 * 100.0 / steps as f64, b[7] as f64 * 100.0 / steps as f64,
            b[8] as f64 / n as f64 / 1000.0, b[9], b[10], b[11] as f64 / n as f64 / 1000.0
        );
    }
    println!("spells {}", w.spell);
    for d in w.days.iter().take(28) {
        println!("day {} {}..{} fall {} soil {} snow {} skies {:?}", d.day, fmt_temp(d.min_dc), fmt_temp(d.max_dc), d.fall_um, d.soil_um, d.snow_um, d.skies);
    }
}
