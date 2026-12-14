//! Section 56: the launch register (T-33 G3, SYS-28). Every one of the 75
//! launch items is tracked in `docs/register/launch_register.tsv` with its
//! owner, design, implementation, minimum acceptance, evidence,
//! performance, save and reload, and status. This checks the register is
//! whole and honest: every launch item there once, none deferred, and
//! every item past "not started" pointing at files that exist.
//!
//! Section 65 (T-33 at G4): each item carries its SYS-28 workstream (L1
//! tools, L2 mobility and safety, L3 management, L4 places and visitor
//! economy; L5 launch readiness is the pass over all 75), checked against
//! the PRD; an item started says what is left rather than the placeholder;
//! and no item leans on a post-launch addition (GP-064 to GP-085: "check
//! deferred additions are not required for Core or launch behaviour").

/// The 75 launch items: GP-001 to GP-063, GP-010A, GP-086 to GP-096.
pub fn launch_ids() -> Vec<String> {
    let mut v = Vec::new();
    for n in 1..=63 {
        v.push(format!("GP-{n:03}"));
        if n == 10 {
            v.push("GP-010A".into());
        }
    }
    v.extend((86..=96).map(|n| format!("GP-{n:03}")));
    v
}

pub const COLUMNS: [&str; 13] = [
    "id",
    "feature",
    "workstream",
    "systems",
    "minimum acceptance (PRD v0.18)",
    "owner",
    "design",
    "implementation",
    "evidence",
    "performance",
    "save and reload",
    "status",
    "next",
];

pub const STATUSES: [&str; 4] = ["not started", "partial", "built", "passing"];

/// What an item not started says it needs next.
pub const NOT_STARTED_NEXT: &str = "design and build before G6";

/// The SYS-28 workstreams (PRD v0.18, launch workstreams table).
pub const WORKSTREAMS: [(&str, &str); 4] = [
    ("L1", "tools"),
    ("L2", "mobility and safety"),
    ("L3", "management"),
    ("L4", "places and visitor economy"),
];

/// The workstream the PRD puts a launch item in: L1 GP-001 to 010, 010A
/// and 086 to 095; L2 GP-011 to 024 and 054 to 063; L3 GP-035 to 053; L4
/// GP-025 to 034 and 096.
pub fn workstream_of(id: &str) -> Option<&'static str> {
    if id == "GP-010A" {
        return Some("L1");
    }
    let n: u32 = id.strip_prefix("GP-")?.parse().ok()?;
    Some(match n {
        1..=10 | 86..=95 => "L1",
        11..=24 | 54..=63 => "L2",
        35..=53 => "L3",
        25..=34 | 96 => "L4",
        _ => return None,
    })
}

/// Post-launch additions (GP-064 to GP-085) a field names.
fn post_launch_ids(field: &str) -> Vec<String> {
    let b = field.as_bytes();
    let mut v = Vec::new();
    let mut i = 0;
    while let Some(k) = field[i..].find("GP-") {
        let at = i + k + 3;
        let digits: String = field[at..]
            .chars()
            .take_while(|c| c.is_ascii_digit())
            .collect();
        if digits.len() == 3 && b.get(at + 3) != Some(&b'A') {
            if let Ok(n) = digits.parse::<u32>() {
                if (64..=85).contains(&n) {
                    v.push(format!("GP-{digits}"));
                }
            }
        }
        i = at;
    }
    v
}

#[derive(Clone, Debug)]
pub struct Item {
    pub id: String,
    pub feature: String,
    pub workstream: String,
    pub status: String,
    pub next: String,
    pub evidence: String,
}

#[derive(Clone, Debug, Default)]
pub struct Checked {
    pub items: Vec<Item>,
    pub problems: Vec<String>,
}

impl Checked {
    pub fn count(&self, status: &str) -> usize {
        self.items.iter().filter(|i| i.status == status).count()
    }
}

/// The repository paths a field names: each `; `-separated part starts
/// with one (`crates/...`, `docs/...`, `evidence/...`).
fn paths(field: &str) -> Vec<&str> {
    field
        .split("; ")
        .filter_map(|p| p.split_whitespace().next())
        .filter(|p| {
            ["crates/", "docs/", "evidence/"]
                .iter()
                .any(|r| p.starts_with(r))
        })
        .collect()
}

/// Check the register text; `exists` says whether a repository path exists.
pub fn check(text: &str, exists: &dyn Fn(&str) -> bool) -> Checked {
    let mut c = Checked::default();
    let mut lines = text.lines();
    let head: Vec<&str> = lines.next().unwrap_or("").split('\t').collect();
    if head != COLUMNS {
        c.problems
            .push(format!("the header is not the {} columns", COLUMNS.len()));
    }
    for (k, line) in lines.enumerate().filter(|(_, l)| !l.trim().is_empty()) {
        let f: Vec<&str> = line.split('\t').collect();
        if f.len() != COLUMNS.len() {
            c.problems.push(format!(
                "line {}: {} fields, not {}",
                k + 2,
                f.len(),
                COLUMNS.len()
            ));
            continue;
        }
        let id = f[0];
        for (i, v) in f.iter().enumerate() {
            if v.trim().is_empty() {
                c.problems.push(format!("{id}: no {}", COLUMNS[i]));
            }
        }
        let ws = f[2];
        if let Some(want) = workstream_of(id) {
            if ws != want {
                let name = WORKSTREAMS
                    .iter()
                    .find(|w| w.0 == want)
                    .map(|w| w.1)
                    .unwrap_or("");
                c.problems.push(format!(
                    "{id}: workstream `{ws}`, but the PRD puts it in {want} ({name})"
                ));
            }
        }
        for field in f.iter().skip(1) {
            for gp in post_launch_ids(field) {
                c.problems.push(format!(
                    "{id}: names {gp}, a post-launch addition; launch behaviour must not need it"
                ));
            }
        }
        let status = f[11];
        if !STATUSES.contains(&status) {
            c.problems.push(if status.contains("defer") {
                format!("{id}: launch items are never deferred (no silent deferrals); it says `{status}`")
            } else {
                format!("{id}: status `{status}` is not one of {}", STATUSES.join(", "))
            });
        }
        if status != "not started" {
            for (col, field) in [(6, f[6]), (7, f[7]), (8, f[8])] {
                let ps = paths(field);
                if ps.is_empty() {
                    c.problems.push(format!(
                        "{id}: {status} but its {} names no file",
                        COLUMNS[col]
                    ));
                }
                for p in ps {
                    if !exists(p) {
                        c.problems.push(format!(
                            "{id}: its {} names `{p}`, which does not exist",
                            COLUMNS[col]
                        ));
                    }
                }
            }
            if f[12] == NOT_STARTED_NEXT {
                c.problems.push(format!(
                    "{id}: {status}, but its next step is still `{NOT_STARTED_NEXT}`: name what is left"
                ));
            }
        }
        if status == "passing" {
            if f[9] == "not measured" {
                c.problems.push(format!(
                    "{id}: passing, but its performance is not measured"
                ));
            }
            if f[10] == "not yet" {
                c.problems
                    .push(format!("{id}: passing, but save and reload is not tested"));
            }
        }
        c.items.push(Item {
            id: id.into(),
            feature: f[1].into(),
            workstream: ws.into(),
            status: status.into(),
            next: f[12].into(),
            evidence: f[8].into(),
        });
    }
    let want = launch_ids();
    let got: Vec<&str> = c.items.iter().map(|i| i.id.as_str()).collect();
    for id in &want {
        match got.iter().filter(|g| *g == id).count() {
            0 => c.problems.push(format!("{id} is missing")),
            1 => {}
            n => c.problems.push(format!("{id} is there {n} times")),
        }
    }
    for g in &got {
        if !want.iter().any(|w| w == g) {
            c.problems.push(format!(
                "{g} is not a launch item (GP-064 to GP-085 are post-launch)"
            ));
        }
    }
    c
}

pub fn markdown(c: &Checked, build: &str) -> String {
    let mut s = String::from("# Launch register (T-33, tracked from G3)\n\n");
    s.push_str(&format!(
        "Build {build}. Register `docs/register/launch_register.tsv`: {} items; {} problems.\n\n",
        c.items.len(),
        c.problems.len()
    ));
    for st in STATUSES {
        s.push_str(&format!("- {st}: {}\n", c.count(st)));
    }
    s.push_str("\n## By workstream\n\n| Workstream | Items |");
    for st in STATUSES {
        s.push_str(&format!(" {st} |"));
    }
    s.push_str("\n|---|---|");
    for _ in STATUSES {
        s.push_str("---|");
    }
    s.push('\n');
    for (w, name) in WORKSTREAMS {
        let of: Vec<&Item> = c.items.iter().filter(|i| i.workstream == w).collect();
        s.push_str(&format!("| {w} {name} | {} |", of.len()));
        for st in STATUSES {
            s.push_str(&format!(
                " {} |",
                of.iter().filter(|i| i.status == st).count()
            ));
        }
        s.push('\n');
    }
    s.push_str("\nL5 launch readiness is the pass over all 75 (integrated tests, assets, rights, accessibility, Mac budgets, saves, defects).\n");
    if !c.problems.is_empty() {
        s.push_str("\n## Problems\n\n");
        for p in &c.problems {
            s.push_str(&format!("- {p}\n"));
        }
    }
    s.push_str(
        "\n## Started\n\n| ID | Feature | Workstream | Status | Evidence | Next |\n|---|---|---|---|---|---|\n",
    );
    for i in c.items.iter().filter(|i| i.status != "not started") {
        s.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} |\n",
            i.id, i.feature, i.workstream, i.status, i.evidence, i.next
        ));
    }
    s.push_str("\n## Not started\n\n");
    let ns: Vec<String> = c
        .items
        .iter()
        .filter(|i| i.status == "not started")
        .map(|i| format!("{} {}", i.id, i.feature))
        .collect();
    s.push_str(&ns.join("; "));
    s.push('\n');
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str, status: &str, evidence: &str) -> String {
        let design = if status == "not started" {
            "none yet"
        } else {
            "docs/x.md"
        };
        let imp = if status == "not started" {
            "none"
        } else {
            "crates/x.rs"
        };
        let ws = workstream_of(id).unwrap_or("L1");
        let next = if status == "not started" {
            NOT_STARTED_NEXT
        } else {
            "the rest"
        };
        format!("{id}\tF\t{ws}\tSYS-01\tdo it\tClaude\t{design}\t{imp}\t{evidence}\tnot measured\tnot yet\t{status}\t{next}")
    }

    fn register(rows: &[String]) -> String {
        let mut s = COLUMNS.join("\t");
        for r in rows {
            s.push('\n');
            s.push_str(r);
        }
        s
    }

    fn all(status: &str) -> Vec<String> {
        launch_ids()
            .iter()
            .map(|id| row(id, status, "none"))
            .collect()
    }

    #[test]
    fn there_are_75_launch_items() {
        let ids = launch_ids();
        assert_eq!(ids.len(), 75);
        assert!(ids.contains(&"GP-010A".to_string()) && ids.contains(&"GP-096".to_string()));
        assert!(!ids.contains(&"GP-064".to_string()) && !ids.contains(&"GP-085".to_string()));
    }

    #[test]
    fn a_whole_register_of_items_not_started_is_sound() {
        let c = check(&register(&all("not started")), &|_| true);
        assert!(c.problems.is_empty(), "{:?}", c.problems);
        assert_eq!(c.count("not started"), 75);
    }

    #[test]
    fn missing_duplicate_and_post_launch_items_are_problems() {
        let mut rows = all("not started");
        rows.remove(0);
        rows.push(row("GP-002", "not started", "none"));
        rows.push(row("GP-070", "not started", "none"));
        let c = check(&register(&rows), &|_| true);
        let p = c.problems.join(" | ");
        assert!(p.contains("GP-001 is missing"), "{p}");
        assert!(p.contains("GP-002 is there 2 times"), "{p}");
        assert!(p.contains("GP-070 is not a launch item"), "{p}");
    }

    #[test]
    fn a_launch_item_is_never_deferred() {
        let mut rows = all("not started");
        rows[5] = row("GP-006", "deferred", "none");
        let c = check(&register(&rows), &|_| true);
        assert!(
            c.problems.iter().any(|p| p.contains("never deferred")),
            "{:?}",
            c.problems
        );
    }

    #[test]
    fn a_started_item_must_point_at_files_that_exist() {
        let mut rows = all("not started");
        rows[0] = row("GP-001", "partial", "evidence/gone.md");
        let c = check(&register(&rows), &|p| p != "evidence/gone.md");
        assert!(
            c.problems.iter().any(|p| p.contains("`evidence/gone.md`")),
            "{:?}",
            c.problems
        );
        rows[0] = row("GP-001", "partial", "none");
        let c = check(&register(&rows), &|_| true);
        assert!(
            c.problems
                .iter()
                .any(|p| p.contains("evidence names no file")),
            "{:?}",
            c.problems
        );
    }

    #[test]
    fn passing_needs_performance_and_save_and_reload() {
        let mut rows = all("not started");
        rows[0] = row("GP-001", "passing", "evidence/x.md");
        let c = check(&register(&rows), &|_| true);
        let p = c.problems.join(" | ");
        assert!(
            p.contains("performance is not measured")
                && p.contains("save and reload is not tested"),
            "{p}"
        );
    }

    #[test]
    fn every_item_is_in_its_prd_workstream() {
        let n = |w| {
            launch_ids()
                .iter()
                .filter(|i| workstream_of(i) == Some(w))
                .count()
        };
        assert_eq!((n("L1"), n("L2"), n("L3"), n("L4")), (21, 24, 19, 11));
        let mut rows = all("not started");
        rows[11] = rows[11].replacen("\tL2\t", "\tL4\t", 1);
        let c = check(&register(&rows), &|_| true);
        assert!(
            c.problems
                .iter()
                .any(|p| p.contains("GP-011: workstream `L4`, but the PRD puts it in L2")),
            "{:?}",
            c.problems
        );
    }

    #[test]
    fn a_started_item_says_what_is_left() {
        let mut rows = all("not started");
        rows[0] = row("GP-001", "partial", "evidence/x.md")
            .replace("\tthe rest", &format!("\t{NOT_STARTED_NEXT}"));
        let c = check(&register(&rows), &|_| true);
        assert!(
            c.problems
                .iter()
                .any(|p| p.contains("GP-001: partial, but its next step is still")),
            "{:?}",
            c.problems
        );
    }

    #[test]
    fn no_item_leans_on_a_post_launch_addition() {
        let mut rows = all("not started");
        rows[20] = rows[20].replace("SYS-01", "SYS-01; needs GP-071 first");
        rows[21] = rows[21].replace("SYS-01", "SYS-01, GP-010A, GP-063, GP-086");
        let c = check(&register(&rows), &|_| true);
        let p = c.problems.join(" | ");
        assert!(p.contains("names GP-071, a post-launch addition"), "{p}");
        assert_eq!(c.problems.len(), 1, "{p}");
    }

    #[test]
    fn the_registers_own_file_is_sound() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let text = std::fs::read_to_string(root.join("docs/register/launch_register.tsv")).unwrap();
        let c = check(&text, &|p| root.join(p).exists());
        assert!(c.problems.is_empty(), "{:#?}", c.problems);
        assert_eq!(c.items.len(), 75);
    }
}
