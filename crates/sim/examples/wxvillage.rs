use ec_sim::weather::Sky;
use ec_sim::world::Command;
use ec_sim_core::time::at;
fn leisure_done(w: &ec_sim::world::World) -> (usize, usize) {
    let mut done = 0; let mut noted = 0;
    for r in &w.residents {
        for s in &r.itinerary {
            if matches!(s.purpose, ec_sim::model::Purpose::Leisure) {
                if s.done.is_some() { done += 1 }
                if s.note.starts_with("stayed in") { noted += 1 }
            }
        }
    }
    (done, noted)
}
fn main() {
    let t0 = std::time::Instant::now();
    let p = ec_sim::paired::village();
    println!("built in {:?}, day {}, people {}", t0.elapsed(), p.day, p.w.population());
    let mut base = p.w.clone();
    base.run_until(at(p.day, 0, 0));
    base.submit(Command::SetWeather { on: true }).unwrap();
    let t1 = std::time::Instant::now();
    let mut w = base.clone();
    for d in 0..28 {
        w.run_until(at(p.day + d, 23, 59));
        let (done, noted) = leisure_done(&w);
        let wd = w.weather.days.last().unwrap();
        println!("day {} {} {}..{} rain {:.1}mm leisure {} stayed {} {}", wd.day, ec_sim_folk::life::season_label(wd.day), ec_sim::weather::fmt_temp(wd.min_dc), ec_sim::weather::fmt_temp(wd.max_dc), wd.fall_um as f64/1000.0, done, noted, w.check_invariants().len());
    }
    println!("28 days in {:?}; {:?}", t1.elapsed(), w.weather_lines());
    for sky in [Sky::Clear, Sky::Rain, Sky::HeavyRain] {
        let mut w = base.clone();
        w.run_until(at(p.day, 17, 0));
        w.submit(Command::HoldWeather { sky: Some(sky) }).unwrap();
        w.run_until(at(p.day, 23, 59));
        println!("{:?}: leisure {:?} {:?}", sky, leisure_done(&w), w.weather_lines());
    }
}
