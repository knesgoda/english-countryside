//! T-28 G1: real travel between districts, with exact resident state, in
//! the paired worlds (SYS-06, 07, 21, 22).
//!
//! Each world (the village, the dense district, and the lifecycle village
//! once a household there has a car) is split into districts 250 m across
//! at midnight before an ordinary weekday, and watched second by second to
//! the next midnight:
//!
//! - everyone moving is checked every second, and everyone else every
//!   minute: they belong to exactly one district, the one they are in (or
//!   the region beyond the map);
//! - every handoff is checked against where the person was the second
//!   before and the second of it;
//! - nobody jumps: nobody covers more ground in a second than the fastest
//!   way they can travel, and no handoff happens without travel;
//! - the record each district packs is the record the next unpacks.
//!
//! The same day is then run with no districts and with districts 100 m and
//! 1 km across: the simulation must come out the same (every save chunk
//! except the districts and the command journal). A save made on the
//! second someone crosses is loaded and run on, and the journal replayed
//! from a blank map; both must end the same as the watched run, handoffs
//! included. Finally a short walk and a regional commute are followed and
//! compared on the same clock.

use crate::acceptance::Check;
use crate::model::*;
use crate::paired::{self, Paired};
use crate::partition::{self, district_at, district_name, Handoff, How, GONE, REGION};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_tick};
use ec_sim_core::{PosMm, Tick};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

pub const T28_NAME: &str = "t28-districts";
pub const T28_VERSION: u32 = 1;
/// The district size watched second by second.
pub const WATCH_M: u32 = 250;
/// The other sizes the same day is run with (0: no districts).
pub const OTHER_M: [u32; 3] = [0, 100, 1_000];
/// Fastest anyone travels (a car), with the same margin the districts use.
const TOP_MM_PER_S: i64 = crate::transport::CAR_MM_PER_TICK + crate::transport::CAR_MM_PER_TICK / 4;
/// Stepping off a bus or out of a doorway can move someone a few metres
/// between two seconds (the stop's kerb and the bus's stand are not the
/// same point): allowed on top of the fastest travel.
const STEP_MM: i64 = 15_000;
/// Chunks that are bookkeeping, not simulation.
pub const BOOKKEEPING: [&str; 2] = ["districts", "journal"];

/// One person's day, second by second, for the walk and commute
/// comparison: (from, to, what, district).
pub type Leg = (Tick, Tick, String, u32);

#[derive(Clone, Debug, Default)]
pub struct Follow {
    pub who: Option<ResidentId>,
    pub name: String,
    pub legs: Vec<Leg>,
    pub map_mm: i64,
    pub handoffs: usize,
}

#[derive(Clone, Debug)]
pub struct WorldRun {
    pub name: &'static str,
    pub seed: u64,
    pub day: u64,
    pub people: usize,
    pub districts: usize,
    /// Everyone placed in exactly one district at the start.
    pub placed: bool,
    pub seconds: u64,
    pub mover_checks: u64,
    pub resting_checks: u64,
    pub wrong_owner: Vec<String>,
    pub wrong_owner_n: u64,
    pub handoffs: Vec<Handoff>,
    pub handoff_errors: Vec<String>,
    pub jumps: Vec<String>,
    pub fastest_mm: i64,
    pub record_mismatches: u64,
    pub looks: u64,
    pub end_hash: u64,
    pub one_go_hash: u64,
    /// (metres, hash without bookkeeping, wall seconds)
    pub sizes: Vec<(u32, u64, f64)>,
    pub save_case: Option<(Tick, String)>,
    pub loaded_hash: Option<u64>,
    pub replayed_hash: Option<u64>,
    pub loaded_log_same: bool,
    pub redelivered_changed: bool,
    pub redelivered_hash_same: bool,
    pub walk: Follow,
    pub commute: Follow,
    pub invariants: Vec<String>,
}

/// Where someone is, for the check: worked out here from the positions the
/// game draws, apart from the districts' own code.
pub(crate) fn where_now(w: &World, r: ResidentId, t: Tick, cell_mm: i64) -> (u32, Option<PosMm>) {
    let res = w.resident(r);
    let on_map = |p: PosMm| (district_at(p, cell_mm), Some(p));
    match &res.state {
        ResState::Gone => (GONE, None),
        ResState::At(p) if w.place(*p).kind == ec_sim_geography::built::PlaceKind::Region => {
            (REGION, None)
        }
        ResState::Riding { bus, .. } => match w.bus_pos_at(*bus, t) {
            Some(p) => on_map(p),
            None => (REGION, None),
        },
        ResState::Train { run, .. } => match w.train_pos_at(*run, t) {
            Some(p) => on_map(p),
            None => (REGION, None),
        },
        ResState::Driving(_) => match w.drive_pos(r, t) {
            (p, true) => on_map(p),
            _ => (REGION, None),
        },
        ResState::Care { .. } => match w.care_pos_at(r, t) {
            Some(p) => on_map(p),
            None => (REGION, None),
        },
        ResState::Patient { .. } => match w.patient_pos_at(r, t) {
            Some(p) => on_map(p),
            None => (REGION, None),
        },
        _ => on_map(w.resident_pos_at(r, t)),
    }
}

fn state_word(s: &ResState) -> &'static str {
    match s {
        ResState::At(_) => "at",
        ResState::Walking(_) => "on foot",
        ResState::WithCart { .. } => "with the handcart",
        ResState::Driving(_) => "driving",
        ResState::Riding { .. } => "on the bus",
        ResState::Train { .. } => "on the train",
        ResState::Line { .. } => "on the metro or a tram",
        ResState::Care { .. } => "in an ambulance or hospital",
        ResState::Crew { .. } => "out with the fire engine",
        ResState::Patient { .. } => "in the ambulance service's care",
        ResState::Gone => "gone",
    }
}

fn moving(s: &ResState) -> bool {
    !matches!(s, ResState::At(_) | ResState::Gone)
}

/// Follow one person: extend their legs with this second.
fn follow_tick(f: &mut Follow, w: &World, t: Tick, code: u32, last_pos: &mut Option<PosMm>) {
    let Some(r) = f.who else { return };
    let res = w.resident(r);
    let what = match &res.state {
        ResState::At(p) => format!("at {}", w.place(*p).name),
        s => state_word(s).to_string(),
    };
    let pos = where_now(w, r, t, 1).1;
    if let (Some(a), Some(b)) = (*last_pos, pos) {
        f.map_mm += a.dist_mm(b);
    }
    *last_pos = pos;
    match f.legs.last_mut() {
        Some(l) if l.2 == what && l.3 == code => l.1 = t,
        _ => f.legs.push((t, t, what, code)),
    }
}

/// Watch `p` through its weekday with districts `WATCH_M` across.
fn watch(p: &Paired) -> WorldRun {
    let start = at(p.day, 0, 0);
    let end = at(p.day + 1, 0, 0);
    let mut base = p.w.clone();
    base.run_until(start);
    let cell = WATCH_M as i64 * 1000;

    // The same day with other sizes, in one go each (and timed).
    let mut sizes = vec![];
    let mut one_go = 0;
    for m in std::iter::once(WATCH_M).chain(OTHER_M) {
        let mut w = base.clone();
        if m != 0 {
            w.submit(Command::SetDistricts { metres: m })
                .expect("districts");
        }
        let t0 = Instant::now();
        w.run_until(end);
        let wall = t0.elapsed().as_secs_f64();
        sizes.push((m, w.hash_without(&BOOKKEEPING), wall));
        if m == WATCH_M {
            one_go = w.state_hash();
        }
    }

    // The watched run.
    let mut w = base.clone();
    w.submit(Command::SetDistricts { metres: WATCH_M }).unwrap();
    let people = w
        .residents
        .iter()
        .filter(|r| r.state != ResState::Gone)
        .count();
    let rosters = w.rosters();
    let districts = rosters
        .keys()
        .filter(|d| **d != REGION && **d != GONE)
        .count();
    let placed = rosters.values().map(|v| v.len()).sum::<usize>() == people
        && !rosters.contains_key(&partition::UNSET);
    let mut run = WorldRun {
        name: p.name,
        seed: p.seed,
        day: p.day,
        people,
        districts,
        placed,
        seconds: 0,
        mover_checks: 0,
        resting_checks: 0,
        wrong_owner: vec![],
        wrong_owner_n: 0,
        handoffs: vec![],
        handoff_errors: vec![],
        jumps: vec![],
        fastest_mm: 0,
        record_mismatches: 0,
        looks: 0,
        end_hash: 0,
        one_go_hash: one_go,
        sizes,
        save_case: None,
        loaded_hash: None,
        replayed_hash: None,
        loaded_log_same: false,
        redelivered_changed: true,
        redelivered_hash_same: false,
        walk: Follow::default(),
        commute: Follow::default(),
        invariants: vec![],
    };
    // Last second's district and position for everyone (carried forward
    // for those at rest).
    let n0 = w.residents.len();
    let mut code: Vec<u32> = (0..n0)
        .map(|i| where_now(&w, ResidentId(i as u32), start, cell).0)
        .collect();
    let mut pos: Vec<Option<PosMm>> = (0..n0)
        .map(|i| where_now(&w, ResidentId(i as u32), start, cell).1)
        .collect();
    let mut prev_code = code.clone();
    let mut seen = w.partitions.handoffs;
    let mut saved: Option<String> = None;
    let mut commute_pos = None;
    // The regional commute: the first person (by id) who works in the
    // towns, followed all day.
    if let Some(r) = w
        .residents
        .iter()
        .find(|r| r.job.is_some_and(|j| w.is_regional_job(j)) && r.state != ResState::Gone)
    {
        run.commute.who = Some(r.id);
        run.commute.name = r.name.clone();
    }
    // Walks that set out at or after 08:00, by walker: (set out, district
    // at the start, length of the route, crossed a district edge).
    let mut walks: BTreeMap<u32, (Tick, u32, i64, bool)> = BTreeMap::new();
    let mut ended: Vec<(u32, Tick, u32, i64, bool)> = vec![];
    let mut walk_done = false;
    let mut commute_done = false;
    for t in start + 1..=end {
        w.run_until(t);
        run.seconds += 1;
        let n = w.residents.len();
        while code.len() < n {
            let r = ResidentId(code.len() as u32);
            let (c, p) = where_now(&w, r, t, cell);
            code.push(c);
            pos.push(p);
            prev_code.push(c);
        }
        prev_code.copy_from_slice(&code);
        let minute = t % 60 == 0;
        for i in 0..n {
            let r = ResidentId(i as u32);
            let st = &w.resident(r).state;
            let mv = moving(st);
            if !walk_done {
                let now = match st {
                    ResState::Walking(trip) => Some(trip.depart),
                    _ => None,
                };
                let key = i as u32;
                if walks.get(&key).is_some_and(|x| Some(x.0) != now) {
                    let (s, c0, len, crossed) = walks.remove(&key).unwrap();
                    ended.push((key, s, c0, len, crossed));
                }
            }
            if !mv && !minute {
                // At rest: they cannot move without a change of state, which
                // the minute check and the handoff checks catch.
                continue;
            }
            let (c, here) = where_now(&w, r, t, cell);
            if mv {
                run.mover_checks += 1;
            } else {
                run.resting_checks += 1;
            }
            if let (Some(a), Some(b)) = (pos[i], here) {
                let d = a.dist_mm(b);
                run.fastest_mm = run.fastest_mm.max(d);
                if d > TOP_MM_PER_S + STEP_MM && run.jumps.len() < 5 {
                    run.jumps.push(format!(
                        "{} moved {:.1} m between {} and {} ({})",
                        w.resident(r).name,
                        d as f64 / 1000.0,
                        fmt_tick(t - 1),
                        fmt_tick(t),
                        state_word(st)
                    ));
                }
            }
            code[i] = c;
            pos[i] = here;
            let owner = w
                .partitions
                .owner
                .get(i)
                .copied()
                .unwrap_or(partition::UNSET);
            if owner != c {
                run.wrong_owner_n += 1;
                if run.wrong_owner.len() < 5 {
                    run.wrong_owner.push(format!(
                        "{} at {}: in {} but held by {} ({})",
                        w.resident(r).name,
                        fmt_tick(t),
                        district_name(c),
                        district_name(owner),
                        state_word(st)
                    ));
                }
            }
            // Walks that stay in one district, for the comparison: a walk
            // is known by when it set out, so an onward walk is a new one.
            if !walk_done {
                if let ResState::Walking(trip) = st {
                    if trip.depart >= at(p.day, 8, 0)
                        && trip.depart + 1 >= t
                        && !walks.contains_key(&(i as u32))
                    {
                        walks.insert(i as u32, (trip.depart, c, trip.route.length_mm, false));
                    }
                }
            }
        }
        // New handoffs, checked against last second and this one.
        let new = (w.partitions.handoffs - seen) as usize;
        seen = w.partitions.handoffs;
        let log = &w.partitions.log;
        assert!(
            new <= log.len(),
            "more handoffs in a second than the log keeps"
        );
        for h in &log[log.len() - new..] {
            let i = h.who.index();
            let before = prev_code.get(i).copied().unwrap_or(partition::UNSET);
            if h.tick != t || before != h.from || code[i] != h.to {
                if run.handoff_errors.len() < 5 {
                    run.handoff_errors.push(format!(
                        "{} at {}: handed from {} to {}, but was in {} at {} and {} at {}",
                        w.resident(h.who).name,
                        fmt_tick(h.tick),
                        district_name(h.from),
                        district_name(h.to),
                        district_name(before),
                        fmt_tick(t - 1),
                        district_name(code[i]),
                        fmt_tick(t)
                    ));
                } else {
                    run.handoff_errors.push(String::new());
                }
            }
            if let Some(x) = walks.get_mut(&(i as u32)) {
                x.3 = true;
            }
            // The first walker to cross after 08:00: save on that second.
            if saved.is_none() && h.how == How::Walk && h.tick >= at(p.day, 8, 0) {
                saved = Some(w.save_string());
                run.save_case = Some((
                    h.tick,
                    format!(
                        "{} crossing from {} into {} on foot",
                        w.resident(h.who).name,
                        district_name(h.from),
                        district_name(h.to)
                    ),
                ));
            }
            run.handoffs.push(h.clone());
        }
        // A walk of 100 m or more that ended without crossing: the short walk.
        // The first walk to end that was seen from its first second to its
        // last, then also ended where it began, is the short walk.
        for (i, s, c0, len, crossed) in ended.drain(..) {
            if !walk_done && !crossed && len >= 100_000 && code[i as usize] == c0 {
                let r = ResidentId(i);
                run.walk.who = Some(r);
                run.walk.name = w.resident(r).name.clone();
                run.walk.legs = vec![(s, t, "on foot".into(), c0)];
                run.walk.map_mm = len;
                walk_done = true;
            }
        }
        if let Some(r) = run.commute.who.filter(|_| !commute_done) {
            let c = where_now(&w, r, t, cell).0;
            follow_tick(&mut run.commute, &w, t, c, &mut commute_pos);
            if matches!(w.resident(r).state, ResState::At(pl) if w.is_region(pl)) {
                commute_done = true;
            }
        }
    }
    if let Some(r) = run.commute.who {
        let crossings: Vec<&Handoff> = run.handoffs.iter().filter(|h| h.who == r).collect();
        run.commute.handoffs = crossings.len();
    }
    run.record_mismatches = w.partitions.mismatches;
    run.looks = w.partitions.looks.looks;
    run.end_hash = w.state_hash();
    run.invariants = w.check_invariants();

    // Save on a crossing, load, run on; and replay the journal.
    if let Some(s) = &saved {
        let mut back = World::load_string(s).expect("the save loads");
        back.run_until(end);
        run.loaded_hash = Some(back.state_hash());
        run.loaded_log_same = back.partitions.log == w.partitions.log
            && back.partitions.handoffs == w.partitions.handoffs
            && back.partitions.seq == w.partitions.seq;
        let replayed = paired::replay(p.seed, &w.journal, end);
        run.replayed_hash = Some(replayed.state_hash());
    }
    // The last handoff, delivered again.
    if let Some(h) = run.handoffs.last().cloned() {
        let mut again = w.clone();
        run.redelivered_changed = again.redeliver(&h);
        run.redelivered_hash_same = again.state_hash() == run.end_hash;
    }
    run
}

#[derive(Clone, Debug)]
pub struct T28Report {
    pub runs: Vec<WorldRun>,
    pub checks: Vec<Check>,
    pub missing_cars: bool,
}

impl T28Report {
    fn check(&mut self, name: String, pass: bool, detail: String) {
        self.checks.push(Check { name, pass, detail });
    }
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn hm(t: Tick) -> String {
    let s = t % 86_400;
    format!("{:02}:{:02}:{:02}", s / 3600, s % 3600 / 60, s % 60)
}

fn by_how(hs: &[Handoff]) -> BTreeMap<How, (usize, BTreeSet<ResidentId>)> {
    let mut m: BTreeMap<How, (usize, BTreeSet<ResidentId>)> = BTreeMap::new();
    for h in hs {
        let e = m.entry(h.how).or_default();
        e.0 += 1;
        e.1.insert(h.who);
    }
    m
}

/// The lifecycle village on its first weekday after a household bought a
/// car (as in T-04).
pub fn car_village() -> Option<Paired> {
    let mut life = paired::lifecycle_village();
    let mut d = life.day;
    while life.w.transport.vehicles.is_empty() && d < life.day + 400 {
        d += 1;
        life.w.run_until(at(d, 0, 0));
    }
    if life.w.transport.vehicles.is_empty() {
        return None;
    }
    while (d - 1) % 7 >= 5 {
        d += 1;
    }
    life.day = d;
    Some(life)
}

pub fn run() -> T28Report {
    let mut worlds = vec![paired::village(), paired::dense()];
    let cars = car_village();
    let missing_cars = cars.is_none();
    worlds.extend(cars);
    let runs: Vec<WorldRun> = worlds.iter().map(watch).collect();
    let mut rep = T28Report {
        runs: vec![],
        checks: vec![],
        missing_cars,
    };
    for r in &runs {
        let n = r.name;
        rep.check(
            format!("{n}: split into districts {WATCH_M} m across, everyone in exactly one"),
            r.districts > 1 && r.placed,
            format!(
                "{} people in {} districts at midnight before Day {}",
                r.people, r.districts, r.day
            ),
        );
        rep.check(
            format!("{n}: every second, everyone belongs to the district they are in, or to the region beyond the map"),
            r.wrong_owner_n == 0,
            if r.wrong_owner_n == 0 {
                format!(
                    "{} seconds; {} checks of people on the move (every second), {} of people at rest (every minute); none wrong",
                    r.seconds, r.mover_checks, r.resting_checks
                )
            } else {
                format!("{} wrong: {}", r.wrong_owner_n, r.wrong_owner.join("; "))
            },
        );
        let hows = by_how(&r.handoffs);
        let people: BTreeSet<ResidentId> = r.handoffs.iter().map(|h| h.who).collect();
        let region = r
            .handoffs
            .iter()
            .filter(|h| h.from == REGION || h.to == REGION)
            .count();
        let list: Vec<String> = hows
            .iter()
            .map(|(h, (k, who))| {
                let n = who.len();
                format!(
                    "{k} {} ({n} {})",
                    h.label(),
                    if n == 1 { "person" } else { "people" }
                )
            })
            .collect();
        let walked = hows.get(&How::Walk).map(|x| x.0).unwrap_or(0);
        rep.check(
            format!("{n}: people really cross between districts and to and from the region"),
            walked > 0 && region > 0,
            format!(
                "{} handoffs by {} people: {}; {} into or out of the region",
                r.handoffs.len(),
                people.len(),
                list.join(", "),
                region
            ),
        );
        let errs = r.handoff_errors.len();
        rep.check(
            format!("{n}: each handoff happens on the second the person crosses, from where they were the second before"),
            errs == 0 && !r.handoffs.is_empty(),
            if errs == 0 {
                format!("{} handoffs checked against the second before and the second of", r.handoffs.len())
            } else {
                format!(
                    "{errs} wrong: {}",
                    r.handoff_errors
                        .iter()
                        .filter(|s| !s.is_empty())
                        .cloned()
                        .collect::<Vec<_>>()
                        .join("; ")
                )
            },
        );
        let jump_handoffs = hows.get(&How::Jump).map(|x| x.0).unwrap_or(0);
        rep.check(
            format!("{n}: nobody jumps: no handoff without travel, nobody faster than a car between two seconds"),
            r.jumps.is_empty() && jump_handoffs == 0,
            if r.jumps.is_empty() && jump_handoffs == 0 {
                format!(
                    "fastest move between two seconds {:.1} m (a car at the margin: {:.1} m, plus {:.0} m stepping off a bus or out of a door)",
                    r.fastest_mm as f64 / 1000.0,
                    TOP_MM_PER_S as f64 / 1000.0,
                    STEP_MM as f64 / 1000.0
                )
            } else {
                format!("{jump_handoffs} handoffs without travel; {}", r.jumps.join("; "))
            },
        );
        rep.check(
            format!("{n}: the record each district packs is the record the next unpacks, field for field"),
            r.record_mismatches == 0 && !r.handoffs.is_empty(),
            format!(
                "{} records packed and unpacked; {} differed; the world ran on the unpacked copies",
                r.handoffs.len(),
                r.record_mismatches
            ),
        );
        let first = r.sizes[0].1;
        let same = r.sizes.iter().all(|s| s.1 == first);
        let sizes: Vec<String> = r
            .sizes
            .iter()
            .map(|(m, h, _)| {
                let what = if *m == 0 {
                    "no districts".to_string()
                } else {
                    format!("{m} m")
                };
                format!("{what} {h:016x}")
            })
            .collect();
        rep.check(
            format!("{n}: the day comes out the same with no districts, or districts 100 m, {WATCH_M} m or 1 km across"),
            same,
            format!("everything but the districts and the command journal: {}", sizes.join(", ")),
        );
        rep.check(
            format!("{n}: watched second by second or run in one go, the day ends the same, districts included"),
            r.end_hash == r.one_go_hash,
            format!("{:016x} and {:016x}", r.end_hash, r.one_go_hash),
        );
        match (&r.save_case, r.loaded_hash, r.replayed_hash) {
            (Some((t, what)), Some(l), Some(p)) => rep.check(
                format!("{n}: saved on the second someone crosses, loaded and replayed: the same handoffs and the same world"),
                l == r.end_hash && p == r.end_hash && r.loaded_log_same,
                format!(
                    "saved at {} ({what}); end {:016x}, from the save {l:016x}, replayed from a blank map {p:016x}; handoff log {}",
                    fmt_tick(*t),
                    r.end_hash,
                    if r.loaded_log_same { "the same" } else { "differs" }
                ),
            ),
            _ => rep.check(
                format!("{n}: saved on the second someone crosses, loaded and replayed"),
                false,
                "nobody crossed on foot after 08:00".into(),
            ),
        }
        rep.check(
            format!("{n}: a handoff delivered twice is applied once"),
            !r.redelivered_changed && r.redelivered_hash_same,
            "the day's last handoff delivered again: nothing changed".into(),
        );
        rep.check(
            format!("{n}: every check on the world holds at the end"),
            r.invariants.is_empty(),
            if r.invariants.is_empty() {
                "no violations".into()
            } else {
                r.invariants.join("; ")
            },
        );
    }
    // Cars: only the lifecycle village has them.
    let cars_cross = runs
        .iter()
        .flat_map(|r| r.handoffs.iter())
        .filter(|h| h.how == How::Car)
        .count();
    rep.check(
        "Drivers cross districts and leave and enter the map".into(),
        cars_cross > 0,
        if missing_cars {
            "no household in the lifecycle village bought a car within 400 days".into()
        } else {
            format!("{cars_cross} handoffs driving, in the lifecycle village")
        },
    );
    // The short walk and the regional commute, in the village.
    let v = &runs[0];
    let walk_ok = v.walk.who.is_some() && v.walk.legs.len() == 1 && {
        let (s, e, _, _) = &v.walk.legs[0];
        let secs = e - s;
        let at_speed =
            (v.walk.map_mm + crate::folk::WALK_MM_PER_TICK - 1) / crate::folk::WALK_MM_PER_TICK;
        secs as i64 >= at_speed
    };
    rep.check(
        "Village: a short walk stays in its district and takes as long as its length at walking pace (or longer, with waits)".into(),
        walk_ok,
        match v.walk.legs.first() {
            Some((s, e, _, c)) => format!(
                "{}: {:.0} m on foot in {} from {} to {}, {} s ({:.2} m/s; walking pace 1.30 m/s), no handoffs",
                v.walk.name,
                v.walk.map_mm as f64 / 1000.0,
                district_name(*c),
                hm(*s),
                hm(*e),
                e - s,
                v.walk.map_mm as f64 / 1000.0 / (e - s).max(1) as f64
            ),
            None => "no walk of 100 m or more after 08:00".into(),
        },
    );
    let region_time: Tick = v
        .commute
        .legs
        .iter()
        .filter(|l| l.3 == REGION && !l.2.starts_with("at "))
        .map(|l| l.1 - l.0 + 1)
        .sum();
    rep.check(
        "Village: a regional commute crosses into the region and spends the full regional leg beyond the map, however far from view".into(),
        v.commute.who.is_some() && region_time >= crate::transport::REGION_LEG,
        if v.commute.who.is_some() {
            let legs: Vec<String> = v
                .commute
                .legs
                .iter()
                .map(|(s, e, what, c)| format!("{}-{} {what} ({})", hm(*s), hm(*e), district_name(*c)))
                .collect();
            format!(
                "{}: {} handoffs today; {}; {} s travelling beyond the map (the regional leg is {} s)",
                v.commute.name,
                v.commute.handoffs,
                legs.join(", "),
                region_time,
                crate::transport::REGION_LEG
            )
        } else {
            "nobody left for the towns after 06:00".into()
        },
    );
    // Cost: looks per handoff (deterministic), and wall time (reported).
    let looks: u64 = runs.iter().map(|r| r.looks).sum();
    let hand: usize = runs.iter().map(|r| r.handoffs.len()).sum();
    let person_days: usize = runs.iter().map(|r| r.people).sum();
    let walls: Vec<String> = runs
        .iter()
        .map(|r| {
            let off = r
                .sizes
                .iter()
                .find(|s| s.0 == 0)
                .map(|s| s.2)
                .unwrap_or(0.0);
            let on = r.sizes[0].2;
            format!(
                "{} {:.0} ms without, {:.0} ms with",
                r.name,
                off * 1000.0,
                on * 1000.0
            )
        })
        .collect();
    rep.check(
        "Finding crossings is cheap: a person is looked at only when they could have reached a district edge".into(),
        hand > 0 && looks / (person_days as u64).max(1) < 2_000,
        format!(
            "{looks} looks for {hand} handoffs over {person_days} person-days ({} looks per person-day; a look every second would be 86,400); day wall time {}",
            looks / (person_days as u64).max(1),
            walls.join("; ")
        ),
    );
    rep.runs = runs;
    rep
}

pub fn markdown(rep: &T28Report, build: &str, wall: &str) -> String {
    let pass = rep.checks.iter().filter(|c| c.pass).count();
    let mut md = format!(
        "# T-28 G1: real travel between districts, with exact resident state\n\n- Fixture: {T28_NAME} v{T28_VERSION} on {} v{} (village seed 0x{:X}, dense district seed 0x{:X}, lifecycle village seed 0x{:X})\n- Build: {build}\n- Wall time: {wall}\n- Checks: {pass} of {} pass\n\n",
        paired::PAIRED_NAME,
        paired::PAIRED_VERSION,
        paired::VILLAGE_SEED,
        paired::DENSE_SEED,
        paired::LIFE_SEED,
        rep.checks.len()
    );
    md.push_str(&format!("Each world is split into square districts {WATCH_M} m across at midnight before an ordinary weekday (a journaled command, `SetDistricts`), plus one for the region beyond the map, and watched second by second to the next midnight. A person belongs to the district they are standing, walking, driving or riding in. When they cross into another, the district they leave packs their record and the one they enter unpacks it, on that second, and the world runs on the unpacked copy. Nothing in the simulation reads the districts: they are where work and saves will be split as worlds grow.\n\n"));
    md.push_str("| Result | Check | Detail |\n|---|---|---|\n");
    for c in &rep.checks {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail.replace('|', "/")
        ));
    }
    md.push_str("\n## Districts at the end of the day\n\n");
    for r in &rep.runs {
        md.push_str(&format!("**{}** (Day {}):", r.name, r.day));
        let mut hold: BTreeMap<u32, usize> = BTreeMap::new();
        let mut moves: BTreeMap<(u32, u32), usize> = BTreeMap::new();
        for h in &r.handoffs {
            *moves.entry((h.from, h.to)).or_default() += 1;
            *hold.entry(h.to).or_default() += 1;
        }
        let busiest: Vec<String> = {
            let mut v: Vec<_> = moves.into_iter().collect();
            v.sort_by_key(|(k, n)| (std::cmp::Reverse(*n), *k));
            v.into_iter()
                .take(5)
                .map(|((a, b), n)| format!("{} to {}: {n}", district_name(a), district_name(b)))
                .collect()
        };
        md.push_str(&format!(" busiest crossings {}.\n\n", busiest.join("; ")));
    }
    md.push_str("## Not in this run (G2 and later)\n\n- Vehicles, dogs, handcarts and the crates on them are not handed over themselves yet: they go where their person goes. Shipments and money moving between districts are T-28 G2 (reconciled transfers and ledger).\n- The districts do not run on their own threads yet: the handoff is the boundary that will make that possible, and its cost is measured above.\n- Saves still hold one chunk per system; each district's checkpoint is a hash over its people, checked on load.\n- Recovery after an interrupted handoff is G2.\n");
    md
}
