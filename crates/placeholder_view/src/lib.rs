//! PLACEHOLDER VIEW ADAPTER.
//!
//! Turns read-only simulation state into simple visual records (positions in
//! metres, colours, labels) for any front end. It never mutates the world and
//! nothing in the simulation depends on it. Motion shown through this adapter is
//! the deterministic stand-in, not authored animation.

pub mod seam;

use ec_sim::geo::{EdgeKind, Mode};
use ec_sim::model::*;
use ec_sim::World;
use ec_sim_core::ids::*;
use ec_sim_core::PosMm;

pub const PLACEHOLDER_BANNER: &str =
    "PLACEHOLDER VIEW: boxes and capsules stand in for art; motion is a deterministic stand-in, not authored animation";

/// Ground-plane position in metres: x east, y north, z up.
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct P3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

pub fn p3(p: PosMm) -> P3 {
    P3 {
        x: p.x as f32 / 1000.0,
        y: p.y as f32 / 1000.0,
        z: p.z as f32 / 1000.0,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EdgeLook {
    Street,
    Footpath,
    ServiceLane,
    Yard,
    Temporary,
    Stair,
    Closed,
    Removed,
}

#[derive(Clone, Debug)]
pub struct EdgeVisual {
    pub id: EdgeId,
    pub a: P3,
    pub b: P3,
    pub look: EdgeLook,
    pub label: String,
}

#[derive(Clone, Debug)]
pub struct BuildingVisual {
    pub id: BuildingId,
    pub min: P3,
    pub max: P3,
    pub name: String,
    pub storeys: u32,
    pub is_shop: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResidentLook {
    Indoors,
    Walking,
    Working,
    /// In a car: the car is drawn, not the person.
    Driving,
    /// On the county bus: the bus is drawn, not the person.
    Riding,
    /// Waiting at a bus stop: drawn standing there.
    Waiting,
    /// At work in the towns beyond the map: not drawn.
    Away,
    /// Died or moved away: not drawn.
    Gone,
}

impl ResidentLook {
    /// Is the person drawn on the map as a figure?
    pub fn shown(self) -> bool {
        matches!(
            self,
            ResidentLook::Walking | ResidentLook::Working | ResidentLook::Waiting
        )
    }
}

#[derive(Clone, Debug)]
pub struct CarVisual {
    pub id: VehicleId,
    pub pos: P3,
    /// Being driven (otherwise parked).
    pub moving: bool,
}

#[derive(Clone, Debug)]
pub struct BusVisual {
    pub id: BusId,
    pub pos: P3,
    /// Which way it faces on the map (unit vector, x east, y north).
    pub heading: (f32, f32),
    /// People on board.
    pub riders: usize,
    /// Standing at a stop (otherwise moving or held).
    pub at_stop: bool,
}

#[derive(Clone, Debug)]
pub struct ResidentVisual {
    pub id: ResidentId,
    pub pos: P3,
    pub look: ResidentLook,
}

#[derive(Clone, Debug)]
pub struct PayloadVisual {
    pub id: PayloadId,
    pub pos: P3,
    pub owner: Support,
    pub committed: bool,
}

#[derive(Clone, Debug)]
pub struct AccessVisual {
    pub id: AccessId,
    pub pos: P3,
    pub kind: AccessKind,
}

#[derive(Clone, Debug)]
pub struct VisualFrame {
    pub banner: &'static str,
    pub edges: Vec<EdgeVisual>,
    pub buildings: Vec<BuildingVisual>,
    pub accesses: Vec<AccessVisual>,
    pub residents: Vec<ResidentVisual>,
    pub carts: Vec<(CartId, P3)>,
    pub payloads: Vec<PayloadVisual>,
    /// Cars on the map: parked at homes, or on the road. Cars in the towns
    /// are not drawn.
    pub cars: Vec<CarVisual>,
    pub buses: Vec<BusVisual>,
}

/// Static scenery: edges, buildings and access points.
pub fn scenery(w: &World) -> (Vec<EdgeVisual>, Vec<BuildingVisual>, Vec<AccessVisual>) {
    let edges = w
        .graph
        .edges
        .iter()
        .map(|e| EdgeVisual {
            id: e.id,
            a: p3(w.graph.node(e.a).pos),
            b: p3(w.graph.node(e.b).pos),
            look: if e.removed {
                EdgeLook::Removed
            } else if e.closed_by.is_some() {
                EdgeLook::Closed
            } else {
                match e.kind {
                    EdgeKind::Street => EdgeLook::Street,
                    EdgeKind::Footpath => EdgeLook::Footpath,
                    EdgeKind::ServiceLane => EdgeLook::ServiceLane,
                    EdgeKind::Yard => EdgeLook::Yard,
                    EdgeKind::TemporaryServiceAccess => EdgeLook::Temporary,
                    EdgeKind::Stair => EdgeLook::Stair,
                }
            },
            label: e.label.clone(),
        })
        .collect();
    let buildings = w
        .graph
        .footprints
        .iter()
        .map(|f| {
            let b = &w.buildings[f.building.index()];
            BuildingVisual {
                id: b.id,
                min: p3(f.min),
                max: p3(f.max),
                name: b.name.clone(),
                storeys: b
                    .units
                    .iter()
                    .map(|u| w.units[u.index()].floor + 1)
                    .max()
                    .unwrap_or(1)
                    .max(1),
                is_shop: w
                    .shops
                    .iter()
                    .any(|s| w.units[s.unit.index()].building == b.id),
            }
        })
        .collect();
    let accesses = w
        .accesses
        .iter()
        .map(|a| AccessVisual {
            id: a.id,
            pos: p3(w.graph.node(a.node).pos),
            kind: a.kind,
        })
        .collect();
    (edges, buildings, accesses)
}

/// Where someone waiting at a bus stop stands: spread 0.7 m apart along the
/// kerb either side of the stop (across the line from the kerb to the
/// shelter), earliest arrivals nearest, half a metre back. Display only.
fn queue_spot(w: &World, stop: PlaceId, who: ResidentId, kerb: P3) -> P3 {
    let i = w
        .bus
        .waiting
        .iter()
        .filter(|x| x.at == stop)
        .position(|x| x.who == who)
        .unwrap_or(0) as f32;
    let building = w.place(stop).building;
    let Some(f) = w.graph.footprints.iter().find(|f| f.building == building) else {
        return kerb;
    };
    let (lo, hi) = (p3(f.min), p3(f.max));
    let (dx, dy) = ((lo.x + hi.x) / 2.0 - kerb.x, (lo.y + hi.y) / 2.0 - kerb.y);
    let len = (dx * dx + dy * dy).sqrt();
    if len < 0.01 {
        return kerb;
    }
    let (ux, uy) = (dx / len, dy / len);
    let side = if (i as u32).is_multiple_of(2) {
        1.0
    } else {
        -1.0
    };
    let along = side * 0.7 * ((i + 1.0) / 2.0).floor();
    P3 {
        x: kerb.x + ux * 0.5 - uy * along,
        y: kerb.y + uy * 0.5 + ux * along,
        z: kerb.z,
    }
}

/// Which way a bus faces: the way it is moving, or along the road where it
/// stands. Display only.
fn bus_heading(w: &World, run: &Run, t: u64) -> (f32, f32) {
    let unit = |dx: i64, dy: i64| {
        let (x, y) = (dx as f32, dy as f32);
        let l = (x * x + y * y).sqrt();
        (l > 50.0).then(|| (x / l, y / l))
    };
    if let (Some(a), Some(b)) = (w.bus_pos_at(run.bus, t), w.bus_pos_at(run.bus, t + 2)) {
        if let Some(d) = unit(b.x - a.x, b.y - a.y) {
            return d;
        }
    }
    let here = w.graph.node(run.at).pos;
    for e in &w.graph.adjacency[run.at.index()] {
        let e = w.graph.edge(*e);
        if e.removed || !e.kind.allows(Mode::Car) {
            continue;
        }
        let o = w.graph.node(e.other(run.at)).pos;
        if let Some(d) = unit(o.x - here.x, o.y - here.y) {
            return d;
        }
    }
    (1.0, 0.0)
}

/// Dynamic state at the current tick. `alpha` in [0,1) interpolates toward the
/// next tick for display only.
pub fn frame(w: &World, alpha: f32) -> VisualFrame {
    let (edges, buildings, accesses) = scenery(w);
    let lerp = |a: P3, b: P3| P3 {
        x: a.x + (b.x - a.x) * alpha,
        y: a.y + (b.y - a.y) * alpha,
        z: a.z + (b.z - a.z) * alpha,
    };
    let (t0, t1) = (w.tick, w.tick + 1);
    let residents = w
        .residents
        .iter()
        .map(|r| {
            let (a, b) = (
                p3(w.resident_pos_at(r.id, t0)),
                p3(w.resident_pos_at(r.id, t1)),
            );
            let look = match r.state {
                ResState::At(p) if w.is_region(p) => ResidentLook::Away,
                ResState::At(p) if w.place(p).kind == PlaceKind::BusStop => ResidentLook::Waiting,
                ResState::Riding { .. } => ResidentLook::Riding,
                ResState::At(_) => ResidentLook::Indoors,
                ResState::Walking(_) => ResidentLook::Walking,
                ResState::Driving(_) => ResidentLook::Driving,
                ResState::WithCart { .. } => ResidentLook::Working,
                ResState::Gone => ResidentLook::Gone,
            };
            let pos = match (look, &r.state) {
                (ResidentLook::Waiting, ResState::At(stop)) => queue_spot(w, *stop, r.id, a),
                _ => lerp(a, b),
            };
            ResidentVisual {
                id: r.id,
                pos,
                look,
            }
        })
        .collect();
    let carts = w
        .carts
        .iter()
        .map(|c| {
            let (a, b) = (p3(w.cart_pos_at(c.id, t0)), p3(w.cart_pos_at(c.id, t1)));
            (c.id, lerp(a, b))
        })
        .collect();
    let payloads = w
        .payloads
        .iter()
        .map(|p| {
            let (a, b) = (
                p3(w.payload_pos_at(p.id, t0)),
                p3(w.payload_pos_at(p.id, t1)),
            );
            let mut pos = lerp(a, b);
            // Placeholder heights only (not authored clip constants).
            pos.z += match p.support {
                Support::DepotBench(_) => 0.5,
                Support::Hands(_) => 1.0,
                Support::Cart(_) => 0.7,
                Support::ReceivingPlatform(_) => 0.75,
            };
            PayloadVisual {
                id: p.id,
                pos,
                owner: p.support,
                committed: p.contents_committed,
            }
        })
        .collect();
    let mut cars = Vec::new();
    for v in &w.transport.vehicles {
        match v.state {
            VehicleState::Parked(p) if !w.is_region(p) => {
                // Parked beside the door, a little to one side.
                let mut pos = p3(w.graph.node(w.place(p).node).pos);
                pos.x += 2.5;
                cars.push(CarVisual {
                    id: v.id,
                    pos,
                    moving: false,
                });
            }
            VehicleState::Driven(d) => {
                let Some(t) = w.resident(d).state.trip() else {
                    continue;
                };
                let ((a, on_a), (b, on_b)) = (w.drive_pos(t, t0), w.drive_pos(t, t1));
                if on_a || on_b {
                    cars.push(CarVisual {
                        id: v.id,
                        pos: lerp(p3(a), p3(b)),
                        moving: true,
                    });
                }
            }
            _ => {}
        }
    }
    let mut buses = Vec::new();
    for run in &w.bus.runs {
        let (Some(a), Some(b)) = (w.bus_pos_at(run.bus, t0), w.bus_pos_at(run.bus, t1)) else {
            continue;
        };
        buses.push(BusVisual {
            id: run.bus,
            pos: lerp(p3(a), p3(b)),
            heading: bus_heading(w, run, t0),
            riders: run.riders.len(),
            at_stop: run.phase == RunPhase::AtStop,
        });
    }
    VisualFrame {
        banner: PLACEHOLDER_BANNER,
        edges,
        buildings,
        accesses,
        residents,
        carts,
        payloads,
        cars,
        buses,
    }
}
