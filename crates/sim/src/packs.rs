//! Content packs (T-13; SYS-21 data-driven definitions, SYS-23 data-only
//! mods).
//!
//! A pack is a plain text file of building definitions in its own
//! namespace, written by a content author and read without recompiling the
//! game. Nothing in a pack runs: it only describes buildings made of the
//! same homes, shops, workshops and pubs the game's own catalogue uses.
//!
//! - **The checks** (`check`). Every pack is read whole and refused whole
//!   if anything in it is wrong, with every problem listed by line, record
//!   and field: a format (schema) newer than this build reads, missing or
//!   duplicate fields, ids outside the pack's namespace or used twice,
//!   references to definitions, units or packs that are not there, values
//!   out of range (sizes, floors, people, years, times, negative stock),
//!   units of measure the game does not take (feet), doors off the
//!   building or with no stair below them, and packs or definitions that
//!   are too big.
//! - **Using a pack** (`UsePack`, journal tag "usepack") adds its buildings
//!   to the world. The pack's whole text goes into the journal and the
//!   save, so a save carries every definition its buildings were built
//!   from and replays the same anywhere. A refused pack changes nothing.
//! - **Newer versions** (`UsePack` again with a higher version) replace a
//!   pack only if every definition a standing building was built from is
//!   still there and unchanged (the old one stays as a tombstone in effect:
//!   a changed building needs a new id), and every pack used after it
//!   still reads.
//! - **Dropping a pack** (`DropPack`, "droppack") is refused while any
//!   building stands from it or another pack needs it.
//! - **Saves are protected.** Loading re-reads every pack in the save; a
//!   pack this build cannot read (made by a newer build) or a building
//!   whose definition nothing defines refuses the load with the reason,
//!   and the file is left as it was.
//!
//! A pack sees the game's catalogue and the packs used before it: it can
//! copy (`like`) any of their buildings and `requires` names the packs it
//! needs. Packs may define homes, shops, workshops and pubs; schools,
//! surgeries, stations and the like need staff, seats and services a pack
//! cannot describe yet.

use crate::content::{self, AccessDef, BuildingDef, JobDef, UnitDef};
use crate::model::{AccessKind, PlaceKind, UnitUse, ALL_WEEK, MON_SAT, WEEKDAYS};
use crate::world::World;
use ec_sim_core::{Dec, DecodeError, Enc, Tick, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;

/// The pack format this build reads (`ecpack 1`).
pub const SCHEMA: u32 = 1;
/// Largest pack, in bytes of text.
pub const MAX_PACK_BYTES: usize = 64 * 1024;
/// Most buildings in one pack.
pub const MAX_BUILDINGS: usize = 64;
/// Most units, doors and jobs in one building.
pub const MAX_UNITS: usize = 16;
pub const MAX_DOORS: usize = 32;
pub const MAX_JOBS: usize = 32;
/// Longest name, label or note.
pub const MAX_TEXT: usize = 80;
/// Most packs one world uses.
pub const MAX_PACKS: usize = 32;
/// Building sizes (mm).
pub const MIN_SIDE_MM: i64 = 3_000;
pub const MAX_WIDTH_MM: i64 = 60_000;
pub const MAX_DEPTH_MM: i64 = 40_000;
/// Highest floor (0 is the ground floor).
pub const MAX_FLOOR: u32 = 5;
/// Most people one home is for.
pub const MAX_HOME_PEOPLE: u32 = 8;
/// Most opening stock a shop can hold (crates).
pub const MAX_STOCK: i64 = 400;
/// Earliest year a pack building can date from (the game's first year).
pub const FIRST_YEAR: u32 = 1066;
/// Building ids in saves that no definition carries: buildings from
/// before definitions were recorded, the edge of the map, and a castle
/// reopened to visitors (Section 59).
pub const PLACEHOLDER_DEFS: [&str; 3] = ["ec.legacy", "ec.gateway", "ec.castle"];

/// One problem with a pack, pointing at its line, record and field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    /// Line in the pack (from 1); 0 for the pack as a whole.
    pub line: usize,
    /// The pack id or building id the problem is in.
    pub record: String,
    pub field: String,
    pub problem: String,
}

impl fmt::Display for Diagnostic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.line > 0 {
            write!(f, "line {}: ", self.line)?;
        }
        write!(f, "{}: {}: {}", self.record, self.field, self.problem)
    }
}

/// A building from a pack: the definition the game builds from, and how
/// it looks.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PackDef {
    pub def: BuildingDef,
    /// What it looks like ("a row of almshouses").
    pub style: &'static str,
    /// What it is made of ("limestone walls, stone slate roof").
    pub materials: &'static str,
    /// The definition it was copied from, if any.
    pub like: Option<String>,
}

/// A pack as read: its manifest, its buildings and the text it came from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pack {
    pub id: String,
    pub version: u32,
    pub title: String,
    pub author: String,
    pub licence: String,
    /// Packs it needs, with the lowest version of each.
    pub requires: Vec<(String, u32)>,
    pub defs: Vec<PackDef>,
    pub text: String,
}

/// The packs a world uses, in the order they were first used.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Packs {
    pub list: Vec<Pack>,
}

impl Packs {
    /// The pack building `id`, from any pack in use.
    pub fn def(&self, id: &str) -> Option<&PackDef> {
        self.list
            .iter()
            .flat_map(|p| p.defs.iter())
            .find(|d| d.def.id == id)
    }

    /// The pack that defines building `id`.
    pub fn pack_of(&self, id: &str) -> Option<&Pack> {
        self.list
            .iter()
            .find(|p| p.defs.iter().any(|d| d.def.id == id))
    }
}

// ---------------------------------------------------------------- strings

/// Pack text lives as long as the program: definitions hold `&'static str`
/// like the game's own catalogue. Each distinct string is kept once, so
/// using or loading the same pack again costs nothing more.
fn intern(s: &str) -> &'static str {
    use std::sync::{Mutex, OnceLock};
    static TABLE: OnceLock<Mutex<BTreeSet<&'static str>>> = OnceLock::new();
    let mut t = TABLE
        .get_or_init(Default::default)
        .lock()
        .unwrap_or_else(|e| e.into_inner());
    if let Some(&x) = t.get(s) {
        return x;
    }
    let x: &'static str = Box::leak(s.to_string().into_boxed_str());
    t.insert(x);
    x
}

/// Split a line into words, keeping "quoted text" together (quotes
/// removed).
fn words(s: &str) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut any = false;
    for c in s.chars() {
        match c {
            '"' => {
                quoted = !quoted;
                any = true;
            }
            c if c.is_whitespace() && !quoted => {
                if any {
                    out.push(std::mem::take(&mut cur));
                    any = false;
                }
            }
            c => {
                cur.push(c);
                any = true;
            }
        }
    }
    if quoted {
        return Err("a quote is not closed".into());
    }
    if any {
        out.push(cur);
    }
    Ok(out)
}

/// `key=value` words after the first.
fn attrs(ws: &[String], allowed: &[&str]) -> Result<BTreeMap<String, String>, (String, String)> {
    let mut m = BTreeMap::new();
    for w in ws {
        let Some((k, v)) = w.split_once('=') else {
            return Err((w.clone(), "expected name=value".into()));
        };
        if !allowed.contains(&k) {
            return Err((
                k.to_string(),
                format!("unknown field (expected {})", allowed.join(", ")),
            ));
        }
        if m.insert(k.to_string(), v.to_string()).is_some() {
            return Err((k.to_string(), "given twice".into()));
        }
    }
    Ok(m)
}

fn whole(s: &str) -> Result<i64, String> {
    let t = s.trim();
    let digits = t.strip_prefix('-').unwrap_or(t);
    if digits.is_empty() || digits.len() > 9 || !digits.chars().all(|c| c.is_ascii_digit()) {
        return Err(format!("`{t}` is not a whole number"));
    }
    t.parse::<i64>()
        .map_err(|_| format!("`{t}` is not a whole number"))
}

/// A length with its unit ("18 m", "8.5m", "850 cm", "-6000mm") in mm.
pub fn length_mm(s: &str) -> Result<i64, String> {
    let t = s.trim();
    let split = t
        .find(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-'))
        .unwrap_or(t.len());
    let (num, unit) = (t[..split].trim(), t[split..].trim());
    let scale: i64 = match unit {
        "m" => 1_000,
        "cm" => 10,
        "mm" => 1,
        "" => return Err(format!("`{t}` has no unit: give m, cm or mm")),
        u => return Err(format!("unsupported unit `{u}`: use m, cm or mm")),
    };
    let (neg, num) = match num.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, num),
    };
    let (int, frac) = num.split_once('.').unwrap_or((num, ""));
    let ok = |d: &str| d.chars().all(|c| c.is_ascii_digit());
    if int.is_empty() || int.len() > 6 || !ok(int) || !ok(frac) {
        return Err(format!("`{t}` is not a length"));
    }
    let places = match scale {
        1_000 => 3,
        10 => 1,
        _ => 0,
    };
    if frac.len() > places {
        return Err(format!(
            "`{t}` is too fine: lengths are kept to the millimetre"
        ));
    }
    let mut v = int.parse::<i64>().unwrap_or(0) * scale;
    if !frac.is_empty() {
        let f = frac.parse::<i64>().unwrap_or(0);
        v += f * scale / 10i64.pow(frac.len() as u32);
    }
    Ok(if neg { -v } else { v })
}

/// "07:30" as a time of day; "24:00" is midnight at the end of the day.
fn clock(s: &str) -> Result<Tick, String> {
    let bad = || format!("`{s}` is not a time like 07:30");
    let (h, m) = s.split_once(':').ok_or_else(bad)?;
    if h.len() != 2 || m.len() != 2 {
        return Err(bad());
    }
    let h: u64 = h.parse().map_err(|_| bad())?;
    let m: u64 = m.parse().map_err(|_| bad())?;
    if m > 59 || h > 24 || (h == 24 && m > 0) {
        return Err(format!("`{s}` is not a time of day"));
    }
    Ok(h * TICKS_PER_HOUR + m * TICKS_PER_MINUTE)
}

/// Working days: "weekdays", "mon-sat", "all", or days like "mon,wed,fri".
fn days(s: &str) -> Result<u32, String> {
    match s {
        "weekdays" => return Ok(WEEKDAYS),
        "mon-sat" => return Ok(MON_SAT),
        "all" => return Ok(ALL_WEEK),
        _ => {}
    }
    let names = ["mon", "tue", "wed", "thu", "fri", "sat", "sun"];
    let mut bits = 0;
    for d in s.split(',') {
        let Some(i) = names.iter().position(|n| *n == d) else {
            return Err(format!(
                "`{d}` is not a day: use weekdays, mon-sat, all or days like mon,wed,fri"
            ));
        };
        bits |= 1 << i;
    }
    Ok(bits)
}

/// A namespaced name part: a lowercase letter, then letters, digits or _.
fn good_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 32
        && s.starts_with(|c: char| c.is_ascii_lowercase())
        && s.chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
}

/// The pack id a text declares, if it has a `pack` line (for refusals
/// before it is read).
pub fn declared_id(text: &str) -> Option<String> {
    let lines = content_lines(text);
    lines
        .iter()
        .skip(1)
        .map(|&(_, l)| key_rest(l))
        .take_while(|&(k, _)| k != "building")
        .find(|&(k, _)| k == "pack")
        .map(|(_, v)| v.to_string())
}

/// The lines `check` reads, numbered from 1: trimmed, without blank lines
/// or comments.
fn content_lines(text: &str) -> Vec<(usize, &str)> {
    text.lines()
        .enumerate()
        .map(|(i, l)| (i + 1, l.trim()))
        .filter(|(_, l)| !l.is_empty() && !l.starts_with('#'))
        .collect()
}

/// A line's key and the rest of it, split at the first whitespace of any
/// kind.
fn key_rest(l: &str) -> (&str, &str) {
    match l.split_once(char::is_whitespace) {
        Some((k, v)) => (k, v.trim()),
        None => (l, ""),
    }
}

// ---------------------------------------------------------------- reading

/// A building as written, before it is checked.
#[derive(Default)]
struct Raw {
    line: usize,
    id: String,
    like: Option<(usize, String)>,
    fields: BTreeMap<&'static str, (usize, String)>,
    units: Vec<(usize, UnitDef)>,
    /// `unit` lines written, counting any that were refused.
    wrote_units: usize,
    doors: Vec<(usize, i64, AccessDef)>,
    jobs: Vec<(usize, i64, JobDef)>,
}

const BUILDING_FIELDS: [&str; 9] = [
    "name",
    "width",
    "depth",
    "from",
    "era",
    "style",
    "materials",
    "stock",
    "like",
];

struct Reader {
    diags: Vec<Diagnostic>,
}

impl Reader {
    fn bad(&mut self, line: usize, record: &str, field: &str, problem: impl Into<String>) {
        self.diags.push(Diagnostic {
            line,
            record: record.to_string(),
            field: field.to_string(),
            problem: problem.into(),
        });
    }
}

/// Read and check a pack against the packs used before it. Refused whole,
/// with every problem found, if anything is wrong.
pub fn check(text: &str, before: &[Pack]) -> Result<Pack, Vec<Diagnostic>> {
    let mut r = Reader { diags: vec![] };
    if text.len() > MAX_PACK_BYTES {
        r.bad(
            0,
            "pack",
            "size",
            format!(
                "{} bytes is too big: a pack holds at most {MAX_PACK_BYTES}",
                text.len()
            ),
        );
        return Err(r.diags);
    }
    let lines = content_lines(text);
    // The format first: nothing else can be read without it.
    match lines.first() {
        None => {
            r.bad(0, "pack", "ecpack", "the pack is empty");
            return Err(r.diags);
        }
        Some(&(n, l)) => {
            let ws: Vec<&str> = l.split_whitespace().collect();
            if ws.first() != Some(&"ecpack") || ws.len() != 2 {
                r.bad(n, "pack", "ecpack", "the first line must be `ecpack 1`");
                return Err(r.diags);
            }
            match ws[1].parse::<u32>() {
                Ok(v) if v == SCHEMA => {}
                Ok(v) if v > SCHEMA => {
                    r.bad(
                        n,
                        "pack",
                        "ecpack",
                        format!(
                            "format {v} is newer than this build reads ({SCHEMA}): use a newer build of the game for this pack"
                        ),
                    );
                    return Err(r.diags);
                }
                _ => {
                    r.bad(
                        n,
                        "pack",
                        "ecpack",
                        format!("`{}` is not a pack format", ws[1]),
                    );
                    return Err(r.diags);
                }
            }
        }
    }
    // The manifest, then the buildings.
    let mut manifest: BTreeMap<&'static str, (usize, String)> = BTreeMap::new();
    let mut requires: Vec<(usize, String, u32)> = vec![];
    let mut raws: Vec<Raw> = vec![];
    for &(n, l) in &lines[1..] {
        let (key, rest) = key_rest(l);
        let record = raws
            .last()
            .map(|b| b.id.clone())
            .unwrap_or_else(|| "pack".to_string());
        if key == "building" {
            raws.push(Raw {
                line: n,
                id: rest.to_string(),
                ..Default::default()
            });
            continue;
        }
        let Some(b) = raws.last_mut() else {
            // Manifest fields.
            let k: &'static str = match key {
                "pack" => "pack",
                "version" => "version",
                "title" => "title",
                "author" => "author",
                "licence" | "license" => "licence",
                "requires" => {
                    let ws: Vec<&str> = rest.split_whitespace().collect();
                    match (ws.first(), ws.get(1).map(|v| whole(v))) {
                        (Some(id), Some(Ok(v))) if ws.len() == 2 && (1..=65_535).contains(&v) => {
                            requires.push((n, id.to_string(), v as u32))
                        }
                        _ => r.bad(
                            n,
                            "pack",
                            "requires",
                            "expected `requires <pack id> <lowest version>`",
                        ),
                    }
                    continue;
                }
                _ => {
                    r.bad(
                        n,
                        "pack",
                        key,
                        "unknown field (expected pack, version, title, author, licence, requires or building)",
                    );
                    continue;
                }
            };
            if rest.is_empty() {
                r.bad(n, "pack", k, "has no value");
            } else if let Some((m, _)) = manifest.get(k) {
                r.bad(n, "pack", k, format!("given twice (first on line {m})"));
            } else {
                manifest.insert(k, (n, rest.to_string()));
            }
            continue;
        };
        match key {
            "unit" => {
                b.wrote_units += 1;
                let ws = match words(rest) {
                    Ok(w) => w,
                    Err(e) => {
                        r.bad(n, &record, "unit", e);
                        continue;
                    }
                };
                let (usage, place) = match ws.first().map(String::as_str) {
                    Some("home") => (UnitUse::Dwelling, PlaceKind::Home),
                    Some("shop") => (UnitUse::Retail, PlaceKind::Shop),
                    Some("workshop") => (UnitUse::Workplace, PlaceKind::Workshop),
                    Some("pub") => (UnitUse::Workplace, PlaceKind::Pub),
                    Some(other) => {
                        r.bad(
                            n,
                            &record,
                            "unit",
                            format!("`{other}` is not a unit packs can define (home, shop, workshop or pub)"),
                        );
                        continue;
                    }
                    None => {
                        r.bad(
                            n,
                            &record,
                            "unit",
                            "expected `unit home|shop|workshop|pub ...`",
                        );
                        continue;
                    }
                };
                let a = match attrs(&ws[1..], &["floor", "people", "label"]) {
                    Ok(a) => a,
                    Err((f, e)) => {
                        r.bad(n, &record, &format!("unit {f}"), e);
                        continue;
                    }
                };
                let floor = match a.get("floor").map(|v| whole(v)) {
                    None => 0,
                    Some(Ok(v)) if (0..=MAX_FLOOR as i64).contains(&v) => v as u32,
                    Some(Ok(v)) => {
                        r.bad(
                            n,
                            &record,
                            "unit floor",
                            format!("{v} is out of range: floors are 0 (ground) to {MAX_FLOOR}"),
                        );
                        continue;
                    }
                    Some(Err(e)) => {
                        r.bad(n, &record, "unit floor", e);
                        continue;
                    }
                };
                let capacity = match (usage, a.get("people").map(|v| whole(v))) {
                    (UnitUse::Dwelling, Some(Ok(v)))
                        if (1..=MAX_HOME_PEOPLE as i64).contains(&v) =>
                    {
                        v as u32
                    }
                    (UnitUse::Dwelling, Some(Ok(v))) => {
                        r.bad(
                            n,
                            &record,
                            "unit people",
                            format!(
                                "{v} is out of range: a home is for 1 to {MAX_HOME_PEOPLE} people"
                            ),
                        );
                        continue;
                    }
                    (_, Some(Err(e))) => {
                        r.bad(n, &record, "unit people", e);
                        continue;
                    }
                    (UnitUse::Dwelling, None) => {
                        r.bad(
                            n,
                            &record,
                            "unit people",
                            "a home needs people=<how many it is for>",
                        );
                        continue;
                    }
                    (_, Some(Ok(_))) => {
                        r.bad(
                            n,
                            &record,
                            "unit people",
                            "only homes say how many people they are for",
                        );
                        continue;
                    }
                    (_, None) => 0,
                };
                let label = a.get("label").cloned().unwrap_or_default();
                if label.is_empty() || label.len() > MAX_TEXT {
                    r.bad(
                        n,
                        &record,
                        "unit label",
                        format!("give a label of 1 to {MAX_TEXT} characters"),
                    );
                    continue;
                }
                b.units.push((
                    n,
                    UnitDef {
                        floor,
                        usage,
                        label: intern(&label),
                        place,
                        capacity,
                    },
                ));
            }
            "door" => {
                let ws = match words(rest) {
                    Ok(w) => w,
                    Err(e) => {
                        r.bad(n, &record, "door", e);
                        continue;
                    }
                };
                let kind = match ws.first().map(String::as_str) {
                    Some("residential") => AccessKind::Residential,
                    Some("public") => AccessKind::Public,
                    Some("service") => AccessKind::Service,
                    _ => {
                        r.bad(
                            n,
                            &record,
                            "door",
                            "expected `door residential|public|service unit=<n> x=<length> y=<length> ...`",
                        );
                        continue;
                    }
                };
                let a = match attrs(&ws[1..], &["unit", "x", "y", "floor", "label"]) {
                    Ok(a) => a,
                    Err((f, e)) => {
                        r.bad(n, &record, &format!("door {f}"), e);
                        continue;
                    }
                };
                let mut fail = false;
                let mut get_len = |f: &str, r: &mut Reader| match a.get(f).map(|v| length_mm(v)) {
                    Some(Ok(v)) => v,
                    Some(Err(e)) => {
                        r.bad(n, &record, &format!("door {f}"), e);
                        fail = true;
                        0
                    }
                    None => {
                        r.bad(n, &record, &format!("door {f}"), "missing");
                        fail = true;
                        0
                    }
                };
                let x = get_len("x", &mut r);
                let y = get_len("y", &mut r);
                let unit = match a.get("unit").map(|v| whole(v)) {
                    Some(Ok(v)) => v,
                    Some(Err(e)) => {
                        r.bad(n, &record, "door unit", e);
                        continue;
                    }
                    None => {
                        r.bad(
                            n,
                            &record,
                            "door unit",
                            "missing: say which unit (from 1) it opens",
                        );
                        continue;
                    }
                };
                let floor = match a.get("floor").map(|v| whole(v)) {
                    None => 0,
                    Some(Ok(v)) if (0..=MAX_FLOOR as i64).contains(&v) => v as u32,
                    Some(Ok(v)) => {
                        r.bad(
                            n,
                            &record,
                            "door floor",
                            format!("{v} is out of range: floors are 0 (ground) to {MAX_FLOOR}"),
                        );
                        continue;
                    }
                    Some(Err(e)) => {
                        r.bad(n, &record, "door floor", e);
                        continue;
                    }
                };
                let label = a.get("label").cloned().unwrap_or_default();
                if label.is_empty() || label.len() > MAX_TEXT {
                    r.bad(
                        n,
                        &record,
                        "door label",
                        format!("give a label of 1 to {MAX_TEXT} characters"),
                    );
                    continue;
                }
                if fail {
                    continue;
                }
                b.doors.push((
                    n,
                    unit,
                    AccessDef {
                        kind,
                        unit: 0,
                        x,
                        y,
                        floor,
                        label: intern(&label),
                    },
                ));
            }
            "job" => {
                let ws = match words(rest) {
                    Ok(w) => w,
                    Err(e) => {
                        r.bad(n, &record, "job", e);
                        continue;
                    }
                };
                let a = match attrs(&ws, &["unit", "title", "from", "to", "days"]) {
                    Ok(a) => a,
                    Err((f, e)) => {
                        r.bad(n, &record, &format!("job {f}"), e);
                        continue;
                    }
                };
                let unit = match a.get("unit").map(|v| whole(v)) {
                    Some(Ok(v)) => v,
                    Some(Err(e)) => {
                        r.bad(n, &record, "job unit", e);
                        continue;
                    }
                    None => {
                        r.bad(
                            n,
                            &record,
                            "job unit",
                            "missing: say which unit (from 1) it is in",
                        );
                        continue;
                    }
                };
                let title = a.get("title").cloned().unwrap_or_default();
                if title.is_empty() || title.len() > MAX_TEXT {
                    r.bad(
                        n,
                        &record,
                        "job title",
                        format!("give a title of 1 to {MAX_TEXT} characters"),
                    );
                    continue;
                }
                let (start, end) = match (
                    a.get("from").map(|v| clock(v)),
                    a.get("to").map(|v| clock(v)),
                ) {
                    (Some(Ok(s)), Some(Ok(e))) if s < e => (s, e),
                    (Some(Ok(_)), Some(Ok(_))) => {
                        r.bad(
                            n,
                            &record,
                            "job to",
                            "must be after `from` (shifts end the day they start)",
                        );
                        continue;
                    }
                    (Some(Err(e)), _) => {
                        r.bad(n, &record, "job from", e);
                        continue;
                    }
                    (_, Some(Err(e))) => {
                        r.bad(n, &record, "job to", e);
                        continue;
                    }
                    _ => {
                        r.bad(n, &record, "job", "needs from=HH:MM and to=HH:MM");
                        continue;
                    }
                };
                let d = match a.get("days").map(|v| days(v)) {
                    Some(Ok(d)) => d,
                    Some(Err(e)) => {
                        r.bad(n, &record, "job days", e);
                        continue;
                    }
                    None => {
                        r.bad(
                            n,
                            &record,
                            "job days",
                            "missing: weekdays, mon-sat, all or days like mon,wed",
                        );
                        continue;
                    }
                };
                b.jobs.push((
                    n,
                    unit,
                    JobDef {
                        unit: 0,
                        title: intern(&title),
                        start,
                        end,
                        days: d,
                    },
                ));
            }
            k => {
                let Some(&field) = BUILDING_FIELDS.iter().find(|f| **f == k) else {
                    r.bad(
                        n,
                        &record,
                        k,
                        "unknown field (expected like, name, width, depth, from, era, style, materials, stock, unit, door or job)",
                    );
                    continue;
                };
                if rest.is_empty() {
                    r.bad(n, &record, field, "has no value");
                } else if k == "like" {
                    if let Some((m, _)) = &b.like {
                        r.bad(
                            n,
                            &record,
                            field,
                            format!("given twice (first on line {m})"),
                        );
                    } else if !b.fields.is_empty()
                        || !b.units.is_empty()
                        || !b.doors.is_empty()
                        || !b.jobs.is_empty()
                    {
                        r.bad(
                            n,
                            &record,
                            field,
                            "must come first in the building, before what it changes",
                        );
                    } else {
                        b.like = Some((n, rest.to_string()));
                    }
                } else if let Some((m, _)) = b.fields.get(field) {
                    r.bad(
                        n,
                        &record,
                        field,
                        format!("given twice (first on line {m})"),
                    );
                } else {
                    b.fields.insert(field, (n, rest.to_string()));
                }
            }
        }
    }

    // The manifest.
    let need = |k: &'static str, r: &mut Reader| -> (usize, String) {
        match manifest.get(k) {
            Some(v) => v.clone(),
            None => {
                r.bad(0, "pack", k, "missing");
                (0, String::new())
            }
        }
    };
    let (idl, id) = need("pack", &mut r);
    let (vl, vs) = need("version", &mut r);
    let text_field = |k: &'static str, r: &mut Reader| {
        let (l, v) = need(k, r);
        if l > 0 && v.chars().count() > MAX_TEXT {
            r.bad(
                l,
                "pack",
                k,
                format!("is longer than {MAX_TEXT} characters"),
            );
        }
        v
    };
    let title = text_field("title", &mut r);
    let author = text_field("author", &mut r);
    let licence = text_field("licence", &mut r);
    if idl > 0 {
        match id.strip_prefix("custom.") {
            Some(name) if good_name(name) => {}
            _ if id == "ec" || id.starts_with("ec.") => r.bad(
                idl,
                "pack",
                "pack",
                "the ec namespace is the game's own: packs use custom.<name>",
            ),
            _ => r.bad(
                idl,
                "pack",
                "pack",
                format!(
                    "`{id}` is not a pack id: use custom.<name> (lowercase letters, digits and _)"
                ),
            ),
        }
    }
    let version = match whole(&vs) {
        Ok(v) if (1..=65_535).contains(&v) => v as u32,
        Ok(v) if vl > 0 => {
            r.bad(
                vl,
                "pack",
                "version",
                format!("{v} is out of range: versions are 1 to 65535"),
            );
            0
        }
        Err(e) if vl > 0 => {
            r.bad(vl, "pack", "version", e);
            0
        }
        _ => 0,
    };
    let record = if id.is_empty() {
        "pack".to_string()
    } else {
        id.clone()
    };
    for (n, rid, min) in &requires {
        if *rid == id {
            r.bad(*n, &record, "requires", "a pack cannot require itself");
            continue;
        }
        match before.iter().find(|p| p.id == *rid) {
            None => r.bad(
                *n,
                &record,
                "requires",
                format!("needs {rid} version {min} or later, which this world does not use (use it first)"),
            ),
            Some(p) if p.version < *min => r.bad(
                *n,
                &record,
                "requires",
                format!("needs {rid} version {min} or later; this world uses version {}", p.version),
            ),
            Some(_) => {}
        }
    }
    if raws.is_empty() {
        r.bad(0, &record, "building", "the pack defines no buildings");
    }
    if raws.len() > MAX_BUILDINGS {
        r.bad(
            raws[MAX_BUILDINGS].line,
            &record,
            "building",
            format!("too many buildings: a pack holds at most {MAX_BUILDINGS}"),
        );
    }

    // The buildings.
    let mut defs: Vec<PackDef> = vec![];
    let mut first_line: BTreeMap<String, usize> = BTreeMap::new();
    for b in &raws {
        if let Some(d) = building(&mut r, b, &id, &requires, before, &defs, &first_line) {
            defs.push(d);
        }
        first_line.entry(b.id.clone()).or_insert(b.line);
    }
    if r.diags.is_empty() {
        Ok(Pack {
            id,
            version,
            title,
            author,
            licence,
            requires: requires.into_iter().map(|(_, i, v)| (i, v)).collect(),
            defs,
            text: text.to_string(),
        })
    } else {
        r.diags.sort_by_key(|d| d.line);
        Err(r.diags)
    }
}

/// Check one building and make its definition.
fn building(
    r: &mut Reader,
    b: &Raw,
    pack: &str,
    requires: &[(usize, String, u32)],
    before: &[Pack],
    done: &[PackDef],
    first_line: &BTreeMap<String, usize>,
) -> Option<PackDef> {
    let rec = b.id.as_str();
    let n0 = r.diags.len();
    // Its id: in the pack's namespace, and new.
    let prefix = format!("{pack}.building.");
    match b.id.strip_prefix(&prefix) {
        Some(name) if good_name(name) => {}
        _ => r.bad(
            b.line,
            rec,
            "id",
            format!("must be {prefix}<name> (lowercase letters, digits and _)"),
        ),
    }
    if let Some(m) = first_line.get(&b.id) {
        r.bad(
            b.line,
            rec,
            "id",
            format!("duplicate id: already defined on line {m}"),
        );
    } else if content::find_ref(&b.id).is_some() {
        r.bad(
            b.line,
            rec,
            "id",
            "duplicate id: the game's own catalogue has it",
        );
    } else if let Some(p) = before
        .iter()
        .find(|p| p.defs.iter().any(|d| d.def.id == b.id))
    {
        r.bad(
            b.line,
            rec,
            "id",
            format!("duplicate id: pack {} defines it", p.id),
        );
    }

    // What it copies.
    let mut base: Option<(BuildingDef, &'static str, &'static str)> = None;
    if let Some((n, like)) = &b.like {
        if let Some(d) = content::find_ref(like) {
            let (s, m) = crate::condition::style_of(like);
            base = Some((d.clone(), s, m));
        } else if let Some(d) = done.iter().find(|d| d.def.id == *like) {
            base = Some((d.def.clone(), d.style, d.materials));
        } else if let Some((p, d)) = before
            .iter()
            .find_map(|p| p.defs.iter().find(|d| d.def.id == *like).map(|d| (p, d)))
        {
            if requires.iter().any(|(_, id, _)| *id == p.id) {
                base = Some((d.def.clone(), d.style, d.materials));
            } else {
                r.bad(
                    *n,
                    rec,
                    "like",
                    format!(
                        "{like} is in pack {}, which this pack does not require",
                        p.id
                    ),
                );
            }
        } else if first_line.contains_key(like) || like == &b.id {
            r.bad(
                *n,
                rec,
                "like",
                format!("{like} is defined further down: define it first"),
            );
        } else {
            r.bad(
                *n,
                rec,
                "like",
                format!("missing reference: no building `{like}` in the game or the packs this one requires"),
            );
        }
    }

    let field = |k: &str| b.fields.get(k).cloned();
    let num_len = |k: &'static str, lo: i64, hi: i64, r: &mut Reader| -> Option<i64> {
        let (n, v) = field(k)?;
        match length_mm(&v) {
            Ok(mm) if (lo..=hi).contains(&mm) => Some(mm),
            Ok(mm) => {
                r.bad(
                    n,
                    rec,
                    k,
                    format!(
                        "{} m is out of range: {} m to {} m",
                        fmt_m(mm),
                        fmt_m(lo),
                        fmt_m(hi)
                    ),
                );
                None
            }
            Err(e) => {
                r.bad(n, rec, k, e);
                None
            }
        }
    };
    let width = num_len("width", MIN_SIDE_MM, MAX_WIDTH_MM, r);
    let depth = num_len("depth", MIN_SIDE_MM, MAX_DEPTH_MM, r);
    let text = |k: &'static str, r: &mut Reader| -> Option<&'static str> {
        let (n, v) = field(k)?;
        if v.chars().count() > MAX_TEXT {
            r.bad(n, rec, k, format!("is longer than {MAX_TEXT} characters"));
            None
        } else {
            Some(intern(&v))
        }
    };
    let name = text("name", r);
    let era = text("era", r);
    let style = text("style", r);
    let materials = text("materials", r);
    let from = field("from").and_then(|(n, v)| match whole(&v) {
        Ok(y) if (FIRST_YEAR as i64..=crate::eras::BASE_YEAR as i64).contains(&y) => Some(y as u32),
        Ok(y) => {
            r.bad(
                n,
                rec,
                "from",
                format!(
                    "{y} is out of range: {FIRST_YEAR} to {}",
                    crate::eras::BASE_YEAR
                ),
            );
            None
        }
        Err(e) => {
            r.bad(n, rec, "from", e);
            None
        }
    });
    let stock = field("stock").and_then(|(n, v)| match whole(&v) {
        Ok(s) if s < 0 => {
            r.bad(
                n,
                rec,
                "stock",
                "negative stock: a shop opens with 0 or more crates",
            );
            None
        }
        Ok(s) if s > MAX_STOCK => {
            r.bad(
                n,
                rec,
                "stock",
                format!("{s} is too much: at most {MAX_STOCK} crates"),
            );
            None
        }
        Ok(s) => Some(s),
        Err(e) => {
            r.bad(n, rec, "stock", e);
            None
        }
    });

    if name.is_none() && !b.fields.contains_key("name") {
        r.bad(
            b.line,
            rec,
            "name",
            "missing: every building needs its own name",
        );
    }
    let copied = base.is_some();
    if !copied && b.like.is_none() {
        for (k, have) in [
            ("width", b.fields.contains_key("width")),
            ("depth", b.fields.contains_key("depth")),
            ("from", b.fields.contains_key("from")),
        ] {
            if !have {
                r.bad(b.line, rec, k, "missing");
            }
        }
        if b.wrote_units == 0 {
            r.bad(
                b.line,
                rec,
                "unit",
                "missing: a building needs at least one unit",
            );
        }
    }
    if b.units.len() > MAX_UNITS {
        r.bad(
            b.units[MAX_UNITS].0,
            rec,
            "unit",
            format!("too many units: at most {MAX_UNITS}"),
        );
    }
    if b.doors.len() > MAX_DOORS {
        r.bad(
            b.doors[MAX_DOORS].0,
            rec,
            "door",
            format!("too many doors: at most {MAX_DOORS}"),
        );
    }
    if b.jobs.len() > MAX_JOBS {
        r.bad(
            b.jobs[MAX_JOBS].0,
            rec,
            "job",
            format!("too many jobs: at most {MAX_JOBS}"),
        );
    }
    // Without what it copies, or with a unit refused (so units cannot be
    // counted), nothing more can be judged.
    if (b.like.is_some() && !copied) || b.units.len() < b.wrote_units {
        return None;
    }

    // Put it together: a copy changed, or new.
    let (mut def, style0, materials0) = base.unwrap_or((
        BuildingDef {
            id: "",
            name: "",
            width_mm: 0,
            depth_mm: 0,
            units: vec![],
            accesses: vec![],
            jobs: vec![],
            opening_stock: 0,
            from_year: 0,
            era_note: "",
        },
        "a building from a content pack",
        "as built",
    ));
    def.id = intern(&b.id);
    if let Some(v) = name {
        def.name = v;
    }
    if let Some(v) = width {
        def.width_mm = v;
    }
    if let Some(v) = depth {
        def.depth_mm = v;
    }
    if let Some(v) = from {
        def.from_year = v;
    }
    if let Some(v) = era {
        def.era_note = v;
    } else if !copied {
        def.era_note = "from a content pack";
    }
    if let Some(v) = stock {
        def.opening_stock = v;
    }
    let laid_out = !b.units.is_empty() || !b.doors.is_empty() || !b.jobs.is_empty();
    // Lines the layout came from (copied layouts point at `like`).
    let like_line = b.like.as_ref().map(|(n, _)| *n).unwrap_or(b.line);
    let (unit_lines, door_lines, job_lines): (Vec<usize>, Vec<usize>, Vec<usize>);
    if laid_out {
        def.units = b.units.iter().map(|(_, u)| u.clone()).collect();
        unit_lines = b.units.iter().map(|(n, _)| *n).collect();
        let mut accesses = vec![];
        let mut dl = vec![];
        for (n, unit, a) in &b.doors {
            if *unit < 1 || *unit as usize > def.units.len() {
                r.bad(
                    *n,
                    rec,
                    "door unit",
                    format!(
                        "missing reference: unit {unit}, but the building has {} unit(s), numbered from 1",
                        def.units.len()
                    ),
                );
                continue;
            }
            let mut a = a.clone();
            a.unit = *unit as usize - 1;
            accesses.push(a);
            dl.push(*n);
        }
        def.accesses = accesses;
        door_lines = dl;
        let mut jobs = vec![];
        let mut jl = vec![];
        for (n, unit, j) in &b.jobs {
            if *unit < 1 || *unit as usize > def.units.len() {
                r.bad(
                    *n,
                    rec,
                    "job unit",
                    format!(
                        "missing reference: unit {unit}, but the building has {} unit(s), numbered from 1",
                        def.units.len()
                    ),
                );
                continue;
            }
            let mut j = j.clone();
            j.unit = *unit as usize - 1;
            jobs.push(j);
            jl.push(*n);
        }
        def.jobs = jobs;
        job_lines = jl;
    } else {
        unit_lines = vec![like_line; def.units.len()];
        door_lines = vec![like_line; def.accesses.len()];
        job_lines = vec![like_line; def.jobs.len()];
    }
    layout(
        r,
        rec,
        &def,
        &unit_lines,
        &door_lines,
        &job_lines,
        like_line,
    );
    if r.diags.len() > n0 {
        return None;
    }
    Some(PackDef {
        def,
        style: style.unwrap_or(style0),
        materials: materials.unwrap_or(materials0),
        like: b.like.as_ref().map(|(_, l)| l.clone()),
    })
}

fn fmt_m(mm: i64) -> String {
    if mm % 1000 == 0 {
        format!("{}", mm / 1000)
    } else {
        format!("{:.3}", mm as f64 / 1000.0)
            .trim_end_matches('0')
            .to_string()
    }
}

/// Check the units, doors and jobs fit together and fit the building.
fn layout(
    r: &mut Reader,
    rec: &str,
    def: &BuildingDef,
    unit_lines: &[usize],
    door_lines: &[usize],
    job_lines: &[usize],
    like_line: usize,
) {
    let half = def.width_mm / 2;
    // Where doors are can only be judged on a building of known size.
    let sized = def.width_mm > 0 && def.depth_mm > 0;
    for (i, u) in def.units.iter().enumerate() {
        let n = unit_lines[i];
        if !matches!(
            u.place,
            PlaceKind::Home | PlaceKind::Shop | PlaceKind::Workshop | PlaceKind::Pub
        ) {
            r.bad(
                like_line,
                rec,
                "like",
                format!(
                    "unit {} is a {:?}, which packs cannot define yet: only homes, shops, workshops and pubs",
                    i + 1,
                    u.place
                ),
            );
        }
        let own = |svc: bool| {
            def.accesses
                .iter()
                .any(|a| a.unit == i && (a.kind == AccessKind::Service) == svc)
        };
        if !own(false) {
            r.bad(
                n,
                rec,
                "unit",
                format!("unit {} has no door: give it one", i + 1),
            );
        }
        if u.usage == UnitUse::Retail && !own(true) {
            r.bad(
                n,
                rec,
                "unit",
                format!(
                    "unit {} is a shop: it needs a service door for its deliveries",
                    i + 1
                ),
            );
        }
        if u.usage != UnitUse::Dwelling && !def.jobs.iter().any(|j| j.unit == i) {
            r.bad(
                n,
                rec,
                "unit",
                format!(
                    "nobody works in unit {}: give it a job (the first is the proprietor's)",
                    i + 1
                ),
            );
        }
    }
    if def.opening_stock > 0 && !def.units.iter().any(|u| u.usage == UnitUse::Retail) {
        r.bad(like_line, rec, "stock", "only shops hold stock");
    }
    for (k, a) in def.accesses.iter().enumerate() {
        let n = door_lines[k];
        let u = &def.units[a.unit];
        if !sized {
            // Where it is cannot be judged on a building of unknown size.
        } else if a.x.abs() > half || a.y < 0 || a.y > def.depth_mm {
            r.bad(
                n,
                rec,
                "door x/y",
                format!(
                    "({} m, {} m) is off the building: x runs -{} m to {} m along the front, y 0 m (front) to {} m (back)",
                    fmt_m(a.x),
                    fmt_m(a.y),
                    fmt_m(half),
                    fmt_m(half),
                    fmt_m(def.depth_mm)
                ),
            );
        } else if !(a.y == 0 || a.y == def.depth_mm || a.x.abs() == half) {
            r.bad(
                n,
                rec,
                "door x/y",
                "is inside the building: doors are on its walls (y 0 front, y = depth back, x = half the width at the sides)",
            );
        }
        if a.floor != u.floor && a.floor != 0 {
            r.bad(
                n,
                rec,
                "door floor",
                format!(
                    "the door is on floor {} but unit {} is on floor {}: a door is on the ground (its street door) or on its unit's floor",
                    a.floor,
                    a.unit + 1,
                    u.floor
                ),
            );
        }
        match (u.usage, a.kind) {
            (UnitUse::Dwelling, AccessKind::Residential) => {}
            (UnitUse::Dwelling, _) => r.bad(n, rec, "door", "a home's door is residential"),
            (_, AccessKind::Residential) => r.bad(
                n,
                rec,
                "door",
                "only homes have residential doors: use public (or service for deliveries)",
            ),
            _ => {}
        }
        if a.floor == 0 && a.kind != AccessKind::Service && a.y != 0 {
            r.bad(
                n,
                rec,
                "door y",
                "a ground-floor door people use must be on the front (y 0): back and side doors are for deliveries",
            );
        }
        if a.floor > 0
            && !def.accesses[..k]
                .iter()
                .any(|b| b.floor == 0 && b.x == a.x && b.y == a.y)
        {
            r.bad(
                n,
                rec,
                "door floor",
                "missing reference: an upper door needs a ground-floor door at the same x and y, listed before it, for its stair",
            );
        }
    }
    for (k, j) in def.jobs.iter().enumerate() {
        if def.units[j.unit].usage == UnitUse::Dwelling {
            r.bad(
                job_lines[k],
                rec,
                "job unit",
                format!("unit {} is a home: homes have no jobs", j.unit + 1),
            );
        }
    }
}

// ---------------------------------------------------------------- persistence

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.u64(w.packs.list.len() as u64);
    e.nl();
    for p in &w.packs.list {
        e.str(&p.id);
        e.u32(p.version);
        e.str(&p.text);
        e.nl();
    }
    e.finish()
}

/// Read the packs a save carries, each against those before it. A pack
/// this build cannot read refuses the load.
pub(crate) fn load_chunk(s: &str) -> Result<Packs, DecodeError> {
    let mut d = Dec::new(s);
    let n = d.u64()? as usize;
    let mut list: Vec<Pack> = vec![];
    for _ in 0..n {
        let id = d.str()?;
        let version = d.u32()?;
        let text = d.str()?;
        let p = check(&text, &list).map_err(|diags| {
            DecodeError(format!(
                "this save uses content pack {id} version {version}, which this build cannot read: {}",
                summary(&diags)
            ))
        })?;
        if p.id != id || p.version != version {
            return Err(DecodeError(format!(
                "content pack {id} version {version} in this save does not match its text ({} version {})",
                p.id, p.version
            )));
        }
        list.push(p);
    }
    Ok(Packs { list })
}

pub(crate) fn wanted(w: &World) -> bool {
    !w.packs.list.is_empty()
}

/// The first few problems, for a refusal.
pub fn summary(diags: &[Diagnostic]) -> String {
    let mut s = diags
        .iter()
        .take(3)
        .map(|d| d.to_string())
        .collect::<Vec<_>>()
        .join("; ");
    if diags.len() > 3 {
        s.push_str(&format!("; and {} more", diags.len() - 3));
    }
    s
}

impl World {
    /// Building definition `id`: the game's own, or from a pack in use.
    pub fn def_ref(&self, id: &str) -> Option<&BuildingDef> {
        content::find_ref(id).or_else(|| self.packs.def(id).map(|d| &d.def))
    }

    /// A copy of building definition `id`.
    pub fn find_def(&self, id: &str) -> Option<BuildingDef> {
        // A definition built mirrored (Section 74): `id` with `~mirrored`.
        if let Some(base) = id.strip_suffix(crate::looks::MIRRORED) {
            return crate::looks::mirrored(self.def_ref(base)?).ok();
        }
        self.def_ref(id).cloned()
    }

    /// A copy of building definition `id`, or why there is none (a
    /// mirrored id whose definition is the same both ways round says so).
    pub fn def_or_reason(&self, id: &str) -> Result<BuildingDef, String> {
        if let Some(base) = id.strip_suffix(crate::looks::MIRRORED) {
            let d = self
                .def_ref(base)
                .ok_or_else(|| format!("unknown building `{base}`"))?;
            return crate::looks::mirrored(d);
        }
        self.def_ref(id)
            .cloned()
            .ok_or_else(|| format!("unknown building `{id}`"))
    }

    /// Every building that can be built: the catalogue, then each pack's.
    pub fn all_defs(&self) -> Vec<BuildingDef> {
        let mut v = content::catalogue();
        v.extend(
            self.packs
                .list
                .iter()
                .flat_map(|p| p.defs.iter().map(|d| d.def.clone())),
        );
        v
    }

    /// Style and materials of a definition, from the catalogue or a pack.
    pub fn style_of_def(&self, id: &str) -> (&'static str, &'static str) {
        match self.packs.def(id) {
            Some(d) => (d.style, d.materials),
            None => crate::condition::style_of(id),
        }
    }

    /// How many standing buildings were built from each definition.
    fn buildings_from(&self) -> BTreeMap<&str, usize> {
        let mut m = BTreeMap::new();
        for d in &self.building_defs {
            *m.entry(d.as_str()).or_insert(0) += 1;
        }
        m
    }

    /// `UsePack`: add a content pack, or a newer version of one in use.
    pub(crate) fn cmd_use_pack(&mut self, text: &str) -> Result<String, String> {
        let at = declared_id(text).and_then(|id| self.packs.list.iter().position(|p| p.id == id));
        let before = &self.packs.list[..at.unwrap_or(self.packs.list.len())];
        let pack = check(text, before).map_err(|d| {
            format!(
                "the pack was not used ({} problem{}): {}",
                d.len(),
                if d.len() == 1 { "" } else { "s" },
                summary(&d)
            )
        })?;
        let Some(i) = at else {
            if self.packs.list.len() >= MAX_PACKS {
                return Err(format!(
                    "this world uses {MAX_PACKS} packs, the most it can: drop one first"
                ));
            }
            let msg = format!(
                "using {} version {} ({}): {} building{}",
                pack.id,
                pack.version,
                pack.title,
                pack.defs.len(),
                if pack.defs.len() == 1 { "" } else { "s" }
            );
            self.packs.list.push(pack);
            return Ok(msg);
        };
        let old = &self.packs.list[i];
        if pack.version <= old.version {
            return Err(format!(
                "{} version {} is in use: only a newer version can replace it (this is version {})",
                old.id, old.version, pack.version
            ));
        }
        // Every pack used after it must still read.
        let mut list = self.packs.list.clone();
        list[i] = pack;
        for j in i + 1..list.len() {
            let again = check(&list[j].text, &list[..j]).map_err(|d| {
                format!(
                    "{} needs it, and would no longer read: {}",
                    list[j].id,
                    summary(&d)
                )
            })?;
            list[j] = again;
        }
        // Standing buildings keep the definitions they were built from.
        let new = Packs { list };
        for (id, n) in self.buildings_from() {
            let Some(was) = self.packs.def(id) else {
                continue;
            };
            match new.def(id) {
                None => {
                    return Err(format!(
                        "{n} building{} stand{} from {id}, which the new version no longer defines: keep it in the pack",
                        if n == 1 { "" } else { "s" },
                        if n == 1 { "s" } else { "" }
                    ))
                }
                Some(now)
                    if (&now.def, now.style, now.materials) != (&was.def, was.style, was.materials) =>
                {
                    return Err(format!(
                        "{n} building{} stand{} from {id}, which the new version changes: give the changed building a new id and keep the old one",
                        if n == 1 { "" } else { "s" },
                        if n == 1 { "s" } else { "" }
                    ))
                }
                Some(_) => {}
            }
        }
        let (id, from, to) = (
            new.list[i].id.clone(),
            self.packs.list[i].version,
            new.list[i].version,
        );
        let count = new.list[i].defs.len();
        self.packs = new;
        Ok(format!(
            "now using {id} version {to} (was {from}): {count} building{}",
            if count == 1 { "" } else { "s" }
        ))
    }

    /// `DropPack`: stop using a pack nothing stands from or needs.
    pub(crate) fn cmd_drop_pack(&mut self, id: &str) -> Result<String, String> {
        let Some(i) = self.packs.list.iter().position(|p| p.id == id) else {
            return Err(format!("this world does not use {id}"));
        };
        let standing = self
            .building_defs
            .iter()
            .filter(|d| {
                self.packs.list[i]
                    .defs
                    .iter()
                    .any(|p| p.def.id == d.as_str())
            })
            .count();
        if standing > 0 {
            return Err(format!(
                "{standing} building{} stand{} from {id}: it stays while they do",
                if standing == 1 { "" } else { "s" },
                if standing == 1 { "s" } else { "" }
            ));
        }
        if let Some(p) = self
            .packs
            .list
            .iter()
            .find(|p| p.requires.iter().any(|(r, _)| r == id))
        {
            return Err(format!("{} needs {id}: drop it first", p.id));
        }
        let p = self.packs.list.remove(i);
        Ok(format!("stopped using {} version {}", p.id, p.version))
    }

    /// Every building's definition must be one the game or a pack in this
    /// save defines.
    pub(crate) fn check_definitions(&self) -> Result<(), DecodeError> {
        for (i, d) in self.building_defs.iter().enumerate() {
            if PLACEHOLDER_DEFS.contains(&d.as_str()) || self.def_ref(d).is_some() {
                continue;
            }
            let name = self
                .buildings
                .get(i)
                .map(|b| b.name.as_str())
                .unwrap_or("?");
            return Err(DecodeError(format!(
                "building {i} ({name}) was built from `{d}`, which neither the game nor this save's content packs define"
            )));
        }
        Ok(())
    }

    /// Village panel lines: the packs in use.
    pub fn pack_lines(&self) -> Vec<String> {
        if self.packs.list.is_empty() {
            return vec![];
        }
        let from = self.buildings_from();
        let mut v = vec!["Content packs:".to_string()];
        for p in &self.packs.list {
            let standing: usize = p
                .defs
                .iter()
                .map(|d| from.get(d.def.id).copied().unwrap_or(0))
                .sum();
            v.push(format!(
                "  {} v{} ({}): {} building type{}, {standing} standing",
                p.id,
                p.version,
                p.title,
                p.defs.len(),
                if p.defs.len() == 1 { "" } else { "s" }
            ));
        }
        v
    }
}
