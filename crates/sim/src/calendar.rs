//! The community calendar: markets and fêtes (Section 68; T-26 at G5;
//! SYS-07 community calendar, SYS-08, SYS-09, SYS-10; GP-050 weekly
//! markets).
//!
//! **Listings.** `ScheduleEvent` ("event") puts a market or a fête on the
//! calendar: at a venue (a church's grounds, a school's field, a pub's
//! garden, a farmyard or an open castle), from a day, once or every week,
//! between two times of day, with an admission for each grown-up at a fête
//! (markets are free to walk round), how many people the venue holds at
//! once (its usual room, or fewer), and for a fête a venue to move to if it
//! rains. `CancelEvent` ("cancelevent") calls off one day of a listing, or
//! every day to come; a day called off once it is under way closes early.
//! Nothing on the map changes: the calendar is its own part of the save.
//!
//! **The day.** At 03:30, before households plan their day, each listing
//! due that day is arranged:
//! - *Called off* if its venue is shut (flood water, no power or water) and
//!   there is no other to move to, if there is snow on the ground or heavy
//!   rain, or for a fête any rain (a fête with a wet-weather venue moves
//!   there instead), or for a market if no stall can come.
//! - *Stalls.* Each village shop within half an hour's walk of the venue
//!   with goods to spare and staff working that day takes a stall at a
//!   market or a fête: one of its staff runs the stall instead of the
//!   counter (a shop with nobody else on that day has nobody behind its
//!   counter meanwhile), collecting part of the shelf's stock from the shop before the
//!   set-up hour, carrying it to the venue, selling it at the shop's price,
//!   and carrying back what is left after the half hour of packing up.
//!   They are paid for the time as for their shift. A market also has
//!   traders from the towns, who drive in over the county boundary with
//!   their own goods and take what is left home (not yet movers on the
//!   village roads, as Section 41's visitors). Every stall at a market pays
//!   the organiser a pitch fee.
//! - *Who goes.* Each household within half an hour's walk (or, with no
//!   children going, a village train away) decides whether to go: a
//!   quarter of households to a weekly market, half to a fête, more if they
//!   are sociable and fewer if they would rather stay home, fewer in rain.
//!   Those working that day do not come; young children come with a
//!   grown-up of the household, school-age children not in school hours;
//!   households with a baby at home stay home (for now). They arrive at
//!   a time of their own and stay half an hour to an hour at a market, an
//!   hour and a half to two and a half at a fête. A household whose visit
//!   would overfill the venue comes later, or stays away.
//! - Two hours before opening the venue and the weather are looked at
//!   again: a day called off or moved then has every household going
//!   re-plan its day from where they are.
//!
//! **Going.** The visit is a leg of each person's day like a GP
//! appointment, planned around their other duties. At the venue, the
//! organiser lets in only as many as it holds (others are turned away and
//! re-plan); a grown-up at a fête pays the admission and spends on teas
//! and the tombola; at a market they buy their household's shopping from
//! the stalls (the household is not also sent to the shop that day), and
//! at a fête may buy from a stall. Money and goods move through the ledger
//! like any sale. Going out counts as a social day. When their visit is
//! over they go home (not wait there for their next errand), and when a
//! day closes early everyone there goes home.
//!
//! **Fallback.** Market-goers whose market is called off, who are turned
//! away, or who find the stalls empty re-plan and shop at a village shop
//! instead. Fête-goers re-plan their day (the pub, family, home). A fête
//! in the rain puts some off at the door, as the pub does; moved somewhere
//! smaller, it holds only what that place holds. The organiser's
//! takings (admissions, teas and tombola, pitch fees) go to the council of
//! the venue's village.
//!
//! Figures (design calls on these sources): pitch fee £18 a stall a day
//! (Mansfield District Council market stall charges, November 2025, a
//! single stall on a Friday or Saturday); fête admission £3 a grown-up,
//! under-16s free (West Dean village fête, Wiltshire, 2025).
//!
//! Limits: one venue holds one listing at a time; no sports, concerts,
//! festivals or weddings yet; families with a baby at home and anyone at
//! work that day do not go; traders are counted at the boundary but not
//! drawn on the roads; nobody from the towns comes to buy.

use crate::daily::weekday;
use crate::model::*;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::rng::SimRng;
use ec_sim_core::time::{day_of, fmt_clock, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Tick};
use ec_sim_economy::ledger::{Account, Ledger};
use ec_sim_folk::people::{is_adult, needs_constant_care, needs_escort};

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;

/// Each day's listings are arranged at this time, before households plan
/// (from 04:00).
pub const ARRANGE_AT: Tick = 3 * HOUR + 30 * MIN;
/// The venue and the weather are looked at again this long before opening.
pub const GATE_BEFORE: Tick = 2 * HOUR;
/// Stalls are set up in the hour before opening ...
pub const SETUP: Tick = HOUR;
/// ... and packed up in the half hour after closing.
pub const TEARDOWN: Tick = 30 * MIN;
/// While open, the venue is looked at this often.
pub const ROUND: Tick = 15 * MIN;
/// The farthest a household walks to a market or fête.
pub const MAX_WALK: Tick = 30 * MIN;
/// Households going, per thousand: a weekly market, a fête (design calls).
pub const MARKET_PM: u64 = 250;
pub const FETE_PM: u64 = 500;
/// More for the sociable, fewer for those who would rather stay home.
pub const SOCIABLE_PM: u64 = 100;
/// A stall's pitch fee at a market, pence a day (Mansfield, 2025).
pub const PITCH_FEE_P: i64 = 1_800;
/// A fête's usual admission for a grown-up, pence (West Dean, 2025).
pub const FETE_ADMISSION_P: i64 = 300;
/// What a grown-up spends on teas and the tombola at a fête, pence (a
/// design call).
pub const FETE_SPEND_P: i64 = 400;
/// The most an admission may be, pence.
pub const MAX_ADMISSION_P: i64 = 2_000;
/// A shop takes a stall with at least this much on its shelf ...
pub const STALL_MIN_UNITS: i64 = 20;
/// ... and takes half of it, at most this much.
pub const STALL_UNITS: i64 = 30;
/// Traders from the towns at a market, and what each brings.
pub const TRADERS: usize = 3;
pub const TRADER_UNITS: i64 = 60;
/// A trader's price a unit, pence (the village shops' opening price).
pub const TRADER_PRICE_P: i64 = crate::economy::OPENING_PRICE_P;
/// Traders held up try again this often.
pub const RETRY: Tick = 15 * MIN;
/// Listings on the calendar at once.
pub const MAX_LISTINGS: usize = 20;
/// A listing's name, at most this many letters.
pub const NAME_MAX: usize = 40;
/// Days kept for the record.
pub const KEPT: usize = 60;
/// Opening and closing times allowed (times of day).
pub const EARLIEST: Tick = 7 * HOUR;
pub const LATEST: Tick = 21 * HOUR;
/// How long a market or fête may run.
pub const SHORTEST: Tick = HOUR;
pub const LONGEST: Tick = 8 * HOUR;

/// Trader stalls, by kind (fictional traders, no real businesses).
const TRADER_KINDS: [&str; 5] = [
    "greengrocer",
    "baker",
    "cheesemonger",
    "butcher",
    "plant stall",
];

/// What is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    #[default]
    Market,
    Fete,
}
persist_unit_enum!(Kind {
    Market = 0,
    Fete = 1
});

impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Kind::Market => "market",
            Kind::Fete => "fête",
        }
    }
}

/// How many people a venue holds at once, by its kind (design calls); None
/// if it cannot hold a market or fête.
pub fn venue_room(kind: PlaceKind) -> Option<u32> {
    match kind {
        // The churchyard and grounds.
        PlaceKind::Church => Some(250),
        // The playing field.
        PlaceKind::School => Some(400),
        // The garden and car park.
        PlaceKind::Pub => Some(150),
        // The farmyard and paddock.
        PlaceKind::Farm => Some(300),
        // The castle's grounds.
        PlaceKind::Landmark => Some(500),
        _ => None,
    }
}

/// A market or fête on the calendar.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Listing {
    pub id: u32,
    pub name: String,
    pub kind: Kind,
    pub venue: PlaceId,
    /// Where a fête moves in the rain.
    pub wet_venue: Option<PlaceId>,
    pub first_day: u64,
    pub weekly: bool,
    /// Times of day.
    pub starts: Tick,
    pub ends: Tick,
    /// Per grown-up, pence (fêtes).
    pub admission_p: i64,
    /// People at once.
    pub capacity: u32,
    pub added: Tick,
    /// Taken off the calendar (every day to come called off).
    pub stopped: Option<Tick>,
    /// Single days called off by the player.
    pub off_days: Vec<u64>,
}
persist_struct!(Listing {
    id,
    name,
    kind,
    venue,
    wet_venue,
    first_day,
    weekly,
    starts,
    ends,
    admission_p,
    capacity,
    added,
    stopped,
    off_days
});

impl Listing {
    /// Is it held (if not called off) on `day`?
    pub fn falls_on(&self, day: u64) -> bool {
        self.stopped.is_none()
            && day >= self.first_day
            && if self.weekly {
                (day - self.first_day).is_multiple_of(7)
            } else {
                day == self.first_day
            }
    }

    /// The next day it falls on, from `day`.
    pub fn next_from(&self, day: u64) -> Option<u64> {
        if self.stopped.is_some() {
            return None;
        }
        if day <= self.first_day {
            return Some(self.first_day);
        }
        if !self.weekly {
            return None;
        }
        let k = (day - self.first_day).div_ceil(7);
        Some(self.first_day + 7 * k)
    }
}

/// How a day of a listing went.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum State {
    /// Arranged at 03:30: stalls booked, households going.
    #[default]
    Arranged,
    Open,
    Over,
    CalledOff,
    ClosedEarly,
}
persist_unit_enum!(State {
    Arranged = 0,
    Open = 1,
    Over = 2,
    CalledOff = 3,
    ClosedEarly = 4
});

impl State {
    /// Still on today (not called off or closed).
    pub fn live(self) -> bool {
        matches!(self, State::Arranged | State::Open)
    }
}

/// Where a stall is in its day.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StallPhase {
    /// Booked: a shop's stock still on its shelf, a trader not yet over
    /// the boundary.
    #[default]
    Booked,
    /// On the way with the stock.
    Coming,
    /// Set up and selling.
    Trading,
    /// Packed up (a trader packing): what is left on the way back.
    Packed,
    /// A trader driving home to the towns.
    Going,
    /// Back: a shop's stock on its shelf again, a trader over the boundary.
    Gone,
    /// Nobody came to run it.
    NoShow,
    /// Never set off: the day was called off, or the road was shut.
    CalledOff,
}
persist_unit_enum!(StallPhase {
    Booked = 0,
    Coming = 1,
    Trading = 2,
    Packed = 3,
    Gone = 4,
    NoShow = 5,
    CalledOff = 6,
    Going = 7
});

/// A stall: a village shop's, run by one of its staff, or a trader's from
/// the towns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Stall {
    /// Its number (the stock ledger's `Account::Stall`).
    pub n: u32,
    pub shop: Option<ShopId>,
    /// Who runs a shop's stall.
    pub by: Option<ResidentId>,
    /// A trader's kind ("baker"); empty for a shop's stall.
    pub trader: String,
    pub phase: StallPhase,
    /// What it means to bring.
    pub planned: i64,
    /// Goods on the stall now (or being carried).
    pub units: i64,
    pub brought: i64,
    pub sold: i64,
    pub takings_p: i64,
    pub fee_p: i64,
    pub note: String,
    /// A trader's latest step (stale steps are ignored).
    pub step: u64,
}
persist_struct!(Stall {
    n,
    shop,
    by,
    trader,
    phase,
    planned,
    units,
    brought,
    sold,
    takings_p,
    fee_p,
    note,
    step
});

/// Someone going.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GoState {
    #[default]
    Planned,
    Came,
    TurnedAway,
    StayedIn,
    /// The day was called off or closed before they came.
    CalledOff,
}
persist_unit_enum!(GoState {
    Planned = 0,
    Came = 1,
    TurnedAway = 2,
    StayedIn = 3,
    CalledOff = 4
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Goer {
    pub who: ResidentId,
    pub household: HouseholdId,
    pub arrive: Tick,
    pub leave: Tick,
    pub state: GoState,
    pub note: String,
}
persist_struct!(Goer {
    who,
    household,
    arrive,
    leave,
    state,
    note
});

/// A day's figures.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Book {
    pub households: u32,
    pub planned: u32,
    pub came: u32,
    pub turned_away: u32,
    pub stayed_in: u32,
    /// People who would have come but the venue was booked full.
    pub crowded_out: u32,
    pub called_off: u32,
    pub peak: u32,
    pub admissions_p: i64,
    pub spend_p: i64,
    pub sales_units: i64,
    pub sales_p: i64,
    pub fees_p: i64,
    /// Market-goers who found nothing left to buy.
    pub short: u32,
}
persist_struct!(Book {
    households,
    planned,
    came,
    turned_away,
    stayed_in,
    crowded_out,
    called_off,
    peak,
    admissions_p,
    spend_p,
    sales_units,
    sales_p,
    fees_p,
    short
});

/// One day of a listing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Occasion {
    pub listing: u32,
    pub day: u64,
    pub state: State,
    /// Where it is held today (the wet-weather venue if it moved).
    pub venue: PlaceId,
    pub moved: bool,
    pub note: String,
    pub closed_at: Option<Tick>,
    pub stalls: Vec<Stall>,
    pub going: Vec<Goer>,
    pub book: Book,
}
persist_struct!(Occasion {
    listing,
    day,
    state,
    venue,
    moved,
    note,
    closed_at,
    stalls,
    going,
    book
});

/// The calendar.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Community {
    pub list: Vec<Listing>,
    pub days: Vec<Occasion>,
    /// The last stall number given.
    pub next_stall: u32,
    /// The 03:30 arrangements are scheduled.
    pub ticking: bool,
    pub log: Vec<String>,
}
persist_struct!(Community {
    list,
    days,
    next_stall,
    ticking,
    log
});

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.community);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Community, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.community != Community::default()
}

/// Stages of a day after its arrangements.
pub const GATE: u32 = 0;
pub const OPEN: u32 = 1;
pub const CHECK: u32 = 2;
pub const CLOSE: u32 = 3;
/// Stalls not run by then are marked, and the day's record finished.
pub const WRAP: u32 = 4;

fn day_start(day: u64) -> Tick {
    (day.max(1) - 1) * TICKS_PER_DAY
}

/// "Saturday 09:00 to 13:00".
fn span(day: u64, starts: Tick, ends: Tick) -> String {
    format!(
        "{} (day {day}) {} to {}",
        crate::daily::weekday_name(day),
        fmt_clock(starts),
        fmt_clock(ends)
    )
}

impl World {
    // ------------------------------------------------------------ lookups

    pub fn listing(&self, id: u32) -> Option<&Listing> {
        self.community.list.iter().find(|l| l.id == id)
    }

    fn listing_index(&self, id: u32) -> Option<usize> {
        self.community.list.iter().position(|l| l.id == id)
    }

    /// Today's (or another day's) record of a listing.
    pub fn occasion(&self, listing: u32, day: u64) -> Option<&Occasion> {
        self.community
            .days
            .iter()
            .find(|o| o.listing == listing && o.day == day)
    }

    fn occasion_index(&self, listing: u32, day: u64) -> Option<usize> {
        self.community
            .days
            .iter()
            .position(|o| o.listing == listing && o.day == day)
    }

    /// When a day of a listing opens and closes (absolute ticks).
    fn hours_of(&self, o: &Occasion) -> (Tick, Tick) {
        let l = self.listing(o.listing).expect("a listing");
        let ds = day_start(o.day);
        (ds + l.starts, ds + l.ends)
    }

    /// The organiser's account: the council of the venue's village.
    fn organiser(&self, listing: u32) -> Account {
        let l = self.listing(listing).expect("a listing");
        self.council_of_place(l.venue)
    }

    /// Goods out on stalls now.
    pub fn stall_units(&self) -> i64 {
        self.community
            .days
            .iter()
            .flat_map(|o| o.stalls.iter())
            .map(|s| s.units)
            .sum()
    }

    /// People at a day's venue for it now: those who came and are there,
    /// and children they brought on the way in.
    /// How many an occasion holds at once where it is now: the listing's
    /// number, or fewer if it has moved somewhere smaller for the rain.
    pub fn room_of(&self, o: &Occasion) -> u32 {
        let cap = self.listing(o.listing).map(|l| l.capacity).unwrap_or(0);
        venue_room(self.place(o.venue).kind).map_or(cap, |r| r.min(cap))
    }

    pub fn people_at(&self, o: &Occasion) -> u32 {
        o.going
            .iter()
            .filter(|g| g.state == GoState::Came && self.here_or_coming(g.who, o.venue))
            .count() as u32
    }

    fn here_or_coming(&self, who: ResidentId, venue: PlaceId) -> bool {
        let r = self.resident(who);
        r.state == ResState::At(venue) || r.state.trip().is_some_and(|t| t.to == venue)
    }

    // ------------------------------------------------------------ commands

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn cmd_schedule_event(
        &mut self,
        kind: Kind,
        name: &str,
        venue: PlaceId,
        wet_venue: Option<PlaceId>,
        day: u64,
        weekly: bool,
        starts: Tick,
        ends: Tick,
        admission_p: i64,
        capacity: u32,
    ) -> Result<String, String> {
        if !self.finance.enabled {
            return Err("Markets and fêtes need the village economy".into());
        }
        if venue.index() >= self.places.len() {
            return Err(format!("There is no place {venue}"));
        }
        let vk = self.place(venue).kind;
        let Some(room) = venue_room(vk) else {
            return Err(format!(
                "{} cannot hold a {}: a church, school, pub, farm or open castle can",
                self.place(venue).name,
                kind.label()
            ));
        };
        if let Some(w) = wet_venue {
            if kind == Kind::Market {
                return Err(
                    "Markets go ahead in the rain: a wet-weather venue is for fêtes".into(),
                );
            }
            if w.index() >= self.places.len() {
                return Err(format!("There is no place {w}"));
            }
            if w == venue {
                return Err("The wet-weather venue is the venue itself".into());
            }
            if venue_room(self.place(w).kind).is_none() {
                return Err(format!(
                    "{} cannot hold a fête in the rain",
                    self.place(w).name
                ));
            }
        }
        let today = day_of(self.tick);
        if day <= today {
            return Err(format!(
                "A {} can be put on from tomorrow (day {}) on: the village has to hear of it",
                kind.label(),
                today + 1
            ));
        }
        if !starts.is_multiple_of(MIN) || !ends.is_multiple_of(MIN) {
            return Err("Times are in whole minutes".into());
        }
        if starts < EARLIEST || ends > LATEST || ends <= starts {
            return Err(format!(
                "It runs between {} and {}",
                fmt_clock(EARLIEST),
                fmt_clock(LATEST)
            ));
        }
        if ends - starts < SHORTEST || ends - starts > LONGEST {
            return Err("It runs for one to eight hours".into());
        }
        if kind == Kind::Market && admission_p != 0 {
            return Err("Markets are free to walk round".into());
        }
        if !(0..=MAX_ADMISSION_P).contains(&admission_p) {
            return Err(format!(
                "The admission is at most {}",
                crate::economy::money(MAX_ADMISSION_P)
            ));
        }
        if capacity > room {
            return Err(format!(
                "{} holds {room} people at once",
                self.place(venue).name
            ));
        }
        // A school's field only when there is no school that day.
        for p in std::iter::once(venue).chain(wet_venue) {
            if self.place(p).kind == PlaceKind::School && weekday(day) < 5 {
                return Err(format!(
                    "{} has school on {}s: a Saturday or Sunday",
                    self.place(p).name,
                    crate::daily::weekday_name(day)
                ));
            }
        }
        // Only listings with a day still to come count: a one-off that is
        // over keeps its record but frees its place.
        let live = self
            .community
            .list
            .iter()
            .filter(|l| l.next_from(today).is_some())
            .count();
        if live >= MAX_LISTINGS {
            return Err(format!("The calendar holds {MAX_LISTINGS} listings"));
        }
        // One thing at a venue at a time.
        let probe = Listing {
            id: 0,
            name: String::new(),
            kind,
            venue,
            wet_venue,
            first_day: day,
            weekly,
            starts,
            ends,
            admission_p,
            capacity,
            added: self.tick,
            stopped: None,
            off_days: vec![],
        };
        for l in self.community.list.iter().filter(|l| l.stopped.is_none()) {
            let places = [Some(l.venue), l.wet_venue];
            let mine = [Some(venue), wet_venue];
            let shared = mine
                .iter()
                .flatten()
                .copied()
                .find(|p| places.iter().flatten().any(|q| q == p));
            let Some(shared) = shared else {
                continue;
            };
            if l.ends <= starts || ends <= l.starts {
                continue;
            }
            // Do they ever fall on the same day (within a year of weeks)?
            let clash = (0..60u64)
                .filter_map(|k| {
                    let d = day + 7 * k;
                    (probe.falls_on(d)).then_some(d)
                })
                .any(|d| l.falls_on(d) && !l.off_days.contains(&d));
            if clash {
                // Name the place they share, and whose wet-weather venue
                // it is when it is one.
                let whose = if shared != venue {
                    " (its wet-weather venue)"
                } else {
                    ""
                };
                let theirs = if l.venue != shared {
                    format!(
                        " (moving there in the rain from {})",
                        self.place(l.venue).name
                    )
                } else {
                    String::new()
                };
                return Err(format!(
                    "{}{whose} already has {}{theirs} then",
                    self.place(shared).name,
                    l.name
                ));
            }
        }
        let name = name.trim();
        if name.chars().count() > NAME_MAX {
            return Err(format!("A name is at most {NAME_MAX} letters"));
        }
        let name = if name.is_empty() {
            let v = self.village_of_place(venue);
            format!("{} {}", self.village_name(v), kind.label())
        } else {
            name.to_string()
        };
        let id = self.community.list.iter().map(|l| l.id).max().unwrap_or(0) + 1;
        let capacity = if capacity == 0 { room } else { capacity };
        let admission_p = admission_p.max(0);
        let l = Listing {
            id,
            name: name.clone(),
            kind,
            venue,
            wet_venue,
            first_day: day,
            weekly,
            starts,
            ends,
            admission_p,
            capacity,
            added: self.tick,
            stopped: None,
            off_days: vec![],
        };
        self.community.list.push(l);
        self.calendar_tick();
        let when = span(day, starts, ends);
        let every = if weekly { ", every week" } else { "" };
        let wet = wet_venue
            .map(|w| format!("; in the rain at {}", self.place(w).name))
            .unwrap_or_default();
        let entry = if admission_p > 0 {
            format!(", {} a grown-up", crate::economy::money(admission_p))
        } else {
            String::new()
        };
        let msg = format!(
            "{name} ({}) at {} from {when}{every}{entry}, for up to {capacity} at once{wet}",
            kind.label(),
            self.place(venue).name
        );
        self.calendar_note(format!("listed: {msg}"));
        Ok(msg)
    }

    pub(crate) fn cmd_cancel_event(&mut self, listing: u32, day: u64) -> Result<String, String> {
        let Some(li) = self.listing_index(listing) else {
            return Err(format!("There is no listing {listing}"));
        };
        if self.community.list[li].stopped.is_some() {
            return Err(format!("{} is already off", self.community.list[li].name));
        }
        let today = day_of(self.tick);
        let name = self.community.list[li].name.clone();
        if day == 0 {
            // Every day to come; today's, if under way, closes.
            self.community.list[li].stopped = Some(self.tick);
            let msg = format!("{name} taken off the calendar");
            if let Some(oi) = self.occasion_index(listing, today) {
                self.end_today(oi, "called off by the organisers");
            }
            self.calendar_note(msg.clone());
            return Ok(msg);
        }
        if day < today {
            return Err(format!("Day {day} has been"));
        }
        let l = &self.community.list[li];
        if !l.falls_on(day) {
            return Err(format!("{name} is not on day {day}"));
        }
        if l.off_days.contains(&day) {
            return Err(format!("{name} is already called off on day {day}"));
        }
        if let Some(oi) = self.occasion_index(listing, day) {
            if !self.community.days[oi].state.live() {
                return Err(format!(
                    "{name} is over for day {day}: {}",
                    match self.community.days[oi].state {
                        State::Over => "it has been held".to_string(),
                        _ => self.community.days[oi].note.clone(),
                    }
                ));
            }
        }
        self.community.list[li].off_days.push(day);
        let open = self
            .occasion_index(listing, day)
            .is_some_and(|oi| self.community.days[oi].state == State::Open);
        if let Some(oi) = self.occasion_index(listing, day) {
            self.end_today(oi, "called off by the organisers");
        }
        let msg = if open {
            format!("{name} closed early today (day {day})")
        } else {
            format!("{name} called off on day {day}")
        };
        self.calendar_note(msg.clone());
        Ok(msg)
    }

    /// Today's day of a listing ends now: called off if it has not opened,
    /// closed early if it has.
    fn end_today(&mut self, oi: usize, why: &str) {
        match self.community.days[oi].state {
            State::Arranged => self.call_off(oi, why),
            State::Open => self.close_early(oi, why),
            _ => {}
        }
    }

    fn calendar_note(&mut self, msg: String) {
        let line = format!("Day {} {}  {msg}", day_of(self.tick), fmt_clock(self.tick));
        self.log(format!("calendar: {msg}"));
        self.community.log.push(line);
        if self.community.log.len() > 200 {
            self.community.log.remove(0);
        }
    }

    /// Schedule the next 03:30 arrangements, if not already.
    fn calendar_tick(&mut self) {
        if self.community.ticking {
            return;
        }
        let today = day_of(self.tick);
        let at = day_start(today) + ARRANGE_AT;
        let (day, at) = if at > self.tick {
            (today, at)
        } else {
            (today + 1, at + TICKS_PER_DAY)
        };
        self.community.ticking = true;
        self.schedule(at, Event::CalendarDay { day });
    }

    // ------------------------------------------------------------ the day

    pub(crate) fn on_calendar_day(&mut self, day: u64) {
        let due: Vec<u32> = self
            .community
            .list
            .iter()
            .filter(|l| l.falls_on(day))
            .map(|l| l.id)
            .collect();
        for id in due {
            if self.occasion_index(id, day).is_none() {
                self.arrange(id, day);
            }
        }
        self.calendar_prune();
        // Again tomorrow while anything is to come.
        let more = self
            .community
            .list
            .iter()
            .any(|l| l.next_from(day + 1).is_some());
        if more {
            self.schedule(
                day_start(day + 1) + ARRANGE_AT,
                Event::CalendarDay { day: day + 1 },
            );
        } else {
            self.community.ticking = false;
        }
    }

    fn calendar_prune(&mut self) {
        while self.community.days.len() > KEPT {
            // The oldest finished day.
            match self
                .community
                .days
                .iter()
                .position(|o| !o.state.live() && o.stalls.iter().all(|s| s.units == 0))
            {
                Some(i) => {
                    self.community.days.remove(i);
                }
                None => break,
            }
        }
    }

    /// Why the weather stops a day, if it does: (why, whether a fête could
    /// move under cover instead).
    fn weather_stops(&self, kind: Kind) -> Option<(&'static str, bool)> {
        if !self.weather.on {
            return None;
        }
        use crate::weather::Sky;
        if self.weather.snow_um >= crate::weather::DEEP_SNOW_UM {
            return Some(("snow on the ground", false));
        }
        match (self.weather.now.sky, kind) {
            (Sky::Snow, _) => Some(("snow", false)),
            (Sky::HeavyRain, Kind::Market) => Some(("heavy rain", false)),
            (Sky::HeavyRain, Kind::Fete) => Some(("heavy rain", true)),
            (Sky::Rain, Kind::Fete) => Some(("rain", true)),
            _ => None,
        }
    }

    /// Where a day can be held now, or why not.
    fn venue_now(&self, l: &Listing) -> Result<(PlaceId, bool, String), String> {
        let wet_ok = |w: PlaceId| !self.shut_now(w);
        if self.shut_now(l.venue) {
            let why = self.shut_reason(l.venue).unwrap_or_default();
            return match l.wet_venue.filter(|w| wet_ok(*w)) {
                Some(w) => Ok((
                    w,
                    true,
                    format!(
                        "moved to {}: {} {why}",
                        self.place(w).name,
                        self.place(l.venue).name
                    ),
                )),
                None => Err(format!("{} {why}", self.place(l.venue).name)),
            };
        }
        if let Some((why, cover)) = self.weather_stops(l.kind) {
            return match l.wet_venue.filter(|w| cover && wet_ok(*w)) {
                Some(w) => Ok((
                    w,
                    true,
                    format!("moved to {} for the {why}", self.place(w).name),
                )),
                None => Err(why.to_string()),
            };
        }
        Ok((l.venue, false, String::new()))
    }

    /// 03:30 on the day: go ahead, move or call off; book the stalls; see
    /// who is going.
    fn arrange(&mut self, id: u32, day: u64) {
        let l = self.listing(id).expect("a listing").clone();
        let mut o = Occasion {
            listing: id,
            day,
            state: State::Arranged,
            venue: l.venue,
            moved: false,
            note: String::new(),
            closed_at: None,
            stalls: vec![],
            going: vec![],
            book: Book::default(),
        };
        let (starts, ends) = (day_start(day) + l.starts, day_start(day) + l.ends);
        if l.off_days.contains(&day) {
            o.state = State::CalledOff;
            o.note = "called off by the organisers".into();
            self.community.days.push(o);
            return;
        }
        match self.venue_now(&l) {
            Err(why) => {
                o.state = State::CalledOff;
                o.note = format!("called off: {why}");
                self.calendar_note(format!("{} on day {day} {}", l.name, o.note));
                self.community.days.push(o);
                return;
            }
            Ok((v, moved, note)) => {
                o.venue = v;
                o.moved = moved;
                o.note = note;
            }
        }
        self.community.days.push(o);
        let oi = self.community.days.len() - 1;
        self.book_stalls(oi, &l);
        if l.kind == Kind::Market && self.community.days[oi].stalls.is_empty() {
            let o = &mut self.community.days[oi];
            o.state = State::CalledOff;
            o.note = "called off: no stalls could come".into();
            self.calendar_note(format!(
                "{} on day {day} called off: no stalls could come",
                l.name
            ));
            return;
        }
        self.draw_goers(oi, &l);
        let o = &self.community.days[oi];
        let msg = format!(
            "{} at {} on {}: {} stall(s), {} people from {} households going{}",
            l.name,
            self.place(o.venue).name,
            span(day, starts, ends),
            o.stalls.len(),
            o.book.planned,
            o.book.households,
            if o.note.is_empty() {
                String::new()
            } else {
                format!(" ({})", o.note)
            }
        );
        self.calendar_note(msg);
        let gate = starts.saturating_sub(GATE_BEFORE).max(self.tick);
        let (listing, d) = (id, day);
        self.schedule(
            gate,
            Event::CalendarStep {
                listing,
                day: d,
                stage: GATE,
            },
        );
        self.schedule(
            starts,
            Event::CalendarStep {
                listing,
                day: d,
                stage: OPEN,
            },
        );
        self.schedule(
            ends,
            Event::CalendarStep {
                listing,
                day: d,
                stage: CLOSE,
            },
        );
        self.schedule(
            ends + TEARDOWN + 3 * HOUR,
            Event::CalendarStep {
                listing,
                day: d,
                stage: WRAP,
            },
        );
        // Traders set off from the towns.
        let traders: Vec<usize> = self.community.days[oi]
            .stalls
            .iter()
            .enumerate()
            .filter(|(_, s)| s.shop.is_none())
            .map(|(i, _)| i)
            .collect();
        if traders.is_empty() {
            return;
        }
        let venue = self.community.days[oi].venue;
        let gw = self.gateway_place();
        let drive = gw.and_then(|g| self.drive_ticks(g, venue).ok());
        for si in traders {
            match drive {
                Some(d) => {
                    let at = (starts - SETUP).saturating_sub(d).max(self.tick);
                    self.stall_next(oi, si, StallPhase::Booked, at);
                }
                None => {
                    let s = &mut self.community.days[oi].stalls[si];
                    s.phase = StallPhase::CalledOff;
                    s.note = "no road from the towns".into();
                }
            }
        }
    }

    /// Book the stalls: village shops near the venue with stock and staff
    /// to spare; traders from the towns at a market.
    fn book_stalls(&mut self, oi: usize, l: &Listing) {
        let o = &self.community.days[oi];
        let (day, venue) = (o.day, o.venue);
        let wd = weekday(day);
        let (from, to) = (
            day_start(day) + l.starts - SETUP,
            day_start(day) + l.ends + TEARDOWN,
        );
        let vnode = self.place(venue).node;
        // Staff already running a stall today elsewhere.
        let busy: Vec<ResidentId> = self
            .community
            .days
            .iter()
            .filter(|o| o.day == day)
            .flat_map(|o| o.stalls.iter().filter_map(|s| s.by))
            .collect();
        let mut stalls = vec![];
        for si in 0..self.shops.len() {
            let s = &self.shops[si];
            let sp = s.place;
            if self.shut_now(sp)
                || s.shelf_units < STALL_MIN_UNITS
                || !self.walk_reach(self.place(sp).node)[vnode.index()]
                || self.walk_est(sp, venue) > MAX_WALK
            {
                continue;
            }
            // Staff working that day, one of whom stays behind the counter.
            let mut staff: Vec<(Tick, ResidentId)> = self
                .jobs_at(sp)
                .iter()
                .filter_map(|j| {
                    let j = &self.jobs[j.index()];
                    let r = j.holder?;
                    let ok = j.works_on(wd)
                        && !busy.contains(&r)
                        && !self.life.is_leaving(r)
                        && !matches!(
                            self.resident(r).state,
                            ResState::Care { .. } | ResState::Patient { .. } | ResState::Gone
                        );
                    let ds = day_start(day);
                    let overlap = (ds + j.end_tod)
                        .min(to)
                        .saturating_sub((ds + j.start_tod).max(from));
                    (ok && overlap > 0).then_some((overlap, r))
                })
                .collect();
            if staff.is_empty() {
                continue;
            }
            staff.sort_by_key(|(o, r)| (std::cmp::Reverse(*o), *r));
            let by = staff[0].1;
            let alone = staff.len() == 1;
            let planned = (s.shelf_units / 2).min(STALL_UNITS);
            self.community.next_stall += 1;
            stalls.push(Stall {
                n: self.community.next_stall,
                shop: Some(s.id),
                by: Some(by),
                planned,
                note: if alone {
                    format!(
                        "run by {}; nobody behind {}'s counter meanwhile",
                        self.resident(by).name,
                        s.name
                    )
                } else {
                    format!("run by {}", self.resident(by).name)
                },
                ..Default::default()
            });
        }
        if l.kind == Kind::Market && self.gateway_place().is_some() {
            for k in 0..TRADERS {
                let kind = TRADER_KINDS[(k + day as usize) % TRADER_KINDS.len()];
                self.community.next_stall += 1;
                stalls.push(Stall {
                    n: self.community.next_stall,
                    trader: kind.to_string(),
                    planned: TRADER_UNITS,
                    note: format!("a {kind} from the towns"),
                    ..Default::default()
                });
            }
        }
        self.community.days[oi].stalls = stalls;
    }

    /// Who is going, household by household, and when.
    fn draw_goers(&mut self, oi: usize, l: &Listing) {
        let (day, venue) = (self.community.days[oi].day, self.community.days[oi].venue);
        let wd = weekday(day);
        let school_day = wd < 5;
        let ds = day_start(day);
        let (starts, ends) = (ds + l.starts, ds + l.ends);
        // School hours: no school-age children on a school day.
        let in_school = school_day && l.starts < 15 * HOUR + 30 * MIN;
        let vnode = self.place(venue).node;
        let slots = ((ends - starts) / ROUND) as usize;
        let mut load = vec![0u32; slots.max(1)];
        let cap = self.room_of(&self.community.days[oi]);
        let stall_staff: Vec<ResidentId> = self
            .community
            .days
            .iter()
            .filter(|o| o.day == day)
            .flat_map(|o| o.stalls.iter().filter_map(|s| s.by))
            .collect();
        let rain = self.weather.on && self.weather.now.sky.wet();
        let mut rng = SimRng::stream(self.seed, "calendar", ((l.id as u64) << 32) | day);
        let mut going: Vec<Goer> = vec![];
        let mut book = Book::default();
        for h in 0..self.households.len() {
            let hid = HouseholdId(h as u32);
            let mem = self.present_members(hid);
            // Every household draws, so one household's change leaves the
            // others' draws as they were.
            let roll = rng.below(1000);
            let when = rng.below(1_000_000);
            let stay_roll = rng.below(1_000_000);
            if mem.is_empty() {
                continue;
            }
            let home = self.households[h].home;
            if mem
                .iter()
                .any(|m| needs_constant_care(self.resident(*m).age))
            {
                continue;
            }
            let works = |m: &ResidentId| {
                let r = self.resident(*m);
                stall_staff.contains(m)
                    || r.job.is_some_and(|j| {
                        let j = &self.jobs[j.index()];
                        j.holder == Some(*m) && j.works_on(wd)
                    })
            };
            let adults: Vec<ResidentId> = mem
                .iter()
                .copied()
                .filter(|m| is_adult(self.resident(*m).age) && !works(m))
                .collect();
            let young: Vec<ResidentId> = mem
                .iter()
                .copied()
                .filter(|m| {
                    let r = self.resident(*m);
                    needs_escort(r.age) && !(in_school && r.school.is_some())
                })
                .collect();
            let teens: Vec<ResidentId> = mem
                .iter()
                .copied()
                .filter(|m| {
                    let r = self.resident(*m);
                    !is_adult(r.age) && !needs_escort(r.age) && !(in_school && r.school.is_some())
                })
                .collect();
            if adults.is_empty() && teens.is_empty() {
                continue;
            }
            // Young children only with a grown-up of their own.
            let young = if adults.is_empty() { vec![] } else { young };
            // Would they?
            let n = adults.len().max(1) as u64;
            let soc: u64 = adults
                .iter()
                .map(|a| self.resident(*a).traits.sociable as u64)
                .sum::<u64>()
                / n;
            let homey: u64 = adults
                .iter()
                .map(|a| self.resident(*a).traits.homebody as u64)
                .sum::<u64>()
                / n;
            let mut pm = match l.kind {
                Kind::Market => MARKET_PM,
                Kind::Fete => FETE_PM,
            };
            if soc >= 6 {
                pm += SOCIABLE_PM;
            }
            if homey >= 7 {
                pm = pm.saturating_sub(SOCIABLE_PM);
            }
            if rain {
                pm /= 2;
            }
            if roll >= pm {
                continue;
            }
            // How long, and when.
            let (smin, sspan) = match l.kind {
                Kind::Market => (30 * MIN, 30 * MIN),
                Kind::Fete => (90 * MIN, 60 * MIN),
            };
            let stay = (smin + stay_roll % (sspan / MIN + 1) * MIN).min(ends - starts);
            let latest = ends - stay;
            let arrive = starts + (when % ((latest - starts) / MIN + 1)) * MIN;
            // Can they get there?
            let reach = self.walk_reach(self.place(home).node);
            let walkable = reach[vnode.index()] && self.walk_est(home, venue) <= MAX_WALK;
            if !walkable {
                let by_train = young.is_empty()
                    && teens.is_empty()
                    && self.village_train_by(home, venue, arrive).is_some();
                if !by_train {
                    continue;
                }
            }
            let party: Vec<ResidentId> = adults
                .iter()
                .chain(young.iter())
                .chain(teens.iter())
                .copied()
                .collect();
            let size = party.len() as u32;
            // Room: later if it would be too full then, else not at all.
            let fits = |a: Tick, load: &[u32]| {
                let first = ((a - starts) / ROUND) as usize;
                let last = (((a + stay - 1) - starts) / ROUND) as usize;
                (first..=last.min(load.len() - 1)).all(|i| load[i] + size <= cap)
            };
            let mut at = None;
            let mut t = arrive;
            while t <= latest {
                if fits(t, &load) {
                    at = Some(t);
                    break;
                }
                t += 30 * MIN;
            }
            let Some(a) = at else {
                book.crowded_out += size;
                continue;
            };
            let first = ((a - starts) / ROUND) as usize;
            let last = (((a + stay - 1) - starts) / ROUND) as usize;
            for v in load.iter_mut().take(last + 1).skip(first) {
                *v += size;
            }
            book.households += 1;
            book.planned += size;
            for m in party {
                going.push(Goer {
                    who: m,
                    household: hid,
                    arrive: a,
                    leave: a + stay,
                    state: GoState::Planned,
                    note: String::new(),
                });
            }
        }
        let o = &mut self.community.days[oi];
        o.going = going;
        o.book = book;
    }

    pub(crate) fn on_calendar_step(&mut self, listing: u32, day: u64, stage: u32) {
        let Some(oi) = self.occasion_index(listing, day) else {
            return;
        };
        match stage {
            GATE => self.at_gate(oi),
            OPEN => {
                let o = &mut self.community.days[oi];
                if o.state == State::Arranged {
                    o.state = State::Open;
                    let t = self.tick + ROUND;
                    self.schedule(
                        t,
                        Event::CalendarStep {
                            listing,
                            day,
                            stage: CHECK,
                        },
                    );
                }
            }
            CHECK => {
                if self.community.days[oi].state != State::Open {
                    return;
                }
                let venue = self.community.days[oi].venue;
                if self.shut_now(venue) {
                    let why = format!(
                        "{} {}",
                        self.place(venue).name,
                        self.shut_reason(venue).unwrap_or_default()
                    );
                    self.close_early(oi, &why);
                    return;
                }
                self.note_peak(oi);
                let (_, ends) = self.hours_of(&self.community.days[oi]);
                let t = self.tick + ROUND;
                if t < ends {
                    self.schedule(
                        t,
                        Event::CalendarStep {
                            listing,
                            day,
                            stage: CHECK,
                        },
                    );
                }
            }
            CLOSE => {
                let o = &mut self.community.days[oi];
                if o.state == State::Open {
                    o.state = State::Over;
                }
                self.traders_pack(oi);
            }
            WRAP => self.wrap(oi),
            _ => {}
        }
    }

    fn note_peak(&mut self, oi: usize) {
        let n = self.people_at(&self.community.days[oi]);
        let b = &mut self.community.days[oi].book;
        b.peak = b.peak.max(n);
    }

    /// Two hours before opening: the venue and the weather again.
    fn at_gate(&mut self, oi: usize) {
        if self.community.days[oi].state != State::Arranged {
            return;
        }
        let l = self
            .listing(self.community.days[oi].listing)
            .expect("a listing")
            .clone();
        let was = self.community.days[oi].venue;
        // Already moved under cover: it stays there, whatever the weather,
        // unless that place shuts too.
        let now = if self.community.days[oi].moved {
            if self.shut_now(was) {
                let why = self.shut_reason(was).unwrap_or_default();
                Err(format!("{} {why}", self.place(was).name))
            } else {
                Ok((was, true, String::new()))
            }
        } else {
            self.venue_now(&l)
        };
        match now {
            Err(why) => self.call_off(oi, &why),
            Ok((v, moved, note)) if v != was => {
                let o = &mut self.community.days[oi];
                o.venue = v;
                o.moved = moved;
                o.note = note.clone();
                let day = o.day;
                self.calendar_note(format!("{} on day {day} {note}", l.name));
                self.replan_going(oi);
            }
            Ok(_) => {}
        }
    }

    /// Everyone going (and every stall's runner) re-plans their day.
    fn replan_going(&mut self, oi: usize) {
        let mut hh: Vec<HouseholdId> = self.community.days[oi]
            .going
            .iter()
            .map(|g| g.household)
            .collect();
        for s in &self.community.days[oi].stalls {
            if let Some(r) = s.by {
                hh.push(self.resident(r).household);
            }
        }
        hh.sort();
        hh.dedup();
        let t = self.tick;
        for h in hh {
            self.schedule(t, Event::Replan { household: h });
        }
    }

    /// Called off before it opened.
    fn call_off(&mut self, oi: usize, why: &str) {
        let now = self.tick;
        let o = &mut self.community.days[oi];
        if !o.state.live() {
            return;
        }
        o.state = State::CalledOff;
        // Shop stalls already set up pack up now, not at the hour it would
        // have closed.
        o.closed_at = Some(now);
        o.note = format!("called off: {why}");
        let mut n = 0;
        for g in o.going.iter_mut().filter(|g| g.state == GoState::Planned) {
            g.state = GoState::CalledOff;
            g.note = format!("called off: {why}");
            n += 1;
        }
        o.book.called_off += n;
        for s in o.stalls.iter_mut() {
            if s.phase == StallPhase::Booked {
                s.phase = StallPhase::CalledOff;
            }
        }
        let (listing, day) = (o.listing, o.day);
        let name = self
            .listing(listing)
            .map(|l| l.name.clone())
            .unwrap_or_default();
        self.calendar_note(format!("{name} on day {day} called off: {why}"));
        self.replan_going(oi);
        self.traders_pack(oi);
    }

    /// Closed while open: everyone there leaves, nobody else comes, the
    /// stalls pack up.
    fn close_early(&mut self, oi: usize, why: &str) {
        let now = self.tick;
        let o = &mut self.community.days[oi];
        if o.state != State::Open {
            return;
        }
        o.state = State::ClosedEarly;
        o.closed_at = Some(now);
        o.note = format!("closed early: {why}");
        let mut n = 0;
        for g in o.going.iter_mut().filter(|g| g.state == GoState::Planned) {
            g.state = GoState::CalledOff;
            g.note = format!("closed early: {why}");
            n += 1;
        }
        o.book.called_off += n;
        for s in o.stalls.iter_mut() {
            if s.phase == StallPhase::Booked {
                s.phase = StallPhase::CalledOff;
            }
        }
        let listing = o.listing;
        let name = self
            .listing(listing)
            .map(|l| l.name.clone())
            .unwrap_or_default();
        self.calendar_note(format!("{name} closed early at {}: {why}", fmt_clock(now)));
        self.note_peak(oi);
        self.replan_going(oi);
        self.traders_pack(oi);
    }

    /// The day's record finished: stalls whose runner never came.
    fn wrap(&mut self, oi: usize) {
        let o = &mut self.community.days[oi];
        if o.state.live() {
            o.state = State::Over;
        }
        for s in o.stalls.iter_mut() {
            if s.shop.is_some() && s.phase == StallPhase::Booked {
                s.phase = StallPhase::NoShow;
                s.note = format!("{}; nobody came to run it", s.note);
            }
        }
    }

    // ------------------------------------------------------------ visits

    /// Markets and fêtes someone in `people` is going to on `day`, as
    /// booked visits: (who, venue, arrival, no day off). Those already
    /// there stay to the end of their visit when their day is re-planned.
    pub(crate) fn events_on(
        &self,
        day: u64,
        people: &[ResidentId],
    ) -> Vec<(ResidentId, PlaceId, Tick, bool)> {
        let mut v = vec![];
        for o in self.community.days.iter().filter(|o| o.day == day) {
            for g in &o.going {
                if !people.contains(&g.who) || self.is_gone(g.who) || g.leave <= self.tick {
                    continue;
                }
                let on = match g.state {
                    GoState::Planned => o.state.live(),
                    GoState::Came => {
                        o.state.live() && self.resident(g.who).state == ResState::At(o.venue)
                    }
                    _ => false,
                };
                if on {
                    v.push((g.who, o.venue, g.arrive, false));
                }
            }
        }
        v
    }

    /// When `who` leaves a market or fête at `place` they arrive at at
    /// `slot`, if that is what the visit is (a grown-up bringing a child
    /// counts: the child's visit).
    pub(crate) fn event_visit_for(
        &self,
        who: ResidentId,
        place: PlaceId,
        slot: Tick,
    ) -> Option<Tick> {
        let mut any = None;
        for o in self
            .community
            .days
            .iter()
            .filter(|o| o.venue == place && o.day == day_of(slot))
        {
            for g in o.going.iter().filter(|g| g.arrive == slot) {
                if g.who == who {
                    return Some(g.leave);
                }
                any = any.or(Some(g.leave));
            }
        }
        any
    }

    /// `who` is at `place` after a market or fête there that is over for
    /// them (their visit done, or the day closed early): nothing keeps them
    /// there, so a re-planned day takes them home first rather than leave
    /// them standing at the venue until their next errand.
    pub(crate) fn done_at_event(&self, who: ResidentId, place: PlaceId) -> bool {
        let day = day_of(self.tick);
        let mut came = false;
        for o in self
            .community
            .days
            .iter()
            .filter(|o| o.day == day && o.venue == place)
        {
            for g in o.going.iter().filter(|g| g.who == who) {
                match g.state {
                    GoState::Came if o.state.live() && g.leave > self.tick => return false,
                    GoState::Came => came = true,
                    _ => {}
                }
            }
        }
        came
    }

    /// A household going to a market today, not yet there: its shopping is
    /// done at the stalls, so nobody is sent to the shop.
    pub(crate) fn shops_at_market(&self, h: HouseholdId, day: u64) -> bool {
        self.community.days.iter().any(|o| {
            o.day == day
                && o.state.live()
                && self
                    .listing(o.listing)
                    .is_some_and(|l| l.kind == Kind::Market)
                && o.going.iter().any(|g| {
                    g.household == h
                        && g.state == GoState::Planned
                        && is_adult(self.resident(g.who).age)
                })
        })
    }

    /// The goer record of `rid` arriving at `venue` today.
    fn goer_at(&self, rid: ResidentId, venue: PlaceId) -> Option<(usize, usize)> {
        let day = day_of(self.tick);
        self.community
            .days
            .iter()
            .enumerate()
            .filter(|(_, o)| o.day == day && o.venue == venue)
            .find_map(|(oi, o)| {
                o.going
                    .iter()
                    .position(|g| g.who == rid && g.state == GoState::Planned)
                    .map(|gi| (oi, gi))
            })
    }

    /// `rid` has reached `to` for a market or fête. True if they were
    /// turned away (their day moves on and is re-planned).
    pub(crate) fn event_arrived(&mut self, rid: ResidentId, to: PlaceId, seq: u64) -> bool {
        let tick = self.tick;
        let Some((oi, gi)) = self.goer_at(rid, to) else {
            // Called off or closed on the way, or moved elsewhere.
            let why = self
                .community
                .days
                .iter()
                .rev()
                .find(|o| o.day == day_of(tick) && o.going.iter().any(|g| g.who == rid))
                .map(|o| o.note.clone())
                .filter(|n| !n.is_empty())
                .unwrap_or_else(|| "nothing on here now".into());
            self.turn_away(rid, None, &why);
            return true;
        };
        let o = &self.community.days[oi];
        let listing = o.listing;
        let l = self.listing(listing).expect("a listing").clone();
        // Who comes in with them.
        let r = self.resident(rid);
        let leg = r.plan.get(r.plan_idx as usize).cloned();
        let kids: Vec<usize> = leg
            .map(|a| {
                o.going
                    .iter()
                    .enumerate()
                    .filter(|(_, g)| {
                        a.carry.contains(&g.who)
                            && g.state == GoState::Planned
                            && self.here_or_coming(g.who, to)
                    })
                    .map(|(i, _)| i)
                    .collect()
            })
            .unwrap_or_default();
        let party = 1 + kids.len() as u32;
        if !o.state.live() {
            let why = o.note.clone();
            self.turn_away(rid, Some((oi, gi, kids)), &why);
            return true;
        }
        if self.people_at(o) + party > self.room_of(o) {
            let why = format!("{} was full", l.name);
            self.turn_away(rid, Some((oi, gi, kids)), &why);
            return true;
        }
        let hid = self.resident(rid).household;
        let adult = is_adult(self.resident(rid).age);
        let organiser = self.organiser(listing);
        // A grown-up pays at the gate of a fête.
        if adult && l.admission_p > 0 {
            if self.households[hid.index()].cash_p < l.admission_p {
                let why = "could not afford the admission".to_string();
                self.turn_away(rid, Some((oi, gi, kids)), &why);
                return true;
            }
            let paid = self.move_money(
                Account::Household(hid),
                organiser,
                l.admission_p,
                "fête admission",
                None,
            );
            self.community.days[oi].book.admissions_p += paid;
        }
        {
            let o = &mut self.community.days[oi];
            o.going[gi].state = GoState::Came;
            o.book.came += 1;
            for k in &kids {
                o.going[*k].state = GoState::Came;
                o.book.came += 1;
            }
        }
        let mut note = format!("at {} ({})", l.name, self.place(to).name);
        if adult {
            match l.kind {
                Kind::Market => {
                    let list = self.households[hid.index()].shop_list;
                    let want = if list > 0 {
                        list
                    } else {
                        let mut rng =
                            SimRng::stream(self.seed, "stallbuy", ((rid.0 as u64) << 32) | seq);
                        1 + rng.below(2) as i64
                    };
                    let got = self.buy_at_stalls(oi, rid, want, seq);
                    if got > 0 {
                        note = format!("bought {got} at {}", l.name);
                    }
                    if got == 0 || self.households[hid.index()].shop_list > 0 {
                        // Nothing (or not enough) left: shop elsewhere.
                        self.community.days[oi].book.short += 1;
                        note = format!("{note}; not enough on the stalls, will try a shop");
                        let t = self.tick;
                        self.schedule(t, Event::Replan { household: hid });
                    }
                }
                Kind::Fete => {
                    let spent = if self.households[hid.index()].cash_p >= FETE_SPEND_P {
                        self.move_money(
                            Account::Household(hid),
                            organiser,
                            FETE_SPEND_P,
                            "fête teas and tombola",
                            None,
                        )
                    } else {
                        0
                    };
                    self.community.days[oi].book.spend_p += spent;
                    let mut rng =
                        SimRng::stream(self.seed, "stallbuy", ((rid.0 as u64) << 32) | seq);
                    if rng.chance(50) {
                        self.buy_at_stalls(oi, rid, 1, seq);
                    }
                }
            }
        }
        self.note_peak(oi);
        self.residents[rid.index()].today.social = true;
        self.residents[rid.index()].last_note = note.clone();
        self.log(format!("{rid} {note}"));
        false
    }

    /// Turned away at the gate (or nothing on): their day moves on and is
    /// re-planned from here.
    fn turn_away(&mut self, rid: ResidentId, at: Option<(usize, usize, Vec<usize>)>, why: &str) {
        let tick = self.tick;
        if let Some((oi, gi, kids)) = at {
            let o = &mut self.community.days[oi];
            o.going[gi].state = GoState::TurnedAway;
            o.going[gi].note = why.to_string();
            o.book.turned_away += 1;
            for k in kids {
                o.going[k].state = GoState::TurnedAway;
                o.going[k].note = why.to_string();
                o.book.turned_away += 1;
            }
        }
        let note = format!("turned away: {why}");
        self.log(format!("{rid} {note}"));
        let r = &mut self.residents[rid.index()];
        r.today.missed += 1;
        r.exception(tick, note.clone());
        r.last_note = note;
        r.plan_idx += 1;
        let hh = r.household;
        self.schedule_next(rid);
        self.schedule(tick, Event::Replan { household: hh });
    }

    /// Buy up to `want` from the stalls trading at day `oi`, starting at
    /// one drawn by lot. Returns how many were bought.
    fn buy_at_stalls(&mut self, oi: usize, rid: ResidentId, want: i64, seq: u64) -> i64 {
        let hid = self.resident(rid).household;
        let open: Vec<usize> = (0..self.community.days[oi].stalls.len())
            .filter(|si| self.stall_selling(oi, *si))
            .collect();
        if open.is_empty() {
            return 0;
        }
        let mut rng = SimRng::stream(self.seed, "stallpick", ((rid.0 as u64) << 32) | seq);
        let first = rng.below(open.len() as u64) as usize;
        let mut got = 0;
        for k in 0..open.len() {
            let si = open[(first + k) % open.len()];
            let left = want - got;
            if left <= 0 {
                break;
            }
            let s = &self.community.days[oi].stalls[si];
            let (n, shop) = (s.n, s.shop);
            let price = match shop {
                Some(sh) => self.shops[sh.index()].price_p.max(1),
                None => TRADER_PRICE_P,
            };
            let cash = self.households[hid.index()].cash_p;
            let qty = left.min(s.units).min(cash / price);
            if qty <= 0 {
                continue;
            }
            let pay = qty * price;
            let till = match shop {
                Some(sh) => Account::ShopTill(sh),
                None => Account::External,
            };
            self.move_money(Account::Household(hid), till, pay, "market sale", None);
            {
                let s = &mut self.community.days[oi].stalls[si];
                s.units -= qty;
                s.sold += qty;
                s.takings_p += pay;
            }
            let hh = &mut self.households[hid.index()];
            hh.pantry_units += qty;
            hh.shop_list = (hh.shop_list - qty).max(0);
            self.transfer(
                Ledger::Stock,
                Account::Stall(n),
                Account::Pantry(hid),
                qty,
                "market sale",
                None,
            );
            match shop {
                Some(sh) => {
                    self.shops[sh.index()].sales_units += qty as u64;
                    self.book_sale(sh, hid, qty, pay);
                }
                // A trader's: the household's food spending all the same.
                None if self.finance.enabled => self.budget_mut(hid).week.food_p += pay,
                None => {}
            }
            let b = &mut self.community.days[oi].book;
            b.sales_units += qty;
            b.sales_p += pay;
            got += qty;
        }
        got
    }

    /// Is stall `si` of day `oi` selling now: set up, goods on it, and
    /// (a shop's) its runner there?
    fn stall_selling(&self, oi: usize, si: usize) -> bool {
        let o = &self.community.days[oi];
        let s = &o.stalls[si];
        s.phase == StallPhase::Trading
            && s.units > 0
            && s.by
                .is_none_or(|r| self.resident(r).state == ResState::At(o.venue))
    }

    /// Kept in by the weather at the door (a fête).
    pub(crate) fn event_stayed_in(&mut self, rid: ResidentId, venue: PlaceId) {
        if let Some((oi, gi)) = self.goer_at(rid, venue) {
            let o = &mut self.community.days[oi];
            o.going[gi].state = GoState::StayedIn;
            o.going[gi].note = "stayed in for the weather".into();
            o.book.stayed_in += 1;
        }
    }

    /// Is leg `idx` of `rid`'s plan to a fête (which the weather can put
    /// them off)?
    pub(crate) fn fete_leg(&self, rid: ResidentId, idx: usize) -> bool {
        let r = self.resident(rid);
        let Some(a) = r.plan.get(idx) else {
            return false;
        };
        a.purpose == Purpose::Event
            && self.community.days.iter().any(|o| {
                o.venue == a.dest
                    && o.day == day_of(self.tick)
                    && self
                        .listing(o.listing)
                        .is_some_and(|l| l.kind == Kind::Fete)
            })
    }

    // ------------------------------------------------------------ stalls

    /// A shop worker's stall today: (shop, venue, from, to, fetch the stock
    /// first). The venue is the shop itself for a runner bringing back
    /// what is left after their day was cut short.
    pub(crate) fn stall_duty(
        &self,
        who: ResidentId,
        day: u64,
    ) -> Option<(PlaceId, PlaceId, Tick, Tick, bool)> {
        for o in self.community.days.iter().filter(|o| o.day == day) {
            for s in o.stalls.iter().filter(|s| s.by == Some(who)) {
                let shop = self.shops[s.shop?.index()].place;
                let l = self.listing(o.listing)?;
                let ds = day_start(day);
                let (from, to) = (ds + l.starts - SETUP, ds + l.ends + TEARDOWN);
                match (o.state.live(), s.phase) {
                    (true, StallPhase::Booked) => return Some((shop, o.venue, from, to, true)),
                    (_, StallPhase::Coming | StallPhase::Trading) => {
                        let to = o.closed_at.map_or(to, |c| (c + TEARDOWN).min(to));
                        return Some((shop, o.venue, from, to, false));
                    }
                    (_, StallPhase::Packed) if s.units > 0 => {
                        return Some((shop, shop, self.tick, self.tick + 10 * MIN, false));
                    }
                    _ => {}
                }
            }
        }
        None
    }

    /// Is `who` away running a stall at tick `t` (not behind their shop's
    /// counter)?
    pub(crate) fn on_stall_at(&self, who: ResidentId, t: Tick) -> bool {
        if self.community.days.is_empty() {
            return false;
        }
        let day = day_of(t);
        self.stall_duty(who, day)
            .is_some_and(|(shop, venue, from, to, _)| venue != shop && t >= from && t < to)
    }

    /// The workplace `rid` is on shift for at `place`: their shop, at the
    /// venue of a stall they run today.
    pub(crate) fn site_for(&self, rid: ResidentId, place: PlaceId) -> PlaceId {
        if self.community.days.is_empty() {
            return self.work_site(place);
        }
        let day = day_of(self.tick);
        for o in self
            .community
            .days
            .iter()
            .filter(|o| o.day == day && o.venue == place)
        {
            for s in o.stalls.iter().filter(|s| s.by == Some(rid)) {
                if let Some(sh) = s.shop {
                    return self.shops[sh.index()].place;
                }
            }
        }
        self.work_site(place)
    }

    /// `rid` leaves `here`: a stall's runner setting off from the shop
    /// with the stock, or leaving the venue with what is left.
    pub(crate) fn stall_left(&mut self, rid: ResidentId, here: PlaceId) {
        if self.community.days.is_empty() {
            return;
        }
        let day = day_of(self.tick);
        for oi in 0..self.community.days.len() {
            if self.community.days[oi].day != day {
                continue;
            }
            for si in 0..self.community.days[oi].stalls.len() {
                let o = &self.community.days[oi];
                let s = &o.stalls[si];
                if s.by != Some(rid) {
                    continue;
                }
                let Some(sh) = s.shop else { continue };
                let shop = self.shops[sh.index()].place;
                let (n, phase, planned) = (s.n, s.phase, s.planned);
                let (venue, live) = (o.venue, o.state.live());
                let (_, ends) = self.hours_of(o);
                if phase == StallPhase::Booked && here == shop && live && self.tick < ends {
                    let take = planned.min(self.shops[sh.index()].shelf_units).max(0);
                    self.shops[sh.index()].shelf_units -= take;
                    self.transfer(
                        Ledger::Stock,
                        Account::Shelf(sh),
                        Account::Stall(n),
                        take,
                        "taken to the market stall",
                        None,
                    );
                    let s = &mut self.community.days[oi].stalls[si];
                    s.units += take;
                    s.brought += take;
                    s.phase = StallPhase::Coming;
                } else if matches!(phase, StallPhase::Trading | StallPhase::Coming) && here == venue
                {
                    self.community.days[oi].stalls[si].phase = StallPhase::Packed;
                }
            }
        }
    }

    /// `rid` reaches `to`: a stall's runner setting up at the venue, or
    /// bringing back what is left to the shop.
    pub(crate) fn stall_reached(&mut self, rid: ResidentId, to: PlaceId) {
        if self.community.days.is_empty() {
            return;
        }
        for oi in 0..self.community.days.len() {
            for si in 0..self.community.days[oi].stalls.len() {
                let o = &self.community.days[oi];
                let s = &o.stalls[si];
                if s.by != Some(rid) {
                    continue;
                }
                let Some(sh) = s.shop else { continue };
                let shop = self.shops[sh.index()].place;
                let (n, phase, units) = (s.n, s.phase, s.units);
                let (venue, live, listing) = (o.venue, o.state.live(), o.listing);
                if phase == StallPhase::Coming && to == venue {
                    if live {
                        let kind = self.listing(listing).map(|l| l.kind);
                        let fee = if kind == Some(Kind::Market) {
                            let org = self.organiser(listing);
                            self.move_money(
                                Account::ShopTill(sh),
                                org,
                                PITCH_FEE_P,
                                "market pitch fee",
                                None,
                            )
                        } else {
                            0
                        };
                        let o = &mut self.community.days[oi];
                        o.book.fees_p += fee;
                        o.stalls[si].fee_p += fee;
                        o.stalls[si].phase = StallPhase::Trading;
                    } else {
                        self.community.days[oi].stalls[si].phase = StallPhase::Packed;
                    }
                } else if phase == StallPhase::Packed && to == shop {
                    self.shops[sh.index()].shelf_units += units;
                    self.transfer(
                        Ledger::Stock,
                        Account::Stall(n),
                        Account::Shelf(sh),
                        units,
                        "back from the market stall",
                        None,
                    );
                    let s = &mut self.community.days[oi].stalls[si];
                    s.units = 0;
                    s.phase = StallPhase::Gone;
                }
            }
        }
    }

    // ------------------------------------------------------------ traders

    fn stall_next(&mut self, oi: usize, si: usize, phase: StallPhase, t: Tick) {
        let s = &mut self.community.days[oi].stalls[si];
        s.phase = phase;
        s.step += 1;
        let (stall, step) = (s.n, s.step);
        self.schedule(t, Event::StallStep { stall, step });
    }

    fn stall_index(&self, n: u32) -> Option<(usize, usize)> {
        self.community
            .days
            .iter()
            .enumerate()
            .find_map(|(oi, o)| o.stalls.iter().position(|s| s.n == n).map(|si| (oi, si)))
    }

    pub(crate) fn on_stall_step(&mut self, stall: u32, step: u64) {
        let Some((oi, si)) = self.stall_index(stall) else {
            return;
        };
        let s = &self.community.days[oi].stalls[si];
        if s.step != step || s.shop.is_some() {
            return;
        }
        match s.phase {
            StallPhase::Booked => self.trader_cross_in(oi, si),
            StallPhase::Coming => self.trader_set_up(oi, si),
            StallPhase::Packed => self.trader_home(oi, si),
            StallPhase::Going => self.trader_cross_out(oi, si),
            _ => {}
        }
    }

    fn trader_cross_in(&mut self, oi: usize, si: usize) {
        let live = self.community.days[oi].state.live();
        if !live {
            self.community.days[oi].stalls[si].phase = StallPhase::CalledOff;
            return;
        }
        if let Some(why) = self.road_shut_why() {
            let s = &mut self.community.days[oi].stalls[si];
            s.phase = StallPhase::CalledOff;
            s.note = format!("{}; did not come: {why}", s.note);
            return;
        }
        let venue = self.community.days[oi].venue;
        let Some(gw) = self.gateway_place() else {
            self.community.days[oi].stalls[si].phase = StallPhase::CalledOff;
            return;
        };
        let d = match self.drive_ticks(gw, venue) {
            Ok(d) => d,
            Err(why) => {
                let s = &mut self.community.days[oi].stalls[si];
                s.phase = StallPhase::CalledOff;
                s.note = format!("{}; did not come: {why}", s.note);
                return;
            }
        };
        let (n, units) = {
            let s = &self.community.days[oi].stalls[si];
            (s.n, s.planned)
        };
        self.transfer(
            Ledger::Stock,
            Account::External,
            Account::Stall(n),
            units,
            "brought from the towns",
            None,
        );
        {
            let s = &mut self.community.days[oi].stalls[si];
            s.units += units;
            s.brought += units;
        }
        self.gateway_vehicle(true);
        let t = self.tick + d;
        self.stall_next(oi, si, StallPhase::Coming, t);
    }

    fn trader_set_up(&mut self, oi: usize, si: usize) {
        let o = &self.community.days[oi];
        let (live, listing) = (o.state.live(), o.listing);
        if !live {
            // Called off on the way: straight home.
            self.trader_home(oi, si);
            return;
        }
        let org = self.organiser(listing);
        let fee = self.move_money(
            Account::External,
            org,
            PITCH_FEE_P,
            "market pitch fee",
            None,
        );
        let o = &mut self.community.days[oi];
        o.book.fees_p += fee;
        o.stalls[si].fee_p += fee;
        o.stalls[si].phase = StallPhase::Trading;
        o.stalls[si].step += 1;
        // Closed while they drove in and set up? Pack up at once.
        if !self.community.days[oi].state.live() {
            let t = self.tick + TEARDOWN;
            self.stall_next(oi, si, StallPhase::Packed, t);
        }
    }

    /// At closing (or when the day ends early): traders pack up, then
    /// drive home.
    fn traders_pack(&mut self, oi: usize) {
        let live = self.community.days[oi].state.live();
        for si in 0..self.community.days[oi].stalls.len() {
            let s = &self.community.days[oi].stalls[si];
            if s.shop.is_some() {
                continue;
            }
            match s.phase {
                StallPhase::Trading => {
                    let t = self.tick + TEARDOWN;
                    self.stall_next(oi, si, StallPhase::Packed, t);
                }
                StallPhase::Booked if !live => {
                    // Never set off: the step waiting for them is stale.
                    let s = &mut self.community.days[oi].stalls[si];
                    s.phase = StallPhase::CalledOff;
                    s.step += 1;
                }
                _ => {}
            }
        }
    }

    /// Drive from the venue to the boundary.
    fn trader_home(&mut self, oi: usize, si: usize) {
        let venue = self.community.days[oi].venue;
        let d = self
            .gateway_place()
            .and_then(|g| self.drive_ticks(venue, g).ok())
            .unwrap_or(RETRY);
        let t = self.tick + d;
        self.stall_next(oi, si, StallPhase::Going, t);
    }

    fn trader_cross_out(&mut self, oi: usize, si: usize) {
        if let Some(why) = self.road_shut_why() {
            let t = self.tick + RETRY;
            self.community.days[oi].stalls[si].note = format!(
                "a {} from the towns; waiting at the boundary: {why}",
                self.community.days[oi].stalls[si].trader
            );
            self.stall_next(oi, si, StallPhase::Going, t);
            return;
        }
        let (n, units) = {
            let s = &self.community.days[oi].stalls[si];
            (s.n, s.units)
        };
        if units > 0 {
            self.transfer(
                Ledger::Stock,
                Account::Stall(n),
                Account::External,
                units,
                "taken back to the towns",
                None,
            );
        }
        let s = &mut self.community.days[oi].stalls[si];
        s.units = 0;
        s.phase = StallPhase::Gone;
        s.note = format!("a {} from the towns", s.trader);
        self.gateway_vehicle(false);
    }

    // ------------------------------------------------------------ panels

    /// Lines for a venue's panel: what is on there.
    pub fn community_lines(&self, place: PlaceId) -> Vec<String> {
        let mut out = vec![];
        let today = day_of(self.tick);
        for o in self
            .community
            .days
            .iter()
            .filter(|o| o.day == today && o.venue == place)
        {
            out.extend(self.occasion_lines(o));
        }
        for l in self
            .community
            .list
            .iter()
            .filter(|l| l.venue == place || l.wet_venue == Some(place))
        {
            if let Some(d) = (today..today + 60).find(|d| {
                l.falls_on(*d) && !l.off_days.contains(d) && self.occasion(l.id, *d).is_none()
            }) {
                out.push(format!(
                    "Next: {} ({}), {}",
                    l.name,
                    l.kind.label(),
                    span(d, l.starts, l.ends)
                ));
            }
        }
        out
    }

    /// A day's lines.
    pub fn occasion_lines(&self, o: &Occasion) -> Vec<String> {
        let Some(l) = self.listing(o.listing) else {
            return vec![];
        };
        let state = match o.state {
            State::Arranged => "arranged".to_string(),
            State::Open => format!("open: {} here now", self.people_at(o)),
            State::Over => "over".to_string(),
            State::CalledOff => o.note.clone(),
            State::ClosedEarly => o.note.clone(),
        };
        let mut out = vec![format!(
            "{} at {}, {}: {state}",
            l.name,
            self.place(o.venue).name,
            span(o.day, l.starts, l.ends)
        )];
        if o.moved && o.state.live() {
            out.push(o.note.clone());
        }
        let b = &o.book;
        out.push(format!(
            "{} going from {} households, {} came, {} turned away, {} stayed in, {} kept away by the crowd; most at once {} of {}",
            b.planned, b.households, b.came, b.turned_away, b.stayed_in, b.crowded_out, b.peak, self.room_of(o)
        ));
        let money = crate::economy::money;
        out.push(format!(
            "Stalls sold {} for {}; admissions {}, teas and tombola {}, pitch fees {}",
            b.sales_units,
            money(b.sales_p),
            money(b.admissions_p),
            money(b.spend_p),
            money(b.fees_p)
        ));
        for s in &o.stalls {
            let who = match s.shop {
                Some(sh) => self.shops[sh.index()].name.clone(),
                None => format!("Trader ({})", s.trader),
            };
            out.push(format!(
                "  {who}: {:?}, brought {}, sold {}, {} left; {}",
                s.phase, s.brought, s.sold, s.units, s.note
            ));
        }
        out
    }

    /// Lines for the village panel.
    pub fn community_village_lines(&self) -> Vec<String> {
        if self.community == Community::default() {
            return vec![];
        }
        let today = day_of(self.tick);
        let tod = self.tick % TICKS_PER_DAY;
        let mut out = vec![];
        for l in self.community.list.iter().filter(|l| l.stopped.is_none()) {
            // Today's counts until it ends (or is called off).
            let next = (today..today + 60).find(|d| {
                l.falls_on(*d)
                    && !l.off_days.contains(d)
                    && (*d > today
                        || (tod < l.ends && self.occasion(l.id, *d).is_none_or(|o| o.state.live())))
            });
            let when = match next {
                Some(d) if d == today => {
                    format!(", today {} to {}", fmt_clock(l.starts), fmt_clock(l.ends))
                }
                Some(d) => format!(", next {}", span(d, l.starts, l.ends)),
                None => String::new(),
            };
            out.push(format!(
                "{} {}: {} at {}{when}",
                l.id,
                l.name,
                l.kind.label(),
                self.place(l.venue).name,
            ));
        }
        out
    }

    // ------------------------------------------------------------ checks

    pub(crate) fn calendar_violations(
        &self,
        bal: &std::collections::BTreeMap<Account, i64>,
    ) -> Vec<String> {
        let mut v = vec![];
        let mut ns: Vec<u32> = vec![];
        for o in &self.community.days {
            let name = self
                .listing(o.listing)
                .map(|l| l.name.clone())
                .unwrap_or_else(|| format!("listing {}", o.listing));
            if self.listing(o.listing).is_none() {
                v.push(format!("{name} day {} has no listing", o.day));
                continue;
            }
            for s in &o.stalls {
                ns.push(s.n);
                if s.units < 0 || s.sold > s.brought || s.brought - s.sold < s.units {
                    v.push(format!(
                        "{name} day {} stall {}: brought {}, sold {}, holds {}",
                        o.day, s.n, s.brought, s.sold, s.units
                    ));
                }
                if bal.get(&Account::Stall(s.n)).copied().unwrap_or(0) != s.units {
                    v.push(format!("stall {} disagrees with the stock ledger", s.n));
                }
                if s.phase == StallPhase::Gone && s.units != 0 {
                    v.push(format!("stall {} gone with goods on it", s.n));
                }
            }
            let mut who: Vec<ResidentId> = o.going.iter().map(|g| g.who).collect();
            let n = who.len();
            who.sort();
            who.dedup();
            if who.len() != n {
                v.push(format!("{name} day {}: someone is listed twice", o.day));
            }
            if o.book.peak > self.room_of(o) {
                v.push(format!(
                    "{name} day {}: {} at once, more than {} it holds",
                    o.day,
                    o.book.peak,
                    self.room_of(o)
                ));
            }
            if o.state == State::CalledOff && o.going.iter().any(|g| g.state == GoState::Came) {
                v.push(format!(
                    "{name} day {}: called off, yet someone came",
                    o.day
                ));
            }
        }
        let n = ns.len();
        ns.sort();
        ns.dedup();
        if ns.len() != n {
            v.push("two stalls share a number".into());
        }
        if ns.last().is_some_and(|m| *m > self.community.next_stall) {
            v.push("a stall numbered past the last given".into());
        }
        v
    }
}

#[cfg(test)]
#[path = "calendar_tests.rs"]
mod tests;
