//! Section 24 report: public works paid for by the parish (SYS-09 municipal
//! ledger, SYS-16 modes; G1 decision 3).
//!
//! A new village is built from the blank map three times with the same
//! commands: with public works off (as every older world), in Management
//! (the parish pays from a county start-up grant and the builders' levy,
//! and a bridge it cannot afford is refused) and in Creative (an explicit
//! subsidy pays). Then the T-05 village runs two weeks in Management to
//! measure what a parish earns towards its works from its own income.

use crate::acceptance::Check;
use crate::geo::{CrossingKind, EdgeKind};
use crate::model::*;
use crate::works::*;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::at;
use ec_sim_core::{PosMm, Tick};

pub const WORKS_SEED: u64 = 0xEC00_0024_0001;
pub const WORKS_NAME: &str = "s24-public-works";
pub const WORKS_VERSION: u32 = 1;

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

fn road(a: (i64, i64), b: (i64, i64), kind: EdgeKind) -> Command {
    Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind,
        bend: None,
        raised: false,
    }
}

fn building(def: &str, x: i64, y: i64, rot: u32) -> Command {
    Command::PlaceBuilding {
        def: def.into(),
        front: m(x, y),
        rot,
    }
}

/// The new village's roads and buildings, in the order they are built: a
/// high street off the regional road, a lane north to the church end with a
/// footpath on, a service lane south, six cottages and a shop with a flat,
/// the school, the surgery and a bus stop.
pub fn village() -> Vec<(&'static str, Command)> {
    vec![
        ("High Street", road((300, 0), (100, 0), EdgeKind::Street)),
        ("Church Lane", road((200, 0), (200, 160), EdgeKind::Street)),
        (
            "Back Lane",
            road((160, 0), (160, -60), EdgeKind::ServiceLane),
        ),
        ("Footpath", road((200, 160), (240, 200), EdgeKind::Footpath)),
        ("Cottage", building("ec.cottage", 110, 6, 0)),
        ("Cottage", building("ec.cottage", 122, 6, 0)),
        ("Cottage", building("ec.cottage", 134, 6, 0)),
        ("Cottage", building("ec.cottage", 110, -6, 2)),
        ("Cottage", building("ec.cottage", 122, -6, 2)),
        ("Cottage", building("ec.cottage", 134, -6, 2)),
        ("Shop with a flat", building("ec.shop_with_flat", 148, 6, 0)),
        ("Village school", building("ec.school", 230, 6, 0)),
        ("Doctors' surgery", building("ec.surgery", 230, -6, 2)),
        ("Bus stop", building("ec.bus_stop", 265, 5, 0)),
    ]
}

/// A road bridge carrying a new street over the High Street.
pub fn bridge() -> Command {
    Command::BuildRoad {
        a: m(280, -60),
        b: m(280, 60),
        kind: EdgeKind::Street,
        bend: None,
        raised: true,
    }
}

/// The junction of the High Street and Church Lane, and the crossing on
/// the arm whose approach points most nearly `dir`.
fn junction(w: &World) -> Option<JunctionId> {
    w.junctions
        .junctions
        .iter()
        .find(|j| !j.removed && w.graph.node(j.node).pos == m(200, 0))
        .map(|j| j.id)
}

fn crossing_on(w: &World, j: JunctionId, dir: (i64, i64)) -> Option<CrossingId> {
    let jn = &w.junctions.junctions[j.index()];
    let a = jn.approaches.iter().copied().max_by_key(|a| {
        let d = w.junctions.approach(*a).dir;
        d.0 * dir.0 + d.1 * dir.1
    })?;
    w.junctions
        .crossings
        .iter()
        .find(|x| !x.removed && x.approach == a)
        .map(|x| x.id)
}

/// The junction controls fitted after the village is built, and put back.
fn controls(w: &World) -> Vec<(&'static str, Command)> {
    let Some(j) = junction(w) else {
        return vec![];
    };
    let north = crossing_on(w, j, (0, 1000));
    let west = crossing_on(w, j, (-1000, 0));
    let mut out = Vec::new();
    if let Some(x) = north {
        out.push((
            "Zebra on Church Lane",
            Command::SetCrossing {
                crossing: x,
                kind: CrossingKind::Zebra,
            },
        ));
        out.push((
            "Church Lane back to unmarked",
            Command::SetCrossing {
                crossing: x,
                kind: CrossingKind::Unmarked,
            },
        ));
        out.push((
            "Zebra on Church Lane again",
            Command::SetCrossing {
                crossing: x,
                kind: CrossingKind::Zebra,
            },
        ));
    }
    if let Some(x) = west {
        out.push((
            "Signal crossing on the High Street",
            Command::SetCrossing {
                crossing: x,
                kind: CrossingKind::Signal,
            },
        ));
    }
    out.push((
        "Traffic lights at the junction",
        Command::SetJunctionLights {
            junction: j,
            on: true,
        },
    ));
    out.push((
        "Traffic lights off",
        Command::SetJunctionLights {
            junction: j,
            on: false,
        },
    ));
    out.push((
        "Traffic lights on again",
        Command::SetJunctionLights {
            junction: j,
            on: true,
        },
    ));
    out
}

/// One command's outcome.
#[derive(Clone, Debug)]
pub struct Step {
    pub label: String,
    pub ok: bool,
    pub msg: String,
    /// Paid for works, paid in as levy (pence).
    pub cost_p: i64,
    pub levy_p: i64,
    /// The preview's price before it was built (pence; road text or
    /// building figure), if it gave one.
    pub preview_p: Option<i64>,
    pub preview_levy_p: i64,
    pub preview_err: Option<String>,
    pub parish_p: i64,
}

/// Parse "would cost £1,234.56"-style text back to pence.
fn pence_in(s: &str, after: &str) -> Option<i64> {
    let i = s.find(after)? + after.len();
    let rest = &s[i..];
    let rest = rest.strip_prefix('£')?;
    let num: String = rest
        .chars()
        .take_while(|c| c.is_ascii_digit() || *c == '.' || *c == ',')
        .filter(|c| *c != ',')
        .collect();
    let (pounds, pence) = num.split_once('.').unwrap_or((&num, "0"));
    Some(pounds.parse::<i64>().ok()? * 100 + pence.parse::<i64>().ok()?)
}

fn submit(w: &mut World, label: &str, c: Command) -> Step {
    let (preview_p, preview_levy_p, preview_err) = match &c {
        Command::BuildRoad {
            a,
            b,
            kind,
            bend,
            raised,
        } => match w.preview_road(*a, *b, *kind, *bend, *raised) {
            Ok(t) => (pence_in(&t, "would cost "), 0, None),
            Err(e) => (None, 0, Some(e)),
        },
        Command::PlaceBuilding { def, front, rot } => {
            let p = w.preview_building(def, *front, *rot);
            (
                Some(p.cost_p),
                p.levy_p,
                if p.ok { None } else { p.reason.clone() },
            )
        }
        _ => (None, 0, None),
    };
    let spent0 = w.works.total.spent_p;
    let levy0 = w.works.total.levy_p;
    let r = w.submit(c);
    let (ok, msg) = match r {
        Ok(m) => (true, m),
        Err(e) => (false, e),
    };
    Step {
        label: label.into(),
        ok,
        msg,
        cost_p: w.works.total.spent_p - spent0,
        levy_p: w.works.total.levy_p - levy0,
        preview_p,
        preview_levy_p,
        preview_err,
        parish_p: w.finance.parish.cash_p,
    }
}

/// Build the village (and its junction controls, and the bridge) in one
/// mode; `None` leaves public works off.
pub fn build(mode: Option<WorksMode>) -> (World, Vec<Step>) {
    let mut w = World::blank(WORKS_SEED);
    w.run_until(at(1, 8, 0));
    let mut steps = Vec::new();
    if let Some(mode) = mode {
        let grant = if mode == WorksMode::Management {
            START_GRANT_P
        } else {
            0
        };
        steps.push(submit(
            &mut w,
            "Public works on",
            Command::SetPublicWorks {
                mode,
                grant_p: grant,
            },
        ));
    }
    for (label, c) in village() {
        steps.push(submit(&mut w, label, c));
        w.run_until(w.tick + 60);
    }
    for (label, c) in controls(&w) {
        steps.push(submit(&mut w, label, c));
        w.run_until(w.tick + 60);
    }
    steps.push(submit(&mut w, "Bridge over the High Street", bridge()));
    (w, steps)
}

/// Sum of the money ledger's entries whose reason starts with `tag`.
fn ledger_sum(w: &World, tag: &str) -> (usize, i64) {
    w.ledger
        .iter()
        .filter(|e| e.ledger == Ledger::Money && e.reason.starts_with(tag))
        .fold((0, 0), |(n, s), e| (n + 1, s + e.amount))
}

fn step_row(s: &Step) -> String {
    format!(
        "| {} | {} | {} | {} | {} | {} |",
        s.label,
        if s.cost_p > 0 {
            pounds(s.cost_p)
        } else {
            "-".into()
        },
        if s.levy_p > 0 {
            pounds(s.levy_p)
        } else {
            "-".into()
        },
        pounds(s.parish_p),
        if s.ok { "built" } else { "refused" },
        s.msg.replace('|', "/")
    )
}

#[derive(Default)]
pub struct WorksReport {
    pub checks: Vec<Check>,
    pub management: Vec<String>,
    pub creative: Vec<String>,
    pub money: Vec<String>,
    pub weeks: Vec<String>,
    pub lines: Vec<String>,
    pub snaps: Vec<(String, Tick, String)>,
}

impl WorksReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

pub fn run() -> WorksReport {
    let mut rep = WorksReport::default();

    // ------------------------------------------------------------ off
    let (off, off_steps) = build(None);
    {
        let built = off_steps.iter().filter(|s| s.ok).count();
        let tags = ledger_sum(&off, "public works").0
            + ledger_sum(&off, "infrastructure levy").0
            + ledger_sum(&off, "Creative subsidy").0;
        rep.checks.push(check(
            "Off by default (every older world): building costs nothing and nothing is recorded",
            off.works == Works::default()
                && !crate::works::wanted(&off)
                && off.finance.parish.cash_p == 0
                && tags == 0
                && built == off_steps.len(),
            format!(
                "{built} of {} commands carried out, the bridge included; parish account {}, {tags} works entries in the ledger, no works chunk in the save",
                off_steps.len(),
                pounds(off.finance.parish.cash_p),
            ),
        ));
    }
    {
        let (mut g0, _) = crate::fixture::build(crate::fixture::ACCEPTANCE_SEED);
        let r = g0.submit(Command::SetPublicWorks {
            mode: WorksMode::Management,
            grant_p: START_GRANT_P,
        });
        rep.checks.push(check(
            "Public works need the parish's accounts: refused in a village whose economy is off (the G0 fixture)",
            r.is_err() && g0.works == Works::default(),
            r.err().unwrap_or_else(|| "accepted".into()),
        ));
    }

    // ------------------------------------------------------------ Management
    let (mg, steps) = build(Some(WorksMode::Management));
    for s in &steps {
        rep.management.push(step_row(s));
    }
    let find = |label: &str| steps.iter().find(|s| s.label == label).cloned();
    let on = find("Public works on").unwrap();
    {
        let mut again = mg.clone();
        let p0 = again.finance.parish.cash_p;
        let _ = again.submit(Command::SetPublicWorks {
            mode: WorksMode::Creative,
            grant_p: 0,
        });
        let _ = again.submit(Command::SetPublicWorks {
            mode: WorksMode::Management,
            grant_p: START_GRANT_P,
        });
        let (n, total) = ledger_sum(&again, "county start-up grant");
        rep.checks.push(check(
            "Management: the county's start-up grant is paid once, into the parish account",
            on.ok
                && on.parish_p == START_GRANT_P
                && n == 1
                && total == START_GRANT_P
                && again.finance.parish.cash_p == p0,
            format!(
                "{} granted ({}); going to Creative and back to Management paid {} more",
                pounds(START_GRANT_P),
                on.msg,
                pounds(again.finance.parish.cash_p - p0)
            ),
        ));
    }
    // Roads by length and kind, from the laid-out graph.
    {
        let mut lines = Vec::new();
        let mut pass = true;
        for (label, rate) in [
            ("High Street", STREET_P_PER_M),
            ("Church Lane", STREET_P_PER_M),
            ("Back Lane", LANE_P_PER_M),
            ("Footpath", FOOTPATH_P_PER_M),
        ] {
            let s = find(label).unwrap();
            let len: i64 = mg
                .graph
                .edges
                .iter()
                .filter(|e| {
                    !e.removed
                        && e.road
                            .is_some_and(|r| mg.roads[r.index()].a == step_start(label))
                })
                .map(|e| e.length_mm)
                .sum();
            let want = (len as i128 * rate as i128 / 1000) as i64;
            let ok = s.ok && (s.cost_p - want).abs() <= 4 && s.preview_p == Some(s.cost_p);
            pass &= ok;
            lines.push(format!(
                "{label} {:.1} m at {} a metre: {} (preview {})",
                len as f64 / 1000.0,
                pounds(rate),
                pounds(s.cost_p),
                s.preview_p.map_or("none".into(), pounds)
            ));
        }
        rep.checks.push(check(
            "Each road is priced by its length and kind, as the preview said",
            pass,
            lines.join("; "),
        ));
    }
    // Buildings: public ones priced by floor, others pay the levy.
    {
        let school = find("Village school").unwrap();
        let surgery = find("Doctors' surgery").unwrap();
        let stop = find("Bus stop").unwrap();
        let cottages: Vec<&Step> = steps.iter().filter(|s| s.label == "Cottage").collect();
        let shop = find("Shop with a flat").unwrap();
        let cottage_levy = 144 * LEVY_HOME_P_PER_M2;
        let shop_levy = 144 * LEVY_HOME_P_PER_M2 + 144 * LEVY_SHOP_P_PER_M2;
        let pass = school.ok
            && school.cost_p == 384 * SCHOOL_P_PER_M2
            && surgery.ok
            && surgery.cost_p == 140 * SURGERY_P_PER_M2
            && stop.ok
            && stop.cost_p == BUS_STOP_P
            && cottages.len() == 6
            && cottages.iter().all(|c| {
                c.ok && c.cost_p == 0 && c.levy_p == cottage_levy && c.preview_levy_p == c.levy_p
            })
            && shop.ok
            && shop.cost_p == 0
            && shop.levy_p == shop_levy
            && [&school, &surgery, &stop]
                .iter()
                .all(|s| s.preview_p == Some(s.cost_p));
        rep.checks.push(check(
            "Public buildings are priced by their floor; homes and shops cost the parish nothing and their builders pay it the levy",
            pass,
            format!(
                "school 384 m² {}, surgery 140 m² {}, bus stop {}; each cottage (144 m² over two floors) {} levy, the shop with its flat {}",
                pounds(school.cost_p),
                pounds(surgery.cost_p),
                pounds(stop.cost_p),
                pounds(cottages.first().map_or(0, |c| c.levy_p)),
                pounds(shop.levy_p)
            ),
        ));
    }
    // Crossings and lights.
    {
        let get = |l: &str| find(l).map_or((false, -1), |s| (s.ok, s.cost_p));
        let zebra = get("Zebra on Church Lane");
        let back = get("Church Lane back to unmarked");
        let again = get("Zebra on Church Lane again");
        let signal = get("Signal crossing on the High Street");
        let lights = get("Traffic lights at the junction");
        let off = get("Traffic lights off");
        let on_again = get("Traffic lights on again");
        let pass = zebra == (true, ZEBRA_P)
            && back == (true, 0)
            && again == (true, 0)
            && signal == (true, SIGNAL_CROSSING_P)
            && lights == (true, JUNCTION_LIGHTS_P)
            && off == (true, 0)
            && on_again == (true, 0);
        rep.checks.push(check(
            "Crossings and traffic lights are paid for when first fitted; setting them back and again costs nothing",
            pass,
            format!(
                "zebra {}, back to unmarked {}, zebra again {}, signal crossing {}, lights {}, off {}, on again {}",
                pounds(zebra.1),
                pounds(back.1),
                pounds(again.1),
                pounds(signal.1),
                pounds(lights.1),
                pounds(off.1),
                pounds(on_again.1)
            ),
        ));
    }
    // The bridge the parish cannot afford.
    {
        let s = find("Bridge over the High Street").unwrap();
        let mut probe = mg.clone();
        // Undo nothing: the refused command left the world as it was, so
        // building it again on a copy with works off shows what it is.
        probe.works.mode = WorksMode::Off;
        let roads0 = probe.roads.len();
        let built = probe.submit(bridge()).is_ok() && probe.roads.len() == roads0 + 1;
        let (deck_p, what) = road_price(&probe.graph, RoadId(roads0 as u32), "Road");
        let last = mg.journal.last();
        let refused_whole = !s.ok
            && s.cost_p == 0
            && s.parish_p == mg.finance.parish.cash_p
            && mg.roads.len() == roads0
            && last.is_some_and(|j| !j.accepted && j.message.contains("cannot afford"))
            && s.preview_err.as_deref() == Some(s.msg.as_str());
        rep.checks.push(check(
            "A work the parish cannot afford is refused whole with the reason, in the preview too; nothing is built and no money moves",
            refused_whole && built && deck_p > mg.finance.parish.cash_p,
            format!("{} ({what}: {})", s.msg, pounds(deck_p)),
        ));
    }
    {
        let (n_pw, pw) = ledger_sum(&mg, "public works");
        let (_, levy) = ledger_sum(&mg, "infrastructure levy");
        let (_, grant) = ledger_sum(&mg, "county start-up grant");
        let t = &mg.works.total;
        let inv = mg.check_invariants();
        rep.checks.push(check(
            "Management books reconcile: every payment is a tagged ledger entry; the parish account is grant plus levy less works",
            pw == t.spent_p
                && levy == t.levy_p
                && grant == t.grant_p
                && t.subsidy_p == 0
                && mg.finance.parish.cash_p == grant + levy - pw
                && inv.is_empty(),
            format!(
                "{n_pw} public works entries {}, levy {}, grant {}, parish now {}; {} broken invariants",
                pounds(pw),
                pounds(levy),
                pounds(grant),
                pounds(mg.finance.parish.cash_p),
                inv.len()
            ),
        ));
        rep.money.push(format!(
            "| Management: county start-up grant | {} |",
            pounds(grant)
        ));
        rep.money.push(format!(
            "| Management: levy from 6 cottages and a shop with a flat | {} |",
            pounds(levy)
        ));
        rep.money.push(format!(
            "| Management: public works paid by the parish ({n_pw} jobs) | {} |",
            pounds(pw)
        ));
        rep.money.push(format!(
            "| Management: parish account at the end | {} |",
            pounds(mg.finance.parish.cash_p)
        ));
    }

    // ------------------------------------------------------------ Creative
    let (cr, csteps) = build(Some(WorksMode::Creative));
    for s in &csteps {
        rep.creative.push(step_row(s));
    }
    {
        let (_, pw) = ledger_sum(&cr, "public works");
        let (n_sub, sub) = ledger_sum(&cr, "Creative subsidy");
        let (_, levy) = ledger_sum(&cr, "infrastructure levy");
        let all = csteps.iter().all(|s| s.ok);
        let bridge = csteps.last().map_or(0, |s| s.cost_p);
        let same: bool = steps
            .iter()
            .zip(&csteps)
            .filter(|(a, _)| a.ok)
            .all(|(a, b)| a.cost_p == b.cost_p && a.levy_p == b.levy_p);
        rep.checks.push(check(
            "Creative: the same works at the same prices, every one built, paid by an explicit subsidy",
            all && same
                && sub == pw
                && pw == cr.works.total.spent_p
                && cr.works.total.subsidy_p == pw
                && cr.finance.parish.cash_p == levy
                && bridge > 0
                && cr.check_invariants().is_empty(),
            format!(
                "{} commands built, the bridge included ({}); {n_sub} subsidy entries {} = public works {}; parish account {} (the levy only)",
                csteps.len(),
                pounds(bridge),
                pounds(sub),
                pounds(pw),
                pounds(cr.finance.parish.cash_p)
            ),
        ));
        rep.money.push(format!(
            "| Creative: public works, all paid by the subsidy | {} |",
            pounds(pw)
        ));
        rep.money.push(format!(
            "| Creative: parish account at the end (the levy) | {} |",
            pounds(cr.finance.parish.cash_p)
        ));
    }

    // ------------------------------------------------------------ books
    {
        let mut w = mg.clone();
        let week = w.works.week.clone();
        let friday = at(5, 18, 0) + 60;
        w.run_until(friday);
        let lines = w.parish_lines();
        rep.lines = lines.clone();
        let shown = lines
            .iter()
            .any(|l| l.starts_with("Public works (Management)"))
            && lines.iter().any(|l| l.starts_with("Infrastructure levy"))
            && lines.iter().any(|l| l.starts_with("The parish can afford"));
        rep.checks.push(check(
            "The books close with the parish's on Friday: this week's works become last week's; the village panel shows them",
            w.works.last_week == week && w.works.week.spent_p == 0 && shown,
            format!(
                "last week {} on works, {} levy, {} grant; {} panel lines",
                pounds(w.works.last_week.spent_p),
                pounds(w.works.last_week.levy_p),
                pounds(w.works.last_week.grant_p),
                lines.len()
            ),
        ));
        rep.snaps
            .push(("management".into(), w.tick, w.save_string()));
    }
    // Determinism, and through a save half way.
    {
        let (again, _) = build(Some(WorksMode::Management));
        let mut half = World::blank(WORKS_SEED);
        half.run_until(at(1, 8, 0));
        let _ = half.submit(Command::SetPublicWorks {
            mode: WorksMode::Management,
            grant_p: START_GRANT_P,
        });
        let cmds = village();
        let mid = cmds.len() / 2;
        let mut it = cmds.into_iter();
        for (_, c) in it.by_ref().take(mid) {
            let _ = half.submit(c);
            half.run_until(half.tick + 60);
        }
        let mut half = World::load_string(&half.save_string()).expect("reload");
        let saved_works = half.works.clone();
        for (_, c) in it {
            let _ = half.submit(c);
            half.run_until(half.tick + 60);
        }
        for (_, c) in controls(&half) {
            let _ = half.submit(c);
            half.run_until(half.tick + 60);
        }
        let _ = half.submit(bridge());
        rep.checks.push(check(
            "Deterministic, and the same through a save half way (the works are saved in their own chunk)",
            again.state_hash() == mg.state_hash()
                && half.state_hash() == mg.state_hash()
                && saved_works.total.spent_p > 0,
            format!(
                "{:016x} twice and through the save; {} spent before the save",
                mg.state_hash(),
                pounds(saved_works.total.spent_p)
            ),
        ));
    }

    // ------------------------------------------------------------ income
    {
        let (base, _) = crate::t05::build(crate::t05::T05_SEED);
        let mut plain = base.clone();
        let mut on = base.clone();
        let r = on.submit(Command::SetPublicWorks {
            mode: WorksMode::Management,
            grant_p: 0,
        });
        let mut same = r.is_ok();
        let mut weeks = Vec::new();
        let start = on.tick;
        for wk in 1..=2u64 {
            let t = at(5 + 7 * (wk - 1), 18, 0) + 60;
            plain.run_until(t.max(start));
            on.run_until(t.max(start));
            same &= plain.finance.parish == on.finance.parish;
            let p = &on.finance.parish.last_week;
            let inn = p.rent_p + p.council_tax_p + p.rates_p + p.grant_p;
            let out = p.school_wages_p + p.upkeep_p;
            weeks.push((wk, inn, out, on.finance.parish.cash_p));
        }
        let households = on
            .households
            .iter()
            .filter(|h| on.places.get(h.home.index()).is_some())
            .count();
        for (wk, inn, out, cash) in &weeks {
            rep.weeks.push(format!(
                "| {wk} | {} | {} | {} | {} |",
                pounds(*inn),
                pounds(*out),
                pounds(inn - out),
                pounds(*cash)
            ));
        }
        let net = weeks.last().map_or(0, |w| w.1 - w.2);
        let per_year = net * 52;
        let school = 384 * SCHOOL_P_PER_M2;
        let years = if net > 0 {
            format!("{:.1}", school as f64 / per_year as f64)
        } else {
            "never".into()
        };
        rep.money.push(format!(
            "| T-05 village ({households} households): the parish's own surplus a week | {} |",
            pounds(net)
        ));
        rep.money.push(format!(
            "| ... a year (52 weeks; the village's year is 28 days, its weeks real weeks) | {} |",
            pounds(per_year)
        ));
        rep.money.push(format!(
            "| ... years of surplus to pay for a school ({}) | {years} |",
            pounds(school)
        ));
        rep.checks.push(check(
            "Turning public works on changes nothing in the parish's ordinary books (T-05 village, two weeks)",
            same,
            format!(
                "rent, council tax, rates, school wages and road upkeep identical week by week; surplus {} a week",
                pounds(net)
            ),
        ));
    }
    rep
}

/// Where each of the village's roads starts (to find its edges).
fn step_start(label: &str) -> PosMm {
    match label {
        "High Street" => m(300, 0),
        "Church Lane" => m(200, 0),
        "Back Lane" => m(160, 0),
        _ => m(200, 160),
    }
}

pub fn markdown(rep: &WorksReport, build: &str, wall: &str) -> String {
    let pass = rep.checks.iter().filter(|c| c.pass).count();
    let mut md = format!(
        "# Section 24: public works and the parish's budget (SYS-09, SYS-16; G1 decision 3)\n\n- Fixture: {WORKS_NAME} v{WORKS_VERSION}: a new village built from the blank map (seed 0x{WORKS_SEED:X}) with the same commands three times (public works off, Management, Creative); the T-05 village for two weeks of ordinary parish income\n- Build: {build}\n- Wall time: {wall}\n- Checks: {pass} of {} pass\n\n",
        rep.checks.len()
    );
    md.push_str("Building costs money once the parish keeps a budget: the parish pays for its public works (roads, bridges, crossings, traffic lights, the school, the surgery and bus stops) from its own account, and a work it cannot afford is refused with the reason before anything is built. Homes, shops and other private buildings cost the parish nothing; their builders pay it an infrastructure levy. In Creative the same works are priced and paid by an explicit subsidy. Prices are 2024 to 2026 published UK figures (sources in `docs/sections/sys09_public_works.md`).\n\n");
    md.push_str("| Result | Check | Detail |\n|---|---|---|\n");
    for c in &rep.checks {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail.replace('|', "/")
        ));
    }
    let table = |md: &mut String, title: &str, rows: &[String]| {
        md.push_str(&format!(
            "\n## {title}\n\n| Command | Paid for works | Levy paid in | Parish after | Result | Message |\n|---|---|---|---|---|---|\n"
        ));
        for r in rows {
            md.push_str(r);
            md.push('\n');
        }
    };
    table(
        &mut md,
        "Management: the new village, command by command",
        &rep.management,
    );
    table(&mut md, "Creative: the same commands", &rep.creative);
    md.push_str("\n## Money\n\n| What | Amount |\n|---|---|\n");
    for x in &rep.money {
        md.push_str(x);
        md.push('\n');
    }
    md.push_str("\n## The T-05 parish's own books, week by week (Management, no grant)\n\n| Week | In (rent, council tax, rates, education grant) | Out (school wages, road upkeep) | Surplus | Parish account |\n|---|---|---|---|---|\n");
    for x in &rep.weeks {
        md.push_str(x);
        md.push('\n');
    }
    md.push_str("\n## The village panel after Friday's payday (Management)\n\n");
    for l in &rep.lines {
        md.push_str(&format!("- {l}\n"));
    }
    md.push_str("\n## Limits\n\n- Building is still instant: no builders, materials or time on site yet (SYS-16 Management: \"initially simplified time\" is a later section).\n- No debt: a parish that cannot pay waits; borrowing (GP-039) and county grants for chosen projects (GP-040) come later.\n- Rent still goes to the parish for homes it did not pay for (who owns a home is not modelled yet); the levy is all the parish's, as if it were the whole district council.\n- Removing a road refunds nothing and costs nothing; signs, turn bans, signal plans, brooks and fields are free.\n- The bridge deck price is provisional (derived from a 2017 cost plan); the start-up grant is a game figure. Both are G2 balance questions.\n");
    md
}
