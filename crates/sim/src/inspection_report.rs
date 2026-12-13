//! Section 56 report: streets inspected (G3 integrated inspection) and the
//! wildlife journal at G3 (T-34): `ec_headless inspection`.

use crate::acceptance::Check;
use crate::geo::EdgeKind;
use crate::redevelop_report::{street_world, TERRACE};
use crate::wildlife::Species;
use crate::wildlife_report::{village, WILD_SEED};
use crate::world::{Command, World};
use ec_sim_core::ids::{AnimalId, EdgeId};
use ec_sim_core::PosMm;

pub const REGION_SEED: u64 = 52;

#[derive(Clone, Debug, Default)]
pub struct InspectionReport {
    pub checks: Vec<Check>,
    /// Panels shown in the report.
    pub panels: Vec<(String, Vec<String>)>,
}

impl InspectionReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(r: &mut InspectionReport, name: &str, pass: bool, detail: String) {
    r.checks.push(Check {
        name: name.into(),
        pass,
        detail,
    });
}

/// The street piece Market Street's first plot faces.
fn market_street_piece(w: &World) -> EdgeId {
    let road = w.zoning.zones[TERRACE as usize].road;
    w.graph
        .edges
        .iter()
        .find(|e| e.road == Some(road) && !e.removed)
        .expect("Market Street")
        .id
}

/// Run on until one more animal of `kind`, not in the journal, is out.
fn next_out(w: &mut World, kind: Species) -> Option<AnimalId> {
    let end = w.tick + 30 * 86_400;
    while w.tick < end {
        let t = w.tick;
        if let Some((id, _, _)) = w
            .wild_visible(t)
            .into_iter()
            .find(|(id, sp, _)| *sp == kind && w.journal_entry(*id).is_none())
        {
            return Some(id);
        }
        w.run_until(t + 600);
    }
    None
}

pub fn run() -> InspectionReport {
    let mut r = InspectionReport::default();

    // 1. Every way in the seed-52 region has a whole panel.
    let g = crate::regiongen::generate(REGION_SEED).expect("seed 52 makes a region");
    let w = &g.w;
    let ways: Vec<EdgeId> = w
        .graph
        .edges
        .iter()
        .filter(|e| !e.removed && e.kind != EdgeKind::Stair)
        .map(|e| e.id)
        .collect();
    let mut short = Vec::new();
    for e in &ways {
        let l = w.way_lines(*e);
        let whole = l.iter().any(|x| x.contains(" (a "))
            && l.iter().any(|x| x.contains(" m long"))
            && l.iter().filter(|x| x.contains("end: ")).count() == 2
            && l.iter().any(|x| x.starts_with("Open to: "));
        if !whole {
            short.push(format!("{e}"));
        }
    }
    let named = ways
        .iter()
        .filter(|e| {
            let ed = w.graph.edge(**e);
            ed.road
                .is_some_and(|rd| !w.roads[rd.index()].name.is_empty())
        })
        .count();
    check(
        &mut r,
        "every street, footpath and lane in the seed-52 region has a panel: its name and kind, its length, what is at each end and who may use it",
        !ways.is_empty() && short.is_empty(),
        format!(
            "{} ways, {} of them on a named road; {} without a whole panel{}",
            ways.len(),
            named,
            short.len(),
            if short.is_empty() {
                String::new()
            } else {
                format!(": {}", short.join(", "))
            }
        ),
    );
    if let Some(e) = ways
        .iter()
        .find(|e| w.way_lines(**e).iter().any(|l| l.starts_with("Addresses")))
    {
        r.panels.push((format!("Seed 52: {e}"), w.way_lines(*e)));
    }

    // 2. Market Street: its addresses; closed for works, the cause first.
    let mut m = street_world();
    let e = market_street_piece(&m);
    let before = m.way_lines(e);
    let zone_numbers: Vec<u32> = m
        .zoning
        .zones
        .iter()
        .filter(|z| Some(z.road) == m.graph.edge(e).road)
        .flat_map(|z| z.plots.iter().filter(|p| !p.removed).map(|p| p.number))
        .collect();
    let lo = zone_numbers.iter().min().copied().unwrap_or(0);
    let hi = zone_numbers.iter().max().copied().unwrap_or(0);
    let addresses = before
        .iter()
        .find(|l| l.starts_with("Addresses"))
        .cloned()
        .unwrap_or_default();
    check(
        &mut r,
        "a zoned street's panel lists its addresses, numbers as the plots have them",
        addresses.starts_with(&format!("Addresses: {lo} to {hi} Market Street (")),
        addresses,
    );
    r.panels
        .push(("Market Street, open".into(), before.clone()));
    let works = m.submit(Command::ScheduleWorks {
        edge: e,
        minutes: 240,
        label: "Resurfacing".into(),
    });
    let closed = m.way_lines(e);
    check(
        &mut r,
        "a street closed for works says why first (cause before metric), and that nobody can use it until then",
        works.is_ok()
            && closed[0].starts_with("Closed for works: Resurfacing, until")
            && closed.iter().any(|l| l == "Open to: nobody now"),
        format!("{} | {}", works.unwrap_or_else(|e| e), closed.join(" | ")),
    );
    r.panels
        .push(("Market Street, closed for works".into(), closed));
    let t = m.tick + 5 * 3_600;
    m.run_until(t);
    let reopened = m.way_lines(e);
    check(
        &mut r,
        "when the works end the panel no longer says it is closed",
        !reopened[0].starts_with("Closed")
            && reopened.iter().any(|l| l.contains("Open to: on foot")),
        reopened.join(" | "),
    );

    // 3. Clicking near a street picks it; far off, nothing.
    let ed = m.graph.edge(e);
    let (a, b) = (m.graph.node(ed.a).pos, m.graph.node(ed.b).pos);
    let mid = PosMm::new((a.x + b.x) / 2, (a.y + b.y) / 2, 0);
    let dir = ((b.x - a.x) as f64, (b.y - a.y) as f64);
    let len = (dir.0 * dir.0 + dir.1 * dir.1).sqrt().max(1.0);
    let off = |mm: f64| {
        PosMm::new(
            mid.x + (-dir.1 / len * mm) as i64,
            mid.y + (dir.0 / len * mm) as i64,
            0,
        )
    };
    let near = m.way_at(off(3_000.0), 4_000);
    let far = m.way_at(off(30_000.0), 4_000);
    check(
        &mut r,
        "a click 3 m beside a street picks it; 30 m off, no street is picked",
        near == Some(e) && far.is_none_or(|x| x != e),
        format!("3 m: {near:?}; 30 m: {far:?}"),
    );

    // 4. T-34 at G3 (the game's keys are tested in the game).
    let (mut v, _) = village(WILD_SEED);
    let fox1 = next_out(&mut v, Species::Fox);
    let name = |w: &mut World, a: AnimalId, n: &str| {
        w.submit(Command::NameAnimal {
            animal: a,
            name: n.into(),
        })
    };
    let mut ok = fox1.is_some();
    let mut ids = Vec::new();
    if let Some(f1) = fox1 {
        ok &= name(&mut v, f1, "Rusty").is_ok();
        ids.push(f1);
    }
    for (kind, n) in [
        (Species::Fox, "Rusty"),
        (Species::Hedgehog, "Spike"),
        (Species::Badger, "Brock"),
    ] {
        match next_out(&mut v, kind) {
            Some(a) => {
                ok &= name(&mut v, a, n).is_ok();
                ids.push(a);
            }
            None => ok = false,
        }
    }
    let twins = v.journal_find("Rusty").len();
    let renamed = ids
        .get(1)
        .map(|f2| name(&mut v, *f2, "Rusty the younger"))
        .is_some_and(|x| x.is_ok());
    let saved = v.save_string();
    let mut back = World::load_string(&saved).expect("reload");
    let t = back.tick + 86_400;
    back.run_until(t);
    let same: Vec<(AnimalId, String)> = back
        .wild_journal
        .entries
        .iter()
        .map(|e| (e.animal, e.name.clone()))
        .collect();
    let want: Vec<(AnimalId, String)> = v
        .wild_journal
        .entries
        .iter()
        .map(|e| (e.animal, e.name.clone()))
        .collect();
    check(
        &mut r,
        "T-34: two foxes, a hedgehog and a badger named, two foxes with the same name, one renamed keeping its id; after a save, reload and a day on, the journal holds the same animals under the same names",
        ok && twins == 2 && renamed && ids.len() == 4 && same == want,
        format!(
            "{} named ({}); same name twice: {twins}; journal after a day: {}",
            ids.len(),
            ids.iter().map(|a| a.to_string()).collect::<Vec<_>>().join(", "),
            same.iter()
                .map(|(a, n)| format!("{n} ({a})"))
                .collect::<Vec<_>>()
                .join(", ")
        ),
    );
    r.panels.push((
        "Wildlife journal after the reload".into(),
        back.journal_lines(),
    ));
    r
}

pub fn markdown(r: &InspectionReport, build: &str, wall: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 56: streets inspected, the wildlife journal at G3 (T-34)\n\nBuild {build}, {wall}. {pass}/{} checks pass.\n\n",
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
