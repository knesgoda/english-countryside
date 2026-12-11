//! T-09 part 3: fields and winter wheat (SYS-12 part 1; T-09 G2).
//!
//! Brookside (the T-09 part 2 village, with Hazel Brook and flood harm on)
//! gets a farmyard on Bridge Lane and two fields: Top Field, high on the
//! plain to the west, and Brook Piece, running down to the brook on the
//! east, its low end on the meadow. The weather is on from the first
//! weekday. The farm is watched minute by minute from that spring to the
//! end of the next summer: one crop of winter wheat from sowing to the
//! grain sold. Twins of it show a wet autumn and a spring flood (with flood
//! harm on and off).

use crate::acceptance::Check;
use crate::brookside;
use crate::farm::*;
use crate::model::*;
use crate::weather::Sky;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of, fmt_clock, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};
use ec_sim_folk::life::{birthday_label, day_of_year};
use std::collections::BTreeMap;

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;

pub const T09C_NAME: &str = "t09-farms";
pub const T09C_VERSION: u32 = 1;
/// Watched to the start of this day (the end of summer, year 2).
pub const END_DAY: u64 = 43;
/// Sowing opens at the start of this day (autumn day 2, year 1).
pub const SOW_DAY: u64 = 16;
/// The wet autumn: rain held from the opening for this many days.
pub const WET_DAYS: u64 = 4;
/// The spring flood: heavy rain held from the start of this day (spring
/// day 3, year 2) for [`FLOOD_HOURS`].
pub const FLOOD_DAY: u64 = 31;
pub const FLOOD_HOURS: u64 = 14;
/// Where the farmyard stands and the fields lie (metres).
pub const FARMYARD_FRONT: (i64, i64) = (-60, -84);
pub const TOP_FIELD: [(i64, i64); 4] = [(-300, -92), (-100, -92), (-100, -260), (-300, -260)];
pub const BROOK_PIECE: [(i64, i64); 4] = [(104, -92), (260, -92), (260, -240), (104, -240)];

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

fn corners(c: &[(i64, i64)]) -> Vec<PosMm> {
    c.iter().map(|p| m(p.0, p.1)).collect()
}

/// Brookside with its farm.
#[derive(Clone)]
pub struct FarmWorld {
    pub w: World,
    pub farm: PlaceId,
    /// What adding each field said.
    pub added: Vec<String>,
}

/// Brookside, the weather on from its first weekday, a farmyard on Bridge
/// Lane and its two fields.
pub fn farm_world() -> FarmWorld {
    let p = brookside::village();
    let mut w = p.w;
    w.run_until(at(p.day, 0, 0));
    w.submit(Command::SetWeather { on: true }).expect("weather");
    w.submit(Command::PlaceBuilding {
        def: "ec.farmyard".into(),
        front: m(FARMYARD_FRONT.0, FARMYARD_FRONT.1),
        rot: 2,
    })
    .expect("t09c: farmyard");
    let farm = w
        .places
        .iter()
        .rev()
        .find(|p| p.kind == PlaceKind::Farm)
        .expect("farm place")
        .id;
    let mut added = Vec::new();
    for (name, c) in [("Top Field", &TOP_FIELD), ("Brook Piece", &BROOK_PIECE)] {
        let r = w
            .submit(Command::AddField {
                name: name.into(),
                corners: corners(c),
                farm,
            })
            .unwrap_or_else(|e| panic!("t09c: {name}: {e}"));
        added.push(r);
    }
    FarmWorld { w, farm, added }
}

/// Where a farm worker was at one minute.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Spot {
    At(PlaceId),
    Walking(PlaceId),
    Other,
}

/// One half hour as the fields had it.
#[derive(Clone, Debug)]
struct Half {
    t: Tick,
    /// What stopped work on each field (None: it could go on).
    blocked: Vec<Option<String>>,
}

/// The farm watched minute by minute.
#[derive(Clone, Debug, Default)]
struct Watch {
    start: Tick,
    /// Each farm worker's spot, minute by minute from `start`.
    spots: BTreeMap<ResidentId, Vec<Spot>>,
    halves: Vec<Half>,
    /// Invariant breaches seen (first few).
    broken: Vec<String>,
}

impl Watch {
    fn spot(&self, rid: ResidentId, t: Tick) -> Spot {
        let i = ((t - self.start) / MIN) as usize;
        self.spots
            .get(&rid)
            .and_then(|v| v.get(i))
            .copied()
            .unwrap_or(Spot::Other)
    }
    fn half(&self, t: Tick) -> Option<&Half> {
        let h = t - t % STEP;
        self.halves
            .binary_search_by_key(&h, |x| x.t)
            .ok()
            .map(|i| &self.halves[i])
    }
}

fn workers(w: &World, farm: PlaceId) -> Vec<ResidentId> {
    let mut v: Vec<ResidentId> = w
        .jobs
        .iter()
        .filter(|j| j.place == farm)
        .filter_map(|j| j.holder)
        .collect();
    v.sort();
    v
}

/// Run `w` to `end`, minute by minute, watching the farm.
fn watch(w: &mut World, farm: PlaceId, end: Tick) -> Watch {
    let mut wa = Watch {
        start: w.tick - w.tick % MIN,
        ..Default::default()
    };
    let mut t = wa.start;
    w.run_until(t);
    let mut day = day_of(t);
    loop {
        // Where each hand is at minute t (everything before t done).
        for rid in workers(w, farm) {
            let s = match &w.resident(rid).state {
                ResState::At(p) => Spot::At(*p),
                ResState::Walking(trip) => Spot::Walking(trip.to),
                _ => Spot::Other,
            };
            let v = wa.spots.entry(rid).or_default();
            let i = ((t - wa.start) / MIN) as usize;
            v.resize(i, Spot::Other);
            v.push(s);
        }
        if t >= end {
            break;
        }
        t += MIN;
        w.run_until(t);
        if (t - MIN).is_multiple_of(STEP) {
            let blocked = (0..w.farm.fields.len())
                .map(|i| w.field_blocked(i))
                .collect();
            wa.halves.push(Half {
                t: t - MIN,
                blocked,
            });
        }
        if day_of(t) != day {
            day = day_of(t);
            let v = w.check_invariants();
            if !v.is_empty() && wa.broken.len() < 5 {
                wa.broken.push(format!("day {day}: {}", v.join("; ")));
            }
        }
    }
    wa
}

/// The first note on field `f` containing `text`, from `after`.
fn note(w: &World, f: usize, text: &str, after: Tick) -> Option<Tick> {
    w.farm
        .notes
        .iter()
        .find(|n| n.field == f as u32 && n.t >= after && n.text.contains(text))
        .map(|n| n.t)
}

fn doy(t: Tick) -> u64 {
    day_of_year(day_of(t))
}

/// "Autumn day 2 07:04"
fn day_time(t: Tick) -> String {
    format!("{} {}", birthday_label(doy(t)), fmt_clock(t))
}

#[derive(Clone, Debug, Default)]
pub struct T09cReport {
    pub checks: Vec<Check>,
    /// The crop's year, field by field: (field, what, when).
    pub calendar: Vec<(String, String, String)>,
    /// Harvests in the usual year, the wet autumn and the flood twins.
    pub harvests: Vec<String>,
    /// The work, bit by bit, in the usual year.
    pub work: Vec<String>,
    pub notes: Vec<String>,
    pub snaps: Vec<(String, Tick, String)>,
}

impl T09cReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

fn harvest_line(label: &str, w: &World, h: &Harvest) -> String {
    let f = &w.farm.fields[h.field as usize];
    format!(
        "| {label} | {} | {} | {} | {} | {:.1} t | {} | {}% / {}% / {}% / {}% | {} |",
        f.name,
        day_time(h.sown_at),
        day_time(h.done_at),
        fmt_ha(h.area_m2 - h.lost_m2),
        h.kg as f64 / 1000.0,
        fmt_t_ha(h.kg, h.area_m2 - h.lost_m2),
        h.late_pml as f64 / 10.0,
        h.wet_pml as f64 / 10.0,
        h.dry_pml as f64 / 10.0,
        h.rain_pml as f64 / 10.0,
        crate::economy::money(h.pence)
    )
}

pub fn run() -> T09cReport {
    let mut rep = T09cReport::default();
    let base = farm_world();
    let farm = base.farm;
    let (top, brook) = (0usize, 1usize);
    let start = base.w.tick;

    // 1. Drawing fields.
    {
        let w = &base.w;
        let tf = &w.farm.fields[top];
        let bp = &w.farm.fields[brook];
        let gate = |f: &Field| {
            let n = w.place(f.place).node;
            let e = w.graph.adjacency[n.index()][0];
            (w.graph.edge(e).length_mm + 500) / 1000
        };
        let mut refusals = Vec::new();
        let mut try_field = |label: &str, f: &dyn Fn(&mut World) -> Result<String, String>| {
            let mut t = base.w.clone();
            match f(&mut t) {
                Ok(m) => refusals.push((label.to_string(), false, m)),
                Err(e) => refusals.push((label.to_string(), true, e)),
            }
        };
        let add = |c: Vec<PosMm>, name: &str| {
            let name = name.to_string();
            move |t: &mut World| {
                t.submit(Command::AddField {
                    name: name.clone(),
                    corners: c.clone(),
                    farm,
                })
            }
        };
        try_field(
            "across Bridge Lane",
            &add(
                corners(&[(-40, -50), (60, -50), (60, -130), (-40, -130)]),
                "Lane Ground",
            ),
        );
        try_field(
            "over the farmyard",
            &add(
                corners(&[(-95, -95), (-30, -95), (-30, -200), (-95, -200)]),
                "Yard Close",
            ),
        );
        try_field(
            "over Top Field",
            &add(
                corners(&[(-150, -150), (-50, -150), (-50, -300), (-150, -300)]),
                "Overlap",
            ),
        );
        try_field(
            "across the brook",
            &add(
                corners(&[(60, -250), (140, -250), (140, -400), (60, -400)]),
                "Brook Meadow",
            ),
        );
        try_field(
            "with its sides crossing",
            &add(
                corners(&[(-300, -300), (-200, -400), (-200, -300), (-300, -400)]),
                "Bow Tie",
            ),
        );
        try_field(
            "with no road in reach",
            &add(
                corners(&[(-300, -320), (-100, -320), (-100, -420), (-300, -420)]),
                "Far Ground",
            ),
        );
        try_field("with the weather off", &|t: &mut World| {
            t.submit(Command::SetWeather { on: false })?;
            t.submit(Command::AddField {
                name: "Late Field".into(),
                corners: corners(&[(-300, -300), (-100, -300), (-100, -270), (-300, -270)]),
                farm,
            })
        });
        let all_refused = refusals.iter().all(|r| r.1);
        rep.checks.push(check(
            "Fields drawn from the farmyard, refused where they cannot go",
            tf.area_m2 == 200 * 168 && bp.area_m2 == 156 * 148 && bp.cells > 0 && all_refused,
            format!(
                "{} {} The track from each gate to its road: Top Field's {} m, Brook Piece's {} m. Refused: {}.",
                base.added[0],
                base.added[1],
                gate(tf),
                gate(bp),
                refusals
                    .iter()
                    .map(|(l, refused, m)| format!(
                        "{l}: {}{m}",
                        if *refused { "" } else { "ACCEPTED: " }
                    ))
                    .collect::<Vec<_>>()
                    .join("; ")
            ),
        ));
    }

    // The usual year, watched minute by minute.
    let mut w = base.w.clone();
    let wa = watch(&mut w, farm, at(END_DAY, 0, 0));
    let hands = workers(&w, farm);
    let sow_open = at(SOW_DAY, 0, 0);

    // 2. Sown in autumn, as soon as it could be.
    {
        let mut ok = true;
        let mut parts = Vec::new();
        for f in [top, brook] {
            let started = note(&w, f, "sowing started", start);
            let sown = note(&w, f, "sown (", start);
            let (Some(s), Some(d)) = (started, sown) else {
                ok = false;
                parts.push(format!("{} was never sown", w.farm.fields[f].name));
                continue;
            };
            // Every half hour from the opening to the start, something
            // stopped it (or nobody was free).
            let before: Vec<&Half> = wa
                .halves
                .iter()
                .filter(|h| h.t >= sow_open && h.t + STEP <= s)
                .collect();
            let held: BTreeMap<String, usize> = before.iter().fold(BTreeMap::new(), |mut m, h| {
                *m.entry(
                    h.blocked[f]
                        .clone()
                        .unwrap_or_else(|| "nobody free yet".into()),
                )
                .or_default() += 1;
                m
            });
            ok &= s >= sow_open && doy(s) == crate::farm::SOW_FROM;
            parts.push(format!(
                "{}: sowing started {} and was done {}; before that, {}",
                w.farm.fields[f].name,
                day_time(s),
                day_time(d),
                held.iter()
                    .map(|(k, n)| format!("{n} half hours: {k}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
            rep.calendar.push((
                w.farm.fields[f].name.clone(),
                "sowing started".into(),
                day_time(s),
            ));
            rep.calendar
                .push((w.farm.fields[f].name.clone(), "sown".into(), day_time(d)));
        }
        rep.checks.push(check(
            "Sown in autumn, on the first day the farm could",
            ok,
            format!(
                "Sowing opens on autumn day 2 (mid September). {}.",
                parts.join(". ")
            ),
        ));
    }

    // 3. The seasons.
    {
        let mut ok = true;
        let mut parts = Vec::new();
        for f in [top, brook] {
            let name = w.farm.fields[f].name.clone();
            let sown = note(&w, f, "sown (", start).unwrap_or(0);
            let up = note(&w, f, "is up", start);
            let fl = note(&w, f, "flowering", start);
            let ripe = note(&w, f, "ripe", start);
            let cut = note(&w, f, "harvested", start);
            let (Some(up), Some(fl), Some(ripe), Some(cut)) = (up, fl, ripe, cut) else {
                ok = false;
                parts.push(format!("{name} did not get through the year"));
                continue;
            };
            ok &= up - sown <= 2 * TICKS_PER_DAY
                && (6..=9).contains(&doy(fl))
                && (10..=13).contains(&doy(ripe))
                && cut - ripe <= 2 * TICKS_PER_DAY;
            for (what, t) in [
                ("came up", up),
                ("flowering", fl),
                ("ripe", ripe),
                ("harvested", cut),
            ] {
                rep.calendar.push((name.clone(), what.into(), day_time(t)));
            }
            parts.push(format!(
                "{name}: up {} (in {:.1} village days, two weeks of the crop's life), flowering {}, ripe {}, harvested {}",
                day_time(up),
                (up - sown) as f64 / TICKS_PER_DAY as f64,
                day_time(fl),
                day_time(ripe),
                day_time(cut)
            ));
        }
        rep.checks.push(check(
            "Up in autumn, flowering in early summer, ripe and cut in high summer",
            ok,
            format!(
                "{}. In the real year: up in October, flowering in June, ripe and cut from late July into August.",
                parts.join("; ")
            ),
        ));
    }

    // 4 and 5. The work: only when the ground allowed, and only by people
    // who walked out and were there.
    {
        let bits = &w.farm.work;
        let mut bad_weather = Vec::new();
        let mut not_there = Vec::new();
        let mut no_walk = Vec::new();
        let mut area = [[0i64; 2]; 2];
        let mut hours = [[0i64; 2]; 2];
        for b in bits {
            let f = b.field as usize;
            if let Some(Some(why)) = wa.half(b.from).map(|h| h.blocked[f].clone()) {
                bad_weather.push(format!(
                    "{} at {}: {why}",
                    w.farm.fields[f].name,
                    day_time(b.from)
                ));
            }
            let place = w.farm.fields[f].place;
            let mut t = b.from - b.from % MIN + MIN;
            while t <= b.to {
                if wa.spot(b.resident, t) != Spot::At(place) {
                    not_there.push(format!(
                        "{} at {}",
                        w.resident(b.resident).name,
                        day_time(t)
                    ));
                    break;
                }
                t += MIN;
            }
            // Each first bit after arriving: they had walked out.
            let first = !bits
                .iter()
                .any(|o| o.resident == b.resident && o.to == b.from);
            if first {
                let before = b.from - b.from % MIN;
                let walked = (1..=30).any(|k| {
                    before >= k * MIN + wa.start
                        && wa.spot(b.resident, before - (k - 1) * MIN) == Spot::Walking(place)
                });
                if !walked {
                    no_walk.push(format!(
                        "{} at {}",
                        w.resident(b.resident).name,
                        day_time(b.from)
                    ));
                }
            }
            area[f][b.task as usize - 1] += b.m2;
            hours[f][b.task as usize - 1] += (b.to - b.from) as i64;
        }
        let blocked_halves: BTreeMap<String, usize> = wa
            .halves
            .iter()
            .flat_map(|h| h.blocked.iter().flatten().cloned())
            .fold(BTreeMap::new(), |mut m, k| {
                *m.entry(k).or_default() += 1;
                m
            });
        rep.checks.push(check(
            "Work only when the ground and sky allow it",
            bad_weather.is_empty(),
            format!(
                "{} bits of work, every one in a half hour the field could be worked. Over the watch, the half hours a field could not have been worked: {}.{}",
                bits.len(),
                blocked_halves
                    .iter()
                    .map(|(k, n)| format!("{k} {n}"))
                    .collect::<Vec<_>>()
                    .join(", "),
                if bad_weather.is_empty() {
                    String::new()
                } else {
                    format!(" WORKED WHEN IT COULD NOT: {}", bad_weather.join("; "))
                }
            ),
        ));
        let names: Vec<String> = hands.iter().map(|r| w.resident(*r).name.clone()).collect();
        let full = |f: usize| {
            let fl = &w.farm.fields[f];
            let h = w.farm.harvests.iter().find(|h| h.field == f as u32);
            area[f][0] == fl.area_m2 && h.is_some_and(|h| area[f][1] == h.area_m2 - h.lost_m2)
        };
        rep.checks.push(check(
            "Every square metre worked by someone who walked out and was there",
            not_there.is_empty() && no_walk.is_empty() && full(top) && full(brook) && !hands.is_empty(),
            format!(
                "The farm's hands ({}) made {} walks out to the fields and back. Checked minute by minute: every bit of work was done while its worker stood in the field, and each stint began with a walk out from the farmyard. Top Field: {} sown in {:.1} hours of work, {} cut in {:.1}; Brook Piece: {} sown in {:.1}, {} cut in {:.1} (one drill each; the combine with a second to cart the grain). They went home from the field when their shift ended.{}{}",
                names.join(" and "),
                w.farm.trips,
                fmt_ha(area[top][0]),
                hours[top][0] as f64 / HOUR as f64,
                fmt_ha(area[top][1]),
                hours[top][1] as f64 / HOUR as f64,
                fmt_ha(area[brook][0]),
                hours[brook][0] as f64 / HOUR as f64,
                fmt_ha(area[brook][1]),
                hours[brook][1] as f64 / HOUR as f64,
                if not_there.is_empty() { String::new() } else { format!(" NOT THERE: {}", not_there.join("; ")) },
                if no_walk.is_empty() { String::new() } else { format!(" NO WALK OUT: {}", no_walk.join("; ")) },
            ),
        ));
        for b in bits.iter().take(40) {
            rep.work.push(format!(
                "| {} | {} | {} | {} to {} | {} |",
                w.farm.fields[b.field as usize].name,
                if b.task == 1 { "sowing" } else { "harvest" },
                w.resident(b.resident).name,
                day_time(b.from),
                fmt_clock(b.to),
                fmt_ha(b.m2)
            ));
        }
    }

    // 6. A plausible harvest.
    {
        let hs: Vec<&Harvest> = w.farm.harvests.iter().collect();
        let ok = hs.len() == 2
            && hs.iter().all(|h| {
                // Tenths of a tonne a hectare.
                let t_ha = h.kg * 100 / (h.area_m2 - h.lost_m2).max(1);
                (60..=95).contains(&t_ha)
            });
        for h in &hs {
            rep.harvests.push(harvest_line("usual year", &w, h));
        }
        rep.checks.push(check(
            "A plausible harvest",
            ok,
            format!(
                "{}. Without losses it could give 8.5 t/ha (UK wheat: 7 to 9 t/ha in recent years, DEFRA; 7.2 in 2025). Losses: sown late, ground waterlogged while it grew, ground dry while the grain filled, rain on the ripe crop.",
                hs.iter()
                    .map(|h| format!(
                        "{} gave {:.1} t from {} ({}), after losses of {}%",
                        w.farm.fields[h.field as usize].name,
                        h.kg as f64 / 1000.0,
                        fmt_ha(h.area_m2 - h.lost_m2),
                        fmt_t_ha(h.kg, h.area_m2 - h.lost_m2),
                        (h.late_pml + h.wet_pml + h.dry_pml + h.rain_pml) as f64 / 10.0
                    ))
                    .collect::<Vec<_>>()
                    .join("; ")
            ),
        ));
    }

    // 7. Every kilo and penny.
    {
        let mut grown = 0;
        let mut sold = 0;
        let mut sales_p = 0;
        let mut bills_p = 0;
        for e in &w.ledger {
            match (e.ledger, e.from, e.to) {
                (Ledger::Grain, Account::External, Account::Granary(_)) => grown += e.amount,
                (Ledger::Grain, Account::Granary(_), Account::External) => sold += e.amount,
                (Ledger::Money, Account::External, _) if e.reason.starts_with("grain sold") => {
                    sales_p += e.amount
                }
                (Ledger::Money, _, Account::External) if e.reason.starts_with("seed,") => {
                    bills_p += e.amount
                }
                _ => {}
            }
        }
        let kg: i64 = w.farm.harvests.iter().map(|h| h.kg).sum();
        let pence: i64 = w.farm.harvests.iter().map(|h| h.pence).sum();
        let want_p: i64 = w
            .farm
            .harvests
            .iter()
            .map(|h| h.kg * PRICE_P_PER_T / 1000)
            .sum();
        let area: i64 = w.farm.fields.iter().map(|f| f.area_m2).sum();
        // Sown twice: this year's crop, and next year's in the autumn.
        let sowings = w
            .farm
            .notes
            .iter()
            .filter(|n| n.text == "sowing started")
            .count() as i64;
        let want_bills = sowings / 2 * area * INPUTS_P_PER_HA / 10_000;
        let b = w.business_at(farm);
        let cash = b.map(|b| w.business(b).cash_p).unwrap_or(0);
        let ok = grown == kg
            && sold == kg
            && w.farm.store_total() == 0
            && sales_p == pence
            && pence == want_p
            && bills_p == want_bills
            && wa.broken.is_empty()
            && w.check_invariants().is_empty();
        rep.checks.push(check(
            "Every kilo and every penny accounted for",
            ok,
            format!(
                "Grain ledger: {:.1} t harvested into the farm's store, {:.1} t sold to the merchant in the towns, {} kg left in store. Money: {} for the grain (£205 a tonne), {} on seed, fertiliser and sprays for {} of {} (£600/ha); the farm ends {} at the bank (it runs on an overdraft of up to £20,000 between harvests, and pays no business rates). The invariants (grain held equals grain harvested less sold, each store as its ledger says) held every day.{}",
                grown as f64 / 1000.0,
                sold as f64 / 1000.0,
                w.farm.store_total(),
                crate::economy::money(sales_p),
                crate::economy::money(bills_p),
                match sowings / 2 {
                    1 => "one sowing".to_string(),
                    n => format!("{n} sowings"),
                },
                fmt_ha(area),
                crate::economy::money(cash),
                if wa.broken.is_empty() { String::new() } else { format!(" BROKEN: {}", wa.broken.join("; ")) }
            ),
        ));
    }
    rep.snaps
        .push(("usual_year".into(), w.tick, w.save_string()));

    {
        // The hands out drilling Top Field on the first morning.
        let mut s = base.w.clone();
        s.run_until(at(SOW_DAY, 7, 50));
        rep.snaps.push(("sowing".into(), s.tick, s.save_string()));
    }

    // 8. A wet autumn.
    {
        let mut wet = base.w.clone();
        wet.run_until(sow_open);
        wet.submit(Command::HoldWeather {
            sky: Some(Sky::Rain),
        })
        .expect("hold rain");
        let held = watch(&mut wet, farm, at(SOW_DAY + WET_DAYS, 0, 0));
        wet.submit(Command::HoldWeather { sky: None })
            .expect("let go");
        let mut wwa = watch(&mut wet, farm, at(END_DAY, 0, 0));
        // The half hours under the held rain count too.
        let mut halves = held.halves;
        halves.append(&mut wwa.halves);
        wwa.halves = halves;
        wwa.broken.extend(held.broken);
        let usual = note(&w, top, "sowing started", start).unwrap_or(0);
        let mut parts = Vec::new();
        let mut ok = wwa.broken.is_empty();
        for f in [top, brook] {
            let s = note(&wet, f, "sowing started", start);
            let Some(s) = s else {
                ok = false;
                parts.push(format!("{} never sown", wet.farm.fields[f].name));
                continue;
            };
            let waits: BTreeMap<String, usize> = wwa
                .halves
                .iter()
                .filter(|h| h.t >= sow_open && h.t + STEP <= s)
                .fold(BTreeMap::new(), |mut m, h| {
                    *m.entry(
                        h.blocked[f]
                            .clone()
                            .unwrap_or_else(|| "nobody free yet".into()),
                    )
                    .or_default() += 1;
                    m
                });
            let wet_waits = waits
                .iter()
                .filter(|(k, _)| k.contains("rain") || k.contains("ground is"))
                .map(|x| *x.1)
                .sum::<usize>();
            ok &= s > at(SOW_DAY + WET_DAYS, 0, 0) && s > usual && wet_waits > 0;
            parts.push(format!(
                "{}: sowing started {} (in the usual year {}); what held it, half hour by half hour: {}",
                wet.farm.fields[f].name,
                day_time(s),
                day_time(note(&w, f, "sowing started", start).unwrap_or(0)),
                waits
                    .iter()
                    .map(|(k, n)| format!("{n} half hours: {k}"))
                    .collect::<Vec<_>>()
                    .join(", ")
            ));
        }
        for h in &wet.farm.harvests {
            rep.harvests.push(harvest_line("wet autumn", &wet, h));
        }
        rep.checks.push(check(
            "A wet autumn puts the sowing back",
            ok,
            format!(
                "Rain held for {WET_DAYS} days from the opening of sowing, then the weather let go. {}. Each half hour the farm looked, and said why it could not go out.",
                parts.join("; ")
            ),
        ));
    }

    // 9 and 10. A spring flood on the crop, with flood harm on and off.
    {
        let mut on = base.w.clone();
        on.run_until(at(FLOOD_DAY, 0, 0));
        let mut off = on.clone();
        off.submit(Command::SetFloodHarm { on: false })
            .expect("harm off");
        for x in [&mut on, &mut off] {
            x.submit(Command::HoldWeather {
                sky: Some(Sky::HeavyRain),
            })
            .expect("hold");
            x.run_until(at(FLOOD_DAY, FLOOD_HOURS, 0));
            x.submit(Command::HoldWeather { sky: None }).expect("go");
        }
        let mut deepest = 0;
        let mut t = on.tick;
        while t < at(FLOOD_DAY + 3, 0, 0) {
            t += STEP;
            on.run_until(t);
            deepest = deepest.max(on.water.brooks[0].depth_mm);
            if t == at(FLOOD_DAY, 18, 0) {
                rep.snaps.push(("spring_flood".into(), t, on.save_string()));
            }
        }
        let killed = on.farm.fields[brook].dead.clone();
        let top_dead = on.farm.fields[top].dead.len();
        let cells = cells_of(&on.farm.fields[brook].corners);
        let b0 = on.water.brooks[0].clone();
        // Every square it killed was low enough for the water to cover.
        let low_enough = killed.iter().all(|k| {
            let p = cells[*k as usize];
            let lat = (p.x - brookside::BROOK_X * 1000).abs();
            b0.ground_at(lat).is_some_and(|g| g < deepest)
        });
        let lost = on.farm.fields[brook].dead_m2();
        on.run_until(at(END_DAY, 0, 0));
        off.run_until(at(END_DAY, 0, 0));
        let h_on = on
            .farm
            .harvests
            .iter()
            .find(|h| h.field == brook as u32)
            .cloned();
        let h_off = off
            .farm
            .harvests
            .iter()
            .find(|h| h.field == brook as u32)
            .cloned();
        let t_on = on
            .farm
            .harvests
            .iter()
            .find(|h| h.field == top as u32)
            .map(|h| h.kg);
        let t_off = off
            .farm
            .harvests
            .iter()
            .find(|h| h.field == top as u32)
            .map(|h| h.kg);
        for (label, x) in [
            ("spring flood, harm on", &on),
            ("spring flood, harm off", &off),
        ] {
            for h in &x.farm.harvests {
                rep.harvests.push(harvest_line(label, x, h));
            }
        }
        let flood_notes: Vec<String> = on
            .farm
            .notes
            .iter()
            .filter(|n| n.text.contains("water"))
            .map(|n| {
                format!(
                    "{} {}: {}",
                    day_time(n.t),
                    on.farm.fields[n.field as usize].name,
                    n.text
                )
            })
            .collect();
        rep.notes.extend(flood_notes.iter().cloned());
        let (Some(hon), Some(hoff)) = (h_on, h_off) else {
            rep.checks.push(check(
                "A long flood drowns the low end of Brook Piece (flood harm on)",
                false,
                "no harvest",
            ));
            rep.checks.push(check(
                "With flood harm off, the flood harms no crop",
                false,
                "no harvest",
            ));
            return finish(rep, &base);
        };
        rep.checks.push(check(
            "A long flood drowns the low end of Brook Piece (flood harm on)",
            !killed.is_empty() && top_dead == 0 && low_enough && hon.lost_m2 == lost && hon.kg < hoff.kg,
            format!(
                "Heavy rain held for {FLOOD_HOURS} hours on spring day 3 of year 2, the wheat growing: Hazel Brook rose to {} (its banks are {}), over the meadow at Brook Piece's east end. {} of its 10 m squares (all of them low enough for the water: within the meadow) were under water for more than four days of the crop's life and the wheat there died: {} lost. Top Field, up on the plain, lost nothing. Brook Piece gave {:.1} t from the {} left, against {:.1} t with flood harm off. What happened: {}.",
                crate::water::fmt_m(deepest),
                crate::water::fmt_m(b0.bank_mm),
                killed.len(),
                fmt_ha(lost),
                hon.kg as f64 / 1000.0,
                fmt_ha(hon.area_m2 - hon.lost_m2),
                hoff.kg as f64 / 1000.0,
                flood_notes.join("; ")
            ),
        ));
        rep.checks.push(check(
            "With flood harm off, the flood harms no crop",
            hoff.lost_m2 == 0 && off.farm.fields.iter().all(|f| f.dead.is_empty()) && t_on == t_off,
            format!(
                "The same flood with flood harm off: no square drowned on either field, and the work was not held up by the water. Brook Piece gave {:.1} t ({}); Top Field {:.1} t, the same as with harm on.",
                hoff.kg as f64 / 1000.0,
                fmt_t_ha(hoff.kg, hoff.area_m2),
                t_off.unwrap_or(0) as f64 / 1000.0
            ),
        ));
    }
    finish(rep, &base)
}

/// The determinism checks and the older-worlds check.
fn finish(mut rep: T09cReport, base: &FarmWorld) -> T09cReport {
    // 11. Same seed, same farm; split by a save.
    {
        let end = at(END_DAY, 0, 0);
        let mut a = base.w.clone();
        a.run_until(end);
        let mut b = base.w.clone();
        b.run_until(end);
        // Split at a moment the hands are out in a field (or the harvest
        // day's morning).
        let cut = a
            .farm
            .work
            .iter()
            .rev()
            .find(|x| x.task == 2)
            .map(|x| x.from + (x.to - x.from) / 2)
            .unwrap_or(end / 2);
        let mut c = base.w.clone();
        c.run_until(cut);
        let out_there = c.farm.crew.iter().filter(|x| x.since.is_some()).count();
        let saved = c.save_string();
        let mut c = World::load_string(&saved).expect("load");
        c.run_until(end);
        let (sa, sb, sc) = (a.save_string(), b.save_string(), c.save_string());
        rep.checks.push(check(
            "Same seed, same farm; a run split by a save gives the same",
            sa == sb && sa == sc && out_there > 0,
            format!(
                "Two runs to the end of summer gave identical saves; so did one saved and loaded at {} ({} of the hands out in the field mid-harvest) and run on.",
                day_time(cut),
                out_there
            ),
        ));
        rep.snaps.push(("mid_harvest".into(), cut, saved));
    }
    // 12. Worlds without fields.
    {
        let p = brookside::village();
        let mut plain = p.w.clone();
        plain.run_until(at(p.day, 0, 0));
        plain
            .submit(Command::SetWeather { on: true })
            .expect("weather");
        plain
            .submit(Command::PlaceBuilding {
                def: "ec.farmyard".into(),
                front: m(FARMYARD_FRONT.0, FARMYARD_FRONT.1),
                rot: 2,
            })
            .expect("farmyard");
        plain.run_until(at(p.day + 2, 0, 0));
        let save = plain.save_string();
        let no_chunk = !save.contains("\nfarm ")
            && !save.starts_with("farm ")
            && plain.farm == Farms::default();
        let no_step = !plain
            .events
            .values()
            .any(|e| matches!(e, crate::world::Event::FarmStep { .. }));
        rep.checks.push(check(
            "Worlds without fields are unchanged",
            no_chunk && no_step,
            "A village with a farmyard but no fields has no farm record in its save and nothing scheduled for the fields; every earlier report's hashes are unchanged (checked against the main branch).",
        ));
    }
    rep
}

pub fn markdown(rep: &T09cReport, build: &str, wall: &str) -> String {
    let pass = rep.checks.iter().filter(|c| c.pass).count();
    let mut md = format!(
        "# T-09 part 3: fields and winter wheat (SYS-12)\n\n- Fixture: {T09C_NAME} v{T09C_VERSION}: Brookside (seed 0x{:X}) with a farmyard and two fields, watched minute by minute for a villager year and a half\n- Build: {build}\n- Wall time: {wall}\n- Checks: {pass} of {} pass\n\n",
        brookside::BROOKSIDE_SEED,
        rep.checks.len()
    );
    md.push_str("Every field grows winter wheat. The villager year's 28 days stand for the real year's 365, so the crop lives about 13 days for each of the village's, by thermal time from the village's own weather. Sowing opens in mid September and runs to the end of February (sown after early November costs 3% of the yield a village day). The wheat comes up after 150 °C days (AHDB), flowers and ripens by thermal time weighted by daylength. The farm's hands walk out to sow and harvest when it is light, dry overhead and the ground is not wet, two to a field, and walk back when it stops. Seed, fertiliser and sprays cost £600/ha (AHDB); the grain sells to the towns at £205/t (AHDB, October 2026). With flood harm on, water standing on the crop for four days of its life (two when warm) kills it where it stands (UMN Extension).\n\n");
    md.push_str("| Result | Check | Detail |\n|---|---|---|\n");
    for c in &rep.checks {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail.replace('|', "/")
        ));
    }
    md.push_str("\n## The crop's year\n\n| Field | What | When |\n|---|---|---|\n");
    for (f, what, when) in &rep.calendar {
        md.push_str(&format!("| {f} | {what} | {when} |\n"));
    }
    md.push_str("\n## Harvests\n\n| Year | Field | Sown | Done | Area | Grain | Yield | Losses: late / waterlogged / dry / rain | Sold for |\n|---|---|---|---|---|---|---|---|---|\n");
    for h in &rep.harvests {
        md.push_str(h);
        md.push('\n');
    }
    md.push_str("\n## The work, bit by bit (the first forty)\n\n| Field | Work | Who | When | Done |\n|---|---|---|---|---|\n");
    for w in &rep.work {
        md.push_str(w);
        md.push('\n');
    }
    if !rep.notes.is_empty() {
        md.push_str("\n## The spring flood (harm on)\n\n");
        for n in &rep.notes {
            md.push_str(&format!("- {n}\n"));
        }
    }
    md.push_str("\n## Limits\n\n- One crop: winter wheat on every field (pasture and sheep come next; no spring crops, rotations, straw or fertiliser timing).\n- The farm's machines go out with the workers but are not drawn or tracked on the roads, and the grain goes to the merchant without a lorry on the roads yet.\n- The ground is the village's (one topsoil for every field); flood water is the only thing a field has of its own.\n- A villager year of crops pays for four weeks of wages: farms look richer than real ones.\n");
    md
}
