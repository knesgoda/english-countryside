//! The paired reference worlds for the G1 checks (T-04, T-22): a village of
//! about a hundred people and a dense district of a few thousand. Both are
//! laid out on a blank map with ordinary build commands, filled by arriving
//! households, and both hold the same kind of building: a shop with homes
//! above it (the village shop with its flat; the corner shop with two flats,
//! the taller city version).
//!
//! In each, one household is invited before the newcomers come so the
//! checks have a known case: in the village the shopkeeper lives over the
//! shop; in the district one flat holds the shopkeeper and the flat above
//! holds an unrelated couple.

use crate::settlement::MemberSpec;
use crate::town::{build_town_with, Mix, TownBuild};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of};
use ec_sim_core::PosMm;

pub const VILLAGE_SEED: u64 = 0xEC00_0022_0001;
pub const DENSE_SEED: u64 = 0xEC00_0022_0002;
pub const VILLAGE_HOMES: usize = 40;
pub const DENSE_HOMES: usize = 1_500;
pub const PAIRED_NAME: &str = "g1-paired-worlds";
pub const PAIRED_VERSION: u32 = 1;

#[derive(Clone)]
pub struct Paired {
    pub name: &'static str,
    pub seed: u64,
    pub w: World,
    pub build: TownBuild,
    /// The shop with homes above it that the checks follow.
    pub shop: ShopId,
    /// Its homes, lowest first.
    pub homes_above: Vec<PlaceId>,
    /// The households invited before the newcomers: (home, people).
    pub invited: Vec<(PlaceId, Vec<ResidentId>)>,
    /// The first weekday after the town filled: the day the checks watch.
    pub day: u64,
}

fn member(given: &str, age: u32, job: Option<&str>) -> MemberSpec {
    MemberSpec {
        given: given.into(),
        age,
        job: job.map(str::to_string),
        sociable: None,
    }
}

/// Places of the first building of `def`, in unit order.
fn first_of(w: &World, def: &str) -> Option<Vec<PlaceId>> {
    let b = w.building_defs.iter().position(|d| d == def)?;
    Some(
        w.places
            .iter()
            .filter(|p| p.building == BuildingId(b as u32))
            .map(|p| p.id)
            .collect(),
    )
}

fn invite(
    w: &mut World,
    home: PlaceId,
    surname: &str,
    members: Vec<MemberSpec>,
) -> Vec<ResidentId> {
    let first = w.residents.len() as u32;
    let n = members.len() as u32;
    w.submit(Command::InviteHousehold {
        home,
        surname: surname.into(),
        members,
        kin: None,
    })
    .unwrap_or_else(|e| panic!("paired worlds: invite {surname}: {e}"));
    (first..first + n).map(ResidentId).collect()
}

fn bus_stop(w: &mut World) {
    // Beside the spine street near the county road, as in the lifecycle town.
    w.submit(Command::PlaceBuilding {
        def: "ec.bus_stop".into(),
        front: PosMm::new(284_000, 12_000, 0),
        rot: 3,
    })
    .expect("paired worlds: bus stop");
}

fn way(w: &mut World, a: (i64, i64), b: (i64, i64), kind: crate::geo::EdgeKind, raised: bool) {
    w.submit(Command::BuildRoad {
        a: PosMm::new(a.0 * 1000, a.1 * 1000, 0),
        b: PosMm::new(b.0 * 1000, b.1 * 1000, 0),
        kind,
        bend: None,
        raised,
    })
    .unwrap_or_else(|e| panic!("paired worlds: way {a:?}-{b:?}: {e}"));
}

/// A footbridge over the regional road east of the town, with paths back
/// to the spine street at each end: one way over another, so the crossing
/// audit has a layered crossing to check in each world.
fn footbridge(w: &mut World) {
    use crate::geo::EdgeKind::Footpath;
    way(w, (340, -30), (340, 30), Footpath, true);
    way(w, (340, 30), (280, 40), Footpath, false);
    way(w, (340, -30), (280, -40), Footpath, false);
}

fn finish(
    name: &'static str,
    seed: u64,
    w: World,
    build: TownBuild,
    places: Vec<PlaceId>,
    invited: Vec<(PlaceId, Vec<ResidentId>)>,
) -> Paired {
    let shop = w
        .shops
        .iter()
        .find(|s| s.place == places[0])
        .map(|s| s.id)
        .expect("paired worlds: the shop");
    // The next weekday (Monday is day 1) after the town filled.
    let mut day = day_of(w.tick);
    if w.tick > at(day, 0, 0) {
        day += 1;
    }
    while (day - 1) % 7 == 6 {
        day += 1;
    }
    Paired {
        name,
        seed,
        w,
        build,
        shop,
        homes_above: places[1..].to_vec(),
        invited,
        day,
    }
}

/// The village: about 40 homes of cottages and terraces with two village
/// shops, a pub and a carrier's yard, a bus stop, and a footbridge over the
/// regional road. The Grocers live over
/// the first shop and Ann keeps it.
pub fn village() -> Paired {
    let mut places = vec![];
    let mut invited = vec![];
    let (w, b) = build_town_with(VILLAGE_SEED, VILLAGE_HOMES, Mix::Village, 10, |w| {
        bus_stop(w);
        footbridge(w);
        places = first_of(w, "ec.shop_with_flat").expect("a village shop");
        let flat = places[1];
        let people = invite(
            w,
            flat,
            "Grocer",
            vec![
                member("Ann", 41, Some("Shopkeeper")),
                member("Tom", 43, None),
            ],
        );
        invited.push((flat, people));
    });
    finish("Village", VILLAGE_SEED, w, b, places, invited)
}

/// The dense district: about 1,500 homes in blocks of flats and corner
/// shops with two flats above, with pubs, schools, carriers' yards, a bus
/// stop and the same footbridge. Over the first corner shop, the Patels
/// (Ravi keeps the shop) on the first floor and the Hughes couple on the
/// second.
pub fn dense() -> Paired {
    let mut places = vec![];
    let mut invited = vec![];
    let (w, b) = build_town_with(DENSE_SEED, DENSE_HOMES, Mix::Dense, 10, |w| {
        bus_stop(w);
        footbridge(w);
        places = first_of(w, "ec.shop_with_flats").expect("a corner shop");
        let (first, second) = (places[1], places[2]);
        let p = invite(
            w,
            first,
            "Patel",
            vec![
                member("Ravi", 45, Some("Shopkeeper")),
                member("Meera", 44, None),
            ],
        );
        invited.push((first, p));
        let h = invite(
            w,
            second,
            "Hughes",
            vec![member("Owen", 30, None), member("Cerys", 29, None)],
        );
        invited.push((second, h));
    });
    finish("Dense district", DENSE_SEED, w, b, places, invited)
}

pub const LIFE_SEED: u64 = 0x00EC_11FE;
pub const LIFE_HOMES: usize = 150;

/// The lifecycle village (`ec_headless life`): 150 homes, with the bus stop
/// placed once it has filled. Used where only an older village will do
/// (nobody can afford a car in a young one: the first is bought in its
/// sixth villager year).
pub fn lifecycle_village() -> Paired {
    let (mut w, b) = crate::town::build_town(LIFE_SEED, LIFE_HOMES, Mix::Village, 10);
    bus_stop(&mut w);
    let shop = w.shops.first().map(|s| s.place).expect("a village shop");
    finish("Lifecycle village", LIFE_SEED, w, b, vec![shop], vec![])
}

/// Replay a paired world's command journal on a blank map up to `end`.
pub fn replay(seed: u64, journal: &[crate::world::JournalEntry], end: ec_sim_core::Tick) -> World {
    let mut w = World::blank(seed);
    for j in journal {
        w.run_until(j.tick);
        let _ = w.submit(j.command.clone());
    }
    w.run_until(end);
    w
}
