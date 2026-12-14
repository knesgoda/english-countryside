//! Villages that grow into one another (T-21; SYS-01 organic conurbation,
//! part 2; Section 66).
//!
//! **Built-up areas.** The map's buildings make built-up areas the way the
//! Office for National Statistics drew England's in 2011 (Characteristics
//! of Built-Up Areas, 2013): built-up land is land "irreversibly urban in
//! character", and pieces of it less than 200 m apart are one area. Here
//! the built-up land is the buildings themselves, each counted from the
//! moment it is put up, and two buildings whose outlines (their boxes) are
//! less than 200 m apart are in the same area. The ONS also leaves out
//! areas smaller than 20 ha; a village is counted here whatever its size.
//!
//! **Joining.** Villages whose buildings share a built-up area have grown
//! into one another: the map keeps a record of it from that moment, a
//! conurbation, with its villages, when they joined and a name if the
//! player gives one (`NameConurbation`, "metroname"). If they come apart
//! again the record is kept, marked with when; if they join again later,
//! that is a new record. A third village growing into two that have
//! joined is added to their record.
//!
//! Nothing else changes when villages join. Every building, road,
//! household and pound stays with the village it belonged to; each
//! village keeps its id, name, founding day and council, and its council
//! its books; new buildings go on belonging to the village whose centre is
//! nearest (Section 31). Being one built-up area is about the ground only:
//! who travels from one village to another (commuting) is counted apart,
//! and so is who governs (no council is merged, and the conurbation has
//! no council or money of its own).
//!
//! **Totals.** A conurbation's people, households, homes, buildings and
//! jobs are its villages' added up. Each household is in exactly one
//! village (its home's) and each building in exactly one, so nobody and
//! nothing is counted twice. Its councils' money is each council once,
//! however many of its villages one council looks after.
//!
//! Limits: no merging of councils and no conurbation council or budget;
//! castles' pieces, fields and roads are not built-up land; the gap between
//! buildings is measured between their outlines' boxes (a turned house's
//! box is a little bigger than the house).

use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, PosMm, Tick};
use ec_sim_economy::ledger::Account;
use ec_sim_geography::graph::Footprint;
use std::collections::BTreeMap;

/// Buildings less than this far apart are in one built-up area (ONS
/// 2011), mm.
pub const LINK_MM: i64 = 200_000;
/// A conurbation's name, at most this many letters.
pub const NAME_MAX: usize = 40;

/// Villages grown into one built-up area.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Conurbation {
    pub id: u32,
    /// In order of id.
    pub villages: Vec<VillageId>,
    /// When they became one built-up area.
    pub formed: Tick,
    /// The name the player gave it; empty: called after its villages.
    pub name: String,
    /// When they came apart again, if they did.
    pub parted: Option<Tick>,
    /// What happened to it, with when.
    pub log: Vec<String>,
}
persist_struct!(Conurbation {
    id,
    villages,
    formed,
    name,
    parted,
    log
});

/// Every conurbation the map has had. Empty: none ever formed.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Conurbations {
    pub list: Vec<Conurbation>,
}
persist_struct!(Conurbations { list });

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.conurbs);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Conurbations, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    !w.conurbs.list.is_empty()
}

/// One built-up area: its buildings and the villages they belong to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuiltUpArea {
    /// In order of id.
    pub buildings: Vec<BuildingId>,
    /// In order of id.
    pub villages: Vec<VillageId>,
    /// The box round it.
    pub min: PosMm,
    pub max: PosMm,
}

/// What a village (or a conurbation) holds.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Tally {
    pub people: usize,
    pub households: usize,
    pub homes: usize,
    pub buildings: usize,
    /// Jobs at places there (not jobs in the towns).
    pub jobs: usize,
}

impl Tally {
    fn add(&mut self, o: &Tally) {
        self.people += o.people;
        self.households += o.households;
        self.homes += o.homes;
        self.buildings += o.buildings;
        self.jobs += o.jobs;
    }
}

/// A conurbation's totals: each village's, added up, and its councils'
/// money with each council counted once.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MetroTotals {
    pub parts: Vec<(VillageId, Tally)>,
    pub sum: Tally,
    /// Each council that looks after one of its villages, once, with its
    /// money.
    pub councils: Vec<(Account, i64)>,
    pub council_cash_p: i64,
}

/// How far apart two footprints are, squared (0 if they overlap).
fn gap_sq(a: &Footprint, b: &Footprint) -> i128 {
    let dx = (a.min.x - b.max.x).max(b.min.x - a.max.x).max(0) as i128;
    let dy = (a.min.y - b.max.y).max(b.min.y - a.max.y).max(0) as i128;
    dx * dx + dy * dy
}

fn find(p: &mut [usize], mut i: usize) -> usize {
    while p[i] != i {
        p[i] = p[p[i]];
        i = p[i];
    }
    i
}

fn join(p: &mut [usize], a: usize, b: usize) {
    let (a, b) = (find(p, a), find(p, b));
    if a != b {
        // The smaller index leads, so the result is the same whatever
        // order the pairs come in.
        let (lo, hi) = (a.min(b), a.max(b));
        p[hi] = lo;
    }
}

fn cell(v: i64) -> i64 {
    v.div_euclid(LINK_MM)
}

/// "Brackford and Alderfield", "A, B and C".
pub(crate) fn and_list(names: &[String]) -> String {
    match names {
        [] => String::new(),
        [a] => a.clone(),
        [rest @ .., last] => format!("{} and {last}", rest.join(", ")),
    }
}

impl World {
    // ------------------------------------------------------------ ground

    /// The map's built-up areas, in order of their first building.
    pub fn built_up_areas(&self) -> Vec<BuiltUpArea> {
        let fps = &self.graph.footprints;
        let n = fps.len();
        let mut parent: Vec<usize> = (0..n).collect();
        let mut grid: BTreeMap<(i64, i64), Vec<usize>> = BTreeMap::new();
        for (i, f) in fps.iter().enumerate() {
            for cx in cell(f.min.x)..=cell(f.max.x) {
                for cy in cell(f.min.y)..=cell(f.max.y) {
                    grid.entry((cx, cy)).or_default().push(i);
                }
            }
        }
        let link_sq = (LINK_MM as i128) * (LINK_MM as i128);
        for (i, f) in fps.iter().enumerate() {
            for cx in cell(f.min.x - LINK_MM)..=cell(f.max.x + LINK_MM) {
                for cy in cell(f.min.y - LINK_MM)..=cell(f.max.y + LINK_MM) {
                    let Some(js) = grid.get(&(cx, cy)) else {
                        continue;
                    };
                    for &j in js {
                        if j > i
                            && find(&mut parent, i) != find(&mut parent, j)
                            && gap_sq(f, &fps[j]) < link_sq
                        {
                            join(&mut parent, i, j);
                        }
                    }
                }
            }
        }
        let mut by_root: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for i in 0..n {
            let r = find(&mut parent, i);
            by_root.entry(r).or_default().push(i);
        }
        let mut areas: Vec<BuiltUpArea> = by_root
            .into_values()
            .map(|is| {
                let mut buildings: Vec<BuildingId> = is.iter().map(|i| fps[*i].building).collect();
                buildings.sort();
                buildings.dedup();
                let mut villages: Vec<VillageId> = buildings
                    .iter()
                    .map(|b| self.village_of_building(*b))
                    .collect();
                villages.sort();
                villages.dedup();
                let min = PosMm::new(
                    is.iter().map(|i| fps[*i].min.x).min().unwrap_or(0),
                    is.iter().map(|i| fps[*i].min.y).min().unwrap_or(0),
                    0,
                );
                let max = PosMm::new(
                    is.iter().map(|i| fps[*i].max.x).max().unwrap_or(0),
                    is.iter().map(|i| fps[*i].max.y).max().unwrap_or(0),
                    0,
                );
                BuiltUpArea {
                    buildings,
                    villages,
                    min,
                    max,
                }
            })
            .collect();
        areas.sort_by_key(|a| a.buildings.first().copied());
        areas
    }

    /// Villages grown into one another: each group shares a built-up area
    /// (directly or through another village), in order of its first
    /// village.
    pub fn joined_villages(&self) -> Vec<Vec<VillageId>> {
        let nv = self.region.villages.len();
        if nv < 2 {
            return vec![];
        }
        let mut parent: Vec<usize> = (0..nv).collect();
        for a in self.built_up_areas() {
            for w in a.villages.windows(2) {
                join(&mut parent, w[0].index(), w[1].index());
            }
        }
        let mut by_root: BTreeMap<usize, Vec<VillageId>> = BTreeMap::new();
        for i in 0..nv {
            let r = find(&mut parent, i);
            by_root.entry(r).or_default().push(VillageId(i as u32));
        }
        by_root.into_values().filter(|g| g.len() >= 2).collect()
    }

    /// How close the nearest buildings of two villages are, mm (None if
    /// either has none).
    pub fn village_gap_mm(&self, a: VillageId, b: VillageId) -> Option<i64> {
        let fps = &self.graph.footprints;
        let xs: Vec<&Footprint> = fps
            .iter()
            .filter(|f| self.village_of_building(f.building) == a)
            .collect();
        let mut ys: Vec<&Footprint> = fps
            .iter()
            .filter(|f| self.village_of_building(f.building) == b)
            .collect();
        if xs.is_empty() || ys.is_empty() {
            return None;
        }
        // A sweep along x: only buildings of `b` whose left edge is within
        // the best gap so far (and the widest of them) need looking at.
        ys.sort_by_key(|f| (f.min.x, f.building));
        let widest = ys.iter().map(|f| f.max.x - f.min.x).max().unwrap_or(0);
        let mut best = i128::MAX;
        for x in xs {
            let reach = if best == i128::MAX {
                i64::MAX / 4
            } else {
                ec_sim_core::isqrt(best as u128) as i64 + 1
            };
            let lo = x.min.x.saturating_sub(reach.saturating_add(widest));
            let hi = x.max.x.saturating_add(reach);
            let from = ys.partition_point(|f| f.min.x < lo);
            for y in &ys[from..] {
                if y.min.x > hi {
                    break;
                }
                best = best.min(gap_sq(x, y));
            }
        }
        Some(ec_sim_core::isqrt(best as u128) as i64)
    }

    // ------------------------------------------------------------ record

    /// Bring the record of conurbations up to date with the ground (after
    /// every command and when a building is extended).
    pub(crate) fn conurb_catch_up(&mut self) {
        self.conurb_update(false);
    }

    /// The same when a save is opened that has no record (one made before
    /// villages growing together were recorded): villages already one
    /// built-up area are recorded from now, and say so.
    pub(crate) fn conurb_after_load(&mut self) {
        self.conurb_update(true);
    }

    fn names_of(&self, vs: &[VillageId]) -> String {
        let names: Vec<String> = vs.iter().map(|v| self.village_name(*v)).collect();
        and_list(&names)
    }

    fn conurb_update(&mut self, opening: bool) {
        if self.region.villages.len() < 2 {
            return;
        }
        let groups = self.joined_villages();
        let now = self.tick;
        let when = self.when(now);
        let live: Vec<usize> = (0..self.conurbs.list.len())
            .filter(|i| self.conurbs.list[*i].parted.is_none())
            .collect();
        // Each record goes on as the group holding most of its villages
        // (largest overlaps first; ties to the older record, then the
        // first group), each group taking at most one record.
        let mut pairs: Vec<(usize, usize, usize)> = Vec::new();
        for &r in &live {
            for (gi, g) in groups.iter().enumerate() {
                let k = self.conurbs.list[r]
                    .villages
                    .iter()
                    .filter(|v| g.contains(v))
                    .count();
                if k > 0 {
                    pairs.push((k, r, gi));
                }
            }
        }
        pairs.sort_by_key(|(k, r, gi)| (std::cmp::Reverse(*k), *r, *gi));
        let mut rec_of_group: Vec<Option<usize>> = vec![None; groups.len()];
        let mut group_of_rec: BTreeMap<usize, usize> = BTreeMap::new();
        for (_, r, gi) in pairs {
            if rec_of_group[gi].is_none() && !group_of_rec.contains_key(&r) {
                rec_of_group[gi] = Some(r);
                group_of_rec.insert(r, gi);
            }
        }
        // Records that go on: villages that came and went.
        for (&r, &gi) in &group_of_rec {
            let g = &groups[gi];
            let was = self.conurbs.list[r].villages.clone();
            if was == *g {
                continue;
            }
            let came: Vec<VillageId> = g.iter().filter(|v| !was.contains(v)).copied().collect();
            let went: Vec<VillageId> = was.iter().filter(|v| !g.contains(v)).copied().collect();
            let mut said = Vec::new();
            if !came.is_empty() {
                said.push(format!("{} grew into it", self.names_of(&came)));
            }
            if !went.is_empty() {
                said.push(format!("{} came apart from it", self.names_of(&went)));
            }
            let c = &mut self.conurbs.list[r];
            c.villages = g.clone();
            c.log.push(format!("{when}: {}", said.join("; ")));
        }
        // Records that do not go on: grown into another, or come apart.
        for &r in &live {
            if group_of_rec.contains_key(&r) {
                continue;
            }
            let mine = self.conurbs.list[r].villages.clone();
            let into: Vec<usize> = mine
                .iter()
                .filter_map(|v| groups.iter().position(|g| g.contains(v)))
                .filter_map(|gi| rec_of_group[gi])
                .collect();
            let line = match into.first() {
                Some(&o) => {
                    // A name carries over to a record that has none.
                    let name = self.conurbs.list[r].name.clone();
                    if !name.is_empty() && self.conurbs.list[o].name.is_empty() {
                        let from = self.names_of(&mine);
                        let c = &mut self.conurbs.list[o];
                        c.name = name.clone();
                        c.log
                            .push(format!("{when}: took the name {name} from {from}"));
                    }
                    format!(
                        "{} grew together with {}: carried on in its record",
                        self.names_of(&mine),
                        self.conurbation_name(o as u32)
                    )
                }
                None => format!("{} are no longer one built-up area", self.names_of(&mine)),
            };
            let c = &mut self.conurbs.list[r];
            c.parted = Some(now);
            c.log.push(format!("{when}: {line}"));
        }
        // Groups with no record: a new one.
        for (gi, g) in groups.iter().enumerate() {
            if rec_of_group[gi].is_some() {
                continue;
            }
            let names = self.names_of(g);
            let first = if opening {
                format!(
                    "{names} were already one built-up area (buildings less than {} m apart) when this save, made before villages growing together were recorded, was opened; each keeps its own council, people and money",
                    LINK_MM / 1000
                )
            } else {
                format!(
                    "{names} grew into one built-up area (buildings less than {} m apart); each keeps its own council, people and money",
                    LINK_MM / 1000
                )
            };
            let id = self.conurbs.list.len() as u32;
            self.conurbs.list.push(Conurbation {
                id,
                villages: g.clone(),
                formed: now,
                name: String::new(),
                parted: None,
                log: vec![format!("{when}: {first}")],
            });
        }
    }

    /// How many lines each record's log has (to see what a command added).
    pub(crate) fn conurb_log_lens(&self) -> Vec<usize> {
        self.conurbs.list.iter().map(|c| c.log.len()).collect()
    }

    /// What has happened to the conurbations since `lens`, for the
    /// command's message ("" if nothing).
    pub(crate) fn conurb_news(&self, lens: &[usize]) -> String {
        let mut s = String::new();
        for (i, c) in self.conurbs.list.iter().enumerate() {
            let from = lens.get(i).copied().unwrap_or(0);
            for l in &c.log[from..] {
                // Without the date: it is happening now.
                let what = l.split_once(": ").map_or(l.as_str(), |(_, w)| w);
                s.push_str(&format!(". {what}"));
            }
        }
        s
    }

    pub(crate) fn cmd_name_conurbation(&mut self, id: u32, name: &str) -> Result<String, String> {
        let name = name.trim();
        let Some(c) = self.conurbs.list.get(id as usize) else {
            return Err(format!("there is no conurbation {id}"));
        };
        let was = self.conurbation_name(id);
        if c.parted.is_some() {
            return Err(format!("{was} are no longer one built-up area"));
        }
        if name.chars().count() > NAME_MAX {
            return Err(format!(
                "a conurbation's name is at most {NAME_MAX} letters"
            ));
        }
        let low = name.to_lowercase();
        if !name.is_empty()
            && self.conurbs.list.iter().any(|o| {
                o.id != id
                    && o.parted.is_none()
                    && self.conurbation_name(o.id).to_lowercase() == low
            })
        {
            return Err(format!("there is already a conurbation called {name}"));
        }
        if let Some(v) = self
            .region
            .villages
            .iter()
            .find(|v| !name.is_empty() && v.name.to_lowercase() == low)
        {
            return Err(format!(
                "{} is a village's name: the villages grown together need a name of their own",
                v.name
            ));
        }
        let villages: Vec<String> = c.villages.iter().map(|v| self.village_name(*v)).collect();
        let villages = and_list(&villages);
        let when = self.when(self.tick);
        let c = &mut self.conurbs.list[id as usize];
        c.name = name.to_string();
        if name.is_empty() {
            c.log.push(format!("{when}: its name was taken off"));
            Ok(format!(
                "{was} has no name of its own now: it is called {villages}"
            ))
        } else {
            c.log.push(format!("{when}: named {name}"));
            Ok(format!(
                "{villages} are together called {name}; each keeps its own name and council"
            ))
        }
    }

    // ------------------------------------------------------------ lookups

    /// A conurbation's name: the player's, or its villages'.
    pub fn conurbation_name(&self, id: u32) -> String {
        let Some(c) = self.conurbs.list.get(id as usize) else {
            return String::new();
        };
        if !c.name.is_empty() {
            return c.name.clone();
        }
        let names: Vec<String> = c.villages.iter().map(|v| self.village_name(*v)).collect();
        and_list(&names)
    }

    /// The conurbation a village is in now, if any.
    pub fn conurbation_of(&self, v: VillageId) -> Option<u32> {
        self.conurbs
            .list
            .iter()
            .find(|c| c.parted.is_none() && c.villages.contains(&v))
            .map(|c| c.id)
    }

    /// The conurbations that are one built-up area now.
    pub fn live_conurbations(&self) -> Vec<u32> {
        self.conurbs
            .list
            .iter()
            .filter(|c| c.parted.is_none())
            .map(|c| c.id)
            .collect()
    }

    /// What a village holds: its people (in households whose home is
    /// there), homes, buildings and jobs.
    pub fn village_tally(&self, v: VillageId) -> Tally {
        let mut t = Tally::default();
        for h in self.households.iter().filter(|h| !h.members.is_empty()) {
            if self.village_of_place(h.home) == v {
                t.households += 1;
                t.people += h.members.len();
            }
        }
        t.homes = self
            .places
            .iter()
            .filter(|p| p.kind == crate::model::PlaceKind::Home && self.village_of_place(p.id) == v)
            .count();
        t.buildings = self
            .buildings
            .iter()
            .filter(|b| self.village_of_building(b.id) == v)
            .count();
        t.jobs = self
            .jobs
            .iter()
            .filter(|j| !self.is_regional_job(j.id) && self.village_of_place(j.place) == v)
            .count();
        t
    }

    /// The whole map's, the same way (for checking that totals add up).
    pub fn map_tally(&self) -> Tally {
        Tally {
            people: self
                .households
                .iter()
                .map(|h| h.members.len())
                .sum::<usize>(),
            households: self
                .households
                .iter()
                .filter(|h| !h.members.is_empty())
                .count(),
            homes: self
                .places
                .iter()
                .filter(|p| p.kind == crate::model::PlaceKind::Home)
                .count(),
            buildings: self.buildings.len(),
            jobs: self
                .jobs
                .iter()
                .filter(|j| !self.is_regional_job(j.id))
                .count(),
        }
    }

    /// A conurbation's totals.
    pub fn conurbation_totals(&self, id: u32) -> Option<MetroTotals> {
        let c = self.conurbs.list.get(id as usize)?;
        let mut m = MetroTotals::default();
        for v in &c.villages {
            let t = self.village_tally(*v);
            m.sum.add(&t);
            m.parts.push((*v, t));
            let acc = self.council_of(*v);
            if !m.councils.iter().any(|(a, _)| *a == acc) {
                m.councils.push((acc, self.balance(acc)));
            }
        }
        m.council_cash_p = m.councils.iter().map(|(_, p)| p).sum();
        Some(m)
    }

    /// For the village panel: each conurbation, and how far apart the
    /// villages that have not joined are.
    pub fn conurbation_lines(&self) -> Vec<String> {
        let mut v = Vec::new();
        if self.region.villages.len() < 2 {
            return v;
        }
        for id in self.live_conurbations() {
            let c = &self.conurbs.list[id as usize];
            let Some(m) = self.conurbation_totals(id) else {
                continue;
            };
            let named = if c.name.is_empty() {
                String::new()
            } else {
                let names: Vec<String> = c.villages.iter().map(|v| self.village_name(*v)).collect();
                format!(" ({})", and_list(&names))
            };
            let councils: Vec<String> = m
                .councils
                .iter()
                .map(|(a, p)| format!("{} {}", self.council_label(*a), self.pounds_of_day(*p)))
                .collect();
            v.push(format!(
                "{}{named}: one built-up area since {}: {} people in {} homes; {} council{} ({}), each with its own books",
                self.conurbation_name(id),
                self.when(c.formed),
                m.sum.people,
                m.sum.homes,
                m.councils.len(),
                if m.councils.len() == 1 { "" } else { "s" },
                councils.join(", ")
            ));
        }
        let vs = &self.region.villages;
        for (i, a) in vs.iter().enumerate() {
            for b in &vs[i + 1..] {
                let joined = self
                    .conurbation_of(a.id)
                    .is_some_and(|c| self.conurbation_of(b.id) == Some(c));
                if joined {
                    continue;
                }
                if let Some(gap) = self.village_gap_mm(a.id, b.id) {
                    v.push(format!(
                        "{} and {}: {} m of open land between their nearest buildings (one built-up area below {} m)",
                        a.name,
                        b.name,
                        gap / 1000,
                        LINK_MM / 1000
                    ));
                }
            }
        }
        v
    }

    pub fn conurbation_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        let nv = self.region.villages.len();
        for (i, c) in self.conurbs.list.iter().enumerate() {
            if c.id as usize != i {
                v.push(format!("conurbation {} out of order", c.id));
            }
            if c.villages.len() < 2
                || c.villages.windows(2).any(|w| w[0] >= w[1])
                || c.villages.iter().any(|x| x.index() >= nv)
            {
                v.push(format!(
                    "conurbation {} has villages {:?}",
                    c.id, c.villages
                ));
            }
            if c.parted.is_some_and(|p| p < c.formed) {
                v.push(format!("conurbation {} parted before it formed", c.id));
            }
        }
        // The record agrees with the ground.
        let mut live: Vec<Vec<VillageId>> = self
            .conurbs
            .list
            .iter()
            .filter(|c| c.parted.is_none())
            .map(|c| c.villages.clone())
            .collect();
        live.sort();
        let mut ground = self.joined_villages();
        ground.sort();
        if live != ground {
            v.push(format!(
                "conurbations on record {live:?} are not the villages grown together {ground:?}"
            ));
        }
        v
    }
}

#[cfg(test)]
#[path = "conurbation_tests.rs"]
mod tests;
