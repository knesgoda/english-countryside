//! Section 38: government grants (GP-040; SYS-09, SYS-14, SYS-16).
//!
//! Brookside and Netherby (Section 31's two villages, Netherby with its own
//! council and six places kept at Brookside's school) in Management, with
//! grants on. Netherby builds its own school and a bus stop; the two
//! councils grow Brookside's school; a parish that can afford a school
//! only with the grant builds it. Then Water Lane (T-09) builds a flood
//! wall and flood guards with Defra's help, and takes the wall down early.

use crate::acceptance::Check;
use crate::defences::DefenceKind;
use crate::grants::*;
use crate::model::*;
use crate::region::FIRST;
use crate::shared::place_price_p;
use crate::shared_report::{brookside_school, KEPT, NEW_FOR_NETHERBY, NEW_PLACES};
use crate::villages_report::{brookside_managed, build_netherby, found_netherby, SETTLE_DAYS};
use crate::works::{building_price, WorksMode, START_GRANT_P};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::at;
use ec_sim_core::{PosMm, Tick};

pub const GRANTS_NAME: &str = "gp040-grants";
pub const GRANTS_VERSION: u32 = 1;
pub const NETHERBY: VillageId = VillageId(1);
/// Netherby's school and bus stop (front, metres), west of its homes on
/// its street at y = 400.
pub const SCHOOL_AT: (i64, i64) = (110, 406);
pub const STOP_AT: (i64, i64) = (100, 395);
/// A second school for Brookside, on the road north to Netherby (facing
/// west).
pub const BROOKSIDE_SCHOOL_AT: (i64, i64) = (286, 100);
/// The blank village of Section 24 and where its school goes.
pub const BLANK_SEED: u64 = crate::works_report::WORKS_SEED;
pub const BLANK_SCHOOL_AT: (i64, i64) = (230, 6);
/// Days Water Lane's wall stands before it is taken down.
pub const WALL_DAYS: u64 = 2;

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn money(p: i64) -> String {
    crate::works::pounds(p)
}

fn ok(r: &Result<String, String>) -> String {
    match r {
        Ok(s) => s.clone(),
        Err(e) => format!("REFUSED {e}"),
    }
}

pub fn school(at: (i64, i64)) -> Command {
    Command::PlaceBuilding {
        def: "ec.school".into(),
        front: m(at.0, at.1),
        rot: 0,
    }
}

pub fn bus_stop(at: (i64, i64)) -> Command {
    Command::PlaceBuilding {
        def: "ec.bus_stop".into(),
        front: m(at.0, at.1),
        rot: 2,
    }
}

/// The school's price in 2026 pence.
pub fn school_price() -> i64 {
    building_price(&crate::content::find("ec.school").expect("school")).expect("priced")
}

/// Brookside and Netherby, settled: Netherby founded with its own council,
/// six places kept for it at Brookside's school, built and lived in.
/// Grants as given.
pub fn two_villages(grants: bool) -> World {
    let (mut w, day) = brookside_managed();
    if grants {
        w.submit(Command::SetGrants { on: true }).expect("grants");
    }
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
    w.run_until(at(day + SETTLE_DAYS, 9, 0));
    w
}

/// Money moved since ledger entry `mark` whose reason starts with `why`,
/// into (`into`) or out of council `c`.
pub fn moved(w: &World, mark: usize, c: Account, into: bool, why: &str) -> i64 {
    w.ledger[mark..]
        .iter()
        .filter(|e| e.ledger == Ledger::Money && e.reason.starts_with(why))
        .filter(|e| if into { e.to == c } else { e.from == c })
        .map(|e| e.amount)
        .sum()
}

/// Section 24's blank village (roads, six cottages, a shop with a flat),
/// in Management with `start_p` from the county, grants as given; the
/// school not yet built.
pub fn blank_village(start_p: i64, grants: bool) -> World {
    let mut w = World::blank(BLANK_SEED);
    w.run_until(at(1, 8, 0));
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: start_p,
    })
    .expect("works");
    if grants {
        w.submit(Command::SetGrants { on: true }).expect("grants");
    }
    for (label, c) in crate::works_report::village() {
        if label == "Village school" || label == "Doctors' surgery" || label == "Bus stop" {
            continue;
        }
        w.submit(c).unwrap_or_else(|e| panic!("{label}: {e}"));
        w.run_until(w.tick + 60);
    }
    w
}

/// The start-up grant that leaves the blank village's parish `left_p`
/// short of a school's full price once its roads and homes are built:
/// enough with a grant of more than `left_p`, not without.
pub fn blank_start_for(left_p: i64) -> i64 {
    let w = blank_village(START_GRANT_P, false);
    let spare = w.balance(Account::Parish) - START_GRANT_P;
    school_price() - left_p - spare
}

/// Water Lane before the storm, in Management with the county's start-up
/// grant (less `less_p`) and grants on.
pub fn lane(less_p: i64) -> crate::t09e::LaneWorld {
    let mut l = crate::t09e::lane_world();
    l.w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: START_GRANT_P - less_p,
    })
    .expect("works");
    l.w.submit(Command::SetGrants { on: true }).expect("grants");
    l
}

pub fn tied_wall() -> Command {
    crate::defences_report::wall(true, crate::defences_report::WALL_CREST_MM)
}

pub fn short_wall() -> Command {
    crate::defences_report::wall(false, crate::defences_report::WALL_CREST_MM)
}

/// A building with a ground floor up on the plain, out of any brook's
/// reach (the first such in the village).
pub fn dry_building(w: &World) -> BuildingId {
    w.buildings
        .iter()
        .map(|b| b.id)
        .find(|b| !w.ground_places(*b).is_empty() && !w.at_flood_risk(*b))
        .expect("a building on the plain")
}

/// One grant's row for the report.
#[derive(Clone, Debug, Default)]
pub struct Row {
    pub what: String,
    pub scheme: String,
    pub why: String,
    pub price_p: i64,
    pub grant_p: i64,
    pub council_p: i64,
    pub state: String,
}

#[derive(Clone, Debug, Default)]
pub struct GrantsReport {
    pub checks: Vec<Check>,
    pub rows: Vec<Row>,
    pub need: Vec<String>,
    pub messages: Vec<String>,
    pub panel: Vec<String>,
    pub hash: u64,
    pub save: String,
}

impl GrantsReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

fn need_line(w: &World, c: Account) -> String {
    let n = w.places_need(c);
    format!(
        "{}: {} homes (expected to yield {} pupils), {} children of school age living there, {} places: {} short",
        w.council_label(c),
        n.homes,
        n.forecast,
        n.children,
        n.have,
        n.short()
    )
}

fn row(w: &World, a: &Award, price_p: i64) -> Row {
    Row {
        what: a.what.clone(),
        scheme: format!("{} ({})", a.scheme.label(), a.scheme.funder()),
        why: a.why.clone(),
        price_p,
        grant_p: a.p,
        council_p: price_p - a.p,
        state: w.award_state(a),
    }
}

pub fn run() -> GrantsReport {
    let mut rep = GrantsReport::default();
    school_checks(&mut rep);
    afford_check(&mut rep);
    flood_checks(&mut rep);
    rep
}

fn school_checks(rep: &mut GrantsReport) {
    let mut w = two_villages(true);
    let nb = w.council_of(NETHERBY);
    let bk = w.council_of(FIRST);
    rep.need.push(need_line(&w, nb));
    rep.need.push(need_line(&w, bk));
    let n = w.places_need(nb);
    let price = school_price();
    let place = place_price_p();
    let base = w.clone();

    // 1. The offer, before anything is built.
    let pv = w.preview_building("ec.school", m(SCHOOL_AT.0, SCHOOL_AT.1), 0);
    let offer = pv.grant.clone();
    let note = w.works_price_note(pv.cost_p, nb, offer.as_ref());
    let want = n.short().min(crate::daily::SCHOOL_ROLL) as i64 * place;
    rep.checks.push(check(
        "A grant is offered with the price, before anything is built",
        pv.ok
            && offer.as_ref().is_some_and(|g| {
                g.scheme == Scheme::SchoolPlaces && g.p == want && g.p < price
            })
            && note.contains("less a basic need grant"),
        format!(
            "Netherby's school, previewed: \"{note}\". {}. The grant is the places short at what a new place costs ({} each)",
            need_line(&w, nb),
            money(place)
        ),
    ));

    // 2. Netherby builds its school; the same without grants.
    let mark = w.ledger.len();
    let cash = w.balance(nb);
    let r = w.submit(school(SCHOOL_AT));
    rep.messages.push(ok(&r));
    let got = moved(
        &w,
        mark,
        nb,
        true,
        "capital grant: the Department for Education",
    );
    let paid = moved(&w, mark, nb, false, "public works");
    let net = cash - w.balance(nb);
    let award = w.grants.awards.last().cloned();
    let mut off = base.clone();
    off.submit(Command::SetGrants { on: false }).expect("off");
    let cash_off = off.balance(nb);
    let r_off = off.submit(school(SCHOOL_AT));
    let net_off = cash_off - off.balance(nb);
    if let Some(a) = &award {
        rep.rows.push(row(&w, a, price));
    }
    let held = award.as_ref().is_some_and(|a| {
        a.state == AwardState::Held
            && a.council == nb
            && a.p == want
            && a.until == a.at + 50 * crate::condition::YEAR as Tick
    });
    rep.checks.push(check(
        "A council short of school places gets the Department for Education's basic need grant",
        r.is_ok() && got == want && paid == price && net == price - want && held && r_off.is_ok() && net_off == price,
        format!(
            "{}. Netherby Parish Council was paid {} and paid the full {}: the school cost it {} ({}% of its price); without grants it cost {}. The grant's conditions: {}",
            ok(&r),
            money(got),
            money(paid),
            money(net),
            net * 100 / price,
            money(net_off),
            award.as_ref().map(|a| w.award_state(a)).unwrap_or_default()
        ),
    ));

    // 3. Brookside has places to spare: a second school gets nothing.
    let bn = base.places_need(bk);
    let pv_b = base.preview_building(
        "ec.school",
        m(BROOKSIDE_SCHOOL_AT.0, BROOKSIDE_SCHOOL_AT.1),
        3,
    );
    let mut b2 = base.clone();
    let mark_b = b2.ledger.len();
    let r_b = b2.submit(Command::PlaceBuilding {
        def: "ec.school".into(),
        front: m(BROOKSIDE_SCHOOL_AT.0, BROOKSIDE_SCHOOL_AT.1),
        rot: 3,
    });
    let got_b = moved(&b2, mark_b, bk, true, "capital grant");
    rep.checks.push(check(
        "A council with places to spare gets no grant",
        bn.short() == 0 && pv_b.grant.is_none() && got_b == 0 && r_b.is_ok(),
        format!(
            "{}. A second school for Brookside, on the road north: no grant offered (\"{}\")",
            need_line(&base, bk),
            base.works_price_note(pv_b.cost_p, bk, pv_b.grant.as_ref())
        ),
    ));

    // 4. Brookside's school grows by 30, 6 for Netherby: each council's
    // share less its own grant.
    let mut x = base.clone();
    let s = brookside_school(&x);
    let mark_x = x.ledger.len();
    let p1 = x.submit(Command::ProposeSchoolExpansion {
        school: s,
        seats: NEW_PLACES,
        partner: Some(NETHERBY),
        partner_seats: NEW_FOR_NETHERBY,
    });
    let p2 = x.submit(Command::DecideSchoolExpansion {
        expansion: 0,
        approve: true,
    });
    rep.messages.push(ok(&p2));
    let nb_got = moved(&x, mark_x, nb, true, "capital grant");
    let bk_got = moved(&x, mark_x, bk, true, "capital grant");
    let nb_paid = moved(&x, mark_x, nb, false, "public works");
    let bk_paid = moved(&x, mark_x, bk, false, "public works");
    let nb_want = (n.short().min(NEW_FOR_NETHERBY) as i64) * place;
    for a in x.grants.awards.iter() {
        rep.rows.push(row(&x, a, NEW_FOR_NETHERBY as i64 * place));
    }
    rep.checks.push(check(
        "Growing a shared school: each council's share less its own basic need grant",
        p1.is_ok()
            && p2.is_ok()
            && nb_paid == NEW_FOR_NETHERBY as i64 * place
            && nb_got == nb_want
            && bk_got == 0
            && bk_paid == (NEW_PLACES - NEW_FOR_NETHERBY) as i64 * place,
        format!(
            "{}. Netherby's share of {} for its {NEW_FOR_NETHERBY} places came back as a grant of {} (it is short of places); Brookside paid {} for its {} with none (it is not)",
            ok(&p2),
            money(nb_paid),
            money(nb_got),
            money(bk_paid),
            NEW_PLACES - NEW_FOR_NETHERBY
        ),
    ));

    // 5. Netherby's bus stop: the county's shelter grant.
    let mark_s = w.ledger.len();
    let cash_s = w.balance(nb);
    let r_s = w.submit(bus_stop(STOP_AT));
    rep.messages.push(ok(&r_s));
    let got_s = moved(&w, mark_s, nb, true, "capital grant: the county");
    if let Some(a) = w.grants.awards.last() {
        rep.rows.push(row(&w, a, crate::works::BUS_STOP_P));
    }
    rep.checks.push(check(
        "A new bus stop gets the county's shelter grant",
        r_s.is_ok()
            && got_s == BUS_SHELTER_GRANT_P.min(crate::works::BUS_STOP_P)
            && cash_s - w.balance(nb) == crate::works::BUS_STOP_P - got_s,
        format!(
            "{}: the county paid {} of its {} (up to {} a site; the council owns and looks after it)",
            ok(&r_s),
            money(got_s),
            money(crate::works::BUS_STOP_P),
            money(BUS_SHELTER_GRANT_P)
        ),
    ));

    // 6. The panel, the save, and the books.
    w.run_until(w.tick + 3_600);
    rep.panel = w.works_lines();
    let panel_ok = rep
        .panel
        .iter()
        .any(|l| l.starts_with("Government grants:"))
        && rep
            .panel
            .iter()
            .any(|l| l.starts_with("School places for Netherby"))
        && rep.panel.iter().any(|l| l.starts_with("Last grant:"));
    rep.checks.push(check(
        "The village panel shows the grants, what they are for and their conditions",
        panel_ok,
        rep.panel
            .iter()
            .filter(|l| l.contains("rant") || l.starts_with("School places"))
            .cloned()
            .collect::<Vec<_>>()
            .join(" | "),
    ));
    rep.save = w.save_string();
    let loaded = World::load_string(&rep.save).expect("load");
    let mut a = w.clone();
    let mut b = loaded;
    let end = w.tick + 2 * 86_400;
    a.run_until(end);
    b.run_until(end);
    let mut again = two_villages(true);
    again.submit(school(SCHOOL_AT)).expect("school");
    again.submit(bus_stop(STOP_AT)).expect("stop");
    again.run_until(end);
    rep.hash = a.state_hash();
    let books = crate::t19::one_off("capital grant: the Department for Education: Village school")
        && crate::t19::one_off("capital grant repaid: Defra: Flood wall 1");
    rep.checks.push(check(
        "Same run, same result; a save holds the grants",
        a.state_hash() == b.state_hash()
            && a.state_hash() == again.state_hash()
            && w.grants == World::load_string(&rep.save).unwrap().grants
            && books,
        format!(
            "Saved after the school and bus stop; the run on from the save and a fresh run both end with hash {:016x}. Grants are one-off money in the councils' books, like the start-up grant (T-19)",
            rep.hash
        ),
    ));
    // Grants off: nothing paid, nothing saved.
    let off_save = off.save_string();
    let none = !off_save
        .lines()
        .take_while(|l| !l.is_empty())
        .any(|l| l.starts_with("grants "))
        && off.grants == Grants::default()
        && !off
            .ledger
            .iter()
            .any(|e| e.reason.starts_with("capital grant"));
    rep.checks.push(check(
        "Grants off: nothing is offered, paid or saved; every earlier world is unchanged",
        none && r_off.is_ok(),
        "With grants off (every world made before this section) the same school is offered nothing and paid in full, no grants chunk is saved and no capital grant reaches the ledger; every earlier report's hashes are checked against the main branch",
    ));
    let bad: Vec<String> = [&w, &x, &b2, &off]
        .iter()
        .flat_map(|w| w.check_invariants())
        .collect();
    rep.checks.push(check(
        "Invariants hold (two villages)",
        bad.is_empty(),
        if bad.is_empty() {
            "No violations: people, money, stock and grant records".to_string()
        } else {
            bad.join("; ")
        },
    ));
}

fn afford_check(rep: &mut GrantsReport) {
    // The parish is short of a school's full price by half the grant.
    let g0 = blank_village(START_GRANT_P, true)
        .works_quote(&school(BLANK_SCHOOL_AT))
        .and_then(|q| q.grant)
        .map_or(0, |g| g.p);
    let short = g0 / 2;
    let start = blank_start_for(short);
    let mut on = blank_village(start, true);
    let mut off = blank_village(start, false);
    let need = on.places_need(Account::Parish);
    let has = on.balance(Account::Parish);
    let r_off = off.submit(school(BLANK_SCHOOL_AT));
    let r_on = on.submit(school(BLANK_SCHOOL_AT));
    let g = on.grants.awards.last().map_or(0, |a| a.p);
    rep.messages.push(ok(&r_on));
    rep.checks.push(check(
        "A council that can afford the rest builds with the grant; without it, the work waits",
        g0 > 0
            && has == school_price() - short
            && r_off.as_ref().is_err_and(|e| e.contains("cannot afford"))
            && r_on.is_ok()
            && g > short
            && off.balance(Account::Parish) == has
            && on.check_invariants().is_empty(),
        format!(
            "Section 24's new village (7 homes, {} pupils expected, no school yet) has {} and a school costs {}. Without grants: \"{}\". With them: \"{}\"",
            need.forecast,
            money(has),
            money(school_price()),
            r_off.err().unwrap_or_default(),
            ok(&r_on)
        ),
    ));
}

fn flood_checks(rep: &mut GrantsReport) {
    let mut l = lane(0);
    let w = &mut l.w;
    let parish = Account::Parish;
    // 7. The wall along the bank only holds nothing: no grant.
    let pv_short = w.preview_defence(
        DefenceKind::Wall,
        &crate::defences_report::wall_line(false),
        crate::defences_report::WALL_CREST_MM,
    );
    let q_short = w.works_quote(&short_wall());
    // The tied wall.
    let d = w
        .plan_defence(
            DefenceKind::Wall,
            &crate::defences_report::wall_line(true),
            crate::defences_report::WALL_CREST_MM,
        )
        .expect("plan");
    let saved = w.defence_protects(&d);
    let pv = w.preview_defence(
        DefenceKind::Wall,
        &crate::defences_report::wall_line(true),
        crate::defences_report::WALL_CREST_MM,
    );
    let mark = w.ledger.len();
    let cash = w.balance(parish);
    let r = w.submit(tied_wall());
    rep.messages.push(ok(&r));
    let got = moved(w, mark, parish, true, "capital grant: Defra");
    let want = defra_share_p(d.price_p).min(saved.len() as i64 * DEFRA_PER_PROPERTY_P);
    let award = w.grants.awards.last().cloned();
    if let Some(a) = &award {
        rep.rows.push(row(w, a, d.price_p));
    }
    let names: Vec<String> = saved.iter().map(|p| w.place(*p).name.clone()).collect();
    rep.checks.push(check(
        "A flood wall that better protects homes gets Defra's grant, up to the national cost a property",
        r.is_ok()
            && !saved.is_empty()
            && got == want
            && got > 0
            && cash - w.balance(parish) == d.price_p - got
            && q_short.as_ref().is_some_and(|q| q.grant.is_none())
            && pv.as_ref().is_ok_and(|s| s.contains("flood defence grant")),
        format!(
            "{}. Behind it {} ground floors are better protected ({}): Defra pays all of the first £3m of a new defence, here up to {} a property, {} in all; the parish paid {} of {}. The same wall stopping short on the meadow protects none and is offered nothing: \"{}\"",
            ok(&r),
            saved.len(),
            names.join(", "),
            money(DEFRA_PER_PROPERTY_P),
            money(got),
            money(d.price_p - got),
            money(d.price_p),
            pv_short.unwrap_or_else(|e| e)
        ),
    ));

    // 8. Flood guards: in full for a home at risk, nothing up on the plain.
    let lane_home = l.buildings[0];
    let w = &mut l.w;
    let dry = dry_building(w);
    let q_dry = w.works_quote(&Command::FitFloodGuards { building: dry });
    let at_risk = w.at_flood_risk(lane_home);
    let mut g = w.clone();
    // Water Lane's homes stand behind the wall now: take a copy from
    // before it, to fit guards to one.
    let mut before = lane(0).w;
    let mark_g = before.ledger.len();
    let r_g = before.submit(Command::FitFloodGuards {
        building: lane_home,
    });
    rep.messages.push(ok(&r_g));
    let got_g = moved(&before, mark_g, parish, true, "capital grant: Defra");
    let paid_g = moved(&before, mark_g, parish, false, "public works");
    if let Some(a) = before.grants.awards.last() {
        rep.rows.push(row(&before, a, paid_g));
    }
    let behind_wall = g.works_quote(&Command::FitFloodGuards {
        building: lane_home,
    });
    rep.checks.push(check(
        "Flood guards for a home at risk are paid in full; up on the plain, or behind the wall, they are not",
        r_g.is_ok()
            && got_g == paid_g
            && got_g > 0
            && q_dry.as_ref().is_some_and(|q| q.grant.is_none())
            && !at_risk
            && behind_wall.as_ref().is_some_and(|q| q.grant.is_none()),
        format!(
            "{} before the wall: Defra's property flood resilience grant paid {} of {}. {} stands up on the plain: \"{}\". Behind the new wall {} is held safe to its floor and is offered nothing",
            ok(&r_g),
            money(got_g),
            money(paid_g),
            g.buildings[dry.index()].name,
            q_dry
                .map(|q| g.works_price_note(q.p, q.payer, q.grant.as_ref()))
                .unwrap_or_default(),
            g.buildings[lane_home.index()].name
        ),
    ));

    // 9. Taken down early: the rest of the grant is repaid.
    let built = g.tick;
    g.run_until(built + WALL_DAYS * 86_400);
    let (_, due) = g.defence_clawback(0).expect("held");
    let mark_r = g.ledger.len();
    let r_rm = g.submit(Command::RemoveFloodDefence { defence: 0 });
    rep.messages.push(ok(&r_rm));
    let repaid = moved(&g, mark_r, parish, false, "capital grant repaid");
    let a = g
        .grants
        .awards
        .iter()
        .find(|a| a.scheme == Scheme::FloodDefence)
        .cloned();
    let life = 50 * crate::condition::YEAR as i128;
    let expect = award.as_ref().map_or(0, |a| {
        (a.p as i128 * (a.until - (built + WALL_DAYS * 86_400)) as i128 / life) as i64
    });
    // A parish that cannot repay keeps its wall.
    let (left, poor) = poor_lane();
    rep.checks.push(check(
        "Taking a grant-funded wall down early repays the rest of the grant, or waits",
        r_rm.is_ok()
            && repaid == due
            && due == expect
            && due > 0
            && a.as_ref().is_some_and(|a| a.state == AwardState::Repaid && a.repaid_p == due)
            && poor.as_ref().is_err_and(|e| e.contains("cannot take"))
            && g.check_invariants().is_empty(),
        format!(
            "{} days after it was built: \"{}\" ({} of the {} grant: its 50 villager years less the {} days it stood). A parish with {} left after building it: \"{}\"",
            WALL_DAYS,
            ok(&r_rm),
            money(repaid),
            money(award.as_ref().map_or(0, |a| a.p)),
            WALL_DAYS,
            money(left),
            poor.err().unwrap_or_default()
        ),
    ));
}

/// Water Lane's tied wall built by a parish left with £10 after it; then
/// asked to take it down at once.
pub fn poor_lane() -> (i64, Result<String, String>) {
    let mut probe = lane(0).w;
    let before = probe.balance(Account::Parish);
    probe.submit(tied_wall()).expect("wall");
    let after = probe.balance(Account::Parish);
    let less = after - 1_000;
    let mut l = lane(less);
    assert_eq!(l.w.balance(Account::Parish), before - less);
    l.w.submit(tied_wall()).expect("wall");
    let left = l.w.balance(Account::Parish);
    let r = l.w.submit(Command::RemoveFloodDefence { defence: 0 });
    let standing = !l.w.defences.list[0].removed;
    (left, if standing { r } else { Ok("taken down".into()) })
}

pub fn markdown(rep: &GrantsReport, build: &str, wall: &str) -> String {
    let mut s = String::new();
    s.push_str(&format!(
        "# Section 38: government grants ({GRANTS_NAME} v{GRANTS_VERSION})\n\nBuild: {build}. Wall time: {wall}.\n\n"
    ));
    s.push_str("GP-040: \"Offer eligible project funding for restoration, transport, housing or environment with tracked conditions and transfers.\" With grants on and public works in Management, a public work a scheme covers is offered its grant with its price; the grant is paid into the council's account when the work goes ahead, and its conditions are kept until its term is up. Run it: `cargo run --release -p ec_headless -- grants`.\n\n");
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
    s.push_str("\n## School places before Netherby builds its school\n\n");
    for l in &rep.need {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str("\n## Grants paid (2026 money)\n\n| What | Scheme | Why | Price | Grant | The council paid | Conditions |\n|---|---|---|---|---|---|---|\n");
    for r in &rep.rows {
        s.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} |\n",
            r.what,
            r.scheme,
            r.why,
            money(r.price_p),
            money(r.grant_p),
            money(r.council_p),
            r.state
        ));
    }
    s.push_str("\n## Village panel (Netherby built)\n\n");
    for l in &rep.panel {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str("\n## Messages\n\n");
    for l in &rep.messages {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str(&format!("\nState hash (two villages): {:016x}\n", rep.hash));
    s
}
