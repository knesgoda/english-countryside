//! Section 34: 999 medical calls, the county's ambulances and a community
//! first responder scheme shared between two villages' councils, and what
//! a road closure does to them (SYS-11 shared services; T-08 part 3).
//!
//! Brookside in Management, Netherby founded with its own council north of
//! it, with the link street and the longer back lane in (as in Section 33).
//! Brookside's council sets up a first responder scheme; Netherby's joins
//! it, paying a share. The same Monday-evening call from the same Netherby
//! home, four ways: with no scheme; with Brookside's alone; shared; and
//! shared with both ways into Netherby shut. Then a weekday morning call
//! (nobody on duty), the week's costs, and a natural week of calls.

use crate::acceptance::Check;
use crate::emergency::{Dest, Stage};
use crate::fire::mins_secs;
use crate::fire_report::{books, edge_between, moved, street, BACK_LANE, LANE_SHUT, LINK_SHUT};
use crate::medical::*;
use crate::model::*;
use crate::shared_report::{brookside_school, KEPT};
use crate::villages_report::{brookside_managed, build_netherby, found_netherby, SETTLE_DAYS};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_hm, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::Tick;

pub const MEDICAL_NAME: &str = "g2-shared-ambulance";
pub const MEDICAL_VERSION: u32 = 1;

/// Netherby's share of the scheme's costs.
pub const SHARE_PCT: u32 = 40;
/// The evening call (hour, minute): Monday, when a volunteer from each
/// village is on duty.
pub const EVENING: (u64, u64) = (20, 0);
/// Both ways into Netherby shut from 19:00 for seven hours.
pub const CUT_FROM: (u64, u64) = (19, 0);
pub const CUT_MINUTES: u32 = 420;
/// The afternoon patient who comes home during the closure.
pub const AFTERNOON: (u64, u64) = (15, 0);
/// The weekday morning call.
pub const MORNING: (u64, u64) = (11, 0);

const NETHERBY: VillageId = VillageId(1);
const FIRST: VillageId = crate::region::FIRST;
const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;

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

fn ms(t: Tick) -> String {
    mins_secs(t)
}

/// An adult of `v` at home now, not a volunteer, nearest `to`.
fn patient_near(w: &World, v: VillageId, to: (i64, i64), not: &[ResidentId]) -> ResidentId {
    let vols: Vec<ResidentId> = w
        .medical
        .schemes
        .iter()
        .flat_map(|s| s.volunteers.iter().copied())
        .collect();
    let p = ec_sim_core::PosMm::new(to.0 * 1000, to.1 * 1000, 0);
    w.residents
        .iter()
        .filter(|r| {
            is_adult(r.age)
                && r.state == ResState::At(r.home)
                && !vols.contains(&r.id)
                && !not.contains(&r.id)
                && w.village_of_household(r.household) == v
                && w.dog_with(r.id).is_none()
        })
        .min_by_key(|r| (w.graph.node(w.place(r.home).node).pos.dist_mm(p), r.id))
        .expect("an adult at home")
        .id
}

/// What happened to one call.
#[derive(Clone, Debug, Default)]
pub struct Followed {
    pub case: String,
    pub patient: String,
    pub place: String,
    pub cat: String,
    pub ambulance: String,
    pub cfr: String,
    pub cfr_from: String,
    pub call_to_cfr: Option<Tick>,
    pub call_to_ambulance: Option<Tick>,
    pub via: Vec<EdgeId>,
    pub via_m: i64,
    pub held: bool,
    pub no_cfr: String,
    pub in_hospital: Option<Tick>,
    pub home: Option<Tick>,
    pub why: String,
    pub notes: Vec<String>,
}

/// Take `rid` ill at `t` with the scripted draw.
fn call_at(w: &mut World, rid: ResidentId, t: Tick, s: Script) -> usize {
    w.run_until(t);
    w.medical.scripted = vec![s];
    w.take_ill_now(rid).expect("taken ill") as usize
}

/// Run on (10 s at a time) until call `ci` is done or `until`; note the
/// route the ambulance took in.
fn follow(w: &mut World, ci: usize, case: &str, until: Tick) -> Followed {
    let c = w.medical.calls[ci].clone();
    let mut f = Followed {
        case: case.into(),
        patient: w.resident(c.patient).name.clone(),
        place: w.place(c.place).name.clone(),
        cat: c.cat.label().into(),
        ..Followed::default()
    };
    while w.tick < until {
        w.run_until(w.tick + 10);
        let x = &w.medical.calls[ci];
        if let Some(u) = x.ambulance {
            let r = &w.emergency.responders[u.index()];
            if f.ambulance.is_empty() {
                f.ambulance = r.name.clone();
            }
            if r.phase == Stage::Held && x.state == CallState::Coming {
                f.held = true;
            }
            if let Some(leg) = r.leg.as_ref() {
                if matches!(leg.dest, Dest::Patient(_)) && r.phase == Stage::Driving {
                    f.via = leg.route.edges.clone();
                    f.via_m = leg.route.length_mm / 1000;
                }
            }
        }
        if !x.open() {
            break;
        }
    }
    let x = &w.medical.calls[ci];
    if let Some(v) = x.cfr {
        f.cfr = w.resident(v).name.clone();
    }
    f.cfr_from = x
        .notes
        .iter()
        .find(|n| n.text.contains("a first responder on duty, sent from"))
        .map(|n| n.text.clone())
        .unwrap_or_default();
    f.call_to_cfr = x.cfr_arrived.map(|t| t - x.called);
    f.call_to_ambulance = x.arrived.map(|t| t - x.called);
    f.in_hospital = x.in_hospital;
    f.home = x.home;
    f.why = x.why.clone();
    f.no_cfr = x.no_cfr.clone();
    f.notes = x
        .notes
        .iter()
        .map(|n| format!("{} {}", fmt_hm(n.at), n.text))
        .collect();
    f
}

#[derive(Clone, Debug, Default)]
pub struct MedicalReport {
    pub checks: Vec<Check>,
    pub runs: Vec<Followed>,
    pub volunteers: Vec<String>,
    pub costs: Vec<String>,
    pub natural: Vec<String>,
    pub messages: Vec<String>,
    pub final_hash: u64,
    pub save: String,
    /// The evening call with the ambulance on its way.
    pub save_mid: String,
    /// Netherby cut off: the volunteer with the patient, the ambulance
    /// waiting on the county road; and who the patient is.
    pub save_cut: String,
    pub cut_patient: u32,
}

fn script(cat: Category, admitted: bool, wait_min: u32, stay: u32) -> Script {
    Script {
        cat,
        conveyed: true,
        admitted,
        wait_min,
        stay,
    }
}

pub fn run() -> MedicalReport {
    let mut rep = MedicalReport::default();
    let (mut w, day) = brookside_managed();
    rep.messages.extend(found_netherby(&mut w));
    let school = brookside_school(&w);
    let r = w.submit(Command::ShareSchool {
        school,
        partner: NETHERBY,
        seats: KEPT,
        charge_p: None,
    });
    rep.messages
        .push(r.unwrap_or_else(|e| format!("REFUSED {e}")));
    assert!(build_netherby(&mut w).is_empty(), "Netherby builds");
    for (a, b) in BACK_LANE {
        let r = street(&mut w, a, b);
        rep.messages
            .push(r.unwrap_or_else(|e| format!("REFUSED back lane {e}")));
    }
    let brookside = w.council_of(FIRST);
    let netherby = w.council_of(NETHERBY);

    // 1. No scheme yet; then Brookside's; refusals; then shared.
    let mut none = w.clone();
    let before = w.balance(brookside);
    let mark0 = w.ledger.len();
    let set_up = w.submit(Command::SetFirstResponders {
        village: FIRST,
        on: true,
    });
    rep.messages
        .push(set_up.clone().unwrap_or_else(|e| format!("REFUSED {e}")));
    let kit_brookside = before - w.balance(brookside);
    let own = w.submit(Command::ShareResponders {
        village: FIRST,
        partner: FIRST,
        share_pct: SHARE_PCT,
    });
    let greedy = w.submit(Command::ShareResponders {
        village: FIRST,
        partner: NETHERBY,
        share_pct: 91,
    });
    let no_scheme = w.submit(Command::ShareResponders {
        village: NETHERBY,
        partner: FIRST,
        share_pct: SHARE_PCT,
    });
    let vols_b: Vec<ResidentId> = w.medical.schemes[0].volunteers.clone();
    let mut alone = w.clone();
    let shared = w.submit(Command::ShareResponders {
        village: FIRST,
        partner: NETHERBY,
        share_pct: SHARE_PCT,
    });
    rep.messages
        .push(shared.clone().unwrap_or_else(|e| format!("REFUSED {e}")));
    let n_at_share = w.medical.schemes[0].volunteers.len();
    // Netherby's first households arrive over the next days; its
    // volunteers are recruited on paydays as they do.
    let settle = at(day + SETTLE_DAYS, 0, 0);
    w.run_until(settle);
    none.run_until(settle);
    alone.run_until(settle);
    let (kit_all, kit_n) = moved(
        &w,
        mark0,
        brookside,
        Some(Account::External),
        "first responder kit",
    );
    let vols: Vec<ResidentId> = w.medical.schemes[0].volunteers.clone();
    let in_village = |w: &World, v: VillageId| -> Vec<ResidentId> {
        w.medical.schemes[0]
            .volunteers
            .iter()
            .copied()
            .filter(|r| w.village_of_household(w.resident(*r).household) == v)
            .collect()
    };
    let vb = in_village(&w, FIRST);
    let vn = in_village(&w, NETHERBY);
    let ages_ok = vols.iter().all(|r| {
        let a = w.resident(*r).age;
        (CFR_AGES.0..=CFR_AGES.1).contains(&a)
    });
    rep.volunteers = vols
        .iter()
        .map(|r| {
            let x = w.resident(*r);
            format!(
                "{} ({}), of {}, {}: {}",
                x.name,
                x.age,
                w.place(x.home).name,
                if x.job.is_some() { "works" } else { "no job" },
                w.volunteer_line(*r).unwrap_or_default()
            )
        })
        .collect();
    rep.checks.push(check(
        "Brookside's council sets up a first responder scheme",
        set_up.is_ok()
            && vols_b.len() == PER_VILLAGE
            && kit_brookside == PER_VILLAGE as i64 * kit_p()
            && own.is_err()
            && greedy.is_err()
            && no_scheme.is_err(),
        format!(
            "{}. {} Brookside adults aged {}-{} volunteered (those without a job first); the council bought each a response bag and defibrillator ({} each in today's money, {} in all). Refused: covering Brookside's own council ({}); a 91% share ({}); a share of a scheme Netherby does not run ({})",
            set_up.clone().unwrap_or_else(|e| e),
            vols_b.len(),
            CFR_AGES.0,
            CFR_AGES.1,
            money(kit_p()),
            money(kit_brookside),
            own.err().unwrap_or_default(),
            greedy.err().unwrap_or_default(),
            no_scheme.err().unwrap_or_default()
        ),
    ));
    rep.checks.push(check(
        "Netherby's council joins, paying a share: its villagers volunteer too",
        shared.is_ok()
            && vb.len() == PER_VILLAGE
            && vn.len() == PER_VILLAGE
            && vb == vols_b
            && ages_ok
            && kit_n == 2 * PER_VILLAGE
            && kit_all == 2 * PER_VILLAGE as i64 * kit_p(),
        format!(
            "{} (at once: {n_at_share}, Netherby's first households not yet arrived). {} volunteers after {SETTLE_DAYS} days, recruited on paydays: {} in Brookside, {} in Netherby (kit for Netherby's bought by Brookside's council, which runs the scheme: {} in all for {} kits). Each is on duty one evening a week, 5 pm to midnight, on different evenings",
            shared.clone().unwrap_or_else(|e| e),
            vols.len(),
            vb.len(),
            vn.len(),
            money(kit_all),
            kit_n
        ),
    ));

    // To a Monday.
    let mut d0 = day + SETTLE_DAYS;
    while crate::daily::weekday(d0) != 0 {
        d0 += 1;
    }
    let evening = at(d0, EVENING.0, EVENING.1);
    let base_t = evening - 30 * MIN;
    // The closure day starts from the early afternoon.
    let afternoon = at(d0, 14, 0);
    w.run_until(afternoon);
    alone.run_until(afternoon);
    let early = w.clone();
    let early_alone = alone.clone();
    w.run_until(base_t);
    none.run_until(base_t);
    alone.run_until(base_t);
    rep.save = w.save_string();
    let link_e = edge_between(&w, LINK_SHUT.0, LINK_SHUT.1);
    let lane_e = edge_between(&w, LANE_SHUT.0, LANE_SHUT.1);

    // The Netherby patient: at home that evening in every world.
    let mut probe = w.clone();
    probe.run_until(evening);
    let np = patient_near(&probe, NETHERBY, (268, 400), &[]);
    let bp = patient_near(&probe, FIRST, (200, 0), &[np]);
    let np_name = probe.resident(np).name.clone();
    let np_home = probe.place(probe.resident(np).home).name.clone();
    let on_duty_n: Vec<String> = probe.medical.schemes[0]
        .volunteers
        .iter()
        .enumerate()
        .filter(|(k, _)| probe.cfr_on_duty(*k))
        .map(|(_, r)| probe.resident(*r).name.clone())
        .collect();

    // A: no scheme. Saved with the ambulance on its way, loaded, run on.
    let mut a = none.clone();
    let ca = call_at(&mut a, np, evening, script(Category::Cat2, true, 10, 3));
    let mut half = a.clone();
    while !half.medical.calls[ca]
        .ambulance
        .is_some_and(|u| half.emergency.responders[u.index()].phase == Stage::Driving)
        && half.tick < evening + HOUR
    {
        half.run_until(half.tick + 5);
    }
    half.run_until(half.tick + 20);
    let saved = half.save_string();
    let mut loaded = World::load_string(&saved).expect("load");
    half.run_until(evening + 3 * HOUR);
    loaded.run_until(evening + 3 * HOUR);
    let same = half.state_hash() == loaded.state_hash();
    rep.save_mid = saved;
    let ra = follow(&mut a, ca, "No scheme", at(d0 + 5, 0, 0));
    let xa = a.medical.calls[ca].clone();
    let home_a = !matches!(
        a.resident(np).state,
        ResState::Patient { .. } | ResState::Gone
    );
    rep.checks.push(check(
        "With no scheme, Netherby's patient waits for the county's ambulance, goes to hospital and is brought home",
        ra.cfr.is_empty()
            && ra.via.contains(&link_e)
            && ra.call_to_ambulance.is_some_and(|t| t >= 10 * MIN + 15 * MIN)
            && xa.admitted
            && xa.in_hospital.is_some()
            && xa.home.is_some()
            && !xa.open()
            && home_a
            && same,
        format!(
            "{np_name} was taken ill at {np_home} at {} ({}, scripted: a crew free after 10 minutes; taken in and admitted for 3 days). {} came by the link street ({} m) and arrived {} after the call; in hospital at {}; brought home {}. Saved with the ambulance on its way and loaded: the same state three hours on ({})",
            fmt_hm(evening),
            ra.cat,
            ra.ambulance,
            ra.via_m,
            ms(ra.call_to_ambulance.unwrap_or(0)),
            xa.in_hospital.map(|t| a.when(t)).unwrap_or_default(),
            xa.home.map(|t| a.when(t)).unwrap_or_default(),
            if same { "same hash" } else { "DIFFERENT" }
        ),
    ));
    rep.runs.push(ra.clone());

    // B: Brookside's scheme alone.
    let mut b = alone.clone();
    let cb = call_at(&mut b, np, evening, script(Category::Cat2, true, 10, 3));
    let cbb = {
        b.medical.scripted = vec![script(Category::Cat1, true, 0, 3)];
        b.take_ill_now(bp).expect("Brookside patient") as usize
    };
    let rbb_until = evening + 2 * HOUR;
    let mut bb = b.clone();
    let rb = follow(&mut b, cb, "Brookside's scheme alone: Netherby", rbb_until);
    let rbb = follow(
        &mut bb,
        cbb,
        "Brookside's scheme alone: Brookside",
        rbb_until,
    );
    let bp_name = bb.resident(bp).name.clone();
    rep.checks.push(check(
        "Brookside's scheme alone answers Brookside's call, not Netherby's",
        rb.cfr.is_empty()
            && rb.no_cfr.contains("no first responder scheme covers Netherby")
            && !rbb.cfr.is_empty()
            && rbb
                .call_to_cfr
                .is_some_and(|t| rbb.call_to_ambulance.is_some_and(|a| t < a)),
        format!(
            "The same evening, the same call from {np_home}: {}; the ambulance arrived {} after the call. At the same time {bp_name} in Brookside ({}): {} reached them {} after the call, {} before the ambulance ({})",
            if rb.no_cfr.is_empty() { "a first responder came".to_string() } else { rb.no_cfr.clone() },
            ms(rb.call_to_ambulance.unwrap_or(0)),
            rbb.cat,
            rbb.cfr,
            ms(rbb.call_to_cfr.unwrap_or(0)),
            ms(rbb.call_to_ambulance.unwrap_or(0).saturating_sub(rbb.call_to_cfr.unwrap_or(0))),
            ms(rbb.call_to_ambulance.unwrap_or(0))
        ),
    ));
    rep.runs.push(rb);
    rep.runs.push(rbb);

    // C: shared.
    let mut c = w.clone();
    let cc = call_at(&mut c, np, evening, script(Category::Cat2, true, 10, 3));
    let rc = follow(&mut c, cc, "Shared", at(d0 + 5, 0, 0));
    let cfr_c = c.medical.calls[cc].cfr;
    let cfr_netherby =
        cfr_c.is_some_and(|v| c.village_of_household(c.resident(v).household) == NETHERBY);
    c.run_until(evening + 2 * HOUR);
    let stood_down = cfr_c.is_none_or(|v| c.cfr_holds(v).is_none());
    rep.checks.push(check(
        "Shared: a Netherby volunteer reaches the patient first and hands over to the crew",
        cfr_netherby
            && rc
                .call_to_cfr
                .is_some_and(|t| rc.call_to_ambulance.is_some_and(|a| t + 10 * MIN < a))
            && rc.call_to_ambulance == ra.call_to_ambulance
            && stood_down
            && c.medical.calls[cc].home.is_some(),
        format!(
            "On duty that Monday evening: {}. The same call: {}; {} reached {np_name} {} after the call and stayed until {} came {} after it, then went back to their evening. The patient's care afterwards was as without the scheme (home {})",
            on_duty_n.join(", "),
            rc.cfr_from,
            rc.cfr,
            ms(rc.call_to_cfr.unwrap_or(0)),
            rc.ambulance,
            ms(rc.call_to_ambulance.unwrap_or(0)),
            c.medical.calls[cc].home.map(|t| c.when(t)).unwrap_or_default()
        ),
    ));
    rep.runs.push(rc.clone());

    // D: shared, Netherby cut off from 19:00 for seven hours; an afternoon
    // patient comes home during it.
    let mut d = early;
    let mut dn = early_alone;
    let pm = patient_near(&d, NETHERBY, (100, 400), &[np]);
    let pm_name = d.resident(pm).name.clone();
    let cpm = call_at(
        &mut d,
        pm,
        at(d0, AFTERNOON.0, AFTERNOON.1),
        script(Category::Cat3, false, 0, 180),
    );
    let cut_t = at(d0, CUT_FROM.0, CUT_FROM.1);
    let opens = cut_t + CUT_MINUTES as Tick * MIN;
    let mut cut = Vec::new();
    for x in [&mut d, &mut dn] {
        x.run_until(cut_t);
        for (e, l) in [(link_e, "Bridge repairs"), (lane_e, "Gas main")] {
            let r = x.submit(Command::ScheduleWorks {
                edge: e,
                minutes: CUT_MINUTES,
                label: l.into(),
            });
            cut.push(r.clone());
        }
    }
    let cd = call_at(&mut d, np, evening, script(Category::Cat1, true, 0, 3));
    let cdn = call_at(&mut dn, np, evening, script(Category::Cat1, true, 0, 3));
    let mut snap = d.clone();
    snap.run_until(evening + 25 * MIN);
    rep.save_cut = snap.save_string();
    rep.cut_patient = np.0;
    let mut d_pm = d.clone();
    let rd = follow(&mut d, cd, "Shared, Netherby cut off", at(d0 + 1, 12, 0));
    let rdn = follow(
        &mut dn,
        cdn,
        "Brookside's alone, Netherby cut off",
        at(d0 + 1, 12, 0),
    );
    let rpm = follow(
        &mut d_pm,
        cpm,
        "Coming home during the closure",
        at(d0 + 1, 12, 0),
    );
    let xd = d.medical.calls[cd].clone();
    rep.checks.push(check(
        "Netherby cut off: its own volunteer reaches the patient; the ambulance waits on the county road and goes in when a way opens",
        cut.iter().all(|r| r.is_ok())
            && rd.call_to_cfr.is_some_and(|t| t <= 12 * MIN)
            && rd.held
            && xd.arrived.is_some_and(|t| t >= opens && t <= opens + 15 * MIN)
            && xd.in_hospital.is_some()
            && rdn.cfr.is_empty()
            && rdn.held
            && rdn
                .call_to_ambulance
                .zip(rd.call_to_ambulance)
                .is_some_and(|(x, y)| x.abs_diff(y) <= MIN),
        format!(
            "Both ways into Netherby shut at {} for {} hours (bridge repairs on the link street, a gas main in the back lane). {np_name} taken ill at {} ({}): {} reached them on foot {} after the call. {} came out at once on blue lights, found no open way in and waited on the county road at the edge of Brookside; it went in when the roads opened at {} and arrived {} after the call, then took them to hospital ({}). With Brookside's scheme alone nobody reached them for {} ({})",
            fmt_hm(cut_t),
            CUT_MINUTES / 60,
            fmt_hm(evening),
            rd.cat,
            rd.cfr,
            ms(rd.call_to_cfr.unwrap_or(0)),
            rd.ambulance,
            fmt_hm(opens),
            long_span(rd.call_to_ambulance.unwrap_or(0)),
            xd.in_hospital.map(|t| d.when(t)).unwrap_or_default(),
            long_span(rdn.call_to_ambulance.unwrap_or(0)),
            if rdn.no_cfr.is_empty() { "no volunteer".into() } else { rdn.no_cfr.clone() }
        ),
    ));
    let xpm = d_pm.medical.calls[cpm].clone();
    rep.checks.push(check(
        "A patient coming home from hospital waits out the closure and is home when it opens",
        xpm.ready.is_some_and(|t| t < cut_t + 2 * HOUR)
            && rpm.home.is_some_and(|t| t >= opens && t <= opens + 20 * MIN)
            && !xpm.open(),
        format!(
            "{pm_name} was taken ill at {} ({}; seen in the emergency department, scripted 3 hours there). Ready to go home at {}; the ambulance bringing them waited on the county road from the closure and dropped them home at {}",
            fmt_hm(at(d0, AFTERNOON.0, AFTERNOON.1)),
            rpm.cat,
            xpm.ready.map(fmt_hm).unwrap_or_default(),
            rpm.home.map(fmt_hm).unwrap_or_default()
        ),
    ));
    rep.runs.push(rd);
    rep.runs.push(rdn);
    rep.runs.push(rpm);

    // E: a weekday morning.
    let mut e = w.clone();
    let morning = at(d0 + 1, MORNING.0, MORNING.1);
    e.run_until(morning);
    let mp = patient_near(&e, NETHERBY, (268, 400), &[]);
    let ce = call_at(&mut e, mp, morning, script(Category::Cat2, false, 10, 120));
    let re = follow(&mut e, ce, "Weekday morning", morning + 6 * HOUR);
    rep.checks.push(check(
        "A weekday morning: nobody on duty, the ambulance alone",
        re.cfr.is_empty()
            && re.no_cfr == "no first responder on duty"
            && re.call_to_ambulance.is_some(),
        format!(
            "{} taken ill at {} on Tuesday ({}): {}; the ambulance arrived {} after the call. The volunteers' evenings leave the working day without cover, as in most rural schemes",
            re.patient,
            fmt_hm(morning),
            re.cat,
            re.no_cfr,
            ms(re.call_to_ambulance.unwrap_or(0))
        ),
    ));
    rep.runs.push(re);

    // Costs: the first payday after the share, and a week on.
    let mut p = w.clone();
    let mark = p.ledger.len();
    let mut fri = d0;
    while crate::daily::weekday(fri) != 4 {
        fri += 1;
    }
    p.run_until(at(fri + 7, 20, 0));
    let (upkeep, up_n) = moved(
        &p,
        mark,
        brookside,
        Some(Account::External),
        "Brookside First Responders upkeep",
    );
    let (share, share_n) = moved(&p, mark, netherby, Some(brookside), "first responder cover");
    let cover = p.medical.schemes[0].cover[0].clone();
    let nv = p.medical.schemes[0].volunteers.len() as i64;
    let want_upkeep = 2 * upkeep_week_p() * nv;
    // Since the scheme began: every kit bought and every week's upkeep,
    // 40% of it Netherby's (a penny's rounding a week).
    let (kit_ever, _) = moved(
        &p,
        mark0,
        brookside,
        Some(Account::External),
        "first responder kit",
    );
    let (share_all, share_all_n) = moved(
        &p,
        mark0,
        netherby,
        Some(brookside),
        "first responder cover",
    );
    let (upkeep_all, _) = moved(
        &p,
        mark0,
        brookside,
        Some(Account::External),
        "Brookside First Responders upkeep",
    );
    let all_share = (kit_ever + upkeep_all) * SHARE_PCT as i64 / 100;
    let paid_ok = (share_all - all_share).abs() <= share_all_n as i64 + 1;
    rep.costs = vec![
        format!(
            "Kit: {} for {kit_n} volunteers by the settle ({} ever; paid by Brookside's council)",
            money(kit_all),
            money(kit_ever)
        ),
        format!(
            "Upkeep: {} a volunteer a week ({} a year in 2024 money)",
            money(upkeep_week_p()),
            money(UPKEEP_P_2024)
        ),
        format!(
            "Two paydays: upkeep {} ({up_n} payments); Netherby paid {} ({share_n} payments)",
            money(upkeep),
            money(share)
        ),
        format!(
            "Since the scheme began: upkeep {}, Netherby's 40% share of kit and upkeep {} (paid {}, owed {})",
            money(upkeep_all),
            money(share_all),
            money(cover.paid_p),
            money(cover.owed_p)
        ),
    ];
    rep.checks.push(check(
        "Each week Brookside pays the upkeep and Netherby its share; both councils' books add up",
        upkeep == want_upkeep
            && paid_ok
            && cover.owed_p == 0
            && cover.paid_p == share_all
            && books(&p),
        format!(
            "{}. Netherby pays 40% of each week's kit and upkeep: {} expected since the scheme began against {} paid",
            rep.costs.join(". "),
            money(all_share),
            money(share_all)
        ),
    ));

    // A natural week.
    let mut n = w.clone();
    let r = n.submit(Command::SetMedical { on: true });
    rep.messages
        .push(r.unwrap_or_else(|e| format!("REFUSED {e}")));
    let mut bad = Vec::new();
    let end = at(d0 + 8, 0, 0);
    while n.tick < end {
        n.run_until(n.tick + HOUR);
        let v = n.check_invariants();
        if !v.is_empty() && bad.is_empty() {
            bad = v;
        }
    }
    let st = n.medical.stats.clone();
    let r = n.submit(Command::SetMedical { on: false });
    rep.messages
        .push(r.unwrap_or_else(|e| format!("REFUSED {e}")));
    n.run_until(at(d0 + 30, 0, 0));
    let open_late = n.medical.calls.iter().filter(|c| c.open()).count();
    let adults = n
        .residents
        .iter()
        .filter(|r| r.state != ResState::Gone && is_adult(r.age))
        .count();
    let expect_x10 = adults as u64 * daily_risk_per_billion() * 70 / 1_000_000_000;
    let mean = |k: usize| -> String {
        let a = st.arrivals.get(k).copied().unwrap_or(0);
        if a == 0 {
            "none".into()
        } else {
            ms((st.response[k] / a as u64) as Tick)
        }
    };
    rep.natural = vec![
        format!(
            "{} calls in the first week (about {}.{} expected from {adults} adults); {} more taken ill away from the village",
            st.calls,
            expect_x10 / 10,
            expect_x10 % 10,
            st.away
        ),
        format!(
            "Advice on the phone {}; by category {:?}; treated where they were {}; taken to hospital {} (admitted {})",
            st.phone, st.by_cat, st.treated, st.conveyed, st.admitted
        ),
        format!(
            "Mean call to ambulance: cat 1 {}, cat 2 {}, cat 3 {}, cat 4 {}",
            mean(0),
            mean(1),
            mean(2),
            mean(3)
        ),
        format!(
            "First responders sent {}, reached first {}",
            st.cfr_sent, st.cfr_first
        ),
    ];
    rep.natural
        .extend(n.medical.calls.iter().map(|c| n.call_line(c)));
    rep.checks.push(check(
        "A natural week: calls at England's rate, every one answered, nobody left in care",
        st.calls > 0
            && st.calls as u64 * 10 <= expect_x10 * 4 + 40
            && open_late == 0
            && bad.is_empty()
            && n.medical_violations().is_empty(),
        format!(
            "{}{}",
            rep.natural[..4].join(". "),
            if bad.is_empty() {
                String::new()
            } else {
                format!(". INVARIANTS: {}", bad.join("; "))
            }
        ),
    ));

    // A plain world has no chunk.
    let plain = crate::brookside::village_with(false).w;
    rep.checks.push(check(
        "Worlds without medical emergencies save as before",
        !plain.save_string().contains("\nmedical ")
            && a.save_string().contains("\nmedical ")
            && none.medical.schemes.is_empty(),
        "A world never given a call or a scheme writes no medical chunk; one with them does",
    ));
    rep.final_hash = n.state_hash();
    rep
}

pub fn markdown(rep: &MedicalReport, build: &str, wall: &str) -> String {
    let mut s = String::new();
    let pass = rep.checks.iter().filter(|c| c.pass).count();
    s.push_str(&format!(
        "# {MEDICAL_NAME} v{MEDICAL_VERSION}: 999 calls and shared first responders (T-08 part 3)\n\n"
    ));
    s.push_str(&format!(
        "Build {build}. Wall time {wall}. {pass} of {} checks pass. Final hash {:016x}.\n\n",
        rep.checks.len(),
        rep.final_hash
    ));
    s.push_str("## Checks\n\n");
    for c in &rep.checks {
        s.push_str(&format!(
            "- {} **{}**. {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    s.push_str("\n## Volunteers\n\n");
    for v in &rep.volunteers {
        s.push_str(&format!("- {v}\n"));
    }
    s.push_str("\n## Calls\n\n");
    for f in &rep.runs {
        s.push_str(&format!("### {}\n\n", f.case));
        for n in &f.notes {
            s.push_str(&format!("- {n}\n"));
        }
        s.push('\n');
    }
    s.push_str("## Costs\n\n");
    for c in &rep.costs {
        s.push_str(&format!("- {c}\n"));
    }
    s.push_str("\n## A natural week\n\n");
    for n in &rep.natural {
        s.push_str(&format!("- {n}\n"));
    }
    s.push_str("\n## Commands\n\n");
    for m in &rep.messages {
        s.push_str(&format!("- {m}\n"));
    }
    s
}
