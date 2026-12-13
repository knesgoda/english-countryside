//! The sky, daylight and falling rain or snow in the placeholder view
//! (SYS-13 presentation). Everything here only reads the simulation: the
//! light follows sunrise and sunset for the day, the sky colour and mist
//! follow the village's weather, and the rain or snow drawn round the
//! camera is decoration (not every raindrop is simulated). A cosmetic
//! preview sky (O) changes the look only and says so on screen.

use bevy::prelude::*;
use ec_sim::weather::{self, Sky};
use ec_sim::World as SimWorld;
use ec_sim_core::time::{day_of, time_of_day};

/// How the scene should look this frame.
pub struct Look {
    pub clear: Color,
    pub sun_lux: f32,
    pub ambient: f32,
    pub ground: Color,
    /// Mist or rain closing in: (fog starts, fog is complete) as multiples
    /// of the camera distance, or None.
    pub fog: Option<(f32, f32)>,
    pub sky: Sky,
}

fn mix(a: (f32, f32, f32), b: (f32, f32, f32), t: f32) -> (f32, f32, f32) {
    let t = t.clamp(0.0, 1.0);
    (
        a.0 + (b.0 - a.0) * t,
        a.1 + (b.1 - a.1) * t,
        a.2 + (b.2 - a.2) * t,
    )
}

fn rgb(c: (f32, f32, f32)) -> Color {
    Color::srgb(c.0, c.1, c.2)
}

/// Daylight from 0 (night) to 1 (day), with half an hour of twilight
/// either side of sunrise and sunset; and how close to sunrise or sunset
/// it is (1 at the moment itself), for the warm light.
pub fn daylight(w: &SimWorld) -> (f32, f32) {
    // QA: EC_DAYLIGHT=1 lights a screenshot as by day whatever the hour
    // (the look only).
    static DAY: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if *DAY.get_or_init(|| std::env::var("EC_DAYLIGHT").is_ok()) {
        return (1.0, 0.0);
    }
    let (rise, set) = weather::sun_times(day_of(w.tick));
    let m = time_of_day(w.tick) as f32 / 60.0;
    let (rise, set) = (rise as f32 / 60.0, set as f32 / 60.0);
    let ramp = |edge: f32| ((m - (edge - 30.0)) / 60.0).clamp(0.0, 1.0);
    let light = ramp(rise) * (1.0 - ramp(set));
    let near = |edge: f32| (1.0 - (m - edge).abs() / 45.0).clamp(0.0, 1.0);
    (light, near(rise).max(near(set)))
}

/// The sky shown: the preview if one is chosen, else the village's.
pub fn shown_sky(w: &SimWorld, preview: Option<Sky>) -> Sky {
    preview
        .or_else(|| w.weather_now().map(|n| n.sky))
        .unwrap_or(Sky::Cloudy)
}

pub fn look(w: &SimWorld, preview: Option<Sky>) -> Look {
    let sky = shown_sky(w, preview);
    let (light, golden) = daylight(w);
    let day = match sky {
        Sky::Clear => (0.55, 0.72, 0.88),
        Sky::Cloudy => (0.62, 0.72, 0.80),
        Sky::Overcast => (0.66, 0.68, 0.71),
        Sky::Mist => (0.78, 0.79, 0.80),
        Sky::Drizzle => (0.58, 0.61, 0.64),
        Sky::Rain => (0.48, 0.51, 0.55),
        Sky::HeavyRain => (0.38, 0.41, 0.45),
        Sky::Snow => (0.80, 0.82, 0.86),
    };
    let bright = match sky {
        Sky::Clear => 1.0,
        Sky::Cloudy => 0.8,
        Sky::Overcast | Sky::Mist | Sky::Snow => 0.5,
        Sky::Drizzle => 0.45,
        Sky::Rain => 0.35,
        Sky::HeavyRain => 0.25,
    };
    let warm = mix(day, (0.86, 0.60, 0.42), golden * 0.6 * bright);
    let night = (0.04, 0.05, 0.09);
    let clear = mix(night, warm, light);
    // The ground: wet grass darker, snow white, frost pale.
    let grass = (0.42, 0.55, 0.33);
    let (soil, snow_mm, frost) = if preview.is_some() {
        (
            weather::FIELD_CAPACITY_UM,
            if sky == Sky::Snow { 40 } else { 0 },
            false,
        )
    } else {
        (
            w.weather.soil_um,
            w.weather.snow_um / 100,
            w.weather_now().is_some_and(|n| n.temp_dc <= 0),
        )
    };
    let mut g = grass;
    if w.weather.on || preview.is_some() {
        if soil >= 29_000 {
            g = mix(g, (0.30, 0.42, 0.25), 0.6);
        }
        if frost {
            g = mix(g, (0.78, 0.82, 0.84), 0.35);
        }
        g = mix(g, (0.93, 0.94, 0.96), snow_mm as f32 / 20.0);
    }
    let fog = match sky {
        Sky::Mist => Some((0.4, 2.2)),
        Sky::HeavyRain => Some((0.9, 4.0)),
        Sky::Snow => Some((1.0, 5.0)),
        Sky::Rain => Some((1.5, 7.0)),
        _ => None,
    };
    Look {
        clear: rgb(clear),
        sun_lux: 9000.0 * bright * light,
        ambient: 600.0 * (0.3 + 0.7 * light * (0.6 + 0.4 * bright)),
        ground: rgb(g),
        fog,
        sky,
    }
}

/// A repeatable pseudo-random number in 0..1 for particle `i`, salt `k`.
fn h(i: u32, k: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    (x & 0xFFFF) as f32 / 65_535.0
}

/// Rain or snow falling round the camera's focus (decoration only).
pub fn draw_fall(gizmos: &mut Gizmos, focus: Vec3, dist: f32, secs: f32, sky: Sky) {
    let (n, speed, len, color) = match sky {
        Sky::Drizzle => (300, 6.0, 0.5, Color::srgba(0.80, 0.84, 0.90, 0.45)),
        Sky::Rain => (800, 11.0, 1.4, Color::srgba(0.78, 0.83, 0.92, 0.55)),
        Sky::HeavyRain => (1_600, 14.0, 2.2, Color::srgba(0.75, 0.80, 0.90, 0.6)),
        Sky::Snow => (1_000, 1.2, 0.35, Color::srgba(0.97, 0.97, 1.0, 0.9)),
        _ => return,
    };
    let span = (dist * 1.3).clamp(40.0, 900.0);
    let height = (dist * 0.7).clamp(25.0, 500.0);
    let speed = speed * (height / 40.0).max(1.0).sqrt();
    let len = len * (dist / 120.0).max(1.0);
    for i in 0..n {
        let x = focus.x + (h(i, 1) - 0.5) * span;
        let z = focus.z + (h(i, 2) - 0.5) * span;
        let y = height - ((secs * speed + h(i, 3) * height) % height);
        let drift = if sky == Sky::Snow {
            (secs * 0.8 + h(i, 4) * 6.0).sin() * 0.6
        } else {
            0.0
        };
        let top = Vec3::new(x + drift, y, z);
        gizmos.line(top, top - Vec3::Y * len, color);
    }
}

/// A line for the clock: "overcast 7.4°C, ground wet" (or the preview).
pub fn clock_line(w: &SimWorld, preview: Option<Sky>) -> String {
    if let Some(p) = preview {
        return format!(
            "   PREVIEW {} (look only; O for the next, the village has {})",
            p.label(),
            w.weather_now()
                .map(|n| n.sky.label())
                .unwrap_or("no weather")
        );
    }
    match w.weather_now() {
        Some(n) => format!(
            "   {}{} {}",
            n.sky.label(),
            if w.weather.hold.is_some() {
                " (held)"
            } else {
                ""
            },
            weather::fmt_temp(n.temp_dc)
        ),
        None => String::new(),
    }
}

/// The next cosmetic preview after `p` (None at the end).
pub fn next_preview(p: Option<Sky>) -> Option<Sky> {
    match p {
        None => Some(Sky::ALL[0]),
        Some(s) => Sky::ALL.get(s.code() + 1).copied(),
    }
}
