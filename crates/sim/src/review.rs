//! The T-12 visual review scene (Section 62, G4): one place, built through
//! the ordinary commands, that holds everything the PRD asks the art review
//! to look at, and a fixed list of shots of it in two lights.
//!
//! T-12: "Review approved assets, rain/river, a train ride and dusk at
//! street and aerial scales ... Check the Cotswold cottage, curved row and
//! bridge composition against COT-01, COT-05 and COT-09, including door
//! access, roof joins and a coherent material palette in overcast daylight
//! and wet dusk." The cottage notes add COT-19 ("cottage placement beside
//! water, with a usable path from the lane to the door"), the station notes
//! "Review the platform from the passenger's viewpoint as well as from
//! above", and the pub notes PUB-02 for wet paving at dusk.
//!
//! **The scene** is the seed-52 region (Section 52: Brackford and
//! Alderfield, Rye Brook between them, Alderfield Road over it on a bridge,
//! the branch railway with a station at each) with one lane added,
//! Waterside, off Alderfield Road toward the brook: a cottage standing on
//! its own (COT-01) and a cottage beside the water with its path from the
//! lane (COT-19). West End, Brackford's curving main street of terraced
//! houses, is the close-set row (COT-05); Alderfield Road and its bridge
//! are the lane and bridge (COT-09). Its sky is held overcast, so the rain
//! comes only when a light asks for it.
//!
//! **Two lights** (`Light`): overcast daylight at 11:27:30 on the first day,
//! and wet dusk at 18:27:30 (sunset 17:57; rain from 15:30, so the roads
//! are wet). At both times a train stands at Alderfield station, for the
//! ride.
//!
//! **The shots** (`Shot`) say where the camera stands and what it looks at,
//! in the world's own millimetres, with the photographs or PRD lines each
//! answers and what the reviewer looks for. The game's review run (`ec_game
//! --review`) takes every shot in both lights; `review_report` checks what
//! can be checked without eyes (door access, party walls on the curve, the
//! bridge, the station's walk, the lights, that every street-level camera
//! stands on open ground).
//!
//! **The assets** (`ASSETS`) are listed with their readiness in ART-05's
//! terms. Every one is still a simulation placeholder: T-12 itself cannot
//! pass until production assets exist (the G3 pack's question 2).

use crate::construction::street_pose;
use crate::geo::EdgeKind;
use crate::model::PlaceKind;
use crate::regiongen::{self, Plan};
use crate::weather::Sky;
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::at;
use ec_sim_core::PosMm;

/// The region the scene is built on.
pub const SEED: u64 = 52;
/// The lane added for the review (an ordinary English name, not in the
/// region's own lists).
pub const LANE: &str = "Waterside";
/// Where the lane leaves Alderfield Road, its bend and its end (m).
const LANE_A: (i64, i64) = (-125, -60);
const LANE_BEND: (i64, i64) = (-155, -105);
const LANE_B: (i64, i64) = (-165, -170);
/// The two cottages: a spot beside the lane on each side, and how far the
/// door stands from the lane's middle (mm).
const COTTAGE_NEAR: (i64, i64) = (-123, -118);
const COTTAGE_SETBACK_MM: i64 = 7_000;
const BY_WATER_NEAR: (i64, i64) = (-175, -112);
const BY_WATER_SETBACK_MM: i64 = 15_000;
/// When rain starts for wet dusk.
const DUSK_RAIN: (u64, u64, u64) = (1, 15, 30);

fn mm(p: (i64, i64)) -> PosMm {
    PosMm::new(p.0 * 1000, p.1 * 1000, 0)
}

/// The light a shot is taken in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Light {
    Overcast,
    WetDusk,
}

impl Light {
    pub const ALL: [Light; 2] = [Light::Overcast, Light::WetDusk];

    pub fn label(self) -> &'static str {
        match self {
            Light::Overcast => "overcast daylight",
            Light::WetDusk => "wet dusk",
        }
    }

    /// For file names.
    pub fn slug(self) -> &'static str {
        match self {
            Light::Overcast => "day",
            Light::WetDusk => "dusk",
        }
    }

    /// When its shots are taken: a train stands at Alderfield then.
    pub fn when(self) -> u64 {
        match self {
            Light::Overcast => at(1, 11, 27) + 30,
            Light::WetDusk => at(1, 18, 27) + 30,
        }
    }

    /// Its sky.
    pub fn sky(self) -> Sky {
        match self {
            Light::Overcast => Sky::Overcast,
            Light::WetDusk => Sky::Rain,
        }
    }
}

/// Where the camera is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum View {
    /// The usual camera above: looking at `focus` from `dist_m` away, the
    /// way from `focus` to `toward`.
    Aerial {
        focus: PosMm,
        toward: PosMm,
        dist_m: u32,
    },
    /// At eye height, standing at `stand` and looking at `look_at`.
    Street { stand: PosMm, look_at: PosMm },
    /// From a window seat of the train standing at `station`, looking
    /// `look_deg` right of ahead.
    Ride { station: PlaceId, look_deg: i32 },
}

/// One shot of the review.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shot {
    pub id: &'static str,
    pub title: &'static str,
    /// The photographs or PRD lines it answers.
    pub refs: &'static str,
    /// What the reviewer looks for.
    pub look_for: &'static str,
    pub view: View,
}

/// How ready an asset is, in ART-05's words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Readiness {
    /// Drawn from code to stand in for the simulation: not art.
    Placeholder,
    DraftNeedsReview,
    TechnicallyValidated,
    VisuallyValidated,
    FounderApproved,
}

impl Readiness {
    pub fn label(self) -> &'static str {
        match self {
            Readiness::Placeholder => "simulation placeholder",
            Readiness::DraftNeedsReview => "draft, needs review",
            Readiness::TechnicallyValidated => "technically validated",
            Readiness::VisuallyValidated => "visually validated",
            Readiness::FounderApproved => "founder approved",
        }
    }

    /// May it be called a production asset?
    pub fn production(self) -> bool {
        self == Readiness::FounderApproved
    }
}

/// An asset the review sees.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Asset {
    pub name: &'static str,
    /// ART-03's category.
    pub category: &'static str,
    pub readiness: Readiness,
    /// Where it comes from and whose it is.
    pub provenance: &'static str,
    /// The kit direction it will be judged against.
    pub target: &'static str,
}

const CODE: &str =
    "drawn by the game's own code (crates/game, crates/placeholder_view); original, the project's";

/// Every kind of thing the review shots show, and how ready it is.
pub const ASSETS: [Asset; 14] = [
    Asset {
        name: "cottage (detached, ec.cottage)",
        category: "building",
        readiness: Readiness::Placeholder,
        provenance: CODE,
        target: "COT-01 standalone cottage; Cotswold kit direction",
    },
    Asset {
        name: "terraced, Georgian, semi-detached and detached houses",
        category: "building",
        readiness: Readiness::Placeholder,
        provenance: CODE,
        target: "COT-05 close-set row; party walls and roof joins",
    },
    Asset {
        name: "shop with flat, pub, school, church, farmyard",
        category: "building",
        readiness: Readiness::Placeholder,
        provenance: CODE,
        target: "PUB-02/05 pub; church and churchyard kit",
    },
    Asset {
        name: "station building and platform",
        category: "building (station kit)",
        readiness: Readiness::Placeholder,
        provenance: CODE,
        target: "RAIL-02 to RAIL-05 station kit",
    },
    Asset {
        name: "streets, lanes and footpaths (tarmac and gravel ribbons)",
        category: "road surface",
        readiness: Readiness::Placeholder,
        provenance: CODE,
        target: "COT-09 lane; wet paving (PUB-02)",
    },
    Asset {
        name: "road bridge (raised ribbon on ramps)",
        category: "bridge",
        readiness: Readiness::Placeholder,
        provenance: CODE,
        target: "COT-09 bridge: profile, approaches, parapets, joins",
    },
    Asset {
        name: "railway line and viaduct",
        category: "bridge / rail",
        readiness: Readiness::Placeholder,
        provenance: CODE,
        target: "RAIL-04 terrain and platform composition",
    },
    Asset {
        name: "train (wire boxes per car)",
        category: "vehicle",
        readiness: Readiness::Placeholder,
        provenance: CODE,
        target: "two-car unit; seen from a window seat",
    },
    Asset {
        name: "brook water (flowing ribbon) and meadow",
        category: "water",
        readiness: Readiness::Placeholder,
        provenance: CODE,
        target: "COT-09, COT-19; rain rings",
    },
    Asset {
        name: "rain, puddles and rain rings",
        category: "weather effect",
        readiness: Readiness::Placeholder,
        provenance: CODE,
        target: "wet dusk (PUB-02)",
    },
    Asset {
        name: "people (capsules)",
        category: "person",
        readiness: Readiness::Placeholder,
        provenance: CODE,
        target: "crowd citizens (asset playbook workflow A)",
    },
    Asset {
        name: "cars and the county bus (boxes)",
        category: "vehicle",
        readiness: Readiness::Placeholder,
        provenance: CODE,
        target: "vehicle kit",
    },
    Asset {
        name: "fields, sheep and wildlife (simple shapes)",
        category: "animal / field",
        readiness: Readiness::Placeholder,
        provenance: CODE,
        target: "asset playbook workflow C (fox, hedgehog, badger)",
    },
    Asset {
        name: "ground, sky and sun",
        category: "lighting",
        readiness: Readiness::Placeholder,
        provenance: CODE,
        target: "overcast daylight and wet dusk",
    },
];

/// The review scene.
pub struct Scene {
    /// As built, the sky held overcast, at the start of the first day.
    pub w: World,
    pub plan: Plan,
    /// Commands refused while building it (the region's and the lane's).
    pub refused: Vec<String>,
    pub lane: Option<RoadId>,
    /// The cottage on its own (COT-01) and the one beside the water
    /// (COT-19).
    pub cottage: Option<BuildingId>,
    pub by_water: Option<BuildingId>,
    /// Alderfield station, where the ride is taken.
    pub station: PlaceId,
    pub shots: Vec<Shot>,
}

/// Build the scene.
pub fn scene() -> Scene {
    let g = regiongen::generate(SEED).expect("seed 52 makes a region");
    let mut w = g.w;
    let mut refused = g.refused;
    let mut go = |w: &mut World, c: Command| -> bool {
        let label = crate::world::command_label(&c);
        match w.submit(c) {
            Ok(_) => true,
            Err(e) => {
                refused.push(format!("{label}: {e}"));
                false
            }
        }
    };
    go(
        &mut w,
        Command::HoldWeather {
            sky: Some(Sky::Overcast),
        },
    );
    // Waterside: off Alderfield Road, bending down toward the brook.
    let lane = go(
        &mut w,
        Command::BuildRoad {
            a: mm(LANE_A),
            b: mm(LANE_B),
            kind: EdgeKind::Street,
            bend: Some(mm(LANE_BEND)),
            raised: false,
        },
    )
    .then(|| w.roads.last().map(|r| r.id))
    .flatten();
    if let Some(road) = lane {
        go(
            &mut w,
            Command::NameStreet {
                road,
                name: LANE.into(),
            },
        );
    }
    let mut cottage_at = |w: &mut World, near: (i64, i64), setback: i64| {
        let pose = street_pose(&w.graph, mm(near), setback, 30_000)?;
        let n = w.buildings.len();
        go(
            w,
            Command::PlaceBuildingAt {
                def: "ec.cottage".into(),
                front: pose.front,
                face_x: pose.face.0,
                face_y: pose.face.1,
            },
        )
        .then_some(BuildingId(n as u32))
    };
    let cottage = cottage_at(&mut w, COTTAGE_NEAR, COTTAGE_SETBACK_MM);
    let by_water = cottage_at(&mut w, BY_WATER_NEAR, BY_WATER_SETBACK_MM);
    let station = g.stations[1];
    let shots = shots(&w, &g.plan, station, cottage, by_water);
    Scene {
        w,
        plan: g.plan,
        refused,
        lane,
        cottage,
        by_water,
        station,
        shots,
    }
}

/// The scene's world in a light, at its shots' time.
pub fn world_at(s: &Scene, light: Light) -> World {
    let mut w = s.w.clone();
    if light == Light::WetDusk {
        w.run_until(at(DUSK_RAIN.0, DUSK_RAIN.1, DUSK_RAIN.2));
        let _ = w.submit(Command::HoldWeather {
            sky: Some(Sky::Rain),
        });
    }
    w.run_until(light.when());
    w
}

/// The middle of a building's front: where its door is.
pub fn door(w: &World, b: BuildingId) -> Option<PosMm> {
    let p = w.places.iter().find(|p| p.building == b)?;
    Some(w.graph.node(p.node).pos)
}

/// The middle of a building's footprint.
pub fn middle(w: &World, b: BuildingId) -> Option<PosMm> {
    let f = w.graph.footprints.iter().find(|f| f.building == b)?;
    Some(PosMm::new(
        (f.min.x + f.max.x) / 2,
        (f.min.y + f.max.y) / 2,
        0,
    ))
}

/// Is `p` inside a building (station platforms are walked on)? The same
/// rule as the game's street-level walker.
pub fn inside_building(w: &World, p: PosMm) -> bool {
    w.graph.footprints.iter().any(|f| {
        f.inside(p)
            && !w
                .places
                .iter()
                .any(|pl| pl.building == f.building && pl.kind == PlaceKind::Station)
    })
}

/// `p` moved `d` mm toward `q`.
fn toward(p: PosMm, q: PosMm, d: i64) -> PosMm {
    let l = p.dist_mm(q).max(1);
    PosMm::new(p.x + (q.x - p.x) * d / l, p.y + (q.y - p.y) * d / l, 0)
}

/// `p` moved `d` mm to the left of the way from `a` to `b`.
fn left_of(p: PosMm, a: PosMm, b: PosMm, d: i64) -> PosMm {
    let l = a.dist_mm(b).max(1);
    PosMm::new(p.x - (b.y - a.y) * d / l, p.y + (b.x - a.x) * d / l, 0)
}

fn shots(
    w: &World,
    plan: &Plan,
    station: PlaceId,
    cottage: Option<BuildingId>,
    by_water: Option<BuildingId>,
) -> Vec<Shot> {
    let mut v = Vec::new();
    // The lane's cottages, from the lane.
    // A cottage's door and middle: the lane is out from the door, away
    // from the middle.
    let lane_pt = |b: BuildingId| Some((door(w, b)?, middle(w, b)?));
    if let Some((d, m)) = cottage.and_then(lane_pt) {
        // Across the lane, a little along it.
        let stand = toward(d, m, -13_000);
        let stand = left_of(stand, d, m, 6_000);
        v.push(Shot {
            id: "cottage_street",
            title: "The cottage on its own, from across Waterside",
            refs: "COT-01 (first standalone cottage target)",
            look_for: "Proportions and material depth at street level; wall and roof thickness, recessed openings, chimneys; level door threshold and the path from the lane to the door.",
            view: View::Street {
                stand,
                look_at: PosMm::new(m.x, m.y, 0),
            },
        });
    }
    if let Some((d, m)) = by_water.and_then(lane_pt) {
        let brook = w
            .water
            .brooks
            .first()
            .and_then(|b| b.points.iter().min_by_key(|p| p.dist_mm(m)).copied())
            .unwrap_or(m);
        // From the lane, off to one side, so the brook shows past the
        // cottage's corner.
        let stand = toward(d, m, -16_000);
        let stand = left_of(stand, d, m, -14_000);
        let beyond = PosMm::new((m.x + brook.x) / 2, (m.y + brook.y) / 2, 0);
        v.push(Shot {
            id: "by_water_street",
            title: "The cottage beside the brook, its path from the lane",
            refs: "COT-19 (cottage beside water, usable path from the lane to the door)",
            look_for: "The path from the lane reaches the door; the cottage sits above the water meadow; the brook reads beyond it.",
            view: View::Street {
                stand,
                look_at: beyond,
            },
        });
        v.push(Shot {
            id: "by_water_aerial",
            title: "Waterside from above: the lane, both cottages and Rye Brook",
            refs: "COT-19, COT-01 (from above)",
            look_for: "Silhouettes readable; the two cottages feel like one place with the villages; the brook's channel and meadow.",
            view: View::Aerial {
                focus: toward(m, brook, 12_000),
                toward: brook,
                dist_m: 70,
            },
        });
    }
    // The curved row: West End's terraced houses.
    let row = plan.east.main[1].points();
    let n = row.len() - 1;
    let (a, b) = (row[n * 3 / 10], row[n * 3 / 10 + 1]);
    v.push(Shot {
        id: "row_street",
        title: "West End's terrace curving away, from the pavement",
        refs: "COT-05 (close-set row); SYS-04 curved frontage",
        look_for: "Party walls and roof joins along the curve with no gaps or overlaps; a coherent palette with some variation; door thresholds level.",
        view: View::Street {
            stand: left_of(a, a, b, -4_000),
            look_at: left_of(row[n * 6 / 10], a, b, 9_000),
        },
    });
    v.push(Shot {
        id: "row_aerial",
        title: "West End from above",
        refs: "COT-05 (from above)",
        look_for: "Silhouettes stay readable along the curve; variation feels like one place, not a uniform grid.",
        view: View::Aerial {
            focus: row[n / 2],
            toward: row[n],
            dist_m: 110,
        },
    });
    // The lane and the bridge over Rye Brook.
    let bridge = plan
        .link
        .iter()
        .find(|(_, _, raised)| *raised)
        .map(|(p, q, _)| (mm(*p), mm(*q)));
    if let Some((p, q)) = bridge {
        let mid = PosMm::new((p.x + q.x) / 2, (p.y + q.y) / 2, 0);
        v.push(Shot {
            id: "bridge_street",
            title: "Alderfield Road coming to the bridge over Rye Brook",
            refs: "COT-09 (how the lane and bridge fit the village)",
            look_for: "The bridge's profile, approaches and parapets; how its joins meet the lane; the brook below.",
            view: View::Street {
                stand: left_of(toward(p, q, -22_000), p, q, -3_000),
                look_at: mid,
            },
        });
        v.push(Shot {
            id: "bridge_aerial",
            title: "The lane, the bridge and the brook from above",
            refs: "COT-09 (from above)",
            look_for: "The bridge sits in the lane's line; approaches graded; the brook passes under; silhouettes readable.",
            view: View::Aerial {
                focus: mid,
                toward: toward(mid, left_of(mid, p, q, 1000), 1000),
                dist_m: 130,
            },
        });
        // The brook from its bank upstream, looking down to the bridge.
        let up = left_of(mid, p, q, -45_000);
        let bank = w
            .water
            .brooks
            .first()
            .and_then(|b| b.points.iter().min_by_key(|x| x.dist_mm(up)).copied())
            .map(|x| PosMm::new(x.x + 9_000, up.y, 0))
            .unwrap_or(up);
        v.push(Shot {
            id: "brook_street",
            title: "Rye Brook from its bank, looking down to the bridge",
            refs: "T-12 rain/river; COT-09",
            look_for: "The water moves; in the rain, rings on it; the meadow and banks; the bridge above.",
            view: View::Street {
                stand: bank,
                look_at: mid,
            },
        });
    }
    // The station: from the road, from above and from a window seat.
    let st = w.place(station);
    let platform = middle(w, st.building).unwrap_or(w.graph.node(st.node).pos);
    let front = w.graph.node(st.node).pos;
    v.push(Shot {
        id: "station_street",
        title: "Alderfield station from the end of Railway Lane",
        refs: "RAIL-04, RAIL-02/03 (walking route from the road to the platform)",
        look_for: "A legible walk from the road to the platform; platform edges, lamps and furniture (none yet).",
        view: View::Street {
            stand: toward(front, platform, -16_000),
            look_at: platform,
        },
    });
    v.push(Shot {
        id: "station_aerial",
        title: "Alderfield station and the line from above",
        refs: "RAIL-04 (from above)",
        look_for:
            "Platform and line composition; the station's approach; the train at the platform.",
        view: View::Aerial {
            focus: platform,
            toward: front,
            dist_m: 90,
        },
    });
    v.push(Shot {
        id: "station_ride",
        title: "From a window seat of the train at Alderfield",
        refs: "RAIL-04 (from the passenger's viewpoint); T-12 train ride",
        look_for: "The platform and the village beyond at passenger eye height; nothing floating or clipping.",
        view: View::Ride {
            station,
            look_deg: 63,
        },
    });
    // Brackford as a whole.
    v.push(Shot {
        id: "village_aerial",
        title: "Brackford from above",
        refs: "T-12 aerial scale; COT-05, COT-09",
        look_for: "The whole village reads as one English place: streets, rows, the green spaces and the lane out to the bridge.",
        view: View::Aerial {
            focus: plan.east.centre(),
            toward: mm(plan.east.far_end()),
            dist_m: 320,
        },
    });
    v
}
