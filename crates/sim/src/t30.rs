//! T-30 G2: junction controls under fixed demand (SYS-02/10). Two fixtures
//! built from a blank map with player commands, each with households whose
//! cars come and go on a fixed timetable:
//!
//! - a rural T-junction: the main road to the county boundary, a lane off
//!   it to the south;
//! - a busy crossroads: lanes north and south, and a back lane from the end
//!   of the south lane round to the main road (a second way out).
//!
//! In the morning peak (04:00 to 04:15 timetable) some drivers set off for
//! the towns and others, who drove out earlier, come home. The same
//! timetable runs under each control: signs, a Stop sign, traffic lights,
//! a signal-plan change in the middle of the peak, and a banned turn. The
//! check keeps its own records (when each driver set off and arrived, the
//! longest queue it saw, every junction on every route) and compares them
//! with what the simulation reports.
//!
//! People on foot: the crossroads again, with the same drivers and people
//! walking from one arm to another through the junction in the same peak,
//! under unmarked crossings, zebras, pedestrian lights and traffic lights
//! with a green-man stage.

use crate::acceptance::Check;
use crate::geo::{CrossingKind, EdgeKind, Sign, Turn};
use crate::model::*;
use crate::settlement::MemberSpec;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_tick, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};
use std::collections::{BTreeMap, BTreeSet};

pub const T30_SEED: u64 = 0xEC00_0030_0001;
pub const T30_NAME: &str = "t30-junction-controls";
pub const T30_VERSION: u32 = 1;
/// The timetable: the first car sets off at 04:00 on day 1, the last by
/// 04:15. Controls change at 03:30.
pub const PEAK: (u64, u64) = (4, 0);
pub const WINDOW: Tick = 15 * MIN;
const MIN: Tick = TICKS_PER_MINUTE;
/// The G1 decision 8 bar: nobody waits longer than this to cross between
/// junctions before crossing or walking round.
const MINUTE: Tick = 60;
/// Everyone should be home or in the towns by then.
const LIMIT: Tick = 90 * MIN;

const SURNAMES: [&str; 12] = [
    "Ashby", "Barlow", "Cotton", "Dunmore", "Ellery", "Farrant", "Gale", "Hollis", "Ingram",
    "Jessop", "Kemble", "Lacey",
];

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

/// One arm of the junction with homes along it.
#[derive(Clone, Debug)]
pub struct Arm {
    pub name: &'static str,
    pub homes: Vec<PlaceId>,
    /// Drivers setting off for the towns, and coming home, in the peak.
    pub out: u32,
    pub home_coming: u32,
}

/// Someone walking through the junction in the peak.
#[derive(Clone, Debug)]
pub struct OnFoot {
    pub rid: ResidentId,
    pub arm: usize,
    pub to_arm: usize,
    pub dest: PlaceId,
    pub depart: Tick,
    /// Walking with them (those at the same place when they set off).
    pub with: Vec<ResidentId>,
}

/// A driver in the timetable.
#[derive(Clone, Debug)]
pub struct Timed {
    pub rid: ResidentId,
    pub arm: usize,
    /// Coming home from the towns (else setting off for them).
    pub inbound: bool,
    pub depart: Tick,
}

#[derive(Clone)]
pub struct Fixture {
    pub name: &'static str,
    pub w: World,
    /// The junction under test.
    pub j: JunctionId,
    /// The far corner of the back lane, if built (a route by the back lane
    /// passes it).
    pub back: Option<NodeId>,
    pub arms: Vec<Arm>,
    pub timetable: Vec<Timed>,
    /// People walking through the junction (the people-on-foot fixture).
    pub walks: Vec<OnFoot>,
    pub region: PlaceId,
}

/// A control set-up to try.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Control {
    /// Automatic defaults: main road priority, Give Way on the lanes.
    Signs,
    /// A Stop sign on the south lane.
    StopSign,
    /// Traffic lights, default plan.
    Lights,
    /// Lights; in the middle of the peak the plan changes to longer greens.
    LightsPlanChange,
    /// Default signs, and no right turn out of the south lane.
    NoRightTurn,
    /// Default signs; people cross where they like (unmarked crossings).
    OnFootUnmarked,
    /// Default signs, a zebra on every arm.
    OnFootZebras,
    /// Default signs, pedestrian lights on every arm.
    OnFootSignals,
    /// Traffic lights, with signal crossings on every arm (a green-man
    /// stage, all traffic on red).
    OnFootLights,
}

impl Control {
    pub fn label(self) -> &'static str {
        match self {
            Control::Signs => "Give Way on the lanes (defaults)",
            Control::StopSign => "Stop sign on the south lane",
            Control::Lights => "Traffic lights (green 7 to 30 s)",
            Control::LightsPlanChange => "Lights, plan changed to 10 to 45 s at 04:07:30",
            Control::NoRightTurn => "Defaults, no right turn out of the south lane",
            Control::OnFootUnmarked => "Unmarked crossings (defaults)",
            Control::OnFootZebras => "A zebra on every arm",
            Control::OnFootSignals => "Pedestrian lights on every arm",
            Control::OnFootLights => "Traffic lights with a green-man stage",
        }
    }
}

/// What one run under one control showed.
#[derive(Clone, Debug, Default)]
pub struct Outcome {
    pub control: String,
    pub drivers: usize,
    pub arrived: usize,
    pub not_set_off: Vec<String>,
    /// Through the junction in the run, per approach: (label, through,
    /// waited, longest wait, longest queue seen).
    pub approaches: Vec<(String, u64, Tick, Tick, usize)>,
    pub through: u64,
    pub waited: Tick,
    /// Delay against each driver's free-flow time (s): total and worst.
    pub delay: Tick,
    pub worst_delay: Tick,
    /// Mean door-to-door time (s).
    pub mean_trip: Tick,
    /// Drivers from the south lane routed by the back lane; their mean
    /// route length (m).
    pub by_back_lane: usize,
    pub south_out_route_m: i64,
    pub violations: Vec<String>,
    /// Junction passes the routes make (counted from the map) and the
    /// passes the junction rules handled.
    pub passes_on_map: u64,
    pub passes_controlled: u64,
    pub greens: u64,
    pub final_hash: u64,
    pub end: Tick,
    /// When the most vehicles were queued at the junction, and how many.
    pub busiest: (Tick, usize),
    /// People on foot: how many set off and arrived, roads they were to
    /// cross at the junction (from their routes) and crossings counted
    /// there, time lost waiting at the kerb (total and worst), vehicles
    /// giving way to them, and green-man stages.
    pub walkers: usize,
    pub walked: usize,
    pub legs_planned: u64,
    pub legs_crossed: u64,
    pub walk_wait: Tick,
    pub walk_worst: Tick,
    pub gave_way: u64,
    pub walk_stages: u64,
    /// Waiting at the junction's kerbs only (total and worst, from the
    /// crossings' own counts), and crossings of the street away from the
    /// junction (from the door's side of the road): how many, total and
    /// worst wait.
    pub kerb_wait: Tick,
    pub kerb_worst: Tick,
    /// People who gave up waiting to cross between junctions and walked
    /// round to the junction to cross there (G1 decision 8), and when each
    /// was first seen doing so.
    pub walked_round: usize,
    pub round_at: Vec<(ResidentId, Tick)>,
    pub street_crossings: u64,
    pub street_wait: Tick,
    pub street_worst: Tick,
    /// The longest wait seen at a kerb between junctions however it ended:
    /// crossed there, given up to walk round, or still waiting at the end.
    /// Watched second by second here, apart from the crossing counts.
    pub street_held_worst: Tick,
    /// Contact between bodies: incidents, drivers braking for someone in
    /// the road, and the pairs checked.
    pub incidents: usize,
    pub incident_lines: Vec<String>,
    pub brakes: u64,
    pub pair_ticks: u64,
    /// When the most people waited at the kerb, and how many; when the most
    /// vehicles were held for people on foot, and how many.
    pub kerb_busiest: (Tick, usize),
    pub yield_busiest: (Tick, usize),
}

fn road(w: &mut World, a: (i64, i64), b: (i64, i64)) {
    w.submit(Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .unwrap_or_else(|e| panic!("T-30 road {a:?}-{b:?}: {e}"));
}

fn cottage(w: &mut World, x: i64, y: i64, rot: u32) -> Option<PlaceId> {
    w.submit(Command::PlaceBuilding {
        def: "ec.cottage".into(),
        front: m(x, y),
        rot,
    })
    .ok()?;
    let b = BuildingId(w.buildings.len() as u32 - 1);
    w.places.iter().find(|p| p.building == b).map(|p| p.id)
}

/// Homes along an arm: both sides, every 10 m from 20 m out.
fn homes_along(w: &mut World, dir: (i64, i64), len: i64) -> Vec<PlaceId> {
    let mut v = Vec::new();
    let mut d = 20;
    while d <= len - 10 {
        let (x, y) = (dir.0 * d, dir.1 * d);
        let sides = if dir.1 == 0 {
            [(x, 6, 0), (x, -6, 2)]
        } else {
            [(-6, y, 1), (6, y, 3)]
        };
        for (x, y, rot) in sides {
            if let Some(p) = cottage(w, x, y, rot) {
                v.push(p);
            }
        }
        d += 10;
    }
    v
}

/// splitmix64, for the timetable's jitter only.
fn mix(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9E37_79B9_7F4A_7C15);
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Build a fixture: the main road from the county boundary west to the
/// junction at (0, 0) and on 300 m; lanes as listed; homes along the west
/// arm and the lanes; one driver per home that is in the timetable.
fn build(
    name: &'static str,
    seed: u64,
    north: bool,
    back_lane: bool,
    demand: [(u32, u32); 3],
    on_foot: u32,
) -> Fixture {
    let mut w = World::blank(seed);
    w.submit(Command::SetSettlement {
        enabled: false,
        max_households: 0,
    })
    .expect("no settlers");
    road(&mut w, (300, 0), (0, 0));
    road(&mut w, (0, 0), (-300, 0));
    road(&mut w, (0, 0), (0, -250));
    if north {
        road(&mut w, (0, 0), (0, 250));
    }
    let mut back = None;
    if back_lane {
        road(&mut w, (0, -250), (200, -250));
        road(&mut w, (200, -250), (200, 0));
    }
    let mut arms = vec![Arm {
        name: "Main Street west",
        homes: homes_along(&mut w, (-1, 0), 300),
        out: demand[0].0,
        home_coming: demand[0].1,
    }];
    arms.push(Arm {
        name: "South Lane",
        homes: homes_along(&mut w, (0, -1), 250),
        out: demand[1].0,
        home_coming: demand[1].1,
    });
    if north {
        arms.push(Arm {
            name: "North Lane",
            homes: homes_along(&mut w, (0, 1), 250),
            out: demand[2].0,
            home_coming: demand[2].1,
        });
    }
    let node_at = |w: &World, x: i64, y: i64| {
        w.graph
            .nodes
            .iter()
            .find(|n| n.pos == m(x, y))
            .map(|n| n.id)
            .expect("node")
    };
    let j = w
        .junctions
        .junction_at(node_at(&w, 0, 0))
        .expect("the junction")
        .id;
    if back_lane {
        back = Some(node_at(&w, 200, -250));
    }
    let region = w.region_place().expect("the towns");
    // Households move in at once; each driver's household buys a car.
    let mut timetable = Vec::new();
    let mut k = 0usize;
    let peak = at(1, PEAK.0, PEAK.1);
    let mut households = Vec::new();
    for (ai, arm) in arms.iter().enumerate() {
        let n = (arm.out + arm.home_coming) as usize;
        // Two drivers in each home, a car each.
        assert!(
            arm.homes.len() * 2 >= n,
            "{}: {} homes",
            arm.name,
            arm.homes.len()
        );
        let mut drivers = Vec::new();
        for home in arm.homes.iter().take(n.div_ceil(2)) {
            let first = w.residents.len() as u32;
            w.submit(Command::InviteHousehold {
                home: *home,
                surname: format!(
                    "{} {}",
                    SURNAMES[households.len() % SURNAMES.len()],
                    households.len() + 1
                ),
                members: ["Sam", "Alex"]
                    .iter()
                    .map(|g| MemberSpec {
                        given: (*g).into(),
                        age: 40,
                        job: None,
                        sociable: Some(0),
                    })
                    .collect(),
                kin: None,
            })
            .expect("invite");
            households.push((*home, ResidentId(first)));
            drivers.push((*home, ResidentId(first)));
            drivers.push((*home, ResidentId(first + 1)));
        }
        for (i, (home, rid)) in drivers.into_iter().take(n).enumerate() {
            k += 1;
            let home = &home;
            let inbound = i >= arm.out as usize;
            let (slot, count) = if inbound {
                (i - arm.out as usize, arm.home_coming)
            } else {
                (i, arm.out)
            };
            let gap = WINDOW / count.max(1) as Tick;
            let jitter = mix(seed ^ ((ai as u64) << 32) ^ (k as u64)) % (gap / 2).max(1);
            // Those coming home set off from the towns early enough to reach
            // the county boundary in the window.
            let lead = if inbound {
                w.drive_times(region, *home, 0).before
            } else {
                0
            };
            timetable.push(Timed {
                rid,
                arm: ai,
                inbound,
                depart: peak + slot as Tick * gap + jitter - lead,
            });
        }
    }
    // People on foot: one in each of the next empty homes along each arm,
    // walking to a home on another arm, timed to reach the junction in the
    // peak.
    let mut walks = Vec::new();
    if on_foot > 0 {
        let spare: Vec<Vec<PlaceId>> = arms
            .iter()
            .map(|a| {
                let used = ((a.out + a.home_coming) as usize).div_ceil(2);
                a.homes[used..].to_vec()
            })
            .collect();
        let gap = WINDOW / on_foot as Tick;
        let jn = w.junctions.junctions[j.index()].node;
        let jpos = w.graph.node(jn).pos;
        for (ai, homes) in spare.iter().enumerate() {
            assert!(
                homes.len() >= on_foot as usize,
                "{}: spare homes",
                arms[ai].name
            );
            for i in 0..on_foot as usize {
                let home = homes[i];
                let first = w.residents.len() as u32;
                w.submit(Command::InviteHousehold {
                    home,
                    surname: format!("Walker {}", walks.len() + 1),
                    members: vec![MemberSpec {
                        given: "Robin".into(),
                        age: 30,
                        job: None,
                        sociable: Some(0),
                    }],
                    kin: None,
                })
                .expect("invite a walker");
                let to_arm = (ai + 1 + i % (arms.len() - 1)) % arms.len();
                let dest = spare[to_arm][(i / 2) % on_foot as usize];
                // Reach the junction a slot into the window.
                let hp = w.graph.node(w.place(home).node).pos;
                let dist = (hp.x - jpos.x).abs() + (hp.y - jpos.y).abs();
                let lead = (dist / crate::folk::WALK_MM_PER_TICK) as Tick;
                let jitter = mix(seed ^ 0x0F00 ^ ((ai as u64) << 32) ^ i as u64) % (gap / 2).max(1);
                walks.push(OnFoot {
                    rid: ResidentId(first),
                    arm: ai,
                    to_arm,
                    dest,
                    depart: (peak + i as Tick * gap + jitter).saturating_sub(lead),
                    with: Vec::new(),
                });
            }
        }
        walks.sort_by_key(|x| (x.depart, x.rid));
    }
    w.run_until(at(1, 1, 0));
    for t in &timetable {
        let h = w.resident(t.rid).household;
        let home = w.resident(t.rid).home;
        w.households[h.index()].cash_p += 400_000;
        w.ledger.push(LedgerEntry {
            tick: w.tick,
            ledger: Ledger::Money,
            from: Account::External,
            to: Account::Household(h),
            amount: 400_000,
            reason: "savings brought from the region".into(),
            reference: None,
        });
        w.buy_car(h, home);
    }
    // Those coming home in the peak drove out earlier, a minute apart.
    let mut early = at(1, 2, 0);
    for t in timetable.iter().filter(|t| t.inbound) {
        w.run_until(early);
        w.drive_now(t.rid, region)
            .unwrap_or_else(|e| panic!("early drive out: {e}"));
        early += MIN;
    }
    timetable.sort_by_key(|t| (t.depart, t.rid));
    Fixture {
        name,
        w,
        j,
        back,
        arms,
        timetable,
        walks,
        region,
    }
}

pub fn rural(seed: u64) -> Fixture {
    build(
        "Rural T-junction",
        seed,
        false,
        false,
        [(30, 12), (24, 12), (0, 0)],
        0,
    )
}

pub fn crossroads(seed: u64) -> Fixture {
    build(
        "Busy crossroads",
        seed,
        true,
        true,
        [(60, 24), (40, 16), (40, 16)],
        0,
    )
}

/// People on foot at the busy crossroads: the same drivers, and eight
/// people from each arm walking through the junction to another arm.
pub fn crossroads_on_foot(seed: u64) -> Fixture {
    build(
        "Busy crossroads with people on foot",
        seed,
        true,
        true,
        [(60, 24), (40, 16), (40, 16)],
        8,
    )
}

/// The south lane's approach to the junction, and the main road towards the
/// towns.
fn south_and_east(w: &World, j: JunctionId) -> (ApproachId, ApproachId) {
    let aps = &w.junctions.junctions[j.index()].approaches;
    let find = |f: &dyn Fn((i64, i64)) -> bool| {
        *aps.iter()
            .find(|a| f(w.junctions.approach(**a).dir))
            .unwrap()
    };
    (find(&|d| d.1 < -900), find(&|d| d.0 > 900))
}

/// Set `control` up at junction `j` (from a fixture at 03:30).
pub(crate) fn apply_control(w: &mut World, j: JunctionId, control: Control) {
    let (south, east) = south_and_east(w, j);
    let set = |w: &mut World, c: Command| {
        w.submit(c).unwrap_or_else(|e| panic!("{control:?}: {e}"));
    };
    match control {
        Control::Signs => {}
        Control::StopSign => set(
            w,
            Command::SetApproachSign {
                approach: south,
                sign: Sign::Stop,
            },
        ),
        Control::Lights | Control::LightsPlanChange => set(
            w,
            Command::SetJunctionLights {
                junction: j,
                on: true,
            },
        ),
        Control::NoRightTurn => {
            let mv = w
                .junctions
                .live_movements(j)
                .find(|m| m.from == south && m.to == east)
                .map(|m| (m.id, m.turn))
                .unwrap();
            assert_eq!(mv.1, Turn::Right);
            set(
                w,
                Command::SetTurnAllowed {
                    movement: mv.0,
                    allowed: false,
                },
            )
        }
        Control::OnFootUnmarked => {}
        Control::OnFootZebras | Control::OnFootSignals | Control::OnFootLights => {
            if control == Control::OnFootLights {
                set(
                    w,
                    Command::SetJunctionLights {
                        junction: j,
                        on: true,
                    },
                );
            }
            let kind = if control == Control::OnFootZebras {
                CrossingKind::Zebra
            } else {
                CrossingKind::Signal
            };
            let xs: Vec<CrossingId> = w
                .junctions
                .crossings
                .iter()
                .filter(|c| c.junction == j && !c.removed)
                .map(|c| c.id)
                .collect();
            for c in xs {
                set(w, Command::SetCrossing { crossing: c, kind });
            }
        }
    }
}

/// Run the fixture's timetable under `control`, from 03:30 (when the
/// control is set) until everyone is home or in the towns. With `save_at`,
/// the run is saved then and the rest is run from the loaded save.
pub fn run(f: &Fixture, control: Control, save_at: Option<Tick>) -> Outcome {
    run_world(f, control, save_at, None).0
}

/// As `run`, stopping at `stop_at` if given; also returns the world as it
/// is then (for screenshots).
pub fn run_world(
    f: &Fixture,
    control: Control,
    save_at: Option<Tick>,
    stop_at: Option<Tick>,
) -> (Outcome, World) {
    let mut w = f.w.clone();
    let j = f.j;
    let mut out = Outcome {
        control: control.label().into(),
        drivers: f.timetable.len(),
        ..Default::default()
    };
    w.run_until(at(1, 3, 30));
    apply_control(&mut w, j, control);
    let set = |w: &mut World, c: Command| {
        w.submit(c).unwrap_or_else(|e| panic!("{control:?}: {e}"));
    };
    let peak = at(1, PEAK.0, PEAK.1);
    let start = f.timetable[0]
        .depart
        .min(peak)
        .min(f.walks.first().map_or(peak, |x| x.depart));
    w.run_until(start);
    let aps = w.junctions.junctions[j.index()].approaches.clone();
    let s0: Vec<ApproachStats> = aps.iter().map(|a| w.traffic.stats(*a)).collect();
    let xings: Vec<CrossingId> = aps
        .iter()
        .filter_map(|a| w.junctions.crossing_on(*a).map(|c| c.id))
        .collect();
    let x0: Vec<CrossingStats> = xings.iter().map(|c| w.walkers.stats(*c)).collect();
    let c0 = w.contact.stats.clone();
    let inc0 = w.contact.incidents.len();
    out.walkers = f.walks.len();
    // Per walker: free arrival, arrival.
    let mut walk_free: BTreeMap<ResidentId, Tick> = BTreeMap::new();
    let mut walk_in: BTreeMap<ResidentId, Tick> = BTreeMap::new();
    // Per walker: roads to cross at the junction as planned at the door;
    // those who walked round to the junction (counted once).
    let mut legs_at_door: BTreeMap<ResidentId, u64> = BTreeMap::new();
    let mut round: BTreeSet<ResidentId> = BTreeSet::new();
    // Per walker: since when they have been seen waiting at a kerb between
    // junctions (the wait under way as of the last second).
    let mut street_held: BTreeMap<ResidentId, Tick> = BTreeMap::new();
    let mut next_walk = 0usize;
    let greens0 = w.traffic.lights(j).map_or(0, |l| l.greens);
    let mut longest_q = vec![0usize; aps.len()];
    // Per driver: free-flow arrival, set-off tick, arrival tick.
    let mut free: BTreeMap<ResidentId, Tick> = BTreeMap::new();
    let mut set_off: BTreeMap<ResidentId, Tick> = BTreeMap::new();
    let mut arrived: BTreeMap<ResidentId, Tick> = BTreeMap::new();
    let mut last_seen: BTreeMap<ResidentId, (u32, u32)> = BTreeMap::new();
    let back_node = f.back;
    let mut south_lens: Vec<i64> = Vec::new();
    let mut next = 0usize;
    let plan_change = peak + WINDOW / 2;
    let limit = peak + LIMIT;
    let mut saved = false;
    loop {
        let now = w.tick;
        if save_at == Some(now) && !saved {
            w = World::load_string(&w.save_string()).expect("T-30 reload");
            saved = true;
        }
        if control == Control::LightsPlanChange && now == plan_change {
            set(
                &mut w,
                Command::SetSignalPlan {
                    junction: j,
                    min_green: 10,
                    max_green: 45,
                },
            );
        }
        while next < f.timetable.len() && f.timetable[next].depart <= now {
            let t = &f.timetable[next];
            next += 1;
            let dest = if t.inbound {
                w.resident(t.rid).home
            } else {
                f.region
            };
            match w.drive_now(t.rid, dest) {
                Ok(()) => {
                    let ResState::Driving(tr) = &w.resident(t.rid).state else {
                        unreachable!()
                    };
                    free.insert(t.rid, tr.arrive);
                    set_off.insert(t.rid, now);
                    // Junction passes on this route, counted from the map.
                    out.passes_on_map += junction_passes(&w, &tr.route);
                    if t.arm == 1 && !t.inbound {
                        south_lens.push(tr.route.length_mm / 1000);
                        if back_node.is_some_and(|n| tr.route.nodes.contains(&n)) {
                            out.by_back_lane += 1;
                        }
                    }
                }
                Err(e) => out
                    .not_set_off
                    .push(format!("{}: {e}", w.resident(t.rid).name)),
            }
        }
        while next_walk < f.walks.len() && f.walks[next_walk].depart <= now {
            let x = &f.walks[next_walk];
            next_walk += 1;
            match w.walk_now(x.rid, x.dest, &x.with) {
                Ok(()) => {
                    let ResState::Walking(tr) = &w.resident(x.rid).state else {
                        unreachable!()
                    };
                    walk_free.insert(x.rid, tr.arrive);
                    let legs = w
                        .walk_kerbs(&tr.route)
                        .iter()
                        .filter(|k| k.junction == Some(j))
                        .map(|k| k.legs.len() as u64)
                        .sum::<u64>();
                    out.legs_planned += legs;
                    legs_at_door.insert(x.rid, legs);
                }
                Err(e) => out
                    .not_set_off
                    .push(format!("{} (on foot): {e}", w.resident(x.rid).name)),
            }
        }
        w.run_until(now + 1);
        // Gave up crossing between junctions this second: the roads they
        // now cross at the junction replace those planned at the door.
        for (rid, legs) in &legs_at_door {
            if round.contains(rid) {
                continue;
            }
            let Some(x) = w.walkers.walker(*rid).filter(|x| x.replan.is_some()) else {
                continue;
            };
            let now_legs: u64 = x
                .kerbs
                .iter()
                .filter(|k| k.junction == Some(j))
                .map(|k| k.legs.len() as u64)
                .sum();
            out.legs_planned = out.legs_planned + now_legs - legs;
            round.insert(*rid);
            out.round_at.push((*rid, w.tick));
            // The wait they gave up, to the tick they gave it up.
            if let (Some(rp), Some(since)) = (&x.replan, street_held.get(rid)) {
                out.street_held_worst = out.street_held_worst.max(rp.at - since);
            }
        }
        // Waiting at a kerb between junctions now (not down in the road).
        street_held.clear();
        for x in &w.walkers.walkers {
            if x.held && x.down_mm.is_none() && x.kerb().is_some_and(|k| k.junction.is_none()) {
                street_held.insert(x.who, x.held_at);
                out.street_held_worst = out.street_held_worst.max(w.tick - x.held_at);
            }
        }
        // Arrived this second.
        let came: Vec<ResidentId> = walk_free
            .keys()
            .filter(|r| !walk_in.contains_key(r))
            .filter(|r| matches!(w.resident(**r).state, ResState::At(_)))
            .copied()
            .collect();
        for rid in came {
            walk_in.insert(rid, now);
        }
        let v = w.vehicle_violations();
        if !v.is_empty() && out.violations.len() < 20 {
            out.violations
                .extend(v.into_iter().map(|x| format!("{}: {x}", fmt_tick(w.tick))));
        }
        if let Some(jt) = w.traffic.at(j) {
            let mut all = 0;
            for (i, a) in aps.iter().enumerate() {
                let q = jt.queue(*a).len();
                longest_q[i] = longest_q[i].max(q);
                all += q;
            }
            if all > out.busiest.1 {
                out.busiest = (w.tick, all);
            }
        }
        if !f.walks.is_empty() {
            let at_kerb = w
                .walkers
                .walkers
                .iter()
                .filter(|x| x.held && x.kerb().is_some_and(|k| k.junction == Some(j)))
                .count();
            if at_kerb > out.kerb_busiest.1 {
                out.kerb_busiest = (w.tick, at_kerb);
            }
            let held = w
                .traffic
                .movers
                .iter()
                .filter(|m| {
                    m.why.starts_with(crate::crossings::FOR_PEOPLE)
                        || m.why.starts_with("stopped at the pedestrian")
                })
                .count();
            if held > out.yield_busiest.1 {
                out.yield_busiest = (w.tick, held);
            }
        }
        if stop_at == Some(w.tick) {
            return (out, w);
        }
        for rid in set_off.keys() {
            if arrived.contains_key(rid) {
                continue;
            }
            if let Some(c) = w.transport.driven_by(*rid) {
                if let Some(mv) = w.traffic.mover(MoverId::Car(c)) {
                    last_seen.insert(*rid, (mv.controls.len() as u32, mv.next));
                }
            }
            if matches!(w.resident(*rid).state, ResState::At(_)) {
                arrived.insert(*rid, w.tick);
            }
        }
        let done = next >= f.timetable.len()
            && arrived.len() == set_off.len()
            && next_walk >= f.walks.len()
            && walk_in.len() == walk_free.len();
        if done || w.tick >= limit {
            break;
        }
    }
    out.end = w.tick;
    out.arrived = arrived.len();
    for (i, a) in aps.iter().enumerate() {
        let s = w.traffic.stats(*a);
        let (t, wt) = (s.through - s0[i].through, s.waited - s0[i].waited);
        let (x, y) = w.junctions.approach(*a).dir;
        let label = if y < -900 {
            "South Lane".to_string()
        } else if y > 900 {
            "North Lane".to_string()
        } else if x > 0 {
            "Main Street from the east".to_string()
        } else {
            "Main Street from the west".to_string()
        };
        out.approaches.push((label, t, wt, s.longest, longest_q[i]));
        out.through += t;
        out.waited += wt;
    }
    let mut total = 0;
    for (rid, t) in &arrived {
        let d = t.saturating_sub(free[rid]);
        out.delay += d;
        out.worst_delay = out.worst_delay.max(d);
        total += t - set_off[rid];
    }
    out.mean_trip = total.checked_div(arrived.len() as Tick).unwrap_or(0);
    out.south_out_route_m = if south_lens.is_empty() {
        0
    } else {
        south_lens.iter().sum::<i64>() / south_lens.len() as i64
    };
    out.passes_controlled = last_seen.values().map(|(n, _)| *n as u64).sum();
    for (rid, (n, k)) in &last_seen {
        if n != k {
            out.violations.push(format!(
                "{} passed {k} of {n} junction controls",
                w.resident(*rid).name
            ));
        }
    }
    out.greens = w.traffic.lights(j).map_or(0, |l| l.greens) - greens0;
    out.walked = walk_in.len();
    for (rid, t) in &walk_in {
        let d = t.saturating_sub(walk_free[rid]);
        out.walk_wait += d;
        out.walk_worst = out.walk_worst.max(d);
    }
    for (c, s0) in xings.iter().zip(&x0) {
        let s = w.walkers.stats(*c);
        out.legs_crossed += s.across - s0.across;
        out.gave_way += s.gave_way - s0.gave_way;
        out.walk_stages = out.walk_stages.max(s.walk_stages - s0.walk_stages);
        out.kerb_wait += s.waited - s0.waited;
        out.kerb_worst = out.kerb_worst.max(s.longest);
    }
    out.walked_round = round.len();
    let cs = &w.contact.stats;
    out.street_crossings = cs.street_crossings - c0.street_crossings;
    out.street_wait = cs.street_waited - c0.street_waited;
    out.street_worst = cs.street_longest;
    out.street_held_worst = out.street_held_worst.max(out.street_worst);
    out.incidents = w.contact.incidents.len() - inc0;
    out.brakes = u64::from(cs.brakes - c0.brakes);
    out.pair_ticks = cs.pair_ticks - c0.pair_ticks;
    let inv = w.check_invariants();
    out.violations.extend(inv);
    out.incident_lines = w.incident_lines().into_iter().skip(inc0).take(3).collect();
    out.final_hash = w.state_hash();
    (out, w)
}

/// Junctions a route passes through (in on one arm, out on another), from
/// the map alone.
fn junction_passes(w: &World, r: &ec_sim_core::Route) -> u64 {
    let mut n = 0;
    for i in 1..r.nodes.len().saturating_sub(1) {
        let Some(j) = w.junctions.junction_at(r.nodes[i]) else {
            continue;
        };
        let arm = |e: EdgeId| {
            j.approaches
                .iter()
                .any(|a| w.junctions.approach(*a).edge == e)
        };
        if arm(r.edges[i - 1]) && arm(r.edges[i]) && r.edges[i - 1] != r.edges[i] {
            n += 1;
        }
    }
    n
}

/// The whole T-30 G2 run: both fixtures under each control, twice for
/// determinism, and once through a save in the middle of the peak.
#[derive(Clone, Debug, Default)]
pub struct T30Report {
    pub seed: u64,
    pub scenarios: Vec<(String, String, Vec<Outcome>)>,
    pub checks: Vec<Check>,
}

impl T30Report {
    fn check(&mut self, name: &str, pass: bool, detail: impl Into<String>) {
        self.checks.push(Check {
            name: name.into(),
            pass,
            detail: detail.into(),
        });
    }
}

pub fn report(seed: u64) -> T30Report {
    let mut rep = T30Report {
        seed,
        ..Default::default()
    };
    let fixtures = [
        (
            rural(seed),
            vec![Control::Signs, Control::StopSign, Control::Lights],
        ),
        (
            crossroads(seed),
            vec![
                Control::Signs,
                Control::Lights,
                Control::LightsPlanChange,
                Control::NoRightTurn,
            ],
        ),
        (
            crossroads_on_foot(seed),
            vec![
                Control::OnFootUnmarked,
                Control::OnFootZebras,
                Control::OnFootSignals,
                Control::OnFootLights,
            ],
        ),
    ];
    let peak = at(1, PEAK.0, PEAK.1);
    for (f, controls) in fixtures {
        let demand = f
            .arms
            .iter()
            .map(|a| {
                format!(
                    "{}: {} set off for the towns, {} come home",
                    a.name, a.out, a.home_coming
                )
            })
            .collect::<Vec<_>>()
            .join("; ");
        let demand = if f.walks.is_empty() {
            demand
        } else {
            format!(
                "{demand}; and {} people on foot, {} from each arm, walking to another arm through the junction",
                f.walks.len(),
                f.walks.len() / f.arms.len()
            )
        };
        let mut outs = Vec::new();
        for c in controls {
            let o = run(&f, c, None);
            let again = run(&f, c, None);
            let via_save = run(&f, c, Some(peak + WINDOW / 3));
            let tag = format!("{}, {}", f.name, c.label());
            let on_foot = if o.walkers > 0 {
                format!(", {} of {} on foot", o.walked, o.walkers)
            } else {
                String::new()
            };
            rep.check(
                &format!("{tag}: everyone set off and arrived"),
                o.not_set_off.is_empty() && o.arrived == o.drivers && o.walked == o.walkers,
                format!(
                    "{} of {} drivers{on_foot} arrived by {}{}",
                    o.arrived,
                    o.drivers,
                    fmt_tick(o.end),
                    if o.not_set_off.is_empty() {
                        String::new()
                    } else {
                        format!("; not set off: {}", o.not_set_off.join(", "))
                    }
                ),
            );
            rep.check(
                &format!("{tag}: no conflicting admissions, stranded queues or lost agents"),
                o.violations.is_empty(),
                if o.violations.is_empty() {
                    "vehicle and junction checks every second, invariants at the end: none"
                        .to_string()
                } else {
                    o.violations.join("; ")
                },
            );
            rep.check(
                &format!("{tag}: no junction passed without its control"),
                o.passes_on_map == o.passes_controlled,
                format!(
                    "{} junction passes on the routes, {} let in by the rules",
                    o.passes_on_map, o.passes_controlled
                ),
            );
            if o.walkers > 0 {
                rep.check(
                    &format!("{tag}: every road crossed on foot was counted at its crossing"),
                    o.legs_planned == o.legs_crossed,
                    format!(
                        "{} roads to cross on the walkers' routes, {} crossings counted",
                        o.legs_planned, o.legs_crossed
                    ),
                );
                rep.check(
                    &format!("{tag}: no one on foot, and no dog, touched a vehicle"),
                    o.incidents == 0 && o.brakes == 0,
                    format!(
                        "bodies swept every quarter metre: {} close vehicle-body pairs checked, {} contacts, {} drivers had to brake{}",
                        o.pair_ticks,
                        o.incidents,
                        o.brakes,
                        o.incident_lines
                            .iter()
                            .map(|l| format!("; {l}"))
                            .collect::<String>()
                    ),
                );
            }
            if o.walkers > 0 {
                rep.check(
                    &format!("{tag}: nobody waited over a minute to cross between junctions (G1 decision 8)"),
                    o.street_held_worst <= MINUTE,
                    format!(
                        "longest wait at a kerb between junctions {} s, counting waits given up and waits still going (longest before crossing there {} s); {} walked round to the junction instead",
                        o.street_held_worst, o.street_worst, o.walked_round
                    ),
                );
            }
            rep.check(
                &format!("{tag}: deterministic, and through a save mid-peak"),
                o.final_hash == again.final_hash && o.final_hash == via_save.final_hash,
                format!(
                    "{:016x} / {:016x} / {:016x}",
                    o.final_hash, again.final_hash, via_save.final_hash
                ),
            );
            outs.push(o);
        }
        rep.scenarios.push((f.name.into(), demand, outs));
    }
    // Behaviour checks across controls.
    let find = |rep: &T30Report, s: usize, c: Control| {
        rep.scenarios[s]
            .2
            .iter()
            .find(|o| o.control == c.label())
            .cloned()
            .unwrap()
    };
    let signs = find(&rep, 0, Control::Signs);
    let stop = find(&rep, 0, Control::StopSign);
    // (through, waited) for the lane and for the main road.
    let split = |o: &Outcome| {
        let (mut lane, mut main) = ((0u64, 0), (0u64, 0));
        for a in &o.approaches {
            let x = if a.0 == "South Lane" {
                &mut lane
            } else {
                &mut main
            };
            x.0 += a.1;
            x.1 += a.2;
        }
        (lane, main)
    };
    let (l_gw, m_gw) = split(&signs);
    let (l_stop, _) = split(&stop);
    rep.check(
        "Rural T: the Stop sign costs the lane more time than Give Way",
        l_stop.1 > l_gw.1 && l_stop.1 >= l_stop.0 * crate::traffic::STOP_DWELL,
        format!(
            "the lane waited {}s with Give Way and {}s with the Stop sign ({} vehicles, at least {}s each)",
            l_gw.1,
            l_stop.1,
            l_stop.0,
            crate::traffic::STOP_DWELL
        ),
    );
    let mean = |x: (u64, Tick)| tenths(x.1, x.0);
    rep.check(
        "Rural T: with signs the main road has priority over the lane",
        m_gw.1 * l_gw.0.max(1) <= l_gw.1 * m_gw.0.max(1),
        format!("mean wait: main road {}s, lane {}s", mean(m_gw), mean(l_gw)),
    );
    let lights = find(&rep, 1, Control::Lights);
    let change = find(&rep, 1, Control::LightsPlanChange);
    rep.check(
        "Crossroads: the lights take turns and change for traffic",
        lights.greens > 0 && change.greens > 0,
        format!(
            "{} greens with the default plan, {} with the plan change",
            lights.greens, change.greens
        ),
    );
    rep.check(
        "Crossroads: a new plan with longer greens changes the lights less often",
        change.greens < lights.greens,
        format!("{} greens, against {}", change.greens, lights.greens),
    );
    let ban = find(&rep, 1, Control::NoRightTurn);
    let cross_signs = find(&rep, 1, Control::Signs);
    rep.check(
        "Crossroads: with no right turn out of the south lane, its drivers go by the back lane",
        ban.by_back_lane > 0
            && cross_signs.by_back_lane == 0
            && ban.south_out_route_m > cross_signs.south_out_route_m,
        format!(
            "by the back lane: {} of them with the ban, {} without; mean route {} m against {} m",
            ban.by_back_lane,
            cross_signs.by_back_lane,
            ban.south_out_route_m,
            cross_signs.south_out_route_m
        ),
    );
    // People on foot.
    let unmarked = find(&rep, 2, Control::OnFootUnmarked);
    let zebras = find(&rep, 2, Control::OnFootZebras);
    let signals = find(&rep, 2, Control::OnFootSignals);
    let walk_lights = find(&rep, 2, Control::OnFootLights);
    let per = |o: &Outcome| tenths(o.walk_wait, o.walked as u64);
    rep.check(
        "On foot: at zebras drivers give way and people wait less at the junction's kerbs than at unmarked crossings",
        zebras.kerb_wait < unmarked.kerb_wait && zebras.gave_way > 0,
        format!(
            "{}s waiting at the kerbs in all at zebras against {}s unmarked (whole walk: {}s a walker against {}s); drivers gave way {} times against {}",
            zebras.kerb_wait,
            unmarked.kerb_wait,
            per(&zebras),
            per(&unmarked),
            zebras.gave_way,
            unmarked.gave_way
        ),
    );
    let cycle =
        crate::crossings::PEL_CLEAR + crate::crossings::PEL_TRAFFIC + crate::crossings::PEL_AMBER;
    rep.check(
        "On foot: pedestrian lights stop the traffic for the green man, and nobody waits at them more than a cycle",
        signals.walk_stages > 0 && signals.kerb_worst <= cycle + crate::traffic::HEADWAY * 2,
        format!(
            "{} green men; worst wait at the lights {}s (a cycle from the end of a green man is {}s, plus a vehicle clearing the crossing)",
            signals.walk_stages, signals.kerb_worst, cycle
        ),
    );
    rep.check(
        "On foot: traffic lights give people a stage of their own, at a cost to drivers",
        walk_lights.walk_stages > 0
            && walk_lights.delay * (lights.arrived.max(1) as Tick)
                > lights.delay * (walk_lights.arrived.max(1) as Tick),
        format!(
            "{} green-man stages; mean driver delay {}s against {}s at the lights without them",
            walk_lights.walk_stages,
            tenths(walk_lights.delay, walk_lights.arrived as u64),
            tenths(lights.delay, lights.arrived as u64)
        ),
    );
    rep
}

/// `a / b` to one decimal place.
fn tenths(a: Tick, b: u64) -> String {
    if b == 0 {
        return "0.0".into();
    }
    let t = a * 10 / b;
    format!("{}.{}", t / 10, t % 10)
}

/// The report as Markdown (the build line is the caller's).
pub fn markdown(rep: &T30Report, build: &str, wall: &str) -> String {
    let mut md = String::new();
    md.push_str("# T-30 G2: junction controls under fixed demand\n\n");
    md.push_str(&format!(
        "- Fixture: {T30_NAME} v{T30_VERSION}\n- Seed: 0x{:X}\n- Build: {build}\n- Two junctions built from a blank map with player commands. The same timetable of drivers runs under each control: some set off for the towns between 04:00 and 04:15, others (who drove out at 02:00) come home in the same window. Controls are set at 03:30.\n- Each run is made twice from scratch and once through a save a third of the way into the peak; vehicle and junction checks run every second.\n- Wall time: {wall}\n\n",
        rep.seed
    ));
    let pass = rep.checks.iter().filter(|c| c.pass).count();
    md.push_str(&format!(
        "{} of {} checks pass.\n\n| Result | Check | Detail |\n|---|---|---|\n",
        pass,
        rep.checks.len()
    ));
    for c in &rep.checks {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail.replace('|', "/")
        ));
    }
    for (name, demand, outs) in &rep.scenarios {
        md.push_str(&format!("\n## {name}\n\nDemand: {demand}.\n\n"));
        md.push_str("| Control | Through the junction | Waiting there (s, all vehicles) | Mean wait (s) | Delay per trip (s, mean / worst) | Greens |\n|---|---|---|---|---|---|\n");
        for o in outs {
            md.push_str(&format!(
                "| {} | {} | {} | {} | {} / {} | {} |\n",
                o.control,
                o.through,
                o.waited,
                tenths(o.waited, o.through),
                tenths(o.delay, o.arrived as u64),
                o.worst_delay,
                if o.greens > 0 {
                    o.greens.to_string()
                } else {
                    "-".into()
                }
            ));
        }
        md.push_str("\nBy approach (through / waited s / longest queue seen):\n\n| Control | ");
        let labels: Vec<String> = outs[0].approaches.iter().map(|a| a.0.clone()).collect();
        md.push_str(&labels.join(" | "));
        md.push_str(" |\n|---|");
        md.push_str(&"---|".repeat(labels.len()));
        md.push('\n');
        for o in outs {
            md.push_str(&format!("| {} |", o.control));
            for a in &o.approaches {
                md.push_str(&format!(" {} / {} / {} |", a.1, a.2, a.4));
            }
            md.push('\n');
        }
        if outs.iter().any(|o| o.walkers > 0) {
            md.push_str("\nPeople on foot (roads crossed at the junction; time lost on the whole walk against walking with nobody about; waiting at the junction's kerbs alone; crossings of the street away from the junction, from the door's side of the road):\n\n| Control | Arrived | Roads crossed | Lost per walker (s, mean / worst) | At the junction's kerbs (s, total / worst) | Away from the junction (crossings, s total / worst) | Walked round to the junction | Vehicles gave way | Green men | Contacts | Drivers braked |\n|---|---|---|---|---|---|---|---|---|---|---|\n");
            for o in outs {
                md.push_str(&format!(
                    "| {} | {} of {} | {} | {} / {} | {} / {} | {}: {} / {} | {} | {} | {} | {} | {} |\n",
                    o.control,
                    o.walked,
                    o.walkers,
                    o.legs_crossed,
                    tenths(o.walk_wait, o.walked as u64),
                    o.walk_worst,
                    o.kerb_wait,
                    o.kerb_worst,
                    o.street_crossings,
                    o.street_wait,
                    o.street_worst,
                    o.walked_round,
                    o.gave_way,
                    if o.walk_stages > 0 {
                        o.walk_stages.to_string()
                    } else {
                        "-".into()
                    },
                    o.incidents,
                    o.brakes
                ));
            }
        }
    }
    md.push_str("\n## Not in this run\n\n- Comparison across fidelity tiers: only the detailed tier exists so far; the comparison is made when the coarser tiers are built.\n- Zebras and signal crossings away from junctions: people cross away from a junction only where their door is on the other side of the street, by a gap in the traffic.\n");
    md
}
