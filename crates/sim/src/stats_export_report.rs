//! Section 91 evidence: the statistics export (GP-091) on a real region.
//!
//! Runs the Section 42 region three days, exporting every metric each
//! morning into one CSV (a dated series), and checks what the export
//! promises: every metric each time with its date, unit, kind and
//! fidelity; values the same as the world's own records; running totals
//! never going back; selections holding only their group; the same CSV
//! from a second run; and the world unchanged by reading it.

use crate::acceptance::Check;
use crate::stats_export::*;
use crate::world::World;
use ec_sim_core::time::at;

pub const SEED: u64 = 0xEC37_0001;
pub const DAYS: u64 = 3;

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

pub struct StatsReport {
    pub checks: Vec<Check>,
    pub csv: String,
    pub doc: String,
    pub last_rows: Vec<String>,
}

impl StatsReport {
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

/// The CSV's fields (the quoted date kept whole).
pub fn fields(row: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    for c in row.chars() {
        match c {
            '"' => quoted = !quoted,
            ',' if !quoted => out.push(std::mem::take(&mut cur)),
            _ => cur.push(c),
        }
    }
    out.push(cur);
    out
}

/// The series: the region, an export each morning.
pub fn series() -> (String, World) {
    let mut w = crate::soak::region(SEED, false).w;
    let first = ec_sim_core::time::day_of(w.tick) + 1;
    let mut csv = String::new();
    for d in 0..DAYS {
        w.run_until(at(first + d, 8, 0));
        csv.push_str(&crate::stats_export::csv(&w, Selection::All, d == 0));
    }
    (csv, w)
}

pub fn run() -> StatsReport {
    let mut checks = Vec::new();
    let (csv, w) = series();
    let lines: Vec<&str> = csv.lines().collect();
    let rows: Vec<Vec<String>> = lines.iter().skip(1).map(|l| fields(l)).collect();
    checks.push(check(
        "One header, then every metric every morning",
        lines.first() == Some(&CSV_HEADER)
            && rows.len() == METRICS.len() * DAYS as usize
            && !lines.iter().skip(1).any(|l| *l == CSV_HEADER),
        format!(
            "{} rows for {} metrics over {DAYS} mornings",
            rows.len(),
            METRICS.len()
        ),
    ));
    let cols = CSV_HEADER.split(',').count();
    let dated = rows.iter().all(|r| {
        r.len() == cols
            && !r[0].is_empty()
            && r[1].parse::<u64>().is_ok()
            && r[2] == "08:00"
            && r[3].parse::<u64>().is_ok()
    });
    let units_ok = rows.iter().all(|r| {
        METRICS.iter().find(|m| m.id == r[5]).is_some_and(|m| {
            r[8] == m.unit
                && r[9] == if m.total { "total" } else { "now" }
                && r[10] == m.fidelity.name()
                && r[6] == m.name
                && r[4] == m.group.name()
        })
    });
    checks.push(check(
        "Every row dated, with its unit, kind and fidelity",
        dated && units_ok,
        format!(
            "{cols} fields each; first row: {}",
            lines.get(1).copied().unwrap_or("")
        ),
    ));
    // The same numbers as the world's own records, now.
    let last: Vec<String> = crate::stats_export::rows(&w, Selection::All);
    let value = |id: &str| {
        last.iter()
            .map(|l| fields(l))
            .find(|r| r[5] == id)
            .map(|r| r[7].clone())
            .unwrap_or_default()
    };
    let road_mm: i64 = w
        .roads
        .iter()
        .filter(|r| !r.removed)
        .map(|r| w.road_length_mm(r.id))
        .sum();
    let same = value("residents") == w.population().to_string()
        && value("households") == w.live_households().to_string()
        && value("council_cash") == fixed(w.finance.parish.cash_p, 2)
        && value("road_length") == fixed(road_mm, 3)
        && value("bus_boardings") == w.bus.stats.boardings.to_string()
        && value("cars")
            == w.transport
                .vehicles
                .iter()
                .filter(|v| v.state != ec_sim_logistics::transport::VehicleState::Gone)
                .count()
                .to_string();
    checks.push(check(
        "Values are the world's own records",
        same && w.population() > 0,
        format!(
            "residents {}, households {}, council {} GBP, roads {} m, cars {}, bus boardings {}",
            value("residents"),
            value("households"),
            value("council_cash"),
            value("road_length"),
            value("cars"),
            value("bus_boardings")
        ),
    ));
    // Running totals never go back.
    let mut back = Vec::new();
    for m in METRICS.iter().filter(|m| m.total) {
        let vals: Vec<f64> = rows
            .iter()
            .filter(|r| r[5] == m.id)
            .filter_map(|r| r[7].parse().ok())
            .collect();
        if vals.windows(2).any(|p| p[1] < p[0]) || vals.len() != DAYS as usize {
            back.push(m.id);
        }
    }
    checks.push(check(
        "Running totals never go back",
        back.is_empty(),
        if back.is_empty() {
            format!(
                "{} totals checked over {DAYS} mornings",
                METRICS.iter().filter(|m| m.total).count()
            )
        } else {
            format!("went back: {back:?}")
        },
    ));
    let only = |g: Group| {
        crate::stats_export::rows(&w, Selection::Only(g))
            .iter()
            .all(|l| fields(l)[4] == g.name())
    };
    let pop_n = crate::stats_export::rows(&w, Selection::Only(Group::Population)).len();
    checks.push(check(
        "A selection holds only its group",
        only(Group::Population) && only(Group::Economy) && only(Group::Transport) && pop_n > 0,
        format!("population {pop_n} rows"),
    ));
    let h0 = w.state_hash();
    let _ = crate::stats_export::csv(&w, Selection::All, true);
    let _ = fidelity_doc();
    checks.push(check(
        "Reading for the export changes nothing",
        w.state_hash() == h0,
        format!("state hash {h0:016x} before and after"),
    ));
    let (again, _) = series();
    checks.push(check(
        "The same run exports the same CSV",
        again == csv,
        format!("{} bytes both times", csv.len()),
    ));
    let doc = fidelity_doc();
    checks.push(check(
        "Every metric documented with its fidelity",
        METRICS.iter().all(|m| doc.contains(&format!("`{}`", m.id))),
        format!(
            "{} exact, {} modelled",
            METRICS
                .iter()
                .filter(|m| m.fidelity == Fidelity::Exact)
                .count(),
            METRICS
                .iter()
                .filter(|m| m.fidelity == Fidelity::Modelled)
                .count()
        ),
    ));
    StatsReport {
        checks,
        csv,
        doc,
        last_rows: last,
    }
}

pub fn markdown(rep: &StatsReport, build: &str, wall: &str) -> String {
    let mut s = format!(
        "# Section 91: statistics export ({FORMAT})\n\nBuild: {build}. Wall time: {wall}.\n\n\
         GP-091 \"World statistics export\": selected population, economy and transport metrics with dates, units and documented fidelity. \
         The region of Section 42 (seed {SEED:#x}) runs {DAYS} days, exported every morning at 08:00 into one CSV. \
         Run it: `cargo run --release -p ec_headless -- stats`.\n\n## Checks: {} of {}\n\n",
        rep.checks.iter().filter(|c| c.pass).count(),
        rep.checks.len()
    );
    for c in &rep.checks {
        s.push_str(&format!(
            "- **{}** {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    s.push_str("\n## The last morning\n\n```\n");
    s.push_str(CSV_HEADER);
    s.push('\n');
    for l in &rep.last_rows {
        s.push_str(l);
        s.push('\n');
    }
    s.push_str("```\n\n");
    s.push_str(&rep.doc);
    s
}
