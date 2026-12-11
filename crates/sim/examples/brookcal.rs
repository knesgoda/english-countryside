use ec_sim::world::{Command, World};
use ec_sim_core::time::TICKS_PER_DAY;
use ec_sim_core::PosMm;

fn main() {
    let args: Vec<i64> = std::env::args()
        .skip(1)
        .map(|a| a.parse().unwrap())
        .collect();
    let (width, bank, ha) = (
        args.first().copied().unwrap_or(2500),
        args.get(1).copied().unwrap_or(600),
        args.get(2).copied().unwrap_or(1200),
    );
    let mut w = World::blank(ec_sim::t09::CLIMATE_SEED);
    w.submit(Command::SetWeather { on: true }).unwrap();
    w.submit(Command::AddBrook {
        name: "Test Brook".into(),
        points: vec![
            PosMm::new(100_000, 400_000, 0),
            PosMm::new(100_000, -400_000, 0),
        ],
        width_mm: width as u32,
        bank_mm: bank as u32,
        meadow_mm: 20_000,
        catchment_ha: ha as u32,
        fall_mm_per_km: 2_000,
    })
    .unwrap();
    let b0 = w.water.brooks[0].clone();
    println!(
        "bankfull {} L/s, start {} L/s depth {}",
        b0.bankfull_lps(),
        b0.flow_lps,
        b0.depth_mm
    );
    let days = 560u64;
    let mut depths = vec![];
    let mut t = 0;
    while t < days * TICKS_PER_DAY {
        t += 1800;
        w.run_until(t + 1);
        depths.push((t, w.water.brooks[0].depth_mm, w.water.brooks[0].flow_lps));
    }
    let b = &w.water.brooks[0];
    println!(
        "in {} m3 out {} m3 held {} m3",
        b.in_ml / 1_000_000,
        b.out_ml / 1_000_000,
        b.held_ml() / 1_000_000
    );
    let skip = 56 * 48; // spin up 2 years
    let d = &depths[skip..];
    let n = d.len() as i64;
    let cnt = |th: i64| d.iter().filter(|x| x.1 >= th).count() as i64;
    let events = |th: i64| {
        let mut c = 0;
        let mut on = false;
        for x in d {
            if x.1 >= th && !on {
                c += 1;
                on = true;
            }
            if x.1 < th {
                on = false;
            }
        }
        c
    };
    for (lab, th) in [
        ("walkers ford", 130),
        ("cars ford", 250),
        ("over banks", bank + 1),
        ("footbridge approach", bank + 107 + 30),
        ("bypass", bank + 107 + 150),
    ] {
        println!(
            "{lab:>20} >= {th}: {:.2}% of time, {} events in {} days",
            cnt(th) as f64 * 100.0 / n as f64,
            events(th),
            (n / 48)
        );
    }
    let mean_q: i64 = d.iter().map(|x| x.2).sum::<i64>() / n;
    let max = d.iter().max_by_key(|x| x.1).unwrap();
    let min = d.iter().min_by_key(|x| x.1).unwrap();
    println!(
        "mean flow {} L/s; max depth {} (q {}) at day {}; min depth {} (q {})",
        mean_q,
        max.1,
        max.2,
        max.0 / 86400 + 1,
        min.1,
        min.2
    );
    // by season
    for s in 0..4 {
        let sel: Vec<_> = d.iter().filter(|x| ((x.0 / 86400) % 28) / 7 == s).collect();
        let q: i64 = sel.iter().map(|x| x.2).sum::<i64>() / sel.len() as i64;
        let dep: i64 = sel.iter().map(|x| x.1).sum::<i64>() / sel.len() as i64;
        let mx = sel.iter().map(|x| x.1).max().unwrap();
        let mn = sel.iter().map(|x| x.1).min().unwrap();
        println!("season {s}: mean q {q} L/s, mean depth {dep} mm, range {mn}..{mx}");
    }
    let v = w.check_invariants();
    println!("violations {:?}", v.iter().take(3).collect::<Vec<_>>());
}
