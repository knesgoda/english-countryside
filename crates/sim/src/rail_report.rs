//! Section 35: a commuter train between two villages (SYS-10 rail; T-06).
//!
//! Brookside in Management, its newcomers stopped. Thornley is founded
//! 2.4 km west with its own council and joined to Brookside by a lane;
//! each village gets a station on a street of its own. The branch line is
//! built from the main line at the map's edge (refused across a lane or
//! under a house on the level; a footpath goes over it on a bridge), and
//! the train company starts running when the first station is served.
//! A joiner and his apprentice in Thornley work at Brookside's new
//! workshop; two Thornley neighbours with no car take posts in the towns.
//! Then their ordinary days by train, a cancelled train, a full one, a
//! train short of a car, a save on board, and four natural weeks.

use crate::acceptance::Check;
use crate::geo::EdgeKind;
use crate::model::*;
use crate::rail::*;
use crate::region::FIRST;
use crate::settlement::MemberSpec;
use crate::villages_report::brookside_managed;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_clock as fmt_hm, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};

pub const RAIL_NAME: &str = "g2-commuter-train";
pub const RAIL_VERSION: u32 = 1;

/// Thornley's centre (metres), west of Brookside along the lane.
pub const THORNLEY: (i64, i64) = (-2250, -100);
/// Its street, and the lane from Brookside's Bridge Lane to it.
pub const LANE_FROM: (i64, i64) = (-330, 0);
pub const LANE_TO: (i64, i64) = (-2100, 0);
pub const STREET_Y: i64 = -100;
pub const STREET_WEST: i64 = -2400;
/// The railway's level, south of both villages.
pub const LINE_Y: i64 = -230;
pub const LINE_WEST: i64 = -2500;
/// Station fronts (rot 2: the platform lies south of the front) and the
/// ends of their approach streets.
pub const BROOKSIDE_STATION: (i64, i64) = (40, -220);
pub const BROOKSIDE_APPROACH: ((i64, i64), (i64, i64)) = ((20, -80), (20, -215));
pub const THORNLEY_STATION: (i64, i64) = (-2380, -220);
pub const THORNLEY_APPROACH: ((i64, i64), (i64, i64)) = ((-2400, -100), (-2400, -215));
/// Brookside's new workshop, beside the station approach (rot 3: it lies
/// east of its front).
pub const WORKSHOP: (i64, i64) = (26, -150);
/// Where a footpath from the lane goes over the railway.
pub const FOOTPATH_X: i64 = -1000;
/// Savings the two neighbours bring: enough for a week of fares, not a car.
pub const NEIGHBOUR_SAVINGS_P: i64 = 15_000;

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;
const THORNLEY_V: VillageId = VillageId(1);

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

fn said(r: Result<String, String>) -> String {
    r.unwrap_or_else(|e| format!("REFUSED {e}"))
}

fn street(w: &mut World, a: (i64, i64), b: (i64, i64)) -> Result<String, String> {
    w.submit(Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
}

fn place(w: &mut World, def: &str, at: (i64, i64), rot: u32) -> Result<PlaceId, String> {
    w.submit(Command::PlaceBuilding {
        def: def.into(),
        front: m(at.0, at.1),
        rot,
    })?;
    let b = BuildingId(w.buildings.len() as u32 - 1);
    Ok(w.places.iter().find(|p| p.building == b).unwrap().id)
}

fn one(given: &str, age: u32, job: Option<&str>) -> MemberSpec {
    MemberSpec {
        given: given.into(),
        age,
        job: job.map(str::to_string),
        sociable: Some(0),
    }
}

fn savings(w: &mut World, h: HouseholdId, p: i64) {
    w.households[h.index()].cash_p += p;
    w.ledger.push(LedgerEntry {
        tick: w.tick,
        ledger: Ledger::Money,
        from: Account::External,
        to: Account::Household(h),
        amount: p,
        reason: "savings brought from the region".into(),
        reference: None,
    });
}

/// The world as built, and who is who.
#[derive(Clone)]
pub struct Fixture {
    pub w: World,
    /// The first day after it is built (a Monday).
    pub day: u64,
    pub brookside_station: PlaceId,
    pub thornley_station: PlaceId,
    pub workshop: PlaceId,
    /// The joiner and his apprentice (Thornley to Brookside).
    pub joiners: Vec<ResidentId>,
    /// The two neighbours with posts in the towns.
    pub townsfolk: Vec<ResidentId>,
    pub messages: Vec<String>,
    /// What building the line was refused, and the bridge allowed.
    pub refusals: Vec<String>,
    pub bridge: String,
    /// Was the service running before the line reached a station, and
    /// after?
    pub running_before: bool,
    pub running_after: bool,
}

/// Railway sections, east to west, each under a kilometre.
pub const SECTIONS: [i64; 4] = [-500, -1400, -2300, LINE_WEST];

pub fn build() -> Fixture {
    let (mut w, day0) = brookside_managed();
    let mut msgs = Vec::new();
    msgs.push(said(w.submit(Command::SetSettlement {
        enabled: false,
        max_households: 0,
    })));
    msgs.push(said(w.submit(Command::FoundVillage {
        name: "Thornley".into(),
        centre: m(THORNLEY.0, THORNLEY.1),
        own_council: true,
    })));
    msgs.push(said(w.submit(Command::RenameVillage {
        village: FIRST,
        name: "Brookside".into(),
    })));
    // The lane, in sections of 295 m at most.
    let mut x = LANE_FROM.0;
    while x > LANE_TO.0 {
        let nx = (x - 295).max(LANE_TO.0);
        msgs.push(said(street(&mut w, (x, 0), (nx, 0))));
        x = nx;
    }
    msgs.push(said(street(&mut w, LANE_TO, (LANE_TO.0, STREET_Y))));
    msgs.push(said(street(
        &mut w,
        (LANE_TO.0, STREET_Y),
        (-2250, STREET_Y),
    )));
    msgs.push(said(street(
        &mut w,
        (-2250, STREET_Y),
        (STREET_WEST, STREET_Y),
    )));
    // Thornley's homes, both sides of its street.
    let mut bad = Vec::new();
    for (side_y, rot) in [(STREET_Y + 6, 0u32), (STREET_Y - 6, 2u32)] {
        let mut x = LANE_TO.0 - 12;
        let mut i = 0;
        loop {
            let (def, wid) = if i % 3 == 0 {
                ("ec.cottage", 8)
            } else {
                ("ec.terrace_pair", 12)
            };
            if x - wid < STREET_WEST + 12 {
                break;
            }
            if let Err(e) = place(&mut w, def, (x - wid / 2, side_y), rot) {
                bad.push(format!("{def} at {}: {e}", x - wid / 2));
            }
            x -= wid + 3;
            i += 1;
        }
    }
    msgs.extend(bad.into_iter().map(|b| format!("REFUSED {b}")));
    // Each village's station street and station.
    let (a, b) = BROOKSIDE_APPROACH;
    msgs.push(said(street(&mut w, a, b)));
    let (a, b) = THORNLEY_APPROACH;
    msgs.push(said(street(&mut w, a, b)));
    let brookside_station =
        place(&mut w, "ec.station", BROOKSIDE_STATION, 2).expect("Brookside station");
    let thornley_station =
        place(&mut w, "ec.station", THORNLEY_STATION, 2).expect("Thornley station");
    let workshop = place(&mut w, "ec.workshop", WORKSHOP, 3).expect("the workshop");
    // The line: refused across the lane and under a cottage on the level,
    // then built.
    let running_before = w.rail.running;
    let mut refusals = Vec::new();
    let first = w.submit(Command::BuildRailway {
        to: m(SECTIONS[0], LINE_Y),
        bend: None,
        raised: false,
    });
    msgs.push(said(first));
    let running_after = w.rail.running;
    refusals.push(said(w.submit(Command::BuildRailway {
        to: m(-900, 60),
        bend: None,
        raised: false,
    })));
    refusals.push(said(w.submit(Command::PlaceBuilding {
        def: "ec.cottage".into(),
        front: m(-2, LINE_Y + 4),
        rot: 2,
    })));
    for x in &SECTIONS[1..] {
        msgs.push(said(w.submit(Command::BuildRailway {
            to: m(*x, LINE_Y),
            bend: None,
            raised: false,
        })));
    }
    // A footpath south from the lane to the railway, which it must cross
    // on a bridge.
    msgs.push(said(w.submit(Command::BuildRoad {
        a: m(FOOTPATH_X, 0),
        b: m(FOOTPATH_X, -200),
        kind: EdgeKind::Footpath,
        bend: None,
        raised: false,
    })));
    refusals.push(said(w.submit(Command::BuildRoad {
        a: m(FOOTPATH_X, -200),
        b: m(FOOTPATH_X, -262),
        kind: EdgeKind::Footpath,
        bend: None,
        raised: false,
    })));
    let bridge = said(w.submit(Command::BuildRoad {
        a: m(FOOTPATH_X, -200),
        b: m(FOOTPATH_X, -262),
        kind: EdgeKind::Footpath,
        bend: None,
        raised: true,
    }));
    // The people.
    let homes: Vec<PlaceId> = w
        .places
        .iter()
        .filter(|p| p.kind == PlaceKind::Home && w.village_of_place(p.id) == THORNLEY_V)
        .map(|p| p.id)
        .collect();
    let first_id = w.residents.len() as u32;
    msgs.push(said(w.submit(Command::InviteHousehold {
        home: homes[0],
        surname: "Hale".into(),
        members: vec![
            one("Tom", 44, Some("Joiner")),
            one("Sam", 19, Some("Apprentice joiner")),
        ],
        kin: None,
    })));
    let joiners = vec![ResidentId(first_id), ResidentId(first_id + 1)];
    let mut townsfolk = Vec::new();
    for (k, (surname, given)) in [("Pryor", "Ruth"), ("Dunn", "Owen")].iter().enumerate() {
        let id = w.residents.len() as u32;
        msgs.push(said(w.submit(Command::InviteHousehold {
            home: homes[2 + 2 * k],
            surname: (*surname).into(),
            members: vec![one(given, 33 + 4 * k as u32, None)],
            kin: None,
        })));
        let rid = ResidentId(id);
        let h = w.resident(rid).household;
        savings(&mut w, h, NEIGHBOUR_SAVINGS_P);
        townsfolk.push(rid);
    }
    // Settle in to a Monday.
    let mut day = day0 + 2;
    while crate::daily::weekday(day) != 0 {
        day += 1;
    }
    w.run_until(at(day, 0, 0));
    Fixture {
        w,
        day,
        brookside_station,
        thornley_station,
        workshop,
        joiners,
        townsfolk,
        messages: msgs,
        refusals,
        bridge,
        running_before,
        running_after,
    }
}

// ------------------------------------------------------------ the report

pub struct RailReport {
    pub checks: Vec<Check>,
    pub line: Vec<String>,
    pub timetable: Vec<String>,
    pub days: Vec<String>,
    pub cancelled: Vec<String>,
    pub full: Vec<String>,
    pub short: Vec<String>,
    pub natural: Vec<String>,
    pub messages: Vec<String>,
    pub final_hash: u64,
    /// Monday morning: people on Brookside's platform, the 06:10 due.
    pub save_platform: String,
    /// Monday morning: the apprentice on the train at Thornley.
    pub save_on_board: String,
}

fn name(w: &World, r: ResidentId) -> String {
    w.resident(r).name.clone()
}

fn first(w: &World, r: ResidentId) -> String {
    name(w, r).split(' ').next().unwrap_or("").to_string()
}

fn place_name(w: &World, p: PlaceId) -> String {
    if w.is_region(p) {
        "the towns".into()
    } else {
        w.place(p).name.clone()
    }
}

/// What someone is doing, in a few words.
fn doing(w: &World, r: ResidentId) -> String {
    match &w.resident(r).state {
        ResState::At(p) => format!("at {}", place_name(w, *p)),
        ResState::Walking(t) => format!("walking to {}", place_name(w, t.to)),
        ResState::Train { run, to, .. } => {
            let leaves = w
                .rail
                .runs
                .iter()
                .find(|x| x.id == *run)
                .map(|x| fmt_hm(x.leaves))
                .unwrap_or_default();
            format!("on the {leaves} train to {}", place_name(w, *to))
        }
        s => format!("{s:?}"),
    }
}

/// Run to `until` a minute at a time, noting each change in what the
/// followed people are doing (with their note), and the first broken
/// check.
fn follow(w: &mut World, until: Tick, who: &[ResidentId], notes: &mut Vec<String>) -> Vec<String> {
    let mut last: Vec<String> = who.iter().map(|r| doing(w, *r)).collect();
    let mut bad = Vec::new();
    while w.tick < until {
        let t = (w.tick + MIN).min(until);
        w.run_until(t);
        for (k, r) in who.iter().enumerate() {
            let now = doing(w, *r);
            if now != last[k] {
                let note = &w.resident(*r).last_note;
                notes.push(format!(
                    "{} {}: {now} ({note})",
                    fmt_hm(w.tick),
                    first(w, *r)
                ));
                last[k] = now;
            }
        }
        if bad.is_empty() {
            bad = w.check_invariants();
        }
    }
    bad
}

/// Train fares a household paid between two times.
fn fares(w: &World, h: HouseholdId, from: Tick, to: Tick) -> (i64, usize) {
    let v: Vec<i64> = w
        .ledger
        .iter()
        .filter(|e| {
            e.reason == "train fare"
                && e.from == Account::Household(h)
                && e.tick >= from
                && e.tick < to
        })
        .map(|e| e.amount)
        .collect();
    (v.iter().sum(), v.len())
}

fn boarded_by_train(notes: &[String], who: &str) -> bool {
    notes
        .iter()
        .any(|n| n.contains(&format!(" {who}: on the ")) && n.contains(" train to "))
}

pub fn run() -> RailReport {
    let f = build();
    let d0 = f.day;
    let mut rep = RailReport {
        checks: vec![],
        line: vec![],
        timetable: vec![],
        days: vec![],
        cancelled: vec![],
        full: vec![],
        short: vec![],
        natural: vec![],
        messages: f.messages.clone(),
        final_hash: 0,
        save_platform: String::new(),
        save_on_board: String::new(),
    };
    let w0 = f.w.clone();
    let times = w0.rail_times();
    let (sam, tom) = (f.joiners[1], f.joiners[0]);
    let (ruth, owen) = (f.townsfolk[0], f.townsfolk[1]);
    let everyone = [tom, sam, ruth, owen];

    // ---------------------------------------------------------- the line
    let built: Vec<&String> = f
        .messages
        .iter()
        .filter(|m| m.starts_with("railway built"))
        .collect();
    rep.line = built.iter().map(|m| m.to_string()).collect();
    rep.line.push(format!("Refused: {}", f.refusals[0]));
    rep.line.push(format!("Refused: {}", f.refusals[1]));
    rep.line.push(format!("Refused: {}", f.refusals[2]));
    rep.line.push(format!("Footbridge: {}", f.bridge));
    rep.checks.push(check(
        "The branch line is built from the main line a section at a time, and is refused across a lane or under a house",
        built.len() == SECTIONS.len()
            && times.length() == (400 - LINE_WEST) * 1000
            && f.refusals[0].contains("on the level")
            && f.refusals[1].contains("would stand on the railway"),
        format!(
            "{} sections, {} m from the main line at the map's edge to the end of the line; across the lane: \"{}\"; a cottage on it: \"{}\"",
            built.len(),
            times.length() / 1000,
            f.refusals[0],
            f.refusals[1]
        ),
    ));
    rep.checks.push(check(
        "A footpath crosses the railway on a bridge, never on the level",
        f.refusals[2].contains("build a bridge") && f.bridge.starts_with("built"),
        format!(
            "On the level: \"{}\". On a bridge: \"{}\"",
            f.refusals[2], f.bridge
        ),
    ));
    rep.checks.push(check(
        "The train company starts running trains when the line reaches the first station",
        !f.running_before && f.running_after && built[0].contains("starts running trains"),
        format!(
            "Before the line: running {}; after its first section, which passes Brookside's platform: running {} (\"{}\")",
            f.running_before, f.running_after, built[0]
        ),
    ));

    // ---------------------------------------------------------- timetable
    let deps = w0.rail_departures(at(d0, 0, 0));
    let mut tt_ok = times.calls.len() == 3
        && times.calls[0].1 == Half::Out
        && times.calls[1].1 == Half::End
        && times.calls[2].1 == Half::In
        && times.calls[0].0 == f.brookside_station
        && times.calls[1].0 == f.thornley_station;
    for l in deps.iter().take(3) {
        let c: Vec<String> = times
            .calls
            .iter()
            .map(|c| {
                let what = match c.1 {
                    Half::Out => "",
                    Half::End => " (the end of the line; changes ends in 4 minutes)",
                    Half::In => " (back towards the towns)",
                };
                format!("{} {}{what}", place_name(&w0, c.0), fmt_hm(l + c.3))
            })
            .collect();
        rep.timetable.push(format!(
            "{} from the towns: {}; back in the towns {}",
            fmt_hm(*l),
            c.join(", "),
            fmt_hm(l + times.back)
        ));
    }
    let mon = deps.iter().filter(|l| **l < at(d0 + 1, 0, 0)).count();
    let sun = w0
        .rail_departures(at(d0 + 6, 0, 0))
        .iter()
        .filter(|l| **l < at(d0 + 7, 0, 0))
        .count();
    tt_ok &= mon == 16 && sun == 10;
    rep.timetable.push(format!(
        "{mon} trains a weekday (06:10 to 21:10 from the towns), {sun} on Sunday (09:10 to 18:10); fare {} (children half, under-fives free); {} places a train ({} seats and {} standing a car, two cars)",
        money(FARE_P),
        CARS * (SEATS_PER_CAR + STANDING_PER_CAR),
        SEATS_PER_CAR,
        STANDING_PER_CAR
    ));
    rep.checks.push(check(
        "Each hourly train calls at Brookside, then Thornley at the end of the line, then Brookside again",
        tt_ok,
        rep.timetable[0].clone(),
    ));

    // ---------------------------------------------------------- two days
    let mut w = w0.clone();
    let mut notes = Vec::new();
    // Monday morning: people on Brookside's platform before the first train.
    let first_in = deps[0] + times.calls[2].3;
    let bad1 = follow(&mut w, first_in - 10, &everyone, &mut notes);
    rep.save_platform = w.save_string();
    let mut bad2 = follow(&mut w, first_in + DWELL + 2, &everyone, &mut notes);
    let on_platform: Vec<ResidentId> = w
        .rail
        .runs
        .iter()
        .filter(|r| r.leaves == deps[0])
        .flat_map(|r| r.riders.iter())
        .filter(|x| x.from == f.brookside_station)
        .map(|x| x.who)
        .collect();
    bad2.extend(follow(&mut w, at(d0, 7, 30), &everyone, &mut notes));
    // Sam aboard at Thornley: a save, loaded and run on, matches.
    let sam_on = matches!(w.resident(sam).state, ResState::Train { .. });
    rep.save_on_board = w.save_string();
    let mut loaded = World::load_string(&rep.save_on_board).expect("load the save on board");
    let same_at_once = loaded.state_hash() == w.state_hash();
    // Where he is is where the train is, second by second.
    let mut with_train = 0;
    let mut apart = Vec::new();
    let mut a = w.clone();
    while matches!(a.resident(sam).state, ResState::Train { .. }) && a.tick < at(d0, 8, 0) {
        if let ResState::Train { run, .. } = a.resident(sam).state {
            if let Some(p) = a.train_pos_at(run, a.tick) {
                with_train += 1;
                if a.resident_pos_at(sam, a.tick) != p {
                    apart.push(fmt_hm(a.tick));
                }
            }
        }
        let t = a.tick + 1;
        a.run_until(t);
    }
    let bad3 = follow(&mut w, at(d0, 9, 0), &everyone, &mut notes);
    loaded.run_until(at(d0, 9, 0));
    let same_later = loaded.state_hash() == w.state_hash();
    let has_chunk = rep.save_on_board.contains("\nrail ");
    let sam_h = w.resident(sam).household;
    let (sam_paid, sam_n) = fares(&w, sam_h, at(d0, 7, 0), at(d0, 8, 0));
    let sam_late = w.resident(sam).today.late;
    let sam_at_work = w.resident(sam).state == ResState::At(f.workshop);
    // Brookside's commuters without a car of their own on the morning
    // trains.
    let brookside_riders: Vec<ResidentId> = w
        .residents
        .iter()
        .filter(|r| {
            w.village_of_place(r.home) == FIRST
                && r.job.is_some_and(|j| w.is_regional_job(j))
                && w.rides_bus(r.id)
        })
        .map(|r| r.id)
        .collect();
    let bad4 = follow(&mut w, at(d0 + 1, 0, 0), &everyone, &mut notes);
    let tom_walked = notes
        .iter()
        .any(|n| n.contains(" Tom: walking to Joiner's workshop"));
    let tom_trains = boarded_by_train(&notes, "Tom");
    let monday: Vec<String> = std::mem::take(&mut notes);
    let tue0 = w.clone();
    let mut bad5 = follow(&mut w, at(d0 + 1, 10, 0), &everyone, &mut notes);
    let late_normal: Vec<ResidentId> = w
        .residents
        .iter()
        .filter(|r| r.today.late && w.rides_bus(r.id))
        .map(|r| r.id)
        .collect();
    bad5.extend(follow(&mut w, at(d0 + 2, 0, 0), &everyone, &mut notes));
    let tuesday: Vec<String> = std::mem::take(&mut notes);
    let ruth_ok = boarded_by_train(&tuesday, "Ruth")
        && tuesday.iter().any(|n| n.contains(" Ruth: at the towns"));
    let owen_ok = boarded_by_train(&tuesday, "Owen")
        && tuesday.iter().any(|n| n.contains(" Owen: at the towns"));
    let (ruth_paid, ruth_n) = fares(
        &w,
        w.resident(ruth).household,
        at(d0 + 1, 0, 0),
        at(d0 + 2, 0, 0),
    );
    let broke: Vec<String> = [bad1, bad2, bad3, bad4, bad5].concat();
    rep.days.push("### Monday".into());
    rep.days.extend(monday.iter().cloned());
    rep.days.push("### Tuesday".into());
    rep.days.extend(tuesday.iter().cloned());
    rep.checks.push(check(
        "The apprentice goes to work in Brookside by train: on the platform, aboard, off and on time, paying his fare",
        boarded_by_train(&monday, "Sam") && sam_at_work && !sam_late && sam_paid == FARE_P && sam_n == 1,
        format!(
            "{}; at work by 09:00 {sam_at_work}, late {sam_late}; fare paid {} ({sam_n} fare)",
            monday
                .iter()
                .filter(|n| n.contains(" Sam: ") && n.as_str() < "08:00")
                .cloned()
                .collect::<Vec<_>>()
                .join("; "),
            money(sam_paid)
        ),
    ));
    rep.checks.push(check(
        "His father walks: the hourly train would get him to his 08:30 start 54 minutes early",
        tom_walked && !tom_trains,
        monday
            .iter()
            .filter(|n| n.contains(" Tom: ") && n.as_str() < "09:00")
            .cloned()
            .collect::<Vec<_>>()
            .join("; "),
    ));
    rep.checks.push(check(
        "Two Thornley neighbours with no car take posts in the towns and go by train, there and back",
        ruth_ok && owen_ok && ruth_paid == 2 * FARE_P && ruth_n == 2,
        format!(
            "{}; Ruth paid {} in fares on Tuesday ({ruth_n} fares)",
            tuesday
                .iter()
                .filter(|n| n.contains(" Ruth: ") || n.contains(" Owen: "))
                .take(8)
                .cloned()
                .collect::<Vec<_>>()
                .join("; "),
            money(ruth_paid)
        ),
    ));
    rep.checks.push(check(
        "Brookside's commuters without a car of their own take the train to the towns",
        !brookside_riders.is_empty() && on_platform.iter().all(|r| brookside_riders.contains(r)) && !on_platform.is_empty(),
        format!(
            "{} of Brookside's commuters to the towns have no car of their own; {} board the first train at Brookside on Monday: {}",
            brookside_riders.len(),
            on_platform.len(),
            on_platform.iter().map(|r| name(&w0, *r)).collect::<Vec<_>>().join(", ")
        ),
    ));
    rep.checks.push(check(
        "Someone on a train is where the train is, every second, and a save made aboard loads the same",
        sam_on && with_train > 0 && apart.is_empty() && same_at_once && same_later && has_chunk,
        format!(
            "Saved at 07:30 Monday with Sam aboard at Thornley ({sam_on}); {with_train} seconds on the map with the train, {} apart; same hash on loading {same_at_once} and at 09:00 {same_later}; the save has a rail chunk {has_chunk}",
            apart.len()
        ),
    ));
    rep.checks.push(check(
        "Two days of trains with every check holding every minute",
        broke.is_empty(),
        if broke.is_empty() {
            format!(
                "{} trains ran by Tuesday night, {} journeys",
                w.rail.stats.runs, w.rail.stats.boardings
            )
        } else {
            broke.join("; ")
        },
    ));

    // ---------------------------------------------------------- cancelled
    let mut c = tue0.clone();
    let (am, pm) = (at(d0 + 1, 7, 10), at(d0 + 1, 16, 10));
    for l in [am, pm] {
        rep.messages.push(said(c.submit(Command::DisruptTrain {
            leaves: l,
            cancel: true,
        })));
    }
    let mut cn = Vec::new();
    let mut badc = follow(&mut c, at(d0 + 1, 10, 0), &everyone, &mut cn);
    let late_cancel: Vec<ResidentId> = c
        .residents
        .iter()
        .filter(|r| r.today.late && c.rides_bus(r.id))
        .map(|r| r.id)
        .collect();
    let sam_late_c = c.resident(sam).today.late;
    let ruth_late_c = c.resident(ruth).today.late;
    let waited0 = c.rail.stats.waited_on;
    badc.extend(follow(&mut c, at(d0 + 2, 0, 0), &everyone, &mut cn));
    let gone: Vec<&crate::rail::TrainRun> = c
        .rail
        .past
        .iter()
        .filter(|r| r.leaves == am || r.leaves == pm)
        .collect();
    let empty = gone.len() == 2
        && gone
            .iter()
            .all(|r| !r.ran() && r.boarded == 0 && r.riders.is_empty());
    let sam_walked = cn
        .iter()
        .any(|n| n.starts_with("07:") && n.contains(" Sam: walking to Joiner's workshop"));
    let ruth_next = cn
        .iter()
        .any(|n| n.contains(" Ruth: on the 08:10 train to the towns"));
    let ruth_eve = cn
        .iter()
        .any(|n| n.contains(" Ruth: ") && n.contains("the 16:10 train was cancelled"))
        || c.residents[ruth.index()]
            .exceptions
            .iter()
            .any(|e| e.1.contains("the 16:10 train was cancelled"));
    let ruth_home = cn
        .iter()
        .any(|n| n.contains(" Ruth: on the 17:10 train to Brookside station"));
    rep.cancelled = cn.clone();
    rep.cancelled.insert(
        0,
        format!(
            "Tuesday's 07:10 and 16:10 from the towns cancelled at short notice (known when each is due to leave the towns). Late for work by 10:00: {} who go by train on an ordinary Tuesday, {} on this one",
            late_normal.len(),
            late_cancel.len()
        ),
    );
    rep.checks.push(check(
        "A cancelled train carries nobody, and those who meant to take it decide again",
        empty && sam_walked && !sam_late_c && ruth_next && ruth_late_c && badc.is_empty(),
        format!(
            "Both cancelled runs carried nobody ({empty}). Sam, at his door at 07:20, walks instead and is on time ({sam_walked}, late {sam_late_c}); Ruth, going to the towns where nothing else runs, takes the 08:10 and is late ({ruth_next}, late {ruth_late_c}); {} late in all who go by train, against {} on an ordinary Tuesday",
            late_cancel.len(),
            late_normal.len()
        ),
    ));
    rep.checks.push(check(
        "Waiting in the towns when her train home is cancelled, she waits for the next",
        ruth_eve && ruth_home && c.rail.stats.waited_on > waited0,
        cn.iter()
            .filter(|n| n.contains(" Ruth: ") && n.as_str() >= "16:00")
            .take(3)
            .cloned()
            .collect::<Vec<_>>()
            .join("; "),
    ));

    // ---------------------------------------------------------- full
    let mut x = tue0.clone();
    x.set_train_places(1);
    let mut fifo = true;
    let mut left_total = 0;
    let mut decided = true;
    let mut over = false;
    let region = x.transport.region;
    for leaves in [at(d0 + 1, 6, 10), at(d0 + 1, 7, 10), at(d0 + 1, 8, 10)] {
        for (k, call) in times.calls.iter().enumerate() {
            let due = leaves + call.3;
            let stay = if call.1 == Half::End {
                TURNAROUND
            } else {
                DWELL
            };
            // Those waiting here for somewhere this call goes, in the order
            // they came: before it arrives, and those who come while it
            // stands.
            let mut queue: Vec<ResidentId> = Vec::new();
            let mut room = 0usize;
            for t in [due - 1, due + stay - 1] {
                x.run_until(t);
                if t == due - 1 {
                    room = x
                        .rail
                        .runs
                        .iter()
                        .find(|r| r.leaves == leaves)
                        .map_or(0, |r| {
                            r.places as usize - r.riders.iter().filter(|q| q.to != call.0).count()
                        });
                }
                for q in x.rail.waiting.iter().filter(|q| q.at == call.0) {
                    let to = if Some(q.to) == region {
                        None
                    } else {
                        Some(q.to)
                    };
                    let goes = times
                        .board_off(Some(call.0), to)
                        .is_some_and(|(i, _)| i == Some(k));
                    if goes && !queue.contains(&q.who) {
                        queue.push(q.who);
                    }
                }
            }
            x.run_until(due + stay + 1);
            let Some(run) = x.rail.runs.iter().find(|r| r.leaves == leaves) else {
                continue;
            };
            over |= run.riders.len() as u32 > run.places;
            if queue.is_empty() {
                continue;
            }
            let on: Vec<ResidentId> = queue
                .iter()
                .copied()
                .filter(|q| matches!(x.resident(*q).state, ResState::Train { run: r, .. } if r == run.id))
                .collect();
            let left: Vec<ResidentId> = queue.iter().copied().filter(|q| !on.contains(q)).collect();
            // In the order they came: those aboard are the first of the
            // queue who could go this way.
            let n = on.len();
            fifo &= queue.iter().take(n).all(|q| on.contains(q)) || n == 0;
            left_total += left.len();
            for q in &left {
                let note = &x.resident(*q).last_note;
                decided &= note.contains("was full") || !x.rail.waiting.iter().any(|w| w.who == *q);
            }
            rep.full.push(format!(
                "{} at {} ({}; room for {}): waiting {}; aboard {}; left {}",
                fmt_hm(due),
                place_name(&x, call.0),
                ["out", "end of the line", "back"][k],
                room,
                queue
                    .iter()
                    .map(|q| first(&x, *q))
                    .collect::<Vec<_>>()
                    .join(", "),
                if on.is_empty() {
                    "nobody".into()
                } else {
                    on.iter()
                        .map(|q| first(&x, *q))
                        .collect::<Vec<_>>()
                        .join(", ")
                },
                if left.is_empty() {
                    "nobody".into()
                } else {
                    left.iter()
                        .map(|q| format!("{} ({})", first(&x, *q), x.resident(*q).last_note))
                        .collect::<Vec<_>>()
                        .join(", ")
                }
            ));
        }
    }
    x.set_train_places(0);
    let badx = x.check_invariants();
    rep.full.insert(
        0,
        "Tuesday morning with each car holding one (a stress setting: the villages cannot fill 166 places)".into(),
    );
    rep.checks.push(check(
        "A full train takes those waiting in the order they came; the rest are left on the platform and decide again",
        fifo && left_total > 0 && decided && !over && badx.is_empty(),
        format!(
            "In order {fifo}; {left_total} left on platforms; each decided again {decided}; over its places at any call {over}; left on the platform in all {}",
            x.rail.stats.left_behind
        ),
    ));

    // ---------------------------------------------------------- short
    let mut sh = tue0.clone();
    let short_at = at(d0 + 1, 8, 10);
    rep.messages.push(said(sh.submit(Command::DisruptTrain {
        leaves: short_at,
        cancel: false,
    })));
    sh.run_until(short_at + 20 * MIN);
    let run = sh.rail.runs.iter().find(|r| r.leaves == short_at).cloned();
    let one_car = run
        .as_ref()
        .is_some_and(|r| r.cars == 1 && r.places == SEATS_PER_CAR + STANDING_PER_CAR);
    rep.short.push(match &run {
        Some(r) => format!(
            "The 08:10 runs with {} car and {} places (against {} with two); {} aboard at 08:30",
            r.cars,
            r.places,
            CARS * (SEATS_PER_CAR + STANDING_PER_CAR),
            r.riders.len()
        ),
        None => "The 08:10 did not run".into(),
    });
    rep.checks.push(check(
        "A train short of a car runs with half the places",
        one_car && sh.rail.stats.short_formed == 1,
        rep.short.join("; "),
    ));

    // ---------------------------------------------------------- natural
    let mut n = w.clone();
    let start = n.tick;
    let s0 = n.rail.stats.clone();
    let mut badn = Vec::new();
    let mut nights_clear = true;
    let end = at(d0 + 30, 0, 0);
    while n.tick < end {
        let t = (n.tick + 5 * MIN).min(end);
        n.run_until(t);
        if badn.is_empty() {
            badn = n.check_invariants();
        }
        if ec_sim_core::time::time_of_day(n.tick) == 3 * HOUR {
            nights_clear &= n.rail.runs.is_empty() && n.rail.waiting.is_empty();
        }
    }
    let st = n.rail.stats.clone();
    let ran = st.runs - s0.runs;
    let cancelled = st.cancelled - s0.cancelled;
    let all = ran + cancelled;
    let fares_ledger: i64 = n
        .ledger
        .iter()
        .filter(|e| e.reason == "train fare")
        .map(|e| e.amount)
        .sum();
    let mut draws = 0u64;
    let mut hits = 0u64;
    let mut t = 0;
    while draws < 20_000 {
        for l in n.rail_departures(t) {
            if l >= t && draws < 20_000 {
                draws += 1;
                hits += u64::from(cancelled_by_company(n.seed, l));
                t = l + 1;
            }
        }
    }
    let days = (end - start) / TICKS_PER_DAY;
    rep.natural = vec![
        format!(
            "{days} days: {all} trains due, {ran} ran, {cancelled} cancelled ({}.{}%); {} journeys ({} within the villages, {} to or from the towns)",
            cancelled * 100 / all.max(1),
            cancelled * 1000 / all.max(1) % 10,
            st.boardings - s0.boardings,
            st.village_trips - s0.village_trips,
            st.town_trips - s0.town_trips
        ),
        format!(
            "After a cancelled or full train: kept waiting {}, walked {}, took the bus {}, gave up {}",
            st.waited_on - s0.waited_on,
            st.walked - s0.walked,
            st.by_bus - s0.by_bus,
            st.gave_up - s0.gave_up
        ),
        format!(
            "Fares since the trains began: {} (the ledger: {})",
            money(st.fares_p),
            money(fares_ledger)
        ),
        format!(
            "The cancellation draw over {draws} departures: {hits} cancelled ({}.{}%; the ORR's figure 3.5%)",
            hits * 100 / draws,
            hits * 1000 / draws % 10
        ),
        format!(
            "Units: {}",
            n.rail
                .units
                .iter()
                .map(|u| format!("unit {} ({} car{}): {} runs, {} km", u.id, u.cars, if u.cars == 1 { "" } else { "s" }, u.runs, u.km))
                .collect::<Vec<_>>()
                .join("; ")
        ),
    ];
    rep.natural.extend(n.rail_lines());
    let rate_ok = (15..=60).contains(&(cancelled * 1000 / all.max(1)))
        && (30..=40).contains(&(hits * 1000 / draws));
    rep.checks.push(check(
        "Four natural weeks: about 3.5% of trains cancelled, fares add up, every check holds, nobody left out at night",
        rate_ok && badn.is_empty() && nights_clear && fares_ledger == st.fares_p && ran > 0,
        format!(
            "{}; {}; every train in and nobody waiting at 03:00 each night {nights_clear}{}",
            rep.natural[0],
            rep.natural[3],
            if badn.is_empty() { String::new() } else { format!("; broken: {}", badn.join("; ")) }
        ),
    ));
    // A world without a railway keeps no rail chunk.
    let (plain, _) = brookside_managed();
    let plain_save = plain.save_string();
    rep.checks.push(check(
        "A world without a railway saves no railway",
        !plain_save.contains("\nrail ") && plain.rail == Rail::default(),
        format!(
            "Brookside with no line: rail chunk {}",
            plain_save.contains("\nrail ")
        ),
    ));
    rep.final_hash = n.state_hash();
    rep
}

pub fn markdown(rep: &RailReport, build: &str, wall: &str) -> String {
    let mut s = String::new();
    let pass = rep.checks.iter().filter(|c| c.pass).count();
    s.push_str(&format!(
        "# {RAIL_NAME} v{RAIL_VERSION}: a commuter train between two villages (T-06)\n\n"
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
    for (title, lines) in [
        ("The line", &rep.line),
        ("The timetable", &rep.timetable),
        ("Two ordinary days", &rep.days),
        ("Cancelled trains", &rep.cancelled),
        ("A full train", &rep.full),
        ("A train short of a car", &rep.short),
        ("Four natural weeks", &rep.natural),
        ("Commands", &rep.messages),
    ] {
        s.push_str(&format!("\n## {title}\n\n"));
        for l in lines.iter() {
            if l.starts_with("###") {
                s.push_str(&format!("\n{l}\n\n"));
            } else {
                s.push_str(&format!("- {l}\n"));
            }
        }
    }
    s
}
