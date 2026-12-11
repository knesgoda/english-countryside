//! Going round a collision (SYS-27 COL-03; T-31 G2 part 3).
//!
//! While a scene is open, its road is blocked to traffic. A driver who has
//! a junction still to come before the scene, and another way from there to
//! where they are going, takes it:
//!
//! - when the scene opens (word gets round: everyone on the move knows at
//!   once),
//! - at each junction they reach while it stays open,
//! - and a drive planned while it is open goes round from the start.
//!
//! Of the ways round, the shortest. A driver with no junction left before
//! the scene, or no other way (a dead end, a road the only way out), waits
//! behind the cordon as before (Section 14) and goes on when it clears.
//! The emergency services and buses keep their routes: the services are
//! let through to the scene, and a bus keeps to its stops.
//!
//! Records here (`detours` save chunk, written only once someone has gone
//! round): how many drivers went round each case, and how much further
//! they drove.

use crate::geo::Mode;
use crate::model::*;
use crate::transport::kerb_path;
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, Route};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Detours {
    /// Drivers who went another way round, by case (index = case index).
    pub went_round: Vec<u32>,
    /// How much further they drove between them (m), by case.
    pub extra_m: Vec<i64>,
}
persist_struct!(Detours {
    went_round,
    extra_m
});

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.detours);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Detours, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.detours != Detours::default()
}

/// `route` as far as node `j`, then `alt` (from node `j`), then the walk
/// from the kerb to the door (`tail`, door to kerb as `kerb_path` gives it).
fn splice(g: &crate::geo::Graph, route: &Route, j: usize, alt: &Route, tail: &Route) -> Route {
    let mut nodes: Vec<NodeId> = route.nodes[..=j].to_vec();
    let mut edges: Vec<EdgeId> = route.edges[..j].to_vec();
    nodes.extend(alt.nodes.iter().skip(1));
    edges.extend(alt.edges.iter());
    for (i, n) in tail.nodes.iter().rev().enumerate().skip(1) {
        nodes.push(*n);
        edges.push(tail.edges[tail.edges.len() - i]);
    }
    let length_mm = edges.iter().map(|e| g.edge(*e).length_mm).sum();
    Route {
        nodes,
        edges,
        length_mm,
    }
}

impl World {
    /// The road sections where an open scene stands (sorted, once each).
    pub(crate) fn scene_edges(&self) -> Vec<EdgeId> {
        let mut v: Vec<EdgeId> = self
            .emergency
            .cases
            .iter()
            .filter(|c| c.open())
            .map(|c| c.scene.edge)
            .collect();
        v.sort();
        v.dedup();
        v
    }

    /// The open case whose scene is on `e`, if any (the oldest).
    fn case_on(&self, e: EdgeId) -> Option<usize> {
        self.emergency
            .cases
            .iter()
            .position(|c| c.open() && c.scene.edge == e)
    }

    /// The first open scene on `route` after `from_mm` along it: its
    /// edge's index in the route.
    fn scene_ahead(&self, route: &Route, from_mm: i64, avoid: &[EdgeId]) -> Option<usize> {
        let mut cum = 0i64;
        for (i, e) in route.edges.iter().enumerate() {
            let len = self.graph.edge(*e).length_mm;
            if cum + len > from_mm && avoid.binary_search(e).is_ok() {
                return Some(i);
            }
            cum += len;
        }
        None
    }

    /// A drive from node `a` to node `b` planned now: round any open scene
    /// if there is a way, otherwise the usual way (it will wait at the
    /// cordon). Counts a driver who goes round.
    pub(crate) fn drive_path_now(
        &mut self,
        a: NodeId,
        b: NodeId,
    ) -> Result<Route, crate::geo::RouteFail> {
        let usual = crate::transport::drive_path(&mut self.graph, a, b)?;
        if !self.emergency.cases.iter().any(|c| c.open()) {
            return Ok(usual);
        }
        let avoid = self.scene_edges();
        let Some(s) = self.scene_ahead(&usual, 0, &avoid) else {
            return Ok(usual);
        };
        let (Some(head), Some(tail)) = (kerb_path(&self.graph, a), kerb_path(&self.graph, b))
        else {
            return Ok(usual);
        };
        let (ka, kb) = (*head.nodes.last().unwrap(), *tail.nodes.last().unwrap());
        let Some(mid) = self.graph.route_avoiding(ka, kb, Mode::Car, &avoid) else {
            return Ok(usual);
        };
        let j = head.edges.len();
        let round = splice(&self.graph, &head, j, &mid, &tail);
        let ci = self.case_on(usual.edges[s]);
        if let Some(ci) = ci {
            self.went_round(ci, round.length_mm - usual.length_mm, &mid);
        }
        Ok(round)
    }

    /// Car `id` before it goes on: if an open scene is on its way and it
    /// can still turn off before it (a junction it has not been let
    /// through yet), it takes the shortest other way. True if it did (its
    /// motion is set again).
    pub(crate) fn scene_detour(&mut self, id: MoverId) -> bool {
        let MoverId::Car(v) = id else {
            return false;
        };
        if !self.emergency.cases.iter().any(|c| c.open()) {
            return false;
        }
        let VehicleState::Driven(rid) = self.transport.vehicles[v.index()].state else {
            return false;
        };
        let ResState::Driving(t) = &self.resident(rid).state else {
            return false;
        };
        let (route, to) = (t.route.clone(), t.to);
        let Some(m) = self.traffic.mover(id).cloned() else {
            return false;
        };
        if m.brake.is_some() {
            return false;
        }
        let avoid = self.scene_edges();
        let here = m.mm_at(self.tick);
        let Some(s) = self.scene_ahead(&route, here, &avoid) else {
            return false;
        };
        // Where it can still turn off: junctions it has yet to be let
        // through, up to the start of the scene's road.
        let turns: Vec<usize> = m
            .controls
            .iter()
            .skip(m.next as usize)
            .map(|c| c.at as usize)
            .filter(|j| (1..=s).contains(j))
            .collect();
        if turns.is_empty() {
            return false;
        }
        let Some(tail) = kerb_path(&self.graph, self.place(to).node) else {
            return false;
        };
        let kb = *tail.nodes.last().unwrap();
        let mut best: Option<(Route, Route)> = None;
        for j in turns {
            let Some(alt) = self.graph.route_via_avoiding(
                route.edges[j - 1],
                route.nodes[j],
                kb,
                Mode::Car,
                &avoid,
            ) else {
                continue;
            };
            let r = splice(&self.graph, &route, j, &alt, &tail);
            if best.as_ref().is_none_or(|b| r.length_mm < b.0.length_mm) {
                best = Some((r, alt));
            }
        }
        let Some((round, alt)) = best else {
            return false;
        };
        if let Some(ci) = self.case_on(route.edges[s]) {
            self.went_round(ci, round.length_mm - route.length_mm, &alt);
        }
        if let ResState::Driving(t) = &mut self.residents[rid.index()].state {
            t.route = round.clone();
        }
        self.set_motion(id, &round, m.start, m.waited, m.speed, m.length_mm);
        true
    }

    /// Someone went round the scene of case `ci`, `extra_mm` further, by
    /// `alt`. The case says so the first time.
    fn went_round(&mut self, ci: usize, extra_mm: i64, alt: &Route) {
        let d = &mut self.detours;
        if d.went_round.len() <= ci {
            d.went_round.resize(ci + 1, 0);
            d.extra_m.resize(ci + 1, 0);
        }
        d.went_round[ci] += 1;
        d.extra_m[ci] += extra_mm.max(0) / 1000;
        if d.went_round[ci] == 1 {
            let road = self.emergency.cases[ci].scene.road.clone();
            let mut by: Vec<String> = Vec::new();
            for e in &alt.edges {
                let l = &self.graph.edge(*e).label;
                if *l != road && !by.contains(l) {
                    by.push(l.clone());
                }
            }
            let by = match by.first() {
                Some(l) => format!(" by {l}"),
                None => String::new(),
            };
            self.case_note(ci, format!("traffic going another way round{by}"));
        }
    }

    /// "4 drivers went round (1.2 km further)" for case `ci`.
    pub fn detour_line(&self, ci: usize) -> Option<String> {
        let n = *self.detours.went_round.get(ci)?;
        if n == 0 {
            return None;
        }
        let m = self.detours.extra_m[ci];
        Some(format!(
            "{n} {} went round ({}.{} km further between them)",
            if n == 1 { "driver" } else { "drivers" },
            m / 1000,
            (m % 1000) / 100
        ))
    }

    pub(crate) fn detour_violations(&self) -> Vec<String> {
        let d = &self.detours;
        let mut v = Vec::new();
        if d.went_round.len() != d.extra_m.len() {
            v.push("detour records out of step".into());
        }
        if d.went_round.len() > self.emergency.cases.len() {
            v.push("detours recorded for a case that does not exist".into());
        }
        v
    }
}
