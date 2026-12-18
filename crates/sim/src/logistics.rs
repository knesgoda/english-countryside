//! Shop deliveries: one persistent shipment moves one persistent payload from
//! the depot bench to the shop's service approach. Ownership of the payload is
//! a single `Support` value that changes only inside validated transitions.
//! Stock is committed exactly once, on confirmed supported placement.

use crate::geo::{EdgeKind, Mode, Route, RouteFail};
use crate::model::*;
use crate::world::{Event, MotionAuthority, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::fmt_hm;
use ec_sim_core::{Tick, TICKS_PER_DAY, TICKS_PER_MINUTE};

/// Loaded handcart speed: 1.1 m/s.
pub const CART_MM_PER_TICK: i64 = 1_100;
pub const TEMP_ACCESS_MAX_MM: i64 = 40_000;
pub const TEMP_ACCESS_MIN_MM: i64 = 2_000;
pub const TEMP_ACCESS_LIMIT: usize = 2;
/// Road works last from ten minutes to a day.
pub const WORKS_MINUTES: std::ops::RangeInclusive<u32> = 10..=24 * 60;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TempAccessPreview {
    pub length_mm: i64,
    pub service_end: NodeId,
    pub street_end: NodeId,
}

impl World {
    pub(crate) fn note(&mut self, sid: ShipmentId, msg: String) {
        self.log(format!("{sid} {msg}"));
        let t = self.tick;
        self.shipments[sid.index()].history.push((t, msg));
    }

    pub(crate) fn shop_service_node(&self, sid: ShipmentId) -> NodeId {
        let shop = &self.shops[self.shipments[sid.index()].shop.index()];
        self.accesses[shop.service_access.index()].node
    }
    pub(crate) fn depot_node(&self, sid: ShipmentId) -> NodeId {
        self.places[self.shipments[sid.index()].depot.index()].node
    }
    /// The yard the shipment's cart lives at and returns to.
    fn cart_home(&self, sid: ShipmentId) -> PlaceId {
        self.carts[self.shipments[sid.index()].cart.index()].depot
    }
    fn home_node(&self, sid: ShipmentId) -> NodeId {
        self.places[self.cart_home(sid).index()].node
    }
    /// A regional consignment: the cart must first fetch the crate from
    /// somewhere other than its own yard.
    fn is_fetch(&self, sid: ShipmentId) -> bool {
        self.shipments[sid.index()].depot != self.cart_home(sid)
    }

    /// When to look again for a carter who is not at the yard: half an hour
    /// into their next shift, or in half an hour if they are due now. This
    /// is only a fallback: the carter's arrival at the yard wakes the crates
    /// (see `clock_on`).
    fn next_carter_check(&self, home: PlaceId) -> ec_sim_core::Tick {
        let soon = self.tick + 30 * TICKS_PER_MINUTE;
        let day_len = TICKS_PER_DAY;
        let mut best: Option<ec_sim_core::Tick> = None;
        for j in self
            .jobs
            .iter()
            .filter(|j| j.place == home && crate::economy::is_carter(&j.title))
        {
            if j.holder.is_none() {
                continue;
            }
            let today = self.tick / day_len;
            for d in 0..8 {
                let day = today + d;
                if j.days & (1 << ((day % 7) as u32)) == 0 {
                    continue;
                }
                let (s, e) = (day * day_len + j.start_tod, day * day_len + j.end_tod);
                if self.tick < e {
                    let t = if self.tick >= s {
                        soon
                    } else {
                        s + 30 * TICKS_PER_MINUTE
                    };
                    best = Some(best.map_or(t, |b| b.min(t)));
                    break;
                }
            }
        }
        best.unwrap_or(self.tick + 30 * TICKS_PER_MINUTE)
    }

    /// Plain-language explanation of a cart routing failure.
    pub fn explain_cart_block(&self, fail: &RouteFail, dest_label: &str) -> String {
        match fail {
            RouteFail::Closed { closed_edges } => {
                let parts: Vec<String> = closed_edges
                    .iter()
                    .map(|e| {
                        let ed = self.graph.edge(*e);
                        match ed.closed_by {
                            Some(r) => {
                                let rep = &self.repairs[r.index()];
                                format!(
                                    "{} closed for {} until {}",
                                    ed.label,
                                    rep.label.to_lowercase(),
                                    fmt_hm(rep.end)
                                )
                            }
                            // Flood water (SYS-13), or closed some other way.
                            None => self
                                .flooded_reason(&[*e], crate::geo::Mode::Cart)
                                .unwrap_or_else(|| format!("{} closed", ed.label)),
                        }
                    })
                    .collect();
                format!(
                    "Route closed: {}. No other cart route reaches {dest_label}.",
                    parts.join("; ")
                )
            }
            RouteFail::NoConnection => {
                format!("Destination inaccessible: no cart route of any kind reaches {dest_label}.")
            }
        }
    }

    pub(crate) fn try_dispatch(&mut self, sid: ShipmentId) {
        let sh = &self.shipments[sid.index()];
        if sh.phase != Phase::Scheduled || sh.on_hold || self.tick < sh.dispatch_at {
            return;
        }
        if self.is_fetch(sid) {
            self.try_fetch(sid);
            return;
        }
        // Depot delivery (the G0 fixture): routes, then cart, then carter.
        if !self.dispatch_routes_ok(sid, false) {
            return; // re-checked when the network changes
        }
        if !self.cart_ready(sid, false) {
            return;
        }
        let Some(carter) = self.carter_at_home(sid, false) else {
            return;
        };
        self.set_out(sid, carter, false);
    }

    /// A regional consignment. The cheap checks come first (is the cart in
    /// the yard, is the carter there), so a morning's crates waiting at the
    /// county road cost almost nothing; the routes are checked only when
    /// the cart is about to set out.
    fn try_fetch(&mut self, sid: ShipmentId) {
        let cart_id = self.shipments[sid.index()].cart;
        if self.carts[cart_id.index()].shipment.is_some() {
            // Out on another job. Its return wakes this crate (see
            // cart_arrived), so there is nothing to poll.
            self.shipments[sid.index()].blocked =
                Some("Waiting for the carrier's handcart to come back.".into());
            return;
        }
        if !self.cart_ready(sid, true) {
            return;
        }
        if self.carrier_hand_over(sid) {
            // The other yard's cart and carter, from the start.
            self.try_fetch(sid);
            return;
        }
        let Some(carter) = self.carter_at_home(sid, true) else {
            return;
        };
        if !self.dispatch_routes_ok(sid, true) {
            return; // re-checked when the network changes
        }
        self.set_out(sid, carter, true);
    }

    /// Never set out for a crate that cannot be delivered. On failure the
    /// shipment is held with the reason, until the network changes.
    fn dispatch_routes_ok(&mut self, sid: ShipmentId, fetch: bool) -> bool {
        let sh = &self.shipments[sid.index()];
        let (from, to) = (self.depot_node(sid), self.shop_service_node(sid));
        let dest_label = self.access(self.shop(sh.shop).service_access).label.clone();
        let mut check = vec![(from, to, dest_label)];
        if fetch {
            check.insert(
                0,
                (self.home_node(sid), from, self.place(sh.depot).name.clone()),
            );
        }
        for (a, b, label) in check {
            if let Err(f) = self.graph.route(a, b, Mode::Cart) {
                let why = self.explain_cart_block(&f, &label);
                if self.shipments[sid.index()].blocked.as_deref() != Some(why.as_str()) {
                    let at = if fetch {
                        "at the county road"
                    } else {
                        "at depot"
                    };
                    self.note(sid, format!("Held {at}. {why}"));
                }
                self.shipments[sid.index()].blocked = Some(why);
                return false;
            }
        }
        true
    }

    /// The cart is free and in its yard; otherwise look again in 5 minutes.
    fn cart_ready(&mut self, sid: ShipmentId, fetch: bool) -> bool {
        let cart = &self.carts[self.shipments[sid.index()].cart.index()];
        if cart.shipment.is_some() || cart.node != self.home_node(sid) {
            let what = if fetch { "carrier's" } else { "depot" };
            self.shipments[sid.index()].blocked =
                Some(format!("Waiting for the {what} handcart to come back."));
            self.schedule(
                self.tick + 5 * TICKS_PER_MINUTE,
                Event::ShipmentDue { shipment: sid },
            );
            return false;
        }
        true
    }

    /// A carter who is at the cart's home now and still on shift; otherwise
    /// look again later. A carter back from a round after their shift has
    /// ended goes home rather than straight out again (Section 37: one cart
    /// ran rounds until nine at night while crates kept coming).
    pub(crate) fn carter_at_home(&mut self, sid: ShipmentId, fetch: bool) -> Option<ResidentId> {
        let home = self.cart_home(sid);
        let (day0, tod) = (self.tick / TICKS_PER_DAY, self.tick % TICKS_PER_DAY);
        let wd = (day0 % 7) as u32;
        let mut off_shift = false;
        let mut carter = None;
        for j in self
            .jobs
            .iter()
            .filter(|j| j.place == home && crate::economy::is_carter(&j.title))
        {
            let Some(r) = j.holder else { continue };
            if !matches!(self.residents[r.index()].state, ResState::At(p) if p == home) {
                continue;
            }
            if j.works_on(wd) && tod < j.end_tod {
                carter = Some(r);
                break;
            }
            off_shift = true;
        }
        if carter.is_some() {
            return carter;
        }
        if off_shift {
            self.shipments[sid.index()].blocked =
                Some("Waiting for the carter's next shift.".to_string());
            let t = self.next_carter_check(home);
            self.schedule(t, Event::ShipmentDue { shipment: sid });
            return None;
        }
        let relief = self.relief_needed(home);
        if relief {
            self.open_relief_carter(home);
        }
        let msg = if relief {
            "The carter is in hospital: waiting for a relief carter.".to_string()
        } else if fetch {
            if self.jobs.iter().any(|j| {
                j.place == home && crate::economy::is_carter(&j.title) && j.holder.is_some()
            }) {
                "Waiting for the carter to be at the yard.".to_string()
            } else {
                "No carter: the yard's carter job is vacant.".to_string()
            }
        } else {
            "Waiting for a carter to be at the depot.".to_string()
        };
        self.shipments[sid.index()].blocked = Some(msg);
        let t = if fetch {
            self.next_carter_check(home)
        } else {
            self.tick + 5 * TICKS_PER_MINUTE
        };
        self.schedule(t, Event::ShipmentDue { shipment: sid });
        None
    }

    fn set_out(&mut self, sid: ShipmentId, carter: ResidentId, fetch: bool) {
        let cart_id = self.shipments[sid.index()].cart;
        let home = self.cart_home(sid);
        self.residents[carter.index()].state = ResState::WithCart {
            cart: cart_id,
            from: home,
        };
        self.residents[carter.index()].last_note = format!("delivering {sid}");
        self.part_touch(carter);
        let c = &mut self.carts[cart_id.index()];
        c.shipment = Some(sid);
        c.operator = Some(carter);
        let s = &mut self.shipments[sid.index()];
        s.carter = Some(carter);
        s.blocked = None;
        let attempt = s.attempt;
        self.note(
            sid,
            format!("Dispatched (attempt {attempt}) with {carter} and {cart_id}"),
        );
        if fetch {
            self.shipments[sid.index()].phase = Phase::Fetching;
            self.start_cart_travel(sid);
        } else {
            self.enter_phase(sid, Phase::Approach);
        }
    }

    fn enter_phase(&mut self, sid: ShipmentId, phase: Phase) {
        self.shipments[sid.index()].phase = phase;
        if phase.is_motion_step() && self.motion == MotionAuthority::StandIn {
            let attempt = self.shipments[sid.index()].attempt;
            let t = self.tick + phase.stand_in_ticks();
            self.schedule(
                t,
                Event::MotionDone {
                    shipment: sid,
                    phase,
                    attempt,
                },
            );
        }
        if phase == Phase::Travel {
            self.start_cart_travel(sid);
        }
    }

    /// The single entry point for completing a motion step, whether the source is
    /// the deterministic stand-in or a mapped authored art event. Validates
    /// authority; rendering never writes stock directly.
    pub fn complete_motion_step(
        &mut self,
        sid: ShipmentId,
        phase: Phase,
        attempt: u32,
        source: &str,
    ) -> Result<String, String> {
        if sid.index() >= self.shipments.len() {
            return Err(format!("unknown shipment {sid}"));
        }
        let sh = self.shipments[sid.index()].clone();
        if sh.attempt != attempt {
            self.rejected_motion += 1;
            let m = format!(
                "stale {source} '{}' for attempt {attempt}; current attempt is {}",
                phase.label(),
                sh.attempt
            );
            self.log(format!("{sid} {m}"));
            return Err(m);
        }
        if sh.phase != phase {
            self.rejected_motion += 1;
            let m = format!(
                "ignored duplicate or out-of-order {source} '{}' while in '{}'",
                phase.label(),
                sh.phase.label()
            );
            self.log(format!("{sid} {m}"));
            return Err(m);
        }
        let carter = sh.carter.ok_or("no carter assigned")?;
        let pay = sh.payload;
        let next = match phase {
            Phase::Approach => Phase::Grip,
            Phase::Grip => Phase::SourceLeavesSupport,
            Phase::SourceLeavesSupport => {
                if self.payloads[pay.index()].support != Support::DepotBench(sh.depot) {
                    return Err("crate is not on the depot bench".into());
                }
                self.payloads[pay.index()].support = Support::Hands(carter);
                Phase::ReceivesOntoCart
            }
            Phase::ReceivesOntoCart => {
                self.payloads[pay.index()].support = Support::Cart(sh.cart);
                Phase::Travel
            }
            Phase::Stop => Phase::CrateRisesFromCart,
            Phase::CrateRisesFromCart => {
                if self.payloads[pay.index()].support != Support::Cart(sh.cart) {
                    return Err("crate is not on the cart".into());
                }
                self.payloads[pay.index()].support = Support::Hands(carter);
                Phase::SupportedAtDestination
            }
            Phase::SupportedAtDestination => {
                self.commit_delivery(sid)?;
                Phase::HandsRelease
            }
            Phase::HandsRelease => Phase::Returning,
            _ => return Err(format!("'{}' is not a motion step", phase.label())),
        };
        self.note(sid, format!("{} complete ({source})", phase.label()));
        self.enter_phase(sid, next);
        if next == Phase::Returning {
            self.start_cart_travel(sid);
        }
        Ok(format!("{sid} '{}' complete", phase.label()))
    }

    /// Commit stock for a confirmed, supported placement. Idempotent on the
    /// persistent shipment: a second call can never add stock again.
    fn commit_delivery(&mut self, sid: ShipmentId) -> Result<(), String> {
        let sh = self.shipments[sid.index()].clone();
        if sh.committed_at.is_some()
            || self
                .ledger
                .iter()
                .any(|e| e.reference == Some(sid) && e.reason == "delivery")
        {
            return Err(format!("{sid} already committed"));
        }
        let cart = &self.carts[sh.cart.index()];
        if cart.node != self.shop_service_node(sid) || cart.leg.is_some() {
            return Err("cart is not stopped at the shop's service approach".into());
        }
        let carter = sh.carter.ok_or("no carter")?;
        let p = &self.payloads[sh.payload.index()];
        if p.support != Support::Hands(carter) || p.contents_committed {
            return Err("crate is not held for placement".into());
        }
        let units = p.units;
        let shop = sh.shop;
        self.payloads[sh.payload.index()].support = Support::ReceivingPlatform(shop);
        self.payloads[sh.payload.index()].contents_committed = true;
        self.shops[shop.index()].shelf_units += units;
        self.shipments[sid.index()].committed_at = Some(self.tick);
        self.gateway_received(sid);
        self.transfer(
            Ledger::Stock,
            Account::Payload(sh.payload),
            Account::Shelf(shop),
            units,
            "delivery",
            Some(sid),
        );
        self.note(
            sid,
            format!(
                "Delivery committed: {units} units onto the shelf of {}",
                self.shops[shop.index()].name
            ),
        );
        Ok(())
    }

    // ------------------------------------------------------------ cart travel

    fn cart_goal(&self, sid: ShipmentId) -> NodeId {
        match self.shipments[sid.index()].phase {
            Phase::Returning => self.home_node(sid),
            Phase::Fetching => self.depot_node(sid),
            _ => self.shop_service_node(sid),
        }
    }

    fn start_cart_travel(&mut self, sid: ShipmentId) {
        let cid = self.shipments[sid.index()].cart;
        let from = self.carts[cid.index()].node;
        let goal = self.cart_goal(sid);
        if from == goal {
            self.cart_arrived(sid);
            return;
        }
        match self.graph.route(from, goal, Mode::Cart) {
            Ok(route) => self.begin_leg(cid, route, 0),
            Err(f) => self.pause_cart(sid, f),
        }
    }

    fn begin_leg(&mut self, cid: CartId, route: Route, idx: u32) {
        let e = self.graph.edge(route.edges[idx as usize]);
        let dur = (e.length_mm + CART_MM_PER_TICK - 1) / CART_MM_PER_TICK;
        let c = &mut self.carts[cid.index()];
        c.seq += 1;
        let seq = c.seq;
        let end = self.tick + dur as Tick;
        c.leg = Some(CartLeg {
            route,
            idx,
            edge_start: self.tick,
            edge_end: end,
        });
        self.schedule(end, Event::CartNode { cart: cid, seq });
    }

    fn pause_cart(&mut self, sid: ShipmentId, f: RouteFail) {
        let phase = self.shipments[sid.index()].phase;
        let dest_label = match phase {
            Phase::Returning if self.cart_home(sid) == self.shipments[sid.index()].depot => {
                "the depot".to_string()
            }
            Phase::Returning => self.place(self.cart_home(sid)).name.clone(),
            Phase::Fetching => self.place(self.shipments[sid.index()].depot).name.clone(),
            _ => self
                .access(self.shop(self.shipments[sid.index()].shop).service_access)
                .label
                .clone(),
        };
        let why = self.explain_cart_block(&f, &dest_label);
        let cid = self.shipments[sid.index()].cart;
        self.carts[cid.index()].leg = None;
        if !matches!(phase, Phase::Returning | Phase::Fetching) {
            self.shipments[sid.index()].phase = Phase::WaitingForAccess;
        }
        let here = self.where_cart_is(self.carts[cid.index()].node);
        if self.shipments[sid.index()].blocked.as_deref() != Some(why.as_str()) {
            self.note(
                sid,
                format!("Cart stopped {here}; crate stays on the cart. {why}"),
            );
        }
        self.shipments[sid.index()].blocked = Some(why);
    }

    pub(crate) fn on_cart_node(&mut self, cid: CartId, seq: u64) {
        let c = &self.carts[cid.index()];
        if c.seq != seq {
            return;
        }
        let Some(leg) = c.leg.clone() else { return };
        let Some(sid) = c.shipment else { return };
        let node = leg.route.nodes[leg.idx as usize + 1];
        self.carts[cid.index()].node = node;
        let next = leg.idx + 1;
        if next as usize == leg.route.edges.len() {
            self.carts[cid.index()].leg = None;
            self.cart_arrived(sid);
            return;
        }
        let ne = leg.route.edges[next as usize];
        if self.graph.edge(ne).usable(Mode::Cart) {
            self.begin_leg(cid, leg.route, next);
            return;
        }
        // The way ahead has closed: replan from here.
        let goal = self.cart_goal(sid);
        match self.graph.route(node, goal, Mode::Cart) {
            Ok(route) => {
                let e = self.graph.edge(ne);
                let why = if e.removed { "rebuilt" } else { "closed" };
                let label = e.label.clone();
                self.note(
                    sid,
                    format!(
                        "Repath at {}: {label} {why} ahead",
                        self.graph.node(node).label
                    ),
                );
                self.begin_leg(cid, route, 0);
            }
            Err(f) => self.pause_cart(sid, f),
        }
    }

    fn cart_arrived(&mut self, sid: ShipmentId) {
        let sh = self.shipments[sid.index()].clone();
        if sh.phase == Phase::Fetching {
            self.shipments[sid.index()].blocked = None;
            let at = self.place(sh.depot).name.clone();
            self.note(sid, format!("Cart reached {at}"));
            self.enter_phase(sid, Phase::Approach);
            return;
        }
        if sh.phase == Phase::Returning {
            let cid = sh.cart;
            let home = self.cart_home(sid);
            let c = &mut self.carts[cid.index()];
            c.shipment = None;
            c.operator = None;
            if let Some(r) = sh.carter {
                self.residents[r.index()].state = ResState::At(home);
                self.residents[r.index()].last_note = "back at the depot".into();
                self.part_touch(r);
            }
            self.shipments[sid.index()].phase = Phase::Done;
            self.shipments[sid.index()].blocked = None;
            if home == sh.depot {
                self.note(sid, "Cart back at the depot".into());
            } else {
                let name = self.place(home).name.clone();
                self.note(sid, format!("Cart back at {name}"));
            }
            // Anything else waiting for the cart can go now. Regional
            // consignments wait only for their own carrier's cart.
            let waiting: Vec<ShipmentId> = self
                .shipments
                .iter()
                .filter(|s| s.phase == Phase::Scheduled && !s.on_hold && self.tick >= s.dispatch_at)
                .map(|s| s.id)
                .filter(|w| !self.is_fetch(*w) || self.shipments[w.index()].cart == cid)
                .collect();
            for w in waiting {
                self.try_dispatch(w);
            }
        } else {
            self.shipments[sid.index()].blocked = None;
            self.note(sid, "Arrived at the service approach".into());
            self.enter_phase(sid, Phase::Stop);
        }
    }

    /// Called after any change to the network: replans paused carts and
    /// re-checks shipments held at the depot. Same shipments, same payloads.
    pub(crate) fn network_changed(&mut self) {
        self.walk_comp = Default::default();
        self.walk_comp_built = Default::default();
        self.walk_routes.clear();
        self.places_by_kind = Default::default();
        self.utility_net = Default::default();
        self.lines_cache = Default::default();
        self.jobs_at = Default::default();
        self.bus_times = Default::default();
        // Ways near the brooks, and which the water closes (SYS-13); and
        // the roads deep snow closes, new ones included.
        self.water_exposures();
        self.water_update_closed();
        self.winter_update_closed();
        self.refresh_junctions_reviewed();
        self.traffic_network_changed();
        self.walkers_network_changed();
        self.emergency_network_changed();
        self.fire_network_changed();
        self.medical_network_changed();
        self.rail_network_changed();
        let ids: Vec<ShipmentId> = self.shipments.iter().map(|s| s.id).collect();
        for sid in ids {
            let sh = &self.shipments[sid.index()];
            let cart = &self.carts[sh.cart.index()];
            let paused = cart.shipment == Some(sid) && cart.leg.is_none();
            match sh.phase {
                Phase::WaitingForAccess if paused => {
                    self.shipments[sid.index()].phase = Phase::Travel;
                    let goal = self.cart_goal(sid);
                    let from = self.carts[self.shipments[sid.index()].cart.index()].node;
                    match self.graph.route(from, goal, Mode::Cart) {
                        Ok(route) => {
                            let via: Vec<String> = route
                                .edges
                                .iter()
                                .map(|e| self.graph.edge(*e).label.clone())
                                .fold(Vec::new(), |mut v, l| {
                                    if v.last() != Some(&l) {
                                        v.push(l)
                                    }
                                    v
                                });
                            self.shipments[sid.index()].blocked = None;
                            self.note(
                                sid,
                                format!("Replanned same shipment via {}", via.join(" > ")),
                            );
                            let cid = self.shipments[sid.index()].cart;
                            self.begin_leg(cid, route, 0);
                        }
                        Err(f) => self.pause_cart(sid, f),
                    }
                }
                Phase::Returning | Phase::Fetching if paused => self.start_cart_travel(sid),
                Phase::Scheduled if !sh.on_hold && self.tick >= sh.dispatch_at => {
                    self.try_dispatch(sid)
                }
                _ => {}
            }
        }
    }

    pub(crate) fn on_repair_start(&mut self, rid: RepairId) {
        let rep = self.repairs[rid.index()].clone();
        self.repairs[rid.index()].state = RepairState::Active;
        self.graph.edges[rep.edge.index()].closed_by = Some(rid);
        let label = self.graph.edge(rep.edge).label.clone();
        self.log(format!(
            "{rid} {} started: {label} closed until {}",
            rep.label,
            fmt_hm(rep.end)
        ));
        self.network_changed();
    }

    pub(crate) fn on_repair_end(&mut self, rid: RepairId) {
        let rep = self.repairs[rid.index()].clone();
        self.repairs[rid.index()].state = RepairState::Finished;
        if self.graph.edges[rep.edge.index()].closed_by == Some(rid) {
            self.graph.edges[rep.edge.index()].closed_by = None;
        }
        self.log(format!(
            "{rid} {} finished: {} reopened",
            rep.label,
            self.graph.edge(rep.edge).label
        ));
        self.network_changed();
    }

    // ------------------------------------------------------------ commands

    fn is_service_node(&self, n: NodeId) -> bool {
        self.accesses
            .iter()
            .any(|a| a.kind == AccessKind::Service && a.node == n)
            || self.graph.adjacency[n.index()].iter().any(|e| {
                let ed = self.graph.edge(*e);
                !ed.removed && matches!(ed.kind, EdgeKind::Yard | EdgeKind::ServiceLane)
            })
    }
    fn is_cart_street_node(&self, n: NodeId) -> bool {
        self.graph.adjacency[n.index()].iter().any(|e| {
            let ed = self.graph.edge(*e);
            !ed.removed && ed.kind == EdgeKind::Street
        })
    }

    /// Validate a temporary service access without changing anything.
    pub fn preview_temp_access(&self, a: NodeId, b: NodeId) -> Result<TempAccessPreview, String> {
        let n = self.graph.nodes.len() as u32;
        if a.0 >= n || b.0 >= n {
            return Err("Pick two existing points.".into());
        }
        if a == b {
            return Err("Pick two different points.".into());
        }
        if self.graph.connected_directly(a, b) {
            return Err("Those points are already connected.".into());
        }
        let active = self
            .graph
            .edges
            .iter()
            .filter(|e| e.kind == EdgeKind::TemporaryServiceAccess && !e.removed)
            .count();
        if active >= TEMP_ACCESS_LIMIT {
            return Err(format!(
                "At most {TEMP_ACCESS_LIMIT} temporary accesses at once. Remove one first."
            ));
        }
        let (pa, pb) = (self.graph.node(a).pos, self.graph.node(b).pos);
        let len = pa.dist_mm(pb);
        if len > TEMP_ACCESS_MAX_MM {
            return Err(format!(
                "Too long: {:.1} m (limit {} m).",
                len as f64 / 1000.0,
                TEMP_ACCESS_MAX_MM / 1000
            ));
        }
        if len < TEMP_ACCESS_MIN_MM {
            return Err("Too short to be useful.".into());
        }
        let (svc, street) = if self.is_service_node(b) && self.is_cart_street_node(a) {
            (b, a)
        } else if self.is_service_node(a) && self.is_cart_street_node(b) {
            (a, b)
        } else {
            return Err("A temporary service access must join a street to a service yard or goods-in point.".into());
        };
        for fp in &self.graph.footprints {
            if fp.blocks_segment(pa, pb) {
                return Err(format!(
                    "Blocked: it would pass through {}.",
                    self.buildings[fp.building.index()].name
                ));
            }
        }
        Ok(TempAccessPreview {
            length_mm: len,
            service_end: svc,
            street_end: street,
        })
    }

    pub(crate) fn cmd_place_temp_access(&mut self, a: NodeId, b: NodeId) -> Result<String, String> {
        let p = self.preview_temp_access(a, b)?;
        let e = self.graph.add_edge(
            p.street_end,
            p.service_end,
            EdgeKind::TemporaryServiceAccess,
            "Temporary service access",
        );
        let msg = format!(
            "Placed {e}: temporary service access {:.1} m from {} to {}",
            p.length_mm as f64 / 1000.0,
            self.graph.node(p.street_end).label,
            self.graph.node(p.service_end).label
        );
        self.log(msg.clone());
        self.network_changed();
        Ok(msg)
    }

    /// Close a road section for works from now. A scenario event (the G0
    /// fixture's rear lane resurfacing is the same thing, scheduled in
    /// advance); journaled like any command so a replay closes it again.
    /// Where a cart standing at `n` is, in words: "at" a named place, or
    /// by the cart ways that meet there when the builder only marked it as
    /// a junction, doorstep, bend or bridge.
    pub fn where_cart_is(&self, n: NodeId) -> String {
        const GENERIC: [&str; 4] = ["junction", "doorstep", "bend", "bridge"];
        let label = &self.graph.node(n).label;
        if !GENERIC.contains(&label.as_str()) {
            return format!("at {label}");
        }
        let mut ways: Vec<&str> = vec![];
        for e in &self.graph.adjacency[n.index()] {
            let ed = self.graph.edge(*e);
            if !ed.removed && ed.kind.allows(Mode::Cart) && !ways.contains(&ed.label.as_str()) {
                ways.push(&ed.label);
            }
        }
        match ways.as_slice() {
            [] => format!("at a {label}"),
            [a] => format!("on {a}"),
            [a, b] => format!("where {a} meets {b}"),
            [rest @ .., last] => format!("where {} and {last} meet", rest.join(", ")),
        }
    }

    pub(crate) fn cmd_schedule_works(
        &mut self,
        edge: EdgeId,
        minutes: u32,
        label: &str,
    ) -> Result<String, String> {
        let Some(ed) = self.graph.edges.get(edge.index()) else {
            return Err("no such road section".into());
        };
        if ed.removed {
            return Err(format!("{} is no longer there", ed.label));
        }
        if ed.closed_by.is_some() {
            return Err(format!("{} is already closed for works", ed.label));
        }
        if !matches!(
            ed.kind,
            EdgeKind::Street | EdgeKind::ServiceLane | EdgeKind::Footpath
        ) {
            return Err(format!("{} is not a street, lane or footpath", ed.label));
        }
        let gateway = self.gateway_place().map(|g| self.place(g).node);
        if gateway.is_some_and(|g| ed.a == g || ed.b == g) {
            return Err("the regional road is not the village's to close".into());
        }
        if !WORKS_MINUTES.contains(&minutes) {
            return Err("works last from ten minutes to a day".into());
        }
        let label = label.trim();
        if label.is_empty() || label.chars().count() > 60 {
            return Err("the works need a short name (up to 60 letters)".into());
        }
        let rid = RepairId(self.repairs.len() as u32);
        let end = self.tick + minutes as Tick * TICKS_PER_MINUTE;
        let what = ed.label.clone();
        self.repairs.push(Repair {
            id: rid,
            label: label.into(),
            edge,
            start: self.tick,
            end,
            state: RepairState::Scheduled,
        });
        self.schedule(end, Event::RepairEnd { repair: rid });
        self.on_repair_start(rid);
        Ok(format!("{label}: {what} closed until {}", fmt_hm(end)))
    }

    pub(crate) fn cmd_remove_temp_access(&mut self, e: EdgeId) -> Result<String, String> {
        if e.index() >= self.graph.edges.len() {
            return Err("No such access.".into());
        }
        let ed = self.graph.edge(e);
        if ed.kind != EdgeKind::TemporaryServiceAccess || ed.removed {
            return Err("Only an existing temporary service access can be removed.".into());
        }
        if self.carts.iter().any(|c| {
            c.leg
                .as_ref()
                .is_some_and(|l| l.route.edges[l.idx as usize] == e)
        }) {
            return Err("A cart is on it right now; try again in a moment.".into());
        }
        self.graph.edges[e.index()].removed = true;
        self.network_changed();
        Ok(format!("Removed {e}"))
    }

    pub(crate) fn cmd_cancel(&mut self, sid: ShipmentId) -> Result<String, String> {
        if sid.index() >= self.shipments.len() {
            return Err("No such shipment.".into());
        }
        let sh = self.shipments[sid.index()].clone();
        if sh.depot != self.cart_home(sid) {
            return Err("Regional consignments can't be cancelled: the carter brings the crate in as soon as the way is open.".into());
        }
        let carter = sh.carter;
        let release = |w: &mut World| {
            let c = &mut w.carts[sh.cart.index()];
            c.shipment = None;
            c.operator = None;
            if let Some(r) = carter {
                w.residents[r.index()].state = ResState::At(sh.depot);
                w.part_touch(r);
            }
            let s = &mut w.shipments[sid.index()];
            s.carter = None;
            s.phase = Phase::Scheduled;
            s.on_hold = true;
            s.attempt += 1;
        };
        match sh.phase {
            Phase::Approach | Phase::Grip | Phase::SourceLeavesSupport => {
                release(self);
                self.note(sid, "Attempt cancelled at the depot before the crate left the bench".into());
                Ok(format!("{sid} cancelled; crate remains on the depot bench"))
            }
            Phase::ReceivesOntoCart => {
                // Interrupted lift: the simulation chooses rollback to the source support.
                self.payloads[sh.payload.index()].support = Support::DepotBench(sh.depot);
                release(self);
                self.note(sid, "Interrupted lift: crate set back down on the depot bench (rollback)".into());
                Ok(format!("{sid} cancelled; interrupted lift rolled back to the depot bench"))
            }
            Phase::Stop | Phase::CrateRisesFromCart => {
                let s = &mut self.shipments[sid.index()];
                s.phase = Phase::HoldingAtDestination;
                s.attempt += 1;
                self.note(sid, "Unloading cancelled; crate stays on the cart at the service approach".into());
                Ok(format!("{sid} holding at destination"))
            }
            Phase::SupportedAtDestination => {
                // Interrupted lift at the destination: back onto the cart, never dropped.
                self.payloads[sh.payload.index()].support = Support::Cart(sh.cart);
                let s = &mut self.shipments[sid.index()];
                s.phase = Phase::HoldingAtDestination;
                s.attempt += 1;
                self.note(sid, "Interrupted lift: crate returned to the cart (rollback); nothing committed".into());
                Ok(format!("{sid} holding at destination; interrupted lift rolled back to the cart"))
            }
            Phase::Travel | Phase::WaitingForAccess => {
                Err("The cart is out on the road. Deliveries in transit continue or wait for access; they cannot be cancelled mid-route.".into())
            }
            Phase::Scheduled => Err("Nothing to cancel: the shipment has not started.".into()),
            Phase::Fetching => Err("The cart is on its way to collect the crate.".into()),
            Phase::HoldingAtDestination => Err("Already holding.".into()),
            Phase::HandsRelease | Phase::Returning | Phase::Done => Err("Already delivered.".into()),
        }
    }

    pub(crate) fn cmd_retry(&mut self, sid: ShipmentId) -> Result<String, String> {
        if sid.index() >= self.shipments.len() {
            return Err("No such shipment.".into());
        }
        let sh = self.shipments[sid.index()].clone();
        // Its shop came down (Section 95): nowhere to take it.
        let shop_place = self.shops[sh.shop.index()].place;
        if self.place(shop_place).kind == PlaceKind::Gone {
            return Err(format!(
                "{} came down: the crate has nowhere to go",
                self.shops[sh.shop.index()].name
            ));
        }
        match sh.phase {
            Phase::Scheduled if sh.on_hold => {
                self.shipments[sid.index()].on_hold = false;
                self.note(sid, format!("Retry requested (attempt {})", sh.attempt));
                self.try_dispatch(sid);
                Ok(format!("{sid} retrying"))
            }
            Phase::HoldingAtDestination => {
                self.note(sid, format!("Retry unloading (attempt {})", sh.attempt));
                self.enter_phase(sid, Phase::CrateRisesFromCart);
                Ok(format!("{sid} retrying unload"))
            }
            _ => Err("Only a cancelled or held delivery can be retried.".into()),
        }
    }
}
