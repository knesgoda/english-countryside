//! Section 32: a school shared between two villages' councils (SYS-11
//! shared services; T-08 part 1).
//!
//! Brookside in Management. Netherby is founded with its own council and,
//! before anyone lives there, Brookside's council agrees to keep six of
//! its school's places for Netherby's children. Netherby is built and
//! families move in: six children get the kept places, the rest wait in
//! line. Brookside's council proposes 30 more places, six of them for
//! Netherby, the price shared by places. The same village then goes two
//! ways: Netherby's council declines, or agrees.

use crate::acceptance::Check;
use crate::model::*;
use crate::shared::{default_charge_p, place_price_p, Outcome};
use crate::villages_report::{brookside_managed, build_netherby, found_netherby, SETTLE_DAYS};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of, TICKS_PER_DAY};

pub const SHARED_NAME: &str = "g2-shared-school";
pub const SHARED_VERSION: u32 = 1;

/// Places kept for Netherby, the expansion, and Netherby's part of it.
pub const KEPT: u32 = 6;
pub const NEW_PLACES: u32 = 30;
pub const NEW_FOR_NETHERBY: u32 = 6;
/// Days each answer is followed for.
pub const AFTER_DAYS: u64 = 8;

const NETHERBY: VillageId = VillageId(1);

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

fn money(p: i64) -> String {
    crate::works::pounds(p)
}

#[derive(Clone, Debug, Default)]
pub struct Side {
    pub answer: String,
    pub places: u32,
    pub kept: u32,
    pub netherby_pupils: u32,
    pub waiting: usize,
    pub teachers: usize,
    pub teachers_filled: usize,
    pub charge_week_p: i64,
    pub netherby_cash_p: i64,
    pub brookside_cash_p: i64,
    pub netherby_paid_p: i64,
    pub brookside_paid_p: i64,
}

#[derive(Clone, Debug, Default)]
pub struct SharedReport {
    pub checks: Vec<Check>,
    pub sides: Vec<Side>,
    pub list: Vec<String>,
    pub messages: Vec<String>,
    pub final_hash: u64,
    /// The village with the expansion waiting for Netherby's answer.
    pub save: String,
}

/// The first school in Brookside.
pub fn brookside_school(w: &World) -> PlaceId {
    w.places
        .iter()
        .find(|p| p.kind == PlaceKind::School && w.village_of_place(p.id) == crate::region::FIRST)
        .expect("Brookside has a school")
        .id
}

fn netherby_children(w: &World) -> Vec<ResidentId> {
    w.residents
        .iter()
        .filter(|r| r.state != ResState::Gone && school_age(r.age))
        .filter(|r| w.village_of_household(r.household) == NETHERBY)
        .map(|r| r.id)
        .collect()
}

fn at_school(w: &World, s: PlaceId, kids: &[ResidentId]) -> Vec<ResidentId> {
    kids.iter()
        .copied()
        .filter(|r| w.resident(*r).school == Some(s))
        .collect()
}

/// Money moved between two accounts since ledger entry `mark` whose reason
/// starts with `why`.
fn moved(w: &World, mark: usize, from: Account, to: Account, why: &str) -> (i64, usize) {
    w.ledger[mark..]
        .iter()
        .filter(|e| e.from == from && e.to == to && e.reason.starts_with(why))
        .fold((0, 0), |(p, n), e| (p + e.amount, n + 1))
}

fn names(w: &World, rs: &[ResidentId]) -> String {
    rs.iter()
        .map(|r| w.resident(*r).name.clone())
        .collect::<Vec<_>>()
        .join(", ")
}

fn side(w: &World, s: PlaceId, answer: &str, mark: usize) -> Side {
    let nb = w.council_of(NETHERBY);
    let i = w
        .shared
        .agreements
        .iter()
        .position(|a| a.school == s && a.partner == nb)
        .expect("agreement");
    let a = &w.shared.agreements[i];
    let teachers: Vec<_> = w
        .jobs
        .iter()
        .filter(|j| j.place == s && j.title == "Teacher")
        .collect();
    let paid = |c: Account| {
        w.ledger[mark..]
            .iter()
            .filter(|e| {
                e.from == c && e.to == Account::External && e.reason.contains("more places")
            })
            .map(|e| e.amount)
            .sum()
    };
    Side {
        answer: answer.into(),
        places: w.school_capacity(s),
        kept: a.seats,
        netherby_pupils: w.side_pupils(s, Some(i)),
        waiting: w.waiting_list(s).len(),
        teachers: teachers.len(),
        teachers_filled: teachers.iter().filter(|j| j.holder.is_some()).count(),
        charge_week_p: a.charge_p * a.seats as i64,
        netherby_cash_p: w.balance(nb),
        brookside_cash_p: w.balance(Account::Parish),
        netherby_paid_p: paid(nb),
        brookside_paid_p: paid(Account::Parish),
    }
}

pub fn run() -> SharedReport {
    let mut rep = SharedReport::default();
    let (mut w, day) = brookside_managed();
    rep.messages.extend(found_netherby(&mut w));
    let s = brookside_school(&w);
    let school = w.place(s).name.clone();
    let nb = w.council_of(NETHERBY);

    // 1. The agreement, and what it refuses.
    let own = w.submit(Command::ShareSchool {
        school: s,
        partner: crate::region::FIRST,
        seats: KEPT,
        charge_p: None,
    });
    let too_many = w.submit(Command::ShareSchool {
        school: s,
        partner: NETHERBY,
        seats: 121,
        charge_p: None,
    });
    let signed = w.submit(Command::ShareSchool {
        school: s,
        partner: NETHERBY,
        seats: KEPT,
        charge_p: None,
    });
    let signed_at = w.tick;
    let mark = w.ledger.len();
    rep.messages
        .push(signed.clone().unwrap_or_else(|e| format!("REFUSED {e}")));
    let charge = default_charge_p();
    rep.checks.push(check(
        "Two councils agree to share Brookside's school",
        signed.is_ok() && own.is_err() && too_many.is_err() && charge == 881,
        format!(
            "{}. A place costs {} to build (£22,270 in June 2025, in 2026 money); over a 50-year structure that is {} a place a week. Refused: an agreement with Brookside's own council ({}); keeping 121 places ({})",
            signed.clone().unwrap_or_else(|e| e),
            money(place_price_p()),
            money(charge),
            own.err().unwrap_or_default(),
            too_many.err().unwrap_or_default()
        ),
    ));

    // 2. Netherby is built and its families move in.
    assert!(build_netherby(&mut w).is_empty(), "Netherby builds");
    w.run_until(at(day + SETTLE_DAYS, 0, 0));
    let kids = netherby_children(&w);
    let placed = at_school(&w, s, &kids);
    let list = w.waiting_list(s);
    let in_order = list.windows(2).all(|p| p[0].1 <= p[1].1);
    let unplaced: Vec<_> = kids
        .iter()
        .filter(|r| w.resident(**r).school.is_none())
        .copied()
        .collect();
    let all_listed = unplaced.iter().all(|r| list.iter().any(|(x, _)| x == r));
    let brookside_kids: Vec<_> = w
        .residents
        .iter()
        .filter(|r| r.state != ResState::Gone && school_age(r.age))
        .filter(|r| w.village_of_household(r.household) != NETHERBY)
        .map(|r| r.id)
        .collect();
    let b_placed = at_school(&w, s, &brookside_kids).len();
    // Their day was planned without school: they stay at home.
    let at_home = unplaced
        .iter()
        .all(|r| w.resident(*r).plan.iter().all(|a| a.dest != s));
    let noted = unplaced.iter().all(|r| {
        w.resident(*r)
            .exceptions
            .iter()
            .any(|e| e.1 == format!("waiting for a school place at {school}"))
    });
    rep.list = list
        .iter()
        .enumerate()
        .map(|(i, (r, t))| {
            format!(
                "{}. {} (waiting since day {}, {})",
                i + 1,
                w.resident(*r).name,
                day_of(*t),
                ec_sim_core::time::fmt_clock(*t)
            )
        })
        .collect();
    rep.checks.push(check(
        "Netherby's children fill its kept places and the rest wait in line",
        placed.len() == KEPT as usize
            && !list.is_empty()
            && in_order
            && all_listed
            && noted
            && at_home
            && b_placed == brookside_kids.len(),
        format!(
            "{} school-age children in Netherby's {} households: {} have the {KEPT} places kept for them ({}); {} wait in the order they asked, each told why (\"waiting for a school place at {school}\"). Brookside's {} children all have places ({} of the school's {} for Brookside's council). The waiting children's days are planned without school: they stay at home",
            kids.len(),
            w.households
                .iter()
                .filter(|h| !h.members.is_empty() && w.village_of_place(h.home) == NETHERBY)
                .count(),
            placed.len(),
            names(&w, &placed),
            list.len(),
            brookside_kids.len(),
            w.side_seats(s, None),
            w.school_capacity(s)
        ),
    ));

    // 3. Netherby pays for its places each week.
    let (paid, weeks) = moved(
        &w,
        mark,
        nb,
        Account::Parish,
        &format!("{KEPT} places kept at"),
    );
    rep.checks.push(check(
        "Netherby's council pays Brookside's for its kept places every week",
        weeks >= 2 && paid == weeks as i64 * KEPT as i64 * charge,
        format!(
            "{weeks} paydays since the agreement (day {}): {} paid, {} a week ({KEPT} places at {}); in Netherby's ledger as money out and Brookside's as money in",
            day_of(signed_at),
            money(paid),
            money(KEPT as i64 * charge),
            money(charge)
        ),
    ));

    // 4. Brookside's council proposes 30 more places.
    let before_list: Vec<ResidentId> = list.iter().map(|(r, _)| *r).collect();
    let bare = w.submit(Command::ProposeSchoolExpansion {
        school: s,
        seats: NEW_PLACES,
        partner: Some(NETHERBY),
        partner_seats: NEW_PLACES + 1,
    });
    let proposed = w.submit(Command::ProposeSchoolExpansion {
        school: s,
        seats: NEW_PLACES,
        partner: Some(NETHERBY),
        partner_seats: NEW_FOR_NETHERBY,
    });
    let twice = w.submit(Command::ProposeSchoolExpansion {
        school: s,
        seats: 10,
        partner: None,
        partner_seats: 0,
    });
    rep.messages
        .push(proposed.clone().unwrap_or_else(|e| format!("REFUSED {e}")));
    let x = w.shared.expansions[0].clone();
    let price = place_price_p() * NEW_PLACES as i64;
    let theirs = price * NEW_FOR_NETHERBY as i64 / NEW_PLACES as i64;
    rep.checks.push(check(
        "The proposal shows who must agree and what each council pays",
        proposed.is_ok()
            && bare.is_err()
            && twice.is_err()
            && x.outcome == Outcome::Waiting
            && x.shares == vec![(Account::Parish, price - theirs), (nb, theirs)]
            && x.votes == vec![(Account::Parish, (true, w.tick))],
        format!(
            "{}. Brookside's council proposed it and so agrees; Netherby's must agree too, as it pays for its {NEW_FOR_NETHERBY} of the {NEW_PLACES} places ({} of {}). A second proposal while this one waits is refused ({}), and so is giving Netherby more places than are being built ({})",
            proposed.clone().unwrap_or_else(|e| e),
            money(theirs),
            money(price),
            twice.err().unwrap_or_default(),
            bare.err().unwrap_or_default()
        ),
    ));

    // 5 and 6. The same village, two answers.
    rep.save = w.save_string();
    let mark2 = w.ledger.len();
    let t0 = w.tick;
    let mut no = w.clone();
    let mut yes = w;
    let declined = no.submit(Command::DecideSchoolExpansion {
        expansion: 0,
        approve: false,
    });
    let again = no.submit(Command::DecideSchoolExpansion {
        expansion: 0,
        approve: true,
    });
    rep.messages
        .push(declined.clone().unwrap_or_else(|e| format!("REFUSED {e}")));
    let agreed = yes.submit(Command::DecideSchoolExpansion {
        expansion: 0,
        approve: true,
    });
    rep.messages
        .push(agreed.clone().unwrap_or_else(|e| format!("REFUSED {e}")));
    // Saved halfway through the agreed side, loaded, run on.
    let half = t0 + AFTER_DAYS / 2 * TICKS_PER_DAY;
    no.run_until(t0 + AFTER_DAYS * TICKS_PER_DAY);
    yes.run_until(half);
    let saved = yes.save_string();
    yes.run_until(t0 + AFTER_DAYS * TICKS_PER_DAY);
    let mut again_w = World::load_string(&saved).expect("load");
    again_w.run_until(t0 + AFTER_DAYS * TICKS_PER_DAY);
    let same = again_w.state_hash() == yes.state_hash();

    let sn = side(&no, s, "Netherby declines", mark2);
    let sy = side(&yes, s, "Netherby agrees", mark2);
    let list_no: Vec<ResidentId> = no.waiting_list(s).iter().map(|(r, _)| *r).collect();
    let (paid_no, weeks_no) = moved(
        &no,
        mark2,
        nb,
        Account::Parish,
        &format!("{KEPT} places kept at"),
    );
    rep.checks.push(check(
        "Netherby declines: nothing built or paid, the list and the agreement go on",
        declined.is_ok()
            && again.is_err()
            && sn.places == 120
            && sn.kept == KEPT
            && sn.netherby_paid_p == 0
            && sn.brookside_paid_p == 0
            && list_no == before_list.iter().copied().filter(|r| no.waiting_list(s).iter().any(|(x, _)| x == r)).collect::<Vec<_>>()
            && list_no.len() == before_list.len()
            && weeks_no >= 1
            && paid_no == weeks_no as i64 * KEPT as i64 * charge,
        format!(
            "{}. {AFTER_DAYS} days on: {} places, {} kept for Netherby, the same {} children waiting in the same order; Netherby went on paying {} a week ({} over {weeks_no} payday(s)); neither council paid for the expansion. Answering again is refused ({})",
            declined.clone().unwrap_or_else(|e| e),
            sn.places,
            sn.kept,
            list_no.len(),
            money(sn.charge_week_p),
            money(paid_no),
            again.err().unwrap_or_default()
        ),
    ));

    let got: Vec<ResidentId> = before_list
        .iter()
        .copied()
        .filter(|r| yes.resident(*r).school == Some(s))
        .collect();
    let first_n: Vec<ResidentId> = before_list
        .iter()
        .copied()
        .take(NEW_FOR_NETHERBY as usize)
        .collect();
    let list_yes: Vec<ResidentId> = yes.waiting_list(s).iter().map(|(r, _)| *r).collect();
    let rest: Vec<ResidentId> = before_list
        .iter()
        .copied()
        .skip(NEW_FOR_NETHERBY as usize)
        .collect();
    let (paid_yes, weeks_yes) = moved(
        &yes,
        mark2,
        nb,
        Account::Parish,
        &format!("{} places kept at", KEPT + NEW_FOR_NETHERBY),
    );
    rep.checks.push(check(
        "Netherby agrees: both pay their share, the next in line get places",
        agreed.is_ok()
            && sy.places == 120 + NEW_PLACES
            && sy.kept == KEPT + NEW_FOR_NETHERBY
            && sy.netherby_paid_p == theirs
            && sy.brookside_paid_p == price - theirs
            && got == first_n
            && list_yes == rest
            && sy.teachers == 3
            && weeks_yes >= 1
            && paid_yes == weeks_yes as i64 * (KEPT + NEW_FOR_NETHERBY) as i64 * charge,
        format!(
            "{}. Brookside's council paid {} and Netherby's {}; {} places, {} kept for Netherby. The first {NEW_FOR_NETHERBY} on the list got places at their next morning's planning ({}); the other {} still wait, in the same order. A third teacher's post ({} of 3 filled). Netherby now pays {} a week ({} over {weeks_yes} payday(s))",
            agreed.clone().unwrap_or_else(|e| e),
            money(sy.brookside_paid_p),
            money(sy.netherby_paid_p),
            sy.places,
            sy.kept,
            names(&yes, &got),
            list_yes.len(),
            sy.teachers_filled,
            money(sy.charge_week_p),
            money(paid_yes)
        ),
    ));

    // 7. Ledgers.
    let ok = |w: &World| w.check_invariants().is_empty();
    let books = |w: &World| {
        w.council_accounts().into_iter().all(|a| {
            let l: i64 = w
                .ledger
                .iter()
                .filter(|e| e.ledger == Ledger::Money)
                .map(|e| {
                    if e.to == a {
                        e.amount
                    } else if e.from == a {
                        -e.amount
                    } else {
                        0
                    }
                })
                .sum();
            l == w.balance(a)
        })
    };
    rep.checks.push(check(
        "Both councils' books reconcile on both sides",
        ok(&no) && ok(&yes) && books(&no) && books(&yes),
        format!(
            "Declined: Brookside's council {}, Netherby's {}; agreed: Brookside's {}, Netherby's {}; each equal to its ledger, every check passing",
            money(sn.brookside_cash_p),
            money(sn.netherby_cash_p),
            money(sy.brookside_cash_p),
            money(sy.netherby_cash_p)
        ),
    ));

    // 8. Save and load.
    rep.checks.push(check(
        "Saved halfway with an agreement, a list and an expansion, the village goes on the same",
        same,
        format!(
            "Saved on day {}, loaded, both ran on to the same state hash ({:016x})",
            day_of(half),
            yes.state_hash()
        ),
    ));

    // 9. Without an agreement nothing changes.
    let (plain, _) = brookside_managed();
    rep.checks.push(check(
        "With no agreement, nothing changes",
        !plain.save_string().contains("\nshared") && !crate::shared::wanted(&plain),
        "A village with no agreement or expansion saves no shared chunk; its children take the nearest school with room as before (every earlier report is unchanged against main)",
    ));

    rep.sides = vec![sn, sy];
    rep.final_hash = yes.state_hash();
    rep
}

pub fn markdown(rep: &SharedReport, build: &str, wall: &str) -> String {
    let mut md = String::new();
    md.push_str(&format!(
        "# Section 32: a shared school ({SHARED_NAME} v{SHARED_VERSION})\n\n"
    ));
    md.push_str(&format!("Build: {build}. Wall time: {wall}.\n\n"));
    md.push_str("T-08 (G2): \"When one town declines a school expansion, seats, waiting list, approvals and charges follow the existing agreement and reconcile across both ledgers.\" SYS-11: shared services \"record participating authorities, agreed costs and seat or dispatch allocation rules\". Brookside in Management; Netherby founded with its own council; Brookside's school keeps six places for Netherby; then 30 more places are proposed, six for Netherby, and Netherby declines or agrees. Run it: `cargo run --release -p ec_headless -- shared`.\n\n");
    let passed = rep.checks.iter().filter(|c| c.pass).count();
    md.push_str(&format!("## Checks: {passed} of {}\n\n", rep.checks.len()));
    for c in &rep.checks {
        md.push_str(&format!(
            "- **{}** {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    md.push_str("\n## The waiting list before the answer\n\n");
    for l in &rep.list {
        md.push_str(&format!("{l}\n"));
    }
    md.push_str("\n## The two answers, eight days on\n\n| | Places | Kept for Netherby | Netherby pupils | Waiting | Teachers' posts (filled) | Netherby pays a week | Brookside's council paid | Netherby's council paid | Brookside's account | Netherby's account |\n|---|---|---|---|---|---|---|---|---|---|---|\n");
    for s in &rep.sides {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} ({}) | {} | {} | {} | {} | {} |\n",
            s.answer,
            s.places,
            s.kept,
            s.netherby_pupils,
            s.waiting,
            s.teachers,
            s.teachers_filled,
            money(s.charge_week_p),
            money(s.brookside_paid_p),
            money(s.netherby_paid_p),
            money(s.brookside_cash_p),
            money(s.netherby_cash_p)
        ));
    }
    md.push_str("\n## Messages\n\n");
    for m in &rep.messages {
        md.push_str(&format!("- {m}\n"));
    }
    md.push_str(&format!(
        "\nState hash at the end (agreed): {:016x}\n",
        rep.final_hash
    ));
    md
}
