//! The way in from outside (T-25 part 1; SYS-09, SYS-10, SYS-21).
//!
//! The village's road gateway is the county road at the boundary: everything
//! that comes from or goes to the towns beyond the map by road crosses it.
//! With the gateway contract on (`SetGateways`, journal tag "gateways"; off
//! in every world made before this section, on in a new game) the county
//! road keeps books of what crosses it, and nothing crosses while it is
//! shut:
//! - **goods in**: the regional wholesaler's van calls at 06:00, Monday to
//!   Saturday, with the crates the shops ordered. It carries at most
//!   `VAN_CRATES` a call; a crate that does not fit, or cannot come because
//!   the road is shut, waits at the wholesaler for the next call. Each crate
//!   gets a receipt: what, for whom, ordered, crossed and put on the shelf.
//! - **freight out**: a finished harvest waits in the farm's granary for
//!   the grain merchant's lorries (weekdays from 08:00, up to
//!   `LORRIES_A_DAY` loads of `LORRY_KG`). The grain is sold when a lorry
//!   takes it over the boundary, never before, and each load has a receipt.
//! - **people**: newcomers arrive, leavers go and relatives come to orphaned
//!   children only over an open road; drives to and from the towns and the
//!   county bus wait for it. The railway (Section 35) is a separate way in
//!   and keeps running.
//! - **capacity**: every vehicle crossing is counted in its hour, against
//!   the road's capacity in its busier direction.
//!
//! `ShutCountyRoad` shuts the county road beyond the boundary for up to
//! three days (a crash, a flood or works outside the map). While it is shut
//! nothing is lost: orders, grain, leavers and relatives wait, and when it
//! reopens each goes once.
//!
//! Part 2 (Section 41) adds two more kinds of crossing:
//! - **livestock and fodder**: the flock's ewes and rams are bought in, and
//!   culls, barren ewes and fat lambs sold, by the livestock haulier's
//!   lorry to and from the livestock market; winter hay comes on the hay
//!   merchant's lorry. Each trip and load has a receipt. While the road is
//!   shut none can come: a purchase is refused, fat lambs, the September
//!   sale and the scanning contractor wait for it to open, and the flock
//!   eats the hay it has in store and then goes short.
//! - **visitors**: friends and relatives from the towns for the day, in
//!   their own module (`visitors.rs`), counted in and out here.

use crate::model::*;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{fmt_clock, TICKS_PER_DAY, TICKS_PER_HOUR};
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Tick};

/// The county road's capacity in its busier direction, vehicles an hour: a
/// 6.75 m single carriageway with side roads and frontage (DMRB TA 79/99,
/// table 2, UAP3).
pub const ROAD_CAPACITY_VPH: u32 = 1_110;
/// Crates the wholesaler's van carries a call (design call: a 3.5 t van with
/// about a tonne of payload, crates of about 40 kg).
pub const VAN_CRATES: u32 = 24;
/// A grain lorry's load: a 44 t articulated tipper carries about 29.5 t.
pub const LORRY_KG: i64 = 29_500;
/// Loads the grain merchant sends for in a day (design call).
pub const LORRIES_A_DAY: u32 = 2;
/// When the merchant's lorries come, on weekdays.
pub const COLLECT_AT: Tick = 8 * TICKS_PER_HOUR;
/// The longest the county road can be shut at once.
pub const MAX_SHUT_HOURS: u32 = 72;
/// How often a villager still waiting to move away after the road opens
/// (because they were out) tries again.
pub const LEAVE_RETRY: Tick = 15 * 60;
const RECEIPTS: usize = 400;
const LOG: usize = 12;

/// What a receipt is for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Freight {
    /// Goods in: a wholesale crate for a shop.
    #[default]
    Goods,
    /// Freight out: a load of grain for the merchant.
    Grain,
    /// Sheep on the livestock haulier's lorry, in or out (`amount` heads).
    Livestock,
    /// Hay from the hay merchant (`amount` kg).
    Fodder,
}
persist_unit_enum!(Freight { Goods = 0, Grain = 1, Livestock = 2, Fodder = 3 });

/// One consignment over the boundary.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Receipt {
    pub id: u32,
    pub freight: Freight,
    /// Units (goods) or kilograms (grain).
    pub amount: i64,
    pub what: String,
    pub from: String,
    pub to: String,
    /// Ordered (goods) or harvested (grain).
    pub ready_at: Tick,
    pub crossed_at: Tick,
    /// Put on the shelf (goods); sold (grain, when it crossed).
    pub received_at: Option<Tick>,
    pub vehicle: String,
    /// The order and the shipment that carried it (goods).
    pub order: Option<OrderId>,
    pub shipment: Option<ShipmentId>,
    /// Hours it waited because the county road was shut.
    pub held_hours: u32,
}
persist_struct!(Receipt {
    id,
    freight,
    amount,
    what,
    from,
    to,
    ready_at,
    crossed_at,
    received_at,
    vehicle,
    order,
    shipment,
    held_hours
});

/// Grain in a granary waiting for the merchant's lorry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Lot {
    pub farm: PlaceId,
    pub field: String,
    pub kg: i64,
    pub ready_at: Tick,
}
persist_struct!(Lot {
    farm,
    field,
    kg,
    ready_at
});

/// What has crossed the county road since the contract was switched on.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GatewayBook {
    /// Calls the wholesaler's van made, the crates and units it brought,
    /// and what the shops paid for them.
    pub calls: u32,
    pub crates_in: u32,
    pub units_in: i64,
    pub goods_p: i64,
    /// Calls it could not make (the road shut) and crates left for the
    /// next call (the van full).
    pub calls_missed: u32,
    pub crates_full: u32,
    /// Grain loads taken out, their weight and what they sold for.
    pub loads_out: u32,
    pub grain_kg_out: i64,
    pub grain_p: i64,
    pub households_in: u32,
    pub people_in: u32,
    pub leavers_out: u32,
    pub relatives_in: u32,
    /// Drives over the boundary, each way, and drives refused (shut).
    pub cars_in: u32,
    pub cars_out: u32,
    pub drives_refused: u32,
    pub buses_in: u32,
    pub buses_out: u32,
    /// Vans and lorries (each crossing counted).
    pub goods_vehicles: u32,
    /// Vehicles crossing in the current hour, each way.
    pub hour: u64,
    pub hour_in: u32,
    pub hour_out: u32,
    /// The busiest hour in one direction, and when it was.
    pub peak: u32,
    pub peak_hour: u64,
    pub shuts: u32,
    pub shut_ticks: Tick,
}
persist_struct!(GatewayBook {
    calls,
    crates_in,
    units_in,
    goods_p,
    calls_missed,
    crates_full,
    loads_out,
    grain_kg_out,
    grain_p,
    households_in,
    people_in,
    leavers_out,
    relatives_in,
    cars_in,
    cars_out,
    drives_refused,
    buses_in,
    buses_out,
    goods_vehicles,
    hour,
    hour_in,
    hour_out,
    peak,
    peak_hour,
    shuts,
    shut_ticks
});

/// Sheep and hay over the county road (Section 41). Kept apart from
/// [`GatewayBook`] and saved on a line of its own after the rest of the
/// gateway chunk, only once anything has crossed, so saves made before
/// Section 41 still load.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StockBook {
    /// Sheep the haulier brought in, and what the farms paid for them.
    pub sheep_in: u32,
    pub sheep_in_p: i64,
    /// Sheep the haulier took to market, and what the farms were paid.
    pub sheep_out: u32,
    pub sheep_out_p: i64,
    pub hay_kg_in: i64,
    pub hay_p: i64,
    /// The haulier's trips and the hay merchant's loads.
    pub sheep_trips: u32,
    pub hay_loads: u32,
}
persist_struct!(StockBook {
    sheep_in,
    sheep_in_p,
    sheep_out,
    sheep_out_p,
    hay_kg_in,
    hay_p,
    sheep_trips,
    hay_loads
});

/// The county road's contract. Off, with nothing recorded (no `gateway`
/// chunk), in every world made before this section.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Gateway {
    pub on: bool,
    /// Shut beyond the boundary since `shut_from`, until `shut_until`.
    pub shut_from: Tick,
    pub shut_until: Option<Tick>,
    /// Orders the van could not bring yet (the road shut), in ID order.
    pub held_orders: Vec<OrderId>,
    /// Villagers waiting to move away, and why.
    pub to_leave: Vec<(ResidentId, String)>,
    /// When those still waiting after the road opened try again.
    pub leave_retry: Option<Tick>,
    /// Households whose children wait for a relative from the towns.
    pub relatives: Vec<HouseholdId>,
    /// Grain waiting for the merchant, oldest first.
    pub lots: Vec<Lot>,
    /// The next time the merchant's lorries are due.
    pub collect_at: Option<Tick>,
    /// The van's current call and the crates it has left at it.
    pub van_call: Tick,
    pub van_crates: u32,
    pub next_receipt: u32,
    /// The latest receipts (at most `RECEIPTS`).
    pub receipts: Vec<Receipt>,
    pub book: GatewayBook,
    pub log: Vec<(Tick, String)>,
    /// Sheep and hay (saved apart: see [`StockBook`]).
    pub stock: StockBook,
}
persist_struct!(Gateway {
    on,
    shut_from,
    shut_until,
    held_orders,
    to_leave,
    leave_retry,
    relatives,
    lots,
    collect_at,
    van_call,
    van_crates,
    next_receipt,
    receipts,
    book,
    log
} rest_default);

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.gateway);
    e.nl();
    if w.gateway.stock != StockBook::default() {
        e.put(&w.gateway.stock);
        e.nl();
    }
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Gateway, DecodeError> {
    let mut d = Dec::new(s);
    let mut g: Gateway = d.get()?;
    if !d.at_end() {
        g.stock = d.get()?;
    }
    Ok(g)
}

pub(crate) fn wanted(w: &World) -> bool {
    w.gateway != Gateway::default()
}

fn day_start(day: u64) -> Tick {
    (day - 1) * TICKS_PER_DAY
}

/// "Tuesday 14:00".
pub fn when(t: Tick) -> String {
    let day = t / TICKS_PER_DAY + 1;
    format!("{} {}", crate::daily::weekday_name(day), fmt_clock(t))
}

impl World {
    /// `SetGateways`.
    pub(crate) fn cmd_set_gateways(&mut self, on: bool) -> Result<String, String> {
        if self.gateway.on == on {
            return Ok(if on {
                "the county road already keeps its books".into()
            } else {
                "the county road keeps no books".into()
            });
        }
        if !on && self.gateway.shut_until.is_some() {
            return Err("the county road is shut: open it first".into());
        }
        if !on && self.gateway_waiting() > 0 {
            return Err(
                "the county road still has things waiting to cross: let them go first".into(),
            );
        }
        if !on && self.visitors.on {
            return Err("visitors come over the county road: stop them first".into());
        }
        self.gateway.on = on;
        if on {
            self.gateway_log("the county road keeps its books: what crosses, when, and receipts for goods and grain".into());
            Ok("the county road keeps its books".into())
        } else {
            Ok("the county road keeps no books".into())
        }
    }

    /// `ShutCountyRoad`: shut for `hours` from now, or reopen now (0).
    pub(crate) fn cmd_shut_county_road(&mut self, hours: u32) -> Result<String, String> {
        if !self.gateway.on {
            return Err("the county road keeps no books (the gateway contract is off)".into());
        }
        if self.gateway_place().is_none() {
            return Err("there is no county road into the village".into());
        }
        if hours > MAX_SHUT_HOURS {
            return Err(format!(
                "the county road can be shut for at most {MAX_SHUT_HOURS} hours at a time"
            ));
        }
        if hours == 0 {
            if self.gateway.shut_until.is_none() {
                return Err("the county road is open".into());
            }
            self.road_reopen();
            return Ok("the county road is open again".into());
        }
        let until = self.tick + hours as Tick * TICKS_PER_HOUR;
        if self.gateway.shut_until.is_none() {
            self.gateway.shut_from = self.tick;
            self.gateway.book.shuts += 1;
        }
        self.gateway.shut_until = Some(until);
        self.schedule(until, Event::RoadOpen { at: until });
        let msg = format!(
            "the county road is shut beyond the boundary until {}: nothing can come in or go out by road",
            when(until)
        );
        self.gateway_log(msg.clone());
        self.log(msg.clone());
        Ok(msg)
    }

    /// Is the county road shut beyond the boundary now?
    pub fn road_shut(&self) -> bool {
        self.gateway.on && self.gateway.shut_until.is_some()
    }

    /// Why nothing can cross by road now, if it cannot.
    pub(crate) fn road_shut_why(&self) -> Option<String> {
        self.gateway
            .shut_until
            .filter(|_| self.gateway.on)
            .map(|u| {
                format!(
                    "the county road is shut beyond the boundary until {}",
                    when(u)
                )
            })
    }

    pub(crate) fn on_road_open(&mut self, at: Tick) {
        let retry = self.gateway.leave_retry == Some(at);
        if retry {
            self.gateway.leave_retry = None;
        }
        if self.gateway.shut_until == Some(at) {
            self.road_reopen();
        } else if retry {
            // Those still waiting to move away try again.
            self.leavers_set_off();
        }
    }

    /// Villagers waiting to move away set off over the open road. One who
    /// is out (on the way home, or in the towns) keeps waiting and tries
    /// again every quarter of an hour until they can.
    fn leavers_set_off(&mut self) {
        if self.road_shut() || self.gateway.to_leave.is_empty() {
            return;
        }
        let mut keep = Vec::new();
        for (rid, why) in std::mem::take(&mut self.gateway.to_leave) {
            if self.is_gone(rid) || self.life.is_leaving(rid) {
                continue;
            }
            let home_side = match self.resident(rid).state {
                ResState::At(here) => !self.is_region(here),
                _ => false,
            };
            if home_side {
                // If it cannot be done now for a lasting reason (children
                // who would be left alone), they stay, as any villager
                // whose move falls through.
                self.begin_leaving(rid, &why);
            } else {
                keep.push((rid, why));
            }
        }
        for k in keep {
            if !self.gateway.to_leave.iter().any(|x| x.0 == k.0) {
                self.gateway.to_leave.push(k);
            }
        }
        if !self.gateway.to_leave.is_empty() && self.gateway.leave_retry.is_none() {
            let t = self.tick + LEAVE_RETRY;
            self.gateway.leave_retry = Some(t);
            self.schedule(t, Event::RoadOpen { at: t });
        }
    }

    /// The county road opens again: what waited goes, once each.
    fn road_reopen(&mut self) {
        let Some(_) = self.gateway.shut_until.take() else {
            return;
        };
        self.gateway.book.shut_ticks += self.tick - self.gateway.shut_from;
        let hours = (self.tick - self.gateway.shut_from) / TICKS_PER_HOUR;
        let msg = format!("the county road is open again after {hours} hours");
        self.gateway_log(msg.clone());
        self.log(msg);
        // Those waiting to move away set off.
        self.leavers_set_off();
        // Children still with no adult: a relative comes now.
        for h in std::mem::take(&mut self.gateway.relatives) {
            let here = self.present_members(h);
            if !here.is_empty() && !here.iter().any(|m| is_adult(self.resident(*m).age)) {
                self.care_for_children(h);
            }
        }
    }

    /// Things waiting to cross the county road.
    pub fn gateway_waiting(&self) -> usize {
        let g = &self.gateway;
        g.held_orders.len() + g.to_leave.len() + g.relatives.len() + g.lots.len()
    }

    pub(crate) fn gateway_log(&mut self, msg: String) {
        let t = self.tick;
        self.gateway.log.push((t, msg));
        if self.gateway.log.len() > LOG {
            self.gateway.log.remove(0);
        }
    }

    /// A vehicle crosses the boundary now (`inward`: into the village).
    pub(crate) fn gateway_vehicle(&mut self, inward: bool) {
        if !self.gateway.on {
            return;
        }
        let hour = self.tick / TICKS_PER_HOUR;
        let b = &mut self.gateway.book;
        if b.hour != hour {
            b.hour = hour;
            b.hour_in = 0;
            b.hour_out = 0;
        }
        if inward {
            b.hour_in += 1;
        } else {
            b.hour_out += 1;
        }
        let busier = b.hour_in.max(b.hour_out);
        if busier > b.peak {
            b.peak = busier;
            b.peak_hour = hour;
        }
    }

    fn push_receipt(&mut self, mut r: Receipt) -> u32 {
        let id = self.gateway.next_receipt;
        self.gateway.next_receipt += 1;
        r.id = id;
        self.gateway.receipts.push(r);
        if self.gateway.receipts.len() > RECEIPTS {
            self.gateway.receipts.remove(0);
        }
        id
    }

    // ------------------------------------------------------------ goods in

    /// The wholesaler's van is due with order `oid`: true if it cannot
    /// bring it now (the road shut, or the van full), and the order waits
    /// for the next call (`next`).
    pub(crate) fn van_holds(&mut self, oid: OrderId, next: Tick) -> bool {
        if !self.gateway.on {
            return false;
        }
        let shut = self.road_shut();
        if self.gateway.van_call != self.tick {
            if shut {
                if self.gateway.van_call / TICKS_PER_DAY != self.tick / TICKS_PER_DAY {
                    self.gateway.book.calls_missed += 1;
                }
            } else {
                self.gateway.book.calls += 1;
                self.gateway_vehicle(true);
                self.gateway.book.goods_vehicles += 2;
                // The van goes back the way it came.
                self.gateway_vehicle(false);
            }
            self.gateway.van_call = self.tick;
            self.gateway.van_crates = 0;
        }
        let full = !shut && self.gateway.van_crates >= VAN_CRATES;
        if !shut && !full {
            self.gateway.van_crates += 1;
            if let Ok(i) = self.gateway.held_orders.binary_search(&oid) {
                self.gateway.held_orders.remove(i);
            }
            return false;
        }
        if full {
            self.gateway.book.crates_full += 1;
        }
        if let Err(i) = self.gateway.held_orders.binary_search(&oid) {
            self.gateway.held_orders.insert(i, oid);
        }
        self.finance.orders[oid.index()].due_at = next;
        self.schedule(next, Event::ConsignmentDue { order: oid });
        let why = if shut {
            self.road_shut_why().unwrap_or_default()
        } else {
            format!("the van was full ({VAN_CRATES} crates)")
        };
        // One line a call, however many crates wait.
        let tail = format!(
            " for the shops wait at the wholesaler for the van on {}: {why}",
            when(next)
        );
        let t = self.tick;
        if let Some(last) = self.gateway.log.last_mut() {
            if last.0 == t && last.1.ends_with(&tail) {
                let n: u32 = last
                    .1
                    .split(' ')
                    .next()
                    .and_then(|x| x.parse().ok())
                    .unwrap_or(1);
                last.1 = format!("{} crate(s){tail}", n + 1);
                return true;
            }
        }
        self.gateway_log(format!("1 crate(s){tail}"));
        true
    }

    /// The van left order `oid`'s crate at the county road as shipment
    /// `sid`: on the books, with a receipt.
    pub(crate) fn gateway_goods_in(
        &mut self,
        oid: OrderId,
        sid: ShipmentId,
        units: i64,
        cost: i64,
    ) {
        if !self.gateway.on {
            return;
        }
        let o = self.finance.orders[oid.index()].clone();
        let shop = self.shops[o.shop.index()].name.clone();
        let b = &mut self.gateway.book;
        b.crates_in += 1;
        b.units_in += units;
        b.goods_p += cost;
        let calls = b.calls;
        let held = self.held_hours(o.placed_at, o.due_at);
        self.push_receipt(Receipt {
            freight: Freight::Goods,
            amount: units,
            what: format!("{units} units of groceries"),
            from: "the regional wholesaler".into(),
            to: shop,
            ready_at: o.placed_at,
            crossed_at: self.tick,
            received_at: None,
            vehicle: format!("the wholesaler's van, call {calls}"),
            order: Some(oid),
            shipment: Some(sid),
            held_hours: held,
            ..Default::default()
        });
    }

    /// Hours an order was held by the shut road: the shut periods are not
    /// kept, so the waiting past the first call it was due at.
    fn held_hours(&self, placed: Tick, _due: Tick) -> u32 {
        // The first call after the order was placed: 06:00 two mornings on
        // (Sundays skipped), as `next_consignment` at the time.
        let mut day = placed / TICKS_PER_DAY + 2;
        if crate::daily::weekday(day) == 6 {
            day += 1;
        }
        let first = day_start(day) + 6 * TICKS_PER_HOUR;
        (self.tick.saturating_sub(first) / TICKS_PER_HOUR) as u32
    }

    /// Shipment `sid`'s crate is on the shop's shelf.
    pub(crate) fn gateway_received(&mut self, sid: ShipmentId) {
        if !self.gateway.on {
            return;
        }
        let t = self.tick;
        if let Some(r) = self
            .gateway
            .receipts
            .iter_mut()
            .rev()
            .find(|r| r.shipment == Some(sid))
        {
            r.received_at = Some(t);
        }
    }

    // ------------------------------------------------------------ grain out

    /// A harvest is in: it waits in the granary for the merchant.
    pub(crate) fn grain_ready(&mut self, farm: PlaceId, field: &str, kg: i64) {
        let t = self.tick;
        self.gateway.lots.push(Lot {
            farm,
            field: field.to_string(),
            kg,
            ready_at: t,
        });
        self.gateway_log(format!(
            "{:.1} t of wheat from {field} waits in the granary for the merchant's lorry",
            kg as f64 / 1000.0
        ));
        if self.gateway.collect_at.is_none() {
            let at = self.next_collection();
            self.gateway.collect_at = Some(at);
            self.schedule(at, Event::GrainCollect { at });
        }
    }

    /// The next weekday at `COLLECT_AT`, after now.
    fn next_collection(&self) -> Tick {
        let mut day = self.tick / TICKS_PER_DAY + 1;
        if self.tick >= day_start(day) + COLLECT_AT {
            day += 1;
        }
        while crate::daily::weekday(day) >= 5 {
            day += 1;
        }
        day_start(day) + COLLECT_AT
    }

    /// The merchant's lorries call: loads go if the road is open and a
    /// lorry can reach the farm.
    pub(crate) fn on_grain_collect(&mut self, at: Tick) {
        if self.gateway.collect_at != Some(at) {
            return;
        }
        self.gateway.collect_at = None;
        if self.gateway.lots.is_empty() {
            return;
        }
        if let Some(why) = self.road_shut_why() {
            self.gateway_log(format!("the merchant's lorries could not come: {why}"));
        } else {
            self.collect_loads();
        }
        if !self.gateway.lots.is_empty() {
            let next = self.next_collection();
            self.gateway.collect_at = Some(next);
            self.schedule(next, Event::GrainCollect { at: next });
        }
    }

    fn collect_loads(&mut self) {
        let Some(gw) = self.gateway_place() else {
            return;
        };
        let mut loads = 0;
        let mut unreachable: Vec<PlaceId> = Vec::new();
        let mut i = 0;
        while loads < LORRIES_A_DAY && i < self.gateway.lots.len() {
            let lot = self.gateway.lots[i].clone();
            if unreachable.contains(&lot.farm) {
                i += 1;
                continue;
            }
            if self.drive_route(gw, lot.farm).is_err() {
                let name = self.place(lot.farm).name.clone();
                self.gateway_log(format!(
                    "the merchant's lorry could not reach {name}: no open road from the county road"
                ));
                unreachable.push(lot.farm);
                i += 1;
                continue;
            }
            let kg = lot.kg.min(LORRY_KG);
            self.load_out(&lot, kg);
            loads += 1;
            if kg == lot.kg {
                self.gateway.lots.remove(i);
            } else {
                self.gateway.lots[i].kg -= kg;
            }
        }
    }

    /// One lorry load of grain sold and taken over the boundary.
    fn load_out(&mut self, lot: &Lot, kg: i64) {
        let reason = format!("collected by the merchant's lorry: {}", lot.field);
        self.store_add(lot.farm, -kg);
        self.transfer(
            Ledger::Grain,
            Account::Granary(lot.farm),
            Account::External,
            kg,
            &reason,
            None,
        );
        let mut pence = 0;
        if self.finance.enabled {
            if let Some(b) = self.business_at(lot.farm) {
                let to = self.business_account(b);
                pence = self.move_money(
                    Account::External,
                    to,
                    kg * crate::farm::PRICE_P_PER_T / 1000,
                    &format!("grain sold to the towns: {}", lot.field),
                    None,
                );
                self.finance.businesses[b.index()].week.takings_p += pence;
            }
        }
        self.gateway_vehicle(true);
        self.gateway_vehicle(false);
        let b = &mut self.gateway.book;
        b.loads_out += 1;
        b.grain_kg_out += kg;
        b.grain_p += pence;
        b.goods_vehicles += 2;
        let n = b.loads_out;
        let farm = self.place(lot.farm).name.clone();
        let held = (self.tick.saturating_sub(lot.ready_at) / TICKS_PER_HOUR) as u32;
        let t = self.tick;
        self.push_receipt(Receipt {
            freight: Freight::Grain,
            amount: kg,
            what: format!("{:.1} t of wheat from {}", kg as f64 / 1000.0, lot.field),
            from: farm,
            to: "the grain merchant in the towns".into(),
            ready_at: lot.ready_at,
            crossed_at: t,
            received_at: Some(t),
            vehicle: format!("the merchant's lorry, load {n}"),
            held_hours: held,
            ..Default::default()
        });
        self.gateway_log(format!(
            "the merchant's lorry took {:.1} t of wheat from {} for {}",
            kg as f64 / 1000.0,
            lot.field,
            self.pounds_of_day(pence)
        ));
    }

    // ------------------------------------------------------------ livestock

    /// The livestock haulier's lorry took `heads` sheep (`kg` live) in to
    /// a farm (`inward`) or out to market, for `pence`: on the books, with
    /// a receipt.
    pub(crate) fn gateway_sheep(
        &mut self,
        farm: PlaceId,
        inward: bool,
        heads: u32,
        kg: i64,
        pence: i64,
        what: &str,
    ) {
        if !self.gateway.on || heads == 0 {
            return;
        }
        self.gateway_vehicle(inward);
        self.gateway_vehicle(!inward);
        self.gateway.book.goods_vehicles += 2;
        let b = &mut self.gateway.stock;
        if inward {
            b.sheep_in += heads;
            b.sheep_in_p += pence;
        } else {
            b.sheep_out += heads;
            b.sheep_out_p += pence;
        }
        b.sheep_trips += 1;
        let n = b.sheep_trips;
        let farm_name = self.place(farm).name.clone();
        let (from, to) = if inward {
            ("the livestock market".to_string(), farm_name.clone())
        } else {
            (farm_name.clone(), "the livestock market".to_string())
        };
        let t = self.tick;
        self.push_receipt(Receipt {
            freight: Freight::Livestock,
            amount: heads as i64,
            what: format!("{what} ({:.0} kg live)", kg as f64 / 1000.0),
            from,
            to,
            ready_at: t,
            crossed_at: t,
            received_at: Some(t),
            vehicle: format!("the livestock haulier's lorry, trip {n}"),
            ..Default::default()
        });
        let money = self.pounds_of_day(pence);
        self.gateway_log(if inward {
            format!("the livestock haulier brought {what} to {farm_name} ({money})")
        } else {
            format!("the livestock haulier took {what} from {farm_name} to market ({money})")
        });
    }

    /// The hay merchant's lorry brought `kg` of hay to a farm for `pence`.
    pub(crate) fn gateway_hay(&mut self, farm: PlaceId, kg: i64, pence: i64) {
        if !self.gateway.on {
            return;
        }
        self.gateway_vehicle(true);
        self.gateway_vehicle(false);
        self.gateway.book.goods_vehicles += 2;
        let b = &mut self.gateway.stock;
        b.hay_kg_in += kg;
        b.hay_p += pence;
        b.hay_loads += 1;
        let n = b.hay_loads;
        let farm_name = self.place(farm).name.clone();
        let t = self.tick;
        self.push_receipt(Receipt {
            freight: Freight::Fodder,
            amount: kg,
            what: format!("{:.1} t of hay", kg as f64 / 1000.0),
            from: "the hay merchant".into(),
            to: farm_name,
            ready_at: t,
            crossed_at: t,
            received_at: Some(t),
            vehicle: format!("the hay merchant's lorry, load {n}"),
            ..Default::default()
        });
    }

    // ------------------------------------------------------------ people

    /// A household moved in over the county road.
    pub(crate) fn gateway_arrived(&mut self, h: HouseholdId, cars: usize) {
        if !self.gateway.on {
            return;
        }
        let n = self.households[h.index()].members.len() as u32;
        let b = &mut self.gateway.book;
        b.households_in += 1;
        b.people_in += n;
        b.cars_in += cars as u32;
        for _ in 0..cars {
            self.gateway_vehicle(true);
        }
    }

    /// `rid` would move away now: false if the road is shut and they wait
    /// at home until it opens.
    pub(crate) fn leaving_waits(&mut self, rid: ResidentId, reason: &str) -> bool {
        if !self.road_shut() {
            return false;
        }
        if !self.gateway.to_leave.iter().any(|x| x.0 == rid) {
            self.gateway.to_leave.push((rid, reason.to_string()));
            let note = format!(
                "waiting to move away ({reason}): {}",
                self.road_shut_why().unwrap_or_default()
            );
            let tick = self.tick;
            let r = &mut self.residents[rid.index()];
            r.last_note = note.clone();
            r.exception(tick, note);
        }
        true
    }

    /// A leaver reached the boundary: false if the road is open. If it is
    /// shut they turn back, go home and wait there to set off again when
    /// it opens (nobody stands at a closed road for days).
    pub(crate) fn boundary_holds(&mut self, rid: ResidentId) -> bool {
        let Some(why) = self.road_shut_why() else {
            return false;
        };
        let reason = self
            .resident(rid)
            .last_note
            .strip_prefix("leaving the village: ")
            .unwrap_or("a move away")
            .to_string();
        self.life.leaving.retain(|x| *x != rid);
        if !self.gateway.to_leave.iter().any(|x| x.0 == rid) {
            self.gateway.to_leave.push((rid, reason));
        }
        let tick = self.tick;
        let note =
            format!("turned back at the county boundary ({why}): waiting at home to move away");
        let home = self.resident(rid).home;
        let r = &mut self.residents[rid.index()];
        r.last_note = note.clone();
        r.exception(tick, note);
        let name = self.resident(rid).name.clone();
        self.gateway_log(format!(
            "{name} turned back at the boundary to wait at home"
        ));
        self.set_plan(
            rid,
            vec![Activity {
                depart_at: tick,
                dest: home,
                purpose: Purpose::Home,
                carry: vec![],
            }],
        );
        true
    }

    pub(crate) fn gateway_left(&mut self) {
        if self.gateway.on {
            self.gateway.book.leavers_out += 1;
        }
    }

    /// A relative would come from the towns for `h`'s children: false if
    /// the road is shut and they come when it opens.
    pub(crate) fn relative_waits(&mut self, h: HouseholdId) -> bool {
        if !self.road_shut() {
            return false;
        }
        if !self.gateway.relatives.contains(&h) {
            self.gateway.relatives.push(h);
            let why = self.road_shut_why().unwrap_or_default();
            self.gateway_log(format!(
                "a relative cannot come from the towns for {}: {why}",
                self.households[h.index()].name
            ));
        }
        true
    }

    /// A relative came over the county road.
    pub(crate) fn gateway_relative_in(&mut self) {
        if self.gateway.on {
            self.gateway.book.relatives_in += 1;
        }
    }

    /// A drive over the boundary set off (`inward`: from the towns).
    pub(crate) fn gateway_drive(&mut self, inward: bool) {
        if !self.gateway.on {
            return;
        }
        if inward {
            self.gateway.book.cars_in += 1;
        } else {
            self.gateway.book.cars_out += 1;
        }
        self.gateway_vehicle(inward);
    }

    /// A county bus crosses the boundary.
    pub(crate) fn gateway_bus(&mut self, inward: bool) {
        if !self.gateway.on {
            return;
        }
        if inward {
            self.gateway.book.buses_in += 1;
        } else {
            self.gateway.book.buses_out += 1;
        }
        self.gateway_vehicle(inward);
    }

    // ------------------------------------------------------------ telling

    /// The village panel's lines on the county road.
    pub fn gateway_lines(&self) -> Vec<String> {
        if !self.gateway.on {
            return vec![];
        }
        let g = &self.gateway;
        let b = &g.book;
        let mut v = vec![match g.shut_until {
            Some(u) => format!(
                "The county road: SHUT beyond the boundary until {} (since {}); waiting: {} crate(s) at the wholesaler, {:.1} t of grain, {} to move away, {} relative(s)",
                when(u),
                when(g.shut_from),
                g.held_orders.len(),
                g.lots.iter().map(|l| l.kg).sum::<i64>() as f64 / 1000.0,
                g.to_leave.len(),
                g.relatives.len()
            ),
            None => format!(
                "The county road: open to the towns; busiest hour {} vehicle(s) one way of {ROAD_CAPACITY_VPH}",
                b.peak
            ),
        }];
        v.push(format!(
            "In by road: {} crate(s) ({} units, {}) on {} van call(s); {} household(s) ({} people), {} relative(s)",
            b.crates_in,
            b.units_in,
            self.pounds_of_day(b.goods_p),
            b.calls,
            b.households_in,
            b.people_in,
            b.relatives_in
        ));
        v.push(format!(
            "Out by road: {} load(s) of grain ({:.1} t, {}); {} moved away; drives {} out, {} in ({} refused); buses {} in, {} out",
            b.loads_out,
            b.grain_kg_out as f64 / 1000.0,
            self.pounds_of_day(b.grain_p),
            b.leavers_out,
            b.cars_out,
            b.cars_in,
            b.drives_refused,
            b.buses_in,
            b.buses_out
        ));
        let st = &g.stock;
        if st.sheep_trips + st.hay_loads > 0 {
            v.push(format!(
                "Livestock by road: {} sheep in ({}), {} out to market ({}); {:.1} t of hay in ({})",
                st.sheep_in,
                self.pounds_of_day(st.sheep_in_p),
                st.sheep_out,
                self.pounds_of_day(st.sheep_out_p),
                st.hay_kg_in as f64 / 1000.0,
                self.pounds_of_day(st.hay_p)
            ));
        }
        if !g.lots.is_empty() && g.shut_until.is_none() {
            v.push(format!(
                "Grain waiting for the merchant: {:.1} t; lorries due {}",
                g.lots.iter().map(|l| l.kg).sum::<i64>() as f64 / 1000.0,
                g.collect_at
                    .map(when)
                    .unwrap_or_else(|| "when sent for".into())
            ));
        }
        if let Some((t, l)) = g.log.last() {
            v.push(format!("Latest at the county road ({}): {l}", when(*t)));
        }
        v
    }

    /// Broken rules: goods crossed twice, grain unaccounted for.
    pub(crate) fn gateway_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        if !self.gateway.on {
            return v;
        }
        let mut seen: Vec<OrderId> = Vec::new();
        for r in &self.gateway.receipts {
            if let Some(o) = r.order {
                if seen.contains(&o) {
                    v.push(format!("order {o} has two receipts"));
                }
                seen.push(o);
                if self.finance.orders[o.index()].shipment != r.shipment {
                    v.push(format!("order {o}'s receipt names another shipment"));
                }
            }
        }
        for o in &self.gateway.held_orders {
            if self.finance.orders[o.index()].shipment.is_some() {
                v.push(format!("order {o} is held but has crossed"));
            }
        }
        for l in &self.gateway.lots {
            if l.kg <= 0 {
                v.push(format!("an empty lot of grain from {}", l.field));
            }
        }
        if self.gateway.shut_until.is_none() && !self.gateway.relatives.is_empty() {
            v.push("relatives wait for the county road while it is open".into());
        }
        for (rid, _) in &self.gateway.to_leave {
            if self.is_gone(*rid) || self.life.is_leaving(*rid) {
                v.push(format!("{rid} waits to move away but has gone or is going"));
            }
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_van_brings_at_most_its_load_a_call() {
        let mut w = crate::gateway_report::start();
        assert!(!w.finance.orders.is_empty());
        let oid = OrderId(0);
        let next = w.tick + TICKS_PER_DAY;
        let calls = w.gateway.book.calls;
        for k in 0..VAN_CRATES {
            assert!(!w.van_holds(oid, next), "crate {k} left behind");
        }
        assert_eq!(
            w.gateway.book.calls,
            calls + 1,
            "one call, however many crates"
        );
        assert!(w.van_holds(oid, next), "a crate over the van's load came");
        assert_eq!(w.gateway.book.crates_full, 1);
        assert_eq!(w.gateway.held_orders, vec![oid]);
        assert_eq!(w.finance.orders[0].due_at, next);
        let last = &w.gateway.log.last().expect("logged").1;
        assert!(
            last.starts_with("1 crate(s)") && last.ends_with("the van was full (24 crates)"),
            "{last}"
        );
        // The next call takes it, and it is no longer held.
        let t = w.tick + 1;
        w.run_until(t);
        assert!(!w.van_holds(oid, next));
        assert!(w.gateway.held_orders.is_empty());
        assert_eq!(w.gateway.book.calls, calls + 2);
    }
}
