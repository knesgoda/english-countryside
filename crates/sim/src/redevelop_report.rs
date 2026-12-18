//! Section 54 evidence: redeveloping lived-in houses (T-23). See
//! `redevelop`.
//!
//! Market Street runs in from the county road. Its north side is a terrace
//! of council homes, most lived in; its south side holds detached plots,
//! one built; further west a newer terrace was built for the market after
//! homes had owners, and one of its houses is let. The council runs its
//! own books (Management).
//!
//! The report divides and joins plots, extends a house, converts two
//! houses to shops with rooms above (one with the household's own door
//! first, one by moving the household out and back), delays the first
//! conversion halfway and saves it, then reopens two copies: one resumes,
//! one cancels. A delegate without the building-works power is refused
//! with its reason and changes nothing; given the power, it acts. A second
//! project waits for the one crew. A let home is refused. Undo takes back
//! a project begun by mistake. Money, materials, stock, labour, homes,
//! utilities and the builders' days reconcile, and the journal replays to
//! the same world.

use crate::acceptance::Check;
use crate::delegation::{Assignment, ALL_POWERS, EVERY_POWER};
use crate::model::*;
use crate::placement::EditHistory;
use crate::redevelop::{Ask, ProjState, Step, WorkKind};
use crate::settlement::MemberSpec;
use crate::world::{Command, World};
use crate::zoning::ZoneKind;
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, TICKS_PER_DAY};
use ec_sim_core::PosMm;

pub const SEED: u64 = 0xEC54_0001;
pub const STREET_NAME: &str = "Market Street";
/// Zones, in the order they are laid out.
pub const TERRACE: u32 = 0;
pub const DETACHED: u32 = 1;
pub const MARKET: u32 = 2;
/// Households invited into the first terrace houses.
pub const FAMILIES: [&str; 7] = [
    "Ashby", "Brook", "Carter", "Dunn", "Ellis", "Fenwick", "Garner",
];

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

fn family(w: &mut World, home: PlaceId, surname: &str) {
    let members = [("Sam", 41), ("Alex", 39), ("Jo", 12), ("Kit", 9)]
        .iter()
        .map(|(g, a)| MemberSpec {
            given: (*g).into(),
            age: *a,
            job: None,
            sociable: None,
        })
        .collect();
    w.submit(Command::InviteHousehold {
        home,
        surname: surname.into(),
        members,
        kin: None,
    })
    .expect("a household invited");
}

/// The home in a zoned plot's house.
pub fn home_of(w: &World, zone: u32, plot: u32) -> PlaceId {
    let b = house(w, zone, plot);
    w.places
        .iter()
        .find(|p| p.building == b && p.kind == PlaceKind::Home)
        .map(|p| p.id)
        .expect("a home")
}

/// The house on a zoned plot.
pub fn house(w: &World, zone: u32, plot: u32) -> BuildingId {
    w.zoning.zones[zone as usize].plots[plot as usize]
        .building
        .expect("a house on the plot")
}

/// Market Street, its terrace of council homes (seven lived in), its
/// detached plots (the first built) and its newer market terrace (one
/// house let), the council running its own books.
pub fn street_world() -> World {
    let mut w = World::blank(SEED);
    for c in crate::scale::new_game_systems() {
        if !matches!(c, Command::SetTenure { .. }) {
            w.submit(c).expect("new game systems");
        }
    }
    // Only the households invited here: empty council homes stay empty.
    w.submit(Command::SetSettlement {
        enabled: false,
        max_households: 0,
    })
    .expect("no newcomers");
    w.submit(Command::BuildRoad {
        a: m(300, 0),
        b: m(100, 0),
        kind: crate::geo::EdgeKind::Street,
        bend: None,
        raised: false,
    })
    .expect("market street");
    let road = w.street_near(m(200, 0)).expect("the street");
    w.submit(Command::NameStreet {
        road,
        name: STREET_NAME.into(),
    })
    .expect("its name");
    // North side, west from the county road: the left of its way.
    w.submit(Command::ZoneFrontage {
        a: m(270, 0),
        b: m(210, 0),
        left: false,
        kind: ZoneKind::Terrace,
    })
    .expect("terrace zoned");
    w.submit(Command::ZoneFrontage {
        a: m(270, 0),
        b: m(220, 0),
        left: true,
        kind: ZoneKind::Detached,
    })
    .expect("detached zoned");
    for z in [TERRACE, DETACHED] {
        w.submit(Command::SetZoneAuto { zone: z, on: false })
            .expect("left for the player");
    }
    w.submit(Command::DevelopZone { zone: TERRACE })
        .expect("terrace built");
    w.submit(Command::DevelopPlot {
        zone: DETACHED,
        plot: 0,
    })
    .expect("a detached house");
    for (i, s) in FAMILIES.iter().enumerate() {
        let h = home_of(&w, TERRACE, i as u32);
        family(&mut w, h, s);
    }
    // Every home standing now is the council's.
    w.submit(Command::SetTenure { on: true }).expect("tenure");
    w.submit(Command::ZoneFrontage {
        a: m(190, 0),
        b: m(160, 0),
        left: false,
        kind: ZoneKind::Terrace,
    })
    .expect("market terrace zoned");
    w.submit(Command::SetZoneAuto {
        zone: MARKET,
        on: false,
    })
    .expect("left for the player");
    w.submit(Command::DevelopZone { zone: MARKET })
        .expect("market terrace built");
    let let_home = home_of(&w, MARKET, 0);
    family(&mut w, let_home, "Hollis");
    w.submit(Command::SetPublicWorks {
        mode: crate::works::WorksMode::Management,
        grant_p: crate::works::START_GRANT_P,
    })
    .expect("management");
    // Everyone home.
    let t = at(1, 12, 0);
    w.run_until(t);
    w
}

/// A delegate for the parish with `powers`, limits £100,000 and £500,000.
pub fn delegate(powers: u8) -> Command {
    Command::SetDelegate {
        village: VillageId(0),
        on: true,
        assignment: Some(Assignment {
            powers,
            item_limit_p: crate::delegation::ITEM_LIMIT_P,
            year_limit_p: crate::delegation::YEAR_LIMIT_P,
        }),
    }
}

pub fn ask(b: BuildingId, work: WorkKind) -> Ask {
    Ask {
        building: b,
        work,
        size_mm: if work == WorkKind::Extend { 3_000 } else { 0 },
        door_first: work == WorkKind::ShopBelow,
        rehouse: false,
        delegate: false,
    }
}

/// Runs to 17:00 on day `d`.
pub fn to_day(w: &mut World, d: u64) {
    w.run_until(at(d, 17, 0));
}

#[derive(Clone, Debug, Default)]
pub struct RedevelopReport {
    pub checks: Vec<Check>,
    pub log: Vec<String>,
    /// Halfway through the delayed conversion, saved.
    pub mid_save: String,
    /// The street at the end, for a screenshot.
    pub end_save: String,
}

impl RedevelopReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn hh_of(w: &World, home: PlaceId) -> Option<HouseholdId> {
    w.household_at(home)
}

fn surname(w: &World, home: PlaceId) -> String {
    hh_of(w, home)
        .map(|h| w.households[h.index()].name.clone())
        .unwrap_or_else(|| "nobody".into())
}

pub fn spent_on_works(w: &World) -> i64 {
    w.ledger
        .iter()
        .filter(|e| {
            e.ledger == Ledger::Money
                && e.to == Account::External
                && e.reason.starts_with("building works: ")
        })
        .map(|e| e.amount)
        .sum()
}

pub fn run() -> RedevelopReport {
    let mut r = RedevelopReport::default();
    let mut w = street_world();
    let log = &mut r.log;
    log.push(format!(
        "{} homes on {STREET_NAME}; {} lived in; council {}",
        w.places
            .iter()
            .filter(|p| p.kind == PlaceKind::Home)
            .count(),
        w.households
            .iter()
            .filter(|h| !h.members.is_empty())
            .count(),
        w.pounds_of_day(w.balance(Account::Parish))
    ));
    let start_parish = w.balance(Account::Parish);

    // ---- parcels: divide refused through a house, join, divide, build.
    let d0 = house(&w, DETACHED, 0);
    let d0_name = w.buildings[d0.index()].name.clone();
    let refused = w.submit(Command::SplitPlot {
        zone: DETACHED,
        plot: 0,
        at_mm: 6_000,
    });
    log.push(format!("Divide {d0_name}'s plot at 6 m: {refused:?}"));
    r.checks.push(check(
        "a plot is not divided through its house",
        refused
            .as_ref()
            .is_err_and(|e| e.contains("would run through")),
        format!("{refused:?}"),
    ));
    let front0 = {
        let p = &w.zoning.zones[DETACHED as usize].plots[0];
        p.corners[0].dist_mm(p.corners[1])
    };
    let joined = w.submit(Command::JoinPlots {
        zone: DETACHED,
        plot: 0,
        other: 1,
    });
    log.push(format!("Join: {joined:?}"));
    let wide = {
        let p = &w.zoning.zones[DETACHED as usize].plots[0];
        p.corners[0].dist_mm(p.corners[1])
    };
    let split = w.submit(Command::SplitPlot {
        zone: DETACHED,
        plot: 0,
        at_mm: front0,
    });
    log.push(format!("Divide again: {split:?}"));
    let new_plot = w.zoning.zones[DETACHED as usize].plots.len() as u32 - 1;
    let built = w.submit(Command::DevelopPlot {
        zone: DETACHED,
        plot: new_plot,
    });
    log.push(format!("Build on the new plot: {built:?}"));
    let same_house = w.zoning.zones[DETACHED as usize].plots[0].building == Some(d0)
        && w.buildings[d0.index()].name == d0_name;
    let history = w.building_history(d0);
    r.checks.push(check(
        "plots join and divide; the house keeps its id, name and history",
        joined.is_ok()
            && split.is_ok()
            && built.is_ok()
            && wide > front0
            && same_house
            && history.iter().any(|l| l.contains("joined"))
            && history.iter().any(|l| l.contains("divided")),
        format!(
            "front {:.1} m, joined {:.1} m; new plot {}; {d0_name} history: {}",
            front0 as f64 / 1000.0,
            wide as f64 / 1000.0,
            w.address(DETACHED as usize, new_plot as usize),
            history.join(" | ")
        ),
    ));
    let lettered = w.address(DETACHED as usize, new_plot as usize);
    r.checks.push(check(
        "the new plot is lettered and its house goes by its address",
        lettered.chars().any(|c| c.is_ascii_uppercase())
            && w.buildings.last().is_some_and(|b| b.name == lettered),
        format!(
            "{lettered}; parcel history: {}",
            w.parcel_history(DETACHED as usize, new_plot as usize)
                .join(" | ")
        ),
    ));

    // ---- a let home is the landlord's to change.
    let let_house = house(&w, MARKET, 0);
    let let_try = w.submit(Command::StartProject {
        ask: ask(let_house, WorkKind::Extend),
    });
    log.push(format!("Extend a let house: {let_try:?}"));
    r.checks.push(check(
        "a home someone else owns is refused in Management, with the reason",
        let_try
            .as_ref()
            .is_err_and(|e| e.contains("not a council home") && e.contains("landlord")),
        format!("{let_try:?}"),
    ));

    // ---- undo takes back a project begun by mistake.
    let t0 = house(&w, TERRACE, 0);
    let mut hist = EditHistory::default();
    let before = w.state_hash();
    let c = Command::StartProject {
        ask: ask(t0, WorkKind::Extend),
    };
    let started = hist.submit(&mut w, c);
    let undone = hist.undo(&mut w);
    r.checks.push(check(
        "undo takes back a project just begun, exactly",
        started.is_ok() && undone.is_ok() && w.state_hash() == before,
        format!("{started:?}; {undone:?}"),
    ));

    // ---- the extension, and a conversion that waits for the crew.
    let t0_home = home_of(&w, TERRACE, 0);
    let cap0 = w.dwelling_capacity(t0_home);
    let ext = w.submit(Command::StartProject {
        ask: ask(t0, WorkKind::Extend),
    });
    log.push(format!("Extend {}: {ext:?}", w.buildings[t0.index()].name));
    let t1 = house(&w, TERRACE, 1);
    let t1_home = home_of(&w, TERRACE, 1);
    let pv = w.project_preview(&ask(t1, WorkKind::ShopBelow));
    log.push("Preview, shop below with their own door first:".into());
    log.extend(pv.lines.iter().map(|l| format!("  {l}")));
    r.checks.push(check(
        "the preview shows what stays open, what closes, the access and the cost",
        pv.refusal.is_none()
            && pv.lines.iter().any(|l| l.contains("stays in service"))
            && pv
                .lines
                .iter()
                .any(|l| l.contains("closes: the ground floor"))
            && pv.lines.iter().any(|l| l.contains("own door and stair"))
            && pv.cost_p > 0,
        format!("{} lines, {}", pv.lines.len(), w.pounds_of_day(pv.cost_p)),
    ));
    let conv = w.submit(Command::StartProject {
        ask: ask(t1, WorkKind::ShopBelow),
    });
    log.push(format!(
        "Convert {}: {conv:?}",
        w.buildings[t1.index()].name
    ));
    to_day(&mut w, 3);
    let waiting = w.redevelop.projects[1].wait.clone();
    log.push(format!("Day 3: {}", w.projects_lines().join(" / ")));
    r.checks.push(check(
        "a second project waits for the one crew, and says so",
        waiting.contains("waiting for the builders") && w.redevelop.projects[0].on_site,
        waiting,
    ));
    let ext_family = hh_of(&w, t0_home);
    let mut stayed = true;
    for d in 4..=12 {
        to_day(&mut w, d);
        stayed &= hh_of(&w, t0_home) == ext_family && ext_family.is_some();
    }
    let ext_p = &w.redevelop.projects[0];
    log.push(format!("Day 12: {}", w.project_lines(t0).join(" / ")));
    r.checks.push(check(
        "the extension is built while the household lives there, and sleeps one more",
        ext_p.state == ProjState::Done
            && stayed
            && w.dwelling_capacity(t0_home) == cap0 + 1
            && w.redevelop_violations().is_empty(),
        format!(
            "{:?}, sleeps {} (was {cap0}), footprint {:?}",
            ext_p.state,
            w.dwelling_capacity(t0_home),
            w.graph
                .footprints
                .iter()
                .find(|f| f.building == t0)
                .map(|f| f.area_mm2() / 1_000_000)
        ),
    ));

    // ---- the conversion with their own door: delayed halfway.
    let mut d = 12;
    while w.redevelop.projects[1].current().map(|p| p.step) != Some(Step::FitOut)
        || !w.redevelop.projects[1].begun
    {
        d += 1;
        to_day(&mut w, d);
        if d > 40 {
            break;
        }
    }
    to_day(&mut w, d + 1);
    let p1 = w.redevelop.projects[1].clone();
    let landing = p1.door.map(|x| w.accesses[x.1.index()].node);
    let up = landing == Some(w.place(t1_home).node) && hh_of(&w, t1_home).is_some();
    log.push(format!(
        "Day {}: {}",
        d + 1,
        w.project_lines(t1).join(" / ")
    ));
    r.checks.push(check(
        "during the fit-out the household lives upstairs by their own door",
        up && p1.begun && w.place(t1_home).node != p1.old_node,
        format!(
            "{}: {}",
            surname(&w, t1_home),
            w.project_lines(t1).join(" / ")
        ),
    ));
    let paused = w.submit(Command::PauseProject {
        project: 1,
        on: true,
        delegate: false,
    });
    log.push(format!("Pause: {paused:?}"));
    let spent_at_pause = w.redevelop.projects[1].spent_p;
    to_day(&mut w, d + 4);
    let still = w.redevelop.projects[1].clone();
    r.checks.push(check(
        "a paused project keeps its closures and spends nothing while delayed",
        paused.is_ok()
            && still.state == ProjState::Paused
            && still.spent_p == spent_at_pause
            && still.begun
            && w.place(t1_home).node == landing.unwrap_or(NodeId(0)),
        format!(
            "spent {} over 3 days paused",
            w.pounds_of_day(still.spent_p - spent_at_pause)
        ),
    ));

    // ---- a delegate without the power is refused and changes nothing.
    w.submit(delegate(ALL_POWERS)).expect("a delegate");
    let books = (w.ledger.len(), format!("{:?}", w.redevelop.projects[1]));
    let by_delegate = w.submit(Command::PauseProject {
        project: 1,
        on: false,
        delegate: true,
    });
    let t2 = house(&w, TERRACE, 2);
    let mut da = ask(t2, WorkKind::Extend);
    da.delegate = true;
    let start_by_delegate = w.submit(Command::StartProject { ask: da });
    log.push(format!("Delegate resumes: {by_delegate:?}"));
    log.push(format!("Delegate begins: {start_by_delegate:?}"));
    r.checks.push(check(
        "a delegate without the building-works power gets a clear reason; project and books unchanged",
        by_delegate
            .as_ref()
            .is_err_and(|e| e.contains("building works is not one of its powers"))
            && start_by_delegate.is_err()
            && books == (w.ledger.len(), format!("{:?}", w.redevelop.projects[1]))
            && w.redevelop.projects.len() == 2,
        format!("{by_delegate:?}"),
    ));
    r.mid_save = w.save_string();

    // ---- reopened twice: resume one, cancel the other.
    let mut a = World::load_string(&r.mid_save).expect("reopened");
    let mut b = World::load_string(&r.mid_save).expect("reopened again");
    r.checks.push(check(
        "saved halfway, it reopens with its phase, reservation and closures",
        a.state_hash() == w.state_hash()
            && a.redevelop == w.redevelop
            && a.place(t1_home).node == w.place(t1_home).node,
        format!("hash {:016x}", a.state_hash()),
    ));
    let resumed = a.submit(Command::PauseProject {
        project: 1,
        on: false,
        delegate: false,
    });
    to_day(&mut a, d + 12);
    let pa = a.redevelop.projects[1].clone();
    let shop = a
        .shops
        .iter()
        .find(|s| a.place(s.place).building == t1)
        .cloned();
    let stock_ok = shop.as_ref().is_some_and(|s| {
        a.ledger.iter().any(|e| {
            e.ledger == Ledger::Stock && e.to == Account::Shelf(s.id) && e.reason == "opening stock"
        })
    });
    let staff = shop
        .as_ref()
        .map_or(0, |s| a.jobs.iter().filter(|j| j.place == s.place).count());
    log.push(format!("Resumed copy: {}", a.project_lines(t1).join(" / ")));
    r.checks.push(check(
        "resumed: the shop opens with its staff, stock through the ledger and books; the home is upstairs",
        resumed.is_ok()
            && pa.state == ProjState::Done
            && stock_ok
            && staff >= 2
            && a.units[a.place(t1_home).unit.index()].floor == 1
            && hh_of(&a, t1_home).is_some()
            && a.check_invariants().is_empty(),
        format!(
            "{:?}; shop {:?}; staff {staff}; {}",
            pa.state,
            shop.map(|s| s.name),
            a.check_invariants().join("; ")
        ),
    ));
    let cancelled = b.submit(Command::CancelProject {
        project: 1,
        delegate: false,
    });
    let pb = b.redevelop.projects[1].clone();
    log.push(format!("Cancelled copy: {cancelled:?}"));
    r.checks.push(check(
        "cancelled: the ground floor is back in use, their own door stays, money and materials reconcile",
        cancelled.is_ok()
            && pb.state == ProjState::Cancelled
            && b.place(t1_home).node == pb.old_node
            && pb.door.is_some()
            && pb.spent_p + pb.released_p == pb.reserved_p
            && pb.left_over_p == pb.materials_p - pb.used_p
            && !b.shops.iter().any(|s| b.place(s.place).building == t1)
            && b.check_invariants().is_empty(),
        format!(
            "reserved {}, spent {}, released {}, written off {}",
            b.pounds_of_day(pb.reserved_p),
            b.pounds_of_day(pb.spent_p),
            b.pounds_of_day(pb.released_p),
            b.pounds_of_day(pb.left_over_p)
        ),
    ));

    // ---- without their own door: refused unless they are rehoused.
    let mut w = a;
    let t3 = house(&w, TERRACE, 3);
    let t3_home = home_of(&w, TERRACE, 3);
    let mut no_door = ask(t3, WorkKind::ShopBelow);
    no_door.door_first = false;
    let refused = w.submit(Command::StartProject { ask: no_door });
    log.push(format!("Convert without their own door: {refused:?}"));
    r.checks.push(check(
        "closing the only way upstairs needs a rehousing plan",
        refused
            .as_ref()
            .is_err_and(|e| e.contains("only way upstairs")),
        format!("{refused:?}"),
    ));
    no_door.rehouse = true;
    let fam = surname(&w, t3_home);
    let started = w.submit(Command::StartProject { ask: no_door });
    let pi = w.redevelop.projects.len() - 1;
    let held = w.redevelop.projects[pi].temp;
    let held_ok = held.is_some_and(|t| !w.vacant_homes().contains(&t));
    log.push(format!(
        "With rehousing: {started:?}; held {:?}",
        held.map(|t| w.place(t).name.clone())
    ));
    let mut moved_out = false;
    let start_day = d + 12;
    let mut dd = start_day;
    while w.redevelop.projects[pi].active() && dd < start_day + 20 {
        dd += 1;
        to_day(&mut w, dd);
        let p = &w.redevelop.projects[pi];
        if p.away {
            moved_out |= p
                .household
                .is_some_and(|h| Some(w.households[h.index()].home) == held);
        }
    }
    let p3 = w.redevelop.projects[pi].clone();
    log.push(format!(
        "Rehoused conversion: {}",
        w.project_lines(t3).join(" / ")
    ));
    r.checks.push(check(
        "rehoused: the household moves to the held home, then back to the rooms above",
        started.is_ok()
            && held_ok
            && moved_out
            && p3.state == ProjState::Done
            && surname(&w, t3_home) == fam
            && w.units[w.place(t3_home).unit.index()].floor == 1
            && held.is_some_and(|t| w.vacant_homes().contains(&t)),
        format!("{fam} now at {}", w.place(t3_home).name),
    ));

    // ---- given the power, the delegate acts within its limits.
    w.submit(delegate(EVERY_POWER)).expect("the power given");
    let t2 = house(&w, TERRACE, 2);
    let mut da = ask(t2, WorkKind::Extend);
    da.delegate = true;
    let by_delegate = w.submit(Command::StartProject { ask: da });
    let spent = w.delegate_spent(Account::Parish);
    log.push(format!("Delegate with the power: {by_delegate:?}"));
    r.checks.push(check(
        "with the power the delegate begins works, counted against its year",
        by_delegate.is_ok() && spent > 0,
        format!(
            "{by_delegate:?}; spent this year {}",
            w.pounds_of_day(spent)
        ),
    ));
    let end = dd + 12;
    to_day(&mut w, end);

    // ---- everything reconciles.
    let spent_all: i64 = w.redevelop.projects.iter().map(|p| p.spent_p).sum();
    let paid = spent_on_works(&w);
    let crew_days: u32 = w.redevelop.projects.iter().map(|p| p.crew_days).sum();
    let work_days: u32 = w
        .redevelop
        .projects
        .iter()
        .map(|p| {
            p.phases[..p.phase as usize]
                .iter()
                .map(|x| x.days)
                .sum::<u32>()
                + p.days_done
        })
        .sum();
    let shut = w
        .households
        .iter()
        .filter(|h| !h.members.is_empty() && w.utility_shut(h.home))
        .count();
    let parish_now = w.balance(Account::Parish);
    r.checks.push(check(
        "money, labour, homes and utilities reconcile; nobody is left without supply",
        spent_all == paid
            && crew_days == work_days
            && shut == 0
            && w.check_invariants().is_empty()
            && parish_now < start_parish,
        format!(
            "spent {} = ledger {}; crew days {crew_days} = work days {work_days}; homes shut {shut}; {}",
            w.pounds_of_day(spent_all),
            w.pounds_of_day(paid),
            w.check_invariants().join("; ")
        ),
    ));
    let queued = w
        .events
        .iter()
        .filter(|(_, e)| matches!(e, crate::world::Event::ProjectDay { .. }))
        .count();
    let any_running = w
        .redevelop
        .projects
        .iter()
        .any(|p| p.state == ProjState::Running);
    r.checks.push(check(
        "the builders' day is scheduled once while work runs, and stops after",
        queued == usize::from(any_running || w.redevelop.ticking),
        format!("{queued} queued, running {any_running}"),
    ));
    let replayed = crate::regiongen_report::replay(SEED, &w);
    r.checks.push(check(
        "the journal replays to the same street",
        replayed.state_hash() == w.state_hash(),
        format!("{:016x} vs {:016x}", replayed.state_hash(), w.state_hash()),
    ));
    let _ = TICKS_PER_DAY;
    r.end_save = w.save_string();
    r
}

pub fn markdown(r: &RedevelopReport, build: &str, wall: &str) -> String {
    let mut s = String::from("# Section 54: redeveloping lived-in houses (T-23)\n\n");
    let pass = r.checks.iter().filter(|c| c.pass).count();
    s.push_str(&format!(
        "Build {build}, seed {SEED:#x}, {wall}. {pass}/{} checks pass.\n\n",
        r.checks.len()
    ));
    for c in &r.checks {
        s.push_str(&format!(
            "- [{}] {}: {}\n",
            if c.pass { "x" } else { " " },
            c.name,
            c.detail
        ));
    }
    s.push_str("\n## What happened\n\n");
    for l in &r.log {
        s.push_str(&format!("    {l}\n"));
    }
    s
}
