//! Brooks, water levels and floods (SYS-13 part 2; T-09 part 2).
//!
//! A brook is a line on the map (upstream first) with a channel, banks and
//! a meadow either side, draining land of its own above the village. Every
//! half hour the water that drained off the ground (the weather's water
//! balance) reaches it: some quickly, off the surface and through the
//! topsoil (hours), the rest through the limestone (days). How much flows
//! sets how deep the brook runs (Manning's rule for a channel, and the
//! meadow once it is over its banks). Nothing is random here.
//!
//! The ground near a brook is worked out from the brook itself: the bed,
//! the banks, a meadow rising gently away from them, then the valley side
//! up to the plain the village stands on. A road or path crossing the
//! brook at ground level is a ford (its paved bed a little above the
//! brook's); one raised over it is a bridge. Water over a way is the
//! brook's depth less how high the way stands above the bed.
//!
//! With flood harm on (`SetFloodHarm`), a way under too much water closes:
//! to people on foot at 3 cm, to cars, carts and every other vehicle at
//! 15 cm (gov.uk: 15 cm of flowing water can knock a person over; the
//! Environment Agency: 30 cm can float a family car). It opens again as
//! soon as the water goes down. With it off, the water rises and falls just
//! the same but nobody is stopped.

use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{day_of, fmt_hm, TICKS_PER_DAY, TICKS_PER_HOUR};
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, PosMm, Tick};

pub const STEP: Tick = crate::weather::STEP;
/// People on foot turn back at this much water over the way.
pub const WADE_MM: i64 = 30;
/// Drivers (and carters) turn back at this much.
pub const DRIVE_MM: i64 = 150;
/// A ford's paved bed stands this far above the brook's.
pub const FORD_SILL_MM: i64 = 100;
/// The meadow rises 1 in 100 away from the banks (mm per metre).
pub const MEADOW_RISE: i64 = 10;
/// Then the valley side rises 1 in 12 (mm per metre) ...
pub const SIDE_RISE: i64 = 80;
/// ... this far, to the plain (never flooded here).
pub const SIDE_MM: i64 = 1_000;
/// Of the water that drains off the ground, this much reaches the brook
/// quickly (percent), this much through the top of the limestone, and the
/// rest feeds the springs deep down.
pub const QUICK_PCT: i64 = 30;
pub const SLOW_PCT: i64 = 50;
/// How long each takes to drain away (its store's time constant).
pub const QUICK_K: Tick = 3 * TICKS_PER_HOUR;
pub const SLOW_K: Tick = 3 * TICKS_PER_DAY;
pub const DEEP_K: Tick = 40 * TICKS_PER_DAY;
/// Manning's roughness (thousandths): a weedy brook, a grass meadow.
pub const N_CHANNEL: i64 = 35;
pub const N_MEADOW: i64 = 60;
/// A new brook starts flowing as if this much water a year ran off its
/// land (mm): about what the weather's ground lets drain.
pub const START_RUNOFF_MM: i64 = 250;

/// What lies under a way near a brook.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Under {
    /// Crosses the brook at ground level.
    Ford,
    /// Crosses over it, raised.
    Bridge,
    /// Runs over the meadow or the valley side.
    Ground,
}

/// A way near a brook and how high its lowest point stands above the bed
/// (derived from the map; never saved).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Exposure {
    pub edge: EdgeId,
    pub brook: u32,
    pub low_mm: i64,
    pub under: Under,
    /// The brook must rise past this to reach it: a flood defence stands
    /// between them (0: none).
    pub guard_mm: i64,
}

impl Exposure {
    /// Water over it with the brook `depth_mm` deep (mm; 0 or less: none).
    pub fn over(&self, depth_mm: i64) -> i64 {
        if depth_mm <= self.guard_mm {
            0
        } else {
            depth_mm - self.low_mm
        }
    }
}

/// A brook (the line upstream first; heights are taken from the brook).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Brook {
    pub name: String,
    pub points: Vec<PosMm>,
    pub width_mm: i64,
    pub bank_mm: i64,
    /// The meadow either side of the banks.
    pub meadow_mm: i64,
    /// Land draining to it, hectares.
    pub catchment_ha: i64,
    /// How fast its bed falls, mm per km.
    pub fall_mm_per_km: i64,
    /// Water on its way: quickly (off the surface), slowly (through the
    /// limestone) and from the springs, millilitres.
    pub quick_ml: i64,
    pub slow_ml: i64,
    pub deep_ml: i64,
    /// Flowing now (over the last half hour), litres a second, and how deep.
    pub flow_lps: i64,
    pub depth_mm: i64,
    /// Water that reached it from the ground, and that flowed on out of
    /// the map, since it was made (millilitres), and what it held then.
    pub in_ml: i64,
    pub out_ml: i64,
    pub start_ml: i64,
}
persist_struct!(Brook {
    name,
    points,
    width_mm,
    bank_mm,
    meadow_mm,
    catchment_ha,
    fall_mm_per_km,
    quick_ml,
    slow_ml,
    deep_ml,
    flow_lps,
    depth_mm,
    in_ml,
    out_ml,
    start_ml
});

/// One brook's day, for the record and the report.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WaterDay {
    pub day: u64,
    pub brook: u32,
    pub min_lps: i64,
    pub max_lps: i64,
    pub max_depth_mm: i64,
    /// Half hours over its banks.
    pub over_banks: u32,
}
persist_struct!(WaterDay {
    day,
    brook,
    min_lps,
    max_lps,
    max_depth_mm,
    over_banks
});

/// A way closed by water (to people on foot or to vehicles), while it lasts
/// and after.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Closure {
    pub edge: EdgeId,
    /// [`crate::geo::WATER_WALK`] or [`crate::geo::WATER_WHEELS`].
    pub bit: u8,
    pub brook: u32,
    pub from: Tick,
    /// When it opened again (None: still closed).
    pub to: Option<Tick>,
    /// The deepest water over it meanwhile, mm.
    pub deepest_mm: i64,
}
persist_struct!(Closure {
    edge,
    bit,
    brook,
    from,
    to,
    deepest_mm
});

/// The village's water (`water` save chunk, written once a brook exists).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Water {
    pub brooks: Vec<Brook>,
    /// Floods close ways (SYS-13 "only if enabled").
    pub harm: bool,
    /// The weather's drained water already passed on: up to this much of
    /// this day's.
    pub seen_day: u64,
    pub seen_um: i64,
    /// When the water was last worked out.
    pub last: Tick,
    /// Ways closed by water now: (edge, bits), sorted (the graph's
    /// `under_water` is set from it).
    pub closed: Vec<(EdgeId, u8)>,
    /// Every closure, in the order they began.
    pub closures: Vec<Closure>,
    pub days: Vec<WaterDay>,
    /// Drivers already on their way who turned off before water too deep
    /// to drive through.
    pub turned_off: u32,
}
persist_struct!(Water {
    brooks,
    harm,
    seen_day,
    seen_um,
    last,
    closed,
    closures,
    days,
    turned_off
});

impl Water {
    pub fn day_of_brook(&self, day: u64, brook: u32) -> Option<&WaterDay> {
        self.days
            .iter()
            .rev()
            .take_while(|d| d.day >= day)
            .find(|d| d.day == day && d.brook == brook)
    }
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.water);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Water, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.water != Water::default()
}

// ------------------------------------------------------------ the channel

fn icbrt(v: i128) -> i128 {
    if v <= 0 {
        return 0;
    }
    let (mut lo, mut hi) = (0i128, 1i128 << 43);
    while lo < hi {
        let mid = (lo + hi + 1) / 2;
        if mid * mid * mid <= v {
            lo = mid;
        } else {
            hi = mid - 1;
        }
    }
    lo
}

/// Manning's rule for a wide channel: litres a second through a section
/// `width_mm` wide flowing `depth_mm` deep down a bed falling
/// `fall_mm_per_km`, roughness `n` thousandths.
/// Q = w d^(5/3) S^(1/2) / n.
pub fn manning_lps(width_mm: i64, depth_mm: i64, fall_mm_per_km: i64, n: i64) -> i64 {
    if depth_mm <= 0 || width_mm <= 0 {
        return 0;
    }
    let d = depth_mm as i128;
    let d53 = icbrt(d * d * d * d * d); // mm^(5/3)
    let s = ((fall_mm_per_km as u128) * 100).isqrt() as i128; // sqrt(S) x 10^4
    (width_mm as i128 * d53 * s / (1_000_000 * n as i128)) as i64
}

impl Brook {
    pub fn catchment_m2(&self) -> i64 {
        self.catchment_ha * 10_000
    }

    /// Litres a second at this depth: the channel, and the meadow either
    /// side once it is over its banks.
    pub fn flow_at(&self, depth_mm: i64) -> i64 {
        let mut q = manning_lps(self.width_mm, depth_mm, self.fall_mm_per_km, N_CHANNEL);
        if depth_mm > self.bank_mm {
            q += manning_lps(
                2 * self.meadow_mm,
                depth_mm - self.bank_mm,
                self.fall_mm_per_km,
                N_MEADOW,
            );
        }
        q
    }

    /// How deep it runs carrying this much (the least depth that carries
    /// it), mm.
    pub fn depth_for(&self, flow_lps: i64) -> i64 {
        if flow_lps <= 0 {
            return 0;
        }
        let (mut lo, mut hi) = (0i64, 20_000i64);
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.flow_at(mid) >= flow_lps {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        lo
    }

    /// How fast the water in its channel runs now, mm a second: the
    /// channel's share of the flow over the channel's wet section (the
    /// meadow's water, once it is over its banks, runs slower).
    pub fn channel_speed_mm_s(&self) -> i64 {
        if self.depth_mm <= 0 || self.width_mm <= 0 {
            return 0;
        }
        let q = manning_lps(self.width_mm, self.depth_mm, self.fall_mm_per_km, N_CHANNEL);
        // litres a second over mm²: 1 l/s over 1 m² is 1 mm/s.
        (q as i128 * 1_000_000 / (self.width_mm as i128 * self.depth_mm as i128)) as i64
    }

    /// Full to the top of its banks, litres a second.
    pub fn bankfull_lps(&self) -> i64 {
        self.flow_at(self.bank_mm)
    }

    /// The ground's height above the bed at this distance from the middle
    /// of the brook (None: up on the plain, beyond the valley).
    pub fn ground_at(&self, lateral_mm: i64) -> Option<i64> {
        let half = self.width_mm / 2;
        if lateral_mm <= half {
            return Some(0);
        }
        let x = lateral_mm - half;
        if x <= self.meadow_mm {
            return Some(self.bank_mm + x * MEADOW_RISE / 1000);
        }
        let edge = self.bank_mm + self.meadow_mm * MEADOW_RISE / 1000;
        let up = (x - self.meadow_mm) * SIDE_RISE / 1000;
        (up < SIDE_MM).then_some(edge + up)
    }

    /// The plain's height above the bed (the top of the valley side), mm.
    pub fn plain_mm(&self) -> i64 {
        self.bank_mm + self.meadow_mm * MEADOW_RISE / 1000 + SIDE_MM
    }

    /// From the middle of the brook to the top of the valley side, mm.
    pub fn valley_half_mm(&self) -> i64 {
        self.width_mm / 2 + self.meadow_mm + SIDE_MM * 1000 / SIDE_RISE
    }

    /// The line's length, mm.
    pub fn length_mm(&self) -> i64 {
        self.points
            .windows(2)
            .map(|p| flat(p[0]).dist_mm(flat(p[1])))
            .sum()
    }

    /// The water held on its way to the brook, millilitres.
    pub fn held_ml(&self) -> i64 {
        self.quick_ml + self.slow_ml + self.deep_ml
    }

    /// Half an hour (`dt` ticks) with `in_ml` drained off its land: the
    /// stores fill and drain (exactly: what leaves is what came in less
    /// what is still held). Returns what flowed out.
    fn pass(&mut self, in_ml: i64, dt: Tick) -> i64 {
        let quick_in = in_ml * QUICK_PCT / 100;
        let slow_in = in_ml * SLOW_PCT / 100;
        let deep_in = in_ml - quick_in - slow_in;
        let drain = |s: i64, k: Tick| -> i64 {
            // Implicit step of ds/dt = -s/k: stable for any step.
            (s as i128 * k as i128 / (k as i128 + dt as i128)) as i64
        };
        let q0 = self.quick_ml + quick_in;
        let s0 = self.slow_ml + slow_in;
        let d0 = self.deep_ml + deep_in;
        self.quick_ml = drain(q0, QUICK_K);
        self.slow_ml = drain(s0, SLOW_K);
        self.deep_ml = drain(d0, DEEP_K);
        let out = q0 - self.quick_ml + s0 - self.slow_ml + d0 - self.deep_ml;
        self.in_ml += in_ml;
        self.out_ml += out;
        self.flow_lps = out / (dt as i64 * 1000).max(1);
        self.depth_mm = self.depth_for(self.flow_lps);
        out
    }
}

pub(crate) fn flat(p: PosMm) -> PosMm {
    PosMm::new(p.x, p.y, 0)
}

/// Does this footprint stand in the brook (within its channel, with half a
/// metre to spare)?
fn in_brook(b: &Brook, f: &crate::geo::Footprint) -> bool {
    let wide = f.grown(b.width_mm / 2 + 500);
    b.points
        .windows(2)
        .any(|s| crate::geo::bbox_overlaps(s[0], s[1], &wide) && wide.blocks_segment(s[0], s[1]))
}

/// Distance from `p` to the brook's line, mm.
pub(crate) fn to_line(b: &Brook, p: PosMm) -> i64 {
    b.points
        .windows(2)
        .map(|s| {
            let (q, _, _) = crate::geo::closest_on_segment(flat(p), flat(s[0]), flat(s[1]));
            q.dist_mm(flat(p))
        })
        .min()
        .unwrap_or(i64::MAX)
}

/// The nearest point on the brook's line to `p` (on the ground).
pub(crate) fn nearest_on_line(b: &Brook, p: PosMm) -> PosMm {
    let p = flat(p);
    let mut best = (i64::MAX, p);
    for s in b.points.windows(2) {
        let (q, _, _) = crate::geo::closest_on_segment(p, flat(s[0]), flat(s[1]));
        let d = q.dist_mm(p);
        if d < best.0 {
            best = (d, q);
        }
    }
    best.1
}

/// The least distance between the segment a-b and the brook's line, and
/// whether it crosses the line.
pub(crate) fn segment_to_line(b: &Brook, a: PosMm, c: PosMm) -> (i64, bool) {
    let (a, c) = (flat(a), flat(c));
    let mut best = i64::MAX;
    let mut crosses = false;
    for s in b.points.windows(2) {
        let (p, q) = (flat(s[0]), flat(s[1]));
        if crate::geo::segment_crossing(a, c, p, q).is_some()
            || crate::geo::segment_crossing(p, q, a, c).is_some()
        {
            crosses = true;
            best = 0;
            continue;
        }
        for (x, y, z) in [(a, p, q), (c, p, q), (p, a, c), (q, a, c)] {
            let (k, _, _) = crate::geo::closest_on_segment(x, y, z);
            best = best.min(k.dist_mm(x));
        }
    }
    (best, crosses)
}

impl World {
    /// `AddBrook`.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn cmd_add_brook(
        &mut self,
        name: &str,
        points: &[PosMm],
        width_mm: u32,
        bank_mm: u32,
        meadow_mm: u32,
        catchment_ha: u32,
        fall_mm_per_km: u32,
    ) -> Result<String, String> {
        if self.shaped() {
            return Err(format!(
                "The land is already shaped: brooks are laid out before the land is shaped ({name} would cut a valley through it)"
            ));
        }
        if name.trim().is_empty() {
            return Err("the brook needs a name".into());
        }
        if points.len() < 2 || points.windows(2).any(|p| flat(p[0]) == flat(p[1])) {
            return Err("a brook needs at least two different points".into());
        }
        if !(500..=20_000).contains(&width_mm) {
            return Err("a brook is 0.5 to 20 m wide".into());
        }
        if !(200..=3_000).contains(&bank_mm) {
            return Err("its banks are 0.2 to 3 m high".into());
        }
        if meadow_mm > 200_000 {
            return Err("its meadow is at most 200 m wide either side".into());
        }
        if !(1..=1_000_000).contains(&catchment_ha) {
            return Err("its land is 1 hectare to 10,000 km\u{b2}".into());
        }
        if !(100..=50_000).contains(&fall_mm_per_km) {
            return Err("its bed falls 0.1 to 50 m a kilometre".into());
        }
        let mut b = Brook {
            name: name.trim().to_string(),
            points: points.iter().map(|p| flat(*p)).collect(),
            width_mm: width_mm as i64,
            bank_mm: bank_mm as i64,
            meadow_mm: meadow_mm as i64,
            catchment_ha: catchment_ha as i64,
            fall_mm_per_km: fall_mm_per_km as i64,
            ..Default::default()
        };
        // Nothing may stand in the brook itself.
        if let Some(f) = self.graph.footprints.iter().find(|f| in_brook(&b, f)) {
            return Err(format!(
                "{} stands where the brook would run",
                self.buildings[f.building.index()].name
            ));
        }
        if let Some(f) = self.field_by_brook(&b.points, b.width_mm) {
            return Err(format!("{f} lies where the brook would run"));
        }
        if let Some(why) = self.rail_across_brook(&b.points) {
            return Err(why);
        }
        if self.water.brooks.iter().any(|o| o.name == b.name) {
            return Err(format!("there is already a brook called {}", b.name));
        }
        // It starts flowing as it usually would: the limestone and the
        // springs holding what they would at a year's usual runoff.
        let lps = b.catchment_m2() * START_RUNOFF_MM / (365 * 86_400);
        b.slow_ml = lps * 1000 * SLOW_PCT / 100 * SLOW_K as i64;
        b.deep_ml = lps * 1000 * (100 - QUICK_PCT - SLOW_PCT) / 100 * DEEP_K as i64;
        b.start_ml = b.held_ml();
        b.flow_lps = lps;
        b.depth_mm = b.depth_for(lps);
        let first = self.water.brooks.is_empty();
        let t = self.tick;
        if first {
            self.water.last = t;
            let (d, um) = self.runoff_seen_now();
            self.water.seen_day = d;
            self.water.seen_um = um;
        }
        let msg = format!(
            "{} added: {} m long, {:.1} km\u{b2} of land, running {} deep",
            b.name,
            b.length_mm() / 1000,
            b.catchment_ha as f64 / 100.0,
            fmt_m(b.depth_mm)
        );
        self.water.brooks.push(b);
        self.defence_reaches();
        self.note_water_day();
        if first {
            self.schedule_water_step((t / STEP + 1) * STEP);
        }
        self.network_changed();
        Ok(msg)
    }

    /// The brook a building with this footprint would stand in, if any.
    pub(crate) fn brook_under(&self, f: &crate::geo::Footprint) -> Option<String> {
        self.water
            .brooks
            .iter()
            .find(|b| in_brook(b, f))
            .map(|b| b.name.clone())
    }

    /// `SetFloodHarm`.
    pub(crate) fn cmd_set_flood_harm(&mut self, on: bool) -> Result<String, String> {
        if self.water.harm == on {
            return Ok(format!(
                "Flood harm is already {}",
                if on { "on" } else { "off" }
            ));
        }
        self.water.harm = on;
        self.water_closures();
        Ok(if on {
            "Flood harm is on: ways under water close".into()
        } else {
            "Flood harm is off: the water rises and falls but stops nobody".into()
        })
    }

    /// The weather's drained water up to now: (day, µm that day).
    fn runoff_seen_now(&self) -> (u64, i64) {
        match self.weather.days.last() {
            Some(d) => (d.day, d.runoff_um),
            None => (0, 0),
        }
    }

    /// Drained water since it was last passed on, µm.
    fn runoff_since_seen(&mut self) -> i64 {
        let (sd, su) = (self.water.seen_day, self.water.seen_um);
        let mut total = 0;
        for d in self.weather.days.iter().rev() {
            if d.day < sd {
                break;
            }
            total += if d.day == sd {
                d.runoff_um - su
            } else {
                d.runoff_um
            };
        }
        let (d, um) = self.runoff_seen_now();
        if d >= sd {
            self.water.seen_day = d;
            self.water.seen_um = um;
        }
        total
    }

    /// The half-hourly water steps, if they have not started (the first
    /// brook, or land shaped with none).
    pub(crate) fn water_start_steps(&mut self) {
        let t = self.tick;
        self.water.last = t;
        let (d, um) = self.runoff_seen_now();
        self.water.seen_day = d;
        self.water.seen_um = um;
        self.schedule_water_step((t / STEP + 1) * STEP);
    }

    /// Is a water step waiting?
    pub(crate) fn water_step_queued(&self) -> bool {
        self.events
            .values()
            .any(|e| matches!(e, Event::WaterStep { .. }))
    }

    fn schedule_water_step(&mut self, next: Tick) {
        let scheduled = self
            .events
            .range((next, 0)..=(next, u64::MAX))
            .any(|(_, e)| matches!(e, Event::WaterStep { .. }));
        if !scheduled {
            self.schedule(next, Event::WaterStep { step: next / STEP });
        }
    }

    /// The half-hourly water step.
    pub(crate) fn on_water_step(&mut self, step: u64) {
        let t = self.tick;
        if (self.water.brooks.is_empty() && !self.shaped()) || step * STEP != t {
            return;
        }
        if self.weather.on {
            // The rain up to now has fallen (whichever came first).
            self.weather_to(t);
        }
        self.water_advance(t);
        self.schedule_water_step(t + STEP);
    }

    /// Work the water out up to `t`.
    pub(crate) fn water_advance(&mut self, t: Tick) {
        if t <= self.water.last {
            return;
        }
        let dt = t - self.water.last;
        let um = self.runoff_since_seen();
        for b in self.water.brooks.iter_mut() {
            let in_ml = b.catchment_m2() * um;
            b.pass(in_ml, dt);
        }
        self.water.last = t;
        // Water on the shaped land (Section 77).
        self.ponds_step(um, dt);
        self.brim_update();
        self.note_water_day();
        self.defences_step(t);
        self.water_closures();
        self.damage_step(t);
    }

    fn note_water_day(&mut self) {
        let day = day_of(self.water.last);
        let n = self.water.brooks.len();
        for i in 0..n {
            let (q, dep, over) = {
                let b = &self.water.brooks[i];
                (b.flow_lps, b.depth_mm, b.depth_mm > b.bank_mm)
            };
            let pos = self
                .water
                .days
                .iter()
                .rposition(|d| d.day == day && d.brook == i as u32);
            let d = match pos {
                Some(p) => &mut self.water.days[p],
                None => {
                    self.water.days.push(WaterDay {
                        day,
                        brook: i as u32,
                        min_lps: q,
                        max_lps: q,
                        max_depth_mm: dep,
                        over_banks: 0,
                    });
                    continue;
                }
            };
            d.min_lps = d.min_lps.min(q);
            d.max_lps = d.max_lps.max(q);
            d.max_depth_mm = d.max_depth_mm.max(dep);
            if over {
                d.over_banks += 1;
            }
        }
    }

    /// The ways near each brook (after any change to the map).
    pub(crate) fn water_exposures(&mut self) {
        self.pond_ways();
        self.water_ways.clear();
        if self.water.brooks.is_empty() {
            return;
        }
        let mut v = Vec::new();
        for (bi, b) in self.water.brooks.iter().enumerate() {
            let reach = b.valley_half_mm();
            let (mut lo, mut hi) = (
                PosMm::new(i64::MAX, i64::MAX, 0),
                PosMm::new(i64::MIN, i64::MIN, 0),
            );
            for p in &b.points {
                lo = PosMm::new(lo.x.min(p.x - reach), lo.y.min(p.y - reach), 0);
                hi = PosMm::new(hi.x.max(p.x + reach), hi.y.max(p.y + reach), 0);
            }
            for e in &self.graph.edges {
                if e.removed || e.kind == crate::geo::EdgeKind::Stair {
                    continue;
                }
                let (a, c) = (self.graph.node(e.a).pos, self.graph.node(e.b).pos);
                if a.x.max(c.x) < lo.x
                    || a.x.min(c.x) > hi.x
                    || a.y.max(c.y) < lo.y
                    || a.y.min(c.y) > hi.y
                {
                    continue;
                }
                let raised = e
                    .road
                    .and_then(|r| self.roads.get(r.index()))
                    .is_some_and(|r| r.raised);
                let (dist, crosses) = segment_to_line(b, a, c);
                let in_brook = crosses || dist <= b.width_mm / 2;
                let (low, under) = if raised {
                    // A raised way's lowest point is at one of its ends:
                    // its height over the ground there (the ramps come down
                    // to the ground at the road's ends; over the brook it
                    // stands over the banks).
                    let height = |p: PosMm| {
                        b.ground_at(to_line(b, p))
                            .unwrap_or_else(|| b.plain_mm())
                            .max(b.bank_mm)
                            + p.z.max(0)
                    };
                    let low = height(a).min(height(c));
                    if low >= b.plain_mm() {
                        continue;
                    }
                    (low, Under::Bridge)
                } else if in_brook {
                    (FORD_SILL_MM, Under::Ford)
                } else {
                    match b.ground_at(dist) {
                        Some(g) => (g, Under::Ground),
                        None => continue,
                    }
                };
                v.push(Exposure {
                    edge: e.id,
                    brook: bi as u32,
                    low_mm: low,
                    under,
                    guard_mm: 0,
                });
            }
        }
        // Ways behind a flood defence along all their length.
        if self.defences.standing().next().is_some() {
            for x in v.iter_mut().filter(|x| x.under == Under::Ground) {
                let e = self.graph.edge(x.edge);
                let (a, c) = (self.graph.node(e.a).pos, self.graph.node(e.b).pos);
                let n = (flat(a).dist_mm(flat(c)) / 2_000).clamp(1, 500);
                x.guard_mm = (0..=n)
                    .map(|i| self.guard_level(x.brook as usize, a.lerp(c, i, n)))
                    .min()
                    .unwrap_or(0);
            }
        }
        self.water_ways = v;
    }

    /// Water standing on the ground at `p` now, mm (0: dry).
    pub fn water_at(&self, p: PosMm) -> i64 {
        (0..self.water.brooks.len())
            .map(|i| self.water_from(i, p))
            .max()
            .unwrap_or(0)
            .max(self.pond_at(p))
    }

    /// Water from brook `bi` standing on the ground at `p` now, mm (0: dry,
    /// or held back by a flood defence).
    pub fn water_from(&self, bi: usize, p: PosMm) -> i64 {
        let b = &self.water.brooks[bi];
        let Some(g) = b.ground_at(to_line(b, p)) else {
            // Beyond the top of the valley: on shaped land the water can
            // spread there (Section 77).
            return self.brim_from(bi, p);
        };
        let over = b.depth_mm - g;
        if over <= 0 || self.held_back(bi, p, b.depth_mm) {
            0
        } else {
            over
        }
    }

    /// Water over each exposed way now, mm (the deepest of its brooks).
    pub fn water_over(&self, e: EdgeId) -> i64 {
        self.water_ways
            .iter()
            .filter(|x| x.edge == e)
            .map(|x| x.over(self.water.brooks[x.brook as usize].depth_mm))
            .chain(
                self.ground_water_ways()
                    .into_iter()
                    .filter(|x| x.0 == e)
                    .map(|x| x.2),
            )
            .max()
            .unwrap_or(0)
            .max(0)
    }

    /// Which ways the water closes now (with flood harm on).
    fn closures_now(&self) -> Vec<(EdgeId, u8, u32, i64)> {
        let mut v: Vec<(EdgeId, u8, u32, i64)> = Vec::new();
        if !self.water.harm {
            return v;
        }
        let brooks = self.water_ways.iter().map(|x| {
            (
                x.edge,
                x.brook,
                x.over(self.water.brooks[x.brook as usize].depth_mm),
            )
        });
        for (edge, brook, over) in brooks.chain(self.ground_water_ways()) {
            let mut bits = 0u8;
            if over >= WADE_MM {
                bits |= crate::geo::WATER_WALK;
            }
            if over >= DRIVE_MM {
                bits |= crate::geo::WATER_WHEELS;
            }
            if bits == 0 {
                continue;
            }
            match v.iter_mut().find(|y| y.0 == edge) {
                Some(y) => {
                    y.1 |= bits;
                    if over > y.3 {
                        y.2 = brook;
                        y.3 = over;
                    }
                }
                None => v.push((edge, bits, brook, over)),
            }
        }
        v.sort();
        v
    }

    /// Close and open ways by the water now; tell the network if any
    /// changed.
    pub(crate) fn water_closures(&mut self) {
        if self.water_update_closed() {
            self.water_trips();
            self.network_changed();
        }
    }

    /// People already on their way when the water closes a way ahead of
    /// them (after the piece of road they are on): another way if there is
    /// one, else back where they set off from, to try again from there. With
    /// neither (between two closed ways, or newcomers on their way to their
    /// new home) they go on through it, and that is noted on their day.
    pub(crate) fn water_trips(&mut self) {
        use crate::construction::WalkFix;
        use crate::geo::{Graph, Mode};
        use crate::model::{Purpose, ResState};
        if self.graph.under_water.is_empty() {
            return;
        }
        let movers: Vec<ResidentId> = self
            .residents
            .iter()
            .filter(|r| matches!(r.state, ResState::Walking(_) | ResState::Driving(_)))
            .map(|r| r.id)
            .collect();
        if movers.is_empty() {
            return;
        }
        let mode = |drive: bool| if drive { Mode::Car } else { Mode::Walk };
        let mut g = self.graph.clone();
        let mut care_broken: Vec<HouseholdId> = Vec::new();
        for rid in movers {
            let blocked = |g: &Graph, e: EdgeId, drive: bool| g.flooded_for(e, mode(drive));
            let Some((e, fix)) = self.trip_fix(&mut g, rid, blocked, true) else {
                continue;
            };
            let drive = matches!(self.resident(rid).state, ResState::Driving(_));
            let why = self
                .flooded_reason(&[e], mode(drive))
                .unwrap_or_else(|| "the way ahead is under water".into());
            let new_in = self.resident(rid).plan_day == 0;
            let tick = self.tick;
            let (route, to, note, back) = match fix {
                Ok(WalkFix::Reroute(route, to)) => {
                    (route, to, format!("took another way: {why}"), None)
                }
                Ok(WalkFix::TurnBack(route, to)) if !new_in => (
                    route,
                    to,
                    format!("turned back: {why} and there is no other way"),
                    Some(Purpose::TurnedBack),
                ),
                _ => {
                    let note = format!("went on through: {why}, with no other way on or back");
                    self.log(format!("{rid} {note}"));
                    let r = &mut self.residents[rid.index()];
                    r.exception(tick, note.clone());
                    r.last_note = note;
                    continue;
                }
            };
            self.log(format!("{rid} {note}"));
            match self.redirect_trip(rid, route, to, note.clone(), back) {
                Some(h) => care_broken.push(h),
                None if back.is_some() => self.residents[rid.index()].exception(tick, note),
                None => {}
            }
        }
        care_broken.sort();
        care_broken.dedup();
        for h in care_broken {
            let t = self.tick;
            self.schedule(t, Event::Replan { household: h });
        }
    }

    /// Close and open ways by the water now (records, the graph's flooded
    /// ways). True if any changed.
    pub(crate) fn water_update_closed(&mut self) -> bool {
        let now = self.closures_now();
        let closed: Vec<(EdgeId, u8)> = now.iter().map(|x| (x.0, x.1)).collect();
        let t = self.tick;
        // Deepest so far on the open records.
        for c in self.water.closures.iter_mut().filter(|c| c.to.is_none()) {
            if let Some(x) = now.iter().find(|x| x.0 == c.edge && x.1 & c.bit != 0) {
                c.deepest_mm = c.deepest_mm.max(x.3);
            }
        }
        if closed == self.water.closed {
            return false;
        }
        let bits = [crate::geo::WATER_WALK, crate::geo::WATER_WHEELS];
        let old = std::mem::take(&mut self.water.closed);
        let had =
            |v: &[(EdgeId, u8)], e: EdgeId, bit: u8| v.iter().any(|x| x.0 == e && x.1 & bit != 0);
        // Opened.
        for &(e, ob) in &old {
            for bit in bits {
                if ob & bit != 0 && !had(&closed, e, bit) {
                    if let Some(c) = self
                        .water
                        .closures
                        .iter_mut()
                        .rev()
                        .find(|c| c.edge == e && c.bit == bit && c.to.is_none())
                    {
                        c.to = Some(t);
                    }
                    let label = self.graph.edge(e).label.clone();
                    self.log(format!(
                        "{label} open again to {} (the water is going down)",
                        who(bit)
                    ));
                }
            }
        }
        // Closed.
        for &(e, nb, brook, over) in &now {
            for bit in bits {
                if nb & bit != 0 && !had(&old, e, bit) {
                    self.water.closures.push(Closure {
                        edge: e,
                        bit,
                        brook,
                        from: t,
                        to: None,
                        deepest_mm: over,
                    });
                    let label = self.graph.edge(e).label.clone();
                    self.log(format!(
                        "{label} closed to {}: {} of water over it",
                        who(bit),
                        fmt_mm(over)
                    ));
                }
            }
        }
        self.water.closed = closed;
        self.refresh_closed_ways();
        true
    }

    /// After loading: the ways near the brooks, and the closures saved.
    pub(crate) fn water_after_load(&mut self) {
        self.water_exposures();
        self.refresh_closed_ways();
    }

    /// The reason a closed way gives, if it is the water.
    pub fn flooded_reason(&self, edges: &[EdgeId], mode: crate::geo::Mode) -> Option<String> {
        let e = edges.iter().find(|e| self.graph.flooded_for(**e, mode))?;
        let bit = crate::geo::water_bit(mode);
        let water = self
            .water
            .closed
            .binary_search_by_key(e, |x| x.0)
            .is_ok_and(|i| self.water.closed[i].1 & bit != 0);
        if !water {
            if let Some(why) = self.snowed_reason(*e) {
                return Some(why);
            }
        }
        Some(format!(
            "{} is under {} of water",
            self.graph.edge(*e).label,
            fmt_mm(self.water_over(*e))
        ))
    }

    /// Why a way shut for now is shut, when not by water: "Pump Lane is
    /// closed for Water main repair until 19:15".
    pub fn closed_reason(&self, edges: &[EdgeId]) -> String {
        edges
            .iter()
            .find_map(|e| {
                let ed = self.graph.edge(*e);
                let r = self.repairs.get(ed.closed_by?.index())?;
                Some(format!(
                    "{} is closed for {} until {}",
                    ed.label,
                    r.label,
                    ec_sim_core::time::fmt_hm(r.end)
                ))
            })
            .unwrap_or_else(|| "the way is closed".into())
    }

    /// How fast each brook runs, for the view's panel: "Mill Brook runs at
    /// 0.4 m/s".
    pub fn water_speed_lines(&self) -> Vec<String> {
        self.water
            .brooks
            .iter()
            .map(|b| {
                let v = b.channel_speed_mm_s();
                format!("{} runs at {}.{} m/s", b.name, v / 1000, (v % 1000) / 100)
            })
            .collect()
    }

    /// For the village panel.
    pub fn water_lines(&self) -> Vec<String> {
        let mut v = Vec::new();
        for b in &self.water.brooks {
            let state = if b.depth_mm > b.bank_mm {
                format!("over its banks by {}", fmt_m(b.depth_mm - b.bank_mm))
            } else {
                format!(
                    "{} below the top of its banks",
                    fmt_m(b.bank_mm - b.depth_mm)
                )
            };
            v.push(format!(
                "{}: {} deep, {} ({} litres a second)",
                b.name,
                fmt_m(b.depth_mm),
                state,
                b.flow_lps
            ));
        }
        if !self.water.brooks.is_empty() && !self.water.harm {
            v.push("Flood harm is off: nobody is stopped by the water".into());
        }
        v.extend(self.pond_lines());
        let mut seen = Vec::new();
        for &(e, bits) in &self.water.closed {
            let label = &self.graph.edge(e).label;
            if seen.contains(label) {
                continue;
            }
            seen.push(label.clone());
            let since = self
                .water
                .closures
                .iter()
                .filter(|c| c.edge == e && c.to.is_none())
                .map(|c| c.from)
                .min()
                .unwrap_or(self.tick);
            v.push(format!(
                "{label}: {} of water, closed to {} since {}",
                fmt_mm(self.water_over(e)),
                if bits & crate::geo::WATER_WHEELS != 0 {
                    "everyone"
                } else {
                    "people on foot"
                },
                fmt_hm(since)
            ));
        }
        v
    }

    pub(crate) fn water_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        for b in &self.water.brooks {
            if b.quick_ml < 0 || b.slow_ml < 0 || b.deep_ml < 0 || b.flow_lps < 0 {
                v.push(format!("{}: negative water", b.name));
            }
            if b.start_ml + b.in_ml - b.out_ml != b.held_ml() {
                v.push(format!("{}: water not accounted for", b.name));
            }
        }
        let now: Vec<(EdgeId, u8)> = self.closures_now().iter().map(|x| (x.0, x.1)).collect();
        if now != self.water.closed {
            v.push("closures by water out of step with the water".into());
        }
        if self.graph.under_water != self.closed_ways_now() {
            v.push("the network's flooded ways out of step with the water".into());
        }
        if !self.water.brooks.is_empty() {
            let last = self.water.last;
            let at = |t: Tick| {
                self.events
                    .range((t, 0)..=(t, u64::MAX))
                    .any(|(_, e)| matches!(e, Event::WaterStep { step } if *step * STEP == t))
            };
            let pending = at((last / STEP + 1) * STEP)
                || (last.is_multiple_of(STEP) && last == self.tick && at(last));
            if !pending {
                v.push("no water step to come".into());
            }
        }
        v
    }
}

fn who(bit: u8) -> &'static str {
    if bit == crate::geo::WATER_WALK {
        "people on foot"
    } else {
        "vehicles"
    }
}

/// "0.42 m".
pub fn fmt_m(mm: i64) -> String {
    format!("{}.{:02} m", mm / 1000, (mm % 1000).abs() / 10)
}

/// "18 cm" (or "8 mm").
pub fn fmt_mm(mm: i64) -> String {
    if mm >= 10 {
        format!("{} cm", mm / 10)
    } else {
        format!("{mm} mm")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn manning_rises_with_depth() {
        let q = |d| manning_lps(3_000, d, 2_000, N_CHANNEL);
        assert_eq!(q(0), 0);
        // 3 m wide, half a metre deep, 1 in 500: about 1.2 m3/s.
        assert!((1_150..=1_250).contains(&q(500)), "{}", q(500));
        let mut last = 0;
        for d in (10..3_000).step_by(10) {
            assert!(q(d) >= last);
            last = q(d);
        }
    }

    #[test]
    fn depth_is_the_least_that_carries_it() {
        let b = Brook {
            width_mm: 2_500,
            bank_mm: 600,
            meadow_mm: 20_000,
            fall_mm_per_km: 2_000,
            ..Default::default()
        };
        for q in [1, 50, 400, 2_000, 9_000] {
            let d = b.depth_for(q);
            assert!(b.flow_at(d) >= q);
            assert!(d == 0 || b.flow_at(d - 1) < q);
        }
        // Over the banks the meadow carries much more for each extra mm.
        let bf = b.bankfull_lps();
        assert!(b.flow_at(700) - bf > b.flow_at(600) - b.flow_at(500));
    }

    #[test]
    fn ground_rises_away_from_the_brook() {
        let b = Brook {
            width_mm: 2_500,
            bank_mm: 600,
            meadow_mm: 20_000,
            ..Default::default()
        };
        assert_eq!(b.ground_at(0), Some(0));
        assert_eq!(b.ground_at(1_250), Some(0));
        assert_eq!(b.ground_at(11_250), Some(700));
        assert_eq!(b.ground_at(21_250), Some(800));
        assert_eq!(b.ground_at(26_250), Some(1_200));
        assert_eq!(b.ground_at(b.valley_half_mm()), None);
    }
}
