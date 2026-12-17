//! Section 68: the community calendar (markets and fêtes).
//!
//! Brookside is used throughout: its shops are stocked by a carrier, so a
//! market there has shop stalls as well as traders. Day 13 is a Saturday.

use super::*;
use crate::weather::Sky;
use crate::world::Command;
use ec_sim_core::time::{at as at_time, fmt_tick};

const SAT: u64 = 13;

/// Brookside on day 3 at 09:00, before anything is listed.
fn brookside() -> World {
    let p = crate::brookside::village_with(false);
    let mut w = p.w;
    w.run_until(at_time(3, 9, 0));
    w
}

fn place_of(w: &World, kind: PlaceKind) -> PlaceId {
    w.places
        .iter()
        .find(|p| p.kind == kind)
        .map(|p| p.id)
        .unwrap_or_else(|| panic!("Brookside has a {kind:?}"))
}

fn market(venue: PlaceId, day: u64, weekly: bool) -> Command {
    Command::ScheduleEvent {
        kind: Kind::Market,
        name: String::new(),
        venue,
        wet_venue: None,
        day,
        weekly,
        starts: 8 * HOUR,
        ends: 13 * HOUR,
        admission_p: 0,
        capacity: 0,
    }
}

fn fete(venue: PlaceId, wet_venue: Option<PlaceId>, day: u64, capacity: u32) -> Command {
    Command::ScheduleEvent {
        kind: Kind::Fete,
        name: String::new(),
        venue,
        wet_venue,
        day,
        weekly: false,
        starts: 13 * HOUR + 30 * MIN,
        ends: 17 * HOUR,
        admission_p: FETE_ADMISSION_P,
        capacity,
    }
}

fn clean(w: &World) {
    let p = w.check_invariants();
    assert!(p.is_empty(), "invariants: {p:?}");
}

/// Run to `t`, checking the invariants every hour.
fn run_checked(w: &mut World, t: Tick) {
    while w.tick < t {
        let next = (((w.tick / HOUR) + 1) * HOUR).min(t);
        w.run_until(next);
        clean(w);
    }
}

fn refused(r: Result<String, String>, says: &str) {
    match r {
        Err(e) => assert!(e.contains(says), "refusal {e:?} does not say {says:?}"),
        Ok(m) => panic!("accepted {m:?}, expected a refusal saying {says:?}"),
    }
}

#[test]
fn listings_refused_say_why() {
    let mut w = brookside();
    let pub_ = place_of(&w, PlaceKind::Pub);
    let school = place_of(&w, PlaceKind::School);
    let shop = place_of(&w, PlaceKind::Shop);
    refused(w.submit(market(shop, SAT, false)), "cannot hold");
    let mut c = market(pub_, SAT, false);
    if let Command::ScheduleEvent { admission_p, .. } = &mut c {
        *admission_p = 100;
    }
    refused(w.submit(c), "free to walk round");
    let mut c = market(pub_, SAT, false);
    if let Command::ScheduleEvent { wet_venue, .. } = &mut c {
        *wet_venue = Some(school);
    }
    refused(w.submit(c), "go ahead in the rain");
    refused(w.submit(market(pub_, 3, false)), "from tomorrow");
    let mut c = market(pub_, SAT, false);
    if let Command::ScheduleEvent { starts, .. } = &mut c {
        *starts = 6 * HOUR;
    }
    refused(w.submit(c), "between 07:00 and 21:00");
    let mut c = market(pub_, SAT, false);
    if let Command::ScheduleEvent { ends, .. } = &mut c {
        *ends = 8 * HOUR + 30 * MIN;
    }
    refused(w.submit(c), "one to eight hours");
    let mut c = fete(school, None, SAT, 0);
    if let Command::ScheduleEvent { admission_p, .. } = &mut c {
        *admission_p = MAX_ADMISSION_P + 1;
    }
    refused(w.submit(c), "at most");
    refused(w.submit(fete(pub_, None, SAT, 151)), "holds 150");
    refused(w.submit(fete(school, None, 10, 0)), "has school on");
    refused(w.submit(fete(school, Some(school), SAT, 0)), "venue itself");
    let mut c = fete(school, None, SAT, 0);
    if let Command::ScheduleEvent { name, .. } = &mut c {
        *name = "x".repeat(NAME_MAX + 1);
    }
    refused(w.submit(c), "at most 40");
    assert!(w.community.list.is_empty(), "nothing refused was listed");
    assert!(
        !wanted(&w),
        "no calendar part in the save while nothing is listed"
    );

    // A weekly market at the pub on Saturday mornings: another thing at the
    // pub then clashes, the afternoon does not, and a Saturday the market
    // is called off is free.
    w.submit(market(pub_, 6, true)).expect("a weekly market");
    refused(w.submit(market(pub_, 20, false)), "already has");
    w.submit(fete(pub_, None, SAT, 0))
        .expect("a fête at the pub in the afternoon");
    w.submit(Command::CancelEvent {
        listing: 1,
        day: 27,
    })
    .expect("called off ahead");
    w.submit(market(pub_, 27, false))
        .expect("the called-off Saturday is free");
    assert!(wanted(&w));

    // Nowhere off the map.
    refused(w.submit(market(PlaceId(9_999), SAT, false)), "no place");
}

#[test]
fn weekly_listing_days() {
    let l = Listing {
        id: 1,
        name: "m".into(),
        kind: Kind::Market,
        venue: PlaceId(0),
        wet_venue: None,
        first_day: 6,
        weekly: true,
        starts: 8 * HOUR,
        ends: 13 * HOUR,
        admission_p: 0,
        capacity: 10,
        added: 0,
        stopped: None,
        off_days: vec![],
    };
    assert!(!l.falls_on(5) && l.falls_on(6) && !l.falls_on(7) && l.falls_on(13));
    assert_eq!(l.next_from(1), Some(6));
    assert_eq!(l.next_from(7), Some(13));
    assert_eq!(l.next_from(13), Some(13));
    let once = Listing {
        weekly: false,
        ..l.clone()
    };
    assert!(once.falls_on(6) && !once.falls_on(13));
    assert_eq!(once.next_from(7), None);
    let stopped = Listing {
        stopped: Some(1),
        ..l
    };
    assert!(!stopped.falls_on(13));
    assert_eq!(stopped.next_from(1), None);
}

#[test]
fn a_market_day_from_arranging_to_packing_up() {
    let mut w = brookside();
    let pub_ = place_of(&w, PlaceKind::Pub);
    w.submit(market(pub_, SAT, false)).expect("listed");
    let shelves_before: i64 = w.shops.iter().map(|s| s.shelf_units).sum();
    run_checked(&mut w, at_time(SAT, 3, 31));
    let o = w.occasion(1, SAT).expect("arranged at 03:30").clone();
    assert_eq!(o.state, State::Arranged);
    assert!(!o.going.is_empty(), "households are going");
    let shop_stalls = o.stalls.iter().filter(|s| s.shop.is_some()).count();
    let traders = o.stalls.iter().filter(|s| s.shop.is_none()).count();
    assert!(
        shop_stalls >= 1,
        "a village shop takes a stall: {:?}",
        o.stalls
    );
    assert_eq!(traders, TRADERS);
    assert!(
        o.stalls
            .iter()
            .filter(|s| s.shop.is_some())
            .all(|s| s.by.is_some()),
        "each shop stall is run by its own worker"
    );
    let _ = shelves_before;

    run_checked(&mut w, at_time(SAT, 10, 0));
    let o = w.occasion(1, SAT).expect("today's market");
    assert_eq!(o.state, State::Open);
    assert!(w.stall_units() > 0, "goods out on the stalls");
    assert!(w.people_at(o) > 0, "people at the market");

    run_checked(&mut w, at_time(SAT + 1, 0, 0));
    let o = w.occasion(1, SAT).expect("today's market").clone();
    assert_eq!(o.state, State::Over);
    assert_eq!(w.stall_units(), 0, "every unit back on a shelf or home");
    for s in &o.stalls {
        assert_eq!(s.units, 0, "{s:?}");
        assert!(
            matches!(s.phase, StallPhase::Gone | StallPhase::NoShow),
            "{s:?}"
        );
    }
    assert!(o.book.came > 0 && o.book.sales_units > 0, "{:?}", o.book);
    // What the stalls sold is what households paid at them.
    let paid: i64 = w
        .ledger
        .iter()
        .filter(|e| day_of(e.tick) == SAT && e.reason == "market sale")
        .filter(|e| e.ledger == ec_sim_economy::ledger::Ledger::Money)
        .map(|e| e.amount)
        .sum();
    let sold: i64 = o.stalls.iter().map(|s| s.takings_p).sum();
    assert_eq!(paid, o.book.sales_p);
    assert_eq!(sold, o.book.sales_p);
    assert!(o.book.fees_p > 0, "pitch fees paid");
}

#[test]
fn those_who_came_go_home_when_their_visit_is_over() {
    let mut w = brookside();
    let school = place_of(&w, PlaceKind::School);
    w.submit(fete(school, None, SAT, 0)).expect("listed");
    run_checked(&mut w, at_time(SAT, 16, 0));
    // Anyone whose visit ended half an hour or more ago has left.
    let o = w.occasion(1, SAT).expect("the fête").clone();
    let lingering: Vec<_> = o
        .going
        .iter()
        .filter(|g| g.state == GoState::Came && g.leave + 30 * MIN <= w.tick)
        .filter(|g| w.resident(g.who).state == ResState::At(school))
        .map(|g| (g.who, fmt_tick(g.leave)))
        .collect();
    assert!(
        lingering.is_empty(),
        "still at the fête after their visit: {lingering:?}"
    );
    run_checked(&mut w, at_time(SAT, 18, 0));
    let o = w.occasion(1, SAT).expect("the fête");
    assert!(o.book.came > 0);
    assert_eq!(w.people_at(o), 0, "nobody left at the school an hour after");
}

#[test]
fn heavy_rain_calls_a_market_off_at_its_gate_check() {
    let mut w = brookside();
    let pub_ = place_of(&w, PlaceKind::Pub);
    w.submit(Command::SetWeather { on: true })
        .expect("weather on");
    w.submit(market(pub_, SAT, false)).expect("listed");
    // After the 03:30 arrangements, before the 06:00 gate check.
    run_checked(&mut w, at_time(SAT, 4, 30));
    w.submit(Command::HoldWeather {
        sky: Some(Sky::HeavyRain),
    })
    .expect("held");
    run_checked(&mut w, at_time(SAT, 12, 0));
    let o = w.occasion(1, SAT).expect("arranged").clone();
    assert_eq!(o.state, State::CalledOff, "{}", o.note);
    assert!(o.note.contains("heavy rain"), "{}", o.note);
    assert!(o.going.iter().all(|g| g.state != GoState::Came));
    assert!(o.book.called_off > 0);
    assert!(o
        .stalls
        .iter()
        .all(|s| s.phase == StallPhase::CalledOff && s.units == 0));
    assert_eq!(w.stall_units(), 0);
}

#[test]
fn rain_moves_a_fete_to_its_wet_venue_which_holds_fewer() {
    let mut w = brookside();
    let pub_ = place_of(&w, PlaceKind::Pub);
    let school = place_of(&w, PlaceKind::School);
    w.submit(Command::SetWeather { on: true })
        .expect("weather on");
    w.submit(fete(school, Some(pub_), SAT, 0)).expect("listed");
    run_checked(&mut w, at_time(SAT, 9, 0));
    w.submit(Command::HoldWeather {
        sky: Some(Sky::Rain),
    })
    .expect("held");
    run_checked(&mut w, at_time(SAT + 1, 0, 0));
    let o = w.occasion(1, SAT).expect("arranged").clone();
    assert!(o.moved, "{}", o.note);
    assert_eq!(o.venue, pub_);
    assert_eq!(w.room_of(&o), 150, "the pub's room, not the school's");
    assert!(o.book.peak <= 150);
    let at_school = o.going.iter().filter(|g| g.state == GoState::Came).count();
    assert!(at_school > 0, "some came to the pub: {:?}", o.book);
}

#[test]
fn closing_early_sends_everyone_home_and_packs_the_stalls() {
    let mut w = brookside();
    let pub_ = place_of(&w, PlaceKind::Pub);
    w.submit(market(pub_, SAT, false)).expect("listed");
    run_checked(&mut w, at_time(SAT, 10, 0));
    let there = w.people_at(w.occasion(1, SAT).expect("open"));
    assert!(there > 0);
    let said = w
        .submit(Command::CancelEvent {
            listing: 1,
            day: SAT,
        })
        .expect("closed");
    assert!(said.contains("closed early"), "{said}");
    let closed = w.tick;
    run_checked(&mut w, at_time(SAT, 11, 0));
    let o = w.occasion(1, SAT).expect("closed").clone();
    assert_eq!(o.state, State::ClosedEarly);
    assert_eq!(w.people_at(&o), 0, "everyone has left an hour later");
    assert!(o
        .going
        .iter()
        .all(|g| !(g.state == GoState::Came && g.arrive > closed)));
    run_checked(&mut w, at_time(SAT + 1, 0, 0));
    assert_eq!(w.stall_units(), 0);
    let o = w.occasion(1, SAT).expect("closed");
    assert_eq!(o.state, State::ClosedEarly, "a closed day stays closed");
}

#[test]
fn calling_off_ahead_and_taking_a_listing_off() {
    let mut w = brookside();
    let pub_ = place_of(&w, PlaceKind::Pub);
    w.submit(market(pub_, 6, true)).expect("weekly");
    refused(
        w.submit(Command::CancelEvent { listing: 1, day: 2 }),
        "has been",
    );
    refused(
        w.submit(Command::CancelEvent {
            listing: 1,
            day: 14,
        }),
        "not on day 14",
    );
    refused(
        w.submit(Command::CancelEvent {
            listing: 9,
            day: 13,
        }),
        "no listing 9",
    );
    w.submit(Command::CancelEvent {
        listing: 1,
        day: SAT,
    })
    .expect("called off ahead");
    refused(
        w.submit(Command::CancelEvent {
            listing: 1,
            day: SAT,
        }),
        "already called off",
    );
    run_checked(&mut w, at_time(SAT + 1, 0, 0));
    assert!(
        w.occasion(1, SAT)
            .is_none_or(|o| o.state == State::CalledOff && o.book.came == 0),
        "nothing held on the day called off"
    );
    assert!(w.occasion(1, 6).is_some(), "day 6 was held");
    w.submit(Command::CancelEvent { listing: 1, day: 0 })
        .expect("taken off");
    refused(
        w.submit(Command::CancelEvent {
            listing: 1,
            day: 20,
        }),
        "already off",
    );
    run_checked(&mut w, at_time(21, 0, 0));
    assert!(
        w.occasion(1, 20).is_none(),
        "nothing after it was taken off"
    );
}

#[test]
fn saved_in_the_middle_of_a_market_and_reopened_goes_on_the_same() {
    let mut w = brookside();
    let pub_ = place_of(&w, PlaceKind::Pub);
    w.submit(market(pub_, SAT, false)).expect("listed");
    w.run_until(at_time(SAT, 10, 0));
    assert!(w.stall_units() > 0);
    let s = w.save_string();
    assert!(s.contains("\ncommunity"), "the save carries the calendar");
    let mut b = World::load_string(&s).expect("reopens");
    assert_eq!(b.state_hash(), w.state_hash());
    assert_eq!(b.community, w.community);
    let end = at_time(SAT + 1, 0, 0);
    w.run_until(end);
    b.run_until(end);
    assert_eq!(b.state_hash(), w.state_hash());
}

#[test]
fn a_small_fete_keeps_to_its_room() {
    let mut w = brookside();
    let pub_ = place_of(&w, PlaceKind::Pub);
    w.submit(fete(pub_, None, SAT, 12)).expect("listed");
    run_checked(&mut w, at_time(SAT + 1, 0, 0));
    let o = w.occasion(1, SAT).expect("held");
    assert!(o.book.peak <= 12, "{:?}", o.book);
    assert!(o.book.came > 0);
    assert!(
        o.book.crowded_out + o.book.turned_away > 0,
        "more wanted to come than it holds: {:?}",
        o.book
    );
    // Grown-ups paid at the gate, into the parish's account.
    assert!(o.book.admissions_p > 0 && o.book.admissions_p % FETE_ADMISSION_P == 0);
}

#[test]
fn the_village_panel_says_today_then_next_week() {
    let mut w = brookside();
    let pub_ = place_of(&w, PlaceKind::Pub);
    w.submit(market(pub_, 6, true)).expect("weekly");
    let line = |w: &World| w.community_village_lines().join("\n");
    assert!(
        line(&w).contains("next Saturday (day 6) 08:00 to 13:00"),
        "{}",
        line(&w)
    );
    w.run_until(at_time(6, 9, 0));
    assert!(line(&w).contains("today 08:00 to 13:00"), "{}", line(&w));
    w.run_until(at_time(6, 14, 0));
    assert!(line(&w).contains("next Saturday (day 13)"), "{}", line(&w));
}

// ---- review of PR 73

/// Review 1: a fête moved indoors at 03:30 for rain was called off at its
/// gate check when the rain turned heavy (re-checked as if a market).
#[test]
fn a_fete_moved_indoors_is_not_called_off_when_the_rain_gets_heavier() {
    let mut w = brookside();
    let pub_ = place_of(&w, PlaceKind::Pub);
    let school = place_of(&w, PlaceKind::School);
    w.submit(Command::SetWeather { on: true })
        .expect("weather on");
    w.submit(fete(school, Some(pub_), SAT, 0)).expect("listed");
    run_checked(&mut w, at_time(SAT - 1, 20, 0));
    w.submit(Command::HoldWeather {
        sky: Some(Sky::Rain),
    })
    .expect("held");
    run_checked(&mut w, at_time(SAT, 4, 0));
    assert!(
        w.occasion(1, SAT).expect("arranged").moved,
        "moved at 03:30"
    );
    w.submit(Command::HoldWeather {
        sky: Some(Sky::HeavyRain),
    })
    .expect("held");
    run_checked(&mut w, at_time(SAT, 15, 0));
    let o = w.occasion(1, SAT).expect("arranged");
    assert_ne!(o.state, State::CalledOff, "{}", o.note);
    assert_eq!(o.venue, pub_);
}

/// Review 2: a household sending only a teenager to the market was not
/// sent to the shop, though only grown-ups buy at the stalls.
#[test]
fn only_a_grown_up_going_to_market_does_the_shopping_there() {
    let mut w = brookside();
    let pub_ = place_of(&w, PlaceKind::Pub);
    w.submit(market(pub_, SAT, false)).expect("listed");
    run_checked(&mut w, at_time(SAT, 3, 31));
    let (h, teen, adult) = w
        .households
        .iter()
        .find_map(|hh| {
            let teen = hh.members.iter().copied().find(|m| {
                let r = w.resident(*m);
                !is_adult(r.age) && !needs_escort(r.age)
            })?;
            let adult = hh
                .members
                .iter()
                .copied()
                .find(|m| is_adult(w.resident(*m).age))?;
            Some((hh.id, teen, adult))
        })
        .expect("a household with a teenager");
    let goer = |who| Goer {
        who,
        household: h,
        arrive: at_time(SAT, 9, 0),
        leave: at_time(SAT, 9, 30),
        state: GoState::Planned,
        note: String::new(),
    };
    let oi = w.occasion_index(1, SAT).expect("arranged");
    w.community.days[oi].going = vec![goer(teen)];
    assert!(!w.shops_at_market(h, SAT), "a teenager alone does not shop");
    w.community.days[oi].going.push(goer(adult));
    assert!(w.shops_at_market(h, SAT));
}

/// Review 4: a clash on a wet-weather venue named the wrong place.
#[test]
fn a_clash_names_the_place_shared() {
    let mut w = brookside();
    let pub_ = place_of(&w, PlaceKind::Pub);
    let school = place_of(&w, PlaceKind::School);
    w.submit(fete(pub_, None, SAT, 0))
        .expect("a fête at the pub");
    refused(
        w.submit(fete(school, Some(pub_), SAT, 0)),
        "Pub 1 (its wet-weather venue) already has",
    );
}

/// Review 5: calling off today's market once it was over said it had been
/// called off.
#[test]
fn a_day_over_cannot_be_called_off() {
    let mut w = brookside();
    let pub_ = place_of(&w, PlaceKind::Pub);
    w.submit(market(pub_, SAT, true)).expect("weekly");
    run_checked(&mut w, at_time(SAT, 15, 0));
    refused(
        w.submit(Command::CancelEvent {
            listing: 1,
            day: SAT,
        }),
        "is over",
    );
    assert!(w.listing(1).expect("listed").off_days.is_empty());
}

/// Review 6: money spent at a trader's stall was left out of the
/// household's food spending.
#[test]
fn spending_at_any_stall_counts_as_food() {
    let mut w = brookside();
    let pub_ = place_of(&w, PlaceKind::Pub);
    w.submit(market(pub_, SAT, false)).expect("listed");
    run_checked(&mut w, at_time(SAT, 7, 59));
    let before: Vec<i64> = w
        .households
        .iter()
        .map(|h| w.budget(h.id).week.food_p)
        .collect();
    run_checked(&mut w, at_time(SAT, 13, 30));
    let mut traders = 0;
    for h in &w.households {
        let spent: i64 = w
            .ledger
            .iter()
            .filter(|e| day_of(e.tick) == SAT && e.reason == "market sale")
            .filter(|e| e.from == Account::Household(h.id))
            .map(|e| e.amount)
            .sum();
        traders += w
            .ledger
            .iter()
            .filter(|e| day_of(e.tick) == SAT && e.reason == "market sale")
            .filter(|e| e.from == Account::Household(h.id) && e.to == Account::External)
            .count();
        let gained = w.budget(h.id).week.food_p - before[h.id.index()];
        assert!(
            gained >= spent,
            "{}: spent {spent} at stalls, food up {gained}",
            h.name
        );
    }
    assert!(traders > 0, "someone bought from a trader");
}

// Codex on PR 73: a one-off listing that is over still counted against the
// limit, so after twenty fêtes nothing more could be listed.
#[test]
fn listings_that_are_over_free_their_place_on_the_calendar() {
    let mut w = brookside();
    let pub_ = place_of(&w, PlaceKind::Pub);
    // Twenty one-off markets, one a day from day 4 (school days are fine
    // at the pub).
    for d in 4..4 + MAX_LISTINGS as u64 {
        w.submit(market(pub_, d, false)).expect("listed");
    }
    refused(w.submit(market(pub_, 40, false)), "holds");
    // Past all twenty: none has a day to come.
    run_checked(&mut w, at_time(4 + MAX_LISTINGS as u64, 0, 0));
    let said = w.submit(market(pub_, 40, false));
    assert!(said.is_ok(), "the calendar is empty again: {said:?}");
}

// Codex on PR 73: calling a market off after the shop stalls had set up but
// before it opened left their runners at the venue with the stock until
// the time it would have closed.
#[test]
fn calling_off_before_opening_sends_the_stall_runners_back_with_the_stock() {
    let mut w = brookside();
    let pub_ = place_of(&w, PlaceKind::Pub);
    w.submit(market(pub_, SAT, false)).expect("listed");
    run_checked(&mut w, at_time(SAT, 7, 45));
    let o = w.occasion(1, SAT).expect("arranged").clone();
    assert_eq!(o.state, State::Arranged);
    let runners: Vec<ResidentId> = o
        .stalls
        .iter()
        .filter(|s| s.shop.is_some() && s.phase != StallPhase::Booked)
        .filter_map(|s| s.by)
        .collect();
    assert!(
        !runners.is_empty(),
        "shop stalls set up by 07:45: {:?}",
        o.stalls
    );
    let said = w
        .submit(Command::CancelEvent {
            listing: 1,
            day: SAT,
        })
        .expect("called off");
    assert!(said.contains("called off"), "{said}");
    run_checked(&mut w, at_time(SAT, 9, 0));
    for r in &runners {
        assert_ne!(
            w.resident(*r).state,
            ResState::At(pub_),
            "runner {r:?} still at the pub an hour later"
        );
    }
    assert_eq!(w.stall_units(), 0, "stock back on the shelves by 09:00");
}
