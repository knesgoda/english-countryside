//! T-11 G1 rehearsal: the first-session playtest, played through by a
//! script that issues the same commands a player would, in both presets
//! (SYS-16, 17).
//!
//! This is not the playtest. T-11 asks for fresh players observed by a
//! facilitator; that needs people (see docs/playtest/T-11_G1_kit.md). The
//! rehearsal shows the fixture is ready for them: the hamlet starts the
//! same in both presets, a short high street and the village shop can be
//! built with the ordinary tools, the shop is staffed, trades, orders and
//! gets its first crate, the Management preset's road works hold that crate
//! on the cart with a reason the inspector shows, a way round lets the same
//! cart carry the same crate on, the stock arrives once, the cart's time on
//! the road adds up, and the whole session fits the 15 to 20 minutes the
//! PRD allows at the pace the kit suggests.

use crate::acceptance::Check;
use crate::geo::EdgeKind;
use crate::logistics::CART_MM_PER_TICK;
use crate::model::*;
use crate::paired;
use crate::playtest::{self, clock, Preset, Session};
use crate::world::{command_label, Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_tick};
use ec_sim_core::{PosMm, Tick};
use ec_sim_economy::ledger::Ledger;

pub const T11_NAME: &str = "t11-first-session-rehearsal";
pub const T11_VERSION: u32 = 1;

/// The pace the kit suggests: 60x while watching, the fastest speed (300x,
/// a day in under five minutes) while waiting for the shop's first crate.
pub const WATCH_SPEED: f64 = 60.0;
pub const FAST_SPEED: f64 = 300.0;
/// Real seconds the scripted player spends on each build command at the
/// start (with the game paused), and on finding the cause and building a
/// way round when the delivery is held (with the game running at 60x, so
/// the cart waits an hour and a half).
pub const THINK_PER_BUILD: f64 = 60.0;
pub const THINK_DIAGNOSE: f64 = 90.0;
/// The PRD's session length.
pub const SESSION_MAX_MIN: f64 = 20.0;

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

/// The scripted player's high street: north off the village street, the village
/// shop on its east side facing it, a service lane behind the shop from
/// the village street.
pub fn build_commands() -> Vec<Command> {
    vec![
        Command::BuildRoad {
            a: m(150, 0),
            b: m(150, 60),
            kind: EdgeKind::Street,
            bend: None,
            raised: false,
        },
        Command::PlaceBuilding {
            def: "ec.shop_with_flat".into(),
            front: m(156, 30),
            rot: 3,
        },
        Command::BuildRoad {
            a: m(174, 0),
            b: m(174, 40),
            kind: EdgeKind::ServiceLane,
            bend: None,
            raised: false,
        },
    ]
}

/// The way round the works: a service lane from the high street to the
/// north end of the lane behind the shop.
pub fn way_round() -> Command {
    Command::BuildRoad {
        a: m(150, 46),
        b: m(174, 40),
        kind: EdgeKind::ServiceLane,
        bend: None,
        raised: false,
    }
}

/// One section the cart drove: edge, set off, reached the end.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leg {
    pub edge: EdgeId,
    pub from: Tick,
    pub to: Tick,
    pub phase: Phase,
}

#[derive(Clone, Debug)]
pub struct Rehearsal {
    pub preset: Preset,
    pub session: Session,
    pub w: World,
    /// (tick, modelled real seconds, command, result)
    pub actions: Vec<(Tick, f64, String, Result<String, String>)>,
    pub legs: Vec<Leg>,
    pub start_hash: u64,
    pub held_panel: Option<String>,
    pub crate_on_cart_while_held: bool,
    pub shelf_before: i64,
    pub shelf_after: i64,
    pub delivery_entries: usize,
    pub shipments_for_shop: usize,
    pub end_hash: u64,
    /// Saved at the hold (or as the cart sets out, in Creative), loaded and
    /// run on with the same commands: final hash.
    pub reloaded_hash: Option<u64>,
    pub replayed_hash: u64,
    pub invariants: Vec<String>,
    pub wall: f64,
    /// The save made at the hold (Management) or as the cart set out
    /// (Creative).
    pub mid_save: Option<String>,
}

fn speed(s: &Session) -> f64 {
    if s.flat_taken.is_some() && s.crate_waiting.is_none() {
        FAST_SPEED
    } else {
        WATCH_SPEED
    }
}

struct Player {
    actions: Vec<(Tick, f64, String, Result<String, String>)>,
}

impl Player {
    fn act(&mut self, w: &mut World, wall: &mut f64, think: f64, c: Command) {
        *wall += think;
        let label = command_label(&c);
        let r = w.submit(c);
        self.actions.push((w.tick, *wall, label, r));
    }
}

/// Play one preset through, to an hour after the first crate is on the
/// shelf (or the end of Saturday).
pub fn rehearse(preset: Preset) -> Rehearsal {
    let start = playtest::start(preset);
    let start_hash = start.w.state_hash();
    let mut session = Session::new(&start);
    let start_base = start.base;
    let mut w = start.w;
    let mut wall = 0.0f64;
    let mut p = Player { actions: vec![] };
    // Building, with the game paused.
    for c in build_commands() {
        p.act(&mut w, &mut wall, THINK_PER_BUILD, c);
        session.observe(&w, wall);
    }
    // A look at the new shop.
    if let Some((b, _)) = session.shop {
        session.inspected(&w, wall, b);
    }
    let stop = at(6, 23, 59);
    let mut legs: Vec<Leg> = vec![];
    let mut last_seq = None;
    let mut held_panel = None;
    let mut crate_on_cart = false;
    let mut fixed = false;
    let mut fix_at: Option<Tick> = None;
    let mut saved: Option<(String, Tick)> = None;
    let mut after_delivery: Option<Tick> = None;
    let mut shelf_before = 0;
    let mut shelf_after = 0;
    let mut prev_shelf = 0;
    let mut followed = None;
    while w.tick < stop {
        if after_delivery.is_some_and(|t| w.tick >= t) {
            break;
        }
        let pace = speed(&session);
        w.step();
        wall += 1.0 / pace;
        if let Some(cmd) = session.observe(&w, wall) {
            let label = command_label(&cmd);
            let r = w.submit(cmd);
            p.actions.push((w.tick, wall, label, r));
            session.observe(&w, wall);
        }
        // Follow the first person to use the new street until they arrive.
        if followed.is_none() && session.followed.is_none() {
            followed = w
                .residents
                .iter()
                .find(|r| match &r.state {
                    ResState::Walking(t) => {
                        t.route.edges.iter().any(|e| start_base.is_players(&w, *e))
                    }
                    _ => false,
                })
                .map(|r| r.id);
        }
        if let Some(r) = followed {
            session.following(&w, wall, r);
            if !matches!(w.resident(r).state, ResState::Walking(_)) {
                followed = None;
            }
        }
        let Some(sid) = session.shipment else {
            continue;
        };
        let sh = w.shipments[sid.index()].clone();
        let cart = &w.carts[sh.cart.index()];
        if let Some(l) = &cart.leg {
            if last_seq != Some(cart.seq) {
                last_seq = Some(cart.seq);
                legs.push(Leg {
                    edge: l.route.edges[l.idx as usize],
                    from: l.edge_start,
                    to: l.edge_end,
                    phase: sh.phase,
                });
            }
        }
        let s = session.shop.expect("shop").1;
        if session.held.is_some() && held_panel.is_none() {
            let b = session.shop.expect("shop").0;
            let mut panel = String::new();
            for pl in w.places.iter().filter(|pl| pl.building == b) {
                if let Some(biz) = w.business_at(pl.id) {
                    panel.push_str(&w.business_lines(biz).join("\n"));
                }
            }
            panel.push('\n');
            panel.push_str(&w.shortage_reason(s));
            crate_on_cart = w.payloads[sh.payload.index()].support == Support::Cart(sh.cart);
            session.saw_panel(&w, wall, &panel);
            held_panel = Some(panel);
            saved = Some((w.save_string(), w.tick));
            // The player reads the panels with the game still running at
            // the watching speed, then builds the way round.
            fix_at = Some(w.tick + (THINK_DIAGNOSE * WATCH_SPEED) as Tick);
        }
        if preset == Preset::Management && !fixed && fix_at.is_some_and(|t| w.tick >= t) {
            fixed = true;
            p.act(&mut w, &mut wall, 0.0, way_round());
            session.observe(&w, wall);
        }
        if preset == Preset::Creative && saved.is_none() && session.cart_out.is_some() {
            saved = Some((w.save_string(), w.tick));
        }
        if session.delivered.is_some() && after_delivery.is_none() {
            shelf_before = prev_shelf;
            shelf_after = w.shop(s).shelf_units;
            after_delivery = Some(w.tick + 3600);
        }
        prev_shelf = w.shop(s).shelf_units;
    }
    let end = w.tick;
    let s = session.shop.map(|x| x.1);
    let sid = session.shipment;
    let delivery_entries = w
        .ledger
        .iter()
        .filter(|e| {
            e.ledger == Ledger::Stock
                && e.reason == "delivery"
                && sid.is_some()
                && e.reference == sid
        })
        .count();
    let shipments_for_shop = s.map_or(0, |s| w.shipments.iter().filter(|x| x.shop == s).count());
    // The same session from the save made at the hold, with the same
    // commands after it.
    let mid_save = saved.as_ref().map(|x| x.0.clone());
    let reloaded_hash = saved.map(|(save, t)| {
        let mut b = World::load_string(&save).expect("T-11: the save loads");
        for (tick, _, _, _) in p.actions.iter().filter(|a| a.0 > t) {
            b.run_until(*tick);
        }
        replay_tail(&mut b, &w.journal, t);
        b.run_until(end);
        b.state_hash()
    });
    let replayed = paired::replay(playtest::PLAYTEST_SEED, &w.journal, end);
    Rehearsal {
        preset,
        session,
        actions: p.actions,
        legs,
        start_hash,
        held_panel,
        crate_on_cart_while_held: crate_on_cart,
        shelf_before,
        shelf_after,
        delivery_entries,
        shipments_for_shop,
        end_hash: w.state_hash(),
        reloaded_hash,
        replayed_hash: replayed.state_hash(),
        invariants: w.check_invariants(),
        wall,
        mid_save,
        w,
    }
}

/// Submit, in order, the journal's commands after tick `t` (those not in
/// the save), running up to each one's tick first.
fn replay_tail(b: &mut World, journal: &[crate::world::JournalEntry], t: Tick) {
    for j in journal.iter().skip(b.journal.len()) {
        if j.tick < t {
            continue;
        }
        b.run_until(j.tick);
        let _ = b.submit(j.command.clone());
    }
}

#[derive(Clone, Debug)]
pub struct T11Report {
    pub runs: Vec<Rehearsal>,
    pub checks: Vec<Check>,
}

impl T11Report {
    fn check(&mut self, name: &str, pass: bool, detail: impl Into<String>) {
        self.checks.push(Check {
            name: name.into(),
            pass,
            detail: detail.into(),
        });
    }
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn at_of(m: &Option<playtest::Moment>) -> String {
    m.as_ref()
        .map(|m| format!("{} ({} in)", fmt_tick(m.tick), clock(m.wall)))
        .unwrap_or_else(|| "never".into())
}

/// Cart sections between two ticks: (metres, seconds driven, seconds the
/// sections should take at the cart's speed).
fn driven(r: &Rehearsal, from: Tick, to: Tick) -> (i64, Tick, Tick) {
    let mut out = (0, 0, 0);
    for l in r.legs.iter().filter(|l| l.from >= from && l.to <= to) {
        let len = r.w.graph.edge(l.edge).length_mm;
        out.0 += len;
        out.1 += l.to - l.from;
        out.2 += ((len + CART_MM_PER_TICK - 1) / CART_MM_PER_TICK) as Tick;
    }
    out
}

pub fn run() -> T11Report {
    let mut rep = T11Report {
        runs: vec![],
        checks: vec![],
    };
    let creative = rehearse(Preset::Creative);
    let management = rehearse(Preset::Management);
    let hamlet = &management.w;
    let base = management.session.base;
    let hamlet_cmds: Vec<String> = hamlet.journal[..base.journal]
        .iter()
        .map(|j| command_label(&j.command))
        .collect();
    let ordinary = hamlet.journal[..base.journal].iter().all(|j| {
        j.accepted
            && matches!(
                j.command,
                Command::BuildRoad { .. }
                    | Command::PlaceBuilding { .. }
                    | Command::InviteHousehold { .. }
                    | Command::SetSettlement { .. }
            )
    });
    let start = playtest::start(Preset::Management);
    rep.check(
        "Both presets start from the same hamlet, built on a blank map with ordinary commands, with no shop",
        creative.start_hash == management.start_hash && ordinary && start.w.shops.is_empty(),
        format!(
            "{} commands ({} roads, {} buildings, {} households, newcomers welcome); {} people; start hash {:016x} in both",
            hamlet_cmds.len(),
            start.w.roads.len(),
            start.w.buildings.len() - 1,
            start.w.live_households(),
            start.w.population(),
            management.start_hash
        ),
    );
    for r in [&creative, &management] {
        let p = r.preset.label();
        let s = &r.session;
        let built = r.actions.iter().take(3).all(|a| a.3.is_ok());
        rep.check(
            &format!("{p}: the high street, the village shop and the lane behind it are built with the ordinary tools"),
            built && s.shop.is_some(),
            r.actions
                .iter()
                .take(3)
                .map(|a| format!("{}: {}", a.2, a.3.as_ref().map_or_else(|e| e.clone(), |m| m.clone())))
                .collect::<Vec<_>>()
                .join("; "),
        );
        let first_use_gap = match (&s.first_placement, &s.first_use) {
            (Some(a), Some(b)) => Some(b.tick - a.tick),
            _ => None,
        };
        rep.check(
            &format!("{p}: someone uses what was built within the hour, and a household moves into the flat that evening"),
            first_use_gap.is_some_and(|g| g <= 3600)
                && s.flat_taken.as_ref().is_some_and(|m| m.tick < at(2, 0, 0)),
            format!(
                "first use {} ({}); flat: {} at {}",
                at_of(&s.first_use),
                s.first_use.as_ref().map_or(String::new(), |m| m.what.clone()),
                s.flat_taken.as_ref().map_or("nobody".into(), |m| m.what.clone()),
                at_of(&s.flat_taken)
            ),
        );
        rep.check(
            &format!("{p}: the shop gets a shopkeeper, opens and sells"),
            s.shopkeeper.is_some() && s.first_sale.is_some(),
            format!(
                "shopkeeper {} from {}; first sale {}",
                s.shopkeeper
                    .as_ref()
                    .map_or("none".into(), |m| m.what.clone()),
                at_of(&s.shopkeeper),
                at_of(&s.first_sale)
            ),
        );
        let order_due =
            r.w.finance
                .orders
                .iter()
                .find(|o| Some(o.shop) == s.shop.map(|x| x.1))
                .map(|o| o.due_at);
        let left_at = s
            .shipment
            .and_then(|sid| r.w.shipments[sid.index()].history.first().map(|h| h.0));
        rep.check(
            &format!("{p}: the shop orders when stock runs low, and the crate is at the county road when it said"),
            s.order.is_some() && order_due.is_some() && left_at == order_due,
            format!(
                "ordered {} ({}); the first crate left at the county road {}",
                at_of(&s.order),
                s.order.as_ref().map_or(String::new(), |m| m.what.clone()),
                left_at.map_or("never".into(), fmt_tick)
            ),
        );
        let units = s.shipment.map_or(0, |sid| {
            r.w.payloads[r.w.shipments[sid.index()].payload.index()].units
        });
        rep.check(
            &format!("{p}: the first crate reaches the shelf exactly once"),
            s.delivered.is_some()
                && r.delivery_entries == 1
                && r.shelf_after - r.shelf_before == units,
            format!(
                "delivered {}; {} delivery entry for it in the stock ledger; shelf {} the second before, {} after ({units} units); {} crates ordered so far",
                at_of(&s.delivered),
                r.delivery_entries,
                r.shelf_before,
                r.shelf_after,
                r.shipments_for_shop
            ),
        );
    }
    // Creative: peaceful.
    let c = &creative.session;
    rep.check(
        "Creative: nothing goes wrong on its own; the first crate comes straight in",
        c.works.is_none() && c.held.is_none() && c.delivered.is_some(),
        format!(
            "no road works; cart out {}, crate on the shelf {}",
            at_of(&c.cart_out),
            at_of(&c.delivered)
        ),
    );
    rep.check(
        "Creative: the player follows someone using the new street",
        c.followed_on_new_street.is_some(),
        c.followed_on_new_street
            .as_ref()
            .map_or("nobody".into(), |m| {
                format!("{} at {}", m.what, fmt_tick(m.tick))
            }),
    );
    // Management: the failure and the recovery.
    let mg = &management.session;
    let works_on_route = mg.works_edge.is_some_and(|e| {
        management
            .legs
            .iter()
            .any(|l| l.edge == e && l.phase == Phase::Travel)
    }) || mg.works_edge.is_some();
    rep.check(
        "Management: road works close a street on the cart's way while the crate is on the cart",
        mg.works.is_some() && works_on_route,
        format!(
            "{} at {}",
            mg.works
                .as_ref()
                .map_or("no works".into(), |m| m.what.clone()),
            at_of(&mg.works)
        ),
    );
    let reason = mg.held.as_ref().map(|m| m.what.clone()).unwrap_or_default();
    rep.check(
        "Management: the cart stops with the crate still on it, and the shop's panel gives the reason",
        mg.held.is_some()
            && management.crate_on_cart_while_held
            && mg.cause_seen.is_some()
            && reason.contains("closed"),
        format!("held {}: \"{reason}\"", at_of(&mg.held)),
    );
    let same_cart = mg.shipment.is_some_and(|sid| {
        let sh = &management.w.shipments[sid.index()];
        let held_at = mg.held.as_ref().map_or(0, |m| m.tick);
        sh.history.iter().any(|(t, n)| {
            *t >= held_at && (n.starts_with("Replanned same shipment") || n.starts_with("Repath"))
        }) && sh.committed_at.is_some()
    }) && mg.moving_again.is_some();
    rep.check(
        "Management: the player's way round is accepted, and the same cart takes the same crate on",
        mg.change.is_some() && same_cart && !mg.waited_out,
        format!(
            "{} at {}; moving again {}",
            mg.change
                .as_ref()
                .map_or("no change".into(), |m| m.what.clone()),
            at_of(&mg.change),
            at_of(&mg.moving_again)
        ),
    );
    // Time on the road adds up: from the county road to the goods door.
    let (t0, t1) = (
        mg.cart_out.as_ref().map_or(0, |m| m.tick),
        mg.delivered.as_ref().map_or(0, |m| m.tick),
    );
    let travel: Vec<&Leg> = management
        .legs
        .iter()
        .filter(|l| l.from >= t0 && l.to <= t1 && l.phase == Phase::Travel)
        .collect();
    let all_at_speed = management.legs.iter().all(|l| {
        l.to - l.from
            == ((management.w.graph.edge(l.edge).length_mm + CART_MM_PER_TICK - 1)
                / CART_MM_PER_TICK) as Tick
    });
    let (held_at, moved_at) = (
        mg.held.as_ref().map_or(0, |m| m.tick),
        mg.moving_again.as_ref().map_or(0, |m| m.tick),
    );
    let (before_m, before_s, _) = driven(&management, t0, held_at);
    let (after_m, after_s, _) = driven(&management, moved_at, t1);
    let road_start = travel.first().map_or(0, |l| l.from);
    let road_end = travel.last().map_or(0, |l| l.to);
    let moving: Tick = travel.iter().map(|l| l.to - l.from).sum();
    let waits = road_end.saturating_sub(road_start).saturating_sub(moving);
    rep.check(
        "Management: the cart's time on the road adds up: every section at 1.1 m/s, plus the wait at the works",
        all_at_speed && !travel.is_empty() && waits >= moved_at.saturating_sub(held_at),
        format!(
            "{} sections from the county road to the goods door; {} s moving and {} s waiting = {} s from {} to {}; before the hold {} m, after it {} m",
            travel.len(),
            moving,
            waits,
            road_end - road_start,
            fmt_tick(road_start),
            fmt_tick(road_end),
            before_m / 1000,
            after_m / 1000
        ),
    );
    let _ = (before_s, after_s);
    for r in [&creative, &management] {
        let p = r.preset.label();
        rep.check(
            &format!("{p}: saved mid-session and loaded, it ends the same; the journal replays to the same world"),
            r.reloaded_hash == Some(r.end_hash) && r.replayed_hash == r.end_hash,
            format!(
                "end {:016x}; from the save {}; replayed {:016x}",
                r.end_hash,
                r.reloaded_hash.map_or("none".into(), |h| format!("{h:016x}")),
                r.replayed_hash
            ),
        );
        rep.check(
            &format!("{p}: every check on the world holds at the end"),
            r.invariants.is_empty(),
            if r.invariants.is_empty() {
                format!("{} people, {}", r.w.population(), fmt_tick(r.w.tick))
            } else {
                r.invariants.join("; ")
            },
        );
        let mins = r
            .session
            .delivered
            .as_ref()
            .map_or(f64::MAX, |m| m.wall / 60.0);
        rep.check(
            &format!("{p}: at the kit's pace the session reaches the delivered stock inside 20 minutes"),
            mins <= SESSION_MAX_MIN,
            format!(
                "{} of real time (building paused, {WATCH_SPEED}x watching, {FAST_SPEED}x waiting for the crate)",
                r.session.delivered.as_ref().map_or("never".into(), |m| clock(m.wall))
            ),
        );
    }
    rep.runs = vec![creative, management];
    rep
}

pub fn markdown(rep: &T11Report, build: &str, wall: &str) -> String {
    let pass = rep.checks.iter().filter(|c| c.pass).count();
    let mut md = format!(
        "# T-11 G1 rehearsal: the first-session playtest, scripted\n\n- Fixture: {T11_NAME} v{T11_VERSION} on {} v{} (seed 0x{:X})\n- Build: {build}\n- Wall time: {wall}\n- Checks: {pass} of {} pass\n\n",
        playtest::PLAYTEST_NAME,
        playtest::PLAYTEST_VERSION,
        playtest::PLAYTEST_SEED,
        rep.checks.len()
    );
    md.push_str("This is a rehearsal, not the playtest. A script issues the commands a player would (a street north off the village street, the village shop facing it, a service lane behind it, and in Management a lane round the road works), at a modelled pace: building with the game paused (one minute of thinking per command), 60x while watching, 300x (the fastest speed, a day in 4 min 48 s) while waiting for the shop's first crate, and a minute and a half to find the cause and build a way round when the delivery is held, with the game still running at 60x (so the cart waits an hour and a half). Real times below are that model. The playtest itself needs fresh players and a facilitator: see docs/playtest/T-11_G1_kit.md.\n\n");
    md.push_str("| Result | Check | Detail |\n|---|---|---|\n");
    for c in &rep.checks {
        md.push_str(&format!(
            "| {} | {} | {} |\n",
            if c.pass { "PASS" } else { "FAIL" },
            c.name,
            c.detail.replace('|', "/")
        ));
    }
    for r in &rep.runs {
        md.push_str(&format!("\n## {} preset\n\n", r.preset.label()));
        md.push_str("| Task | Modelled real time | Game time | Detail |\n|---|---|---|---|\n");
        for (name, m) in r.session.tasks() {
            match m {
                Some(m) => md.push_str(&format!(
                    "| {name} | {} | {} | {} |\n",
                    clock(m.wall),
                    fmt_tick(m.tick),
                    m.what.replace('|', "/")
                )),
                None => md.push_str(&format!("| {name} | not reached | | |\n")),
            }
        }
        md.push_str("\nThe scripted player's commands:\n\n");
        for (t, wall, label, res) in &r.actions {
            md.push_str(&format!(
                "- {} ({} in): {label}: {}\n",
                fmt_tick(*t),
                clock(*wall),
                match res {
                    Ok(m) => m.clone(),
                    Err(e) => format!("REFUSED: {e}"),
                }
            ));
        }
        if let Some(p) = &r.held_panel {
            md.push_str("\nThe shop's panel while the delivery was held:\n\n```\n");
            md.push_str(p);
            md.push_str("\n```\n");
        }
        if let Some(sid) = r.session.shipment {
            md.push_str(&format!("\nThe crate's history ({sid}):\n\n"));
            for (t, n) in &r.w.shipments[sid.index()].history {
                md.push_str(&format!("- {}: {n}\n", fmt_tick(*t)));
            }
        }
        md.push_str(&format!("\nFinal state hash: {:016x}\n", r.end_hash));
    }
    md
}
