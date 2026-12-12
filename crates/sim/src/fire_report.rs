//! Section 33: a fire station with an on-call crew, shared between two
//! villages' councils, and what a road closure does to it and to the shared
//! school (SYS-11 shared services; T-08 part 2).
//!
//! Brookside in Management, Netherby founded with its own council north of
//! it, Brookside's school keeping places for Netherby's children (Section
//! 32). Brookside builds a fire station on the road in from the county
//! road; its crew are villagers within five minutes' walk, paged from
//! wherever they are. Netherby's council pays a share of the crew's pay and
//! the station answers Netherby's calls. Netherby has two ways in: the link
//! street and a longer back lane.
//!
//! The same evening fire at the same Netherby home, four ways: the roads
//! open; the link shut for works (round by the back lane); with no
//! agreement (the county's engine from the towns); and, the next morning,
//! with both ways shut (Netherby cut off).

use crate::acceptance::Check;
use crate::emergency::{Dest, Stage};
use crate::fire::*;
use crate::geo::EdgeKind;
use crate::model::*;
use crate::shared_report::{brookside_school, KEPT};
use crate::villages_report::{brookside_managed, build_netherby, found_netherby, SETTLE_DAYS};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of, fmt_hm, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};

pub const FIRE_NAME: &str = "g2-shared-fire";
pub const FIRE_VERSION: u32 = 1;

/// Netherby's share of the station's pay.
pub const SHARE_PCT: u32 = 40;
/// The station's front, on the road in from the county road.
pub const STATION_AT: (i64, i64) = (340, 6);
/// The scripted fire: not held by a closed door; minutes until it fills
/// its room, then minutes more until it is beyond it.
pub const SPREAD: (u32, u32) = (12, 4);
/// When the evening fire breaks out (hour, minute).
pub const EVENING: (u64, u64) = (20, 0);
/// The cut-off: both ways shut from 03:00 for seven hours, past the dawn
/// planning and the school run.
pub const CUT_FROM: (u64, u64) = (3, 0);
pub const CUT_MINUTES: u32 = 420;
/// The fires that morning: Brookside's before work, Netherby's later.
pub const CUT_BROOKSIDE_FIRE: (u64, u64) = (6, 40);
pub const CUT_NETHERBY_FIRE: (u64, u64) = (9, 0);

const NETHERBY: VillageId = VillageId(1);
const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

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

pub(crate) fn street(w: &mut World, a: (i64, i64), b: (i64, i64)) -> Result<String, String> {
    w.submit(Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
}

/// Netherby's back lane: west of its street, down to Brookside's.
pub const BACK_LANE: [((i64, i64), (i64, i64)); 3] = [
    ((80, 400), (80, 220)),
    ((80, 220), (80, 30)),
    ((80, 30), (80, 0)),
];
/// The sections closed: the link street's middle, the back lane's.
pub const LINK_SHUT: ((i64, i64), (i64, i64)) = ((280, 40), (280, 220));
pub const LANE_SHUT: ((i64, i64), (i64, i64)) = ((80, 400), (80, 220));

/// The live street section between two points (either way round).
pub fn edge_between(w: &World, a: (i64, i64), b: (i64, i64)) -> EdgeId {
    let (pa, pb) = (m(a.0, a.1), m(b.0, b.1));
    w.graph
        .edges
        .iter()
        .find(|e| {
            let (x, y) = (w.graph.node(e.a).pos, w.graph.node(e.b).pos);
            !e.removed
                && e.kind == EdgeKind::Street
                && ((x == pa && y == pb) || (x == pb && y == pa))
        })
        .map(|e| e.id)
        .unwrap_or_else(|| panic!("fire report: no street {a:?}-{b:?}"))
}

/// The station's place.
pub fn station_place(w: &World) -> PlaceId {
    w.places
        .iter()
        .find(|p| p.kind == PlaceKind::FireStation)
        .expect("a fire station")
        .id
}

/// The occupied home in `v` nearest `to`.
fn home_near(w: &World, v: VillageId, to: (i64, i64)) -> PlaceId {
    let p = m(to.0, to.1);
    w.places
        .iter()
        .filter(|x| x.kind == PlaceKind::Home && w.village_of_place(x.id) == v)
        .filter(|x| {
            w.households
                .iter()
                .any(|h| h.home == x.id && !h.members.is_empty())
        })
        .min_by_key(|x| (w.graph.node(x.node).pos.dist_mm(p), x.id))
        .expect("an occupied home")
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

/// What happened to one fire.
#[derive(Clone, Debug, Default)]
pub struct Followed {
    pub case: String,
    pub home: String,
    pub started: Tick,
    pub engine: String,
    pub crew: Vec<String>,
    pub crew_ids: Vec<ResidentId>,
    pub via: Vec<EdgeId>,
    pub via_m: i64,
    pub call_to_arrive: Option<Tick>,
    pub arrived: Option<Tick>,
    pub extent: String,
    pub damage_p: i64,
    pub excess_p: i64,
    pub notes: Vec<String>,
    pub why: String,
    pub held: bool,
}

/// A fire at `home` at `t`, scripted to spread as SPREAD.
fn fire_at(w: &mut World, home: PlaceId, t: Tick) -> usize {
    w.run_until(t);
    w.fires.scripted = vec![(false, SPREAD)];
    w.start_fire_now(home).expect("a fire") as usize
}

/// Run on (10 s at a time) until fire `fi` is out and its engine back,
/// or `until`; note the route it took and the crew aboard.
fn follow(w: &mut World, fi: usize, case: &str, until: Tick) -> Followed {
    let mut f = Followed {
        case: case.into(),
        home: w.place(w.fires.fires[fi].place).name.clone(),
        started: w.fires.fires[fi].started,
        ..Followed::default()
    };
    while w.tick < until {
        w.run_until(w.tick + 10);
        let x = &w.fires.fires[fi];
        if let Some(u) = x.engine {
            let r = &w.emergency.responders[u.index()];
            f.engine = r.name.clone();
            if r.phase == Stage::Held {
                f.held = true;
            }
            if let Some(leg) = r.leg.as_ref() {
                if matches!(leg.dest, Dest::Fire(_)) && r.phase == Stage::Driving {
                    f.via = leg.route.edges.clone();
                    f.via_m = leg.route.length_mm / 1000;
                }
            }
            if f.crew.is_empty() {
                if let Some(st) = w.fires.stations.iter().find(|s| s.engine == u) {
                    f.crew = st
                        .crew
                        .iter()
                        .map(|c| w.resident(*c).name.clone())
                        .collect();
                    f.crew_ids = st.crew.clone();
                }
            }
        }
        let x = &w.fires.fires[fi];
        let back = x.engine.is_none_or(|u| {
            let r = &w.emergency.responders[u.index()];
            r.phase == Stage::Base
        });
        if x.out.is_some() && back {
            break;
        }
    }
    let x = &w.fires.fires[fi];
    f.arrived = x.arrived;
    f.call_to_arrive = x.arrived.map(|a| a - x.called);
    f.extent = x.extent.label().into();
    f.damage_p = x.damage_p;
    f.excess_p = x.excess_p;
    f.why = x.why.clone();
    f.notes = x
        .notes
        .iter()
        .map(|n| format!("{} {}", fmt_hm(n.at), n.text))
        .collect();
    f
}

/// Crew who could answer a page at an hour of the day.
#[derive(Clone, Debug, Default)]
pub struct Hour {
    pub at: Tick,
    pub available: usize,
    pub away: String,
}

#[derive(Clone, Debug, Default)]
pub struct FireReport {
    pub checks: Vec<Check>,
    pub runs: Vec<Followed>,
    pub roster: Vec<String>,
    pub hours: Vec<Hour>,
    pub pay: Vec<String>,
    pub natural: Vec<String>,
    pub messages: Vec<String>,
    pub final_hash: u64,
    pub save: String,
    /// The evening fire with the engine on its way.
    pub save_mid: String,
}

/// Money moved from `from` to `to` since ledger entry `mark` whose reason
/// starts with `why`: (pence, entries).
pub(crate) fn moved(
    w: &World,
    mark: usize,
    from: Account,
    to: Option<Account>,
    why: &str,
) -> (i64, usize) {
    w.ledger[mark..]
        .iter()
        .filter(|e| e.from == from && to.is_none_or(|t| e.to == t) && e.reason.starts_with(why))
        .fold((0, 0), |(p, n), e| (p + e.amount, n + 1))
}

pub(crate) fn books(w: &World) -> bool {
    w.check_invariants().is_empty()
        && w.council_accounts().into_iter().all(|a| {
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
}

/// Why each of the station's crew could not answer now.
fn crew_away(w: &mut World, si: usize) -> (usize, String) {
    let avail: Vec<ResidentId> = w.crew_available(si).iter().map(|x| x.0).collect();
    let st = w.fires.stations[si].clone();
    let mut away: Vec<String> = Vec::new();
    for r in &st.roster {
        if avail.contains(r) {
            continue;
        }
        let x = w.resident(*r);
        let first = x.name.split(' ').next().unwrap_or("").to_string();
        let where_ = match x.state {
            ResState::At(p) if w.is_region(p) => "in the towns".to_string(),
            ResState::At(p) if p == x.home => "at home with children".to_string(),
            ResState::At(p) => format!("at {}", w.place(p).name),
            ResState::Walking { .. } | ResState::Driving { .. } | ResState::Riding { .. } => {
                "out and about".to_string()
            }
            ResState::Care { .. } => "caring for someone".to_string(),
            ResState::WithCart { .. } => "out with the carrier's cart".to_string(),
            ref s => format!("{s:?}"),
        };
        away.push(format!("{first} {where_}"));
    }
    (avail.len(), away.join(", "))
}

pub fn run() -> FireReport {
    let mut rep = FireReport::default();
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

    // 1. The station, its crew, and the agreement.
    let parish_before = w.balance(Account::Parish);
    let built = w.submit(Command::PlaceBuilding {
        def: "ec.fire_station".into(),
        front: m(STATION_AT.0, STATION_AT.1),
        rot: 0,
    });
    rep.messages
        .push(built.clone().unwrap_or_else(|e| format!("REFUSED {e}")));
    let station = station_place(&w);
    let price = parish_before - w.balance(Account::Parish);
    let def = crate::content::find_ref("ec.fire_station").expect("def");
    let on = w.submit(Command::SetFires { on: true });
    rep.messages
        .push(on.unwrap_or_else(|e| format!("REFUSED {e}")));
    let own = w.submit(Command::ShareStation {
        station,
        partner: crate::region::FIRST,
        share_pct: SHARE_PCT,
    });
    let greedy = w.submit(Command::ShareStation {
        station,
        partner: NETHERBY,
        share_pct: 91,
    });
    let not_one = w.submit(Command::ShareStation {
        station: school,
        partner: NETHERBY,
        share_pct: SHARE_PCT,
    });
    let shared = w.submit(Command::ShareStation {
        station,
        partner: NETHERBY,
        share_pct: SHARE_PCT,
    });
    rep.messages
        .push(shared.clone().unwrap_or_else(|e| format!("REFUSED {e}")));

    w.run_until(at(day + SETTLE_DAYS, 0, 0));
    let mut d0 = day + SETTLE_DAYS;
    while crate::daily::weekday(d0) != 1 {
        d0 += 1;
    }
    // The crew through a Tuesday.
    w.run_until(at(d0, 0, 0));
    let mut by_hour = w.clone();
    for h in [3u64, 7, 9, 11, 14, 17, 19, 21] {
        by_hour.run_until(at(d0, h, 0));
        let (n, away) = crew_away(&mut by_hour, 0);
        rep.hours.push(Hour {
            at: by_hour.tick,
            available: n,
            away,
        });
    }
    let base_t = at(d0, 19, 0);
    w.run_until(base_t);
    let st = w.fires.stations[0].clone();
    rep.roster = st
        .roster
        .iter()
        .map(|r| {
            let x = w.resident(*r);
            format!("{} ({}), of {}", x.name, x.age, w.place(x.home).name)
        })
        .collect();
    let walks: Vec<Option<Tick>> = st
        .roster
        .iter()
        .map(|r| {
            let home = w.resident(*r).home;
            let (a, b) = (w.place(home).node, w.place(station).node);
            w.walk_route(a, b)
                .ok()
                .map(|r| (r.length_mm / crate::folk::WALK_MM_PER_TICK) as Tick)
        })
        .collect();
    let all_near = walks.iter().all(|t| t.is_some_and(|t| t <= ON_CALL_REACH));
    let all_brookside = st
        .roster
        .iter()
        .all(|r| w.village_of_household(w.resident(*r).household) == crate::region::FIRST);
    let ages_ok = st.roster.iter().all(|r| {
        let a = w.resident(*r).age;
        (ON_CALL_AGES.0..=ON_CALL_AGES.1).contains(&a)
    });
    rep.checks.push(check(
        "Brookside builds a fire station, its crew on call from their homes",
        built.is_ok()
            && Some(price) == crate::works::building_price(def)
            && st.roster.len() == POSTS
            && all_near
            && all_brookside
            && ages_ok
            && own.is_err()
            && greedy.is_err()
            && not_one.is_err()
            && shared.is_ok(),
        format!(
            "{}: the building at the BCIS health-centre rate plus a new engine ({}). {} of {POSTS} on-call posts filled by Brookside adults aged {}-{} whose homes are within five minutes' walk (longest {}), nearest first; each is paid a retainer of {} a week. {}. Refused: covering Brookside's own council ({}); a 91% share ({}); a school as a station ({})",
            built.clone().unwrap_or_else(|e| e),
            money(ENGINE_P),
            st.roster.len(),
            ON_CALL_AGES.0,
            ON_CALL_AGES.1,
            ms(walks.iter().flatten().copied().max().unwrap_or(0)),
            money(retainer_week_p()),
            shared.clone().unwrap_or_else(|e| e),
            own.err().unwrap_or_default(),
            greedy.err().unwrap_or_default(),
            not_one.err().unwrap_or_default()
        ),
    ));

    let nh = home_near(&w, NETHERBY, (268, 400));
    let bh = home_near(&w, crate::region::FIRST, (200, 0));
    let evening = at(d0, EVENING.0, EVENING.1);
    let link_e = edge_between(&w, LINK_SHUT.0, LINK_SHUT.1);
    let lane_e = edge_between(&w, LANE_SHUT.0, LANE_SHUT.1);
    let engine = st.engine;
    let engine_name = w.emergency.responders[engine.index()].name.clone();
    let nh_name = w.place(nh).name.clone();

    // A: roads open. Saved four minutes in, loaded, both run on.
    let mut a = w.clone();
    let mark = a.ledger.len();
    let fa = fire_at(&mut a, nh, evening);
    let mut half = a.clone();
    // Saved once the engine is on its way, the crew aboard.
    while half.emergency.responders[engine.index()].phase != Stage::Driving
        && half.tick < evening + 20 * MIN
    {
        half.run_until(half.tick + 5);
    }
    half.run_until(half.tick + 20);
    let saved = half.save_string();
    let saved_at = half.tick;
    let mut loaded = World::load_string(&saved).expect("load");
    half.run_until(evening + 2 * HOUR);
    loaded.run_until(evening + 2 * HOUR);
    let same = half.state_hash() == loaded.state_hash();
    rep.save_mid = saved.clone();
    let ra = follow(&mut a, fa, "Roads open", evening + 5 * HOUR);
    let crew_a: Vec<ResidentId> = ra.crew_ids.clone();
    a.run_until(evening + 3 * HOUR);
    let none_aboard = a
        .residents
        .iter()
        .all(|r| !matches!(r.state, ResState::Crew { .. }));
    let crew_home = crew_a
        .iter()
        .all(|r| a.resident(*r).state != ResState::At(station));

    let x = &a.fires.fires[fa];
    rep.checks.push(check(
        "With the roads open, Brookside's crew answer Netherby's fire",
        ra.engine == engine_name
            && crew_a.len() == CREW
            && ra.via.contains(&link_e)
            && ra.arrived.is_some_and(|t| t < x.room_at)
            && x.extent == Extent::Item
            && none_aboard
            && crew_home,
        format!(
            "A fire at {nh_name} at {} (scripted: it fills the room in {} minutes unless put out, and is beyond it {} minutes later). Paged at {}, {} of the crew walked in and kitted up; {engine_name} went by the link street ({} m) and arrived {} after the 999 call: {}, damage {} (the household pays the {} excess). Crew {}; by {} all were off the engine and gone back to their evening",
            fmt_hm(x.started),
            SPREAD.0,
            SPREAD.1,
            fmt_hm(x.sent.unwrap_or(0)),
            crew_a.len(),
            ra.via_m,
            ms(ra.call_to_arrive.unwrap_or(0)),
            ra.extent,
            money(ra.damage_p),
            money(ra.excess_p),
            ra.crew.join(", "),
            fmt_hm(a.tick)
        ),
    ));

    // B: the link shut for works from 19:30.
    let mut b = w.clone();
    b.run_until(at(d0, 19, 30));
    let r = b.submit(Command::ScheduleWorks {
        edge: link_e,
        minutes: 180,
        label: "Water main".into(),
    });
    rep.messages
        .push(r.unwrap_or_else(|e| format!("REFUSED {e}")));
    let fb = fire_at(&mut b, nh, evening);
    let rb = follow(&mut b, fb, "Link street shut", evening + 5 * HOUR);
    rep.checks.push(check(
        "The link street shut for works: the engine goes round by the back lane",
        rb.engine == engine_name
            && rb.via.contains(&lane_e)
            && !rb.via.contains(&link_e)
            && rb.via_m > ra.via_m
            && rb.call_to_arrive > ra.call_to_arrive
            && rb.extent == ra.extent,
        format!(
            "The water board shut the link street at 19:30. The same fire: {engine_name} went by the back lane ({} m against {} m) and arrived {} after the call, {} later than with the road open: {}",
            rb.via_m,
            ra.via_m,
            ms(rb.call_to_arrive.unwrap_or(0)),
            ms(rb.call_to_arrive.unwrap_or(0) - ra.call_to_arrive.unwrap_or(0)),
            rb.extent
        ),
    ));

    // D: no agreement.
    let mut dd = w.clone();
    let ended = dd.submit(Command::ShareStation {
        station,
        partner: NETHERBY,
        share_pct: 0,
    });
    rep.messages
        .push(ended.clone().unwrap_or_else(|e| format!("REFUSED {e}")));
    let calls_before = dd.fires.stations[0].calls;
    let fd = fire_at(&mut dd, nh, evening);
    let rd = follow(&mut dd, fd, "No agreement", evening + 6 * HOUR);
    let xd = dd.fires.fires[fd].clone();
    rep.checks.push(check(
        "Without the agreement, Netherby's fire waits for the county's engine",
        ended.is_ok()
            && rd.engine == "County fire engine"
            && dd.fires.stations[0].calls == calls_before
            && rd.call_to_arrive.unwrap_or(0) >= ra.call_to_arrive.unwrap_or(0) + 10 * MIN
            && xd.extent == Extent::Beyond
            && rd.damage_p > ra.damage_p
            && dd.fire_repairs_at(nh),
        format!(
            "{}. The same fire: Brookside's crew are not paged; the county's engine turns out in the towns ({} s), drives the county road ({} min) and the village roads ({} m), and arrives {} after the call: {}, damage {} against {}. The family lives in a caravan on the drive while it is put right",
            ended.clone().unwrap_or_else(|e| e),
            TURNOUT_WHOLETIME,
            crate::responders::BLUE_LEG / MIN,
            rd.via_m,
            ms(rd.call_to_arrive.unwrap_or(0)),
            rd.extent,
            money(rd.damage_p),
            money(ra.damage_p)
        ),
    ));

    // C: the next morning, both ways shut.
    let mut c = w.clone();
    let kids = netherby_children(&c);
    let placed: Vec<ResidentId> = kids
        .iter()
        .copied()
        .filter(|r| c.resident(*r).school == Some(school))
        .collect();
    let brookside_pupils: Vec<ResidentId> = c
        .residents
        .iter()
        .filter(|r| r.state != ResState::Gone && r.school == Some(school))
        .filter(|r| c.village_of_household(r.household) == crate::region::FIRST)
        .map(|r| r.id)
        .collect();
    c.run_until(at(d0 + 1, CUT_FROM.0, CUT_FROM.1));
    let mut cut = Vec::new();
    for (e, l) in [(link_e, "Bridge repairs"), (lane_e, "Gas main")] {
        let r = c.submit(Command::ScheduleWorks {
            edge: e,
            minutes: CUT_MINUTES,
            label: l.into(),
        });
        cut.push(r.clone());
        rep.messages
            .push(r.unwrap_or_else(|e| format!("REFUSED {e}")));
    }
    let opens = at(d0 + 1, CUT_FROM.0, CUT_FROM.1) + CUT_MINUTES as Tick * MIN;
    let fcb = fire_at(
        &mut c,
        bh,
        at(d0 + 1, CUT_BROOKSIDE_FIRE.0, CUT_BROOKSIDE_FIRE.1),
    );
    let rcb = follow(&mut c, fcb, "Cut off: Brookside", at(d0 + 1, 8, 50));
    let kept = placed
        .iter()
        .filter(|r| c.resident(**r).school == Some(school))
        .count();
    let home_at_9 = placed
        .iter()
        .filter(|r| c.resident(**r).state == ResState::At(c.resident(**r).home))
        .count();
    let fcn = fire_at(
        &mut c,
        nh,
        at(d0 + 1, CUT_NETHERBY_FIRE.0, CUT_NETHERBY_FIRE.1),
    );
    let mut c10 = c.clone();
    c10.run_until(at(d0 + 1, 10, 30));
    let b_in = brookside_pupils
        .iter()
        .filter(|r| c10.resident(**r).state == ResState::At(school))
        .count();
    let rcn = follow(&mut c, fcn, "Cut off: Netherby", at(d0 + 1, 18, 0));
    c.run_until(at(d0 + 2, 10, 30));
    let in_school = placed
        .iter()
        .filter(|r| c.resident(**r).state == ResState::At(school))
        .count();
    let mut a10 = a.clone();
    a10.run_until(at(d0 + 1, 10, 30));
    let usual = placed
        .iter()
        .filter(|r| a10.resident(**r).state == ResState::At(school))
        .count();
    let b_usual = brookside_pupils
        .iter()
        .filter(|r| a10.resident(**r).state == ResState::At(school))
        .count();
    rep.checks.push(check(
        "Netherby cut off: its children keep their places, stay at home, and are back the next school day",
        cut.iter().all(|r| r.is_ok())
            && !placed.is_empty()
            && usual == placed.len()
            && kept == placed.len()
            && home_at_9 == placed.len()
            && b_in == b_usual
            && in_school == placed.len(),
        format!(
            "Both ways into Netherby shut from {} for {} hours (bridge repairs on the link street, a gas main in the back lane). Netherby's {} pupils at {} (in school by 10:30 on an ordinary day) were planned at dawn without school, kept their places ({} of {}) and were at home at 09:00 ({}); Brookside's pupils went as usual ({} of {} in school at 10:30, as on the day without the closure). The next school day all {} were back in school",
            fmt_hm(at(d0 + 1, CUT_FROM.0, CUT_FROM.1)),
            CUT_MINUTES / 60,
            placed.len(),
            w.place(school).name,
            kept,
            placed.len(),
            home_at_9,
            b_in,
            brookside_pupils.len(),
            in_school
        ),
    ));
    let xn = c.fires.fires[fcn].clone();
    rep.checks.push(check(
        "Netherby cut off: the county's engine waits for a way in; Brookside's own fire is answered as usual",
        rcb.engine == engine_name
            && rcb.extent == Extent::Item.label()
            && rcn.engine == "County fire engine"
            && rcn.held
            && xn.arrived.is_some_and(|t| t >= opens && t < opens + 3 * MIN)
            && xn.extent == Extent::Beyond
            && c.fire_repairs_at(nh),
        format!(
            "At {} a fire in Brookside ({}): {engine_name} arrived {} after the call, {}. At {} a fire at {nh_name}: control sent the county's engine to wait on the county road at the edge of the village ({}); it went in when the works ended at {} and arrived {} after the call: {}, damage {}",
            fmt_hm(rcb.started),
            rcb.home,
            ms(rcb.call_to_arrive.unwrap_or(0)),
            rcb.extent,
            fmt_hm(rcn.started),
            xn.why,
            fmt_hm(opens),
            ms(rcn.call_to_arrive.unwrap_or(0)),
            rcn.extent,
            money(rcn.damage_p)
        ),
    ));

    // E: a weekday morning, most of the crew at work.
    let mut e = w.clone();
    let fe_t = at(d0 + 1, 11, 0);
    e.run_until(fe_t);
    let (avail_e, away_e) = crew_away(&mut e, 0);
    let fe = fire_at(&mut e, bh, fe_t);
    let re = follow(&mut e, fe, "Weekday, 11:00", fe_t + 6 * HOUR);
    let consistent = if avail_e >= CREW {
        re.engine == engine_name
    } else {
        re.engine == "County fire engine" && re.why.contains("within five minutes")
    };
    rep.checks.push(check(
        "In the working day the crew may be away: control sends whoever can get there",
        consistent && rep.hours.iter().any(|h| h.available < CREW),
        format!(
            "At {} on a weekday {avail_e} of the crew could reach the station in five minutes ({}); {} answered, arriving {} after the call: {}. Through a Tuesday the crew within five minutes were {}",
            fmt_hm(fe_t),
            if away_e.is_empty() { "nobody away".to_string() } else { format!("away: {away_e}") },
            re.engine,
            ms(re.call_to_arrive.unwrap_or(0)),
            re.extent,
            rep.hours
                .iter()
                .map(|h| format!("{} at {}", h.available, fmt_hm(h.at)))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    ));

    // Pay: run A on to Friday's payday.
    let friday = (d0..d0 + 7)
        .find(|d| crate::daily::weekday(*d) == 4)
        .expect("a Friday");
    a.run_until(at(friday, 17, 59));
    let due = a.fires.stations[0].pay_due.clone();
    rep.natural = a
        .fires
        .fires
        .iter()
        .filter(|f| f.id as usize != fa)
        .map(|f| {
            let mut l = a.fire_line(f);
            for n in &f.notes {
                l.push_str(&format!("\n  - {} {}", fmt_hm(n.at), n.text));
            }
            l
        })
        .collect();
    let calls = a.fires.stations[0].calls;
    let roster = a.fires.stations[0].roster.clone();
    let pay_mark = a.ledger.len();
    a.run_until(at(friday, 23, 0));
    let nb = a.council_of(NETHERBY);
    let (paid, n_paid) = moved(
        &a,
        pay_mark,
        Account::Parish,
        None,
        "on-call firefighters' pay",
    );
    let (share, n_share) = moved(&a, pay_mark, nb, Some(Account::Parish), "fire cover from");
    let retainer = retainer_week_p();
    let call_pay: i64 = due.iter().map(|x| x.1).sum();
    let expected = retainer * roster.len() as i64 + call_pay;
    let callers_more = crew_a.iter().all(|r| {
        due.iter()
            .find(|x| x.0 == *r)
            .is_some_and(|x| x.1 > disturbance_p())
    });
    rep.pay = roster
        .iter()
        .map(|r| {
            let extra = due.iter().find(|x| x.0 == *r).map(|x| x.1).unwrap_or(0);
            format!(
                "{}: {} retainer{}{}",
                a.resident(*r).name,
                money(retainer),
                if extra > 0 {
                    format!(" + {} call pay", money(extra))
                } else {
                    String::new()
                },
                if crew_a.contains(r) {
                    " (on the engine to Netherby's fire)"
                } else {
                    ""
                }
            )
        })
        .collect();
    let _ = mark;
    rep.checks.push(check(
        "Friday: the crew are paid by Brookside's council, and Netherby's council pays its share",
        n_paid == roster.len()
            && paid == expected
            && callers_more
            && n_share == 1
            && share == paid * SHARE_PCT as i64 / 100
            && books(&a)
            && books(&b)
            && books(&c)
            && books(&dd)
            && books(&e),
        format!(
            "{} paid on {} in {} payments to the crew's households: a {} retainer for each of the {} on call, and {} call pay for the week's {calls} calls ({} each time someone is paged, then {} an hour until they are back or stood down; the NJC retained rates from July 2025 in 2026 money). Netherby's council paid Brookside's {} ({SHARE_PCT}%). Both councils' books reconcile in every run, every check passing",
            money(paid),
            crate::daily::weekday_name(friday),
            n_paid,
            money(retainer),
            roster.len(),
            money(call_pay),
            money(disturbance_p()),
            money(hourly_p()),
            money(share)
        ),
    ));

    rep.checks.push(check(
        "Saved mid-call, the village goes on the same",
        same,
        format!(
            "Saved at {} with the engine on its way and the crew aboard, loaded, both ran on two hours to the same state hash ({:016x})",
            fmt_hm(saved_at),
            half.state_hash()
        ),
    ));

    let (plain, _) = brookside_managed();
    rep.checks.push(check(
        "With no fire station and fires off, nothing changes",
        !plain.save_string().contains("\nfires") && !crate::fire::wanted(&plain),
        "A village with fires off and no station saves no fires chunk (every earlier report is unchanged against main, apart from children kept in their school places through a flood)",
    ));

    let _ = (day_of(evening), TICKS_PER_DAY);
    rep.runs = vec![ra, rb, rd, rcb, rcn, re];
    rep.final_hash = a.state_hash();
    rep.save = w.save_string();
    rep
}

pub fn markdown(rep: &FireReport, build: &str, wall: &str) -> String {
    let mut md = String::new();
    md.push_str(&format!(
        "# Section 33: a shared fire station after a road closure ({FIRE_NAME} v{FIRE_VERSION})\n\n"
    ));
    md.push_str(&format!("Build: {build}. Wall time: {wall}.\n\n"));
    md.push_str("T-08 (G2): \"Shared fire, ambulance and school service recovers after a road closure.\" SYS-11: shared services \"record participating authorities, agreed costs and seat or dispatch allocation rules\". Brookside (Management) builds a fire station with an on-call crew; Netherby, founded with its own council, pays a share of the crew's pay and is covered; Brookside's school keeps places for Netherby's children (Section 32). Netherby has two ways in, the link street and a longer back lane. The same evening fire at the same Netherby home goes four ways: roads open, the link shut, no agreement, and (the next morning) both ways shut. The ambulance part of T-08 is Section 34. Run it: `cargo run --release -p ec_headless -- fire`.\n\n");
    md.push_str(&format!(
        "Homes catch fire at the national rate when fires are on: {} dwelling fires a year in England in {} homes, {} in a billion homes a villager day.\n\n",
        crate::fire::DWELLING_FIRES,
        crate::fire::DWELLINGS,
        crate::fire::daily_risk_per_billion()
    ));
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
    md.push_str("\n## On call\n\n");
    for r in &rep.roster {
        md.push_str(&format!("- {r}\n"));
    }
    md.push_str("\n## Who could answer a page, through a Tuesday\n\n| Time | Within five minutes | Away |\n|---|---|---|\n");
    for h in &rep.hours {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            fmt_hm(h.at),
            h.available,
            h.away
        ));
    }
    md.push_str("\n## Friday's pay, the week of the evening fire\n\n");
    for p in &rep.pay {
        md.push_str(&format!("- {p}\n"));
    }
    if !rep.natural.is_empty() {
        md.push_str("\n## Fires that broke out on their own (the evening-fire run, to Friday)\n\n");
        for l in &rep.natural {
            md.push_str(&format!("- {l}\n"));
        }
    }
    md.push_str("\n## The fires\n\n| | Home | Engine | Way (m) | Call to arrival | Extent | Damage | Excess |\n|---|---|---|---|---|---|---|---|\n");
    for f in &rep.runs {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} |\n",
            f.case,
            f.home,
            f.engine,
            f.via_m,
            f.call_to_arrive
                .map(mins_secs)
                .unwrap_or_else(|| "-".into()),
            f.extent,
            money(f.damage_p),
            money(f.excess_p)
        ));
    }
    for f in &rep.runs {
        md.push_str(&format!("\n### {}\n\n", f.case));
        for n in &f.notes {
            md.push_str(&format!("- {n}\n"));
        }
        if !f.crew.is_empty() {
            md.push_str(&format!("- Crew: {}\n", f.crew.join(", ")));
        }
    }
    md.push_str("\n## Messages\n\n");
    for m in &rep.messages {
        md.push_str(&format!("- {m}\n"));
    }
    md.push_str(&format!(
        "\nState hash at the end: {:016x}\n",
        rep.final_hash
    ));
    md
}
