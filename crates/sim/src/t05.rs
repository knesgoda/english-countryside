//! T-05 daily-routine fixture (PRD G1, SYS-08). A village built on a blank map
//! with ordinary player commands, a family invited in with the grandparents a
//! short walk away, then an ordinary weekday, a disrupted weekday (the lane to
//! the grandparents' cottage is removed in the afternoon), a weekday after the
//! lane is rebuilt, and a Saturday. Shared by the test suite and the headless
//! runner so both check exactly the same things.

use crate::acceptance::Check;
use crate::daily::weekday_name;
use crate::geo::EdgeKind;
use crate::model::*;
use crate::settlement::{KinSpec, MemberSpec};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_clock as fmt_hm, TICKS_PER_DAY, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};

pub const T05_SEED: u64 = 0xEC00_05DA_11E5;
pub const T05_NAME: &str = "t05-daily-routine";
pub const T05_VERSION: u32 = 2;

/// Day 1 is a Monday. Day 2 is the disrupted day.
pub const ORDINARY_DAY: u64 = 1;
pub const DISRUPTED_DAY: u64 = 2;
pub const RECOVERED_DAY: u64 = 3;
pub const SATURDAY: u64 = 6;
/// The lane to the grandparents is removed at 14:00 and rebuilt at 21:00.
pub const LANE_REMOVED: (u64, u64) = (14, 0);
pub const LANE_REBUILT: (u64, u64) = (21, 0);

const MIN: Tick = TICKS_PER_MINUTE;

/// The people and places the checks talk about.
#[derive(Clone, Debug)]
pub struct T05Refs {
    pub parent: ResidentId,
    pub child: ResidentId,
    pub gran: ResidentId,
    pub grandad: ResidentId,
    pub home: PlaceId,
    pub gran_home: PlaceId,
    pub school: PlaceId,
    pub workshop: PlaceId,
    pub pub_: PlaceId,
    pub shop: PlaceId,
    pub yard: PlaceId,
}

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

const MILL_LANE: ((i64, i64), (i64, i64)) = ((-150, 0), (-150, 180));
/// The first 20 m of Main Street, where it meets the county road.
pub const COUNTY_JUNCTION: ((i64, i64), (i64, i64)) = ((300, 0), (280, 0));

fn road(w: &mut World, a: (i64, i64), b: (i64, i64)) {
    w.submit(Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap_or_else(|e| panic!("T-05 road {a:?}-{b:?}: {e}"));
}

/// Place a building and return the places it made, in unit order.
fn place(w: &mut World, def: &str, x: i64, y: i64, rot: u32) -> Vec<PlaceId> {
    w.submit(Command::PlaceBuilding {
        def: def.into(),
        front: m(x, y),
        rot,
    })
    .unwrap_or_else(|e| panic!("T-05 {def} at ({x},{y}): {e}"));
    let b = BuildingId(w.buildings.len() as u32 - 1);
    w.places
        .iter()
        .filter(|p| p.building == b)
        .map(|p| p.id)
        .collect()
}

fn member(given: &str, age: u32, job: Option<&str>, sociable: Option<u32>) -> MemberSpec {
    MemberSpec {
        given: given.into(),
        age,
        job: job.map(str::to_string),
        sociable,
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
    let n = members.len() as u32;
    w.submit(Command::InviteHousehold {
        home,
        surname: surname.into(),
        members,
        kin,
    })
    .unwrap_or_else(|e| panic!("T-05 invite {surname}: {e}"));
    (first..first + n).map(ResidentId).collect()
}

/// The live road object between two points, if it is built.
pub fn road_between(w: &World, a: (i64, i64), b: (i64, i64)) -> Option<RoadId> {
    let (a, b) = (m(a.0, a.1), m(b.0, b.1));
    w.roads
        .iter()
        .find(|r| !r.removed && ((r.a == a && r.b == b) || (r.a == b && r.b == a)))
        .map(|r| r.id)
}

/// The live road object for Mill Lane, if it is built.
pub fn mill_lane(w: &World) -> Option<RoadId> {
    let (a, b) = (
        m(MILL_LANE.0 .0, MILL_LANE.0 .1),
        m(MILL_LANE.1 .0, MILL_LANE.1 .1),
    );
    w.roads
        .iter()
        .find(|r| !r.removed && ((r.a == a && r.b == b) || (r.a == b && r.b == a)))
        .map(|r| r.id)
}

/// Build the village from a blank map and invite the households, at Monday 00:00.
pub fn build(seed: u64) -> (World, T05Refs) {
    let mut w = World::blank(seed);
    // Main Street from the regional road (a short first section, the county
    // road junction, then on into the village), and Mill Lane off it to a
    // back lane.
    road(&mut w, COUNTY_JUNCTION.0, COUNTY_JUNCTION.1);
    road(&mut w, COUNTY_JUNCTION.1, (20, 0));
    road(&mut w, (20, 0), (-150, 0));
    road(&mut w, (-150, 0), (-340, 0));
    road(&mut w, MILL_LANE.0, MILL_LANE.1);
    road(&mut w, MILL_LANE.1, (-220, 180));
    let home = place(&mut w, "ec.cottage", -280, 6, 0)[0];
    let landlord_home = place(&mut w, "ec.cottage", 160, 6, 0)[0];
    let gran_home = place(&mut w, "ec.cottage", -190, 186, 0)[0];
    let school = place(&mut w, "ec.school", 0, -6, 2)[0];
    let pub_ = place(&mut w, "ec.pub", 160, -6, 2)[0];
    let shop_places = place(&mut w, "ec.shop_with_flat", 90, 6, 0);
    // A service lane round the back so the carter can reach the goods-in.
    w.submit(Command::BuildRoad {
        a: m(102, 0),
        b: m(102, 24),
        kind: EdgeKind::ServiceLane,
        bend: None,
        raised: false,
    })
    .expect("T-05 service lane");
    w.submit(Command::BuildRoad {
        a: m(102, 24),
        b: m(84, 24),
        kind: EdgeKind::ServiceLane,
        bend: None,
        raised: false,
    })
    .expect("T-05 service lane behind the shop");
    let workshop = place(&mut w, "ec.workshop", 250, 6, 0)[0];
    // The carrier's yard fetches the shop's stock from the county road.
    let yard = place(&mut w, "ec.yard", 230, -6, 2)[0];
    let carter_home = place(&mut w, "ec.cottage", -90, 6, 0)[0];
    let shop = *shop_places
        .iter()
        .find(|p| w.place(**p).kind == PlaceKind::Shop)
        .expect("shop unit");
    let flat = *shop_places
        .iter()
        .find(|p| w.place(**p).kind == PlaceKind::Home)
        .expect("flat over the shop");

    // The family at the heart of T-05: a joiner who likes the pub, and a
    // seven-year-old who needs walking to school.
    let fam = invite(
        &mut w,
        home,
        "Hartwell",
        vec![
            member("Tom", 34, Some("Joiner"), Some(9)),
            member("Lily", 7, None, None),
        ],
        None,
    );
    // Tom's parents, retired, on Mill Lane.
    let grans = invite(
        &mut w,
        gran_home,
        "Pryor",
        vec![
            member("Joan", 68, None, Some(4)),
            member("Arthur", 71, None, Some(3)),
        ],
        Some(KinSpec {
            member: 0,
            of: fam[0],
            rel: Rel::Parent,
        }),
    );
    // Other households on other timetables.
    invite(
        &mut w,
        flat,
        "Shah",
        vec![
            member("Priya", 44, Some("Shopkeeper"), Some(5)),
            member("Dev", 46, Some("Teacher"), Some(3)),
            member("Asha", 14, None, None),
        ],
        None,
    );
    invite(
        &mut w,
        landlord_home,
        "Dawes",
        vec![member("Frank", 58, Some("Landlord"), Some(7))],
        None,
    );
    // The carrier, and his daughter apprenticed at the workshop.
    invite(
        &mut w,
        carter_home,
        "Webb",
        vec![
            member("Sam", 45, Some("Carter"), Some(4)),
            member("Ruth", 19, Some("Apprentice joiner"), Some(6)),
        ],
        None,
    );
    let refs = T05Refs {
        parent: fam[0],
        child: fam[1],
        gran: grans[0],
        grandad: grans[1],
        home,
        gran_home,
        school,
        workshop,
        pub_,
        shop,
        yard,
    };
    (w, refs)
}

/// One thing that actually happened to a resident: arrived somewhere, or set
/// off from somewhere, with the note they carried.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Moment {
    pub tick: Tick,
    pub who: ResidentId,
    pub arrived: bool,
    pub place: PlaceId,
    pub note: String,
}

#[derive(Clone, Debug, Default)]
pub struct T05Report {
    pub seed: u64,
    pub checks: Vec<Check>,
    /// Per day: (day, lines of the story).
    pub days: Vec<(u64, Vec<String>)>,
    pub player_actions: Vec<String>,
    pub final_hash: u64,
    pub care_samples: u64,
}

impl T05Report {
    fn check(&mut self, name: &str, pass: bool, detail: impl Into<String>) {
        self.checks.push(Check {
            name: name.into(),
            pass,
            detail: detail.into(),
        });
    }
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn state_place(s: &ResState) -> Option<PlaceId> {
    match s {
        ResState::At(p) => Some(*p),
        _ => None,
    }
}

/// Run to `to` a minute at a time, recording every arrival and departure,
/// checking the care rule every five minutes.
fn run_logged(w: &mut World, to: Tick, log: &mut Vec<Moment>, rep: &mut T05Report) {
    let mut last: Vec<Option<PlaceId>> =
        w.residents.iter().map(|r| state_place(&r.state)).collect();
    while w.tick < to {
        let next = (w.tick + MIN).min(to);
        w.run_until(next);
        last.resize(w.residents.len(), None);
        for r in &w.residents {
            let now = state_place(&r.state);
            let before = last[r.id.index()];
            if now != before {
                if let Some(p) = before {
                    log.push(Moment {
                        tick: w.tick,
                        who: r.id,
                        arrived: false,
                        place: p,
                        note: r.last_note.clone(),
                    });
                }
                if let Some(p) = now {
                    log.push(Moment {
                        tick: w.tick,
                        who: r.id,
                        arrived: true,
                        place: p,
                        note: r.last_note.clone(),
                    });
                }
                last[r.id.index()] = now;
            }
        }
        if w.tick.is_multiple_of(5 * MIN) {
            rep.care_samples += 1;
            let v = w.care_violations();
            if !v.is_empty() {
                rep.check(
                    "care rule holds every five minutes",
                    false,
                    format!("{}: {v:?}", ec_sim_core::time::fmt_tick(w.tick)),
                );
            }
        }
    }
}

fn day_range(day: u64) -> (Tick, Tick) {
    let s = (day - 1) * TICKS_PER_DAY;
    (s, s + TICKS_PER_DAY)
}

/// Moments for one person on one day, in order.
fn moments(log: &[Moment], who: ResidentId, day: u64) -> Vec<&Moment> {
    let (a, b) = day_range(day);
    log.iter()
        .filter(|x| x.who == who && x.tick >= a && x.tick < b)
        .collect()
}

fn first_arrival(
    log: &[Moment],
    who: ResidentId,
    day: u64,
    place: PlaceId,
    after: Tick,
) -> Option<Tick> {
    moments(log, who, day)
        .into_iter()
        .find(|x| x.arrived && x.place == place && x.tick >= after)
        .map(|x| x.tick)
}

fn story(w: &World, log: &[Moment], who: ResidentId, day: u64) -> Vec<String> {
    let r = w.resident(who);
    let (a, b) = day_range(day);
    let mut v: Vec<(Tick, String)> = moments(log, who, day)
        .into_iter()
        .map(|x| {
            let line = if x.arrived {
                format!("{} at {}", fmt_hm(x.tick), w.place(x.place).name)
            } else {
                format!(
                    "{} left {}: {}",
                    fmt_hm(x.tick),
                    w.place(x.place).name,
                    x.note
                )
            };
            (x.tick, line)
        })
        .collect();
    v.extend(
        r.exceptions
            .iter()
            .filter(|e| e.0 >= a && e.0 < b)
            .map(|e| (e.0, format!("{} ! {}", fmt_hm(e.0), e.1))),
    );
    v.sort_by_key(|x| x.0);
    let mut out = vec![format!("{} ({})", r.name, r.age)];
    out.extend(v.into_iter().map(|x| format!("  {}", x.1)));
    out
}

/// Run the whole T-05 script and check it.
pub fn run() -> T05Report {
    let (mut w, r) = build(T05_SEED);
    let mut rep = T05Report {
        seed: T05_SEED,
        ..Default::default()
    };
    let mut log: Vec<Moment> = Vec::new();
    let mut wakes: Vec<(u64, Tick)> = Vec::new();
    let mut gran_exceptions: Vec<String> = Vec::new();
    let mut parent_exceptions: Vec<String> = Vec::new();
    let people = [r.parent, r.child, r.gran, r.grandad];
    for day in 1..=SATURDAY {
        let (ds, de) = day_range(day);
        if day == DISRUPTED_DAY {
            let t = ds + at(1, LANE_REMOVED.0, LANE_REMOVED.1);
            run_logged(&mut w, t, &mut log, &mut rep);
            let lane = mill_lane(&w).expect("Mill Lane is built");
            let res = w.submit(Command::RemoveRoad { road: lane });
            rep.player_actions.push(format!(
                "Day {day} {} remove Mill Lane: {res:?}",
                fmt_hm(w.tick)
            ));
            let t = ds + at(1, LANE_REBUILT.0, LANE_REBUILT.1);
            run_logged(&mut w, t, &mut log, &mut rep);
            let res = w.submit(Command::BuildRoad {
                a: m(MILL_LANE.0 .0, MILL_LANE.0 .1),
                b: m(MILL_LANE.1 .0, MILL_LANE.1 .1),
                kind: EdgeKind::Street,
                bend: None,
                raised: false,
            });
            rep.player_actions.push(format!(
                "Day {day} {} rebuild Mill Lane: {res:?}",
                fmt_hm(w.tick)
            ));
        }
        // Wake time is set at the dawn plan; read it before the day ends.
        run_logged(&mut w, ds + at(1, 6, 0), &mut log, &mut rep);
        wakes.push((day, w.resident(r.parent).wake_at));
        run_logged(&mut w, de - 1, &mut log, &mut rep);
        if day == DISRUPTED_DAY {
            gran_exceptions = w
                .resident(r.gran)
                .exceptions
                .iter()
                .chain(&w.resident(r.grandad).exceptions)
                .filter(|e| e.0 >= ds)
                .map(|e| e.1.clone())
                .collect();
            parent_exceptions = w
                .resident(r.parent)
                .exceptions
                .iter()
                .filter(|e| e.0 >= ds)
                .map(|e| e.1.clone())
                .collect();
        }
        let mut lines = Vec::new();
        for p in people {
            lines.extend(story(&w, &log, p, day));
        }
        // The neighbours keep their own timetables.
        for o in 0..w.residents.len() as u32 {
            if !people.contains(&ResidentId(o)) {
                lines.extend(story(&w, &log, ResidentId(o), day));
            }
        }
        rep.days.push((day, lines));
        run_logged(&mut w, de, &mut log, &mut rep);
    }
    if !rep.checks.iter().any(|c| c.name.starts_with("care rule")) {
        let n = rep.care_samples;
        rep.check(
            "care rule holds every five minutes",
            true,
            format!("{n} samples, no young child left without an adult"),
        );
    }

    // ---- the ordinary day
    let d = ORDINARY_DAY;
    let (ds, _) = day_range(d);
    let h = |hh: u64, mm: u64| ds + at(1, hh, mm);
    let wake = wakes.iter().find(|x| x.0 == d).map(|x| x.1).unwrap_or(0);
    rep.check(
        "parent wakes around 06:45",
        (h(6, 15)..=h(7, 15)).contains(&wake),
        format!("Tom woke at {}", fmt_hm(wake)),
    );
    let kid_school = first_arrival(&log, r.child, d, r.school, ds);
    let with_parent = moments(&log, r.child, d)
        .iter()
        .any(|x| !x.arrived && x.note.contains("with Tom"));
    rep.check(
        "child walked to breakfast club with the parent by 07:50",
        kid_school.is_some_and(|t| t <= h(7, 50)) && with_parent,
        format!(
            "Lily reached {} at {}",
            w.place(r.school).name,
            kid_school.map(fmt_hm).unwrap_or("never".into())
        ),
    );
    let at_work = first_arrival(&log, r.parent, d, r.workshop, ds);
    rep.check(
        "parent at work by 08:30",
        at_work.is_some_and(|t| t <= h(8, 30)),
        format!(
            "Tom reached the workshop at {}",
            at_work.map(fmt_hm).unwrap_or("never".into())
        ),
    );
    let at_pub = first_arrival(&log, r.parent, d, r.pub_, h(16, 0));
    rep.check(
        "parent goes to the pub after work",
        at_pub.is_some_and(|t| t >= h(17, 0)),
        format!(
            "Tom at the pub at {}",
            at_pub.map(fmt_hm).unwrap_or("never".into())
        ),
    );
    let collected = moments(&log, r.child, d)
        .iter()
        .find(|x| !x.arrived && x.place == r.school && x.tick >= h(15, 0))
        .map(|x| (x.tick, x.note.clone()));
    let at_gran = first_arrival(&log, r.child, d, r.gran_home, h(15, 0));
    rep.check(
        "grandparent collects the child at 15:15 and takes her home with them",
        collected
            .as_ref()
            .is_some_and(|c| c.0 <= h(15, 30) && (c.1.contains("Joan") || c.1.contains("Arthur")))
            && at_gran.is_some(),
        format!(
            "Lily left school {:?}, reached {} at {}",
            collected.as_ref().map(|c| (fmt_hm(c.0), c.1.clone())),
            w.place(r.gran_home).name,
            at_gran.map(fmt_hm).unwrap_or("never".into())
        ),
    );
    let fetched = moments(&log, r.child, d)
        .iter()
        .find(|x| !x.arrived && x.place == r.gran_home)
        .map(|x| (x.tick, x.note.clone()));
    let pub_left = moments(&log, r.parent, d)
        .iter()
        .find(|x| !x.arrived && x.place == r.pub_)
        .map(|x| x.tick);
    rep.check(
        "parent collects the child from the grandparents after the pub",
        fetched
            .as_ref()
            .is_some_and(|f| f.1.contains("Tom") && pub_left.is_some_and(|p| f.0 >= p)),
        format!(
            "Lily left the Pryors' {:?}",
            fetched.as_ref().map(|f| (fmt_hm(f.0), f.1.clone()))
        ),
    );
    let kid_shop = first_arrival(&log, r.child, d, r.shop, h(15, 0));
    let tom_shop = first_arrival(&log, r.parent, d, r.shop, h(15, 0));
    let bought = w
        .resident(r.parent)
        .exceptions
        .iter()
        .all(|e| !(e.0 >= ds && e.0 < ds + TICKS_PER_DAY && e.1.contains("empty-handed")));
    rep.check(
        "they shop together on the way home",
        kid_shop.is_some() && kid_shop == tom_shop && bought,
        format!(
            "Tom and Lily at the shop at {} / {}",
            tom_shop.map(fmt_hm).unwrap_or("never".into()),
            kid_shop.map(fmt_hm).unwrap_or("never".into())
        ),
    );
    let home_by = moments(&log, r.child, d)
        .iter()
        .rfind(|x| x.arrived)
        .map(|x| (x.tick, x.place));
    rep.check(
        "home by the evening",
        home_by.is_some_and(|x| x.1 == r.home && x.0 <= h(20, 0)),
        format!(
            "Lily's last arrival {:?}",
            home_by.map(|x| (fmt_hm(x.0), w.place(x.1).name.clone()))
        ),
    );

    // ---- the disrupted day
    let d = DISRUPTED_DAY;
    let (ds, _) = day_range(d);
    let h = |hh: u64, mm: u64| ds + at(1, hh, mm);
    let reason = gran_exceptions
        .iter()
        .find(|e| e.contains("could not go to"))
        .cloned();
    rep.check(
        "removed lane stops the grandparent, with a reason",
        reason.is_some(),
        format!("Pryor exceptions: {gran_exceptions:?}"),
    );
    let left_school = moments(&log, r.child, d)
        .iter()
        .find(|x| !x.arrived && x.place == r.school && x.tick >= h(15, 0))
        .map(|x| (x.tick, x.note.clone()));
    let home_after = moments(&log, r.child, d)
        .iter()
        .rfind(|x| x.arrived)
        .map(|x| x.place);
    rep.check(
        "replan: the parent collects from the after-school club instead",
        left_school
            .as_ref()
            .is_some_and(|c| c.1.contains("Tom") && c.0 <= h(18, 30))
            && home_after == Some(r.home)
            && parent_exceptions
                .iter()
                .any(|e| e.starts_with("plans changed")),
        format!(
            "Lily left school {:?}; Tom's notes {parent_exceptions:?}",
            left_school.as_ref().map(|c| (fmt_hm(c.0), c.1.clone()))
        ),
    );
    let pub_today = first_arrival(&log, r.parent, d, r.pub_, h(16, 0));
    rep.check(
        "no pub when the parent has to collect",
        pub_today.is_none_or(|t| t >= h(19, 0)),
        format!("Tom at the pub at {:?}", pub_today.map(fmt_hm)),
    );

    // ---- the day after: back to normal
    let d = RECOVERED_DAY;
    let (ds, _) = day_range(d);
    let at_gran = first_arrival(&log, r.child, d, r.gran_home, ds + at(1, 15, 0));
    rep.check(
        "rebuilt lane: the grandparents collect again the next day",
        at_gran.is_some(),
        format!("Lily at the Pryors' at {:?}", at_gran.map(fmt_hm)),
    );

    // ---- Saturday
    let d = SATURDAY;
    let sat_school = first_arrival(&log, r.child, d, r.school, day_range(d).0);
    let sat_work = first_arrival(&log, r.parent, d, r.workshop, day_range(d).0);
    rep.check(
        "Saturday: no school, no joinery",
        sat_school.is_none() && sat_work.is_none() && weekday_name(d) == "Saturday",
        format!(
            "{} school {:?} work {:?}",
            weekday_name(d),
            sat_school.map(fmt_hm),
            sat_work.map(fmt_hm)
        ),
    );

    let inv = w.check_invariants();
    rep.check(
        "invariants hold at the end",
        inv.is_empty(),
        format!("{inv:?}"),
    );
    rep.final_hash = w.state_hash();
    rep
}
