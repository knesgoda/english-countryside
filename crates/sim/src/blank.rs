//! A blank map: open country with one road to the wider region. Everything
//! else is built by the player through commands.

use crate::geo::EdgeKind;
use crate::model::*;
use crate::world::{Event, MotionAuthority, World};
use ec_sim_core::ids::*;
use ec_sim_core::PosMm;
use std::collections::BTreeMap;

/// Half extents of the blank map, millimetres.
pub const MAP_HALF_X: i64 = 400_000;
pub const MAP_HALF_Y: i64 = 300_000;

impl World {
    /// A world with no content at tick 0.
    pub fn empty(seed: u64) -> World {
        World {
            seed,
            tick: 0,
            motion: MotionAuthority::StandIn,
            graph: Default::default(),
            buildings: vec![],
            building_defs: vec![],
            units: vec![],
            accesses: vec![],
            places: vec![],
            shops: vec![],
            households: vec![],
            residents: vec![],
            jobs: vec![],
            carts: vec![],
            payloads: vec![],
            shipments: vec![],
            repairs: vec![],
            depot_stock: 0,
            ledger: vec![],
            journal: vec![],
            events: BTreeMap::new(),
            event_seq: 0,
            settlement: Default::default(),
            roads: vec![],
            junctions: Default::default(),
            finance: Default::default(),
            life: Default::default(),
            transport: Default::default(),
            bus: Default::default(),
            traffic: Default::default(),
            walkers: Default::default(),
            contact: Default::default(),
            dogs: Vec::new(),
            partitions: Default::default(),
            health: Default::default(),
            emergency: Default::default(),
            police: Default::default(),
            aid: Default::default(),
            detours: Default::default(),
            controls: Default::default(),
            weather: Default::default(),
            water: Default::default(),
            water_ways: Vec::new(),
            farm: Default::default(),
            sheep: Default::default(),
            damage: Default::default(),
            works: Default::default(),
            regional: Default::default(),
            funerals: Default::default(),
            calendar: Default::default(),
            condition: Default::default(),
            defences: Default::default(),
            winter: Default::default(),
            region: Default::default(),
            shared: Default::default(),
            fires: Default::default(),
            medical: Default::default(),
            rail: Default::default(),
            grants: Default::default(),
            tenure: Default::default(),
            gateway: Default::default(),
            visitors: Default::default(),
            utilities: Default::default(),
            lines: Default::default(),
            fidelity: Default::default(),
            packs: Default::default(),
            wildlife: Default::default(),
            wild_journal: Default::default(),
            housing: Default::default(),
            delegation: Default::default(),
            placement: Default::default(),
            zoning: Default::default(),
            jedits: Default::default(),
            redevelop: Default::default(),
            castles: Default::default(),
            landmarks: Default::default(),
            surface: Default::default(),
            conurbs: Default::default(),
            masterplan: Default::default(),
            community: Default::default(),
            safety: Default::default(),
            terrain: Default::default(),
            looks: Default::default(),
            demolition: Default::default(),
            ponds: Default::default(),
            road_design: Default::default(),
            props: Default::default(),
            ground_paint: Default::default(),
            modules: Default::default(),
            hog_gaps: Default::default(),
            unlocks: Default::default(),
            speeds: Default::default(),
            carers: Default::default(),
            lie: Default::default(),
            trace: vec![],
            trace_enabled: false,
            rejected_motion: 0,
            walk_comp: Default::default(),
            walk_comp_built: Default::default(),
            walk_routes: Default::default(),
            walk_kerb_cache: Default::default(),
            dog_index: Default::default(),
            places_by_kind: Default::default(),
            utility_net: Default::default(),
            school_roll: None,
            jobs_at: Default::default(),
            bus_times: Default::default(),
            rail_times: Default::default(),
            lines_cache: Default::default(),
            wild_ground: Default::default(),
            profile: None,
            incident_of_pair: None,
        }
    }

    /// Open country with a regional road coming in from the east edge.
    pub fn blank(seed: u64) -> World {
        let mut w = World::empty(seed);
        let g = &mut w.graph;
        let edge_of_map = g.add_node(PosMm::new(MAP_HALF_X, 0, 0), "county boundary");
        let road_end = g.add_node(
            PosMm::new(MAP_HALF_X - 100_000, 0, 0),
            "end of the regional road",
        );
        g.add_edge(edge_of_map, road_end, EdgeKind::Street, "Regional road");
        let bid = BuildingId(0);
        let uid = UnitId(0);
        let aid = AccessId(0);
        w.units.push(Unit {
            id: uid,
            building: bid,
            floor: 0,
            usage: UnitUse::Workplace,
            label: "Road to the region".into(),
        });
        w.accesses.push(AccessPoint {
            id: aid,
            building: bid,
            unit: uid,
            kind: AccessKind::Public,
            node: edge_of_map,
            label: "regional road".into(),
        });
        w.buildings.push(Building {
            id: bid,
            name: "The wider region".into(),
            units: vec![uid],
            accesses: vec![aid],
        });
        w.building_defs.push("ec.gateway".into());
        w.places.push(Place {
            id: PlaceId(0),
            name: "The wider region".into(),
            kind: PlaceKind::Gateway,
            building: bid,
            unit: uid,
            access: aid,
            node: edge_of_map,
        });
        w.schedule(0, Event::PlanDay { day: 1 });
        w.settlement.ticking = true;
        w.schedule(0, Event::SettlementTick);
        w.start_economy();
        w.start_lifecycle();
        w.start_transport();
        w
    }
}
