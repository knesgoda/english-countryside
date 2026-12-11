//! Villagers' lifecycle (SYS-08, a villager year every 28 game days):
//! birthdays, leaving school, retiring, births and the parent who stays home,
//! couples and their homes, young adults leaving home or the village, deaths,
//! estates, children taken in, a long run with the books checked, and saves.

use ec_sim::life::{LEAVING_HOME_AGES, WORK_AWAY_AGES};
use ec_sim::model::*;
use ec_sim::settlement::{KinSpec, MemberSpec};
use ec_sim::t05;
use ec_sim::*;
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, TICKS_PER_DAY, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};
use ec_sim_folk::life::*;

const MIN: Tick = TICKS_PER_MINUTE;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

/// Place a building; returns its places.
fn place(w: &mut World, def: &str, x: i64, y: i64, rot: u32) -> Vec<PlaceId> {
    w.submit(Command::PlaceBuilding {
        def: def.into(),
        front: m(x, y),
        rot,
    })
    .unwrap_or_else(|e| panic!("{def} at ({x}, {y}): {e}"));
    let b = BuildingId(w.buildings.len() as u32 - 1);
    w.places
        .iter()
        .filter(|p| p.building == b)
        .map(|p| p.id)
        .collect()
}

fn member(given: &str, age: u32, job: Option<&str>) -> MemberSpec {
    MemberSpec {
        given: given.into(),
        age,
        job: job.map(str::to_string),
        sociable: Some(3),
    }
}

fn invite(
    w: &mut World,
    home: PlaceId,
    surname: &str,
    members: Vec<MemberSpec>,
    kin: Option<KinSpec>,
) -> Vec<ResidentId> {
    let first = w.residents.len() as u32;
    w.submit(Command::InviteHousehold {
        home,
        surname: surname.into(),
        members,
        kin,
    })
    .unwrap();
    (first..w.residents.len() as u32).map(ResidentId).collect()
}

fn healthy(w: &World) {
    let v = w.check_invariants();
    assert!(v.is_empty(), "day {}: {v:?}", w.tick / TICKS_PER_DAY + 1);
}

/// Run to `t` a minute at a time: no young child is ever left alone, and the
/// books and the people stay consistent.
fn run_checked(w: &mut World, t: Tick) {
    while w.tick < t {
        let next = (w.tick + MIN).min(t);
        w.run_until(next);
        let v = w.care_violations();
        assert!(
            v.is_empty(),
            "{}: {v:?}",
            ec_sim_core::time::fmt_tick(w.tick)
        );
    }
    healthy(w);
}

/// The first night (02:00) on which `rid` has a birthday, at or after `from`.
fn next_birthday(w: &World, rid: ResidentId, from: u64) -> u64 {
    let b = w.life.birthday(w.seed, rid);
    (from..from + YEAR_DAYS)
        .find(|d| day_of_year(*d) == b)
        .unwrap()
}

/// T-05's village with everyone moved in (day 1, 03:00).
fn village(seed: u64) -> (World, t05::T05Refs) {
    let (mut w, refs) = t05::build(seed);
    w.run_until(at(1, 3, 0));
    (w, refs)
}

#[test]
fn everyone_ages_once_a_villager_year_on_their_own_birthday() {
    let (mut w, _) = village(1);
    let before: Vec<(ResidentId, u32)> = w.residents.iter().map(|r| (r.id, r.age)).collect();
    let mut on_day: Vec<u64> = Vec::new();
    for d in 2..=YEAR_DAYS + 1 {
        w.run_until(at(d, 3, 0));
        for (id, age) in &before {
            let r = w.resident(*id);
            if r.state != ResState::Gone && r.age == age + 1 && !on_day.contains(&(id.0 as u64)) {
                assert_eq!(day_of_year(d), w.life.birthday(w.seed, *id), "{}", r.name);
                on_day.push(id.0 as u64);
            }
        }
    }
    for (id, age) in &before {
        let r = w.resident(*id);
        if r.state != ResState::Gone {
            assert_eq!(r.age, age + 1, "{} has had exactly one birthday", r.name);
        }
    }
    // Birthdays fall on different days, not all at once.
    let days: std::collections::BTreeSet<u64> = before
        .iter()
        .map(|(id, _)| w.life.birthday(w.seed, *id))
        .collect();
    assert!(days.len() > 3, "{days:?}");
    assert_eq!(season_label(YEAR_DAYS + 1), "Spring, year 2");
    healthy(&w);
}

#[test]
fn at_17_school_ends_and_work_begins_and_at_67_people_retire() {
    let (mut w, refs) = village(2);
    let asha = w
        .residents
        .iter()
        .find(|r| r.name == "Asha Shah")
        .unwrap()
        .id;
    let frank = w
        .residents
        .iter()
        .find(|r| r.name == "Frank Dawes")
        .unwrap()
        .id;
    w.residents[asha.index()].age = 16;
    w.residents[frank.index()].age = 66;
    let landlord = w.resident(frank).job.expect("Frank keeps the pub");
    // Asha's school place first.
    w.run_until(at(2, 6, 0));
    assert!(w.resident(asha).school.is_some());
    let a_day = next_birthday(&w, asha, 2);
    let f_day = next_birthday(&w, frank, 2);
    w.run_until(at(a_day, 3, 0));
    let a = w.resident(asha);
    assert_eq!(a.age, 17);
    assert!(a.school.is_none(), "school is over");
    assert!(a.seeking_work || a.job.is_some(), "{}", a.last_note);
    assert!(a.exceptions.iter().any(|e| e.1.contains("finished school")));
    w.run_until(at(f_day, 3, 0));
    let f = w.resident(frank);
    assert_eq!(f.age, 67);
    assert!(f.job.is_none() && !f.seeking_work, "{}", f.last_note);
    assert!(
        f.exceptions
            .iter()
            .any(|e| e.1 == "retired from Landlord at Pub 1"),
        "{:?}",
        f.exceptions
    );
    // The pub's post is open again, and Frank draws a pension at payday.
    assert_ne!(w.jobs[landlord.index()].holder, Some(frank));
    let year = year_of(f_day);
    let yb = w.life.years.iter().find(|y| y.year == year).unwrap();
    assert!(yb.retirements >= 1);
    w.run_until(at(f_day + 8, 3, 0));
    let hh = w.resident(frank).household;
    assert!(w
        .ledger
        .iter()
        .any(|e| e.reason == "state pension" && e.to == Account::Household(hh)));
    let _ = refs;
    healthy(&w);
}

#[test]
fn a_death_frees_the_job_and_the_estate_passes_to_family() {
    let (mut w, refs) = village(3);
    w.run_until(at(3, 1, 0));
    let tom_home = w.resident(refs.parent).household;
    let pryor = w.resident(refs.gran).household;
    let (joan, arthur) = (refs.gran, refs.grandad);
    w.run_until(at(3, 2, 30));
    assert!(w.pass_away(arthur, "old age"));
    healthy(&w);
    assert_eq!(w.resident(arthur).state, ResState::Gone);
    assert_eq!(w.households[pryor.index()].members, vec![joan]);
    let a = w.life.archived(arthur).expect("archived");
    assert_eq!(a.how, Departure::Died);
    assert!(w
        .resident(joan)
        .exceptions
        .iter()
        .any(|e| e.1.contains("Arthur Pryor, their partner, died")));
    // Joan stays on; the household carries on.
    w.run_until(at(5, 2, 30));
    let cash = w.households[pryor.index()].cash_p;
    let food = w.households[pryor.index()].pantry_units;
    let tom_cash = w.households[tom_home.index()].cash_p;
    assert!(w.pass_away(joan, "old age"));
    healthy(&w);
    // Nobody left: the cottage is free and the savings went to Tom, her son.
    assert!(w.households[pryor.index()].members.is_empty());
    assert!(w.vacant_homes().contains(&refs.gran_home));
    assert_eq!(w.households[pryor.index()].cash_p, 0);
    assert_eq!(w.households[pryor.index()].pantry_units, 0);
    let inherited: i64 = w
        .ledger
        .iter()
        .filter(|e| e.reason == "inheritance" && e.to == Account::Household(tom_home))
        .map(|e| e.amount)
        .sum();
    let arrears_paid: i64 = w
        .ledger
        .iter()
        .filter(|e| e.reason == "rent arrears (estate)")
        .map(|e| e.amount)
        .sum();
    assert_eq!(inherited + arrears_paid, cash);
    assert_eq!(w.households[tom_home.index()].cash_p, tom_cash + inherited);
    assert!(
        food == 0
            || w.ledger
                .iter()
                .any(|e| e.reason == "provisions passed to family")
    );
    // The empty household stops planning, and the village carries on.
    run_checked(&mut w, at(7, 2, 0));
    // (She died before day 5's plans were made.)
    assert_eq!(w.households[pryor.index()].planned_day, 4);
    assert!(w.resident(joan).plan.is_empty());
    let year = year_of(5);
    assert_eq!(
        w.life.years.iter().find(|y| y.year == year).unwrap().deaths,
        2
    );
}

#[test]
fn an_orphaned_child_is_fetched_by_her_grandparents() {
    let (mut w, refs) = village(4);
    w.run_until(at(3, 2, 30));
    let lily = refs.child;
    let pryor = w.resident(refs.gran).household;
    let hartwell = w.resident(lily).household;
    let cash = w.households[hartwell.index()].cash_p;
    let gran_cash = w.households[pryor.index()].cash_p;
    assert!(w.pass_away(refs.parent, "a short illness"));
    // Lily now belongs with her grandparents, and one of them is on the way.
    assert_eq!(w.resident(lily).household, pryor);
    assert_eq!(w.resident(lily).home, refs.gran_home);
    assert!(!w.life.bereaved.is_empty());
    assert!(w.care_violations().is_empty(), "{:?}", w.care_violations());
    healthy(&w);
    // Her inheritance went with her.
    assert_eq!(w.households[hartwell.index()].cash_p, 0);
    let arrears: i64 = w
        .ledger
        .iter()
        .filter(|e| e.reason == "rent arrears" && e.from == Account::Household(hartwell))
        .map(|e| e.amount)
        .sum();
    assert_eq!(
        w.households[pryor.index()].cash_p,
        gran_cash + cash - arrears
    );
    // Walked over and back, never alone, home before the household plans.
    run_checked(&mut w, at(3, 4, 0));
    assert_eq!(w.resident(lily).state, ResState::At(refs.gran_home));
    // Next school day she is taken to school from her grandparents' cottage.
    run_checked(&mut w, at(3, 10, 0));
    assert_eq!(w.resident(lily).state, ResState::At(refs.school));
    run_checked(&mut w, at(3, 20, 0));
    assert_eq!(w.resident(lily).state, ResState::At(refs.gran_home));
    assert!(w.vacant_homes().contains(&refs.home));
}

#[test]
fn with_no_family_here_a_relative_comes_from_the_region() {
    let (mut w, _) = village(5);
    let cottage = place(&mut w, "ec.cottage", -30, 6, 0)[0];
    let kids = invite(
        &mut w,
        cottage,
        "Lark",
        vec![member("Kay", 31, None), member("Ben", 6, None)],
        None,
    );
    w.run_until(at(3, 2, 30));
    let h = w.resident(kids[1]).household;
    let before = w.residents.len();
    assert!(w.pass_away(kids[0], "a short illness"));
    assert_eq!(w.residents.len(), before + 1, "one relative is on the way");
    let aunt = ResidentId(before as u32);
    let a = w.resident(aunt);
    assert_eq!(a.household, h);
    assert!(
        matches!(&a.state, ResState::Walking(t) if t.to == cottage && w.place(t.from).kind == PlaceKind::Gateway)
    );
    assert_eq!(w.resident(kids[1]).kin_of(aunt), Some(Rel::Ward));
    assert!(w
        .ledger
        .iter()
        .any(|e| e.reason == "relative arrived with savings"));
    run_checked(&mut w, at(3, 4, 0));
    assert_eq!(w.resident(aunt).state, ResState::At(cottage));
    // Once the aunt or uncle is home with him, the night round lets go.
    run_checked(&mut w, at(4, 2, 1));
    assert!(w.life.bereaved.is_empty());
    assert!(w.care_violations().is_empty());
}

#[test]
fn a_baby_is_born_at_home_and_a_parent_stays_home_until_she_is_three() {
    let (mut w, _) = village(6);
    let cottage = place(&mut w, "ec.cottage", -30, 6, 0)[0];
    let pair = invite(
        &mut w,
        cottage,
        "Brook",
        vec![
            member("Nell", 29, Some("Shop assistant")),
            member("Owen", 31, Some("Bar staff")),
        ],
        None,
    );
    w.run_until(at(2, 3, 0));
    let h = w.resident(pair[0]).household;
    assert!(w.begin_expecting(h));
    assert!(!w.begin_expecting(h), "one at a time");
    let due = w.life.expecting[0].due_day;
    assert_eq!(due, 2 + ec_sim::life::DUE_DAYS);
    let before = w.residents.len();
    w.run_until(at(due, 2, 30));
    assert_eq!(w.residents.len(), before + 1);
    let baby = ResidentId(before as u32);
    let b = w.resident(baby);
    assert_eq!(b.age, 0);
    assert_eq!(b.state, ResState::At(cottage));
    assert!(b.name.ends_with("Brook"));
    assert_eq!(w.life.born_on(baby), Some(due));
    assert_eq!(w.life.birthday(w.seed, baby), day_of_year(due));
    for p in &pair {
        assert_eq!(w.resident(*p).kin_of(baby), Some(Rel::Parent));
    }
    assert!(w.households[h.index()].members.contains(&baby));
    // One parent gave up work to look after her; the lower wage.
    let carers: Vec<ResidentId> = pair
        .iter()
        .copied()
        .filter(|p| w.resident(*p).job.is_none())
        .collect();
    assert_eq!(carers.len(), 1);
    let c = w.resident(carers[0]);
    assert!(c.last_note.contains("to look after"), "{}", c.last_note);
    assert!(!c.seeking_work);
    // Never alone, through a working day.
    run_checked(&mut w, at(due + 1, 22, 0));
    let year = year_of(due);
    assert_eq!(
        w.life.years.iter().find(|y| y.year == year).unwrap().births,
        1
    );
    // Three birthdays later, the parent looks for work again.
    let third = (due..due + 4 * YEAR_DAYS)
        .filter(|d| day_of_year(*d) == day_of_year(due))
        .nth(3)
        .unwrap();
    w.run_until(at(third, 3, 0));
    assert_eq!(w.resident(baby).age, 3);
    let c = w.resident(carers[0]);
    assert!(c.seeking_work || c.job.is_some(), "{}", c.last_note);
    healthy(&w);
}

#[test]
fn a_couple_moves_in_together_and_her_savings_come_too() {
    let (mut w, _) = village(7);
    let cottage = place(&mut w, "ec.cottage", -30, 6, 0)[0];
    let will = invite(
        &mut w,
        cottage,
        "Moss",
        vec![member("Will", 22, None)],
        None,
    )[0];
    w.run_until(at(2, 2, 30));
    let ruth = w
        .residents
        .iter()
        .find(|r| r.name == "Ruth Webb")
        .unwrap()
        .id;
    let sam = w
        .residents
        .iter()
        .find(|r| r.name == "Sam Webb")
        .unwrap()
        .id;
    // Arriving together a generation apart, Sam is Ruth's father.
    assert_eq!(w.resident(sam).kin_of(ruth), Some(Rel::Parent));
    let webb = w.resident(ruth).household;
    let moss = w.resident(will).household;
    let webb_cash = w.households[webb.index()].cash_p;
    let line = w.form_couple(ruth, will);
    assert!(line.contains("live together at"), "{line}");
    // Will lives on his own, so Ruth moves in, with half her family's savings.
    assert_eq!(w.resident(ruth).household, moss);
    assert_eq!(w.resident(ruth).home, cottage);
    w.run_until(w.tick + 1);
    assert!(matches!(&w.resident(ruth).state, ResState::Walking(t) if t.to == cottage));
    assert_eq!(w.households[webb.index()].cash_p, webb_cash - webb_cash / 2);
    assert_eq!(w.resident(ruth).kin_of(will), Some(Rel::Partner));
    healthy(&w);
    run_checked(&mut w, at(2, 4, 0));
    assert_eq!(w.resident(ruth).state, ResState::At(cottage));
    run_checked(&mut w, at(3, 2, 0));
    // She still works at the workshop, from her new home.
    assert!(w.resident(ruth).job.is_some());
}

#[test]
fn a_couple_with_no_home_waits_then_moves_into_a_new_one() {
    let (mut w, _) = village(8);
    w.run_until(at(2, 2, 30));
    let ruth = w
        .residents
        .iter()
        .find(|r| r.name == "Ruth Webb")
        .unwrap()
        .id;
    let asha = w
        .residents
        .iter()
        .find(|r| r.name == "Asha Shah")
        .unwrap()
        .id;
    w.residents[asha.index()].age = 20;
    let line = w.form_couple(ruth, asha);
    // Both live with their parents and no home is empty: they live apart.
    assert!(line.contains("live apart"), "{line}");
    assert_eq!(w.life.waiting.len(), 1);
    assert_eq!(
        w.life_story(ruth)
            .iter()
            .filter(|l| l.contains("Living apart"))
            .count(),
        1
    );
    // A cottage is built; that night they move in together.
    let cottage = place(&mut w, "ec.cottage", -30, 6, 0)[0];
    let (webb, shah) = (w.resident(ruth).household, w.resident(asha).household);
    run_checked(&mut w, at(3, 4, 0));
    let h = w.resident(ruth).household;
    assert_eq!(w.resident(asha).household, h);
    assert_ne!(h, webb);
    assert_ne!(h, shah);
    assert_eq!(w.households[h.index()].home, cottage);
    assert_eq!(w.resident(ruth).state, ResState::At(cottage));
    assert_eq!(w.resident(asha).state, ResState::At(cottage));
    assert!(w.life.waiting.is_empty());
    assert!(w.households[h.index()].cash_p > 0, "each brought a share");
    let yb = w.life.years.last().unwrap();
    assert!(yb.new_households >= 1 && yb.couples >= 1);
}

#[test]
fn a_young_adult_who_waits_a_year_for_a_home_moves_away() {
    let (mut w, _) = village(10);
    w.run_until(at(2, 2, 30));
    let ruth = w
        .residents
        .iter()
        .find(|r| r.name == "Ruth Webb")
        .unwrap()
        .id;
    let job = w.resident(ruth).job.expect("apprentice");
    let webb = w.resident(ruth).household;
    assert!(!w.want_own_home(ruth), "no empty home");
    assert_eq!(w.life.waiting.len(), 1);
    // A year later, still no home: she walks out by the regional road.
    w.run_until(at(2 + YEAR_DAYS, 2, 1));
    assert!(w.life.is_leaving(ruth), "{}", w.resident(ruth).last_note);
    assert!(
        matches!(&w.resident(ruth).state, ResState::Walking(t) if t.purpose == Purpose::Leaving)
    );
    assert!(
        w.households[webb.index()].members.contains(&ruth),
        "until she is gone"
    );
    let cash = w.households[webb.index()].cash_p;
    let size = w.households[webb.index()].members.len() as i64;
    run_checked(&mut w, at(2 + YEAR_DAYS, 4, 0));
    let r = w.resident(ruth);
    assert_eq!(r.state, ResState::Gone);
    assert!(r.job.is_none());
    assert!(w.jobs[job.index()].holder != Some(ruth));
    let a = w.life.archived(ruth).unwrap();
    assert_eq!(a.how, Departure::MovedAway);
    assert_eq!(a.reason, "no home free in the village for a year");
    let took: i64 = w
        .ledger
        .iter()
        .filter(|e| e.reason == "moved away with savings" && e.from == Account::Household(webb))
        .map(|e| e.amount)
        .sum();
    assert_eq!(took, cash / size);
    assert!(!w.households[webb.index()].members.contains(&ruth));
    assert_eq!(w.life.years.last().unwrap().moved_away, 1);
    assert!(w
        .life_lines()
        .iter()
        .any(|l| l.contains("Ruth Webb moved away")));
}

#[test]
fn with_an_empty_home_she_moves_into_it() {
    let (mut w, _) = village(9);
    w.run_until(at(2, 2, 30));
    let cottage = place(&mut w, "ec.cottage", -30, 6, 0)[0];
    let ruth = w
        .residents
        .iter()
        .find(|r| r.name == "Ruth Webb")
        .unwrap()
        .id;
    assert!(w.want_own_home(ruth));
    let h = w.resident(ruth).household;
    assert_eq!(w.households[h.index()].home, cottage);
    assert_eq!(w.households[h.index()].name, "The Webb household");
    run_checked(&mut w, at(3, 22, 0));
    assert_eq!(w.resident(ruth).state, ResState::At(cottage));
    assert!(
        w.resident(ruth).job.is_some(),
        "she keeps her apprenticeship"
    );
}

#[test]
fn an_estate_with_no_family_goes_to_the_crown() {
    let (mut w, _) = village(11);
    let cottage = place(&mut w, "ec.cottage", -30, 6, 0)[0];
    let hal = invite(&mut w, cottage, "Fenn", vec![member("Hal", 58, None)], None)[0];
    w.run_until(at(2, 2, 30));
    let h = w.resident(hal).household;
    let cash = w.households[h.index()].cash_p;
    assert!(w.pass_away(hal, "a short illness"));
    let crown: i64 = w
        .ledger
        .iter()
        .filter(|e| e.reason == "estate to the Crown (no family)")
        .map(|e| e.amount)
        .sum();
    let arrears: i64 = w
        .ledger
        .iter()
        .filter(|e| e.reason == "rent arrears (estate)")
        .map(|e| e.amount)
        .sum();
    assert_eq!(crown + arrears, cash);
    assert!(w.vacant_homes().contains(&cottage));
    healthy(&w);
}

#[test]
fn lifecycle_saves_continue_identically() {
    let (mut w, _) = village(12);
    w.run_until(at(30, 2, 5));
    let saved = w.save_string();
    assert!(saved.contains("\nlife "), "the lifecycle is saved");
    let mut b = World::load_string(&saved).unwrap();
    assert_eq!(b.state_hash(), w.state_hash());
    w.run_until(at(60, 12, 0));
    b.run_until(at(60, 12, 0));
    assert_eq!(b.state_hash(), w.state_hash());
}

#[test]
fn the_frozen_fixture_has_no_lifecycle() {
    let (w, _) = build_fixture(ACCEPTANCE_SEED);
    assert!(!w.life.enabled);
    assert!(!w.save_string().contains("\nlife "), "no life chunk");
}

/// A grown village over eight villager years: people are born, pair up,
/// move, leave and die, and through all of it nobody appears from nowhere,
/// no child is left alone in the night, and the books balance.
#[test]
fn eight_villager_years_keep_people_and_books_real() {
    use ec_sim::town::{build_town, Mix};
    let (mut w, b) = build_town(0x00EC_11FE, 120, Mix::Village, 10);
    assert!(w.live_households() > 40, "{b:?}");
    let start_pop = w.population();
    let mut seen = w.residents.len();
    let end_day = 10 + 8 * YEAR_DAYS;
    let mut day = w.tick / TICKS_PER_DAY + 1;
    while day < end_day {
        // The night round, a minute at a time.
        let t0 = at(day, 1, 59);
        w.run_until(t0);
        while w.tick < at(day, 3, 0) {
            let next = w.tick + MIN;
            w.run_until(next);
            for i in seen..w.residents.len() {
                let r = &w.residents[i];
                let born = w.life.born_on(r.id).is_some();
                let from_road = matches!(&r.state, ResState::Walking(t) if w.place(t.from).kind == PlaceKind::Gateway);
                assert!(
                    (born && r.age == 0 && r.state == ResState::At(r.home)) || from_road,
                    "{} appeared as {:?}",
                    r.name,
                    r.state
                );
            }
            seen = w.residents.len();
            let v = w.care_violations();
            assert!(
                v.is_empty(),
                "{}: {v:?}",
                ec_sim_core::time::fmt_tick(w.tick)
            );
        }
        // The day, checked hourly.
        for hour in 4..24 {
            w.run_until(at(day, hour, 0));
            for i in seen..w.residents.len() {
                let r = &w.residents[i];
                assert!(
                    matches!(&r.state, ResState::Walking(t) if w.place(t.from).kind == PlaceKind::Gateway),
                    "{} appeared as {:?}",
                    r.name,
                    r.state
                );
            }
            seen = w.residents.len();
            let v = w.care_violations();
            assert!(
                v.is_empty(),
                "{}: {v:?}",
                ec_sim_core::time::fmt_tick(w.tick)
            );
        }
        if day.is_multiple_of(YEAR_DAYS) {
            healthy(&w);
        }
        day += 1;
    }
    healthy(&w);
    let total = |f: fn(&YearBook) -> u32| w.life.years.iter().map(f).sum::<u32>();
    let (births, deaths, couples) = (
        total(|y| y.births),
        total(|y| y.deaths),
        total(|y| y.couples),
    );
    assert!(
        births > 0 && couples > 0,
        "births {births}, couples {couples}"
    );
    // Every archived person is gone, and everyone gone is archived.
    let gone = w
        .residents
        .iter()
        .filter(|r| r.state == ResState::Gone)
        .count();
    assert_eq!(gone, w.life.archive.len());
    assert_eq!(
        deaths as usize,
        w.life
            .archive
            .iter()
            .filter(|a| a.how == Departure::Died)
            .count()
    );
    // Everyone who moved away had a reason that fits who they were.
    let mut for_work = 0;
    for a in w
        .life
        .archive
        .iter()
        .filter(|a| a.how == Departure::MovedAway)
    {
        match a.reason.as_str() {
            "no work in the village" => {
                for_work += 1;
                assert!(WORK_AWAY_AGES.contains(&a.age), "{} at {}", a.name, a.age);
            }
            "no home free in the village for a year" => {
                // Old enough to want a home when they started waiting; a
                // birthday may pass while they wait.
                let (lo, hi) = (*LEAVING_HOME_AGES.start(), *LEAVING_HOME_AGES.end());
                assert!((lo..=hi + 1).contains(&a.age), "{} at {}", a.name, a.age);
            }
            other => panic!("{} moved away for {other:?}", a.name),
        }
    }
    assert!(for_work > 0, "nobody went to find work in eight years");
    let pop = w.population();
    assert!(
        pop * 2 > start_pop,
        "the village lives on: {start_pop} -> {pop}"
    );
    eprintln!(
        "{start_pop} -> {pop} people; {births} births, {deaths} deaths, {couples} couples, {} moved away; {:?}",
        total(|y| y.moved_away),
        w.life.years.last()
    );
}

/// Review finding: a leaver whose way out is cut by a road removal is sent
/// home. They must stop leaving and rejoin their household's plans.
#[test]
fn a_leaver_turned_back_by_a_removed_road_stays_and_rejoins_the_household() {
    let (mut w, _) = village(10);
    w.run_until(at(2, 3, 0));
    let ruth = w
        .residents
        .iter()
        .find(|r| r.name == "Ruth Webb")
        .unwrap()
        .id;
    let webb = w.resident(ruth).household;
    let home = w.resident(ruth).home;
    assert_eq!(w.resident(ruth).state, ResState::At(home));
    assert!(w.begin_leaving(ruth, "no work in the village"));
    // She sets off east along Main Street; cut the road to the region ahead.
    w.run_until(w.tick + 1);
    assert!(
        matches!(&w.resident(ruth).state, ResState::Walking(t) if t.purpose == Purpose::Leaving)
    );
    let junction = t05::road_between(&w, t05::COUNTY_JUNCTION.0, t05::COUNTY_JUNCTION.1)
        .expect("county junction road");
    let msg = w.submit(Command::RemoveRoad { road: junction }).unwrap();
    assert!(msg.contains("turned back"), "{msg}");
    run_checked(&mut w, at(2, 4, 0));
    let r = w.resident(ruth);
    assert_eq!(r.state, ResState::At(home), "{}", r.last_note);
    assert!(!w.life.is_leaving(ruth));
    assert!(r.exceptions.iter().any(|e| e.1.contains("turned back")));
    assert!(w.households[webb.index()].members.contains(&ruth));
    assert!(w.life.archived(ruth).is_none());
    // The next morning she is planned with her household again.
    run_checked(&mut w, at(3, 9, 0));
    assert_eq!(w.resident(ruth).plan_day, 3);
}

/// Review finding: a widowed parent who moves in with a new partner before
/// the baby is due takes the pregnancy with them; the baby is still born.
#[test]
fn a_baby_on_the_way_moves_with_a_widowed_parent() {
    let (mut w, _) = village(13);
    let first = place(&mut w, "ec.cottage", -30, 6, 0)[0];
    let second = place(&mut w, "ec.cottage", -200, 6, 0)[0];
    // Owen lives alone in the first cottage (the lower household id).
    let owen = invite(&mut w, first, "Lowe", vec![member("Owen", 33, None)], None)[0];
    let pair = invite(
        &mut w,
        second,
        "Brook",
        vec![
            member("Nell", 29, Some("Shop assistant")),
            member("Ben", 31, Some("Bar staff")),
        ],
        None,
    );
    let (nell, ben) = (pair[0], pair[1]);
    w.run_until(at(2, 3, 0));
    let old = w.resident(nell).household;
    assert!(w.begin_expecting(old));
    let due = w.life.expecting[0].due_day;
    assert_eq!(w.resident(ben).state, ResState::At(second));
    assert!(w.pass_away(ben, "a short illness"));
    // Both now live alone in homes of the same size: Nell moves to Owen's,
    // the lower household id.
    w.form_couple(nell, owen);
    let lowe = w.resident(owen).household;
    assert_eq!(w.resident(nell).household, lowe);
    assert_eq!(w.life.expecting.len(), 1);
    assert_eq!(w.life.expecting[0].household, lowe, "the baby moves too");
    let before = w.residents.len();
    run_checked(&mut w, at(due, 3, 0));
    assert_eq!(w.residents.len(), before + 1, "born, not lost");
    let baby = ResidentId(before as u32);
    assert_eq!(w.resident(baby).household, lowe);
    assert_eq!(w.resident(baby).state, ResState::At(first));
    assert_eq!(w.resident(nell).kin_of(baby), Some(Rel::Parent));
    assert_eq!(w.resident(ben).kin_of(baby), Some(Rel::Parent));
    assert!(w.life.expecting.is_empty());
}
