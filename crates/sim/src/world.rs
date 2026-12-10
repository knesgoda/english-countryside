//! The authoritative world: state, scheduler, commands, journal, save/load.

use crate::geo::Graph;
use crate::model::*;
use ec_sim_core::ids::*;
use ec_sim_core::{persist_unit_enum, Dec, DecodeError, Enc, Persist, StateHasher, Tick};
use std::collections::BTreeMap;

pub const SAVE_MAGIC: &str = "ECSAVE";
pub const SAVE_VERSION: u32 = 1;

/// Who is allowed to complete motion steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionAuthority {
    /// The simulation completes each step after a fixed deterministic duration.
    /// Used by headless runs and by the placeholder view.
    StandIn,
    /// A mapped authored art event must confirm each step via a journaled
    /// `Command::ConfirmMotion`. The transition applied is identical.
    External,
}
persist_unit_enum!(MotionAuthority { StandIn = 0, External = 1 });

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Event {
    PlanDay {
        day: u64,
    },
    Depart {
        resident: ResidentId,
        day: u64,
        idx: u32,
    },
    Arrive {
        resident: ResidentId,
        seq: u64,
    },
    ShipmentDue {
        shipment: ShipmentId,
    },
    MotionDone {
        shipment: ShipmentId,
        phase: Phase,
        attempt: u32,
    },
    CartNode {
        cart: CartId,
        seq: u64,
    },
    RepairStart {
        repair: RepairId,
    },
    RepairEnd {
        repair: RepairId,
    },
}

impl Persist for Event {
    fn save(&self, e: &mut Enc) {
        match self {
            Event::PlanDay { day } => {
                e.tag("plan");
                e.u64(*day)
            }
            Event::Depart { resident, day, idx } => {
                e.tag("depart");
                e.put(resident);
                e.u64(*day);
                e.u32(*idx)
            }
            Event::Arrive { resident, seq } => {
                e.tag("arrive");
                e.put(resident);
                e.u64(*seq)
            }
            Event::ShipmentDue { shipment } => {
                e.tag("due");
                e.put(shipment)
            }
            Event::MotionDone {
                shipment,
                phase,
                attempt,
            } => {
                e.tag("motion");
                e.put(shipment);
                e.put(phase);
                e.u32(*attempt)
            }
            Event::CartNode { cart, seq } => {
                e.tag("cartnode");
                e.put(cart);
                e.u64(*seq)
            }
            Event::RepairStart { repair } => {
                e.tag("repstart");
                e.put(repair)
            }
            Event::RepairEnd { repair } => {
                e.tag("repend");
                e.put(repair)
            }
        }
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.tag()? {
            "plan" => Event::PlanDay { day: d.u64()? },
            "depart" => Event::Depart {
                resident: d.get()?,
                day: d.u64()?,
                idx: d.u32()?,
            },
            "arrive" => Event::Arrive {
                resident: d.get()?,
                seq: d.u64()?,
            },
            "due" => Event::ShipmentDue { shipment: d.get()? },
            "motion" => Event::MotionDone {
                shipment: d.get()?,
                phase: d.get()?,
                attempt: d.u32()?,
            },
            "cartnode" => Event::CartNode {
                cart: d.get()?,
                seq: d.u64()?,
            },
            "repstart" => Event::RepairStart { repair: d.get()? },
            "repend" => Event::RepairEnd { repair: d.get()? },
            t => return Err(DecodeError(format!("bad event `{t}`"))),
        })
    }
}

/// Player and adapter commands. Validated, then applied atomically or not at all.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    PlaceTemporaryAccess {
        a: NodeId,
        b: NodeId,
    },
    RemoveTemporaryAccess {
        edge: EdgeId,
    },
    CancelDeliveryAttempt {
        shipment: ShipmentId,
    },
    RetryDelivery {
        shipment: ShipmentId,
    },
    ConfirmMotion {
        shipment: ShipmentId,
        phase: Phase,
        attempt: u32,
    },
}

impl Persist for Command {
    fn save(&self, e: &mut Enc) {
        match self {
            Command::PlaceTemporaryAccess { a, b } => {
                e.tag("place_temp");
                e.put(a);
                e.put(b)
            }
            Command::RemoveTemporaryAccess { edge } => {
                e.tag("remove_temp");
                e.put(edge)
            }
            Command::CancelDeliveryAttempt { shipment } => {
                e.tag("cancel");
                e.put(shipment)
            }
            Command::RetryDelivery { shipment } => {
                e.tag("retry");
                e.put(shipment)
            }
            Command::ConfirmMotion {
                shipment,
                phase,
                attempt,
            } => {
                e.tag("confirm");
                e.put(shipment);
                e.put(phase);
                e.u32(*attempt)
            }
        }
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.tag()? {
            "place_temp" => Command::PlaceTemporaryAccess {
                a: d.get()?,
                b: d.get()?,
            },
            "remove_temp" => Command::RemoveTemporaryAccess { edge: d.get()? },
            "cancel" => Command::CancelDeliveryAttempt { shipment: d.get()? },
            "retry" => Command::RetryDelivery { shipment: d.get()? },
            "confirm" => Command::ConfirmMotion {
                shipment: d.get()?,
                phase: d.get()?,
                attempt: d.u32()?,
            },
            t => return Err(DecodeError(format!("bad command `{t}`"))),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JournalEntry {
    pub id: CommandId,
    pub tick: Tick,
    pub command: Command,
    pub accepted: bool,
    pub message: String,
}
ec_sim_core::persist_struct!(JournalEntry {
    id,
    tick,
    command,
    accepted,
    message
});

#[derive(Clone, Debug)]
pub struct World {
    pub seed: u64,
    pub tick: Tick,
    pub motion: MotionAuthority,
    pub graph: Graph,
    pub buildings: Vec<Building>,
    pub units: Vec<Unit>,
    pub accesses: Vec<AccessPoint>,
    pub places: Vec<Place>,
    pub shops: Vec<Shop>,
    pub households: Vec<Household>,
    pub residents: Vec<Resident>,
    pub jobs: Vec<Job>,
    pub carts: Vec<Cart>,
    pub payloads: Vec<Payload>,
    pub shipments: Vec<Shipment>,
    pub repairs: Vec<Repair>,
    pub depot_stock: i64,
    pub ledger: Vec<LedgerEntry>,
    pub journal: Vec<JournalEntry>,
    /// Pending events keyed by (due tick, insertion sequence).
    pub events: BTreeMap<(Tick, u64), Event>,
    pub event_seq: u64,
    /// Transient human-readable trace. Not part of saved state or the hash.
    pub trace: Vec<String>,
    pub trace_enabled: bool,
    /// Transient count of rejected or duplicate motion confirmations.
    pub rejected_motion: u64,
}

impl World {
    pub fn schedule(&mut self, at: Tick, ev: Event) {
        let at = at.max(self.tick);
        self.event_seq += 1;
        self.events.insert((at, self.event_seq), ev);
    }

    pub fn log(&mut self, msg: impl Into<String>) {
        if self.trace_enabled {
            let line = format!("{} {}", ec_sim_core::time::fmt_tick(self.tick), msg.into());
            self.trace.push(line);
        }
    }

    pub fn transfer(
        &mut self,
        ledger: Ledger,
        from: Account,
        to: Account,
        amount: i64,
        reason: &str,
        reference: Option<ShipmentId>,
    ) {
        self.ledger.push(LedgerEntry {
            tick: self.tick,
            ledger,
            from,
            to,
            amount,
            reason: reason.to_string(),
            reference,
        });
    }

    /// Advance exactly one tick: process every event due at the current tick in
    /// insertion order, then move the clock forward.
    pub fn step(&mut self) {
        loop {
            let key = match self.events.keys().next() {
                Some(&k) if k.0 <= self.tick => k,
                _ => break,
            };
            let ev = self.events.remove(&key).unwrap();
            self.handle(ev);
        }
        self.tick += 1;
    }

    /// Step until (but not including) `target` tick.
    pub fn run_until(&mut self, target: Tick) {
        while self.tick < target {
            // Fast-forward over empty ticks; results are identical to stepping.
            match self.events.keys().next() {
                Some(&(t, _)) if t > self.tick => self.tick = t.min(target),
                None => self.tick = target,
                _ => self.step(),
            }
        }
    }

    fn handle(&mut self, ev: Event) {
        match ev {
            Event::PlanDay { day } => self.plan_day(day),
            Event::Depart { resident, day, idx } => self.on_depart(resident, day, idx),
            Event::Arrive { resident, seq } => self.on_arrive(resident, seq),
            Event::ShipmentDue { shipment } => self.try_dispatch(shipment),
            Event::MotionDone {
                shipment,
                phase,
                attempt,
            } => {
                let _ = self.complete_motion_step(shipment, phase, attempt, "stand-in");
            }
            Event::CartNode { cart, seq } => self.on_cart_node(cart, seq),
            Event::RepairStart { repair } => self.on_repair_start(repair),
            Event::RepairEnd { repair } => self.on_repair_end(repair),
        }
    }

    /// Apply a command at the current tick boundary. Journaled whether or not it
    /// is accepted, so replays reproduce rejections too.
    pub fn submit(&mut self, command: Command) -> Result<String, String> {
        let id = CommandId(self.journal.len() as u32);
        let result = match &command {
            Command::PlaceTemporaryAccess { a, b } => self.cmd_place_temp_access(*a, *b),
            Command::RemoveTemporaryAccess { edge } => self.cmd_remove_temp_access(*edge),
            Command::CancelDeliveryAttempt { shipment } => self.cmd_cancel(*shipment),
            Command::RetryDelivery { shipment } => self.cmd_retry(*shipment),
            Command::ConfirmMotion {
                shipment,
                phase,
                attempt,
            } => {
                if self.motion != MotionAuthority::External {
                    Err("motion is driven by the deterministic stand-in; external confirmations are not mapped".into())
                } else {
                    self.complete_motion_step(*shipment, *phase, *attempt, "external")
                }
            }
        };
        let (accepted, message) = match &result {
            Ok(m) => (true, m.clone()),
            Err(m) => (false, m.clone()),
        };
        self.log(format!(
            "{id} {} -> {}",
            command_label(&command),
            if accepted { "accepted" } else { "rejected" }
        ));
        self.journal.push(JournalEntry {
            id,
            tick: self.tick,
            command,
            accepted,
            message,
        });
        result
    }

    // ------------------------------------------------------------ persistence

    pub fn save_string(&self) -> String {
        let mut e = Enc::new();
        e.tag(SAVE_MAGIC);
        e.u32(SAVE_VERSION);
        e.u64(self.seed);
        e.u64(self.tick);
        e.put(&self.motion);
        e.i64(self.depot_stock);
        e.u64(self.event_seq);
        e.nl();
        e.put(&self.graph);
        for (name, f) in [
            ("buildings", &self.buildings as &dyn SaveVec),
            ("units", &self.units),
            ("accesses", &self.accesses),
            ("places", &self.places),
            ("shops", &self.shops),
            ("households", &self.households),
            ("residents", &self.residents),
            ("jobs", &self.jobs),
            ("carts", &self.carts),
            ("payloads", &self.payloads),
            ("shipments", &self.shipments),
            ("repairs", &self.repairs),
            ("ledger", &self.ledger),
            ("journal", &self.journal),
        ] {
            e.tag(name);
            f.save_vec(&mut e);
            e.nl();
        }
        e.tag("events");
        e.u64(self.events.len() as u64);
        e.nl();
        for ((t, s), ev) in &self.events {
            e.u64(*t);
            e.u64(*s);
            e.put(ev);
            e.nl();
        }
        e.tag("end");
        e.nl();
        e.finish()
    }

    pub fn load_string(s: &str) -> Result<World, DecodeError> {
        let mut d = Dec::new(s);
        d.expect(SAVE_MAGIC)?;
        let v = d.u32()?;
        if v != SAVE_VERSION {
            return Err(DecodeError(format!("unsupported save version {v}")));
        }
        let seed = d.u64()?;
        let tick = d.u64()?;
        let motion = d.get()?;
        let depot_stock = d.i64()?;
        let event_seq = d.u64()?;
        let graph = d.get()?;
        macro_rules! section {
            ($n:literal) => {{
                d.expect($n)?;
                d.vec()?
            }};
        }
        let buildings = section!("buildings");
        let units = section!("units");
        let accesses = section!("accesses");
        let places = section!("places");
        let shops = section!("shops");
        let households = section!("households");
        let residents = section!("residents");
        let jobs = section!("jobs");
        let carts = section!("carts");
        let payloads = section!("payloads");
        let shipments = section!("shipments");
        let repairs = section!("repairs");
        let ledger = section!("ledger");
        let journal = section!("journal");
        d.expect("events")?;
        let n = d.u64()?;
        let mut events = BTreeMap::new();
        for _ in 0..n {
            let t = d.u64()?;
            let s = d.u64()?;
            let ev = d.get()?;
            events.insert((t, s), ev);
        }
        d.expect("end")?;
        Ok(World {
            seed,
            tick,
            motion,
            graph,
            buildings,
            units,
            accesses,
            places,
            shops,
            households,
            residents,
            jobs,
            carts,
            payloads,
            shipments,
            repairs,
            depot_stock,
            ledger,
            journal,
            events,
            event_seq,
            trace: Vec::new(),
            trace_enabled: false,
            rejected_motion: 0,
        })
    }

    /// Hash of the canonical save encoding. Equal hashes mean equal state.
    pub fn state_hash(&self) -> u64 {
        StateHasher::of(self.save_string().as_bytes())
    }

    // ------------------------------------------------------------ lookups

    pub fn place(&self, p: PlaceId) -> &Place {
        &self.places[p.index()]
    }
    pub fn shop(&self, s: ShopId) -> &Shop {
        &self.shops[s.index()]
    }
    pub fn access(&self, a: AccessId) -> &AccessPoint {
        &self.accesses[a.index()]
    }
    pub fn resident(&self, r: ResidentId) -> &Resident {
        &self.residents[r.index()]
    }
    pub fn shipment(&self, s: ShipmentId) -> &Shipment {
        &self.shipments[s.index()]
    }
    pub fn payload(&self, p: PayloadId) -> &Payload {
        &self.payloads[p.index()]
    }
    pub fn cart(&self, c: CartId) -> &Cart {
        &self.carts[c.index()]
    }
}

trait SaveVec {
    fn save_vec(&self, e: &mut Enc);
}
impl<T: Persist> SaveVec for Vec<T> {
    fn save_vec(&self, e: &mut Enc) {
        e.vec(self)
    }
}

pub fn command_label(c: &Command) -> String {
    match c {
        Command::PlaceTemporaryAccess { a, b } => {
            format!("place temporary service access {a}..{b}")
        }
        Command::RemoveTemporaryAccess { edge } => {
            format!("remove temporary service access {edge}")
        }
        Command::CancelDeliveryAttempt { shipment } => {
            format!("cancel delivery attempt {shipment}")
        }
        Command::RetryDelivery { shipment } => format!("retry delivery {shipment}"),
        Command::ConfirmMotion {
            shipment,
            phase,
            attempt,
        } => {
            format!(
                "confirm motion {shipment} '{}' attempt {attempt}",
                phase.label()
            )
        }
    }
}
