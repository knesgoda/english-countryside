//! Small cases for Section 34 (medical emergencies).

use super::*;

#[test]
fn spans_read_in_minutes_then_hours() {
    assert_eq!(long_span(59), "59 s");
    assert_eq!(long_span(17 * MIN + 39), "17 min 39 s");
    assert_eq!(long_span(6 * HOUR), "6 h 0 min");
    // Part minutes round up past the hour.
    assert_eq!(long_span(6 * HOUR + 61), "6 h 2 min");
}

#[test]
fn categories_index_and_urgency() {
    assert_eq!(Category::Cat1.index(), 0);
    assert_eq!(Category::Cat4.index(), 3);
    assert!(Category::Cat1.emergency() && Category::Cat2.emergency());
    assert!(!Category::Cat3.emergency() && !Category::Phone.emergency());
}

#[test]
fn kit_and_upkeep_in_todays_money() {
    // £3,300 and £350 a year in 2024 money, brought forward by CPI.
    assert!(kit_p() > KIT_P_2024);
    assert_eq!(
        upkeep_week_p(),
        crate::eras::buys_in_base(UPKEEP_P_2024, 2024) / 52
    );
}

// ------------------------------------------------- cases found in review

/// The lifecycle town (bus stop, wages) with medical emergencies on.
fn town() -> World {
    let mut w = crate::funerals_report::town(false);
    w.submit(crate::world::Command::SetMedical { on: true })
        .unwrap();
    w
}

/// Run until `pred` names someone, a minute at a time, for up to two days.
fn find(w: &mut World, pred: impl Fn(&World) -> Option<ResidentId>) -> ResidentId {
    let limit = w.tick + 2 * TICKS_PER_DAY;
    loop {
        if let Some(r) = pred(w) {
            return r;
        }
        assert!(w.tick < limit, "nobody found");
        w.run_until(w.tick + MIN);
    }
}

fn script(conveyed: bool, admitted: bool, stay: u32) -> Script {
    Script {
        cat: Category::Cat2,
        conveyed,
        admitted,
        wait_min: 10,
        stay,
    }
}

#[test]
fn someone_taken_ill_at_the_bus_stop_does_not_get_on_the_bus() {
    let mut w = town();
    let rid = find(&mut w, |w| {
        w.bus
            .waiting
            .iter()
            .find(|x| !w.is_region(x.at) && x.carry.is_empty())
            .map(|x| x.who)
    });
    w.medical.scripted = vec![script(true, true, 3)];
    let call = w.take_ill_now(rid).unwrap() as usize;
    assert!(w.bus.waiter(rid).is_none(), "still waiting for the bus");
    // Through the next buses until they are in hospital.
    while w.medical.calls[call].state != CallState::InHospital {
        w.run_until(w.tick + MIN);
        assert!(
            matches!(w.resident(rid).state, ResState::Patient { .. }),
            "{}: {:?}",
            ec_sim_core::time::fmt_tick(w.tick),
            w.resident(rid).state
        );
        let v = w.medical_violations();
        assert!(v.is_empty(), "{v:?}");
    }
}

#[test]
fn someone_waiting_with_children_for_the_bus_is_not_taken_ill() {
    // Their children would be left at the stop: not drawn (a design call,
    // as for someone out with the dog).
    let mut w = town();
    let rid = find(&mut w, |w| {
        w.bus
            .waiting
            .iter()
            .find(|x| !w.is_region(x.at))
            .map(|x| x.who)
    });
    let child = w
        .residents
        .iter()
        .find(|r| !is_adult(r.age) && r.state != ResState::Gone)
        .map(|r| r.id)
        .unwrap();
    let k = w.bus.waiting.iter().position(|x| x.who == rid).unwrap();
    w.bus.waiting[k].carry = vec![child];
    assert!(w.take_ill_now(rid).is_err());
}

#[test]
fn walking_away_from_the_bus_stop_leaves_the_queue() {
    // A volunteer (or a firefighter) sent from the stop walks off: the next
    // bus must not pick them up on the way.
    let mut w = town();
    let rid = find(&mut w, |w| {
        w.bus
            .waiting
            .iter()
            .find(|x| !w.is_region(x.at) && x.carry.is_empty())
            .map(|x| x.who)
    });
    let ResState::At(stop) = w.resident(rid).state else {
        panic!("not at the stop")
    };
    let home = w.resident(rid).home;
    w.start_walk(rid, stop, home, Purpose::FirstAid, &[])
        .unwrap();
    assert!(w.bus.waiter(rid).is_none(), "still in the bus queue");
}

/// Someone at work in the village, on shift, on a weekday morning.
fn at_work(w: &mut World) -> (ResidentId, PlaceId) {
    let rid = find(w, |w| {
        w.finance.on_shift.iter().map(|e| e.0).find(|r| {
            let x = w.resident(*r);
            matches!(x.state, ResState::At(p) if !w.is_region(p) && w.home_kerb(p).is_some())
                && is_adult(x.age)
                && time_of_day(w.tick) >= 10 * HOUR
        })
    });
    let ResState::At(p) = w.resident(rid).state else {
        unreachable!()
    };
    (rid, p)
}

fn accrued(w: &World, rid: ResidentId) -> Tick {
    w.finance
        .accruals
        .iter()
        .filter(|a| a.resident == rid)
        .map(|a| a.ticks)
        .sum()
}

#[test]
fn a_worker_taken_ill_at_work_is_clocked_off_and_paid_the_morning() {
    let mut w = town();
    let (rid, _) = at_work(&mut w);
    let before = accrued(&w, rid);
    let since = w
        .finance
        .on_shift
        .iter()
        .find(|e| e.0 == rid)
        .map(|e| (e.1).1)
        .unwrap();
    w.medical.scripted = vec![script(true, true, 3)];
    let call = w.take_ill_now(rid).unwrap() as usize;
    assert!(
        !w.finance.on_shift.iter().any(|e| e.0 == rid),
        "still on shift while ill"
    );
    assert!(accrued(&w, rid) > before, "the morning's work not counted");
    assert!(w.tick > since);
    // Home again days later: no shift left open from the day they fell ill.
    while w.medical.calls[call].open() {
        w.run_until(w.tick + MIN);
    }
    let stale = w
        .finance
        .on_shift
        .iter()
        .find(|e| e.0 == rid)
        .is_some_and(|e| (e.1).1 == since);
    assert!(!stale, "the old shift was still open");
}

#[test]
fn a_worker_treated_at_work_is_back_on_shift() {
    let mut w = town();
    let (rid, place) = at_work(&mut w);
    w.medical.scripted = vec![script(false, false, 0)];
    let call = w.take_ill_now(rid).unwrap() as usize;
    while w.medical.calls[call].open() {
        let t = w.tick + 1;
        w.run_until(t);
    }
    let back = w.medical.calls[call].home.unwrap();
    // Back at work from then (or gone off and paid for the time after).
    let on = w
        .finance
        .on_shift
        .iter()
        .find(|e| e.0 == rid)
        .map(|e| (e.1).1);
    if w.resident(rid).state == ResState::At(place) {
        assert_eq!(on, Some(back), "not back on shift");
    }
}
