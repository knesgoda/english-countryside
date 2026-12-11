//! The frozen 100-resident acceptance fixture: a small English high street with
//! one shop that has a home above it and one designated rear service approach.
//!
//! Construction order is fixed, so every ID below is stable for a given seed.

use crate::geo::{EdgeKind, Footprint, Graph};
use crate::model::*;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::at;
use ec_sim_core::{PosMm, SimRng, Tick, TICKS_PER_HOUR, TICKS_PER_MINUTE};

/// Frozen seed for the acceptance run. Change only with a recorded decision.
pub const ACCEPTANCE_SEED: u64 = 0x00EC_0001_5EED;
pub const FIXTURE_NAME: &str = "village100-rear-lane-repair";
/// v2 (T-22 G1 audit): the flat above the Stores is reached by a stair to a
/// first-floor landing (it had its door at street level), and no house
/// stands on Mill Lane (the lane ran through 39 High Street).
pub const FIXTURE_VERSION: u32 = 2;
pub const RESIDENT_COUNT: usize = 100;
pub const HOUSEHOLD_COUNT: usize = 40;

/// Stable handles into the fixture that tests and the front end rely on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FixtureRefs {
    pub shop: ShopId,
    pub shop_building: BuildingId,
    pub shop_place: PlaceId,
    pub flat_place: PlaceId,
    pub shop_household: HouseholdId,
    pub public_access: AccessId,
    pub residential_access: AccessId,
    pub service_access: AccessId,
    pub rear_lane: EdgeId,
    pub repair: RepairId,
    pub depot_place: PlaceId,
    pub cart: CartId,
    pub shipments: Vec<ShipmentId>,
    /// Street node at the mouth of the side passage beside the shop.
    pub side_passage_street: NodeId,
    /// Side gate of the shop's rear yard, reachable through the passage.
    pub yard_side_gate: NodeId,
    /// High Street node directly in front of the shop (an invalid temp-access start).
    pub street_in_front: NodeId,
    pub rear_yard: NodeId,
}

pub fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

pub(crate) const SURNAMES: &[&str] = &[
    "Ashby",
    "Bramley",
    "Cotter",
    "Dunmore",
    "Ellery",
    "Fairbairn",
    "Gosling",
    "Hartley",
    "Ingram",
    "Jessop",
    "Kemble",
    "Lacey",
    "Marlow",
    "Nettleton",
    "Oakes",
    "Pennock",
    "Quarrie",
    "Rudd",
    "Selwood",
    "Tarrant",
    "Underhill",
    "Vowles",
    "Whitlock",
    "Yeoman",
    "Abbott",
    "Bellamy",
    "Coombe",
    "Daubeney",
    "Elsworth",
    "Froome",
    "Gaunt",
    "Heddle",
    "Ivey",
    "Juby",
    "Kittow",
    "Lugg",
    "Moxey",
    "Norris",
    "Orchard",
    "Pitman",
];
pub(crate) const GIVEN: &[&str] = &[
    "Ada", "Albert", "Alice", "Arthur", "Beatrice", "Bertie", "Clara", "Cyril", "Daisy", "Edwin",
    "Edith", "Ernest", "Florence", "Frank", "Grace", "Harold", "Hazel", "Imogen", "Ivy", "Jack",
    "Joan", "Leonard", "Lily", "Mabel", "Martha", "Neville", "Olive", "Percy", "Phyllis", "Ralph",
    "Rose", "Sidney", "Stanley", "Thea", "Violet", "Walter", "Winifred", "Wilf", "Amos", "Nell",
];

struct Builder {
    w: World,
    rng: SimRng,
}

impl Builder {
    fn node(&mut self, x: i64, y: i64, label: &str) -> NodeId {
        self.w.graph.add_node(m(x, y), label)
    }
    fn edge(&mut self, a: NodeId, b: NodeId, k: EdgeKind, label: &str) -> EdgeId {
        self.w.graph.add_edge(a, b, k, label)
    }
    fn building(&mut self, name: &str, fp: Option<(i64, i64, i64, i64)>) -> BuildingId {
        let id = BuildingId(self.w.buildings.len() as u32);
        self.w.buildings.push(Building {
            id,
            name: name.into(),
            units: vec![],
            accesses: vec![],
        });
        self.w.building_defs.push("ec.legacy".into());
        if let Some((x0, y0, x1, y1)) = fp {
            self.w.graph.footprints.push(Footprint {
                building: id,
                min: m(x0, y0),
                max: m(x1, y1),
            });
        }
        id
    }
    fn unit(&mut self, b: BuildingId, floor: u32, usage: UnitUse, label: &str) -> UnitId {
        let id = UnitId(self.w.units.len() as u32);
        self.w.units.push(Unit {
            id,
            building: b,
            floor,
            usage,
            label: label.into(),
        });
        self.w.buildings[b.index()].units.push(id);
        id
    }
    fn access(
        &mut self,
        b: BuildingId,
        u: UnitId,
        kind: AccessKind,
        node: NodeId,
        label: &str,
    ) -> AccessId {
        let id = AccessId(self.w.accesses.len() as u32);
        self.w.accesses.push(AccessPoint {
            id,
            building: b,
            unit: u,
            kind,
            node,
            label: label.into(),
        });
        self.w.buildings[b.index()].accesses.push(id);
        id
    }
    fn place(&mut self, name: &str, kind: PlaceKind, a: AccessId) -> PlaceId {
        let id = PlaceId(self.w.places.len() as u32);
        let ap = self.w.accesses[a.index()].clone();
        self.w.places.push(Place {
            id,
            name: name.into(),
            kind,
            building: ap.building,
            unit: ap.unit,
            access: a,
            node: ap.node,
        });
        id
    }
    /// A single-unit building entered through one door node joined to a street node.
    fn simple(
        &mut self,
        name: &str,
        kind: PlaceKind,
        door: (i64, i64),
        street: NodeId,
        fp: (i64, i64, i64, i64),
        usage: UnitUse,
    ) -> PlaceId {
        let b = self.building(name, Some(fp));
        let u = self.unit(b, 0, usage, name);
        let n = self.node(door.0, door.1, &format!("{name} door"));
        self.edge(n, street, EdgeKind::Footpath, &format!("{name} path"));
        let ak = if usage == UnitUse::Dwelling {
            AccessKind::Residential
        } else {
            AccessKind::Public
        };
        let a = self.access(b, u, ak, n, &format!("{name} {}", ak.label()));
        self.place(name, kind, a)
    }
}

fn nearest(g: &Graph, candidates: &[NodeId], p: PosMm) -> NodeId {
    *candidates
        .iter()
        .min_by_key(|n| (g.node(**n).pos.dist_mm(p), n.0))
        .unwrap()
}

/// Build the acceptance fixture for `seed`. Use `ACCEPTANCE_SEED` for acceptance runs.
pub fn build(seed: u64) -> (World, FixtureRefs) {
    let mut b = Builder {
        w: World::empty(seed),
        rng: SimRng::stream(seed, "fixture", 0),
    };

    // ---------------------------------------------------------- streets
    let hs_x: [i64; 12] = [-200, -150, -100, -50, -25, -11, 0, 25, 50, 100, 150, 200];
    let mut hs = Vec::new();
    for x in hs_x {
        let n = b.node(x, 0, &format!("High Street @{x}m"));
        hs.push(n);
    }
    for w in hs.clone().windows(2) {
        b.edge(w[0], w[1], EdgeKind::Street, "High Street");
    }
    let hs_at = |x: i64| hs[hs_x.iter().position(|v| *v == x).unwrap()];
    let mut cl = vec![hs_at(-100)];
    for y in [-50, -100, -150, -200] {
        let n = b.node(-100, y, &format!("Church Lane @{}m", -y));
        cl.push(n);
    }
    for w in cl.clone().windows(2) {
        b.edge(w[0], w[1], EdgeKind::Street, "Church Lane");
    }

    // ---------------------------------------------------------- the shop with a home above
    let shop_b = b.building("Avon & Row Stores", Some((-8, 6, 8, 18)));
    let retail = b.unit(shop_b, 0, UnitUse::Retail, "Stores (ground floor)");
    let flat = b.unit(shop_b, 1, UnitUse::Dwelling, "Flat above the Stores");
    let front_door = b.node(-2, 6, "Stores front door");
    b.edge(
        front_door,
        hs_at(0),
        EdgeKind::Footpath,
        "Stores front step",
    );
    let house_door = b.node(5, 6, "Flat street door");
    b.edge(house_door, hs_at(0), EdgeKind::Footpath, "Flat door step");
    // Up the stairs to the flat's own door on the first floor.
    let landing = b.w.graph.add_node(
        PosMm::new(5_000, 6_000, crate::construction::STOREY_MM),
        "Flat landing",
    );
    b.w.graph.add_timed_edge(
        house_door,
        landing,
        EdgeKind::Stair,
        "Flat stair",
        crate::construction::STAIR_MM_PER_STOREY,
    );
    let rear_yard = b.node(0, 26, "Stores rear yard (goods in)");
    let yard_gate = b.node(-11, 24, "Stores yard side gate");
    b.edge(yard_gate, rear_yard, EdgeKind::Yard, "Stores rear yard");
    let mill_lane_top = b.node(50, 26, "Rear lane east end");
    b.edge(hs_at(50), mill_lane_top, EdgeKind::Street, "Mill Lane");
    let rear_lane = b.edge(
        mill_lane_top,
        rear_yard,
        EdgeKind::ServiceLane,
        "Rear service lane",
    );
    let public_access = b.access(
        shop_b,
        retail,
        AccessKind::Public,
        front_door,
        "Stores shop front",
    );
    let residential_access = b.access(
        shop_b,
        flat,
        AccessKind::Residential,
        landing,
        "Flat door upstairs",
    );
    let service_access = b.access(
        shop_b,
        retail,
        AccessKind::Service,
        rear_yard,
        "Stores rear service approach",
    );
    let shop_place = b.place("Avon & Row Stores", PlaceKind::Shop, public_access);
    let flat_place = b.place("Flat above the Stores", PlaceKind::Home, residential_access);
    // Neighbours that frame the side passage (gap x -14..-8).
    b.simple(
        "No. 2 High Street",
        PlaceKind::Home,
        (-22, 6),
        hs_at(-25),
        (-30, 6, -14, 18),
        UnitUse::Dwelling,
    );
    b.simple(
        "No. 6 High Street",
        PlaceKind::Home,
        (17, 6),
        hs_at(25),
        (10, 6, 24, 18),
        UnitUse::Dwelling,
    );

    // ---------------------------------------------------------- other destinations
    let depot_b = b.building("Receiving Depot", Some((180, 30, 200, 45)));
    let depot_u = b.unit(depot_b, 0, UnitUse::Workplace, "Receiving Depot");
    let depot_yard = b.node(190, 26, "Depot yard");
    b.edge(
        depot_yard,
        hs_at(200),
        EdgeKind::Yard,
        "Depot yard entrance",
    );
    let depot_a = b.access(
        depot_b,
        depot_u,
        AccessKind::Service,
        depot_yard,
        "Depot loading bench",
    );
    let depot_place = b.place("Receiving Depot", PlaceKind::Depot, depot_a);

    let pub_place = b.simple(
        "The Wren & Pickle",
        PlaceKind::Pub,
        (-50, -6),
        hs_at(-50),
        (-60, -20, -40, -7),
        UnitUse::Workplace,
    );
    let po_place = b.simple(
        "Avon & Row Post Office",
        PlaceKind::PostOffice,
        (25, -6),
        hs_at(25),
        (17, -18, 33, -7),
        UnitUse::Workplace,
    );
    let school_place = b.simple(
        "Village School",
        PlaceKind::School,
        (-150, -6),
        hs_at(-150),
        (-165, -25, -135, -7),
        UnitUse::Workplace,
    );
    let farm_place = b.simple(
        "Manor Farm",
        PlaceKind::Farm,
        (-200, 20),
        hs_at(-200),
        (-215, 22, -185, 40),
        UnitUse::Workplace,
    );
    let church_place = b.simple(
        "St Aldhelm's Church",
        PlaceKind::Church,
        (-90, -50),
        cl[1],
        (-89, -62, -75, -40),
        UnitUse::Workplace,
    );

    // ---------------------------------------------------------- cottages
    let mut homes = vec![
        flat_place,
        PlaceId(flat_place.0 + 1),
        PlaceId(flat_place.0 + 2),
    ];
    let mut door_spots: Vec<((i64, i64), bool)> = Vec::new();
    for x in (-190..=170).step_by(20) {
        let x = x as i64;
        // Not on Mill Lane (x = 50), which runs north from the street.
        if !(-35..=30).contains(&x) && x != -190 && x != 50 {
            door_spots.push(((x, 6), true));
        }
        if !(-65..=-35).contains(&x) && !(10..=40).contains(&x) && !(-165..=-135).contains(&x) {
            door_spots.push(((x, -6), false));
        }
    }
    for y in [-30, -70, -120, -170, -190] {
        door_spots.push(((-94, y), true));
        door_spots.push(((-106, y), false));
    }
    let mut street_nodes = hs.clone();
    street_nodes.extend(cl.iter().skip(1));
    let mut n_home = 0;
    for ((x, y), north) in door_spots {
        if homes.len() >= HOUSEHOLD_COUNT {
            break;
        }
        n_home += 1;
        let on_lane = x == -94 || x == -106;
        let name = if on_lane {
            format!("{} Church Lane", n_home)
        } else {
            format!("{} High Street", 7 + n_home * 2)
        };
        let fp = if on_lane {
            if x < -100 {
                (x - 12, y - 5, x - 1, y + 5)
            } else {
                (x + 1, y - 5, x + 12, y + 5)
            }
        } else if north {
            (x - 6, 7, x + 6, 17)
        } else {
            (x - 6, -17, x + 6, -7)
        };
        let street = nearest(&b.w.graph, &street_nodes, m(x, y));
        let p = b.simple(
            &name,
            PlaceKind::Home,
            (x, y),
            street,
            fp,
            UnitUse::Dwelling,
        );
        homes.push(p);
    }
    assert_eq!(
        homes.len(),
        HOUSEHOLD_COUNT,
        "fixture needs {HOUSEHOLD_COUNT} homes"
    );

    // ---------------------------------------------------------- shop
    let shop = ShopId(0);
    b.w.shops.push(Shop {
        id: shop,
        name: "Avon & Row Stores".into(),
        place: shop_place,
        unit: retail,
        service_access,
        shelf_units: 0,
        till_p: 0,
        price_p: 240,
        opens: 7 * TICKS_PER_HOUR + 30 * TICKS_PER_MINUTE,
        closes: 18 * TICKS_PER_HOUR,
        sales_units: 0,
        unmet_visits: 0,
        last_unmet: None,
    });
    b.w.shops[0].shelf_units = 6;
    b.w.transfer(
        Ledger::Stock,
        Account::External,
        Account::Shelf(shop),
        6,
        "opening shelf stock",
        None,
    );

    // ---------------------------------------------------------- households and residents
    let mut sizes = vec![3usize]; // the shop household above the Stores
    for _ in 1..HOUSEHOLD_COUNT {
        sizes.push(1 + b.rng.below(4) as usize);
    }
    let mut total: usize = sizes.iter().sum();
    let mut i = 1;
    while total != RESIDENT_COUNT {
        if total < RESIDENT_COUNT && sizes[i] < 5 {
            sizes[i] += 1;
            total += 1;
        } else if total > RESIDENT_COUNT && sizes[i] > 1 {
            sizes[i] -= 1;
            total -= 1;
        }
        i = 1 + (i % (HOUSEHOLD_COUNT - 1));
    }
    for (h, &size) in sizes.iter().enumerate() {
        let hid = HouseholdId(h as u32);
        let surname = SURNAMES[h % SURNAMES.len()];
        let cash = 8_000 + b.rng.below(12_000) as i64;
        b.w.households.push(Household {
            id: hid,
            name: format!("{surname} household"),
            home: homes[h],
            members: vec![],
            cash_p: cash,
            pantry_units: 0,
            planned_day: 0,
            shop_list: 0,
            replans: 0,
        });
        b.w.transfer(
            Ledger::Money,
            Account::External,
            Account::Household(hid),
            cash,
            "opening savings",
            None,
        );
        let elderly = h != 0 && b.rng.chance(25);
        for k in 0..size {
            let rid = ResidentId(b.w.residents.len() as u32);
            let age = if h == 0 {
                [44, 42, 9][k]
            } else if k < 2 {
                if elderly {
                    67 + b.rng.below(20) as u32
                } else {
                    22 + b.rng.below(40) as u32
                }
            } else {
                3 + b.rng.below(14) as u32
            };
            let given = GIVEN[b.rng.below(GIVEN.len() as u64) as usize];
            let mut r = Resident::new(
                rid,
                format!("{given} {surname}"),
                age,
                hid,
                homes[h],
                ResState::At(homes[h]),
            );
            r.traits = crate::settlement::seed_traits(b.w.seed, rid);
            b.w.residents.push(r);
            b.w.households[h].members.push(rid);
        }
        // Family links: the first two adults are partners and the parents of
        // the children, who are siblings.
        let mem = b.w.households[h].members.clone();
        let adults: Vec<ResidentId> = mem
            .iter()
            .copied()
            .filter(|m| is_adult(b.w.resident(*m).age))
            .take(2)
            .collect();
        let kids: Vec<ResidentId> = mem
            .iter()
            .copied()
            .filter(|m| !is_adult(b.w.resident(*m).age))
            .collect();
        if adults.len() == 2 {
            b.w.add_kin(adults[0], adults[1], Rel::Partner);
        }
        for a in &adults {
            for k in &kids {
                b.w.add_kin(*a, *k, Rel::Parent);
            }
        }
        for (i, a) in kids.iter().enumerate() {
            for c in kids.iter().skip(i + 1) {
                b.w.add_kin(*a, *c, Rel::Sibling);
            }
        }
        // An opening larder: a day of food.
        let n = mem.len() as i64;
        b.w.households[h].pantry_units = n;
        b.w.transfer(
            Ledger::Stock,
            Account::External,
            Account::Pantry(hid),
            n,
            "opening larder",
            None,
        );
    }

    // ---------------------------------------------------------- jobs
    let hm = |h: u64, mm: u64| h * TICKS_PER_HOUR + mm * TICKS_PER_MINUTE;
    let job_specs: Vec<(PlaceId, &str, Tick, Tick)> = vec![
        (shop_place, "Shopkeeper", hm(7, 15), hm(18, 0)),
        (shop_place, "Shop assistant", hm(9, 0), hm(17, 30)),
        (depot_place, "Carter", hm(7, 0), hm(16, 0)),
        (depot_place, "Carter", hm(7, 0), hm(16, 0)),
        (depot_place, "Depot hand", hm(7, 0), hm(15, 0)),
        (pub_place, "Landlord", hm(11, 0), hm(23, 0)),
        (pub_place, "Bar staff", hm(17, 0), hm(23, 0)),
        (pub_place, "Bar staff", hm(17, 0), hm(23, 0)),
        (po_place, "Postmaster", hm(8, 30), hm(17, 30)),
        (po_place, "Counter clerk", hm(9, 0), hm(17, 0)),
        (school_place, "Teacher", hm(8, 0), hm(16, 0)),
        (school_place, "Teacher", hm(8, 0), hm(16, 0)),
        (school_place, "Teacher", hm(8, 0), hm(16, 0)),
        (school_place, "Teaching assistant", hm(8, 30), hm(15, 30)),
        (farm_place, "Farmer", hm(6, 0), hm(17, 0)),
        (farm_place, "Farm hand", hm(6, 30), hm(16, 30)),
        (farm_place, "Farm hand", hm(6, 30), hm(16, 30)),
        (farm_place, "Farm hand", hm(6, 30), hm(16, 30)),
        (church_place, "Verger", hm(9, 0), hm(13, 0)),
    ];
    for (place, title, s, e) in job_specs {
        let id = JobId(b.w.jobs.len() as u32);
        b.w.jobs.push(Job {
            id,
            place,
            title: title.into(),
            holder: None,
            start_tod: s,
            end_tod: e,
            days: if place == school_place {
                WEEKDAYS
            } else {
                ALL_WEEK
            },
        });
    }
    // Shopkeeper lives above the shop.
    b.w.jobs[0].holder = Some(ResidentId(0));
    b.w.residents[0].job = Some(JobId(0));
    let mut candidates: Vec<ResidentId> =
        b.w.residents
            .iter()
            .filter(|r| r.id.0 > 2 && (20..=64).contains(&r.age))
            .map(|r| r.id)
            .collect();
    for j in 1..b.w.jobs.len() {
        if candidates.is_empty() {
            break;
        }
        let k = b.rng.below(candidates.len() as u64) as usize;
        let rid = candidates.remove(k);
        b.w.jobs[j].holder = Some(rid);
        b.w.residents[rid.index()].job = Some(JobId(j as u32));
    }

    // ---------------------------------------------------------- logistics
    let cart = CartId(0);
    b.w.carts.push(Cart {
        id: cart,
        name: "Depot handcart".into(),
        depot: depot_place,
        node: depot_yard,
        leg: None,
        operator: None,
        shipment: None,
        seq: 0,
    });
    b.w.depot_stock = 200;
    b.w.transfer(
        Ledger::Stock,
        Account::External,
        Account::DepotStock,
        200,
        "regional wholesale supply",
        None,
    );
    let plan = [(at(1, 8, 0), 12i64), (at(1, 8, 58), 24), (at(2, 8, 0), 20)];
    let mut shipments = vec![];
    for (k, (when, units)) in plan.iter().enumerate() {
        let pid = PayloadId(k as u32);
        b.w.payloads.push(Payload {
            id: pid,
            label: format!("Provisions crate {}", k + 1),
            units: *units,
            support: Support::DepotBench(depot_place),
            contents_committed: false,
        });
        b.w.depot_stock -= units;
        b.w.transfer(
            Ledger::Stock,
            Account::DepotStock,
            Account::Payload(pid),
            *units,
            "packed crate",
            None,
        );
        let sid = ShipmentId(k as u32);
        b.w.shipments.push(Shipment {
            id: sid,
            shop,
            depot: depot_place,
            payload: pid,
            cart,
            carter: None,
            dispatch_at: *when,
            phase: Phase::Scheduled,
            attempt: 1,
            on_hold: false,
            committed_at: None,
            blocked: None,
            history: vec![],
        });
        shipments.push(sid);
        b.w.events.insert(
            (*when, 1000 + k as u64),
            Event::ShipmentDue { shipment: sid },
        );
    }
    let repair = RepairId(0);
    b.w.repairs.push(Repair {
        id: repair,
        label: "Rear lane resurfacing".into(),
        edge: rear_lane,
        start: at(1, 9, 0),
        end: at(3, 17, 0),
        state: RepairState::Scheduled,
    });
    b.w.events
        .insert((at(1, 9, 0), 2000), Event::RepairStart { repair });
    b.w.events
        .insert((at(3, 17, 0), 2001), Event::RepairEnd { repair });
    b.w.events.insert((0, 1), Event::PlanDay { day: 1 });
    b.w.event_seq = 10_000;

    let refs = FixtureRefs {
        shop,
        shop_building: shop_b,
        shop_place,
        flat_place,
        shop_household: HouseholdId(0),
        public_access,
        residential_access,
        service_access,
        rear_lane,
        repair,
        depot_place,
        cart,
        shipments,
        side_passage_street: hs_at(-11),
        yard_side_gate: yard_gate,
        street_in_front: hs_at(0),
        rear_yard,
    };
    b.w.refresh_junctions();
    (b.w, refs)
}

/// Recover stable fixture handles from any world built by `build` (e.g. after load).
pub fn refs(w: &World) -> FixtureRefs {
    let (_, r) = build(w.seed);
    r
}
