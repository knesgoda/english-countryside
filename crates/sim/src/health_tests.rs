//! Booking and visiting cases found in review: each books real people in the
//! dense district and checks they are seen.

use super::*;
use crate::paired;
use crate::world::Command;
use ec_sim_core::time::at;
use ec_sim_core::PosMm;

/// The dense district at midnight before its ordinary day, GP visits on,
/// with one surgery, run to 07:00 so its staff are hired and planned.
fn dense() -> (World, PlaceId, u64) {
    let p = paired::dense();
    let mut w = p.w;
    w.run_until(at(p.day, 0, 0));
    w.submit(Command::SetHealthcare { on: true }).unwrap();
    w.submit(Command::PlaceBuilding {
        def: "ec.surgery".into(),
        front: PosMm::new(300_000, -10_000, 0),
        rot: 1,
    })
    .unwrap();
    let s = w
        .places
        .iter()
        .rev()
        .find(|p| p.kind == PlaceKind::Surgery)
        .unwrap()
        .id;
    w.run_until(at(p.day, 7, 0));
    (w, s, p.day)
}

/// Ask for `who` and book them now, as the morning list would.
fn ask_and_book(w: &mut World, who: ResidentId, s: PlaceId) -> u32 {
    let id = w.health.next_id;
    w.health.next_id += 1;
    w.health.stats.raised += 1;
    let t = w.tick;
    w.health.open.push(Request {
        id,
        who,
        raised: t,
        state: ReqState::Waiting,
        tries: 0,
        why: "needs to see a GP".into(),
        history: vec![(t, "needs to see a GP".into())],
    });
    let day = day_of(t);
    w.book_surgery(id, s, day);
    id
}

fn outcome(w: &World, id: u32) -> String {
    w.health
        .open
        .iter()
        .chain(&w.health.done)
        .find(|q| q.id == id)
        .map(|q| {
            format!(
                "{}: {:?} {}",
                w.resident(q.who).name,
                q.state,
                q.history
                    .iter()
                    .map(|h| h.1.as_str())
                    .collect::<Vec<_>>()
                    .join(" / ")
            )
        })
        .unwrap()
}

fn seen(w: &World, id: u32) -> bool {
    w.health
        .done
        .iter()
        .any(|q| q.id == id && matches!(q.state, ReqState::Seen { .. }))
}

/// Booked people with nothing else open, of the surgery `s`.
fn free_patients(
    w: &World,
    s: PlaceId,
    pick: impl Fn(&World, &Resident) -> bool,
) -> Vec<ResidentId> {
    w.residents
        .iter()
        .filter(|r| r.state != ResState::Gone)
        .filter(|r| !w.health.open.iter().any(|q| q.who == r.id))
        .filter(|r| w.practice_of(r.id) == Ok(Practice::Surgery(s)))
        .filter(|r| pick(w, r))
        .map(|r| r.id)
        .collect()
}

/// Run minute by minute until every request in `ids` is settled, checking
/// that each patient is in the room with the GP at their slot and still
/// there nine minutes in.
fn watch(w: &mut World, s: PlaceId, ids: &[u32], until: Tick) -> Vec<String> {
    let mut wrong = vec![];
    let mut due: Vec<(Tick, ResidentId, u32)> = vec![];
    let mut t = w.tick;
    while t < until {
        t += MIN;
        w.run_until(t);
        for q in w.health.open.iter().chain(&w.health.done) {
            let slot = match q.state {
                ReqState::Booked { at, slot, .. } if at == s => slot,
                ReqState::Seen { at, tick } if at == s => tick,
                _ => continue,
            };
            if ids.contains(&q.id) && (slot == t || slot + 9 * MIN == t) {
                due.push((slot, q.who, q.id));
            }
        }
        for (slot, who, id) in std::mem::take(&mut due) {
            let gp_in = w.gp_at(s).is_some_and(|g| w.is_at(g, s));
            if !(w.is_at(who, s) && gp_in) {
                wrong.push(format!(
                    "{} at {} (slot {}): patient in {}, GP in {gp_in}",
                    w.resident(who).name,
                    fmt_clock(t % TICKS_PER_DAY),
                    fmt_clock(slot % TICKS_PER_DAY),
                    w.is_at(who, s)
                ));
            }
            let _ = id;
        }
    }
    wrong
}

#[test]
fn brothers_and_sisters_booked_back_to_back_are_both_seen() {
    let (mut w, s, d0) = dense();
    // Households with two or more school children and nobody at home.
    let mut ids = vec![];
    let mut households = 0;
    for h in 0..w.households.len() {
        let kids: Vec<ResidentId> = w.households[h]
            .members
            .iter()
            .copied()
            .filter(|k| {
                let r = w.resident(*k);
                needs_escort(r.age) && r.school.is_some()
            })
            .collect();
        if kids.len() < 2 || free_patients(&w, s, |_, r| kids.contains(&r.id)).len() != kids.len() {
            continue;
        }
        if kids
            .iter()
            .any(|k| w.practice_of(*k) != Ok(Practice::Surgery(s)))
        {
            continue;
        }
        let a = ask_and_book(&mut w, kids[0], s);
        let b = ask_and_book(&mut w, kids[1], s);
        let slot = |w: &World, id: u32| match w
            .health
            .open
            .iter()
            .find(|q| q.id == id)
            .map(|q| q.state.clone())
        {
            Some(ReqState::Booked { slot, .. }) => Some(slot),
            _ => None,
        };
        if let (Some(x), Some(y)) = (slot(&w, a), slot(&w, b)) {
            if y == x + CONSULT {
                ids.push(a);
                ids.push(b);
                households += 1;
            }
        }
        if households >= 8 {
            break;
        }
    }
    assert!(
        households >= 3,
        "found {households} households booked back to back"
    );
    let wrong = watch(&mut w, s, &ids, at(d0 + 16, 0, 0));
    assert!(wrong.is_empty(), "{wrong:?}");
    for id in &ids {
        assert!(seen(&w, *id), "{}", outcome(&w, *id));
    }
}

#[test]
fn a_teenager_goes_straight_from_school_to_the_doctor() {
    let (mut w, s, d0) = dense();
    let teens = free_patients(&w, s, |_, r| {
        !needs_escort(r.age) && !is_adult(r.age) && r.school.is_some() && r.traits.sociable >= 6
    });
    assert!(teens.len() >= 20, "{} sociable teenagers", teens.len());
    let ids: Vec<u32> = teens
        .iter()
        .take(40)
        .map(|t| ask_and_book(&mut w, *t, s))
        .collect();
    // Each teenager's plan on the day: nothing between school and the doctor.
    let mut days: Vec<(u64, ResidentId)> = w
        .health
        .open
        .iter()
        .filter(|q| ids.contains(&q.id))
        .filter_map(|q| match q.state {
            ReqState::Booked { slot, .. } => Some((day_of(slot), q.who)),
            _ => None,
        })
        .collect();
    days.sort();
    let mut detours = vec![];
    for (day, who) in &days {
        w.run_until(day_start(*day) + 6 * HOUR);
        let r = w.resident(*who);
        let appt = r
            .plan
            .iter()
            .position(|a| a.purpose == Purpose::Appointment);
        let school = r.plan.iter().position(|a| a.purpose == Purpose::School);
        if let (Some(a), Some(sc)) = (appt, school) {
            if r.plan[sc + 1..a]
                .iter()
                .any(|x| x.purpose == Purpose::Shopping)
            {
                detours.push(r.name.clone());
            }
        }
    }
    assert!(
        detours.is_empty(),
        "went shopping before the doctor: {detours:?}"
    );
    w.run_until(at(d0 + 16, 0, 0));
    for id in &ids {
        assert!(seen(&w, *id), "{}", outcome(&w, *id));
    }
    let _ = d0;
}

#[test]
fn a_child_is_booked_after_the_parent_can_fetch_them() {
    let (mut w, s, d0) = dense();
    // School children whose household's adults all work today.
    let day = day_of(w.tick);
    let kids = free_patients(&w, s, |w, r| {
        if !(needs_escort(r.age) && !needs_constant_care(r.age) && r.school.is_some()) {
            return false;
        }
        let adults: Vec<&Resident> = w.households[r.household.index()]
            .members
            .iter()
            .map(|m| w.resident(*m))
            .filter(|a| is_adult(a.age))
            .collect();
        !adults.is_empty()
            && adults.iter().all(|a| {
                a.job
                    .map(|j| &w.jobs[j.index()])
                    .is_some_and(|j| j.holder == Some(a.id) && j.works_on(weekday(day + 1)))
            })
    });
    assert!(kids.len() >= 10, "{} children", kids.len());
    // The window leaves time for a working parent to fetch them from school
    // first: to the gate, five minutes there, the walk on, five minutes early.
    for k in &kids {
        let r = w.resident(*k);
        let school = r.school.unwrap();
        let (from, _) = w.window(*k, s, day + 1, false).unwrap();
        let fetch_by = w.households[r.household.index()]
            .members
            .iter()
            .map(|m| w.resident(*m))
            .filter(|a| is_adult(a.age))
            .map(|a| {
                let j = &w.jobs[a.job.unwrap().index()];
                let rider = w.is_region(j.place) && w.rides_bus(a.id);
                w.reach_at(
                    j.place,
                    school,
                    a.home,
                    rider,
                    day_start(day + 1) + j.end_tod,
                )
                .saturating_sub(day_start(day + 1))
                .max(SCHOOL_END)
                    + 10 * MIN
                    + w.walk_est(school, s)
            })
            .min()
            .unwrap();
        assert!(
            from >= fetch_by,
            "{}: from {} but fetched by {}",
            r.name,
            fmt_clock(from),
            fmt_clock(fetch_by)
        );
    }
    let ids: Vec<u32> = kids
        .iter()
        .take(40)
        .map(|k| ask_and_book(&mut w, *k, s))
        .collect();
    w.run_until(at(d0 + 16, 0, 0));
    for id in &ids {
        assert!(seen(&w, *id), "{}", outcome(&w, *id));
    }
}
