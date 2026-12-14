//! Double-entry ledger and retail premises.

use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Persist, Tick};

// ---------------------------------------------------------------- economy

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Shop {
    pub id: ShopId,
    pub name: String,
    pub place: PlaceId,
    pub unit: UnitId,
    pub service_access: AccessId,
    pub shelf_units: i64,
    pub till_p: i64,
    pub price_p: i64,
    pub opens: Tick,
    pub closes: Tick,
    pub sales_units: u64,
    pub unmet_visits: u64,
    pub last_unmet: Option<(u64, String)>,
}
persist_struct!(Shop {
    id,
    name,
    place,
    unit,
    service_access,
    shelf_units,
    till_p,
    price_p,
    opens,
    closes,
    sales_units,
    unmet_visits,
    last_unmet
});

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Account {
    External,
    Household(HouseholdId),
    ShopTill(ShopId),
    DepotStock,
    Payload(PayloadId),
    Shelf(ShopId),
    Pantry(HouseholdId),
    /// A non-retail business's own account (a shop's account is its till).
    Business(BusinessId),
    /// The parish council: the village's municipal ledger.
    Parish,
    /// A farm's grain store (kilograms, in the grain ledger), by the
    /// farmyard's place.
    Granary(PlaceId),
    /// A farm's flock (head of sheep, in the sheep ledger), by the
    /// farmyard's place.
    Fold(PlaceId),
    /// A farm's hay store (kilograms, in the hay ledger), by the farmyard's
    /// place.
    HayLoft(PlaceId),
    /// A second (or later) village's own parish council, by its number
    /// (the first village's council is `Parish`).
    Council(u16),
    /// Goods out on a market or fête stall (whole units, in the stock
    /// ledger), by the stall's number (T-26).
    Stall(u32),
}

impl Persist for Account {
    fn save(&self, e: &mut Enc) {
        match self {
            Account::External => e.tag("ext"),
            Account::Household(h) => {
                e.tag("hh");
                e.put(h)
            }
            Account::ShopTill(s) => {
                e.tag("till");
                e.put(s)
            }
            Account::DepotStock => e.tag("depot"),
            Account::Payload(p) => {
                e.tag("pay");
                e.put(p)
            }
            Account::Shelf(s) => {
                e.tag("shelf");
                e.put(s)
            }
            Account::Pantry(h) => {
                e.tag("pantry");
                e.put(h)
            }
            Account::Business(b) => {
                e.tag("biz");
                e.put(b)
            }
            Account::Parish => e.tag("parish"),
            Account::Granary(p) => {
                e.tag("granary");
                e.put(p)
            }
            Account::Fold(p) => {
                e.tag("fold");
                e.put(p)
            }
            Account::HayLoft(p) => {
                e.tag("hayloft");
                e.put(p)
            }
            Account::Council(n) => {
                e.tag("council");
                e.u32(*n as u32)
            }
            Account::Stall(n) => {
                e.tag("stall");
                e.u32(*n)
            }
        }
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.tag()? {
            "ext" => Account::External,
            "hh" => Account::Household(d.get()?),
            "till" => Account::ShopTill(d.get()?),
            "depot" => Account::DepotStock,
            "pay" => Account::Payload(d.get()?),
            "shelf" => Account::Shelf(d.get()?),
            "pantry" => Account::Pantry(d.get()?),
            "biz" => Account::Business(d.get()?),
            "parish" => Account::Parish,
            "granary" => Account::Granary(d.get()?),
            "fold" => Account::Fold(d.get()?),
            "hayloft" => Account::HayLoft(d.get()?),
            "council" => Account::Council(d.u32()? as u16),
            "stall" => Account::Stall(d.u32()?),
            t => return Err(DecodeError(format!("bad account `{t}`"))),
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ledger {
    /// Integer pence.
    Money,
    /// Whole goods units.
    Stock,
    /// Grain, kilograms (SYS-12).
    Grain,
    /// Sheep, head (SYS-12).
    Sheep,
    /// Hay, kilograms (SYS-12).
    Hay,
}
persist_unit_enum!(Ledger {
    Money = 0,
    Stock = 1,
    Grain = 2,
    Sheep = 3,
    Hay = 4
});

/// Double-entry transfer. Every change to money or stock is one of these.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LedgerEntry {
    pub tick: Tick,
    pub ledger: Ledger,
    pub from: Account,
    pub to: Account,
    pub amount: i64,
    pub reason: String,
    /// Persistent reference (e.g. a shipment) used for idempotence checks.
    pub reference: Option<ShipmentId>,
}
persist_struct!(LedgerEntry {
    tick,
    ledger,
    from,
    to,
    amount,
    reason,
    reference
});
