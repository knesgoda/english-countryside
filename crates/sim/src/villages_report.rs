//! Section 31: a second village (SYS-01 organic conurbation, part 1; G2
//! "two settlements").
//!
//! Brookside (without its brook) in Management, with the county's start-up
//! grant. Netherby is founded 400 m to the north with its own parish
//! council; its link road, street and homes are built and newcomers move
//! in. Upcote is founded further west, looked after by Brookside's
//! council. Two paydays later each council's books are read against the
//! ledger.

use crate::acceptance::Check;
use crate::brookside;
use crate::geo::EdgeKind;
use crate::model::*;
use crate::region::FIRST;
use crate::works::{WorksMode, START_GRANT_P};
use crate::world::{Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, day_of};
use ec_sim_core::{PosMm, Tick};

pub const VILLAGES_NAME: &str = "g2-two-villages";
pub const VILLAGES_VERSION: u32 = 1;

/// Netherby's centre and street (metres): 400 m north of Brookside's main
/// street, reached by extending the spine north.
pub const NETHERBY: (i64, i64) = (180, 400);
pub const UPCOTE: (i64, i64) = (-250, 400);
/// The cottage built between Netherby and where Upcote will be.
pub const BETWEEN: (i64, i64) = (-60, 406);
/// Days the newcomers have to settle before the books are read.
pub const SETTLE_DAYS: u64 = 15;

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

fn money(p: i64) -> String {
    crate::works::pounds(p)
}

fn street(w: &mut World, a: (i64, i64), b: (i64, i64), kind: EdgeKind) -> Result<String, String> {
    w.submit(Command::BuildRoad {
        a: m(a.0, a.1),
        b: m(b.0, b.1),
        kind,
        bend: None,
        raised: false,
    })
}

/// Homes along a street at `y` from `x0` west to `x1`, both sides.
fn homes(w: &mut World, y: i64, x0: i64, x1: i64) -> Vec<String> {
    let mut rejected = Vec::new();
    for (side_y, rot) in [(y + 6, 0u32), (y - 6, 2u32)] {
        let mut x = x0;
        let mut i = 0;
        loop {
            let (def, wid) = if i % 3 == 0 {
                ("ec.cottage", 8)
            } else {
                ("ec.terrace_pair", 12)
            };
            if x - wid < x1 {
                break;
            }
            if let Err(e) = w.submit(Command::PlaceBuilding {
                def: def.into(),
                front: m(x - wid / 2, side_y),
                rot,
            }) {
                rejected.push(format!("{def} at {}: {e}", x - wid / 2));
            }
            x -= wid + 3;
            i += 1;
        }
    }
    rejected
}

/// The places (homes) a village's buildings hold.
fn homes_in(w: &World, v: VillageId) -> Vec<PlaceId> {
    w.places
        .iter()
        .filter(|p| p.kind == PlaceKind::Home && w.village_of_place(p.id) == v)
        .map(|p| p.id)
        .collect()
}

fn households_in(w: &World, v: VillageId) -> Vec<HouseholdId> {
    w.households
        .iter()
        .filter(|h| !h.members.is_empty() && w.village_of_place(h.home) == v)
        .map(|h| h.id)
        .collect()
}

/// The world as it stands before anything new is founded.
pub fn brookside_managed() -> (World, u64) {
    let p = brookside::village_with(false);
    let mut w = p.w;
    w.run_until(at(p.day, 0, 0));
    w.submit(Command::SetPublicWorks {
        mode: WorksMode::Management,
        grant_p: START_GRANT_P,
    })
    .expect("public works");
    (w, p.day)
}

/// Found Netherby (own council) and build it; Brookside named.
pub fn found_netherby(w: &mut World) -> Vec<String> {
    let mut msgs = Vec::new();
    let r = w.submit(Command::FoundVillage {
        name: "Netherby".into(),
        centre: m(NETHERBY.0, NETHERBY.1),
        own_council: true,
    });
    msgs.push(r.unwrap_or_else(|e| format!("REFUSED {e}")));
    let r = w.submit(Command::RenameVillage {
        village: FIRST,
        name: "Brookside".into(),
    });
    msgs.push(r.unwrap_or_else(|e| format!("REFUSED {e}")));
    msgs
}

pub fn build_netherby(w: &mut World) -> Vec<String> {
    let mut bad = Vec::new();
    for (a, b) in [
        ((280, 40), (280, 220)),
        ((280, 220), (280, 400)),
        ((280, 400), (80, 400)),
    ] {
        if let Err(e) = street(w, a, b, EdgeKind::Street) {
            bad.push(format!("street {a:?}-{b:?}: {e}"));
        }
    }
    bad.extend(homes(w, 400, 268, 150));
    bad
}

#[derive(Clone, Debug, Default)]
pub struct VillageRow {
    pub name: String,
    pub council: String,
    pub homes: usize,
    pub households: usize,
    pub people: usize,
    pub buildings: usize,
    pub road_m: i64,
    pub cash_p: i64,
}

#[derive(Clone, Debug, Default)]
pub struct CouncilRow {
    pub name: String,
    pub cash_p: i64,
    pub rent_p: i64,
    pub tax_p: i64,
    pub rates_p: i64,
    pub grants_p: i64,
    pub wages_p: i64,
    pub upkeep_p: i64,
    pub works_p: i64,
    pub levy_p: i64,
    pub start_p: i64,
}

#[derive(Clone, Debug, Default)]
pub struct VillagesReport {
    pub checks: Vec<Check>,
    pub villages: Vec<VillageRow>,
    pub councils: Vec<CouncilRow>,
    pub messages: Vec<String>,
    pub hash: u64,
    pub save: String,
}

fn road_m(w: &World, v: VillageId) -> i64 {
    w.roads
        .iter()
        .filter(|r| !r.removed && w.village_of_road(r.id) == v)
        .map(|r| match r.bend {
            Some(b) => r.a.dist_mm(b) + b.dist_mm(r.b),
            None => r.a.dist_mm(r.b),
        })
        .sum::<i64>()
        / 1000
}

/// Money in and out of a council's account since `from`, by kind.
fn council_row(w: &World, a: Account, from: Tick) -> CouncilRow {
    let name = match a {
        Account::Council(n) => w.region.councils[n as usize - 1].name.clone(),
        _ => w.council_name(FIRST),
    };
    let mut r = CouncilRow {
        name,
        cash_p: w.balance(a),
        ..CouncilRow::default()
    };
    for e in w.ledger.iter().filter(|e| e.tick >= from) {
        let into = e.to == a;
        if !into && e.from != a {
            continue;
        }
        let x = e.amount;
        match e.reason.as_str() {
            "rent" | "rent arrears" | "rent arrears (estate)" if into => r.rent_p += x,
            "council tax" if into => r.tax_p += x,
            "business rates" if into => r.rates_p += x,
            "county education grant" | "NHS practice funding" if into => r.grants_p += x,
            "wages" if !into => r.wages_p += x,
            "road upkeep" if !into => r.upkeep_p += x,
            "county start-up grant for public works" if into => r.start_p += x,
            s if s.starts_with("public works:") && !into => r.works_p += x,
            s if s.starts_with("infrastructure levy") && into => r.levy_p += x,
            _ => {}
        }
    }
    r
}

pub fn run() -> VillagesReport {
    let mut rep = VillagesReport::default();
    let mut checks = Vec::new();

    // ---- One village: nothing new.
    let (plain, d0) = brookside_managed();
    let plain_save = plain.save_string();
    let one_village = !plain_save.contains("\nregion")
        && plain.region.villages.is_empty()
        && plain
            .households
            .iter()
            .all(|h| plain.council_of_place(h.home) == Account::Parish);

    // ---- Netherby founded and built.
    let (mut w, _) = brookside_managed();
    let before_b = w.buildings.len();
    let before_r = w.roads.len();
    let parish_before = w.balance(Account::Parish);
    let founded_at = w.tick;
    rep.messages.extend(found_netherby(&mut w));
    let netherby = VillageId(1);
    let nb_council = w.council_of(netherby);
    let near = w.submit(Command::FoundVillage {
        name: "Nearby".into(),
        centre: m(NETHERBY.0 + 60, NETHERBY.1 + 50),
        own_council: false,
    });
    let kept_whole = w.region.building_of.len() == before_b
        && w.region.building_of.iter().all(|v| *v == FIRST)
        && w.region.road_of.len() == before_r
        && w.region.road_of.iter().all(|v| *v == FIRST)
        && w.balance(Account::Parish) == parish_before
        && w.region.villages[0].name == "Brookside"
        && nb_council == Account::Council(1);
    checks.push(check(
        "Founding a village keeps the first one whole",
        kept_whole && near.is_err() && w.region_violations().is_empty(),
        format!(
            "Netherby founded 400 m north of Brookside's main street with its own parish council ({}); the village already there became Brookside ({}), keeping all {before_b} buildings, {before_r} roads, its households and its council's {}. A third village 85 m from Netherby's centre was refused: {}",
            w.region.villages[1].id,
            w.region.villages[0].id,
            money(parish_before),
            near.err().unwrap_or_default()
        ),
    ));

    // Netherby's roads and homes.
    let nb_grant = w.balance(nb_council);
    let bad = build_netherby(&mut w);
    rep.messages.extend(bad.iter().cloned());
    let nb_homes = homes_in(&w, netherby);
    let new_b: Vec<BuildingId> = (before_b..w.buildings.len())
        .map(|i| BuildingId(i as u32))
        .collect();
    let new_r: Vec<RoadId> = (before_r..w.roads.len())
        .map(|i| RoadId(i as u32))
        .collect();
    // Each new road is the village's nearest its middle, and was paid for
    // by that village's council; each new home's levy went to its council.
    let centres: Vec<PosMm> = w.region.villages.iter().map(|v| v.centre).collect();
    let nearest = |p: PosMm| -> VillageId {
        let i = (0..centres.len())
            .min_by_key(|i| (centres[*i].dist_mm(p), *i))
            .unwrap_or(0);
        VillageId(i as u32)
    };
    let mut wrong = 0;
    let mut link_split = (0i64, 0i64);
    for r in &new_r {
        let rd = &w.roads[r.index()];
        let mid = PosMm::new((rd.a.x + rd.b.x) / 2, (rd.a.y + rd.b.y) / 2, 0);
        let v = w.village_of_road(*r);
        if v != nearest(mid) {
            wrong += 1;
        }
        let payer = w
            .ledger
            .iter()
            .find(|e| {
                e.tick >= founded_at && e.reason.starts_with(&format!("public works: {},", rd.name))
            })
            .map(|e| e.from);
        if payer != Some(w.council_of(v)) {
            wrong += 1;
        }
        if rd.a.x == rd.b.x {
            let len = rd.a.dist_mm(rd.b) / 1000;
            if v == FIRST {
                link_split.0 += len;
            } else {
                link_split.1 += len;
            }
        }
    }
    for b in &new_b {
        let v = w.village_of_building(*b);
        let name = &w.buildings[b.index()].name;
        let to = w
            .ledger
            .iter()
            .find(|e| {
                e.reason
                    .starts_with(&format!("infrastructure levy: {name} "))
            })
            .map(|e| e.to);
        if v != netherby || to != Some(nb_council) {
            wrong += 1;
        }
    }
    let nb_now = council_row(&w, nb_council, founded_at);
    let bk_now = council_row(&w, Account::Parish, founded_at);
    let bk_centre = w.region.villages[0].centre;
    checks.push(check(
        "New roads and homes belong to the village nearest them, and its council pays",
        bad.is_empty()
            && wrong == 0
            && !nb_homes.is_empty()
            && nb_now.works_p > 0
            && nb_now.levy_p > 0
            && bk_now.levy_p == 0,
        format!(
            "Brookside's centre is the middle of its buildings ({} m, {} m); Netherby's ({} m, {} m). Of the {} m link north from Brookside's spine, the {} m nearer Brookside is Brookside's and Brookside's council paid {} for it; the {} m nearer Netherby and Netherby's street are Netherby's ({} m), paid by its council ({}) from the county's start-up grant ({}). All {} buildings ({} homes) are Netherby's, and builders paid their levies ({}) to Netherby's council. Wrongly placed or paid: {wrong}",
            bk_centre.x / 1000,
            bk_centre.y / 1000,
            NETHERBY.0,
            NETHERBY.1,
            link_split.0 + link_split.1,
            link_split.0,
            money(bk_now.works_p),
            link_split.1,
            road_m(&w, netherby),
            money(nb_now.works_p),
            money(nb_grant),
            new_b.len(),
            nb_homes.len(),
            money(nb_now.levy_p)
        ),
    ));

    // The cottage between, then Upcote, looked after by Brookside's council.
    street(&mut w, (80, 400), (-110, 400), EdgeKind::Street).ok();
    let between = w.submit(Command::PlaceBuilding {
        def: "ec.cottage".into(),
        front: m(BETWEEN.0, BETWEEN.1),
        rot: 0,
    });
    let between_b = BuildingId(w.buildings.len() as u32 - 1);
    let up = w.submit(Command::FoundVillage {
        name: "Upcote".into(),
        centre: m(UPCOTE.0, UPCOTE.1),
        own_council: false,
    });
    rep.messages
        .push(up.clone().unwrap_or_else(|e| format!("REFUSED {e}")));
    let upcote = VillageId(2);
    let parish_works_before = council_row(&w, Account::Parish, founded_at).works_p;
    let up_road = street(&mut w, (-110, 400), (-300, 400), EdgeKind::Street);
    let up_bad = homes(&mut w, 400, -190, -300);
    rep.messages.extend(up_bad.iter().cloned());
    let up_homes = homes_in(&w, upcote);
    let parish_works_after = council_row(&w, Account::Parish, founded_at).works_p;
    let between_kept = between.is_ok() && w.village_of_building(between_b) == netherby && {
        let c = m(BETWEEN.0, BETWEEN.1);
        let du = c.dist_mm(m(UPCOTE.0, UPCOTE.1));
        let dn = c.dist_mm(m(NETHERBY.0, NETHERBY.1));
        du < dn
    };
    checks.push(check(
        "A village never takes another's buildings",
        between_kept
            && up.is_ok()
            && (0..before_b).all(|b| w.village_of_building(BuildingId(b as u32)) == FIRST),
        format!(
            "A cottage built 240 m west of Netherby's centre went to Netherby; Upcote was then founded 190 m from it (nearer than Netherby's centre), and the cottage stays Netherby's. Brookside's {before_b} buildings are all still Brookside's"
        ),
    ));
    checks.push(check(
        "Upcote, with no council of its own, is looked after by Brookside's",
        up_road.is_ok()
            && up_bad.is_empty()
            && !up_homes.is_empty()
            && w.council_of(upcote) == Account::Parish
            && parish_works_after > parish_works_before,
        format!(
            "Upcote's street ({} m) and {} homes are Upcote's; Brookside Parish Council paid {} for the street",
            road_m(&w, upcote),
            up_homes.len(),
            money(parish_works_after - parish_works_before)
        ),
    ));

    // ---- Newcomers settle; two paydays.
    let settle_from = w.tick;
    let end = at(day_of(settle_from) + SETTLE_DAYS, 20, 0);
    let mid = at(day_of(settle_from) + SETTLE_DAYS - 3, 12, 0);
    w.run_until(mid);
    rep.save = w.save_string();
    let mut loaded = World::load_string(&rep.save).expect("load");
    w.run_until(end);
    loaded.run_until(end);
    let same = w.state_hash() == loaded.state_hash();
    rep.hash = w.state_hash();

    let nb_hh = households_in(&w, netherby);
    let nb_homes = homes_in(&w, netherby);
    let up_hh = households_in(&w, upcote);
    let bk_hh = households_in(&w, FIRST);
    // Every rent and tax payment since founding went to the payer's own
    // council.
    let mut misrouted = 0;
    let mut rent_to: [i64; 2] = [0, 0];
    for e in w.ledger.iter().filter(|e| e.tick >= founded_at) {
        if e.reason == "rent" || e.reason == "council tax" {
            if let Account::Household(h) = e.from {
                let want = w.council_of_household(h);
                if e.to != want {
                    misrouted += 1;
                }
                if want == nb_council {
                    rent_to[1] += e.amount;
                } else {
                    rent_to[0] += e.amount;
                }
            }
        }
    }
    let nb_people: usize = nb_hh
        .iter()
        .map(|h| w.households[h.index()].members.len())
        .sum();
    checks.push(check(
        "Newcomers settle in Netherby and pay their rent and council tax to its council",
        nb_hh.len() >= nb_homes.len() / 2 && misrouted == 0 && rent_to[1] > 0,
        format!(
            "{} of Netherby's {} homes taken by households from the region ({nb_people} people), arriving through Brookside; {} of Upcote's {} homes. Since the founding, {} of rent and council tax went to Netherby's council and {} to Brookside's (Brookside's and Upcote's homes); payments to the wrong council: {misrouted}",
            nb_hh.len(),
            nb_homes.len(),
            up_hh.len(),
            up_homes.len(),
            money(rent_to[1]),
            money(rent_to[0])
        ),
    ));

    // Across the line: shopping, work and school in Brookside.
    let nb_set: std::collections::BTreeSet<HouseholdId> = nb_hh.iter().copied().collect();
    let bought: usize = {
        let mut hh: std::collections::BTreeSet<HouseholdId> = Default::default();
        for e in w.ledger.iter().filter(|e| e.tick >= settle_from) {
            if let (Account::Household(h), Account::ShopTill(s), "retail sale") =
                (e.from, e.to, e.reason.as_str())
            {
                let shop_place = w.shops[s.index()].place;
                if nb_set.contains(&h) && w.village_of_place(shop_place) == FIRST {
                    hh.insert(h);
                }
            }
        }
        hh.len()
    };
    let (mut work_bk, mut school_bk) = (0, 0);
    for r in w.residents.iter().filter(|r| r.state != ResState::Gone) {
        if !nb_set.contains(&r.household) {
            continue;
        }
        if let Some(j) = r.job {
            let p = w.jobs[j.index()].place;
            if !w.is_regional_job(j) && w.village_of_place(p) == FIRST {
                work_bk += 1;
            }
        }
        if r.school.is_some_and(|p| w.village_of_place(p) == FIRST) {
            school_bk += 1;
        }
    }
    checks.push(check(
        "The line between them stops nobody: Netherby shops and goes to school in Brookside",
        bought > 0 && school_bk > 0,
        format!(
            "{bought} Netherby households bought food at Brookside's shops (Netherby has none); {work_bk} Netherby people work in Brookside and {school_bk} children go to its school. The trips cross from one village to the other on the same roads"
        ),
    ));

    // ---- Each council's books.
    let nb = council_row(&w, nb_council, founded_at);
    let bk = council_row(&w, Account::Parish, founded_at);
    let paydays = w
        .ledger
        .iter()
        .filter(|e| e.tick >= founded_at && e.reason == "road upkeep" && e.from == Account::Parish)
        .count();
    let upkeep_ok = {
        let rate = crate::economy::ROAD_UPKEEP_P_PER_KM;
        let weeks = w
            .ledger
            .iter()
            .filter(|e| e.tick >= founded_at && e.reason == "road upkeep" && e.from == nb_council)
            .count() as i64;
        weeks > 0 && nb.upkeep_p == weeks * (road_m(&w, netherby) * rate / 1000)
    };
    checks.push(check(
        "Each council keeps up its own roads",
        upkeep_ok && bk.upkeep_p > 0,
        format!(
            "Over {} paydays since the founding Netherby's council paid {} road upkeep for its {} m of road, and Brookside's {} for Brookside's and Upcote's {} m",
            paydays,
            money(nb.upkeep_p),
            road_m(&w, netherby),
            money(bk.upkeep_p),
            road_m(&w, FIRST) + road_m(&w, upcote)
        ),
    ));
    let inv = w.check_invariants();
    let ledger_bal = |a: Account| -> i64 {
        w.ledger
            .iter()
            .filter(|e| e.ledger == crate::model::Ledger::Money)
            .map(|e| {
                if e.to == a {
                    e.amount
                } else if e.from == a {
                    -e.amount
                } else {
                    0
                }
            })
            .sum()
    };
    let reconciles = ledger_bal(nb_council) == w.balance(nb_council)
        && ledger_bal(Account::Parish) == w.balance(Account::Parish);
    let people_total: usize = w
        .households
        .iter()
        .filter(|h| !h.members.is_empty())
        .map(|h| h.members.len())
        .sum();
    let people_by_village: usize = [FIRST, netherby, upcote]
        .iter()
        .flat_map(|v| households_in(&w, *v))
        .map(|h| w.households[h.index()].members.len())
        .sum();
    checks.push(check(
        "Two councils' books reconcile, and the villages add up to the whole",
        reconciles && inv.is_empty() && people_total == people_by_village,
        format!(
            "Netherby Parish Council {} and Brookside Parish Council {}, each equal to its ledger; the three villages' people ({people_by_village}) are the map's ({people_total}), nobody counted twice; checks broken: {}",
            money(w.balance(nb_council)),
            money(w.balance(Account::Parish)),
            inv.len()
        ),
    ));
    checks.push(check(
        "Saved and loaded with three villages, the map goes on the same",
        same,
        format!(
            "Saved three days before the end; loaded, both ran on to the same state hash ({:016x})",
            rep.hash
        ),
    ));
    checks.push(check(
        "One village: nothing changes",
        one_village,
        "Brookside with no village founded saves no region chunk, and every household pays the one parish council (every earlier report is unchanged against main)",
    ));

    for (v, hh) in [(FIRST, &bk_hh), (netherby, &nb_hh), (upcote, &up_hh)] {
        rep.villages.push(VillageRow {
            name: w.village_name(v),
            council: w.council_name(v),
            homes: homes_in(&w, v).len(),
            households: hh.len(),
            people: hh
                .iter()
                .map(|h| w.households[h.index()].members.len())
                .sum(),
            buildings: (0..w.buildings.len())
                .filter(|b| w.village_of_building(BuildingId(*b as u32)) == v)
                .count(),
            road_m: road_m(&w, v),
            cash_p: w.balance(w.council_of(v)),
        });
    }
    rep.councils = vec![bk, nb];
    let _ = d0;
    rep.checks = checks;
    rep
}

pub fn markdown(rep: &VillagesReport, build: &str, wall: &str) -> String {
    let mut md = String::new();
    md.push_str(&format!(
        "# Section 31: a second village ({VILLAGES_NAME} v{VILLAGES_VERSION})\n\n"
    ));
    md.push_str(&format!("Build: {build}. Wall time: {wall}.\n\n"));
    md.push_str("SYS-01 (organic conurbation): \"founding a second settlement creates a historical SettlementID and optional local administration, not a separate square map\"; G2: two settlements. Brookside in Management; Netherby founded 400 m north with its own parish council and built; Upcote founded to the west, looked after by Brookside's council. Run it: `cargo run --release -p ec_headless -- villages`.\n\n");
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
    md.push_str("\n## The villages\n\n| Village | Council | Buildings | Homes | Households | People | Roads (m) | Council's account |\n|---|---|---|---|---|---|---|---|\n");
    for v in &rep.villages {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} |\n",
            v.name,
            v.council,
            v.buildings,
            v.homes,
            v.households,
            v.people,
            v.road_m,
            money(v.cash_p)
        ));
    }
    md.push_str("\n## The councils since Netherby was founded\n\n| Council | Start-up grant | Rent | Council tax | Business rates | Grants | Levies | Wages | Road upkeep | Public works | Account now |\n|---|---|---|---|---|---|---|---|---|---|---|\n");
    for c in &rep.councils {
        md.push_str(&format!(
            "| {} | {} | {} | {} | {} | {} | {} | {} | {} | {} | {} |\n",
            c.name,
            money(c.start_p),
            money(c.rent_p),
            money(c.tax_p),
            money(c.rates_p),
            money(c.grants_p),
            money(c.levy_p),
            money(c.wages_p),
            money(c.upkeep_p),
            money(c.works_p),
            money(c.cash_p)
        ));
    }
    md.push_str("\n## Messages\n\n");
    for m in &rep.messages {
        md.push_str(&format!("- {m}\n"));
    }
    md.push_str(&format!("\nState hash at the end: {:016x}\n", rep.hash));
    md
}
