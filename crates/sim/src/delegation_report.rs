//! Section 49: delegates who run a council within limits (SYS-16).
//!
//! The shared school of Section 32 (Brookside's school, six places kept
//! for Netherby, Netherby's other children waiting) tests authority and
//! conflict, as SYS-16 asks: Netherby's council handed to a delegate under
//! the region's defaults, raised defaults, its own assignment, without the
//! power, outside its area, over its budget, with no need, and both
//! councils delegated. The Section 39 village tests council homes and the
//! prevention service with a family in temporary accommodation.

use crate::acceptance::Check;
use crate::delegation::*;
use crate::model::*;
use crate::shared::Outcome;
use crate::shared_report::{brookside_school, KEPT, NEW_FOR_NETHERBY, NEW_PLACES};
use crate::villages_report::{brookside_managed, build_netherby, found_netherby, SETTLE_DAYS};
use crate::works::WorksMode;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of, TICKS_PER_DAY};

pub const DELEGATION_NAME: &str = "g2-delegation";
pub const DELEGATION_VERSION: u32 = 1;

const NETHERBY: VillageId = VillageId(1);
const BROOKSIDE: VillageId = VillageId(0);

fn money(p: i64) -> String {
    crate::works::pounds(p)
}

#[derive(Clone, Debug, Default)]
pub struct DelegationReport {
    pub checks: Vec<Check>,
    /// The meetings' records, story by story.
    pub stories: Vec<(String, Vec<String>)>,
    pub preview: Vec<String>,
    pub panel: Vec<String>,
    /// The world behind the panel (a request waiting), for a screenshot.
    pub panel_save: String,
}

impl DelegationReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }

    fn push(&mut self, name: &str, pass: bool, detail: impl Into<String>) {
        self.checks.push(Check {
            name: name.into(),
            pass,
            detail: detail.into(),
        });
    }

    fn story(&mut self, title: &str, w: &World, from: usize) {
        let lines = w.delegation.log[from.min(w.delegation.log.len())..]
            .iter()
            .map(|(t, l)| {
                format!(
                    "Day {} {}: {l}",
                    day_of(*t),
                    ec_sim_core::time::fmt_clock(*t)
                )
            })
            .collect();
        self.stories.push((title.into(), lines));
    }
}

fn said(r: &Result<String, String>) -> String {
    match r {
        Ok(m) => m.clone(),
        Err(e) => format!("REFUSED {e}"),
    }
}

/// Brookside with its school shared: six places kept for Netherby, whose
/// other children wait in line.
pub fn school_world() -> World {
    let (mut w, day) = brookside_managed();
    found_netherby(&mut w);
    let s = brookside_school(&w);
    w.submit(Command::ShareSchool {
        school: s,
        partner: NETHERBY,
        seats: KEPT,
        charge_p: None,
    })
    .expect("share");
    assert!(build_netherby(&mut w).is_empty(), "Netherby builds");
    w.run_until(at(day + SETTLE_DAYS, 0, 0));
    w
}

/// Brookside's council (the player) proposes 30 places, 6 for Netherby.
pub fn propose(w: &mut World) -> Result<String, String> {
    let s = brookside_school(w);
    w.submit(Command::ProposeSchoolExpansion {
        school: s,
        seats: NEW_PLACES,
        partner: Some(NETHERBY),
        partner_seats: NEW_FOR_NETHERBY,
    })
}

/// Run to just after the next payday, when the delegates meet.
pub fn meet(w: &mut World) {
    let n = w.finance.paydays;
    let end = w.tick + 8 * TICKS_PER_DAY;
    while w.finance.paydays == n && w.tick < end {
        w.run_until(w.tick + TICKS_PER_DAY / 24);
    }
}

pub fn assignment(powers: u8, item_pounds: i64, year_pounds: i64) -> Assignment {
    Assignment {
        powers,
        item_limit_p: item_pounds * 100,
        year_limit_p: year_pounds * 100,
    }
}

fn delegate(w: &mut World, v: VillageId, a: Option<Assignment>) -> Result<String, String> {
    w.submit(Command::SetDelegate {
        village: v,
        on: true,
        assignment: a,
    })
}

fn waiting_n(w: &World) -> usize {
    w.waiting_list(brookside_school(w)).len()
}

/// What can change when an expansion is or is not decided.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Snapshot {
    ledger: usize,
    brookside_p: i64,
    netherby_p: i64,
    expansions: Vec<crate::shared::Expansion>,
    extra: Vec<(PlaceId, u32)>,
    waiting: usize,
}

fn snapshot(w: &World) -> Snapshot {
    Snapshot {
        ledger: w.ledger.len(),
        brookside_p: w.balance(Account::Parish),
        netherby_p: w.balance(w.council_of(NETHERBY)),
        expansions: w.shared.expansions.clone(),
        extra: w.shared.extra_seats.clone(),
        waiting: waiting_n(w),
    }
}

fn delegate_entries(w: &World, from: usize) -> usize {
    w.ledger[from..]
        .iter()
        .filter(|e| e.reason.contains("more places"))
        .count()
}

pub fn run() -> DelegationReport {
    let mut rep = DelegationReport::default();
    let base = school_world();
    let nb = base.council_of(NETHERBY);
    let s = brookside_school(&base);
    let school = base.place(s).name.clone();

    // 0. Nothing in older worlds; the commands' own refusals.
    {
        let saved = base.save_string();
        let mut w = base.clone();
        let bad_village = delegate(&mut w, VillageId(7), None);
        let bad_power = delegate(&mut w, NETHERBY, Some(assignment(16, 1, 1)));
        let bad_limit = delegate(&mut w, NETHERBY, Some(assignment(SCHOOL, -1, 1)));
        let no_request = w.submit(Command::DecideDelegateRequest {
            request: 0,
            approve: true,
        });
        let (mut off, _) = crate::fixture::build(1);
        let no_books = delegate(&mut off, VillageId(0), None);
        rep.push(
            "Delegation is off in older worlds and refuses what makes no sense",
            !saved.contains("delegation")
                && w.delegation == Delegation::default()
                && bad_village.is_err()
                && bad_power.is_err()
                && bad_limit.is_err()
                && no_request.is_err()
                && no_books.is_err(),
            format!(
                "no `delegation` chunk in the shared-school world's save; refused: {}; {}; {}; {}; {}",
                said(&bad_village),
                said(&bad_power),
                said(&bad_limit),
                said(&no_request),
                said(&no_books)
            ),
        );
    }

    // The player (Brookside's council) proposes 30 places, 6 for Netherby.
    let mut proposed = base.clone();
    let p = propose(&mut proposed);
    let share = proposed.shared.expansions[0].shares[1].1;
    let waiting0 = waiting_n(&proposed);

    // 1. The preview.
    let preview = proposed
        .delegate_preview(NETHERBY, true, None)
        .unwrap_or_default();
    rep.preview = preview.clone();
    rep.push(
        "The preview shows who would decide, the budget, the policies and the next meeting",
        p.is_ok()
            && preview.iter().any(|l| l.contains("now run by you"))
            && preview.iter().any(|l| l.starts_with("Budget:"))
            && preview.iter().any(|l| l.starts_with("Policies:"))
            && preview
                .iter()
                .any(|l| l.contains("would ask you to agree to 30 more places")),
        format!("{}. Then: {}", said(&p), preview.join(" / ")),
    );

    // 2. Under the region's defaults (£100,000 a decision) it asks you.
    let mut w = proposed.clone();
    let from = w.delegation.log.len();
    let on = delegate(&mut w, NETHERBY, None);
    let before = snapshot(&w);
    meet(&mut w);
    let asked = w.delegation.requests.first().cloned();
    let unchanged =
        w.shared.expansions == before.expansions && w.shared.extra_seats == before.extra;
    let ok_ask = on.is_ok()
        && asked.as_ref().is_some_and(|r| {
            r.state == ReqState::Waiting
                && r.act == Act::Agree { expansion: 0 }
                && r.cost_p == share
        })
        && unchanged;
    let approve = w.submit(Command::DecideDelegateRequest {
        request: 0,
        approve: true,
    });
    let built = w.shared.expansions[0].outcome == Outcome::Built;
    let twice = w.submit(Command::DecideDelegateRequest {
        request: 0,
        approve: true,
    });
    rep.push(
        "Over its limit for one decision, the delegate asks you; you approve and the places open",
        ok_ask && approve.is_ok() && built && twice.is_err(),
        format!(
            "{}. Netherby's share is {}, over the defaults' {} a decision: {}; nothing was decided or paid while it waited. {}",
            said(&on),
            money(share),
            money(ITEM_LIMIT_P),
            asked.map_or("no request".into(), |r| format!("request 0: {} ({})", r.what, r.why)),
            said(&approve)
        ),
    );
    rep.story("Netherby's delegate under the region's defaults", &w, from);

    // 3. You decline the request: the council says no (T-08).
    let mut w = proposed.clone();
    delegate(&mut w, NETHERBY, None).expect("delegate");
    meet(&mut w);
    let mark = w.ledger.len();
    let list: Vec<ResidentId> = w.waiting_list(s).iter().map(|(r, _)| *r).collect();
    let no = w.submit(Command::DecideDelegateRequest {
        request: 0,
        approve: false,
    });
    let t0 = w.tick;
    w.run_until(t0 + 8 * TICKS_PER_DAY);
    let list2: Vec<ResidentId> = w.waiting_list(s).iter().map(|(r, _)| *r).collect();
    let charged = w.ledger[mark..]
        .iter()
        .filter(|e| e.from == nb && e.reason.starts_with(&format!("{KEPT} places kept at")))
        .count();
    let asked_again = w.delegation.requests.len();
    rep.push(
        "You decline the request: Netherby's council says no; places, the waiting list and the agreement stay as they were",
        no.is_ok()
            && w.shared.expansions[0].outcome == Outcome::Declined
            && w.school_capacity(s) == 120
            && list2 == list
            && charged >= 1
            && delegate_entries(&w, mark) == 0
            && asked_again == 1,
        format!(
            "{}. Eight days on: {} places, the same {} children waiting, Netherby still paying for its {KEPT} kept places ({charged} payday(s)); its delegate did not ask again",
            said(&no),
            w.school_capacity(s),
            list2.len()
        ),
    );

    // 4. Raised regional defaults: it agrees on its own; its own
    //    assignment overrides them.
    let mut w = proposed.clone();
    let from = w.delegation.log.len();
    let raised = w.submit(Command::SetDelegateDefaults {
        assignment: assignment(ALL_POWERS, 250_000, 1_000_000),
    });
    delegate(&mut w, NETHERBY, None).expect("delegate");
    let preview_raised = w.delegate_preview(NETHERBY, true, None).unwrap_or_default();
    let mark = w.ledger.len();
    let nb_before = w.balance(nb);
    meet(&mut w);
    let did = w.shared.expansions[0].outcome == Outcome::Built;
    let paid = w.ledger[mark..]
        .iter()
        .filter(|e| e.from == nb && e.reason.contains("more places"))
        .map(|e| e.amount)
        .sum::<i64>();
    let spent = w.delegate_spent(nb);
    let predicted = preview_raised
        .iter()
        .any(|l| l.starts_with("At its next meeting it would agree to 30 more places"));
    let mut o = proposed.clone();
    o.submit(Command::SetDelegateDefaults {
        assignment: assignment(ALL_POWERS, 250_000, 1_000_000),
    })
    .expect("defaults");
    delegate(
        &mut o,
        NETHERBY,
        Some(assignment(ALL_POWERS, 50_000, 1_000_000)),
    )
    .expect("own");
    meet(&mut o);
    let own_asks = o
        .delegation
        .requests
        .first()
        .is_some_and(|r| r.state == ReqState::Waiting)
        && o.shared.expansions[0].outcome == Outcome::Waiting;
    rep.push(
        "Raised regional defaults: the delegate agrees on its own, as the preview said; its own assignment overrides the defaults",
        raised.is_ok() && did && predicted && spent == share && paid > 0 && own_asks,
        format!(
            "{}. At the meeting: {} Netherby paid {} (its share; balance {} to {}), {} spent this villager year. With its own limit of £50,000 a decision it asked instead",
            said(&raised),
            w.delegation
                .log
                .iter()
                .find(|(_, l)| l.contains("decided"))
                .map_or("no decision.".into(), |(_, l)| format!("{l}.")),
            money(paid),
            money(nb_before),
            money(w.balance(nb)),
            money(spent)
        ),
    );
    rep.story("Netherby's delegate under raised defaults", &w, from);

    // 5. No need: it declines on its own (T-08).
    {
        let (mut w, day) = brookside_managed();
        found_netherby(&mut w);
        w.submit(Command::ShareSchool {
            school: s,
            partner: NETHERBY,
            seats: 40,
            charge_p: None,
        })
        .expect("share");
        assert!(build_netherby(&mut w).is_empty());
        w.run_until(at(day + SETTLE_DAYS, 0, 0));
        propose(&mut w).expect("propose");
        delegate(&mut w, NETHERBY, None).expect("delegate");
        let mark = w.ledger.len();
        let from = w.delegation.log.len();
        meet(&mut w);
        let decline = w
            .delegation
            .log
            .iter()
            .find(|(_, l)| l.contains("declines"))
            .map(|(_, l)| l.clone());
        rep.push(
            "With no need, the delegate declines: nothing is built or paid",
            w.shared.expansions[0].outcome == Outcome::Declined
                && w.school_capacity(s) == 120
                && delegate_entries(&w, mark) == 0
                && decline.is_some(),
            decline.unwrap_or_else(|| "no answer".into()),
        );
        rep.story("Netherby's delegate with places to spare", &w, from);
    }

    // 6. Without the power: it does nothing, says why, and the ledger and
    //    the proposal are untouched.
    let mut w = proposed.clone();
    let mut twin = proposed.clone();
    let from = w.delegation.log.len();
    delegate(
        &mut w,
        NETHERBY,
        Some(assignment(HOMES | PREVENTION, 1_000_000, 1_000_000)),
    )
    .expect("delegate");
    meet(&mut w);
    meet(&mut twin);
    let refusal = w
        .delegation
        .log
        .iter()
        .find(|(_, l)| l.contains("not one of its powers"))
        .map(|(_, l)| l.clone());
    rep.push(
        "A delegate without the power does nothing and says why; the proposal and the ledger are as if it never met",
        snapshot(&w) == snapshot(&twin)
            && w.shared.expansions[0].outcome == Outcome::Waiting
            && refusal.is_some()
            && w.delegation.book.refused == 1,
        format!(
            "{}. The same world run without a delegate has the same ledger ({} entries), balances, proposal and places",
            refusal.unwrap_or_else(|| "no refusal".into()),
            w.ledger.len()
        ),
    );
    rep.story("Netherby's delegate without the school power", &w, from);

    // 7. Outside its area: only Brookside's council can propose places at
    //    Brookside's school.
    let mut w = base.clone();
    let mut twin = base.clone();
    let from = w.delegation.log.len();
    delegate(
        &mut w,
        NETHERBY,
        Some(assignment(ALL_POWERS, 1_000_000, 1_000_000)),
    )
    .expect("delegate");
    meet(&mut w);
    meet(&mut twin);
    let barred = w
        .delegation
        .log
        .iter()
        .find(|(_, l)| l.contains("only that council can propose"))
        .map(|(_, l)| l.clone());
    meet(&mut w);
    rep.push(
        "Outside its council's area: refused with the reason, once, and nothing changes",
        barred.is_some()
            && w.shared.expansions.is_empty()
            && w.delegation.book.refused == 1
            && snapshot(&twin).ledger <= w.ledger.len(),
        barred.unwrap_or_else(|| "no refusal".into()),
    );
    rep.story("Netherby's delegate and Brookside's school", &w, from);

    // 8. Over its budget for the villager year.
    let mut w = proposed.clone();
    delegate(
        &mut w,
        NETHERBY,
        Some(assignment(ALL_POWERS, 250_000, 100_000)),
    )
    .expect("delegate");
    let before = snapshot(&w);
    meet(&mut w);
    let over = w
        .delegation
        .log
        .iter()
        .find(|(_, l)| l.contains("left of its"))
        .map(|(_, l)| l.clone());
    rep.push(
        "Over its budget for the villager year: not done, and nothing paid",
        over.is_some()
            && w.shared.expansions == before.expansions
            && w.delegation.requests.is_empty(),
        over.unwrap_or_else(|| "no refusal".into()),
    );

    // 9. Both councils delegated: Brookside's proposes, Netherby's agrees.
    let mut w = base.clone();
    let from = w.delegation.log.len();
    w.submit(Command::SetDelegateDefaults {
        assignment: assignment(ALL_POWERS, 250_000, 1_000_000),
    })
    .expect("defaults");
    delegate(
        &mut w,
        BROOKSIDE,
        Some(assignment(ALL_POWERS, 1_000_000, 2_000_000)),
    )
    .expect("Brookside");
    delegate(&mut w, NETHERBY, None).expect("Netherby");
    let list0: Vec<ResidentId> = w.waiting_list(s).iter().map(|(r, _)| *r).collect();
    meet(&mut w);
    let x = w.shared.expansions.first().cloned();
    let t0 = w.tick;
    w.run_until(t0 + 7 * TICKS_PER_DAY);
    let placed = list0
        .iter()
        .filter(|r| w.resident(**r).school == Some(s))
        .count();
    rep.push(
        "Both councils delegated: Brookside's delegate proposes places for the waiting children and Netherby's agrees at the same meeting",
        x.as_ref().is_some_and(|x| {
            x.outcome == Outcome::Built && x.partner_seats as usize == list0.len() && x.seats == 30
        }) && placed == list0.len()
            && w.delegate_spent(Account::Parish) > 0
            && w.delegate_spent(nb) > 0,
        format!(
            "{} children waiting; {}; a week on {placed} of them have places. Brookside's delegate spent {}, Netherby's {}",
            list0.len(),
            x.map_or("nothing proposed".into(), |x| format!(
                "{} places at {school} ({} for Netherby), {:?}",
                x.seats, x.partner_seats, x.outcome
            )),
            money(w.delegate_spent(Account::Parish)),
            money(w.delegate_spent(nb))
        ),
    );
    rep.story("Both councils run by delegates", &w, from);

    // 10. Creative: the delegates do not meet.
    let mut w = proposed.clone();
    delegate(
        &mut w,
        NETHERBY,
        Some(assignment(ALL_POWERS, 1_000_000, 1_000_000)),
    )
    .expect("delegate");
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Creative,
        grant_p: 0,
    })
    .expect("creative");
    meet(&mut w);
    rep.push(
        "Creative: the delegates do not meet; the subsidy covers it",
        w.delegation.book.meetings == 0 && w.delegation.log.is_empty(),
        format!(
            "{} meetings, {} decisions",
            w.delegation.book.meetings, w.delegation.book.acted
        ),
    );

    // 11. Saves with a request waiting; taking the council back.
    let mut w = proposed.clone();
    delegate(&mut w, NETHERBY, None).expect("delegate");
    meet(&mut w);
    let saved = w.save_string();
    let mut back = World::load_string(&saved).expect("load");
    let same_now = back.state_hash() == w.state_hash();
    let mut twin = w.clone();
    let t0 = w.tick;
    w.run_until(t0 + 9 * TICKS_PER_DAY);
    back.run_until(t0 + 9 * TICKS_PER_DAY);
    let same_later = back.state_hash() == w.state_hash();
    let off = twin.submit(Command::SetDelegate {
        village: NETHERBY,
        on: false,
        assignment: None,
    });
    rep.push(
        "Saves: a request waiting reloads exactly and runs on the same; taking the council back lapses it",
        saved.contains("delegation")
            && same_now
            && same_later
            && off.is_ok()
            && twin.delegation.requests[0].state == ReqState::Lapsed
            && twin.check_invariants().is_empty(),
        format!(
            "hashes {:016x} / {:016x} nine days on; {}",
            w.state_hash(),
            back.state_hash(),
            said(&off)
        ),
    );
    rep.panel = w.delegation_lines();
    rep.panel_save = w.save_string();

    // 12 and 13. Council homes and the prevention service.
    homes_story(&mut rep);
    prevention_story(&mut rep);

    let _ = waiting0;
    rep
}

fn homes_story(rep: &mut DelegationReport) {
    use crate::housing_report::{fall_behind, pick, village, Pick, Story, EAST, WEST};
    use crate::tenure_report::building;
    let mut w = village();
    w.submit(building("ec.terrace_pair", EAST)).expect("east");
    let h = pick(&w, Pick::Family);
    let mut s = Story::new("homes", &w, h);
    fall_behind(&mut w, h);
    s.days(&mut w, 8, 30, |_, _, _| {});
    let placed = w.placement_of(s.household(&w)).is_some();
    w.submit(building("ec.terrace_pair", WEST)).expect("west");
    let from = w.delegation.log.len();
    delegate(&mut w, VillageId(0), None).expect("delegate");
    let preview = w
        .delegate_preview(VillageId(0), true, None)
        .unwrap_or_default();
    // To the payday on day 33, when the delegates meet (still out of work).
    s.days(&mut w, 31, 33, |_, _, _| {});
    let req = w.delegation.requests.first().cloned();
    let approve = w.submit(Command::DecideDelegateRequest {
        request: 0,
        approve: true,
    });
    let d = day_of(w.tick);
    s.days(&mut w, d + 1, d + 2, |_, _, _| {});
    let hh = s.household(&w);
    let home = w.households[hh.index()].home;
    rep.push(
        "Council homes: a family in temporary accommodation; the delegate asks to buy the cheapest empty home that fits, you approve, they move in",
        placed
            && preview.iter().any(|l| l.contains("would ask you to buy"))
            && req.as_ref().is_some_and(|r| {
                matches!(r.act, Act::BuyHomes { building } if building == w.place(home).building)
            })
            && approve.is_ok()
            && w.is_council_home(home)
            && w.placement_of(hh).is_none()
            && s.violations.is_empty(),
        format!(
            "{}; {}; now at {}",
            req.map_or("no request".into(), |r| format!("request 0: {} ({})", r.what, r.why)),
            said(&approve),
            w.place(home).name
        ),
    );
    rep.story(
        "The parish council's delegate and a family in temporary accommodation",
        &w,
        from,
    );
}

fn prevention_story(rep: &mut DelegationReport) {
    use crate::housing_report::{fall_behind, pick, village, Pick, Story};
    let mut w = village();
    let from = w.delegation.log.len();
    delegate(&mut w, VillageId(0), None).expect("delegate");
    let h = pick(&w, Pick::Family);
    let mut s = Story::new("prevention", &w, h);
    fall_behind(&mut w, h);
    s.days(&mut w, 8, 13, |_, _, _| {});
    let started = w.housing_policy(Account::Parish).prevention;
    // You close it: the delegate leaves it to you for a villager year.
    let close = w.submit(Command::SetPrevention {
        village: VillageId(0),
        on: false,
    });
    let h2 = pick(&w, Pick::Single);
    fall_behind(&mut w, h2);
    let mut s2 = Story::new("held", &w, h2);
    s2.days(&mut w, 14, 21, |_, _, _| {});
    let held = !w.housing_policy(Account::Parish).prevention;
    let said_why = w
        .delegation
        .log
        .iter()
        .any(|(_, l)| l.contains("you made that decision"));
    rep.push(
        "Prevention: the delegate starts the service when a family faces losing its home; after you close it, it leaves it to you for a villager year",
        started && close.is_ok() && held && said_why,
        format!(
            "{}; then {}; a week later the service is still {}",
            w.delegation
                .log
                .iter()
                .find(|(_, l)| l.contains("prevention service"))
                .map_or("nothing".into(), |(_, l)| l.clone()),
            said(&close),
            if held { "closed" } else { "open" }
        ),
    );
    rep.story(
        "The parish council's delegate and the prevention service",
        &w,
        from,
    );
}

pub fn markdown(rep: &DelegationReport, build: &str, wall: &str) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "# Section 49: delegates who run a council within limits you set ({DELEGATION_NAME} v{DELEGATION_VERSION})\n\nBuild: {build}. Wall time: {wall}.\n\n"
    ));
    s.push_str("SYS-16 \"Modes and automation\": a council can be handed to a delegate with powers (school places, council homes, the prevention service), a limit for one decision and a budget for a villager year. Decisions over the limit come to you as requests; decisions outside its powers, its area, its budget or its council's money are not taken, and it says why. Run it: `cargo run --release -p ec_headless -- delegation`.\n\n");
    s.push_str(&format!(
        "## Checks: {} of {}\n\n",
        rep.checks.iter().filter(|c| c.pass).count(),
        rep.checks.len()
    ));
    for c in &rep.checks {
        s.push_str(&format!(
            "- **{}** {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    s.push_str("\n## The preview before handing Netherby's council to a delegate\n\n");
    for l in &rep.preview {
        s.push_str(&format!("- {l}\n"));
    }
    for (title, lines) in &rep.stories {
        s.push_str(&format!("\n## {title}\n\n"));
        if lines.is_empty() {
            s.push_str("- (nothing recorded)\n");
        }
        for l in lines {
            s.push_str(&format!("- {l}\n"));
        }
    }
    s.push_str("\n## Village panel (a request waiting)\n\n");
    for l in &rep.panel {
        s.push_str(&format!("- {l}\n"));
    }
    s
}
