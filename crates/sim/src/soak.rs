//! The G2 ten-year soak (Section 37; G2 exit evidence, T-28 G2).
//!
//! Two villages with every G2 system on, left to run for ten villager
//! years with nobody touching them:
//!
//! - **Brookside**, grown from a seed, with its brook, flood harm, a farm
//!   with a wheat field and a sheep pasture, a county bus stop, a fire
//!   station, its school, surgery, church, shops and pub.
//! - **Thornley**, two kilometres west down a new lane, with its own
//!   parish council: a street of homes, a shop with a flat over it and a
//!   bus stop. It shares Brookside's school (places kept for its children,
//!   paid by the place) and fire station (a share of the bill), and both
//!   villages have first responders.
//! - **A branch line** from the main line to stations in both villages.
//!
//! Everything else is on: Management with the parish's budget, public
//! works, weather, winter roads with gritting, the regional economy (jobs,
//! cars and shopping in the towns, newcomers arriving by themselves up to
//! the homes there are), building condition with repairs, funerals, 999
//! calls, fires, collision harm, and the map split into districts 250 m
//! across (T-28).
//!
//! The run is checked every hour (nobody stuck, everyone in the right
//! district), every day (invariants, hunger) and every year (save and
//! load, the books of each council, calibrated ranges), and is
//! interrupted halfway: the half-time save, loaded and run on, must end in
//! the same world. A twin with no districts must end in the same world
//! too (the districts change nothing).

use crate::acceptance::Check;
use crate::brookside;
use crate::geo::EdgeKind;
use crate::model::*;
use crate::region::FIRST;
use crate::t09c::{BROOK_PIECE, FARMYARD_FRONT, TOP_FIELD};
use crate::works::{WorksMode, START_GRANT_P};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_tick, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};
use ec_sim_geography::built::PlaceKind;

pub const SOAK_NAME: &str = "g2-ten-year-soak";
pub const SOAK_VERSION: u32 = 1;

/// The main run's seed, and the two others for the spread.
pub const SEEDS: [u64; 3] = [0xEC37_0001, 0xEC37_0002, 0xEC37_0003];
/// Villager years watched (28 days each), from the second.
pub const YEARS: u64 = 10;
/// The districts (T-28), metres across.
pub const DISTRICT_M: u32 = 250;

/// Thornley's centre, its lane from Brookside and its street.
pub const THORNLEY: (i64, i64) = (-2250, -100);
pub const LANE_FROM: (i64, i64) = (-330, 0);
pub const LANE_TO: (i64, i64) = (-2100, 0);
pub const STREET_Y: i64 = -100;
pub const STREET_WEST: i64 = -2400;
/// Thornley's shop and bus stop, on the south side of its street.
pub const THORNLEY_SHOP: (i64, i64) = (-2200, STREET_Y - 6);
pub const THORNLEY_STOP: (i64, i64) = (-2140, STREET_Y - 6);
/// Brookside's bus stop and fire station.
pub const BROOKSIDE_STOP: (i64, i64) = (284, 12);
pub const FIRE_STATION: (i64, i64) = (-200, -74);
/// The second carrier's yard, on Bridge Lane near the county road.
pub const YARD: (i64, i64) = (250, -74);
/// Brookside's surgery and church, on the north side of Bridge Lane.
pub const SURGERY: (i64, i64) = (-120, -74);
pub const CHURCH: (i64, i64) = (-280, -74);

/// The railway runs south of the farm: down from the main line, west
/// along this line, over the brook on a bridge.
pub const LINE_Y: i64 = -300;
pub const BRIDGE_EAST: i64 = 200;
pub const BRIDGE_WEST: i64 = 60;
pub const LINE_WEST: i64 = -2500;
pub const SECTIONS_WEST: [i64; 4] = [-500, -1400, -2300, LINE_WEST];
pub const BROOKSIDE_STATION: (i64, i64) = (0, LINE_Y + 10);
pub const THORNLEY_STATION: (i64, i64) = (-2380, LINE_Y + 10);

/// Places kept at Brookside's school for Thornley's children (it has 22
/// to 28 aged 3 to 16 over the ten years; an English council must find
/// every child a place), and Thornley's share of the fire station's bill.
pub const SCHOOL_SEATS: u32 = 32;
pub const FIRE_SHARE_PCT: u32 = 40;
/// Ewes bought for the pasture.
pub const EWES: u32 = 30;

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;
pub const THORNLEY_V: VillageId = VillageId(1);

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn check(name: &str, pass: bool, detail: impl Into<String>) -> Check {
    Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    }
}

fn street(w: &mut World, a: (i64, i64), b: (i64, i64)) -> Result<String, String> {
    w.submit(Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind: EdgeKind::Street,
        bend: None,
        raised: false,
    })
}

fn place(w: &mut World, def: &str, at: (i64, i64), rot: u32) -> Result<PlaceId, String> {
    w.submit(Command::PlaceBuilding {
        def: def.into(),
        front: m(at.0, at.1),
        rot,
    })?;
    let b = BuildingId(w.buildings.len() as u32 - 1);
    Ok(w.places.iter().find(|p| p.building == b).unwrap().id)
}

fn year_start(year: u64) -> Tick {
    at((year - 1) * ec_sim_folk::life::YEAR_DAYS + 1, 0, 0)
}

/// The two villages as built, before the ten years.
#[derive(Clone)]
pub struct Region {
    pub w: World,
    /// The first day after it was built.
    pub day: u64,
    /// Newcomers are allowed up to this many households (the homes).
    pub cap: u32,
    pub messages: Vec<String>,
    pub school: Option<PlaceId>,
    pub fire_station: Option<PlaceId>,
    pub stations: Vec<PlaceId>,
}

impl Region {
    pub fn refused(&self) -> Vec<&String> {
        self.messages
            .iter()
            .filter(|m| m.contains("REFUSED"))
            .collect()
    }
}

/// Build the two villages from `seed`; `districts` splits the map.
pub fn region(seed: u64, districts: bool) -> Region {
    let p = brookside::village_seeded(true, seed);
    let mut w = p.w;
    w.run_until(at(p.day, 0, 0));
    let mut messages = Vec::new();
    let mut say = |what: &str, r: Result<String, String>| {
        messages.push(match r {
            Ok(s) => format!("{what}: {s}"),
            Err(e) => format!("REFUSED {what}: {e}"),
        })
    };
    let r = w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: START_GRANT_P,
    });
    say("public works", r);
    // Nobody new moves in while Thornley is built.
    let r = w.submit(Command::SetSettlement {
        enabled: false,
        max_households: 0,
    });
    say("newcomers paused", r);
    let r = w.submit(Command::FoundVillage {
        name: "Thornley".into(),
        centre: m(THORNLEY.0, THORNLEY.1),
        own_council: true,
    });
    say("Thornley founded", r);
    let r = w.submit(Command::RenameVillage {
        village: FIRST,
        name: "Brookside".into(),
    });
    say("Brookside named", r);
    // The lane, in sections under 300 m, and Thornley's street.
    let mut x = LANE_FROM.0;
    while x > LANE_TO.0 {
        let nx = (x - 295).max(LANE_TO.0);
        let r = street(&mut w, (x, 0), (nx, 0));
        say("lane", r);
        x = nx;
    }
    let r = street(&mut w, LANE_TO, (LANE_TO.0, STREET_Y));
    say("lane", r);
    let r = street(&mut w, (LANE_TO.0, STREET_Y), (THORNLEY.0, STREET_Y));
    say("Thornley street", r);
    let r = street(&mut w, (THORNLEY.0, STREET_Y), (STREET_WEST, STREET_Y));
    say("Thornley street", r);
    // Homes along the north side of the street.
    let mut x = LANE_TO.0 - 12;
    let mut i = 0;
    loop {
        let (def, wid) = if i % 3 == 0 {
            ("ec.cottage", 8)
        } else {
            ("ec.terrace_pair", 12)
        };
        if x - wid < STREET_WEST + 12 {
            break;
        }
        let r = place(&mut w, def, (x - wid / 2, STREET_Y + 6), 0).map(|_| def.to_string());
        say("Thornley home", r);
        x -= wid + 3;
        i += 1;
    }
    let r = place(&mut w, "ec.shop_with_flat", THORNLEY_SHOP, 2).map(|_| "the shop".into());
    say("Thornley shop", r);
    // A service lane round the back to its goods-in.
    let (sx, sy) = THORNLEY_SHOP;
    for (a, b) in [((sx + 12, STREET_Y), (sx + 12, sy - 18)), ((sx + 12, sy - 18), (sx - 6, sy - 18))] {
        let r = w.submit(Command::BuildRoad {
            a: m(a.0, a.1),
            b: m(b.0, b.1),
            kind: EdgeKind::ServiceLane,
            bend: None,
            raised: false,
        });
        say("Thornley shop's service lane", r);
    }
    // A second carrier's yard, by the county road, for the third shop.
    let r = place(&mut w, "ec.yard", YARD, 0).map(|_| "built".into());
    say("second carrier's yard", r);
    let r = place(&mut w, "ec.bus_stop", THORNLEY_STOP, 2).map(|_| "bus stop".into());
    say("Thornley bus stop", r);
    let r = place(&mut w, "ec.bus_stop", BROOKSIDE_STOP, 3).map(|_| "bus stop".into());
    say("Brookside bus stop", r);
    // Every system on.
    for (what, c) in [
        ("weather", Command::SetWeather { on: true }),
        ("winter roads", Command::SetWinterRoads { on: true }),
        ("regional economy", Command::SetRegionalEconomy { on: true }),
        (
            "building condition",
            Command::SetBuildingCondition {
                on: true,
                parish_repairs: true,
            },
        ),
        ("healthcare", Command::SetHealthcare { on: true }),
        ("999 calls", Command::SetMedical { on: true }),
        ("fires", Command::SetFires { on: true }),
        ("funerals", Command::SetFunerals { on: true }),
        ("collision harm", Command::SetHarm { on: true }),
        (
            "Brookside first responders",
            Command::SetFirstResponders {
                village: FIRST,
                on: true,
            },
        ),
        (
            "Thornley first responders",
            Command::SetFirstResponders {
                village: THORNLEY_V,
                on: true,
            },
        ),
    ] {
        let r = w.submit(c);
        say(what, r);
    }
    // The farm: wheat on Top Field now; Brook Piece is added as grass in
    // the spring, when grass can be sown (see `pasture`).
    let farm = place(&mut w, "ec.farmyard", FARMYARD_FRONT, 2);
    say("farmyard", farm.clone().map(|_| "farmyard".into()));
    if let Ok(farm) = farm {
        let r = w.submit(Command::AddField {
            name: "Top Field".into(),
            corners: TOP_FIELD.iter().map(|p| m(p.0, p.1)).collect(),
            farm,
        });
        say("Top Field", r);
    }
    // The fire station, shared with Thornley.
    let fire_station = place(&mut w, "ec.fire_station", FIRE_STATION, 0);
    say("fire station", fire_station.clone().map(|_| "built".into()));
    let fire_station = fire_station.ok();
    // A surgery and a church for Brookside.
    let r = place(&mut w, "ec.surgery", SURGERY, 0).map(|_| "built".into());
    say("surgery", r);
    let r = place(&mut w, "ec.church", CHURCH, 0).map(|_| "built".into());
    say("church", r);
    // The railway: south from the main line, west past the farm, over the
    // brook on a bridge, on to Thornley.
    let r = street(&mut w, (BROOKSIDE_STATION.0, -80), (BROOKSIDE_STATION.0, LINE_Y + 15));
    say("Brookside station road", r);
    let r = street(&mut w, (STREET_WEST, STREET_Y), (STREET_WEST, LINE_Y + 15));
    say("Thornley station road", r);
    let mut stations = Vec::new();
    for (name, at) in [
        ("Brookside station", BROOKSIDE_STATION),
        ("Thornley station", THORNLEY_STATION),
    ] {
        let r = place(&mut w, "ec.station", at, 2);
        say(name, r.clone().map(|_| "built".into()));
        stations.extend(r.ok());
    }
    if let Some(g) = w.rail_gateway() {
        let gx = g.x / 1000;
        let mut legs: Vec<((i64, i64), bool)> = vec![
            ((gx, LINE_Y), false),
            ((BRIDGE_EAST, LINE_Y), false),
            ((BRIDGE_WEST, LINE_Y), true),
        ];
        legs.extend(SECTIONS_WEST.iter().map(|x| ((*x, LINE_Y), false)));
        for ((x, y), raised) in legs {
            let r = w.submit(Command::BuildRailway {
                to: m(x, y),
                bend: None,
                raised,
            });
            say("railway", r);
        }
    } else {
        say("railway", Err("no main line".into()));
    }
    let school = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::School)
        .map(|p| p.id);
    if let Some(s) = school {
        let r = w.submit(Command::ShareSchool {
            school: s,
            partner: THORNLEY_V,
            seats: SCHOOL_SEATS,
            charge_p: None,
        });
        say("school shared", r);
    }
    if let Some(s) = fire_station {
        let r = w.submit(Command::ShareStation {
            station: s,
            partner: THORNLEY_V,
            share_pct: FIRE_SHARE_PCT,
        });
        say("fire station shared", r);
    }
    // Grit every street the parishes look after.
    let streets: Vec<RoadId> = w
        .roads
        .iter()
        .filter(|r| !r.removed && r.kind == EdgeKind::Street)
        .map(|r| r.id)
        .collect();
    let mut gritted = 0;
    for r in &streets {
        match w.submit(Command::GritRoad { road: *r, on: true }) {
            Ok(_) => gritted += 1,
            Err(e) => say("grit", Err(format!("{r}: {e}"))),
        }
    }
    say(
        "gritting route",
        Ok(format!("{gritted} of {} streets", streets.len())),
    );
    if districts {
        let r = w.submit(Command::SetDistricts { metres: DISTRICT_M });
        say("districts", r);
    }
    let cap = w
        .places
        .iter()
        .filter(|p| p.kind == PlaceKind::Home)
        .count() as u32;
    let r = w.submit(Command::SetSettlement {
        enabled: true,
        max_households: cap,
    });
    say("newcomers", r);
    Region {
        w,
        day: p.day,
        cap,
        messages,
        school,
        fire_station,
        stations,
    }
}

// ------------------------------------------------------------ the run

/// One villager year of the run.
#[derive(Clone, Debug, Default)]
pub struct SoakYear {
    pub year: u64,
    /// At the end of the year, Brookside then Thornley.
    pub people: [u32; 2],
    pub households: [u32; 2],
    pub births: u32,
    pub deaths: u32,
    pub moved_away: u32,
    pub new_households: u32,
    /// Sum over the days of each live resident's chance of dying that day
    /// (parts per million).
    pub death_ppm_days: u64,
    pub person_days: [u64; 2],
    pub fertile_days: u64,
    pub employed_days: u64,
    pub seeking_days: u64,
    pub hungry: [u64; 2],
    /// Each council's ordinary income and bills, one-off net and closing
    /// balance (pence), Brookside then Thornley.
    pub councils: Vec<(String, i64, i64, i64, i64)>,
    /// Money between the two villages' people, businesses and councils.
    pub between: Vec<(String, i64, u32)>,
    pub wheat: Vec<i64>,
    pub handoffs: u64,
    pub wall_ms: u128,
    pub save_bytes: usize,
    pub ledger: usize,
    /// The save loaded back to the same world.
    pub reloads: bool,
    pub violations: Vec<String>,
}

/// One whole run.
#[derive(Clone, Debug, Default)]
pub struct SoakRun {
    pub seed: u64,
    pub districts: bool,
    pub cap: u32,
    pub setup: Vec<String>,
    pub start_people: [u32; 2],
    pub years: Vec<SoakYear>,
    /// Hourly looks at everyone (people x hours) and what was wrong.
    pub looks: u64,
    pub stuck: Vec<String>,
    pub stuck_n: u64,
    pub away: Vec<String>,
    pub away_n: u64,
    pub wrong_district: Vec<String>,
    pub wrong_district_n: u64,
    pub violations: Vec<String>,
    pub hash: u64,
    pub plain_hash: u64,
    /// The save at the start of the halfway year, and the end.
    pub half_save: String,
    pub half_tick: Tick,
    pub end_save: String,
    pub end_tick: Tick,
    pub events: Vec<String>,
    pub wall_ms: u128,
}

/// The first villager year watched, and the halfway year.
pub const FIRST_YEAR: u64 = 2;
pub const HALF_YEAR: u64 = FIRST_YEAR + YEARS / 2;
/// Nobody should be on the move this long without stopping.
pub const STUCK_HOURS: u64 = 5;
/// A carter can be out with the handcart all through a shift.
pub const CART_HOURS: u64 = 12;
/// Nobody should be away from home this long (outside hospital).
pub const AWAY_HOURS: u64 = 36;
/// When the farmer puts Brook Piece down to grass and buys the flock: the
/// first spring, day 3 at 08:00.
pub const PASTURE_DAY: u64 = 3;

fn moving(s: &ResState) -> bool {
    matches!(
        s,
        ResState::Walking(_)
            | ResState::WithCart { .. }
            | ResState::Driving(_)
            | ResState::Riding { .. }
            | ResState::Train { .. }
            | ResState::Crew { .. }
    )
}

/// What someone is doing, in words, for the report.
pub fn state_label(w: &World, s: &ResState) -> String {
    let trip = |verb: &str, t: &ec_sim_folk::people::Trip| {
        format!(
            "{verb} from {} to {} ({:?}), set off {}, due {}",
            w.place(t.from).name,
            w.place(t.to).name,
            t.purpose,
            fmt_tick(t.depart),
            fmt_tick(t.arrive)
        )
    };
    match s {
        ResState::At(p) => format!("at {}", w.place(*p).name),
        ResState::Walking(t) => trip("walking", t),
        ResState::Driving(t) => trip("driving", t),
        ResState::WithCart { .. } => "with the handcart".into(),
        ResState::Riding { to, .. } => format!("on the bus to {}", w.place(*to).name),
        ResState::Train { to, .. } => format!("on the train to {}", w.place(*to).name),
        ResState::Care { .. } => "in an ambulance or hospital".into(),
        ResState::Crew { .. } => "out with the fire engine".into(),
        ResState::Patient { .. } => "in the ambulance service's care".into(),
        ResState::Gone => "gone".into(),
    }
}

fn in_care(s: &ResState) -> bool {
    matches!(s, ResState::Care { .. } | ResState::Patient { .. })
}

/// The village a council account looks after: Brookside 0, Thornley 1.
fn council_ix(a: Account) -> Option<usize> {
    match a {
        Account::Parish => Some(0),
        Account::Council(n) => Some(n as usize),
        _ => None,
    }
}

/// The village whose people, businesses or council an account belongs to.
fn village_of_account(w: &World, a: Account) -> Option<usize> {
    match a {
        Account::Household(h) => Some(w.village_of_household(h).0 as usize),
        Account::ShopTill(s) => Some(w.village_of_place(w.shops[s.index()].place).0 as usize),
        Account::Business(b) => {
            let p = w.finance.businesses[b.index()].place;
            Some(w.village_of_place(p).0 as usize)
        }
        a => council_ix(a),
    }
}

fn reason_key(r: &str) -> String {
    let r = r.trim_start_matches(|c: char| c.is_ascii_digit() || c == ' ');
    r.split(|c: char| c.is_ascii_digit() || c == '(' || c == ':' || c == ',')
        .next()
        .unwrap_or("")
        .trim()
        .to_string()
}

/// Run the two villages for `years` villager years from the second.
pub fn soak_run(seed: u64, districts: bool, years: u64) -> SoakRun {
    let t0 = std::time::Instant::now();
    let r = region(seed, districts);
    let mut run = SoakRun {
        seed,
        districts,
        cap: r.cap,
        setup: r.messages.clone(),
        ..Default::default()
    };
    let mut w = r.w;
    w.run_until(year_start(FIRST_YEAR));
    let by_village = |w: &World| {
        let mut n = [0u32; 2];
        for x in w.residents.iter().filter(|x| x.state != ResState::Gone) {
            n[(w.village_of_household(x.household).0 as usize).min(1)] += 1;
        }
        n
    };
    run.start_people = by_village(&w);
    let n0 = w.residents.len();
    let mut moving_since: Vec<Option<(Tick, std::mem::Discriminant<ResState>)>> = vec![None; n0];
    let mut home_at: Vec<Tick> = vec![w.tick; n0];
    let cell = w.partitions.cell_mm;
    for year in FIRST_YEAR..FIRST_YEAR + years {
        let ty = std::time::Instant::now();
        let from = w.ledger.len();
        let harvests = w.farm.harvests.len();
        let handoffs = w.partitions.handoffs;
        if year == HALF_YEAR {
            run.half_save = w.save_string();
            run.half_tick = w.tick;
        }
        let mut y = SoakYear {
            year,
            ..Default::default()
        };
        let first_day = (year - 1) * ec_sim_folk::life::YEAR_DAYS + 1;
        for day in first_day..first_day + ec_sim_folk::life::YEAR_DAYS {
            if year == FIRST_YEAR && day == first_day + PASTURE_DAY - 1 {
                w.run_until(at(day, 8, 0));
                pasture(&mut w, &mut run.setup);
            }
            for hour in 1..=24u64 {
                let t = at(day, 0, 0) + hour * HOUR;
                w.run_until(t);
                let now = w.tick;
                if w.residents.len() > moving_since.len() {
                    moving_since.resize(w.residents.len(), None);
                    home_at.resize(w.residents.len(), now);
                }
                for x in w.residents.iter() {
                    let i = x.id.index();
                    if x.state == ResState::Gone {
                        continue;
                    }
                    run.looks += 1;
                    if moving(&x.state) {
                        // From when they started doing this (a carter's
                        // shift and the walk home are two things).
                        let kind = std::mem::discriminant(&x.state);
                        let since = match moving_since[i] {
                            Some((t, k)) if k == kind => t,
                            _ => {
                                moving_since[i] = Some((now, kind));
                                now
                            }
                        };
                        // A carter's working day is spent with the handcart.
                        let limit = if matches!(x.state, ResState::WithCart { .. }) {
                            CART_HOURS
                        } else {
                            STUCK_HOURS
                        };
                        if now - since > limit * HOUR {
                            run.stuck_n += 1;
                            if run.stuck.len() < 8 {
                                run.stuck.push(format!(
                                    "{} {}: on the move since {} ({}; {})",
                                    fmt_tick(now),
                                    x.name,
                                    fmt_tick(since),
                                    state_label(&w, &x.state),
                                    x.last_note
                                ));
                            }
                            moving_since[i] = Some((now, kind));
                        }
                    } else {
                        moving_since[i] = None;
                    }
                    let home = w.households[x.household.index()].home;
                    if x.state == ResState::At(home) || in_care(&x.state) {
                        home_at[i] = now;
                    } else if now - home_at[i] > AWAY_HOURS * HOUR {
                        run.away_n += 1;
                        if run.away.len() < 8 {
                            run.away.push(format!(
                                "{} {}: not home since {} ({}; {})",
                                fmt_tick(now),
                                x.name,
                                fmt_tick(home_at[i]),
                                state_label(&w, &x.state),
                                x.last_note
                            ));
                        }
                        home_at[i] = now;
                    }
                    if cell > 0 {
                        let want = crate::t28::where_now(&w, x.id, now, cell).0;
                        let got = w.district_of(x.id, now);
                        if want != got {
                            run.wrong_district_n += 1;
                            if run.wrong_district.len() < 8 {
                                run.wrong_district.push(format!(
                                    "{} {}: district {got}, should be {want} ({:?})",
                                    fmt_tick(now),
                                    x.name,
                                    x.state
                                ));
                            }
                        }
                    }
                }
                if hour == 23 {
                    for x in w.residents.iter().filter(|x| x.state != ResState::Gone) {
                        let v = (w.village_of_household(x.household).0 as usize).min(1);
                        y.person_days[v] += 1;
                        y.hungry[v] += x.today.went_hungry as u64;
                        if (15..=44).contains(&x.age) {
                            y.fertile_days += 1;
                        }
                        if x.job.is_some() {
                            y.employed_days += 1;
                        } else if x.seeking_work {
                            y.seeking_days += 1;
                        }
                        y.death_ppm_days += ec_sim_folk::life::mortality_ppm(x.age);
                    }
                }
            }
            if day % 7 == 0 {
                for v in w.check_invariants() {
                    if y.violations.len() < 10 {
                        y.violations.push(format!("day {day}: {v}"));
                    }
                }
            }
        }
        // The year's end: everything checked, saved and loaded back.
        y.people = by_village(&w);
        for h in w.households.iter().filter(|h| !h.members.is_empty()) {
            y.households[(w.village_of_place(h.home).0 as usize).min(1)] += 1;
        }
        if let Some(b) = w.life.years.iter().find(|b| b.year == year) {
            y.births = b.births;
            y.deaths = b.deaths;
            y.moved_away = b.moved_away;
            y.new_households = b.new_households;
        }
        y.councils = council_books(&w, from);
        y.between = between(&w, from);
        y.wheat = w.farm.harvests[harvests..]
            .iter()
            .filter(|h| h.area_m2 > 0)
            .map(|h| h.kg * 1000 / h.area_m2)
            .collect();
        y.handoffs = w.partitions.handoffs - handoffs;
        let save = w.save_string();
        y.save_bytes = save.len();
        y.ledger = w.ledger.len();
        y.reloads = match World::load_string(&save) {
            Ok(back) => back.state_hash() == w.state_hash(),
            Err(e) => {
                y.violations.push(format!("year {year}: the save does not load: {e}"));
                false
            }
        };
        y.wall_ms = ty.elapsed().as_millis();
        run.violations.extend(y.violations.iter().cloned());
        run.years.push(y);
    }
    run.end_tick = w.tick;
    run.end_save = w.save_string();
    run.hash = w.state_hash();
    run.plain_hash = w.hash_without(&crate::t28::BOOKKEEPING);
    run.events = happenings(&w);
    run.wall_ms = t0.elapsed().as_millis();
    run
}

/// The farmer's spring: Brook Piece down to grass and a flock bought.
fn pasture(w: &mut World, notes: &mut Vec<String>) {
    let Some(farm) = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::Farm)
        .map(|p| p.id)
    else {
        return;
    };
    let r = w.submit(Command::AddField {
        name: "Brook Piece".into(),
        corners: BROOK_PIECE.iter().map(|p| m(p.0, p.1)).collect(),
        farm,
    });
    notes.push(match r {
        Ok(s) => format!("spring: {s}"),
        Err(e) => format!("REFUSED spring field: {e}"),
    });
    if let Some(f) = w.farm.fields.iter().position(|f| f.name == "Brook Piece") {
        let r = w.submit(Command::SetFieldUse {
            field: f as u32,
            pasture: true,
        });
        notes.push(match r {
            Ok(s) => format!("spring: {s}"),
            Err(e) => format!("REFUSED spring pasture: {e}"),
        });
        let r = w.submit(Command::BuyFlock { farm, ewes: EWES });
        notes.push(match r {
            Ok(s) => format!("spring: {s}"),
            Err(e) => format!("REFUSED spring flock: {e}"),
        });
    }
}

/// Each council's year from ledger entry `from`: (name, ordinary in,
/// ordinary out, one-off net, balance now).
fn council_books(w: &World, from: usize) -> Vec<(String, i64, i64, i64, i64)> {
    let accounts: Vec<Account> = std::iter::once(Account::Parish)
        .chain((1..=w.region.councils.len()).map(|n| Account::Council(n as u16)))
        .collect();
    accounts
        .into_iter()
        .map(|a| {
            let (mut i, mut o, mut one) = (0, 0, 0);
            for e in w.ledger[from..]
                .iter()
                .filter(|e| e.ledger == Ledger::Money && (e.from == a) != (e.to == a))
            {
                let into = e.to == a;
                if crate::t19::one_off(&reason_key(&e.reason)) {
                    one += if into { e.amount } else { -e.amount };
                } else if into {
                    i += e.amount;
                } else {
                    o += e.amount;
                }
            }
            (w.council_label(a), i, o, one, w.balance(a))
        })
        .collect()
}

/// Money that went from one village's people, businesses or council to
/// the other's, by what for.
fn between(w: &World, from: usize) -> Vec<(String, i64, u32)> {
    let mut by: std::collections::BTreeMap<String, (i64, u32)> = Default::default();
    for e in w.ledger[from..].iter().filter(|e| e.ledger == Ledger::Money) {
        let (Some(a), Some(b)) = (village_of_account(w, e.from), village_of_account(w, e.to)) else {
            continue;
        };
        if a == b {
            continue;
        }
        let names = ["Brookside", "Thornley"];
        let k = format!(
            "{} to {}: {}",
            names[a.min(1)],
            names[b.min(1)],
            reason_key(&e.reason)
        );
        let x = by.entry(k).or_default();
        x.0 += e.amount;
        x.1 += 1;
    }
    by.into_iter().map(|(k, (p, n))| (k, p, n)).collect()
}

/// What happened over the run, counted from the world's records.
fn happenings(w: &World) -> Vec<String> {
    let mut v = Vec::new();
    let (births, deaths, away, newc): (u32, u32, u32, u32) =
        w.life.years.iter().fold((0, 0, 0, 0), |a, y| {
            (
                a.0 + y.births,
                a.1 + y.deaths,
                a.2 + y.moved_away,
                a.3 + y.new_households,
            )
        });
    v.push(format!(
        "{births} births, {deaths} deaths, {away} moved away, {newc} new households"
    ));
    let f = &w.funerals.stats;
    v.push(format!(
        "{} funerals held ({} in church, {} in the towns); {} buried in the churchyard, {} cremated",
        f.held, f.in_church, f.in_towns, f.buried_churchyard, f.cremated
    ));
    let fs = &w.fires.stats;
    v.push(format!(
        "{} fires: {} answered by the village station, {} by the county",
        fs.fires, fs.by_station, fs.by_county
    ));
    let ms = &w.medical.stats;
    v.push(format!(
        "{} 999 calls: {} dealt with by phone, {} taken to hospital, {} admitted; first responders sent {} times, first there {}",
        ms.calls, ms.phone, ms.conveyed, ms.admitted, ms.cfr_sent, ms.cfr_first
    ));
    let es = &w.emergency.stats;
    v.push(format!(
        "{} collisions ({} minor, {} serious, {} fatal)",
        es.impacts, es.minor, es.serious, es.fatal
    ));
    let closures = w.water.closures.len();
    let flooded: std::collections::BTreeSet<PlaceId> =
        w.damage.notes.iter().map(|n| n.place).collect();
    v.push(format!(
        "{closures} ways closed by flood water; {} buildings flooded",
        flooded.len()
    ));
    let mut grit: std::collections::BTreeMap<String, (u32, u32)> = Default::default();
    for r in &w.winter.runs {
        let k = if r.went {
            r.by.clone()
        } else {
            "did not go out".to_string()
        };
        let e = grit.entry(k).or_default();
        e.0 += 1;
        e.1 += r.snow as u32;
    }
    v.push(format!(
        "gritting runs: {}",
        grit.iter()
            .map(|(k, (n, snow))| format!("{k} {n} ({snow} in snow)"))
            .collect::<Vec<_>>()
            .join(", ")
    ));
    let rs = &w.rail.stats;
    v.push(format!(
        "{} trains ran, {} cancelled; {} boardings, {} fares; {} took the bus instead, {} gave up",
        rs.runs,
        rs.cancelled,
        rs.boardings,
        crate::works::pounds(rs.fares_p),
        rs.by_bus,
        rs.gave_up
    ));
    let lambs: i64 = w
        .ledger
        .iter()
        .filter(|e| e.ledger == Ledger::Money && e.reason.starts_with("lambs sold"))
        .map(|e| e.amount)
        .sum();
    v.push(format!(
        "{} wheat harvests; {} of lambs sold; {} sheep on the farm at the end",
        w.farm.harvests.len(),
        crate::works::pounds(lambs),
        w.sheep.sheep.len()
    ));
    v.push(format!("{} ledger entries", w.ledger.len()));
    v
}

// ------------------------------------------------------------ the report

/// The ten-year soak's evidence.
#[derive(Clone, Debug, Default)]
pub struct SoakReport {
    pub checks: Vec<Check>,
    /// One run per seed, with districts.
    pub runs: Vec<SoakRun>,
    /// The first seed's halfway save, loaded and run to the end.
    pub resumed_hash: u64,
    /// The first seed again without districts (hash without bookkeeping).
    pub twin_hash: u64,
    /// The crash-safe save: what was tried and what came back.
    pub checkpoint: Vec<(String, bool)>,
}

/// The first seed's twin: built without districts, the same spring, run to
/// `end`.
pub fn twin(seed: u64, end: Tick) -> u64 {
    let r = region(seed, false);
    let mut w = r.w;
    let mut notes = Vec::new();
    let day = (FIRST_YEAR - 1) * ec_sim_folk::life::YEAR_DAYS + PASTURE_DAY;
    w.run_until(at(day, 8, 0));
    pasture(&mut w, &mut notes);
    w.run_until(end);
    w.hash_without(&crate::t28::BOOKKEEPING)
}

/// A save made the safe way (temp file, then rename) survives a crash part
/// way through the next save: the half-written file is left behind, the
/// last good save still loads, and the next save keeps the old one as
/// `.bak`.
pub fn checkpoint(first: &str, second: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let dir = std::env::temp_dir().join(format!("ec_soak_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        out.push((format!("could not make {}: {e}", dir.display()), false));
        return out;
    }
    let path = dir.join("soak.ecsave");
    let (Ok(a), Ok(b)) = (World::load_string(first), World::load_string(second)) else {
        out.push(("the saves did not load".into(), false));
        return out;
    };
    let (ha, hb) = (a.state_hash(), b.state_hash());
    let saved = a.save_to_path(&path).is_ok();
    out.push(("the halfway world saved to disk".into(), saved));
    // The crash: the next save stopped half way through writing its temp
    // file, before the rename.
    let tmp = path.with_extension("ecsave.tmp");
    let half = &second.as_bytes()[..second.len() / 2];
    let torn = std::fs::write(&tmp, half).is_ok();
    out.push((
        format!("a crash left a half-written temp file ({} bytes)", half.len()),
        torn,
    ));
    let back = World::load_from_path(&path).map(|w| w.state_hash());
    out.push((
        "the last good save still loads, to the same world".into(),
        back == Ok(ha),
    ));
    out.push((
        "the half-written file does not load".into(),
        World::load_from_path(&tmp).is_err(),
    ));
    let next = b.save_to_path(&path).is_ok();
    let now = World::load_from_path(&path).map(|w| w.state_hash());
    let bak = World::load_from_path(&path.with_extension("ecsave.bak")).map(|w| w.state_hash());
    out.push((
        "the next save goes through over it and loads".into(),
        next && now == Ok(hb),
    ));
    out.push((
        "and the one before is kept as .bak".into(),
        bak == Ok(ha),
    ));
    out.push((
        "no temp file left behind".into(),
        !tmp.exists(),
    ));
    let _ = std::fs::remove_dir_all(&dir);
    out
}

impl SoakRun {
    fn all_years(&self) -> impl Iterator<Item = &SoakYear> {
        self.years.iter()
    }
    /// Seeking work per 1,000 of the labour force, after the first year.
    pub fn unemployed_pml(&self) -> u64 {
        let (e, s) = self
            .years
            .iter()
            .skip(1)
            .fold((0, 0), |a, y| (a.0 + y.employed_days, a.1 + y.seeking_days));
        s * 1000 / (e + s).max(1)
    }
    /// Hungry person-days per 100,000 in village `v`.
    pub fn hungry_per_100k(&self, v: usize) -> u64 {
        let (h, d) = self
            .years
            .iter()
            .fold((0, 0), |a, y| (a.0 + y.hungry[v], a.1 + y.person_days[v]));
        h * 100_000 / d.max(1)
    }
}

/// Everything: three seeds for ten years, the first interrupted halfway
/// and resumed, its twin without districts and the crash-safe save.
pub fn run() -> SoakReport {
    let mut rep = SoakReport::default();
    for seed in SEEDS {
        rep.runs.push(soak_run(seed, true, YEARS));
    }
    let first = &rep.runs[0];
    rep.resumed_hash = match World::load_string(&first.half_save) {
        Ok(mut w) => {
            w.run_until(first.end_tick);
            w.state_hash()
        }
        Err(_) => 0,
    };
    rep.twin_hash = twin(first.seed, first.end_tick);
    rep.checkpoint = checkpoint(&first.half_save, &first.end_save);
    rep.checks = checks(&rep);
    rep
}

fn pct(pml: u64) -> String {
    format!("{}.{}%", pml / 10, pml % 10)
}

fn per_k(p100k: u64) -> String {
    format!("{}.{:02}", p100k / 100, p100k % 100)
}

fn checks(rep: &SoakReport) -> Vec<Check> {
    use crate::t19::{poisson_ok, sqrt_ceil, HUNGER_PER_K, TFR_X100, UNEMPLOYED_PCT, WHEAT_ANY, WHEAT_MEAN};
    use ec_sim_folk::life::YEAR_DAYS;
    let all = &rep.runs;
    let mut c = Vec::new();
    let refused: Vec<&String> = all
        .iter()
        .flat_map(|r| r.setup.iter())
        .filter(|m| m.contains("REFUSED"))
        .collect();
    c.push(check(
        "setup: both villages, the lane, the shared school and fire station, the railway and the spring flock built with nothing refused",
        refused.is_empty(),
        if refused.is_empty() {
            format!("{} commands per seed accepted", all[0].setup.len())
        } else {
            refused.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("; ")
        },
    ));
    c.push(check(
        &format!("{} seeds each ran {YEARS} villager years", all.len()),
        all.iter().all(|r| r.years.len() as u64 == YEARS),
        all.iter()
            .map(|r| format!("{:#x}: {} years in {:.1} s", r.seed, r.years.len(), r.wall_ms as f64 / 1000.0))
            .collect::<Vec<_>>()
            .join("; "),
    ));
    c.push(check(
        "every home stays lived in and both villages keep their people",
        all.iter().all(|r| {
            r.years
                .iter()
                .all(|y| y.households[0] + y.households[1] + 2 >= r.cap && y.people[0] > 0 && y.people[1] > 0)
        }),
        all.iter()
            .map(|r| {
                let last = r.years.last().cloned().unwrap_or_default();
                format!(
                    "{:#x}: Brookside {} -> {}, Thornley {} -> {} people; households {}..{} of {} homes",
                    r.seed,
                    r.start_people[0],
                    last.people[0],
                    r.start_people[1],
                    last.people[1],
                    r.years.iter().map(|y| y.households[0] + y.households[1]).min().unwrap_or(0),
                    r.years.iter().map(|y| y.households[0] + y.households[1]).max().unwrap_or(0),
                    r.cap
                )
            })
            .collect::<Vec<_>>()
            .join("; "),
    ));
    let looks: u64 = all.iter().map(|r| r.looks).sum();
    let stuck: u64 = all.iter().map(|r| r.stuck_n).sum();
    c.push(check(
        &format!("every hour: nobody on the move for more than {STUCK_HOURS} hours ({CART_HOURS} with a handcart)"),
        stuck == 0,
        format!(
            "{stuck} of {looks} looks{}",
            all.iter()
                .flat_map(|r| r.stuck.iter())
                .take(3)
                .map(|s| format!("; {s}"))
                .collect::<String>()
        ),
    ));
    let away: u64 = all.iter().map(|r| r.away_n).sum();
    c.push(check(
        &format!("every hour: nobody away from home for more than {AWAY_HOURS} hours, outside hospital"),
        away == 0,
        format!(
            "{away} found{}",
            all.iter()
                .flat_map(|r| r.away.iter())
                .take(3)
                .map(|s| format!("; {s}"))
                .collect::<String>()
        ),
    ));
    let wrong: u64 = all.iter().map(|r| r.wrong_district_n).sum();
    c.push(check(
        &format!("every hour: everyone counted in the district they are in ({DISTRICT_M} m districts, T-28)"),
        wrong == 0 && looks > 0,
        format!(
            "{wrong} wrong of {looks}{}",
            all.iter()
                .flat_map(|r| r.wrong_district.iter())
                .take(3)
                .map(|s| format!("; {s}"))
                .collect::<String>()
        ),
    ));
    c.push(check(
        "every week: no invariant broken (people, stock, money, places)",
        all.iter().all(|r| r.violations.is_empty()),
        {
            let v: Vec<&String> = all.iter().flat_map(|r| r.violations.iter()).take(5).collect();
            if v.is_empty() {
                format!("{} weekly checks", all.iter().map(|r| r.years.len() * 4).sum::<usize>())
            } else {
                v.iter().map(|s| s.as_str()).collect::<Vec<_>>().join("; ")
            }
        },
    ));
    c.push(check(
        "every year: the save loads back to the same world",
        all.iter().all(|r| r.years.iter().all(|y| y.reloads)),
        all.iter()
            .map(|r| {
                format!(
                    "{:#x}: {} of {} years, save {:.1} MB at the end",
                    r.seed,
                    r.years.iter().filter(|y| y.reloads).count(),
                    r.years.len(),
                    r.years.last().map_or(0, |y| y.save_bytes) as f64 / 1e6
                )
            })
            .collect::<Vec<_>>()
            .join("; "),
    ));
    let f = &all[0];
    c.push(check(
        &format!("interrupted halfway: year {HALF_YEAR}'s save, loaded and run on, ends in the same world"),
        rep.resumed_hash == f.hash && f.hash != 0,
        format!(
            "from {} to {}: {:016x}, uninterrupted {:016x}",
            fmt_tick(f.half_tick),
            fmt_tick(f.end_tick),
            rep.resumed_hash,
            f.hash
        ),
    ));
    c.push(check(
        "the districts change nothing: a twin without them ends in the same world",
        rep.twin_hash == f.plain_hash,
        format!(
            "{:016x} and {:016x} (state hash without the districts' own bookkeeping)",
            rep.twin_hash, f.plain_hash
        ),
    ));
    c.push(check(
        "a crash while saving leaves the last good save",
        !rep.checkpoint.is_empty() && rep.checkpoint.iter().all(|x| x.1),
        rep.checkpoint
            .iter()
            .map(|(s, ok)| format!("{s}: {}", if *ok { "yes" } else { "NO" }))
            .collect::<Vec<_>>()
            .join("; "),
    ));
    let deaths: u64 = all.iter().flat_map(|r| r.all_years()).map(|y| y.deaths as u64).sum();
    let e_deaths: u64 = all.iter().flat_map(|r| r.all_years()).map(|y| y.death_ppm_days).sum::<u64>()
        / (YEAR_DAYS * 1000);
    c.push(check(
        "deaths match the life table",
        poisson_ok(deaths, e_deaths),
        format!(
            "{deaths} deaths against {}.{:03} expected from the residents' ages (within two standard deviations)",
            e_deaths / 1000,
            e_deaths % 1000
        ),
    ));
    let births: u64 = all.iter().flat_map(|r| r.all_years()).map(|y| y.births as u64).sum();
    let fdays: u64 = all.iter().flat_map(|r| r.all_years()).map(|y| y.fertile_days).sum();
    let e_at = |tfr: u64| fdays * tfr * 10 / (60 * YEAR_DAYS);
    let (lo, hi) = (e_at(*TFR_X100.start()), e_at(*TFR_X100.end()));
    let implied = births * 60 * YEAR_DAYS * 100 / fdays.max(1);
    c.push(check(
        "births match England and Wales's fertility since 2016",
        (births * 1000 + 2 * sqrt_ceil(lo * 1000) + 1000 >= lo)
            && (births * 1000 <= hi + 2 * sqrt_ceil(hi * 1000) + 1000),
        format!(
            "{births} births in {} person-years aged 15-44: {}.{:03} expected at 1.41 children per woman, {}.{:03} at 1.81 (implied rate {}.{:02})",
            fdays / YEAR_DAYS,
            lo / 1000,
            lo % 1000,
            hi / 1000,
            hi % 1000,
            implied / 100,
            implied % 100
        ),
    ));
    c.push(check(
        "unemployment averages within 1-10% after the first year (ONS 4.6%)",
        all.iter().all(|r| UNEMPLOYED_PCT.contains(&r.unemployed_pml().div_ceil(10))),
        all.iter()
            .map(|r| format!("{:#x}: {}", r.seed, pct(r.unemployed_pml())))
            .collect::<Vec<_>>()
            .join("; "),
    ));
    c.push(check(
        "each village under 2 hungry person-days per 1,000 (UK: 5% of households went a whole day without food in a month)",
        all.iter().all(|r| (0..2).all(|v| r.hungry_per_100k(v) < HUNGER_PER_K * 100)),
        all.iter()
            .map(|r| {
                format!(
                    "{:#x}: Brookside {}, Thornley {}",
                    r.seed,
                    per_k(r.hungry_per_100k(0)),
                    per_k(r.hungry_per_100k(1))
                )
            })
            .collect::<Vec<_>>()
            .join("; "),
    ));
    c.push(check(
        "each council's ordinary income covers its ordinary bills every year",
        all.iter().all(|r| {
            r.years
                .iter()
                .all(|y| y.councils.iter().all(|k| k.1 >= k.2))
        }),
        all.iter()
            .map(|r| {
                let names: Vec<String> = r.years[0].councils.iter().map(|k| k.0.clone()).collect();
                let worst: Vec<String> = names
                    .iter()
                    .enumerate()
                    .map(|(i, n)| {
                        let w = r
                            .years
                            .iter()
                            .filter_map(|y| y.councils.get(i))
                            .map(|k| k.1 - k.2)
                            .min()
                            .unwrap_or(0);
                        format!("{n} worst year {}", crate::works::pounds(w))
                    })
                    .collect();
                format!("{:#x}: {}", r.seed, worst.join(", "))
            })
            .collect::<Vec<_>>()
            .join("; "),
    ));
    let wheat: Vec<i64> = all.iter().flat_map(|r| r.all_years()).flat_map(|y| y.wheat.iter().copied()).collect();
    let mean = wheat.iter().sum::<i64>() / (wheat.len().max(1) as i64);
    let tha = |v: i64| format!("{}.{:02}", v / 100, v % 100);
    c.push(check(
        "wheat yields sit in Defra's range",
        !wheat.is_empty() && WHEAT_MEAN.contains(&mean) && wheat.iter().all(|t| WHEAT_ANY.contains(t)),
        format!(
            "{} field-years, mean {} t/ha (7-9), lowest {}, highest {}",
            wheat.len(),
            tha(mean),
            tha(wheat.iter().copied().min().unwrap_or(0)),
            tha(wheat.iter().copied().max().unwrap_or(0))
        ),
    ));
    let trade: Vec<String> = ["wages", "retail sale", "carriage", "places kept at Village school"]
        .iter()
        .filter(|k| {
            !all.iter().all(|r| {
                r.years
                    .iter()
                    .flat_map(|y| y.between.iter())
                    .any(|b| b.0.ends_with(*k))
            })
        })
        .map(|k| k.to_string())
        .collect();
    c.push(check(
        "the villages trade: wages, shopping, carriage and the shared school's places are paid between them every run",
        trade.is_empty(),
        if trade.is_empty() {
            all.iter()
                .map(|r| {
                    let (p, n) = r
                        .years
                        .iter()
                        .flat_map(|y| y.between.iter())
                        .fold((0, 0), |a, b| (a.0 + b.1, a.1 + b.2));
                    format!("{:#x}: {n} payments, {}", r.seed, crate::works::pounds(p))
                })
                .collect::<Vec<_>>()
                .join("; ")
        } else {
            format!("missing: {}", trade.join(", "))
        },
    ));
    let slowest = all
        .iter()
        .flat_map(|r| r.years.iter())
        .map(|y| y.wall_ms)
        .max()
        .unwrap_or(0);
    c.push(check(
        "speed: no villager year takes more than 15 s with the hourly checks",
        slowest <= 15_000,
        format!(
            "slowest {:.1} s; about {} people",
            slowest as f64 / 1000.0,
            all[0].years.last().map_or(0, |y| y.people[0] + y.people[1])
        ),
    ));
    c
}

/// Pence as pounds.
fn gbp(p: i64) -> String {
    crate::works::pounds(p)
}

pub fn markdown(rep: &SoakReport, build: &str, wall: &str) -> String {
    let mut md = String::new();
    md.push_str(&format!("# G2 ten-year soak ({SOAK_NAME} v{SOAK_VERSION})\n\n"));
    md.push_str(&format!("Build: {build}. Wall time: {wall}.\n\n"));
    md.push_str("G2 exit evidence: \"Ten-year soak, scale and fidelity evidence, behavioral T-28, and successful blank start, shared service and small-hamlet recovery fixtures (T-08/T-19).\" T-28 at G2: \"verifies reconciled transfers and ledger, consistent time and access, and recovery after interruption.\" Two villages, Brookside and Thornley two kilometres west, with every G2 system on, run for ten villager years (28 game days each) with nobody touching them. Run it: `cargo run --release -p ec_headless -- soak`.\n\n");
    let passed = rep.checks.iter().filter(|c| c.pass).count();
    md.push_str(&format!("## Checks: {passed} of {}\n\n", rep.checks.len()));
    for c in &rep.checks {
        md.push_str(&format!(
            "- **{}** {}: {}\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    let f = &rep.runs[0];
    md.push_str(&format!("\n## How it was set up (seed {:#x})\n\n", f.seed));
    for s in &f.setup {
        md.push_str(&format!("- {s}\n"));
    }
    for r in &rep.runs {
        md.push_str(&format!(
            "\n## Seed {:#x}: year by year\n\n",
            r.seed
        ));
        md.push_str("| Year | People (B / T) | Households | Births | Deaths | Moved away | Hungry days (B / T) | Seeking work | Councils' ordinary surplus | Wheat t/ha | Save | Wall |\n|---|---|---|---|---|---|---|---|---|---|---|---|\n");
        for y in &r.years {
            let seek = y.seeking_days * 1000 / (y.employed_days + y.seeking_days).max(1);
            md.push_str(&format!(
                "| {} | {} / {} | {} / {} | {} | {} | {} | {} / {} | {} | {} | {} | {:.1} MB | {:.1} s |\n",
                y.year,
                y.people[0],
                y.people[1],
                y.households[0],
                y.households[1],
                y.births,
                y.deaths,
                y.moved_away,
                y.hungry[0],
                y.hungry[1],
                pct(seek),
                y.councils
                    .iter()
                    .map(|k| gbp(k.1 - k.2))
                    .collect::<Vec<_>>()
                    .join(" / "),
                y.wheat
                    .iter()
                    .map(|t| format!("{}.{:02}", t / 100, t % 100))
                    .collect::<Vec<_>>()
                    .join(", "),
                y.save_bytes as f64 / 1e6,
                y.wall_ms as f64 / 1000.0
            ));
        }
        md.push_str("\nWhat happened:\n\n");
        for e in &r.events {
            md.push_str(&format!("- {e}\n"));
        }
        let mut by: std::collections::BTreeMap<&str, (i64, u32)> = Default::default();
        for b in r.years.iter().flat_map(|y| y.between.iter()) {
            let e = by.entry(b.0.as_str()).or_default();
            e.0 += b.1;
            e.1 += b.2;
        }
        md.push_str("\nMoney between the villages over the ten years:\n\n| From and to: what for | Payments | Total |\n|---|---|---|\n");
        for (k, (p, n)) in by {
            md.push_str(&format!("| {k} | {n} | {} |\n", gbp(p)));
        }
        if let Some(y) = r.years.last() {
            md.push_str("\nEach council's books in the last year:\n\n| Council | Ordinary income | Ordinary bills | One-off | Balance |\n|---|---|---|---|---|\n");
            for k in &y.councils {
                md.push_str(&format!(
                    "| {} | {} | {} | {} | {} |\n",
                    k.0,
                    gbp(k.1),
                    gbp(k.2),
                    gbp(k.3),
                    gbp(k.4)
                ));
            }
        }
    }
    md.push_str(&format!(
        "\n## Interruption and recovery (seed {:#x})\n\nThe save at the start of year {HALF_YEAR} ({}) was loaded into a fresh world and run on to {}: state hash {:016x}, against {:016x} for the run that was never stopped. A twin built without districts and run the same ten years ends at {:016x} without the districts' bookkeeping, against {:016x}.\n\nThe crash-safe save:\n\n",
        f.seed,
        fmt_tick(f.half_tick),
        fmt_tick(f.end_tick),
        rep.resumed_hash,
        f.hash,
        rep.twin_hash,
        f.plain_hash
    ));
    for (s, ok) in &rep.checkpoint {
        md.push_str(&format!("- {s}: {}\n", if *ok { "yes" } else { "NO" }));
    }
    md.push_str("\n## Found and fixed on the way (Section 37)\n\n");
    for (what, fix) in FOUND {
        md.push_str(&format!("- **{what}** {fix}\n"));
    }
    md.push_str("\n## Limits\n\n");
    for l in LIMITS {
        md.push_str(&format!("- {l}\n"));
    }
    md
}

/// What the soak turned up, and what was done about it.
pub const FOUND: &[(&str, &str)] = &[
    ("A shopkeeper in hospital still counted as serving.", "Staff in hospital or in an ambulance's care no longer staff their shop, so shoppers go to one that is open."),
    ("Shoppers turned away from an empty or closed shop went home with nothing.", "They walk on to the next shop if it is no more than 30 minutes away, open and staffed when they would get there, and their next plan still fits."),
    ("A parent alone at home with children aged 3 to 10 never left to shop.", "With nobody else free to mind them, the children come along."),
    ("A boy of four was left at Thornley's shop for days after his father was taken ill there.", "A child stranded where their carer fell ill is fetched (the household plans again at once), and a child already somewhere other than home or school is collected from there."),
    ("A shop that sold out every Monday reordered only what it had sold.", "What shoppers wanted from an empty shelf now counts towards the next order."),
    ("Thornley's council could not grit its own roads (the gritting route was the parish's only).", "Each council grits its own roads at its own cost, on its own route; the save keeps when each route was last salted."),
    ("A carter ran rounds until nine at night while crates kept coming.", "A carter back after their shift ends goes home; crates wait for the next shift."),
    ("Shoppers turned away from a full shop stood inside until they were due to leave, keeping it full for everyone after them.", "They leave at once, try another shop within 30 minutes if there is one, or come back in half an hour (up to three tries a day)."),
    ("A shop worker who could not pay the train fare home was left in the towns for three days.", "From the towns the bus takes everyone home, as it always did at its own stop there: the fare is a return, checked on the way out."),
    ("A mother stranded at Thornley's shop with two children took only one home at a time, and could not leave the other: she was there for years.", "Brothers and sisters in the same place are fetched together."),
    ("A GP who fetched the children from a relative's at half past six was given the household's shopping every day, after the shops had shut.", "The shopping goes to whoever is free today, else to whoever finishes work first."),
    ("When one carrier's carter was in hospital, crates for two shops sat at the county road for a week while the other yard's carter had half of each day free.", "A crate whose yard has no carter fit to work goes to the least busy other yard that can reach it; the first carrier passes the carriage on."),
    ("Thornley's 22 to 28 children shared 12 school places for ten years, keeping parents at home and unemployment near 10%.", "A set-up choice, not a game fault: the shared school now keeps 32 places (an English council must find every child a place); unemployment fell to 3-5%."),
];

pub const LIMITS: &[&str] = &[
    "A shared school with fewer places than the partner village has children leaves the rest at home all day: nothing yet makes a council find them places elsewhere.",
    "Saves grow by about a megabyte a villager year, most of it the ledger: a city run for decades will need the old ledger folded into yearly totals.",
    "Children aged 3 to 10 with no school that day (weekends, no school place) only come along shopping; nobody else minds them, so a working parent at home with them stays in.",
    "One lane joins the villages; nothing here closes it for long.",
    "The twin without districts is compared without the districts' own bookkeeping (T-28), as everything else in the world must match.",
];

#[cfg(test)]
mod tests {
    use super::*;

    fn probe_seed() -> u64 {
        SEEDS[std::env::var("SEED").ok().and_then(|v| v.parse::<usize>().ok()).unwrap_or(0)]
    }

    #[test]
    #[ignore]
    fn probe_run() {
        let t = std::time::Instant::now();
        let years: u64 = std::env::var("YEARS").ok().and_then(|y| y.parse().ok()).unwrap_or(1);
        let r = soak_run(probe_seed(), true, years);
        println!("wall {:?}", t.elapsed());
        for m in r.setup.iter().filter(|m| m.contains("REFUSED") || m.starts_with("spring")) {
            println!("{m}");
        }
        for y in &r.years {
            println!(
                "year {} people {:?} hh {:?} births {} deaths {} away {} hungry {:?} of {:?} emp {} seek {} councils {:?} wheat {:?} wall {} save {} ledger {} reload {} viol {:?}",
                y.year, y.people, y.households, y.births, y.deaths, y.moved_away, y.hungry, y.person_days,
                y.employed_days, y.seeking_days,
                y.councils.iter().map(|c| (c.1 - c.2, c.4)).collect::<Vec<_>>(),
                y.wheat, y.wall_ms, y.save_bytes, y.ledger, y.reloads, y.violations
            );
        }
        println!("{:?}", r.years.last().map(|y| &y.between));
        println!("stuck {}", r.stuck_n);
        for x in &r.stuck {
            println!("  {x}");
        }
        println!("away {} {:?}", r.away_n, r.away);
        println!("wrong {} {:?}", r.wrong_district_n, r.wrong_district);
        println!("looks {}", r.looks);
    }

    #[test]
    #[ignore]
    fn probe_shop() {
        let r = region(probe_seed(), true);
        let mut w = r.w;
        w.trace_enabled = true;
        for d in 0..6u64 {
            w.run_until(at(r.day + d, 20, 0));
            for s in &w.shops {
                let pl = w.place(s.place);
                let staff: Vec<String> = w
                    .jobs
                    .iter()
                    .filter(|j| j.place == s.place)
                    .map(|j| format!("{}:{:?}", j.title, j.holder))
                    .collect();
                println!(
                    "day {} {} shelf {} unmet {} till {} staff {:?}",
                    r.day + d,
                    pl.name,
                    s.shelf_units,
                    s.unmet_visits,
                    s.till_p,
                    staff
                );
            }
            let hungry: Vec<String> = w
                .residents
                .iter()
                .filter(|x| x.state != ResState::Gone && x.today.went_hungry)
                .map(|x| {
                    let h = &w.households[x.household.index()];
                    format!("{} pantry {} cash {} v{:?}", x.name, h.pantry_units, h.cash_p, w.village_of_household(x.household))
                })
                .collect();
            println!("hungry {}: {:?}", hungry.len(), &hungry[..hungry.len().min(6)]);
            if d >= 4 {
                for x in w.residents.iter().filter(|x| x.state != ResState::Gone && x.today.went_hungry) {
                    let h = &w.households[x.household.index()];
                    let mem: Vec<String> = h.members.iter().map(|m| {
                        let y = w.resident(*m);
                        format!("{} {} job {:?} {:?} note '{}'", y.name, y.age, y.job.map(|j| w.jobs[j.index()].title.clone()), y.state, y.last_note)
                    }).collect();
                    println!("  {} hh {} home {}: {:?}", x.name, h.id, w.place(h.home).name, mem);
                }
            }
        }
        for l in w.trace.iter().filter(|l| l.contains("SHOP-0001") || l.contains("shop 2") || l.contains("SHIP")).take(60) {
            println!("{l}");
        }
    }

    #[test]
    #[ignore]
    fn probe_hunger() {
        let r = region(probe_seed(), true);
        let mut w = r.w;
        let d0: u64 = std::env::var("D0").ok().and_then(|v| v.parse().ok()).unwrap_or(29);
        let d1: u64 = std::env::var("D1").ok().and_then(|v| v.parse().ok()).unwrap_or(57);
        w.run_until(at(d0, 0, 0));
        let mut tally: std::collections::BTreeMap<HouseholdId, (u32, Vec<u64>)> = Default::default();
        for day in d0..d1 {
            w.run_until(at(day, 23, 0));
            for x in w.residents.iter().filter(|x| x.state != ResState::Gone && x.today.went_hungry) {
                let e = tally.entry(x.household).or_default();
                e.0 += 1;
                if !e.1.contains(&day) {
                    e.1.push(day);
                }
            }
        }
        let mut v: Vec<_> = tally.into_iter().collect();
        v.sort_by_key(|(_, (n, _))| std::cmp::Reverse(*n));
        for (h, (n, days)) in v.iter().take(20) {
            let hh = &w.households[h.index()];
            let mem: Vec<String> = hh.members.iter().map(|m| {
                let y = w.resident(*m);
                let job = y.job.map(|j| {
                    let j = &w.jobs[j.index()];
                    format!("{} {}-{} at {}", j.title, j.start_tod / 3600, j.end_tod / 3600, w.place(j.place).name)
                });
                format!("{} {} {:?} {}", y.name, y.age, job, y.last_note)
            }).collect();
            println!("{n} {h} {:?} days {:?} cash {} home {}: {:?}", w.village_of_household(*h), days, hh.cash_p, w.place(hh.home).name, mem);
        }
    }

    #[test]
    #[ignore]
    fn probe_trace() {
        let hh: u32 = std::env::var("HH").unwrap().parse().unwrap();
        let d0: u64 = std::env::var("D0").unwrap().parse().unwrap();
        let d1: u64 = std::env::var("D1").unwrap().parse().unwrap();
        let r = region(probe_seed(), true);
        let mut w = r.w;
        w.run_until(at(d0, 0, 0));
        w.trace_enabled = true;
        let h = HouseholdId(hh);
        for day in d0..=d1 {
            w.run_until(at(day, 23, 30));
            let x = &w.households[h.index()];
            println!("== day {day} pantry {} cash {} list {} weather {:?} surface {:?}", x.pantry_units, x.cash_p, x.shop_list, w.weather.now.sky, w.winter.surface);
            for s in &w.shops {
                println!("   {} shelf {} unmet {}", w.place(s.place).name, s.shelf_units, s.unmet_visits);
            }
        }
        let ids: Vec<String> = w.households[h.index()].members.iter().map(|m| format!("{m} ")).collect();
        println!("members {ids:?}");
        let hs = format!("{h}");
        for l in w.trace.iter().filter(|l| l.contains(&hs) || ids.iter().any(|i| l.contains(i.as_str()))) {
            println!("{l}");
        }
    }

    #[test]
    #[ignore]
    fn probe_job() {
        let d0: u64 = std::env::var("D0").unwrap().parse().unwrap();
        let d1: u64 = std::env::var("D1").unwrap().parse().unwrap();
        let title = std::env::var("TITLE").unwrap();
        let r = region(probe_seed(), true);
        let mut w = r.w;
        for day in d0..=d1 {
            for h in [7u64, 12, 17] {
                w.run_until(at(day, h, 0));
                for j in w.jobs.iter().filter(|j| j.title == title) {
                    let who = j.holder.map(|x| {
                        let y = w.resident(x);
                        format!("{} {} | {}", y.name, state_label(&w, &y.state), y.last_note)
                    });
                    println!("{} {} at {} days {:07b} {}-{}: {:?}", fmt_tick(w.tick), j.title, w.place(j.place).name, j.days, j.start_tod / 3600, j.end_tod / 3600, who);
                }
            }
        }
        for s in &w.shipments {
            if s.blocked.is_some() {
                println!("{} {:?} {:?}", s.id, s.phase, s.blocked);
            }
        }
    }

    #[test]
    #[ignore]
    fn probe_place() {
        let d0: u64 = std::env::var("D0").unwrap().parse().unwrap();
        let hh: u64 = std::env::var("HM").unwrap().parse().unwrap();
        let pname = std::env::var("PLACE").unwrap();
        let r = region(probe_seed(), true);
        let mut w = r.w;
        w.run_until(at(d0, 0, 0) + hh * MIN + 1);
        let p = w.places.iter().find(|p| p.name == pname).unwrap().id;
        for x in w.residents.iter().filter(|x| x.state == ResState::At(p)) {
            let job = x.job.map(|j| w.jobs[j.index()].title.clone());
            println!("{} {} {} {:?} hh {} | {} | plan {:?}", x.id, x.name, x.age, job, x.household, x.last_note,
                x.plan.iter().map(|a| format!("{} {} {:?}", fmt_tick(a.depart_at), w.place(a.dest).name, a.purpose)).collect::<Vec<_>>());
        }
    }

    #[test]
    #[ignore]
    fn probe_person() {
        let d0: u64 = std::env::var("D0").unwrap().parse().unwrap();
        let r = region(probe_seed(), true);
        let mut w = r.w;
        w.run_until(at(d0, 0, 0));
        let x = match std::env::var("NAME") {
            Ok(n) => w.residents.iter().find(|y| y.name == n).unwrap().id,
            Err(_) => ResidentId(std::env::var("RID").unwrap().parse().unwrap()),
        };
        w.trace_enabled = true;
        let hh = w.resident(x).household;
        for m in w.households[hh.index()].members.clone() {
            let y = w.resident(m);
            println!("member {} {} age {} job {:?}", m, y.name, y.age, y.job.map(|j| w.jobs[j.index()].title.clone()));
        }
        let y = w.resident(x);
        println!("{} {} age {} job {:?}", x, y.name, y.age, y.job.map(|j| w.jobs[j.index()].title.clone()));
        let step: u64 = std::env::var("STEP").ok().and_then(|v| v.parse().ok()).unwrap_or(30);
        let h0: u64 = std::env::var("H0").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        let h1: u64 = std::env::var("H1").ok().and_then(|v| v.parse().ok()).unwrap_or(24);
        for half in (h0 * 60 / step)..(h1 * 60 / step) {
            w.run_until(at(d0, 0, 0) + half * step * MIN + 1);
            let y = w.resident(x);
            let st = match &y.state {
                ResState::At(p) => format!("at {}", w.place(*p).name),
                ResState::Walking(t) => format!("walking {} -> {} ({:?})", w.place(t.from).name, w.place(t.to).name, t.purpose),
                s => format!("{s:?}"),
            };
            println!("{} {} | {} | idx {} gen {}", fmt_tick(w.tick), st, y.last_note, y.plan_idx, y.plan_gen);
        }
        let id = format!("{x} ");
        for l in w.trace.iter().filter(|l| l.contains(&id) || l.contains(&format!("{hh} "))) {
            println!("{l}");
        }
        let y = w.resident(x);
        for (i, a) in y.plan.iter().enumerate() {
            println!("plan {i}{} {} {} {:?} carry {:?}", if i as u32 == y.plan_idx { "*" } else { "" }, fmt_tick(a.depart_at), w.place(a.dest).name, a.purpose, a.carry);
        }
    }

    #[test]
    #[ignore]
    fn probe_shops() {
        let r = region(probe_seed(), true);
        let mut w = r.w;
        w.run_until(year_start(2));
        let mut last: Vec<u64> = w.shops.iter().map(|s| s.unmet_visits).collect();
        for day in 29..57u64 {
            let mut line = format!("day {day} wd {}:", crate::daily::weekday(day));
            for (h, m) in [(9u64, 0u64), (13, 0), (17, 0), (23, 0)] {
                w.run_until(at(day, h, m));
                let v: Vec<String> = w.shops.iter().map(|s| format!("{}", s.shelf_units)).collect();
                line.push_str(&format!(" {h}h[{}]", v.join(",")));
            }
            let un: Vec<String> = w.shops.iter().enumerate().map(|(i, s)| format!("{}", s.unmet_visits - last[i])).collect();
            last = w.shops.iter().map(|s| s.unmet_visits).collect();
            let notes: Vec<String> = w.finance.businesses.iter().filter_map(|b| b.retail.as_ref().map(|r| format!("{:?} {}", r.daily_sales, r.order_note.chars().take(50).collect::<String>()))).collect();
            println!("{line} unmet[{}] {notes:?}", un.join(","));
        }
    }

    #[test]
    #[ignore]
    fn probe() {
        let r = region(probe_seed(), true);
        for m in &r.messages {
            println!("{m}");
        }
        println!("cap {} households {}", r.cap, r.w.live_households());
        for p in &r.w.places {
            println!("{} {:?} {} {:?}", p.id, p.kind, p.name, r.w.village_of_place(p.id));
        }
    }
}
