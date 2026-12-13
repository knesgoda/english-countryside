//! Section 55: damaged saves recovered, older saves migrated (T-14 G3,
//! SYS-22).

use ec_sim::fixture::build;
use ec_sim::world::Command;
use ec_sim::*;
use ec_sim_core::StateHasher;

/// `save` with one more chunk, `name`, holding `body`: as a newer build
/// that knows a system this one does not would write it.
fn with_extra_chunk(save: &str, name: &str, body: &str) -> String {
    let mut lines = save.split_inclusive('\n');
    let first = lines.next().expect("header");
    let mut f = first.split_ascii_whitespace();
    let (magic, version, n) = (f.next().unwrap(), f.next().unwrap(), f.next().unwrap());
    let n: usize = n.parse().unwrap();
    let manifest: Vec<&str> = (0..n).map(|_| lines.next().unwrap()).collect();
    let bodies: String = lines.collect();
    let mut s = format!("{magic} {version} {}\n", n + 1);
    for m in &manifest {
        s.push_str(m);
    }
    s.push_str(&format!(
        "{name} {} {:016x}\n",
        body.len(),
        StateHasher::of(body.as_bytes())
    ));
    s.push_str(&bodies);
    s.push_str(body);
    s
}

/// Review of SYS-22 before this section: a save from a newer build, with
/// a part this build does not know, was opened and that part dropped
/// without a word (and lost at the next save).
#[test]
fn a_save_with_a_part_this_build_does_not_know_is_refused_not_trimmed() {
    let (w, _) = build(ACCEPTANCE_SEED);
    let s = with_extra_chunk(&w.save_string(), "orchards", "3\n");
    let r = World::load_string(&s);
    let err = r.map(|_| ()).unwrap_err().to_string();
    assert!(err.contains("orchards") && err.contains("newer"), "{err}");
}

use ec_sim::redevelop::WorkKind;
use ec_sim::redevelop_report::{ask, house, street_world, to_day, TERRACE};
use ec_sim::savefile::{self, Fault};
use std::path::{Path, PathBuf};

const BUILD: &str = "ec_test 0.1.0 (test)";

/// Market Street on day 3 with works under way.
fn street() -> World {
    let mut w = street_world();
    let b = house(&w, TERRACE, 0);
    w.submit(Command::StartProject {
        ask: ask(b, WorkKind::Extend),
    })
    .expect("works");
    to_day(&mut w, 3);
    w
}

fn dir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!("ec_recovery_{tag}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d
}

fn read(p: &Path) -> String {
    std::fs::read_to_string(p).unwrap()
}

/// `text` with part `name`'s body changed by one byte (its checksum left
/// as recorded).
fn damage_part(text: &str, name: &str) -> String {
    let (_, save) = savefile::split(text).unwrap();
    let head = text.len() - save.len();
    let look = savefile::look(text);
    let mut off = save.lines().next().unwrap().len() + 1;
    for p in &look.parts {
        off += p.name.len() + 1 + p.bytes.to_string().len() + 1 + 16 + 1;
    }
    for p in &look.parts {
        if p.name == name {
            let i = head + off + p.bytes / 2;
            let mut b = text.as_bytes().to_vec();
            b[i] = if b[i] == b'7' { b'8' } else { b'7' };
            return String::from_utf8(b).unwrap();
        }
        off += p.bytes;
    }
    panic!("no part {name}");
}

#[test]
fn a_save_says_what_it_is_outside_the_world_it_holds() {
    let w = street();
    let a = savefile::file_text(&w, BUILD, 1);
    let b = savefile::file_text(&w, BUILD, 2);
    assert_ne!(a, b, "created differs");
    let (ma, sa) = savefile::split(&a).unwrap();
    let (_, sb) = savefile::split(&b).unwrap();
    assert_eq!(sa, sb);
    assert_eq!(sa, w.save_string());
    let m = ma.unwrap();
    for k in [
        "build", "created", "save", "seed", "tick", "when", "villages", "people", "packs", "parts",
        "bytes", "state",
    ] {
        assert!(m.get(k).is_some(), "{k}");
    }
    assert_eq!(
        m.get("state"),
        Some(format!("{:016x}", w.state_hash()).as_str())
    );
    let (back, notes) = savefile::load_text(&a).unwrap();
    assert_eq!(back.state_hash(), w.state_hash());
    assert!(notes.is_empty(), "{notes:?}");
    assert!(savefile::look(&a).sound());
}

#[test]
fn a_save_mangled_on_its_way_to_disk_is_not_saved_and_the_last_one_stays() {
    let d = dir("mangled");
    let p = d.join("village.ecsave");
    let mut w = street();
    savefile::write_save(&w, &p, BUILD, 1).unwrap();
    let first = read(&p);
    to_day(&mut w, 4);
    let len = savefile::file_text(&w, BUILD, 2).len();
    for f in [
        Fault::FlipAt(len / 2),
        Fault::CutAt(len - 100),
        Fault::FlipAt(40),
    ] {
        let r = savefile::write_save_with(&w, &p, BUILD, 2, f);
        assert!(
            r.as_ref().is_err_and(|e| e.contains("Not saved")),
            "{f:?}: {r:?}"
        );
        // The reason is the real one: a changed byte or a short copy is
        // not what was written (it is still text).
        assert!(
            r.as_ref()
                .is_err_and(|e| e.contains("the copy on disk is not what was written")),
            "{f:?}: {r:?}"
        );
        assert_eq!(read(&p), first, "{f:?}: the last save is as it was");
        assert!(!savefile::temp_path(&p).exists());
        assert!(!savefile::bak_path(&p).exists(), "nothing was replaced");
    }
    savefile::write_save(&w, &p, BUILD, 2).unwrap();
    assert_eq!(
        read(&savefile::bak_path(&p)),
        first,
        "the replaced save kept"
    );
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn a_damaged_save_is_kept_aside_and_never_made_the_backup() {
    let d = dir("aside");
    let p = d.join("village.ecsave");
    let mut w = street();
    savefile::write_save(&w, &p, BUILD, 1).unwrap();
    to_day(&mut w, 4);
    savefile::write_save(&w, &p, BUILD, 2).unwrap();
    let good_bak = read(&savefile::bak_path(&p));
    let damaged = damage_part(&read(&p), "folk");
    std::fs::write(&p, &damaged).unwrap();
    to_day(&mut w, 5);
    savefile::write_save(&w, &p, BUILD, 3).unwrap();
    assert_eq!(read(&savefile::bak_path(&p)), good_bak);
    let kept = PathBuf::from(format!("{}.damaged-1", p.display()));
    assert_eq!(read(&kept), damaged);
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn autosaves_rotate_newest_first_and_the_oldest_goes() {
    let d = dir("auto");
    let mut w = street();
    let mut ticks = vec![];
    for day in 4..8 {
        to_day(&mut w, day);
        savefile::autosave(&w, &d, BUILD, day).unwrap();
        ticks.push(w.tick);
    }
    for n in 1..=savefile::AUTOSAVES {
        let (x, _) = savefile::load_text(&read(&savefile::autosave_path(&d, n))).unwrap();
        assert_eq!(x.tick, ticks[ticks.len() - n], "autosave {n}");
    }
    assert!(!savefile::autosave_path(&d, savefile::AUTOSAVES + 1).exists());
    // A mangled autosave changes none of them.
    let before: Vec<String> = (1..=3)
        .map(|n| read(&savefile::autosave_path(&d, n)))
        .collect();
    to_day(&mut w, 9);
    assert!(savefile::autosave_with(&w, &d, BUILD, 9, Fault::CutAt(500)).is_err());
    let after: Vec<String> = (1..=3)
        .map(|n| read(&savefile::autosave_path(&d, n)))
        .collect();
    assert_eq!(before, after);
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn a_damaged_part_is_rebuilt_exactly_from_the_saves_own_journal() {
    let d = dir("rebuild");
    let p = d.join("village.ecsave");
    let w = street();
    savefile::write_save(&w, &p, BUILD, 1).unwrap();
    for part in ["folk", "built", "events", "redevelop"] {
        let damaged = damage_part(&read(&p), part);
        let q = d.join(format!("{part}.ecsave"));
        std::fs::write(&q, &damaged).unwrap();
        assert!(savefile::load_text(&damaged).is_err(), "{part}");
        let o = savefile::open_with(&q, &[]).expect(part);
        assert!(o.from.contains("journal"), "{part}: {}", o.from);
        assert_eq!(o.world.state_hash(), w.state_hash(), "{part}");
        assert_eq!(read(&q), damaged, "{part}: the file is as it was");
        assert_eq!(
            read(o.kept.as_ref().unwrap()),
            damaged,
            "{part}: a copy kept"
        );
    }
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn the_delivery_fixture_is_rebuilt_from_its_journal_too() {
    let (mut w, _) = build(ACCEPTANCE_SEED);
    w.run_until(ec_sim_core::time::at(1, 9, 30));
    let text = savefile::file_text(&w, BUILD, 1);
    let r = savefile::rebuild(&damage_part(&text, "logistics")).expect("rebuilt");
    assert_eq!(r.state_hash(), w.state_hash());
}

#[test]
fn a_damaged_journal_falls_back_to_the_newest_backup_and_says_what_is_lost() {
    let d = dir("fallback");
    let p = d.join("village.ecsave");
    let mut w = street();
    // Stamped with the game, as the game does: with the journal damaged,
    // that is how an autosave is known to be this game's.
    savefile::autosave(&w, &d, BUILD, game("a", 1)).unwrap();
    let t1 = w.tick;
    to_day(&mut w, 4);
    savefile::autosave(&w, &d, BUILD, game("a", 2)).unwrap();
    let t2 = w.tick;
    to_day(&mut w, 5);
    savefile::write_save(&w, &p, BUILD, game("a", 3)).unwrap();
    let t3 = w.tick;
    let damaged = damage_part(&damage_part(&read(&p), "folk"), "journal");
    std::fs::write(&p, &damaged).unwrap();
    let o = savefile::open(&p).expect("a backup");
    assert_eq!(o.from, "autosave-1.ecsave");
    assert_eq!(o.world.tick, t2);
    assert_eq!(o.lost, Some(t3 - t2));
    assert!(t1 < t2);
    let m = o.message("village.ecsave");
    assert!(
        m.contains("game time earlier") && m.contains("damaged-1"),
        "{m}"
    );
    assert_eq!(read(&p), damaged);
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn a_crash_before_the_rename_leaves_a_save_that_opens() {
    let d = dir("crash");
    let p = d.join("village.ecsave");
    let mut w = street();
    savefile::write_save(&w, &p, BUILD, 1).unwrap();
    let first = w.state_hash();
    // Cut short while writing: the temporary file is half there.
    to_day(&mut w, 4);
    let t = savefile::file_text(&w, BUILD, 2);
    std::fs::write(savefile::temp_path(&p), &t[..t.len() / 3]).unwrap();
    let o = savefile::open(&p).unwrap();
    assert_eq!((o.from.as_str(), o.world.state_hash()), ("the file", first));
    // Written whole, but the save itself has gone before the rename.
    std::fs::write(savefile::temp_path(&p), &t).unwrap();
    std::fs::rename(&p, savefile::bak_path(&p)).unwrap();
    let o = savefile::open(&p).unwrap();
    assert_eq!(o.world.state_hash(), w.state_hash(), "{}", o.from);
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn saves_from_newer_builds_are_refused_with_the_reason_and_can_still_be_looked_at() {
    let w = street();
    let t = savefile::file_text(&w, BUILD, 1);
    let newer_file = t.replacen("ECFILE 1", "ECFILE 2", 1);
    let e = savefile::load_text(&newer_file).unwrap_err();
    assert!(e.contains("newer build"), "{e}");
    let save = w.save_string();
    let newer_save = save.replacen("ECSAVE 2", "ECSAVE 3", 1);
    let e = savefile::load_text(&newer_save).unwrap_err();
    assert!(e.contains("newer"), "{e}");
    let extra = with_extra_chunk(&save, "orchards", "3\n");
    let l = savefile::look(&extra);
    assert!(l
        .parts
        .iter()
        .any(|p| p.name == "orchards" && p.state == savefile::Part::Unknown));
    assert!(!l.sound());
}

#[test]
fn opening_a_save_does_not_move_time_on() {
    let d = dir("still");
    let p = d.join("village.ecsave");
    let w = street();
    savefile::write_save(&w, &p, BUILD, 1).unwrap();
    let o = savefile::open(&p).unwrap();
    assert_eq!(o.world.tick, w.tick);
    assert_eq!(o.world.save_string(), w.save_string());
    std::fs::remove_dir_all(&d).ok();
}

#[test]
fn migration_dry_runs_keeps_the_original_and_a_second_run_changes_nothing() {
    let d = dir("migrate");
    let p = d.join("old.ecsave");
    let old = include_str!("fixtures/v2_pre_folk_mid_route.ecsave");
    std::fs::write(&p, old).unwrap();
    let dry = savefile::migrate(&p, true, BUILD, 1).unwrap();
    assert!(dry.converted && dry.wrote.is_empty());
    assert!(
        dry.notes.iter().any(|n| n.contains("converted")),
        "{:?}",
        dry.notes
    );
    assert_eq!(read(&p), old, "a dry run writes nothing");
    assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
    let m = savefile::migrate(&p, false, BUILD, 2).unwrap();
    assert!(m.converted && !m.wrote.is_empty());
    assert_eq!(read(&savefile::pre_migration_path(&p)), old);
    let migrated = read(&p);
    assert!(migrated.starts_with("ECFILE 1"));
    let again = savefile::migrate(&p, false, BUILD, 3).unwrap();
    assert!(!again.converted && again.wrote.is_empty(), "{again:?}");
    assert_eq!(read(&p), migrated, "idempotent");
    std::fs::remove_dir_all(&d).ok();
}

/// Every save fixture kept from earlier sections and gates (G0 to G2)
/// loads, keeps running with its invariants, and saves again the same way.
#[test]
fn every_prior_fixture_migrates_and_keeps_running() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures");
    let mut names: Vec<PathBuf> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|x| x == "ecsave"))
        .collect();
    names.sort();
    assert!(names.len() >= 12, "{names:?}");
    for p in names {
        let name = savefile::file_name(&p);
        let (mut w, _notes) =
            savefile::load_text(&read(&p)).unwrap_or_else(|e| panic!("{name}: {e}"));
        let s = w.save_string();
        assert_eq!(World::load_string(&s).unwrap().save_string(), s, "{name}");
        let t = w.tick;
        w.run_until(t + 60 * ec_sim_core::time::TICKS_PER_MINUTE);
        let bad: Vec<String> = w
            .check_invariants()
            .into_iter()
            .filter(|v| !v.contains("responsible adult"))
            .collect();
        assert!(bad.is_empty(), "{name}: {bad:?}");
    }
}

#[test]
fn diagnostics_name_files_not_folders() {
    let d = dir("diag");
    let p = d.join("village.ecsave");
    let w = street();
    savefile::write_save(&w, &p, BUILD, 1).unwrap();
    let damaged = damage_part(&read(&p), "journal");
    let r = savefile::diagnostics("village.ecsave", &damaged, "opened from a backup");
    assert!(r.contains("part journal") && r.contains("damaged"), "{r}");
    assert!(!r.contains(&d.display().to_string()));
    assert!(!r.contains(&std::env::temp_dir().display().to_string()));
    std::fs::remove_dir_all(&d).ok();
}

// ------------------------------------------------- independent review (PR 59)

/// Market Street on day 3 again, but another game: the works are at the
/// next house. Same seed, so the seed alone cannot tell them apart (every
/// blank game in the builder starts from the same seed).
fn other_street() -> World {
    let mut w = street_world();
    let b = house(&w, TERRACE, 1);
    w.submit(Command::StartProject {
        ask: ask(b, WorkKind::Extend),
    })
    .expect("works");
    to_day(&mut w, 3);
    w
}

fn game(id: &str, created: u64) -> savefile::Stamp {
    savefile::Stamp {
        created,
        game: Some(id.into()),
    }
}

/// Review 1: F9 with no save at all opened the newest autosave, which
/// may be another game's.
#[test]
fn a_missing_save_never_opens_another_games_autosave() {
    let d = dir("missing");
    let w = other_street();
    savefile::autosave(&w, &d, BUILD, 1).unwrap();
    let r = savefile::open(&d.join("quicksave.ecsave"));
    assert!(
        r.as_ref().is_err_and(|e| e.contains("missing")),
        "{:?}",
        r.map(|o| o.from)
    );
    std::fs::remove_dir_all(&d).ok();
}

/// Review 1: a backup is only opened for a damaged save when it is the
/// same game, not just the same seed.
#[test]
fn a_backup_from_another_game_on_the_same_seed_is_never_opened() {
    let d = dir("othergame");
    let p = d.join("village.ecsave");
    let mut a = street();
    let b = other_street();
    assert_eq!(a.seed, b.seed);
    savefile::autosave(&a, &d, BUILD, game("a", 1)).unwrap();
    let ta = a.tick;
    let mut b = b;
    to_day(&mut b, 4);
    savefile::autosave(&b, &d, BUILD, game("b", 2)).unwrap();
    to_day(&mut a, 5);
    savefile::write_save(&a, &p, BUILD, game("a", 3)).unwrap();
    let damaged = damage_part(&damage_part(&read(&p), "folk"), "journal");
    std::fs::write(&p, &damaged).unwrap();
    let o = savefile::open(&p).expect("its own game's autosave");
    assert_eq!((o.from.as_str(), o.world.tick), ("autosave-2.ecsave", ta));
    assert_eq!(o.game.as_deref(), Some("a"));
    // With nothing to say which game the autosaves are, none is opened.
    let q = d.join("unknown.ecsave");
    savefile::write_save(&a, &q, BUILD, 4).unwrap();
    std::fs::write(&q, damage_part(&damage_part(&read(&q), "folk"), "journal")).unwrap();
    let r = savefile::open(&q);
    assert!(r.is_err(), "{:?}", r.map(|o| o.from));
    std::fs::remove_dir_all(&d).ok();
}

/// Review 1: when the damaged save's journal is sound, a backup must be
/// an earlier point of that journal.
#[test]
fn with_its_journal_sound_a_backup_must_be_an_earlier_point_of_that_journal() {
    let d = dir("prefix");
    let p = d.join("village.ecsave");
    let mut a = street();
    savefile::autosave(&a, &d, BUILD, 1).unwrap();
    let ta = a.tick;
    let mut b = other_street();
    to_day(&mut b, 4);
    savefile::autosave(&b, &d, BUILD, 2).unwrap();
    to_day(&mut a, 5);
    savefile::write_save(&a, &p, BUILD, 3).unwrap();
    std::fs::write(&p, damage_part(&read(&p), "folk")).unwrap();
    // Rebuilding is not allowed the time here, so a backup is wanted.
    let o = savefile::open_within(
        &p,
        &savefile::backups_for(&p),
        Some(std::time::Duration::ZERO),
    )
    .expect("its own autosave");
    assert_eq!((o.from.as_str(), o.world.tick), ("autosave-2.ecsave", ta));
    std::fs::remove_dir_all(&d).ok();
}

/// Review 2: rebuilding replays the whole history on the game's thread.
/// The game gives it a time limit and says when it was stopped.
#[test]
fn a_rebuild_that_runs_out_of_time_is_stopped_and_says_so() {
    let d = dir("budget");
    let p = d.join("village.ecsave");
    let mut w = street();
    savefile::write_save(&w, &p, BUILD, game("a", 1)).unwrap();
    to_day(&mut w, 4);
    savefile::write_save(&w, &p, BUILD, game("a", 2)).unwrap();
    std::fs::write(&p, damage_part(&read(&p), "folk")).unwrap();
    let o = savefile::open_within(
        &p,
        &savefile::backups_for(&p),
        Some(std::time::Duration::ZERO),
    )
    .expect("the .bak");
    assert_eq!(o.from, "village.ecsave.bak");
    let m = o.message("village.ecsave");
    assert!(m.contains("stopped after"), "{m}");
    // Without a limit it is rebuilt.
    let o = savefile::open(&p).unwrap();
    assert_eq!(o.from, savefile::JOURNAL);
    assert_eq!(o.world.state_hash(), w.state_hash());
    std::fs::remove_dir_all(&d).ok();
}

/// Review 3: a save from a newer build is refused, never swapped for an
/// older backup.
#[test]
fn a_save_from_a_newer_build_is_refused_even_with_a_backup_beside_it() {
    let d = dir("newerbak");
    let p = d.join("village.ecsave");
    let mut w = street();
    savefile::write_save(&w, &p, BUILD, 1).unwrap();
    to_day(&mut w, 4);
    savefile::write_save(&w, &p, BUILD, 2).unwrap();
    for newer in [
        read(&p).replacen("ECFILE 1", "ECFILE 2", 1),
        with_extra_chunk(&w.save_string(), "orchards", "3\n"),
    ] {
        std::fs::write(&p, &newer).unwrap();
        let r = savefile::open(&p);
        assert!(
            r.as_ref().is_err_and(|e| e.contains("newer build")),
            "{:?}",
            r.map(|o| o.from)
        );
        assert_eq!(read(&p), newer, "untouched");
        assert!(
            !d.join("village.ecsave.damaged-1").exists(),
            "nothing kept aside"
        );
    }
    std::fs::remove_dir_all(&d).ok();
}

/// Review 4: one byte changed in a part's name is damage, not a newer
/// build, and the save is rebuilt from its journal.
#[test]
fn one_byte_in_a_part_name_is_damage_not_a_newer_build() {
    let d = dir("partname");
    let p = d.join("village.ecsave");
    let w = street();
    let s = w.save_string();
    let bad = s.replacen("\nfolk ", "\nfokk ", 1);
    assert_ne!(bad, s);
    std::fs::write(&p, &bad).unwrap();
    let look = savefile::look(&bad);
    assert!(
        look.problems.iter().all(|x| !x.contains("newer")),
        "{:?}",
        look.problems
    );
    assert!(
        look.problems
            .iter()
            .any(|x| x.contains("fokk") && x.contains("damaged")),
        "{:?}",
        look.problems
    );
    let o = savefile::open(&p).expect("rebuilt");
    assert_eq!(o.from, savefile::JOURNAL);
    assert_eq!(o.world.state_hash(), w.state_hash());
    assert!(
        !o.message("village.ecsave").contains("newer"),
        "{}",
        o.message("village.ecsave")
    );
    std::fs::remove_dir_all(&d).ok();
}

/// Review 5: a dry run and a real migration say the same of a save with
/// no envelope.
#[test]
fn a_dry_run_and_a_migration_agree_on_a_save_without_an_envelope() {
    let d = dir("bare");
    let p = d.join("old.ecsave");
    let w = street();
    std::fs::write(&p, w.save_string()).unwrap();
    let dry = savefile::migrate(&p, true, BUILD, 1).unwrap();
    assert!(dry.converted, "{:?}", dry.notes);
    assert!(
        dry.notes.iter().any(|n| n.contains("envelope")),
        "{:?}",
        dry.notes
    );
    let real = savefile::migrate(&p, false, BUILD, 1).unwrap();
    assert_eq!(real.notes, dry.notes);
    assert!(savefile::pre_migration_path(&p).exists());
    let again = savefile::migrate(&p, true, BUILD, 2).unwrap();
    assert!(
        !again.converted && again.notes.is_empty(),
        "{:?}",
        again.notes
    );
    std::fs::remove_dir_all(&d).ok();
}

/// Review 8: `recover` leaves diagnostics to share even when nothing
/// could be opened.
#[test]
fn recover_leaves_diagnostics_even_when_nothing_opens() {
    let d = dir("recoverfail");
    let p = d.join("village.ecsave");
    let w = street();
    savefile::write_save(&w, &p, BUILD, 1).unwrap();
    std::fs::write(&p, damage_part(&damage_part(&read(&p), "folk"), "journal")).unwrap();
    let r = savefile::recover_file(&p, BUILD, 2);
    assert!(r.is_err(), "{r:?}");
    let diag = d.join("village.ecsave.diagnostics.md");
    assert!(diag.exists());
    assert!(read(&diag).contains("could not be opened"));
    std::fs::remove_dir_all(&d).ok();
}
