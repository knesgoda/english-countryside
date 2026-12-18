//! PLACEHOLDER VIEW ADAPTER.
//!
//! Turns read-only simulation state into simple visual records (positions in
//! metres, colours, labels) for any front end. It never mutates the world and
//! nothing in the simulation depends on it. Motion shown through this adapter is
//! the deterministic stand-in, not authored animation.

pub mod scene;
pub mod seam;
pub mod t31g4;
pub mod t33g4;
pub mod t34g4;
pub mod wildview;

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
    /// Its corners in order round it (front left, front right, back right,
    /// back left): turned off the square if it was placed at an angle.
    pub corners: [P3; 4],
    pub name: String,
    pub storeys: u32,
    /// A railway platform: drawn as a low slab people stand on.
    pub platform: bool,
    pub is_shop: bool,
}

impl BuildingVisual {
    /// Its width (front left to front right) and depth, metres.
    pub fn width_depth(&self) -> (f32, f32) {
        let d = |a: P3, b: P3| ((b.x - a.x).powi(2) + (b.y - a.y).powi(2)).sqrt();
        let c = &self.corners;
        (d(c[0], c[1]), d(c[0], c[3]))
    }

    /// The turn of its front from the east-west line, radians
    /// counter-clockwise (seen from above, north up).
    pub fn yaw(&self) -> f32 {
        let c = &self.corners;
        (c[1].y - c[0].y).atan2(c[1].x - c[0].x)
    }

    /// The middle of its footprint.
    pub fn centre(&self) -> P3 {
        let c = &self.corners;
        P3 {
            x: (c[0].x + c[2].x) / 2.0,
            y: (c[0].y + c[2].y) / 2.0,
            z: 0.0,
        }
    }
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
    /// Hurt in a collision and lying in the road until the crew are done.
    Down,
}

impl ResidentLook {
    /// Is the person drawn on the map as a standing figure? (Someone down
    /// at a collision is drawn by their scene, `scene::scenes`.)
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
    /// Middle of the car.
    pub pos: P3,
    /// Which way it faces on the map (unit vector, x east, y north).
    pub heading: (f32, f32),
    /// Being driven (otherwise parked).
    pub moving: bool,
    /// Braking or waiting for someone in the road.
    pub braking: bool,
}

/// A dog out of the house: on its lead behind someone, or loose.
#[derive(Clone, Debug)]
pub struct DogVisual {
    pub id: DogId,
    pub pos: P3,
    pub loose: bool,
    /// Hurt and lying in the road.
    pub down: bool,
}

/// An ambulance, police car or animal rescue van on the village roads.
#[derive(Clone, Debug)]
pub struct ServiceVisual {
    pub id: ResponderId,
    pub service: ec_sim::emergency::Service,
    /// Middle of the vehicle.
    pub pos: P3,
    /// Which way it faces on the map (unit vector, x east, y north).
    pub heading: (f32, f32),
    /// Its real size on the ground (m): length, width.
    pub size: (f32, f32),
    /// On blue lights.
    pub blue: bool,
    /// Pulled up at the scene, the crew at work.
    pub at_scene: bool,
    /// The recovery truck carrying a seized car.
    pub towing: bool,
}

/// Where a person or dog and a vehicle touched.
#[derive(Clone, Debug)]
pub struct IncidentVisual {
    pub id: IncidentId,
    pub pos: P3,
    pub harmless: bool,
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

/// A train on the branch line: each car's middle and heading, front first.
#[derive(Clone, Debug)]
pub struct TrainVisual {
    pub run: u32,
    pub cars: Vec<(P3, (f32, f32))>,
    pub riders: usize,
    /// Standing at a platform.
    pub at_station: bool,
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
    /// The railway's line (with bridge heights) and the trains on it.
    pub rail: Vec<P3>,
    pub trains: Vec<TrainVisual>,
    pub dogs: Vec<DogVisual>,
    pub incidents: Vec<IncidentVisual>,
    pub services: Vec<ServiceVisual>,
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
                corners: f.corners().map(p3),
                name: b.name.clone(),
                storeys: b
                    .units
                    .iter()
                    .map(|u| w.units[u.index()].floor + 1)
                    .max()
                    .unwrap_or(1)
                    .max(1),
                platform: w
                    .places
                    .iter()
                    .any(|p| p.building == b.id && p.kind == PlaceKind::Station),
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
        // A demolished building's doors are gone with it (Section 76).
        .filter(|a| !w.demolished(a.building))
        .map(|a| AccessVisual {
            id: a.id,
            pos: p3(w.graph.node(a.node).pos),
            kind: a.kind,
        })
        .collect();
    (edges, buildings, accesses)
}

/// The railway line and its trains on the map, `alpha` of the way from
/// tick `t0` to `t1` (the frame's; also the ride view's, Section 61).
pub fn rail_visuals(w: &World, t0: u64, t1: u64, alpha: f32) -> (Vec<P3>, Vec<TrainVisual>) {
    if w.rail.sections.is_empty() {
        return (vec![], vec![]);
    }
    let times = w.rail_times();
    let line: Vec<P3> = times.pts.iter().map(|p| p3(*p)).collect();
    let mut trains = Vec::new();
    for r in &w.rail.runs {
        let (Some(a), Some(b)) = (
            ec_sim::rail::train_chain_at(r, t0),
            ec_sim::rail::train_chain_at(r, t1),
        ) else {
            continue;
        };
        let chain = a as f32 + (b - a) as f32 * alpha;
        // Which way it is going: out along the line until the end, then
        // back.
        let back = r
            .calls
            .iter()
            .position(|c| c.half == ec_sim::rail::Half::End)
            .is_some_and(|e| (r.next as usize) > e || r.calls[e].departed.is_some());
        let dir = if back { -1.0 } else { 1.0 };
        let car_m = ec_sim::rail::CAR_LEN_MM as f32;
        let len = times.length() as f32;
        // The train's place on the line is its middle, so a train standing
        // at a platform fills it from the middle out.
        let half = r.cars as f32 / 2.0;
        let cars = (0..r.cars)
            .map(|k| {
                let mid = (chain - dir * car_m * (k as f32 + 0.5 - half)).clamp(0.0, len);
                let at = |c: f32| p3(times.pos(c.clamp(0.0, len) as i64));
                let (p, q) = (at(mid - 1000.0), at(mid + 1000.0));
                let (dx, dy) = ((q.x - p.x) * dir, (q.y - p.y) * dir);
                let n = (dx * dx + dy * dy).sqrt().max(1e-3);
                (at(mid), (dx / n, dy / n))
            })
            .collect();
        trains.push(TrainVisual {
            run: r.id,
            cars,
            riders: r.riders.len(),
            at_station: r.phase == ec_sim::rail::TrainPhase::AtStation,
        });
    }
    (line, trains)
}

/// How high a platform stands above the rails (Network Rail's standard
/// 915 mm).
pub const PLATFORM_HEIGHT_M: f32 = 0.915;

/// Where someone waiting for a train stands: spread along the platform in
/// the order they came, from its middle outwards.
fn platform_spot(w: &World, station: PlaceId, who: ResidentId, entrance: P3) -> P3 {
    let i = w
        .rail
        .waiting
        .iter()
        .filter(|x| x.at == station)
        .position(|x| x.who == who)
        .unwrap_or(0) as f32;
    let building = w.place(station).building;
    let Some(f) = w.graph.footprints.iter().find(|f| f.building == building) else {
        return entrance;
    };
    let (lo, hi) = (p3(f.min), p3(f.max));
    let (cx, cy) = ((lo.x + hi.x) / 2.0, (lo.y + hi.y) / 2.0);
    let side = if (i as u32).is_multiple_of(2) {
        1.0
    } else {
        -1.0
    };
    let along = side * 1.2 * ((i + 1.0) / 2.0).floor();
    let (dx, dy) = (hi.x - lo.x, hi.y - lo.y);
    let (x, y) = if dx >= dy {
        (cx + along.clamp(-dx / 2.0 + 0.5, dx / 2.0 - 0.5), cy)
    } else {
        (cx, cy + along.clamp(-dy / 2.0 + 0.5, dy / 2.0 - 0.5))
    };
    P3 {
        x,
        y,
        z: entrance.z + PLATFORM_HEIGHT_M,
    }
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

/// A vehicle in the traffic model, `alpha` of the way through this tick:
/// its middle, which way it faces and whether it is braking.
fn vehicle_body(w: &World, id: MoverId, alpha: f32) -> Option<(P3, (f32, f32), bool)> {
    let (t0, t1) = (w.tick, w.tick + 1);
    let lerp = |a: P3, b: P3| P3 {
        x: a.x + (b.x - a.x) * alpha,
        y: a.y + (b.y - a.y) * alpha,
        z: a.z + (b.z - a.z) * alpha,
    };
    let (Some((fa, ra, on_a)), Some((fb, rb, on_b))) =
        (w.vehicle_body_at(id, t0), w.vehicle_body_at(id, t1))
    else {
        return None;
    };
    let (front, rear) = (lerp(p3(fa), p3(fb)), lerp(p3(ra), p3(rb)));
    let (dx, dy) = (front.x - rear.x, front.y - rear.y);
    let l = (dx * dx + dy * dy).sqrt();
    let heading = if l > 0.05 {
        (dx / l, dy / l)
    } else {
        (1.0, 0.0)
    };
    let mid = P3 {
        x: (front.x + rear.x) / 2.0,
        y: (front.y + rear.y) / 2.0,
        z: (front.z + rear.z) / 2.0,
    };
    Some((mid, heading, on_a || on_b))
}

/// The buses on the map, `alpha` of the way through this tick (the
/// frame's; also the ride view's, Section 61).
pub fn bus_visuals(w: &World, alpha: f32) -> Vec<BusVisual> {
    let (t0, t1) = (w.tick, w.tick + 1);
    let lerp = |a: P3, b: P3| P3 {
        x: a.x + (b.x - a.x) * alpha,
        y: a.y + (b.y - a.y) * alpha,
        z: a.z + (b.z - a.z) * alpha,
    };
    let body = |id: MoverId| vehicle_body(w, id, alpha);
    let mut buses = Vec::new();
    for run in &w.bus.runs {
        if let Some((pos, heading, _)) = body(MoverId::Bus(run.bus)) {
            buses.push(BusVisual {
                id: run.bus,
                pos,
                heading,
                riders: run.riders.len(),
                at_stop: run.phase == RunPhase::AtStop,
            });
            continue;
        }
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
    buses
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
            // On foot (or out in the road): their body, on their side of
            // the street and on its crossings; otherwise where they are.
            let out = w.in_road_now(Actor::Resident(r.id), t0);
            let body = |t: u64| {
                if out || matches!(r.state, ResState::Walking(_)) {
                    if let Some(p) = w.actor_body_at(Actor::Resident(r.id), t) {
                        return p3(p);
                    }
                }
                p3(w.resident_pos_at(r.id, t))
            };
            let (a, b) = (body(t0), body(t1));
            let look = match r.state {
                _ if w.is_down(Actor::Resident(r.id)) => ResidentLook::Down,
                _ if out => ResidentLook::Walking,
                // In an ambulance or in hospital: the ambulance is drawn.
                ResState::Care { .. } => ResidentLook::Away,
                // Aboard the fire engine: the engine is drawn.
                ResState::Crew { .. } | ResState::Patient { .. } => ResidentLook::Away,
                ResState::At(p) if w.is_region(p) => ResidentLook::Away,
                ResState::At(p) if w.place(p).kind == PlaceKind::BusStop => ResidentLook::Waiting,
                ResState::At(p) if w.place(p).kind == PlaceKind::Station => ResidentLook::Waiting,
                ResState::At(p)
                    if matches!(
                        w.place(p).kind,
                        PlaceKind::MetroStation | PlaceKind::TramStop
                    ) =>
                {
                    ResidentLook::Waiting
                }
                ResState::Riding { .. } => ResidentLook::Riding,
                // On the metro or a tram: seated where it is (Section 46).
                ResState::Line { .. } => ResidentLook::Riding,
                // On a train: the train is drawn.
                ResState::Train { .. } => ResidentLook::Away,
                ResState::At(_) => ResidentLook::Indoors,
                ResState::Walking(_) => ResidentLook::Walking,
                ResState::Driving(_) => ResidentLook::Driving,
                ResState::WithCart { .. } => ResidentLook::Working,
                ResState::Gone => ResidentLook::Gone,
            };
            let pos = match (look, &r.state) {
                (ResidentLook::Waiting, ResState::At(st))
                    if w.place(*st).kind == PlaceKind::Station =>
                {
                    platform_spot(w, *st, r.id, a)
                }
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
    // A vehicle's box on its lane: its middle and heading.
    let body = |id: MoverId| vehicle_body(w, id, alpha);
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
                    heading: (1.0, 0.0),
                    moving: false,
                    braking: false,
                });
            }
            VehicleState::Driven(d) => {
                if w.resident(d).state.trip().is_none() {
                    continue;
                }
                let id = MoverId::Car(v.id);
                let braking = w.traffic.mover(id).is_some_and(|m| m.brake.is_some());
                if let Some((pos, heading, on)) = body(id) {
                    if on {
                        cars.push(CarVisual {
                            id: v.id,
                            pos,
                            heading,
                            moving: true,
                            braking,
                        });
                    }
                    continue;
                }
                let ((a, on_a), (b, on_b)) = (w.drive_pos(d, t0), w.drive_pos(d, t1));
                if on_a || on_b {
                    cars.push(CarVisual {
                        id: v.id,
                        pos: lerp(p3(a), p3(b)),
                        heading: (1.0, 0.0),
                        moving: true,
                        braking,
                    });
                }
            }
            _ => {}
        }
    }
    let mut dogs = Vec::new();
    for d in w.dogs.iter().filter(|d| !d.gone) {
        let loose = w.in_road_now(Actor::Dog(d.id), t0);
        if d.with.is_none() && !loose {
            continue;
        }
        let (Some(a), Some(b)) = (
            w.actor_body_at(Actor::Dog(d.id), t0),
            w.actor_body_at(Actor::Dog(d.id), t1),
        ) else {
            continue;
        };
        dogs.push(DogVisual {
            id: d.id,
            pos: lerp(p3(a), p3(b)),
            loose,
            down: w.is_down(Actor::Dog(d.id)),
        });
    }
    let incidents = w
        .contact
        .incidents
        .iter()
        .map(|i| IncidentVisual {
            id: i.id,
            pos: p3(i.pos),
            harmless: i.harmless,
        })
        .collect();
    let buses = bus_visuals(w, alpha);
    let (rail, trains) = rail_visuals(w, t0, t1, alpha);
    let mut services = Vec::new();
    for r in &w.emergency.responders {
        let id = MoverId::Service(r.id);
        if let Some((pos, heading, _)) = body(id) {
            let (l, wd) = ec_sim::responders::responder_size(r.service);
            services.push(ServiceVisual {
                id: r.id,
                service: r.service,
                pos,
                heading,
                size: (l as f32 / 1000.0, wd as f32 / 1000.0),
                blue: r.blue,
                at_scene: r.phase == ec_sim::emergency::Stage::OnScene,
                towing: w.towing(r.id).is_some(),
            });
        }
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
        rail,
        trains,
        dogs,
        incidents,
        services,
    }
}
