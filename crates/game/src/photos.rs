//! Before-and-after photography (register L1: GP-088; Section 88).
//!
//! PRD: "Save dated views and compare same-location photos; no full
//! historical reconstruction required."
//!
//! A photo is a picture of the game's view without its panels, saved as a
//! PNG in `photos/` beside the saves, with a line in `photos/photos.ecphotos`
//! saying when it was taken (the game's date and time), which village (its
//! seed) and where the camera stood (what it looked at, how far out, which
//! way). Photos taken from the same spot are one "place": Alt+Shift+P goes
//! back to a place, puts the camera where it stood and shows the first
//! photo taken there in a corner, dated, beside the village as it is now;
//! Ctrl+Alt+P then takes another from exactly there. Nothing old is
//! rebuilt: the "before" is the picture.

use std::path::{Path, PathBuf};

pub const DIR: &str = "photos";
pub const INDEX: &str = "photos.ecphotos";
pub const HEADER: &str = "ec-photos 1";

/// Where the camera stood (the aerial camera's own terms).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    /// What it looked at, metres (x east, z south, as the game draws).
    pub focus: (f32, f32),
    pub dist: f32,
    /// Radians (0 looks north).
    pub yaw: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Photo {
    pub id: u32,
    /// The first photo from this spot.
    pub place: u32,
    pub seed: u64,
    pub tick: u64,
    /// The date as the game showed it.
    pub date: String,
    pub view: View,
    /// The picture, in the photos folder.
    pub file: String,
}

impl Photo {
    fn line(&self) -> String {
        format!(
            "photo {} {} {} {} {} {} {} {} {} {}",
            self.id,
            self.place,
            self.seed,
            self.tick,
            self.view.focus.0,
            self.view.focus.1,
            self.view.dist,
            self.view.yaw,
            self.file,
            self.date.replace('\n', " ")
        )
    }

    fn parse(l: &str) -> Option<Photo> {
        let mut it = l.splitn(11, ' ');
        if it.next()? != "photo" {
            return None;
        }
        let mut num = || it.next();
        let id = num()?.parse().ok()?;
        let place = num()?.parse().ok()?;
        let seed = num()?.parse().ok()?;
        let tick = num()?.parse().ok()?;
        let fx: f32 = num()?.parse().ok()?;
        let fz: f32 = num()?.parse().ok()?;
        let dist: f32 = num()?.parse().ok()?;
        let yaw: f32 = num()?.parse().ok()?;
        let file = num()?.to_string();
        let date = num().unwrap_or("").to_string();
        if !(fx.is_finite() && fz.is_finite() && dist.is_finite() && yaw.is_finite()) {
            return None;
        }
        // Only a plain file name in the photos folder.
        if file.contains('/') || file.contains('\\') || file.starts_with('.') {
            return None;
        }
        Some(Photo {
            id,
            place,
            seed,
            tick,
            date,
            view: View {
                focus: (fx, fz),
                dist,
                yaw,
            },
            file,
        })
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Album {
    pub photos: Vec<Photo>,
}

pub fn dir(out_dir: &Path) -> PathBuf {
    out_dir.join(DIR)
}

impl Album {
    pub fn parse(text: &str) -> Album {
        let mut lines = text.lines();
        if lines.next().map(str::trim) != Some(HEADER) {
            return Album::default();
        }
        Album {
            photos: lines.filter_map(Photo::parse).collect(),
        }
    }

    pub fn text(&self) -> String {
        let mut s = format!("{HEADER}\n");
        for p in &self.photos {
            s.push_str(&p.line());
            s.push('\n');
        }
        s
    }

    pub fn load(out_dir: &Path) -> Album {
        Album::open(out_dir).0
    }

    /// The album beside the saves: none there is an empty one; one that
    /// cannot be read (damaged, or from a later game) is reported and must
    /// not be written over (false).
    pub fn open(out_dir: &Path) -> (Album, Option<String>, bool) {
        match std::fs::read_to_string(dir(out_dir).join(INDEX)) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => (Album::default(), None, true),
            Err(e) => (
                Album::default(),
                Some(format!(
                    "Photos: the album could not be read ({e}); left as it is"
                )),
                false,
            ),
            Ok(t) if t.lines().next().map(str::trim) == Some(HEADER) => {
                (Album::parse(&t), None, true)
            }
            Ok(_) => (
                Album::default(),
                Some("Photos: the album is from a later game or damaged; left as it is".into()),
                false,
            ),
        }
    }

    /// A new photo's entry, its file name not one already in the folder.
    pub fn entry_in(
        &self,
        out_dir: &Path,
        place: Option<u32>,
        seed: u64,
        tick: u64,
        date: String,
        view: View,
    ) -> Photo {
        let mut e = self.entry(place, seed, tick, date, view);
        let d = dir(out_dir);
        while d.join(&e.file).exists() {
            let place_was_own = e.place == e.id;
            e.id += 1;
            if place_was_own {
                e.place = e.id;
            }
            e.file = format!(
                "photo_{:04}_day{}.png",
                e.id,
                tick / ec_sim_core::TICKS_PER_DAY + 1
            );
        }
        e
    }

    /// Where a photo of `place` is taken from: where its first photo was
    /// (a new place: the camera as it is).
    pub fn view_for(&self, place: Option<u32>, now: View) -> View {
        place
            .and_then(|p| self.at_place(p).first().map(|x| x.view))
            .unwrap_or(now)
    }

    pub fn save(&self, out_dir: &Path) -> Result<(), String> {
        let d = dir(out_dir);
        std::fs::create_dir_all(&d).map_err(|e| e.to_string())?;
        let tmp = d.join(format!("{INDEX}.tmp"));
        std::fs::write(&tmp, self.text()).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, d.join(INDEX)).map_err(|e| e.to_string())
    }

    pub fn next_id(&self) -> u32 {
        self.photos.iter().map(|p| p.id + 1).max().unwrap_or(0)
    }

    /// A new photo's entry: of place `place`, or a place of its own.
    pub fn entry(
        &self,
        place: Option<u32>,
        seed: u64,
        tick: u64,
        date: String,
        view: View,
    ) -> Photo {
        let id = self.next_id();
        Photo {
            id,
            place: place.unwrap_or(id),
            seed,
            tick,
            date,
            view,
            file: format!(
                "photo_{id:04}_day{}.png",
                tick / ec_sim_core::TICKS_PER_DAY + 1
            ),
        }
    }

    /// The places of village `seed`, in the order first taken.
    pub fn places(&self, seed: u64) -> Vec<u32> {
        let mut v: Vec<u32> = self
            .photos
            .iter()
            .filter(|p| p.seed == seed)
            .map(|p| p.place)
            .collect();
        v.dedup();
        let mut seen = std::collections::BTreeSet::new();
        v.retain(|p| seen.insert(*p));
        v
    }

    /// The photos of a place, oldest first (by the game's date).
    pub fn at_place(&self, place: u32) -> Vec<&Photo> {
        let mut v: Vec<&Photo> = self.photos.iter().filter(|p| p.place == place).collect();
        v.sort_by_key(|p| (p.tick, p.id));
        v
    }

    /// The place after `now` (none: the first), or None after the last.
    pub fn next_place(&self, seed: u64, now: Option<u32>) -> Option<u32> {
        let places = self.places(seed);
        match now {
            None => places.first().copied(),
            Some(p) => {
                let i = places.iter().position(|x| *x == p)?;
                places.get(i + 1).copied()
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn view(x: f32) -> View {
        View {
            focus: (x, -5.0),
            dist: 60.0,
            yaw: 0.5,
        }
    }

    #[test]
    fn an_album_reads_back_as_written() {
        let mut a = Album::default();
        let p = a.entry(None, 7, 1_000, "Day 1 00:00 Spring".into(), view(1.0));
        a.photos.push(p);
        let q = a.entry(Some(0), 7, 900_000, "Day 9".into(), view(1.0));
        a.photos.push(q);
        let back = Album::parse(&a.text());
        assert_eq!(back, a);
        assert_eq!(back.photos[1].place, 0);
        // A damaged line, or a file name reaching out of the folder, is
        // passed over.
        let t = a.text() + "photo x\nphoto 5 5 7 1 0 0 60 0 ../evil.png Day\n";
        assert_eq!(Album::parse(&t).photos.len(), 2);
        assert!(Album::parse("nonsense").photos.is_empty());
    }

    #[test]
    fn places_go_by_village_and_photos_by_date() {
        let mut a = Album::default();
        for (place, seed, tick) in [(None, 1, 50), (None, 2, 10), (Some(0), 1, 20), (None, 1, 5)] {
            let p = a.entry(place, seed, tick, String::new(), view(0.0));
            a.photos.push(p);
        }
        assert_eq!(a.places(1), vec![0, 3]);
        assert_eq!(a.places(2), vec![1]);
        let at: Vec<u64> = a.at_place(0).iter().map(|p| p.tick).collect();
        assert_eq!(at, vec![20, 50]);
        assert_eq!(a.next_place(1, None), Some(0));
        assert_eq!(a.next_place(1, Some(0)), Some(3));
        assert_eq!(a.next_place(1, Some(3)), None);
    }

    #[test]
    fn an_index_that_cannot_be_read_is_left_as_it_is() {
        // Review: a later or damaged index was replaced by the next photo.
        let out = std::env::temp_dir().join(format!("ec_photos_bad_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        std::fs::create_dir_all(dir(&out)).unwrap();
        std::fs::write(dir(&out).join(INDEX), "ec-photos 2\nphoto future\n").unwrap();
        let (a, note, writable) = Album::open(&out);
        assert!(a.photos.is_empty() && note.is_some() && !writable);
        let (_, note, writable) = Album::open(&out.join("nothing_here"));
        assert!(note.is_none() && writable);
        let _ = std::fs::remove_dir_all(&out);
    }

    #[test]
    fn a_new_photo_never_takes_the_name_of_a_file_already_there() {
        let out = std::env::temp_dir().join(format!("ec_photos_clash_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        std::fs::create_dir_all(dir(&out)).unwrap();
        std::fs::write(dir(&out).join("photo_0000_day1.png"), "old").unwrap();
        let a = Album::default();
        let e = a.entry_in(&out, None, 1, 0, String::new(), view(0.0));
        assert_ne!(e.file, "photo_0000_day1.png");
        assert_eq!(e.place, e.id);
        let _ = std::fs::remove_dir_all(&out);
    }

    #[test]
    fn a_retake_stands_where_its_place_was_photographed() {
        // Review: Ctrl+Alt+P saved the camera as it was, not the place's.
        let mut a = Album::default();
        let p = a.entry(None, 1, 0, String::new(), view(5.0));
        a.photos.push(p);
        assert_eq!(a.view_for(Some(0), view(9.0)), view(5.0));
        assert_eq!(a.view_for(None, view(9.0)), view(9.0));
    }

    #[test]
    fn kept_beside_the_saves() {
        let out = std::env::temp_dir().join(format!("ec_photos_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&out);
        assert!(Album::load(&out).photos.is_empty());
        let mut a = Album::default();
        let p = a.entry(None, 3, 100, "Day 1".into(), view(2.0));
        a.photos.push(p);
        a.save(&out).unwrap();
        assert_eq!(Album::load(&out), a);
        let _ = std::fs::remove_dir_all(&out);
    }
}
