//! The frozen acceptance run for the rear-lane repair fixture. Shared by the
//! test suite and the headless runner so both check exactly the same things.

use crate::fixture::{build, FixtureRefs, ACCEPTANCE_SEED, FIXTURE_NAME, FIXTURE_VERSION};
use crate::model::*;
use crate::world::{Command, World};
use crate::DeliveryState;
use ec_sim_core::time::{at, fmt_tick};
use ec_sim_core::Tick;

/// Player actions of the scripted acceptance journal.
pub const BAD_PLACEMENT_AT: (u64, u64, u64) = (1, 12, 30);
pub const GOOD_PLACEMENT_AT: (u64, u64, u64) = (1, 12, 32);
/// End of the acceptance run: repair over, three deliveries done.
pub const RUN_END: (u64, u64, u64) = (3, 18, 0);
/// Mid-repair and mid-route: the cart is rolling along the High Street.
pub const SAVE_MID_ROUTE: (u64, u64, u64) = (1, 9, 0);

#[derive(Clone, Debug)]
pub struct Check {
    pub name: String,
    pub pass: bool,
    pub detail: String,
}

#[derive(Clone, Debug, Default)]
pub struct Report {
    pub seed: u64,
    pub fixture: String,
    pub checks: Vec<Check>,
    pub trace: Vec<String>,
    pub final_hash: u64,
    pub saves: Vec<(String, String)>,
    pub player_actions: Vec<String>,
}

impl Report {
    fn check(&mut self, name: &str, pass: bool, detail: impl Into<String>) {
        let detail = detail.into();
        self.checks.push(Check {
            name: name.into(),
            pass,
            detail,
        });
    }
    pub fn all_pass(&self) -> bool {
        self.checks.iter().all(|c| c.pass)
    }
}

fn t((d, h, m): (u64, u64, u64)) -> Tick {
    at(d, h, m)
}

/// Identity fingerprint of the things that must never be replaced.
fn identity(w: &World, r: &FixtureRefs) -> String {
    let sh = w.shipment(r.shipments[1]);
    let p = w.payload(sh.payload);
    let hh = &w.households[r.shop_household.index()];
    let b = &w.buildings[r.shop_building.index()];
    format!(
        "shop={} name={} building={} units={:?} accesses={:?} household={} home={} members={:?} shipment={} payload={} label={} units={}",
        r.shop,
        w.shop(r.shop).name,
        b.id,
        b.units,
        b.accesses,
        hh.id,
        hh.home,
        hh.members,
        sh.id,
        p.id,
        p.label,
        p.units
    )
}

/// Apply the scripted player journal for ticks in [from, to).
fn play(w: &mut World, r: &FixtureRefs, to: Tick, rep: Option<&mut Report>) {
    let bad = t(BAD_PLACEMENT_AT);
    let good = t(GOOD_PLACEMENT_AT);
    let mut rep = rep;
    for (when, cmd) in [
        (
            bad,
            Command::PlaceTemporaryAccess {
                a: r.street_in_front,
                b: r.rear_yard,
            },
        ),
        (
            good,
            Command::PlaceTemporaryAccess {
                a: r.side_passage_street,
                b: r.yard_side_gate,
            },
        ),
    ] {
        if w.tick <= when && when < to {
            w.run_until(when);
            let res = w.submit(cmd);
            if let Some(rep) = rep.as_deref_mut() {
                rep.player_actions
                    .push(format!("{} {:?}", fmt_tick(w.tick), res));
            }
        }
    }
    w.run_until(to);
}

pub fn run() -> Report {
    let mut rep = Report {
        seed: ACCEPTANCE_SEED,
        fixture: format!("{FIXTURE_NAME} v{FIXTURE_VERSION}"),
        ..Default::default()
    };
    let (mut w, r) = build(ACCEPTANCE_SEED);
    w.trace_enabled = true;
    let id0 = identity(&w, &r);
    rep.check(
        "fixture population",
        w.residents.len() == 100 && w.households.len() == 40,
        format!(
            "{} residents, {} households",
            w.residents.len(),
            w.households.len()
        ),
    );
    let flat_hh = &w.households[r.shop_household.index()];
    rep.check(
        "home above the shop",
        flat_hh.home == r.flat_place && w.place(r.flat_place).building == r.shop_building,
        format!(
            "{} lives in {} ({})",
            flat_hh.name,
            w.place(r.flat_place).name,
            w.place(r.flat_place).unit
        ),
    );
    rep.check(
        "one designated rear service approach",
        w.accesses
            .iter()
            .filter(|a| a.building == r.shop_building && a.kind == AccessKind::Service)
            .count()
            == 1,
        w.access(r.service_access).label.clone(),
    );

    // ---- 1. Mid-route, mid-repair save/reload parity.
    w.run_until(t(SAVE_MID_ROUTE) + 30);
    let s1 = &w.shipments[r.shipments[1].index()];
    let cart = w.cart(r.cart);
    rep.check(
        "mid-route at repair start",
        s1.phase == Phase::Travel
            && cart.leg.is_some()
            && w.repairs[0].state == RepairState::Active,
        format!(
            "{} phase={} cart moving={}",
            s1.id,
            s1.phase.label(),
            cart.leg.is_some()
        ),
    );
    let save_mid_route = w.save_string();
    rep.saves
        .push(("mid_route_mid_repair".into(), save_mid_route.clone()));
    let mut reloaded = World::load_string(&save_mid_route).expect("load");
    rep.check(
        "save/load mid-route hash",
        reloaded.state_hash() == w.state_hash(),
        format!("{:016x}", w.state_hash()),
    );

    // ---- 2. Route blocked.
    w.run_until(at(1, 9, 5));
    let s1 = w.shipment(r.shipments[1]).clone();
    let d = w.diagnose(s1.id);
    rep.check(
        "route blocked: cart holds, crate stays on cart",
        s1.phase == Phase::WaitingForAccess
            && w.payload(s1.payload).support == Support::Cart(r.cart),
        format!("{}; crate {}", s1.phase.label(), d.payload_owner),
    );
    let states: Vec<DeliveryState> = d.causes.iter().map(|c| c.0).collect();
    rep.check(
        "diagnosis distinguishes waiting / inaccessible / route closed",
        d.state == DeliveryState::WaitingForWorkingAccess
            && states.contains(&DeliveryState::DestinationInaccessible)
            && states.contains(&DeliveryState::RouteClosed),
        d.causes
            .iter()
            .map(|c| format!("[{}] {}", c.0.label(), c.1))
            .collect::<Vec<_>>()
            .join(" | "),
    );
    rep.check(
        "repair closes service access only",
        d.context
            .iter()
            .any(|c| c.contains("public entrance") && c.ends_with("open"))
            && d.context
                .iter()
                .any(|c| c.contains("residential entrance") && c.ends_with("open"))
            && d.context
                .iter()
                .any(|c| c.contains("service approach") && c.ends_with("unreachable")),
        d.context.join("; "),
    );
    rep.check(
        "identities unchanged by repair",
        identity(&w, &r) == id0,
        "shop, building, household, shipment, payload",
    );

    // ---- 3. Mid-repair save (cart paused) parity.
    let save_mid_repair = w.save_string();
    rep.saves
        .push(("mid_repair_paused".into(), save_mid_repair.clone()));
    reloaded.run_until(w.tick);
    rep.check(
        "reloaded mid-route save stays in lockstep",
        reloaded.state_hash() == w.state_hash(),
        format!("at {} {:016x}", fmt_tick(w.tick), w.state_hash()),
    );

    // ---- 4. Consequence: the shelf empties.
    play(&mut w, &r, t(BAD_PLACEMENT_AT), Some(&mut rep));
    let shop = w.shop(r.shop).clone();
    rep.check(
        "shelf runs out while delivery is blocked",
        shop.shelf_units == 0 && shop.unmet_visits > 0,
        format!(
            "shelf {} units, {} visits left empty-handed",
            shop.shelf_units, shop.unmet_visits
        ),
    );
    let shelf_before = shop.shelf_units;

    // ---- 5. Player fixes it: one invalid attempt, then a valid temporary access.
    let journal_before = w.journal.len();
    play(&mut w, &r, t(GOOD_PLACEMENT_AT), Some(&mut rep));
    let bad = &w.journal[journal_before];
    rep.check(
        "invalid placement rejected with a reason",
        !bad.accepted,
        bad.message.clone(),
    );
    play(&mut w, &r, t(GOOD_PLACEMENT_AT) + 1, Some(&mut rep));
    let good = w.journal.last().unwrap().clone();
    rep.check(
        "temporary service access placed",
        good.accepted,
        good.message.clone(),
    );
    let s1 = w.shipment(r.shipments[1]);
    rep.check(
        "same pending shipment replanned",
        s1.phase == Phase::Travel
            && s1.attempt == 1
            && s1
                .history
                .iter()
                .any(|h| h.1.starts_with("Replanned same shipment")),
        s1.history.last().map(|h| h.1.clone()).unwrap_or_default(),
    );

    // ---- 6. Step to the commit, save immediately after delivery.
    let sid = r.shipments[1];
    while w.shipment(sid).committed_at.is_none() && w.tick < t(RUN_END) {
        w.step();
    }
    let commits: Vec<&LedgerEntry> = w
        .ledger
        .iter()
        .filter(|e| e.reference == Some(sid) && e.reason == "delivery")
        .collect();
    let after = w.shop(r.shop).shelf_units;
    rep.check(
        "delivery recovers shelf stock exactly once",
        commits.len() == 1 && commits[0].amount == 24 && after == shelf_before + 24,
        format!(
            "shelf {shelf_before} -> {after}; {} commit entries",
            commits.len()
        ),
    );
    rep.check(
        "identities unchanged through recovery",
        identity(&w, &r) == id0,
        id0.clone(),
    );
    let save_after = w.save_string();
    rep.saves
        .push(("immediately_after_delivery".into(), save_after.clone()));
    let mut reloaded2 = World::load_string(&save_after).expect("load");
    rep.check(
        "save/load after delivery hash",
        reloaded2.state_hash() == w.state_hash(),
        format!("{:016x}", w.state_hash()),
    );

    // ---- 7. Finish the run and check invariants and parity.
    let mut bad_inv = Vec::new();
    while w.tick < t(RUN_END) {
        let next = (w.tick + 3_600).min(t(RUN_END));
        w.run_until(next);
        bad_inv.extend(w.check_invariants());
    }
    rep.check(
        "invariants hold hourly to end of run",
        bad_inv.is_empty(),
        format!("{bad_inv:?}"),
    );
    let all_done = w
        .shipments
        .iter()
        .all(|s| s.phase == Phase::Done && s.committed_at.is_some());
    rep.check(
        "all three shipments delivered",
        all_done,
        format!(
            "{:?}",
            w.shipments.iter().map(|s| s.phase).collect::<Vec<_>>()
        ),
    );
    reloaded2.run_until(w.tick);
    rep.check(
        "reloaded post-delivery save reaches identical end state",
        reloaded2.state_hash() == w.state_hash(),
        format!("{:016x}", w.state_hash()),
    );
    let mut from_mid_repair = World::load_string(&save_mid_repair).expect("load");
    play(&mut from_mid_repair, &r, t(RUN_END), None);
    rep.check(
        "reloaded mid-repair save + same journal reaches identical end state",
        from_mid_repair.state_hash() == w.state_hash(),
        format!("{:016x}", from_mid_repair.state_hash()),
    );
    let (mut again, _) = build(ACCEPTANCE_SEED);
    play(&mut again, &r, t(RUN_END), None);
    rep.check(
        "deterministic rerun",
        again.state_hash() == w.state_hash(),
        format!("{:016x}", again.state_hash()),
    );
    let replay = replay_journal(ACCEPTANCE_SEED, &w.journal, w.tick);
    rep.check(
        "journal replay",
        replay.state_hash() == w.state_hash(),
        format!("{} journaled commands", w.journal.len()),
    );

    rep.final_hash = w.state_hash();
    rep.trace = std::mem::take(&mut w.trace);
    for c in &rep.checks {
        rep.trace.push(format!(
            "CHECK {} {}: {}",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail
        ));
    }
    rep
}

/// Rebuild the fixture and re-apply a recorded journal at its ticks.
pub fn replay_journal(seed: u64, journal: &[crate::world::JournalEntry], end: Tick) -> World {
    let (mut w, _) = build(seed);
    for j in journal {
        w.run_until(j.tick);
        let _ = w.submit(j.command.clone());
    }
    w.run_until(end);
    w
}
