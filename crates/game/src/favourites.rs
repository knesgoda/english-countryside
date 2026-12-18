//! Favourites and asset collections (register L1: GP-086; Section 86).
//!
//! PRD: "Save, name and retrieve favorite asset groups across sessions;
//! handle missing asset IDs gracefully."
//!
//! A group is a named list of things to build with: building types (by
//! their definition id, packs' included), props and ground paints. Groups
//! are kept in `favourites.ecfav` beside the settings, so they last from
//! one game to the next and from one village to another. An item whose id
//! is not installed now (a pack taken out, a renamed id) stays in the file
//! and in its group, marked missing, and is passed over when taking up the
//! next favourite; it comes back by itself when its pack does.
//!
//! The file is plain text, one line each:
//!
//! ```text
//! ec-favourites 1
//! group Front gardens
//! building ec.cottage
//! prop bench
//! paint gravel
//! ```
//!
//! Lines it does not understand are kept as they are and written back.

use std::path::{Path, PathBuf};

pub const FILE_NAME: &str = "favourites.ecfav";
pub const HEADER: &str = "ec-favourites 1";
/// Most groups, most items in a group, longest name.
pub const MAX_GROUPS: usize = 20;
pub const MAX_ITEMS: usize = 40;
pub const NAME_MAX: usize = 40;

/// One favourite: what kind of thing and its id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    Building(String),
    Prop(String),
    Paint(String),
    /// A line from a later game, kept as it was.
    Other(String),
}

impl Item {
    pub fn line(&self) -> String {
        match self {
            Item::Building(id) => format!("building {id}"),
            Item::Prop(id) => format!("prop {id}"),
            Item::Paint(id) => format!("paint {id}"),
            Item::Other(l) => l.clone(),
        }
    }

    fn parse(l: &str) -> Item {
        match l.split_once(' ') {
            Some(("building", id)) if !id.trim().is_empty() => Item::Building(id.trim().into()),
            Some(("prop", id)) if !id.trim().is_empty() => Item::Prop(id.trim().into()),
            Some(("paint", id)) if !id.trim().is_empty() => Item::Paint(id.trim().into()),
            _ => Item::Other(l.to_string()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    pub name: String,
    pub items: Vec<Item>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Favourites {
    pub groups: Vec<Group>,
}

/// Where the favourites are kept: beside the settings file.
pub fn path(settings: &Path) -> PathBuf {
    settings.with_file_name(FILE_NAME)
}

pub fn clean_name(s: &str) -> String {
    let t: String = s
        .chars()
        .filter(|c| !c.is_control())
        .take(NAME_MAX)
        .collect();
    t.trim().to_string()
}

impl Favourites {
    pub fn parse(text: &str) -> Result<Favourites, String> {
        let mut lines = text.lines();
        match lines.next().map(str::trim) {
            Some(HEADER) => {}
            Some(h) if h.starts_with("ec-favourites ") => {
                return Err(format!("made by a later game ({h}); left as it is"))
            }
            _ => return Err("not a favourites file".into()),
        }
        let mut f = Favourites::default();
        for l in lines {
            let l = l.trim_end();
            if l.trim().is_empty() {
                continue;
            }
            if l == "group" || l.starts_with("group ") {
                let mut name = clean_name(&l["group".len()..]);
                if name.is_empty() {
                    name = format!("Favourites {}", f.groups.len() + 1);
                }
                f.groups.push(Group {
                    name,
                    items: vec![],
                });
            } else if let Some(g) = f.groups.last_mut() {
                g.items.push(Item::parse(l));
            }
        }
        Ok(f)
    }

    pub fn text(&self) -> String {
        let mut s = format!("{HEADER}\n");
        for g in &self.groups {
            s.push_str(&format!("group {}\n", g.name));
            for i in &g.items {
                s.push_str(&i.line());
                s.push('\n');
            }
        }
        s
    }

    /// Read from `p`: none there is an empty list; a damaged or later
    /// file is reported and not written over.
    pub fn load(p: &Path) -> (Favourites, Option<String>, bool) {
        match std::fs::read_to_string(p) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                (Favourites::default(), None, true)
            }
            Err(e) => (
                Favourites::default(),
                Some(format!(
                    "Favourites: could not be read ({e}); left as it is"
                )),
                false,
            ),
            Ok(t) => match Favourites::parse(&t) {
                Ok(f) => (f, None, true),
                Err(e) => (
                    Favourites::default(),
                    Some(format!("Favourites: {e}")),
                    false,
                ),
            },
        }
    }

    pub fn save(&self, p: &Path) -> Result<(), String> {
        if let Some(d) = p.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let tmp = p.with_extension("ecfav.tmp");
        std::fs::write(&tmp, self.text()).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, p).map_err(|e| e.to_string())
    }

    /// Group `g`, made (with a number for a name) if there is none yet.
    pub fn group_mut(&mut self, g: usize) -> Option<&mut Group> {
        while self.groups.len() <= g && self.groups.len() < MAX_GROUPS {
            let n = self.groups.len() + 1;
            self.groups.push(Group {
                name: format!("Favourites {n}"),
                items: vec![],
            });
        }
        self.groups.get_mut(g)
    }

    /// Adds `it` to group `g`, or takes it out if it is there: what was done.
    pub fn toggle(&mut self, g: usize, it: Item) -> Result<bool, String> {
        let grp = self.group_mut(g).ok_or("no room for another group")?;
        if let Some(i) = grp.items.iter().position(|x| *x == it) {
            grp.items.remove(i);
            return Ok(false);
        }
        if grp.items.len() >= MAX_ITEMS {
            return Err(format!("{} is full ({MAX_ITEMS})", grp.name));
        }
        grp.items.push(it);
        Ok(true)
    }

    /// The next item of group `g` after `from` that `ok` can take up (the
    /// missing ones passed over): its place, and how many were passed.
    pub fn next_usable(
        &self,
        g: usize,
        from: Option<usize>,
        ok: impl Fn(&Item) -> bool,
    ) -> Option<(usize, usize)> {
        let items = &self.groups.get(g)?.items;
        let n = items.len();
        let start = from.map_or(0, |i| i + 1);
        let mut passed = 0;
        for k in 0..n {
            let i = (start + k) % n;
            if ok(&items[i]) {
                return Some((i, passed));
            }
            passed += 1;
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_file_reads_back_as_written_keeping_lines_it_does_not_know() {
        let t = "ec-favourites 1\ngroup Front gardens\nbuilding ec.cottage\nprop bench\npaint gravel\nwall flint\n\ngroup Shops\nbuilding pack.tea_room\n";
        let f = Favourites::parse(t).unwrap();
        assert_eq!(f.groups.len(), 2);
        assert_eq!(f.groups[0].items[3], Item::Other("wall flint".into()));
        assert_eq!(f.text(), t.replace("\n\n", "\n"));
        assert!(Favourites::parse("ec-favourites 9\n")
            .unwrap_err()
            .contains("later"));
        assert!(Favourites::parse("hello").is_err());
    }

    #[test]
    fn toggling_adds_then_takes_out_and_groups_are_made_as_needed() {
        let mut f = Favourites::default();
        assert_eq!(f.toggle(1, Item::Prop("bench".into())), Ok(true));
        assert_eq!(f.groups.len(), 2);
        assert_eq!(f.groups[1].name, "Favourites 2");
        assert_eq!(f.toggle(1, Item::Prop("bench".into())), Ok(false));
        assert!(f.groups[1].items.is_empty());
    }

    #[test]
    fn the_next_usable_passes_over_the_missing() {
        let mut f = Favourites::default();
        for id in ["a", "gone", "b"] {
            f.toggle(0, Item::Building(id.into())).unwrap();
        }
        let ok = |i: &Item| *i != Item::Building("gone".into());
        assert_eq!(f.next_usable(0, None, ok), Some((0, 0)));
        assert_eq!(f.next_usable(0, Some(0), ok), Some((2, 1)));
        assert_eq!(f.next_usable(0, Some(2), ok), Some((0, 0)));
        assert_eq!(f.next_usable(0, None, |_| false), None);
    }

    #[test]
    fn a_group_with_no_name_keeps_its_own_items() {
        // Review: "group " lost its space when trimmed and became an item
        // of the group before.
        let t = "ec-favourites 1\ngroup Shops\nbuilding a\ngroup   \nprop bench\n";
        let f = Favourites::parse(t).unwrap();
        assert_eq!(f.groups.len(), 2, "{f:?}");
        assert_eq!(f.groups[1].items, vec![Item::Prop("bench".into())]);
        assert_eq!(f.groups[1].name, "Favourites 2");
        assert_eq!(Favourites::parse(&f.text()).unwrap(), f);
    }

    #[test]
    fn a_file_that_cannot_be_read_is_left_as_it_is() {
        // Review: any read error counted as no file, so a file with a
        // stray Latin-1 byte was written over.
        let dir = std::env::temp_dir().join(format!("ec_fav_bad_{}", std::process::id()));
        let p = path(&dir.join("settings.ecprefs"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(&p, b"ec-favourites 1\ngroup Caf\xe9\n").unwrap();
        let (_, note, writable) = Favourites::load(&p);
        assert!(note.is_some() && !writable);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn saved_and_loaded_across_sessions() {
        let dir = std::env::temp_dir().join(format!("ec_fav_{}", std::process::id()));
        let p = path(&dir.join("settings.ecprefs"));
        let _ = std::fs::remove_file(&p);
        let (f, note, writable) = Favourites::load(&p);
        assert!(f.groups.is_empty() && note.is_none() && writable);
        let mut f = f;
        f.toggle(0, Item::Paint("cobble".into())).unwrap();
        f.save(&p).unwrap();
        let (back, _, _) = Favourites::load(&p);
        assert_eq!(back, f);
        // A damaged file is reported, not written over.
        std::fs::write(&p, "garbage").unwrap();
        let (_, note, writable) = Favourites::load(&p);
        assert!(note.is_some() && !writable);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
