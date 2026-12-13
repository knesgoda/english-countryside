//! Section 60 report: wet roads and puddles that come with the rain and
//! dry after it, and how fast the brook runs (G4's rain and flowing
//! water): `ec_headless wet`.

use crate::acceptance::Check;
use crate::surface::{paving_label, PAVING_STORE_UM, WET_UM};
use crate::weather::Sky;
use crate::world::{Command, World};
use ec_sim_core::time::{TICKS_PER_DAY, TICKS_PER_HOUR};
use ec_sim_core::Tick;

#[derive(Clone, Debug, Default)]
pub struct WetReport {
    pub checks: Vec<Check>,
    /// (time, sky, roads, ground, brook) through a rainy day.
    pub timeline: Vec<String>,
}

impl WetReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(r: &mut WetReport, name: &str, pass: bool, detail: String) {
    r.checks.push(Check {
        name: name.into(),
        pass,
        detail,
    });
}

pub const SEED: u64 = 0xec60_0001;

/// The brook on a blank map with the weather, run to day `day` at `hour`.
pub fn wet_world(day: u64, hour: u64) -> World {
    let mut w = World::blank(SEED);
    w.submit(Command::SetWeather { on: true }).expect("weather");
    w.submit(crate::brookside::brook_command()).expect("brook");
    w.run_until(day * TICKS_PER_DAY + hour * TICKS_PER_HOUR);
    w
}

/// Whether a save lists the named part in its manifest ("name size hash"
/// lines after the header).
pub fn has_part(save: &str, name: &str) -> bool {
    let mut lines = save.lines();
    let n: usize = lines
        .next()
        .and_then(|h| h.split(' ').nth(2))
        .and_then(|n| n.parse().ok())
        .unwrap_or(0);
    lines.take(n).any(|l| l.split(' ').next() == Some(name))
}

fn hold(w: &mut World, sky: Option<Sky>) {
    w.submit(Command::HoldWeather { sky }).expect("hold");
}

fn hours(w: &mut World, h: u64) {
    let t = w.tick + h * TICKS_PER_HOUR;
    w.run_until(t);
}

/// Half hours from now until the roads read `want`, within `limit`.
fn until(w: &mut World, want: &str, limit: Tick) -> Option<Tick> {
    let start = w.tick;
    while w.tick < start + limit {
        if w.paving_label() == Some(want) {
            return Some(w.tick - start);
        }
        let t = w.tick + crate::weather::STEP;
        w.run_until(t);
    }
    (w.paving_label() == Some(want)).then(|| w.tick - start)
}

fn hm(t: Tick) -> String {
    format!(
        "{} h {:02} min",
        t / TICKS_PER_HOUR,
        (t % TICKS_PER_HOUR) / 60
    )
}

pub fn run() -> WetReport {
    let mut r = WetReport::default();

    // 1. Before any rain the roads are dry; heavy rain fills the dips to
    //    puddles within the hour; drizzle takes longer.
    let mut w = wet_world(1, 10);
    hold(&mut w, Some(Sky::Clear));
    hours(&mut w, 3);
    let dry_before = w.paving_label() == Some("dry");
    let mut heavy = w.clone();
    hold(&mut heavy, Some(Sky::HeavyRain));
    let to_puddles = until(&mut heavy, "puddles", 6 * TICKS_PER_HOUR);
    let mut drizzle = w.clone();
    hold(&mut drizzle, Some(Sky::Drizzle));
    let drizzle_puddles = until(&mut drizzle, "puddles", 12 * TICKS_PER_HOUR);
    check(
        &mut r,
        "Rain fills the dips in the roads: heavy rain brings puddles within the hour, drizzle takes hours",
        dry_before
            && to_puddles.is_some_and(|t| t <= TICKS_PER_HOUR)
            && drizzle_puddles.is_some_and(|t| t > 3 * TICKS_PER_HOUR)
            && heavy.surface.paving_um == PAVING_STORE_UM,
        format!(
            "dry before: {dry_before}; heavy rain to puddles {}; drizzle to puddles {}",
            to_puddles.map_or("never".into(), hm),
            drizzle_puddles.map_or("never".into(), hm)
        ),
    );

    // 2. The rain stops in the morning: the roads dry in hours. Stopped at
    //    dusk: still wet at dawn.
    let mut day = heavy.clone();
    hold(&mut day, Some(Sky::Clear));
    let stopped = ec_sim_core::time::fmt_hm(day.tick);
    let to_dry = until(&mut day, "dry", 12 * TICKS_PER_HOUR);
    let mut night = wet_world(2, 17);
    hold(&mut night, Some(Sky::HeavyRain));
    hours(&mut night, 2);
    hold(&mut night, Some(Sky::Clear));
    let at_dusk = night.surface.paving_um;
    hours(&mut night, 9);
    let at_dawn = night.surface.paving_um;
    check(
        &mut r,
        "After rain the roads dry in a few hours of daylight, but stay wet through the night",
        to_dry.is_some_and(|t| (TICKS_PER_HOUR..=10 * TICKS_PER_HOUR).contains(&t))
            && at_dusk == PAVING_STORE_UM
            && at_dawn >= WET_UM,
        format!(
            "dry {} after the rain stopped at {}; stopped at 19:00 with {} µm, {} µm at 04:00 ({})",
            to_dry.map_or("never".into(), hm),
            stopped,
            at_dusk,
            at_dawn,
            paving_label(at_dawn)
        ),
    );

    // 3. Snow keeps them wet.
    {
        let mut s = w.clone();
        hold(&mut s, Some(Sky::Snow));
        hours(&mut s, 2);
        let snowing = s.surface.paving_um;
        hold(&mut s, Some(Sky::Clear));
        hours(&mut s, 1);
        check(
            &mut r,
            "Snow falling or lying keeps the roads wet underneath",
            (WET_UM..PAVING_STORE_UM).contains(&snowing)
                && (s.weather.snow_um == 0 || s.surface.paving_um >= WET_UM),
            format!(
                "after 2 h of snow {snowing} µm (wet, not puddles: snow lies, it does not fill the dips); an hour later {} µm with {} mm of snow lying",
                s.surface.paving_um,
                s.weather.snow_um / 100
            ),
        );
    }

    // 4. Saved and reopened while wet: the same drying follows. The part is
    //    saved only while the village has weather and a road is wet.
    {
        let mut a = heavy.clone();
        hold(&mut a, None);
        let saved = a.save_string();
        let in_save = has_part(&saved, "surface");
        let mut b = World::load_string(&saved).expect("reloads");
        let t = a.tick + TICKS_PER_DAY;
        a.run_until(t);
        b.run_until(t);
        let dry_save = !has_part(&w.save_string(), "surface");
        let mut off = heavy.clone();
        off.submit(Command::SetWeather { on: false }).expect("off");
        let off_ok = off.paving_label().is_none()
            && off.surface == Default::default()
            && !has_part(&off.save_string(), "surface");
        check(
            &mut r,
            "Saved wet and reopened, the day that follows is the same; nothing is saved for dry roads or with the weather off",
            in_save
                && a.state_hash() == b.state_hash()
                && a.surface == b.surface
                && dry_save
                && off_ok,
            format!(
                "after a day {:016x} / {:016x}; dry roads saved nothing: {dry_save}; weather off: {off_ok}",
                a.state_hash(),
                b.state_hash()
            ),
        );
    }

    // 5. A damaged part is refused.
    {
        let mut bad = heavy.clone();
        bad.surface.paving_um = 5 * PAVING_STORE_UM;
        let err = World::load_string(&bad.save_string());
        check(
            &mut r,
            "A save that says the roads hold more than they can is refused",
            err.as_ref()
                .is_err_and(|e| format!("{e:?}").contains("the roads hold 5000 µm")),
            format!("{:?}", err.err()),
        );
    }

    // 6. The brook runs faster as it rises.
    {
        let b = w.water.brooks[0].clone();
        let at = |d: i64| {
            let mut x = b.clone();
            x.depth_mm = d;
            x.channel_speed_mm_s()
        };
        let speeds: Vec<i64> = [50, 150, 300, b.bank_mm].iter().map(|d| at(*d)).collect();
        let rising = speeds.windows(2).all(|p| p[0] < p[1]);
        let mut wet = w.clone();
        hold(&mut wet, Some(Sky::HeavyRain));
        let before = wet.water.brooks[0].channel_speed_mm_s();
        hours(&mut wet, 36);
        let after = wet.water.brooks[0].channel_speed_mm_s();
        check(
            &mut r,
            "The brook runs faster the higher it is, and a day and a half of heavy rain speeds it up",
            rising
                && speeds[0] >= 100
                && speeds[3] <= 2_000
                && after > before,
            format!(
                "at 5, 15, 30 and 60 cm deep: {:?} mm/s; {} mm/s before the rain, {} mm/s after ({} deep)",
                speeds,
                before,
                after,
                crate::water::fmt_m(wet.water.brooks[0].depth_mm)
            ),
        );
    }

    // 7. Two runs agree; every invariant holds.
    {
        let mk = || {
            let mut x = wet_world(1, 0);
            x.run_until(6 * TICKS_PER_DAY);
            x
        };
        let (a, b) = (mk(), mk());
        let wet_halves = {
            let mut x = wet_world(1, 0);
            let mut n = 0;
            for _ in 0..(5 * 48) {
                let t = x.tick + crate::weather::STEP;
                x.run_until(t);
                if x.surface.paving_um > 0 {
                    n += 1;
                }
            }
            n
        };
        check(
            &mut r,
            "Two runs give the same roads; every invariant holds",
            a.state_hash() == b.state_hash()
                && a.surface == b.surface
                && a.check_invariants().is_empty(),
            format!(
                "{:016x} / {:016x}; roads wet or damp {wet_halves} of 240 half hours in 5 days of the climate's own weather",
                a.state_hash(),
                b.state_hash()
            ),
        );
    }

    // A rainy day, hour by hour, for the record.
    {
        let mut x = wet_world(3, 6);
        hold(&mut x, Some(Sky::Overcast));
        for h in 0..18 {
            match h {
                2 => hold(&mut x, Some(Sky::Rain)),
                5 => hold(&mut x, Some(Sky::HeavyRain)),
                7 => hold(&mut x, Some(Sky::Drizzle)),
                9 => hold(&mut x, Some(Sky::Cloudy)),
                _ => {}
            }
            let b = &x.water.brooks[0];
            r.timeline.push(format!(
                "{} {:<10} roads {:<7} ({:>4} µm), brook {} deep at {}.{} m/s",
                ec_sim_core::time::fmt_hm(x.tick),
                x.weather.now.sky.label(),
                x.paving_label().unwrap_or("-"),
                x.surface.paving_um,
                crate::water::fmt_m(b.depth_mm),
                b.channel_speed_mm_s() / 1000,
                (b.channel_speed_mm_s() % 1000) / 100
            ));
            hours(&mut x, 1);
        }
    }
    r
}

pub fn markdown(r: &WetReport, build: &str, wall: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 60: wet roads, puddles and flowing water (G4)\n\nBuild {build}, {wall}. {pass}/{} checks pass.\n\n",
        r.checks.len()
    );
    for c in &r.checks {
        s.push_str(&format!(
            "- [{}] {}: {}\n",
            if c.pass { "x" } else { " " },
            c.name,
            c.detail
        ));
    }
    s.push_str("\n## A rainy day, hour by hour\n\n```\n");
    s.push_str(&r.timeline.join("\n"));
    s.push_str("\n```\n");
    s
}
