//! Section 48: help with housing costs, possession and homelessness
//! (GP-044 part 2).

use ec_sim::housing::*;
use ec_sim::housing_report::*;
use ec_sim::model::*;
use ec_sim::tenure_report::build;
use ec_sim::tenure_report::{blank, building};
use ec_sim::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, TICKS_PER_DAY};

fn after(s: &Story, text: &str) -> Option<u64> {
    s.logged(text).map(|t| t / TICKS_PER_DAY + 1)
}

#[test]
fn universal_credit_by_hand() {
    // Single, 25 or over, a council home with one spare bedroom.
    let a = universal_credit(&UcIn {
        housing_p: 9_000 * (100 - SPARE_ONE_PCT) / 100,
        ..Default::default()
    });
    assert_eq!(
        (a.standard_p, a.housing_p, a.award_p),
        (9_805, 7_740, 17_545)
    );
    // Under 25 gets the lower rate.
    let y = universal_credit(&UcIn {
        under_25: true,
        ..Default::default()
    });
    assert_eq!(y.standard_p, wk(UC_SINGLE_U25_PM));
    // A couple with two children earning £300 a week: the work allowance
    // with housing costs, then 55% of the rest.
    let b = universal_credit(&UcIn {
        couple: true,
        children: 2,
        housing_p: lha_week(2, false),
        earned_p: 30_000,
        ..Default::default()
    });
    assert_eq!(
        b.earnings_off_p,
        (30_000 - wk(WORK_ALLOWANCE_HOUSING_PM)) * 55 / 100
    );
    assert_eq!(b.award_p, 35_071);
    // No children: no work allowance.
    let c = universal_credit(&UcIn {
        earned_p: 10_000,
        ..Default::default()
    });
    assert_eq!(c.earnings_off_p, 5_500);
}

#[test]
fn benefit_cap_and_savings() {
    let capped = universal_credit(&UcIn {
        couple: true,
        children: 4,
        housing_p: lha_week(3, false),
        ..Default::default()
    });
    assert_eq!(capped.award_p, wk(CAP_FAMILY_PM));
    assert_eq!(capped.capped_p, 20_717);
    // Single people have the lower cap.
    let single = universal_credit(&UcIn {
        housing_p: 100_000,
        ..Default::default()
    });
    assert_eq!(single.award_p, wk(CAP_SINGLE_PM));
    // Earnings of £881 a month lift it; £880 do not.
    let lifted = universal_credit(&UcIn {
        couple: true,
        children: 4,
        housing_p: lha_week(3, false),
        earned_p: 20_331,
        ..Default::default()
    });
    assert_eq!(lifted.capped_p, 0);
    let not = universal_credit(&UcIn {
        couple: true,
        children: 4,
        housing_p: lha_week(3, false),
        earned_p: 20_300,
        ..Default::default()
    });
    assert!(not.capped_p > 0);
    // Tariff income: £4.35 a month for each £250 (or part) over £6,000.
    let t = |cap: i64| {
        universal_credit(&UcIn {
            capital_p: cap,
            ..Default::default()
        })
    };
    assert_eq!(t(600_000).tariff_p, 0);
    assert_eq!(t(600_001).tariff_p, wk(435));
    assert_eq!(t(1_000_000).tariff_p, 1_606);
    assert!(t(1_600_000).award_p > 0);
    assert_eq!(t(1_600_001).award_p, 0);
}

#[test]
fn pension_age_support() {
    let (pc, deemed) = pension_credit(false, 23_000, 0);
    assert_eq!((pc, deemed), (800, 0));
    assert_eq!(housing_benefit(false, 9_000, 23_000, pc, deemed, 0), 9_000);
    let (pc2, d2) = pension_credit(true, 46_000, 0);
    assert_eq!(pc2, 0);
    assert_eq!(housing_benefit(true, 9_000, 46_000, pc2, d2, 0), 2_712);
    // £1 a week for each £500 (or part) over £10,000.
    assert_eq!(pension_credit(false, 0, 1_000_000).1, 0);
    assert_eq!(pension_credit(false, 0, 1_000_001).1, 100);
    assert_eq!(pension_credit(false, 0, 1_100_000).1, 200);
    // Over £16,000 and no Pension Credit: no Housing Benefit.
    assert_eq!(housing_benefit(false, 9_000, 40_000, 0, 0, 1_700_000), 0);
}

#[test]
fn housing_allowance_and_bedrooms() {
    assert_eq!(lha_week(1, true), 9_336);
    assert_eq!(lha_week(1, false), 13_500);
    assert_eq!(lha_week(4, false), wk(120_000));
    assert_eq!(lha_week(9, false), lha_week(4, false));
    assert_eq!(bedrooms_needed(&[50], 0), 1);
    assert_eq!(bedrooms_needed(&[38, 37, 3, 5], 1), 2);
    assert_eq!(bedrooms_needed(&[38, 37, 3, 5, 8], 1), 3);
    assert_eq!(bedrooms_needed(&[45, 43, 19, 16], 1), 3);
    assert_eq!(home_bedrooms(5), 3);
    assert_eq!(real_days(365), ec_sim::condition::YEAR as u64);
}

#[test]
fn eviction_to_temporary_accommodation_then_a_council_home() {
    let mut w = village();
    w.submit(building("ec.terrace_pair", EAST))
        .expect("terrace");
    let east = w.buildings.last().map(|b| b.id).expect("east");
    let h = pick(&w, Pick::Family);
    let mut s = Story::new("family", &w, h);
    fall_behind(&mut w, h);
    s.days(&mut w, 8, 35, |_, _, _| {});
    let n = s.stage(Stage::Notice).expect("notice").clone();
    let c = s.stage(Stage::Claim).expect("claim").clone();
    let o = s.stage(Stage::Order).expect("order").clone();
    assert_eq!(n.next, n.opened + real_days(NOTICE_DAYS));
    assert!(c.claimed >= n.next && c.claimed < n.next + TICKS_PER_DAY);
    assert_eq!(c.next, c.claimed + real_days(HEARING_DAYS));
    assert_eq!(o.next, c.claimed + real_days(LANDLORD_DAYS));
    let bailiffs = s.logged("The bailiffs came").expect("bailiffs");
    assert!(bailiffs >= o.next && bailiffs < o.next + TICKS_PER_DAY);
    // A child at home: temporary accommodation in the empty terrace.
    let hh = s.household(&w);
    let p = w.placement_of(hh).expect("placed").clone();
    assert_eq!(w.place(p.home).building, east);
    let ages: Vec<u32> = s.people.iter().map(|m| w.resident(*m).age).collect();
    assert_eq!(p.charge_p, lha_week(bedrooms_needed(&ages, 1), false));
    assert_eq!(w.claim_of(hh).map(|c| c.housing_p), Some(p.charge_p));
    assert_eq!(
        w.claim_of(hh).map(|c| c.ctr_p),
        Some(ec_sim::economy::COUNCIL_TAX_P * 80 / 100)
    );
    assert!(w.check_invariants().is_empty());
    // Switching off is refused while they are placed.
    assert!(w.submit(Command::SetHousingSupport { on: false }).is_err());
    // A council home appears: theirs, the next night.
    w.submit(building("ec.terrace_pair", WEST)).expect("west");
    let west = w.buildings.last().map(|b| b.id).expect("west");
    w.submit(Command::BuyCouncilHomes { building: west })
        .expect("buy");
    s.days(&mut w, 36, 37, |_, _, _| {});
    let hh = s.household(&w);
    let home = w.households[hh.index()].home;
    assert_eq!(w.place(home).building, west);
    assert!(w.is_council_home(home));
    assert!(w.placement_of(hh).is_none());
    assert_eq!(w.housing.book.from_ta, 1);
    assert!(s.violations.is_empty(), "{:?}", s.violations);
}

#[test]
fn placed_in_the_towns_they_leave_together_and_the_council_pays_two_years() {
    let mut w = village();
    let h = pick(&w, Pick::Family);
    let mut s = Story::new("away", &w, h);
    fall_behind(&mut w, h);
    let start = w.tick;
    let mut left = vec![];
    s.days(&mut w, 8, 90, |w, s, _| left.push(s.gone(w)));
    assert_eq!(w.housing.book.away, 1);
    assert_eq!(s.gone(&w), s.people.len());
    // Nobody went before the others.
    assert!(left.iter().all(|n| *n == 0 || *n == s.people.len()));
    let since = s.logged("in the towns").expect("placed");
    let paid: Vec<_> = w
        .ledger
        .iter()
        .filter(|e| {
            e.tick > start && e.reason == "temporary accommodation in the towns (out of area)"
        })
        .collect();
    assert!(paid
        .iter()
        .all(|e| e.amount == TA_WEEK_P && e.tick < since + real_days(AWAY_DAYS)));
    let last = paid.last().expect("paid").tick;
    assert!(last + 7 * TICKS_PER_DAY >= since + real_days(AWAY_DAYS));
    assert!(w.housing.away.is_empty());
    assert!(s.violations.is_empty(), "{:?}", s.violations);
}

#[test]
fn single_person_goes_to_family_or_leaves() {
    let mut w = village();
    let h = pick(&w, Pick::Single);
    let mut s = Story::new("single", &w, h);
    fall_behind(&mut w, h);
    s.days(&mut w, 8, 31, |_, _, _| {});
    assert_eq!(w.housing.book.left, 1);
    assert_eq!(s.gone(&w), 1);
    assert!(w.housing.placed.is_empty() && w.housing.away.is_empty());
    // With a relative in the village they move in with them instead.
    let mut w = village();
    let h = pick(&w, Pick::Single);
    let lone = w.households[h.index()].members[0];
    let other = w
        .residents
        .iter()
        .find(|r| r.household != h && is_adult(r.age) && !w.is_gone(r.id))
        .map(|r| r.id)
        .expect("someone");
    w.residents[lone.index()].kin.push(Kin {
        who: other,
        rel: Rel::Sibling,
    });
    let mut s = Story::new("kin", &w, h);
    fall_behind(&mut w, h);
    s.days(&mut w, 8, 31, |_, _, _| {});
    assert_eq!(w.housing.book.with_family, 1);
    assert_eq!(w.resident(lone).household, w.resident(other).household);
    assert!(!w.is_gone(lone));
    assert!(s.violations.is_empty(), "{:?}", s.violations);
}

#[test]
fn prevention_fund_clears_arrears_only_for_those_who_can_keep_up() {
    let mut w = village();
    w.submit(Command::SetPrevention {
        village: VillageId(0),
        on: true,
    })
    .expect("prevention");
    let h = pick(&w, Pick::Earner);
    let wage = w
        .resident(w.households[h.index()].members[0])
        .job
        .map_or(0, |j| w.weekly_wage_p(j));
    let owed = fall_behind(&mut w, h) + wage;
    w.tenure
        .holdings
        .iter_mut()
        .find(|x| x.household == h)
        .expect("let")
        .owed_p = owed;
    let mut s = Story::new("fund", &w, h);
    s.out = false;
    s.days(&mut w, 8, 20, |_, _, _| {});
    let n = s.stage(Stage::Notice).expect("notice").clone();
    assert_eq!(w.housing.book.saved, 1);
    assert_eq!(w.housing.book.fund_p, n.owed_p);
    assert!(w.case_of(h).is_none());
    assert_eq!(w.holding_of(h).map(|x| x.owed_p), Some(0));
    // Out of work, the same arrears are not cleared.
    let mut w = village();
    w.submit(Command::SetPrevention {
        village: VillageId(0),
        on: true,
    })
    .expect("prevention");
    let h = pick(&w, Pick::Earner);
    fall_behind(&mut w, h);
    let mut s = Story::new("no fund", &w, h);
    s.days(&mut w, 8, 20, |_, _, _| {});
    assert_eq!(w.housing.book.saved, 0);
    assert_eq!(w.housing.book.fund_p, 0);
    assert!(s.logged("could not save").is_some());
}

#[test]
fn prevention_moves_a_family_before_the_bailiffs() {
    let mut w = village();
    w.submit(Command::SetPrevention {
        village: VillageId(0),
        on: true,
    })
    .expect("prevention");
    w.submit(building("ec.terrace_pair", WEST)).expect("west");
    let west = w.buildings.last().map(|b| b.id).expect("west");
    w.submit(Command::BuyCouncilHomes { building: west })
        .expect("buy");
    let h = pick(&w, Pick::Family);
    let mut s = Story::new("early", &w, h);
    fall_behind(&mut w, h);
    s.days(&mut w, 8, 16, |_, _, _| {});
    assert_eq!(w.housing.book.moved_early, 1);
    assert_eq!(w.housing.book.evicted, 0);
    let hh = s.household(&w);
    assert_eq!(w.place(w.households[hh.index()].home).building, west);
    assert!(after(&s, "move from").is_some_and(|d| d < 15));
    // The officer is paid each week.
    assert!(w.ledger.iter().any(|e| e.reason
        == "homelessness prevention: housing options officer"
        && e.amount == OFFICER_WEEK_P));
}

#[test]
fn mortgage_interest_after_thirteen_paydays_then_a_charter_year() {
    let mut w = village();
    let h = pick(&w, Pick::Owner);
    let mut s = Story::new("smi", &w, h);
    let mut first = None;
    s.days(&mut w, 8, 106, |w, s, _| {
        let h = s.household(w);
        if first.is_none() && w.claim_of(h).is_some_and(|c| c.smi_p > 0) {
            first = w.claim_of(h).cloned();
        }
    });
    let c = first.expect("interest support");
    assert_eq!(c.weeks, SMI_WAIT_WEEKS + 1);
    let x = w.holding_of(h).expect("holding").clone();
    let left = w.mortgage_left_p(&x);
    let now = w.claim_of(h).expect("claim");
    // 3.66% a year on up to £200,000.
    assert_eq!(now.smi_p, left.min(20_000_000) * 366 / 10_000 / 52);
    assert!(w.smi_owed(x.home) > 0);
    // Behind by three and a half months: a claim, then an outright order
    // no sooner than claim + 49 weeks and a year from the first miss.
    fall_behind(&mut w, h);
    s.days(&mut w, 107, 140, |_, _, _| {});
    let c = s.stage(Stage::Claim).expect("claim").clone();
    let o = s.stage(Stage::Order).expect("order").clone();
    let first_miss = s.logged("went to court").expect("claimed");
    assert_eq!(c.kind, CaseKind::Mortgage);
    assert_eq!(
        o.next,
        (c.claimed + real_days(OUTRIGHT_DAYS)).max(first_miss + real_days(CHARTER_DAYS))
    );
    // With the interest met they keep up: suspended, not repossessed.
    assert!(s.stage(Stage::Suspended).is_some());
    assert_eq!(w.housing.book.repossessed, 0);
    assert!(s.violations.is_empty(), "{:?}", s.violations);
}

#[test]
fn suspended_order_broken_brings_the_bailiffs() {
    let mut w = village();
    let h = pick(&w, Pick::Owner);
    let mut s = Story::new("suspended", &w, h);
    fall_behind(&mut w, h);
    let mut back = false;
    let mut back_day = 0;
    let mut again = false;
    s.days(&mut w, 8, 40, |w, s, d| {
        let stage = w.case_of(s.household(w)).map(|c| c.stage);
        if !back && stage == Some(Stage::Order) {
            back = true;
            back_day = d;
            s.out = false;
            for m in s.people.clone() {
                w.residents[m.index()].seeking_work = true;
            }
            w.submit(building("ec.workshop", EAST)).expect("workshop");
        }
        if back && !again && stage == Some(Stage::Suspended) && d % 7 == 0 {
            again = true;
            s.out = true;
        }
    });
    assert_eq!(w.housing.book.suspended, 1);
    // Suspended at the first payday paid in full.
    let suspended = after(&s, "suspended").expect("suspended");
    assert!(
        suspended > back_day && suspended <= back_day + 7,
        "{back_day} {suspended}"
    );
    let warrant = s.stage(Stage::Warrant).expect("warrant").clone();
    let broke = s
        .logged("missed a payment under a suspended order")
        .expect("missed");
    assert_eq!(warrant.next, broke + real_days(WARRANT_DAYS));
    assert_eq!(w.housing.book.repossessed, 1);
    assert!(w.holding_of(s.household(&w)).is_none());
    assert!(s.violations.is_empty(), "{:?}", s.violations);
}

#[test]
fn affordable_rent_applies_to_new_lets_only() {
    let mut w = village();
    w.submit(building("ec.terrace_pair", WEST)).expect("west");
    let west = w.buildings.last().map(|b| b.id).expect("west");
    w.submit(Command::BuyCouncilHomes { building: west })
        .expect("buy");
    let homes: Vec<PlaceId> = w
        .places
        .iter()
        .filter(|p| p.building == west)
        .map(|p| p.id)
        .collect();
    let social = w.council_rent_p(homes[0]);
    w.submit(Command::SetRentRule {
        village: VillageId(0),
        affordable: true,
    })
    .expect("rule");
    // Not let yet: still the social rent until someone moves in.
    assert_eq!(w.council_rent_p(homes[0]), social);
    let h = pick(&w, Pick::Family);
    let mut s = Story::new("let", &w, h);
    fall_behind(&mut w, h);
    w.submit(Command::SetPrevention {
        village: VillageId(0),
        on: true,
    })
    .expect("prevention");
    s.days(&mut w, 8, 16, |_, _, _| {});
    let home = w.households[s.household(&w).index()].home;
    let market = w.home_type(home).rent_pm() * 12 * AFFORDABLE_PCT / 100 / 52;
    assert_eq!(w.council_rent_p(home), market);
    assert!(market > social);
    // Back to social rent: the sitting tenant keeps theirs.
    w.submit(Command::SetRentRule {
        village: VillageId(0),
        affordable: false,
    })
    .expect("rule");
    assert_eq!(w.council_rent_p(home), market);
}

#[test]
fn switches_saves_and_creative() {
    // Needs tenure; rules need it on.
    let mut w = blank(false);
    assert!(w.submit(Command::SetHousingSupport { on: true }).is_err());
    let mut w = blank(true);
    assert!(w
        .submit(Command::SetPrevention {
            village: VillageId(0),
            on: true
        })
        .is_err());
    assert!(!w.save_string().contains("\nhousing"));
    // Saved with a case open: the reloaded twin runs the same.
    let mut a = village();
    let h = pick(&a, Pick::Family);
    fall_behind(&mut a, h);
    let mut s = Story::new("a", &a, h);
    s.days(&mut a, 8, 14, |_, _, _| {});
    assert!(a.case_of(h).is_some());
    let mut b = World::load_string(&a.save_string()).expect("load");
    let mut sb = Story::new("b", &b, h);
    sb.people = s.people.clone();
    s.days(&mut a, 15, 40, |_, _, _| {});
    sb.days(&mut b, 15, 40, |_, _, _| {});
    assert_eq!(a.state_hash(), b.state_hash());
    assert_eq!(a.save_string(), b.save_string());
    // Off again once nothing is running.
    let mut w = village();
    assert!(w.submit(Command::SetHousingSupport { on: false }).is_ok());
    assert!(w.housing_lines().is_empty());
}

#[test]
fn creative_keeps_the_old_state_support() {
    let run = |on: bool| {
        let mut w = blank(true);
        w.submit(Command::SetPublicWorks {
            mode: ec_sim::works::WorksMode::Creative,
            grant_p: 0,
        })
        .expect("creative");
        build(&mut w);
        if on {
            w.submit(Command::SetHousingSupport { on: true })
                .expect("on");
        }
        w.run_until(at(8, 6, 0));
        let h = pick(&w, Pick::Family);
        let mut s = Story::new("creative", &w, h);
        s.days(&mut w, 8, 30, |_, _, _| {});
        assert!(!w.housing_active());
        w.households.iter().map(|h| h.cash_p).collect::<Vec<_>>()
    };
    assert_eq!(run(false), run(true));
}

// ---------------------------------------------------------------- review
// Findings from the independent review of PR #51, each shown failing
// before the fix.

#[test]
fn prevention_leaves_alone_a_household_that_has_paid_up() {
    let mut w = village();
    w.submit(Command::SetPrevention {
        village: VillageId(0),
        on: true,
    })
    .expect("prevention");
    w.submit(building("ec.terrace_pair", WEST)).expect("west");
    let west = w.buildings.last().map(|b| b.id).expect("west");
    w.submit(Command::BuyCouncilHomes { building: west })
        .expect("buy");
    let h = pick(&w, Pick::Family);
    let home = w.households[h.index()].home;
    let mut s = Story::new("paid up", &w, h);
    fall_behind(&mut w, h);
    s.days(&mut w, 8, 12, |_, _, _| {});
    assert_eq!(w.case_of(h).map(|c| c.stage), Some(Stage::Notice));
    // Paid up in full the evening the notice came.
    w.tenure
        .holdings
        .iter_mut()
        .find(|x| x.household == h)
        .expect("let")
        .owed_p = 0;
    s.days(&mut w, 13, 16, |_, _, _| {});
    assert_eq!(w.housing.book.moved_early, 0);
    assert_eq!(w.households[s.household(&w).index()].home, home);
    assert_eq!(w.housing.book.dropped, 1);
    assert!(s.violations.is_empty(), "{:?}", s.violations);
}

#[test]
fn a_suspended_order_ends_when_the_arrears_are_cleared() {
    let mut w = village();
    let h = pick(&w, Pick::Owner);
    let mut s = Story::new("cleared", &w, h);
    fall_behind(&mut w, h);
    let mut back = false;
    let mut cleared = false;
    s.days(&mut w, 8, 30, |w, s, _| {
        let hh = s.household(w);
        let stage = w.case_of(hh).map(|c| c.stage);
        if !back && stage == Some(Stage::Order) {
            back = true;
            s.out = false;
            for m in s.people.clone() {
                w.residents[m.index()].seeking_work = true;
            }
            w.submit(building("ec.workshop", EAST)).expect("workshop");
        }
        if back && !cleared && stage == Some(Stage::Suspended) {
            cleared = true;
            w.tenure
                .holdings
                .iter_mut()
                .find(|x| x.household == hh)
                .expect("owned")
                .owed_p = 0;
        }
    });
    assert!(cleared);
    assert!(w.case_of(s.household(&w)).is_none());
    assert_eq!(w.housing.book.dropped, 1);
    assert_eq!(w.housing.book.repossessed, 0);
    assert!(s.violations.is_empty(), "{:?}", s.violations);
}

#[test]
fn temporary_accommodation_only_in_the_councils_own_area() {
    let mut w = village();
    w.submit(Command::FoundVillage {
        name: "Eastbury".into(),
        centre: ec_sim_core::PosMm::new(236_000, 156_000, 0),
        own_council: true,
    })
    .expect("found");
    w.submit(building("ec.terrace_pair", EAST))
        .expect("terrace");
    let east = w.buildings.last().map(|b| b.id).expect("east");
    assert_eq!(w.region.building_of[east.index()], VillageId(1));
    let h = pick(&w, Pick::Family);
    let mut s = Story::new("area", &w, h);
    fall_behind(&mut w, h);
    s.days(&mut w, 8, 35, |_, _, _| {});
    // The empty terrace is the other council's: placed in the towns.
    assert_eq!(w.housing.book.placed, 0);
    assert_eq!(w.housing.book.away, 1);
    assert!(s.violations.is_empty(), "{:?}", s.violations);
}

#[test]
fn mortgage_interest_at_pension_age_needs_the_owners_own_pension_credit() {
    let mut w = village();
    let h = pick(&w, Pick::Owner);
    // The owners reach pension age with two pensions (no Pension Credit);
    // a lone pensioner who gets Pension Credit lives with them.
    let units = w.benefit_units(h);
    for a in &units[0].adults {
        w.residents[a.index()].age = 70;
    }
    let lodger = w
        .households
        .iter()
        .find(|o| o.id != h && o.members.len() == 1)
        .map(|o| o.members[0])
        .expect("someone alone");
    let from = w.resident(lodger).household;
    w.households[from.index()].members.clear();
    w.households[h.index()].members.push(lodger);
    w.residents[lodger.index()].household = h;
    w.residents[lodger.index()].age = 70;
    w.residents[lodger.index()].kin.clear();
    w.keep_out_of_work(&[lodger]);
    w.run_until(at(13, 6, 0));
    let c = w.claim_of(h).expect("claim").clone();
    assert!(c.pc_p > 0, "{c:?}");
    assert_eq!(c.smi_p, 0, "{c:?}");
}

#[test]
fn relatives_take_someone_in_only_with_room() {
    let mut w = village();
    let h = pick(&w, Pick::Single);
    let lone = w.households[h.index()].members[0];
    let full = w
        .households
        .iter()
        .find(|o| {
            o.id != h
                && !o.members.is_empty()
                && o.members.len() >= w.dwelling_capacity(o.home) as usize
                && o.members.iter().any(|m| is_adult(w.resident(*m).age))
        })
        .map(|o| o.id)
        .expect("a full home");
    let other = w.households[full.index()]
        .members
        .iter()
        .copied()
        .find(|m| is_adult(w.resident(*m).age))
        .expect("adult");
    w.residents[lone.index()].kin.push(Kin {
        who: other,
        rel: Rel::Sibling,
    });
    let mut s = Story::new("no room", &w, h);
    fall_behind(&mut w, h);
    s.days(&mut w, 8, 31, |_, _, _| {});
    assert_eq!(w.housing.book.with_family, 0);
    assert_eq!(w.housing.book.left, 1);
    assert!(s.violations.is_empty(), "{:?}", s.violations);
}

#[test]
fn creative_charges_nothing_for_temporary_accommodation() {
    let mut w = village();
    w.submit(building("ec.terrace_pair", EAST))
        .expect("terrace");
    let h = pick(&w, Pick::Family);
    let mut s = Story::new("creative", &w, h);
    fall_behind(&mut w, h);
    s.days(&mut w, 8, 35, |_, _, _| {});
    assert!(w.placement_of(s.household(&w)).is_some());
    w.submit(Command::SetPublicWorks {
        mode: ec_sim::works::WorksMode::Creative,
        grant_p: 0,
    })
    .expect("creative");
    let switched = w.tick;
    s.days(&mut w, 36, 44, |_, _, _| {});
    assert!(!w
        .ledger
        .iter()
        .any(|e| e.tick > switched && e.reason == "temporary accommodation charge"));
}

#[test]
fn support_can_be_switched_off_with_interest_loans_still_owed() {
    let mut w = village();
    let h = pick(&w, Pick::Owner);
    let mut s = Story::new("loan", &w, h);
    s.days(&mut w, 8, 106, |_, _, _| {});
    let home = w.holding_of(h).expect("holding").home;
    let owed = w.smi_owed(home);
    assert!(owed > 0);
    assert!(w.case_of(h).is_none());
    let r = w.submit(Command::SetHousingSupport { on: false });
    assert!(r.is_ok(), "{r:?}");
    // The loan stays on the home until it is sold.
    assert_eq!(w.smi_owed(home), owed);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
    let saved = w.save_string();
    let back = World::load_string(&saved).expect("load");
    assert_eq!(back.state_hash(), w.state_hash());
    w.run_until(w.tick + 8 * TICKS_PER_DAY);
    assert_eq!(w.smi_owed(home), owed);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}
