//! SYS-09 village economy: businesses with real staff, wages for time worked,
//! shop stock ordered from the regional wholesaler and fetched from the county
//! road by a real carter, rent and council tax to the parish, and weekly books
//! that explanations are built from.
//!
//! Every money or stock change goes through `move_money` / `transfer`, so the
//! ledger always replays to the balances. Amounts are provisional calibration
//! (see docs/sections/sys09_economy.md).

use crate::content;
use crate::daily::{weekday, weekday_name};
use crate::geo::Mode;
use crate::model::*;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{fmt_clock, time_of_day, TICKS_PER_DAY, TICKS_PER_HOUR};
use ec_sim_core::Tick;
use ec_sim_economy::finance::*;
use std::collections::BTreeMap;

pub const WHOLESALE_P: i64 = 400;
pub const OPENING_PRICE_P: i64 = 520;
/// Price bounds as a percentage of the wholesale price.
pub const PRICE_FLOOR_PCT: i64 = 115;
pub const PRICE_CEILING_PCT: i64 = 180;
/// The most a price moves at one weekly review, in percent.
pub const PRICE_STEP_UP_PCT: i64 = 3;
pub const PRICE_STEP_DOWN_PCT: i64 = 2;
/// A handcart carries one crate.
pub const CRATE_UNITS: i64 = 20;
/// Carriage a shop pays its carrier per crate.
pub const CARRIAGE_P: i64 = 800;

/// A stand-in carter's post, filled only while a yard's own carter is in
/// hospital (Section 37).
pub const RELIEF_CARTER: &str = "Relief carter";

/// A carter's post: the yard's own, or a relief.
pub fn is_carter(title: &str) -> bool {
    title == "Carter" || title == RELIEF_CARTER
}
/// Other regional carrying work the yard does per hour the carter works.
pub const HAULAGE_P_PER_HOUR: i64 = 900;
/// Joinery sold to the region per hour worked, net of timber.
pub const JOINERY_P_PER_HOUR: i64 = 1_400;
pub const PUB_ROUND_P: i64 = 450;
pub const COUNCIL_TAX_P: i64 = 2_800;
pub const BUSINESS_RATES_P: i64 = 1_500;
pub const PENSION_P: i64 = 23_000;
pub const ROAD_UPKEEP_P_PER_KM: i64 = 3_000;
/// A business keeps at least this much before paying the owner.
pub const FLOAT_MIN_P: i64 = 10_000;
/// The most an owner puts into a shop's till at once.
pub const FLOAT_MAX_P: i64 = 50_000;

const HOUR: Tick = TICKS_PER_HOUR;
const ECONOMY_TOD: Tick = 20 * HOUR;
const PAYDAY_TOD: Tick = 18 * HOUR;
const CONSIGNMENT_TOD: Tick = 6 * HOUR;
/// Friday (day 1 is a Monday).
const PAYDAY_WEEKDAY: u32 = 4;

/// "£12.34" for an amount in pence.
pub fn money(p: i64) -> String {
    let sign = if p < 0 { "-" } else { "" };
    let a = p.abs();
    format!("{sign}£{}.{:02}", a / 100, a % 100)
}

fn day_start(day: u64) -> Tick {
    (day - 1) * TICKS_PER_DAY
}

impl World {
    /// Turn the village economy on for a new world: nightly stock reviews and
    /// a Friday payday.
    pub(crate) fn start_economy(&mut self) {
        self.finance.enabled = true;
        self.schedule(day_start(1) + ECONOMY_TOD, Event::EconomyDay { day: 1 });
        let first_payday = 1 + (PAYDAY_WEEKDAY as u64 + 7 - weekday(1) as u64) % 7;
        self.schedule(
            day_start(first_payday) + PAYDAY_TOD,
            Event::Payday { day: first_payday },
        );
    }

    // ------------------------------------------------------------ accounts

    pub fn business(&self, b: BusinessId) -> &Business {
        &self.finance.businesses[b.index()]
    }

    pub fn business_at(&self, place: PlaceId) -> Option<BusinessId> {
        self.finance
            .businesses
            .iter()
            .find(|b| b.place == place)
            .map(|b| b.id)
    }

    /// Closed for good: its premises came down (Section 94).
    pub fn business_closed(&self, b: BusinessId) -> bool {
        self.place(self.business(b).place).kind == PlaceKind::Gone
    }

    pub fn business_of_shop(&self, s: ShopId) -> Option<BusinessId> {
        self.finance
            .businesses
            .iter()
            .find(|b| b.shop == Some(s))
            .map(|b| b.id)
    }

    /// The account a business trades through: a shop's till, otherwise its own.
    pub fn business_account(&self, b: BusinessId) -> Account {
        match self.business(b).shop {
            Some(s) => Account::ShopTill(s),
            None => Account::Business(b),
        }
    }

    /// Money held in an account. External is unbounded.
    pub fn balance(&self, a: Account) -> i64 {
        match a {
            Account::External => i64::MAX,
            Account::Household(h) => self.households[h.index()].cash_p,
            Account::ShopTill(s) => self.shops[s.index()].till_p,
            Account::Business(b) => self.business(b).cash_p + self.credit_p(b),
            Account::Parish => self.finance.parish.cash_p,
            Account::Council(n) => self.council_cash(n),
            _ => 0,
        }
    }

    fn adjust_money(&mut self, a: Account, delta: i64) {
        match a {
            Account::External => {}
            Account::Household(h) => self.households[h.index()].cash_p += delta,
            Account::ShopTill(s) => self.shops[s.index()].till_p += delta,
            Account::Business(b) => self.finance.businesses[b.index()].cash_p += delta,
            Account::Parish => self.finance.parish.cash_p += delta,
            Account::Council(n) => *self.council_cash_mut(n) += delta,
            other => panic!("{other:?} does not hold money"),
        }
    }

    /// Move money between accounts and record it. Pays at most what `from`
    /// holds; returns the amount actually paid.
    pub(crate) fn move_money(
        &mut self,
        from: Account,
        to: Account,
        want: i64,
        reason: &str,
        reference: Option<ShipmentId>,
    ) -> i64 {
        let paid = want.min(self.balance(from)).max(0);
        if paid > 0 {
            self.adjust_money(from, -paid);
            self.adjust_money(to, paid);
            self.transfer(Ledger::Money, from, to, paid, reason, reference);
        }
        paid
    }

    pub fn budget(&self, h: HouseholdId) -> Budget {
        self.finance
            .budgets
            .get(h.index())
            .cloned()
            .unwrap_or_default()
    }

    pub(crate) fn budget_mut(&mut self, h: HouseholdId) -> &mut Budget {
        let n = h.index() + 1;
        if self.finance.budgets.len() < n {
            self.finance.budgets.resize(n, Budget::default());
        }
        &mut self.finance.budgets[h.index()]
    }

    pub fn cutting_back(&self, h: HouseholdId) -> bool {
        self.finance.enabled
            && self
                .finance
                .budgets
                .get(h.index())
                .is_some_and(|b| b.cutting_back)
    }

    // ------------------------------------------------------------ staff

    /// Jobs at a workplace, by place.
    pub(crate) fn jobs_at(&self, place: PlaceId) -> Vec<JobId> {
        self.jobs_at
            .get_or_init(|| {
                let mut m: BTreeMap<PlaceId, Vec<JobId>> = BTreeMap::new();
                for j in &self.jobs {
                    m.entry(j.place).or_default().push(j.id);
                }
                std::sync::Arc::new(m)
            })
            .get(&place)
            .cloned()
            .unwrap_or_default()
    }

    /// Someone who works here is here now.
    pub fn staffed_now(&self, place: PlaceId) -> bool {
        self.jobs_at(place).iter().any(|j| {
            self.jobs[j.index()]
                .holder
                .is_some_and(|r| self.resident(r).state == ResState::At(place))
        })
    }

    /// A worker is due on shift at `place` at absolute tick `t`. Premises
    /// without any jobs (and worlds without the economy) are always staffed.
    pub fn staffed_at(&self, place: PlaceId, t: Tick) -> bool {
        if !self.finance.enabled {
            return true;
        }
        let jobs = self.jobs_at(place);
        if jobs.is_empty() {
            return true;
        }
        let wd = weekday(t / TICKS_PER_DAY + 1);
        let tod = time_of_day(t);
        jobs.iter().any(|j| {
            let j = &self.jobs[j.index()];
            // Someone in hospital or the ambulance service's care is not
            // coming in (the village knows; Section 37).
            // Nor is someone running the shop's market stall (Section 68).
            j.holder.is_some_and(|r| {
                !matches!(
                    self.resident(r).state,
                    ResState::Care { .. } | ResState::Patient { .. }
                ) && !self.on_stall_at(r, t)
            }) && j.days & (1 << wd) != 0
                && j.start_tod <= tod
                && tod < j.end_tod
        })
    }

    /// Start counting a worker's time when they reach their workplace.
    pub(crate) fn clock_on(&mut self, rid: ResidentId, place: PlaceId) {
        // A market stall's runner setting up, or back at the shop.
        self.stall_reached(rid, place);
        if !self.finance.enabled {
            return;
        }
        let Some(job) = self.resident(rid).job else {
            return;
        };
        if self.jobs[job.index()].place != self.site_for(rid, place) {
            return;
        }
        let t = self.tick;
        let v = &mut self.finance.on_shift;
        if let Err(i) = v.binary_search_by_key(&rid, |e| e.0) {
            v.insert(i, (rid, (job, t)));
        }
        // A carter reaching the yard: crates waiting at the county road for
        // this yard's cart can go now. Carters arrive at slightly different
        // times, so a morning's dispatches spread out instead of all
        // checking at once.
        if let Some(cart) = self.business_at(place).and_then(|b| self.business(b).cart) {
            let waiting: Vec<ShipmentId> = self
                .shipments
                .iter()
                .filter(|s| {
                    s.cart == cart
                        && s.phase == Phase::Scheduled
                        && !s.on_hold
                        && s.depot != place
                        && t >= s.dispatch_at
                })
                .map(|s| s.id)
                .collect();
            for sid in waiting {
                self.schedule(t, Event::ShipmentDue { shipment: sid });
            }
        }
    }

    /// Stop counting when they leave it: the time inside today's shift is
    /// owed at the next payday.
    pub(crate) fn clock_off(&mut self, rid: ResidentId, place: PlaceId) {
        // A market stall's runner setting off with the stock, or packing up.
        self.stall_left(rid, place);
        if !self.finance.enabled {
            return;
        }
        let v = &mut self.finance.on_shift;
        let Ok(i) = v.binary_search_by_key(&rid, |e| e.0) else {
            return;
        };
        let (job, since) = v[i].1;
        let site = self.site_for(rid, place);
        let j = &self.jobs[job.index()];
        if j.place != site {
            return;
        }
        self.finance.on_shift.remove(i);
        let day = since / TICKS_PER_DAY + 1;
        if j.days & (1 << weekday(day)) == 0 {
            return; // came in on a day off: unpaid
        }
        let (ws, we) = (day_start(day) + j.start_tod, day_start(day) + j.end_tod);
        let worked = self.tick.min(we).saturating_sub(since.max(ws));
        if worked == 0 {
            return;
        }
        let acc = &mut self.finance.accruals;
        match acc.binary_search_by_key(&(job, rid), |a| (a.job, a.resident)) {
            Ok(k) => acc[k].ticks += worked,
            Err(k) => acc.insert(
                k,
                Accrual {
                    job,
                    resident: rid,
                    ticks: worked,
                },
            ),
        }
    }

    // ------------------------------------------------------------ businesses

    /// Open a business for a newly built workplace. Shops trade through the
    /// retail record already created; carriers get a handcart at the yard.
    pub(crate) fn open_business(
        &mut self,
        place: PlaceId,
        kind: BusinessKind,
        shop: Option<ShopId>,
        proprietor: Option<JobId>,
    ) -> BusinessId {
        let id = BusinessId(self.finance.businesses.len() as u32);
        let name = self.place(place).name.clone();
        let cart = (kind == BusinessKind::Carrier).then(|| {
            let cid = CartId(self.carts.len() as u32);
            let node = self.place(place).node;
            self.carts.push(Cart {
                id: cid,
                name: format!("{name} handcart"),
                depot: place,
                node,
                leg: None,
                operator: None,
                shipment: None,
                seq: 0,
            });
            cid
        });
        let retail = shop.map(|_| Retail {
            wholesale_p: WHOLESALE_P,
            ..Default::default()
        });
        self.finance.businesses.push(Business {
            id,
            name,
            kind,
            place,
            shop,
            cart,
            proprietor,
            cash_p: 0,
            retail,
            week: WeekBook::default(),
            last_week: WeekBook::default(),
        });
        id
    }

    /// The household that owns a business: its proprietor's.
    pub fn owner_of(&self, b: BusinessId) -> Option<HouseholdId> {
        let j = self.business(b).proprietor?;
        let r = self.jobs[j.index()].holder?;
        Some(self.resident(r).household)
    }

    /// The account that pays a job's wages: its business, or the parish
    /// council of its village for public services such as the school.
    pub fn employer_account(&self, job: JobId) -> Account {
        let place = self.jobs[job.index()].place;
        match self.business_at(place) {
            Some(b) => self.business_account(b),
            None if self.is_regional_job(job) => Account::External,
            // A castle's staff: the council that pays for the castle.
            None => self
                .landmark_payer(place)
                .unwrap_or_else(|| self.council_of_place(place)),
        }
    }

    /// A full week of a job's shifts at its wage.
    pub fn weekly_wage_p(&self, job: JobId) -> i64 {
        let j = &self.jobs[job.index()];
        let hours = j.end_tod.saturating_sub(j.start_tod) as i64 * j.days.count_ones() as i64;
        hours * content::wage_rate_p(&j.title) / HOUR as i64
    }

    /// Money a business keeps back from wages: a shop's next restock (a
    /// farm's next sowing).
    fn wage_reserve(&self, b: BusinessId) -> i64 {
        match self.business(b).kind {
            BusinessKind::Farm => self.sowing_bill_p(self.business(b).place),
            _ => self.restock_cost(b).min(FLOAT_MAX_P),
        }
    }

    /// What a business may overdraw at the bank: a farm runs on its
    /// overdraft between harvests (SYS-12).
    pub fn credit_p(&self, b: BusinessId) -> i64 {
        match self.business(b).kind {
            BusinessKind::Farm => crate::farm::OVERDRAFT_P,
            _ => 0,
        }
    }

    /// Is this vacancy open? Proprietors' and public jobs always are; a
    /// business hires an employee only with two weeks of their wages in hand
    /// beyond its stock money.
    pub fn hiring(&self, job: JobId) -> bool {
        let j = &self.jobs[job.index()];
        // Nobody works where the building has come down (Section 94).
        if self.place(j.place).kind == PlaceKind::Gone {
            return false;
        }
        if j.title == RELIEF_CARTER {
            // Only while the yard's own carter is away; the owner pays a
            // relief from their own savings where the yard cannot.
            if !self.relief_needed(j.place) {
                return false;
            }
            if !self.finance.enabled {
                return true;
            }
            return self.business_at(j.place).is_some_and(|b| {
                let free = self.balance(self.business_account(b)) - self.wage_reserve(b);
                free + self.owner_spare(b) >= 2 * self.weekly_wage_p(job)
            });
        }
        if !self.finance.enabled || self.is_proprietor_job(job) {
            return true;
        }
        match self.business_at(self.jobs[job.index()].place) {
            None => true,
            Some(b) => {
                let free = self.balance(self.business_account(b)) - self.wage_reserve(b);
                free >= 2 * self.weekly_wage_p(job)
            }
        }
    }

    pub fn is_proprietor_job(&self, job: JobId) -> bool {
        self.business_at(self.jobs[job.index()].place)
            .is_some_and(|b| self.business(b).proprietor == Some(job))
    }

    // ------------------------------------------------------------ trade

    /// A retail sale has happened: keep the books.
    pub(crate) fn book_sale(&mut self, s: ShopId, h: HouseholdId, qty: i64, price: i64) {
        if !self.finance.enabled {
            return;
        }
        if let Some(b) = self.business_of_shop(s) {
            let biz = &mut self.finance.businesses[b.index()];
            biz.week.takings_p += price;
            biz.week.units_sold += qty;
            if let Some(r) = biz.retail.as_mut() {
                r.sold_today += qty;
            }
        }
        self.budget_mut(h).week.food_p += price;
    }

    /// Someone wanted `qty` units from an empty shelf: the shop counts what
    /// it could have sold, so its next order is not cut to what it had
    /// (Section 37: a shop selling out by mid-afternoon every other day
    /// kept ordering only what it had sold).
    pub(crate) fn book_wanted(&mut self, s: ShopId, qty: i64) {
        if !self.finance.enabled || qty <= 0 {
            return;
        }
        if let Some(b) = self.business_of_shop(s) {
            if let Some(r) = self.finance.businesses[b.index()].retail.as_mut() {
                r.sold_today += qty;
            }
        }
    }

    pub(crate) fn book_turned_away(&mut self, place: PlaceId) {
        if let Some(b) = self.business_at(place) {
            self.finance.businesses[b.index()].week.turned_away += 1;
        }
    }

    /// A visitor at the pub buys a round if someone is behind the bar and the
    /// household can spare it. Returns a note when they could not.
    pub(crate) fn pub_round(&mut self, rid: ResidentId, place: PlaceId) -> Option<String> {
        if !self.finance.enabled {
            return None;
        }
        let b = self.business_at(place)?;
        let name = self.business(b).name.clone();
        if !self.staffed_now(place) {
            self.book_turned_away(place);
            return Some(format!("no one behind the bar at {name}"));
        }
        let h = self.resident(rid).household;
        if self.cutting_back(h) {
            return Some("kept to a glass of water: money is tight".into());
        }
        let to = self.business_account(b);
        let paid = if self.balance(Account::Household(h)) >= PUB_ROUND_P {
            self.move_money(Account::Household(h), to, PUB_ROUND_P, "pub round", None)
        } else {
            0
        };
        if paid == 0 {
            return Some("could not afford a drink".into());
        }
        self.finance.businesses[b.index()].week.takings_p += paid;
        self.budget_mut(h).week.leisure_p += paid;
        None
    }

    /// Why a shop's shelf is empty, as a cause the player can act on.
    pub fn shortage_reason(&self, s: ShopId) -> String {
        if let Some(sh) = self
            .shipments
            .iter()
            .find(|sh| sh.shop == s && sh.committed_at.is_none() && sh.blocked.is_some())
        {
            return format!(
                "the delivery is held: {}",
                sh.blocked.as_deref().unwrap_or("")
            );
        }
        if let Some(sh) = self
            .shipments
            .iter()
            .find(|sh| sh.shop == s && sh.committed_at.is_none())
        {
            return format!("a delivery is on its way ({})", sh.phase.label());
        }
        if let Some(o) = self
            .finance
            .orders
            .iter()
            .find(|o| o.shop == s && o.reserved())
        {
            return format!(
                "a crate is due from the wholesaler {} {}",
                weekday_name(o.due_at / TICKS_PER_DAY + 1),
                fmt_clock(o.due_at)
            );
        }
        match self
            .business_of_shop(s)
            .and_then(|b| self.business(b).retail.as_ref())
        {
            Some(r) if !r.order_note.is_empty() => r.order_note.clone(),
            _ => "no stock has been ordered yet".into(),
        }
    }

    /// Units for a shop: (on the shelf, on the way, reserved with the wholesaler).
    pub fn stock_position(&self, s: ShopId) -> (i64, i64, i64) {
        let shelf = self.shops[s.index()].shelf_units;
        let moving = self
            .shipments
            .iter()
            .filter(|sh| sh.shop == s && sh.committed_at.is_none())
            .map(|sh| self.payloads[sh.payload.index()].units)
            .sum();
        let reserved = self
            .finance
            .orders
            .iter()
            .filter(|o| o.shop == s && o.reserved())
            .map(|o| o.units)
            .sum();
        (shelf, moving, reserved)
    }

    /// Every carrier's yard and its cart, in business order.
    fn yards(&self) -> Vec<(BusinessId, CartId)> {
        self.finance
            .businesses
            .iter()
            .filter(|b| b.kind == BusinessKind::Carrier)
            .filter(|b| self.place(b.place).kind != PlaceKind::Gone)
            .filter_map(|b| b.cart.map(|c| (b.id, c)))
            .collect()
    }

    /// Work each cart has on: crates out or waiting, and crates already
    /// ordered for it. One pass each, not one per yard.
    fn cart_load(&self) -> Vec<usize> {
        let mut load = vec![0usize; self.carts.len()];
        for s in self.shipments.iter().filter(|s| s.phase != Phase::Done) {
            load[s.cart.index()] += 1;
        }
        for o in self.finance.orders.iter().filter(|o| o.reserved()) {
            if let Some(c) = o.cart {
                load[c.index()] += 1;
            }
        }
        load
    }

    fn carrier_of_cart(&self, cart: CartId) -> Option<BusinessId> {
        self.finance
            .businesses
            .iter()
            .find(|b| b.cart == Some(cart))
            .map(|b| b.id)
    }

    /// Not in hospital, an ambulance's care or gone: able to come to work.
    fn fit_for_work(&self, r: ResidentId) -> bool {
        !matches!(
            self.residents[r.index()].state,
            ResState::Care { .. } | ResState::Patient { .. } | ResState::Gone
        )
    }

    /// Can a carter at yard `place` work: a carter's post (its own or a
    /// relief) is filled and its holder is not in hospital or an
    /// ambulance's care?
    fn yard_has_fit_carter(&self, place: PlaceId) -> bool {
        self.jobs
            .iter()
            .filter(|j| j.place == place && is_carter(&j.title))
            .filter_map(|j| j.holder)
            .any(|r| self.fit_for_work(r))
    }

    /// The yard's own carter's post is filled but nobody holding it can
    /// work (in hospital, or in an ambulance's care): a relief carter is
    /// wanted.
    pub(crate) fn relief_needed(&self, yard: PlaceId) -> bool {
        let mut own = self
            .jobs
            .iter()
            .filter(|j| j.place == yard && j.title == "Carter")
            .peekable();
        own.peek().is_some() && own.all(|j| j.holder.is_some_and(|r| !self.fit_for_work(r)))
    }

    /// Crates wait at the county road and the yard's own carter is in
    /// hospital, with no other yard to take them: a relief carter's post
    /// opens at the yard, on the carter's hours, for someone looking for
    /// work to take at their next day's planning (Section 37: a hamlet's
    /// only carter was in hospital for eleven days and both shops ran out).
    /// The post is opened once; afterwards it is only filled while the
    /// carter is away (`hiring`) and given up when they are back
    /// (`end_relief`).
    pub(crate) fn open_relief_carter(&mut self, yard: PlaceId) {
        if !self.relief_needed(yard)
            || self
                .jobs
                .iter()
                .any(|j| j.place == yard && j.title == RELIEF_CARTER)
        {
            return;
        }
        let Some(own) = self
            .jobs
            .iter()
            .find(|j| j.place == yard && j.title == "Carter")
            .cloned()
        else {
            return;
        };
        let id = JobId(self.jobs.len() as u32);
        self.jobs.push(Job {
            id,
            place: yard,
            title: RELIEF_CARTER.to_string(),
            holder: None,
            start_tod: own.start_tod,
            end_tod: own.end_tod,
            days: own.days,
        });
        let name = self.place(yard).name.clone();
        self.log(format!(
            "{id} a relief carter's post opened at {name}: its carter is in hospital"
        ));
    }

    /// The carter is back: a relief carter gives up the post and looks for
    /// work again, unless they are out with the cart. Their hours so far
    /// are paid on payday as usual.
    pub(crate) fn end_relief(&mut self, r: ResidentId) {
        let Some(job) = self.resident(r).job else {
            return;
        };
        let j = &self.jobs[job.index()];
        if j.title != RELIEF_CARTER || j.holder != Some(r) || self.relief_needed(j.place) {
            return;
        }
        if self
            .shipments
            .iter()
            .any(|s| s.carter == Some(r) && !matches!(s.phase, Phase::Done | Phase::Scheduled))
        {
            return;
        }
        self.jobs[job.index()].holder = None;
        let at = self.place(self.jobs[job.index()].place).name.clone();
        if let Ok(i) = self.finance.on_shift.binary_search_by_key(&r, |e| e.0) {
            self.finance.on_shift.remove(i);
        }
        let t = self.tick;
        let res = &mut self.residents[r.index()];
        res.job = None;
        res.seeking_work = true;
        let note = format!("relief work at {at} ended: the carter is back");
        res.exception(t, note.clone());
        res.last_note = note;
    }

    /// A crate waiting at the county road for a yard whose carter is in
    /// hospital, or whose carter's post is empty, goes to the least busy
    /// other yard with a carter who can work and a cart route to the crate
    /// and the shop. The first carrier passes the carriage on (Section 37:
    /// two shops' crates sat at the county road for a week while the other
    /// yard's carter had half of each day free).
    pub(crate) fn carrier_hand_over(&mut self, sid: ShipmentId) -> bool {
        let from_cart = self.shipments[sid.index()].cart;
        let home = self.carts[from_cart.index()].depot;
        if self.yard_has_fit_carter(home) {
            return false;
        }
        let Some(from_biz) = self.carrier_of_cart(from_cart) else {
            return false;
        };
        let (gw, shop) = (self.depot_node(sid), self.shop_service_node(sid));
        let load = self.cart_load();
        let to = self
            .yards()
            .into_iter()
            .filter(|(_, c)| *c != from_cart)
            .filter(|(_, c)| {
                let depot = self.carts[c.index()].depot;
                let yard = self.places[depot.index()].node;
                self.yard_has_fit_carter(depot)
                    && self.graph.route(yard, gw, crate::geo::Mode::Cart).is_ok()
                    && self.graph.route(gw, shop, crate::geo::Mode::Cart).is_ok()
            })
            .min_by_key(|(b, c)| (load[c.index()], *b));
        let Some((to_biz, to_cart)) = to else {
            return false;
        };
        let why = if self
            .jobs
            .iter()
            .any(|j| j.place == home && j.title == "Carter" && j.holder.is_some())
        {
            "its carter is in hospital"
        } else {
            "it has no carter"
        };
        let (a, b) = (
            self.business_account(from_biz),
            self.business_account(to_biz),
        );
        let paid = self.move_money(a, b, CARRIAGE_P, "carriage passed on", Some(sid));
        self.finance.businesses[from_biz.index()].week.takings_p -= paid;
        self.finance.businesses[to_biz.index()].week.takings_p += paid;
        self.shipments[sid.index()].cart = to_cart;
        let msg = format!(
            "Handed from {} to {} ({why})",
            self.place(home).name,
            self.place(self.carts[to_cart.index()].depot).name
        );
        self.note(sid, msg);
        true
    }

    /// Fallback for an order with no cart chosen: the least busy yard.
    fn pick_carrier(&self) -> Option<(BusinessId, CartId)> {
        let load = self.cart_load();
        self.yards()
            .into_iter()
            .min_by_key(|(b, c)| (load[c.index()], *b))
    }

    /// Next time the wholesaler's wagon calls at the county road (06:00,
    /// Monday to Saturday).
    pub(crate) fn next_consignment(&self) -> Tick {
        let mut day = self.tick / TICKS_PER_DAY + 2;
        if weekday(day) == 6 {
            day += 1;
        }
        day_start(day) + CONSIGNMENT_TOD
    }

    /// Nightly round: roll the shops' sales history and reorder stock.
    pub(crate) fn on_economy_day(&mut self, day: u64) {
        self.schedule(
            day_start(day + 1) + ECONOMY_TOD,
            Event::EconomyDay { day: day + 1 },
        );
        let shops: Vec<BusinessId> = self
            .finance
            .businesses
            .iter()
            .filter(|b| b.retail.is_some() && self.place(b.place).kind != PlaceKind::Gone)
            .map(|b| b.id)
            .collect();
        // Shared by every shop tonight: the yards, the work each cart has on
        // (updated as crates are ordered), and what the county road
        // connects to.
        let yards = self.yards();
        let mut load = self.cart_load();
        let reach = self
            .gateway_place()
            .map(|g| (g, self.graph.connected_from(self.place(g).node, Mode::Cart)));
        for b in shops {
            {
                let r = self.finance.businesses[b.index()].retail.as_mut().unwrap();
                let sold = std::mem::take(&mut r.sold_today);
                r.daily_sales.push(sold);
                if r.daily_sales.len() > 7 {
                    r.daily_sales.remove(0);
                }
            }
            self.owner_tops_up(b);
            let note = self.review_stock(b, &yards, &mut load, reach.as_ref());
            self.finance.businesses[b.index()]
                .retail
                .as_mut()
                .unwrap()
                .order_note = note;
        }
        self.update_hardship();
    }

    /// What a shop would spend on a full restock tonight.
    fn restock_cost(&self, b: BusinessId) -> i64 {
        let Some(r) = self.business(b).retail.as_ref() else {
            return 0;
        };
        let days = r.daily_sales.len().max(1) as i64;
        let daily = ((r.daily_sales.iter().sum::<i64>() + days - 1) / days).max(5);
        let want = 3 * daily + daily / 2;
        let crates = (want + CRATE_UNITS - 1) / CRATE_UNITS;
        want * r.wholesale_p + crates * CARRIAGE_P
    }

    /// A shop's owner puts money in when the till cannot pay for a proper
    /// restock, as far as the household can spare above two weeks of
    /// essentials. Returns the amount invested.
    fn owner_tops_up(&mut self, b: BusinessId) -> i64 {
        let acct = self.business_account(b);
        let need = self.restock_cost(b).min(FLOAT_MAX_P) - self.balance(acct);
        self.owner_puts_in(b, need)
    }

    /// What the owner of `b` can spare above two weeks of essentials.
    pub(crate) fn owner_spare(&self, b: BusinessId) -> i64 {
        self.owner_of(b).map_or(0, |o| {
            (self.households[o.index()].cash_p - 2 * self.essentials_p(o)).max(0)
        })
    }

    /// The owner of `b` puts up to `need` into the business, as far as
    /// their household can spare. Returns the amount invested.
    pub(crate) fn owner_puts_in(&mut self, b: BusinessId, need: i64) -> i64 {
        let Some(owner) = self.owner_of(b) else {
            return 0;
        };
        let acct = self.business_account(b);
        let amount = need.min(self.owner_spare(b));
        if amount <= 0 {
            return 0;
        }
        let paid = self.move_money(
            Account::Household(owner),
            acct,
            amount,
            "owner's investment",
            None,
        );
        self.budget_mut(owner).week.invested_p += paid;
        self.finance.businesses[b.index()].week.invested_p += paid;
        paid
    }

    /// Decide whether a shop orders tonight. Returns what it did and why.
    fn review_stock(
        &mut self,
        b: BusinessId,
        yards: &[(BusinessId, CartId)],
        load: &mut [usize],
        reach: Option<&(PlaceId, Vec<bool>)>,
    ) -> String {
        let s = self.business(b).shop.expect("retail business");
        let r = self.business(b).retail.clone().unwrap();
        let days = r.daily_sales.len().max(1) as i64;
        let avg = (r.daily_sales.iter().sum::<i64>() + days - 1) / days;
        let daily = avg.max(5);
        let (shelf, moving, reserved) = self.stock_position(s);
        let position = shelf + moving + reserved;
        if position >= 2 * daily {
            return format!(
                "stock is enough for now: {shelf} on the shelf, {} coming",
                moving + reserved
            );
        }
        let want = 3 * daily + daily / 2 - position;
        if yards.is_empty() {
            return "no carrier's yard: nobody can fetch stock from the county road. Build a Carrier's yard.".into();
        }
        let Some((_, reach)) = reach else {
            return "no road to the wider region".into();
        };
        // A route that is only closed for now still gets an order: the crate
        // waits at the county road and the shortage says why. Cart ways run
        // both ways, so one sweep from the county road answers both legs.
        let svc = self.access(self.shops[s.index()].service_access).node;
        if !reach[svc.index()] {
            return "no cart route from the county road to the shop's goods-in: nothing can be delivered".into();
        }
        // Only yards with a cart way to the county road can fetch.
        let usable: Vec<CartId> = yards
            .iter()
            .map(|(_, c)| *c)
            .filter(|c| reach[self.place(self.carts[c.index()].depot).node.index()])
            .collect();
        if usable.is_empty() {
            return "no cart route from any carrier's yard to the county road: nothing can be delivered".into();
        }
        let committed: i64 = self
            .finance
            .orders
            .iter()
            .filter(|o| o.shop == s && o.reserved())
            .map(|o| o.units * r.wholesale_p + CARRIAGE_P)
            .sum();
        let mut free = self.shops[s.index()].till_p - committed;
        let mut left = want;
        let mut placed = 0;
        let due = self.next_consignment();
        while left > 0 {
            let units = left
                .min(CRATE_UNITS)
                .min((free - CARRIAGE_P) / r.wholesale_p);
            if units < 1 {
                break;
            }
            // Each crate goes to the least busy yard that can reach it.
            let cart = *usable
                .iter()
                .min_by_key(|c| (load[c.index()], **c))
                .expect("usable yards");
            load[cart.index()] += 1;
            let id = OrderId(self.finance.orders.len() as u32);
            self.finance.orders.push(Order {
                id,
                shop: s,
                units,
                placed_at: self.tick,
                due_at: due,
                shipment: None,
                bought: 0,
                cancelled: false,
                cart: Some(cart),
            });
            self.schedule(due, Event::ConsignmentDue { order: id });
            free -= units * r.wholesale_p + CARRIAGE_P;
            left -= units;
            placed += units;
        }
        let when = format!(
            "{} {}",
            weekday_name(due / TICKS_PER_DAY + 1),
            fmt_clock(due)
        );
        if placed == 0 {
            format!(
                "could not afford to restock: {} in the till, a crate costs {}",
                self.money_of_day(self.shops[s.index()].till_p.max(0)),
                self.money_of_day(CRATE_UNITS.min(want) * r.wholesale_p + CARRIAGE_P)
            )
        } else if left > 0 {
            format!("ordered {placed} of the {want} units it wanted (all the till could pay), due at the county road {when}")
        } else {
            format!("ordered {placed} units, due at the county road {when}")
        }
    }

    /// The wholesaler leaves a crate at the county road and is paid; the
    /// shop's carrier is sent to fetch it.
    pub(crate) fn on_consignment_due(&mut self, oid: OrderId) {
        let o = self.finance.orders[oid.index()].clone();
        if !o.reserved() {
            return;
        }
        let s = o.shop;
        let chosen = match o.cart {
            Some(c) => self.carrier_of_cart(c).map(|b| (b, c)),
            None => self.pick_carrier(),
        };
        let (Some(gw), Some((carrier, cart))) = (self.gateway_place(), chosen) else {
            // Nobody to receive it: the wholesaler keeps it until tomorrow.
            let next = self.next_consignment();
            self.finance.orders[oid.index()].due_at = next;
            self.schedule(next, Event::ConsignmentDue { order: oid });
            return;
        };
        // The gateway contract (T-25): the van cannot come over a shut
        // county road, and carries so many crates a call.
        let next = self.next_consignment();
        if self.van_holds(oid, next) {
            return;
        }
        let biz = self.business_of_shop(s);
        let wholesale = biz
            .and_then(|b| self.business(b).retail.as_ref().map(|r| r.wholesale_p))
            .unwrap_or(WHOLESALE_P);
        let till = self.shops[s.index()].till_p;
        let units = o.units.min((till - CARRIAGE_P) / wholesale);
        if units < 1 {
            self.finance.orders[oid.index()].cancelled = true;
            if let Some(b) = biz {
                self.finance.businesses[b.index()]
                    .retail
                    .as_mut()
                    .unwrap()
                    .order_note =
                    "a crate was called off at the county road: the till could not pay for it"
                        .into();
            }
            return;
        }
        let pid = PayloadId(self.payloads.len() as u32);
        let sid = ShipmentId(self.shipments.len() as u32);
        let shop_name = self.shops[s.index()].name.clone();
        self.payloads.push(Payload {
            id: pid,
            label: format!("Wholesale crate for {shop_name}"),
            units,
            support: Support::DepotBench(gw),
            contents_committed: false,
        });
        self.shipments.push(Shipment {
            id: sid,
            shop: s,
            depot: gw,
            payload: pid,
            cart,
            carter: None,
            dispatch_at: self.tick,
            phase: Phase::Scheduled,
            attempt: 1,
            on_hold: false,
            committed_at: None,
            blocked: None,
            history: vec![],
        });
        let till_acct = Account::ShopTill(s);
        let cost = units * wholesale;
        self.move_money(
            till_acct,
            Account::External,
            cost,
            "wholesale purchase",
            Some(sid),
        );
        let carrier_acct = self.business_account(carrier);
        self.move_money(till_acct, carrier_acct, CARRIAGE_P, "carriage", Some(sid));
        self.transfer(
            Ledger::Stock,
            Account::External,
            Account::Payload(pid),
            units,
            "regional wholesale delivery",
            Some(sid),
        );
        if let Some(b) = biz {
            let w = &mut self.finance.businesses[b.index()].week;
            w.stock_p += cost;
            w.carriage_p += CARRIAGE_P;
        }
        self.finance.businesses[carrier.index()].week.takings_p += CARRIAGE_P;
        let o = &mut self.finance.orders[oid.index()];
        o.shipment = Some(sid);
        o.bought = units;
        self.gateway_goods_in(oid, sid, units, cost);
        let gw_name = self.place(gw).name.clone();
        let msg = format!(
            "{units} units for {shop_name} left at {gw_name} by the regional wholesaler ({oid})"
        );
        self.log(format!("{sid} {msg}"));
        let t = self.tick;
        self.shipments[sid.index()].history.push((t, msg));
        self.try_dispatch(sid);
    }

    /// A business that cannot pay a worker lets them go. The job stays on
    /// the books and reopens once the business can afford it.
    fn lay_off(&mut self, r: ResidentId, job: JobId) {
        if self.jobs[job.index()].holder != Some(r) {
            return;
        }
        self.jobs[job.index()].holder = None;
        let at = self.place(self.jobs[job.index()].place).name.clone();
        if let Ok(i) = self.finance.on_shift.binary_search_by_key(&r, |e| e.0) {
            self.finance.on_shift.remove(i);
        }
        let t = self.tick;
        let res = &mut self.residents[r.index()];
        res.job = None;
        res.seeking_work = true;
        let note = format!("laid off: {at} could not afford the wages");
        res.exception(t, note.clone());
        res.last_note = note;
    }

    // ------------------------------------------------------------ payday

    /// Weekly settlement, in a fixed order: earnings from the region, wages,
    /// pensions, business rates, owners' drawings, state support, rent and
    /// council tax, road upkeep, price reviews; then the week's books roll
    /// over.
    pub(crate) fn on_payday(&mut self, day: u64) {
        self.schedule(
            day_start(day + 7) + PAYDAY_TOD,
            Event::Payday { day: day + 7 },
        );
        let accruals = std::mem::take(&mut self.finance.accruals);

        // Work sold to the region, by business, in id order.
        let mut sold: BTreeMap<BusinessId, i64> = BTreeMap::new();
        // Grants for public staff's time, by the council that employs them:
        // (school, practice).
        let mut bills: BTreeMap<Account, (i64, i64)> = BTreeMap::new();
        for a in &accruals {
            let place = self.jobs[a.job.index()].place;
            match self.business_at(place) {
                Some(b) => {
                    let rate = match self.business(b).kind {
                        BusinessKind::Workshop => JOINERY_P_PER_HOUR,
                        BusinessKind::Carrier => HAULAGE_P_PER_HOUR,
                        _ => 0,
                    };
                    if rate > 0 {
                        *sold.entry(b).or_default() += a.ticks as i64 * rate / HOUR as i64;
                    }
                }
                None if self.is_regional_job(a.job) => {}
                // A reopened castle's staff are the council's own cost,
                // met from its admissions (Section 59): no grant.
                None if self.is_landmark(place) => {}
                None => {
                    let rate = content::wage_rate_p(&self.jobs[a.job.index()].title);
                    let due = a.ticks as i64 * rate / HOUR as i64;
                    let bill = bills.entry(self.council_of_place(place)).or_default();
                    if self.place(place).kind == PlaceKind::Surgery {
                        bill.1 += due;
                    } else {
                        bill.0 += due;
                    }
                }
            }
        }
        for (b, amount) in sold {
            let reason = match self.business(b).kind {
                BusinessKind::Workshop => "joinery sold to the region",
                _ => "regional haulage",
            };
            let to = self.business_account(b);
            let paid = self.move_money(Account::External, to, amount, reason, None);
            self.finance.businesses[b.index()].week.takings_p += paid;
        }
        for (council, (school_bill, practice_bill)) in bills {
            if school_bill > 0 {
                let paid = self.move_money(
                    Account::External,
                    council,
                    school_bill,
                    "county education grant",
                    None,
                );
                self.book_mut(council).grant_p += paid;
            }
            if practice_bill > 0 {
                let paid = self.move_money(
                    Account::External,
                    council,
                    practice_bill,
                    "NHS practice funding",
                    None,
                );
                self.book_mut(council).grant_p += paid;
            }
        }

        // Wages for time worked, from the employer's account.
        for a in &accruals {
            if self.is_proprietor_job(a.job) {
                continue;
            }
            let rate = content::wage_rate_p(&self.jobs[a.job.index()].title);
            let due = a.ticks as i64 * rate / HOUR as i64;
            if due == 0 {
                continue;
            }
            let from = self.employer_account(a.job);
            let h = self.resident(a.resident).household;
            let reserve = match self.business_at(self.jobs[a.job.index()].place) {
                Some(b) => self.wage_reserve(b),
                None => 0,
            };
            // A relief carter stands in for an owner in hospital, who puts
            // in what the carriage did not earn (Section 37).
            if self.jobs[a.job.index()].title == RELIEF_CARTER {
                if let Some(b) = self.business_at(self.jobs[a.job.index()].place) {
                    let short = due - (self.balance(from) - reserve).max(0);
                    if short > 0 {
                        self.owner_puts_in(b, short);
                    }
                }
            }
            let can = (self.balance(from) - reserve).max(0);
            let paid = self.move_money(from, Account::Household(h), due.min(can), "wages", None);
            self.budget_mut(h).week.wages_p += paid;
            match self.business_at(self.jobs[a.job.index()].place) {
                Some(b) => {
                    let w = &mut self.finance.businesses[b.index()].week;
                    w.wages_p += paid;
                    w.wages_short_p += due - paid;
                }
                None if self.is_regional_job(a.job) => {}
                None if self.is_landmark(self.jobs[a.job.index()].place) => {
                    let place = self.jobs[a.job.index()].place;
                    self.landmark_wages(place, paid);
                }
                None => self.book_mut(from).school_wages_p += paid,
            }
            if paid < due {
                let note = format!(
                    "paid {} of {} wages: the employer ran short",
                    self.money_of_day(paid),
                    self.money_of_day(due)
                );
                let t = self.tick;
                self.residents[a.resident.index()].exception(t, note);
                self.lay_off(a.resident, a.job);
            }
        }

        // Open castles' upkeep (Section 59).
        self.landmark_payday();

        // Wages that reached a household whose people have all gone pass on
        // with the rest of the estate.
        if self.life.enabled {
            for i in 0..self.households.len() {
                let hh = &self.households[i];
                if hh.members.is_empty() && (hh.cash_p != 0 || hh.pantry_units != 0) {
                    self.settle_estate(HouseholdId(i as u32));
                }
            }
        }

        // State pensions.
        for i in 0..self.residents.len() {
            if is_retired(self.residents[i].age) && self.residents[i].state != ResState::Gone {
                let h = self.residents[i].household;
                let paid = self.move_money(
                    Account::External,
                    Account::Household(h),
                    PENSION_P,
                    "state pension",
                    None,
                );
                self.budget_mut(h).week.pension_p += paid;
            }
        }

        // Cars: tax and insurance.
        if self.transport.enabled {
            self.car_running_costs();
        }

        // Business rates (farms are exempt: agricultural land and buildings
        // pay none).
        for i in 0..self.finance.businesses.len() {
            let b = BusinessId(i as u32);
            if self.business(b).kind == BusinessKind::Farm || self.business_closed(b) {
                continue;
            }
            let from = self.business_account(b);
            let council = self.council_of_place(self.business(b).place);
            let paid = self.move_money(from, council, BUSINESS_RATES_P, "business rates", None);
            self.finance.businesses[i].week.rates_p += paid;
            self.book_mut(council).rates_p += paid;
        }

        // Owners take what the business does not need as a float.
        for i in 0..self.finance.businesses.len() {
            let b = BusinessId(i as u32);
            if self.business_closed(b) {
                continue;
            }
            let Some(owner) = self.owner_of(b) else {
                continue;
            };
            let w = &self.finance.businesses[i].week;
            let float = FLOAT_MIN_P
                .max(w.wages_p + w.stock_p + w.carriage_p)
                .max(self.wage_reserve(b));
            let from = self.business_account(b);
            // Never from the bank's money.
            let surplus = self.balance(from) - self.credit_p(b) - float;
            if surplus > 0 {
                let paid = self.move_money(
                    from,
                    Account::Household(owner),
                    surplus,
                    "owner's drawings",
                    None,
                );
                self.finance.businesses[i].week.drawings_p += paid;
                self.budget_mut(owner).week.drawings_p += paid;
            }
        }

        // State support tops up households whose income this week fell
        // short of their essentials, once their savings are low. Pensions
        // count as income, so a pensioner with dependants is topped up too.
        // With housing support (Section 48), benefits instead.
        let food_price = self.food_price_p();
        let benefits = self.housing_active();
        if benefits {
            self.housing_benefits();
        }
        for i in 0..self.households.len() {
            if benefits {
                break;
            }
            let h = HouseholdId(i as u32);
            if self.households[i].members.is_empty() {
                continue;
            }
            let need = self.essentials_at(h, food_price);
            let income = self.budget(h).week.income_p();
            if income >= need || self.households[i].cash_p >= 2 * need {
                continue;
            }
            let paid = self.move_money(
                Account::External,
                Account::Household(h),
                need - income,
                "state support",
                None,
            );
            self.budget_mut(h).week.support_p += paid;
        }

        // Rent and council tax to the parish; arrears when short.
        for i in 0..self.households.len() {
            let h = HouseholdId(i as u32);
            let home = self.households[i].home;
            if self.place(home).kind != PlaceKind::Home || self.households[i].members.is_empty() {
                continue;
            }
            // Rent to the council, or (with tenure, Section 39) rent to a
            // landlord or a mortgage payment.
            let (rent, to, why) = self.housing_due(h);
            let hh = Account::Household(h);
            let council = self.council_of_place(home);
            let to_council = to == council;
            // A week of food is kept back: rent never takes the meals.
            let food = self.week_of_food_at(h, food_price);
            let mut spare = (self.households[i].cash_p - food).max(0);
            let r = if rent > 0 {
                self.move_money(hh, to, rent.min(spare), why, None)
            } else {
                0
            };
            spare -= r;
            let ctax = self.council_tax_due(h);
            let t = self.move_money(hh, council, ctax.min(spare), "council tax", None);
            spare -= t;
            // A market home's missed payments are made up first.
            let made_up = if to_council {
                0
            } else {
                self.tenure_paid(h, rent, r, spare)
            };
            spare -= made_up;
            // Arrears back to whichever council they are owed to.
            let back = self.pay_arrears(h, hh, spare, "rent arrears");
            // Utility bills (Section 45), then debts to the companies.
            self.utility_bills(h, spare - back);
            let short = if to_council { rent - r } else { 0 } + ctax - t;
            let p = self.book_mut(council);
            if to_council {
                p.rent_p += r;
            }
            p.council_tax_p += t;
            p.arrears_p += short;
            let bg = self.budget_mut(h);
            bg.week.rent_p += r + back + made_up;
            bg.week.council_tax_p += t;
            bg.arrears_p += short;
        }

        // Arrears watched, notices and claims, temporary accommodation and
        // prevention services paid for (Section 48).
        if benefits {
            self.housing_week();
        }

        // Road upkeep for the roads each council's villages have built.
        let mut lengths: BTreeMap<Account, i64> = BTreeMap::new();
        for r in self.roads.iter().filter(|r| !r.removed) {
            let mm = match r.bend {
                Some(m) => r.a.dist_mm(m) + m.dist_mm(r.b),
                None => r.a.dist_mm(r.b),
            };
            *lengths.entry(self.council_of_road(r.id)).or_default() += mm;
        }
        for (council, mm) in lengths {
            let upkeep = mm / 1000 * ROAD_UPKEEP_P_PER_KM / 1000;
            if upkeep > 0 {
                let paid = self.move_money(council, Account::External, upkeep, "road upkeep", None);
                let book = self.book_mut(council);
                book.upkeep_p += paid;
                book.upkeep_short_p += upkeep - paid;
            }
        }

        self.review_prices(day);

        // Roll the books.
        for b in &mut self.finance.businesses {
            b.last_week = std::mem::take(&mut b.week);
        }
        let p = &mut self.finance.parish;
        p.last_week = std::mem::take(&mut p.week);
        // Places kept at shared schools (T-08), before the books roll.
        self.shared_payday();
        self.fire_payday();
        self.medical_payday();
        self.roll_council_books();
        self.works_roll_week();
        for bg in &mut self.finance.budgets {
            bg.last_week = std::mem::take(&mut bg.week);
        }
        self.transport.roll_week();
        self.bus.roll_week();
        self.finance.paydays += 1;
        self.update_hardship();
        // The delegates meet after the week's books close (Section 49).
        self.delegates_meet();
    }

    /// Weekly price review: small steps within fixed bounds, so prices settle
    /// rather than swing.
    fn review_prices(&mut self, day: u64) {
        for i in 0..self.finance.businesses.len() {
            if self.business_closed(BusinessId(i as u32)) {
                continue;
            }
            let Some(s) = self.finance.businesses[i].shop else {
                continue;
            };
            let Some(r) = self.finance.businesses[i].retail.clone() else {
                continue;
            };
            let w = self.finance.businesses[i].week.clone();
            let p = self.shops[s.index()].price_p;
            let (lo, hi) = (
                r.wholesale_p * PRICE_FLOOR_PCT / 100,
                r.wholesale_p * PRICE_CEILING_PCT / 100,
            );
            let profit = w.profit_p();
            // Only trading weeks count: a shop with nothing to sell learns
            // nothing about its price.
            let (next, why) = if profit < 0 && w.takings_p > 0 && p < hi {
                (
                    (p + (p * PRICE_STEP_UP_PCT / 100).max(1)).min(hi),
                    format!(
                        "raised after losing {} last week",
                        self.money_of_day(-profit)
                    ),
                )
            } else if w.takings_p > 0
                && w.turned_away == 0
                && profit * 100 > w.takings_p * 35
                && p > lo
            {
                (
                    (p - (p * PRICE_STEP_DOWN_PCT / 100).max(1)).max(lo),
                    "trimmed, as last week left a comfortable margin".to_string(),
                )
            } else {
                (p.clamp(lo, hi), String::new())
            };
            if next != p {
                self.shops[s.index()].price_p = next;
                let rr = self.finance.businesses[i].retail.as_mut().unwrap();
                rr.price_log.push((day, (next, why)));
                if rr.price_log.len() > 12 {
                    rr.price_log.remove(0);
                }
            }
        }
    }

    /// A week of essentials for a household: rent, council tax and food.
    pub fn essentials_p(&self, h: HouseholdId) -> i64 {
        self.essentials_at(h, self.food_price_p())
    }

    /// Essentials at a given food price (callers looping over households
    /// look the price up once).
    fn essentials_at(&self, h: HouseholdId, food_price: i64) -> i64 {
        let hh = &self.households[h.index()];
        let rent = if self.place(hh.home).kind == PlaceKind::Home {
            self.housing_due(h).0 + self.council_tax_due(h)
        } else {
            0
        };
        rent + self.week_of_food_at(h, food_price)
    }

    /// A week of meals for the household (one unit a person a day).
    fn week_of_food_at(&self, h: HouseholdId, food_price: i64) -> i64 {
        self.households[h.index()].members.len() as i64 * 7 * food_price
    }

    /// What a unit of food costs in the village now: the dearest shop's
    /// price, so an allowance built on it always buys a week of meals.
    /// Before any shop trades, the opening price.
    pub fn food_price_p(&self) -> i64 {
        self.finance
            .businesses
            .iter()
            .filter_map(|b| b.shop)
            .map(|s| self.shops[s.index()].price_p)
            .max()
            .unwrap_or(OPENING_PRICE_P)
    }

    /// Households short of a week's essentials, behind on rent, or getting
    /// by on state support, cut back.
    fn update_hardship(&mut self) {
        let food = self.food_price_p();
        for i in 0..self.households.len() {
            let h = HouseholdId(i as u32);
            if self.households[i].members.is_empty() {
                continue;
            }
            let tight = self.households[i].cash_p < self.essentials_at(h, food);
            let b = self.budget_mut(h);
            b.cutting_back = tight || b.arrears_p > 0 || b.last_week.support_p > 0;
        }
    }

    // ------------------------------------------------------------ reports

    /// Plain-language lines about a business for the inspector.
    pub fn business_lines(&self, b: BusinessId) -> Vec<String> {
        let biz = self.business(b);
        let mut out = Vec::new();
        let owner = biz
            .proprietor
            .and_then(|j| self.jobs[j.index()].holder)
            .map(|r| self.resident(r).name.clone());
        out.push(format!(
            "{} ({}), run by {}",
            biz.name,
            biz.kind.label(),
            owner
                .as_deref()
                .unwrap_or("nobody yet: the proprietor's job is vacant")
        ));
        let acct = self.business_account(b);
        out.push(format!(
            "Account: {}",
            self.money_of_day(self.balance(acct))
        ));
        if let Some(s) = biz.shop {
            let shop = &self.shops[s.index()];
            let (shelf, moving, reserved) = self.stock_position(s);
            out.push(format!(
                "Stock: {shelf} on the shelf, {moving} on the way, {reserved} reserved with the wholesaler"
            ));
            out.push(format!(
                "Price {} a unit (wholesale {})",
                self.money_of_day(shop.price_p),
                self.money_of_day(biz.retail.as_ref().map_or(WHOLESALE_P, |r| r.wholesale_p))
            ));
            let held = self
                .shipments
                .iter()
                .find(|sh| sh.shop == s && sh.committed_at.is_none() && sh.blocked.is_some());
            if shelf == 0 {
                out.push(format!("Shelf empty: {}", self.shortage_reason(s)));
            } else if let Some(sh) = held {
                // Cause before metric: a held crate shows before the shelf runs out.
                out.push(format!(
                    "Delivery held: {}",
                    sh.blocked.as_deref().unwrap_or_default()
                ));
            } else if let Some(r) = &biz.retail {
                if !r.order_note.is_empty() {
                    out.push(format!("Last night: {}", r.order_note));
                }
            }
            if let Some((day, (p, why))) = biz.retail.as_ref().and_then(|r| r.price_log.last()) {
                out.push(format!(
                    "Price changed to {} on day {day}: {why}",
                    self.money_of_day(*p)
                ));
            }
        }
        if let Some(c) = biz.cart {
            let cart = &self.carts[c.index()];
            out.push(match cart.shipment {
                Some(sid) => {
                    let sh = &self.shipments[sid.index()];
                    match &sh.blocked {
                        Some(why) => format!("Handcart: {} ({why})", sh.phase.label()),
                        None => format!(
                            "Handcart: {} for {}",
                            sh.phase.label(),
                            self.shops[sh.shop.index()].name
                        ),
                    }
                }
                None => {
                    let waiting = self
                        .shipments
                        .iter()
                        .filter(|s| s.cart == c && s.phase == Phase::Scheduled)
                        .collect::<Vec<_>>();
                    match waiting.first() {
                        Some(s) => format!(
                            "Handcart in the yard; {} crate(s) waiting at the county road{}",
                            waiting.len(),
                            s.blocked
                                .as_deref()
                                .map(|b| format!(" ({b})"))
                                .unwrap_or_default()
                        ),
                        None => "Handcart in the yard".into(),
                    }
                }
            });
        }
        // Who is clocked on here now; a carter driving the cart still is.
        let on: Vec<String> = self
            .jobs_at(biz.place)
            .iter()
            .filter_map(|j| self.jobs[j.index()].holder)
            .filter(|r| {
                self.finance
                    .on_shift
                    .binary_search_by_key(r, |e| e.0)
                    .is_ok()
            })
            .map(|r| {
                let res = self.resident(r);
                if res.state == ResState::At(biz.place) {
                    res.name.clone()
                } else if biz.kind == BusinessKind::Carrier {
                    format!("{} (out with the cart)", res.name)
                } else {
                    format!("{} (away)", res.name)
                }
            })
            .collect();
        out.push(if on.is_empty() {
            "Staff: nobody is working right now".to_string()
        } else {
            format!("Staff on shift: {}", on.join(", "))
        });
        let w = if self.finance.paydays > 0 {
            &biz.last_week
        } else {
            &biz.week
        };
        let label = if self.finance.paydays > 0 {
            "Last week"
        } else {
            "This week so far"
        };
        let mut parts = vec![format!("took {}", self.money_of_day(w.takings_p))];
        if w.stock_p > 0 {
            parts.push(format!("stock {}", self.money_of_day(w.stock_p)));
        }
        if w.carriage_p > 0 {
            parts.push(format!("carriage {}", self.money_of_day(w.carriage_p)));
        }
        if w.wages_p > 0 {
            parts.push(format!("wages {}", self.money_of_day(w.wages_p)));
        }
        if w.rates_p > 0 {
            parts.push(format!("rates {}", self.money_of_day(w.rates_p)));
        }
        if w.drawings_p > 0 {
            parts.push(format!("owner took {}", self.money_of_day(w.drawings_p)));
        }
        if w.invested_p > 0 {
            parts.push(format!("owner put in {}", self.money_of_day(w.invested_p)));
        }
        out.push(format!("{label}: {}", parts.join(", ")));
        if w.wages_short_p > 0 {
            out.push(format!(
                "Could not pay {} of wages: takings did not cover them",
                self.money_of_day(w.wages_short_p)
            ));
        }
        if w.turned_away > 0 {
            out.push(format!("{} customer(s) could not be served", w.turned_away));
        }
        out
    }

    /// The parish council's position for the village panel.
    pub fn parish_lines(&self) -> Vec<String> {
        if !self.finance.enabled {
            return vec![];
        }
        let p = &self.finance.parish;
        // Once there are villages, the first one's council by name.
        let who = if self.region.villages.is_empty() {
            "Parish account".to_string()
        } else {
            format!("{} account", self.council_name(crate::region::FIRST))
        };
        let mut out = vec![format!("{who}: {}", self.pounds_of_day(p.cash_p))];
        let w = if self.finance.paydays > 0 {
            &p.last_week
        } else {
            &p.week
        };
        if self.finance.paydays > 0 {
            out.push(format!(
                "Last week in: rent {}, council tax {}, business rates {}, education grant {}",
                self.pounds_of_day(w.rent_p),
                self.pounds_of_day(w.council_tax_p),
                self.pounds_of_day(w.rates_p),
                self.pounds_of_day(w.grant_p)
            ));
            out.push(format!(
                "Last week out: school wages {}, road upkeep {}",
                self.pounds_of_day(w.school_wages_p),
                self.pounds_of_day(w.upkeep_p)
            ));
            if w.arrears_p > 0 {
                out.push(format!(
                    "Unpaid rent and tax last week: {}",
                    self.pounds_of_day(w.arrears_p)
                ));
            }
            if w.upkeep_short_p > 0 {
                out.push(format!(
                    "Road upkeep deferred: {}",
                    self.pounds_of_day(w.upkeep_short_p)
                ));
            }
        } else {
            out.push("First payday is Friday at 18:00".into());
        }
        out.extend(self.works_lines());
        out.extend(self.tenure_lines());
        out.extend(self.housing_lines());
        out.extend(self.delegation_lines());
        out.extend(self.gateway_lines());
        out.extend(self.visitor_lines());
        out.extend(self.watch_lines());
        out.extend(self.pack_lines());
        out
    }

    /// A household's money in plain words.
    pub fn budget_lines(&self, h: HouseholdId) -> Vec<String> {
        if !self.finance.enabled {
            return vec![];
        }
        let b = self.budget(h);
        let mut out = Vec::new();
        if self.finance.paydays > 0 {
            let w = &b.last_week;
            out.push(format!(
                "Last week: income {} (wages {}, pension {}, business {}, state support {}), spent {} ({} {}, council tax {}, food {}, pub {}){}",
                self.money_of_day(w.income_p()),
                self.money_of_day(w.wages_p),
                self.money_of_day(w.pension_p),
                self.money_of_day(w.drawings_p),
                self.money_of_day(w.support_p),
                self.money_of_day(w.spent_p()),
                if self.tenure.on { "housing" } else { "rent" },
                self.money_of_day(w.rent_p),
                self.money_of_day(w.council_tax_p),
                self.money_of_day(w.food_p),
                self.money_of_day(w.leisure_p),
                if w.invested_p > 0 {
                    format!(", put {} into the business", self.money_of_day(w.invested_p))
                } else {
                    String::new()
                }
            ));
        }
        let car = self.transport.last_week_p(h);
        if self.finance.paydays > 0 && car > 0 {
            out.push(format!(
                "Car last week: {} (fuel, tax and insurance)",
                self.money_of_day(car)
            ));
        }
        let fares = self.bus.last_week_p(h);
        if self.finance.paydays > 0 && fares > 0 {
            out.push(format!("Bus fares last week: {}", self.money_of_day(fares)));
        }
        if b.arrears_p > 0 {
            out.push(format!(
                "Behind on rent and tax by {}",
                self.money_of_day(b.arrears_p)
            ));
        }
        if b.cutting_back {
            out.push(if b.arrears_p > 0 {
                "Cutting back: behind on the rent".to_string()
            } else if b.last_week.support_p > 0 {
                "Cutting back: getting by on state support".to_string()
            } else {
                format!(
                    "Cutting back: savings are below a week of essentials ({})",
                    self.money_of_day(self.essentials_p(h))
                )
            });
        }
        out.extend(self.tenure_line(h));
        out.extend(self.housing_household_lines(h));
        out
    }
}
