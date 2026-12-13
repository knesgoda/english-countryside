//! Section 55: the game's saves (T-14 G3, SYS-22). F5 saves, checked
//! before it replaces anything (the replaced save kept as the `.bak`); F9
//! opens it, recovering a damaged save from its own journal or the newest
//! backup; an autosave each game day at 03:00 rotates through three files.
//! When a save had to be recovered, or could not be, a diagnostics report
//! (file names only) is written beside it.

use ec_sim::savefile;
use ec_sim::world::World as SimWorld;
use ec_sim_core::time::{day_of, TICKS_PER_DAY, TICKS_PER_MINUTE};
use std::path::Path;

/// The hour of the day the autosave is written.
pub const AUTOSAVE_HOUR: u64 = 3;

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
pub fn save(w: &SimWorld, path: &Path) -> String {
    savefile::write_save(w, path, &game_build(), now()).unwrap_or_else(|e| e)
}

/// F9: the world opened (recovered if need be) and what to say.
pub fn open(path: &Path) -> (Option<SimWorld>, String) {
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
    match savefile::open(path) {
        Ok(o) => {
            let m = o.message(&name);
            if o.problem.is_some() {
                diag(&m);
            }
            (Some(o.world), m)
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

pub fn autosave(w: &SimWorld, dir: &Path) -> String {
    savefile::autosave(w, dir, &game_build(), now()).unwrap_or_else(|e| e)
}
