//! Section 71 (T-18 at G5, SYS-17): the player's settings and moving keys.
//!
//! The settings are the player's, not the village's: they live in a file of
//! their own beside the saves (`settings.ecprefs`, or the file EC_SETTINGS
//! names), never in a save, and every game started reads them. The file is
//! plain text, one setting a line, so it can be read and mended by hand:
//!
//! ```text
//! ECPREFS 1
//! text larger
//! reduced_motion on
//! steady_lights off
//! collisions standard
//! high_contrast off
//! captions on
//! key KeyT KeyR
//! key KeyR KeyT
//! ```
//!
//! A key's job moves by swapping: "put R's job on T" makes T do what R did
//! and R what T did, so every job keeps exactly one key and no key does
//! two. The game's own code keeps asking for the keys it always did (R is
//! the road tool); just after the keyboard is read, each key pressed is
//! turned into the key whose job it now does, and just before the next
//! read it is turned back, so the keyboard's own record never sees a swap
//! and no key can stick. Esc and the Shift, Ctrl, Alt and Cmd keys keep
//! their jobs, and the settings panel reads the keyboard itself, so a key
//! moved badly can always be put back.

use bevy::input::ButtonInput;
use bevy::prelude::KeyCode;
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

pub const HEADER: &str = "ECPREFS 1";
pub const FILE_NAME: &str = "settings.ecprefs";

/// Every key whose job can be moved: the key, its name in the file, and
/// its name on screen.
pub const KEYS: &[(KeyCode, &str, &str)] = &[
    (KeyCode::KeyA, "KeyA", "A"),
    (KeyCode::KeyB, "KeyB", "B"),
    (KeyCode::KeyC, "KeyC", "C"),
    (KeyCode::KeyD, "KeyD", "D"),
    (KeyCode::KeyE, "KeyE", "E"),
    (KeyCode::KeyF, "KeyF", "F"),
    (KeyCode::KeyG, "KeyG", "G"),
    (KeyCode::KeyH, "KeyH", "H"),
    (KeyCode::KeyI, "KeyI", "I"),
    (KeyCode::KeyJ, "KeyJ", "J"),
    (KeyCode::KeyK, "KeyK", "K"),
    (KeyCode::KeyL, "KeyL", "L"),
    (KeyCode::KeyM, "KeyM", "M"),
    (KeyCode::KeyN, "KeyN", "N"),
    (KeyCode::KeyO, "KeyO", "O"),
    (KeyCode::KeyP, "KeyP", "P"),
    (KeyCode::KeyQ, "KeyQ", "Q"),
    (KeyCode::KeyR, "KeyR", "R"),
    (KeyCode::KeyS, "KeyS", "S"),
    (KeyCode::KeyT, "KeyT", "T"),
    (KeyCode::KeyU, "KeyU", "U"),
    (KeyCode::KeyV, "KeyV", "V"),
    (KeyCode::KeyW, "KeyW", "W"),
    (KeyCode::KeyX, "KeyX", "X"),
    (KeyCode::KeyY, "KeyY", "Y"),
    (KeyCode::KeyZ, "KeyZ", "Z"),
    (KeyCode::Digit0, "Digit0", "0"),
    (KeyCode::Digit1, "Digit1", "1"),
    (KeyCode::Digit2, "Digit2", "2"),
    (KeyCode::Digit3, "Digit3", "3"),
    (KeyCode::Digit4, "Digit4", "4"),
    (KeyCode::Digit5, "Digit5", "5"),
    (KeyCode::Digit6, "Digit6", "6"),
    (KeyCode::Digit7, "Digit7", "7"),
    (KeyCode::Digit8, "Digit8", "8"),
    (KeyCode::Digit9, "Digit9", "9"),
    (KeyCode::F1, "F1", "F1"),
    (KeyCode::F2, "F2", "F2"),
    (KeyCode::F3, "F3", "F3"),
    (KeyCode::F4, "F4", "F4"),
    (KeyCode::F5, "F5", "F5"),
    (KeyCode::F6, "F6", "F6"),
    (KeyCode::F7, "F7", "F7"),
    (KeyCode::F8, "F8", "F8"),
    (KeyCode::F9, "F9", "F9"),
    (KeyCode::F10, "F10", "F10"),
    (KeyCode::F11, "F11", "F11"),
    (KeyCode::F12, "F12", "F12"),
    (KeyCode::Space, "Space", "Space"),
    (KeyCode::Tab, "Tab", "Tab"),
    (KeyCode::Enter, "Enter", "Enter"),
    (KeyCode::Backspace, "Backspace", "Backspace"),
    (KeyCode::Backquote, "Backquote", "`"),
    (KeyCode::Minus, "Minus", "-"),
    (KeyCode::Equal, "Equal", "="),
    (KeyCode::BracketLeft, "BracketLeft", "["),
    (KeyCode::BracketRight, "BracketRight", "]"),
    (KeyCode::Backslash, "Backslash", "Backslash"),
    (KeyCode::Semicolon, "Semicolon", ";"),
    (KeyCode::Quote, "Quote", "'"),
    (KeyCode::Comma, "Comma", ","),
    (KeyCode::Period, "Period", "."),
    (KeyCode::Slash, "Slash", "/"),
    (KeyCode::ArrowUp, "ArrowUp", "Up"),
    (KeyCode::ArrowDown, "ArrowDown", "Down"),
    (KeyCode::ArrowLeft, "ArrowLeft", "Left"),
    (KeyCode::ArrowRight, "ArrowRight", "Right"),
    (KeyCode::PageUp, "PageUp", "PageUp"),
    (KeyCode::PageDown, "PageDown", "PageDown"),
    (KeyCode::Home, "Home", "Home"),
    (KeyCode::End, "End", "End"),
    (KeyCode::Insert, "Insert", "Insert"),
    (KeyCode::Delete, "Delete", "Delete"),
];

/// A key's name on screen ("R", "F4", "[") or None if its job cannot move.
pub fn shown(k: KeyCode) -> Option<&'static str> {
    KEYS.iter().find(|x| x.0 == k).map(|x| x.2)
}

fn file_name(k: KeyCode) -> Option<&'static str> {
    KEYS.iter().find(|x| x.0 == k).map(|x| x.1)
}

fn from_file_name(s: &str) -> Option<KeyCode> {
    KEYS.iter().find(|x| x.1 == s).map(|x| x.0)
}

/// Can this key's job move (and another's move onto it)?
pub fn movable(k: KeyCode) -> bool {
    shown(k).is_some()
}

/// Which job each key does: for each key pressed, the key the game's code
/// asks for. Only keys whose jobs moved are kept; it is always a swap of
/// whole jobs (a permutation), so every job has exactly one key.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyMap {
    to: BTreeMap<KeyCode, KeyCode>,
}

impl KeyMap {
    /// The key whose job pressing `k` does.
    pub fn job_of(&self, k: KeyCode) -> KeyCode {
        *self.to.get(&k).unwrap_or(&k)
    }

    /// The key to press for the job `job` (the reverse of `job_of`).
    pub fn key_for(&self, job: KeyCode) -> KeyCode {
        self.to
            .iter()
            .find(|(_, j)| **j == job)
            .map(|(k, _)| *k)
            .unwrap_or(job)
    }

    pub fn is_identity(&self) -> bool {
        self.to.is_empty()
    }

    fn set(&mut self, k: KeyCode, job: KeyCode) {
        if k == job {
            self.to.remove(&k);
        } else {
            self.to.insert(k, job);
        }
    }

    /// Puts the job key `from` does onto key `onto`; `onto`'s job goes to
    /// `from`. Refused for Esc and the modifier keys.
    pub fn move_job(&mut self, from: KeyCode, onto: KeyCode) -> Result<String, String> {
        let (Some(f), Some(o)) = (shown(from), shown(onto)) else {
            return Err("Esc, Shift, Ctrl, Alt and Cmd keep their own jobs".into());
        };
        if from == onto {
            return Ok("Nothing moved".into());
        }
        let (a, b) = (self.job_of(from), self.job_of(onto));
        self.set(onto, a);
        self.set(from, b);
        Ok(format!(
            "{o} now does what {} did{}",
            shown(a).unwrap_or(f),
            if self.job_of(from) == from {
                format!(", and {f} its own job again")
            } else {
                format!(", and {f} what {} did", shown(b).unwrap_or(o))
            }
        ))
    }

    /// Each moved key and the job it does: (key, job), in key order.
    pub fn pairs(&self) -> impl Iterator<Item = (KeyCode, KeyCode)> + '_ {
        self.to.iter().map(|(k, j)| (*k, *j))
    }

    /// From the file's pairs: refused unless every job keeps exactly one key.
    pub fn from_pairs(pairs: &[(KeyCode, KeyCode)]) -> Result<KeyMap, String> {
        let mut m = KeyMap::default();
        for (k, j) in pairs {
            if m.to.contains_key(k) || pairs.iter().filter(|p| p.0 == *k).count() > 1 {
                return Err(format!("{} is given two jobs", shown(*k).unwrap_or("?")));
            }
            m.set(*k, *j);
        }
        let mut keys: Vec<KeyCode> = m.to.keys().copied().collect();
        let mut jobs: Vec<KeyCode> = m.to.values().copied().collect();
        keys.sort();
        jobs.sort();
        if keys != jobs {
            return Err("some job would have no key, or two".into());
        }
        Ok(m)
    }

    /// In words, for the help and the settings panel: "T does what R did".
    pub fn lines(&self) -> Vec<String> {
        self.pairs()
            .map(|(k, j)| {
                format!(
                    "{} does what {} did",
                    shown(k).unwrap_or("?"),
                    shown(j).unwrap_or("?")
                )
            })
            .collect()
    }
}

/// Rewrites what the keyboard holds through `f`, keeping which keys are
/// held, just pressed and just released (each moved with its key). Nothing
/// is touched when `f` moves none of them.
pub fn permute(input: &mut ButtonInput<KeyCode>, f: impl Fn(KeyCode) -> KeyCode) {
    let pressed: Vec<KeyCode> = input.get_pressed().copied().collect();
    let just_p: Vec<KeyCode> = input.get_just_pressed().copied().collect();
    let just_r: Vec<KeyCode> = input.get_just_released().copied().collect();
    if pressed
        .iter()
        .chain(&just_p)
        .chain(&just_r)
        .all(|k| f(*k) == *k)
    {
        return;
    }
    input.reset_all();
    for k in &just_r {
        let m = f(*k);
        input.press(m);
        input.release(m);
    }
    for k in &pressed {
        input.press(f(*k));
    }
    let keep: Vec<KeyCode> = just_p.iter().map(|k| f(*k)).collect();
    let now: Vec<KeyCode> = input.get_just_pressed().copied().collect();
    for k in now {
        if !keep.contains(&k) {
            input.clear_just_pressed(k);
        }
    }
}

pub const TEXT_LABELS: [&str; 3] = ["normal", "larger", "largest"];

/// The player's settings.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prefs {
    /// 0 normal, 1 larger, 2 largest (Ctrl+F4).
    pub text: usize,
    /// The camera holds still and cuts; rain, rings and water stand still.
    pub reduced_motion: bool,
    /// Blue lights shine steadily instead of flashing.
    pub steady_lights: bool,
    /// Collisions shown gently (Ctrl+F6).
    pub gentle: bool,
    /// Opaque panels with a border, and heavier lines in the world.
    pub high_contrast: bool,
    /// Captions for what would be heard.
    pub captions: bool,
    pub keys: KeyMap,
}

impl Default for Prefs {
    fn default() -> Self {
        Prefs {
            text: 0,
            reduced_motion: false,
            steady_lights: false,
            gentle: false,
            high_contrast: false,
            // The game has no sound yet: the captions are the only way to
            // know a siren is coming, so they start on.
            captions: true,
            keys: KeyMap::default(),
        }
    }
}

fn on_off(b: bool) -> &'static str {
    if b {
        "on"
    } else {
        "off"
    }
}

impl Prefs {
    /// The file's text.
    pub fn write(&self) -> String {
        let mut s = format!(
            "{HEADER}\n# English Countryside settings (Ctrl+, in the game). One setting a line.\n"
        );
        s.push_str(&format!("text {}\n", TEXT_LABELS[self.text % 3]));
        s.push_str(&format!("reduced_motion {}\n", on_off(self.reduced_motion)));
        s.push_str(&format!("steady_lights {}\n", on_off(self.steady_lights)));
        s.push_str(&format!(
            "collisions {}\n",
            if self.gentle { "gentle" } else { "standard" }
        ));
        s.push_str(&format!("high_contrast {}\n", on_off(self.high_contrast)));
        s.push_str(&format!("captions {}\n", on_off(self.captions)));
        for (k, j) in self.keys.pairs() {
            s.push_str(&format!(
                "key {} {}\n",
                file_name(k).unwrap_or("?"),
                file_name(j).unwrap_or("?")
            ));
        }
        s
    }

    /// Reads the file's text: the settings, and what could not be read
    /// (each such setting keeps its default). A file without the header,
    /// or from a newer game, is not read at all.
    pub fn parse(text: &str) -> Result<(Prefs, Vec<String>), String> {
        let mut lines = text
            .lines()
            .map(|l| l.split('#').next().unwrap_or("").trim())
            .filter(|l| !l.is_empty());
        match lines.next() {
            Some(HEADER) => {}
            Some(h) if h.starts_with("ECPREFS ") => {
                return Err(format!("made by a newer game ({h})"));
            }
            _ => return Err("not a settings file".into()),
        }
        let mut p = Prefs::default();
        let mut notes = Vec::new();
        let mut pairs = Vec::new();
        for l in lines {
            let mut it = l.split_whitespace();
            let name = it.next().unwrap_or("");
            let vals: Vec<&str> = it.collect();
            let one = vals.first().copied().unwrap_or("");
            let mut flag = |b: &mut bool, name: &str| match (one, vals.len()) {
                ("on", 1) => *b = true,
                ("off", 1) => *b = false,
                _ => notes.push(format!("{name}: `{}` is not on or off", vals.join(" "))),
            };
            match name {
                "text" => match TEXT_LABELS.iter().position(|x| *x == one) {
                    Some(i) if vals.len() == 1 => p.text = i,
                    _ => notes.push(format!("text: `{}` is not a size", vals.join(" "))),
                },
                "reduced_motion" => flag(&mut p.reduced_motion, name),
                "steady_lights" => flag(&mut p.steady_lights, name),
                "high_contrast" => flag(&mut p.high_contrast, name),
                "captions" => flag(&mut p.captions, name),
                "collisions" => match (one, vals.len()) {
                    ("standard", 1) => p.gentle = false,
                    ("gentle", 1) => p.gentle = true,
                    _ => notes.push(format!(
                        "collisions: `{}` is not standard or gentle",
                        vals.join(" ")
                    )),
                },
                "key" => match (
                    vals.first().and_then(|v| from_file_name(v)),
                    vals.get(1).and_then(|v| from_file_name(v)),
                    vals.len(),
                ) {
                    (Some(k), Some(j), 2) => pairs.push((k, j)),
                    _ => notes.push(format!("key: `{}` is not two keys", vals.join(" "))),
                },
                other => notes.push(format!("`{other}` is not a setting")),
            }
        }
        match KeyMap::from_pairs(&pairs) {
            Ok(m) => p.keys = m,
            Err(e) => notes.push(format!("keys: {e}; every key does its own job")),
        }
        Ok((p, notes))
    }
}

/// Where the settings are kept: EC_SETTINGS, else beside the saves.
pub fn path(out_dir: &Path) -> PathBuf {
    std::env::var("EC_SETTINGS")
        .map(PathBuf::from)
        .unwrap_or_else(|_| out_dir.join(FILE_NAME))
}

/// The settings at `path` (the defaults if there is no file yet), and what
/// to tell the player. A file that cannot be read is kept as
/// `<name>.unreadable` before anything is written over it.
pub fn load(path: &Path) -> (Prefs, Vec<String>) {
    let text = match std::fs::read(path) {
        Ok(b) => String::from_utf8_lossy(&b).into_owned(),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return (Prefs::default(), Vec::new());
        }
        Err(e) => {
            return (
                Prefs::default(),
                vec![format!(
                    "Settings not read ({e}): the usual settings are used"
                )],
            );
        }
    };
    match Prefs::parse(&text) {
        Ok((p, notes)) => (
            p,
            notes
                .into_iter()
                .map(|n| format!("Settings: {n} (left as usual)"))
                .collect(),
        ),
        Err(e) => {
            let mut keep = path.as_os_str().to_owned();
            keep.push(".unreadable");
            let keep = PathBuf::from(keep);
            let kept = std::fs::copy(path, &keep).is_ok();
            (
                Prefs::default(),
                vec![format!(
                    "Settings not read: {e}; the usual settings are used{}",
                    if kept {
                        format!(" (the file is kept as {})", keep.display())
                    } else {
                        String::new()
                    }
                )],
            )
        }
    }
}

/// Writes the settings whole: to a file beside it, read back, then moved
/// over the old one, so a failed write never leaves half a file.
pub fn save(p: &Prefs, path: &Path) -> Result<(), String> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    let mut tmp = path.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    let text = p.write();
    std::fs::write(&tmp, &text).map_err(|e| format!("{}: {e}", tmp.display()))?;
    let back = std::fs::read_to_string(&tmp).map_err(|e| format!("{}: {e}", tmp.display()))?;
    if back != text {
        let _ = std::fs::remove_file(&tmp);
        return Err(format!("{}: read back differs", tmp.display()));
    }
    std::fs::rename(&tmp, path).map_err(|e| format!("{}: {e}", path.display()))
}

/// QA only: settings for a picture, from the environment, over the file's:
/// EC_TEXT=0..2, EC_PRESENT=gentle, EC_MOTION=1, EC_STEADY=1,
/// EC_CONTRAST=1, EC_CAPTIONS=0|1, EC_KEYS=KeyR:KeyT,F5:F6 (each moves the
/// first key's job onto the second).
pub fn qa(p: &mut Prefs) {
    let var = |n: &str| std::env::var(n).ok();
    if let Some(t) = var("EC_TEXT").and_then(|x| x.parse::<usize>().ok()) {
        p.text = t % 3;
    }
    if let Some(x) = var("EC_PRESENT") {
        p.gentle = x == "gentle";
    }
    let flag = |n: &str| var(n).map(|x| x != "0");
    if let Some(b) = flag("EC_MOTION") {
        p.reduced_motion = b;
    }
    if let Some(b) = flag("EC_STEADY") {
        p.steady_lights = b;
    }
    if let Some(b) = flag("EC_CONTRAST") {
        p.high_contrast = b;
    }
    if let Some(b) = flag("EC_CAPTIONS") {
        p.captions = b;
    }
    if let Some(keys) = var("EC_KEYS") {
        for pair in keys.split(',') {
            if let Some((a, b)) = pair.split_once(':') {
                if let (Some(a), Some(b)) = (from_file_name(a), from_file_name(b)) {
                    let _ = p.keys.move_job(a, b);
                }
            }
        }
    }
}

/// The settings while the game runs.
#[derive(bevy::prelude::Resource, Debug)]
pub struct Settings {
    pub prefs: Prefs,
    /// As last written (or read): a change from this is written.
    pub saved: Prefs,
    pub path: PathBuf,
    /// The settings panel, while open.
    pub panel: Option<Panel>,
    /// Was the game paused when the panel opened (it pauses while open).
    pub was_paused: bool,
    /// Shift held, while the panel reads the keyboard itself.
    pub shift: bool,
    /// The settings that last failed to be written, and why (said once;
    /// not tried again until they change).
    pub failed: Option<(Prefs, String)>,
}

impl Settings {
    pub fn new(prefs: Prefs, path: PathBuf) -> Settings {
        Settings {
            saved: prefs.clone(),
            prefs,
            path,
            panel: None,
            was_paused: false,
            shift: false,
            failed: None,
        }
    }

    /// Writes the settings if they changed; what to say if that failed.
    pub fn keep(&mut self) -> Option<String> {
        if self.prefs == self.saved || self.failed.as_ref().is_some_and(|f| f.0 == self.prefs) {
            return None;
        }
        match save(&self.prefs, &self.path) {
            Ok(()) => {
                self.saved = self.prefs.clone();
                self.failed = None;
                None
            }
            Err(e) => {
                self.failed = Some((self.prefs.clone(), e.clone()));
                Some(format!("Settings not kept: {e}"))
            }
        }
    }
}

/// The settings panel's lines, in focus order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    TextSize,
    ReducedMotion,
    SteadyLights,
    Collisions,
    HighContrast,
    Captions,
    MoveKey,
    KeysBack,
    Close,
}

pub const ITEMS: [Item; 9] = [
    Item::TextSize,
    Item::ReducedMotion,
    Item::SteadyLights,
    Item::Collisions,
    Item::HighContrast,
    Item::Captions,
    Item::MoveKey,
    Item::KeysBack,
    Item::Close,
];

/// Moving a key's job: waiting for the key whose job moves, then for the
/// key it moves onto.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Capture {
    #[default]
    No,
    From,
    Onto(KeyCode),
}

/// What a key pressed in the panel did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    Nothing,
    /// Something to say; no setting changed.
    Said(String),
    /// A setting changed.
    Changed(String),
    Close,
}

/// The settings panel (Ctrl+, or Cmd+,): the keyboard alone works it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Panel {
    pub focus: usize,
    pub capture: Capture,
    /// The last thing said, shown under the lines.
    pub said: String,
}

impl Panel {
    pub fn item(&self) -> Item {
        ITEMS[self.focus % ITEMS.len()]
    }

    /// A key pressed (the key itself, never moved) while the panel is open.
    pub fn key(&mut self, p: &mut Prefs, k: KeyCode, shift: bool) -> Outcome {
        let out = self.key_inner(p, k, shift);
        match &out {
            Outcome::Said(s) | Outcome::Changed(s) => self.said = s.clone(),
            _ => {}
        }
        out
    }

    fn key_inner(&mut self, p: &mut Prefs, k: KeyCode, shift: bool) -> Outcome {
        let n = ITEMS.len();
        match self.capture {
            Capture::From => {
                if k == KeyCode::Escape {
                    self.capture = Capture::No;
                    return Outcome::Said("Nothing moved".into());
                }
                return match shown(k) {
                    Some(name) => {
                        self.capture = Capture::Onto(k);
                        Outcome::Said(format!(
                            "Now press the key to put {name}'s job on (Esc: stop)"
                        ))
                    }
                    None => Outcome::Said(
                        "Esc, Shift, Ctrl, Alt and Cmd keep their own jobs: press another key"
                            .into(),
                    ),
                };
            }
            Capture::Onto(from) => {
                if k == KeyCode::Escape {
                    self.capture = Capture::No;
                    return Outcome::Said("Nothing moved".into());
                }
                if !movable(k) {
                    return Outcome::Said(
                        "Esc, Shift, Ctrl, Alt and Cmd keep their own jobs: press another key"
                            .into(),
                    );
                }
                self.capture = Capture::No;
                if k == from {
                    return Outcome::Said("Nothing moved".into());
                }
                return match p.keys.move_job(from, k) {
                    Ok(m) => Outcome::Changed(m),
                    Err(e) => Outcome::Said(e),
                };
            }
            Capture::No => {}
        }
        let back = k == KeyCode::ArrowUp || (k == KeyCode::Tab && shift);
        let on = k == KeyCode::ArrowDown || (k == KeyCode::Tab && !shift);
        if back {
            self.focus = (self.focus + n - 1) % n;
            return Outcome::Nothing;
        }
        if on {
            self.focus = (self.focus + 1) % n;
            return Outcome::Nothing;
        }
        if k == KeyCode::Escape {
            return Outcome::Close;
        }
        let left = k == KeyCode::ArrowLeft;
        let right = k == KeyCode::ArrowRight;
        let act = matches!(k, KeyCode::Enter | KeyCode::NumpadEnter | KeyCode::Space);
        if !(act || left || right) {
            return Outcome::Nothing;
        }
        let toggle = |b: &mut bool, what: &str| {
            *b = !*b;
            Outcome::Changed(format!("{what}: {}", on_off(*b)))
        };
        match self.item() {
            Item::TextSize => {
                p.text = if left {
                    (p.text + 2) % 3
                } else {
                    (p.text + 1) % 3
                };
                Outcome::Changed(format!("Text size: {}", TEXT_LABELS[p.text]))
            }
            Item::ReducedMotion => toggle(&mut p.reduced_motion, "Reduced motion"),
            Item::SteadyLights => toggle(&mut p.steady_lights, "Steady lights"),
            Item::Collisions => {
                p.gentle = !p.gentle;
                Outcome::Changed(format!(
                    "Collisions shown: {}",
                    if p.gentle { "gentle" } else { "standard" }
                ))
            }
            Item::HighContrast => toggle(&mut p.high_contrast, "High contrast"),
            Item::Captions => toggle(&mut p.captions, "Captions for sounds"),
            Item::MoveKey if act => {
                self.capture = Capture::From;
                Outcome::Said("Press the key whose job you want to move (Esc: stop)".into())
            }
            Item::KeysBack if act => {
                if p.keys.is_identity() {
                    Outcome::Said("Every key already does its own job".into())
                } else {
                    p.keys = KeyMap::default();
                    Outcome::Changed("Every key does its own job again".into())
                }
            }
            Item::Close if act => Outcome::Close,
            _ => Outcome::Nothing,
        }
    }

    /// The panel's text: one line a setting, the chosen one marked.
    pub fn text(&self, p: &Prefs, file: &Path) -> String {
        let mut s = String::from(
            "SETTINGS (kept for every game)\nUp/Down or Tab: choose   Enter: change   Left/Right: text size   Esc: close\n\n",
        );
        for (i, it) in ITEMS.iter().enumerate() {
            let line = match it {
                Item::TextSize => format!("Text size: {}", TEXT_LABELS[p.text % 3]),
                Item::ReducedMotion => format!(
                    "Reduced motion (camera cuts; rain and water still): {}",
                    on_off(p.reduced_motion)
                ),
                Item::SteadyLights => format!(
                    "Steady lights (blue lights do not flash): {}",
                    on_off(p.steady_lights)
                ),
                Item::Collisions => format!(
                    "Collisions shown: {}",
                    if p.gentle {
                        "gentle (no falls; a blanket)"
                    } else {
                        "standard"
                    }
                ),
                Item::HighContrast => format!(
                    "High contrast (solid panels, heavier lines): {}",
                    on_off(p.high_contrast)
                ),
                Item::Captions => format!("Captions for sounds: {}", on_off(p.captions)),
                Item::MoveKey => "Move a key's job to another key".into(),
                Item::KeysBack => "Put every key back".into(),
                Item::Close => "Close".into(),
            };
            let chosen = i == self.focus % ITEMS.len();
            s.push_str(&format!(
                "{} {line}{}\n",
                if chosen { ">>" } else { "  " },
                if chosen { "  <<" } else { "" }
            ));
        }
        let moved = p.keys.lines();
        s.push_str(&format!(
            "\nKeys moved: {}\n",
            if moved.is_empty() {
                "none".to_string()
            } else {
                moved.join("; ")
            }
        ));
        match self.capture {
            Capture::From => {
                s.push_str("\n** Press the key whose job you want to move (Esc: stop) **\n")
            }
            Capture::Onto(k) => s.push_str(&format!(
                "\n** Now press the key to put {}'s job on (Esc: stop) **\n",
                shown(k).unwrap_or("?")
            )),
            Capture::No => {
                if !self.said.is_empty() {
                    s.push_str(&format!("\n{}\n", self.said));
                }
            }
        }
        s.push_str(&format!("\nKept in {}\n", file.display()));
        s
    }
}

/// The help panel's first lines: how to open the settings, and every key
/// whose job has moved (the rest of the help names keys by their jobs).
pub fn help_head(keys: &KeyMap) -> String {
    let mut s = String::from(
        "Ctrl+, (Cmd+, on a Mac) settings:\n  text size, motion, lights,\n  contrast, captions, keys\n",
    );
    let lines = keys.lines();
    if !lines.is_empty() {
        s.push_str("KEYS MOVED (below, each key is\n  named by its usual job):\n");
        for l in lines {
            s.push_str(&format!("  {l}\n"));
        }
    }
    s.push('\n');
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ec_settings_{}_{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn settings_round_trip_through_their_own_file() {
        let d = tmp("round");
        let f = d.join(FILE_NAME);
        // No file yet: the usual settings, nothing to say.
        assert_eq!(load(&f), (Prefs::default(), vec![]));
        let mut p = Prefs {
            text: 2,
            reduced_motion: true,
            steady_lights: true,
            gentle: true,
            high_contrast: true,
            captions: false,
            keys: KeyMap::default(),
        };
        p.keys.move_job(KeyCode::KeyR, KeyCode::KeyT).unwrap();
        save(&p, &f).unwrap();
        assert!(!d.join(format!("{FILE_NAME}.tmp")).exists());
        let text = std::fs::read_to_string(&f).unwrap();
        assert!(text.starts_with("ECPREFS 1\n"), "{text}");
        assert!(text.contains("key KeyT KeyR\n"), "{text}");
        assert_eq!(load(&f), (p.clone(), vec![]));
        // Written again unchanged: the same bytes.
        save(&p, &f).unwrap();
        assert_eq!(std::fs::read_to_string(&f).unwrap(), text);
    }

    #[test]
    fn a_bad_line_keeps_its_default_and_says_so() {
        let (p, notes) = Prefs::parse(
            "ECPREFS 1\ntext huge\nreduced_motion on\ncaptions maybe\nvolume 11\nkey KeyQ\n",
        )
        .unwrap();
        assert_eq!(p.text, 0);
        assert!(p.reduced_motion);
        assert!(p.captions, "captions keep their default (on)");
        assert_eq!(notes.len(), 4, "{notes:?}");
        assert!(notes.iter().any(|n| n.contains("volume")), "{notes:?}");
    }

    #[test]
    fn keys_that_would_leave_a_job_without_a_key_are_not_used() {
        // T does R's job, but nothing does T's: refused whole.
        let (p, notes) = Prefs::parse("ECPREFS 1\nkey KeyT KeyR\nhigh_contrast on\n").unwrap();
        assert!(p.keys.is_identity());
        assert!(p.high_contrast, "the other settings are still read");
        assert!(notes[0].contains("every key does its own job"), "{notes:?}");
        // One key given two jobs.
        let (p, notes) =
            Prefs::parse("ECPREFS 1\nkey KeyT KeyR\nkey KeyT KeyY\nkey KeyR KeyT\n").unwrap();
        assert!(p.keys.is_identity());
        assert!(notes[0].contains("two jobs"), "{notes:?}");
    }

    #[test]
    fn an_unreadable_file_is_kept_aside_and_the_usual_settings_used() {
        let d = tmp("bad");
        let f = d.join(FILE_NAME);
        std::fs::write(&f, "hello\n").unwrap();
        let (p, notes) = load(&f);
        assert_eq!(p, Prefs::default());
        assert!(notes[0].contains("not a settings file"), "{notes:?}");
        assert_eq!(
            std::fs::read_to_string(d.join(format!("{FILE_NAME}.unreadable"))).unwrap(),
            "hello\n"
        );
        // A newer game's file is not read either.
        std::fs::write(&f, "ECPREFS 2\ntext largest\n").unwrap();
        let (p, notes) = load(&f);
        assert_eq!(p.text, 0);
        assert!(notes[0].contains("newer game"), "{notes:?}");
    }

    #[test]
    fn moving_a_job_swaps_two_keys_and_can_be_undone() {
        let mut m = KeyMap::default();
        let said = m.move_job(KeyCode::KeyR, KeyCode::KeyT).unwrap();
        assert_eq!(said, "T now does what R did, and R what T did");
        assert_eq!(m.job_of(KeyCode::KeyT), KeyCode::KeyR);
        assert_eq!(m.job_of(KeyCode::KeyR), KeyCode::KeyT);
        assert_eq!(m.key_for(KeyCode::KeyR), KeyCode::KeyT);
        assert_eq!(m.job_of(KeyCode::KeyQ), KeyCode::KeyQ);
        // Now move the job on R (T's) to Y: T keeps R's job, R takes Y's.
        m.move_job(KeyCode::KeyR, KeyCode::KeyY).unwrap();
        assert_eq!(m.job_of(KeyCode::KeyY), KeyCode::KeyT);
        assert_eq!(m.job_of(KeyCode::KeyR), KeyCode::KeyY);
        assert_eq!(m.job_of(KeyCode::KeyT), KeyCode::KeyR);
        // Always a permutation: every job exactly one key.
        let jobs: Vec<KeyCode> = KEYS.iter().map(|k| m.job_of(k.0)).collect();
        for k in KEYS {
            assert_eq!(jobs.iter().filter(|j| **j == k.0).count(), 1);
            assert_eq!(m.job_of(m.key_for(k.0)), k.0);
        }
        // Undone in reverse: identity again.
        m.move_job(KeyCode::KeyR, KeyCode::KeyY).unwrap();
        m.move_job(KeyCode::KeyR, KeyCode::KeyT).unwrap();
        assert!(m.is_identity(), "{m:?}");
        // Esc and the modifiers keep their jobs.
        assert!(m.move_job(KeyCode::Escape, KeyCode::KeyA).is_err());
        assert!(m.move_job(KeyCode::KeyA, KeyCode::ShiftLeft).is_err());
        assert!(m.move_job(KeyCode::KeyA, KeyCode::SuperLeft).is_err());
        assert!(m.is_identity());
    }

    #[test]
    fn the_keyboard_record_moves_whole_and_back() {
        let mut m = KeyMap::default();
        m.move_job(KeyCode::KeyR, KeyCode::KeyT).unwrap();
        let mut k = ButtonInput::<KeyCode>::default();
        k.press(KeyCode::KeyT);
        k.press(KeyCode::ShiftLeft);
        k.clear(); // a new frame: T and Shift held
        k.press(KeyCode::KeyA);
        k.release(KeyCode::KeyA); // A pressed and let go in this frame
        k.press(KeyCode::KeyR); // and R pressed now
        let before = (
            sorted(k.get_pressed()),
            sorted(k.get_just_pressed()),
            sorted(k.get_just_released()),
        );
        permute(&mut k, |x| m.job_of(x));
        // Pressing T asks for R's job; R asks for T's.
        assert!(k.pressed(KeyCode::KeyR) && k.pressed(KeyCode::KeyT));
        assert!(k.just_pressed(KeyCode::KeyT), "physical R now reads as T");
        assert!(
            !k.just_pressed(KeyCode::KeyR),
            "physical T was held, not new"
        );
        assert!(k.just_released(KeyCode::KeyA) && !k.pressed(KeyCode::KeyA));
        assert!(k.pressed(KeyCode::ShiftLeft));
        permute(&mut k, |x| m.key_for(x));
        let after = (
            sorted(k.get_pressed()),
            sorted(k.get_just_pressed()),
            sorted(k.get_just_released()),
        );
        assert_eq!(before, after);
    }

    fn sorted<'a>(i: impl Iterator<Item = &'a KeyCode>) -> Vec<KeyCode> {
        let mut v: Vec<KeyCode> = i.copied().collect();
        v.sort();
        v
    }

    #[test]
    fn the_panel_is_worked_by_keyboard_alone_in_a_fixed_order() {
        let mut p = Prefs::default();
        let mut panel = Panel::default();
        let order: Vec<Item> = (0..ITEMS.len())
            .map(|_| {
                let it = panel.item();
                panel.key(&mut p, KeyCode::Tab, false);
                it
            })
            .collect();
        assert_eq!(order, ITEMS.to_vec());
        assert_eq!(panel.item(), Item::TextSize, "Tab wraps round");
        panel.key(&mut p, KeyCode::Tab, true);
        assert_eq!(panel.item(), Item::Close, "Shift+Tab goes back");
        panel.key(&mut p, KeyCode::ArrowDown, false);
        assert_eq!(panel.item(), Item::TextSize);
        // Left/Right and Enter change the text size.
        assert!(matches!(
            panel.key(&mut p, KeyCode::ArrowLeft, false),
            Outcome::Changed(_)
        ));
        assert_eq!(p.text, 2);
        panel.key(&mut p, KeyCode::Enter, false);
        assert_eq!(p.text, 0);
        // Each switch toggles with Enter or Space.
        for (steps, get) in [
            (1, (|p: &Prefs| p.reduced_motion) as fn(&Prefs) -> bool),
            (1, |p: &Prefs| p.steady_lights),
            (1, |p: &Prefs| p.gentle),
            (1, |p: &Prefs| p.high_contrast),
            (1, |p: &Prefs| !p.captions),
        ] {
            for _ in 0..steps {
                panel.key(&mut p, KeyCode::ArrowDown, false);
            }
            assert!(!get(&p));
            panel.key(&mut p, KeyCode::Space, false);
            assert!(get(&p), "{:?}", panel.item());
        }
        // A key that does nothing in the panel changes nothing.
        let was = p.clone();
        assert_eq!(panel.key(&mut p, KeyCode::KeyR, false), Outcome::Nothing);
        assert_eq!(p, was);
        assert_eq!(panel.key(&mut p, KeyCode::Escape, false), Outcome::Close);
    }

    #[test]
    fn moving_a_key_in_the_panel_asks_for_both_keys() {
        let mut p = Prefs::default();
        let mut panel = Panel {
            focus: ITEMS.iter().position(|i| *i == Item::MoveKey).unwrap(),
            ..Panel::default()
        };
        panel.key(&mut p, KeyCode::Enter, false);
        assert_eq!(panel.capture, Capture::From);
        // While waiting for a key, the panel's own keys are that key.
        panel.key(&mut p, KeyCode::ArrowDown, false);
        assert_eq!(panel.capture, Capture::Onto(KeyCode::ArrowDown));
        assert_eq!(panel.item(), Item::MoveKey, "focus did not move");
        // Esc stops without moving anything.
        panel.key(&mut p, KeyCode::Escape, false);
        assert_eq!(panel.capture, Capture::No);
        assert!(p.keys.is_identity());
        // Shift cannot be given a job.
        panel.key(&mut p, KeyCode::Enter, false);
        panel.key(&mut p, KeyCode::ShiftLeft, false);
        assert_eq!(panel.capture, Capture::From);
        panel.key(&mut p, KeyCode::KeyR, false);
        let out = panel.key(&mut p, KeyCode::KeyT, false);
        assert_eq!(
            out,
            Outcome::Changed("T now does what R did, and R what T did".into())
        );
        assert_eq!(p.keys.job_of(KeyCode::KeyT), KeyCode::KeyR);
        let text = panel.text(&p, Path::new("out/settings.ecprefs"));
        assert!(
            text.contains("Keys moved: R does what T did; T does what R did"),
            "{text}"
        );
        assert!(
            text.contains(">> Move a key's job to another key  <<"),
            "{text}"
        );
        // Put back.
        panel.key(&mut p, KeyCode::ArrowDown, false);
        panel.key(&mut p, KeyCode::Enter, false);
        assert!(p.keys.is_identity());
        // The help names the moved keys while they are moved.
        assert!(!help_head(&p.keys).contains("KEYS MOVED"));
        p.keys.move_job(KeyCode::F5, KeyCode::F6).unwrap();
        assert!(help_head(&p.keys).contains("  F6 does what F5 did\n"));
    }
}
