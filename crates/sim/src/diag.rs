//! Player-facing diagnostics ("cause before metric") and invariant checks.

use crate::geo::{EdgeKind, Mode};
use crate::model::*;
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::time::fmt_hm;
use ec_sim_core::PosMm;

/// The four blocking/terminal states the brief asks us to distinguish.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DeliveryState {
    NotYetDue,
    InProgress,
    /// The cart's way is closed by a known closure.
    RouteClosed,
    /// No working cart access reaches the destination's service approach.
    DestinationInaccessible,
    /// Holding (at depot or en route) until working access exists.
    WaitingForWorkingAccess,
    DeliveryCommitted,
}

impl DeliveryState {
    pub fn label(self) -> &'static str {
        match self {
            DeliveryState::NotYetDue => "Not yet due",
            DeliveryState::InProgress => "In progress",
            DeliveryState::RouteClosed => "Route closed",
            DeliveryState::DestinationInaccessible => "Destination inaccessible",
            DeliveryState::WaitingForWorkingAccess => "Waiting for working access",
            DeliveryState::DeliveryCommitted => "Delivery committed",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnosis {
    pub shipment: ShipmentId,
    /// Headline state.
    pub state: DeliveryState,
    /// Cause chain, most immediate first. Each entry is (state, sentence).
    pub causes: Vec<(DeliveryState, String)>,
    /// Facts that rule out wrong guesses ("the shop front is open").
    pub context: Vec<String>,
    pub payload_owner: String,
}

impl World {
    pub fn describe_support(&self, s: Support) -> String {
        match s {
            Support::DepotBench(p) => format!("on the bench at {}", self.place(p).name),
            Support::Hands(r) => format!("in the hands of {} ({r})", self.resident(r).name),
            Support::Cart(c) => format!("on {} ({c})", self.cart(c).name),
            Support::ReceivingPlatform(s) => {
                format!("on the receiving platform at {}", self.shop(s).name)
            }
        }
    }

    pub fn diagnose(&self, sid: ShipmentId) -> Diagnosis {
        let sh = self.shipment(sid);
        let shop = self.shop(sh.shop);
        let svc = self.access(shop.service_access);
        let payload_owner = self.describe_support(self.payload(sh.payload).support);
        let mut causes = Vec::new();
        let mut context = Vec::new();

        // Context that separates service access from the front and the home.
        for a in &self.buildings[svc.building.index()].accesses {
            let ap = self.access(*a);
            let open = self.access_reachable(
                ap.node,
                if ap.kind == AccessKind::Service {
                    Mode::Cart
                } else {
                    Mode::Walk
                },
            );
            context.push(format!(
                "{} ({}): {}",
                ap.label,
                ap.kind.label(),
                if open { "open" } else { "unreachable" }
            ));
        }

        let state = if sh.committed_at.is_some() {
            DeliveryState::DeliveryCommitted
        } else if sh.phase == Phase::Scheduled && self.tick < sh.dispatch_at {
            DeliveryState::NotYetDue
        } else if sh.blocked.is_some()
            && matches!(sh.phase, Phase::Scheduled | Phase::WaitingForAccess)
        {
            DeliveryState::WaitingForWorkingAccess
        } else {
            DeliveryState::InProgress
        };

        if state == DeliveryState::WaitingForWorkingAccess {
            if let Some(b) = &sh.blocked {
                causes.push((
                    DeliveryState::WaitingForWorkingAccess,
                    format!("{sid} is holding: {b}"),
                ));
            }
            if !self.access_reachable(svc.node, Mode::Cart) {
                causes.push((
                    DeliveryState::DestinationInaccessible,
                    format!(
                        "No working cart access reaches {} at {}.",
                        svc.label, shop.name
                    ),
                ));
            }
            for r in self
                .repairs
                .iter()
                .filter(|r| r.state == RepairState::Active)
            {
                let e = self.graph.edge(r.edge);
                if e.kind == EdgeKind::ServiceLane || e.kind == EdgeKind::Street {
                    causes.push((
                        DeliveryState::RouteClosed,
                        format!(
                            "{} closed for {} ({}) until {}.",
                            e.label,
                            r.label.to_lowercase(),
                            r.id,
                            fmt_hm(r.end)
                        ),
                    ));
                }
            }
        }
        if state == DeliveryState::DeliveryCommitted {
            let units = self.payload(sh.payload).units;
            causes.push((
                DeliveryState::DeliveryCommitted,
                format!(
                    "{units} units committed to {} at {}.",
                    shop.name,
                    fmt_hm(sh.committed_at.unwrap())
                ),
            ));
        }
        Diagnosis {
            shipment: sid,
            state,
            causes,
            context,
            payload_owner,
        }
    }

    /// Is `node` reachable for `mode` from the High Street (node 0)?
    pub fn access_reachable(&self, node: NodeId, mode: Mode) -> bool {
        self.graph.reachable(NodeId(0), node, mode)
    }

    /// Shop inspector lines, cause first.
    pub fn shop_report(&self, s: ShopId) -> Vec<String> {
        let shop = self.shop(s);
        let mut out = vec![
            format!("{} ({})", shop.name, s),
            format!("Shelf stock: {} units", shop.shelf_units),
        ];
        if shop.shelf_units == 0 {
            let waiting: Vec<&Shipment> = self
                .shipments
                .iter()
                .filter(|x| x.shop == s && x.committed_at.is_none() && x.blocked.is_some())
                .collect();
            if let Some(w) = waiting.first() {
                out.push(format!(
                    "Why empty: delivery {} is waiting for working access.",
                    w.id
                ));
            } else {
                out.push("Why empty: sold out; next delivery not yet arrived.".into());
            }
        }
        out.push(format!(
            "Sold {} units; {} visits left empty-handed",
            shop.sales_units, shop.unmet_visits
        ));
        if let Some((t, why)) = &shop.last_unmet {
            out.push(format!(
                "Last disappointed customer: {} ({why})",
                fmt_hm(*t)
            ));
        }
        out
    }

    /// "on the stairs, going down from the second floor to the first" while
    /// someone walking is on a flight of stairs; nothing otherwise.
    pub fn on_stairs_line(&self, r: ResidentId) -> Option<String> {
        let ResState::Walking(t) = &self.resident(r).state else {
            return None;
        };
        let d = self.walk_mm_at(r, self.tick)?;
        let mut cum = 0;
        for (i, e) in t.route.edges.iter().enumerate() {
            let ed = self.graph.edge(*e);
            if d < cum + ed.length_mm {
                if ed.kind != EdgeKind::Stair {
                    return None;
                }
                let floor = |n: NodeId| {
                    let f = self.graph.node(n).pos.z / crate::construction::STOREY_MM;
                    match f {
                        0 => "the ground floor".to_string(),
                        1 => "the first floor".into(),
                        2 => "the second floor".into(),
                        3 => "the third floor".into(),
                        f => format!("floor {f}"),
                    }
                };
                let (a, b) = (t.route.nodes[i], t.route.nodes[i + 1]);
                let up = self.graph.node(b).pos.z > self.graph.node(a).pos.z;
                return Some(format!(
                    "on the stairs, going {} from {} to {}",
                    if up { "up" } else { "down" },
                    floor(a),
                    floor(b)
                ));
            }
            cum += ed.length_mm;
        }
        None
    }

    pub fn resident_pos(&self, r: ResidentId) -> PosMm {
        self.resident_pos_at(r, self.tick)
    }

    /// Position as of `tick` given current state (read-only; for display interpolation).
    pub fn resident_pos_at(&self, r: ResidentId, tick: u64) -> PosMm {
        match &self.resident(r).state {
            ResState::At(p) => self.graph.node(self.place(*p).node).pos,
            ResState::Walking(t) => {
                let d = self.walk_mm_at(r, tick).unwrap_or(0);
                self.graph
                    .pos_along_route(&t.route, d.min(t.route.length_mm))
            }
            ResState::WithCart { cart, .. } => self.cart_pos_at(*cart, tick),
            // Not in the village; kept at their last home for reference.
            ResState::Gone => self.graph.node(self.place(self.resident(r).home).node).pos,
            ResState::Driving(_) => self.drive_pos(r, tick).0,
            ResState::Riding { bus, .. } => self.rider_pos_at(*bus, tick),
            ResState::Train { run, .. } => self.train_rider_pos_at(*run, tick),
            ResState::Line { run, .. } => self.line_rider_pos_at(*run, tick),
            // In an ambulance, or (in hospital in the towns) at the edge of
            // the map where the road goes to the towns.
            ResState::Care { .. } => self.care_pos_at(r, tick).unwrap_or_else(|| {
                let p = self.gateway_place().unwrap_or(self.resident(r).home);
                self.graph.node(self.place(p).node).pos
            }),
            // Waiting for an ambulance, in one, or (in hospital in the
            // towns) at the edge of the map.
            ResState::Patient { .. } => self.patient_pos_at(r, tick).unwrap_or_else(|| {
                let p = self.gateway_place().unwrap_or(self.resident(r).home);
                self.graph.node(self.place(p).node).pos
            }),
            // Aboard the fire engine.
            ResState::Crew { .. } => self
                .crew_pos_at(r, tick)
                .unwrap_or_else(|| self.graph.node(self.place(self.resident(r).home).node).pos),
        }
    }

    pub fn cart_pos(&self, c: CartId) -> PosMm {
        self.cart_pos_at(c, self.tick)
    }

    pub fn cart_pos_at(&self, c: CartId, tick: u64) -> PosMm {
        let cart = self.cart(c);
        match &cart.leg {
            None => self.graph.node(cart.node).pos,
            Some(l) => {
                let e = self.graph.edge(l.route.edges[l.idx as usize]);
                let from = l.route.nodes[l.idx as usize];
                let to = e.other(from);
                let span = (l.edge_end - l.edge_start).max(1) as i64;
                let done = (tick.saturating_sub(l.edge_start) as i64).min(span);
                self.graph
                    .node(from)
                    .pos
                    .lerp(self.graph.node(to).pos, done, span)
            }
        }
    }

    pub fn payload_pos(&self, p: PayloadId) -> PosMm {
        self.payload_pos_at(p, self.tick)
    }

    /// The payload is drawn wherever its single authoritative owner is.
    pub fn payload_pos_at(&self, p: PayloadId, tick: u64) -> PosMm {
        match self.payload(p).support {
            Support::DepotBench(pl) => self.graph.node(self.place(pl).node).pos,
            Support::Hands(r) => self.resident_pos_at(r, tick),
            Support::Cart(c) => self.cart_pos_at(c, tick),
            Support::ReceivingPlatform(s) => {
                self.graph
                    .node(self.access(self.shop(s).service_access).node)
                    .pos
            }
        }
    }

    pub fn stock_total(&self) -> i64 {
        self.depot_stock
            + self
                .payloads
                .iter()
                .filter(|p| !p.contents_committed)
                .map(|p| p.units)
                .sum::<i64>()
            + self.shops.iter().map(|s| s.shelf_units).sum::<i64>()
            + self.households.iter().map(|h| h.pantry_units).sum::<i64>()
            + self.stall_units()
    }

    pub fn money_total(&self) -> i64 {
        self.shops.iter().map(|s| s.till_p).sum::<i64>()
            + self.households.iter().map(|h| h.cash_p).sum::<i64>()
            + self
                .finance
                .businesses
                .iter()
                .map(|b| b.cash_p)
                .sum::<i64>()
            + self.finance.parish.cash_p
            + self.region.councils.iter().map(|c| c.cash_p).sum::<i64>()
    }

    /// Returns every violated invariant (empty = healthy).
    pub fn check_invariants(&self) -> Vec<String> {
        let mut v = self.vehicle_violations();
        // People, dogs and vehicles (SYS-27): records in order, and a dog
        // only ever out with someone of its own household.
        v.extend(self.contact_violations());
        v.extend(self.emergency_violations());
        v.extend(self.weather_violations());
        v.extend(self.water_violations());
        v.extend(self.farm_violations());
        v.extend(self.sheep_violations());
        v.extend(self.damage_violations());
        v.extend(self.defence_violations());
        v.extend(self.grants_violations());
        v.extend(self.tenure_violations());
        v.extend(self.gateway_violations());
        v.extend(self.visitor_violations());
        v.extend(self.fidelity_violations());
        v.extend(self.winter_violations());
        v.extend(self.lines_violations());
        // Wild animals and the journal (T-34, Section 47).
        v.extend(
            self.wild_violations()
                .into_iter()
                .map(|x| format!("wildlife: {x}")),
        );
        v.extend(
            self.housing_violations()
                .into_iter()
                .map(|x| format!("housing: {x}")),
        );
        v.extend(
            self.delegation_violations()
                .into_iter()
                .map(|x| format!("delegation: {x}")),
        );
        v.extend(
            self.placement_violations()
                .into_iter()
                .map(|x| format!("placement: {x}")),
        );
        v.extend(
            self.zoning_violations()
                .into_iter()
                .map(|x| format!("zoning: {x}")),
        );
        v.extend(
            self.redevelop_violations()
                .into_iter()
                .map(|x| format!("redevelop: {x}")),
        );
        v.extend(
            self.looks_violations()
                .into_iter()
                .map(|x| format!("looks: {x}")),
        );
        v.extend(
            self.demolition_violations()
                .into_iter()
                .map(|x| format!("demolition: {x}")),
        );
        v.extend(
            self.pond_violations()
                .into_iter()
                .map(|x| format!("ponds: {x}")),
        );
        v.extend(
            self.hog_violations()
                .into_iter()
                .map(|x| format!("hedgehog gaps: {x}")),
        );
        v.extend(
            self.module_violations()
                .into_iter()
                .map(|x| format!("modules: {x}")),
        );
        v.extend(
            self.ground_paint_violations()
                .into_iter()
                .map(|x| format!("ground paint: {x}")),
        );
        v.extend(
            self.prop_violations()
                .into_iter()
                .map(|x| format!("props: {x}")),
        );
        v.extend(
            self.road_design_violations()
                .into_iter()
                .map(|x| format!("road design: {x}")),
        );
        v.extend(
            self.castle_violations()
                .into_iter()
                .map(|x| format!("castles: {x}")),
        );
        v.extend(
            self.landmark_violations()
                .into_iter()
                .map(|x| format!("landmarks: {x}")),
        );
        v.extend(self.surface_violations());
        // Every resident in the village belongs to exactly one household,
        // which lists them and whose home is theirs. People who died or
        // moved away are listed by none, hold nothing, and are archived once.
        let mut live = 0;
        for r in &self.residents {
            let hh = &self.households[r.household.index()];
            let n = hh.members.iter().filter(|m| **m == r.id).count();
            if r.state == ResState::Gone {
                if n != 0 {
                    v.push(format!("{} is gone but still listed by {}", r.id, hh.id));
                }
                if r.job.is_some() || r.school.is_some() {
                    v.push(format!("{} is gone but holds a job or school place", r.id));
                }
                let archived = self.life.archive.iter().filter(|a| a.who == r.id).count();
                if archived != 1 {
                    v.push(format!("{} is gone with {archived} archive records", r.id));
                }
                continue;
            }
            live += 1;
            if n != 1 {
                v.push(format!("{} is not listed exactly once by {}", r.id, hh.id));
            }
            if r.home != hh.home {
                v.push(format!("{} lives somewhere other than {}", r.id, hh.id));
            }
        }
        let listed: usize = self.households.iter().map(|h| h.members.len()).sum();
        if listed != live {
            v.push(format!(
                "households list {listed} members but {live} residents live in the village"
            ));
        }
        for j in &self.jobs {
            if let Some(r) = j.holder {
                if self.resident(r).job != Some(j.id) {
                    v.push(format!("{} holder {r} does not hold it", j.id));
                }
            }
        }
        // Ledger replays to the stored balances (double entry, nothing appears from nowhere).
        let mut stock_in = 0i64;
        let mut money_in = 0i64;
        let mut grain_in = 0i64;
        let mut sheep_in = 0i64;
        let mut hay_in = 0i64;
        let mut bal: std::collections::BTreeMap<Account, i64> = Default::default();
        for e in &self.ledger {
            *bal.entry(e.from).or_default() -= e.amount;
            *bal.entry(e.to).or_default() += e.amount;
            // External is both the source and the sink (tagged entries).
            let sign = match (e.from == Account::External, e.to == Account::External) {
                (true, false) => 1,
                (false, true) => -1,
                _ => 0,
            };
            match e.ledger {
                Ledger::Stock => stock_in += sign * e.amount,
                Ledger::Money => money_in += sign * e.amount,
                Ledger::Grain => grain_in += sign * e.amount,
                Ledger::Sheep => sheep_in += sign * e.amount,
                Ledger::Hay => hay_in += sign * e.amount,
            }
        }
        // Grain (SYS-12): what was harvested less what was sold is in the
        // farms' stores, each store as its ledger says.
        if self.farm.store_total() != grain_in {
            v.push(format!(
                "grain not conserved: {} kg held vs {} kg harvested less sold",
                self.farm.store_total(),
                grain_in
            ));
        }
        for (place, kg) in &self.farm.stores {
            if bal.get(&Account::Granary(*place)).copied().unwrap_or(0) != *kg {
                v.push(format!("{place} grain store disagrees with ledger"));
            }
        }
        // Sheep and hay (SYS-12): bought and born less sold and died is the
        // flocks; bought less put out is the hay stores.
        let alive = self.sheep.sheep.iter().filter(|s| s.alive()).count() as i64;
        if alive != sheep_in {
            v.push(format!(
                "sheep not conserved: {alive} alive vs {sheep_in} in the ledger"
            ));
        }
        let hay: i64 = self.sheep.flocks.iter().map(|f| f.hay_kg).sum();
        if hay != hay_in {
            v.push(format!("hay not conserved: {hay} kg held vs {hay_in} kg"));
        }
        for f in &self.sheep.flocks {
            let n = self.sheep.alive_at(f.farm).count() as i64;
            if bal.get(&Account::Fold(f.farm)).copied().unwrap_or(0) != n {
                v.push(format!("{} flock disagrees with the sheep ledger", f.farm));
            }
            if bal.get(&Account::HayLoft(f.farm)).copied().unwrap_or(0) != f.hay_kg {
                v.push(format!("{} hay store disagrees with the ledger", f.farm));
            }
        }
        if self.stock_total() != stock_in {
            v.push(format!(
                "stock not conserved: {} held vs {} supplied",
                self.stock_total(),
                stock_in
            ));
        }
        if self.money_total() != money_in {
            v.push(format!(
                "money not conserved: {} held vs {} supplied",
                self.money_total(),
                money_in
            ));
        }
        for s in &self.shops {
            if bal.get(&Account::Shelf(s.id)).copied().unwrap_or(0) != s.shelf_units {
                v.push(format!("{} shelf disagrees with ledger", s.id));
            }
        }
        if bal.get(&Account::DepotStock).copied().unwrap_or(0) != self.depot_stock {
            v.push("depot stock disagrees with ledger".into());
        }
        for b in &self.finance.businesses {
            if bal.get(&Account::Business(b.id)).copied().unwrap_or(0) != b.cash_p {
                v.push(format!("{} account disagrees with ledger", b.id));
            }
        }
        if bal.get(&Account::Parish).copied().unwrap_or(0) != self.finance.parish.cash_p {
            v.push("parish account disagrees with ledger".into());
        }
        for (i, c) in self.region.councils.iter().enumerate() {
            let a = Account::Council(i as u16 + 1);
            if bal.get(&a).copied().unwrap_or(0) != c.cash_p {
                v.push(format!("{} account disagrees with ledger", c.name));
            }
        }
        v.extend(self.region_violations());
        v.extend(self.conurbation_violations());
        v.extend(self.masterplan_violations());
        v.extend(self.calendar_violations(&bal));
        v.extend(self.shared_violations());
        v.extend(self.fire_violations());
        v.extend(self.medical_violations());
        for s in &self.shops {
            if bal.get(&Account::ShopTill(s.id)).copied().unwrap_or(0) != s.till_p {
                v.push(format!("{} till disagrees with ledger", s.id));
            }
        }
        // Nobody holds two jobs.
        let mut holders: Vec<ResidentId> = self.jobs.iter().filter_map(|j| j.holder).collect();
        let n = holders.len();
        holders.sort();
        holders.dedup();
        if holders.len() != n {
            v.push("a resident holds more than one job".into());
        }
        // Ledger entries about each shipment, counted by reason in one pass.
        let mut refs: std::collections::BTreeMap<(ShipmentId, &str), usize> = Default::default();
        for e in &self.ledger {
            if let Some(sid) = e.reference {
                *refs.entry((sid, e.reason.as_str())).or_default() += 1;
            }
        }
        let count_of =
            |sid: ShipmentId, reason: &str| refs.get(&(sid, reason)).copied().unwrap_or(0);
        // Each order that arrived is one crate: bought, carried and paid once.
        for o in &self.finance.orders {
            let Some(sid) = o.shipment else { continue };
            let sh = &self.shipments[sid.index()];
            if sh.shop != o.shop || self.payloads[sh.payload.index()].units != o.bought {
                v.push(format!("{} does not match {sid}", o.id));
            }
            if count_of(sid, "wholesale purchase") != 1
                || count_of(sid, "regional wholesale delivery") != 1
            {
                v.push(format!("{sid} was not bought exactly once"));
            }
        }
        for h in &self.households {
            if bal.get(&Account::Household(h.id)).copied().unwrap_or(0) != h.cash_p {
                v.push(format!("{} cash disagrees with ledger", h.id));
            }
            if bal.get(&Account::Pantry(h.id)).copied().unwrap_or(0) != h.pantry_units {
                v.push(format!("{} pantry disagrees with ledger", h.id));
            }
        }
        v.extend(self.care_violations());
        // Exactly one commit per committed shipment; none otherwise.
        for s in &self.shipments {
            let n = count_of(s.id, "delivery");
            let want = usize::from(s.committed_at.is_some());
            if n != want {
                v.push(format!(
                    "{} has {n} delivery commits, expected {want}",
                    s.id
                ));
            }
            let p = self.payload(s.payload);
            if p.contents_committed != s.committed_at.is_some() {
                v.push(format!(
                    "{} payload commit flag disagrees with shipment",
                    s.id
                ));
            }
        }
        // Payload ownership is coherent with who could be holding it.
        for p in &self.payloads {
            match p.support {
                Support::Hands(r)
                    if !matches!(self.resident(r).state, ResState::WithCart { .. }) =>
                {
                    v.push(format!("{} held by {r} who is not on a delivery", p.id));
                }
                Support::Cart(c) if self.cart(c).shipment.is_none() => {
                    v.push(format!("{} on {c} with no shipment", p.id));
                }
                _ => {}
            }
        }
        // No resident is in two places: trips start and end at place nodes.
        for r in &self.residents {
            if let Some(t) = r.state.trip() {
                if t.route.nodes.first() != Some(&self.place(t.from).node)
                    || t.route.nodes.last() != Some(&self.place(t.to).node)
                {
                    v.push(format!("{} trip endpoints do not match places", r.id));
                }
            }
        }
        v
    }
}

impl World {
    /// Young children are always with a responsible adult, at school while it
    /// looks after them, or walking with a carer (SYS-08 dependent care).
    pub fn care_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        for c in &self.residents {
            if !needs_escort(c.age) {
                continue;
            }
            // A child whose last adult died, while the relative taking them
            // in sets off or walks over to them.
            let fetching = |p: PlaceId| {
                self.life.bereaved.iter().any(|(k, g)| {
                    let g = self.resident(*g);
                    *k == c.id
                        && match &g.state {
                            ResState::Walking(t) => t.to == p,
                            ResState::At(_) => {
                                g.plan.get(g.plan_idx as usize).is_some_and(|a| a.dest == p)
                            }
                            _ => false,
                        }
                })
            };
            let ok = match &c.state {
                ResState::Gone => true,
                // At the scene of a collision, the crews and the police look
                // after them; while every adult of theirs is in hospital, the
                // crews and the hospital do until the relative or foster
                // carer found for them comes (Section 100).
                _ if self.at_scene(Actor::Resident(c.id))
                    || self.carers_in_care(c.id)
                    || self.carer_is_patient(c.id) =>
                {
                    true
                }
                ResState::At(p) => {
                    self.school_cares(*p)
                        || self.carers_present(c.id, *p, None)
                        || fetching(*p)
                        || (self.place(*p).kind == PlaceKind::School
                            && (self.fetcher_held_up(c.id, *p)
                                || self.fetcher_on_the_way(c.id, *p)))
                }
                ResState::Walking(t) => self.carers_on_the_way(c.id).iter().any(|a| {
                    matches!(&self.resident(*a).state, ResState::Walking(x) if x.depart == t.depart && x.to == t.to)
                }),
                // On the train with one of their family.
                ResState::Train { run, .. } => self.carers_on_the_way(c.id).iter().any(|a| {
                    matches!(&self.resident(*a).state, ResState::Train { run: b, .. } if b == run)
                }),
                // On the bus with one of their family.
                ResState::Riding { bus, .. } => self.carers_on_the_way(c.id).iter().any(|a| {
                    matches!(&self.resident(*a).state, ResState::Riding { bus: b, .. } if b == bus)
                }),
                // Children do not ride the lines (adults on their own only).
                ResState::Line { .. } => false,
                // Children are not driven anywhere yet.
                ResState::WithCart { .. } | ResState::Driving(_) => false,
                // In an ambulance or in hospital: looked after there.
                ResState::Care { .. } | ResState::Patient { .. } => true,
                // Children are never on call.
                ResState::Crew { .. } => false,
            };
            if !ok {
                v.push(format!(
                    "{} ({}, {}) is without a responsible adult",
                    c.id, c.name, c.age
                ));
            }
        }
        v
    }
}

impl World {
    /// Cars are where their records say: a driven car has its driver on the
    /// road in it, a parked one has nobody driving it, every driver has a
    /// car, and everyone working in the region has a car to get there.
    pub fn vehicle_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        for c in &self.transport.vehicles {
            match c.state {
                VehicleState::Driven(r) => {
                    if !matches!(self.resident(r).state, ResState::Driving(_)) {
                        v.push(format!("{} is driven by {r}, who is not driving", c.id));
                    }
                    if self.resident(r).household != c.owner {
                        v.push(format!("{} is driven by {r} from another household", c.id));
                    }
                }
                VehicleState::Parked(p) => {
                    let k = self.place(p).kind;
                    let home = self.households[c.owner.index()].home;
                    if p != home && k != PlaceKind::Region {
                        v.push(format!(
                            "{} is parked at {p}, not its home or the region",
                            c.id
                        ));
                    }
                }
                VehicleState::Gone => {
                    if c.commuter.is_some() {
                        v.push(format!("{} was sold but still has a commuter", c.id));
                    }
                }
                VehicleState::Held(case) => {
                    if !self.car_held_by(c.id, case) {
                        v.push(format!(
                            "{} is held by {case}, which does not hold it",
                            c.id
                        ));
                    }
                }
            }
            // A car the police hold is sold when they release it.
            if !matches!(c.state, VehicleState::Gone | VehicleState::Held(_))
                && self.households[c.owner.index()].members.is_empty()
            {
                v.push(format!("{} belongs to {}, which has ended", c.id, c.owner));
            }
        }
        for r in &self.residents {
            if let ResState::Driving(_) = r.state {
                let n = self
                    .transport
                    .vehicles
                    .iter()
                    .filter(|c| c.state == VehicleState::Driven(r.id))
                    .count();
                if n != 1 {
                    v.push(format!("{} is driving {n} cars", r.id));
                }
            }
            if let Some(j) = r.job {
                if self.is_regional_job(j)
                    && r.state != ResState::Gone
                    && self.commuter_car(r.id).is_none()
                    && !self.transit_near_built(r.home)
                {
                    v.push(format!(
                        "{} works in the region with no car, bus or train",
                        r.id
                    ));
                }
            }
        }
        v.extend(self.bus_violations());
        v.extend(self.rail_violations());
        v.extend(self.traffic_violations());
        v.extend(self.walker_violations());
        v
    }

    /// Buses and their passengers agree: every bus out is on one run under
    /// way and every run has its bus; nobody is on two buses or on a bus
    /// whose list lacks them; no bus is over its seats; everyone waiting is
    /// where they wait, once; a bus driving is never on a removed road.
    pub fn bus_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        let b = &self.bus;
        for bus in &b.buses {
            if let BusState::OnRun(id) = bus.state {
                match b.run(id) {
                    Some(r) if r.bus == bus.id => {}
                    _ => v.push(format!(
                        "{} is out on run {id}, which is not under way",
                        bus.id
                    )),
                }
            }
        }
        let mut on_board: Vec<ResidentId> = Vec::new();
        for r in &b.runs {
            if b.buses.get(r.bus.index()).map(|x| x.state) != Some(BusState::OnRun(r.id)) {
                v.push(format!("run {} has {}, which is not on it", r.id, r.bus));
            }
            if r.riders.len() as u32 > b.seats {
                v.push(format!(
                    "run {} has {} on board, over its {} seats",
                    r.id,
                    r.riders.len(),
                    b.seats
                ));
            }
            for x in &r.riders {
                on_board.push(x.who);
                match self.resident(x.who).state {
                    ResState::Riding { bus, to, .. } if bus == r.bus && to == x.to => {}
                    _ => v.push(format!(
                        "{} is listed on {} but is not riding it",
                        x.who, r.bus
                    )),
                }
            }
            if let Some(leg) = &r.leg {
                if leg.route.edges.iter().any(|e| self.graph.edge(*e).removed) {
                    v.push(format!("{} is driving on a removed road", r.bus));
                }
            }
            if r.phase == RunPhase::Driving && r.leg.is_none() {
                v.push(format!("run {} is driving with no road", r.id));
            }
        }
        on_board.sort();
        for w in on_board.windows(2) {
            if w[0] == w[1] {
                v.push(format!("{} is on board twice", w[0]));
            }
        }
        for r in &self.residents {
            if let ResState::Riding { .. } = r.state {
                if on_board.binary_search(&r.id).is_err() {
                    v.push(format!("{} is riding a bus that does not list them", r.id));
                }
            }
        }
        let mut waiting: Vec<ResidentId> = Vec::new();
        for w in &b.waiting {
            waiting.push(w.who);
            if self.resident(w.who).state != ResState::At(w.at) {
                v.push(format!(
                    "{} is listed as waiting at {} but is not there",
                    w.who, w.at
                ));
            }
        }
        waiting.sort();
        for w in waiting.windows(2) {
            if w[0] == w[1] {
                v.push(format!("{} is waiting twice", w[0]));
            }
        }
        v
    }
}
