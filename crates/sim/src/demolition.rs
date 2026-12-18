//! Demolition and selective clearing (GP-094, SYS-03, Section 76).
//!
//! The world never had a way to take a building down: buildings, their
//! units, doors and places are kept by id, and every system finds them by
//! id. So a demolished building keeps its id and its record, and what made
//! it a building goes:
//!
//! - its footprint leaves the graph (so it is not drawn, and the ground is
//!   free to build on);
//! - its door paths and stairs are taken up, and its door nodes are marked
//!   [`GONE_NODE`] so no road snaps onto them;
//! - its places become [`PlaceKind::Gone`]: no household moves in, nobody
//!   goes there, no service counts it;
//! - its placement record goes, a zoned plot it stood on is free again,
//!   a council home it held leaves the council's stock, and its building
//!   record notes the day it came down (and keeps no upkeep after).
//!
//! For now only **empty homes** can be demolished: nobody living there,
//! nobody in it or on the way there, no works under way, not protected
//! (GP-007). Shops, workplaces and public buildings need their businesses
//! and services wound down first, and are refused with the reason.
//!
//! **Selective clearing** (`ClearArea`) takes a box and a filter: buildings,
//! roads, or both. Everything in the box that the filter names and that may
//! go, goes, in one step (one undo); what may not is left and said why.
//! A road goes only if no standing building's door, or anywhere people can
//! reach from the region, is cut off by it (once the buildings in the box
//! are gone). Trees, props and utilities are not things a player places
//! yet (props arrive with GP-003 and GP-004; utilities run under the
//! streets and go with them), so the filter has nothing of theirs to pick.
//!
//! Price (Management): £80 a square metre of floor, from Checkatrade's
//! demolition guide (September 2026): a small house of 80 to 120 m² £7,500
//! on average, a large one of 200 to 250 m² £20,000. In Creative the
//! subsidy pays, as for all works. In Management the council may take down only what it
//! keeps (its own homes); a home someone owns is theirs.

use crate::condition::Keeper;
use crate::geo::{EdgeKind, Footprint};
use crate::model::*;
use crate::works::{Quote, WorksMode};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, PosMm, Tick};
use ec_sim_folk::people::ResState;

/// The label a demolished building's door nodes are given.
pub const GONE_NODE: &str = "demolished";
/// Clearing filters, combined as bits.
pub const PICK_BUILDINGS: u32 = 1;
pub const PICK_ROADS: u32 = 2;
/// Props (Section 80).
pub const PICK_PROPS: u32 = 4;
/// Demolition, pence a square metre of floor (2026).
pub const DEMOLISH_P_PER_M2: i64 = 8_000;

/// A building taken down.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Demolished {
    pub building: BuildingId,
    pub at: Tick,
}
persist_struct!(Demolished { building, at });

/// Every building demolished, in building order.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Demolition {
    pub gone: Vec<Demolished>,
}
persist_struct!(Demolition { gone });

pub(crate) fn wanted(w: &World) -> bool {
    !w.demolition.gone.is_empty()
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.demolition);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Demolition, DecodeError> {
    let d: Demolition = Dec::new(s).get()?;
    if d.gone.windows(2).any(|p| p[0].building >= p[1].building) {
        return Err(DecodeError("demolished buildings out of order".into()));
    }
    Ok(d)
}

/// What a filter picks, in words: "buildings and roads".
pub fn pick_label(pick: u32) -> String {
    let v: Vec<&str> = [
        (PICK_BUILDINGS, "buildings"),
        (PICK_ROADS, "roads"),
        (PICK_PROPS, "props"),
    ]
    .iter()
    .filter(|(b, _)| pick & b != 0)
    .map(|(_, n)| *n)
    .collect();
    match v.len() {
        0 => "nothing".into(),
        1 => v[0].into(),
        n => format!("{} and {}", v[..n - 1].join(", "), v[n - 1]),
    }
}

/// What clearing a box would do.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ClearPreview {
    pub buildings: Vec<BuildingId>,
    pub roads: Vec<RoadId>,
    /// Props (by number) taken away (Section 80).
    pub props: Vec<u32>,
    /// What the filter picked but stays, and why.
    pub kept: Vec<(String, String)>,
    /// The price (Management), pence.
    pub cost_p: i64,
}

impl ClearPreview {
    /// One line for the tool: "would demolish 2 buildings and remove 1
    /// road; 1 left: Cottage 3 (2 people live there)".
    pub fn line(&self, w: &World) -> String {
        let mut done = Vec::new();
        if !self.buildings.is_empty() {
            done.push(format!(
                "demolish {} building{}",
                self.buildings.len(),
                if self.buildings.len() == 1 { "" } else { "s" }
            ));
        }
        if !self.roads.is_empty() {
            done.push(format!(
                "remove {} road{}",
                self.roads.len(),
                if self.roads.len() == 1 { "" } else { "s" }
            ));
        }
        if !self.props.is_empty() {
            done.push(format!(
                "take away {} prop{}",
                self.props.len(),
                if self.props.len() == 1 { "" } else { "s" }
            ));
        }
        let mut s = if done.is_empty() {
            "nothing to clear".to_string()
        } else {
            format!("would {}", done.join(" and "))
        };
        if self.cost_p > 0 {
            s.push_str(&format!(", {}", w.pounds_of_day(self.cost_p)));
        }
        if !self.kept.is_empty() {
            let why: Vec<String> = self
                .kept
                .iter()
                .map(|(n, r)| format!("{n} ({r})"))
                .collect();
            s.push_str(&format!("; {} left: {}", self.kept.len(), why.join("; ")));
        }
        s
    }
}

fn in_box(p: PosMm, lo: PosMm, hi: PosMm) -> bool {
    p.x >= lo.x && p.x <= hi.x && p.y >= lo.y && p.y <= hi.y
}

fn corners(a: PosMm, b: PosMm) -> (PosMm, PosMm) {
    (
        PosMm::new(a.x.min(b.x), a.y.min(b.y), 0),
        PosMm::new(a.x.max(b.x), a.y.max(b.y), 0),
    )
}

impl World {
    /// Was `b` demolished?
    pub fn demolished(&self, b: BuildingId) -> bool {
        self.demolition
            .gone
            .binary_search_by_key(&b, |d| d.building)
            .is_ok()
    }

    /// When `b` was demolished, if it was.
    pub fn demolished_at(&self, b: BuildingId) -> Option<Tick> {
        self.demolition
            .gone
            .iter()
            .find(|d| d.building == b)
            .map(|d| d.at)
    }

    pub(crate) fn places_of(&self, b: BuildingId) -> Vec<PlaceId> {
        self.places
            .iter()
            .filter(|p| p.building == b)
            .map(|p| p.id)
            .collect()
    }

    /// Its floor area, m² (footprint by storeys).
    fn building_floor_m2(&self, b: BuildingId) -> i64 {
        let Some(f) = self.graph.footprints.iter().find(|f| f.building == b) else {
            return 0;
        };
        let storeys = self
            .building_defs
            .get(b.index())
            .and_then(|d| self.find_def(d))
            .map_or(1, |d| crate::works::storeys(&d) as i64);
        (f.area_mm2() / 1_000_000) as i64 * storeys
    }

    /// What demolishing `b` costs (Management), pence.
    pub fn demolish_p(&self, b: BuildingId) -> i64 {
        self.building_floor_m2(b) * DEMOLISH_P_PER_M2
    }

    /// Why `b` may not be demolished now, or None if it may.
    pub fn demolish_refusal(&self, b: BuildingId) -> Option<String> {
        let Some(bld) = self.buildings.get(b.index()) else {
            return Some(format!("there is no building {b}"));
        };
        let name = &bld.name;
        if self.demolished(b) {
            return Some(format!("{name} is already demolished"));
        }
        let places = self.places_of(b);
        if places
            .iter()
            .any(|p| matches!(self.place(*p).kind, PlaceKind::Gateway | PlaceKind::Region))
        {
            return Some("the road to the wider region stays".to_string());
        }
        if self.protected(b) {
            return Some(format!(
                "{name} is protected: lift its protection first (Shift+End)"
            ));
        }
        // A road the player joined to one of its doors would be broken
        // (review): that road goes first.
        for a in &bld.accesses {
            let n = self.accesses[a.index()].node;
            if let Some(r) = self.graph.adjacency[n.index()].iter().find_map(|e| {
                let e = self.graph.edge(*e);
                if e.removed {
                    None
                } else {
                    e.road
                }
            }) {
                return Some(format!(
                    "{} joins its door: remove that road first",
                    self.roads[r.index()].name
                ));
            }
        }
        if self.project_on(b).is_some_and(|p| p.active()) {
            return Some(format!("works are under way at {name}"));
        }
        if places.is_empty()
            || places
                .iter()
                .any(|p| self.place(*p).kind != PlaceKind::Home)
        {
            return Some(format!(
                "{name} is not only homes: for now only empty homes can be demolished"
            ));
        }
        let living: usize = self
            .households
            .iter()
            .filter(|h| places.contains(&h.home))
            .map(|h| h.members.len())
            .sum();
        if living > 0 {
            return Some(format!(
                "{living} {} at {name}",
                if living == 1 {
                    "person lives"
                } else {
                    "people live"
                }
            ));
        }
        if self
            .tenure
            .holdings
            .iter()
            .any(|h| places.contains(&h.home))
        {
            return Some(format!("{name} is still held by a household"));
        }
        if places
            .iter()
            .any(|p| self.home_under_repair(*p) || self.redevelop_holds(*p))
        {
            return Some(format!("works are under way at {name}"));
        }
        let there = self.residents.iter().any(|r| match &r.state {
            ResState::At(p) => places.contains(p),
            ResState::Walking(t) | ResState::Driving(t) => {
                places.contains(&t.to) || places.contains(&t.from)
            }
            ResState::Riding { to, .. } => places.contains(to),
            _ => false,
        });
        if there {
            return Some(format!("someone is at {name} or on the way there"));
        }
        if self.works.mode == WorksMode::Management {
            let keeper = self.keeper_of(b);
            if keeper != Keeper::Parish {
                return Some(format!(
                    "{} {} {name}: in Management only they could pull it down",
                    self.keeper_label(keeper),
                    match keeper {
                        Keeper::Business(_) => "keeps",
                        _ => "keep",
                    }
                ));
            }
        }
        None
    }

    /// Takes `b` down (checked by the caller).
    fn knock_down(&mut self, b: BuildingId) {
        let name = self.buildings[b.index()].name.clone();
        // Its doors, and the landings above them.
        let mut nodes: Vec<NodeId> = self.buildings[b.index()]
            .accesses
            .iter()
            .map(|a| self.accesses[a.index()].node)
            .collect();
        let mut i = 0;
        while i < nodes.len() {
            let n = nodes[i];
            for e in self.graph.adjacency[n.index()].clone() {
                let edge = self.graph.edge(e);
                if edge.removed || edge.kind != EdgeKind::Stair {
                    continue;
                }
                let o = if edge.a == n { edge.b } else { edge.a };
                if !nodes.contains(&o) {
                    nodes.push(o);
                }
            }
            i += 1;
        }
        for n in &nodes {
            for e in self.graph.adjacency[n.index()].clone() {
                let k = self.graph.edge(e).kind;
                if matches!(k, EdgeKind::Footpath | EdgeKind::Yard | EdgeKind::Stair) {
                    self.graph.edges[e.index()].removed = true;
                }
            }
            self.graph.nodes[n.index()].label = GONE_NODE.to_string();
        }
        self.graph.footprints.retain(|f| f.building != b);
        for p in self.places_of(b) {
            self.places[p.index()].kind = PlaceKind::Gone;
            if let Ok(i) = self.tenure.council.binary_search(&p) {
                self.tenure.council.remove(i);
            }
            self.tenure.unsold.retain(|(h, _)| *h != p);
        }
        self.placement.placed.retain(|x| x.building != b);
        for z in self.zoning.zones.iter_mut() {
            for plot in z.plots.iter_mut() {
                if plot.building == Some(b) {
                    plot.building = None;
                }
            }
        }
        self.condition_note(b, "demolished".to_string());
        let at = self.tick;
        let i = self.demolition.gone.partition_point(|d| d.building < b);
        self.demolition
            .gone
            .insert(i, Demolished { building: b, at });
        let _ = name;
    }

    /// `Demolish`.
    pub(crate) fn cmd_demolish(&mut self, b: BuildingId) -> Result<String, String> {
        if let Some(why) = self.demolish_refusal(b) {
            return Err(why);
        }
        let name = self.buildings[b.index()].name.clone();
        self.knock_down(b);
        self.network_changed();
        Ok(format!("demolished {name}"))
    }

    /// What clearing the box `a`-`b` of `pick` would do.
    pub fn preview_clear(&self, a: PosMm, b: PosMm, pick: u32) -> ClearPreview {
        let (lo, hi) = corners(a, b);
        let mut out = ClearPreview::default();
        if pick & PICK_BUILDINGS != 0 {
            let mut inside: Vec<&Footprint> = self
                .graph
                .footprints
                .iter()
                .filter(|f| f.corners().iter().all(|c| in_box(*c, lo, hi)))
                .collect();
            inside.sort_by_key(|f| f.building);
            // In Management one council pays for a clear: what stands in
            // another council's villages is left (review).
            let mut payer = None;
            for f in inside {
                let refusal = self.demolish_refusal(f.building).or_else(|| {
                    if self.works.mode != WorksMode::Management {
                        return None;
                    }
                    let c = self.council_of_building(f.building);
                    match payer {
                        None => {
                            payer = Some(c);
                            None
                        }
                        Some(p) if p == c => None,
                        Some(_) => {
                            Some("in another council's village: clear it on its own".to_string())
                        }
                    }
                });
                match refusal {
                    None => {
                        out.buildings.push(f.building);
                        out.cost_p += self.demolish_p(f.building);
                    }
                    Some(why) => {
                        // Only the region's road end is skipped quietly.
                        if !self.places_of(f.building).iter().any(|p| {
                            matches!(self.place(*p).kind, PlaceKind::Gateway | PlaceKind::Region)
                        }) {
                            out.kept
                                .push((self.buildings[f.building.index()].name.clone(), why));
                        }
                    }
                }
            }
        }
        if pick & PICK_ROADS != 0 {
            // Roads are judged on a copy with the buildings already gone,
            // each after the ones before it; copied only once a road in the
            // box needs judging (review: the preview runs as the cursor
            // moves).
            let mut copy: Option<World> = None;
            let ids: Vec<RoadId> = self
                .roads
                .iter()
                .filter(|r| !r.removed)
                .map(|r| r.id)
                .collect();
            for r in ids {
                let edges = self.road_edges(r);
                if edges.is_empty()
                    || !edges.iter().all(|e| {
                        let e = self.graph.edge(*e);
                        in_box(self.graph.node(e.a).pos, lo, hi)
                            && in_box(self.graph.node(e.b).pos, lo, hi)
                    })
                {
                    continue;
                }
                let name = self.roads[r.index()].name.clone();
                let w = copy.get_or_insert_with(|| {
                    let mut w = self.clone();
                    for b in &out.buildings {
                        w.knock_down(*b);
                    }
                    w.network_changed();
                    w
                });
                // Doors that open onto it, of what still stands.
                let on_it: std::collections::BTreeSet<NodeId> = edges
                    .iter()
                    .flat_map(|e| {
                        let e = self.graph.edge(*e);
                        [e.a, e.b]
                    })
                    .collect();
                let doors = w
                    .places
                    .iter()
                    .filter(|p| {
                        !matches!(
                            p.kind,
                            PlaceKind::Gone | PlaceKind::Gateway | PlaceKind::Region
                        )
                    })
                    .filter(|p| {
                        let n = w.accesses[p.access.index()].node;
                        w.graph.adjacency[n.index()].iter().any(|e| {
                            let e = w.graph.edge(*e);
                            !e.removed
                                && matches!(e.kind, EdgeKind::Footpath | EdgeKind::Yard)
                                && (on_it.contains(&e.a) || on_it.contains(&e.b))
                        })
                    })
                    .count();
                if doors > 0 {
                    out.kept.push((
                        name,
                        format!(
                            "{doors} door{} open onto it",
                            if doors == 1 { "" } else { "s" }
                        ),
                    ));
                    continue;
                }
                match w.preview_remove_road(r) {
                    Err(e) => out.kept.push((name, e)),
                    Ok(rep) if !rep.cut_off.is_empty() || !rep.deliveries_cut.is_empty() => {
                        let n = rep.cut_off.len() + rep.deliveries_cut.len();
                        out.kept.push((
                            name,
                            format!("{n} door{} would be cut off", if n == 1 { "" } else { "s" }),
                        ));
                    }
                    Ok(_) => {
                        for e in w.road_edges(r) {
                            w.graph.edges[e.index()].removed = true;
                        }
                        w.roads[r.index()].removed = true;
                        out.roads.push(r);
                    }
                }
            }
        }
        if pick & PICK_PROPS != 0 {
            for (i, _, f) in self.props_standing() {
                if f.corners().iter().all(|c| in_box(*c, lo, hi)) {
                    out.props.push(i);
                }
            }
            // Paid as taking each away by hand (review).
            if self.works.mode == WorksMode::Management {
                out.cost_p += self.props_removal_p(&out.props);
            }
        }
        out
    }

    /// `ClearArea`.
    pub(crate) fn cmd_clear_area(
        &mut self,
        a: PosMm,
        b: PosMm,
        pick: u32,
    ) -> Result<String, String> {
        if pick & (PICK_BUILDINGS | PICK_ROADS | PICK_PROPS) == 0 {
            return Err("pick buildings, roads or props to clear".into());
        }
        let pv = self.preview_clear(a, b, pick);
        if pv.buildings.is_empty() && pv.roads.is_empty() && pv.props.is_empty() {
            return Err(match pv.kept.is_empty() {
                true => format!("no {} wholly inside the area", pick_label(pick)),
                false => format!("nothing can be cleared: {}", pv.line(self)),
            });
        }
        let line = pv.line(self).replacen("would ", "", 1);
        self.apply_clear(&pv, pick)?;
        Ok(format!("cleared {}: {line}", pick_label(pick)))
    }

    /// Carries out a clearing preview whole, or changes nothing (review):
    /// the work is done on a copy, kept only if every part of it went.
    pub(crate) fn apply_clear(&mut self, pv: &ClearPreview, pick: u32) -> Result<(), String> {
        let _ = pick;
        let mut c = self.clone();
        for bld in &pv.buildings {
            if let Some(why) = c.demolish_refusal(*bld) {
                return Err(why);
            }
            c.knock_down(*bld);
        }
        if !pv.buildings.is_empty() {
            c.network_changed();
        }
        for r in &pv.roads {
            if c.roads.get(r.index()).is_none() {
                return Err(format!("there is no road {r}"));
            }
            c.cmd_remove_road(*r)?;
        }
        for p in &pv.props {
            c.cmd_remove_prop(*p)?;
        }
        *self = c;
        Ok(())
    }

    /// The works quote for demolishing (SYS-16).
    pub(crate) fn demolition_quote(&self, c: &Command) -> Option<Quote> {
        let (what, p, at) = match c {
            Command::Demolish { building } => {
                if self.demolish_refusal(*building).is_some() {
                    return None;
                }
                (
                    format!("{} demolished", self.buildings[building.index()].name),
                    self.demolish_p(*building),
                    self.council_of_building(*building),
                )
            }
            Command::ClearArea { a, b, pick } => {
                let pv = self.preview_clear(*a, *b, *pick);
                let payer = match (pv.buildings.first(), pv.props.first()) {
                    (Some(b), _) => self.council_of_building(*b),
                    // Props only: the council where the first one stands.
                    (None, Some(p)) => self.council_at(self.props.list[*p as usize].at),
                    (None, None) => return None,
                };
                let mut what = Vec::new();
                if !pv.buildings.is_empty() {
                    what.push(format!("{} buildings demolished", pv.buildings.len()));
                }
                if !pv.props.is_empty() {
                    what.push(format!("{} props taken away", pv.props.len()));
                }
                (what.join(" and "), pv.cost_p, payer)
            }
            _ => return None,
        };
        if p == 0 {
            return None;
        }
        Some(Quote {
            what,
            p,
            lights: None,
            crossings: vec![],
            payer: at,
            grant: None,
        })
    }

    /// Every demolished building is gone from the map and its places with
    /// it.
    pub(crate) fn demolition_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        for d in &self.demolition.gone {
            let b = d.building;
            if b.index() >= self.buildings.len() {
                v.push(format!("demolished {b} does not exist"));
                continue;
            }
            if self.graph.footprints.iter().any(|f| f.building == b) {
                v.push(format!("demolished {b} still has a footprint"));
            }
            if self
                .places
                .iter()
                .any(|p| p.building == b && p.kind != PlaceKind::Gone)
            {
                v.push(format!("demolished {b} still has a place in use"));
            }
            if self
                .households
                .iter()
                .any(|h| !h.members.is_empty() && self.place(h.home).building == b)
            {
                v.push(format!("someone lives in demolished {b}"));
            }
        }
        for p in &self.places {
            if p.kind == PlaceKind::Gone && !self.demolished(p.building) {
                v.push(format!("{} is gone but its building stands", p.id));
            }
        }
        v
    }
}

#[cfg(test)]
#[path = "demolition_tests.rs"]
mod demolition_tests;
