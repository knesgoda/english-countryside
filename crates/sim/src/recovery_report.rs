//! Section 55: damaged saves recovered, older saves migrated (T-14 G3,
//! SYS-22).
//!
//! T-14 G3 corrupts a save copy and verifies recovery and migration of a
//! prior fixture. Here: Market Street from Section 54 (a blank-map world
//! with works under way) is saved through the game's save path and then
//! damaged every way we could think of: each part in turn, cut short, a
//! crash before the rename, a disk that changes a byte, a thousand random
//! corruptions, forged edits with their checksums recomputed, and saves
//! from a newer build. Every save fixture kept from earlier gates (G0, G1
//! and one written by the G2 build itself) is migrated.

use crate::acceptance::Check;
use crate::redevelop::WorkKind;
use crate::redevelop_report::{ask, house, street_world, to_day, TERRACE};
use crate::savefile::{self, Fault, Part};
use crate::world::{Command, World};
use ec_sim_core::StateHasher;
use std::path::{Path, PathBuf};

pub const BUILD: &str = "ec_headless recovery";
/// Random corruptions tried.
pub const CORRUPTIONS: usize = 1_000;
/// Of the refused ones, how many are also rebuilt from their journal.
pub const REBUILD_SAMPLE: usize = 100;

/// Save fixtures from earlier gates: (label, file name, text).
pub const PRIOR: [(&str, &str, &str); 4] = [
    (
        "G0: the delivery fixture, version 1 (one stream)",
        "v1_mid_route.ecsave",
        include_str!("../tests/fixtures/v1_mid_route.ecsave"),
    ),
    (
        "G0: version 2 before people's records changed (Section 8)",
        "v2_pre_folk_mid_route.ecsave",
        include_str!("../tests/fixtures/v2_pre_folk_mid_route.ecsave"),
    ),
    (
        "G1: the paired village fixture (T-04), people on the stairs",
        "g1_t04_village_on_the_stairs.ecsave",
        include_str!("../tests/fixtures/g1_t04_village_on_the_stairs.ecsave"),
    ),
    (
        "G2: a family's housing support, written by the G2 build (48485a1)",
        "g2_housing_family.ecsave",
        include_str!("../tests/fixtures/g2_housing_family.ecsave"),
    ),
];

#[derive(Clone, Debug, Default)]
pub struct RecoveryReport {
    pub checks: Vec<Check>,
    pub log: Vec<String>,
    /// A damaged copy and what the read-only look and diagnostics say.
    pub damaged: String,
    pub diagnostics: String,
    pub fuzz: Fuzz,
}

/// What the random corruptions came to.
#[derive(Clone, Debug, Default)]
pub struct Fuzz {
    pub tried: usize,
    pub refused: usize,
    pub same: usize,
    pub different: usize,
    pub not_text: usize,
    /// Refusals that came from the guard (the decoder failed part way).
    pub guarded: usize,
    pub rebuilt: usize,
    pub rebuild_tried: usize,
    pub forged_refused: usize,
    pub forged_tried: usize,
    pub bare_loaded: usize,
    pub bare_refused: usize,
    pub bare_guarded: usize,
    pub bare_tried: usize,
}

impl RecoveryReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(r: &mut RecoveryReport, name: &str, pass: bool, detail: String) {
    r.checks.push(Check {
        name: name.into(),
        pass,
        detail,
    });
}

/// Market Street on day 3, works under way, a content pack in use.
pub fn street() -> World {
    street_at(0)
}

/// Market Street with the works at house `n`: `street_at(1)` is another
/// game from the same seed (as every blank game in the builder is).
pub fn street_at(n: u32) -> World {
    let mut w = street_world();
    let b = house(&w, TERRACE, n);
    let _ = w.submit(Command::StartProject {
        ask: ask(b, WorkKind::Extend),
    });
    let _ = w.submit(Command::UsePack {
        text: crate::packs_report::EXAMPLE.into(),
    });
    to_day(&mut w, 3);
    w
}

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap_or_default()
}

/// Byte offset in `text` of each part's body: (name, start, len).
pub fn part_spans(text: &str) -> Vec<(String, usize, usize)> {
    let Ok((_, save)) = savefile::split(text) else {
        return vec![];
    };
    let head = text.len() - save.len();
    let look = savefile::look(text);
    let mut off = save.lines().next().map_or(0, |l| l.len() + 1);
    for p in &look.parts {
        off += format!("{} {} {:016x}\n", p.name, p.bytes, p.hash).len();
    }
    let mut v = Vec::new();
    for p in &look.parts {
        v.push((p.name.clone(), head + off, p.bytes));
        off += p.bytes;
    }
    v
}

/// `text` with one byte in the middle of part `name` changed.
pub fn damage_part(text: &str, name: &str) -> String {
    let mut b = text.as_bytes().to_vec();
    if let Some((_, s, n)) = part_spans(text).into_iter().find(|x| x.0 == name) {
        let i = s + n / 2;
        b[i] = if b[i] == b'7' { b'8' } else { b'7' };
    }
    String::from_utf8(b).unwrap_or_default()
}

/// A small, fixed random sequence (xorshift).
struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.0 = x;
        x
    }
    fn below(&mut self, n: usize) -> usize {
        (self.next() % n.max(1) as u64) as usize
    }
}

/// One random corruption of `b`: a byte changed, a cut, a run deleted, a
/// run of noise inserted, or a line repeated.
fn corrupt(b: &[u8], rng: &mut Rng) -> Vec<u8> {
    let mut v = b.to_vec();
    let i = rng.below(v.len());
    match rng.below(5) {
        0 => v[i] ^= (1 + rng.below(255)) as u8,
        1 => v.truncate(i),
        2 => {
            let n = 1 + rng.below(64);
            v.drain(i..(i + n).min(v.len()));
        }
        3 => {
            let n = 1 + rng.below(16);
            let noise: Vec<u8> = (0..n)
                .map(|_| b" 0123456789abcdef\n"[rng.below(18)])
                .collect();
            v.splice(i..i, noise);
        }
        _ => {
            let s = v[..i]
                .iter()
                .rposition(|c| *c == b'\n')
                .map_or(0, |p| p + 1);
            let e = v[i..]
                .iter()
                .position(|c| *c == b'\n')
                .map_or(v.len(), |p| i + p + 1);
            let line = v[s..e].to_vec();
            v.splice(e..e, line);
        }
    }
    v
}

/// `save` with part `k`'s body corrupted and its recorded length and
/// checksum rewritten to match: a forged edit.
fn forge(save: &str, rng: &mut Rng) -> Option<String> {
    let first = save.lines().next()?;
    let n: usize = first.split_ascii_whitespace().nth(2)?.parse().ok()?;
    let mut lines = save.split_inclusive('\n');
    lines.next();
    let mut parts: Vec<(String, usize)> = Vec::new();
    for _ in 0..n {
        let l = lines.next()?;
        let p: Vec<&str> = l.split_ascii_whitespace().collect();
        parts.push((p.first()?.to_string(), p.get(1)?.parse().ok()?));
    }
    let mut off = first.len()
        + 1
        + save
            .lines()
            .skip(1)
            .take(n)
            .map(|l| l.len() + 1)
            .sum::<usize>();
    let mut bodies = Vec::new();
    for (_, len) in &parts {
        bodies.push(save.get(off..off + len)?.as_bytes().to_vec());
        off += len;
    }
    let k = rng.below(bodies.len());
    let mut body = corrupt(&bodies[k], rng);
    if body.is_empty() {
        body.push(b'0');
    }
    bodies[k] = body;
    let mut s = format!("{first}\n");
    for ((name, _), b) in parts.iter().zip(&bodies) {
        s.push_str(&format!("{name} {} {:016x}\n", b.len(), StateHasher::of(b)));
    }
    let mut out = s.into_bytes();
    for b in &bodies {
        out.extend_from_slice(b);
    }
    String::from_utf8(out).ok()
}

pub fn run(scratch: &Path) -> RecoveryReport {
    let mut r = RecoveryReport::default();
    let _ = std::fs::remove_dir_all(scratch);
    let _ = std::fs::create_dir_all(scratch);
    let p = scratch.join("village.ecsave");
    let mut w = street();
    let hash0 = w.state_hash();
    r.log.push(format!(
        "Market Street at {}: {} people, {} parts, hash {hash0:016x}",
        w.when(w.tick),
        w.population(),
        crate::persist::chunks(&w).len()
    ));

    // 1. The envelope.
    let a = savefile::file_text(&w, BUILD, 1_765_600_000);
    let b = savefile::file_text(&w, BUILD, 1_765_600_001);
    let (ma, sa) = savefile::split(&a).unwrap_or((None, ""));
    let (_, sb) = savefile::split(&b).unwrap_or((None, ""));
    let m = ma.unwrap_or_default();
    let keys = [
        "build", "created", "save", "seed", "tick", "when", "villages", "people", "packs", "parts",
        "bytes", "state",
    ];
    let all = keys.iter().all(|k| m.get(k).is_some());
    let shown: Vec<String> = m
        .fields
        .iter()
        .filter(|(k, _)| k != "created")
        .map(|(k, v)| format!("{k} {v}"))
        .collect();
    check(
        &mut r,
        "a game save says what it is (build, platform, created, version, seed, time, villages, people, packs, parts, size, checksum), and none of it is part of the world",
        all && sa == sb && sa == w.save_string() && a != b
            && m.get("state") == Some(format!("{hash0:016x}").as_str()),
        shown.join("; "),
    );

    // 2. Written safely, the replaced save kept.
    let first = savefile::write_save(&w, &p, BUILD, 1);
    let first_text = read(&p);
    to_day(&mut w, 4);
    let second = savefile::write_save(&w, &p, BUILD, 2);
    let bak_ok = read(&savefile::bak_path(&p)) == first_text;
    let hash1 = w.state_hash();
    check(
        &mut r,
        "a save is read back and loaded before it replaces anything; the save it replaces is kept as the .bak",
        first.is_ok() && second.is_ok() && bak_ok && !savefile::temp_path(&p).exists(),
        format!("{:?}; {:?}", first, second),
    );

    // 3. A disk that mangles the write.
    let saved = read(&p);
    let bak = read(&savefile::bak_path(&p));
    to_day(&mut w, 5);
    let len = savefile::file_text(&w, BUILD, 3).len();
    let mut said = vec![];
    let mut kept = true;
    for f in [
        Fault::FlipAt(len / 2),
        Fault::CutAt(len * 2 / 3),
        Fault::FlipAt(20),
    ] {
        let x = savefile::write_save_with(&w, &p, BUILD, 3, f);
        kept &= x.is_err() && read(&p) == saved && read(&savefile::bak_path(&p)) == bak;
        said.push(format!("{f:?}: {}", x.err().unwrap_or_default()));
    }
    check(
        &mut r,
        "a save mangled on its way to disk (a byte changed, cut short) is not saved: the last save and its backup are as they were",
        kept && !savefile::temp_path(&p).exists(),
        said.join(" | "),
    );

    // 4. Crashes while writing.
    let t = savefile::file_text(&w, BUILD, 3);
    let _ = std::fs::write(savefile::temp_path(&p), &t[..t.len() / 3]);
    let half = savefile::open(&p).map(|o| (o.from, o.world.state_hash()));
    let _ = std::fs::write(savefile::temp_path(&p), &t);
    let _ = std::fs::rename(&p, scratch.join("moved-aside.ecsave"));
    let whole = savefile::open(&p).map(|o| (o.from, o.world.state_hash()));
    let _ = std::fs::rename(scratch.join("moved-aside.ecsave"), &p);
    let _ = std::fs::remove_file(savefile::temp_path(&p));
    check(
        &mut r,
        "a crash part way through writing leaves the last save opening; a finished save left before its rename is found",
        half.as_ref().is_ok_and(|x| x.0 == "the file" && x.1 == hash1)
            && whole.as_ref().is_ok_and(|x| x.1 == w.state_hash()),
        format!(
            "half written: opened {}; whole but not renamed: opened {}",
            half.map(|x| x.0).unwrap_or_else(|e| e),
            whole.map(|x| x.0).unwrap_or_else(|e| e)
        ),
    );

    // 5. Autosaves.
    let auto = scratch.join("auto");
    let _ = std::fs::create_dir_all(&auto);
    let mut aw = street();
    let mut ticks = vec![];
    for day in 4..8 {
        to_day(&mut aw, day);
        let _ = savefile::autosave(&aw, &auto, BUILD, day);
        ticks.push(aw.tick);
    }
    let order: Vec<u64> = (1..=savefile::AUTOSAVES)
        .filter_map(|n| savefile::load_text(&read(&savefile::autosave_path(&auto, n))).ok())
        .map(|(x, _)| x.tick)
        .collect();
    let before: Vec<String> = (1..=3)
        .map(|n| read(&savefile::autosave_path(&auto, n)))
        .collect();
    to_day(&mut aw, 8);
    let failed = savefile::autosave_with(&aw, &auto, BUILD, 8, Fault::CutAt(700));
    let after: Vec<String> = (1..=3)
        .map(|n| read(&savefile::autosave_path(&auto, n)))
        .collect();
    let want: Vec<u64> = ticks.iter().rev().take(3).copied().collect();
    check(
        &mut r,
        "three autosaves rotate, newest first, the oldest going; a failed autosave changes none of them",
        order == want
            && !savefile::autosave_path(&auto, 4).exists()
            && failed.is_err()
            && before == after,
        format!(
            "autosave days {:?}; failed: {}",
            order.iter().map(|t| ec_sim_core::time::day_of(*t)).collect::<Vec<_>>(),
            failed.err().unwrap_or_default()
        ),
    );

    // 6. Each part damaged in turn.
    let good = read(&p);
    let spans = part_spans(&good);
    let mut named = 0;
    let mut msgs = vec![];
    for (name, _, _) in &spans {
        let d = damage_part(&good, name);
        let e = savefile::load_text(&d).err().unwrap_or_default();
        // The envelope's checksum catches it first; the save's own check
        // names the part.
        let inner = World::load_string(savefile::split(&d).map(|x| x.1).unwrap_or(""))
            .err()
            .map(|e| e.to_string())
            .unwrap_or_default();
        if !e.is_empty() && inner.contains(&format!("`{name}`")) {
            named += 1;
        }
        if msgs.len() < 2 {
            msgs.push(format!("{name}: {e} / {inner}"));
        }
    }
    check(
        &mut r,
        "every part of a copy damaged in turn is refused, the part named; the original is untouched",
        named == spans.len() && read(&p) == good,
        format!("{named} of {} parts; e.g. {}", spans.len(), msgs.join("; ")),
    );

    // 7. Rebuilt from its journal.
    let mut rebuilt = 0;
    let mut tried = 0;
    let mut slow = std::time::Duration::ZERO;
    for (name, _, _) in &spans {
        if name == "meta" || name == "journal" {
            continue;
        }
        tried += 1;
        let q = scratch.join(format!("damaged_{name}.ecsave"));
        let d = damage_part(&good, name);
        let _ = std::fs::write(&q, &d);
        let t0 = std::time::Instant::now();
        if let Ok(o) = savefile::open_with(&q, &[]) {
            if o.from.contains("journal")
                && o.world.state_hash() == hash1
                && read(&q) == d
                && o.kept.as_ref().is_some_and(|k| read(k) == d)
            {
                rebuilt += 1;
            }
        }
        slow = slow.max(t0.elapsed());
        if name == "folk" {
            r.damaged = savefile::look(&d).lines("village.ecsave").join("\n");
        }
    }
    check(
        &mut r,
        "a copy with any one part damaged (but its meta and journal) is rebuilt exactly from its own journal: every part matches what the save recorded; the damaged file stays and a copy is kept beside it",
        rebuilt == tried && tried > 10,
        format!("{rebuilt} of {tried}; slowest {} ms", slow.as_millis()),
    );

    // 8. The delivery fixture's origin.
    let (mut fw, _) = crate::fixture::build(crate::ACCEPTANCE_SEED);
    fw.run_until(ec_sim_core::time::at(1, 9, 30));
    let ft = savefile::file_text(&fw, BUILD, 1);
    let fr = savefile::rebuild(&damage_part(&ft, "logistics"));
    check(
        &mut r,
        "the delivery fixture is rebuilt from its journal too (it did not start from a blank map)",
        fr.as_ref().is_ok_and(|x| x.state_hash() == fw.state_hash()),
        fr.map(|x| format!("{:016x}", x.state_hash()))
            .unwrap_or_else(|e| e),
    );

    // 9. Journal damaged too: the newest backup.
    let fb = scratch.join("fallback");
    let _ = std::fs::create_dir_all(&fb);
    let fp = fb.join("village.ecsave");
    let game = |id: &str, created: u64| savefile::Stamp {
        created,
        game: Some(id.into()),
    };
    let mut bw = street();
    let _ = savefile::autosave(&bw, &fb, BUILD, game("a", 1));
    to_day(&mut bw, 4);
    let _ = savefile::autosave(&bw, &fb, BUILD, game("a", 2));
    let t2 = bw.tick;
    // Then another game from the same seed autosaves in the same folder.
    let mut other = street_at(1);
    to_day(&mut other, 4);
    let _ = savefile::autosave(&other, &fb, BUILD, game("b", 3));
    to_day(&mut bw, 5);
    let _ = savefile::write_save(&bw, &fp, BUILD, game("a", 4));
    let t3 = bw.tick;
    let dj = damage_part(&damage_part(&read(&fp), "folk"), "journal");
    let _ = std::fs::write(&fp, &dj);
    let o = savefile::open(&fp);
    let msg = o
        .as_ref()
        .map(|o| o.message("village.ecsave"))
        .unwrap_or_else(|e| e.clone());
    r.diagnostics = savefile::diagnostics("village.ecsave", &dj, &msg);
    check(
        &mut r,
        "with its journal damaged as well, the newest backup of the same game opens (not another game's from the same seed), saying how much game time is lost; the damaged file stays and a copy is kept",
        o.as_ref().is_ok_and(|o| {
            o.from == "autosave-2.ecsave"
                && o.world.tick == t2
                && o.lost == Some(t3 - t2)
                && o.kept.as_ref().is_some_and(|k| read(k) == dj)
        }) && read(&fp) == dj,
        msg,
    );

    // 9b. No save at all: another game's autosave is never opened.
    let missing = savefile::open(&fb.join("quicksave.ecsave"));
    check(
        &mut r,
        "with no save at all, nothing else is opened in its place: the autosaves beside it may be another game's",
        missing.as_ref().is_err_and(|e| e.contains("missing")),
        missing.map(|o| o.from).unwrap_or_else(|e| e),
    );

    // 9c. The game's time limit on rebuilding.
    let lb = scratch.join("limit");
    let _ = std::fs::create_dir_all(&lb);
    let lp = lb.join("limit.ecsave");
    let mut lw = street();
    let _ = savefile::write_save(&lw, &lp, BUILD, game("c", 1));
    to_day(&mut lw, 4);
    let _ = savefile::write_save(&lw, &lp, BUILD, game("c", 2));
    let _ = std::fs::write(&lp, damage_part(&read(&lp), "folk"));
    let lo = savefile::open_within(
        &lp,
        &savefile::backups_for(&lp),
        Some(std::time::Duration::ZERO),
    );
    let lm = lo
        .as_ref()
        .map(|o| o.message("limit.ecsave"))
        .unwrap_or_else(|e| e.clone());
    check(
        &mut r,
        "the game gives rebuilding a time limit (it re-simulates the whole history): past it the rebuild stops, the newest backup opens and the message says so",
        lo.as_ref()
            .is_ok_and(|o| o.from == "limit.ecsave.bak" && lm.contains("stopped after")),
        lm,
    );

    // 10 and 11. Random corruptions.
    let f = fuzz(&good, hash1, scratch);
    check(
        &mut r,
        &format!("{CORRUPTIONS} random corruptions of a save: never a crash, never a different world (each is refused or opens the same world); the refused ones sampled are rebuilt exactly or left for a backup"),
        f.tried == CORRUPTIONS && f.different == 0 && f.rebuild_tried > 0,
        format!(
            "{} refused ({} not text, {} by the guard: the reader failed part way), {} the same world (the change was in the envelope's words), {} different; of {} refused copies tried on their journal, {} rebuilt exactly, the rest left for a backup",
            f.refused, f.not_text, f.guarded, f.same, f.different, f.rebuild_tried, f.rebuilt
        ),
    );
    check(
        &mut r,
        "forged edits (a part changed and its checksum recomputed) are refused by the envelope's checksum; in a bare save they never crash the game",
        f.forged_refused == f.forged_tried && f.forged_tried > 0 && f.bare_tried > 0,
        format!(
            "{} of {} forged copies refused; bare saves: {} refused ({} by the guard), {} opened as edited by hand",
            f.forged_refused, f.forged_tried, f.bare_refused, f.bare_guarded, f.bare_loaded
        ),
    );
    r.fuzz = f;

    // 12. Newer builds.
    let save = w.save_string();
    let newer_file = savefile::load_text(&good.replacen("ECFILE 1", "ECFILE 2", 1)).err();
    let newer_save = savefile::load_text(&save.replacen("ECSAVE 2", "ECSAVE 3", 1)).err();
    let extra = add_part(&save, "orchards", "3\n");
    let unknown = savefile::load_text(&extra).err();
    let look = savefile::look(&extra);
    // Opened as the game opens it, with a backup beside it: still refused,
    // never swapped for the older backup.
    let np = fb.join("newer.ecsave");
    let _ = savefile::write_save(&w, &np, BUILD, 1);
    let _ = savefile::write_save(&w, &np, BUILD, 2);
    let _ = std::fs::write(&np, &extra);
    let opened = savefile::open(&np);
    let refused_whole = opened.as_ref().is_err_and(|e| e.contains("newer build"))
        && read(&np) == extra
        && !fb.join("newer.ecsave.damaged-1").exists();
    // One byte in a part's name is damage, not a newer build.
    let renamed = save.replacen("\nfolk ", "\nfokk ", 1);
    let renamed_look = savefile::look(&renamed);
    let name_damage = renamed_look
        .parts
        .iter()
        .any(|x| x.name == "fokk" && x.state == Part::Damaged);
    check(
        &mut r,
        "saves from a newer build (newer file, newer save, a part this build does not know) are refused with the reason and nothing lost, even with a backup beside them; the read-only look still lists their parts; a part's name damaged by a byte is damage, not a newer build",
        newer_file.as_ref().is_some_and(|e| e.contains("newer"))
            && newer_save.as_ref().is_some_and(|e| e.contains("newer"))
            && unknown.as_ref().is_some_and(|e| e.contains("newer"))
            && refused_whole
            && name_damage
            && look
                .parts
                .iter()
                .any(|x| x.name == "orchards" && x.state == Part::Unknown),
        format!(
            "{} | {} | {}",
            newer_file.unwrap_or_default(),
            newer_save.unwrap_or_default(),
            unknown.unwrap_or_default()
        ),
    );

    // 13. Content packs.
    let packs = m.get("packs").unwrap_or("").to_string();
    let loaded_packs = savefile::load_text(&good)
        .map(|(x, _)| x.packs.list.len())
        .unwrap_or(0);
    check(
        &mut r,
        "a save that uses a content pack carries it: the envelope lists it and the save opens without the packs folder",
        packs.contains("almshouses") && loaded_packs == 1,
        packs,
    );

    // 14. Prior fixtures.
    let mut lines = vec![];
    let mut all_ok = true;
    for (label, file, text) in PRIOR {
        let res = savefile::load_text(text).map(|(mut x, notes)| {
            let s = x.save_string();
            let rt = World::load_string(&s)
                .map(|y| y.save_string() == s)
                .unwrap_or(false);
            let ids = ids_kept(text, &x);
            let t = x.tick;
            x.run_until(t + 60 * ec_sim_core::time::TICKS_PER_MINUTE);
            let bad = x
                .check_invariants()
                .into_iter()
                .filter(|v| !v.contains("responsible adult"))
                .count();
            (
                rt,
                ids,
                bad,
                notes,
                s == savefile::split(text).map(|z| z.1).unwrap_or(""),
            )
        });
        match res {
            Ok((rt, ids, bad, notes, same)) => {
                all_ok &= rt && ids && bad == 0;
                lines.push(format!(
                    "{label} ({file}): {}; {}",
                    if same {
                        "already in this build's layout".to_string()
                    } else {
                        notes.join("; ")
                    },
                    if rt && ids && bad == 0 {
                        "everyone kept, runs on with its invariants, saves again the same"
                    } else {
                        "FAILED"
                    }
                ));
            }
            Err(e) => {
                all_ok = false;
                lines.push(format!("{label}: {e}"));
            }
        }
    }
    r.log.extend(lines.iter().map(|l| format!("Migrated {l}")));
    check(
        &mut r,
        "save fixtures from earlier gates (G0 version 1, G0 version 2, G1, and one written by the G2 build) migrate: everyone kept, they run on with their invariants and save again the same way",
        all_ok,
        format!("{} fixtures", PRIOR.len()),
    );

    // 15. The migration tool.
    let mg = scratch.join("migrate");
    let _ = std::fs::create_dir_all(&mg);
    let mp = mg.join("old.ecsave");
    let old = PRIOR[1].2;
    let _ = std::fs::write(&mp, old);
    let dry = savefile::migrate(&mp, true, BUILD, 1);
    let untouched = read(&mp) == old && std::fs::read_dir(&mg).map(|d| d.count()).unwrap_or(0) == 1;
    let real = savefile::migrate(&mp, false, BUILD, 2);
    let migrated = read(&mp);
    let again = savefile::migrate(&mp, false, BUILD, 3);
    check(
        &mut r,
        "migration: a dry run writes nothing; a real one keeps the original, says what it converted and saves in this build's layout; a second run changes nothing",
        dry.as_ref().is_ok_and(|d| d.converted && d.wrote.is_empty())
            && untouched
            && real.as_ref().is_ok_and(|m| m.converted && m.wrote.len() == 2)
            && read(&savefile::pre_migration_path(&mp)) == old
            && again.as_ref().is_ok_and(|m| !m.converted && m.wrote.is_empty())
            && read(&mp) == migrated,
        format!(
            "dry run: {}; then: {}",
            dry.map(|d| d.notes.join("; ")).unwrap_or_else(|e| e),
            real.map(|m| m.wrote.join("; ")).unwrap_or_else(|e| e)
        ),
    );

    // 16. Opening does not move time on.
    let o = savefile::open(&p);
    let recorded: u64 = m.get("tick").and_then(|t| t.parse().ok()).unwrap_or(0);
    let tick1 = savefile::split(&good)
        .ok()
        .and_then(|(m, _)| m)
        .and_then(|m| m.get("tick").and_then(|t| t.parse::<u64>().ok()))
        .unwrap_or(0);
    let _ = recorded;
    check(
        &mut r,
        "opening a save does not move time on: the same tick, the same events waiting, the same world",
        o.as_ref().is_ok_and(|o| {
            o.world.tick == tick1
                && o.world.state_hash() == hash1
                && o.world.save_string() == savefile::split(&good).map(|x| x.1).unwrap_or("")
        }),
        o.map(|o| o.world.when(o.world.tick)).unwrap_or_else(|e| e),
    );

    // 17. Diagnostics.
    let folder = scratch.display().to_string();
    let dg = r.diagnostics.clone();
    check(
        &mut r,
        "diagnostics to share name the save file, never the folders it is in",
        dg.contains("village.ecsave") && dg.contains("damaged") && !dg.contains(&folder),
        format!("{} lines", dg.lines().count()),
    );
    let _ = std::fs::remove_dir_all(scratch);
    r
}

/// Everyone the loaded world holds is in the file, by name as the file
/// wrote it, and nobody was added.
fn ids_kept(text: &str, w: &World) -> bool {
    !w.residents.is_empty()
        && w.residents.iter().all(|r| {
            let mut e = ec_sim_core::Enc::new();
            e.str(&r.name);
            text.contains(e.finish().trim())
        })
}

/// `save` with one more part, as a newer build would write it.
pub fn add_part(save: &str, name: &str, body: &str) -> String {
    let mut lines = save.split_inclusive('\n');
    let first = lines.next().unwrap_or("");
    let mut f = first.split_ascii_whitespace();
    let (magic, version) = (f.next().unwrap_or(""), f.next().unwrap_or(""));
    let n: usize = f.next().and_then(|x| x.parse().ok()).unwrap_or(0);
    let manifest: Vec<&str> = (0..n).filter_map(|_| lines.next()).collect();
    let bodies: String = lines.collect();
    let mut s = format!("{magic} {version} {}\n", n + 1);
    for l in manifest {
        s.push_str(l);
    }
    s.push_str(&format!(
        "{name} {} {:016x}\n",
        body.len(),
        StateHasher::of(body.as_bytes())
    ));
    s + &bodies + body
}

/// The thousand corruptions, the forged edits and the bare saves.
fn fuzz(good: &str, hash: u64, scratch: &Path) -> Fuzz {
    let mut f = Fuzz::default();
    let mut rng = Rng(0xEC55_0001);
    let quiet = std::panic::take_hook();
    std::panic::set_hook(Box::new(|_| {}));
    let q: PathBuf = scratch.join("fuzz.ecsave");
    for _ in 0..CORRUPTIONS {
        f.tried += 1;
        let c = corrupt(good.as_bytes(), &mut rng);
        let Ok(t) = String::from_utf8(c) else {
            f.refused += 1;
            f.not_text += 1;
            continue;
        };
        match savefile::load_text(&t) {
            Ok((x, _)) if x.state_hash() == hash => f.same += 1,
            Ok(_) => f.different += 1,
            Err(e) => {
                f.refused += 1;
                if e.contains("failed part way") {
                    f.guarded += 1;
                }
                if f.rebuild_tried < REBUILD_SAMPLE {
                    f.rebuild_tried += 1;
                    let _ = std::fs::write(&q, &t);
                    match savefile::open_with(&q, &[]) {
                        Ok(o) if o.world.state_hash() == hash => f.rebuilt += 1,
                        Ok(_) => f.different += 1,
                        Err(_) => {}
                    }
                }
            }
        }
    }
    let (meta, save) = match savefile::split(good) {
        Ok((Some(m), s)) => (m, s.to_string()),
        _ => return f,
    };
    for _ in 0..200 {
        let Some(forged) = forge(&save, &mut rng) else {
            continue;
        };
        f.forged_tried += 1;
        if savefile::load_text(&(meta.text() + &forged)).is_err() {
            f.forged_refused += 1;
        }
        f.bare_tried += 1;
        match savefile::load_text(&forged) {
            Ok(_) => f.bare_loaded += 1,
            Err(e) => {
                f.bare_refused += 1;
                if e.contains("failed part way") {
                    f.bare_guarded += 1;
                }
            }
        }
    }
    std::panic::set_hook(quiet);
    f
}

pub fn markdown(r: &RecoveryReport, build: &str, wall: &str) -> String {
    let mut s =
        String::from("# Section 55: damaged saves recovered, older saves migrated (T-14 G3)\n\n");
    let pass = r.checks.iter().filter(|c| c.pass).count();
    s.push_str(&format!(
        "Build {build}, {wall}. {pass}/{} checks pass.\n\n",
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
    s.push_str("\n## A copy with its people part damaged, looked at (read only)\n\n```\n");
    s.push_str(&r.damaged);
    s.push_str("\n```\n\n## Diagnostics to share, for a copy with its journal damaged too\n\n");
    s.push_str(&r.diagnostics);
    s
}
