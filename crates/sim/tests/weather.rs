//! Weather and seasons (SYS-13 part 1, T-09 part 1).

use ec_sim::model::*;
use ec_sim::weather::{self, puts_off, Now, Outing, Sky, STEP};
use ec_sim::world::{Command, Event};
use ec_sim::*;
use ec_sim_core::time::{at, TICKS_PER_DAY, TICKS_PER_HOUR};

#[test]
fn t09_every_check_passes() {
    let rep = ec_sim::t09::run();
    let failed: Vec<String> = rep
        .checks
        .iter()
        .filter(|c| !c.pass)
        .map(|c| format!("{}: {}", c.name, c.detail))
        .collect();
    assert!(failed.is_empty(), "{failed:#?}");
    assert_eq!(rep.checks.len(), 16);
}

fn steps_pending(w: &World) -> usize {
    w.events
        .values()
        .filter(|e| matches!(e, Event::WeatherStep { .. }))
        .count()
}

/// Turning the weather off and on again within one half hour leaves one
/// half-hourly step, not two, and the weather keeps going.
#[test]
fn off_and_on_in_one_half_hour_keeps_one_step() {
    let (mut w, _) = ec_sim::t05::build(ec_sim::t05::T05_SEED);
    w.run_until(at(1, 6, 10));
    w.submit(Command::SetWeather { on: true }).unwrap();
    w.run_until(at(1, 6, 15));
    w.submit(Command::SetWeather { on: false }).unwrap();
    w.run_until(at(1, 6, 20));
    w.submit(Command::SetWeather { on: true }).unwrap();
    assert_eq!(steps_pending(&w), 1);
    for h in 7..30 {
        w.run_until(at(1, 0, 0) + h * TICKS_PER_HOUR);
        assert_eq!(steps_pending(&w), 1, "at hour {h}");
        let v = w.check_invariants();
        assert!(v.is_empty(), "{v:?}");
    }
    // (The step at the hour itself is still to come.)
    assert_eq!(w.weather.last, at(1, 0, 0) + 29 * TICKS_PER_HOUR - STEP);
}

/// Holding or letting go of the sky exactly on a half-hour step (when the
/// step is still to come that second) must not stop the weather.
#[test]
fn a_hold_on_a_step_keeps_the_weather_going() {
    let (mut w, _) = ec_sim::t05::build(ec_sim::t05::T05_SEED);
    w.run_until(at(1, 6, 0));
    w.submit(Command::SetWeather { on: true }).unwrap();
    let t = at(1, 9, 0);
    assert_eq!(t % STEP, 0);
    w.run_until(t);
    w.submit(Command::HoldWeather {
        sky: Some(Sky::Rain),
    })
    .unwrap();
    w.run_until(at(1, 12, 0));
    w.submit(Command::HoldWeather { sky: None }).unwrap();
    let spell = w.weather.spell;
    w.run_until(at(2, 12, 0));
    assert!(w.weather.spell > spell, "spells carried on");
    assert_eq!(w.weather.last, at(2, 12, 0) - STEP);
    let v = w.check_invariants();
    assert!(v.is_empty(), "{v:?}");
}

/// Who stays in, by sky and how much they would rather be at home.
#[test]
fn puts_off_follows_the_rules() {
    let now = |sky| Now {
        sky,
        temp_dc: 80,
        wind_kph: 10,
        humidity: 90,
        fall_um: 0,
    };
    for hb in 0..10 {
        for o in [Outing::Pub, Outing::Church, Outing::Family] {
            assert_eq!(puts_off(&now(Sky::Clear), 0, hb, o), None);
            assert_eq!(puts_off(&now(Sky::Drizzle), 0, hb, o), None);
            assert_eq!(puts_off(&now(Sky::Mist), 0, hb, o), None);
            assert_eq!(puts_off(&now(Sky::HeavyRain), 0, hb, o), Some("heavy rain"));
            assert_eq!(puts_off(&now(Sky::Snow), 0, hb, o), Some("snow"));
            assert_eq!(
                puts_off(&now(Sky::Clear), weather::DEEP_SNOW_UM, hb, o),
                Some("snow lying")
            );
        }
        let rain = |o| puts_off(&now(Sky::Rain), 0, hb, o).is_some();
        assert_eq!(rain(Outing::Pub), hb >= 5);
        assert_eq!(rain(Outing::Family), hb >= 4);
        assert!(!rain(Outing::Church));
    }
}

/// A save from before the weather (Section 16's) has none and runs on as
/// it did.
#[test]
fn a_save_without_weather_runs_on_without_it() {
    let s = include_str!("fixtures/v5_s16_going_round.ecsave");
    let mut w = World::load_string(s).unwrap();
    assert!(!w.weather.on);
    assert_eq!(w.weather, Default::default());
    w.run_until(w.tick + 3 * TICKS_PER_HOUR);
    assert!(!w.save_string().lines().any(|l| l.starts_with("weather ")));
    assert_eq!(steps_pending(&w), 0);
    assert!(w.weather_lines().is_empty());
    let v = w.check_invariants();
    assert!(v.is_empty(), "{v:?}");
}

/// The Section 18 fixture: the T-05 village (seed `T05_SEED`) with the
/// weather turned on at 06:00 on day 1, heavy rain held from 18:00, saved
/// at 19:45 (two evenings at the pub put off). It loads, saves the same,
/// and runs on.
#[test]
fn a_save_with_weather_loads_and_runs_on() {
    let s = include_str!("fixtures/v6_s18_weather.ecsave");
    let w = World::load_string(s).unwrap();
    assert_eq!(w.save_string(), s);
    assert!(w.weather.on);
    assert_eq!(w.weather.hold, Some(Sky::HeavyRain));
    assert_eq!(w.weather.evenings_in, 2);
    let stayed: Vec<&str> = w
        .residents
        .iter()
        .flat_map(|r| r.itinerary.iter())
        .filter(|s| s.note.starts_with("stayed in"))
        .map(|s| s.note.as_str())
        .collect();
    assert_eq!(stayed, ["stayed in: heavy rain"; 2]);
    let mut a = w.clone();
    a.run_until(w.tick + TICKS_PER_DAY);
    // The same however it is split.
    let mut b = w.clone();
    while b.tick < w.tick + TICKS_PER_DAY {
        let to = (b.tick + 1_234).min(w.tick + TICKS_PER_DAY);
        b.run_until(to);
        b = World::load_string(&b.save_string()).unwrap();
    }
    assert_eq!(a.state_hash(), b.state_hash());
    assert_eq!(a.weather.now.sky, Sky::HeavyRain);
    let v = a.check_invariants();
    assert!(v.is_empty(), "{v:?}");
}

/// Work and school go ahead in heavy rain all day: the families village's
/// obligations are the same as under a clear sky.
#[test]
fn obligations_do_not_wait_for_the_weather() {
    let (mut base, r) = ec_sim::t05::build(ec_sim::t05::T05_SEED);
    base.run_until(at(1, 0, 0));
    base.submit(Command::SetWeather { on: true }).unwrap();
    let day = |sky| {
        let mut w = base.clone();
        w.submit(Command::HoldWeather { sky: Some(sky) }).unwrap();
        w.run_until(at(1, 23, 59));
        w.residents
            .iter()
            .flat_map(|x| {
                x.itinerary
                    .iter()
                    .filter(|s| {
                        matches!(
                            s.purpose,
                            Purpose::Work | Purpose::School | Purpose::Escort | Purpose::Collect
                        )
                    })
                    .map(move |s| (x.id, s.at, s.dest, s.done.is_some()))
            })
            .collect::<Vec<_>>()
    };
    let clear = day(Sky::Clear);
    assert_eq!(clear, day(Sky::HeavyRain));
    // Lily is walked to school and fetched in any weather.
    assert!(clear.iter().any(|s| s.0 == r.child && s.3));
}

/// Turning the weather off between half-hour steps first accounts for the
/// rain that fell since the last step (it must not be lost).
#[test]
fn turning_off_between_steps_keeps_what_fell() {
    let (mut w, _) = ec_sim::t05::build(ec_sim::t05::T05_SEED);
    w.run_until(at(1, 6, 0));
    w.submit(Command::SetWeather { on: true }).unwrap();
    w.submit(Command::HoldWeather {
        sky: Some(Sky::HeavyRain),
    })
    .unwrap();
    let before = w.weather.days.last().unwrap().fall_um;
    w.run_until(at(1, 6, 15));
    w.submit(Command::SetWeather { on: false }).unwrap();
    let d = w.weather.days.last().unwrap();
    // Heavy rain is 2 mm a half hour: 1 mm in the quarter hour.
    assert_eq!(d.fall_um - before, Sky::HeavyRain.fall_um() / 2);
    assert_eq!(w.weather.last, at(1, 6, 15));
    // Back on later: the time it was off adds nothing.
    w.run_until(at(1, 7, 0));
    w.submit(Command::SetWeather { on: true }).unwrap();
    assert_eq!(
        w.weather.days.last().unwrap().fall_um,
        before + Sky::HeavyRain.fall_um() / 2
    );
    let v = w.check_invariants();
    assert!(v.is_empty(), "{v:?}");
}
