//! T-31 G2 part 1: injuries and the emergency response (SYS-27 COL-02/03).
//!
//! The T-31 street with harm on. The same set-ups as G1 (someone steps out
//! with no time to stop, a dog out of its garden) now hurt people and
//! dogs, and a 999 call brings the county's vehicles from beyond the map
//! edge along the real roads. Outcomes are scripted per scenario (the
//! fixture hook) so that each path is shown; the drawn outcome is checked
//! separately against the published curves.

use crate::emergency::Hurt;
use crate::model::*;
use crate::t31::{self, Fixture};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::fmt_tick;
use ec_sim_core::Tick;

/// The cottage where the car reaches someone stepping out before the
/// driver can react: (x in metres, who lives there, when the car reaches
/// their doorway).
pub fn no_time_to_stop(f: &Fixture) -> (i64, ResidentId, Tick) {
    let track = t31::free_drive(f);
    for (x, rid) in &f.north {
        let t = t31::reaches(&track, x * 1000);
        let set = t31::step_out(
            Actor::Resident(*rid),
            crate::bodies::LANE_MM,
            t31::STEP_SPEED,
            3,
        );
        let (o, _) = t31::run(f, "", "", t - 3, &set, None, false);
        if o.incidents.first().is_some_and(|i| !i.sampled) {
            return (*x, *rid, t);
        }
    }
    panic!("a cottage where the car has no time to stop")
}

/// Harm on, outcomes scripted, the drive set off: the world at `t0`.
pub fn with_harm(f: &Fixture, scripted: Vec<Hurt>) -> World {
    let mut w = f.w.clone();
    w.submit(Command::SetHarm { on: true }).expect("harm on");
    w.emergency.scripted = scripted;
    w.drive_now(f.driver, f.dest).expect("the drive");
    w
}

/// Exploration: one crash, run on for `days`, everything that happened.
pub fn explore(hurt: Hurt, days: u64) -> Vec<String> {
    let f = t31::build(t31::T31_SEED);
    let (x, rid, tc) = no_time_to_stop(&f);
    let mut w = with_harm(&f, vec![hurt]);
    w.run_until(tc - 3);
    t31::step_out(Actor::Resident(rid), crate::bodies::LANE_MM, t31::STEP_SPEED, 3)(&mut w);
    let mut out = vec![format!("cottage {x} m, {rid}, car at doorway {}", fmt_tick(tc))];
    let end = f.t0 + days * ec_sim_core::time::TICKS_PER_DAY;
    let mut last: Vec<String> = vec![];
    while w.tick < end {
        let t = w.tick + 60;
        w.run_until(t);
        let mut now = w.emergency_lines();
        now.push(format!("{rid}: {:?}", w.resident(rid).state));
        now.push(format!("driver: {:?}", w.resident(f.driver).state));
        if now != last {
            out.push(format!("--- {}", fmt_tick(w.tick)));
            out.extend(now.iter().cloned());
            last = now;
        }
        let v = w.check_invariants();
        if !v.is_empty() {
            out.push(format!("VIOLATIONS at {}: {v:?}", fmt_tick(w.tick)));
            break;
        }
    }
    for c in &w.emergency.cases {
        out.push(w.case_line(c));
        for n in &c.notes {
            out.push(format!("  {} {}", fmt_tick(n.at), n.text));
        }
    }
    out
}

/// Debug: the moments around the ambulance leaving.
pub fn debug_leave() -> Vec<String> {
    let f = t31::build(t31::T31_SEED);
    let (_x, rid, tc) = no_time_to_stop(&f);
    let mut w = with_harm(&f, vec![Hurt::Minor]);
    w.run_until(tc - 3);
    t31::step_out(Actor::Resident(rid), crate::bodies::LANE_MM, t31::STEP_SPEED, 3)(&mut w);
    let mut out = vec![];
    let stop = f.t0 + 38 * 60 + 20;
    w.run_until(stop);
    let amb = MoverId::Service(ResponderId(0));
    for _ in 0..12 {
        let t = w.tick;
        let fl: Vec<String> = w
            .contact
            .faults
            .iter()
            .map(|x| format!("{:?} start {} end {} hold {:?}", x.actor, x.start, x.end(), x.hold))
            .collect();
        out.push(format!(
            "{} amb {:?} brake {:?} why {:?}; robin {:?}; faults {fl:?}; exposures {}",
            fmt_tick(t),
            w.vehicle_body_at(amb, t),
            w.traffic.mover(amb).map(|m| m.brake.clone()),
            w.traffic.mover(amb).map(|m| m.why.clone()),
            w.resident_pos_at(rid, t),
            w.contact.exposures.len()
        ));
        w.run_until(t + 1);
    }
    out
}
