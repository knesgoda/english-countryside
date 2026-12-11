use ec_sim::weather::Sky;
use ec_sim::world::Command;
use ec_sim_core::time::{at, fmt_hm};

fn main() {
    let args: Vec<u64> = std::env::args()
        .skip(1)
        .map(|a| a.parse().unwrap())
        .collect();
    let (hold_from, hold_h, sky) = (
        args.first().copied().unwrap_or(0),
        args.get(1).copied().unwrap_or(12),
        args.get(2).copied().unwrap_or(6),
    );
    let sky = match sky {
        5 => Sky::Rain,
        4 => Sky::Drizzle,
        _ => Sky::HeavyRain,
    };
    let t0 = std::time::Instant::now();
    let p = ec_sim::brookside::village();
    let mut w = p.w.clone();
    w.run_until(at(p.day, 0, 0));
    w.submit(Command::SetWeather { on: true }).unwrap();
    let d0 = 22;
    w.run_until(at(d0, 0, 0));
    println!(
        "to day {d0} in {:?}; depth {} q {}",
        t0.elapsed(),
        w.water.brooks[0].depth_mm,
        w.water.brooks[0].flow_lps
    );
    w.run_until(at(d0, hold_from, 0));
    w.trace_enabled = true;
    w.submit(Command::HoldWeather { sky: Some(sky) }).unwrap();
    let mut t = at(d0, hold_from, 0);
    let end = at(d0 + 3, 0, 0);
    let mut released = false;
    while t < end {
        t += 1800;
        if !released && t >= at(d0, hold_from + hold_h, 0) {
            w.run_until(t);
            w.submit(Command::HoldWeather { sky: None }).unwrap();
            released = true;
        }
        w.run_until(t + 1);
        let b = &w.water.brooks[0];
        if (t / 1800) % 2 == 0 {
            println!(
                "day {} {} depth {:4} q {:5} soil {:5} sky {:?} closed {:?}",
                t / 86400 + 1,
                fmt_hm(t),
                b.depth_mm,
                b.flow_lps,
                w.weather.soil_um,
                w.weather.now.sky,
                w.water
                    .closed
                    .iter()
                    .map(|x| (x.0 .0, x.1))
                    .collect::<Vec<_>>()
            );
        }
    }
    println!(
        "turned_off {} closures {}",
        w.water.turned_off,
        w.water.closures.len()
    );
    let v = w.check_invariants();
    println!("violations {:?}", v.iter().take(4).collect::<Vec<_>>());
    let fails: Vec<_> = w
        .trace
        .iter()
        .filter(|l| {
            l.contains("under")
                || l.contains("closed to")
                || l.contains("open again")
                || l.contains("turned off")
        })
        .take(40)
        .collect();
    for f in fails {
        println!("{f}");
    }
}
