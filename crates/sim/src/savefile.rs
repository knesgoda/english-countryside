//! Section 55: save files on disk, damaged saves recovered, older saves
//! migrated (T-14 G3, SYS-22).
//!
//! A game save on disk is a short envelope, then the world exactly as
//! `World::save_string` writes it:
//!
//! ```text
//! ECFILE 1
//! build ec_game 0.1.0 (linux x86_64)
//! created 1765623456
//! save 2
//! seed 0xec540001
//! when Autumn day 3, 2026, 17:00
//! villages Market Street
//! people 23
//! packs none
//! parts 18
//! bytes 62369
//! state a190152dca82a349
//! end
//! ECSAVE 2 18
//! ...
//! ```
//!
//! The envelope says what a save is without loading it, and is no part of
//! the world: not its hash, not its replay. `state` is the world's hash,
//! which is also the checksum of the text after `end`; `bytes` is its
//! length. Files without an envelope (every save before this section, and
//! the headless reports' saves) still load.
//!
//! Writing: to a temporary file, read back and loaded, and only a copy that
//! loads to the same world replaces anything; the save it replaces becomes
//! the `.bak` if it was sound (a damaged one is kept aside instead).
//! Autosaves rotate through three files. Opening: a save that will not
//! load is kept (a copy beside it, never deleted), then rebuilt from its
//! own journal if every part it recorded matches, else the newest backup
//! that loads is opened, saying how much game time that loses.

use crate::persist::KNOWN_CHUNKS;
use crate::world::{JournalEntry, World, SAVE_MAGIC, SAVE_VERSION};
use ec_sim_core::time::TICKS_PER_MINUTE;
use ec_sim_core::{Dec, StateHasher, Tick};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::Instant;

pub const FILE_MAGIC: &str = "ECFILE";
pub const FILE_VERSION: u32 = 1;
/// Autosaves kept, newest first.
pub const AUTOSAVES: usize = 3;

// ------------------------------------------------------------ envelope

/// What a save file says about itself, in order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Meta {
    pub fields: Vec<(String, String)>,
}

impl Meta {
    pub fn get(&self, k: &str) -> Option<&str> {
        self.fields
            .iter()
            .find(|(a, _)| a == k)
            .map(|(_, v)| v.as_str())
    }

    fn push(&mut self, k: &str, v: impl Into<String>) {
        // One line each: a value never holds a line break.
        let v: String = v.into().replace(['\n', '\r'], " ");
        self.fields.push((k.to_string(), v));
    }

    /// The envelope's text, `end` line included.
    pub fn text(&self) -> String {
        let mut s = format!("{FILE_MAGIC} {FILE_VERSION}\n");
        for (k, v) in &self.fields {
            s.push_str(&format!("{k} {v}\n"));
        }
        s.push_str("end\n");
        s
    }
}

/// When a save was written and which game it belongs to: kept in its
/// envelope, outside the world.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stamp {
    /// The wall clock in seconds (a counter in reports and tests).
    pub created: u64,
    /// The game the save belongs to: the game gives each new game an id and
    /// keeps it through its saves and autosaves. A backup is only opened in
    /// place of a damaged save when it is known to be the same game.
    pub game: Option<String>,
}

impl From<u64> for Stamp {
    fn from(created: u64) -> Self {
        Stamp {
            created,
            game: None,
        }
    }
}

/// The envelope for world `w`, whose save text is `save`. `build` names the
/// program.
pub fn meta_of(w: &World, build: &str, stamp: impl Into<Stamp>, save: &str) -> Meta {
    let stamp = stamp.into();
    let mut m = Meta::default();
    m.push("build", build);
    m.push("created", stamp.created.to_string());
    if let Some(g) = &stamp.game {
        m.push("game", g);
    }
    m.push("save", SAVE_VERSION.to_string());
    m.push("seed", format!("{:#x}", w.seed));
    m.push("tick", w.tick.to_string());
    m.push("when", w.when(w.tick));
    let names: Vec<String> = w.region.villages.iter().map(|v| v.name.clone()).collect();
    m.push(
        "villages",
        if names.is_empty() {
            "none".to_string()
        } else {
            names.join(", ")
        },
    );
    m.push("people", w.population().to_string());
    let packs: Vec<String> = w
        .packs
        .list
        .iter()
        .map(|p| format!("{} {}", p.id, p.version))
        .collect();
    m.push(
        "packs",
        if packs.is_empty() {
            "none (the save carries any it uses)".to_string()
        } else {
            format!("{} (carried in the save)", packs.join(", "))
        },
    );
    m.push(
        "parts",
        save.lines()
            .next()
            .and_then(|l| l.split_ascii_whitespace().nth(2))
            .unwrap_or("?"),
    );
    m.push("bytes", save.len().to_string());
    m.push(
        "state",
        format!("{:016x}", StateHasher::of(save.as_bytes())),
    );
    m
}

/// The whole file for world `w`.
pub fn file_text(w: &World, build: &str, stamp: impl Into<Stamp>) -> String {
    let save = w.save_string();
    let meta = meta_of(w, build, stamp, &save);
    meta.text() + &save
}

/// A file's envelope, if it has one, and the save text after it.
pub fn split(text: &str) -> Result<(Option<Meta>, &str), String> {
    let Some(rest) = text.strip_prefix(FILE_MAGIC) else {
        return Ok((None, text));
    };
    let mut lines = rest.split_inclusive('\n');
    let first = lines.next().unwrap_or("");
    let v: u32 = first
        .trim()
        .parse()
        .map_err(|_| "its envelope is damaged (no version)".to_string())?;
    if v > FILE_VERSION {
        return Err(format!(
            "it was written by a newer build (file version {v}; this build reads up to {FILE_VERSION}): it was not opened, so nothing in it is lost"
        ));
    }
    let mut used = FILE_MAGIC.len() + first.len();
    let mut meta = Meta::default();
    for line in lines {
        used += line.len();
        let l = line.trim_end_matches(['\n', '\r']);
        if l == "end" {
            return Ok((Some(meta), &text[used..]));
        }
        if !line.ends_with('\n') {
            break;
        }
        match l.split_once(' ') {
            Some((k, v)) if !k.is_empty() => meta.push(k, v),
            _ => return Err(format!("its envelope is damaged (`{l}`)")),
        }
    }
    Err("its envelope is damaged (it has no end)".into())
}

/// The save after an envelope agrees with what the envelope recorded.
fn check_envelope(m: &Meta, save: &str) -> Result<(), String> {
    if let Some(b) = m.get("bytes") {
        let want: usize = b
            .parse()
            .map_err(|_| "its envelope is damaged (bytes)".to_string())?;
        if save.len() != want {
            return Err(format!(
                "it is {} bytes where its envelope recorded {want}: it was cut short or added to",
                save.len()
            ));
        }
    }
    if let Some(h) = m.get("state") {
        let want = u64::from_str_radix(h, 16)
            .map_err(|_| "its envelope is damaged (state)".to_string())?;
        if StateHasher::of(save.as_bytes()) != want {
            return Err("it does not match the checksum its envelope recorded".into());
        }
    }
    Ok(())
}

// ------------------------------------------------------------ parts

/// How a recorded part of a save stands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Sound,
    Damaged,
    CutShort,
    /// A part this build does not know (from a newer build).
    Unknown,
}

impl Part {
    pub fn label(self) -> &'static str {
        match self {
            Part::Sound => "sound",
            Part::Damaged => "damaged",
            Part::CutShort => "cut short",
            Part::Unknown => "unknown to this build",
        }
    }
}

#[derive(Clone, Debug)]
pub struct PartLook {
    pub name: String,
    pub bytes: usize,
    pub hash: u64,
    pub state: Part,
}

/// A save text's header and parts, read without decoding anything.
struct Parsed<'a> {
    version: String,
    parts: Vec<PartLook>,
    bodies: Vec<Option<&'a str>>,
    extra: usize,
}

fn parse(save: &str) -> Result<Parsed<'_>, String> {
    let first = save.lines().next().unwrap_or("");
    let mut f = first.split_ascii_whitespace();
    if f.next() != Some(SAVE_MAGIC) {
        return Err("it is not an English Countryside save".into());
    }
    let version = f.next().unwrap_or("").to_string();
    if version == "1" {
        return Ok(Parsed {
            version,
            parts: vec![],
            bodies: vec![],
            extra: 0,
        });
    }
    if version != SAVE_VERSION.to_string() {
        return Err(if version.parse::<u32>().is_ok_and(|v| v > SAVE_VERSION) {
            format!(
                "save version {version} is newer than this build reads ({SAVE_VERSION}): it was not opened, so nothing in it is lost"
            )
        } else {
            format!("its header is damaged (`{first}`)")
        });
    }
    let n: usize = f
        .next()
        .and_then(|x| x.parse().ok())
        .ok_or_else(|| format!("its header is damaged (`{first}`)"))?;
    let mut offset = first.len() + 1;
    let mut parts = Vec::new();
    for _ in 0..n {
        let line = save
            .get(offset..)
            .and_then(|r| r.lines().next())
            .ok_or("its list of parts is cut short")?;
        offset += line.len() + 1;
        let p: Vec<&str> = line.split_ascii_whitespace().collect();
        let (Some(name), Some(len), Some(hash), 3) = (
            p.first(),
            p.get(1).and_then(|x| x.parse::<usize>().ok()),
            p.get(2).and_then(|x| u64::from_str_radix(x, 16).ok()),
            p.len(),
        ) else {
            return Err(format!("its list of parts is damaged (`{line}`)"));
        };
        parts.push(PartLook {
            name: name.to_string(),
            bytes: len,
            hash,
            state: Part::Sound,
        });
    }
    let mut bodies = Vec::new();
    for p in &mut parts {
        let body = save.get(offset..offset + p.bytes);
        p.state = match body {
            None => Part::CutShort,
            Some(b) if StateHasher::of(b.as_bytes()) != p.hash => Part::Damaged,
            Some(_) if !KNOWN_CHUNKS.contains(&p.name.as_str()) => Part::Unknown,
            Some(_) => Part::Sound,
        };
        bodies.push(if p.state == Part::Sound { body } else { None });
        offset = (offset + p.bytes).min(save.len());
    }
    Ok(Parsed {
        version,
        parts,
        bodies,
        extra: save.len().saturating_sub(offset),
    })
}

/// A part whose name this build does not know came from a newer build only
/// when nothing says the save is damaged. A sound envelope vouches for its
/// names (its checksum covers them); a damaged one does not. With no
/// envelope, a name one or two letters away from a part the save lacks is
/// that part's name, damaged. `envelope`: None when the file has none.
fn settle_unknown(parts: &mut [PartLook], envelope: Option<bool>) {
    let names: Vec<String> = parts.iter().map(|p| p.name.clone()).collect();
    let near = |a: &str, b: &str| {
        a.len() == b.len() && a.bytes().zip(b.bytes()).filter(|(x, y)| x != y).count() <= 2
    };
    for p in parts.iter_mut().filter(|p| p.state == Part::Unknown) {
        let damaged = match envelope {
            Some(sound) => !sound,
            None => KNOWN_CHUNKS
                .iter()
                .any(|k| !names.iter().any(|n| n == k) && near(k, &p.name)),
        };
        if damaged {
            p.state = Part::Damaged;
        }
    }
}

/// The save after a file's envelope, and how the envelope stands: None
/// when there is none, Some(false) when it is damaged or does not match.
fn envelope_and_save(text: &str) -> (Option<Meta>, Option<bool>, Option<&str>) {
    match split(text) {
        Ok((Some(m), s)) => {
            let sound = check_envelope(&m, s).is_ok();
            (Some(m), Some(sound), Some(s))
        }
        Ok((None, s)) => (None, None, Some(s)),
        Err(_) => (
            None,
            Some(false),
            text.find(&format!("\n{SAVE_MAGIC} "))
                .map(|i| &text[i + 1..]),
        ),
    }
}

/// Why a save cannot be opened by this build because a newer one wrote
/// it, if so. Such a save is refused as it is: never recovered, never
/// swapped for a backup.
pub fn from_newer_build(text: &str) -> Option<String> {
    if let Err(e) = split(text) {
        return e.contains("newer build").then_some(e);
    }
    let (_, envelope, save) = envelope_and_save(text);
    match parse(save?) {
        Err(e) => e.contains("newer than this build").then_some(e),
        Ok(mut p) => {
            settle_unknown(&mut p.parts, envelope);
            p.parts.iter().find(|x| x.state == Part::Unknown).map(|x| {
                format!(
                    "it has a part called `{}`, which this build does not know: it was made by a newer build. It was not opened, so nothing in it is lost",
                    x.name
                )
            })
        }
    }
}

/// A read-only look at a save file: it never loads the world or changes
/// the file.
#[derive(Clone, Debug, Default)]
pub struct Look {
    pub meta: Option<Meta>,
    pub version: String,
    pub parts: Vec<PartLook>,
    pub problems: Vec<String>,
}

impl Look {
    /// Every recorded part is there and matches its checksum.
    pub fn sound(&self) -> bool {
        self.problems.is_empty()
    }

    /// The look in lines, naming only the file (never its folders).
    pub fn lines(&self, file: &str) -> Vec<String> {
        let mut v = vec![format!("{file}: save version {}", self.version)];
        if let Some(m) = &self.meta {
            for (k, val) in &m.fields {
                v.push(format!("  {k}: {val}"));
            }
        } else {
            v.push("  (no envelope: written before Section 55 or by a report)".into());
        }
        for p in &self.parts {
            v.push(format!(
                "  part {} ({} bytes): {}",
                p.name,
                p.bytes,
                p.state.label()
            ));
        }
        if self.version == "1" {
            v.push("  version 1 (one stream): no parts to check one by one".into());
        }
        if self.problems.is_empty() {
            v.push("  sound".into());
        }
        for p in &self.problems {
            v.push(format!("  problem: {p}"));
        }
        v
    }
}

pub fn look(text: &str) -> Look {
    let mut l = Look::default();
    let (_, envelope, _) = envelope_and_save(text);
    let save = match split(text) {
        Ok((m, s)) => {
            if let Some(m) = &m {
                if let Err(e) = check_envelope(m, s) {
                    l.problems.push(e);
                }
            }
            l.meta = m;
            s
        }
        Err(e) => {
            l.problems.push(e);
            // What follows a damaged envelope may still be a save.
            match text.find(&format!("\n{SAVE_MAGIC} ")) {
                Some(i) => &text[i + 1..],
                None => return l,
            }
        }
    };
    match parse(save) {
        Ok(mut p) => {
            settle_unknown(&mut p.parts, envelope);
            l.version = p.version;
            for part in &p.parts {
                match part.state {
                    Part::Sound => {}
                    Part::Unknown => l.problems.push(format!(
                        "part `{}` is unknown to this build: the save came from a newer build",
                        part.name
                    )),
                    s => l
                        .problems
                        .push(format!("part `{}` is {}", part.name, s.label())),
                }
            }
            if p.extra > 0 {
                l.problems
                    .push(format!("{} bytes follow its last part", p.extra));
            }
            l.parts = p.parts;
        }
        Err(e) => l.problems.push(e),
    }
    l
}

// ------------------------------------------------------------ loading

/// Load a whole file's text: its envelope checked, then the world. A
/// malformed save is refused, never a crash. With the load, notes on what
/// was converted from an older save.
pub fn load_text(text: &str) -> Result<(World, Vec<String>), String> {
    let (meta, save) = split(text)?;
    if let Some(m) = &meta {
        check_envelope(m, save)?;
    }
    let w = load_guarded(save)?;
    let notes = notes(save, &w);
    Ok((w, notes))
}

/// `World::load_string`, with a malformed save that makes it fail in an
/// unexpected way refused instead of crashing the game.
fn load_guarded(save: &str) -> Result<World, String> {
    match std::panic::catch_unwind(|| World::load_string(save)) {
        Ok(Ok(w)) => Ok(w),
        Ok(Err(e)) => Err(e.to_string()),
        Err(_) => Err("it is malformed: reading it failed part way".into()),
    }
}

/// What loading `save` converted, part by part, to give `w`.
pub fn notes(save: &str, w: &World) -> Vec<String> {
    let mut v = Vec::new();
    let Ok(p) = parse(save) else {
        return v;
    };
    if p.version == "1" {
        v.push("version 1 save (one stream): read and converted to version 2 parts".into());
    }
    let now = crate::persist::chunks(w);
    for (name, body) in &now {
        match p.parts.iter().position(|x| x.name == *name) {
            None if p.version != "1" => v.push(format!(
                "`{name}` added: the save predates it, so it starts from what the save holds"
            )),
            Some(i) if p.parts[i].hash != StateHasher::of(body.as_bytes()) => {
                v.push(format!("`{name}` converted to this build's layout"))
            }
            _ => {}
        }
    }
    for x in &p.parts {
        if !now.iter().any(|(n, _)| *n == x.name) {
            v.push(format!("`{}` no longer kept", x.name));
        }
    }
    v
}

// ------------------------------------------------------------ writing

/// Test hooks: the disk mangles what was written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    None,
    /// Only the first n bytes reach the disk.
    CutAt(usize),
    /// One byte arrives changed.
    FlipAt(usize),
}

pub fn file_name(p: &Path) -> String {
    p.file_name()
        .map(|x| x.to_string_lossy().into_owned())
        .unwrap_or_else(|| "the save".into())
}

fn with_suffix(p: &Path, suffix: &str) -> PathBuf {
    let mut s = p.as_os_str().to_owned();
    s.push(suffix);
    PathBuf::from(s)
}

/// Where a save is written first.
pub fn temp_path(p: &Path) -> PathBuf {
    with_suffix(p, ".tmp")
}

/// The save it replaced, kept.
pub fn bak_path(p: &Path) -> PathBuf {
    with_suffix(p, ".bak")
}

/// The save as it was before a migration.
pub fn pre_migration_path(p: &Path) -> PathBuf {
    with_suffix(p, ".pre-migration")
}

fn write_synced(p: &Path, bytes: &[u8]) -> Result<(), String> {
    let mut f = std::fs::File::create(p).map_err(|e| format!("cannot write: {e}"))?;
    f.write_all(bytes)
        .and_then(|_| f.sync_all())
        .map_err(|e| format!("cannot write: {e}"))
}

/// Writes world `w` to `tmp`, reads it back and loads it: Ok only if the
/// copy on disk loads to the same world.
fn write_checked(
    w: &World,
    tmp: &Path,
    build: &str,
    stamp: Stamp,
    fault: Fault,
) -> Result<u64, String> {
    let save = w.save_string();
    let hash = StateHasher::of(save.as_bytes());
    let meant = (meta_of(w, build, stamp, &save).text() + &save).into_bytes();
    let mut bytes = meant.clone();
    match fault {
        Fault::None => {}
        Fault::CutAt(n) => bytes.truncate(n),
        Fault::FlipAt(i) => {
            if let Some(b) = bytes.get_mut(i) {
                *b ^= 0x20;
            }
        }
    }
    write_synced(tmp, &bytes)?;
    let back = std::fs::read(tmp).map_err(|e| format!("cannot read it back: {e}"))?;
    let checked = (if back == meant {
        Ok(back)
    } else {
        Err("the copy on disk is not what was written".to_string())
    })
    .and_then(|b| String::from_utf8(b).map_err(|_| "the copy on disk is not text".to_string()))
    .and_then(|t| load_text(&t))
    .and_then(|(x, _)| {
        if x.state_hash() == hash {
            Ok(hash)
        } else {
            Err("the copy on disk loads as a different world".into())
        }
    });
    if checked.is_err() {
        // Our own temporary file: it is not a save.
        let _ = std::fs::remove_file(tmp);
    }
    checked
}

/// A copy of `p` kept aside as `<name>.damaged-<n>`, unless one with the
/// same bytes is already kept. Never deletes anything.
pub fn keep_aside(p: &Path) -> Result<PathBuf, String> {
    let bytes = std::fs::read(p).map_err(|e| format!("cannot read it: {e}"))?;
    for n in 1..1000 {
        let k = with_suffix(p, &format!(".damaged-{n}"));
        match std::fs::read(&k) {
            Ok(b) if b == bytes => return Ok(k),
            Ok(_) => continue,
            Err(_) => {
                write_synced(&k, &bytes)?;
                return Ok(k);
            }
        }
    }
    Err("too many damaged copies already kept".into())
}

/// Save world `w` at `path`, checked before it replaces anything.
pub fn write_save(
    w: &World,
    path: &Path,
    build: &str,
    stamp: impl Into<Stamp>,
) -> Result<String, String> {
    write_save_with(w, path, build, stamp, Fault::None)
}

pub fn write_save_with(
    w: &World,
    path: &Path,
    build: &str,
    stamp: impl Into<Stamp>,
    fault: Fault,
) -> Result<String, String> {
    let name = file_name(path);
    let tmp = temp_path(path);
    let hash = write_checked(w, &tmp, build, stamp.into(), fault)
        .map_err(|e| format!("Not saved: {e}. The last save, {name}, is as it was"))?;
    if path.exists() {
        let old = std::fs::read_to_string(path).unwrap_or_default();
        if look(&old).sound() {
            // The save it replaces becomes the backup, by a rename so the
            // old backup is only replaced by a whole one.
            let bak = bak_path(path);
            let bt = temp_path(&bak);
            std::fs::copy(path, &bt)
                .and_then(|_| std::fs::rename(&bt, &bak))
                .map_err(|e| format!("Not saved: cannot keep the backup: {e}"))?;
        } else {
            // A damaged save is not made the backup (that would push out a
            // good one): it is kept aside.
            keep_aside(path)?;
        }
    }
    std::fs::rename(&tmp, path).map_err(|e| format!("Not saved: {e}"))?;
    Ok(format!(
        "Saved {name} ({}, hash {hash:016x})",
        w.when(w.tick)
    ))
}

pub fn autosave_path(dir: &Path, n: usize) -> PathBuf {
    dir.join(format!("autosave-{n}.ecsave"))
}

/// An autosave in `dir`: checked, then the autosaves move down one and the
/// oldest goes.
pub fn autosave(
    w: &World,
    dir: &Path,
    build: &str,
    stamp: impl Into<Stamp>,
) -> Result<String, String> {
    autosave_with(w, dir, build, stamp, Fault::None)
}

pub fn autosave_with(
    w: &World,
    dir: &Path,
    build: &str,
    stamp: impl Into<Stamp>,
    fault: Fault,
) -> Result<String, String> {
    let tmp = dir.join("autosave.ecsave.tmp");
    write_checked(w, &tmp, build, stamp.into(), fault)
        .map_err(|e| format!("Not autosaved: {e}. The autosaves are as they were"))?;
    let oldest = autosave_path(dir, AUTOSAVES);
    if oldest.exists() {
        std::fs::remove_file(&oldest).map_err(|e| format!("Not autosaved: {e}"))?;
    }
    for n in (1..AUTOSAVES).rev() {
        let a = autosave_path(dir, n);
        if a.exists() {
            std::fs::rename(&a, autosave_path(dir, n + 1))
                .map_err(|e| format!("Not autosaved: {e}"))?;
        }
    }
    let first = autosave_path(dir, 1);
    std::fs::rename(&tmp, &first).map_err(|e| format!("Not autosaved: {e}"))?;
    Ok(format!(
        "Autosaved {} ({})",
        file_name(&first),
        w.when(w.tick)
    ))
}

// ------------------------------------------------------------ recovery

/// Replays a journal from how the world began to tick `end`, or None once
/// `deadline` has passed (checked every game hour).
fn replay(
    origin: &str,
    seed: u64,
    journal: &[JournalEntry],
    end: Tick,
    deadline: Option<Instant>,
) -> Option<World> {
    let late = || deadline.is_some_and(|d| Instant::now() >= d);
    let run = |w: &mut World, to: Tick| -> Option<()> {
        while w.tick < to {
            let next = (w.tick + 60 * TICKS_PER_MINUTE).min(to);
            w.run_until(next);
            if late() {
                return None;
            }
        }
        Some(())
    };
    if late() {
        return None;
    }
    let mut w = match origin {
        "fixture" => crate::fixture::build(seed).0,
        _ => World::blank(seed),
    };
    for j in journal {
        run(&mut w, j.tick)?;
        let _ = w.submit(j.command.clone());
    }
    run(&mut w, end)?;
    Some(w)
}

/// What a rebuild that ran out of time says.
fn stopped(limit: std::time::Duration) -> String {
    format!(
        "rebuilding it from its own journal was stopped after {} seconds (`ec_headless recover` takes as long as it needs)",
        limit.as_secs()
    )
}

/// Rebuilds the world a damaged save recorded from its own journal: from
/// a blank map or the delivery fixture, the journal replayed to the save's
/// time. Only a world whose every part matches the checksum the save
/// recorded for it is accepted, so the rebuilt world is the saved one.
pub fn rebuild(text: &str) -> Result<World, String> {
    rebuild_within(text, None)
}

/// `rebuild`, given up (Err `stopped`) once `limit` has passed.
pub fn rebuild_within(text: &str, limit: Option<std::time::Duration>) -> Result<World, String> {
    let deadline = limit.map(|l| Instant::now() + l);
    let save = match split(text) {
        Ok((_, s)) => s,
        Err(_) => match text.find(&format!("\n{SAVE_MAGIC} ")) {
            Some(i) => &text[i + 1..],
            None => return Err("no save follows its envelope".into()),
        },
    };
    let p = parse(save)?;
    if p.version == "1" {
        return Err("a version 1 save has no parts to check a rebuild against".into());
    }
    let body = |name: &str| -> Result<&str, String> {
        let i = p
            .parts
            .iter()
            .position(|x| x.name == name)
            .ok_or(format!("it has no `{name}` part"))?;
        p.bodies[i].ok_or(format!(
            "its `{name}` part is {} too",
            p.parts[i].state.label()
        ))
    };
    let mut d = Dec::new(body("meta")?);
    let (seed, tick) = (
        d.u64().map_err(|e| e.to_string())?,
        d.u64().map_err(|e| e.to_string())?,
    );
    let journal: Vec<JournalEntry> = Dec::new(body("journal")?)
        .vec()
        .map_err(|e| e.to_string())?;
    for origin in ["blank", "fixture"] {
        let w = match std::panic::catch_unwind(|| replay(origin, seed, &journal, tick, deadline)) {
            Ok(Some(w)) => w,
            Ok(None) => return Err(stopped(limit.unwrap_or_default())),
            Err(_) => continue,
        };
        // Part by part, in order: the checksum the save recorded, under the
        // name it recorded (or a damaged name in its place).
        let mut now = crate::persist::chunks(&w);
        // A save from before Section 92 has no `unlocks` part: replaying
        // its journal may now note fictional choices it never recorded,
        // which are not a difference in the world it saved (review).
        if !p.parts.iter().any(|x| x.name == "unlocks") {
            now.retain(|(n, _)| *n != "unlocks");
        }
        let same = now.len() == p.parts.len()
            && now.iter().zip(&p.parts).all(|((n, b), x)| {
                (*n == x.name || !KNOWN_CHUNKS.contains(&x.name.as_str()))
                    && StateHasher::of(b.as_bytes()) == x.hash
            });
        if same {
            return Ok(w);
        }
    }
    Err("replaying its journal does not give the world it recorded".into())
}

/// What opening a save came to.
#[derive(Debug)]
pub struct Opened {
    pub world: World,
    /// "the file", "its own journal", or the backup's file name.
    pub from: String,
    /// What was wrong with the file, if anything.
    pub problem: Option<String>,
    /// Where a copy of the damaged file is kept.
    pub kept: Option<PathBuf>,
    /// Game time lost: from the backup's time to the damaged save's, if
    /// the damaged save's time could be read.
    pub lost: Option<Tick>,
    pub notes: Vec<String>,
    /// The game the opened world belongs to, as its envelope says.
    pub game: Option<String>,
}

impl Opened {
    /// What happened, in a line for the player.
    pub fn message(&self, file: &str) -> String {
        let when = self.world.when(self.world.tick);
        match &self.problem {
            None => format!("Loaded {file} ({when})"),
            Some(p) => {
                let kept = self
                    .kept
                    .as_ref()
                    .map(|k| format!("; a copy of it is kept as {}", file_name(k)))
                    .unwrap_or_default();
                let lost = match self.lost {
                    Some(0) | None => String::new(),
                    Some(t) => format!(", {} of game time earlier", span(t)),
                };
                let how = if self.from == JOURNAL {
                    "rebuilt it from its own journal, every part as the save recorded".to_string()
                } else {
                    format!("opened {} instead", self.from)
                };
                format!("{file} could not be opened ({p}): {how} ({when}{lost}){kept}")
            }
        }
    }
}

/// `Opened::from` for a save rebuilt from its own journal.
pub const JOURNAL: &str = "its own journal";

/// "2 hours 30 minutes"
pub fn span(t: Tick) -> String {
    let m = t / TICKS_PER_MINUTE;
    let (d, h, m) = (m / 1440, (m / 60) % 24, m % 60);
    let mut v = Vec::new();
    if d > 0 {
        v.push(format!("{d} day{}", if d == 1 { "" } else { "s" }));
    }
    if h > 0 {
        v.push(format!("{h} hour{}", if h == 1 { "" } else { "s" }));
    }
    if m > 0 || v.is_empty() {
        v.push(format!("{m} minute{}", if m == 1 { "" } else { "s" }));
    }
    v.join(" ")
}

/// The backups for the save at `path`: its `.bak`, a finished temporary
/// file left by a crash before it was renamed, and the autosaves beside it.
pub fn backups_for(path: &Path) -> Vec<PathBuf> {
    let dir = path.parent().unwrap_or(Path::new("."));
    let mut v = vec![bak_path(path), temp_path(path)];
    v.extend((1..=AUTOSAVES).map(|n| autosave_path(dir, n)));
    v
}

/// The seed and time a save recorded, if its `meta` part can be read.
fn seed_and_tick(text: &str) -> Option<(u64, Tick)> {
    if let Ok((Some(m), _)) = split(text) {
        let seed = m
            .get("seed")
            .and_then(|s| u64::from_str_radix(s.trim_start_matches("0x"), 16).ok());
        let tick = m.get("tick").and_then(|t| t.parse().ok());
        if let (Some(s), Some(t)) = (seed, tick) {
            return Some((s, t));
        }
    }
    let save = split(text).ok().map(|x| x.1).unwrap_or(text);
    let p = parse(save).ok()?;
    let i = p.parts.iter().position(|x| x.name == "meta")?;
    let mut d = Dec::new(p.bodies[i]?);
    Some((d.u64().ok()?, d.u64().ok()?))
}

/// Open the save at `path`, recovering if it will not load.
pub fn open(path: &Path) -> Result<Opened, String> {
    open_with(path, &backups_for(path))
}

pub fn open_with(path: &Path, backups: &[PathBuf]) -> Result<Opened, String> {
    open_within(path, backups, None)
}

/// `open_with`, with rebuilding from the journal stopped (and a backup
/// opened instead) once it has taken `limit`. The game sets a limit: the
/// rebuild re-simulates the save's whole history on its thread.
pub fn open_within(
    path: &Path,
    backups: &[PathBuf],
    limit: Option<std::time::Duration>,
) -> Result<Opened, String> {
    let name = file_name(path);
    let text = std::fs::read(path)
        .map_err(|_| "it is missing".to_string())
        .and_then(|b| String::from_utf8(b).map_err(|_| "it is not text".to_string()));
    let game_of = |t: &str| -> Option<String> {
        split(t)
            .ok()
            .and_then(|(m, _)| m)
            .and_then(|m| m.get("game").map(str::to_string))
    };
    let mut problem = match text.as_deref().map_err(|e| e.clone()).and_then(load_text) {
        Ok((world, notes)) => {
            return Ok(Opened {
                world,
                from: "the file".into(),
                problem: None,
                kept: None,
                lost: None,
                notes,
                game: text.as_deref().ok().and_then(game_of),
            })
        }
        Err(e) => e,
    };
    if let Ok(t) = &text {
        // A newer build's save is refused as it is: nothing in it is
        // damaged, and a backup would lose what the newer build added.
        if let Some(why) = from_newer_build(t) {
            return Err(format!("{name} could not be opened: {why}"));
        }
        if problem.contains("newer build") {
            // A damaged part name, not a newer build: say what is wrong.
            problem = look(t).problems.join("; ");
        }
    }
    // Never deleted: a copy of what would not load is kept beside it.
    let kept = if path.exists() {
        keep_aside(path).ok()
    } else {
        None
    };
    let recorded = text.as_deref().ok().and_then(seed_and_tick);
    let game = text.as_deref().ok().and_then(game_of);
    if let Ok(t) = &text {
        match rebuild_within(t, limit) {
            Ok(world) => {
                return Ok(Opened {
                    world,
                    from: JOURNAL.into(),
                    problem: Some(problem),
                    kept,
                    lost: Some(0),
                    notes: vec![],
                    game,
                })
            }
            Err(e) if limit.is_some_and(|l| e == stopped(l)) => {
                problem = format!("{problem}; {e}");
            }
            Err(_) => {}
        }
    }
    // The damaged save's own journal, if that part is sound: a backup must
    // be an earlier point of it.
    let journal: Option<Vec<JournalEntry>> = text.as_deref().ok().and_then(|t| {
        let (_, _, save) = envelope_and_save(t);
        let p = parse(save?).ok()?;
        let i = p.parts.iter().position(|x| x.name == "journal")?;
        Dec::new(p.bodies[i]?).vec().ok()
    });
    // The newest backup that loads and is known to be this game: the same
    // seed, no later, and an earlier point of its journal, or (with the
    // journal damaged) a backup its envelope says is the same game. The
    // save's own `.bak` and finished `.tmp` (the earlier states of this
    // file) need only the same seed; with nothing known, only they open.
    let own = [bak_path(path), temp_path(path)];
    let mut best: Option<(World, PathBuf, Vec<String>, Option<String>)> = None;
    for b in backups {
        let Ok(bt) = std::fs::read_to_string(b) else {
            continue;
        };
        let Ok((w, notes)) = load_text(&bt) else {
            continue;
        };
        let is_own = own.contains(b);
        let bgame = game_of(&bt);
        let timed = match recorded {
            Some((s, t)) => s == w.seed && w.tick <= t,
            None => is_own,
        };
        let same_game = match (&journal, &game) {
            (Some(j), _) => w.journal.len() <= j.len() && w.journal[..] == j[..w.journal.len()],
            (None, Some(g)) => bgame.as_ref() == Some(g),
            (None, None) => is_own,
        };
        if !(timed && same_game) {
            continue;
        }
        if best.as_ref().is_none_or(|(x, ..)| w.tick > x.tick) {
            best = Some((w, b.clone(), notes, bgame));
        }
    }
    match best {
        Some((world, b, notes, bgame)) => {
            let lost = recorded.map(|(_, t)| t.saturating_sub(world.tick));
            Ok(Opened {
                world,
                from: file_name(&b),
                problem: Some(problem),
                kept,
                lost,
                notes,
                game: bgame.or(game),
            })
        }
        None => Err(format!(
            "{name} could not be opened ({problem}), and no backup of it could be opened either{}",
            kept.map(|k| format!("; a copy of it is kept as {}", file_name(&k)))
                .unwrap_or_default()
        )),
    }
}

/// `ec_headless recover FILE`: open the save at `path`, recovering it if
/// need be; write the recovered world as `FILE.recovered` and, whenever the
/// file was not sound, `FILE.diagnostics.md` to share. The message, or why
/// nothing could be opened.
pub fn recover_file(path: &Path, build: &str, created: u64) -> Result<String, String> {
    let name = file_name(path);
    let text = std::fs::read(path)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default();
    let beside = |suffix: &str| {
        let mut p = path.as_os_str().to_owned();
        p.push(suffix);
        PathBuf::from(p)
    };
    let o = match open(path) {
        Ok(o) => o,
        Err(e) => {
            if path.exists() {
                write_synced(
                    &beside(".diagnostics.md"),
                    diagnostics(&name, &text, &e).as_bytes(),
                )?;
            }
            return Err(e);
        }
    };
    let msg = o.message(&name);
    if o.problem.is_none() {
        return Ok(msg);
    }
    let stamp = Stamp {
        created,
        game: o.game.clone(),
    };
    write_save(&o.world, &beside(".recovered"), build, stamp)?;
    write_synced(
        &beside(".diagnostics.md"),
        diagnostics(&name, &text, &msg).as_bytes(),
    )?;
    Ok(format!(
        "{msg}\nWrote {name}.recovered and {name}.diagnostics.md"
    ))
}

// ------------------------------------------------------------ migration

/// What migrating a save did or would do.
#[derive(Clone, Debug, Default)]
pub struct Migration {
    pub notes: Vec<String>,
    /// The world in this build's layout differs from the file's.
    pub converted: bool,
    /// Lines on what was written (nothing on a dry run or when current).
    pub wrote: Vec<String>,
}

/// Migrate the save at `path` to this build's layout. A dry run reads only.
/// The original is kept as `<name>.pre-migration` (the first one kept is
/// never replaced). A save already current is left as it is, so a second
/// migration changes nothing.
pub fn migrate(path: &Path, dry_run: bool, build: &str, created: u64) -> Result<Migration, String> {
    let name = file_name(path);
    let text = std::fs::read_to_string(path).map_err(|e| format!("{name}: {e}"))?;
    let (w, notes) = load_text(&text).map_err(|e| format!("{name} was not migrated: {e}"))?;
    let (meta, save) = split(&text)?;
    let mut notes = notes;
    if meta.is_none() {
        notes.push("an envelope added: what the save is, kept outside the world".into());
    }
    let converted = w.save_string() != save || meta.is_none();
    let stamp = Stamp {
        created,
        game: meta
            .as_ref()
            .and_then(|m| m.get("game").map(str::to_string)),
    };
    let mut m = Migration {
        notes,
        converted,
        wrote: vec![],
    };
    if dry_run || !converted {
        return Ok(m);
    }
    let pre = pre_migration_path(path);
    if !pre.exists() {
        write_synced(&pre, text.as_bytes())?;
        m.wrote
            .push(format!("the original kept as {}", file_name(&pre)));
    }
    m.wrote.push(write_save(&w, path, build, stamp)?);
    Ok(m)
}

// ------------------------------------------------------------ diagnostics

/// A diagnostics report on a save file to share: what it says about
/// itself, its parts, and what opening it came to. Only file names, never
/// the folders they are in.
pub fn diagnostics(file: &str, text: &str, outcome: &str) -> String {
    let mut s = format!("# Save diagnostics: {file}\n\n{outcome}\n\n```\n");
    for l in look(text).lines(file) {
        s.push_str(&l);
        s.push('\n');
    }
    s.push_str("```\n");
    s
}
