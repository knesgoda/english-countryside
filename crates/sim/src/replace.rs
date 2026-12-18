//! Replacing buildings with others like them (register L1: GP-095 replace
//! asset tool; Section 78).
//!
//! PRD: "Replace selected compatible instances in bulk; preserve
//! transforms/identity as applicable and report exceptions."
//!
//! `ReplaceBuildings` ("replace") takes a box, the definition to replace
//! and the one to put in its place, and swaps every standing building of
//! the first kind whose front lies in the box. A swap keeps everything that
//! makes the building itself: its id and name, its homes, shops and
//! workplaces (so the people living or working there stay, and their
//! households, tenancies, jobs, businesses and history with them), where
//! its front stands and which way it faces (its plot's corners, on a zoned
//! plot). What changes is the definition: its size and shape, where its
//! doors are, how it looks, its era and style. The doors are laid out
//! again with their paths to the street.
//!
//! **Compatible** means like for like inside: the same homes, shops and
//! workplaces on the same floors (and as many people per home), the same
//! doors to them on the same floors, and the same jobs. A cottage can
//! become the stone cottage from a content pack, or itself built mirrored;
//! it cannot become a terrace pair (two homes for one) or a bakery. A
//! definition that is not like for like is refused before anything is
//! looked at, saying how the two differ.
//!
//! **Exceptions** are buildings of the right kind in the box that cannot be
//! swapped now; each is left as it is and named with the reason:
//! protected, a stop, station or the road to the region, a road joined to
//! its door, works under way, someone on their way there or back (or a
//! cart), not the parish's in Management, or the new one would not fit (it
//! would overlap a neighbour, sit on a way, need a street nearer its door,
//! stand on a field ...). It is all or nothing for each building, and the
//! command as a whole fails only if nothing could be swapped.
//!
//! In Management each swap is paid as rebuilding: taking the old building
//! down (Section 76's £80 a m² of floor) and building the new one (its
//! catalogue price, or £2,200 a m² of floor for a home, which has none),
//! by the council of the first building swapped. Creative
//! pays nothing. Undoable like any build (the history keeps the world
//! before). Nothing new is saved: the building's definition (already in
//! the save) changes, and its heritage record notes the day.

use crate::condition::Keeper;
use crate::construction::{Pose, Site};
use crate::content::BuildingDef;
use crate::demolition::GONE_NODE;
use crate::geo::EdgeKind;
use crate::model::*;
use crate::works::{Quote, WorksMode};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::PosMm;
use ec_sim_folk::people::ResState;

/// Building a home anew where no catalogue price is set: this much a m²
/// of floor (a tuning value inside the 2026 UK new-build range in the
/// build-cost guides, roughly £1,800 to £3,000 a m² for standard quality).
pub const REBUILD_P_PER_M2: i64 = 220_000;

/// What building `d` anew costs, pence.
pub fn rebuild_p(d: &BuildingDef) -> i64 {
    crate::works::building_price(d).unwrap_or_else(|| {
        d.width_mm * d.depth_mm / 1_000_000 * crate::works::storeys(d) as i64 * REBUILD_P_PER_M2
    })
}

/// What a replacement would do.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReplacePreview {
    /// Buildings that would be swapped, in id order.
    pub swapped: Vec<BuildingId>,
    /// Buildings of the kind in the box left as they are, and why.
    pub exceptions: Vec<(BuildingId, String)>,
    pub cost_p: i64,
}

/// A definition's inside, for "like for like": its units (floor, use,
/// place, people), its doors (kind, unit, floor) and its jobs.
#[allow(clippy::type_complexity)]
fn inside(
    d: &BuildingDef,
) -> (
    Vec<(u32, UnitUse, PlaceKind, u32)>,
    Vec<(AccessKind, usize, u32)>,
    Vec<(usize, &'static str, u64, u64, u32)>,
) {
    (
        d.units
            .iter()
            .map(|u| (u.floor, u.usage, u.place, u.capacity))
            .collect(),
        d.accesses
            .iter()
            .map(|a| (a.kind, a.unit, a.floor))
            .collect(),
        d.jobs
            .iter()
            .map(|j| (j.unit, j.title, j.start, j.end, j.days))
            .collect(),
    )
}

/// "1 home", "a shop and 1 home, 2 jobs".
fn summary(d: &BuildingDef) -> String {
    let homes = d
        .units
        .iter()
        .filter(|u| u.place == PlaceKind::Home)
        .count();
    let others = d.units.len() - homes;
    let mut parts = Vec::new();
    if homes > 0 {
        parts.push(format!("{homes} home{}", if homes == 1 { "" } else { "s" }));
    }
    if others > 0 {
        parts.push(format!(
            "{others} other unit{}",
            if others == 1 { "" } else { "s" }
        ));
    }
    parts.push(format!(
        "{} door{}",
        d.accesses.len(),
        if d.accesses.len() == 1 { "" } else { "s" }
    ));
    if !d.jobs.is_empty() {
        parts.push(format!(
            "{} job{}",
            d.jobs.len(),
            if d.jobs.len() == 1 { "" } else { "s" }
        ));
    }
    parts.join(", ")
}

/// Why `to` cannot take `from`'s place, if it cannot.
pub fn unlike(from: &BuildingDef, to: &BuildingDef) -> Option<String> {
    if inside(from) == inside(to) {
        return None;
    }
    let (a, b) = (summary(from), summary(to));
    Some(if a == b {
        format!(
            "{} and {} are not like for like inside (their homes, doors or jobs differ)",
            from.name, to.name
        )
    } else {
        format!(
            "{} has {a}; {} has {b}: not like for like",
            from.name, to.name
        )
    })
}

fn corners(a: PosMm, b: PosMm) -> (PosMm, PosMm) {
    (
        PosMm::new(a.x.min(b.x), a.y.min(b.y), 0),
        PosMm::new(a.x.max(b.x), a.y.max(b.y), 0),
    )
}

impl World {
    /// The doors of `b` and the landings above them.
    fn door_nodes(&self, b: BuildingId) -> Vec<NodeId> {
        let mut nodes: Vec<NodeId> = self.buildings[b.index()]
            .accesses
            .iter()
            .map(|a| self.accesses[a.index()].node)
            .collect();
        let mut i = 0;
        while i < nodes.len() {
            let n = nodes[i];
            for e in &self.graph.adjacency[n.index()] {
                let edge = self.graph.edge(*e);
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
        nodes.sort();
        nodes.dedup();
        nodes
    }

    /// The places in building `b` (for the panel and tests).
    pub fn places_of_building(&self, b: BuildingId) -> Vec<PlaceId> {
        self.places_of(b)
    }

    /// Where `b` stands, as it was placed (None: not recorded).
    fn site_of(&self, b: BuildingId, def: &BuildingDef) -> Option<Site> {
        let p = self.placement.placed.iter().find(|p| p.building == b)?;
        let pose = Pose {
            front: p.front,
            face: p.face,
        };
        if pose.corners(def).to_vec() == p.corners {
            return Some(Site::Pose(pose));
        }
        let c: [PosMm; 4] = p.corners.clone().try_into().ok()?;
        Some(Site::Shape(c))
    }

    /// The zoned plot `b` stands on, if any.
    fn plot_under_building(&self, b: BuildingId) -> Option<(u32, u32)> {
        for (zi, z) in self.zoning.zones.iter().enumerate() {
            for (pi, p) in z.plots.iter().enumerate() {
                if !p.removed && p.building == Some(b) {
                    return Some((zi as u32, pi as u32));
                }
            }
        }
        None
    }

    /// Why `b` cannot be swapped now (before trying to fit the new one).
    fn swap_refusal(&self, b: BuildingId) -> Option<String> {
        let name = &self.buildings[b.index()].name;
        if self.protected(b) {
            return Some("protected: lift its protection first (Shift+End)".to_string());
        }
        let places = self.places_of(b);
        if places.iter().any(|p| {
            matches!(
                self.place(*p).kind,
                PlaceKind::Gateway
                    | PlaceKind::Region
                    | PlaceKind::BusStop
                    | PlaceKind::Station
                    | PlaceKind::MetroStation
                    | PlaceKind::TramStop
                    | PlaceKind::Landmark
            )
        }) {
            return Some("stops, stations and the road to the region stay as they are".into());
        }
        let doors = self.door_nodes(b);
        for n in &doors {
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
        if self.project_on(b).is_some_and(|p| p.active())
            || places
                .iter()
                .any(|p| self.home_under_repair(*p) || self.redevelop_holds(*p))
        {
            return Some("works are under way there".into());
        }
        let uses = |nodes: &[NodeId]| nodes.iter().any(|n| doors.contains(n));
        let moving = self.residents.iter().any(|r| match &r.state {
            ResState::Walking(t) | ResState::Driving(t) => {
                places.contains(&t.to) || places.contains(&t.from) || uses(&t.route.nodes)
            }
            ResState::Riding { to, .. } => places.contains(to),
            _ => false,
        });
        if moving {
            return Some("someone is on their way there or back: try again in a moment".into());
        }
        // A fire being dealt with, or a crew on its way to the door
        // (review).
        if self.fires.fires.iter().any(|f| f.building == b && !f.done) {
            return Some("a fire is being dealt with there".into());
        }
        if self.emergency.responders.iter().any(|r| {
            r.at.is_some_and(|n| doors.contains(&n))
                || r.leg.as_ref().is_some_and(|l| uses(&l.route.nodes))
        }) {
            return Some("an emergency crew is at its door or on its way there".into());
        }
        if self.carts.iter().any(|c| {
            doors.contains(&c.node) || c.leg.as_ref().is_some_and(|l| uses(&l.route.nodes))
        }) {
            return Some("a cart is at its door or on its way there".into());
        }
        if self.works.mode == WorksMode::Management {
            let keeper = self.keeper_of(b);
            if keeper != Keeper::Parish {
                return Some(format!(
                    "{} {} it: in Management only they could rebuild it",
                    self.keeper_label(keeper),
                    match keeper {
                        Keeper::Business(_) => "keeps",
                        _ => "keep",
                    }
                ));
            }
        }
        let _ = name;
        None
    }

    /// Swap `b` for `to` (checked: like for like), or why not.
    fn swap(&mut self, b: BuildingId, to_id: &str, to: &BuildingDef) -> Result<(), String> {
        if let Some(why) = self.swap_refusal(b) {
            return Err(why);
        }
        let from = self.def_or_reason(&self.building_defs[b.index()].clone())?;
        let Some(site) = self.site_of(b, &from) else {
            return Err("where it stands was never recorded (it came with the map)".into());
        };
        let doors = self.door_nodes(b);
        let mut g = self.graph.clone();
        for n in &doors {
            for e in g.adjacency[n.index()].clone() {
                let k = g.edge(e).kind;
                if matches!(k, EdgeKind::Footpath | EdgeKind::Yard | EdgeKind::Stair) {
                    g.edges[e.index()].removed = true;
                }
            }
            g.nodes[n.index()].label = GONE_NODE.to_string();
        }
        g.footprints.retain(|f| f.building != b);
        // Its own plot's garden is its own.
        let (nodes, _) =
            self.plan_building(&mut g, to, site, self.plot_under_building(b), false)?;
        if let Some(f) = g.footprints.last_mut() {
            f.building = b;
        }
        self.graph = g;
        let name = self.buildings[b.index()].name.clone();
        let accesses = self.buildings[b.index()].accesses.clone();
        for (i, a) in accesses.iter().enumerate() {
            let ap = &mut self.accesses[a.index()];
            ap.node = nodes[i];
            ap.label = format!("{name} {}", to.accesses[i].label);
        }
        let units = self.buildings[b.index()].units.clone();
        for (i, u) in units.iter().enumerate() {
            self.units[u.index()].label = to.units[i].label.to_string();
        }
        for p in self.places.iter_mut().filter(|p| p.building == b) {
            p.node = self.accesses[p.access.index()].node;
        }
        self.building_defs[b.index()] = to_id.to_string();
        let corners = site.corners(to).to_vec();
        if let Some(p) = self.placement.placed.iter_mut().find(|p| p.building == b) {
            p.corners = corners;
        }
        let mirrored = self.building_defs[b.index()].ends_with(crate::looks::MIRRORED);
        self.looks_set_mirrored(b, mirrored);
        // Colours the new one cannot take go with the old fabric (review).
        let gone = self.looks_unsuited_go(b);
        self.condition_note(
            b,
            format!(
                "rebuilt as {} (was {}){}",
                article(to.name),
                article(from.name),
                if gone.is_empty() {
                    String::new()
                } else {
                    format!("; its {} colour went with the old one", gone.join(" and "))
                }
            ),
        );
        Ok(())
    }

    /// The point a replace box picks `b` by: its front as placed (the
    /// middle of its footprint if it came with the map). A box of just
    /// this point picks `b` alone.
    pub fn front_of(&self, b: BuildingId) -> Option<PosMm> {
        match self.placement.placed.iter().find(|p| p.building == b) {
            Some(p) => Some(p.front),
            None => self
                .graph
                .footprints
                .iter()
                .find(|f| f.building == b)
                .map(|f| PosMm::new((f.min.x + f.max.x) / 2, (f.min.y + f.max.y) / 2, 0)),
        }
    }

    /// What replacing every `from` with its front in the box a-b by `to`
    /// would do (or why it cannot be done at all).
    pub fn preview_replace(
        &self,
        from: &str,
        to: &str,
        a: PosMm,
        b: PosMm,
    ) -> Result<ReplacePreview, String> {
        let (_, td) = self.replace_defs(from, to)?;
        let (lo, hi) = corners(a, b);
        let mut pv = ReplacePreview::default();
        let mut w = self.clone();
        // In Management one council pays for a replace: what stands in
        // another council's villages is left (review).
        let mut payer = None;
        for bi in 0..self.buildings.len() {
            let bid = BuildingId(bi as u32);
            if self.building_defs[bi] != from || self.demolished(bid) {
                continue;
            }
            let Some(front) = self.front_of(bid) else {
                continue;
            };
            if front.x < lo.x || front.x > hi.x || front.y < lo.y || front.y > hi.y {
                continue;
            }
            if self.works.mode == WorksMode::Management {
                let c = self.council_of_building(bid);
                if payer.is_some_and(|p| p != c) && w.swap_refusal(bid).is_none() {
                    pv.exceptions.push((
                        bid,
                        "in another council's village: rebuild it on its own".into(),
                    ));
                    continue;
                }
            }
            match w.swap(bid, to, &td) {
                Ok(()) => {
                    pv.swapped.push(bid);
                    if self.works.mode == WorksMode::Management && payer.is_none() {
                        payer = Some(self.council_of_building(bid));
                    }
                    if self.works.mode == WorksMode::Management {
                        pv.cost_p += self.demolish_p(bid) + rebuild_p(&td);
                    }
                }
                Err(why) => pv.exceptions.push((bid, why)),
            }
        }
        Ok(pv)
    }

    /// The two definitions, checked.
    fn replace_defs(&self, from: &str, to: &str) -> Result<(BuildingDef, BuildingDef), String> {
        if from == to {
            return Err("That is the same building: nothing to replace".into());
        }
        let fd = self.def_or_reason(from)?;
        let td = self.def_or_reason(to)?;
        self.available_now(to)?;
        self.unlocked(to)?;
        if let Some(why) = unlike(&fd, &td) {
            return Err(why);
        }
        Ok((fd, td))
    }

    /// `ReplaceBuildings`.
    pub(crate) fn cmd_replace(
        &mut self,
        from: &str,
        to: &str,
        a: PosMm,
        b: PosMm,
    ) -> Result<String, String> {
        let pv = self.preview_replace(from, to, a, b)?;
        let (fd, td) = self.replace_defs(from, to)?;
        let names = |v: &[(BuildingId, String)], w: &World| {
            v.iter()
                .map(|(b, why)| format!("{} ({why})", w.buildings[b.index()].name))
                .collect::<Vec<_>>()
                .join("; ")
        };
        if pv.swapped.is_empty() {
            return Err(if pv.exceptions.is_empty() {
                format!("No {} stands with its front in that box", fd.name)
            } else {
                format!("Nothing replaced: {}", names(&pv.exceptions, self))
            });
        }
        // Swapped one after another, as the preview did (each may make room
        // for, or take room from, the next).
        for &bid in &pv.swapped {
            self.swap(bid, to, &td)
                .map_err(|e| format!("{}: {e}", self.buildings[bid.index()].name))?;
        }
        self.network_changed();
        let n = pv.swapped.len();
        let mut msg = format!(
            "Replaced {n} {} with {}{}",
            if n == 1 {
                fd.name.to_string()
            } else {
                format!("× {}", fd.name)
            },
            td.name,
            if n == 1 {
                format!(" ({})", self.buildings[pv.swapped[0].index()].name)
            } else {
                String::new()
            }
        );
        if !pv.exceptions.is_empty() {
            msg.push_str(&format!(
                "; left as they were: {}",
                names(&pv.exceptions, self)
            ));
        }
        Ok(msg)
    }

    pub(crate) fn replace_quote(&self, c: &Command) -> Option<Quote> {
        let Command::ReplaceBuildings { from, to, a, b } = c else {
            return None;
        };
        let pv = self.preview_replace(from, to, *a, *b).ok()?;
        let first = *pv.swapped.first()?;
        if pv.cost_p == 0 {
            return None;
        }
        Some(Quote {
            what: format!(
                "{} rebuilt as {}",
                pv.swapped.len(),
                self.def_or_reason(to).ok()?.name
            ),
            p: pv.cost_p,
            lights: None,
            crossings: vec![],
            payer: self.council_of_building(first),
            grant: None,
        })
    }

    /// The definitions `b` could be swapped for now: like for like inside,
    /// buildable in this era (mirror images too), for the panel: (id, name).
    pub fn replacements_for(&self, b: BuildingId) -> Vec<(String, String)> {
        let Some(id) = self.building_defs.get(b.index()) else {
            return vec![];
        };
        let Ok(from) = self.def_or_reason(id) else {
            return vec![];
        };
        let mut v = Vec::new();
        for d in self.all_defs() {
            for t in [
                d.id.to_string(),
                format!("{}{}", d.id, crate::looks::MIRRORED),
            ] {
                if t == *id {
                    continue;
                }
                let Ok(td) = self.def_or_reason(&t) else {
                    continue;
                };
                if self.available_now(&t).is_ok()
                    && self.unlocked(&t).is_ok()
                    && unlike(&from, &td).is_none()
                {
                    let name = if t.ends_with(crate::looks::MIRRORED) {
                        format!("{} (mirrored)", td.name)
                    } else {
                        td.name.to_string()
                    };
                    v.push((t, name));
                }
            }
        }
        v
    }
}

/// "a Cottage", "an Almshouse row".
fn article(name: &str) -> String {
    let vowel = name
        .chars()
        .next()
        .is_some_and(|c| "AEIOUaeiou".contains(c));
    format!("{} {name}", if vowel { "an" } else { "a" })
}

#[cfg(test)]
#[path = "replace_tests.rs"]
mod replace_tests;
