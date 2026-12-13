//! Section 60: wet roads and puddles, and how fast the brook runs.

use ec_sim::surface::{paving_label, PAVING_STORE_UM, WET_UM};
use ec_sim::weather::Sky;
use ec_sim::wet_report::{run, wet_world};
use ec_sim::world::{Command, World};
use ec_sim_core::time::TICKS_PER_HOUR;

fn hours(w: &mut World, h: u64) {
    let t = w.tick + h * TICKS_PER_HOUR;
    w.run_until(t);
}

#[test]
fn the_report_passes() {
    let r = run();
    for c in &r.checks {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
    assert!(r.all_pass());
}

#[test]
fn the_roads_are_only_worked_out_with_the_weather() {
    let mut w = World::blank(7);
    w.submit(ec_sim::brookside::brook_command()).expect("brook");
    hours(&mut w, 30);
    assert_eq!(w.paving_label(), None);
    assert_eq!(w.paving_wet_pm(), 0);
    assert!(!w.save_string().contains("surface"));
}

#[test]
fn a_command_part_way_through_a_half_hour_counts_the_rain_once() {
    // The same rain, with and without a command in the middle of a half
    // hour (which works the weather out early): the roads come out the same
    // but for a micrometre of rounding (as the ground's water does).
    let mut a = wet_world(1, 9);
    a.submit(Command::HoldWeather {
        sky: Some(Sky::Drizzle),
    })
    .expect("drizzle");
    let mut b = a.clone();
    let t = a.tick + TICKS_PER_HOUR;
    a.run_until(t);
    b.run_until(b.tick + 10 * 60);
    b.submit(Command::HoldWeather {
        sky: Some(Sky::Drizzle),
    })
    .expect("again");
    b.run_until(t);
    assert!(
        (a.surface.paving_um - b.surface.paving_um).abs() <= 1,
        "{:?} / {:?}",
        a.surface,
        b.surface
    );
    assert!(a.surface.paving_um > 0 && a.surface.paving_um < PAVING_STORE_UM);
}

#[test]
fn labels_follow_the_water_held() {
    assert_eq!(paving_label(0), "dry");
    assert_eq!(paving_label(60), "damp");
    assert_eq!(paving_label(WET_UM), "wet");
    assert_eq!(paving_label(PAVING_STORE_UM), "puddles");
}

#[test]
fn the_brooks_speed_is_given_for_the_panel() {
    let w = wet_world(1, 0);
    let l = w.water_speed_lines();
    assert_eq!(l.len(), 1);
    assert!(l[0].ends_with(" m/s"), "{l:?}");
    assert!(l[0].contains(" runs at 0."), "{l:?}");
}

/// Whether a save has the named part (its manifest line, "name size hash").
fn has_part(save: &str, name: &str) -> bool {
    let mut lines = save.lines();
    let n: usize = lines
        .next()
        .and_then(|h| h.split(' ').nth(2))
        .and_then(|n| n.parse().ok())
        .expect("a save header");
    lines.take(n).any(|l| l.split(' ').next() == Some(name))
}

#[test]
fn falling_snow_keeps_the_roads_wet_but_does_not_fill_the_dips() {
    // Review finding: snow was counted as rain, so the roads read "puddles"
    // after a few hours of snow.
    let mut w = wet_world(1, 2);
    w.submit(Command::HoldWeather {
        sky: Some(Sky::Clear),
    })
    .expect("hold");
    hours(&mut w, 30);
    assert_eq!(w.surface.paving_um, 0, "dry to start");
    w.submit(Command::HoldWeather {
        sky: Some(Sky::Snow),
    })
    .expect("hold");
    hours(&mut w, 3);
    assert!(w.weather.snow_um > 0, "snow lying");
    assert_eq!(w.surface.paving_um, WET_UM, "wet under the snow, no more");
    assert_eq!(w.paving_label(), Some("wet"));
    // Rain on top of the snow does fill them.
    w.submit(Command::HoldWeather {
        sky: Some(Sky::HeavyRain),
    })
    .expect("hold");
    hours(&mut w, 2);
    assert_eq!(w.paving_label(), Some("puddles"));
}

#[test]
fn the_roads_part_is_saved_only_while_wet() {
    let mut w = wet_world(1, 9);
    w.submit(Command::HoldWeather {
        sky: Some(Sky::Rain),
    })
    .expect("hold");
    hours(&mut w, 2);
    assert!(has_part(&w.save_string(), "surface"));
    assert!(
        has_part(&w.save_string(), "weather"),
        "the helper reads parts"
    );
    let mut d = wet_world(1, 9);
    d.submit(Command::HoldWeather {
        sky: Some(Sky::Clear),
    })
    .expect("hold");
    hours(&mut d, 30);
    assert!(!has_part(&d.save_string(), "surface"));
}
