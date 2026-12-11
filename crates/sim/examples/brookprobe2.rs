use ec_sim::model::*;
use ec_sim::weather::Sky;
use ec_sim::world::Command;
use ec_sim_core::time::{at, fmt_hm};
use std::collections::BTreeSet;

fn main() {
    let args: Vec<u64> = std::env::args()
        .skip(1)
        .map(|a| a.parse().unwrap())
        .collect();
    let hold_h = args.first().copied().unwrap_or(6);
    let p = ec_sim::brookside::village();
    let mut w = p.w.clone();
    w.run_until(at(p.day, 0, 0));
    w.submit(Command::SetWeather { on: true }).unwrap();
    let d0 = 22;
    w.run_until(at(d0, 0, 0));
    w.submit(Command::HoldWeather {
        sky: Some(Sky::HeavyRain),
    })
    .unwrap();
    w.run_until(at(d0, hold_h, 0));
    w.submit(Command::HoldWeather { sky: None }).unwrap();
    let mut seen = BTreeSet::new();
    let (ford, fb, br) = (p.ford, p.footbridge, p.bridge);
    let mut t = at(d0, hold_h, 0);
    while t < at(d0, 22, 0) {
        t += 60;
        w.run_until(t);
        for r in &w.residents {
            let (kind, trip) = match &r.state {
                ResState::Walking(tr) => ("walk", tr),
                ResState::Driving(tr) => ("drive", tr),
                _ => continue,
            };
            if !seen.insert((r.id, trip.depart)) {
                continue;
            }
            let via = if trip.route.edges.contains(&ford) {
                "FORD"
            } else if trip.route.edges.contains(&fb) {
                "footbridge"
            } else if trip.route.edges.contains(&br) {
                "BRIDGE LANE"
            } else {
                continue;
            };
            println!(
                "{} {} {} {} -> {} via {via} ({} m) depth {}",
                fmt_hm(trip.depart),
                r.name,
                kind,
                w.place(trip.from).name,
                w.place(trip.to).name,
                trip.route.length_mm / 1000,
                w.water.brooks[0].depth_mm
            );
        }
    }
    println!("failed drives {}", w.transport.failed_drives);
    for r in &w.residents {
        if r.last_note.contains("could not") || r.last_note.contains("under") {
            println!("{}: {}", r.name, r.last_note);
        }
    }
    println!(
        "violations {:?}",
        w.check_invariants().iter().take(3).collect::<Vec<_>>()
    );
}
