//! Businesses, regional orders, the parish account and household budgets
//! (SYS-09, village slice). Every amount is integer pence or whole goods units
//! and moves only through ledger transfers; these records hold the operating
//! state and the week's books that explanations are built from.

use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, persist_unit_enum, Tick};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum BusinessKind {
    Shop,
    Pub,
    Workshop,
    Carrier,
    /// A farm: sells its grain to the towns (SYS-12).
    Farm,
}
persist_unit_enum!(BusinessKind {
    Shop = 0,
    Pub = 1,
    Workshop = 2,
    Carrier = 3,
    Farm = 4
});

impl BusinessKind {
    pub fn label(self) -> &'static str {
        match self {
            BusinessKind::Shop => "shop",
            BusinessKind::Pub => "pub",
            BusinessKind::Workshop => "workshop",
            BusinessKind::Carrier => "carrier",
            BusinessKind::Farm => "farm",
        }
    }
}

/// One business's books for a week (Saturday to Friday payday).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct WeekBook {
    /// Sales, rounds, carriage or orders taken.
    pub takings_p: i64,
    /// Stock bought from the region (shops).
    pub stock_p: i64,
    /// Carriage paid to a carrier (shops).
    pub carriage_p: i64,
    pub wages_p: i64,
    /// Wages owed but not paid because the account ran short.
    pub wages_short_p: i64,
    pub rates_p: i64,
    pub drawings_p: i64,
    /// Money the owner put in.
    pub invested_p: i64,
    pub units_sold: i64,
    /// Customers who could not be served (closed, unstaffed, empty shelf).
    pub turned_away: u32,
}
persist_struct!(WeekBook {
    takings_p,
    stock_p,
    carriage_p,
    wages_p,
    wages_short_p,
    rates_p,
    drawings_p,
    invested_p,
    units_sold,
    turned_away
});

impl WeekBook {
    /// Profit before the owner's drawings.
    pub fn profit_p(&self) -> i64 {
        self.takings_p - self.stock_p - self.carriage_p - self.wages_p - self.rates_p
    }
}

/// Retail settings and history for a shop business.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Retail {
    /// Regional wholesale price per unit.
    pub wholesale_p: i64,
    /// Units sold (or wanted from an empty shelf) on each of the last
    /// seven days, newest last.
    pub daily_sales: Vec<i64>,
    /// Units sold so far today, and wanted from an empty shelf (Section
    /// 37): what the shop could have sold.
    pub sold_today: i64,
    /// Why the shop did or did not order last night.
    pub order_note: String,
    /// (day, new price, reason) for each price change.
    pub price_log: Vec<(u64, (i64, String))>,
}
persist_struct!(Retail {
    wholesale_p,
    daily_sales,
    sold_today,
    order_note,
    price_log
});

/// An operating entity, distinct from the building and unit it trades from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Business {
    pub id: BusinessId,
    pub name: String,
    pub kind: BusinessKind,
    /// The premises it trades from.
    pub place: PlaceId,
    /// For shops, the retail record whose till is the business account.
    pub shop: Option<ShopId>,
    /// For carriers, the handcart kept at the yard.
    pub cart: Option<CartId>,
    /// The proprietor's job. Its holder's household owns the business and
    /// takes the profit as drawings rather than a wage.
    pub proprietor: Option<JobId>,
    /// Account balance for businesses without a till.
    pub cash_p: i64,
    pub retail: Option<Retail>,
    pub week: WeekBook,
    pub last_week: WeekBook,
}
persist_struct!(Business {
    id,
    name,
    kind,
    place,
    shop,
    cart,
    proprietor,
    cash_p,
    retail,
    week,
    last_week
});

/// A crate of stock reserved with the regional wholesaler. It becomes a real
/// payload and shipment when the wholesaler's wagon leaves it at the county
/// road; until then it is not stock anywhere in the simulation.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Order {
    pub id: OrderId,
    pub shop: ShopId,
    pub units: i64,
    pub placed_at: Tick,
    /// When the wholesaler leaves it at the county road.
    pub due_at: Tick,
    /// The shipment created on arrival.
    pub shipment: Option<ShipmentId>,
    /// Units actually bought at handover (can be fewer if the till ran short).
    pub bought: i64,
    /// Called off at handover because the till could not pay.
    pub cancelled: bool,
    /// The carrier's cart that will fetch it, chosen when the order is
    /// placed: the least busy yard that can reach the county road.
    pub cart: Option<CartId>,
}
persist_struct!(Order {
    id,
    shop,
    units,
    placed_at,
    due_at,
    shipment,
    bought,
    cancelled,
    cart
});

impl Order {
    /// Still with the wholesaler: neither arrived nor called off.
    pub fn reserved(&self) -> bool {
        self.shipment.is_none() && !self.cancelled
    }
}

/// The parish council's books for a week.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ParishBook {
    pub rent_p: i64,
    pub council_tax_p: i64,
    pub rates_p: i64,
    pub grant_p: i64,
    pub school_wages_p: i64,
    pub upkeep_p: i64,
    /// Upkeep the parish could not afford this week.
    pub upkeep_short_p: i64,
    /// Rent and tax households could not pay this week.
    pub arrears_p: i64,
}
persist_struct!(ParishBook {
    rent_p,
    council_tax_p,
    rates_p,
    grant_p,
    school_wages_p,
    upkeep_p,
    upkeep_short_p,
    arrears_p
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parish {
    pub cash_p: i64,
    pub week: ParishBook,
    pub last_week: ParishBook,
}
persist_struct!(Parish {
    cash_p,
    week,
    last_week
});

/// A household's money for a week.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HouseBook {
    pub wages_p: i64,
    pub pension_p: i64,
    pub drawings_p: i64,
    pub rent_p: i64,
    pub council_tax_p: i64,
    pub food_p: i64,
    pub leisure_p: i64,
    /// Put into a business the household owns.
    pub invested_p: i64,
    /// State support when income falls short of essentials.
    pub support_p: i64,
}
persist_struct!(HouseBook {
    wages_p,
    pension_p,
    drawings_p,
    rent_p,
    council_tax_p,
    food_p,
    leisure_p,
    invested_p,
    support_p
});

impl HouseBook {
    pub fn income_p(&self) -> i64 {
        self.wages_p + self.pension_p + self.drawings_p + self.support_p
    }
    pub fn spent_p(&self) -> i64 {
        self.rent_p + self.council_tax_p + self.food_p + self.leisure_p
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Budget {
    pub week: HouseBook,
    pub last_week: HouseBook,
    /// Rent and council tax owed to the parish and not yet paid.
    pub arrears_p: i64,
    /// Money is tight: no pub, essentials only.
    pub cutting_back: bool,
}
persist_struct!(Budget {
    week,
    last_week,
    arrears_p,
    cutting_back
});

/// Time worked in one job by one person since the last payday.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Accrual {
    pub job: JobId,
    pub resident: ResidentId,
    pub ticks: u64,
}
persist_struct!(Accrual {
    job,
    resident,
    ticks
});

/// All SYS-09 operating state. Absent from saves that predate it (and from
/// the frozen G0 fixture, which keeps its scripted economy).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Finance {
    pub enabled: bool,
    pub businesses: Vec<Business>,
    pub orders: Vec<Order>,
    pub parish: Parish,
    /// Indexed by household id; grows as households arrive.
    pub budgets: Vec<Budget>,
    /// Who is on shift now, since when (sorted by resident).
    pub on_shift: Vec<(ResidentId, (JobId, Tick))>,
    pub accruals: Vec<Accrual>,
    /// Number of paydays run.
    pub paydays: u64,
}
persist_struct!(Finance {
    enabled,
    businesses,
    orders,
    parish,
    budgets,
    on_shift,
    accruals,
    paydays
});
