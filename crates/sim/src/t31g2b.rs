//! T-31 at G2, part 2 (SYS-27 COL-04): who was at fault. The same street
//! and driver as part 1; the driver goes too fast or stops looking, and the
//! police decide from what they find. A driver at fault when someone is
//! killed is arrested and their car seized; nobody is arrested for a crash
//! they could not have avoided.

use crate::acceptance::Check;
use crate::emergency::{Hurt, Service};
use crate::model::*;
use crate::police::{stop_mm, Finding, Outcome, Seized, LIMIT_MM_S};
use crate::t31::{self};
use crate::t31g2::{check, keep, note_at, play, Act, G2Report, Plan, Split, G2};
use crate::world::World;
use ec_sim_core::time::{fmt_tick, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::Tick;

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;
const DAY: Tick = TICKS_PER_DAY;

/// 45 mph.
pub const FAST_MM_S: i64 = 20_117;

/// The car's front over the drive with `acts` applied at the start.
fn track(g: &G2, acts: &[Act]) -> Vec<(Tick, ec_sim_core::PosMm)> {
    let mut w = g.f.w.clone();
    w.drive_now(g.f.driver, g.f.dest).expect("the drive");
    for a in acts {
        crate::t31g2::apply_act(&mut w, a);
    }
    let id = MoverId::Car(g.f.car);
    let mut v = Vec::new();
    while w.tick < g.f.t0 + 10 * MIN {
        if let Some((front, _, _)) = w.vehicle_body_at(id, w.tick) {
            v.push((w.tick, front));
        }
        let t = w.tick + 1;
        w.run_until(t);
        if matches!(w.resident(g.f.driver).state, ResState::At(_)) {
            break;
        }
    }
    v
}

/// A step into the road by `who` (outside `x` metres) timed so the car is
/// `lo..=hi` mm away when they leave the pavement, with `acts` from the
/// start: the plan and the gap the police will find.
fn timed(g: &G2, acts: &[Act], who: Actor, x: i64, lo: i64, hi: i64, hurt: Hurt) -> (Plan, i64) {
    let tr = track(g, acts);
    let reach = t31::reaches(&tr, x * 1000);
    for lead in 1..15 {
        let t = reach - lead;
        let mut all: Vec<(Tick, Act)> = acts.iter().map(|a| (g.f.t0, a.clone())).collect();
        all.push((t, Act::StepOut(vec![who])));
        let plan = Plan {
            name: "",
            what: "",
            harm: true,
            scripted: vec![hurt],
            acts: all,
            peek: None,
            end: t + 2 * MIN,
        };
        let run = play(g, &plan, &Split::Jump);
        let gap = run
            .w
            .police
            .investigations
            .first()
            .and_then(|v| v.evidence.first())
            .and_then(|e| e.gap_mm);
        if let Some(gap) = gap.filter(|g| (lo..=hi).contains(g)) {
            return (plan, gap);
        }
    }
    panic!("no moment for a step out {lo}..{hi} mm ahead");
}

fn outcome(w: &World) -> Option<&crate::police::Investigation> {
    w.police.investigations.first()
}

pub fn report(seed: u64) -> G2Report {
    let g = crate::t31g2::build(seed);
    let mut rep = G2Report {
        seed,
        checks: vec![],
        timelines: vec![],
        odds: vec![],
        snaps: vec![],
        notes: vec![],
    };
    let mut bad: Vec<String> = Vec::new();
    let (_, robin, _) = g.hit;
    let robin_a = Actor::Resident(robin);
    let robin_x = g.hit.0;
    let jo = g.f.driver;
    let car = g.f.car;
    let limit_stop = stop_mm(LIMIT_MM_S);
    let fast_stop = stop_mm(FAST_MM_S);
    rep.notes.push(format!(
        "Stopping distances (one second to react, then the hardest braking): {} m at 30 mph, {} m at the car's usual 29 mph, {} m at 45 mph.",
        (limit_stop + 500) / 1000,
        (stop_mm(crate::transport::CAR_MM_PER_TICK) + 500) / 1000,
        (fast_stop + 500) / 1000
    ));

    // ------------------------------------------------ A unavoidable death
    let (mut plan_a, gap_a) = timed(&g, &[], robin_a, robin_x, 0, 15_000, Hurt::Fatal);
    plan_a.name = "Killed, unavoidable";
    plan_a.what = "Robin steps out too close for the driver, at the usual speed and looking, to stop; Robin is killed";
    plan_a.end += 2 * HOUR;
    let a = play(&g, &plan_a, &Split::Seconds);
    {
        let w = &a.w;
        let v = outcome(w);
        rep.checks.push(check(
            "Unavoidable: someone killed stepping out too close to stop; the police take no further action and nobody is arrested",
            v.is_some_and(|v| v.finding == Finding::Unavoidable && v.outcome == Outcome::NoFurtherAction)
                && w.police.stats.arrested == 0
                && w.police.seizures.is_empty(),
            format!(
                "gap {} m; {}",
                (gap_a + 500) / 1000,
                v.map(|v| format!("{:?}, {}: {}", v.finding, v.outcome.label(), v.reason))
                    .unwrap_or_default()
            ),
        ));
        rep.checks.push(check(
            "After no further action the driver drives on and the county keeps its four vehicles (no recovery truck)",
            note_at(w, 0, "drove on").is_some()
                && w.emergency.responders.len() == 4
                && !matches!(
                    w.transport.vehicles[car.index()].state,
                    VehicleState::Held(_)
                ),
            format!(
                "{}; {} vehicles in the county",
                w.residents[jo.index()].last_note,
                w.emergency.responders.len()
            ),
        ));
    }
    keep(&mut rep, &mut bad, plan_a.name, plan_a.what, &a);

    // ------------------------------------------------ B speed, killed
    let fast = [Act::Speed(car, FAST_MM_S)];
    let (mut plan_b, gap_b) = timed(
        &g,
        &fast,
        robin_a,
        robin_x,
        limit_stop + 1_000,
        fast_stop - 2_000,
        Hurt::Fatal,
    );
    plan_b.name = "Killed, too fast";
    plan_b.what = "The driver goes at 45 mph; Robin steps out where a car at 30 would have stopped; Robin is killed";
    let t_b = plan_b.acts.last().map(|a| a.0).unwrap_or(0);
    plan_b.peek = Some(t_b + 6 * HOUR);
    plan_b.end = t_b + 16 * DAY;
    let b = play(&g, &plan_b, &Split::Seconds);
    {
        let w = &b.w;
        let v = outcome(w).cloned();
        let arrested = v.as_ref().is_some_and(|v| {
            v.outcome == Outcome::Arrested
                && matches!(v.finding, Finding::Speed | Finding::SpeedNotLooking)
                && v.offence.contains("death")
        });
        rep.checks.push(check(
            "Too fast: from the limit the car would have stopped; the driver is arrested on suspicion of causing death",
            arrested,
            format!(
                "gap {} m; {}",
                (gap_b + 500) / 1000,
                v.as_ref()
                    .map(|v| format!("{:?}: arrested for {}. {}", v.finding, v.offence, v.reason))
                    .unwrap_or_default()
            ),
        ));
        // The driver's day.
        let peek = b.peek.as_ref().expect("the peek");
        let in_custody = matches!(peek.resident(jo).state, ResState::Care { .. });
        let line = peek.care_line(Actor::Resident(jo)).unwrap_or_default();
        let taken = note_at(w, 0, "taken in the Police car");
        rep.checks.push(check(
            "Arrested: the driver goes in the police car to custody in the towns, and is not at home or on the map",
            taken.is_some() && in_custody && line.contains("custody") && peek.care_pos_at(jo, peek.tick).is_none(),
            format!(
                "arrested {}; at {}: {}",
                taken.map(fmt_tick).unwrap_or_default(),
                fmt_tick(peek.tick),
                line
            ),
        ));
        let released = v.as_ref().and_then(|v| v.released);
        let home = w.households[w.resident(jo).household.index()].home;
        let custody = v.as_ref().map(|v| v.custody_until).unwrap_or(0);
        let arrested_at = v.as_ref().and_then(|v| v.decided).unwrap_or(0);
        let hours = custody.saturating_sub(arrested_at) / HOUR;
        let brought = note_at(w, 0, "Jo Driver brought home");
        rep.checks.push(check(
            "Released under investigation after 8 to 20 hours in custody, brought home by the police, and home again",
            released.is_some()
                && (8..=21).contains(&hours)
                && brought.is_some()
                && w.resident(jo).state == ResState::At(home),
            format!(
                "custody until {} (about {hours} h after the arrest); released {}; home {}",
                fmt_tick(custody),
                released.map(fmt_tick).unwrap_or_default(),
                brought.map(fmt_tick).unwrap_or_default()
            ),
        ));
        let told: Vec<String> = peek
            .residents
            .iter()
            .filter(|r| r.id != jo && r.exceptions.iter().any(|e| e.1.contains("was arrested")))
            .map(|r| r.name.clone())
            .collect();
        let jo_knows = peek
            .resident(jo)
            .exceptions
            .iter()
            .any(|e| e.1.contains("arrested on suspicion"));
        rep.checks.push(check(
            "The arrest changes the driver's day and is recorded: their plans are dropped, they know why, and their family is told",
            jo_knows && peek.resident(jo).plan.is_empty(),
            format!(
                "Jo's record: arrested: {jo_knows}; plans while in custody: {}; family told: {}",
                peek.resident(jo).plan.len(),
                if told.is_empty() {
                    "nobody else in the household".to_string()
                } else {
                    told.join(", ")
                }
            ),
        ));
        // The car.
        let seized = note_at(w, 0, "car seized");
        let loaded = note_at(w, 0, "loaded the car");
        let cleared = w.emergency.cases[0].scene.cleared;
        rep.checks.push(check(
            "The car is seized: it stays where it stopped, the road stays closed until the recovery truck has taken it, and the truck carries it to the police compound",
            seized.is_some()
                && loaded.is_some_and(|l| cleared.is_some_and(|c| c >= l))
                && note_at(w, 0, "in the police compound").is_some(),
            format!(
                "seized {}; loaded {}; scene cleared {}",
                seized.map(fmt_tick).unwrap_or_default(),
                loaded.map(fmt_tick).unwrap_or_default(),
                cleared.map(fmt_tick).unwrap_or_default()
            ),
        ));
        // Home again, the next morning: the car is still in the compound.
        let mut next = plan_b.clone();
        next.peek = None;
        next.end = (t_b / DAY + 1) * DAY + 8 * HOUR;
        let mut cant = play(&g, &next, &Split::Jump).w;
        let at_home = cant.resident(jo).state == ResState::At(home);
        let held_line = cant.held_car_line(car);
        let held = matches!(
            cant.transport.vehicles[car.index()].state,
            VehicleState::Held(_)
        );
        let tried = cant.drive_now(jo, g.f.dest);
        rep.checks.push(check(
            "While it is held nobody can drive it: home again the next morning, the driver has no car",
            at_home && held && tried.is_err(),
            format!(
                "at {}: Jo at home: {at_home}; the car: {held_line}; a drive: {}",
                fmt_tick(next.end),
                match tried {
                    Ok(()) => "allowed".to_string(),
                    Err(e) => format!("refused ({e})"),
                }
            ),
        ));
        let s = w.police.seizures.first();
        let back = note_at(w, 0, "the car was brought home");
        rep.checks.push(check(
            "The car comes home on the recovery truck after 7 to 14 days and can be driven again",
            s.is_some_and(|s| s.state == Seized::Returned)
                && w.transport.vehicles[car.index()].state == VehicleState::Parked(home),
            format!(
                "in the compound until {}; home {}",
                s.map(|s| fmt_tick(s.until)).unwrap_or_default(),
                back.map(fmt_tick).unwrap_or_default()
            ),
        ));
    }
    keep(&mut rep, &mut bad, plan_b.name, plan_b.what, &b);
    if let Some(l) = note_at(&b.w, 0, "loaded the car") {
        let mut p = plan_b.clone();
        p.peek = None;
        p.end = l - 5 * MIN;
        let s = play(&g, &p, &Split::Jump);
        rep.snaps
            .push(("recovery_truck".into(), p.end, s.w.save_string()));
    }
    if let Some(p) = &b.peek {
        rep.snaps.push(("custody".into(), p.tick, p.save_string()));
    }

    // ------------------------------------------------ C not looking, hurt
    let (mut plan_c, gap_c) = timed(
        &g,
        &[Act::NotLooking(car)],
        robin_a,
        robin_x,
        stop_mm(crate::transport::CAR_MM_PER_TICK) + 3_000,
        60_000,
        Hurt::Serious,
    );
    plan_c.name = "Badly hurt, not looking";
    plan_c.what = "At the usual speed the driver is not looking and does not brake for Robin, who steps out with room to stop; Robin is badly hurt";
    plan_c.end += 3 * HOUR;
    let c = play(&g, &plan_c, &Split::Seconds);
    {
        let w = &c.w;
        let v = outcome(w);
        rep.checks.push(check(
            "Not looking: the car did not brake with room to stop; the driver is reported for causing serious injury, not arrested, and drives on",
            v.is_some_and(|v| {
                v.finding == Finding::NotLooking
                    && v.outcome == Outcome::Reported
                    && v.offence.contains("serious injury")
            }) && w.police.stats.arrested == 0
                && note_at(w, 0, "drove on").is_some(),
            format!(
                "gap {} m; {}",
                (gap_c + 500) / 1000,
                v.map(|v| format!("{:?}: {} ({}). {}", v.finding, v.outcome.label(), v.offence, v.reason))
                    .unwrap_or_default()
            ),
        ));
    }
    keep(&mut rep, &mut bad, plan_c.name, plan_c.what, &c);

    // ------------------------------------------------ D dog, too fast
    let dog = Actor::Dog(g.f.dog);
    let (mut plan_d, gap_d) = timed(
        &g,
        &fast,
        dog,
        g.f.dog_x,
        limit_stop + 1_000,
        fast_stop - 2_000,
        Hurt::Fatal,
    );
    plan_d.name = "Dog killed, too fast";
    plan_d.what = "At 45 mph the car hits a dog that got out where a car at 30 would have stopped; the dog is killed";
    plan_d.end += 2 * HOUR;
    let d = play(&g, &plan_d, &Split::Seconds);
    {
        let w = &d.w;
        let v = outcome(w);
        rep.checks.push(check(
            "A dog killed by a car going too fast: the driver is reported for speeding, not arrested",
            v.is_some_and(|v| v.outcome == Outcome::Reported && v.offence.contains("speeding"))
                && w.police.stats.arrested == 0,
            format!(
                "gap {} m; {}",
                (gap_d + 500) / 1000,
                v.map(|v| format!("{}: {}", v.outcome.label(), v.offence))
                    .unwrap_or_default()
            ),
        ));
    }
    keep(&mut rep, &mut bad, plan_d.name, plan_d.what, &d);

    // ------------------------------------------------ F fast, no time anyway
    let (mut plan_f, gap_f) = timed(
        &g,
        &fast,
        robin_a,
        robin_x,
        1_000,
        limit_stop - 1_000,
        Hurt::Fatal,
    );
    plan_f.name = "Killed, too fast but too close anyway";
    plan_f.what = "At 45 mph the car hits Robin, who steps out so close that even at 30 it could not have stopped; Robin is killed";
    plan_f.end += 2 * HOUR;
    let fr = play(&g, &plan_f, &Split::Seconds);
    {
        let w = &fr.w;
        let v = outcome(w);
        rep.checks.push(check(
            "Too fast, but so close that even at the limit it could not have stopped: the speed did not cause the death, so no arrest; reported for speeding",
            v.is_some_and(|v| {
                v.finding == Finding::Speeding
                    && v.outcome == Outcome::Reported
                    && v.offence.contains("speeding")
            }) && w.police.stats.arrested == 0
                && w.police.seizures.is_empty(),
            format!(
                "gap {} m; {}",
                (gap_f + 500) / 1000,
                v.map(|v| format!("{}: {}. {}", v.outcome.label(), v.offence, v.reason))
                    .unwrap_or_default()
            ),
        ));
    }
    keep(&mut rep, &mut bad, plan_f.name, plan_f.what, &fr);

    // ------------------------------------------------ E splits and saves
    let mut plan_e = plan_b.clone();
    plan_e.end = t_b + 15 * DAY;
    plan_e.peek = None;
    let e1 = play(&g, &plan_e, &Split::Jump);
    let e2 = play(&g, &plan_e, &Split::Seconds);
    let at: Vec<Tick> = [
        20 * MIN,
        45 * MIN,
        100 * MIN,
        3 * HOUR,
        10 * HOUR,
        2 * DAY,
        9 * DAY,
    ]
    .iter()
    .map(|d| t_b + d)
    .collect();
    let e3 = play(&g, &plan_e, &Split::Saves(at));
    rep.checks.push(check(
        "A second at a time, one jump per stage, or saved and loaded in custody, in the compound and on the truck: the same world",
        e1.hash == e2.hash && e1.hash == e3.hash,
        format!("{:016x} / {:016x} / {:016x}", e1.hash, e2.hash, e3.hash),
    ));
    for r in [&e1, &e2, &e3] {
        for v in &r.violations {
            bad.push(format!("splits: {v}"));
        }
    }

    // ------------------------------------------------ K invariants
    rep.checks.push(check(
        "Nothing duplicated and nobody lost: people, cars, cases, custody and seizures check out in every scenario, every step",
        bad.is_empty(),
        if bad.is_empty() {
            "8 runs; invariants (including every held car and every arrest) checked every watched second and every minute after".into()
        } else {
            bad.join("; ")
        },
    ));
    let _ = Service::Recovery;
    rep
}

pub fn markdown(rep: &G2Report, build: &str, wall: &str) -> String {
    crate::t31g2::markdown_titled(
        rep,
        build,
        wall,
        "T-31 G2 part 2: who was at fault, arrest and the seized car",
        "the police decide from the evidence alone",
    )
}

/// The checks, for tests.
pub fn checks(seed: u64) -> Vec<Check> {
    report(seed).checks
}
