//! Fires in homes and the fire service (SYS-11 fire; T-08 part 2,
//! Section 33).
//!
//! **Fires.** With fires on (`SetFires`), any occupied home can catch fire:
//! 26,180 dwelling fires in England in the year to March 2026 among 25.83
//! million dwellings, one real year's chance spread over the village's
//! 28-day year (time of day evenly, a design call). The fixtures start
//! fires on purpose (`World::start_fire_now`). Someone at home hears the
//! smoke alarm and calls 999 two minutes in; with nobody home a neighbour
//! notices after ten (both design calls). Control takes 1 min 26 s to
//! handle the call (Home Office, primary fires, year to March 2026).
//!
//! **How far it spreads** depends on when the first engine gets there. Of
//! England's dwelling fires 29% had no fire damage (put out before the
//! engine came), 34% stayed with the item first ignited, 22% in the room
//! and 14% went further. Each fire draws when it would leave the item (4
//! to 16 minutes after it started) and the room (1 to 7 minutes after
//! that): with an engine at the England average (8 min 15 s after a call
//! two minutes in) the shares come out as published. The statistics do not
//! say how fast fires grow, so the spread of times is a design call that
//! reproduces the shares at the average response; the later an engine
//! comes, the further the fire has gone.
//!
//! **Damage**: the Home Office's property damage per primary fire, £29,200
//! (year to March 2020), shared out by extent: £2,000 at the item, £34,180
//! for a room, £2,083 a square metre of the home's floor beyond the room
//! (a 72 m² cottage, £150,000), in 2019 money brought to the village's
//! prices. The insurer pays all but a £250 excess. A room takes three
//! months to put right and a whole home a year (design calls; the village
//! day stands for 13 real ones, as for floods); the family lives in a
//! caravan on the drive meanwhile (as after a flood).
//!
//! **The county's fire engine** is wholetime and based in the towns: 1 min
//! 33 s to turn out (the national average turnout), the county road on blue
//! lights, then the village roads by the real route.
//!
//! **A village fire station** (`ec.fire_station`) has one engine crewed by
//! villagers on call, the usual rural station in England: up to eight
//! adults (18 to 55) whose homes are within five minutes' walk of it are
//! on its roster (Hereford & Worcester's on-call rules: available means
//! within five minutes' travel of the station). When a call comes, every
//! one of them who is in the village within five minutes' walk, and not
//! the only adult left with a young child, is paged and walks there; the engine
//! goes when four are in and kitted up (a minute; four on any appliance),
//! and must be mobile within six minutes or control sends another. Those
//! who come after the crew is made up go back. Crews are paid the 2025 NJC
//! on-call rates: a £5,832 a year retainer, £17.75 an hour on a call and
//! £5.12 for each call-out, by the council whose village the station is in.
//!
//! **Sharing** (`ShareStation`): a council can agree to have another
//! council's villages covered by its station, the other paying an agreed
//! share of the station's pay each week. A station answers calls in its
//! own council's villages and its partners'. Control sends whichever
//! engine would get there first by the open roads: a covering station
//! with a crew to hand, or the county's. With no open road from anywhere,
//! the county's engine comes out and waits on the county road at the edge
//! of the village, going in as soon as a way opens; a call waiting for an
//! engine is looked at again when one comes free, when the roads change
//! and every five minutes. Two parents on call at home with their young
//! children are never both paged. A station gets its engine and crew as
//! soon as it is built; the roster is topped up each payday.

use crate::emergency::{Dest, Note, Responder, Service, Stage};
use crate::model::*;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_hm, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Route, SimRng, Tick};

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;

// ---------------------------------------------------------------- how often

/// Dwelling fires attended in England, year ending March 2026.
pub const DWELLING_FIRES: u64 = 26_180;
/// Dwellings in England, 31 March 2025.
pub const DWELLINGS: u64 = 25_830_000;

/// The chance (per billion) that an occupied home catches fire on one of
/// the village's days: a real year's chance over its 28-day year.
pub fn daily_risk_per_billion() -> u64 {
    DWELLING_FIRES * 1_000_000_000 / DWELLINGS / ec_sim_folk::life::YEAR_DAYS
}

// ------------------------------------------------------ spotting and turnout

/// Fire to 999 call with someone at home (the smoke alarm).
pub const SPOTTED: Tick = 2 * MIN;
/// With nobody at home: a neighbour or someone passing notices.
pub const SPOTTED_EMPTY: Tick = 10 * MIN;
/// Call handling, 1 min 26 s.
pub const CALL_HANDLING: Tick = 86;
/// A wholetime crew's turnout, 1 min 33 s.
pub const TURNOUT_WHOLETIME: Tick = 93;
/// On call: within five minutes' travel of the station.
pub const ON_CALL_REACH: Tick = 5 * MIN;
/// Dressing and getting aboard once at the station.
pub const KIT_UP: Tick = MIN;
/// The engine must be mobile within six minutes of the page.
pub const MOBILE_BY: Tick = 6 * MIN;
/// Crew on any appliance.
pub const CREW: usize = 4;
/// Places on a station's roster (a design call).
pub const POSTS: usize = 8;
/// Ages that can be on call (a design call).
pub const ON_CALL_AGES: (u32, u32) = (18, 55);
/// A call waiting for an engine is looked at again this often.
pub const RETRY: Tick = 5 * MIN;

// ----------------------------------------------------------------- spread

/// Of every thousand dwelling fires, those with no fire damage.
pub const NO_FIRE_DAMAGE_PER_MILLE: u64 = 290;
/// When it leaves the item first ignited, after it started.
pub const ROOM_AFTER: (Tick, Tick) = (4 * MIN, 16 * MIN);
/// When it leaves the room, after it left the item.
pub const BEYOND_AFTER: (Tick, Tick) = (MIN, 7 * MIN);

// ------------------------------------------------------------- money (pence)

/// NJC on-call rates from 1 July 2025: retainer a year, an hour on a
/// call, each call-out.
pub const RETAINER_P_2025: i64 = 583_200;
pub const HOURLY_P_2025: i64 = 1_775;
pub const DISTURBANCE_P_2025: i64 = 512;
/// A new fire engine (West Sussex, March 2026: £4.8m for 12).
pub const ENGINE_P: i64 = 40_000_000;
/// The bill by extent, in 2019 money (the year to March 2020).
pub const ITEM_P_2019: i64 = 200_000;
pub const ROOM_P_2019: i64 = 3_418_000;
pub const BEYOND_P_M2_2019: i64 = 208_300;
/// What the owner pays of the bill.
pub const EXCESS_P: i64 = 25_000;
/// Putting it right (real days): a room, a whole home.
pub const ROOM_REPAIR_DAYS: i64 = 91;
pub const BEYOND_REPAIR_DAYS: i64 = 365;

pub fn retainer_week_p() -> i64 {
    crate::eras::buys_in_base(RETAINER_P_2025, 2025) / 52
}
pub fn hourly_p() -> i64 {
    crate::eras::buys_in_base(HOURLY_P_2025, 2025)
}
pub fn disturbance_p() -> i64 {
    crate::eras::buys_in_base(DISTURBANCE_P_2025, 2025)
}

/// How far a fire had gone when it was put out.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Extent {
    /// Put out before the engine came (no fire damage).
    None,
    Item,
    Room,
    Beyond,
}
persist_unit_enum!(Extent {
    None = 0,
    Item = 1,
    Room = 2,
    Beyond = 3
});

impl Extent {
    pub fn label(self) -> &'static str {
        match self {
            Extent::None => "out before the engine came (no fire damage)",
            Extent::Item => "kept to where it started",
            Extent::Room => "kept to the room it started in",
            Extent::Beyond => "spread beyond the room",
        }
    }
}

/// Time at the scene by extent: putting it out, damping down, making safe
/// (design calls).
pub fn work(e: Extent) -> Tick {
    match e {
        Extent::None => 15 * MIN,
        Extent::Item => 30 * MIN,
        Extent::Room => HOUR,
        Extent::Beyond => 3 * HOUR,
    }
}

/// The bill for a fire of extent `e` in a home of `area_m2` (2026 pence).
pub fn bill_p(e: Extent, area_m2: i64) -> i64 {
    let p2019 = match e {
        Extent::None => 0,
        Extent::Item => ITEM_P_2019,
        Extent::Room => ROOM_P_2019,
        Extent::Beyond => BEYOND_P_M2_2019 * area_m2,
    };
    crate::eras::buys_in_base(p2019, 2019)
}

/// How long putting it right takes (the village's ticks).
pub fn repair_ticks(e: Extent) -> Tick {
    let days = match e {
        Extent::Room => ROOM_REPAIR_DAYS,
        Extent::Beyond => BEYOND_REPAIR_DAYS,
        _ => 0,
    };
    (days * TICKS_PER_DAY as i64 / crate::farm::CROP_DAYS) as Tick
}

/// What an engine would reach, with an engine `arrive` after a fire that
/// leaves the item at `room_at` and the room at `beyond_at`.
pub fn extent_at(held: bool, arrive: Tick, room_at: Tick, beyond_at: Tick) -> Extent {
    if held {
        Extent::None
    } else if arrive < room_at {
        Extent::Item
    } else if arrive < beyond_at {
        Extent::Room
    } else {
        Extent::Beyond
    }
}

/// One fire in one home.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fire {
    pub id: u32,
    pub place: PlaceId,
    pub building: BuildingId,
    pub household: Option<HouseholdId>,
    pub started: Tick,
    /// The 999 call (planned at the start; `reported` once made).
    pub called: Tick,
    pub reported: bool,
    /// Put out by the household before the engine came.
    pub held: bool,
    /// It leaves the item, then the room.
    pub room_at: Tick,
    pub beyond_at: Tick,
    pub engine: Option<ResponderId>,
    pub sent: Option<Tick>,
    pub arrived: Option<Tick>,
    pub out: Option<Tick>,
    pub extent: Extent,
    pub damage_p: i64,
    pub excess_p: i64,
    pub repaired_by: Option<Tick>,
    pub done: bool,
    /// Why no engine has been sent, or why not the nearest.
    pub why: String,
    /// Stations that could not make up a crew for it.
    pub tried: Vec<ResponderId>,
    pub step: u64,
    pub notes: Vec<Note>,
}
persist_struct!(Fire {
    id,
    place,
    building,
    household,
    started,
    called,
    reported,
    held,
    room_at,
    beyond_at,
    engine,
    sent,
    arrived,
    out,
    extent,
    damage_p,
    excess_p,
    repaired_by,
    done,
    why,
    tried,
    step,
    notes
});

impl Fire {
    /// Burning: not yet put out.
    pub fn burning(&self) -> bool {
        self.out.is_none()
    }
}

/// Another council's villages covered by a station.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cover {
    pub partner: Account,
    /// The partner's share of the station's pay (%).
    pub share_pct: u32,
    pub since: Tick,
    pub paid_p: i64,
    pub owed_p: i64,
}
persist_struct!(Cover {
    partner,
    share_pct,
    since,
    paid_p,
    owed_p
});

/// A village fire station and its on-call crew.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Station {
    pub place: PlaceId,
    pub engine: ResponderId,
    pub roster: Vec<ResidentId>,
    /// Paged and on their way, since when.
    pub paged: Vec<(ResidentId, Tick)>,
    /// In and kitted up, waiting for the crew to be made up.
    pub ready: Vec<ResidentId>,
    /// Aboard the engine.
    pub crew: Vec<ResidentId>,
    pub fire: Option<u32>,
    /// When the current call's page went out.
    pub paged_at: Option<Tick>,
    pub cover: Vec<Cover>,
    pub calls: u32,
    /// Call pay earned and not yet paid: (who, pence).
    pub pay_due: Vec<(ResidentId, i64)>,
    /// Paid so far, and what the council could not pay.
    pub paid_p: i64,
    pub owed_p: i64,
}
persist_struct!(Station {
    place,
    engine,
    roster,
    paged,
    ready,
    crew,
    fire,
    paged_at,
    cover,
    calls,
    pay_due,
    paid_p,
    owed_p
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FireStats {
    pub fires: u32,
    pub by_station: u32,
    pub by_county: u32,
    /// Calls that had to wait for an engine to be sent.
    pub waited: u32,
    /// Call to arrival, summed over every arrival.
    pub response_ticks: u64,
    pub arrivals: u32,
    /// Pages that did not make up a crew in time.
    pub short: u32,
}
persist_struct!(FireStats {
    fires,
    by_station,
    by_county,
    waited,
    response_ticks,
    arrivals,
    short
});

/// Fires and the fire service (`fires` save chunk, written once there is a
/// fire, a station or fires are on).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Fires {
    /// Homes can catch fire (the natural chance).
    pub on: bool,
    pub fires: Vec<Fire>,
    pub stations: Vec<Station>,
    pub county: Option<ResponderId>,
    pub stats: FireStats,
    /// Fixture hook: the next fires' spread (held, minutes to leave the
    /// item, minutes more to leave the room) instead of the draw. Empty in
    /// play.
    pub scripted: Vec<(bool, (u32, u32))>,
    /// The last day the nightly draw was made (one draw a day, however
    /// often fires are turned off and on).
    pub drawn: u64,
}
persist_struct!(Fires {
    on,
    fires,
    stations,
    county,
    stats,
    scripted,
    drawn
});

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.fires);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Fires, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.fires != Fires::default()
}

fn ticks_for(len_mm: i64, mm_per_tick: i64) -> Tick {
    ((len_mm + mm_per_tick - 1) / mm_per_tick).max(0) as Tick
}

/// A drive of `len_mm` at the village roads' speed.
pub fn drive_ticks(len_mm: i64) -> Tick {
    ticks_for(len_mm, crate::transport::CAR_MM_PER_TICK)
}

/// Who control sends.
#[derive(Clone, Debug)]
enum Choice {
    Station(usize, Vec<(ResidentId, PlaceId, Tick)>),
    County,
}

impl World {
    // ----------------------------------------------------------- commands

    pub(crate) fn cmd_set_fires(&mut self, on: bool) -> Result<String, String> {
        if self.fires.on == on {
            return Ok(if on {
                "Homes can already catch fire".into()
            } else {
                "Fires are already off".into()
            });
        }
        self.fires.on = on;
        if on {
            let day = (self.tick / TICKS_PER_DAY + 2).max(self.fires.drawn + 1);
            self.schedule(at(day, 0, 0) + 20, Event::FireDraw { day });
        }
        Ok(if on {
            "Homes can now catch fire; the county's fire engine (and any village station) answers"
                .into()
        } else {
            "Fires turned off: no new ones break out (any burning are put out as before)".into()
        })
    }

    /// Have `partner`'s villages covered by the fire station at `station`
    /// (a building's place), `share_pct` of its pay theirs; 0 ends it.
    pub(crate) fn cmd_share_station(
        &mut self,
        station: PlaceId,
        partner: VillageId,
        share_pct: u32,
    ) -> Result<String, String> {
        if station.index() >= self.places.len()
            || self.place(station).kind != PlaceKind::FireStation
        {
            return Err("that is not a fire station".into());
        }
        if partner.index() >= self.region.villages.len() {
            return Err(format!("there is no village {partner}"));
        }
        if share_pct > 90 {
            return Err("a partner can pay at most 90% of the station's pay".into());
        }
        let host = self.council_of_place(station);
        let other = self.council_of(partner);
        if host == other {
            return Err(format!(
                "{} is already covered: its council runs the station",
                self.village_name(partner)
            ));
        }
        self.fire_sync_stations();
        let si = self
            .fires
            .stations
            .iter()
            .position(|s| s.place == station)
            .expect("synced");
        let now = self.tick;
        let name = self.place(station).name.clone();
        let label = self.council_label(other);
        let st = &mut self.fires.stations[si];
        let had = st.cover.iter().position(|c| c.partner == other);
        if share_pct == 0 {
            return match had {
                Some(i) => {
                    let c = st.cover.remove(i);
                    let owed = c.owed_p;
                    Ok(format!(
                        "{name} no longer covers {label}'s villages{}",
                        if owed > 0 {
                            format!(" ({} still owed)", self.pounds_of_day(owed))
                        } else {
                            String::new()
                        }
                    ))
                }
                None => Err(format!("{name} does not cover {label}'s villages")),
            };
        }
        match had {
            Some(i) => st.cover[i].share_pct = share_pct,
            None => st.cover.push(Cover {
                partner: other,
                share_pct,
                since: now,
                paid_p: 0,
                owed_p: 0,
            }),
        }
        Ok(format!(
            "{name} covers {label}'s villages from now; {label} pays {share_pct}% of the station's pay each week"
        ))
    }

    // ------------------------------------------------------------ stations

    /// Every fire station built has its record, engine and roster.
    pub(crate) fn fire_sync_stations(&mut self) {
        let mut built: Vec<PlaceId> = self
            .places
            .iter()
            .filter(|p| p.kind == PlaceKind::FireStation)
            .map(|p| p.id)
            .collect();
        built.retain(|p| !self.fires.stations.iter().any(|s| s.place == *p));
        for p in built {
            let v = self.village_of_place(p);
            let name = format!("{} fire engine", self.village_name(v));
            let engine = self.new_engine(name);
            self.fires.stations.push(Station {
                place: p,
                engine,
                roster: vec![],
                paged: vec![],
                ready: vec![],
                crew: vec![],
                fire: None,
                paged_at: None,
                cover: vec![],
                calls: 0,
                pay_due: vec![],
                paid_p: 0,
                owed_p: 0,
            });
            let si = self.fires.stations.len() - 1;
            self.fire_recruit(si);
        }
    }

    fn new_engine(&mut self, name: String) -> ResponderId {
        let id = ResponderId(self.emergency.responders.len() as u32);
        self.emergency.responders.push(Responder {
            id,
            service: Service::Fire,
            name,
            phase: Stage::Base,
            job: None,
            until: 0,
            blue: false,
            at: None,
            leg: None,
            arriving: false,
            carrying: vec![],
            drops: vec![],
            step: 0,
            note: String::new(),
            jobs: 0,
            driven_m: 0,
        });
        id
    }

    /// The county's fire engine (put on the books when first needed).
    fn county_engine(&mut self) -> ResponderId {
        if let Some(u) = self.fires.county {
            return u;
        }
        let u = self.new_engine("County fire engine".into());
        self.fires.county = Some(u);
        u
    }

    /// How long a walk from `from` to the station at `station` takes now
    /// (None: no way).
    fn walk_to_station(&mut self, from: PlaceId, station: PlaceId) -> Option<Tick> {
        if from == station {
            return Some(0);
        }
        let (a, b) = (self.place(from).node, self.place(station).node);
        let r = self.walk_route(a, b).ok()?;
        Some(ticks_for(r.length_mm, crate::folk::WALK_MM_PER_TICK))
    }

    /// Fill the roster up from adults whose homes are within five minutes'
    /// walk, nearest first; drop those who have gone, aged out or moved.
    pub(crate) fn fire_recruit(&mut self, si: usize) {
        let place = self.fires.stations[si].place;
        let keep: Vec<ResidentId> = self.fires.stations[si].roster.clone();
        let mut roster = Vec::new();
        for r in keep {
            let x = self.resident(r);
            let ok = x.state != ResState::Gone
                && (ON_CALL_AGES.0..=ON_CALL_AGES.1).contains(&x.age)
                && !self.life.is_leaving(r);
            let home = x.home;
            if ok
                && self
                    .walk_to_station(home, place)
                    .is_some_and(|t| t <= ON_CALL_REACH)
            {
                roster.push(r);
            }
        }
        let posts = self.fire_posts(place);
        if roster.len() < posts {
            let sp = self.graph.node(self.place(place).node).pos;
            // Five minutes' walk is never more than this far in a line.
            let reach_mm = ON_CALL_REACH as i64 * crate::folk::WALK_MM_PER_TICK;
            let on_any: Vec<ResidentId> = self
                .fires
                .stations
                .iter()
                .flat_map(|s| s.roster.iter().copied())
                .collect();
            let cands: Vec<(ResidentId, PlaceId)> = self
                .residents
                .iter()
                .filter(|x| {
                    x.state != ResState::Gone
                        && (ON_CALL_AGES.0..=ON_CALL_AGES.1).contains(&x.age)
                        && !roster.contains(&x.id)
                        && !on_any.contains(&x.id)
                        && !self.life.is_leaving(x.id)
                        && self.graph.node(self.place(x.home).node).pos.dist_mm(sp) <= reach_mm
                })
                .map(|x| (x.id, x.home))
                .collect();
            let mut near: Vec<(Tick, ResidentId)> = Vec::new();
            for (r, home) in cands {
                if let Some(t) = self.walk_to_station(home, place) {
                    if t <= ON_CALL_REACH {
                        near.push((t, r));
                    }
                }
            }
            near.sort();
            for (_, r) in near {
                if roster.len() >= posts {
                    break;
                }
                roster.push(r);
            }
        }
        self.fires.stations[si].roster = roster;
    }

    /// Does station `si` answer calls in village `v`?
    pub fn station_covers(&self, si: usize, v: VillageId) -> bool {
        let st = &self.fires.stations[si];
        let council = self.council_of(v);
        self.council_of_place(st.place) == council || st.cover.iter().any(|c| c.partner == council)
    }

    /// Station `si`'s crew who could answer a page now: (who, where, walk),
    /// quickest first.
    pub fn crew_available(&mut self, si: usize) -> Vec<(ResidentId, PlaceId, Tick)> {
        let Some(st) = self.fires.stations.get(si).cloned() else {
            return vec![];
        };
        let burning: Vec<PlaceId> = self
            .fires
            .fires
            .iter()
            .filter(|f| f.burning())
            .map(|f| f.place)
            .collect();
        let mut v = Vec::new();
        for r in st.roster {
            let x = self.resident(r);
            let ResState::At(here) = x.state else {
                continue;
            };
            // Out on a field or with the flock: the farm work holds them.
            let farming = self.farm.crew.iter().any(|c| c.resident == r)
                || self.sheep.errands.iter().any(|e| e.shepherd == r);
            if self.is_region(here)
                || farming
                || burning.contains(&here)
                || !(ON_CALL_AGES.0..=ON_CALL_AGES.1).contains(&x.age)
                || self.life.is_leaving(r)
                || self.dog_with(r).is_some()
                || self.cfr_call(r).is_some()
                || self.left_alone_if_leaves(r, here, &[]).is_some()
            {
                continue;
            }
            if let Some(t) = self.walk_to_station(here, st.place) {
                if t <= ON_CALL_REACH {
                    v.push((r, here, t));
                }
            }
        }
        v.sort_by_key(|x| (x.2, x.0));
        // Two parents on call at home with their children: only one goes.
        let mut chosen: Vec<(ResidentId, PlaceId, Tick)> = Vec::new();
        for c in v {
            let mut leavers: Vec<ResidentId> =
                chosen.iter().filter(|x| x.1 == c.1).map(|x| x.0).collect();
            leavers.push(c.0);
            if !self.child_left_alone(&leavers, c.1) {
                chosen.push(c);
            }
        }
        chosen
    }

    /// Would a young child at `here` be left with no adult if all of
    /// `leavers` went?
    fn child_left_alone(&self, leavers: &[ResidentId], here: PlaceId) -> bool {
        if self.school_cares(here) {
            return false;
        }
        for l in leavers {
            let r = self.resident(*l);
            let hh = &self.households[r.household.index()];
            for d in hh.members.iter().chain(r.kin.iter().map(|k| &k.who)) {
                let dr = self.resident(*d);
                if !needs_escort(dr.age) || dr.state != ResState::At(here) {
                    continue;
                }
                let dh = &self.households[dr.household.index()];
                let cared = dh
                    .members
                    .iter()
                    .chain(dr.kin.iter().map(|k| &k.who))
                    .any(|a| {
                        *a != *d
                            && !leavers.contains(a)
                            && is_adult(self.resident(*a).age)
                            && self.resident(*a).state == ResState::At(here)
                    });
                if !cared {
                    return true;
                }
            }
        }
        false
    }

    fn station_of_engine(&self, u: ResponderId) -> Option<usize> {
        self.fires.stations.iter().position(|s| s.engine == u)
    }

    fn fire_of_engine(&self, u: ResponderId) -> Option<usize> {
        self.fires
            .fires
            .iter()
            .rposition(|f| f.engine == Some(u) && f.burning())
    }

    /// The street node outside a place.
    fn kerb_of(&self, p: PlaceId) -> Option<NodeId> {
        self.home_kerb(p)
    }

    // --------------------------------------------------------------- fires

    /// A fire breaks out at home `place` now (natural, or a fixture's).
    /// Err if it cannot (not a home, or already on fire).
    #[doc(hidden)]
    pub fn start_fire_now(&mut self, place: PlaceId) -> Result<u32, String> {
        if place.index() >= self.places.len() || self.place(place).kind != PlaceKind::Home {
            return Err("not a home".into());
        }
        if self
            .fires
            .fires
            .iter()
            .any(|f| f.place == place && f.burning())
        {
            return Err("already on fire".into());
        }
        let now = self.tick;
        let id = self.fires.fires.len() as u32;
        let household = self.household_at(place);
        let home_now = household.is_some_and(|h| {
            self.households[h.index()]
                .members
                .iter()
                .any(|m| self.resident(*m).state == ResState::At(place))
        });
        let (held, room, beyond) = if self.fires.scripted.is_empty() {
            let mut rng = SimRng::stream(self.seed, "fire", id as u64);
            let held = rng.below(1000) < NO_FIRE_DAMAGE_PER_MILLE;
            let room = ROOM_AFTER.0 + rng.below(ROOM_AFTER.1 - ROOM_AFTER.0 + 1);
            let beyond = BEYOND_AFTER.0 + rng.below(BEYOND_AFTER.1 - BEYOND_AFTER.0 + 1);
            (held, room, beyond)
        } else {
            let (h, (r, b)) = self.fires.scripted.remove(0);
            (h, r as Tick * MIN, b as Tick * MIN)
        };
        let called = now + if home_now { SPOTTED } else { SPOTTED_EMPTY };
        let p = self.place(place).clone();
        self.fires.fires.push(Fire {
            id,
            place,
            building: p.building,
            household,
            started: now,
            called,
            reported: false,
            held,
            room_at: now + room,
            beyond_at: now + room + beyond,
            engine: None,
            sent: None,
            arrived: None,
            out: None,
            extent: Extent::None,
            damage_p: 0,
            excess_p: 0,
            repaired_by: None,
            done: false,
            why: String::new(),
            tried: vec![],
            step: 0,
            notes: vec![],
        });
        self.fires.stats.fires += 1;
        let fi = id as usize;
        self.fire_note(
            fi,
            if home_now {
                format!(
                    "a fire broke out at {}; the smoke alarm went off and everyone got out",
                    p.name
                )
            } else {
                format!("a fire broke out at {} with nobody at home", p.name)
            },
        );
        self.condition_note(p.building, format!("fire at {}", p.name));
        self.fire_wake(fi, called);
        Ok(id)
    }

    fn fire_note(&mut self, fi: usize, text: String) {
        let at = self.tick;
        self.fires.fires[fi].notes.push(Note { at, text });
    }

    fn fire_wake(&mut self, fi: usize, t: Tick) {
        let f = &mut self.fires.fires[fi];
        f.step += 1;
        let step = f.step;
        self.schedule(
            t,
            Event::FireStep {
                fire: fi as u32,
                step,
            },
        );
    }

    pub(crate) fn on_fire_start(&mut self, place: PlaceId) {
        // Drawn before fires were turned off: it never happens.
        let occupied = self.household_at(place).is_some();
        if self.fires.on && occupied {
            let _ = self.start_fire_now(place);
        }
    }

    pub(crate) fn on_fire_step(&mut self, fire: u32, step: u64) {
        let fi = fire as usize;
        let Some(f) = self.fires.fires.get(fi) else {
            return;
        };
        if f.step != step {
            return;
        }
        let now = self.tick;
        if !f.reported {
            self.fires.fires[fi].reported = true;
            let who = if self.fires.fires[fi].called - self.fires.fires[fi].started == SPOTTED {
                "the household"
            } else {
                "a neighbour"
            };
            self.fire_note(fi, format!("{who} called 999"));
            self.fire_wake(fi, now + CALL_HANDLING);
            return;
        }
        if f.burning() && f.engine.is_none() {
            self.fire_dispatch(fi);
            return;
        }
        if !f.done && f.repaired_by.is_some_and(|t| now >= t) {
            self.fires.fires[fi].done = true;
            let name = self.place(self.fires.fires[fi].place).name.clone();
            self.fire_note(
                fi,
                format!("{name} repaired after the fire; the family is back in"),
            );
        }
    }

    /// Control picks the engine that would get there first.
    fn fire_dispatch(&mut self, fi: usize) {
        let now = self.tick;
        self.fire_sync_stations();
        let place = self.fires.fires[fi].place;
        let v = self.village_of_place(place);
        let Some(kerb) = self.kerb_of(place) else {
            self.fires.fires[fi].why = "there is no road to the home".into();
            self.fire_wake(fi, now + RETRY);
            return;
        };
        let mut best: Option<(Tick, Choice)> = None;
        let mut why: Vec<String> = Vec::new();
        for si in 0..self.fires.stations.len() {
            if !self.station_covers(si, v) {
                continue;
            }
            let st = self.fires.stations[si].clone();
            let name = self.place(st.place).name.clone();
            if self.fires.fires[fi].tried.contains(&st.engine) {
                why.push(format!("{name} could not make up a crew"));
                continue;
            }
            let r = &self.emergency.responders[st.engine.index()];
            if r.phase != Stage::Base || st.fire.is_some() {
                why.push(format!("{name}'s engine is out"));
                continue;
            }
            let crew = self.crew_available(si);
            if crew.len() < CREW {
                why.push(format!(
                    "only {} of {name}'s crew within five minutes of it",
                    crew.len()
                ));
                continue;
            }
            let Some(route) = self
                .kerb_of(st.place)
                .and_then(|k| self.route_from(k, kerb))
            else {
                why.push(format!("no open road from {name}"));
                continue;
            };
            let eta = crew[CREW - 1].2 + KIT_UP + drive_ticks(route.length_mm);
            if best.as_ref().is_none_or(|b| eta < b.0) {
                best = Some((eta, Choice::Station(si, crew)));
            }
        }
        let county = self.county_engine();
        let county_free = self.emergency.responders[county.index()].phase == Stage::Base;
        if county_free {
            if let Some(route) = self.boundary().and_then(|b| self.route_from(b, kerb)) {
                let eta =
                    TURNOUT_WHOLETIME + crate::responders::BLUE_LEG + drive_ticks(route.length_mm);
                if best.as_ref().is_none_or(|b| eta < b.0) {
                    best = Some((eta, Choice::County));
                }
            } else {
                why.push("no open road from the county road".into());
            }
        } else {
            why.push("the county's engine is out".into());
        }
        let choice = match best {
            Some((_, c)) => Some(c),
            // No open road from anywhere: the county's engine goes to wait
            // where the road is shut.
            None if county_free => Some(Choice::County),
            None => None,
        };
        let f = &mut self.fires.fires[fi];
        let first_try = f.why.is_empty();
        match choice {
            Some(Choice::Station(si, crew)) => {
                f.why = why.join("; ");
                self.fire_page(si, fi, crew);
            }
            Some(Choice::County) => {
                f.why = why.join("; ");
                self.send_county(fi);
            }
            None => {
                let w = why.join("; ");
                if first_try {
                    self.fires.stats.waited += 1;
                }
                if self.fires.fires[fi].why != w {
                    self.fire_note(fi, format!("waiting for a fire engine: {w}"));
                }
                self.fires.fires[fi].why = w;
                self.fire_wake(fi, now + RETRY);
            }
        }
    }

    fn send_county(&mut self, fi: usize) {
        let now = self.tick;
        let u = self.county_engine();
        let f = &mut self.fires.fires[fi];
        f.engine = Some(u);
        f.sent = Some(now);
        self.fires.stats.by_county += 1;
        let r = &mut self.emergency.responders[u.index()];
        r.phase = Stage::Mobilising;
        r.until = now + TURNOUT_WHOLETIME;
        r.blue = true;
        r.jobs += 1;
        r.note.clear();
        let why = self.fires.fires[fi].why.clone();
        self.fire_note(
            fi,
            if why.is_empty() {
                "the county's fire engine sent from the towns".into()
            } else {
                format!("the county's fire engine sent from the towns ({why})")
            },
        );
        self.responder_wake(u, now + TURNOUT_WHOLETIME);
    }

    /// Page station `si`'s crew for fire `fi`.
    fn fire_page(&mut self, si: usize, fi: usize, crew: Vec<(ResidentId, PlaceId, Tick)>) {
        let now = self.tick;
        let st = self.fires.stations[si].clone();
        let u = st.engine;
        {
            let s = &mut self.fires.stations[si];
            s.fire = Some(fi as u32);
            s.paged_at = Some(now);
            s.calls += 1;
        }
        {
            let f = &mut self.fires.fires[fi];
            f.engine = Some(u);
            f.sent = Some(now);
        }
        self.fires.stats.by_station += 1;
        let r = &mut self.emergency.responders[u.index()];
        r.phase = Stage::Mobilising;
        r.until = now + MOBILE_BY;
        r.blue = true;
        r.jobs += 1;
        r.note.clear();
        let name = self.place(st.place).name.clone();
        let n = crew.len();
        let why = self.fires.fires[fi].why.clone();
        self.fire_note(
            fi,
            format!(
                "{name}'s on-call crew paged ({n} within five minutes){}",
                if why.is_empty() {
                    String::new()
                } else {
                    format!("; not sent: {why}")
                }
            ),
        );
        let d = disturbance_p();
        for (r, here, _) in crew {
            self.fire_pay(si, r, d);
            if here == st.place {
                self.fires.stations[si].ready.push(r);
                continue;
            }
            match self.start_walk(r, here, st.place, Purpose::FireCall, &[]) {
                Ok(()) => self.fires.stations[si].paged.push((r, now)),
                Err(_) => {
                    // No way after all: they stay where they are.
                }
            }
        }
        // Mobile within six minutes, or control sends another.
        let ready = self.fires.stations[si].ready.len();
        if ready >= CREW {
            self.responder_wake(u, now + KIT_UP);
        } else {
            self.responder_wake(u, now + MOBILE_BY);
        }
    }

    fn fire_pay(&mut self, si: usize, r: ResidentId, p: i64) {
        let due = &mut self.fires.stations[si].pay_due;
        match due.iter_mut().find(|x| x.0 == r) {
            Some(x) => x.1 += p,
            None => due.push((r, p)),
        }
    }

    /// A paged firefighter has reached the station.
    pub(crate) fn fire_crew_arrived(&mut self, rid: ResidentId, to: PlaceId) {
        let now = self.tick;
        let Some(si) = self.fires.stations.iter().position(|s| s.place == to) else {
            self.schedule(
                now,
                Event::Replan {
                    household: self.resident(rid).household,
                },
            );
            return;
        };
        let st = &mut self.fires.stations[si];
        let since = st.paged.iter().find(|x| x.0 == rid).map(|x| x.1);
        st.paged.retain(|x| x.0 != rid);
        let u = st.engine;
        let wanted = st.fire.is_some()
            && st.ready.len() < CREW
            && self.emergency.responders[u.index()].phase == Stage::Mobilising;
        if wanted {
            let st = &mut self.fires.stations[si];
            st.ready.push(rid);
            let n = st.ready.len();
            self.residents[rid.index()].last_note = "kitting up at the fire station".into();
            if n == CREW {
                self.responder_wake(u, now + KIT_UP);
            }
            return;
        }
        // Not needed: back to their day, paid for the time.
        let mins = since.map(|t| now - t).unwrap_or(0);
        self.fire_pay(si, rid, hourly_p() * mins as i64 / HOUR as i64);
        self.residents[rid.index()].last_note =
            "stood down at the fire station: the crew was made up".into();
        let hh = self.resident(rid).household;
        self.schedule(now, Event::Replan { household: hh });
    }

    // -------------------------------------------------------------- engines

    pub(crate) fn on_engine_step(&mut self, u: ResponderId) {
        let now = self.tick;
        let si = self.station_of_engine(u);
        let phase = self.emergency.responders[u.index()].phase;
        match phase {
            Stage::Base => {}
            Stage::Mobilising => match si {
                Some(si) => {
                    let place = self.fires.stations[si].place;
                    let in_now = self.fires.stations[si]
                        .ready
                        .iter()
                        .filter(|r| self.resident(**r).state == ResState::At(place))
                        .count();
                    if in_now >= CREW {
                        self.engine_board(si);
                        self.engine_set_off(u);
                    } else {
                        self.engine_short(si);
                    }
                }
                None => {
                    let r = &mut self.emergency.responders[u.index()];
                    r.phase = Stage::ToBoundary;
                    r.until = now + crate::responders::BLUE_LEG;
                    self.responder_wake(u, now + crate::responders::BLUE_LEG);
                }
            },
            Stage::ToBoundary => {
                let b = self.boundary();
                self.emergency.responders[u.index()].at = b;
                self.engine_set_off(u);
            }
            Stage::Held => self.engine_set_off(u),
            Stage::Driving => self.engine_leg_end(u),
            Stage::OnScene => self.engine_fire_out(u),
            Stage::ToTowns => {
                let r = &mut self.emergency.responders[u.index()];
                r.phase = Stage::Base;
                r.at = None;
                r.leg = None;
                r.blue = false;
                r.note.clear();
                self.fires_dispatch_waiting();
            }
            _ => {}
        }
    }

    /// The crew that came climb aboard; anyone still on the way is stood
    /// down when they get there.
    fn engine_board(&mut self, si: usize) {
        let u = self.fires.stations[si].engine;
        let place = self.fires.stations[si].place;
        let mut crew: Vec<ResidentId> = std::mem::take(&mut self.fires.stations[si].ready);
        // Only those standing in the station climb aboard.
        crew.retain(|r| self.resident(*r).state == ResState::At(place));
        for r in &crew {
            let x = &mut self.residents[r.index()];
            x.state = ResState::Crew { unit: u };
            x.last_note = "out with the fire engine".into();
            self.part_touch(*r);
        }
        self.fires.stations[si].crew = crew;
        self.emergency.responders[u.index()].at = self.kerb_of(place);
    }

    /// Not mobile in time: those in go back, and control sends another.
    fn engine_short(&mut self, si: usize) {
        let now = self.tick;
        let st = self.fires.stations[si].clone();
        let u = st.engine;
        let name = self.place(st.place).name.clone();
        self.fires.stats.short += 1;
        for r in &st.ready {
            let mins = st.paged_at.map(|t| now - t).unwrap_or(0);
            self.fire_pay(si, *r, hourly_p() * mins as i64 / HOUR as i64);
            self.residents[r.index()].last_note = "stood down: not enough crew came in time".into();
            let hh = self.resident(*r).household;
            self.schedule(now, Event::Replan { household: hh });
        }
        {
            let s = &mut self.fires.stations[si];
            s.ready.clear();
            s.fire = None;
            s.paged_at = None;
        }
        let r = &mut self.emergency.responders[u.index()];
        r.phase = Stage::Base;
        r.blue = false;
        r.at = None;
        if let Some(fi) = self.fire_of_engine(u) {
            let f = &mut self.fires.fires[fi];
            f.engine = None;
            f.sent = None;
            f.tried.push(u);
            self.fire_note(
                fi,
                format!("{name} could not make up a crew of {CREW} in six minutes"),
            );
            self.fire_dispatch(fi);
        }
    }

    /// Set off (or try again) for where the engine is going next.
    fn engine_set_off(&mut self, u: ResponderId) {
        let now = self.tick;
        let si = self.station_of_engine(u);
        let fi = self.fire_of_engine(u);
        let r = &self.emergency.responders[u.index()];
        let from = r.at;
        let Some(from) = from else {
            return;
        };
        let name = r.name.clone();
        let (to, dest, why) = match fi {
            Some(fi) if self.fires.fires[fi].arrived.is_none() => {
                let p = self.fires.fires[fi].place;
                (
                    self.kerb_of(p),
                    Dest::Fire(p),
                    "there is no open road to the fire",
                )
            }
            _ => match si {
                Some(si) => {
                    let p = self.fires.stations[si].place;
                    (
                        self.kerb_of(p),
                        Dest::Station(p),
                        "there is no open road back to the station",
                    )
                }
                None => (
                    self.boundary(),
                    Dest::Boundary,
                    "there is no open road back to the county road",
                ),
            },
        };
        match to.and_then(|t| self.route_from(from, t)) {
            Some(route) => {
                self.emergency.responders[u.index()].blue = matches!(dest, Dest::Fire(_));
                self.responder_drive(u, route, dest);
            }
            None => {
                let r = &mut self.emergency.responders[u.index()];
                let first = r.phase != Stage::Held;
                r.phase = Stage::Held;
                r.at = Some(from);
                r.note = format!("waiting: {why}");
                if first {
                    if let Some(fi) = fi {
                        self.fire_note(fi, format!("{name} held: {why}"));
                    }
                }
                self.responder_wake(u, now + RETRY);
            }
        }
    }

    fn engine_leg_end(&mut self, u: ResponderId) {
        let now = self.tick;
        let Some(leg) = self.emergency.responders[u.index()].leg.take() else {
            return;
        };
        self.end_motion(MoverId::Service(u));
        let at = *leg.route.nodes.last().unwrap();
        {
            let r = &mut self.emergency.responders[u.index()];
            r.driven_m += leg.route.length_mm / 1000;
            r.at = Some(at);
        }
        match leg.dest {
            Dest::Fire(_) => {
                let Some(fi) = self.fire_of_engine(u) else {
                    self.engine_set_off(u);
                    return;
                };
                let f = self.fires.fires[fi].clone();
                let extent = extent_at(f.held, now, f.room_at, f.beyond_at);
                let reported = f.called;
                {
                    let f = &mut self.fires.fires[fi];
                    f.arrived = Some(now);
                    f.extent = extent;
                }
                self.fires.stats.arrivals += 1;
                self.fires.stats.response_ticks += now.saturating_sub(reported);
                let name = self.emergency.responders[u.index()].name.clone();
                self.fire_note(
                    fi,
                    format!(
                        "{name} arrived, {} after the call and {} after the fire started: {}",
                        mins_secs(now - reported),
                        mins_secs(now - f.started),
                        extent.label()
                    ),
                );
                let r = &mut self.emergency.responders[u.index()];
                r.phase = Stage::OnScene;
                r.blue = false;
                r.leg = Some(crate::emergency::Leg {
                    route: Route {
                        nodes: vec![at],
                        edges: vec![],
                        length_mm: 0,
                    },
                    depart: now,
                    dest: leg.dest,
                });
                r.until = now + work(extent);
                self.responder_wake(u, now + work(extent));
            }
            Dest::Station(p) => self.engine_home(u, p),
            Dest::Boundary => {
                let r = &mut self.emergency.responders[u.index()];
                r.phase = Stage::ToTowns;
                r.at = None;
                r.until = now + crate::transport::REGION_LEG;
                self.responder_wake(u, now + crate::transport::REGION_LEG);
            }
            _ => {}
        }
    }

    /// The fire is out: the bill, the repairs, and the engine goes back.
    fn engine_fire_out(&mut self, u: ResponderId) {
        let now = self.tick;
        if let Some(fi) = self.fire_of_engine(u) {
            let f = self.fires.fires[fi].clone();
            let area = self.floor_m2(f.place);
            let bill = bill_p(f.extent, area);
            let household = self.household_at(f.place);
            let excess = EXCESS_P.min(bill);
            let paid = match household {
                Some(h) if self.finance.enabled && excess > 0 => self.move_money(
                    Account::Household(h),
                    Account::External,
                    excess,
                    "fire insurance excess",
                    None,
                ),
                _ => 0,
            };
            let fix = repair_ticks(f.extent);
            {
                let x = &mut self.fires.fires[fi];
                x.out = Some(now);
                x.damage_p = bill;
                x.excess_p = paid;
                if fix > 0 {
                    x.repaired_by = Some(now + fix);
                } else {
                    x.done = true;
                }
            }
            let mut text = if bill > 0 {
                format!(
                    "the fire is out: damage {}, the insurer pays all but {}",
                    self.money_of_day(bill),
                    self.money_of_day(excess)
                )
            } else {
                "the fire is out: no fire damage".to_string()
            };
            if fix > 0 {
                text.push_str(&format!("; repairs until {}", self.when(now + fix)));
                if household.is_some() {
                    text.push_str("; the family lives in a caravan on the drive till then");
                }
                self.fire_wake(fi, now + fix);
            }
            self.fire_note(fi, text);
        }
        self.engine_set_off(u);
    }

    /// Back at its station: the crew get off and go back to their day.
    fn engine_home(&mut self, u: ResponderId, p: PlaceId) {
        let now = self.tick;
        let Some(si) = self.station_of_engine(u) else {
            return;
        };
        let st = self.fires.stations[si].clone();
        let mins = st.paged_at.map(|t| now - t).unwrap_or(0);
        let pay = hourly_p() * mins as i64 / HOUR as i64;
        for r in &st.crew {
            self.fire_pay(si, *r, pay);
            let x = &mut self.residents[r.index()];
            x.state = ResState::At(p);
            x.last_note = "back at the fire station after a call".into();
            self.part_touch(*r);
            let hh = self.resident(*r).household;
            self.schedule(now, Event::Replan { household: hh });
        }
        {
            let s = &mut self.fires.stations[si];
            s.crew.clear();
            s.fire = None;
            s.paged_at = None;
        }
        let r = &mut self.emergency.responders[u.index()];
        r.phase = Stage::Base;
        r.at = None;
        r.leg = None;
        r.blue = false;
        r.note.clear();
        self.fires_dispatch_waiting();
    }

    /// Calls waiting for an engine look again.
    pub(crate) fn fires_dispatch_waiting(&mut self) {
        let now = self.tick;
        let waiting: Vec<usize> = self
            .fires
            .fires
            .iter()
            .enumerate()
            .filter(|(_, f)| f.burning() && f.reported && f.engine.is_none())
            .map(|(i, _)| i)
            .collect();
        for fi in waiting {
            self.fire_wake(fi, now);
        }
    }

    /// The roads changed: held engines look again, and so does every call
    /// waiting for one.
    pub(crate) fn fire_network_changed(&mut self) {
        // A station just built gets its engine and crew at once.
        let unsynced = self.places.iter().any(|p| {
            p.kind == PlaceKind::FireStation && !self.fires.stations.iter().any(|s| s.place == p.id)
        });
        if unsynced {
            self.fire_sync_stations();
        }
        if self.fires == Fires::default() {
            return;
        }
        let now = self.tick;
        let held: Vec<ResponderId> = self
            .emergency
            .responders
            .iter()
            .filter(|r| r.service == Service::Fire && r.phase == Stage::Held)
            .map(|r| r.id)
            .collect();
        for u in held {
            self.responder_wake(u, now);
        }
        self.fires_dispatch_waiting();
    }

    // --------------------------------------------------------------- daily

    /// The night's draw: which homes catch fire today, and when.
    pub(crate) fn on_fire_draw(&mut self, day: u64) {
        // Off: the chain stops. Turned off and on again before a pending
        // draw: that day is drawn once.
        if !self.fires.on || day <= self.fires.drawn {
            return;
        }
        self.fires.drawn = day;
        self.schedule(at(day + 1, 0, 0) + 20, Event::FireDraw { day: day + 1 });
        let risk = daily_risk_per_billion();
        let homes: Vec<PlaceId> = self
            .places
            .iter()
            .filter(|p| p.kind == PlaceKind::Home)
            .map(|p| p.id)
            .collect();
        for p in homes {
            if self.household_at(p).is_none() {
                continue;
            }
            let mut rng = SimRng::stream(self.seed, "firerisk", (day << 24) | p.0 as u64);
            if rng.below(1_000_000_000) < risk {
                let t = at(day, 0, 0) + rng.below(TICKS_PER_DAY);
                self.schedule(t.max(self.tick), Event::FireStart { place: p });
            }
        }
    }

    /// Weekly: the roster topped up, the crews paid by the station's
    /// council, and each partner's share.
    pub(crate) fn fire_payday(&mut self) {
        if self.fires.stations.is_empty() {
            self.fire_sync_stations();
        }
        for si in 0..self.fires.stations.len() {
            self.fire_recruit(si);
            let st = self.fires.stations[si].clone();
            let host = self.council_of_place(st.place);
            let name = self.place(st.place).name.clone();
            // This week's retainers, plus call pay earned and anything not
            // paid on earlier paydays (kept against each person).
            let mut pay: Vec<(ResidentId, i64)> =
                st.roster.iter().map(|r| (*r, retainer_week_p())).collect();
            for (r, p) in &st.pay_due {
                match pay.iter_mut().find(|x| x.0 == *r) {
                    Some(x) => x.1 += p,
                    None => pay.push((*r, *p)),
                }
            }
            let mut paid = 0;
            let mut unpaid: Vec<(ResidentId, i64)> = Vec::new();
            for (r, p) in &pay {
                let x = self.resident(*r);
                if x.state == ResState::Gone {
                    continue;
                }
                let h = x.household;
                let got = self.move_money(
                    host,
                    Account::Household(h),
                    *p,
                    "on-call firefighters' pay",
                    None,
                );
                paid += got;
                if got < *p {
                    unpaid.push((*r, p - got));
                }
            }
            {
                let s = &mut self.fires.stations[si];
                s.owed_p = unpaid.iter().map(|x| x.1).sum();
                s.pay_due = unpaid;
                s.paid_p += paid;
            }
            // Partners pay their share of the week's pay.
            let week = paid;
            for ci in 0..self.fires.stations[si].cover.len() {
                let c = self.fires.stations[si].cover[ci].clone();
                let want = week * c.share_pct as i64 / 100 + c.owed_p;
                if want <= 0 {
                    continue;
                }
                let why = format!(
                    "fire cover from {name} for {}",
                    self.council_label(c.partner)
                );
                let got = self.move_money(c.partner, host, want, &why, None);
                let c = &mut self.fires.stations[si].cover[ci];
                c.paid_p += got;
                c.owed_p = want - got;
            }
        }
    }

    // ------------------------------------------------------------ closing

    /// Why the fire station at `p` cannot come down now (Section 97): not
    /// while its engine is out or its crew are turning out.
    pub(crate) fn fire_station_busy(&self, p: PlaceId, name: &str) -> Option<String> {
        let st = self.fires.stations.iter().find(|s| s.place == p)?;
        let phase = self.emergency.responders[st.engine.index()].phase;
        if st.fire.is_some() || phase != Stage::Base || !st.crew.is_empty() {
            return Some(format!(
                "{name}'s engine is out on a call: let it come back"
            ));
        }
        // Mustering: paged and the call not yet over (one paged who never
        // came, gone or turned back by water, does not hold it once the
        // call ends).
        if st.paged_at.is_some() || !st.ready.is_empty() {
            return Some(format!("{name}'s crew are turning out: let the call end"));
        }
        None
    }

    /// The fire station at `p` closes (Section 97): its on-call crew are
    /// paid what is due (call pay owed, and the retainer since payday),
    /// partners pay their share of that and what they still owed (the
    /// rest written off), cover ends and the crew stand down. Its engine
    /// stays on the books, stood down, and is never sent again. Calls in
    /// its villages go to another station that covers them, or the county.
    /// What happened, for the message.
    pub(crate) fn fire_station_closes(&mut self, p: PlaceId, name: &str) -> Vec<String> {
        let mut said = Vec::new();
        let Some(si) = self.fires.stations.iter().position(|s| s.place == p) else {
            return said;
        };
        let st = self.fires.stations[si].clone();
        let host = self.council_of_place(p);
        let now = self.tick;
        // The retainer since the last Friday payday (18:00), or since the
        // game began before the first, at most a week.
        let mut last = 0;
        let mut whole = false;
        for back in 0..8u64 {
            let d = ec_sim_core::time::day_of(now).saturating_sub(back);
            if d == 0 {
                break;
            }
            let t = (d - 1) * TICKS_PER_DAY + 18 * TICKS_PER_HOUR;
            if crate::daily::weekday(d) == 4 && t <= now {
                // That payday's event not yet run (it falls on this very
                // tick): the week before was the last paid.
                let due = self
                    .events
                    .range((t, 0)..=(t, u64::MAX))
                    .any(|(_, e)| matches!(e, Event::Payday { day } if *day == d));
                last = if due { 0 } else { t };
                whole = due;
                break;
            }
        }
        let since = if whole {
            7 * TICKS_PER_DAY
        } else {
            (now - last).min(7 * TICKS_PER_DAY)
        };
        let part = retainer_week_p() * since as i64 / (7 * TICKS_PER_DAY) as i64;
        let mut pay: Vec<(ResidentId, i64)> = st.roster.iter().map(|r| (*r, part)).collect();
        for (r, x) in &st.pay_due {
            match pay.iter_mut().find(|y| y.0 == *r) {
                Some(y) => y.1 += x,
                None => pay.push((*r, *x)),
            }
        }
        let (mut paid, mut short) = (0, 0);
        for (r, want) in &pay {
            let x = self.resident(*r);
            if x.state == ResState::Gone || *want <= 0 {
                continue;
            }
            let h = x.household;
            let got = self.move_money(
                host,
                Account::Household(h),
                *want,
                "on-call firefighters' pay",
                None,
            );
            paid += got;
            short += want - got;
        }
        if paid > 0 || short > 0 {
            said.push(format!(
                "on-call crew paid {}{}",
                self.money_of_day(paid),
                if short > 0 {
                    format!(", {} could not be paid", self.money_of_day(short))
                } else {
                    String::new()
                }
            ));
        }
        for c in &st.cover {
            let want = paid * c.share_pct as i64 / 100 + c.owed_p;
            let label = self.council_label(c.partner);
            if want > 0 {
                let got = self.move_money(
                    c.partner,
                    host,
                    want,
                    &format!("fire cover from {name}, settled as it closed"),
                    None,
                );
                said.push(format!(
                    "{label} paid {} for its cover{}",
                    self.money_of_day(got),
                    if got < want {
                        format!(", {} written off", self.money_of_day(want - got))
                    } else {
                        String::new()
                    }
                ));
            }
            said.push(format!("{label}'s villages no longer covered by {name}"));
        }
        let n = st.roster.len();
        if n > 0 {
            said.push(format!(
                "{n} on-call {} stood down",
                if n == 1 {
                    "firefighter"
                } else {
                    "firefighters"
                }
            ));
        }
        self.fires.stations.remove(si);
        let r = &mut self.emergency.responders[st.engine.index()];
        r.note = format!("stood down: {name} came down");
        // Any call still waiting for an engine looks again.
        self.fires_dispatch_waiting();
        said
    }

    // ------------------------------------------------------------- repairs

    /// A home being put right after a fire (its family in a caravan).
    pub fn fire_repairs_at(&self, place: PlaceId) -> bool {
        self.fires
            .fires
            .iter()
            .any(|f| f.place == place && f.out.is_some() && !f.done && f.repaired_by.is_some())
    }

    /// In at the station, kitted up and waiting for the engine to go: held
    /// there (no ordinary departures) until it does or they are stood down.
    pub fn fire_ready(&self, rid: ResidentId) -> bool {
        self.fires.stations.iter().any(|s| s.ready.contains(&rid))
    }

    /// The station an on-call firefighter waiting there belongs to.
    pub fn ready_base(&self, rid: ResidentId) -> Option<PlaceId> {
        self.fires
            .stations
            .iter()
            .find(|s| s.ready.contains(&rid))
            .map(|s| s.place)
    }

    /// A home on fire now.
    pub fn on_fire(&self, place: PlaceId) -> bool {
        self.fires
            .fires
            .iter()
            .any(|f| f.place == place && f.burning())
    }

    // --------------------------------------------------------------- where

    /// Where an on-call firefighter out with an engine is at `t`.
    pub fn crew_pos_at(&self, rid: ResidentId, t: Tick) -> Option<ec_sim_core::PosMm> {
        let ResState::Crew { unit } = self.resident(rid).state else {
            return None;
        };
        if let Some(p) = self.responder_pos_at(unit, t) {
            return Some(p);
        }
        let si = self.station_of_engine(unit)?;
        Some(
            self.graph
                .node(self.place(self.fires.stations[si].place).node)
                .pos,
        )
    }

    /// The station an on-call firefighter out with its engine comes back to.
    pub fn crew_base(&self, rid: ResidentId) -> Option<PlaceId> {
        let ResState::Crew { unit } = self.resident(rid).state else {
            return None;
        };
        let si = self.station_of_engine(unit)?;
        Some(self.fires.stations[si].place)
    }

    // -------------------------------------------------------------- panels

    /// "On its way to Fire 1 (blue lights)" and the like.
    pub fn engine_doing(&self, r: &Responder) -> String {
        let fire = self
            .fires
            .fires
            .iter()
            .rfind(|f| f.engine == Some(r.id) && f.burning())
            .map(|f| self.place(f.place).name.clone());
        let at_station = self.station_of_engine(r.id).is_some();
        let blue = if r.blue { " on blue lights" } else { "" };
        match r.phase {
            Stage::Base if at_station => "in the station".into(),
            Stage::Base if !r.note.is_empty() && self.fires.county != Some(r.id) => r.note.clone(),
            Stage::Base => "at base in the towns".into(),
            Stage::Mobilising if at_station => "the crew are on their way in".into(),
            Stage::Mobilising => "turning out".into(),
            Stage::ToBoundary => format!("on the county road{blue}"),
            Stage::Driving => match (r.leg.as_ref().map(|l| l.dest), fire) {
                (Some(Dest::Fire(_)), Some(n)) => format!("on its way to a fire at {n}{blue}"),
                (Some(Dest::Station(_)), _) => "going back to the station".into(),
                _ => "leaving the village".into(),
            },
            Stage::Held => r.note.clone(),
            Stage::OnScene => match fire {
                Some(n) => format!("at a fire at {n}"),
                None => "at a fire".into(),
            },
            Stage::ToTowns => "on the county road back to the towns".into(),
            _ => String::new(),
        }
    }

    /// One line for a fire.
    pub fn fire_line(&self, f: &Fire) -> String {
        let name = self.place(f.place).name.clone();
        let started = fmt_hm(f.started);
        match (f.arrived, f.out) {
            (_, Some(o)) if f.done => format!(
                "Fire {} at {name} ({started}): {}, out {}{}",
                f.id + 1,
                f.extent.label(),
                fmt_hm(o),
                if f.damage_p > 0 {
                    format!(", {}", self.money_of_day(f.damage_p))
                } else {
                    String::new()
                }
            ),
            (_, Some(_)) => format!(
                "Fire {} at {name} ({started}): {}, {} damage, repairs until {}",
                f.id + 1,
                f.extent.label(),
                self.money_of_day(f.damage_p),
                f.repaired_by.map(|t| self.when(t)).unwrap_or_default()
            ),
            (Some(a), None) => format!(
                "Fire {} at {name}: being put out (engine there at {})",
                f.id + 1,
                fmt_hm(a)
            ),
            (None, None) => match f.engine {
                Some(u) => {
                    let r = &self.emergency.responders[u.index()];
                    let doing = match (r.phase, r.leg.as_ref().map(|l| l.dest)) {
                        (Stage::Driving, Some(Dest::Fire(_))) => {
                            format!("on its way{}", if r.blue { " on blue lights" } else { "" })
                        }
                        _ => self.engine_doing(r),
                    };
                    format!("Fire {} at {name}: {} {doing}", f.id + 1, r.name)
                }
                None if !f.reported => format!("Fire {} at {name}: just started", f.id + 1),
                None => format!(
                    "Fire {} at {name}: waiting for an engine ({})",
                    f.id + 1,
                    f.why
                ),
            },
        }
    }

    /// Fires not yet put right, a line each.
    pub fn fire_lines(&self) -> Vec<String> {
        self.fires
            .fires
            .iter()
            .filter(|f| !f.done)
            .map(|f| self.fire_line(f))
            .collect()
    }

    /// A fire station's roster, engine and cover, for its panel.
    pub fn station_lines(&self, p: PlaceId) -> Vec<String> {
        let mut v = Vec::new();
        let Some(st) = self.fires.stations.iter().find(|s| s.place == p) else {
            v.push("Fire station: its crew are recruited at the next payday".into());
            return v;
        };
        let r = &self.emergency.responders[st.engine.index()];
        v.push(format!("{}: {}", r.name, self.engine_doing(r)));
        let names: Vec<String> = st
            .roster
            .iter()
            .map(|x| self.resident(*x).name.clone())
            .collect();
        v.push(format!(
            "On call: {} of {} ({})",
            st.roster.len(),
            self.fire_posts(st.place),
            if names.is_empty() {
                "nobody within five minutes' walk".into()
            } else {
                names.join(", ")
            }
        ));
        v.push(format!(
            "Calls {}; paid {}{}",
            st.calls,
            self.pounds_of_day(st.paid_p),
            if st.owed_p > 0 {
                format!(", owed {}", self.pounds_of_day(st.owed_p))
            } else {
                String::new()
            }
        ));
        for c in &st.cover {
            v.push(format!(
                "Covers {}'s villages: they pay {}% (paid {}{})",
                self.council_label(c.partner),
                c.share_pct,
                self.pounds_of_day(c.paid_p),
                if c.owed_p > 0 {
                    format!(", owed {}", self.pounds_of_day(c.owed_p))
                } else {
                    String::new()
                }
            ));
        }
        v
    }

    // ---------------------------------------------------------- invariants

    pub fn fire_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        let f = &self.fires;
        if *f == Fires::default() {
            return v;
        }
        // Everyone aboard an engine is in its station's crew, and the
        // other way round.
        for r in &self.residents {
            if let ResState::Crew { unit } = r.state {
                let ok = f
                    .stations
                    .iter()
                    .any(|s| s.engine == unit && s.crew.contains(&r.id));
                if !ok {
                    v.push(format!("{} is out with {unit} but not in its crew", r.id));
                }
            }
        }
        for s in &f.stations {
            for c in &s.crew {
                if self.resident(*c).state != (ResState::Crew { unit: s.engine }) {
                    v.push(format!("{c} is in {}'s crew but not aboard", s.engine));
                }
            }
            for c in &s.ready {
                if self.resident(*c).state != ResState::At(s.place) {
                    v.push(format!("{c} is kitted up but not at the station"));
                }
            }
            let phase = self.emergency.responders[s.engine.index()].phase;
            if !s.crew.is_empty() && phase == Stage::Base {
                v.push(format!("{} is in its station with a crew aboard", s.engine));
            }
            if s.fire.is_some() != (phase != Stage::Base) {
                v.push(format!(
                    "{}: out {:?} but call {:?}",
                    s.engine, phase, s.fire
                ));
            }
            if let Some(fi) = s.fire {
                if f.fires[fi as usize].engine != Some(s.engine) {
                    v.push(format!(
                        "{} is on Fire {fi} but the fire says not",
                        s.engine
                    ));
                }
            }
            if s.owed_p < 0 || s.cover.iter().any(|c| c.owed_p < 0) {
                v.push(format!("{}: owed below nothing", s.engine));
            }
        }
        let mut places: Vec<PlaceId> = f
            .fires
            .iter()
            .filter(|x| x.burning())
            .map(|x| x.place)
            .collect();
        let n = places.len();
        places.sort();
        places.dedup();
        if places.len() != n {
            v.push("two fires burning in one home".into());
        }
        for x in &f.fires {
            if x.arrived.is_some() && x.engine.is_none() {
                v.push(format!(
                    "Fire {}: an engine arrived but none was sent",
                    x.id
                ));
            }
            if x.out.is_some() && x.arrived.is_none() {
                v.push(format!("Fire {}: out with no engine there", x.id));
            }
        }
        v
    }
}

/// "8 min 15 s"
pub fn mins_secs(t: Tick) -> String {
    let (m, sec) = (t / MIN, t % MIN);
    if m == 0 {
        format!("{sec} s")
    } else {
        format!("{m} min {sec} s")
    }
}

#[cfg(test)]
#[path = "fire_tests.rs"]
mod tests;
