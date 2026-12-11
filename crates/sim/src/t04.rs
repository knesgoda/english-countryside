//! T-04 G1: save, reload and replay with real people part way through a
//! trip (SYS-05, 07, 22).
//!
//! G0 replayed a fixed command journal and restored structure and event
//! traces. G1 repeats that with real residents in the paired worlds (see
//! `paired`), caught part way through what they are doing, with their day's
//! schedule still ahead of them:
//!
//! - on the stairs, walking down from an upstairs home;
//! - walking along the street (half way through a walk of two minutes or
//!   more);
//! - driving to work in the towns, a minute and a half after setting off
//!   (nobody in a young town can afford a car, so this one is found in the
//!   lifecycle village once its first household has bought one);
//! - on the county bus.
//!
//! At that moment the world is saved and the save loaded, and the command
//! journal is replayed on a blank map up to the same second. The three
//! copies then run on side by side: the person must be in the same place
//! every second until they arrive, and at the end of the day the three
//! worlds, everyone's event trace since the save, and the person's record
//! (their plan, itinerary and notes) must be the same.

use crate::acceptance::Check;
use crate::geo::EdgeKind;
use crate::model::*;
use crate::paired::{self, Paired};
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_tick};
use ec_sim_core::Tick;

pub const T04_NAME: &str = "t04-mid-trip-replay";
pub const T04_VERSION: u32 = 1;

/// Days watched for each kind of trip before giving up.
const SEARCH_DAYS: u64 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    Stairs,
    Street,
    Driving,
    Bus,
}

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Stairs => "on the stairs",
            Kind::Street => "walking along the street",
            Kind::Driving => "driving to the towns",
            Kind::Bus => "on the county bus",
        }
    }
}

const KINDS: [Kind; 4] = [Kind::Stairs, Kind::Street, Kind::Driving, Kind::Bus];

#[derive(Clone, Debug)]
pub struct Case {
    pub world: &'static str,
    pub kind: Kind,
    pub rid: ResidentId,
    pub who: String,
    /// The save made at the moment they were caught.
    pub save: String,
    pub at: Tick,
    /// What they were doing, in words.
    pub doing: String,
    /// What is left of their day's plan at the moment.
    pub plan_left: Vec<String>,
    /// (distance m, planned seconds) of the trip, where it has one.
    pub trip: Option<(i64, Tick)>,
    pub save_bytes: usize,
    pub save_same: bool,
    pub replay_hash_same: bool,
    pub record_same_loaded: bool,
    pub record_same_replayed: bool,
    /// Seconds compared side by side until they arrived, and the first
    /// difference.
    pub seconds_compared: u64,
    pub arrived: Option<Tick>,
    pub position_diff: Option<String>,
    pub end_hashes: (u64, u64, u64),
    pub trace_lines: usize,
    pub trace_same: bool,
    pub end_record_same: bool,
    pub itinerary_end: Vec<String>,
}

impl Case {
    pub fn pass(&self) -> bool {
        self.save_same
            && self.replay_hash_same
            && self.record_same_loaded
            && self.record_same_replayed
            && self.position_diff.is_none()
            && self.seconds_compared > 0
            && self.end_hashes.0 == self.end_hashes.1
            && self.end_hashes.0 == self.end_hashes.2
            && self.trace_same
            && self.end_record_same
    }
}

#[derive(Clone, Debug)]
pub struct T04Report {
    pub cases: Vec<Case>,
    /// Kinds never seen in a world: (world, kind).
    pub missing: Vec<(&'static str, Kind)>,
    pub checks: Vec<Check>,
}

fn record(w: &World, r: ResidentId) -> String {
    format!("{:?}", w.resident(r))
}

fn step_line(w: &World, s: &Step) -> String {
    format!(
        "{} {:?} to {}{}{}",
        ec_sim_core::time::fmt_hm(s.at),
        s.purpose,
        w.place(s.dest).name,
        s.done
            .map(|d| format!(", there {}", ec_sim_core::time::fmt_hm(d)))
            .unwrap_or_default(),
        if s.note.is_empty() {
            String::new()
        } else {
            format!(" ({})", s.note)
        }
    )
}

/// Same trip as when caught (or the same bus ride).
fn still_doing(w: &World, r: ResidentId, seq: u64, kind: Kind) -> bool {
    let res = w.resident(r);
    match (&res.state, kind) {
        (ResState::Walking(_), Kind::Stairs | Kind::Street) => res.trip_seq == seq,
        (ResState::Driving(_), Kind::Driving) => res.trip_seq == seq,
        (ResState::Riding { since, .. }, Kind::Bus) => *since == seq,
        _ => false,
    }
}

fn describe(w: &World, r: ResidentId, kind: Kind) -> (String, Option<(i64, Tick)>) {
    let res = w.resident(r);
    match &res.state {
        ResState::Walking(t) | ResState::Driving(t) => {
            let flights = t
                .route
                .edges
                .iter()
                .filter(|e| w.graph.edge(**e).kind == EdgeKind::Stair)
                .count();
            let z = w.resident_pos(r).z;
            let extra = if kind == Kind::Stairs {
                format!(
                    "; {}, {:.1} m up ({flights} flight(s) of stairs on the way)",
                    w.on_stairs_line(r).unwrap_or_default(),
                    z as f64 / 1000.0
                )
            } else {
                String::new()
            };
            (
                format!(
                    "{} from {} to {} (set off {}, due {}){extra}",
                    if matches!(res.state, ResState::Driving(_)) {
                        "driving"
                    } else {
                        "walking"
                    },
                    w.place(t.from).name,
                    w.place(t.to).name,
                    fmt_tick(t.depart),
                    fmt_tick(t.arrive)
                ),
                Some((
                    t.route.length_mm / 1000
                        + if w.is_region(t.to) {
                            crate::transport::REGION_KM * 1000
                        } else {
                            0
                        },
                    t.arrive - t.depart,
                )),
            )
        }
        ResState::Riding { bus, to, since, .. } => (
            format!(
                "riding {} to {} (on since {})",
                bus,
                w.place(*to).name,
                fmt_tick(*since)
            ),
            None,
        ),
        _ => ("not travelling".into(), None),
    }
}

fn run_case(p: &Paired, w: &World, r: ResidentId, seq: u64, kind: Kind, end: Tick) -> Case {
    let save = w.save_string();
    let mut b = World::load_string(&save).expect("T-04: the save loads");
    let save_same = b.save_string() == save;
    let mut c = paired::replay(p.seed, &w.journal, w.tick);
    let mut a = w.clone();
    let (doing, trip) = describe(w, r, kind);
    let res = w.resident(r);
    let plan_left: Vec<String> = res
        .itinerary
        .iter()
        .filter(|s| s.done.is_none())
        .map(|s| step_line(w, s))
        .collect();
    let mut case = Case {
        world: p.name,
        kind,
        rid: r,
        who: res.name.clone(),
        save: String::new(),
        at: w.tick,
        doing,
        plan_left,
        trip,
        save_bytes: save.len(),
        save_same,
        replay_hash_same: c.state_hash() == w.state_hash(),
        record_same_loaded: record(&b, r) == record(w, r),
        record_same_replayed: record(&c, r) == record(w, r),
        seconds_compared: 0,
        arrived: None,
        position_diff: None,
        end_hashes: (0, 0, 0),
        trace_lines: 0,
        trace_same: false,
        end_record_same: false,
        itinerary_end: vec![],
    };
    for x in [&mut a, &mut b, &mut c] {
        x.trace_enabled = true;
        x.trace.clear();
    }
    // Side by side, a second at a time, until they get there.
    while a.tick < end && still_doing(&a, r, seq, kind) {
        let (pa, pb, pc) = (a.resident_pos(r), b.resident_pos(r), c.resident_pos(r));
        if case.position_diff.is_none() && (pa != pb || pa != pc) {
            case.position_diff = Some(format!(
                "at {}: {:?} / loaded {:?} / replayed {:?}",
                fmt_tick(a.tick),
                pa,
                pb,
                pc
            ));
        }
        case.seconds_compared += 1;
        a.step();
        b.step();
        c.step();
    }
    if a.tick < end {
        case.arrived = Some(a.tick);
    }
    a.run_until(end);
    b.run_until(end);
    c.run_until(end);
    case.end_hashes = (a.state_hash(), b.state_hash(), c.state_hash());
    case.trace_lines = a.trace.len();
    case.trace_same = a.trace == b.trace && a.trace == c.trace;
    case.end_record_same = record(&a, r) == record(&b, r) && record(&a, r) == record(&c, r);
    case.save = save;
    case.itinerary_end = a
        .resident(r)
        .itinerary
        .iter()
        .filter(|s| s.at >= at(ec_sim_core::time::day_of(w.tick), 0, 0))
        .map(|s| step_line(&a, s))
        .collect();
    case
}

/// Watch a paired world from its watched day until a case of every kind
/// has been caught (or the search days run out).
fn find_cases(
    p: &mut Paired,
    kinds: &[Kind],
    out: &mut Vec<Case>,
    missing: &mut Vec<(&'static str, Kind)>,
) {
    // From six in the morning: people on their ordinary day's trips (the
    // small hours are when households move house or arrive).
    let start = at(p.day, 6, 0);
    let stop = at(p.day + SEARCH_DAYS, 0, 0);
    let mut w = p.w.clone();
    w.run_until(start);
    let mut seen: Vec<u64> = w.residents.iter().map(|r| r.trip_seq).collect();
    let mut riding: Vec<bool> = vec![false; w.residents.len()];
    // (tick, kind, who, trip seq or ride start)
    let mut pending: Vec<(Tick, Kind, ResidentId, u64)> = vec![];
    let mut done: Vec<Kind> = KINDS
        .iter()
        .copied()
        .filter(|k| !kinds.contains(k))
        .collect();
    while w.tick < stop && done.len() < KINDS.len() {
        let next_ev = w.events.keys().next().map(|k| k.0).unwrap_or(stop);
        let next_due = pending.iter().map(|x| x.0).min().unwrap_or(stop);
        let t = next_ev.min(next_due).min(stop);
        if t > w.tick {
            w.run_until(t);
            continue;
        }
        let due: Vec<(Tick, Kind, ResidentId, u64)> =
            pending.iter().copied().filter(|x| x.0 == w.tick).collect();
        pending.retain(|x| x.0 != w.tick);
        for (_, kind, r, seq) in due {
            if done.contains(&kind) || !still_doing(&w, r, seq, kind) {
                continue;
            }
            done.push(kind);
            // The day the case is in ends at the next midnight.
            let end = at(ec_sim_core::time::day_of(w.tick) + 1, 0, 0);
            out.push(run_case(p, &w, r, seq, kind, end));
        }
        if next_ev > w.tick {
            continue;
        }
        w.step();
        let now = w.tick - 1;
        seen.resize(w.residents.len(), 0);
        riding.resize(w.residents.len(), false);
        for r in &w.residents {
            let i = r.id.index();
            let on_bus = matches!(r.state, ResState::Riding { .. });
            if on_bus && !riding[i] && !done.contains(&Kind::Bus) {
                if let ResState::Riding { since, .. } = &r.state {
                    pending.push((now + 120, Kind::Bus, r.id, *since));
                }
            }
            riding[i] = on_bus;
            if r.trip_seq == seen[i] {
                continue;
            }
            seen[i] = r.trip_seq;
            match &r.state {
                ResState::Walking(t) if t.depart == now => {
                    let first = t.route.edges.first().map(|e| w.graph.edge(*e).kind);
                    if first == Some(EdgeKind::Stair) && !done.contains(&Kind::Stairs) {
                        pending.push((now + 5, Kind::Stairs, r.id, r.trip_seq));
                    } else if first != Some(EdgeKind::Stair)
                        && t.arrive >= t.depart + 120
                        && !done.contains(&Kind::Street)
                    {
                        pending.push((
                            now + (t.arrive - t.depart) / 2,
                            Kind::Street,
                            r.id,
                            r.trip_seq,
                        ));
                    }
                }
                ResState::Driving(t)
                    if t.depart == now && w.is_region(t.to) && !done.contains(&Kind::Driving) =>
                {
                    pending.push((now + 90, Kind::Driving, r.id, r.trip_seq));
                }
                _ => {}
            }
        }
        // One candidate of each kind at a time is enough.
        pending.sort();
        let mut kinds_seen: Vec<Kind> = vec![];
        pending.retain(|x| {
            if kinds_seen.contains(&x.1) {
                false
            } else {
                kinds_seen.push(x.1);
                true
            }
        });
    }
    for k in kinds {
        if !done.contains(k) {
            missing.push((p.name, *k));
        }
    }
}

/// The cases of `kinds` in one world, and the kinds never seen there (for
/// tests).
pub fn cases_in(mut p: Paired, kinds: &[Kind]) -> (Vec<Case>, Vec<(&'static str, Kind)>) {
    let (mut cases, mut missing) = (vec![], vec![]);
    find_cases(&mut p, kinds, &mut cases, &mut missing);
    (cases, missing)
}

pub fn run() -> T04Report {
    let mut cases = vec![];
    let mut missing = vec![];
    let walk_and_bus = [Kind::Stairs, Kind::Street, Kind::Bus];
    for mut p in [paired::village(), paired::dense()] {
        find_cases(&mut p, &walk_and_bus, &mut cases, &mut missing);
    }
    // A commuter driving to the towns: only an older village has one. Run
    // the lifecycle village on a day at a time until a household has
    // bought a car, then watch.
    let mut life = paired::lifecycle_village();
    let mut d = life.day;
    while life.w.transport.vehicles.is_empty() && d < life.day + 400 {
        d += 1;
        life.w.run_until(at(d, 0, 0));
    }
    while (d - 1) % 7 >= 5 {
        d += 1;
    }
    life.day = d;
    find_cases(&mut life, &[Kind::Driving], &mut cases, &mut missing);
    let order = |w: &str| match w {
        "Village" => 0,
        "Dense district" => 1,
        _ => 2,
    };
    cases.sort_by_key(|c| (order(c.world), c.kind));
    let mut checks = vec![];
    for c in &cases {
        let mut bad = vec![];
        if !c.save_same {
            bad.push("the loaded save does not save back the same".to_string());
        }
        if !c.replay_hash_same {
            bad.push("the journal replay is a different world at that second".into());
        }
        if !c.record_same_loaded || !c.record_same_replayed {
            bad.push("their record differs after loading or replay".into());
        }
        if let Some(d) = &c.position_diff {
            bad.push(format!("positions differ {d}"));
        }
        if c.end_hashes.0 != c.end_hashes.1 || c.end_hashes.0 != c.end_hashes.2 {
            bad.push(format!(
                "end of day {:016x} / {:016x} / {:016x}",
                c.end_hashes.0, c.end_hashes.1, c.end_hashes.2
            ));
        }
        if !c.trace_same {
            bad.push("event traces differ".into());
        }
        if !c.end_record_same {
            bad.push("their record differs at the end of the day".into());
        }
        checks.push(Check {
            name: format!("{}: {} {}", c.world, c.who, c.kind.label()),
            pass: c.pass(),
            detail: if bad.is_empty() {
                format!(
                    "caught {}; saved ({} KB), loaded and replayed: same world; same place every second for {} s{}; same {} trace lines and end of day {:016x}",
                    fmt_tick(c.at),
                    c.save_bytes / 1024,
                    c.seconds_compared,
                    c.arrived
                        .map(|t| format!(" until they arrived at {}", fmt_tick(t)))
                        .unwrap_or_default(),
                    c.trace_lines,
                    c.end_hashes.0
                )
            } else {
                bad.join("; ")
            },
        });
    }
    for (w, k) in &missing {
        checks.push(Check {
            name: format!("{w}: someone {}", k.label()),
            pass: false,
            detail: format!("nobody was {} in {SEARCH_DAYS} days", k.label()),
        });
    }
    T04Report {
        cases,
        missing,
        checks,
    }
}

pub fn markdown(rep: &T04Report, build: &str, wall: &str) -> String {
    let pass = rep.checks.iter().filter(|c| c.pass).count();
    let mut md = format!(
        "# T-04 G1: save, reload and replay with real people part way through a trip\n\n- Fixture: {T04_NAME} v{T04_VERSION} on {} v{} (village seed 0x{:X}, dense district seed 0x{:X})\n- Build: {build}\n- Wall time: {wall}\n- Checks: {pass} of {} pass\n\n",
        paired::PAIRED_NAME,
        paired::PAIRED_VERSION,
        paired::VILLAGE_SEED,
        paired::DENSE_SEED,
        rep.checks.len()
    );
    md.push_str("In each of the paired worlds (the village and the dense district, see the T-22 report), the first person caught on the stairs, walking along the street and riding the bus to the towns; and, since nobody in a young town can afford a car, the first commuter driving to the towns in the lifecycle village (150 homes, the `life` run) once a household there has bought one. At that second the world is saved and the save loaded, and the command journal is replayed on a blank map to the same second. The three copies run on side by side: the person must stand in the same place every second until they arrive, and at the end of the day the three worlds, every event since the save and the person's record (plan, itinerary, notes) must match.\n\n");
    md.push_str("| Result | Who | Detail |\n|---|---|---|\n");
    for c in &rep.checks {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail.replace('|', "/")
        ));
    }
    md.push_str("\n## Time and distance\n\nThe trips caught, as the clock and the map have them: walking is 1.3 m/s and stairs 10 s a storey; a drive to the towns is the way to the county boundary on the map and then 15 km on to the towns in 20 minutes (the region beyond the map).\n\n| World | Kind | Distance | Planned time | Average speed |\n|---|---|---|---|---|\n");
    for c in &rep.cases {
        if let Some((m, s)) = c.trip {
            md.push_str(&format!(
                "| {} | {} | {} m | {} min {} s | {:.1} m/s |\n",
                c.world,
                c.kind.label(),
                m,
                s / 60,
                s % 60,
                m as f64 / s.max(1) as f64
            ));
        }
    }
    for c in &rep.cases {
        md.push_str(&format!(
            "\n## {}: {} {}\n\n- Caught at {}: {}\n",
            c.world,
            c.who,
            c.kind.label(),
            fmt_tick(c.at),
            c.doing
        ));
        if !c.plan_left.is_empty() {
            md.push_str(
                "- Their plan for the rest of the day when caught (the trip under way first):\n",
            );
            for l in &c.plan_left {
                md.push_str(&format!("  - {l}\n"));
            }
        }
        if !c.itinerary_end.is_empty() {
            md.push_str("- Their day as it ended (the same in all three copies):\n");
            for l in &c.itinerary_end {
                md.push_str(&format!("  - {l}\n"));
            }
        }
    }
    md.push_str("\n## Not in this run\n\n- Partitions: the worlds are not yet split into districts, so nobody crosses from one to another (T-28 G1 comes with partitions).\n- A different machine: the Mac comparison is part of the gate run.\n");
    md
}
