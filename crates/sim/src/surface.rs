//! Wet roads and puddles (Section 60; SYS-13 presentation for G4's rain).
//!
//! Rain on a road does not soak in. Most runs off to the gullies at once;
//! what stays fills the small dips in the surface (its "depression
//! storage") and stands there until it dries. The Wallingford procedure
//! gives a paved surface's depression storage as 0.071 mm / sqrt(slope):
//! about 1 mm on a village street falling 1 in 200, which is
//! [`PAVING_STORE_UM`]. When the dips are full the road has puddles.
//!
//! It dries by evaporation: in daylight, while it is not raining, twice
//! what the top of the ground loses (dark, warm paving dries faster than
//! soil, a design call); at night only the wind dries it, slowly
//! ([`night_dry_um`]), so a road wet at dusk is usually still wet at dawn.
//! Snow falling or lying keeps it wet.
//!
//! The state is worked out half hour by half hour alongside the weather
//! (under the weather that held through each half hour, just before the
//! weather is), saved in a `surface` part while the village has weather and
//! the roads are not dry, and
//! changes nothing anyone does: it is what the view shows (wet roads,
//! puddles) and what the panel says.

use crate::weather::{dark_at, Sky, STEP};
use crate::world::World;
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, Tick};

/// What the dips in a village street hold before water runs off, µm
/// (0.071 mm / sqrt(0.005)).
pub const PAVING_STORE_UM: i64 = 1_000;
/// Damp from here up; wet from [`WET_UM`].
pub const DAMP_UM: i64 = 50;
pub const WET_UM: i64 = 300;

/// A night's drying in a half hour, µm: a little for the wind (a design
/// call).
pub fn night_dry_um(wind_kph: u32) -> i64 {
    wind_kph as i64 / 2 + 1
}

/// The roads in words.
pub fn paving_label(um: i64) -> &'static str {
    match um {
        u if u >= PAVING_STORE_UM => "puddles",
        u if u >= WET_UM => "wet",
        u if u >= DAMP_UM => "damp",
        _ => "dry",
    }
}

/// Water standing on the paving.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Surface {
    /// Water held in the dips of the roads, µm.
    pub paving_um: i64,
}
persist_struct!(Surface { paving_um });

pub(crate) fn wanted(w: &World) -> bool {
    w.weather.on && w.surface != Surface::default()
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.surface);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Surface, DecodeError> {
    let s: Surface = Dec::new(s).get()?;
    if !(0..=PAVING_STORE_UM).contains(&s.paving_um) {
        return Err(DecodeError(format!(
            "the roads hold {} µm of water: at most {PAVING_STORE_UM}",
            s.paving_um
        )));
    }
    Ok(s)
}

impl World {
    /// The weather worked out to `t`, the roads with it: the roads first,
    /// under the weather that held since the weather was last worked out.
    pub(crate) fn weather_to(&mut self, t: Tick) {
        if self.weather.on && t > self.weather.last {
            self.surface_pass(t);
        }
        self.weather.advance(self.seed, t);
    }

    fn surface_pass(&mut self, t: Tick) {
        let from = self.weather.last;
        let span = t.saturating_sub(from) as i64;
        if span == 0 {
            return;
        }
        let part = |x: i64| x * span / STEP as i64;
        let now = self.weather.now.clone();
        let mut um = self.surface.paving_um;
        if now.sky.wet() || self.weather.snow_um > 0 {
            // Rain fills the dips; the rest runs off to the gullies. Snow
            // lies instead of filling them (the weather keeps it as snow),
            // but falling or lying it keeps the road wet underneath.
            if now.sky != Sky::Snow {
                um += part(now.fall_um);
            }
            if now.sky == Sky::Snow || self.weather.snow_um > 0 {
                um = um.max(WET_UM);
            }
        } else if !dark_at(from) {
            let f = match now.sky {
                Sky::Clear => 5,
                Sky::Cloudy => 4,
                Sky::Overcast => 3,
                _ => 0,
            };
            // Twice what the ground loses (see `weather`).
            let et = now.temp_dc.max(0) * f / 8 + now.wind_kph as i64;
            um -= part(2 * et);
        } else {
            um -= part(night_dry_um(now.wind_kph));
        }
        self.surface.paving_um = um.clamp(0, PAVING_STORE_UM);
    }

    /// The roads now, in words ("dry", "damp", "wet", "puddles"), if the
    /// village has weather.
    pub fn paving_label(&self) -> Option<&'static str> {
        self.weather
            .on
            .then(|| paving_label(self.surface.paving_um))
    }

    /// How wet the roads look, 0 (dry) to 1000 (the dips full).
    pub fn paving_wet_pm(&self) -> i64 {
        if !self.weather.on {
            return 0;
        }
        self.surface.paving_um * 1000 / PAVING_STORE_UM
    }

    pub(crate) fn surface_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        if !(0..=PAVING_STORE_UM).contains(&self.surface.paving_um) {
            v.push(format!(
                "surface: the roads hold {} µm",
                self.surface.paving_um
            ));
        }
        v
    }
}
