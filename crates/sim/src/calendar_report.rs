//! Section 68's report (`ec_headless market`): a month of markets and
//! fêtes in Brookside (T-26 at G5).
//!
//! Brookside is used because its shops are stocked by a carrier from the
//! county road (the seed-52 region's shops have no carrier's yard yet, so
//! their shelves stay empty; the last check runs a market there too, with
//! traders only). The village is named, the weather turned on, and:
//! - day 3: four listings (a weekly Saturday market at the pub, a fête at
//!   the school on day 13 and another on day 20, both moving to the pub in
//!   the rain, and a small fête at the pub on day 27 for 30 at once), and
//!   the things the calendar refuses;
//! - day 13 (a dry Saturday, the sky held): the market and the fête;
//! - day 20: heavy rain from 05:00, the market called off at its gate
//!   check; rain from 10:00, the fête moved to the pub;
//! - day 27: the market closed early by the organisers at 10:00; the small
//!   fête in the afternoon.
//!
//! Invariants every hour, saved and reopened every day and in the middle
//! of a market (going on from the reopened copy), a twin never reopened,
//! and the story's commands given again to a freshly built Brookside.

use crate::acceptance::Check;
use crate::calendar::*;
use crate::model::*;
use crate::weather::Sky;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of, fmt_tick, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::Tick;
use ec_sim_economy::ledger::{Account, Ledger};

pub const END_DAY: u64 = 28;
const HOUR: Tick = TICKS_PER_HOUR;
const MIN: Tick = TICKS_PER_MINUTE;

#[derive(Clone, Debug, Default)]
pub struct MarketReport {
    pub checks: Vec<Check>,
    pub panels: Vec<(String, Vec<String>)>,
    /// Saves for the game's pictures (`EC_LOAD`): (file stem, save).
    pub saves: Vec<(String, String)>,
}

impl MarketReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(r: &mut MarketReport, name: &str, pass: bool, detail: String) {
    r.checks.push(Check {
        name: name.into(),
        pass,
        detail,
    });
}

/// "5 h 30 min".
fn hm(t: Tick) -> String {
    format!("{} h {:02} min", t / HOUR, (t % HOUR) / MIN)
}

fn short(r: &Result<String, String>) -> String {
    match r {
        Ok(m) => m.clone(),
        Err(e) => format!("refused: {e}"),
    }
}

struct Ctx {
    w: World,
    twin: World,
    said: Vec<(Tick, String, Result<String, String>)>,
    hours: u64,
    problems: Vec<String>,
    problem_count: u64,
    reopened: u64,
    reopen_bad: Vec<String>,
}

impl Ctx {
    fn go(&mut self, c: Command) -> Result<String, String> {
        self.twin.run_until(self.w.tick);
        let _ = self.twin.submit(c.clone());
        let label = crate::world::command_label(&c);
        let r = self.w.submit(c);
        self.said.push((self.w.tick, label, r.clone()));
        r
    }

    fn to(&mut self, t: Tick) {
        while self.w.tick < t {
            let next = (((self.w.tick / HOUR) + 1) * HOUR).min(t);
            self.w.run_until(next);
            self.hours += 1;
            let p = self.w.check_invariants();
            if !p.is_empty() {
                self.problem_count += p.len() as u64;
                if self.problems.len() < 6 {
                    self.problems
                        .push(format!("{}: {}", fmt_tick(self.w.tick), p.join("; ")));
                }
            }
            if next.is_multiple_of(TICKS_PER_DAY) {
                self.reopen();
            }
        }
    }

    /// Save, reopen and go on from the reopened copy; compare with the twin.
    fn reopen(&mut self) {
        let t = self.w.tick;
        self.twin.run_until(t);
        let h = self.w.state_hash();
        match World::load_string(&self.w.save_string()) {
            Ok(again) if again.state_hash() == h => self.w = again,
            Ok(_) => self
                .reopen_bad
                .push(format!("{}: reopened differently", fmt_tick(t))),
            Err(e) => self
                .reopen_bad
                .push(format!("{}: did not open: {e:?}", fmt_tick(t))),
        }
        if self.twin.state_hash() != self.w.state_hash() && self.reopen_bad.len() < 6 {
            self.reopen_bad
                .push(format!("{}: differs from the twin", fmt_tick(t)));
        }
        self.reopened += 1;
    }

    fn hold(&mut self, sky: Option<Sky>) {
        let _ = self.go(Command::HoldWeather { sky });
    }
}

fn place_of(w: &World, kind: PlaceKind) -> PlaceId {
    w.places
        .iter()
        .find(|p| p.kind == kind)
        .map(|p| p.id)
        .unwrap_or_else(|| panic!("Brookside has a {kind:?}"))
}

#[allow(clippy::too_many_arguments)]
fn listing(
    kind: Kind,
    name: &str,
    venue: PlaceId,
    wet_venue: Option<PlaceId>,
    day: u64,
    weekly: bool,
    starts: Tick,
    ends: Tick,
    admission_p: i64,
    capacity: u32,
) -> Command {
    Command::ScheduleEvent {
        kind,
        name: name.into(),
        venue,
        wet_venue,
        day,
        weekly,
        starts,
        ends,
        admission_p,
        capacity,
    }
}

/// Ledger entries on `day` for `reason`, in `ledger`: (count, total).
fn ledger_on(w: &World, day: u64, ledger: Ledger, reason: &str) -> (usize, i64) {
    let es: Vec<_> = w
        .ledger
        .iter()
        .filter(|e| day_of(e.tick) == day && e.ledger == ledger && e.reason == reason)
        .collect();
    (es.len(), es.iter().map(|e| e.amount).sum())
}

fn occ(w: &World, listing: u32, day: u64) -> Option<Occasion> {
    w.occasion(listing, day).cloned()
}

pub fn run() -> MarketReport {
    let mut r = MarketReport::default();
    let p = crate::brookside::village_with(false);
    let start = p.w.journal.len();
    let mut c = Ctx {
        twin: p.w.clone(),
        w: p.w,
        said: vec![],
        hours: 0,
        problems: vec![],
        problem_count: 0,
        reopened: 0,
        reopen_bad: vec![],
    };
    c.to(at(3, 9, 0));
    let _ = c.go(Command::RenameVillage {
        village: VillageId(0),
        name: "Brookside".into(),
    });
    let _ = c.go(Command::SetWeather { on: true });
    let pub_ = place_of(&c.w, PlaceKind::Pub);
    let school = place_of(&c.w, PlaceKind::School);
    let shop = place_of(&c.w, PlaceKind::Shop);

    // ---------------------------------------------------- day 3: listings
    let mut refused = vec![];
    for (what, cmd) in [
        (
            "a market at the school on a Wednesday",
            listing(
                Kind::Market,
                "",
                school,
                None,
                8,
                false,
                9 * HOUR,
                12 * HOUR,
                0,
                0,
            ),
        ),
        (
            "an entry charge at a market",
            listing(
                Kind::Market,
                "",
                pub_,
                None,
                6,
                false,
                9 * HOUR,
                12 * HOUR,
                200,
                0,
            ),
        ),
        (
            "a fête today",
            listing(
                Kind::Fete,
                "",
                pub_,
                None,
                3,
                false,
                14 * HOUR,
                16 * HOUR,
                300,
                0,
            ),
        ),
        (
            "a fête in a shop",
            listing(
                Kind::Fete,
                "",
                shop,
                None,
                6,
                false,
                14 * HOUR,
                16 * HOUR,
                300,
                0,
            ),
        ),
        (
            "more people than the pub's garden holds",
            listing(
                Kind::Fete,
                "",
                pub_,
                None,
                6,
                false,
                14 * HOUR,
                16 * HOUR,
                300,
                999,
            ),
        ),
    ] {
        refused.push((what, c.go(cmd)));
    }
    let market = c.go(listing(
        Kind::Market,
        "Brookside market",
        pub_,
        None,
        6,
        true,
        8 * HOUR,
        13 * HOUR,
        0,
        0,
    ));
    let fete13 = c.go(listing(
        Kind::Fete,
        "Brookside fête",
        school,
        Some(pub_),
        13,
        false,
        13 * HOUR + 30 * MIN,
        17 * HOUR,
        FETE_ADMISSION_P,
        0,
    ));
    let fete20 = c.go(listing(
        Kind::Fete,
        "Midsummer fête",
        school,
        Some(pub_),
        20,
        false,
        13 * HOUR + 30 * MIN,
        17 * HOUR,
        FETE_ADMISSION_P,
        0,
    ));
    let small = c.go(listing(
        Kind::Fete,
        "Garden fête",
        pub_,
        None,
        27,
        false,
        13 * HOUR + 30 * MIN,
        17 * HOUR,
        FETE_ADMISSION_P,
        30,
    ));
    let clash = c.go(listing(
        Kind::Market,
        "Second market",
        pub_,
        None,
        13,
        true,
        10 * HOUR,
        12 * HOUR,
        0,
        0,
    ));
    let ids: Vec<u32> = c.w.community.list.iter().map(|l| l.id).collect();
    let all_refused = refused.iter().all(|(_, x)| x.is_err()) && clash.is_err();
    check(
        &mut r,
        "Listings: a weekly market, three fêtes (two with the pub to go to in the rain, one for 30 at once); what cannot be held is refused, saying why",
        market.is_ok() && fete13.is_ok() && fete20.is_ok() && small.is_ok() && ids == vec![1, 2, 3, 4] && all_refused,
        format!(
            "{}; {}; {}; {}. Refused: {}; a second market at the pub on Saturday mornings: {}",
            short(&market),
            short(&fete13),
            short(&fete20),
            short(&small),
            refused
                .iter()
                .map(|(w, x)| format!("{w}: {}", short(x)))
                .collect::<Vec<_>>()
                .join("; "),
            short(&clash)
        ),
    );

    // ---------------------------------------------------- day 13
    c.to(at(12, 20, 0));
    c.hold(Some(Sky::Cloudy));
    c.to(at(13, 3, 0));
    let accrued = |w: &World, who: ResidentId| -> u64 {
        w.finance
            .accruals
            .iter()
            .filter(|a| a.resident == who)
            .map(|a| a.ticks)
            .sum()
    };
    let runners_before: Vec<(ResidentId, u64)> =
        c.w.jobs
            .iter()
            .filter_map(|j| j.holder)
            .map(|h| (h, accrued(&c.w, h)))
            .collect();
    c.to(at(13, 10, 0));
    // Mid-market: a save and reopen with stock out on the stalls.
    let mid = c.w.save_string();
    r.saves.push(("market_day13_1000".into(), mid.clone()));
    let mid_same = World::load_string(&mid)
        .map(|x| x.state_hash() == c.w.state_hash())
        .unwrap_or(false);
    let out_on_stalls = c.w.stall_units();
    let shops_unstaffed: Vec<String> =
        c.w.shops
            .iter()
            .filter(|s| !c.w.staffed_at(s.place, c.w.tick))
            .map(|s| s.name.clone())
            .collect();
    c.to(at(13, 15, 0));
    r.saves.push(("fete_day13_1500".into(), c.w.save_string()));
    c.to(at(13, 18, 0));
    let m13 = occ(&c.w, 1, 13).expect("day 13's market");
    let f13 = occ(&c.w, 2, 13).expect("day 13's fête");
    let shop_stalls: Vec<&Stall> = m13.stalls.iter().filter(|s| s.shop.is_some()).collect();
    let traders: Vec<&Stall> = m13.stalls.iter().filter(|s| s.shop.is_none()).collect();
    check(
        &mut r,
        "Day 13: the market arranged at 03:30, before anyone plans their day: stalls from the village shops and traders from the towns, households going",
        m13.state == State::Over
            && !shop_stalls.is_empty()
            && traders.len() == TRADERS
            && m13.book.households > 0
            && c.w.community.log.iter().any(|l| l.starts_with("Day 13 03:30") && l.contains("Brookside market")),
        format!(
            "{} shop stall(s), {} traders; {} people from {} households going, {} came",
            shop_stalls.len(),
            traders.len(),
            m13.book.planned,
            m13.book.households,
            m13.book.came
        ),
    );
    // Shop stalls: fetched, carried, sold, carried back, paid.
    let mut stall_lines = vec![];
    let mut stalls_ok = !shop_stalls.is_empty();
    for s in &shop_stalls {
        let n = s.n;
        let sh = s.shop.expect("a shop's");
        let by = s.by.expect("a runner");
        let out: Vec<_> =
            c.w.ledger
                .iter()
                .filter(|e| e.to == Account::Stall(n) && e.from == Account::Shelf(sh))
                .collect();
        let back: Vec<_> =
            c.w.ledger
                .iter()
                .filter(|e| e.from == Account::Stall(n) && e.to == Account::Shelf(sh))
                .collect();
        let sold: i64 =
            c.w.ledger
                .iter()
                .filter(|e| e.from == Account::Stall(n) && matches!(e.to, Account::Pantry(_)))
                .map(|e| e.amount)
                .sum();
        let took_at = out.first().map(|e| e.tick);
        let back_at = back.first().map(|e| e.tick);
        let (opens, closes) = (at(13, 8, 0), at(13, 13, 0));
        let before = runners_before
            .iter()
            .find(|x| x.0 == by)
            .map(|x| x.1)
            .unwrap_or(0);
        let paid = accrued(&c.w, by).saturating_sub(before);
        let returned: i64 = back.iter().map(|e| e.amount).sum();
        let ok = took_at.is_some_and(|t| t < opens - SETUP + 5 * MIN && t >= opens - 3 * HOUR)
            && back_at.is_some_and(|t| t > closes)
            && s.phase == StallPhase::Gone
            && s.units == 0
            && s.brought == sold + returned
            && sold == s.sold
            && paid >= 4 * HOUR;
        stalls_ok &= ok;
        stall_lines.push(format!(
            "{} ({}): took {} off the shelf at {}, sold {} for {}, carried {} back at {}; {} paid on shift today",
            c.w.shops[sh.index()].name,
            c.w.resident(by).name,
            s.brought,
            took_at.map(fmt_tick).unwrap_or_default(),
            sold,
            crate::economy::money(s.takings_p),
            returned,
            back_at.map(fmt_tick).unwrap_or_default(),
            hm(paid)
        ));
    }
    check(
        &mut r,
        "Each shop's stall run by its own worker: stock taken off the shelf at the shop before the set-up hour, carried to the pub, sold, the rest carried back after packing up; the hours paid as their shift; nobody behind a counter its only worker left",
        stalls_ok && out_on_stalls > 0 && !shops_unstaffed.is_empty(),
        format!(
            "{}. At 10:00 {} units were out on stalls; shops with nobody behind the counter then: {:?}",
            stall_lines.join("; "),
            out_on_stalls,
            shops_unstaffed
        ),
    );
    // Traders.
    let brought = ledger_on(&c.w, 13, Ledger::Stock, "brought from the towns");
    let taken = ledger_on(&c.w, 13, Ledger::Stock, "taken back to the towns");
    let t_sold: i64 = traders.iter().map(|s| s.sold).sum();
    check(
        &mut r,
        "Traders from the towns drove over the county boundary with their own goods, paid their pitch, sold, and took what was left home",
        traders.iter().all(|s| s.phase == StallPhase::Gone && s.units == 0 && s.fee_p == PITCH_FEE_P)
            && brought.1 == TRADERS as i64 * TRADER_UNITS
            && brought.1 == t_sold + taken.1,
        format!(
            "{} brought in {} units, sold {}, took {} back; pitch fees {} in all",
            traders
                .iter()
                .map(|s| s.trader.clone())
                .collect::<Vec<_>>()
                .join(", "),
            brought.1,
            t_sold,
            taken.1,
            crate::economy::money(m13.book.fees_p)
        ),
    );
    // Real visits: arrival at the venue verified on each person's day.
    let mut unverified = vec![];
    let mut came = 0;
    for o in [&m13, &f13] {
        for g in o.going.iter().filter(|g| g.state == GoState::Came) {
            came += 1;
            let rr = c.w.resident(g.who);
            let ok = rr.itinerary.iter().any(|s| {
                s.dest == o.venue
                    && s.done
                        .is_some_and(|d| d >= s.at && d >= g.arrive.saturating_sub(HOUR))
            });
            if !ok && unverified.len() < 5 {
                unverified.push(rr.name.clone());
            }
        }
    }
    check(
        &mut r,
        "Everyone counted as there really went: each one's arrival at the venue is on their own day, walking the way there",
        came > 0 && unverified.is_empty(),
        format!(
            "{came} people came to the market and the fête on day 13; arrivals not found on their day: {unverified:?}"
        ),
    );
    // Spending through the ledger.
    let ms = ledger_on(&c.w, 13, Ledger::Money, "market sale");
    let ss = ledger_on(&c.w, 13, Ledger::Stock, "market sale");
    let market_hh: Vec<HouseholdId> = {
        let mut v: Vec<HouseholdId> = m13
            .going
            .iter()
            .filter(|g| g.state == GoState::Came)
            .map(|g| g.household)
            .collect();
        v.sort();
        v.dedup();
        v
    };
    let shop_trips_first =
        c.w.ledger
            .iter()
            .filter(|e| {
                day_of(e.tick) == 13
                    && e.reason == "retail sale"
                    && e.ledger == Ledger::Money
                    && e.tick < at(13, 8, 0)
                    && matches!(e.from, Account::Household(h) if market_hh.contains(&h))
            })
            .count();
    check(
        &mut r,
        "Spending through the ledger: what households paid at the stalls is what the stalls sold; market households are not sent to the shop first",
        ms.1 == m13.book.sales_p + f13.book.sales_p
            && ss.1 == m13.book.sales_units + f13.book.sales_units
            && ms.1 > 0
            && shop_trips_first == 0,
        format!(
            "{} sales: {} units for {}; {} households bought at the market, none of them at a shop before it opened ({shop_trips_first}); {} found the stalls short and re-planned to try a shop",
            ms.0,
            ss.1,
            crate::economy::money(ms.1),
            market_hh.len(),
            m13.book.short
        ),
    );
    // The fête's gate.
    let adults_in = f13
        .going
        .iter()
        .filter(|g| {
            g.state == GoState::Came && ec_sim_folk::people::is_adult(c.w.resident(g.who).age)
        })
        .count() as i64;
    let kids_in = f13
        .going
        .iter()
        .filter(|g| {
            g.state == GoState::Came && !ec_sim_folk::people::is_adult(c.w.resident(g.who).age)
        })
        .count();
    let to_parish: i64 = c
        .w
        .ledger
        .iter()
        .filter(|e| day_of(e.tick) == 13 && e.to == Account::Parish && e.reason.starts_with("fête"))
        .map(|e| e.amount)
        .sum();
    check(
        &mut r,
        "The fête: £3 at the gate for each grown-up, children free, teas and the tombola; the takings go to the parish",
        f13.state == State::Over
            && adults_in > 0
            && f13.book.admissions_p == adults_in * FETE_ADMISSION_P
            && f13.book.spend_p > 0
            && to_parish == f13.book.admissions_p + f13.book.spend_p,
        format!(
            "{adults_in} grown-ups and {kids_in} children came; admissions {}, teas and tombola {}; {} into the parish's account",
            crate::economy::money(f13.book.admissions_p),
            crate::economy::money(f13.book.spend_p),
            crate::economy::money(to_parish)
        ),
    );
    c.hold(None);

    // ---------------------------------------------------- day 20: rain
    c.to(at(19, 20, 0));
    c.hold(Some(Sky::Cloudy));
    c.to(at(20, 5, 0));
    c.hold(Some(Sky::HeavyRain));
    c.to(at(20, 10, 0));
    c.hold(Some(Sky::Rain));
    c.to(at(20, 15, 0));
    r.saves
        .push(("fete_day20_rain_1500".into(), c.w.save_string()));
    c.to(at(20, 18, 0));
    c.hold(None);
    let m20 = occ(&c.w, 1, 20).expect("day 20's market");
    let f20 = occ(&c.w, 3, 20).expect("day 20's fête");
    let off_hh: Vec<HouseholdId> = {
        let mut v: Vec<HouseholdId> = m20.going.iter().map(|g| g.household).collect();
        v.sort();
        v.dedup();
        v
    };
    let fell_back: Vec<HouseholdId> = off_hh
        .iter()
        .copied()
        .filter(|h| {
            c.w.ledger.iter().any(|e| {
                day_of(e.tick) == 20
                    && e.tick >= at(20, 6, 0)
                    && e.reason == "retail sale"
                    && e.ledger == Ledger::Money
                    && e.from == Account::Household(*h)
            })
        })
        .collect();
    check(
        &mut r,
        "Day 20, heavy rain at the market's gate check: called off; every household going re-plans, and they shop at the village shops instead",
        m20.state == State::CalledOff
            && m20.note.contains("heavy rain")
            && !off_hh.is_empty()
            && m20.going.iter().all(|g| g.state == GoState::CalledOff)
            && !fell_back.is_empty(),
        format!(
            "{} ({} people from {} households were going); {} of those households shopped at a village shop that day after the call",
            m20.note,
            m20.going.len(),
            off_hh.len(),
            fell_back.len()
        ),
    );
    let at_pub = f20
        .going
        .iter()
        .filter(|g| g.state == GoState::Came)
        .filter(|g| {
            c.w.resident(g.who)
                .itinerary
                .iter()
                .any(|s| s.dest == pub_ && s.done.is_some())
        })
        .count();
    check(
        &mut r,
        "Rain at the fête's gate check: it moves to the pub; its households re-plan and go there, some staying in at the door for the rain",
        f20.venue == pub_ && f20.moved && f20.book.came > 0 && at_pub > 0,
        format!(
            "{}; {} going, {} came to the pub, {} stayed in for the rain",
            f20.note, f20.book.planned, f20.book.came, f20.book.stayed_in
        ),
    );

    // ---------------------------------------------------- day 27
    c.to(at(26, 20, 0));
    c.hold(Some(Sky::Cloudy));
    c.to(at(27, 10, 0));
    let cut = c.go(Command::CancelEvent {
        listing: 1,
        day: 27,
    });
    let closed_at = c.w.tick;
    let there_then = occ(&c.w, 1, 27).map(|o| c.w.people_at(&o)).unwrap_or(0);
    c.to(at(27, 11, 0));
    let m27 = occ(&c.w, 1, 27).expect("day 27's market");
    let there_after = c.w.people_at(&m27);
    let came_after = m27
        .going
        .iter()
        .filter(|g| g.state == GoState::Came && g.arrive > closed_at)
        .count();
    c.to(at(27, 18, 0));
    c.hold(None);
    let m27 = occ(&c.w, 1, 27).expect("day 27's market");
    let packed = m27.stalls.iter().all(|s| {
        matches!(
            s.phase,
            StallPhase::Gone | StallPhase::CalledOff | StallPhase::NoShow
        ) && s.units == 0
    });
    check(
        &mut r,
        "Day 27, the organisers close the market at 10:00: those there leave, nobody else comes, the stalls pack up and every unit goes back to its shelf or the towns",
        cut.is_ok()
            && m27.state == State::ClosedEarly
            && there_then > 0
            && there_after == 0
            && came_after == 0
            && packed,
        format!(
            "{}: {there_then} there at 10:00, {there_after} an hour later, {came_after} let in after; {} called off on their way; stalls: {}",
            short(&cut),
            m27.book.called_off,
            m27.stalls
                .iter()
                .map(|s| format!("{:?} {} left", s.phase, s.units))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    );
    let f27 = occ(&c.w, 4, 27).expect("day 27's fête");
    let peaks: Vec<(String, u32, u32)> =
        c.w.community
            .days
            .iter()
            .map(|o| {
                let l = c.w.listing(o.listing).expect("a listing");
                (
                    format!("{} day {}", l.name, o.day),
                    o.book.peak,
                    c.w.room_of(o),
                )
            })
            .collect();
    check(
        &mut r,
        "Room: never more at once than a venue holds; the small fête's last households are booked later or stay away",
        peaks.iter().all(|(_, p, cap)| p <= cap)
            && f27.book.crowded_out > 0
            && f27.book.peak <= 30
            && f27.book.came > 0,
        format!(
            "Garden fête (30 at once): {} going, {} kept away by the crowd, {} came, most at once {}, {} turned away at the gate. Every day: {:?}",
            f27.book.planned, f27.book.crowded_out, f27.book.came, f27.book.peak, f27.book.turned_away, peaks
        ),
    );

    c.to(at(END_DAY, 0, 0));
    // ---------------------------------------------------- conservation
    let audit = c.w.mixed_use_audit();
    check(
        &mut r,
        "Goods and money conserved every hour: the ledger replays to every shelf, stall, pantry and till; the shops' books balance",
        c.problems.is_empty() && audit.book_problems.is_empty() && c.w.stall_units() == 0,
        format!(
            "{} hours checked, {} problems: {:?}; book problems: {:?}; units still out on stalls at the end: {}",
            c.hours,
            c.problem_count,
            c.problems,
            audit.book_problems,
            c.w.stall_units()
        ),
    );
    let parts: Vec<&str> = crate::persist::chunks(&c.w).iter().map(|p| p.0).collect();
    check(
        &mut r,
        "Saved and reopened every day and in the middle of a market, going on from the reopened copy, the same as a twin never reopened; the save carries the calendar",
        c.reopen_bad.is_empty() && mid_same && parts.contains(&"community"),
        format!(
            "Reopened {} times: {:?}; the save at 10:00 on day 13 with {out_on_stalls} units out on stalls reopens the same: {mid_same}; parts include `community`: {}",
            c.reopened,
            c.reopen_bad,
            parts.contains(&"community")
        ),
    );
    // Brookside is built partly outside the journal (savings brought, posts
    // taken), so the replay starts from a freshly built Brookside and
    // re-enters only the commands given in this story, at their times.
    let replay = {
        let mut w = crate::brookside::village_with(false).w;
        for j in &c.w.journal[start..] {
            w.run_until(j.tick);
            let _ = w.submit(j.command.clone());
        }
        w.run_until(c.w.tick);
        w
    };
    let ours = c.w.journal.len() - start;
    check(
        &mut r,
        "The story's commands, given again to a freshly built Brookside, give the same world",
        replay.state_hash() == c.w.state_hash() && ours > 0,
        format!(
            "{ours} commands given again at their times; same state hash: {}",
            replay.state_hash() == c.w.state_hash()
        ),
    );

    // ---------------------------------------------------- seed 52
    let (region_ok, region_detail, region_lines) = region_market();
    check(
        &mut r,
        "In seed 52's region too: a Saturday market at Brackford's church draws households from the village and traders from the towns",
        region_ok,
        region_detail,
    );

    // ---------------------------------------------------- panels
    for (title, l, d) in [
        ("The market on day 13", 1, 13),
        ("The fête on day 13", 2, 13),
        ("The market on day 20", 1, 20),
        ("The fête on day 20", 3, 20),
        ("The market on day 27", 1, 27),
        ("The garden fête on day 27", 4, 27),
    ] {
        if let Some(o) = c.w.occasion(l, d) {
            r.panels.push((title.into(), c.w.occasion_lines(o)));
        }
    }
    r.panels.push((
        "The pub's panel at the end".into(),
        c.w.community_lines(pub_),
    ));
    r.panels.push((
        "The calendar in the village panel".into(),
        c.w.community_village_lines(),
    ));
    r.panels
        .push(("The calendar's log".into(), c.w.community.log.clone()));
    r.panels
        .push(("Seed 52: Brackford market, day 6".into(), region_lines));
    r.panels.push((
        "What the player did".into(),
        c.said
            .iter()
            .map(|(t, l, s)| format!("{} {l}: {}", fmt_tick(*t), short(s)))
            .collect(),
    ));
    r
}

/// A market in seed 52's region on day 6.
fn region_market() -> (bool, String, Vec<String>) {
    let g = crate::regiongen::generate(52).expect("seed 52 makes a region");
    let mut w = g.w;
    w.run_until(at(3, 9, 0));
    let church = place_of(&w, PlaceKind::Church);
    let said = w.submit(listing(
        Kind::Market,
        "Brackford market",
        church,
        None,
        6,
        true,
        8 * HOUR,
        13 * HOUR,
        0,
        0,
    ));
    let mut bad = vec![];
    let mut t = w.tick;
    while t < at(7, 0, 0) {
        t += HOUR;
        w.run_until(t);
        let v = w.check_invariants();
        if !v.is_empty() && bad.len() < 3 {
            bad.push(format!("{}: {}", fmt_tick(t), v.join("; ")));
        }
    }
    let Some(o) = w.occasion(1, 6).cloned() else {
        return (false, format!("{said:?}: no day 6"), vec![]);
    };
    let traded: i64 = o.stalls.iter().map(|s| s.sold).sum();
    let ok =
        said.is_ok() && o.book.came > 0 && traded > 0 && bad.is_empty() && w.stall_units() == 0;
    (
        ok,
        format!(
            "{}: {} came from {} households, {} units sold by {} stalls (the region's shops have no carrier's yard, so their shelves are empty and only traders come); problems {:?}",
            short(&said),
            o.book.came,
            o.book.households,
            traded,
            o.stalls.len(),
            bad
        ),
        w.occasion_lines(&o),
    )
}

pub fn markdown(r: &MarketReport, build: &str, wall: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 68: markets and fêtes on the community calendar (T-26 at G5)\n\nBuild {build}, {wall}. {pass}/{} checks pass.\n\n",
        r.checks.len()
    );
    for c in &r.checks {
        s.push_str(&format!(
            "- [{}] {}: {}\n",
            if c.pass { "x" } else { " " },
            c.name,
            c.detail
        ));
    }
    for (title, lines) in &r.panels {
        s.push_str(&format!("\n## {title}\n\n```\n{}\n```\n", lines.join("\n")));
    }
    s
}
