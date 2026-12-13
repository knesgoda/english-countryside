//! Section 56: the launch register (T-33 G3, SYS-28). Every one of the 75
//! launch items is tracked in `docs/register/launch_register.tsv` with its
//! owner, design, implementation, minimum acceptance, evidence,
//! performance, save and reload, and status. This checks the register is
//! whole and honest: every launch item there once, none deferred, and
//! every item past "not started" pointing at files that exist.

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

pub const COLUMNS: [&str; 12] = [
    "id",
    "feature",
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

#[derive(Clone, Debug)]
pub struct Item {
    pub id: String,
    pub feature: String,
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
        let status = f[10];
        if !STATUSES.contains(&status) {
            c.problems.push(if status.contains("defer") {
                format!("{id}: launch items are never deferred (no silent deferrals); it says `{status}`")
            } else {
                format!("{id}: status `{status}` is not one of {}", STATUSES.join(", "))
            });
        }
        if status != "not started" {
            for (col, field) in [(5, f[5]), (6, f[6]), (7, f[7])] {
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
        }
        if status == "passing" {
            if f[8] == "not measured" {
                c.problems.push(format!(
                    "{id}: passing, but its performance is not measured"
                ));
            }
            if f[9] == "not yet" {
                c.problems
                    .push(format!("{id}: passing, but save and reload is not tested"));
            }
        }
        c.items.push(Item {
            id: id.into(),
            feature: f[1].into(),
            status: status.into(),
            next: f[11].into(),
            evidence: f[7].into(),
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
    if !c.problems.is_empty() {
        s.push_str("\n## Problems\n\n");
        for p in &c.problems {
            s.push_str(&format!("- {p}\n"));
        }
    }
    s.push_str(
        "\n## Started\n\n| ID | Feature | Status | Evidence | Next |\n|---|---|---|---|---|\n",
    );
    for i in c.items.iter().filter(|i| i.status != "not started") {
        s.push_str(&format!(
            "| {} | {} | {} | {} | {} |\n",
            i.id, i.feature, i.status, i.evidence, i.next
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
        format!("{id}\tF\tSYS-01\tdo it\tClaude\t{design}\t{imp}\t{evidence}\tnot measured\tnot yet\t{status}\tnext")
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
    fn the_registers_own_file_is_sound() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let text = std::fs::read_to_string(root.join("docs/register/launch_register.tsv")).unwrap();
        let c = check(&text, &|p| root.join(p).exists());
        assert!(c.problems.is_empty(), "{:#?}", c.problems);
        assert_eq!(c.items.len(), 75);
    }
}
