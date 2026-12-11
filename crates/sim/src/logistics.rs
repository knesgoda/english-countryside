//! Shop deliveries: one persistent shipment moves one persistent payload from
//! the depot bench to the shop's service approach. Ownership of the payload is
//! a single `Support` value that changes only inside validated transitions.
//! Stock is committed exactly once, on confirmed supported placement.

use crate::geo::{EdgeKind, Mode, Route, RouteFail};
use crate::model::*;
use crate::world::{Event, MotionAuthority, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::fmt_hm;
use ec_sim_core::{Tick, TICKS_PER_MINUTE};

/// Loaded handcart speed: 1.1 m/s.
pub const CART_MM_PER_TICK: i64 = 1_100;
pub const TEMP_ACCESS_MAX_MM: i64 = 40_000;
pub const TEMP_ACCESS_MIN_MM: i64 = 2_000;
pub const TEMP_ACCESS_LIMIT: usize = 2;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TempAccessPreview {
    pub length_mm: i64,
    pub service_end: NodeId,
    pub street_end: NodeId,
}

impl World {
    fn note(&mut self, sid: ShipmentId, msg: String) {
        self.log(format!("{sid} {msg}"));
        let t = self.tick;
        self.shipments[sid.index()].history.push((t, msg));
    }

    fn shop_service_node(&self, sid: ShipmentId) -> NodeId {
        let shop = &self.shops[self.shipments[sid.index()].shop.index()];
        self.accesses[shop.service_access.index()].node
    }
    fn depot_node(&self, sid: ShipmentId) -> NodeId {
        self.places[self.shipments[sid.index()].depot.index()].node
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
                            None => format!("{} closed", ed.label),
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
        let cart_id = sh.cart;
        let depot = sh.depot;
        let (from, to) = (self.depot_node(sid), self.shop_service_node(sid));
        let dest_label = self.access(self.shop(sh.shop).service_access).label.clone();
        // Never lift a crate that cannot be delivered.
        if let Err(f) = self.graph.route(from, to, Mode::Cart) {
            let why = self.explain_cart_block(&f, &dest_label);
            if self.shipments[sid.index()].blocked.as_deref() != Some(why.as_str()) {
                self.note(sid, format!("Held at depot. {why}"));
            }
            self.shipments[sid.index()].blocked = Some(why);
            return; // re-checked when the network changes
        }
        let cart = &self.carts[cart_id.index()];
        if cart.shipment.is_some() || cart.node != from {
            self.shipments[sid.index()].blocked =
                Some("Waiting for the depot handcart to come back.".into());
            self.schedule(
                self.tick + 5 * TICKS_PER_MINUTE,
                Event::ShipmentDue { shipment: sid },
            );
            return;
        }
        let carter = self
            .jobs
            .iter()
            .filter(|j| j.place == depot && j.title == "Carter")
            .filter_map(|j| j.holder)
            .find(|r| matches!(self.residents[r.index()].state, ResState::At(p) if p == depot));
        let Some(carter) = carter else {
            self.shipments[sid.index()].blocked =
                Some("Waiting for a carter to be at the depot.".into());
            self.schedule(
                self.tick + 5 * TICKS_PER_MINUTE,
                Event::ShipmentDue { shipment: sid },
            );
            return;
        };
        self.residents[carter.index()].state = ResState::WithCart {
            cart: cart_id,
            from: depot,
        };
        self.residents[carter.index()].last_note = format!("delivering {sid}");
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
        self.enter_phase(sid, Phase::Approach);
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
        if self.shipments[sid.index()].phase == Phase::Returning {
            self.depot_node(sid)
        } else {
            self.shop_service_node(sid)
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
        let dest_label = if self.shipments[sid.index()].phase == Phase::Returning {
            "the depot".to_string()
        } else {
            self.access(self.shop(self.shipments[sid.index()].shop).service_access)
                .label
                .clone()
        };
        let why = self.explain_cart_block(&f, &dest_label);
        let cid = self.shipments[sid.index()].cart;
        self.carts[cid.index()].leg = None;
        if self.shipments[sid.index()].phase != Phase::Returning {
            self.shipments[sid.index()].phase = Phase::WaitingForAccess;
        }
        let here = self.graph.node(self.carts[cid.index()].node).label.clone();
        if self.shipments[sid.index()].blocked.as_deref() != Some(why.as_str()) {
            self.note(
                sid,
                format!("Cart stopped at {here}; crate stays on the cart. {why}"),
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
        if sh.phase == Phase::Returning {
            let cid = sh.cart;
            let c = &mut self.carts[cid.index()];
            c.shipment = None;
            c.operator = None;
            if let Some(r) = sh.carter {
                self.residents[r.index()].state = ResState::At(sh.depot);
                self.residents[r.index()].last_note = "back at the depot".into();
            }
            self.shipments[sid.index()].phase = Phase::Done;
            self.shipments[sid.index()].blocked = None;
            self.note(sid, "Cart back at the depot".into());
            // Anything else waiting for the cart can go now.
            let waiting: Vec<ShipmentId> = self
                .shipments
                .iter()
                .filter(|s| s.phase == Phase::Scheduled && !s.on_hold && self.tick >= s.dispatch_at)
                .map(|s| s.id)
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
        self.walk_routes.clear();
        self.places_by_kind = Default::default();
        self.refresh_junctions();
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
                Phase::Returning if paused => self.start_cart_travel(sid),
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
        let carter = sh.carter;
        let release = |w: &mut World| {
            let c = &mut w.carts[sh.cart.index()];
            c.shipment = None;
            c.operator = None;
            if let Some(r) = carter {
                w.residents[r.index()].state = ResState::At(sh.depot);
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
            Phase::HoldingAtDestination => Err("Already holding.".into()),
            Phase::HandsRelease | Phase::Returning | Phase::Done => Err("Already delivered.".into()),
        }
    }

    pub(crate) fn cmd_retry(&mut self, sid: ShipmentId) -> Result<String, String> {
        if sid.index() >= self.shipments.len() {
            return Err("No such shipment.".into());
        }
        let sh = self.shipments[sid.index()].clone();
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
