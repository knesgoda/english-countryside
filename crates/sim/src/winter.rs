//! Ice and snow on the roads (SYS-13 part 5; T-09 part 7): "weather-
//! dependent trips ... snow effects".
//!
//! **The surface.** With winter roads on (`SetWinterRoads`), the village's
//! roads and pavements have a surface, worked out with the weather every
//! half hour: dry; wet (for three hours after rain, or snow melting); icy
//! (at or below 0 °C while wet, or in freezing fog and on damp overcast
//! nights: hoar frost; it stays until the air is above freezing); snow
//! (lying a millimetre or more, or falling); and deep snow (15 cm or more
//! lying: deeper than a family car's ground clearance). A road is colder
//! than the air after dark: on a clear night surfaces fall "a few degrees"
//! below the air (the Met Office, *Forecasting frost*), three degrees here,
//! a degree and a half under fair-weather cloud, half that in a wind of
//! 20 km/h or more, none under overcast skies; with the dew of a clear
//! night (80% humidity or more) a road at or below freezing frosts over.
//!
//! **Gritting.** Pavements are never treated (councils treat roads, and
//! pavements only in town centres). The parish keeps a gritting route
//! (`GritRoad`): a contractor's gritter salts those roads in a
//! precautionary run at six in the evening whenever the road temperature
//! forecast for the next sixteen hours falls to +0.5 °C or below
//! (Buckinghamshire Council's trigger for its priority routes), and every
//! three hours while snow
//! falls, salting and ploughing. Salt keeps a road it is on from icing for
//! a day; in snow the road is slush while it falls and wet after it.
//! The forecast is the weather the village will have (councils buy road
//! forecasts and they are good; this one is right unless the sky is held
//! or let go in the night). A run is priced by the
//! length of the route: £18.21 a kilometre a run in 2024 money (Suffolk
//! County Council, Freedom of Information response 26753: £3,320,167.20
//! spent in 2024-25 on 90 runs of its 1,259 miles of priority network,
//! everything included), brought to 2026 money by the consumer prices
//! index. It is paid like upkeep: by the parish in Management (no money,
//! no run), by the Creative subsidy in Creative, by nobody while public
//! works are off.
//!
//! **What it does to people** (`Pace`, set when a trip starts and kept to
//! its end):
//!
//! - **Walking:** 7% slower on snow (Bärwolff, Reinartz and Gerike 2021
//!   and Liang et al. 2020: about 0.1 m/s less), 20% slower on ice
//!   (Shintani et al. 2003: 1.43 m/s on a dry pavement, 1.14 m/s on an
//!   icy one).
//! - **Driving:** speeds over the route as the US Federal Highway
//!   Administration measured them (*Empirical Studies on Traffic Flow in
//!   Inclement Weather*, 2006, table 2.4, from FHWA 1977): no change on a
//!   wet road; 30% slower on slush; 42% slower on snow (snowing and
//!   packed). The study has no figure for ice: the Highway Code (rule
//!   231) asks for a slow speed in as high a gear as possible, and drivers
//!   here go as slowly on ice as on packed snow (a design call). Each
//!   stretch of the route counts at its own speed: a gritted road is
//!   quicker than the icy lane off it.
//! - **Braking:** the hardest a driver can brake falls with the grip:
//!   half on a wet road (the Highway Code, rule 227: stopping distances
//!   at least double), a little under half on snow or slush (packed snow
//!   0.25 to 0.5 against 0.55 to 1.0 dry, VTI and Statens vegvesen), a
//!   tenth on ice (rule 230: stopping distances can be ten times greater;
//!   polished wet ice is under 0.1). Firm braking is never harder than
//!   the hardest.
//! - **Deep snow** closes the untreated roads to cars, vans and carts
//!   (not to people on foot), as flood water does: those already on their
//!   way go another way or turn back; a gritted (ploughed) road stays open.
//!
//! The regional road into the map is the county's: its own gritters treat
//! it as part of their priority network (A and B roads and bus routes
//! first), so it neither ices nor closes, and the parish pays nothing for
//! it.
//!
//! Limits (G2): the county bus and the emergency services drive at their
//! usual speed; the police do not yet judge "too fast for the conditions";
//! nobody slips and falls; schools stay open; salt is never washed off by
//! rain; the route is ploughed by its gritter, the rest never.

use crate::geo::{Mode, WATER_WHEELS};
use crate::model::*;
use crate::weather::{Sky, STEP};
use crate::world::World;
use ec_sim_core::codec::Persist;
use ec_sim_core::ids::*;
use ec_sim_core::time::{day_of, fmt_hm, time_of_day, TICKS_PER_HOUR};
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Route, Tick};

const HOUR: Tick = TICKS_PER_HOUR;

/// A road wet by rain or melt stays wet this long after.
pub const WET_FOR: Tick = 3 * HOUR;
/// Snow lying (as water) from which a road is snowy: a millimetre.
pub const SNOW_LYING_UM: i64 = 100;
/// Snow lying (as water) from which untreated roads are closed to wheels:
/// 15 cm.
pub const DEEP_UM: i64 = 15_000;
/// Damp air in which a road below freezing frosts over (dew on a clear
/// night, hoar frost; freezing fog).
pub const FROST_HUMIDITY: u32 = 80;
/// How much colder than the air a road gets after dark under a clear sky,
/// and under fair-weather cloud, tenths of a degree (the Met Office: on a
/// clear night surfaces can fall "a few degrees" below the air; cloud
/// keeps them close to it; wind stirs the air and halves it here).
pub const CLEAR_NIGHT_DC: i64 = 30;
pub const CLOUDY_NIGHT_DC: i64 = 15;
pub const WINDY_KPH: u32 = 20;
/// Precautionary run when the forecast falls to this, tenths of a degree.
pub const FORECAST_DC: i64 = 5;
/// The precautionary run's hour, and how far ahead its forecast looks.
pub const RUN_AT: Tick = 18 * HOUR;
pub const FORECAST_SPAN: Tick = 16 * HOUR;
/// Salt down keeps a road from icing this long.
pub const SALT_LASTS: Tick = 24 * HOUR;
/// While snow falls the gritter goes round again this often.
pub const SNOW_RUN_EVERY: Tick = 3 * HOUR;
/// A run's price, pence a kilometre of route, in 2024 money.
pub const RUN_P_PER_KM: i64 = 1_821;
pub const RUN_PRICE_YEAR: u32 = 2024;

/// A road or pavement's surface.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Surface {
    #[default]
    Dry,
    Wet,
    Ice,
    Slush,
    Snow,
    Deep,
}
persist_unit_enum!(Surface {
    Dry = 0,
    Wet = 1,
    Ice = 2,
    Slush = 3,
    Snow = 4,
    Deep = 5
});

impl Surface {
    pub const ALL: [Surface; 6] = [
        Surface::Dry,
        Surface::Wet,
        Surface::Ice,
        Surface::Slush,
        Surface::Snow,
        Surface::Deep,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Surface::Dry => "dry",
            Surface::Wet => "wet",
            Surface::Ice => "icy",
            Surface::Slush => "slushy",
            Surface::Snow => "snowy",
            Surface::Deep => "deep in snow",
        }
    }

    pub fn code(self) -> usize {
        self as usize
    }

    /// Driving speed on it, thousandths of the usual.
    pub fn drive_pace(self) -> i64 {
        match self {
            Surface::Dry | Surface::Wet => 1000,
            Surface::Slush => 700,
            Surface::Ice | Surface::Snow | Surface::Deep => 580,
        }
    }

    /// Walking speed on it, thousandths of the usual.
    pub fn walk_pace(self) -> i64 {
        match self {
            Surface::Ice => 800,
            Surface::Snow | Surface::Deep | Surface::Slush => 930,
            Surface::Dry | Surface::Wet => 1000,
        }
    }

    /// Grip for braking, thousandths of a dry road's.
    pub fn grip(self) -> i64 {
        match self {
            Surface::Dry => 1000,
            Surface::Wet => 500,
            Surface::Slush | Surface::Snow | Surface::Deep => 480,
            Surface::Ice => 100,
        }
    }

    /// What salt down (and the gritter's plough) makes of it, with snow
    /// falling or not.
    pub fn treated(self, snowing: bool) -> Surface {
        match self {
            Surface::Snow | Surface::Deep if snowing => Surface::Slush,
            Surface::Snow | Surface::Deep | Surface::Ice | Surface::Wet | Surface::Slush => {
                Surface::Wet
            }
            Surface::Dry => Surface::Dry,
        }
    }
}

/// Someone's trip under way at less than the usual speed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pace {
    pub who: ResidentId,
    /// The trip's start (a later trip has another).
    pub depart: Tick,
    /// Thousandths of the usual speed.
    pub permille: u32,
}
persist_struct!(Pace {
    who,
    depart,
    permille
});

/// A gritter's run (or one that did not go out).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GritRun {
    pub at: Tick,
    /// For snow (else a precautionary run for frost).
    pub snow: bool,
    /// The forecast low it went out for, tenths of a degree.
    pub forecast_dc: i64,
    pub metres: i64,
    pub price_p: i64,
    pub paid_p: i64,
    /// Who paid, or why it did not go out.
    pub by: String,
    pub went: bool,
}
persist_struct!(GritRun {
    at,
    snow,
    forecast_dc,
    metres,
    price_p,
    paid_p,
    by,
    went
});

/// A road closed to wheels by deep snow.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SnowClosure {
    pub edge: EdgeId,
    pub from: Tick,
    pub to: Option<Tick>,
    /// Deepest snow lying while it was closed, µm of water.
    pub deepest_um: i64,
}
persist_struct!(SnowClosure {
    edge,
    from,
    to,
    deepest_um
});

/// One day on the roads.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RoadDay {
    pub day: u64,
    /// Half hours of each untreated surface (by [`Surface::code`]).
    pub halves: Vec<u32>,
    /// Half hours the gritting route had salt down.
    pub salted_halves: u32,
    pub walks_slowed: u32,
    pub drives_slowed: u32,
    /// Seconds the weather added to walks and drives that day.
    pub walk_extra: u64,
    pub drive_extra: u64,
}
persist_struct!(RoadDay {
    day,
    halves,
    salted_halves,
    walks_slowed,
    drives_slowed,
    walk_extra,
    drive_extra
});

/// Winter roads (`winter` save chunk, written once they have been turned
/// on).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Winter {
    pub on: bool,
    /// Creative override: the untreated surface is kept until let go.
    pub hold: Option<Surface>,
    /// The untreated surface (pavements, and roads with no salt down).
    pub surface: Surface,
    /// Wet from rain or melt until.
    pub wet_until: Tick,
    /// Snow lying at the last step (to see it melt).
    pub last_snow_um: i64,
    /// The parish's gritting route, sorted.
    pub gritted: Vec<RoadId>,
    /// Salt down on the route until.
    pub salted_until: Tick,
    /// The last run that went out.
    pub last_run: Option<Tick>,
    pub runs: Vec<GritRun>,
    /// Trips under way at less than the usual speed, sorted by who.
    pub paces: Vec<Pace>,
    /// Edges closed to wheels by deep snow now, sorted.
    pub closed: Vec<EdgeId>,
    pub closures: Vec<SnowClosure>,
    pub days: Vec<RoadDay>,
    /// Salt down on each other council's roads until (`Council(n)` at
    /// `n - 1`; Section 37: every council grits its own roads, the first
    /// council's are `salted_until`). Saved after the rest, when any.
    pub councils_salted: Vec<Tick>,
}

impl Persist for Winter {
    fn save(&self, e: &mut Enc) {
        e.tag("Winter");
        self.on.save(e);
        self.hold.save(e);
        self.surface.save(e);
        self.wet_until.save(e);
        self.last_snow_um.save(e);
        self.gritted.save(e);
        self.salted_until.save(e);
        self.last_run.save(e);
        self.runs.save(e);
        self.paces.save(e);
        self.closed.save(e);
        self.closures.save(e);
        self.days.save(e);
        e.nl();
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        d.expect("Winter")?;
        Ok(Winter {
            on: Persist::load(d)?,
            hold: Persist::load(d)?,
            surface: Persist::load(d)?,
            wet_until: Persist::load(d)?,
            last_snow_um: Persist::load(d)?,
            gritted: Persist::load(d)?,
            salted_until: Persist::load(d)?,
            last_run: Persist::load(d)?,
            runs: Persist::load(d)?,
            paces: Persist::load(d)?,
            closed: Persist::load(d)?,
            closures: Persist::load(d)?,
            days: Persist::load(d)?,
            councils_salted: vec![],
        })
    }
}

impl Winter {
    fn pace_of(&self, who: ResidentId, depart: Tick) -> Option<u32> {
        let i = self.paces.binary_search_by_key(&who, |p| p.who).ok()?;
        let p = &self.paces[i];
        (p.depart == depart).then_some(p.permille)
    }

    fn set_pace(&mut self, who: ResidentId, depart: Tick, permille: u32) {
        match self.paces.binary_search_by_key(&who, |p| p.who) {
            Ok(i) if permille >= 1000 => {
                self.paces.remove(i);
            }
            Ok(i) => {
                self.paces[i] = Pace {
                    who,
                    depart,
                    permille,
                }
            }
            Err(_) if permille >= 1000 => {}
            Err(i) => self.paces.insert(
                i,
                Pace {
                    who,
                    depart,
                    permille,
                },
            ),
        }
    }

    fn day_mut(&mut self, day: u64) -> &mut RoadDay {
        if self.days.last().is_none_or(|d| d.day < day) {
            self.days.push(RoadDay {
                day,
                halves: vec![0; Surface::ALL.len()],
                ..RoadDay::default()
            });
        }
        let i = self
            .days
            .iter()
            .rposition(|d| d.day == day)
            .unwrap_or(self.days.len() - 1);
        &mut self.days[i]
    }
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.winter);
    e.nl();
    if !w.winter.councils_salted.is_empty() {
        e.put(&w.winter.councils_salted);
        e.nl();
    }
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Winter, DecodeError> {
    let mut d = Dec::new(s);
    let mut w: Winter = d.get()?;
    if !d.at_end() {
        w.councils_salted = d.get()?;
    }
    Ok(w)
}

pub(crate) fn wanted(w: &World) -> bool {
    w.winter != Winter::default()
}

/// The road's temperature with the air at `air_dc` under `sky` at `t`:
/// colder than the air after dark under a clear or fair sky.
pub fn road_temp_dc(t: Tick, sky: Sky, air_dc: i64, wind_kph: u32) -> i64 {
    if !crate::weather::dark_at(t) {
        return air_dc;
    }
    let cool = match sky {
        Sky::Clear => CLEAR_NIGHT_DC,
        Sky::Cloudy => CLOUDY_NIGHT_DC,
        _ => 0,
    };
    let cool = if wind_kph >= WINDY_KPH {
        cool / 2
    } else {
        cool
    };
    air_dc - cool
}

/// A run's price for a route of `metres`, in 2026 money.
pub fn run_price_p(metres: i64) -> i64 {
    let p = (metres * RUN_P_PER_KM + 500) / 1000;
    crate::eras::buys_in_base(p, RUN_PRICE_YEAR)
}

/// How long `len` takes at `speed` (mm a tick), at least a tick.
fn ticks_for(len: i64, speed: i64) -> Tick {
    ((len + speed - 1) / speed.max(1)).max(0) as Tick
}

fn fmt_dc(dc: i64) -> String {
    crate::weather::fmt_temp(dc)
}

impl World {
    // ------------------------------------------------------------ commands

    pub(crate) fn cmd_set_winter_roads(&mut self, on: bool) -> Result<String, String> {
        if self.winter.on == on {
            return Ok(format!(
                "Winter roads are already {}",
                if on { "on" } else { "off" }
            ));
        }
        self.winter.on = on;
        if on {
            self.winter.last_snow_um = self.weather.snow_um;
            self.winter_update(self.tick, false);
            Ok(format!(
                "Winter roads are on: ice and snow slow people down and deep snow closes roads; the roads are {} now",
                self.winter.surface.label()
            ))
        } else {
            self.winter.hold = None;
            self.winter.surface = Surface::Dry;
            self.winter_closures();
            // Trips already slowed keep their pace to the end.
            Ok("Winter roads are off: the weather no longer touches the roads".into())
        }
    }

    pub(crate) fn cmd_grit_road(&mut self, road: RoadId, on: bool) -> Result<String, String> {
        if !self.winter.on {
            return Err("winter roads are off".into());
        }
        let r = self
            .roads
            .get(road.index())
            .filter(|r| !r.removed)
            .ok_or_else(|| format!("there is no road {road}"))?;
        if !wheeled(r.kind) {
            return Err(format!(
                "{} is a path: the gritter treats roads (pavements and paths are not gritted)",
                r.name
            ));
        }
        let name = r.name.clone();
        let council = self.council_of_road(road);
        let at = self.winter.gritted.binary_search(&road);
        match (at, on) {
            (Ok(_), true) => return Err(format!("{name} is on the gritting route already")),
            (Err(_), false) => return Err(format!("{name} is not on the gritting route")),
            (Err(i), true) => self.winter.gritted.insert(i, road),
            (Ok(i), false) => {
                self.winter.gritted.remove(i);
            }
        }
        self.winter_update(self.tick, false);
        let metres = self.grit_metres() / 1000;
        let n = self.winter.gritted.len();
        // Each council grits its own roads, from the same contractor
        // (Section 37); the first council's route keeps its old name.
        let route = if council == Account::Parish {
            "the parish gritting route".to_string()
        } else {
            format!("{}'s gritting route", self.council_label(council))
        };
        let head = if on {
            format!("{name} is on {route}")
        } else {
            format!("{name} is off {route}")
        };
        Ok(format!(
            "{head} ({n} road{}, {metres} m: {})",
            if n == 1 { "" } else { "s" },
            self.run_price_note()
        ))
    }

    pub(crate) fn cmd_hold_roads(&mut self, surface: Option<Surface>) -> Result<String, String> {
        if !self.winter.on {
            return Err("winter roads are off".into());
        }
        self.winter.hold = surface;
        self.winter_update(self.tick, false);
        Ok(match surface {
            Some(s) => format!("The roads are held: {}", s.label()),
            None => format!(
                "The roads follow the weather again: {}",
                self.winter.surface.label()
            ),
        })
    }

    /// "a run costs £x, paid by ..." for messages and panels.
    pub fn run_price_note(&self) -> String {
        use crate::works::WorksMode;
        let p = run_price_p(self.grit_metres() / 1000);
        match self.works.mode {
            WorksMode::Off => format!(
                "a run would cost {}; nothing while public works are off",
                self.pounds_of_day(p)
            ),
            WorksMode::Creative => format!(
                "a run costs {}, paid by the Creative subsidy",
                self.pounds_of_day(p)
            ),
            WorksMode::Management => {
                format!("a run costs {} from the parish", self.pounds_of_day(p))
            }
        }
    }

    // ------------------------------------------------------------ surface

    /// Length of the gritting route, mm.
    pub fn grit_metres(&self) -> i64 {
        if self.winter.gritted.is_empty() {
            return 0;
        }
        self.graph
            .edges
            .iter()
            .filter(|e| !e.removed && e.road.is_some_and(|r| self.on_grit_route(r)))
            .map(|e| e.length_mm)
            .sum()
    }

    pub fn on_grit_route(&self, road: RoadId) -> bool {
        self.winter.gritted.binary_search(&road).is_ok()
    }

    /// Salt is down on this road now: it is on its council's gritting
    /// route and that council's last run is still working.
    pub fn road_salted(&self, road: RoadId) -> bool {
        self.on_grit_route(road) && self.tick < self.salted_until_of(self.council_of_road(road))
    }

    /// Until when salt is down on `council`'s roads (0: never salted).
    pub fn salted_until_of(&self, council: Account) -> Tick {
        match council {
            Account::Council(n) => self
                .winter
                .councils_salted
                .get(n as usize - 1)
                .copied()
                .unwrap_or(0),
            _ => self.winter.salted_until,
        }
    }

    /// How a gritting-route edge is drawn: `None` off the route, else
    /// whether its own council's salt is down now (the overlay; Section 37
    /// review: one council's salt is not another's).
    pub fn edge_salted(&self, e: EdgeId) -> Option<bool> {
        let road = self.graph.edge(e).road?;
        self.on_grit_route(road).then(|| self.road_salted(road))
    }

    /// The councils with roads on the gritting route, first council first.
    fn route_councils(&self) -> Vec<Account> {
        let mut v: Vec<Account> = self
            .winter
            .gritted
            .iter()
            .map(|r| self.council_of_road(*r))
            .collect();
        v.sort();
        v.dedup();
        v
    }

    /// Length of one council's part of the gritting route, mm.
    fn grit_metres_of(&self, council: Account) -> i64 {
        self.graph
            .edges
            .iter()
            .filter(|e| {
                !e.removed
                    && e.road.is_some_and(|r| {
                        self.on_grit_route(r) && self.council_of_road(r) == council
                    })
            })
            .map(|e| e.length_mm)
            .sum()
    }

    /// Salt is down on the gritting route now.
    pub fn salted_now(&self) -> bool {
        self.tick < self.winter.salted_until
    }

    fn snowing(&self) -> bool {
        self.weather.on && self.weather.now.sky == Sky::Snow
    }

    /// The surface of edge `e` now.
    pub fn edge_surface(&self, e: EdgeId) -> Surface {
        let s = self.winter.surface;
        if !self.winter.on || s == Surface::Dry {
            return s;
        }
        let edge = self.graph.edge(e);
        let salted = edge.road.is_some_and(|r| self.road_salted(r));
        if salted || county_road(edge) {
            s.treated(self.snowing())
        } else {
            s
        }
    }

    /// The untreated surface the weather makes now.
    fn surface_from_weather(&self, t: Tick) -> Surface {
        if let Some(s) = self.winter.hold {
            return s;
        }
        if !self.weather.on {
            return Surface::Dry;
        }
        let w = &self.weather;
        let n = &w.now;
        if w.snow_um >= DEEP_UM {
            Surface::Deep
        } else if w.snow_um >= SNOW_LYING_UM || n.sky == Sky::Snow {
            Surface::Snow
        } else if road_temp_dc(t, n.sky, n.temp_dc, n.wind_kph) <= 0
            && (t < self.winter.wet_until
                || self.winter.surface == Surface::Ice
                || n.humidity >= FROST_HUMIDITY)
        {
            Surface::Ice
        } else if t < self.winter.wet_until || w.snow_um > 0 {
            Surface::Wet
        } else {
            Surface::Dry
        }
    }

    /// The forecast road surface low from `t` over the next
    /// `FORECAST_SPAN`: the weather the village will have (worked out
    /// ahead on a copy; the road forecasts councils buy are good, and this
    /// one is right unless the sky is held or let go in the night).
    pub fn frost_forecast(&self, t: Tick) -> i64 {
        if !self.weather.on {
            return i64::MAX;
        }
        let mut w = self.weather.clone();
        w.days.clear();
        let n = &w.now;
        let mut low = road_temp_dc(t, n.sky, n.temp_dc, n.wind_kph);
        let mut s = t;
        while s < t + FORECAST_SPAN {
            s += STEP;
            w.advance(self.seed, s);
            let n = &w.now;
            low = low.min(road_temp_dc(s, n.sky, n.temp_dc, n.wind_kph));
        }
        low
    }

    /// The road's temperature now, tenths of a degree.
    pub fn road_temp_now(&self) -> i64 {
        let n = &self.weather.now;
        road_temp_dc(self.tick, n.sky, n.temp_dc, n.wind_kph)
    }

    // ------------------------------------------------------------ the step

    /// Each half-hourly weather step (after the weather).
    pub(crate) fn winter_step(&mut self, t: Tick) {
        if !self.winter.on {
            return;
        }
        self.winter_update(t, true);
    }

    /// Work the roads out at `t`: wetness, the untreated surface, the
    /// gritter (on a step), closures, the day's record (on a step).
    pub(crate) fn winter_update(&mut self, t: Tick, step: bool) {
        if step && self.weather.on {
            let w = &self.weather;
            let rain = w.now.sky.wet() && w.now.sky != Sky::Snow;
            let melt = w.snow_um < self.winter.last_snow_um;
            if rain || melt {
                self.winter.wet_until = self.winter.wet_until.max(t + WET_FOR);
            }
            self.winter.last_snow_um = w.snow_um;
        }
        let before = self.winter.surface;
        self.winter.surface = self.surface_from_weather(t);
        if step {
            self.gritter(t);
        }
        if self.winter.surface != before {
            let s = self.winter.surface;
            let salted = self
                .winter
                .gritted
                .iter()
                .filter(|r| self.road_salted(**r))
                .count();
            let gritted = if self.winter.gritted.is_empty() {
                String::new()
            } else if salted == self.winter.gritted.len() {
                format!(
                    "; the gritted roads are {}",
                    s.treated(self.snowing()).label()
                )
            } else if salted > 0 {
                format!(
                    "; the gritted roads with salt down are {}, the rest not salted",
                    s.treated(self.snowing()).label()
                )
            } else {
                "; no salt down on the gritting route".into()
            };
            self.log(format!("The roads are {}{gritted}", s.label()));
        }
        self.winter_closures();
        if step {
            let (s, salted) = (self.winter.surface, self.salted_now());
            let d = self.winter.day_mut(day_of(t));
            d.halves[s.code()] += 1;
            if salted {
                d.salted_halves += 1;
            }
        }
    }

    /// The gritter: the evening's precautionary run, and runs in snow. Each
    /// council with roads on the route pays for its own part of the run
    /// (Section 37), and only the parts paid for are salted.
    fn gritter(&mut self, t: Tick) {
        if self.winter.gritted.is_empty() || !self.weather.on {
            return;
        }
        let snowing = self.snowing();
        let since = self.winter.last_run.map(|r| t.saturating_sub(r));
        let snow_run = snowing && since.is_none_or(|s| s >= SNOW_RUN_EVERY);
        let evening = time_of_day(t) == RUN_AT;
        let forecast = self.frost_forecast(t);
        let frost_run = evening && forecast <= FORECAST_DC;
        if !(snow_run || frost_run) {
            return;
        }
        let councils: Vec<Account> = std::iter::once(Account::Parish)
            .chain((1..=self.region.councils.len()).map(|n| Account::Council(n as u16)))
            .collect();
        let mut any = false;
        for c in councils {
            let metres = self.grit_metres_of(c) / 1000;
            if metres > 0 && self.grit_run(t, c, metres, snow_run, forecast) {
                any = true;
            }
        }
        if any {
            self.winter.last_run = Some(t);
        }
    }

    /// One council's part of a gritting run: paid for (or not), salted,
    /// logged and recorded. Returns whether it went out.
    fn grit_run(
        &mut self,
        t: Tick,
        c: Account,
        metres: i64,
        snow_run: bool,
        forecast: i64,
    ) -> bool {
        let price = run_price_p(metres);
        let what = format!(
            "gritting run, {metres} m ({})",
            if snow_run { "snow" } else { "frost forecast" }
        );
        let (route, payer) = if c == Account::Parish {
            ("the parish route".to_string(), "the parish".to_string())
        } else {
            let l = self.council_label(c);
            (format!("{l}'s route"), l)
        };
        let paid = self.council_pays(c, price, &what);
        let (went, paid_p, by) = match paid {
            Some((p, by)) => (true, p, by),
            None => (
                false,
                0,
                format!(
                    "did not go out: {payer} has {}",
                    self.pounds_of_day(self.balance(c))
                ),
            ),
        };
        if went {
            match c {
                Account::Council(n) => {
                    let i = n as usize - 1;
                    let v = &mut self.winter.councils_salted;
                    if v.len() <= i {
                        v.resize(i + 1, 0);
                    }
                    v[i] = t + SALT_LASTS;
                }
                _ => self.winter.salted_until = t + SALT_LASTS,
            }
            self.log(format!(
                "The gritter went out on {route} ({metres} m, {}): {} ({})",
                if snow_run {
                    "salting and ploughing in the snow".to_string()
                } else {
                    format!("forecast low {}", fmt_dc(forecast))
                },
                self.pounds_of_day(paid_p),
                by
            ));
        } else {
            self.log(format!(
                "The gritter {by}: a run of {route} costs {}",
                self.pounds_of_day(price)
            ));
        }
        self.winter.runs.push(GritRun {
            at: t,
            snow: snow_run,
            forecast_dc: forecast,
            metres,
            price_p: price,
            paid_p,
            by,
            went,
        });
        went
    }

    /// A recurring public service bill to council `c`: what was paid and by
    /// whom, or None if it cannot pay (Management).
    fn council_pays(&mut self, c: Account, bill: i64, what: &str) -> Option<(i64, String)> {
        use crate::works::WorksMode;
        let payer = if c == Account::Parish {
            "the parish".to_string()
        } else {
            self.council_label(c)
        };
        match self.works.mode {
            WorksMode::Off => Some((0, "no charge: public works are off".into())),
            _ if !self.finance.enabled => Some((0, "no charge: the books are off".into())),
            WorksMode::Creative => {
                self.move_money(
                    Account::External,
                    c,
                    bill,
                    &format!("Creative subsidy for {what}"),
                    None,
                );
                let paid = self.move_money(c, Account::External, bill, what, None);
                Some((paid, "the Creative subsidy".into()))
            }
            WorksMode::Management => {
                if self.balance(c) < bill {
                    return None;
                }
                let paid = self.move_money(c, Account::External, bill, what, None);
                Some((paid, payer))
            }
        }
    }

    // ------------------------------------------------------------ closures

    /// Edges deep snow closes to wheels now: untreated roads and lanes
    /// while snow lies 15 cm deep.
    fn snow_closed_now(&self) -> Vec<EdgeId> {
        if !self.winter.on || self.winter.surface != Surface::Deep {
            return vec![];
        }
        self.graph
            .edges
            .iter()
            .filter(|e| !e.removed && wheeled(e.kind) && self.edge_surface(e.id) == Surface::Deep)
            .map(|e| e.id)
            .collect()
    }

    /// Close and open roads by the snow now; those on their way turn round
    /// or go another way, as for flood water.
    fn winter_closures(&mut self) {
        if self.winter_update_closed() {
            self.water_trips();
            self.network_changed();
        }
    }

    /// Bring the snow's closures up to date with the network and the
    /// surface (after a weather step, and after any change to the network,
    /// so a road built or split in deep snow is closed with the rest).
    /// True if any changed.
    pub(crate) fn winter_update_closed(&mut self) -> bool {
        let now = self.snow_closed_now();
        let t = self.tick;
        let snow = self.weather.snow_um;
        for c in self.winter.closures.iter_mut().filter(|c| c.to.is_none()) {
            c.deepest_um = c.deepest_um.max(snow);
        }
        if now == self.winter.closed {
            return false;
        }
        let old = std::mem::take(&mut self.winter.closed);
        for e in &old {
            if now.binary_search(e).is_err() {
                if let Some(c) = self
                    .winter
                    .closures
                    .iter_mut()
                    .rev()
                    .find(|c| c.edge == *e && c.to.is_none())
                {
                    c.to = Some(t);
                }
                let label = self.graph.edge(*e).label.clone();
                self.log(format!("{label} open again to traffic (the snow is going)"));
            }
        }
        for e in &now {
            if old.binary_search(e).is_err() {
                self.winter.closures.push(SnowClosure {
                    edge: *e,
                    from: t,
                    to: None,
                    deepest_um: snow,
                });
                let label = self.graph.edge(*e).label.clone();
                self.log(format!(
                    "{label} closed to traffic: {} of snow lying",
                    snow_depth(snow)
                ));
            }
        }
        self.winter.closed = now;
        self.refresh_closed_ways();
        true
    }

    /// The network's closed ways: flood water and deep snow together.
    pub(crate) fn refresh_closed_ways(&mut self) {
        let mut v = self.water.closed.clone();
        for &e in &self.winter.closed {
            match v.binary_search_by_key(&e, |x| x.0) {
                Ok(i) => v[i].1 |= WATER_WHEELS,
                Err(i) => v.insert(i, (e, WATER_WHEELS)),
            }
        }
        self.graph.under_water = v;
    }

    /// The closed ways as they should be (for the checks).
    pub(crate) fn closed_ways_now(&self) -> Vec<(EdgeId, u8)> {
        let mut v = self.water.closed.clone();
        for &e in &self.winter.closed {
            match v.binary_search_by_key(&e, |x| x.0) {
                Ok(i) => v[i].1 |= WATER_WHEELS,
                Err(i) => v.insert(i, (e, WATER_WHEELS)),
            }
        }
        v
    }

    /// The reason deep snow gives for a closed edge.
    pub fn snowed_reason(&self, e: EdgeId) -> Option<String> {
        self.winter.closed.binary_search(&e).ok()?;
        Some(format!(
            "{} is closed by {} of snow",
            self.graph.edge(e).label,
            snow_depth(self.weather.snow_um)
        ))
    }

    // ------------------------------------------------------------ pace

    /// The pace of a walk setting off now: the pavements' surface.
    pub(crate) fn walk_pace_now(&self) -> u32 {
        if !self.winter.on {
            return 1000;
        }
        self.winter.surface.walk_pace() as u32
    }

    /// The pace of a drive setting off now along `route`: each stretch at
    /// its own surface's speed.
    pub(crate) fn drive_pace_now(&self, route: &Route) -> u32 {
        if !self.winter.on || self.winter.surface == Surface::Dry || route.length_mm <= 0 {
            return 1000;
        }
        let mut time = 0i64; // mm at the usual speed, thousandths
        let mut len = 0i64;
        for &e in &route.edges {
            let l = self.graph.edge(e).length_mm;
            time += l * 1000 / self.edge_surface(e).drive_pace();
            len += l;
        }
        if len <= 0 || time <= 0 {
            return 1000;
        }
        (len * 1000 / time).clamp(1, 1000) as u32
    }

    /// Note a trip's pace as it sets off (walks and drives alike), with the
    /// time the weather adds to it.
    pub(crate) fn set_trip_pace(&mut self, who: ResidentId, depart: Tick, permille: u32) {
        if !self.winter.on && self.winter.paces.is_empty() {
            return;
        }
        self.winter.set_pace(who, depart, permille);
    }

    fn note_slowed(&mut self, drive: bool, usual: Tick, slowed: Tick) {
        if slowed <= usual {
            return;
        }
        let d = self.winter.day_mut(day_of(self.tick));
        if drive {
            d.drives_slowed += 1;
            d.drive_extra += slowed - usual;
        } else {
            d.walks_slowed += 1;
            d.walk_extra += slowed - usual;
        }
    }

    /// Walking speed of `rid`'s walk under way, mm a tick.
    pub fn walk_speed(&self, rid: ResidentId) -> i64 {
        let base = crate::folk::WALK_MM_PER_TICK;
        self.trip_pace(rid)
            .map_or(base, |p| (base * p as i64 / 1000).max(1))
    }

    /// Driving speed of `rid`'s drive under way, mm a tick.
    pub fn car_speed(&self, rid: ResidentId) -> i64 {
        let base = crate::transport::CAR_MM_PER_TICK;
        self.trip_pace(rid)
            .map_or(base, |p| (base * p as i64 / 1000).max(1))
    }

    fn trip_pace(&self, rid: ResidentId) -> Option<u32> {
        if self.winter.paces.is_empty() {
            return None;
        }
        let depart = self.resident(rid).state.trip()?.depart;
        self.winter.pace_of(rid, depart)
    }

    /// A walk of `len` starting now for `rid` (and those with them): its
    /// pace noted, how long it takes.
    pub(crate) fn walk_ticks_now(&mut self, who: &[ResidentId], len: i64) -> Tick {
        let pace = self.walk_pace_now();
        let t = self.tick;
        for &r in who {
            self.set_trip_pace(r, t, pace);
        }
        let usual = ticks_for(len, crate::folk::WALK_MM_PER_TICK);
        let speed = (crate::folk::WALK_MM_PER_TICK * pace as i64 / 1000).max(1);
        let slowed = ticks_for(len, speed);
        if pace < 1000 {
            for _ in who {
                self.note_slowed(false, usual, slowed);
            }
        }
        slowed
    }

    /// `who` sets off now led by someone on foot: the same pace.
    pub(crate) fn walk_along(&mut self, who: ResidentId) {
        if !self.winter.on {
            return;
        }
        let pace = self.walk_pace_now();
        self.set_trip_pace(who, self.tick, pace);
    }

    /// A drive along `route` starting now for `rid`: its pace noted, the
    /// driving time.
    pub(crate) fn drive_ticks_now(&mut self, rid: ResidentId, route: &Route) -> Tick {
        let pace = self.drive_pace_now(route);
        self.set_trip_pace(rid, self.tick, pace);
        let usual = ticks_for(route.length_mm, crate::transport::CAR_MM_PER_TICK);
        let speed = (crate::transport::CAR_MM_PER_TICK * pace as i64 / 1000).max(1);
        let slowed = ticks_for(route.length_mm, speed);
        if pace < 1000 {
            self.note_slowed(true, usual, slowed);
        }
        slowed
    }

    // ------------------------------------------------------------ braking

    /// Grip where vehicle `id` is `mm` along its route, thousandths of a
    /// dry road's.
    pub(crate) fn grip_at(&self, id: MoverId, mm: i64) -> i64 {
        if !self.winter.on || self.winter.surface == Surface::Dry {
            return 1000;
        }
        let Some((route, _)) = self.mover_route_ref(id) else {
            return self.winter.surface.grip();
        };
        let mut cum = 0;
        for &e in &route.edges {
            cum += self.graph.edge(e).length_mm;
            if mm < cum {
                return self.edge_surface(e).grip();
            }
        }
        route
            .edges
            .last()
            .map_or(1000, |&e| self.edge_surface(e).grip())
    }

    /// The hardest and the firm braking for `id` at `mm`, mm a tick².
    pub(crate) fn decels_at(&self, id: MoverId, mm: i64) -> (i64, i64) {
        let max = (crate::contact::DECEL_MAX * self.grip_at(id, mm) / 1000).max(1);
        (max, crate::contact::DECEL_FIRM.min(max))
    }

    // ------------------------------------------------------------ panels

    /// Lines for the village panel.
    pub fn winter_lines(&self) -> Vec<String> {
        if !self.winter.on {
            return vec![];
        }
        let w = &self.winter;
        let mut v = vec![format!(
            "Roads and pavements: {}{}",
            w.surface.label(),
            if w.hold.is_some() { " (held)" } else { "" }
        )];
        if w.gritted.is_empty() {
            v.push(
                "No gritting route (point at a road with no tool and press F6 to add it)".into(),
            );
        } else {
            let councils = self.route_councils();
            let salt = if councils.iter().all(|c| *c == Account::Parish) {
                if self.salted_now() {
                    format!(
                        "salt down until {}; the route is {}",
                        fmt_hm(w.salted_until),
                        w.surface.treated(self.snowing()).label()
                    )
                } else {
                    "no salt down".into()
                }
            } else {
                // Each council's part of the route has its own salt.
                councils
                    .iter()
                    .map(|c| {
                        let until = self.salted_until_of(*c);
                        let whose = self.council_label(*c);
                        if self.tick < until {
                            format!("{whose}'s roads salted until {}", fmt_hm(until))
                        } else {
                            format!("no salt down on {whose}'s roads")
                        }
                    })
                    .collect::<Vec<_>>()
                    .join("; ")
            };
            v.push(format!(
                "Gritting route: {} road{}, {} m; {salt}",
                w.gritted.len(),
                if w.gritted.len() == 1 { "" } else { "s" },
                self.grit_metres() / 1000
            ));
            let went = w.runs.iter().filter(|r| r.went).count();
            let missed = w.runs.len() - went;
            let paid: i64 = w.runs.iter().map(|r| r.paid_p).sum();
            v.push(format!(
                "Gritter: {went} run{} ({}){}; {}",
                if went == 1 { "" } else { "s" },
                self.money_of_day(paid),
                if missed > 0 {
                    format!(", {missed} not paid for")
                } else {
                    String::new()
                },
                self.run_price_note()
            ));
        }
        if !w.closed.is_empty() {
            // Each way once, in the order they were built; the first few.
            let mut names: Vec<String> = Vec::new();
            for e in &w.closed {
                let l = &self.graph.edge(*e).label;
                if !names.contains(l) {
                    names.push(l.clone());
                }
            }
            const SHOWN: usize = 6;
            let more = names.len().saturating_sub(SHOWN);
            names.truncate(SHOWN);
            v.push(format!(
                "Closed by snow ({} lying): {}{}",
                snow_depth(self.weather.snow_um),
                names.join(", "),
                if more > 0 {
                    format!(" and {more} more")
                } else {
                    String::new()
                }
            ));
        }
        if let Some(d) = w.days.last() {
            if d.walks_slowed + d.drives_slowed > 0 {
                v.push(format!(
                    "Today the weather slowed {} walk{} (+{} min) and {} drive{} (+{} min)",
                    d.walks_slowed,
                    if d.walks_slowed == 1 { "" } else { "s" },
                    d.walk_extra / 60,
                    d.drives_slowed,
                    if d.drives_slowed == 1 { "" } else { "s" },
                    d.drive_extra / 60
                ));
            }
        }
        v
    }

    /// A road's surface and gritting, for the road panel.
    pub fn road_winter_line(&self, road: RoadId) -> Option<String> {
        if !self.winter.on {
            return None;
        }
        let e = self
            .graph
            .edges
            .iter()
            .find(|e| !e.removed && e.road == Some(road))?;
        let s = self.edge_surface(e.id);
        if !wheeled(e.kind) {
            return Some(format!("Surface: {} (paths are not gritted)", s.label()));
        }
        Some(if self.on_grit_route(road) {
            format!(
                "Surface: {}; on the gritting route (F6 takes it off)",
                s.label()
            )
        } else {
            let more = run_price_p(self.road_length(road) / 1000);
            format!(
                "Surface: {}; not gritted (F6 adds it: {} more a run)",
                s.label(),
                self.pounds_of_day(more)
            )
        })
    }

    fn road_length(&self, road: RoadId) -> i64 {
        self.graph
            .edges
            .iter()
            .filter(|e| !e.removed && e.road == Some(road))
            .map(|e| e.length_mm)
            .sum()
    }

    // ------------------------------------------------------------ checks

    /// Broken rules (for the diagnostics).
    pub(crate) fn winter_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        let w = &self.winter;
        if w.paces.windows(2).any(|p| p[0].who >= p[1].who) {
            v.push("winter: paces out of order".into());
        }
        if w.paces
            .iter()
            .any(|p| p.permille == 0 || p.permille >= 1000)
        {
            v.push("winter: a pace of nothing or of the usual speed kept".into());
        }
        if w.gritted.windows(2).any(|g| g[0] >= g[1]) {
            v.push("winter: gritting route out of order".into());
        }
        if w.closed != self.snow_closed_now() {
            v.push("winter: closures by snow out of step with the snow".into());
        }
        if self.graph.under_water != self.closed_ways_now() {
            v.push("the network's closed ways out of step with the water and snow".into());
        }
        let paid: i64 = w.runs.iter().map(|r| r.paid_p).sum();
        if w.runs.iter().any(|r| !r.went && r.paid_p != 0) || paid < 0 {
            v.push("winter: a run not gone out was paid for".into());
        }
        v
    }
}

/// The county's own road into the map (the regional road from the county
/// boundary: a street with no village road behind it). The county grits
/// it on its priority network, so it never ices and its ploughs keep it
/// open; the parish pays nothing for it.
pub fn county_road(e: &crate::geo::Edge) -> bool {
    e.kind == crate::geo::EdgeKind::Street && e.road.is_none()
}

/// Roads with wheels on them (cars, vans, carts): the gritter's and the
/// snow's.
pub fn wheeled(kind: crate::geo::EdgeKind) -> bool {
    kind.allows(Mode::Car) || kind.allows(Mode::Cart)
}

/// Snow depth for messages: "19 cm".
pub fn snow_depth(um: i64) -> String {
    let mm = (um + 50) / 100;
    if mm >= 10 {
        format!("{} cm", (mm + 5) / 10)
    } else {
        format!("{mm} mm")
    }
}
