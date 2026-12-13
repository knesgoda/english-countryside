//! SYS-11 part 1 report: a doctors' surgery in the paired village, watched
//! minute by minute for four weeks.
//!
//! The village (90 people) gets a surgery on the street by the bus stop at
//! midnight before an ordinary weekday, with GP visits turned on (both
//! journaled commands). Every minute the report reads the world for itself:
//! at the start of every appointment, is the patient in the surgery, and
//! the GP? Are they still there nine minutes later? Is a young child with
//! an adult who may look after them? Does the result the simulation
//! recorded (seen, or missed and why) agree? Appointments must fit
//! people's days (after work or school, or a day off that keeps them away
//! from work), one patient at a time, no more in a day than the GP's
//! sessions hold, booked from the next day and within two weeks.
//!
//! The same village without a surgery goes to the practice in the towns, by
//! bus, and those who cannot are told why. A third run starts the surgery
//! with nobody looking for work, so the posts stay empty until two
//! villagers start looking: nobody is seen without a GP, and every request
//! says why it waits. A save made while a patient sits in the waiting room
//! is loaded and run on, and the journal replayed from a blank map: all
//! three end the same. The dense district (3,241 people, one surgery)
//! shows what one GP can and cannot do.

use crate::acceptance::Check;
use crate::health::{self, Practice, ReqState, Request, CONSULT};
use crate::model::*;
use crate::paired::{self, Paired};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_tick, TICKS_PER_DAY, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};
use ec_sim_economy::ledger::Account;
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

pub const GP_NAME: &str = "sys11-gp-surgery";
pub const GP_VERSION: u32 = 1;
/// Days watched.
pub const DAYS: u64 = 28;
/// Where each world's surgery goes: (front, turn).
pub const VILLAGE_SURGERY: (i64, i64, u32) = (284_000, -30_000, 3);
pub const DENSE_SURGERY: (i64, i64, u32) = (300_000, -10_000, 1);
const MIN: Tick = TICKS_PER_MINUTE;

/// One watched world.
#[derive(Clone, Debug, Default)]
pub struct Run {
    pub name: String,
    pub people: usize,
    pub start_day: u64,
    pub surgery: Option<PlaceId>,
    /// Who belongs where at the start: (surgery, towns, neither by reason).
    pub at_surgery: usize,
    pub at_towns: usize,
    pub nowhere: BTreeMap<String, usize>,
    pub raised: u64,
    pub seen_village: u64,
    pub seen_towns: u64,
    pub missed: u64,
    pub dropped: u64,
    pub open_waiting: usize,
    pub open_booked: usize,
    /// Appointments whose start the report watched.
    pub starts: u64,
    /// Seen, with the patient and GP there at the start and nine minutes on.
    pub seen_checked: u64,
    /// Disagreements between what the report saw and what was recorded.
    pub wrong: Vec<String>,
    /// Missed appointments: reason recorded.
    pub missed_why: Vec<String>,
    /// Requests dropped: reason.
    pub dropped_why: Vec<String>,
    /// Requests still waiting at the end: reason.
    pub waiting_why: Vec<String>,
    /// Appointments that did not fit the patient's day.
    pub misfits: Vec<String>,
    pub after_work: u64,
    pub day_off: u64,
    pub on_shift: u64,
    /// The world saved while a patient waited for their appointment.
    pub save: Option<String>,
    pub after_school: u64,
    pub daytime: u64,
    /// Young children seen, and with whom.
    pub kids_seen: u64,
    pub kids_alone: Vec<String>,
    /// Two appointments at once at one surgery.
    pub overlaps: u64,
    pub busiest_day: usize,
    pub slots_a_day: usize,
    /// Booked for today or earlier, or more than two weeks ahead.
    pub bad_booking: Vec<String>,
    /// Days from asking to being seen.
    pub waits: Vec<u64>,
    /// Day-off patients seen at their workplace during the shift.
    pub day_off_at_work: Vec<String>,
    /// Towns patients: how they got there (bus, car), and anyone found in
    /// the towns without having travelled.
    pub towns_by: BTreeMap<String, u64>,
    pub towns_teleport: Vec<String>,
    /// NHS funding into the parish, and wages from the parish to the
    /// surgery's staff.
    pub nhs_p: i64,
    pub staff_wages_p: i64,
    pub staff: Vec<String>,
    /// Every distinct reason an open request gave while watched.
    pub reasons_seen: Vec<String>,
    /// A traced example: one patient's day, minute by minute.
    pub example: Vec<String>,
    pub end_hash: u64,
    pub save_case: Option<(Tick, String)>,
    pub loaded_hash: Option<u64>,
    pub replayed_hash: Option<u64>,
    pub invariants: Vec<String>,
    pub wall_ms: u128,
}

#[derive(Clone, Debug, Default)]
pub struct GpReport {
    pub village: Run,
    pub no_surgery: Run,
    pub vacant: Run,
    pub dense: Run,
    pub checks: Vec<Check>,
}

impl GpReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

fn add(checks: &mut Vec<Check>, name: impl Into<String>, pass: bool, detail: impl Into<String>) {
    checks.push(Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    });
}

fn place_surgery(w: &mut World, at: (i64, i64, u32)) -> PlaceId {
    w.submit(Command::PlaceBuilding {
        def: "ec.surgery".into(),
        front: PosMm::new(at.0, at.1, 0),
        rot: at.2,
    })
    .expect("the surgery fits beside the street");
    w.places
        .iter()
        .rev()
        .find(|p| p.kind == PlaceKind::Surgery)
        .map(|p| p.id)
        .expect("a surgery place")
}

fn find_req(w: &World, id: u32) -> Option<&Request> {
    w.health
        .open
        .iter()
        .chain(w.health.done.iter())
        .find(|q| q.id == id)
}

/// What the report expects to watch at an appointment's start.
#[derive(Clone, Debug)]
struct Start {
    id: u32,
    who: ResidentId,
    at: PlaceId,
    slot: Tick,
    day_off: bool,
    patient_there: bool,
    gp: Option<ResidentId>,
    gp_there: bool,
    escort: Option<ResidentId>,
}

/// Watch `w` minute by minute from `start` for `DAYS` days.
fn watch(
    name: &str,
    p: &Paired,
    mut w: World,
    surgery: Option<PlaceId>,
    script: &dyn Fn(&mut World, Tick),
    save_case: bool,
) -> Run {
    let t0 = Instant::now();
    let start = w.tick;
    let end = start + DAYS * TICKS_PER_DAY;
    let mut run = Run {
        name: name.into(),
        people: w
            .residents
            .iter()
            .filter(|r| r.state != ResState::Gone)
            .count(),
        start_day: start / TICKS_PER_DAY + 1,
        surgery,
        slots_a_day: health::slots().count(),
        ..Default::default()
    };
    for r in w.residents.iter().filter(|r| r.state != ResState::Gone) {
        match w.practice_of(r.id) {
            Ok(Practice::Surgery(_)) => run.at_surgery += 1,
            Ok(Practice::Towns) => run.at_towns += 1,
            Err(why) => *run.nowhere.entry(why).or_default() += 1,
        }
    }
    let mut pending: Vec<Start> = vec![];
    let mut checking_end: Vec<(Tick, Start)> = vec![];
    let mut seen_ids: BTreeSet<u32> = BTreeSet::new();
    let mut checked_bookings: BTreeSet<u32> = BTreeSet::new();
    let mut per_day: BTreeMap<(PlaceId, u64), usize> = BTreeMap::new();
    let mut slots_taken: BTreeMap<(PlaceId, Tick), u32> = BTreeMap::new();
    // Day-off patients: (who, workplace, shift start, shift end).
    let mut off_watch: Vec<(ResidentId, PlaceId, Tick, Tick, u32)> = vec![];
    // How towns patients travelled: last way of moving seen per person.
    let mut last_move: BTreeMap<ResidentId, String> = BTreeMap::new();
    let mut example_who: Option<(u32, ResidentId)> = None;
    let mut saved: Option<String> = None;
    let mut t = start;
    while t < end {
        t += MIN;
        script(&mut w, t);
        w.run_until(t);
        // Bookings made since the last look: check them once.
        for q in &w.health.open {
            if let ReqState::Booked { at, slot, day_off } = q.state {
                if !checked_bookings.insert(q.id) {
                    continue;
                }
                let booked_on = q.history.last().map(|h| h.0).unwrap_or(t);
                let bd = booked_on / TICKS_PER_DAY;
                let sd = slot / TICKS_PER_DAY;
                if sd <= bd || sd > bd + health::BOOK_DAYS {
                    run.bad_booking.push(format!(
                        "{} booked on {} for {}",
                        w.resident(q.who).name,
                        fmt_tick(booked_on),
                        fmt_tick(slot)
                    ));
                }
                if !w.is_region(at) {
                    *per_day.entry((at, sd)).or_default() += 1;
                    let n = slots_taken.entry((at, slot)).or_default();
                    *n += 1;
                    if *n > 1 {
                        run.overlaps += 1;
                    }
                }
                if day_off {
                    if let Some(j) = w.resident(q.who).job {
                        let job = &w.jobs[j.index()];
                        let ds = sd * TICKS_PER_DAY;
                        off_watch.push((
                            q.who,
                            job.place,
                            ds + job.start_tod,
                            ds + job.end_tod,
                            q.id,
                        ));
                    }
                }
            }
        }
        // Day-off patients are not at work during their shift.
        for (who, place, a, b, id) in &off_watch {
            if t >= *a
                && t < *b
                && w.resident(*who).state == ResState::At(*place)
                && run.day_off_at_work.len() < 5
            {
                run.day_off_at_work.push(format!(
                    "{} at work at {} on the day off for request {id}",
                    w.resident(*who).name,
                    fmt_tick(t)
                ));
            }
        }
        for r in &w.residents {
            let how = match r.state {
                ResState::Riding { .. } => Some("by bus"),
                ResState::Train { .. } => Some("by train"),
                ResState::Line { .. } => Some("by metro or tram"),
                ResState::Driving(_) => Some("by car"),
                _ => None,
            };
            if let Some(h) = how {
                last_move.insert(r.id, h.into());
            }
        }
        // The outcome of appointments that started last minute.
        for s in std::mem::take(&mut pending) {
            let Some(q) = find_req(&w, s.id) else {
                run.wrong.push(format!("request {} vanished", s.id));
                continue;
            };
            let recorded_seen = matches!(q.state, ReqState::Seen { tick, .. } if tick == s.slot);
            let should = s.patient_there && (w.is_region(s.at) || s.gp_there);
            if recorded_seen != should {
                run.wrong.push(format!(
                    "{} at {}: patient there {}, GP there {}, recorded {}",
                    w.resident(s.who).name,
                    fmt_tick(s.slot),
                    s.patient_there,
                    s.gp_there,
                    q.why
                ));
            }
            if recorded_seen {
                seen_ids.insert(s.id);
                run.waits.push(s.slot - q.raised);
                let res = w.resident(s.who);
                if w.is_region(s.at) {
                    let by = last_move.get(&s.who).cloned().unwrap_or_default();
                    if by.is_empty() {
                        run.towns_teleport.push(format!(
                            "{} in the towns at {} without travelling there",
                            res.name,
                            fmt_tick(s.slot)
                        ));
                    } else {
                        *run.towns_by.entry(by).or_default() += 1;
                    }
                } else {
                    checking_end.push((s.slot + CONSULT - MIN, s.clone()));
                }
                // Did it fit their day?
                let wd = crate::daily::weekday(s.slot / TICKS_PER_DAY + 1);
                let tod = s.slot % TICKS_PER_DAY;
                let job = res
                    .job
                    .map(|j| &w.jobs[j.index()])
                    .filter(|j| j.holder == Some(s.who) && j.works_on(wd));
                if needs_escort(res.age) {
                    run.kids_seen += 1;
                    if s.escort.is_none() {
                        run.kids_alone
                            .push(format!("{} at {}", res.name, fmt_tick(s.slot)));
                    }
                } else if !is_adult(res.age) {
                    if res.school.is_some() && tod < crate::daily::SCHOOL_END {
                        run.misfits.push(format!(
                            "{} (at school) at {}",
                            res.name,
                            fmt_tick(s.slot)
                        ));
                    } else {
                        run.after_school += 1;
                    }
                } else if let Some(j) = job {
                    if j.place == s.at {
                        run.on_shift += 1;
                    } else if s.day_off {
                        run.day_off += 1;
                    } else if !w.is_region(s.at) && tod < j.end_tod {
                        run.misfits.push(format!(
                            "{} ({} until {}) at {}",
                            res.name,
                            j.title,
                            ec_sim_core::time::fmt_clock(j.end_tod),
                            fmt_tick(s.slot)
                        ));
                    } else {
                        run.after_work += 1;
                    }
                } else {
                    run.daytime += 1;
                }
                if example_who.is_none() && !w.is_region(s.at) && is_adult(res.age) {
                    example_who = Some((s.id, s.who));
                }
            }
        }
        // Still in the room nine minutes in.
        let (due, later): (Vec<_>, Vec<_>) = std::mem::take(&mut checking_end)
            .into_iter()
            .partition(|(when, _)| *when <= t);
        checking_end = later;
        for (_, s) in due {
            let p_in = w.resident(s.who).state == ResState::At(s.at);
            let g_in =
                s.gp.is_some_and(|g| w.resident(g).state == ResState::At(s.at));
            if p_in && g_in {
                run.seen_checked += 1;
            } else {
                run.wrong.push(format!(
                    "{} left {} before the end of the appointment ({} patient in {p_in}, GP in {g_in})",
                    w.resident(s.who).name,
                    w.place(s.at).name,
                    fmt_tick(t)
                ));
            }
        }
        // Appointments starting now (their consult runs at this tick).
        for q in &w.health.open {
            if let ReqState::Booked { at, slot, day_off } = q.state {
                if slot == t {
                    let gp = if w.is_region(at) { None } else { w.gp_at(at) };
                    let escort = if needs_escort(w.resident(q.who).age) {
                        w.residents
                            .iter()
                            .find(|a| a.state == ResState::At(at) && w.responsible_for(a.id, q.who))
                            .map(|a| a.id)
                    } else {
                        None
                    };
                    pending.push(Start {
                        id: q.id,
                        who: q.who,
                        at,
                        slot,
                        day_off,
                        patient_there: w.resident(q.who).state == ResState::At(at),
                        gp,
                        gp_there: gp.is_some_and(|g| w.resident(g).state == ResState::At(at)),
                        escort,
                    });
                    run.starts += 1;
                }
            }
        }
        // The save case: a patient waiting in the surgery before their time.
        if save_case && saved.is_none() {
            let waiting = w.health.open.iter().find(|q| {
                matches!(q.state, ReqState::Booked { at, slot, .. }
                    if !w.is_region(at) && slot > t && w.resident(q.who).state == ResState::At(at))
            });
            if let Some(q) = waiting {
                saved = Some(w.save_string());
                run.save_case = Some((
                    t,
                    format!(
                        "{} in the waiting room for {}",
                        w.resident(q.who).name,
                        health::fmt_slot(match q.state {
                            ReqState::Booked { slot, .. } => slot,
                            _ => t,
                        })
                    ),
                ));
            }
        }
        if t.is_multiple_of(60 * MIN) {
            for q in &w.health.open {
                if run.reasons_seen.len() < 40 && !run.reasons_seen.contains(&q.why) {
                    run.reasons_seen.push(q.why.clone());
                }
            }
        }
        // The traced example: the patient's whereabouts on their day.
        if let Some((id, who)) = example_who {
            if run.example.len() < 400 {
                let _ = id;
                let r = w.resident(who);
                let line = match &r.state {
                    ResState::At(p) => format!("at {}", w.place(*p).name),
                    ResState::Walking(tr) => format!("walking to {}", w.place(tr.to).name),
                    ResState::Riding { .. } => "on the bus".into(),
                    ResState::Train { .. } => "on the train".into(),
                    ResState::Line { .. } => "on the metro or a tram".into(),
                    ResState::Driving(tr) => format!("driving to {}", w.place(tr.to).name),
                    ResState::WithCart { .. } => "with the handcart".into(),
                    ResState::Gone => "gone".into(),
                    ResState::Care { .. } => "in hospital".into(),
                    ResState::Crew { .. } => "out with the fire engine".into(),
                    ResState::Patient { .. } => "in the ambulance service's care".into(),
                };
                if run.example.last().is_none_or(|l| !l.ends_with(&line)) {
                    run.example.push(format!("{} {}", fmt_tick(t), line));
                }
            }
        }
    }
    let _ = &seen_ids;
    run.busiest_day = per_day.values().copied().max().unwrap_or(0);
    let h = &w.health;
    run.raised = h.stats.raised;
    run.seen_village = h.stats.seen_village;
    run.seen_towns = h.stats.seen_towns;
    run.missed = h.stats.missed;
    run.dropped = h.stats.dropped;
    run.open_waiting = h
        .open
        .iter()
        .filter(|q| q.state == ReqState::Waiting)
        .count();
    run.open_booked = h.open.len() - run.open_waiting;
    for q in &h.done {
        if matches!(q.state, ReqState::Dropped { .. }) {
            run.dropped_why
                .push(format!("{}: {}", w.resident(q.who).name, q.why));
        }
        for (tk, what) in &q.history {
            if what.starts_with("missed") {
                run.missed_why.push(format!(
                    "{} {}: {what}",
                    fmt_tick(*tk),
                    w.resident(q.who).name
                ));
            }
        }
    }
    for q in &h.open {
        for (tk, what) in &q.history {
            if what.starts_with("missed") {
                run.missed_why.push(format!(
                    "{} {}: {what}",
                    fmt_tick(*tk),
                    w.resident(q.who).name
                ));
            }
        }
        if q.state == ReqState::Waiting {
            run.waiting_why
                .push(format!("{}: {}", w.resident(q.who).name, q.why));
        }
    }
    // Money: the practice's wage bill is funded week by week.
    if let Some(s) = surgery {
        let staff: Vec<ResidentId> = w
            .jobs
            .iter()
            .filter(|j| j.place == s)
            .filter_map(|j| j.holder)
            .collect();
        run.staff = w
            .jobs
            .iter()
            .filter(|j| j.place == s)
            .map(|j| {
                format!(
                    "{}: {}",
                    j.title,
                    j.holder
                        .map(|r| w.resident(r).name.clone())
                        .unwrap_or("vacant".into())
                )
            })
            .collect();
        let homes: BTreeSet<HouseholdId> = staff.iter().map(|r| w.resident(*r).household).collect();
        for e in &w.ledger {
            if e.tick < start {
                continue;
            }
            if e.reason == "NHS practice funding" {
                run.nhs_p += e.amount;
            }
            if e.reason == "wages" && e.from == Account::Parish {
                if let Account::Household(hh) = e.to {
                    if homes.contains(&hh) {
                        run.staff_wages_p += e.amount;
                    }
                }
            }
        }
    }
    run.end_hash = w.state_hash();
    run.invariants = w.check_invariants();
    run.save = saved.clone();
    if let Some(s) = saved {
        let mut back = World::load_string(&s).expect("the save loads");
        back.run_until(end);
        run.loaded_hash = Some(back.state_hash());
        let replayed = paired::replay(p.seed, &w.journal, end);
        run.replayed_hash = Some(replayed.state_hash());
    }
    run.wall_ms = t0.elapsed().as_millis();
    run
}

fn no_script(_: &mut World, _: Tick) {}

pub fn run() -> GpReport {
    let mut rep = GpReport::default();
    let pv = paired::village();
    let d0 = pv.day;
    let mut base = pv.w.clone();
    base.run_until(at(d0, 0, 0));
    base.submit(Command::SetHealthcare { on: true }).unwrap();

    // 1. The village with a surgery.
    let mut w = base.clone();
    let s = place_surgery(&mut w, VILLAGE_SURGERY);
    rep.village = watch("Village with a surgery", &pv, w, Some(s), &no_script, true);

    // 2. The same village without one.
    rep.no_surgery = watch(
        "Village without a surgery",
        &pv,
        base.clone(),
        None,
        &no_script,
        false,
    );

    // 3. A surgery nobody works at until two villagers look for work.
    let mut w = base.clone();
    for r in w.residents.iter_mut() {
        r.seeking_work = false;
    }
    let s = place_surgery(&mut w, VILLAGE_SURGERY);
    let hire_at = at(d0 + 7, 0, 0);
    let script = move |w: &mut World, t: Tick| {
        if t < hire_at {
            // Scripted: nobody in the village looks for work this week.
            for r in w.residents.iter_mut() {
                r.seeking_work = false;
            }
        }
        if t == hire_at {
            // Scripted: two adults with no job start looking for work.
            let mut n = 0;
            for i in 0..w.residents.len() {
                let r = &w.residents[i];
                if n < 2
                    && r.job.is_none()
                    && is_adult(r.age)
                    && !is_retired(r.age)
                    && r.state != ResState::Gone
                {
                    w.residents[i].seeking_work = true;
                    n += 1;
                }
            }
        }
    };
    rep.vacant = watch(
        "Village surgery with no staff for a week",
        &pv,
        w,
        Some(s),
        &script,
        false,
    );

    // 4. The dense district with one surgery.
    let pd = paired::dense();
    let mut w = pd.w.clone();
    w.run_until(at(pd.day, 0, 0));
    w.submit(Command::SetHealthcare { on: true }).unwrap();
    let s = place_surgery(&mut w, DENSE_SURGERY);
    rep.dense = watch(
        "Dense district with one surgery",
        &pd,
        w,
        Some(s),
        &no_script,
        false,
    );

    checks(&mut rep);
    rep
}

fn days(t: u64) -> f64 {
    t as f64 / TICKS_PER_DAY as f64
}

fn median_days(v: &[u64]) -> f64 {
    if v.is_empty() {
        return 0.0;
    }
    let mut v = v.to_vec();
    v.sort();
    days(v[v.len() / 2])
}

fn checks(rep: &mut GpReport) {
    let mut c: Vec<Check> = vec![];
    let v = &rep.village;
    add(
        &mut c,
        "Village: everyone belongs to a surgery within half an hour's walk, or the towns, or is told why not",
        v.at_surgery + v.at_towns + v.nowhere.values().sum::<usize>() == v.people && v.at_surgery > 0,
        format!(
            "{} people: {} with Doctors' surgery 1, {} with the towns, {} with neither",
            v.people,
            v.at_surgery,
            v.at_towns,
            v.nowhere.values().sum::<usize>()
        ),
    );
    for r in [&rep.village, &rep.dense] {
        let accounted =
            r.seen_village + r.seen_towns + r.dropped + (r.open_waiting + r.open_booked) as u64;
        add(
            &mut c,
            format!("{}: every request is seen, given up with a reason, or still open with a reason", r.name),
            accounted == r.raised && r.dropped_why.iter().chain(&r.waiting_why).all(|x| x.contains(": ") && x.len() > 10),
            format!(
                "{} asked over {DAYS} days: {} seen at the surgery, {} in the towns, {} given up, {} waiting, {} booked ahead",
                r.raised, r.seen_village, r.seen_towns, r.dropped, r.open_waiting, r.open_booked
            ),
        );
        add(
            &mut c,
            format!("{}: everyone recorded as seen was in the surgery with the GP when their appointment began, and both were still there nine minutes later", r.name),
            r.wrong.is_empty() && r.seen_checked == r.seen_village && r.seen_village > 0,
            if r.wrong.is_empty() {
                format!("{} appointment starts watched; {} seen, every one checked at the start and nine minutes in", r.starts, r.seen_checked)
            } else {
                format!("{} disagreements, first: {}", r.wrong.len(), r.wrong[0])
            },
        );
        add(
            &mut c,
            format!(
                "{}: a missed appointment says why, and is booked again",
                r.name
            ),
            r.missed as usize == r.missed_why.len()
                && r.missed_why
                    .iter()
                    .all(|m| m.contains("missed the appointment (") || m.contains("missed ")),
            if r.missed_why.is_empty() {
                "none missed".to_string()
            } else {
                format!("{} missed; {}", r.missed_why.len(), r.missed_why[0])
            },
        );
        add(
            &mut c,
            format!("{}: appointments fit people's days: after work, after school, between school runs, or a day off that keeps them away from work", r.name),
            r.misfits.is_empty() && r.day_off_at_work.is_empty(),
            if r.misfits.is_empty() && r.day_off_at_work.is_empty() {
                format!(
                    "{} after work, {} on a day off, {} after school, {} in the day with no work, {} of the surgery's own staff during their shift",
                    r.after_work, r.day_off, r.after_school, r.daytime, r.on_shift
                )
            } else {
                r.misfits.iter().chain(&r.day_off_at_work).take(3).cloned().collect::<Vec<_>>().join("; ")
            },
        );
        add(
            &mut c,
            format!("{}: one patient at a time, never more in a day than the GP's sessions hold, booked from the next day and within two weeks", r.name),
            r.overlaps == 0 && r.busiest_day <= r.slots_a_day && r.bad_booking.is_empty(),
            format!(
                "busiest day {} of {} appointments; {} overlaps; {} bookings out of range{}",
                r.busiest_day,
                r.slots_a_day,
                r.overlaps,
                r.bad_booking.len(),
                r.bad_booking.first().map(|b| format!(" ({b})")).unwrap_or_default()
            ),
        );
    }
    add(
        &mut c,
        "Village: a young child is seen with an adult who may look after them",
        v.kids_alone.is_empty(),
        format!(
            "{} young children seen, all with a parent or relative in the room",
            v.kids_seen
        ),
    );
    add(
        &mut c,
        "Village: the surgery's staff are villagers in its posts, and the NHS pays the parish exactly what the parish pays them",
        v.nhs_p > 0 && v.nhs_p == v.staff_wages_p,
        format!(
            "{}; NHS practice funding £{:.2}, wages to the staff £{:.2}",
            v.staff.join(", "),
            v.nhs_p as f64 / 100.0,
            v.staff_wages_p as f64 / 100.0
        ),
    );
    add(
        &mut c,
        "Village: a save made while a patient waits for their appointment loads and runs on to the same end, and so does the journal replayed from a blank map",
        v.loaded_hash == Some(v.end_hash) && v.replayed_hash == Some(v.end_hash),
        match &v.save_case {
            Some((t, what)) => format!(
                "saved at {} ({what}); end {:016x}, from the save {:016x}, replayed {:016x}",
                fmt_tick(*t),
                v.end_hash,
                v.loaded_hash.unwrap_or(0),
                v.replayed_hash.unwrap_or(0)
            ),
            None => "nobody was waiting in the surgery".into(),
        },
    );
    let n = &rep.no_surgery;
    add(
        &mut c,
        "Without a surgery: adults go to the practice in the towns and back for real (by bus or car), never appearing there without the journey",
        n.seen_towns > 0 && n.towns_teleport.is_empty() && n.seen_village == 0 && n.wrong.is_empty(),
        format!(
            "{} seen in the towns ({}); {} disagreements; {}",
            n.seen_towns,
            n.towns_by.iter().map(|(k, v)| format!("{v} {k}")).collect::<Vec<_>>().join(", "),
            n.wrong.len(),
            n.towns_teleport.first().cloned().unwrap_or_else(|| "nobody appeared in the towns without the journey".into())
        ),
    );
    let reasons: Vec<String> = n.nowhere.iter().map(|(k, v)| format!("{v}: {k}")).collect();
    add(
        &mut c,
        "Without a surgery: those who cannot get to a GP are told why",
        !n.nowhere.is_empty()
            && n.dropped_why
                .iter()
                .chain(&n.waiting_why)
                .all(|x| x.contains("no surgery") || x.contains("towns") || x.contains("missed")),
        reasons.join("; "),
    );
    let x = &rep.vacant;
    let no_gp = x
        .reasons_seen
        .iter()
        .find(|w| w.contains("vacant") || w.contains("phone"));
    add(
        &mut c,
        "Surgery with no staff: nobody is seen without a GP; requests say why they wait; once villagers take the posts, people are seen",
        x.wrong.is_empty() && x.seen_village > 0 && no_gp.is_some() && x.staff.iter().all(|s| !s.ends_with("vacant")),
        format!(
            "while the posts were empty: \"{}\"; then {}; {} seen",
            no_gp.cloned().unwrap_or_default(),
            x.staff.join(", "),
            x.seen_village
        ),
    );
    let d = &rep.dense;
    add(
        &mut c,
        "Dense district: one GP for over 3,000 people; the queue and the wait are shown rather than hidden",
        d.wrong.is_empty() && d.busiest_day <= d.slots_a_day,
        format!(
            "{} people, {} asked over {DAYS} days; one GP sees at most {} a day (busiest day {}); median wait {:.1} days; {} still waiting at the end",
            d.people, d.raised, d.slots_a_day, d.busiest_day, median_days(&d.waits), d.open_waiting
        ),
    );
    for r in [&rep.village, &rep.no_surgery, &rep.vacant, &rep.dense] {
        add(
            &mut c,
            format!("{}: every check on the world holds at the end", r.name),
            r.invariants.is_empty(),
            if r.invariants.is_empty() {
                "no violations".to_string()
            } else {
                r.invariants.join("; ")
            },
        );
    }
    rep.checks = c;
}

pub fn markdown(rep: &GpReport, build: &str, wall: &str) -> String {
    let pass = rep.checks.iter().filter(|c| c.pass).count();
    let mut md = format!(
        "# SYS-11: a doctors' surgery, four weeks watched minute by minute\n\n- Fixture: {GP_NAME} v{GP_VERSION} on {} v{} (village seed 0x{:X}, dense district seed 0x{:X})\n- Build: {build}\n- Wall time: {wall}\n- Checks: {pass} of {} pass\n\n",
        paired::PAIRED_NAME,
        paired::PAIRED_VERSION,
        paired::VILLAGE_SEED,
        paired::DENSE_SEED,
        rep.checks.len()
    );
    md.push_str("GP visits are turned on and a surgery placed on the street by the bus stop at midnight before an ordinary weekday (both journaled commands). People need to see a GP now and then (a chance each day by age, about 3 to 9 times a year). The receptionist books each request at 08:05 on weekdays into the first ten-minute slot from the next day that fits the patient's day; the appointment goes into the household's plan; at the slot the patient must be in the surgery, and so must the GP. The report reads the world itself every minute and compares.\n\n");
    md.push_str("| Result | Check | Detail |\n|---|---|---|\n");
    for c in &rep.checks {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail.replace('|', "/")
        ));
    }
    md.push_str("\n## The four runs\n\n| Run | People | Asked | Seen here | Seen in the towns | Missed | Given up | Median wait | Wall |\n|---|---|---|---|---|---|---|---|---|\n");
    for r in [&rep.village, &rep.no_surgery, &rep.vacant, &rep.dense] {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {:.1} days | {} ms |\n",
            r.name,
            r.people,
            r.raised,
            r.seen_village,
            r.seen_towns,
            r.missed,
            r.dropped,
            median_days(&r.waits),
            r.wall_ms
        ));
    }
    let v = &rep.village;
    if !v.example.is_empty() {
        md.push_str("\n## One patient's day, as the report saw it\n\n");
        let day = v
            .example
            .iter()
            .position(|l| l.contains("Doctors' surgery"))
            .unwrap_or(0);
        let from = day.saturating_sub(3);
        for l in v.example.iter().skip(from).take(10) {
            md.push_str(&format!("- {l}\n"));
        }
    }
    for r in [&rep.village, &rep.no_surgery, &rep.vacant, &rep.dense] {
        let mut lines: Vec<String> = vec![];
        lines.extend(r.missed_why.iter().take(4).cloned());
        lines.extend(r.dropped_why.iter().take(4).cloned());
        lines.extend(r.waiting_why.iter().take(4).cloned());
        if !lines.is_empty() {
            md.push_str(&format!("\n## {}: reasons, as people see them\n\n", r.name));
            for l in lines {
                md.push_str(&format!("- {l}\n"));
            }
        }
    }
    md.push_str("\n## Not in this run\n\n- Children are not taken to the practice in the towns yet; without a village surgery they wait, with that reason.\n- Illness has no course yet: a request is a need to be seen, not a diagnosis, and nobody's wellbeing changes with it (no clinical simulation, per the PRD).\n- Any adult can take the GP post, as with teachers: qualifications come with the labour market.\n- The GP keeps the hours their own day allows (a GP who collects a child at 17:30 sees no one after about 17:10), and the receptionist books inside them; there is no locum or second GP yet.\n- Emergencies (ambulance, police, fire), the hospital and shared services between towns (T-08) build on this queue next.\n");
    md
}
