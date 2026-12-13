//! Building definitions (SYS-21 starting point). Namespaced string IDs are what
//! saves reference; runtime instances get their own stable generated IDs.
//!
//! Local frame of a definition: the front face lies on local y = 0 and the
//! building extends into +y (away from the street). x runs left to right when
//! facing the front. Offsets are millimetres.

use crate::model::{AccessKind, PlaceKind, UnitUse, ALL_WEEK, MON_SAT, WEEKDAYS};
use ec_sim_core::{Tick, TICKS_PER_HOUR, TICKS_PER_MINUTE};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnitDef {
    pub floor: u32,
    pub usage: UnitUse,
    pub label: &'static str,
    /// What residents call this destination.
    pub place: PlaceKind,
    /// Household size limit for dwellings; 0 otherwise.
    pub capacity: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AccessDef {
    pub kind: AccessKind,
    /// Index into `units`.
    pub unit: usize,
    pub x: i64,
    pub y: i64,
    /// Floor of the door. Doors above the ground sit on a stair landing at the
    /// same (x, y), reached by stairs from the ground-floor door there.
    pub floor: u32,
    pub label: &'static str,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JobDef {
    pub unit: usize,
    pub title: &'static str,
    pub start: Tick,
    pub end: Tick,
    /// Working days, Monday = bit 0.
    pub days: u32,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BuildingDef {
    pub id: &'static str,
    pub name: &'static str,
    pub width_mm: i64,
    pub depth_mm: i64,
    pub units: Vec<UnitDef>,
    pub accesses: Vec<AccessDef>,
    pub jobs: Vec<JobDef>,
    /// Opening shelf stock for retail units, supplied from the region.
    pub opening_stock: i64,
    /// Era metadata (SYS-15): the first year a building like this, with
    /// these uses, stood in England as far as the game is concerned
    /// (illustrative; historians to validate), and why.
    pub from_year: u32,
    pub era_note: &'static str,
}

const fn hm(h: u64, m: u64) -> Tick {
    h * TICKS_PER_HOUR + m * TICKS_PER_MINUTE
}

fn dwelling(label: &'static str, floor: u32, capacity: u32) -> UnitDef {
    UnitDef {
        floor,
        usage: UnitUse::Dwelling,
        label,
        place: PlaceKind::Home,
        capacity,
    }
}

pub fn catalogue() -> Vec<BuildingDef> {
    vec![
        BuildingDef {
            id: "ec.cottage",
            name: "Cottage",
            width_mm: 8_000,
            depth_mm: 9_000,
            units: vec![dwelling("Cottage", 0, 5)],
            accesses: vec![AccessDef {
                kind: AccessKind::Residential,
                unit: 0,
                x: 0,
                y: 0,
                floor: 0,
                label: "front door",
            }],
            jobs: vec![],
            opening_stock: 0,
            from_year: 1066,
            era_note: "village cottages, from the Middle Ages",
        },
        BuildingDef {
            id: "ec.terrace_pair",
            name: "Terrace pair",
            width_mm: 12_000,
            depth_mm: 9_000,
            units: vec![dwelling("Left house", 0, 4), dwelling("Right house", 0, 4)],
            accesses: vec![
                AccessDef {
                    kind: AccessKind::Residential,
                    unit: 0,
                    x: -3_000,
                    y: 0,
                    floor: 0,
                    label: "left front door",
                },
                AccessDef {
                    kind: AccessKind::Residential,
                    unit: 1,
                    x: 3_000,
                    y: 0,
                    floor: 0,
                    label: "right front door",
                },
            ],
            jobs: vec![],
            opening_stock: 0,
            from_year: 1700,
            era_note: "terraced houses spread from the late 1600s (provisional)",
        },
        BuildingDef {
            id: "ec.shop_with_flat",
            name: "Village shop",
            width_mm: 12_000,
            depth_mm: 12_000,
            units: vec![
                UnitDef {
                    floor: 0,
                    usage: UnitUse::Retail,
                    label: "Shop",
                    place: PlaceKind::Shop,
                    capacity: 0,
                },
                dwelling("Flat above the shop", 1, 4),
            ],
            accesses: vec![
                AccessDef {
                    kind: AccessKind::Public,
                    unit: 0,
                    x: -2_000,
                    y: 0,
                    floor: 0,
                    label: "shop front",
                },
                AccessDef {
                    kind: AccessKind::Residential,
                    unit: 1,
                    x: 4_500,
                    y: 0,
                    floor: 0,
                    label: "flat door",
                },
                AccessDef {
                    kind: AccessKind::Residential,
                    unit: 1,
                    x: 4_500,
                    y: 0,
                    floor: 1,
                    label: "flat landing",
                },
                AccessDef {
                    kind: AccessKind::Service,
                    unit: 0,
                    x: 0,
                    y: 12_000,
                    floor: 0,
                    label: "goods-in",
                },
            ],
            jobs: vec![
                JobDef {
                    unit: 0,
                    title: "Shopkeeper",
                    start: hm(7, 0),
                    end: hm(19, 0),
                    days: MON_SAT,
                },
                JobDef {
                    unit: 0,
                    title: "Shop assistant",
                    start: hm(9, 0),
                    end: hm(17, 30),
                    days: MON_SAT,
                },
            ],
            opening_stock: 40,
            from_year: 1154,
            era_note: "medieval shops had living rooms over them",
        },
        BuildingDef {
            id: "ec.pub",
            name: "Pub",
            width_mm: 16_000,
            depth_mm: 12_000,
            units: vec![UnitDef {
                floor: 0,
                usage: UnitUse::Workplace,
                label: "Pub",
                place: PlaceKind::Pub,
                capacity: 0,
            }],
            accesses: vec![
                AccessDef {
                    kind: AccessKind::Public,
                    unit: 0,
                    x: 0,
                    y: 0,
                    floor: 0,
                    label: "pub door",
                },
                AccessDef {
                    kind: AccessKind::Service,
                    unit: 0,
                    x: 5_000,
                    y: 12_000,
                    floor: 0,
                    label: "cellar drop",
                },
            ],
            jobs: vec![
                JobDef {
                    unit: 0,
                    title: "Landlord",
                    start: hm(11, 0),
                    end: hm(23, 0),
                    days: ALL_WEEK,
                },
                JobDef {
                    unit: 0,
                    title: "Bar staff",
                    start: hm(17, 0),
                    end: hm(23, 0),
                    days: ALL_WEEK,
                },
            ],
            opening_stock: 0,
            from_year: 1154,
            era_note: "alehouses and inns, from the Middle Ages",
        },
        BuildingDef {
            id: "ec.workshop",
            name: "Joiner's workshop",
            width_mm: 14_000,
            depth_mm: 10_000,
            units: vec![UnitDef {
                floor: 0,
                usage: UnitUse::Workplace,
                label: "Workshop",
                place: PlaceKind::Workshop,
                capacity: 0,
            }],
            accesses: vec![AccessDef {
                kind: AccessKind::Public,
                unit: 0,
                x: 0,
                y: 0,
                floor: 0,
                label: "workshop door",
            }],
            jobs: vec![
                JobDef {
                    unit: 0,
                    title: "Joiner",
                    start: hm(8, 30),
                    end: hm(17, 0),
                    days: WEEKDAYS,
                },
                JobDef {
                    unit: 0,
                    title: "Apprentice joiner",
                    start: hm(8, 0),
                    end: hm(16, 30),
                    days: WEEKDAYS,
                },
            ],
            opening_stock: 0,
            from_year: 1066,
            era_note: "craft workshops, from the Middle Ages",
        },
        BuildingDef {
            id: "ec.school",
            name: "Village school",
            width_mm: 24_000,
            depth_mm: 16_000,
            units: vec![UnitDef {
                floor: 0,
                usage: UnitUse::Workplace,
                label: "School",
                place: PlaceKind::School,
                capacity: 0,
            }],
            accesses: vec![AccessDef {
                kind: AccessKind::Public,
                unit: 0,
                x: 0,
                y: 0,
                floor: 0,
                label: "school gate",
            }],
            jobs: vec![
                JobDef {
                    unit: 0,
                    title: "Teacher",
                    start: hm(8, 0),
                    end: hm(16, 0),
                    days: WEEKDAYS,
                },
                JobDef {
                    unit: 0,
                    title: "Teacher",
                    start: hm(8, 0),
                    end: hm(16, 0),
                    days: WEEKDAYS,
                },
            ],
            opening_stock: 0,
            from_year: 1870,
            era_note: "a school place for every child: the Elementary Education Act 1870",
        },
        BuildingDef {
            id: "ec.flats_block",
            name: "Block of flats",
            width_mm: 14_000,
            depth_mm: 10_000,
            units: vec![
                dwelling("Ground floor flat A", 0, 3),
                dwelling("Ground floor flat B", 0, 3),
                dwelling("First floor flat A", 1, 3),
                dwelling("First floor flat B", 1, 3),
                dwelling("Second floor flat A", 2, 3),
                dwelling("Second floor flat B", 2, 3),
            ],
            accesses: (0..6)
                .map(|u| AccessDef {
                    kind: AccessKind::Residential,
                    unit: u,
                    x: 0,
                    y: 0,
                    floor: (u / 2) as u32,
                    label: [
                        "stair door",
                        "stair door",
                        "first floor landing",
                        "first floor landing",
                        "second floor landing",
                        "second floor landing",
                    ][u],
                })
                .collect(),
            jobs: vec![],
            opening_stock: 0,
            from_year: 1864,
            era_note: "blocks of flats: Peabody's first, Spitalfields, 1864",
        },
        BuildingDef {
            id: "ec.shop_with_flats",
            name: "Corner shop",
            width_mm: 12_000,
            depth_mm: 12_000,
            units: vec![
                UnitDef {
                    floor: 0,
                    usage: UnitUse::Retail,
                    label: "Shop",
                    place: PlaceKind::Shop,
                    capacity: 0,
                },
                dwelling("First floor flat", 1, 3),
                dwelling("Second floor flat", 2, 3),
            ],
            accesses: vec![
                AccessDef {
                    kind: AccessKind::Public,
                    unit: 0,
                    x: -2_000,
                    y: 0,
                    floor: 0,
                    label: "shop front",
                },
                AccessDef {
                    kind: AccessKind::Residential,
                    unit: 1,
                    x: 4_500,
                    y: 0,
                    floor: 0,
                    label: "flats door",
                },
                AccessDef {
                    kind: AccessKind::Residential,
                    unit: 1,
                    x: 4_500,
                    y: 0,
                    floor: 1,
                    label: "first floor landing",
                },
                AccessDef {
                    kind: AccessKind::Residential,
                    unit: 2,
                    x: 4_500,
                    y: 0,
                    floor: 2,
                    label: "second floor landing",
                },
                AccessDef {
                    kind: AccessKind::Service,
                    unit: 0,
                    x: 0,
                    y: 12_000,
                    floor: 0,
                    label: "goods-in",
                },
            ],
            jobs: vec![JobDef {
                unit: 0,
                title: "Shopkeeper",
                start: hm(7, 0),
                end: hm(19, 0),
                days: MON_SAT,
            }],
            opening_stock: 40,
            from_year: 1864,
            era_note: "shops under flats, from the Victorian blocks of the 1860s (provisional)",
        },
        BuildingDef {
            id: "ec.yard",
            name: "Carrier's yard",
            width_mm: 12_000,
            depth_mm: 14_000,
            units: vec![UnitDef {
                floor: 0,
                usage: UnitUse::Workplace,
                label: "Carrier's yard",
                place: PlaceKind::Depot,
                capacity: 0,
            }],
            // One wide gate that carts and people both use.
            accesses: vec![AccessDef {
                kind: AccessKind::Service,
                unit: 0,
                x: 0,
                y: 0,
                floor: 0,
                label: "yard gate",
            }],
            jobs: vec![JobDef {
                unit: 0,
                title: "Carter",
                start: hm(6, 30),
                end: hm(15, 30),
                days: MON_SAT,
            }],
            opening_stock: 0,
            from_year: 1066,
            era_note: "carriers' and service yards",
        },
        BuildingDef {
            id: "ec.bus_stop",
            name: "Bus stop",
            width_mm: 3_000,
            depth_mm: 1_500,
            units: vec![UnitDef {
                floor: 0,
                usage: UnitUse::Shelter,
                label: "Bus shelter",
                place: PlaceKind::BusStop,
                capacity: 0,
            }],
            accesses: vec![AccessDef {
                kind: AccessKind::Public,
                unit: 0,
                x: 0,
                y: 0,
                floor: 0,
                label: "kerb",
            }],
            jobs: vec![],
            opening_stock: 0,
            from_year: 1919,
            era_note: "country motor buses spread after the First World War (provisional)",
        },
        BuildingDef {
            id: "ec.farmyard",
            name: "Farmyard",
            // Barns and a yard round a wide gate (SYS-12). Its fields are
            // drawn on the map and worked from here.
            width_mm: 30_000,
            depth_mm: 24_000,
            units: vec![UnitDef {
                floor: 0,
                usage: UnitUse::Workplace,
                label: "Farmyard",
                place: PlaceKind::Farm,
                capacity: 0,
            }],
            accesses: vec![AccessDef {
                kind: AccessKind::Service,
                unit: 0,
                x: 0,
                y: 0,
                floor: 0,
                label: "farm gate",
            }],
            jobs: vec![
                JobDef {
                    unit: 0,
                    title: "Farmer",
                    start: hm(6, 0),
                    end: hm(17, 0),
                    days: MON_SAT,
                },
                JobDef {
                    unit: 0,
                    title: "Farm hand",
                    start: hm(6, 30),
                    end: hm(16, 30),
                    days: MON_SAT,
                },
            ],
            opening_stock: 0,
            from_year: 1066,
            era_note: "farmyards",
        },
        BuildingDef {
            id: "ec.surgery",
            name: "Doctors' surgery",
            width_mm: 14_000,
            depth_mm: 10_000,
            units: vec![UnitDef {
                floor: 0,
                usage: UnitUse::Workplace,
                label: "Surgery",
                place: PlaceKind::Surgery,
                capacity: 0,
            }],
            accesses: vec![AccessDef {
                kind: AccessKind::Public,
                unit: 0,
                x: 0,
                y: 0,
                floor: 0,
                label: "surgery door",
            }],
            jobs: vec![
                JobDef {
                    unit: 0,
                    title: "GP",
                    start: hm(8, 0),
                    end: hm(18, 30),
                    days: WEEKDAYS,
                },
                JobDef {
                    unit: 0,
                    title: "Receptionist",
                    start: hm(8, 0),
                    end: hm(18, 30),
                    days: WEEKDAYS,
                },
            ],
            opening_stock: 0,
            from_year: 1948,
            era_note: "an NHS GP surgery: the NHS began on 5 July 1948",
        },
        // Section 33: an on-call fire station, one appliance bay with its
        // fire engine, a kit room and a watch room. Crewed by villagers on
        // call (`crate::fire`), so no posts of its own.
        BuildingDef {
            id: "ec.fire_station",
            name: "Fire station",
            width_mm: 12_000,
            depth_mm: 16_000,
            units: vec![UnitDef {
                floor: 0,
                usage: UnitUse::Workplace,
                label: "Fire station",
                place: PlaceKind::FireStation,
                capacity: 0,
            }],
            accesses: vec![AccessDef {
                kind: AccessKind::Public,
                unit: 0,
                x: 0,
                y: 0,
                floor: 0,
                label: "station door",
            }],
            jobs: vec![],
            opening_stock: 0,
            from_year: 1938,
            era_note: "a fire brigade for every council: the Fire Brigades Act 1938",
        },
        // Section 35: a country station, one platform long enough for a
        // two-car train with a shelter on it, beside the railway (`rail`).
        // Built with the line by the railway, not the parish.
        BuildingDef {
            id: "ec.station",
            name: "Station",
            width_mm: 45_000,
            depth_mm: 5_000,
            units: vec![UnitDef {
                floor: 0,
                usage: UnitUse::Shelter,
                label: "Platform",
                place: PlaceKind::Station,
                capacity: 0,
            }],
            accesses: vec![AccessDef {
                kind: AccessKind::Public,
                unit: 0,
                x: 0,
                y: 0,
                floor: 0,
                label: "station entrance",
            }],
            jobs: vec![],
            opening_stock: 0,
            from_year: 1830,
            era_note: "the first passenger railway, the Liverpool and Manchester, opened in 1830",
        },
        // Section 46: an underground station's street entrance, with the
        // platform 20 m below reached by escalators (`lines`). The first
        // access is the platform (the place), the second the entrance; both
        // stand at the front, and the build lays the escalators between
        // them. Built with the line by the transport authority, not the
        // parish.
        BuildingDef {
            id: "ec.metro_station",
            name: "Metro station",
            width_mm: 10_000,
            depth_mm: 8_000,
            units: vec![UnitDef {
                floor: 0,
                usage: UnitUse::Shelter,
                label: "Platform",
                place: PlaceKind::MetroStation,
                capacity: 0,
            }],
            accesses: vec![
                AccessDef {
                    kind: AccessKind::Public,
                    unit: 0,
                    x: 0,
                    y: 0,
                    floor: 0,
                    label: "platform",
                },
                AccessDef {
                    kind: AccessKind::Public,
                    unit: 0,
                    x: 0,
                    y: 0,
                    floor: 0,
                    label: "station entrance",
                },
            ],
            jobs: vec![],
            opening_stock: 0,
            from_year: 1863,
            era_note: "the first underground railway, the Metropolitan, opened in London in 1863",
        },
        // Section 46: a tram stop, a raised platform with a shelter beside
        // a street the trams run along (`lines`).
        BuildingDef {
            id: "ec.tram_stop",
            name: "Tram stop",
            width_mm: 12_000,
            depth_mm: 3_000,
            units: vec![UnitDef {
                floor: 0,
                usage: UnitUse::Shelter,
                label: "Tram stop",
                place: PlaceKind::TramStop,
                capacity: 0,
            }],
            accesses: vec![AccessDef {
                kind: AccessKind::Public,
                unit: 0,
                x: 0,
                y: 0,
                floor: 0,
                label: "platform edge",
            }],
            jobs: vec![],
            opening_stock: 0,
            from_year: 1860,
            era_note: "Britain's first street tramway opened in Birkenhead in 1860",
        },
        // Heritage (G1 decision 6): a parish church, built and paid for by
        // the diocese, with a churchyard beside it (`funerals`).
        BuildingDef {
            id: "ec.church",
            name: "Parish church",
            width_mm: 10_000,
            depth_mm: 24_000,
            units: vec![UnitDef {
                floor: 0,
                usage: UnitUse::Workplace,
                label: "Church",
                place: PlaceKind::Church,
                capacity: 0,
            }],
            accesses: vec![AccessDef {
                kind: AccessKind::Public,
                unit: 0,
                x: 0,
                y: 0,
                floor: 0,
                label: "church door",
            }],
            jobs: vec![JobDef {
                unit: 0,
                title: "Verger",
                start: hm(9, 0),
                end: hm(13, 0),
                days: ALL_WEEK,
            }],
            opening_stock: 0,
            from_year: 1066,
            era_note: "parish churches stood before 1066",
        },
        // Houses that zoning puts on plots along a street (Section 51).
        // Each stands one to a plot, its walls on the plot's own lines, so
        // its true width and depth follow the plot; these are the nominal
        // sizes.
        plot_house(
            "ec.terrace_house",
            "Terraced house",
            (5_000, 10_000),
            5,
            1700,
            "terraced houses spread from the late 1600s (provisional)",
        ),
        plot_house(
            "ec.georgian_house",
            "Georgian town house",
            (5_000, 12_000),
            6,
            1714,
            "Georgian town houses, from George I (1714)",
        ),
        plot_house(
            "ec.semi_house",
            "Semi-detached house",
            (6_250, 9_000),
            5,
            1830,
            "semi-detached villas spread from the 1830s (provisional)",
        ),
        plot_house(
            "ec.detached_house",
            "Detached house",
            (9_000, 9_000),
            6,
            1700,
            "detached houses on their own plots (provisional)",
        ),
    ]
}

/// A house of one dwelling with a front door in the middle of its front.
fn plot_house(
    id: &'static str,
    name: &'static str,
    (width_mm, depth_mm): (i64, i64),
    capacity: u32,
    from_year: u32,
    era_note: &'static str,
) -> BuildingDef {
    BuildingDef {
        id,
        name,
        width_mm,
        depth_mm,
        units: vec![dwelling(name, 0, capacity)],
        accesses: vec![AccessDef {
            kind: AccessKind::Residential,
            unit: 0,
            x: 0,
            y: 0,
            floor: 0,
            label: "front door",
        }],
        jobs: vec![],
        opening_stock: 0,
        from_year,
        era_note,
    }
}

/// Hourly wage for an employed (not proprietor) job, in pence. Provisional
/// calibration: UK National Living Wage 2026 for most work, an apprentice
/// rate, a teacher's salary spread over the hours in school, and a salaried
/// GP's.
pub fn wage_rate_p(title: &str) -> i64 {
    // Work in the towns under tenure (Section 39): each trade's tenth of
    // the pay spread.
    if let Some(p) = crate::tenure::trade_rate_p(title) {
        return p;
    }
    match title {
        "Apprentice joiner" => 800,
        "GP" => 4_500,
        "Teacher" => 1_900,
        _ => 1_271,
    }
}

/// Weekly rent for a dwelling of this household size limit, in pence.
pub fn rent_p(capacity: u32) -> i64 {
    3_000 + 1_500 * capacity as i64
}

/// The catalogue, built once. Content is fixed for the life of the program.
pub fn catalogue_ref() -> &'static [BuildingDef] {
    static CAT: std::sync::OnceLock<Vec<BuildingDef>> = std::sync::OnceLock::new();
    CAT.get_or_init(catalogue)
}

/// A building definition by id, without copying it.
pub fn find_ref(id: &str) -> Option<&'static BuildingDef> {
    catalogue_ref().iter().find(|d| d.id == id)
}

pub fn find(id: &str) -> Option<BuildingDef> {
    find_ref(id).cloned()
}
