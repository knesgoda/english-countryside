//! T-09 part 6: flood defences (SYS-13 part 4; T-09 G2).
//!
//! Water Lane (T-09 part 5) again, through the same winter storm: with no
//! defence, behind a flood wall tied into the valley side, behind the same
//! wall stopping short on the meadow, behind a low wall that a bigger
//! storm comes over, and with flood guards on its doors. Then a field of
//! wheat on Hazel Brook's meadow, with and without a flood bank, through a
//! spring flood. Prices, where defences can and cannot go, and who pays.

use crate::acceptance::Check;
use crate::brookside::{self, BROOK_X};
use crate::defences::*;
use crate::model::*;
use crate::t09e::{self, LaneWorld, LANE_X, STORM_DAY, STORM_HOURS};
use crate::water::{fmt_m, fmt_mm, Under, STEP};
use crate::weather::Sky;
use crate::works::{WorksMode, START_GRANT_P};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, TICKS_PER_HOUR};
use ec_sim_core::{PosMm, Tick};

pub const DEFENCES_NAME: &str = "t09-flood-defences";
pub const DEFENCES_VERSION: u32 = 1;
/// The wall's line on the bank top, east of the brook's middle (mm) ...
pub const WALL_X_MM: i64 = BROOK_X * 1000 + 1_600;
/// ... from this far south to this far north of the village street (m),
/// its arms running east to here, up the valley side (m).
pub const WALL_SOUTH_Y: i64 = -3;
pub const WALL_NORTH_Y: i64 = 90;
pub const TIE_X: i64 = 135;
/// The wall's height, and the low wall's.
pub const WALL_CREST_MM: u32 = 1_000;
pub const LOW_CREST_MM: u32 = 300;
/// The bigger storm, for the low wall (hours of heavy rain).
pub const BIG_STORM_HOURS: u64 = 120;
/// Each storm is watched to the start of this many days after its first.
pub const WATCH_DAYS: u64 = 6;
/// The field on the meadow, its bank, and the bank's height.
pub const FIELD: [(i64, i64); 4] = [(112, -92), (200, -92), (200, -200), (112, -200)];
pub const BANK: [(i64, i64); 4] = [(140, -86), (106, -86), (106, -206), (140, -206)];
pub const BANK_CREST_MM: u32 = 600;

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn money(p: i64) -> String {
    crate::works::pounds(p)
}

fn when(t: Tick) -> String {
    crate::farm::when(t)
}

/// The wall's line: tied into the valley side at both ends, or only the
/// stretch along the bank.
pub fn wall_line(tied: bool) -> Vec<PosMm> {
    let (s, n) = (WALL_SOUTH_Y * 1000, WALL_NORTH_Y * 1000);
    let along = [PosMm::new(WALL_X_MM, s, 0), PosMm::new(WALL_X_MM, n, 0)];
    if tied {
        vec![
            m(TIE_X, WALL_SOUTH_Y),
            along[0],
            along[1],
            m(TIE_X, WALL_NORTH_Y),
        ]
    } else {
        along.to_vec()
    }
}

pub fn wall(tied: bool, crest_mm: u32) -> Command {
    Command::BuildFloodDefence {
        kind: DefenceKind::Wall,
        points: wall_line(tied),
        crest_mm,
    }
}

/// Water Lane before the storm, public works as given.
pub fn lane(mode: WorksMode, grant_p: i64) -> LaneWorld {
    let mut l = t09e::lane_world();
    if mode != WorksMode::Off {
        l.w.submit(Command::SetPublicWorks { mode, grant_p })
            .expect("works");
    }
    l
}

/// Water Lane (the road)'s pieces.
fn lane_edges(w: &World) -> Vec<EdgeId> {
    let rid = w
        .roads
        .iter()
        .find(|r| !r.removed && r.a == m(LANE_X, 0))
        .map(|r| r.id);
    w.graph
        .edges
        .iter()
        .filter(|e| !e.removed && e.road.is_some() && e.road == rid)
        .map(|e| e.id)
        .collect()
}

fn ford_edges(w: &World) -> Vec<EdgeId> {
    let mut v: Vec<EdgeId> = w
        .water_ways
        .iter()
        .filter(|x| x.under == Under::Ford)
        .map(|x| x.edge)
        .collect();
    v.sort();
    v.dedup();
    v
}

fn corners(w: &World, b: BuildingId) -> [PosMm; 4] {
    let f = w
        .graph
        .footprints
        .iter()
        .find(|f| f.building == b)
        .expect("footprint");
    [
        f.min,
        PosMm::new(f.max.x, f.min.y, 0),
        f.max,
        PosMm::new(f.min.x, f.max.y, 0),
    ]
}

/// A storm on Water Lane, half hour by half hour.
#[derive(Clone, Debug, Default)]
pub struct StormRun {
    pub peak_mm: i64,
    pub peak_at: Tick,
    /// Places flooded: (place, water in, water out, deepest over the floor).
    pub flooded: Vec<(PlaceId, Tick, Option<Tick>, i64)>,
    /// The deepest water on the ground at Water Lane's buildings.
    pub lane_water_mm: i64,
    /// Half hours Water Lane (the road), and the ford, were closed.
    pub lane_closed: u32,
    pub ford_closed: u32,
    /// Half hours with the brook below a defence's level and water on the
    /// ground at a building behind it.
    pub behind_wet: u32,
    /// Water on the ground at the lane's buildings at the end.
    pub end_water_mm: i64,
    pub end_depth_mm: i64,
    /// The panel at the peak.
    pub peak_lines: Vec<String>,
}

pub fn storm_on(l: &mut LaneWorld, hours: u64) -> StormRun {
    let w = &mut l.w;
    let mut r = StormRun::default();
    let lane = lane_edges(w);
    let ford = ford_edges(w);
    let start = at(STORM_DAY, 0, 0);
    let stop = start + hours * TICKS_PER_HOUR;
    let end = at(STORM_DAY + WATCH_DAYS, 0, 0);
    w.run_until(start);
    w.submit(Command::HoldWeather {
        sky: Some(Sky::HeavyRain),
    })
    .expect("hold");
    let mut t = start;
    let mut held = true;
    while t < end {
        t += STEP;
        w.run_until(t);
        if held && t >= stop {
            w.submit(Command::HoldWeather { sky: None })
                .expect("let go");
            held = false;
        }
        let depth = w.water.brooks[0].depth_mm;
        let ground = l
            .buildings
            .iter()
            .flat_map(|b| corners(w, *b))
            .map(|c| w.water_at(c))
            .max()
            .unwrap_or(0);
        if depth > r.peak_mm {
            r.peak_mm = depth;
            r.peak_at = t;
            r.peak_lines = w.defence_lines();
        }
        r.lane_water_mm = r.lane_water_mm.max(ground);
        let closed = |e: &EdgeId| w.water.closed.iter().any(|(c, _)| c == e);
        if lane.iter().any(closed) {
            r.lane_closed += 1;
        }
        if ford.iter().any(closed) {
            r.ford_closed += 1;
        }
        let level = w
            .defences
            .standing()
            .filter_map(|(_, d)| d.reach(0).map(|x| x.level_mm))
            .max();
        if level.is_some_and(|lv| depth <= lv && lv >= x_top_of(w)) && ground > 0 {
            r.behind_wet += 1;
        }
    }
    r.flooded = w
        .damage
        .wet
        .iter()
        .filter(|x| l.buildings.contains(&x.building))
        .map(|x| (x.place, x.water_in, x.water_out, x.deepest_mm))
        .collect();
    r.end_water_mm = l
        .buildings
        .iter()
        .flat_map(|b| corners(&l.w, *b))
        .map(|c| l.w.water_at(c))
        .max()
        .unwrap_or(0);
    r.end_depth_mm = l.w.water.brooks[0].depth_mm;
    r
}

/// The top of the lowest standing defence (so a wall that only stops
/// short is not counted as holding).
fn x_top_of(w: &World) -> i64 {
    w.defences
        .standing()
        .filter_map(|(_, d)| d.reach(0).map(|x| x.top_mm))
        .min()
        .unwrap_or(i64::MAX)
}

/// Brookside with a farmyard and a field of wheat on the meadow, the
/// weather on.
pub fn field_world(bank: bool) -> (World, usize) {
    let p = brookside::village();
    let mut w = p.w;
    w.run_until(at(p.day, 0, 0));
    w.submit(Command::SetWeather { on: true }).expect("weather");
    let (fx, fy) = crate::t09c::FARMYARD_FRONT;
    w.submit(Command::PlaceBuilding {
        def: "ec.farmyard".into(),
        front: m(fx, fy),
        rot: 2,
    })
    .expect("farmyard");
    let farm = w
        .places
        .iter()
        .rev()
        .find(|p| p.kind == PlaceKind::Farm)
        .expect("farm")
        .id;
    w.submit(Command::AddField {
        name: "Long Meadow".into(),
        corners: FIELD.iter().map(|c| m(c.0, c.1)).collect(),
        farm,
    })
    .expect("field");
    if bank {
        w.submit(bank_command()).expect("bank");
    }
    let fi = w.farm.fields.len() - 1;
    (w, fi)
}

pub fn bank_command() -> Command {
    Command::BuildFloodDefence {
        kind: DefenceKind::Bank,
        points: BANK.iter().map(|c| m(c.0, c.1)).collect(),
        crest_mm: BANK_CREST_MM,
    }
}

/// The spring flood on the field (T-09 part 3's): heavy rain held on
/// spring day 3 of year 2, watched for three days.
pub fn spring_flood(w: &mut World) -> i64 {
    use crate::t09c::{FLOOD_DAY, FLOOD_HOURS};
    w.run_until(at(FLOOD_DAY, 0, 0));
    w.submit(Command::HoldWeather {
        sky: Some(Sky::HeavyRain),
    })
    .expect("hold");
    w.run_until(at(FLOOD_DAY, FLOOD_HOURS, 0));
    w.submit(Command::HoldWeather { sky: None }).expect("go");
    let mut deepest = 0;
    let mut t = w.tick;
    while t < at(FLOOD_DAY + 3, 0, 0) {
        t += STEP;
        w.run_until(t);
        deepest = deepest.max(w.water.brooks[0].depth_mm);
    }
    deepest
}

pub struct DefencesReport {
    pub checks: Vec<Check>,
    pub prices: Vec<(String, i64)>,
    pub runs: Vec<(String, StormRun)>,
    pub hash: u64,
    pub storm_save: String,
    /// Water Lane behind the wall at the storm's peak.
    pub peak_save: String,
}

impl DefencesReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

fn names(w: &World, v: &[(PlaceId, Tick, Option<Tick>, i64)]) -> String {
    if v.is_empty() {
        return "none".into();
    }
    v.iter()
        .map(|(p, i, _, d)| {
            format!(
                "{} in at {} ({} over the floor)",
                w.place(*p).name,
                when(*i),
                fmt_mm(*d)
            )
        })
        .collect::<Vec<_>>()
        .join("; ")
}

pub fn run() -> DefencesReport {
    let mut checks = Vec::new();
    let mut runs: Vec<(String, StormRun)> = Vec::new();

    // 1. Prices.
    let wall1 = defence_price_p(DefenceKind::Wall, 1_000, 100_000);
    let wall15 = defence_price_p(DefenceKind::Wall, 1_500, 100_000);
    let bank1 = defence_price_p(DefenceKind::Bank, 1_000, 100_000);
    let bank2 = defence_price_p(DefenceKind::Bank, 2_000, 100_000);
    let guards = guards_price_p();
    let mut rising = true;
    for crest in [300, 1_000, 2_000, 3_000] {
        let mut last = 0;
        for len in (1..=400).map(|k| k * 5_000) {
            let p = defence_price_p(DefenceKind::Bank, crest, len);
            rising &= p >= last;
            last = p;
        }
    }
    let prices = vec![
        ("flood wall, 1.0 m high, 100 m".to_string(), wall1),
        ("flood wall, 1.5 m high, 100 m".to_string(), wall15),
        (
            format!(
                "flood bank, 1.0 m high, 100 m ({} m\u{b3})",
                bank_m3(1_000, 100_000)
            ),
            bank1,
        ),
        (
            format!(
                "flood bank, 2.0 m high, 100 m ({} m\u{b3})",
                bank_m3(2_000, 100_000)
            ),
            bank2,
        ),
        ("flood guards, one ground floor".to_string(), guards),
    ];
    let cpi = |p: i64| crate::eras::buys_in_base(p, PRICE_YEAR);
    let want_bank1 = cpi(500 * 18_800 + 100 * 9_400);
    checks.push(check(
        "Prices follow the Environment Agency's unit costs, in 2026 money",
        wall1 == cpi(100 * WALL_LOW_P_PER_M)
            && wall15 == cpi(100 * WALL_HIGH_P_PER_M)
            && bank1 == want_bank1
            && bank_m3(2_000, 1_000) == 18
            && rising
            && guards == crate::eras::buys_in_base(GUARDS_P, GUARDS_YEAR),
        format!(
            "2010 prices brought to 2026 by the CPI (x{:.3}): a wall under 1.2 m £1,419 a metre in 2010 = {} for 100 m; 1.2 to 2.1 m £2,905 = {}; a bank £188 a m\u{b3} for its first 500 m\u{b3}, £94 for the next 4,500: 1.0 m high, 100 m long holds {} m\u{b3} = {} (a 2 m bank holds 18 m\u{b3} a metre, the guide's average); taken band by band, a longer bank never costs less (checked 5 m to 2 km at four heights); flood guards £1,960 a home in 2008 = {} now",
            crate::eras::cpi_x10(2026).unwrap() as f64 / crate::eras::cpi_x10(2010).unwrap() as f64,
            money(wall1),
            money(wall15),
            bank_m3(1_000, 100_000),
            money(bank1),
            money(guards)
        ),
    ));

    // 2. Where a defence can go.
    let base = lane(WorksMode::Off, 0);
    let mut refusals: Vec<String> = Vec::new();
    let mut tw = base.w.clone();
    let refused = |w: &mut World, label: &str, c: Command, want: &str| -> (bool, String) {
        match w.submit(c) {
            Err(e) => (e.contains(want), format!("{label}: \"{e}\"")),
            Ok(m) => (false, format!("{label}: built ({m})")),
        }
    };
    let wall_cmd = |pts: Vec<PosMm>, crest: u32| Command::BuildFloodDefence {
        kind: DefenceKind::Wall,
        points: pts,
        crest_mm: crest,
    };
    let mut ok_where = true;
    let mut note = |x: (bool, String)| {
        ok_where &= x.0;
        refusals.push(x.1);
    };
    note(refused(
        &mut tw,
        "across the brook",
        wall_cmd(vec![m(90, 20), m(110, 20)], 1_000),
        "would cross Hazel Brook",
    ));
    note(refused(
        &mut tw,
        "a bank on the bank top by the shop",
        Command::BuildFloodDefence {
            kind: DefenceKind::Bank,
            points: wall_line(true),
            crest_mm: WALL_CREST_MM,
        },
        "too close to Hazel Brook",
    ));
    note(refused(
        &mut tw,
        "a wall through the shop",
        wall_cmd(vec![m(108, 50), m(108, 60)], 1_000),
        "would run through Village shop 3",
    ));
    note(refused(
        &mut tw,
        "a wall up on the plain",
        wall_cmd(vec![m(200, 10), m(210, 10)], 1_000),
        "too far from any brook",
    ));
    note(refused(
        &mut tw,
        "a wall 2.5 m high",
        wall(true, 2_500),
        "stands 0.30 m to 2.10 m high",
    ));
    let built = tw.submit(wall(true, WALL_CREST_MM));
    note((
        built
            .as_ref()
            .is_ok_and(|m| m.contains("flood gates where it crosses")),
        format!(
            "the wall on the bank top, tied in: {}",
            built.clone().unwrap_or_else(|e| e)
        ),
    ));
    note(refused(
        &mut tw,
        "a cottage on the wall",
        Command::PlaceBuilding {
            def: "ec.cottage".into(),
            front: m(130, WALL_NORTH_Y),
            rot: 1,
        },
        "would stand on Flood wall 1",
    ));
    let (mut fw, _) = field_world(false);
    note(refused(
        &mut fw,
        "a bank through the field",
        Command::BuildFloodDefence {
            kind: DefenceKind::Bank,
            points: vec![m(118, -60), m(118, -230)],
            crest_mm: 600,
        },
        "would run through Long Meadow",
    ));
    checks.push(check(
        "Defences stand on the ground, clear of the brook, buildings and fields",
        ok_where,
        refusals.join("; "),
    ));

    // 3. Who pays.
    let price = World::defence_what(&tw.defences.list[0]);
    let wall_p = defence_price_p(
        DefenceKind::Wall,
        WALL_CREST_MM as i64,
        tw.defences.list[0].length_mm(),
    );
    let mut poor = lane(WorksMode::Management, 0);
    let poor_had = poor.w.balance(Account::Parish);
    let poor_r = poor.w.submit(wall(true, WALL_CREST_MM));
    let mut rich = lane(WorksMode::Management, START_GRANT_P);
    let rich_had = rich.w.balance(Account::Parish);
    let rich_r = rich.w.submit(wall(true, WALL_CREST_MM));
    let rich_paid = rich_had - rich.w.balance(Account::Parish);
    let mut cre = lane(WorksMode::Creative, 0);
    let cre_had = cre.w.balance(Account::Parish);
    cre.w
        .submit(wall(true, WALL_CREST_MM))
        .expect("creative wall");
    checks.push(check(
        "Built as public works: the parish pays, or it is refused before anything is built",
        poor_r.as_ref().is_err_and(|e| e.contains("cannot afford"))
            && poor.w.defences.list.is_empty()
            && poor.w.balance(Account::Parish) == poor_had
            && rich_r.is_ok()
            && rich_paid == wall_p
            && rich.w.defences.list[0].price_p == wall_p
            && cre.w.balance(Account::Parish) == cre_had
            && cre.w.works.total.subsidy_p == wall_p
            && tw.defences.list[0].price_p == 0,
        format!(
            "{price}: {}. Management with {} in the parish account: \"{}\"; nothing built, nothing paid. With the county's start-up grant ({}): built, the parish paid {}. Creative: the subsidy paid {}. Works off: built free",
            money(wall_p),
            money(poor_had),
            poor_r.clone().err().unwrap_or_default(),
            money(rich_had),
            money(rich_paid),
            money(cre.w.works.total.subsidy_p)
        ),
    ));

    // 4 and 5. The storm without and behind the tied wall.
    let mut none = base.clone();
    let r_none = storm_on(&mut none, STORM_HOURS);
    let mut walled = base.clone();
    let wall_msg = walled.w.submit(wall(true, WALL_CREST_MM)).expect("wall");
    let r_wall = storm_on(&mut walled, STORM_HOURS);
    let held = walled.w.defences.list[0].deepest_held_mm;
    checks.push(check(
        "Behind a wall tied into the valley side, Water Lane stays dry through the storm",
        r_none.flooded.len() == 5
            && r_wall.flooded.is_empty()
            && r_wall.lane_water_mm == 0
            && held > 0
            && walled.w.defences.over.is_empty()
            && r_wall.peak_mm == r_none.peak_mm,
        format!(
            "Without it the storm (Hazel Brook to {}) stood {} deep at the lane's buildings and flooded {}: {}. {wall_msg}. With it the brook rose the same and stood against the wall up to {} deep; no water on the ground at any of the lane's buildings, nothing flooded",
            fmt_m(r_none.peak_mm),
            fmt_mm(r_none.lane_water_mm),
            r_none.flooded.len(),
            names(&none.w, &r_none.flooded),
            fmt_mm(held)
        ),
    ));
    checks.push(check(
        "Water Lane stays open behind the wall; the ford outside it still closes",
        r_none.lane_closed > 0 && r_wall.lane_closed == 0 && r_wall.ford_closed > 0,
        format!(
            "Water Lane (the road) closed for {} half hours without the wall, none with it; the village street through the ford, on the brook's side of the wall, closed for {} half hours either way ({} without)",
            r_none.lane_closed, r_wall.ford_closed, r_none.ford_closed
        ),
    ));

    // 6. Stopping short.
    let mut short = base.clone();
    let short_msg = short
        .w
        .submit(wall(false, WALL_CREST_MM))
        .expect("short wall");
    let r_short = storm_on(&mut short, STORM_HOURS);
    let sr = short.w.defences.list[0].reaches[0].clone();
    let round = short.w.defences.over.first().cloned();
    checks.push(check(
        "A wall that stops short on the meadow holds nothing once the water is round its ends",
        sr.level_mm < sr.top_mm
            && round.as_ref().is_some_and(|o| o.round_end)
            && r_short.flooded.len() == r_none.flooded.len()
            && short_msg.contains("tie them into higher ground"),
        format!(
            "The same wall along the bank only, its ends on the meadow: its top stands at {} but its ends on ground at {}, so it holds the brook to {}. \"{short_msg}\". The brook came round its end at {} and {} places flooded, as without it",
            fmt_m(sr.top_mm),
            fmt_m(sr.level_mm),
            fmt_m(sr.level_mm),
            round.map(|o| when(o.from)).unwrap_or_default(),
            r_short.flooded.len()
        ),
    ));

    // 7. Over the top.
    let mut big_none = base.clone();
    let r_big_none = storm_on(&mut big_none, BIG_STORM_HOURS);
    let mut low = base.clone();
    low.w.submit(wall(true, LOW_CREST_MM)).expect("low wall");
    let r_low = storm_on(&mut low, BIG_STORM_HOURS);
    let lr = low.w.defences.list[0].reaches[0].clone();
    let over = low.w.defences.over.clone();
    // The first water in, and the last out (None: still in at the end).
    let first_in = |r: &StormRun| r.flooded.iter().map(|x| x.1).min();
    let last_out = |r: &StormRun| -> Option<Option<Tick>> {
        if r.flooded.is_empty() {
            return None;
        }
        Some(if r.flooded.iter().any(|x| x.2.is_none()) {
            None
        } else {
            r.flooded.iter().filter_map(|x| x.2).max()
        })
    };
    let out_text = |o: Option<Option<Tick>>| match o {
        Some(Some(t)) => format!("out by {}", when(t)),
        Some(None) => "still in at the end of the watch".to_string(),
        None => "none in".to_string(),
    };
    let (in_none, in_low) = (first_in(&r_big_none), first_in(&r_low));
    let (out_none, out_low) = (last_out(&r_big_none), last_out(&r_low));
    let earlier = match (out_low, out_none) {
        (Some(Some(a)), Some(Some(b))) => a <= b,
        (Some(Some(_)), Some(None)) => true,
        _ => false,
    };
    checks.push(check(
        "A bigger storm comes over a low wall: the land behind floods later, drains as the brook falls, and nothing is left standing",
        over.len() == 1
            && !over[0].round_end
            && over[0].to.is_some()
            && !r_low.flooded.is_empty()
            && matches!((in_none, in_low), (Some(a), Some(b)) if b > a)
            && earlier
            && r_low.behind_wet == 0
            && r_low.end_water_mm == 0,
        format!(
            "{} hours of heavy rain took Hazel Brook to {}. A wall 0.30 m high holds it to {}: the brook came over from {} to {} (at most {} over) and {} places flooded behind it, the first at {} (with no wall: {}), the water {} (with no wall: {}). Whenever the brook stood below the wall's top no water stood behind it; at the end the brook was {} deep and the ground behind the wall dry ({} at the lane's buildings with no wall)",
            BIG_STORM_HOURS,
            fmt_m(r_low.peak_mm),
            fmt_m(lr.level_mm),
            when(over[0].from),
            over[0].to.map(when).unwrap_or_default(),
            fmt_mm(over[0].deepest_mm),
            r_low.flooded.len(),
            in_low.map(when).unwrap_or_default(),
            in_none.map(when).unwrap_or_default(),
            out_text(out_low),
            out_text(out_none),
            fmt_m(r_low.end_depth_mm),
            fmt_mm(r_big_none.end_water_mm)
        ),
    ));

    // 8. Flood guards.
    let mut guarded = lane(WorksMode::Creative, 0);
    let mut fitted = Vec::new();
    for b in guarded.buildings.clone() {
        if let Ok(m) = guarded.w.submit(Command::FitFloodGuards { building: b }) {
            fitted.push(m);
        }
    }
    let gp = guarded.w.works.total.subsidy_p;
    let n_guard = guarded.w.defences.guards.len() as i64;
    let r_guard = storm_on(&mut guarded, STORM_HOURS);
    checks.push(check(
        "Flood guards keep shallow water out of the lane's ground floors",
        r_guard.flooded.is_empty()
            && r_guard.lane_water_mm == r_none.lane_water_mm
            && r_guard.lane_water_mm <= GUARD_MM
            && gp == n_guard * guards
            && n_guard == 7,
        format!(
            "Door guards and airbrick covers on all {n_guard} ground floors of Water Lane ({} in all, {} each, paid by the Creative subsidy): the same {} of water stood against the walls and none got in (the guards keep out {}; deeper, water comes over them: tests/defences.rs). {}",
            money(gp),
            money(guards),
            fmt_mm(r_guard.lane_water_mm),
            fmt_m(GUARD_MM),
            fitted.first().cloned().unwrap_or_default()
        ),
    ));

    // 9. A field behind a bank.
    let (mut open, fi) = field_world(false);
    let (mut banked, _) = field_world(true);
    let d_open = spring_flood(&mut open);
    let d_bank = spring_flood(&mut banked);
    let dead_open = open.farm.fields[fi].dead.len();
    let dead_bank = banked.farm.fields[fi].dead.len();
    let bank = banked.defences.list[0].clone();
    checks.push(check(
        "A flood bank keeps a spring flood off a field of wheat",
        dead_open > 0 && dead_bank == 0 && d_open == d_bank && bank.deepest_held_mm > 0,
        format!(
            "Long Meadow (wheat, {:.2} ha, its west end on the meadow) through T-09's spring flood (Hazel Brook to {}): with no bank {} of its 10 m squares drowned ({:.2} ha lost); behind {} ({}, holds the brook to {}) none, the water held back up to {} deep",
            open.farm.fields[fi].area_m2 as f64 / 10_000.0,
            fmt_m(d_open),
            dead_open,
            dead_open as f64 / 100.0,
            World::defence_what(&bank),
            money(defence_price_p(DefenceKind::Bank, bank.crest_mm, bank.length_mm())),
            fmt_m(bank.reaches[0].level_mm),
            fmt_mm(bank.deepest_held_mm)
        ),
    ));

    // 10. The panel.
    checks.push(check(
        "The village panel says what each defence holds and what it is doing",
        r_wall
            .peak_lines
            .first()
            .is_some_and(|l| l.contains("holds Hazel Brook") && l.contains("holding back")),
        format!(
            "At the storm's peak: \"{}\"",
            r_wall.peak_lines.join("\"; \"")
        ),
    ));

    // 11. Saved and loaded mid-storm.
    let mut a = base.clone();
    a.w.submit(wall(true, LOW_CREST_MM)).expect("wall");
    let mid = at(STORM_DAY + 2, 12, 0);
    let mut b = a.clone();
    storm_on(&mut a, BIG_STORM_HOURS);
    // The same, saved and loaded part way.
    b.w.run_until(at(STORM_DAY, 0, 0));
    b.w.submit(Command::HoldWeather {
        sky: Some(Sky::HeavyRain),
    })
    .expect("hold");
    b.w.run_until(mid);
    let storm_save = b.w.save_string();
    let mut c = World::load_string(&storm_save).expect("load");
    let stop = at(STORM_DAY, 0, 0) + BIG_STORM_HOURS * TICKS_PER_HOUR;
    for x in [&mut b.w, &mut c] {
        let mut t = mid;
        let end = at(STORM_DAY + WATCH_DAYS, 0, 0);
        let mut held = true;
        while t < end {
            t += STEP;
            x.run_until(t);
            if held && t >= stop {
                x.submit(Command::HoldWeather { sky: None }).expect("go");
                held = false;
            }
        }
    }
    let same = a.w.state_hash() == b.w.state_hash() && b.w.state_hash() == c.state_hash();
    checks.push(check(
        "Same storm, same result; a run split by a save mid-storm gives the same",
        same && storm_save.contains("defences") && c.defences == b.w.defences,
        format!(
            "Saved at {} with the brook over the low wall's top: the defences chunk holds the walls, their reaches and the overtopping; three runs end with hash {:016x}",
            when(mid),
            a.w.state_hash()
        ),
    ));

    // 12. Off by default.
    let plain = t09e::lane_world();
    let save = plain.w.save_string();
    checks.push(check(
        "No defences, nothing saved: every earlier world is unchanged",
        !save.contains("\ndefences") && plain.w.defences == Default::default(),
        "A world with no defence and no flood guards saves no defences chunk and runs as before (every earlier report's hashes are checked against the main branch)",
    ));

    // 13. Invariants.
    let mut broken = Vec::new();
    for w in [&walled.w, &short.w, &low.w, &guarded.w, &banked, &open] {
        broken.extend(w.check_invariants());
    }
    checks.push(check(
        "Invariants hold",
        broken.is_empty(),
        if broken.is_empty() {
            "No violations at the end of any run (people, money, stock, flooding and defence records)".to_string()
        } else {
            broken.into_iter().take(5).collect::<Vec<_>>().join("; ")
        },
    ));

    // Water Lane behind the wall at the peak, for a look.
    let mut look = base.clone();
    look.w.submit(wall(true, WALL_CREST_MM)).expect("wall");
    look.w.run_until(at(STORM_DAY, 0, 0));
    look.w
        .submit(Command::HoldWeather {
            sky: Some(Sky::HeavyRain),
        })
        .expect("hold");
    look.w
        .run_until(at(STORM_DAY, 0, 0) + STORM_HOURS * TICKS_PER_HOUR);
    look.w
        .submit(Command::HoldWeather { sky: None })
        .expect("go");
    look.w.run_until(r_none.peak_at);
    let peak_save = look.w.save_string();
    runs.push(("no defence".into(), r_none));
    runs.push(("wall 1.0 m, tied in".into(), r_wall));
    runs.push(("wall 1.0 m, stopping short".into(), r_short));
    runs.push(("flood guards".into(), r_guard));
    runs.push((format!("no defence, {BIG_STORM_HOURS} h storm"), r_big_none));
    runs.push((
        format!("wall 0.3 m, tied in, {BIG_STORM_HOURS} h storm"),
        r_low,
    ));
    DefencesReport {
        checks,
        prices,
        runs,
        hash: a.w.state_hash(),
        storm_save,
        peak_save,
    }
}

pub fn markdown(rep: &DefencesReport, build: &str, wall: &str) -> String {
    let mut md = String::new();
    md.push_str(&format!(
        "# Section 29: flood defences ({DEFENCES_NAME} v{DEFENCES_VERSION})\n\n"
    ));
    md.push_str(&format!("Build: {build}. Wall time: {wall}.\n\n"));
    md.push_str("SYS-13 part 4, T-09 part 6: \"manage or mitigate with drainage and flood defenses\". Flood walls and banks drawn on the ground hold a brook back to their top (or to the ground at an open end, where the water goes round); flood guards keep shallow water out of a ground floor. Run it: `cargo run --release -p ec_headless -- defences`.\n\n");
    let passed = rep.checks.iter().filter(|c| c.pass).count();
    md.push_str(&format!("## Checks: {passed} of {}\n\n", rep.checks.len()));
    for c in &rep.checks {
        md.push_str(&format!(
            "- **{}** {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    md.push_str("\n## Prices (2026 money)\n\n| What | Price |\n|---|---|\n");
    for (what, p) in &rep.prices {
        md.push_str(&format!("| {what} | {} |\n", money(*p)));
    }
    md.push_str("\n## Water Lane's storms\n\n| Run | Brook's peak | Deepest at the lane's buildings | Places flooded | Water Lane closed (half hours) | Ford closed (half hours) |\n|---|---|---|---|---|---|\n");
    for (name, r) in &rep.runs {
        md.push_str(&format!(
            "| {name} | {} | {} | {} | {} | {} |\n",
            fmt_m(r.peak_mm),
            fmt_mm(r.lane_water_mm),
            r.flooded.len(),
            r.lane_closed,
            r.ford_closed
        ));
    }
    md.push_str(&format!(
        "\nState hash (low wall, big storm): {:016x}\n",
        rep.hash
    ));
    md
}
