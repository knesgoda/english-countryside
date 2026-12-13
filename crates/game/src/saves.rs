//! Section 55: the game's saves (T-14 G3, SYS-22). F5 saves, checked
//! before it replaces anything (the replaced save kept as the `.bak`); F9
//! opens it, recovering a damaged save from its own journal or the newest
//! backup; an autosave each game day at 03:00 rotates through three files.
//! When a save had to be recovered, or could not be, a diagnostics report
//! (file names only) is written beside it.

use ec_sim::savefile::{self, Stamp};
use ec_sim::world::World as SimWorld;
use ec_sim_core::time::{day_of, TICKS_PER_DAY, TICKS_PER_MINUTE};
use ec_sim_core::StateHasher;
use std::path::Path;
use std::time::Duration;

/// The hour of the day the autosave is written.
pub const AUTOSAVE_HOUR: u64 = 3;

/// Rebuilding a damaged save from its journal re-simulates its whole
/// history on the game's thread: past this it stops, and the newest backup
/// of the same game opens instead (`ec_headless recover` has no limit).
pub const REBUILD_LIMIT: Duration = Duration::from_secs(8);

/// A new game's id. Every save and autosave of the game carries it, so a
/// backup is only opened in place of a damaged save of the same game (every
/// blank game starts from the same seed, so the seed cannot tell them apart).
pub fn new_game_id() -> String {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let seen = format!("{nanos} {}", std::process::id());
    format!("{:016x}", StateHasher::of(seen.as_bytes()))
}

fn stamp(game: &str) -> Stamp {
    Stamp {
        created: now(),
        game: Some(game.to_string()),
    }
}

pub fn game_build() -> String {
    format!(
        "ec_game {} ({} {})",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH
    )
}

pub fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// F5: the message to show.
pub fn save(w: &SimWorld, path: &Path, game: &str) -> String {
    savefile::write_save(w, path, &game_build(), stamp(game)).unwrap_or_else(|e| e)
}

/// F9: the world opened (recovered if need be) with its game's id (a new
/// one for a save from before Section 55), and what to say.
pub fn open(path: &Path) -> (Option<(SimWorld, String)>, String) {
    let name = savefile::file_name(path);
    let text = std::fs::read(path)
        .map(|b| String::from_utf8_lossy(&b).into_owned())
        .unwrap_or_default();
    let diag = |outcome: &str| {
        let mut d = path.as_os_str().to_owned();
        d.push(".diagnostics.md");
        let _ = std::fs::write(
            std::path::PathBuf::from(d),
            savefile::diagnostics(&name, &text, outcome),
        );
    };
    match savefile::open_within(path, &savefile::backups_for(path), Some(REBUILD_LIMIT)) {
        Ok(o) => {
            let m = o.message(&name);
            if o.problem.is_some() {
                diag(&m);
            }
            let game = o.game.unwrap_or_else(new_game_id);
            (Some((o.world, game)), m)
        }
        Err(e) => {
            if path.exists() {
                diag(&e);
            }
            (None, format!("Not loaded: {e}"))
        }
    }
}

/// The day to autosave on, if one is due at tick `t` (each day once the
/// clock passes 03:00), given the last day autosaved.
pub fn autosave_due(t: u64, last: Option<u64>) -> Option<u64> {
    let d = day_of(t);
    let past = t % TICKS_PER_DAY >= AUTOSAVE_HOUR * 60 * TICKS_PER_MINUTE;
    (past && last.is_none_or(|l| d > l)).then_some(d)
}

pub fn autosave(w: &SimWorld, dir: &Path, game: &str) -> String {
    savefile::autosave(w, dir, &game_build(), stamp(game)).unwrap_or_else(|e| e)
}
