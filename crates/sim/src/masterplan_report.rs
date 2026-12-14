//! Section 67 report (T-24 at G5): a masterplan drawn over the seeded
//! region, land kept, groups edited, and phases built now and on their
//! days: `ec_headless masterplan`.
//!
//! Seed 52 (Brackford and Alderfield) is lived in for two days. On day 3
//! at 09:00 the player puts public works on the council's own money
//! (Management, no start-up grant) and keeps land: a green belt across the
//! gap between the villages (Linnet Meadows), a conservation area over
//! Brackford's old west end (Brackford Old Town) and a corridor kept free
//! for a link road (Pump Lane link). They zone both sides of the lane west
//! out of Brackford and leave the zones to build themselves as homes are
//! wanted; the zones reach into the conservation area and the green belt.
//! Then they draw a masterplan: Linnet Fields, a street east of Brackford
//! with houses both sides (phase 1); a copy of it 230 m north as a template
//! (phase 2), first without and then with a road joining it on; the link
//! road with a bus stop on the kept land (phase 3); a school, a surgery
//! and a fire station on a new street at Alderfield, more than its council
//! has even with the school paid for by a grant (phase 4); and, by
//! mistake, a cottage in the green belt. On day 4
//! they look at previews, take the mistake off, and try moves, turns,
//! undo and redo. On day 5 they build phase 1 and set phases 2, 3 and 4
//! for days 7, 6 and 8. On day 8 they try to build by hand on kept land
//! and in the green belt, and to build phase 4 though Alderfield cannot pay;
//! on day 9 they lift the kept corridor; on day 10 they build a plot in
//! the conservation area themselves. The world is lived in to the end of
//! day 16: every hour its invariants are checked and every new building is
//! checked against the land kept; every day it is saved and reopened and
//! goes on from the reopened copy, while a twin goes on without; until
//! phase 1 is built, a third copy that is given every command but the
//! plan's is checked to be the same world.

use crate::acceptance::Check;
use crate::geo::EdgeKind;
use crate::masterplan::{outlines_meet, PlanEdit, ReserveKind};
use crate::model::*;
use crate::regiongen::Plan;
use crate::world::{Command, World};
use crate::zoning::ZoneKind;
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of, fmt_tick, TICKS_PER_DAY, TICKS_PER_HOUR};
use ec_sim_core::{PosMm, Tick};
use std::collections::BTreeSet;

pub const SEED: u64 = 52;
pub const SETTLE_DAYS: u64 = 2;
pub const END_DAY: u64 = 16;
/// The copy of Linnet Fields is this far north, m.
pub const COPY_NORTH_M: i64 = 230;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn rect(x0: i64, y0: i64, x1: i64, y1: i64) -> Vec<PosMm> {
    vec![m(x0, y0), m(x1, y0), m(x1, y1), m(x0, y1)]
}

fn road(a: (i64, i64), b: (i64, i64)) -> Command {
    Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    }
}

fn place(def: &str, x: i64, y: i64, rot: u32) -> Command {
    Command::PlaceBuilding {
        def: def.into(),
        front: m(x, y),
        rot,
    }
}

/// The green belt across the gap between the villages.
pub fn green_belt() -> Vec<PosMm> {
    rect(-600, -300, -110, 200)
}

/// Brackford's old west end.
pub fn old_town() -> Vec<PosMm> {
    rect(-20, -100, 120, 60)
}

/// The corridor kept for the link road (an L along it, the second
/// school's ground in its corner).
pub fn link_corridor() -> Vec<PosMm> {
    vec![
        m(318, -170),
        m(440, -170),
        m(440, -20),
        m(340, -20),
        m(340, -130),
        m(318, -130),
    ]
}

/// Linnet Fields' street runs north from the regional road at this x, m.
pub const FIELDS_X: i64 = 360;

/// Linnet Fields' houses: both sides of the street from y = 150
/// southwards to y = 12, a cottage then a pair of terraced houses in turn,
/// 3 m apart, each facing the street.
fn linnet_houses() -> Vec<Command> {
    let mut v = Vec::new();
    for (side_x, rot) in [(FIELDS_X - 7, 1u32), (FIELDS_X + 7, 3u32)] {
        let mut y = 150;
        let mut i = 0;
        loop {
            let (def, wid) = if i % 2 == 0 {
                ("ec.cottage", 8)
            } else {
                ("ec.terrace_pair", 12)
            };
            if y - wid < 12 {
                break;
            }
            v.push(place(def, side_x, y - wid / 2, rot));
            y -= wid + 3;
            i += 1;
        }
    }
    v
}

/// The report's land and plan, drawn at once on seed 52's region (for a
/// look at it in the game: `EC_PLAN`): the three pieces of land kept,
/// Linnet Fields (phase 1), its copy north with the road joining it on
/// (phase 2), the link road and bus stop (phase 3) and Alderfield's civic
/// street (phase 4). What each command said, in order.
pub fn sketch(w: &mut World) -> Vec<Result<String, String>> {
    let mut said = Vec::new();
    for (kind, name, area) in [
        (ReserveKind::GreenBelt, "Linnet Meadows", green_belt()),
        (ReserveKind::Conservation, "Brackford Old Town", old_town()),
        (ReserveKind::Kept, "Pump Lane link", link_corridor()),
    ] {
        said.push(w.submit(Command::Reserve {
            kind,
            name: name.into(),
            area,
        }));
    }
    // Draws one draft; the group it went in (a new one for group 0).
    fn plan(
        w: &mut World,
        said: &mut Vec<Result<String, String>>,
        group: u32,
        phase: u32,
        work: Command,
    ) -> u32 {
        said.push(w.submit(Command::PlanWork {
            group,
            phase,
            work: Box::new(work),
        }));
        w.masterplan.draft.next_group
    }
    let fields = plan(w, &mut said, 0, 1, road((FIELDS_X, 0), (FIELDS_X, 160)));
    for h in linnet_houses() {
        plan(w, &mut said, fields, 1, h);
    }
    let edits = [
        PlanEdit::Name {
            group: fields,
            name: "Linnet Fields".into(),
        },
        PlanEdit::Copy {
            group: fields,
            dx: 0,
            dy: COPY_NORTH_M * 1000,
        },
    ];
    for edit in edits {
        said.push(w.submit(Command::EditPlan { edit }));
    }
    let north = w.masterplan.draft.next_group;
    for edit in [
        PlanEdit::Name {
            group: north,
            name: "Linnet Fields North".into(),
        },
        PlanEdit::SetPhase {
            group: north,
            phase: 2,
        },
    ] {
        said.push(w.submit(Command::EditPlan { edit }));
    }
    plan(
        w,
        &mut said,
        north,
        2,
        road((FIELDS_X, 160), (FIELDS_X, COPY_NORTH_M)),
    );
    let link = plan(w, &mut said, 0, 3, road((323, -149), (390, -149)));
    plan(w, &mut said, link, 3, road((390, -149), (390, 0)));
    plan(w, &mut said, link, 3, place("ec.bus_stop", 382, -60, 1));
    let civic = plan(w, &mut said, 0, 4, road((-650, -54), (-650, 120)));
    plan(w, &mut said, civic, 4, place("ec.school", -643, 60, 3));
    plan(w, &mut said, civic, 4, place("ec.surgery", -657, 20, 1));
    plan(
        w,
        &mut said,
        civic,
        4,
        place("ec.fire_station", -643, 100, 3),
    );
    for (group, name) in [(link, "Pump Lane link"), (civic, "Alderfield civic street")] {
        said.push(w.submit(Command::EditPlan {
            edit: PlanEdit::Name {
                group,
                name: name.into(),
            },
        }));
    }
    said
}

fn lerp(a: PosMm, b: PosMm, num: i64, den: i64) -> PosMm {
    PosMm::new(
        a.x + (b.x - a.x) * num / den,
        a.y + (b.y - a.y) * num / den,
        0,
    )
}

#[derive(Clone, Debug, Default)]
pub struct PlanReport {
    pub checks: Vec<Check>,
    pub panels: Vec<(String, Vec<String>)>,
}

impl PlanReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(r: &mut PlanReport, name: &str, pass: bool, detail: String) {
    r.checks.push(Check {
        name: name.into(),
        pass,
        detail,
    });
}

/// The map as built and simulated: everything but the plan and the
/// journal of commands.
fn map_hash(w: &World) -> u64 {
    w.hash_without(&["masterplan", "journal"])
}

fn plan_only(c: &Command) -> bool {
    matches!(
        c,
        Command::PlanWork { .. }
            | Command::EditPlan { .. }
            | Command::BuildPhase { .. }
            | Command::SchedulePhase { .. }
    )
}

/// The corners of a footprint, in order, to compare outlines.
fn sorted(mut q: Vec<PosMm>) -> Vec<(i64, i64)> {
    let mut v: Vec<(i64, i64)> = q.drain(..).map(|p| (p.x, p.y)).collect();
    v.sort();
    v
}

/// The world, its twin, and (until phase 1) the copy given no plan.
struct Ctx {
    w: World,
    twin: World,
    bare: Option<World>,
    said: Vec<(Tick, String, Result<String, String>)>,
    hours: u64,
    problems: Vec<String>,
    problem_count: u64,
    reopened: u64,
    reopen_bad: Vec<String>,
    /// Hours the copy without the plan was compared, and when it differed.
    bare_hours: u64,
    bare_bad: Vec<String>,
    /// Buildings standing when the land was kept.
    kept_from: usize,
    /// Plots the player built by hand.
    by_hand: BTreeSet<(usize, usize)>,
    /// New buildings on kept land that should not be there.
    audit_bad: Vec<String>,
    audited: BTreeSet<usize>,
    /// The lowest the paying council's money went.
    low_p: i64,
    /// Drafts refused.
    plan_bad: Vec<String>,
}

impl Ctx {
    fn go(&mut self, c: Command) -> Result<String, String> {
        self.twin.run_until(self.w.tick);
        if let Some(b) = self.bare.as_mut() {
            if !plan_only(&c) {
                let _ = b.submit(c.clone());
            }
        }
        let _ = self.twin.submit(c.clone());
        let label = crate::world::command_label(&c);
        let plots_before: Vec<(usize, usize)> = self.built_plots();
        let r = self.w.submit(c.clone());
        if r.is_ok() && matches!(c, Command::DevelopPlot { .. } | Command::DevelopZone { .. }) {
            for p in self.built_plots() {
                if !plots_before.contains(&p) {
                    self.by_hand.insert(p);
                }
            }
        }
        self.said.push((self.w.tick, label, r.clone()));
        r
    }

    fn built_plots(&self) -> Vec<(usize, usize)> {
        let mut v = Vec::new();
        for (zi, z) in self.w.zoning.zones.iter().enumerate() {
            for (pi, p) in z.plots.iter().enumerate() {
                if p.building.is_some() {
                    v.push((zi, pi));
                }
            }
        }
        v
    }

    /// Every building put up since the land was kept, against the land
    /// kept now.
    fn audit(&mut self) {
        let plan_quads: Vec<Vec<(i64, i64)>> = self
            .w
            .masterplan
            .draft
            .items
            .iter()
            .filter(|i| i.built.is_some())
            .filter_map(|i| {
                let (def, pose) = crate::construction::placing(&i.work)?;
                let d = self.w.find_def(def)?;
                Some(sorted(pose.ok()?.corners(&d).to_vec()))
            })
            .collect();
        let plot_of = |w: &World, b: BuildingId| {
            w.zoning.zones.iter().enumerate().find_map(|(zi, z)| {
                z.plots
                    .iter()
                    .position(|p| p.building == Some(b))
                    .map(|pi| (zi, pi))
            })
        };
        for f in self.w.graph.footprints.clone() {
            let b = f.building.index();
            if b < self.kept_from || self.audited.contains(&b) {
                continue;
            }
            self.audited.insert(b);
            let def = self.w.building_defs[b].clone();
            let quad = f.corners().to_vec();
            for r in self.w.reserves_under(&quad) {
                let bad = match r.kind {
                    ReserveKind::GreenBelt => {
                        !matches!(def.as_str(), "ec.farmyard" | "ec.bus_stop" | "ec.station")
                    }
                    ReserveKind::Kept => !plan_quads.contains(&sorted(quad.clone())),
                    ReserveKind::Conservation => {
                        plot_of(&self.w, f.building).is_some_and(|p| !self.by_hand.contains(&p))
                    }
                };
                if bad && self.audit_bad.len() < 6 {
                    self.audit_bad.push(format!(
                        "{}: {} ({def}) in {}",
                        fmt_tick(self.w.tick),
                        self.w.buildings[b].name,
                        r.name
                    ));
                }
            }
        }
    }

    fn to(&mut self, t: Tick) {
        while self.w.tick < t {
            let next = (((self.w.tick / TICKS_PER_HOUR) + 1) * TICKS_PER_HOUR).min(t);
            self.w.run_until(next);
            self.hours += 1;
            let p = self.w.check_invariants();
            if !p.is_empty() {
                self.problem_count += p.len() as u64;
                if self.problems.len() < 6 {
                    self.problems
                        .push(format!("{}: {}", fmt_tick(self.w.tick), p.join("; ")));
                }
            }
            self.audit();
            self.low_p = self.low_p.min(self.w.balance(Account::Parish));
            if let Some(b) = self.bare.as_mut() {
                b.run_until(next);
                self.bare_hours += 1;
                if map_hash(b) != map_hash(&self.w) && self.bare_bad.len() < 4 {
                    self.bare_bad.push(fmt_tick(next));
                }
            }
            if next.is_multiple_of(TICKS_PER_DAY) {
                self.day_end();
            }
        }
    }

    fn day_end(&mut self) {
        let t = self.w.tick;
        self.twin.run_until(t);
        let h = self.w.state_hash();
        match World::load_string(&self.w.save_string()) {
            Ok(again) if again.state_hash() == h => self.w = again,
            Ok(_) => self
                .reopen_bad
                .push(format!("{}: reopened differently", fmt_tick(t))),
            Err(e) => self
                .reopen_bad
                .push(format!("{}: did not open: {e:?}", fmt_tick(t))),
        }
        if self.twin.state_hash() != self.w.state_hash() && self.reopen_bad.len() < 6 {
            self.reopen_bad
                .push(format!("{}: differs from the twin", fmt_tick(t)));
        }
        self.reopened += 1;
    }

    fn plan(&mut self, group: u32, phase: u32, work: Command) -> Result<String, String> {
        self.go(Command::PlanWork {
            group,
            phase,
            work: Box::new(work),
        })
    }

    fn edit(&mut self, e: PlanEdit) -> Result<String, String> {
        self.go(Command::EditPlan { edit: e })
    }
}

fn settled() -> (World, Plan) {
    let g = crate::regiongen::generate(SEED).expect("seed 52 makes a region");
    let mut w = g.w;
    w.run_until(SETTLE_DAYS * TICKS_PER_DAY);
    (w, g.plan)
}

/// The road of a lane section.
fn lane_road(w: &World, plan: &Plan, section: usize) -> Option<RoadId> {
    let (a, b, _) = plan.link.get(section)?;
    w.roads
        .iter()
        .find(|r| !r.removed && r.a == m(a.0, a.1) && r.b == m(b.0, b.1))
        .map(|r| r.id)
}

fn last(said: &[(Tick, String, Result<String, String>)]) -> &Result<String, String> {
    &said.last().expect("said something").2
}

fn short(r: &Result<String, String>) -> String {
    match r {
        Ok(m) => m.clone(),
        Err(e) => format!("refused: {e}"),
    }
}

pub fn run() -> PlanReport {
    let mut r = PlanReport::default();
    let (start, lane) = settled();
    let mut c = Ctx {
        w: start.clone(),
        twin: start.clone(),
        bare: Some(start.clone()),
        said: Vec::new(),
        hours: 0,
        problems: Vec::new(),
        problem_count: 0,
        reopened: 0,
        reopen_bad: Vec::new(),
        bare_hours: 0,
        bare_bad: Vec::new(),
        kept_from: start.buildings.len(),
        by_hand: BTreeSet::new(),
        audit_bad: Vec::new(),
        audited: BTreeSet::new(),
        low_p: start.balance(Account::Parish),
        plan_bad: Vec::new(),
    };

    // ---------------------------------------------------- day 3: keep land
    c.to(at(3, 9, 0));
    let standing = c.w.buildings.len();
    c.go(Command::SetPublicWorks {
        mode: crate::works::WorksMode::Management,
        grant_p: 0,
    })
    .expect("Management");
    let map_before_keep = map_hash(&c.w);
    let mut kept_said = Vec::new();
    for (kind, name, area) in [
        (ReserveKind::GreenBelt, "Linnet Meadows", green_belt()),
        (ReserveKind::Conservation, "Brackford Old Town", old_town()),
        (ReserveKind::Kept, "Pump Lane link", link_corridor()),
    ] {
        kept_said.push(short(&c.go(Command::Reserve {
            kind,
            name: name.into(),
            area,
        })));
    }
    let kept_ok = c.w.masterplan.draft.reserves.len() == 3
        && c.w.masterplan.draft.reserves.iter().all(|r| r.live())
        && map_hash(&c.w) == map_before_keep
        && c.w.buildings.len() == standing;
    let old_inside =
        c.w.graph
            .footprints
            .iter()
            .filter(|f| outlines_meet(&old_town(), &f.corners()))
            .count();
    check(
        &mut r,
        "Land kept three ways: a green belt, a conservation area and a corridor kept free; nothing on the map changes",
        kept_ok && old_inside > 0,
        format!(
            "{}. The {old_inside} buildings already in Brackford Old Town stay; the map is the same (hash of every part but the plan and the journal unchanged)",
            kept_said.join("; ")
        ),
    );

    // The lane west out of Brackford, zoned both sides and left to build
    // itself as homes are wanted.
    let mut auto_zones = Vec::new();
    let mut zone_said = Vec::new();
    for section in [0usize, 1] {
        let Some(rd) = lane_road(&c.w, &lane, section) else {
            zone_said.push(format!("no lane section {section}"));
            continue;
        };
        let (a, b) = (c.w.roads[rd.index()].a, c.w.roads[rd.index()].b);
        let (a, b) = (lerp(a, b, 1, 12), lerp(a, b, 11, 12));
        for left in [true, false] {
            let before = c.w.zoning.zones.len();
            let s = c.go(Command::ZoneFrontage {
                a,
                b,
                left,
                kind: ZoneKind::Semi,
            });
            zone_said.push(short(&s));
            if c.w.zoning.zones.len() > before {
                auto_zones.push(before);
                let _ = c.go(Command::SetZoneAuto {
                    zone: before as u32,
                    on: true,
                });
            }
        }
    }
    let held_all: Vec<(usize, usize)> = auto_zones
        .iter()
        .flat_map(|z| (0..c.w.zoning.zones[*z].plots.len()).map(move |p| (*z, p)))
        .filter(|(z, p)| c.w.plot_held(*z, *p).is_some())
        .collect();
    let held_auto: Vec<(usize, usize)> = auto_zones
        .iter()
        .flat_map(|z| (0..c.w.zoning.zones[*z].plots.len()).map(move |p| (*z, p)))
        .filter(|(z, p)| c.w.plot_held_auto(*z, *p))
        .collect();
    let plots_total: usize = auto_zones
        .iter()
        .map(|z| c.w.zoning.zones[*z].plots.len())
        .sum();

    // The masterplan.
    let map_before_plan = map_hash(&c.w);
    let parts_before: Vec<(&str, String)> = crate::persist::chunks(&c.w)
        .into_iter()
        .filter(|(n, _)| *n != "masterplan" && *n != "journal")
        .collect();
    let mut plan_bad: Vec<String> = Vec::new();
    fn try_plan(c: &mut Ctx, g: u32, ph: u32, w: Command) {
        if let Err(e) = c.plan(g, ph, w) {
            c.plan_bad.push(e);
        }
    }
    try_plan(&mut c, 0, 1, road((FIELDS_X, 0), (FIELDS_X, 160)));
    let fields = c.w.masterplan.draft.next_group;
    for h in linnet_houses() {
        try_plan(&mut c, fields, 1, h);
    }
    let _ = c.edit(PlanEdit::Name {
        group: fields,
        name: "Linnet Fields".into(),
    });
    // A cottage in the green belt, by mistake.
    try_plan(&mut c, 0, 1, place("ec.cottage", -300, -57, 0));
    let stray = c.w.masterplan.draft.next_group;
    let _ = c.edit(PlanEdit::Name {
        group: stray,
        name: "By the lane".into(),
    });
    // Linnet Fields again, 230 m north, as phase 2.
    let _ = c.edit(PlanEdit::Copy {
        group: fields,
        dx: 0,
        dy: COPY_NORTH_M * 1000,
    });
    let north = c.w.masterplan.draft.next_group;
    let copy_name = c.w.plan_group_name(north);
    let _ = c.edit(PlanEdit::Name {
        group: north,
        name: "Linnet Fields North".into(),
    });
    let _ = c.edit(PlanEdit::SetPhase {
        group: north,
        phase: 2,
    });
    let copy_exact = {
        let d = &c.w.masterplan.draft;
        let a: Vec<&crate::masterplan::Item> =
            d.items.iter().filter(|i| i.group == fields).collect();
        let b: Vec<&crate::masterplan::Item> =
            d.items.iter().filter(|i| i.group == north).collect();
        a.len() == b.len()
            && a.iter().zip(&b).all(|(x, y)| {
                let (p, q) = (
                    crate::masterplan::points(&x.work),
                    crate::masterplan::points(&y.work),
                );
                p.len() == q.len()
                    && p.iter()
                        .zip(&q)
                        .all(|(p, q)| q.x == p.x && q.y == p.y + COPY_NORTH_M * 1000)
                    && y.phase == 2
            })
    };
    // The link road and its bus stop on the kept land (phase 3), and a
    // school, a surgery and a fire station on a new street at Alderfield
    // (phase 4): about £3.3m of public works for a council with £1.6m,
    // the school's £1.5m paid by the Department for Education's grant.
    try_plan(&mut c, 0, 3, road((323, -149), (390, -149)));
    let link = c.w.masterplan.draft.next_group;
    try_plan(&mut c, link, 3, road((390, -149), (390, 0)));
    try_plan(&mut c, link, 3, place("ec.bus_stop", 382, -60, 1));
    let _ = c.edit(PlanEdit::Name {
        group: link,
        name: "Pump Lane link".into(),
    });
    try_plan(&mut c, 0, 4, road((-650, -54), (-650, 120)));
    let school = c.w.masterplan.draft.next_group;
    try_plan(&mut c, school, 4, place("ec.school", -643, 60, 3));
    try_plan(&mut c, school, 4, place("ec.surgery", -657, 20, 1));
    try_plan(&mut c, school, 4, place("ec.fire_station", -643, 100, 3));
    let _ = c.edit(PlanEdit::Name {
        group: school,
        name: "Alderfield civic street".into(),
    });
    let drafts = c.w.masterplan.draft.items.len();
    plan_bad.append(&mut c.plan_bad);
    let parts_after: Vec<(&str, String)> = crate::persist::chunks(&c.w)
        .into_iter()
        .filter(|(n, _)| *n != "masterplan" && *n != "journal")
        .collect();
    check(
        &mut r,
        "A masterplan drawn: drafts in groups and phases, the map left exactly as it was",
        plan_bad.is_empty()
            && drafts > 30
            && c.w.masterplan.draft.groups.len() == 5
            && map_hash(&c.w) == map_before_plan
            && parts_after == parts_before,
        format!(
            "{drafts} drafts in {} groups ({}) over phases 1 to 4; refused while drawing: {plan_bad:?}. Every part of the save but the plan and the journal is byte for byte as before ({} parts)",
            c.w.masterplan.draft.groups.len(),
            c.w.masterplan
                .draft
                .groups
                .iter()
                .map(|g| g.name.clone())
                .collect::<Vec<_>>()
                .join(", "),
            parts_after.len()
        ),
    );
    check(
        &mut r,
        "Zones left to themselves on the lane: plots on kept land held, conservation plots held from automation only",
        !held_all.is_empty()
            && held_auto.len() > held_all.len()
            && held_all.iter().all(|p| held_auto.contains(p))
            && zone_said.iter().any(|s| s.contains("on kept land held")),
        format!(
            "{} zones, {plots_total} plots; {} held from everyone (in Linnet Meadows), {} more held from automation (in Brackford Old Town). Zoning said: {}",
            auto_zones.len(),
            held_all.len(),
            held_auto.len() - held_all.len(),
            zone_said.first().cloned().unwrap_or_default()
        ),
    );

    // ------------------------------------- day 4: previews and bulk edits
    c.to(at(4, 9, 0));
    let w_before_pv1 = c.w.save_string();
    let pv1 = c.w.plan_preview(1);
    let pv1_left_map = c.w.save_string() == w_before_pv1;
    let pv1_lines = pv1.lines(&c.w);
    let stray_flagged = pv1.items.iter().any(|i| {
        !i.ok
            && i.reason
                .as_deref()
                .is_some_and(|e| e.contains("Linnet Meadows, a green belt"))
    }) && pv1.kept.iter().any(|k| k.contains("Linnet Meadows"));
    let _ = c.edit(PlanEdit::Remove { group: stray });
    let pv1b = c.w.plan_preview(1);
    // Phase 2 on its own: no way on foot from its homes yet.
    let pv2a = c.w.plan_preview(2);
    let cut_off = pv2a
        .access
        .iter()
        .find(|a| a.what == "school")
        .map_or(0, |a| a.cut_off);
    let before_link = pv2a.lines(&c.w);
    try_plan(
        &mut c,
        north,
        2,
        road((FIELDS_X, 160), (FIELDS_X, COPY_NORTH_M)),
    );
    let w_before_preview = c.w.save_string();
    let pv2b = c.w.plan_preview(2);
    let after_link = pv2b.lines(&c.w);
    let cut_off_after = pv2b
        .access
        .iter()
        .find(|a| a.what == "school")
        .map_or(u32::MAX, |a| a.cut_off);
    let preview_left_map = pv1_left_map && c.w.save_string() == w_before_preview;
    let pv4 = c.w.plan_preview(4);
    check(
        &mut r,
        "Previews show cost, grants and levies, who pays and whether they can, the homes and who they would bring, school places and walks; the green-belt mistake flagged",
        pv1b.ok
            && pv1b.total_p() > 0
            && pv1b.homes > 0
            && pv1b.people > 0
            && pv1b.affordable()
            && stray_flagged
            && pv1b.access.iter().any(|a| a.worst.is_some())
            && !pv4.affordable()
            && pv4.payers.iter().any(|p| p.grants_p > 0)
            && pv4.items.iter().any(|i| i.short),
        format!(
            "{}. Up to phase 4 (Alderfield's civic street): {}",
            pv1b.lines(&c.w).join("; "),
            pv4.lines(&c.w)
                .iter()
                .filter(|l| l.contains("Alderfield"))
                .cloned()
                .collect::<Vec<_>>()
                .join("; ")
        ),
    );
    check(
        &mut r,
        "Access inspected: the copied street has no way on foot to anything until a road joins it on",
        cut_off > 0 && cut_off_after == 0 && preview_left_map,
        format!(
            "Before the joining road, {cut_off} of {} sampled new homes have no way on foot to the school; after it, {cut_off_after}. ({})",
            pv2a.sampled,
            after_link
                .iter()
                .filter(|l| l.contains("Nearest"))
                .cloned()
                .collect::<Vec<_>>()
                .join("; ")
        ),
    );
    // Bulk edits, undone and redone.
    let d0 = c.w.masterplan.draft.clone();
    let moved = c.edit(PlanEdit::Move {
        group: north,
        dx: 0,
        dy: 5_000,
    });
    let d1 = c.w.masterplan.draft.clone();
    let turned = c.edit(PlanEdit::Turn {
        group: north,
        quarters: 2,
    });
    let d2 = c.w.masterplan.draft.clone();
    let _ = c.edit(PlanEdit::Undo);
    let back1 = c.w.masterplan.draft == d1;
    let _ = c.edit(PlanEdit::Undo);
    let back0 = c.w.masterplan.draft == d0;
    let _ = c.edit(PlanEdit::Redo);
    let fwd1 = c.w.masterplan.draft == d1;
    let _ = c.edit(PlanEdit::Undo);
    let north_rot = d2
        .items
        .iter()
        .filter(|i| i.group == north)
        .filter(|i| matches!(i.work, Command::PlaceBuilding { .. }))
        .all(|i| {
            let orig = d1.items.iter().find(|o| o.id == i.id).expect("same draft");
            match (&i.work, &orig.work) {
                (Command::PlaceBuilding { rot: a, .. }, Command::PlaceBuilding { rot: b, .. }) => {
                    (b + 2) % 4 == *a
                }
                _ => false,
            }
        });
    let after_edits_map = c
        .bare
        .as_ref()
        .is_some_and(|b| map_hash(b) == map_hash(&c.w));
    check(
        &mut r,
        "Groups edited as one: copied as a template, moved, turned, taken off; undo and redo put the plan back exactly",
        copy_exact && moved.is_ok() && turned.is_ok() && back1 && back0 && fwd1 && north_rot && after_edits_map,
        format!(
            "Copy: '{copy_name}', every draft 230 m north, renamed Linnet Fields North and put in phase 2 (exact: {copy_exact}). {}; {}; undo back to before the turn: {back1}, and before the move: {back0}; redo: {fwd1}. Every house of the turned group faced the other way: {north_rot}. The mistake taken off: {}. The map still as it was: {after_edits_map}",
            short(&moved),
            short(&turned),
            c.said
                .iter()
                .find(|s| s.1.contains("Remove"))
                .map_or(String::new(), |s| short(&s.2))
        ),
    );

    // ------------------------------------------------ day 5: build phase 1
    c.to(at(5, 9, 0));
    let bare_hours = c.bare_hours;
    let bare_same = c.bare_bad.is_empty();
    c.bare = None;
    let pv = c.w.plan_preview(1);
    let has = c.w.balance(Account::Parish);
    let (roads0, bld0) = (c.w.roads.len(), c.w.buildings.len());
    let drafted: Vec<Vec<(i64, i64)>> =
        c.w.phase_drafts(1)
            .iter()
            .filter_map(|i| {
                let (def, pose) = crate::construction::placing(&i.work)?;
                let d = c.w.find_def(def)?;
                Some(sorted(pose.ok()?.corners(&d).to_vec()))
            })
            .collect();
    let built = c.go(Command::BuildPhase { phase: 1 });
    let paid = has - c.w.balance(Account::Parish);
    let levy: i64 = pv.phases.iter().map(|p| p.levy_p).sum();
    let after = pv
        .payers
        .iter()
        .find(|p| p.account == Account::Parish)
        .map(|p| p.after_p);
    let new_quads: Vec<Vec<(i64, i64)>> = c.w.graph.footprints
        [c.w.graph.footprints.len() - (c.w.buildings.len() - bld0)..]
        .iter()
        .map(|f| sorted(f.corners().to_vec()))
        .collect();
    let at_pose = drafted.iter().all(|q| new_quads.contains(q)) && drafted.len() == new_quads.len();
    let marked =
        c.w.masterplan
            .draft
            .items
            .iter()
            .filter(|i| i.phase == 1)
            .all(|i| i.built.is_some());
    let brackford = c.w.buildings[bld0..]
        .iter()
        .all(|b| c.w.village_of_building(b.id) == VillageId(0));
    check(
        &mut r,
        "Phase 1 built whole: every draft where it was drawn, paid as the preview said",
        built.is_ok()
            && at_pose
            && marked
            && brackford
            && c.w.roads.len() == roads0 + 1
            && paid == pv.total_p() - levy
            && Some(c.w.balance(Account::Parish)) == after
            && c.w.masterplan.undo.is_empty(),
        format!(
            "{}. {} new buildings, each on exactly the outline drafted: {at_pose}; all in Brackford: {brackford}. The preview said public works {} and levy {}, leaving Brackford Parish Council {}; it had {} and has {}. The plan marks phase 1 built and its undo history starts again",
            short(&built),
            c.w.buildings.len() - bld0,
            crate::works::pounds(pv.total_p()),
            crate::works::pounds(levy),
            after.map_or("nothing".into(), crate::works::pounds),
            crate::works::pounds(has),
            crate::works::pounds(c.w.balance(Account::Parish))
        ),
    );
    check(
        &mut r,
        "Until a phase was built, the plan changed nothing: the same world as a copy given every command but the plan's",
        bare_same && bare_hours > 40,
        format!(
            "Compared every hour from day 3 to day 5 09:00 ({bare_hours} hours), with the zones building themselves and newcomers arriving: the same every hour ({:?})",
            c.bare_bad
        ),
    );
    let day5 = day_of(c.w.tick);
    let _ = c.go(Command::SchedulePhase {
        phase: 2,
        day: day5 + 2,
    });
    let _ = c.go(Command::SchedulePhase {
        phase: 3,
        day: day5 + 1,
    });
    let _ = c.go(Command::SchedulePhase {
        phase: 4,
        day: day5 + 3,
    });

    // ------------------------------------------ day 8: by hand, refused
    c.to(at(8, 9, 0));
    let hash8 = map_hash(&c.w);
    let by_hand_school = c.go(Command::BuildPhase { phase: 4 });
    let unchanged = map_hash(&c.w) == hash8;
    // A cottage by hand on the kept corridor, beside the link road.
    let kept_try = c.go(place("ec.cottage", 350, -142, 2));
    let belt_try = c.go(place("ec.cottage", -300, -57, 0));
    let _ = c.go(road((-300, -64), (-300, 20)));
    let belt_road = last(&c.said).clone();
    check(
        &mut r,
        "By hand on kept land: a cottage refused on the corridor and in the green belt, a road across the green belt allowed; a phase that cannot be paid for builds nothing",
        by_hand_school
            .as_ref()
            .is_err_and(|e| e.contains("cannot afford it"))
            && unchanged
            && kept_try.as_ref().is_err_and(|e| e.contains("Pump Lane link is land kept free"))
            && belt_try.as_ref().is_err_and(|e| e.contains("Linnet Meadows, a green belt"))
            && belt_road.is_ok(),
        format!(
            "Phase 4 now: {}; the map unchanged: {unchanged}. Cottage on the corridor: {}. Cottage in the green belt: {}. A street north across it: {}",
            short(&by_hand_school),
            short(&kept_try),
            short(&belt_try),
            short(&belt_road)
        ),
    );

    // ---------------------------------- day 9: the corridor is no longer kept
    c.to(at(9, 9, 0));
    let link_id =
        c.w.masterplan
            .draft
            .reserves
            .iter()
            .find(|r| r.name == "Pump Lane link")
            .map_or(0, |r| r.id);
    let lifted = c.go(Command::LiftReserve { reserve: link_id });

    // ------------------- day 10: a conservation plot built by the player
    c.to(at(10, 9, 0));
    let cons_plot = held_auto
        .iter()
        .find(|p| !held_all.contains(p) && c.w.zoning.zones[p.0].plots[p.1].free())
        .copied();
    let cons_built = match cons_plot {
        Some((z, p)) => c.go(Command::DevelopPlot {
            zone: z as u32,
            plot: p as u32,
        }),
        None => Err("no free conservation plot".into()),
    };

    // ------------------------------------------------------- to the end
    c.to(at(END_DAY + 1, 0, 0));
    let log = c.w.masterplan.log.clone();
    let find = |s: &str| log.iter().find(|l| l.contains(s)).cloned();
    let p3_wait = find("phase 3 waits: phase 2 is not built yet");
    let p2_built = find("Built phase 2 as planned");
    let p3_built = find("Built phase 3 as planned");
    let p4_wait = find("phase 4 waits");
    let order_ok = match (&p3_wait, &p2_built, &p3_built) {
        (Some(a), Some(b), Some(c3)) => {
            a.starts_with(&format!("Day {} ", day5 + 1))
                && b.starts_with(&format!("Day {} 06:30", day5 + 2))
                && c3.starts_with(&format!("Day {} 06:30", day5 + 2))
        }
        _ => false,
    };
    let waits_once = log.iter().filter(|l| l.contains("phase 4 waits")).count();
    let p4_still =
        c.w.masterplan
            .schedules
            .iter()
            .find(|s| s.phase == 4)
            .cloned();
    let p4_built = find("Built phase 4 as planned");
    check(
        &mut r,
        "Phases set for days are built in order at 06:30 when they can be, and wait with the reason when they cannot",
        order_ok
            && p4_wait.as_ref().is_some_and(|l| l.contains("cannot afford it"))
            && (p4_still.is_some() != p4_built.is_some())
            && c.low_p >= 0
            && waits_once <= 2,
        format!(
            "{}; {}; {}; {} (in the history {waits_once} time(s): again only if the reason changes, not the figures). {}. Brackford Parish Council's money never went below {}",
            p3_wait.unwrap_or_else(|| "phase 3 never waited".into()),
            p2_built.unwrap_or_else(|| "phase 2 never built".into()),
            p3_built.unwrap_or_else(|| "phase 3 never built".into()),
            p4_wait.unwrap_or_else(|| "phase 4 never waited".into()),
            match (&p4_built, &p4_still) {
                (Some(b), _) => format!("Then, once the money had come in: {b}"),
                (None, Some(s)) => format!("Still set for day {} at the end, waiting: {}", s.day, s.waiting),
                _ => "Phase 4 neither built nor set".into(),
            },
            crate::works::pounds(c.low_p)
        ),
    );
    // What the zones left to themselves did.
    let auto_built: Vec<(usize, usize)> = c
        .built_plots()
        .into_iter()
        .filter(|p| auto_zones.contains(&p.0) && !c.by_hand.contains(p))
        .collect();
    let auto_in = auto_built.iter().filter(|p| held_auto.contains(p)).count();
    check(
        &mut r,
        "Automation respects the land kept: zones left to themselves built outside it and never in it; the player may build in the conservation area",
        !auto_built.is_empty() && auto_in == 0 && cons_built.is_ok() && c.audit_bad.is_empty(),
        format!(
            "The lane's zones built {} plots by themselves, {auto_in} of them on kept land or in the conservation area. The player's plot in Brackford Old Town: {}. Every building put up after the land was kept ({} checked) against the land kept at the time: {:?}",
            auto_built.len(),
            short(&cons_built),
            c.audited.len(),
            c.audit_bad
        ),
    );
    check(
        &mut r,
        "Kept land lifted once its road is built: its record stays",
        lifted.is_ok()
            && c.w
                .masterplan
                .draft
                .reserves
                .iter()
                .any(|r| r.id == link_id && r.lifted.is_some()),
        short(&lifted),
    );
    // Saves, the twin, the journal.
    let w = &c.w;
    let replay_same = crate::regiongen_report::replay(SEED, w).state_hash() == w.state_hash();
    let parts: Vec<&str> = crate::persist::chunks(w).iter().map(|p| p.0).collect();
    let reloaded = World::load_string(&w.save_string()).map(|x| x.masterplan == w.masterplan);
    check(
        &mut r,
        "Saved and reopened every day, the same as a twin never reopened and as the journal replayed; the save carries the plan",
        c.reopen_bad.is_empty() && replay_same && parts.contains(&"masterplan") && reloaded == Ok(true),
        format!(
            "Reopened {} times, going on from the reopened copy: {:?}; the journal replayed on a blank map gives the same world: {replay_same}; the save has a `masterplan` part and the plan reopens the same: {reloaded:?}",
            c.reopened, c.reopen_bad
        ),
    );
    check(
        &mut r,
        "Invariants every hour, the plan's own among them",
        c.problems.is_empty(),
        format!(
            "{} hours checked, {} problems: {:?}",
            c.hours, c.problem_count, c.problems
        ),
    );

    // ------------------------------------------------------------ panels
    r.panels.push((
        "Preview of phase 1 with the mistake still on the plan (day 4)".into(),
        pv1_lines,
    ));
    r.panels.push((
        "Preview up to phase 2 before the joining road".into(),
        before_link,
    ));
    r.panels
        .push(("Preview up to phase 2 after it".into(), after_link));
    r.panels
        .push(("The plan panel at the end".into(), c.w.plan_lines()));
    r.panels.push(("The plan's history".into(), log));
    r.panels.push((
        "What the player did".into(),
        c.said
            .iter()
            .map(|(t, l, s)| format!("{} {l}: {}", fmt_tick(*t), short(s)))
            .collect(),
    ));
    r
}

pub fn markdown(r: &PlanReport, build: &str, wall: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 67: masterplan, kept land and phased building (T-24 at G5)\n\nBuild {build}, {wall}. {pass}/{} checks pass.\n\n",
        r.checks.len()
    );
    for c in &r.checks {
        s.push_str(&format!(
            "- [{}] {}: {}\n",
            if c.pass { "x" } else { " " },
            c.name,
            c.detail
        ));
    }
    for (title, lines) in &r.panels {
        s.push_str(&format!("\n## {title}\n\n```\n{}\n```\n", lines.join("\n")));
    }
    s
}
