//! Section 65 (T-33 at G4): the built features together in one world.
//!
//! The G4 region (seed 52 with Waterside, the T-12 review scene) is given
//! what the G4 sections added and what a player would do with it, in one
//! play-through: the map's ruined castle restored and reopened as a museum
//! with a footpath to its gate, a cottage placed exactly and raised, a rear
//! extension begun on a house, wild animals named and followed with notes
//! asked for, a wet spell, and public works switched from Creative to
//! Management after a preview. Then two weeks are lived. Every ten minutes
//! the world's invariants are checked (people, children's care, cars,
//! money); every hour what the view draws (animals at four distances,
//! collision scenes) is worked out and the world's hash compared; every day
//! the world is saved and reopened and the play-through goes on from the
//! reopened copy, while a twin goes on without reopening; at the end the
//! two must be the same world, and so must the journal replayed on a blank
//! map. What each step exercised is recorded against the launch register.

use crate::scene::scenes;
use crate::wildview::{wild_view, Eye};
use crate::P3;
use ec_sim::acceptance::Check;
use ec_sim::castle::{Job, Plan, Work};
use ec_sim::landmark::Use;
use ec_sim::review;
use ec_sim::works::WorksMode;
use ec_sim::{Command, World};
use ec_sim_core::ids::{AnimalId, BuildingId};
use ec_sim_core::time::{fmt_tick, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};
use std::time::Instant;

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;
const DAY: Tick = TICKS_PER_DAY;

/// How long the region is lived in after it is set up.
pub const DAYS: u64 = 14;

/// Where the map's ruin is founded: north of the line between the two
/// settlements, clear of both (its gate faces south).
pub const RUIN_AT: PosMm = PosMm::new(0, 40_000, 0);

/// One step of the play-through: when, what, and what the game said.
#[derive(Clone, Debug)]
pub struct Step {
    pub at: Tick,
    pub what: String,
    pub said: Result<String, String>,
}

/// What the run found.
#[derive(Clone, Debug, Default)]
pub struct G4Integrated {
    pub steps: Vec<Step>,
    pub days: u64,
    /// Invariant problems (first few, with when) and how many in all.
    pub problems: Vec<String>,
    pub problem_count: u64,
    pub checks_made: u64,
    pub views: u64,
    pub view_changed: u64,
    pub reopened: u64,
    pub reopen_differs: Vec<String>,
    pub twin_same: bool,
    pub replay_same: bool,
    pub residents: (usize, usize),
    pub households: (usize, usize),
    pub named: Vec<(AnimalId, String)>,
    pub named_after: Vec<(AnimalId, String, String)>,
    pub notes: usize,
    pub wet_max_um: i64,
    /// When the held rain was let go, and when the roads were next dry.
    pub rain_let_go: Option<Tick>,
    pub dried_at: Option<Tick>,
    pub preview_lines: usize,
    pub mode_after: String,
    pub visitors_in: u32,
    pub admission_p: i64,
    pub pub_p: i64,
    pub car_trips: u64,
    pub shop_sales: u64,
    pub cases: usize,
    pub cases_cleared: usize,
    /// Case notes, for the report.
    pub case_notes: Vec<String>,
    pub extension_done: bool,
    pub works_done: bool,
    pub secs_per_day: f64,
    /// Saves for the G4 review: (name, tick, save, where to look).
    pub snaps: Vec<(String, Tick, String, P3)>,
}

impl G4Integrated {
    fn step(&mut self, w: &mut World, what: &str, c: Command) -> bool {
        let at = w.tick;
        let said = w.submit(c);
        let ok = said.is_ok();
        self.steps.push(Step {
            at,
            what: what.into(),
            said,
        });
        ok
    }
}

/// The restoration: make safe what stands and restore the gatehouse, at
/// once (Creative, as a player starting a game would).
fn restoration(w: &World) -> Plan {
    let c = &w.castles.list[0];
    let jobs = (0..c.pieces.len() as u32)
        .map(|i| Job {
            piece: i,
            work: if c.pieces[i as usize].spec.kind == ec_sim::castle::Kind::Gatehouse {
                Work::Restore
            } else {
                Work::Consolidate
            },
        })
        .filter(|j| ec_sim::castle::estimate(c, j.piece as usize, j.work).total_p() > 0)
        .collect();
    Plan {
        castle: 0,
        jobs,
        instant: true,
    }
}

/// The nearest point of a street (a node with a street through it) to `p`.
fn nearest_street(w: &World, p: PosMm) -> Option<PosMm> {
    use ec_sim::geo::EdgeKind;
    w.graph
        .edges
        .iter()
        .filter(|e| e.kind == EdgeKind::Street)
        .flat_map(|e| [e.a, e.b])
        .map(|n| w.graph.node(n).pos)
        .min_by_key(|q| (q.dist_mm(p), q.x, q.y))
}

/// Set the region up as a player would, at the start (day 1).
fn set_up(w: &mut World, rep: &mut G4Integrated) {
    // The castle: founded, made safe with its gatehouse restored, a path to
    // its gate, opened as a museum.
    rep.step(
        w,
        "Found the map's ruined castle",
        Command::FoundRuin { at: RUIN_AT },
    );
    if !w.castles.list.is_empty() {
        let plan = restoration(w);
        rep.step(
            w,
            "Restore it at once (Creative)",
            Command::RestoreCastle { plan },
        );
        let gate = w.castles.list[0]
            .pieces
            .iter()
            .find(|p| p.spec.kind == ec_sim::castle::Kind::Gatehouse)
            .map(|p| p.spec.a);
        if let Some(g) = gate {
            let front = PosMm::new(g.x, g.y - 6_000, 0);
            if let Some(s) = nearest_street(w, front) {
                rep.step(
                    w,
                    "A footpath from the street to the gate",
                    Command::BuildRoad {
                        a: s,
                        b: front,
                        kind: ec_sim::geo::EdgeKind::Footpath,
                        bend: None,
                        raised: false,
                    },
                );
            }
        }
        rep.step(
            w,
            "Open it as a museum at £10",
            Command::ReopenCastle {
                castle: 0,
                opening: Use::Museum,
                admission_p: 1_000,
            },
        );
    }
    // A cottage placed exactly on a street near the castle, facing it, its
    // ground floor raised: the first free spot going round the castle, as a
    // player would find one.
    let mut placed = None;
    'spots: for r in [40_000i64, 70_000, 100_000] {
        for (dx, dy) in [(1, -1), (-1, -1), (1, 1), (-1, 1), (0, -1)] {
            let near = PosMm::new(RUIN_AT.x + dx * r, RUIN_AT.y + dy * r, 0);
            let Some(pose) = ec_sim::construction::street_pose(&w.graph, near, 3_000, 60_000)
            else {
                continue;
            };
            let c = Command::PlaceBuildingAt {
                def: "ec.cottage".into(),
                front: pose.front,
                face_x: pose.face.0,
                face_y: pose.face.1,
            };
            if w.clone().submit(c.clone()).is_ok() {
                placed = Some(c);
                break 'spots;
            }
        }
    }
    if let Some(c) = placed {
        let n = w.buildings.len() as u32;
        if rep.step(w, "Place a cottage exactly, facing the street", c) {
            rep.step(
                w,
                "Raise its ground floor 30 cm",
                Command::SetFloorRaise {
                    building: BuildingId(n),
                    mm: 300,
                },
            );
        }
    }
    // A rear extension begun on the first house of the first zone that
    // takes one.
    let houses: Vec<BuildingId> = w
        .zoning
        .zones
        .iter()
        .flat_map(|z| z.plots.iter().filter_map(|p| p.building))
        .collect();
    for b in houses {
        let mut t = w.clone();
        let ask = ec_sim::redevelop::Ask {
            building: b,
            work: ec_sim::redevelop::WorkKind::Extend,
            size_mm: 3_000,
            door_first: false,
            rehouse: false,
            delegate: false,
        };
        if t.submit(Command::StartProject { ask }).is_ok() {
            rep.step(
                w,
                "Begin a 3 m rear extension on a house",
                Command::StartProject { ask },
            );
            break;
        }
    }
    rep.step(
        w,
        "Ask for wildlife journal notes",
        Command::SetWildNotes { on: true },
    );
}

/// The first evening: name and follow the first two animals seen out.
fn name_animals(w: &mut World, rep: &mut G4Integrated) {
    let names = ["Bramble", "Ember"];
    let mut t = w.tick;
    let end = w.tick + DAY;
    while rep.named.len() < names.len() && t < end {
        w.run_until(t);
        let out: Vec<AnimalId> = w
            .wild_visible(w.tick)
            .into_iter()
            .map(|x| x.0)
            .filter(|a| !rep.named.iter().any(|n| n.0 == *a))
            .collect();
        if let Some(a) = out.first() {
            let name = names[rep.named.len()];
            if rep.step(
                w,
                &format!("Name {} {name}", w.animal_label(*a)),
                Command::NameAnimal {
                    animal: *a,
                    name: name.into(),
                },
            ) {
                rep.named.push((*a, name.into()));
            }
        }
        t += 10 * MIN;
    }
}

fn hash_views(w: &World) -> (u64, bool) {
    let h = w.state_hash();
    let (a, b) = w.wild_bounds();
    let mid = P3 {
        x: (a.x + b.x) as f32 / 2000.0,
        y: (a.y + b.y) as f32 / 2000.0,
        z: 0.0,
    };
    let mut n = 0;
    for (street, d) in [(true, 0.0), (false, 100.0), (false, 400.0), (false, 1500.0)] {
        let _ = wild_view(
            w,
            Eye {
                at: mid,
                dist_m: d,
                street,
            },
        );
        n += 1;
    }
    let _ = scenes(w);
    (n + 1, w.state_hash() != h)
}

/// The play-through on `w` until `end`, checking as it goes.
fn live_until(w: &mut World, rep: &mut G4Integrated, wet: &mut i64, end: Tick) {
    while w.tick < end {
        let t = w.tick;
        w.run_until(t + 10 * MIN);
        rep.checks_made += 1;
        let bad = w.check_invariants();
        if !bad.is_empty() {
            rep.problem_count += bad.len() as u64;
            if rep.problems.len() < 8 {
                rep.problems
                    .push(format!("{}: {}", fmt_tick(w.tick), bad.join("; ")));
            }
        }
        *wet = (*wet).max(w.surface.paving_um);
        if rep.rain_let_go.is_some()
            && rep.dried_at.is_none()
            && w.surface.paving_um < ec_sim::surface::DAMP_UM
        {
            rep.dried_at = Some(w.tick);
        }
        if w.tick.is_multiple_of(HOUR) {
            let (n, changed) = hash_views(w);
            rep.views += n;
            if changed {
                rep.view_changed += 1;
            }
        }
    }
}

/// Run the integrated play-through.
pub fn run(days: u64) -> G4Integrated {
    let started = Instant::now();
    let mut rep = G4Integrated {
        days,
        ..Default::default()
    };
    let scene = review::scene();
    let mut w = scene.w;
    set_up(&mut w, &mut rep);
    // Into the first evening, the animals out.
    w.run_until(18 * HOUR);
    name_animals(&mut w, &mut rep);
    rep.residents.0 = w.residents.len();
    rep.households.0 = w.households.len();
    let mut twin = w.clone();
    let mut wet = 0;
    let lived_from = Instant::now();
    // What the player does while the region lives, at these times: a wet
    // afternoon on day 3 (heavy rain held from noon for six hours), and
    // public works switched to Management on day 5, after a preview.
    let day3 = 2 * DAY;
    let mut todo: Vec<(Tick, &str, Command)> = vec![
        (
            day3 + 12 * HOUR,
            "Hold heavy rain from noon (six hours)",
            Command::HoldWeather {
                sky: Some(ec_sim::weather::Sky::Rain),
            },
        ),
        (
            day3 + 18 * HOUR,
            "Let the weather go again",
            Command::HoldWeather { sky: None },
        ),
        (
            4 * DAY + 18 * HOUR + 10 * MIN,
            "Switch public works to Management (after the preview)",
            Command::SetPublicWorks {
                mode: WorksMode::Management,
                grant_p: ec_sim::works::START_GRANT_P,
            },
        ),
    ];
    todo.reverse();
    let first = w.tick;
    for d in 0..days {
        let day_end = first + (d + 1) * DAY;
        while let Some((at, what, c)) = todo.last().cloned().filter(|x| x.0 <= day_end) {
            live_until(&mut w, &mut rep, &mut wet, at);
            twin.run_until(at);
            if let Command::SetPublicWorks { mode, grant_p } = &c {
                if let Ok(p) = w.preview_public_works(*mode, *grant_p) {
                    rep.preview_lines = p.lines.len();
                }
            }
            let let_go = matches!(c, Command::HoldWeather { sky: None });
            if let_go {
                rep.rain_let_go = Some(at);
            }
            rep.step(&mut w, what, c.clone());
            // A picture for the review: the castle open, as the rain stops
            // (the streets still wet).
            if let_go {
                rep.snaps.push((
                    "castle_after_rain".into(),
                    w.tick,
                    w.save_string(),
                    P3 {
                        x: RUIN_AT.x as f32 / 1000.0,
                        y: RUIN_AT.y as f32 / 1000.0,
                        z: 0.0,
                    },
                ));
            }
            let _ = twin.submit(c);
            todo.pop();
        }
        live_until(&mut w, &mut rep, &mut wet, day_end);
        let t = w.tick;
        twin.run_until(t);
        // Saved and reopened every day: the play-through goes on from the
        // reopened copy.
        let h = w.state_hash();
        match World::load_string(&w.save_string()) {
            Ok(again) if again.state_hash() == h => w = again,
            Ok(_) => rep
                .reopen_differs
                .push(format!("{}: reopened differently", fmt_tick(t))),
            Err(e) => rep
                .reopen_differs
                .push(format!("{}: did not open: {e:?}", fmt_tick(t))),
        }
        rep.reopened += 1;
    }
    rep.secs_per_day = lived_from.elapsed().as_secs_f64() / days.max(1) as f64;
    rep.wet_max_um = wet;
    rep.twin_same = twin.state_hash() == w.state_hash();
    rep.replay_same =
        ec_sim::regiongen_report::replay(review::SEED, &w).state_hash() == w.state_hash();
    rep.residents.1 = w.residents.len();
    rep.households.1 = w.households.len();
    rep.named_after = rep
        .named
        .iter()
        .map(|(a, n)| {
            let now = w
                .journal_entry(*a)
                .map(|e| e.name.clone())
                .unwrap_or_default();
            (*a, n.clone(), now)
        })
        .collect();
    rep.notes = w.wild_journal.notes.len();
    rep.mode_after = w.works.mode.label().to_string();
    if let Some(o) = w.landmarks.list.first() {
        rep.visitors_in = o.book.people_in;
        rep.admission_p = o.book.admission_p;
        rep.pub_p = o.book.spend_p;
    }
    rep.cases = w.emergency.cases.len();
    rep.cases_cleared = w
        .emergency
        .cases
        .iter()
        .filter(|c| c.scene.cleared.is_some())
        .count();
    rep.case_notes = w
        .emergency
        .cases
        .iter()
        .flat_map(|c| {
            c.notes
                .iter()
                .map(move |n| format!("{} {}: {}", c.id, fmt_tick(n.at), n.text))
        })
        .collect();
    rep.extension_done = w
        .redevelop
        .projects
        .iter()
        .any(|p| p.state == ec_sim::redevelop::ProjState::Done);
    rep.works_done = w.castles.list.first().is_some_and(|c| c.works.is_none());
    rep.car_trips = w.ledger.iter().filter(|e| e.reason == "fuel").count() as u64;
    rep.shop_sales = w
        .ledger
        .iter()
        .filter(|e| {
            e.reason == "retail sale"
                && e.amount > 0
                && matches!(e.to, ec_sim::model::Account::ShopTill(_))
        })
        .count() as u64;
    rep.snaps.push((
        "slice_end".into(),
        w.tick,
        w.save_string(),
        P3 {
            x: RUIN_AT.x as f32 / 1000.0,
            y: RUIN_AT.y as f32 / 1000.0,
            z: 0.0,
        },
    ));
    let _ = started;
    rep
}

/// The checks over a run.
pub fn checks(r: &G4Integrated) -> Vec<Check> {
    let check = |name: &str, pass: bool, detail: String| Check {
        name: name.into(),
        pass,
        detail,
    };
    let refused: Vec<String> = r
        .steps
        .iter()
        .filter_map(|s| s.said.as_ref().err().map(|e| format!("{}: {e}", s.what)))
        .collect();
    vec![
        check(
            "Every step of the play-through was accepted",
            refused.is_empty() && r.steps.len() >= 10,
            if refused.is_empty() {
                format!("{} steps", r.steps.len())
            } else {
                refused.join("; ")
            },
        ),
        check(
            "Every ten minutes: nobody lost, every child looked after, cars and money as their records say",
            r.problem_count == 0 && r.checks_made > 0,
            if r.problem_count == 0 {
                format!("{} checks over {} days", r.checks_made, r.days)
            } else {
                format!("{} problem(s): {}", r.problem_count, r.problems.join(" | "))
            },
        ),
        check(
            "Saved and reopened every day, the play-through going on from the reopened copy",
            r.reopen_differs.is_empty() && r.reopened == r.days,
            if r.reopen_differs.is_empty() {
                format!("{} reopenings, each the same world", r.reopened)
            } else {
                r.reopen_differs.join("; ")
            },
        ),
        check(
            "The reopened play-through ends as the twin that was never reopened",
            r.twin_same,
            format!("same world: {}", r.twin_same),
        ),
        check(
            "The journal replayed on a blank map gives the same world",
            r.replay_same,
            format!("same world: {}", r.replay_same),
        ),
        check(
            "What the view draws changes nothing (animals from four distances, collision scenes, every hour)",
            r.view_changed == 0 && r.views > 0,
            format!("{} views, {} changed the world", r.views, r.view_changed),
        ),
        check(
            "The castle restored, reached by its path and open: visitors came and paid",
            r.works_done && r.visitors_in > 0 && r.admission_p > 0,
            format!(
                "{} visitors in, £{:.2} at the door, £{:.2} at the pub",
                r.visitors_in,
                r.admission_p as f64 / 100.0,
                r.pub_p as f64 / 100.0
            ),
        ),
        check(
            "Named animals keep their names and numbers through every reopening",
            !r.named.is_empty() && r.named_after.iter().all(|(_, a, b)| a == b),
            r.named_after
                .iter()
                .map(|(id, a, b)| format!("{id} {a} -> {b}"))
                .collect::<Vec<_>>()
                .join("; "),
        ),
        check(
            "The wet spell wetted the roads and they dried again",
            r.wet_max_um >= ec_sim::surface::DAMP_UM && r.dried_at.is_some(),
            format!(
                "most water on the roads {} µm; rain let go {}, roads dry again {}",
                r.wet_max_um,
                r.rain_let_go.map(fmt_tick).unwrap_or_else(|| "never".into()),
                r.dried_at.map(fmt_tick).unwrap_or_else(|| "never".into())
            ),
        ),
        check(
            "Every collision in the region was answered and its scene cleared",
            r.cases_cleared == r.cases,
            format!("{} case(s), {} cleared", r.cases, r.cases_cleared),
        ),
        check(
            "The rear extension was built while the region lived",
            r.extension_done,
            format!("finished: {}", r.extension_done),
        ),
        check(
            "Public works switched to Management after a preview",
            r.preview_lines > 0 && r.mode_after == WorksMode::Management.label(),
            format!("{} preview lines; now {}", r.preview_lines, r.mode_after),
        ),
        check(
            "The region lived: households stayed, people drove to the towns and shopped",
            r.households.1 >= r.households.0 && r.car_trips > 0 && r.shop_sales > 0,
            format!(
                "households {} -> {}, residents {} -> {}; {} fuel payments, {} sales",
                r.households.0, r.households.1, r.residents.0, r.residents.1, r.car_trips, r.shop_sales
            ),
        ),
    ]
}

/// What the play-through exercised, against the launch register (GP) and
/// the Core tests (T), for the report.
pub fn exercised(r: &G4Integrated) -> Vec<String> {
    vec![
        format!(
            "GP-001 construction freedom: a cottage placed exactly on a street near the castle, facing it, its ground floor raised 30 cm ({} steps, none refused)",
            r.steps.len()
        ),
        "GP-020 roadworks: a street closed for works keeps nobody from their children (crates/sim/tests/integrated.rs, found here)".into(),
        format!(
            "GP-022 vehicle ownership: households drove their own cars to the towns ({} fuel payments)",
            r.car_trips
        ),
        format!(
            "GP-096 named wild animals: {} named on the first evening, the same names and numbers after {} reopenings; {} journal notes",
            r.named.len(),
            r.reopened,
            r.notes
        ),
        format!(
            "T-03 castle restoration and T-10 visitors: the ruin restored, a footpath to its gate, open as a museum: {} visitors in",
            r.visitors_in
        ),
        format!(
            "T-23 occupied redevelopment: a two-storey rear extension, 3 m deep, built while the family lived there (finished: {})",
            r.extension_done
        ),
        format!(
            "T-31 collisions and emergency response: {} case(s) in the region, {} cleared",
            r.cases, r.cases_cleared
        ),
        format!(
            "T-14 saves: saved and reopened {} times, the same world as a twin never reopened ({}) and as the journal replayed ({})",
            r.reopened, r.twin_same, r.replay_same
        ),
        format!(
            "Rain and wet roads (G4): heavy rain held six hours, the roads at most {} µm wet, dry again {}",
            r.wet_max_um,
            r.dried_at.map(fmt_tick).unwrap_or_else(|| "never".into())
        ),
        format!(
            "Public works: Creative to Management after a preview of {} lines",
            r.preview_lines
        ),
    ]
}

/// The report, as Markdown.
pub fn markdown(r: &G4Integrated, build: &str, wall: &str) -> String {
    let mut s = String::new();
    s.push_str("# T-33 at G4: the built features together in one region\n\n");
    s.push_str(&format!(
        "Build {build}; {wall}. `cargo run --release -p ec_headless -- t33g4`. The G4 region (seed 52 with Waterside, the T-12 review scene) given a play-through of what G3 and G4 built, then lived in for {} days: invariants every ten minutes, what the view draws every hour, saved and reopened every day. {:.2} s a game day.\n\n",
        r.days, r.secs_per_day
    ));
    let cs = checks(r);
    let pass = cs.iter().filter(|c| c.pass).count();
    s.push_str(&format!("**{pass} of {} checks pass.**\n\n", cs.len()));
    for c in &cs {
        s.push_str(&format!(
            "- **{}** {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    s.push_str("\n## The play-through\n\n");
    for st in &r.steps {
        let said = match &st.said {
            Ok(m) => m.clone(),
            Err(e) => format!("REFUSED: {e}"),
        };
        s.push_str(&format!("- {} {}: {said}\n", fmt_tick(st.at), st.what));
    }
    s.push_str("\n## What it exercised\n\n");
    for e in exercised(r) {
        s.push_str(&format!("- {e}\n"));
    }
    s.push_str("\n## Emergencies in the run\n\n");
    if r.case_notes.is_empty() {
        s.push_str("None.\n");
    }
    for n in &r.case_notes {
        s.push_str(&format!("- {n}\n"));
    }
    s.push_str("\n## Saves for pictures\n\n");
    for (name, t, _, p) in &r.snaps {
        s.push_str(&format!(
            "- `t33g4_{name}.ecsave` at {}, look at ({:.1}, {:.1}) m\n",
            fmt_tick(*t),
            p.x,
            p.y
        ));
    }
    s
}
