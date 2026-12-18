//! Modules for public buildings: a classroom block for a school, a
//! consulting room for a surgery, a crew room for a fire station (register
//! L1: GP-009 modular public buildings; Section 83).
//!
//! PRD: "Extend schools, hospitals, police and fire sites; modules add real
//! capacity and cost without losing facility identity."
//!
//! A module is an annexe built onto the back of the building, behind any
//! module before it, at most `MAX_PER_BUILDING` to a building. It keeps the
//! building's name, number, place and people: the school is the same school
//! with more places. What each adds is real capacity the rest of the
//! simulation uses:
//!
//! - classroom block: 30 more pupils on the school's roll
//!   (`school_capacity`, which admissions, sharing and grants read);
//! - consulting room: one more appointment in each slot at the surgery (a
//!   salaried GP or nurse practitioner sees patients there in the GP's
//!   hours);
//! - crew room: 4 more on-call firefighter posts at the station (the
//!   roster fills up to them).
//!
//! `AddModule` ("module") and `RemoveModule` ("unmodule", the last one
//! added) are builds: undoable, in the journal, quoted in Management (2026
//! prices for modular buildings). The annexe's ground is checked like an
//! extension's (other buildings, ways, brooks, fields, defences, rail,
//! castles, props, plots), and keeps it: buildings, roads, walls, fields
//! and the railway keep off annexes afterwards. A module cannot be taken
//! off while its capacity is in use.
//!
//! Police and hospitals have no sites in the game yet: their modules come
//! with them.

use crate::geo::{EdgeKind, Footprint};
use crate::works::{Quote, WorksMode};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, PosMm, Tick};
use ec_sim_geography::built::PlaceKind;

/// At most this many modules on one building.
pub const MAX_PER_BUILDING: usize = 3;

/// One kind of module.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kind {
    pub id: &'static str,
    pub name: &'static str,
    /// The facility it goes on.
    pub on: PlaceKind,
    /// Across the back, and out from it, mm.
    pub w_mm: i64,
    pub d_mm: i64,
    /// Built, pence per m² (2026, modular, fitted out; tuning values).
    pub p_per_m2: i64,
    /// What it adds, in words ("30 more places").
    pub adds: &'static str,
}

/// The kinds, append-only (a save names them by number).
pub const KINDS: [Kind; 3] = [
    Kind {
        id: "classroom",
        name: "classroom block",
        on: PlaceKind::School,
        w_mm: 14_000,
        d_mm: 8_000,
        p_per_m2: 300_000,
        adds: "30 more places",
    },
    Kind {
        id: "consulting",
        name: "consulting room",
        on: PlaceKind::Surgery,
        w_mm: 6_000,
        d_mm: 5_000,
        p_per_m2: 350_000,
        adds: "one more appointment in each slot",
    },
    Kind {
        id: "crewroom",
        name: "crew room",
        on: PlaceKind::FireStation,
        w_mm: 8_000,
        d_mm: 6_000,
        p_per_m2: 280_000,
        adds: "4 more on-call posts",
    },
];

/// Places a classroom block adds.
pub const CLASSROOM_PLACES: u32 = 30;
/// On-call posts a crew room adds.
pub const CREW_ROOM_POSTS: usize = 4;
/// Taking a module off: a quarter of its price.
pub const REMOVE_PER_CENT: i64 = 25;

/// The kind of module for a facility.
pub fn kind_for(on: PlaceKind) -> Option<u32> {
    KINDS.iter().position(|k| k.on == on).map(|i| i as u32)
}

/// One module built.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Module {
    pub building: BuildingId,
    pub kind: u32,
    /// Its corners, round it (front left, front right, back right, back
    /// left; its front against the building or the module before).
    pub corners: Vec<PosMm>,
    pub built: Tick,
}
persist_struct!(Module {
    building,
    kind,
    corners,
    built
});

impl Module {
    pub fn footprint(&self) -> Footprint {
        let c = &self.corners;
        Footprint::from_corners(self.building, [c[0], c[1], c[2], c[3]])
    }
}

/// Every module standing, in the order built.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Modules {
    pub list: Vec<Module>,
}
persist_struct!(Modules { list });

pub(crate) fn wanted(w: &World) -> bool {
    !w.modules.list.is_empty()
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.modules);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Modules, DecodeError> {
    let m: Modules = Dec::new(s).get()?;
    if m.list.iter().any(|x| x.kind as usize >= KINDS.len()) {
        return Err(DecodeError("a module of a kind not known".into()));
    }
    if m.list.iter().any(|x| x.corners.len() != 4) {
        return Err(DecodeError("a module without four corners".into()));
    }
    Ok(m)
}

fn unit_mm(dx: i64, dy: i64, len: i64) -> (i64, i64) {
    let n = ec_sim_core::isqrt((dx as i128 * dx as i128 + dy as i128 * dy as i128) as u128) as i64;
    if n == 0 {
        return (0, 0);
    }
    (dx * len / n, dy * len / n)
}

fn add(p: PosMm, v: (i64, i64)) -> PosMm {
    PosMm::new(p.x + v.0, p.y + v.1, 0)
}

fn m2(f: &Footprint) -> i64 {
    (f.area_mm2() / 1_000_000) as i64
}

fn pounds(p: i64) -> String {
    crate::demolition_report::pounds(p)
}

impl World {
    /// The building's modules, in the order built.
    pub fn modules_on(&self, b: BuildingId) -> Vec<&Module> {
        self.modules
            .list
            .iter()
            .filter(|m| m.building == b)
            .collect()
    }

    fn modules_of_kind(&self, p: PlaceId, kind: &str) -> usize {
        let b = self.place(p).building;
        self.modules
            .list
            .iter()
            .filter(|m| m.building == b && KINDS[m.kind as usize].id == kind)
            .count()
    }

    /// Places classroom blocks add at school `s`.
    pub fn classroom_places(&self, s: PlaceId) -> u32 {
        self.modules_of_kind(s, "classroom") as u32 * CLASSROOM_PLACES
    }

    /// Appointments at once at `surgery`: the GP's room and each consulting
    /// room.
    pub fn surgery_rooms(&self, surgery: PlaceId) -> usize {
        1 + self.modules_of_kind(surgery, "consulting")
    }

    /// On-call posts at the fire station at `place`.
    pub fn fire_posts(&self, place: PlaceId) -> usize {
        crate::fire::POSTS + self.modules_of_kind(place, "crewroom") * CREW_ROOM_POSTS
    }

    /// The facility in building `b` a module can go on, and its kind.
    fn facility(&self, b: BuildingId) -> Result<(PlaceId, u32), String> {
        let name = &self.buildings[b.index()].name;
        self.places_of(b)
            .into_iter()
            .find_map(|p| kind_for(self.place(p).kind).map(|k| (p, k)))
            .ok_or_else(|| {
                format!("{name} takes no modules (schools, surgeries and fire stations do)")
            })
    }

    /// Where the next module on `b` would stand, or why it cannot.
    pub fn next_module(&self, b: BuildingId) -> Result<(u32, [PosMm; 4]), String> {
        let bld = self
            .buildings
            .get(b.index())
            .ok_or_else(|| "no such building".to_string())?;
        let name = bld.name.clone();
        if self.demolished(b) {
            return Err(format!("{name} has been demolished"));
        }
        let (_, kind) = self.facility(b)?;
        if self.protected(b) {
            return Err(format!(
                "{name} is protected: lift its protection first (Shift+End)"
            ));
        }
        let k = KINDS[kind as usize];
        let mine = self.modules_on(b);
        if mine.len() >= MAX_PER_BUILDING {
            return Err(format!(
                "{name} has {MAX_PER_BUILDING} {}s already, as many as it can take",
                k.name
            ));
        }
        let q = self
            .house_quad(b)
            .ok_or_else(|| format!("{name} has no footprint"))?;
        // Out of the back, and along it.
        let out = unit_mm(q[3].x - q[0].x, q[3].y - q[0].y, 1_000);
        let along = unit_mm(q[2].x - q[3].x, q[2].y - q[3].y, 1_000);
        if out == (0, 0) || along == (0, 0) {
            return Err(format!("{name} has no back to build on"));
        }
        let back = q[2].dist_mm(q[3]);
        let width = k.w_mm.min(back);
        let mid = PosMm::new((q[2].x + q[3].x) / 2, (q[2].y + q[3].y) / 2, 0);
        let off: i64 = mine
            .iter()
            .map(|m| m.corners[0].dist_mm(m.corners[3]))
            .sum();
        let s = |v: (i64, i64), n: i64| (v.0 * n / 1_000, v.1 * n / 1_000);
        let front = add(mid, s(out, off));
        let c = [
            add(front, s(along, -width / 2)),
            add(front, s(along, width / 2)),
            add(add(front, s(along, width / 2)), s(out, k.d_mm)),
            add(add(front, s(along, -width / 2)), s(out, k.d_mm)),
        ];
        let fp = Footprint::from_corners(b, c);
        let who = format!("a {} behind {name}", k.name);
        if let Some(o) = self
            .graph
            .footprints
            .iter()
            .find(|f| f.building != b && !self.demolished(f.building) && f.overlaps(&fp))
        {
            return Err(format!(
                "{who} would run into {}",
                self.buildings[o.building.index()].name
            ));
        }
        if let Some(o) = self
            .modules
            .list
            .iter()
            .find(|m| m.building != b && m.footprint().overlaps(&fp))
        {
            return Err(format!(
                "{who} would run into {}'s {}",
                self.buildings[o.building.index()].name,
                KINDS[o.kind as usize].name
            ));
        }
        for e in &self.graph.edges {
            if e.removed || e.kind == EdgeKind::Stair {
                continue;
            }
            let (p, r) = (self.graph.node(e.a).pos, self.graph.node(e.b).pos);
            if p.z != 0 && r.z != 0 {
                continue;
            }
            // Kept as clear as a road keeps of an annexe (review: the
            // block could stand on a carriageway short of its middle).
            let clear = match e.kind {
                EdgeKind::Street => e
                    .road
                    .map(|r| self.road_section(r).carriageway_half())
                    .unwrap_or(crate::bodies::KERB_EDGE_MM)
                    .max(crate::bodies::KERB_EDGE_MM),
                _ => crate::props::WAY_CLEAR_MM,
            };
            if crate::props::fp_seg(&fp, p, r) < clear {
                return Err(format!("{who}: {} runs there", e.label));
            }
        }
        if let Some(why) = self.designed_street_under(&fp) {
            return Err(format!("{who}: {why}"));
        }
        if let Some(r) = self.reserves_under(&c).into_iter().next() {
            return Err(format!(
                "{who} would stand on {}, kept by the masterplan (lift or redraw it first)",
                r.name
            ));
        }
        if let Some(why) = self.castle_under(&fp) {
            return Err(format!("{who}: it {why}"));
        }
        if let Some(why) = self
            .brook_under(&fp)
            .or_else(|| self.field_under(&fp))
            .or_else(|| self.defence_under(&fp))
        {
            return Err(format!("{who}: {why} is there"));
        }
        if let Some(why) = self.rail_under(&fp) {
            return Err(format!("{who}: {why}"));
        }
        if let Some(why) = self.prop_under(&fp) {
            return Err(format!("{who} {why}"));
        }
        if let Some(why) = self.plot_under(&fp, None) {
            return Err(format!("{who}: {why}"));
        }
        Ok((kind, c))
    }

    /// Why the last module on `b` cannot come off (its capacity in use).
    fn module_in_use(&self, b: BuildingId, m: &Module) -> Option<String> {
        let (p, _) = self.facility(b).ok()?;
        let name = &self.buildings[b.index()].name;
        match KINDS[m.kind as usize].id {
            "classroom" => {
                let pupils = self
                    .residents
                    .iter()
                    .filter(|r| r.school == Some(p) && r.state != crate::model::ResState::Gone)
                    .count() as u32;
                let after = self.school_capacity(p) - CLASSROOM_PLACES;
                let shared: u32 = self
                    .shared
                    .agreements
                    .iter()
                    .filter(|a| a.school == p)
                    .map(|a| a.seats)
                    .sum();
                // Each side keeps its seats (review): the school's own
                // pupils must fit in what is left after the promised places.
                let own = self.side_pupils(p, None);
                (pupils > after || shared > after || own > after.saturating_sub(shared)).then(|| {
                    let promised = if shared > 0 {
                        format!(" ({shared} places promised to the other village)")
                    } else {
                        String::new()
                    };
                    format!(
                        "{name} has {pupils} pupils{promised}: without it there would be {after} places, {} of them its own",
                        after.saturating_sub(shared)
                    )
                })
            }
            "consulting" => {
                let rooms = self.surgery_rooms(p) - 1;
                self.most_booked(p).filter(|n| *n > rooms).map(|n| {
                    format!(
                        "{n} appointments are booked at once at {name}: wait until they are seen"
                    )
                })
            }
            "crewroom" => {
                let s = self.fires.stations.iter().find(|s| s.place == p)?;
                (s.fire.is_some() || !s.paged.is_empty() || !s.crew.is_empty())
                    .then(|| format!("{name}'s crew is out on a call: wait until they are back"))
            }
            _ => None,
        }
    }

    /// `AddModule`.
    pub(crate) fn cmd_add_module(&mut self, b: BuildingId) -> Result<String, String> {
        let (kind, c) = self.next_module(b)?;
        let k = KINDS[kind as usize];
        self.modules.list.push(Module {
            building: b,
            kind,
            corners: c.to_vec(),
            built: self.tick,
        });
        let n = self.modules_on(b).len();
        Ok(format!(
            "{} built behind {} ({}): {}",
            k.name,
            self.buildings[b.index()].name,
            match n {
                1 => "its first".to_string(),
                n => format!("{n} now"),
            },
            self.module_capacity_line(b)
                .unwrap_or_else(|| k.adds.into())
        ))
    }

    /// `RemoveModule`: the last one added.
    pub(crate) fn cmd_remove_module(&mut self, b: BuildingId) -> Result<String, String> {
        let name = self
            .buildings
            .get(b.index())
            .map(|x| x.name.clone())
            .ok_or("no such building")?;
        let Some(i) = self.modules.list.iter().rposition(|m| m.building == b) else {
            return Err(format!("{name} has no module to take off"));
        };
        let m = self.modules.list[i].clone();
        if self.protected(b) {
            return Err(format!(
                "{name} is protected: lift its protection first (Shift+End)"
            ));
        }
        if let Some(why) = self.module_in_use(b, &m) {
            return Err(why);
        }
        self.modules.list.remove(i);
        // A smaller crew room: those over the posts stand down.
        if KINDS[m.kind as usize].id == "crewroom" {
            if let Ok((p, _)) = self.facility(b) {
                let posts = self.fire_posts(p);
                if let Some(s) = self.fires.stations.iter_mut().find(|s| s.place == p) {
                    s.roster.truncate(posts);
                }
            }
        }
        Ok(format!(
            "{} taken off {}: {}",
            KINDS[m.kind as usize].name,
            name,
            self.module_capacity_line(b)
                .unwrap_or_else(|| "as it was built".into())
        ))
    }

    /// What the building's modules give it now ("180 places (two
    /// classroom blocks)").
    pub fn module_capacity_line(&self, b: BuildingId) -> Option<String> {
        let (p, kind) = self.facility(b).ok()?;
        let n = self.modules_on(b).len();
        let k = KINDS[kind as usize];
        let what = match k.id {
            "classroom" => format!("{} places", self.school_capacity(p)),
            "consulting" => format!("{} appointments at once", self.surgery_rooms(p)),
            _ => format!("{} on-call posts", self.fire_posts(p)),
        };
        Some(format!(
            "{what} ({n} {}{})",
            k.name,
            if n == 1 { "" } else { "s" }
        ))
    }

    /// Lines for the building's panel.
    pub fn module_lines(&self, b: BuildingId) -> Vec<String> {
        let Ok((_, kind)) = self.facility(b) else {
            return vec![];
        };
        let k = KINDS[kind as usize];
        let mut v = Vec::new();
        if let Some(l) = self.module_capacity_line(b) {
            if !self.modules_on(b).is_empty() {
                v.push(format!("Modules: {l}"));
            }
        }
        v.push(match self.next_module(b) {
            Ok(_) => format!(
                "Alt+M: build a {} behind it ({}{})",
                k.name,
                k.adds,
                match self.module_quote_p(b, true) {
                    Some(p) if p > 0 => format!(", {}", pounds(p)),
                    _ => String::new(),
                }
            ),
            Err(why) => format!("No {} can be built: {why}", k.name),
        });
        if !self.modules_on(b).is_empty() {
            v.push("Alt+Shift+M: take the last one off".into());
        }
        v
    }

    fn module_quote_p(&self, b: BuildingId, adding: bool) -> Option<i64> {
        if adding {
            let (kind, c) = self.next_module(b).ok()?;
            Some(m2(&Footprint::from_corners(b, c)) * KINDS[kind as usize].p_per_m2)
        } else {
            let m = self.modules.list.iter().rfind(|m| m.building == b)?;
            Some(m2(&m.footprint()) * KINDS[m.kind as usize].p_per_m2 * REMOVE_PER_CENT / 100)
        }
    }

    /// The bill in Management: the module's floor at its price (taking one
    /// off: a quarter of that). The building's council pays.
    pub(crate) fn module_quote(&self, c: &Command) -> Option<Quote> {
        if self.works.mode != WorksMode::Management {
            return None;
        }
        let (b, adding) = match c {
            Command::AddModule { building } => (*building, true),
            Command::RemoveModule { building } => (*building, false),
            _ => return None,
        };
        let p = self.module_quote_p(b, adding)?;
        let k = if adding {
            KINDS[self.next_module(b).ok()?.0 as usize]
        } else {
            KINDS[self.modules.list.iter().rfind(|m| m.building == b)?.kind as usize]
        };
        Some(Quote {
            what: format!(
                "{} {} {}",
                if adding { "a" } else { "taking off a" },
                k.name,
                if adding { "built" } else { "" }
            )
            .trim_end()
            .to_string(),
            p,
            lights: None,
            crossings: vec![],
            payer: self.council_of_building(b),
            grant: None,
        })
    }

    /// An annexe under the shape `f` (a new building, a castle's piece).
    pub(crate) fn annexe_under(&self, f: &Footprint) -> Option<String> {
        self.modules
            .list
            .iter()
            .find(|m| m.footprint().overlaps(f))
            .map(|m| self.annexe_words(m, "would stand on"))
    }

    /// An annexe within `clear` of the line a-b (a road, wall, railway).
    pub(crate) fn annexe_near_line(&self, a: PosMm, b: PosMm, clear: i64) -> Option<String> {
        self.modules
            .list
            .iter()
            .find(|m| crate::props::fp_seg(&m.footprint(), a, b) < clear)
            .map(|m| self.annexe_words(m, "would run through"))
    }

    /// An annexe meeting the shape with corners `c` (a field).
    pub(crate) fn annexe_in_shape(&self, c: &[PosMm]) -> Option<String> {
        self.modules
            .list
            .iter()
            .find(|m| crate::farm::polys_meet(&m.footprint().corners(), c))
            .map(|m| self.annexe_words(m, "would take in"))
    }

    fn annexe_words(&self, m: &Module, verb: &str) -> String {
        format!(
            "{verb} {}'s {}: take it off first",
            self.buildings[m.building.index()].name,
            KINDS[m.kind as usize].name
        )
    }

    /// The most appointments booked in one slot at `surgery`.
    pub(crate) fn most_booked(&self, surgery: PlaceId) -> Option<usize> {
        let mut slots: Vec<Tick> = self
            .health
            .open
            .iter()
            .filter_map(|q| match q.state {
                crate::health::ReqState::Booked { at, slot, .. } if at == surgery => Some(slot),
                _ => None,
            })
            .collect();
        slots.sort();
        slots.chunk_by(|a, b| a == b).map(|c| c.len()).max()
    }

    pub(crate) fn module_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        for (i, m) in self.modules.list.iter().enumerate() {
            if m.kind as usize >= KINDS.len() || m.corners.len() != 4 {
                v.push(format!("module {i} is malformed"));
                continue;
            }
            if m.building.index() >= self.buildings.len() {
                v.push(format!("module {i} is on no building"));
                continue;
            }
            if self.facility(m.building).map(|f| f.1) != Ok(m.kind) {
                v.push(format!("module {i} is on a building that cannot take it"));
            }
        }
        for b in 0..self.buildings.len() {
            if self.modules_on(BuildingId(b as u32)).len() > MAX_PER_BUILDING {
                v.push(format!(
                    "building {b} has more than {MAX_PER_BUILDING} modules"
                ));
            }
        }
        v
    }
}

#[cfg(test)]
#[path = "modules_tests.rs"]
mod tests;
