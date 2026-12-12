//! Section 39: who owns the homes (GP-044 part 1).

use ec_sim::model::*;
use ec_sim::tenure::*;
use ec_sim::tenure_report::*;
use ec_sim::world::{Command, World};
use ec_sim_core::ids::PlaceId;
use ec_sim_core::time::{at, TICKS_PER_DAY};

fn means(income_p: i64, cash_p: i64, equity_p: i64) -> Means {
    Means {
        income_p,
        work_p: income_p,
        cash_p,
        equity_p,
    }
}

#[test]
fn a_mortgage_is_an_annuity_that_ends_with_its_term() {
    let loan = 25_000_000;
    let a = annual_payment_p(loan);
    let r = MORTGAGE_RATE_BP as f64 / 10_000.0;
    let fa = loan as f64 * r / (1.0 - (1.0 + r).powi(-(MORTGAGE_YEARS as i32)));
    assert!((a as f64 - fa).abs() <= 1.0, "{a} vs {fa}");
    let mut last = loan;
    for k in 1..=MORTGAGE_YEARS {
        let b = balance_p(loan, k);
        assert!(b < last, "year {k}: {b} not below {last}");
        // What a year's payments cleared is the payment less the interest.
        let cleared = last - b;
        let interest = last as f64 * r;
        assert!(
            (cleared as f64 - (a as f64 - interest)).abs() <= 3.0,
            "year {k}"
        );
        last = b;
    }
    assert_eq!(balance_p(loan, MORTGAGE_YEARS), 0);
    assert_eq!(balance_p(0, 3), 0);
    assert_eq!(annual_payment_p(0), 0);
}

#[test]
fn stamp_duty_has_first_time_buyers_relief_to_500k() {
    assert_eq!(sdlt_p(TERRACED_P, true), 0);
    assert_eq!(sdlt_p(30_000_000, true), 0);
    assert_eq!(sdlt_p(50_000_000, true), 1_000_000);
    // Over £500,000 the relief is lost altogether.
    assert_eq!(sdlt_p(50_000_100, true), sdlt_p(50_000_100, false));
    assert_eq!(sdlt_p(12_500_000, false), 0);
    assert_eq!(sdlt_p(25_000_000, false), 250_000);
    assert_eq!(sdlt_p(DETACHED_P, false), 1_363_355);
}

#[test]
fn buyers_borrow_at_most_four_and_a_half_times_income_with_a_tenth_down() {
    // A first-time buyer of a flat with exactly a tenth down (and the
    // £2,000 kept back): the loan is the rest.
    let cash = FLAT_P / 10 + KEEP_P;
    let loan = FLAT_P - FLAT_P / 10;
    // Income at which that loan is exactly 4.5 times a year's.
    let income = (loan * 10 + 52 * MAX_LTI_TENTHS - 1) / (52 * MAX_LTI_TENTHS);
    match market_offer(FLAT_P, RENT_FLAT_PM, &means(income, cash, 0)) {
        Some(Offer::Buy {
            loan: l, sdlt: 0, ..
        }) => assert_eq!(l, loan),
        o => panic!("{o:?}"),
    }
    // A pound a week less and they may not borrow it: they rent instead.
    assert!(matches!(
        market_offer(FLAT_P, RENT_FLAT_PM, &means(income - 100, cash, 0)),
        Some(Offer::Rent { .. })
    ));
    // A pound short of a tenth down: no mortgage either.
    assert!(matches!(
        market_offer(FLAT_P, RENT_FLAT_PM, &means(income * 2, cash - 100, 0)),
        Some(Offer::Rent { .. })
    ));
    // No work, no mortgage, however much they earn otherwise.
    let pension = Means {
        income_p: income * 2,
        work_p: 0,
        cash_p: cash,
        equity_p: 0,
    };
    assert!(!matches!(
        market_offer(FLAT_P, RENT_FLAT_PM, &pension),
        Some(Offer::Buy { .. })
    ));
}

#[test]
fn tenants_earn_thirty_times_the_rent_and_council_homes_are_for_need() {
    let rent_line = (RENT_INCOME_MULTIPLE * RENT_TERRACED_PM + 51) / 52;
    assert!(matches!(
        market_offer(TERRACED_P, RENT_TERRACED_PM, &means(rent_line, 0, 0)),
        Some(Offer::Rent { rent }) if rent == RENT_TERRACED_PM * 12 / 52
    ));
    let short = means(rent_line - 1, 0, 0);
    let market = market_offer(TERRACED_P, RENT_TERRACED_PM, &short);
    assert!(market.is_none());
    assert!(in_need(market, &short));
    // Priced out but with £16,000 or more put by: not in housing need.
    let saver = means(rent_line - 1, COUNCIL_ASSETS_P, 0);
    assert!(!in_need(
        market_offer(TERRACED_P, RENT_TERRACED_PM, &saver),
        &saver
    ));
    // Retired, having sold up: a terrace house outright, the change kept.
    let sold_up = Means {
        income_p: ec_sim::economy::PENSION_P,
        work_p: 0,
        cash_p: 0,
        equity_p: ENGLAND_AVERAGE_P,
    };
    match market_offer(TERRACED_P, RENT_TERRACED_PM, &sold_up) {
        Some(Offer::Buy {
            loan: 0,
            cash: 0,
            equity,
            ..
        }) => assert_eq!(equity, ENGLAND_AVERAGE_P),
        o => panic!("{o:?}"),
    }
}

#[test]
fn newcomers_buy_or_rent_within_the_rules_and_pay_the_bank_and_landlords() {
    let (w, _) = village(false);
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
    let lived: Vec<&Household> = w
        .households
        .iter()
        .filter(|h| !h.members.is_empty() && w.is_dwelling(h.home))
        .collect();
    assert!(lived.len() >= 15, "{}", lived.len());
    assert!(lived.iter().all(|h| w.holding_of(h.id).is_some()));
    let b = &w.tenure.book;
    assert!(b.bought > 0 && b.let_privately > 0, "{b:?}");
    for t in &w.tenure.taken {
        let ty = w.home_type(t.home);
        match t.how {
            1 => {
                assert_eq!(t.price_p, ty.price_p());
                if t.loan_p > 0 {
                    assert!(t.work_p > 0);
                    assert!(t.loan_p * 10 <= t.income_p * 52 * MAX_LTI_TENTHS, "{t:?}");
                    assert!((t.price_p - t.loan_p) * 100 >= t.price_p * MIN_DEPOSIT_PCT);
                }
            }
            2 => assert!(
                t.income_p * 52 >= RENT_INCOME_MULTIPLE * ty.rent_pm(),
                "{t:?}"
            ),
            _ => panic!("no council homes here: {t:?}"),
        }
    }
    // Payday: housing money leaves the village; the parish gets no rent.
    let sum = |why: &str| -> i64 {
        w.ledger
            .iter()
            .filter(|e| e.ledger == Ledger::Money && e.reason == why)
            .map(|e| {
                assert!(matches!(e.from, Account::Household(_)));
                assert_eq!(e.to, Account::External);
                e.amount
            })
            .sum()
    };
    assert_eq!(sum("mortgage"), b.mortgage_p);
    assert_eq!(sum("rent to the landlord"), b.private_rent_p);
    assert!(b.mortgage_p > 0 && b.private_rent_p > 0);
    assert!(!w
        .ledger
        .iter()
        .any(|e| e.reason == "rent" && e.ledger == Ledger::Money));
    assert!(w.finance.parish.week.rent_p == 0 && w.finance.parish.last_week.rent_p == 0);
}

#[test]
fn the_towns_pay_each_villager_their_tenth_of_the_spread() {
    let (w, _) = village(false);
    let mut held = 0;
    for j in &w.transport.posts {
        let job = &w.jobs[j.index()];
        let Some(r) = job.holder else { continue };
        held += 1;
        let i = w
            .tenure
            .pay
            .binary_search_by_key(&r, |p| p.0)
            .expect("a tenth");
        let (title, ..) = TOWNS_TRADES[w.tenure.pay[i].1 as usize];
        assert_eq!(job.title, title);
        assert_eq!(
            ec_sim::content::wage_rate_p(&job.title),
            TOWNS_TRADES[w.tenure.pay[i].1 as usize].4
        );
    }
    assert!(held >= 10, "{held}");
    // Trades are dearer up the spread, and none pays under the living wage.
    assert!(TOWNS_TRADES.windows(2).all(|p| p[0].4 <= p[1].4));
    assert!(TOWNS_TRADES.iter().all(|t| t.4 >= 1_271));
}

#[test]
fn council_homes_bought_with_a_grant_go_to_households_in_need() {
    let (w, bought) = village(true);
    assert!(bought.expect("bought").is_ok());
    let f = flats(&w);
    let homes: Vec<PlaceId> = w
        .places
        .iter()
        .filter(|p| p.building == f && w.is_dwelling(p.id))
        .map(|p| p.id)
        .collect();
    assert!(homes.iter().all(|h| w.is_council_home(*h)));
    let grant: i64 = w
        .grants
        .awards
        .iter()
        .filter(|a| a.scheme == ec_sim::grants::Scheme::SocialRent)
        .map(|a| a.p)
        .sum();
    assert_eq!(grant, homes.len() as i64 * SOCIAL_RENT_GRANT_P);
    let lets: Vec<&Taken> = w.tenure.taken.iter().filter(|t| t.how == 0).collect();
    assert!(!lets.is_empty());
    for t in lets {
        assert!(homes.contains(&t.home));
        let m = Means {
            income_p: t.income_p,
            work_p: t.work_p,
            cash_p: t.cash_p,
            equity_p: t.equity_p,
        };
        assert!(in_need(market_offer(FLAT_P, RENT_FLAT_PM, &m), &m), "{t:?}");
    }
    // Council tenants pay their rent to the parish.
    assert!(w
        .ledger
        .iter()
        .any(|e| e.reason == "rent" && e.to == Account::Parish && e.amount > 0));
}

#[test]
fn an_owners_home_is_sold_for_the_estate_when_they_are_gone() {
    let (mut w, _) = village(false);
    w.run_until(at(RUN_DAYS + 2, 2, 0));
    let x = w
        .tenure
        .holdings
        .iter()
        .find(|x| {
            x.kind == Hold::Owned
                && x.loan_p > 0
                && w.households[x.household.index()]
                    .members
                    .iter()
                    .all(|m| is_adult(w.resident(*m).age))
        })
        .cloned()
        .expect("an owner");
    let price = w.home_type(x.home).price_p();
    let left = w.mortgage_left_p(&x);
    let mark = w.ledger.len();
    for m in w.households[x.household.index()].members.clone() {
        assert!(w.pass_away(m, "test"));
    }
    let sale: Vec<_> = w.ledger[mark..]
        .iter()
        .filter(|e| e.reason.starts_with("sale of "))
        .collect();
    assert_eq!(sale.len(), 1);
    assert_eq!(sale[0].amount, price - left - x.owed_p);
    assert_eq!(sale[0].to, Account::Household(x.household));
    assert!(w.holding_at(x.home).is_none());
    assert_eq!(w.tenure.book.sold, 1);
    assert!(w.check_invariants().is_empty());
}

#[test]
fn a_village_switched_on_keeps_its_council_tenants_and_rents() {
    let mut off = blank(false);
    build(&mut off);
    off.run_until(at(4, 6, 0));
    let mut on = off.clone();
    on.submit(Command::SetTenure { on: true }).expect("on");
    let homes = on.places.iter().filter(|p| on.is_dwelling(p.id)).count();
    assert_eq!(on.tenure.council.len(), homes);
    off.run_until(at(6, 6, 0));
    on.run_until(at(6, 6, 0));
    let rent = |w: &World| -> Vec<(Account, i64)> {
        w.ledger
            .iter()
            .filter(|e| e.reason == "rent" && e.tick > at(4, 6, 0))
            .map(|e| (e.from, e.amount))
            .collect()
    };
    assert!(!rent(&off).is_empty());
    assert_eq!(rent(&off), rent(&on));
    for h in on.households.iter().filter(|h| !h.members.is_empty()) {
        assert!(on.tenure_line(h.id).unwrap().starts_with("Council tenant"));
    }
    // Once homes are owned, tenure cannot be switched off.
    let (mut v, _) = village(false);
    assert!(v.submit(Command::SetTenure { on: false }).is_err());
}

#[test]
fn a_home_nobody_can_afford_waits_without_holding_up_the_rest() {
    let w = footpath_village();
    let cottages: Vec<PlaceId> = w
        .places
        .iter()
        .filter(|p| w.is_dwelling(p.id) && w.home_type(p.id) == HomeType::Detached)
        .map(|p| p.id)
        .collect();
    assert_eq!(cottages.len(), 3);
    for c in &cottages {
        assert!(!w
            .households
            .iter()
            .any(|h| h.home == *c && !h.members.is_empty()));
    }
    // The terrace houses, listed after the cottages, were bought outright
    // by retired households who sold up.
    let bought: Vec<&Taken> = w.tenure.taken.iter().filter(|t| t.how == 1).collect();
    assert_eq!(bought.len(), 2, "{:?}", w.tenure.taken);
    assert!(bought
        .iter()
        .all(|t| t.loan_p == 0 && t.equity_p == ENGLAND_AVERAGE_P));
    // The first was taken at the first look, though the cottages listed
    // before it found nobody.
    let built = at(1, 8, 0);
    assert!(
        bought[0].at <= built + ec_sim::settlement::SETTLE_INTERVAL,
        "{} after {built}",
        bought[0].at
    );
    // A priced-out home is offered again only after the usual gap.
    let book = w.tenure.book.priced_out;
    let gaps = 3 * TICKS_PER_DAY / ec_sim::regional::REGIONAL_VOID;
    assert!(book as u64 <= cottages.len() as u64 * (gaps + 1), "{book}");
    assert!(w
        .settlement
        .last_block
        .as_deref()
        .unwrap_or("")
        .contains("Priced out"));
}

#[test]
fn tenure_saves_in_its_own_chunk_and_old_worlds_have_none() {
    let (w, _) = village(false);
    let save = w.save_string();
    assert!(chunk_names(&save).iter().any(|c| c == "tenure"));
    let back = World::load_string(&save).expect("load");
    assert_eq!(back.tenure, w.tenure);
    assert_eq!(back.state_hash(), w.state_hash());
    let old = blank(false);
    assert!(!chunk_names(&old.save_string())
        .iter()
        .any(|c| c == "tenure"));
    // Without the regional economy there is nothing to own homes with.
    let mut bare = World::blank(TENURE_SEED);
    assert!(bare.submit(Command::SetTenure { on: true }).is_err());
}

/// Codex finding (PR #42): a household arriving with equity from a home
/// sold elsewhere has that money whether it buys or rents here.
#[test]
fn newcomers_have_their_sold_homes_money_whether_they_buy_or_rent() {
    let (w, _) = village(false);
    let mut renters = 0;
    for t in w.tenure.taken.iter().filter(|t| t.equity_p > 0) {
        let paid: i64 = w
            .ledger
            .iter()
            .filter(|e| {
                e.ledger == Ledger::Money
                    && e.reason == "proceeds of their home sold elsewhere"
                    && e.to == Account::Household(t.household)
            })
            .map(|e| {
                assert_eq!(e.from, Account::External);
                e.amount
            })
            .sum();
        assert_eq!(paid, t.equity_p, "{t:?}");
        renters += usize::from(t.how == 2);
    }
    assert!(renters > 0, "no renter brought equity");
    assert_eq!(
        w.tenure.book.equity_in_p,
        w.tenure.taken.iter().map(|t| t.equity_p).sum::<i64>()
    );
}

/// Codex finding (PR #42): a villager whose household owns its home and
/// moves out whole sells it to move, so the sale counts toward the next
/// home (as a home mover, not a first-time buyer), and is paid once.
#[test]
fn villagers_who_sell_up_to_move_count_the_sale() {
    let (mut w, _) = village(false);
    w.run_until(at(RUN_DAYS + 2, 2, 0));
    w.submit(Command::SetSettlement {
        enabled: false,
        max_households: 0,
    })
    .expect("settlement");
    let x = w
        .tenure
        .holdings
        .iter()
        .find(|x| {
            x.kind == Hold::Owned
                && w.households[x.household.index()]
                    .members
                    .iter()
                    .all(|m| is_adult(w.resident(*m).age))
        })
        .cloned()
        .expect("an owner");
    let h = x.household;
    let members = w.households[h.index()].members.clone();
    let me = members[0];
    for m in &members[1..] {
        assert!(w.pass_away(*m, "test"));
    }
    assert_eq!(w.households[h.index()].members, vec![me]);
    // Empty homes on the market: a new block of flats.
    w.submit(building("ec.flats_block", (194, 60, 1)))
        .expect("flats");
    let sale = w.home_type(x.home).price_p() - w.mortgage_left_p(&x) - x.owed_p;
    assert!(sale > COUNCIL_ASSETS_P);
    let mark = w.ledger.len();
    assert!(w.want_own_home(me), "{}", w.resident(me).last_note);
    let nh = w.resident(me).household;
    assert_ne!(nh, h);
    let t = w.tenure.taken.last().expect("taken").clone();
    assert_eq!(t.household, nh);
    assert_eq!(t.equity_p, sale, "{t:?}");
    assert_eq!(t.how, 1, "{t:?}");
    assert_eq!(t.sdlt_p, sdlt_p(t.price_p, false));
    let new = &w.ledger[mark..];
    assert_eq!(
        new.iter()
            .filter(|e| e.reason.starts_with("sale of "))
            .count(),
        1
    );
    assert!(!new
        .iter()
        .any(|e| e.reason == "proceeds of their home sold elsewhere"));
    assert!(w.holding_at(x.home).is_none());
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}
