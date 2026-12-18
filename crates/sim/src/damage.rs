//! Flood harm to buildings (SYS-13 part 3; T-09 part 5).
//!
//! With flood harm on (`SetFloodHarm`), water standing on the ground at a
//! building (the brook over its banks and out across the meadow) gets in
//! once it is deeper than the ground floor stands above the ground: 150 mm,
//! the least height of a damp-proof course above the ground outside
//! (Approved Document C). Only ground floors flood; a flat upstairs stays
//! dry. With flood harm off, water rises and falls on the ground as before
//! and nothing gets in.
//!
//! **Damage** follows the deepest water over the floor, for the floor's
//! area: £200 a square metre for the first water in (floors, skirting,
//! plaster stripped to dry, kitchen units, electrics) and £350 more for
//! every metre of depth, no more past 1.2 m (a game curve, shaped like the
//! Multi-Coloured Manual's depth-damage curves, that gives a 72 m² cottage
//! about £30,000 at 60 cm: the ABI's average domestic flood claim in 2025).
//! The insurer pays the builders; the owner pays the excess: £250 for a
//! home (Flood Re's fixed excess on flood claims), £1,000 for a business
//! (a game choice). A shop's stock on the shop floor is spoiled.
//!
//! **Drying out and repairs** start when the water goes down and take three
//! months for the first water in and about seven and a half more for each
//! metre of depth (no more than a year): families are commonly out of
//! their homes for around six months after a flood (Fishlake, 2019; Storm
//! Babet, 2023), most homes repaired before the year is out (The Flood
//! Hub's recovery timeline). The village's year is 28 days, so each of its
//! days stands for 13 real ones here, as for the crops.
//!
//! **Living with it.** While the water is in, people at home stay upstairs.
//! Once it is out, a household whose home is being repaired lives in a
//! caravan on the drive (as flooded households did at Fishlake), paid for
//! by the insurer, until it is done; nobody new moves into a home under
//! repair. A shop, pub, school, workshop, surgery or any other workplace is
//! shut from the moment the water comes in until it is repaired: its staff
//! stay away, nobody plans to go there, and anyone who arrives is turned
//! away with the reason.

use crate::model::*;
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::time::TICKS_PER_DAY;
use ec_sim_core::{persist_struct, Dec, DecodeError, Enc, Tick};

/// The ground floor stands this far above the ground outside (mm).
pub const FLOOR_MM: i64 = 150;
/// Damage per square metre of flooded floor: for the first water in, and
/// more for each metre of depth (pence).
pub const BASE_P_M2: i64 = 20_000;
pub const DEPTH_P_M2_PER_M: i64 = 35_000;
/// Deeper than this costs no more (mm).
pub const DEEPEST_MM: i64 = 1_200;
/// What the owner pays of the bill: a home (Flood Re), a business.
pub const HOME_EXCESS_P: i64 = 25_000;
pub const BUSINESS_EXCESS_P: i64 = 100_000;
/// Drying out and repairs: real days for the first water in, and more per
/// metre of depth.
pub const REPAIR_DAYS: i64 = 91;
pub const REPAIR_DAYS_PER_M: i64 = 228;

/// Does water get into buildings of this kind (they have a floor on the
/// ground that people use)?
pub fn floods(kind: PlaceKind) -> bool {
    !matches!(
        kind,
        PlaceKind::Gateway | PlaceKind::Region | PlaceKind::BusStop | PlaceKind::Field
    )
}

/// The bill for water `over_mm` deep over `area_m2` of floor (pence).
pub fn damage_p(area_m2: i64, over_mm: i64) -> i64 {
    let d = over_mm.clamp(0, DEEPEST_MM);
    area_m2 * (BASE_P_M2 + DEPTH_P_M2_PER_M * d / 1000)
}

/// How long drying out and repairs take after water `over_mm` deep (ticks
/// of the village's clock).
pub fn repair_ticks(over_mm: i64) -> Tick {
    let d = over_mm.clamp(0, DEEPEST_MM);
    let real_days = REPAIR_DAYS + REPAIR_DAYS_PER_M * d / 1000;
    (real_days * TICKS_PER_DAY as i64 / crate::farm::CROP_DAYS) as Tick
}

/// One flooding of one place, from the water coming in until it is
/// repaired.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wet {
    pub place: PlaceId,
    pub building: BuildingId,
    pub kind: PlaceKind,
    /// The floor that flooded (m²).
    pub area_m2: i64,
    pub water_in: Tick,
    /// When it last went down (None: still in).
    pub water_out: Option<Tick>,
    /// The deepest over the floor (mm).
    pub deepest_mm: i64,
    /// Repaired by (set when the water goes down).
    pub until: Option<Tick>,
    pub damage_p: i64,
    /// What the owner paid of it.
    pub excess_p: i64,
    /// Shop goods spoiled.
    pub stock_lost: i64,
    pub done: bool,
    /// Who lived there when the water came in.
    pub household: Option<HouseholdId>,
}
persist_struct!(Wet {
    place,
    building,
    kind,
    area_m2,
    water_in,
    water_out,
    deepest_mm,
    until,
    damage_p,
    excess_p,
    stock_lost,
    done,
    household
});

impl Wet {
    /// Water in, or drying out and being repaired.
    pub fn open(&self) -> bool {
        !self.done
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DamageNote {
    pub t: Tick,
    pub place: PlaceId,
    pub text: String,
}
persist_struct!(DamageNote { t, place, text });

/// The village's flooded buildings (`damage` save chunk, written once water
/// has got into one).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Damage {
    pub wet: Vec<Wet>,
    pub notes: Vec<DamageNote>,
}
persist_struct!(Damage { wet, notes });

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.damage);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Damage, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.damage != Damage::default()
}

impl Damage {
    /// The flooding of `place` not yet put right.
    pub fn open_at(&self, place: PlaceId) -> Option<usize> {
        if self.wet.is_empty() {
            return None;
        }
        self.wet.iter().rposition(|w| w.place == place && w.open())
    }
}

impl World {
    /// Shut after a flood (water in, or drying out and being repaired): any
    /// place but a home.
    pub fn shut_for_repairs(&self, place: PlaceId) -> bool {
        self.damage
            .open_at(place)
            .is_some_and(|i| self.damage.wet[i].kind != PlaceKind::Home)
    }

    /// A home being dried out and repaired, its household (if any) in a
    /// caravan on the drive; or with the water still in.
    pub fn home_under_repair(&self, place: PlaceId) -> bool {
        self.damage
            .open_at(place)
            .is_some_and(|i| self.damage.wet[i].kind == PlaceKind::Home)
            || self.fire_repairs_at(place)
    }

    /// Shut now: for flood repairs, or (utilities on) without power or
    /// water.
    pub fn shut_now(&self, place: PlaceId) -> bool {
        self.shut_for_repairs(place) || self.utility_shut(place)
    }

    /// Why `place` is shut, for whoever is turned away.
    pub fn shut_reason(&self, place: PlaceId) -> Option<String> {
        let Some(i) = self.damage.open_at(place) else {
            return self.utility_shut_reason(place);
        };
        let w = &self.damage.wet[i];
        Some(match w.until {
            None => format!("{} has flood water in it", self.place(place).name),
            Some(u) => format!(
                "{} is shut for flood repairs until {}",
                self.place(place).name,
                self.when(u)
            ),
        })
    }

    /// Water over the floor of `place` now (mm; 0 or less: dry).
    pub fn water_over_floor(&self, place: PlaceId) -> i64 {
        let p = self.place(place);
        if self.units[p.unit.index()].floor > 0 || !floods(p.kind) {
            return 0;
        }
        let Some(f) = self
            .graph
            .footprints
            .iter()
            .find(|f| f.building == p.building)
        else {
            return 0;
        };
        let corners = f.corners();
        let water = corners.iter().map(|c| self.water_at(*c)).max().unwrap_or(0);
        // Flood guards keep it out until it comes over them.
        if water <= crate::defences::GUARD_MM && self.defences.guarded(place) {
            return 0;
        }
        // A raised floor stands that much higher (Section 51).
        water - FLOOR_MM - self.floor_raise(p.building)
    }

    /// The floor area of `place` (its building's footprint shared between
    /// the places on its ground floor), m².
    pub(crate) fn floor_m2(&self, place: PlaceId) -> i64 {
        let p = self.place(place);
        let Some(f) = self
            .graph
            .footprints
            .iter()
            .find(|f| f.building == p.building)
        else {
            return 0;
        };
        let area = (f.area_mm2() / 1_000_000) as i64;
        let ground = self
            .places
            .iter()
            .filter(|q| {
                q.building == p.building && self.units[q.unit.index()].floor == 0 && floods(q.kind)
            })
            .count()
            .max(1) as i64;
        area / ground
    }

    fn damage_note(&mut self, place: PlaceId, text: String) {
        let t = self.tick;
        self.log(format!("{}: {text}", self.place(place).name));
        self.damage.notes.push(DamageNote { t, place, text });
    }

    /// The household living at `place`.
    pub fn household_at(&self, place: PlaceId) -> Option<HouseholdId> {
        self.households
            .iter()
            .enumerate()
            .find(|(_, h)| h.home == place && !h.members.is_empty())
            .map(|(i, _)| HouseholdId(i as u32))
    }

    /// The repairs to `wet[i]` have just finished. When no other place in
    /// its building is still wet or being repaired, the building's repairs
    /// are done: Some(whether a home was among the places this flood
    /// reached). None while another place's repairs go on. One flood is the
    /// places whose spells (water in to repaired) run into one another.
    fn building_repairs_done(&self, i: usize) -> Option<bool> {
        let wet = &self.damage.wet;
        let b = wet[i].building;
        if wet.iter().any(|w| w.building == b && w.open()) {
            return None;
        }
        let mut from = wet[i].water_in;
        loop {
            let earliest = wet
                .iter()
                .filter(|w| w.building == b && w.until.is_some_and(|u| u >= from))
                .map(|w| w.water_in)
                .min()
                .unwrap_or(from);
            if earliest >= from {
                break;
            }
            from = earliest;
        }
        Some(wet.iter().any(|w| {
            w.building == b && w.kind == PlaceKind::Home && w.until.is_some_and(|u| u >= from)
        }))
    }

    /// The half hour, after the water's: water into buildings, out again,
    /// repairs finished.
    pub(crate) fn damage_step(&mut self, t: Tick) {
        // Repairs done.
        for i in 0..self.damage.wet.len() {
            let w = &self.damage.wet[i];
            if w.done || w.until.is_none_or(|u| u > t) {
                continue;
            }
            self.damage.wet[i].done = true;
            let w = self.damage.wet[i].clone();
            // Heritage: the repairs leave new parts behind them, once for
            // the building when the last of its flooded places is done.
            if let Some(home) = self.building_repairs_done(i) {
                self.condition_flood_repaired(w.building, home);
            }
            let text = if w.kind == PlaceKind::Home {
                match self.household_at(w.place) {
                    Some(_) => "dried out and repaired: the household is back in from the caravan"
                        .to_string(),
                    None => "dried out and repaired".to_string(),
                }
            } else {
                "dried out and repaired: open again".to_string()
            };
            self.damage_note(w.place, text);
        }
        let water_in = self
            .damage
            .wet
            .iter()
            .any(|w| w.open() && w.water_out.is_none());
        let over_banks = self
            .water
            .brooks
            .iter()
            .any(|b| b.depth_mm > b.bank_mm + FLOOR_MM);
        // Water standing on shaped land counts too (Section 77).
        let over_banks = over_banks || self.ground_water_standing();
        if !water_in && !(self.water.harm && over_banks) {
            return;
        }
        // Where to look: every ground floor while the water is out with flood
        // harm on; else only where it is in already (to see it go).
        let places: Vec<PlaceId> = if self.water.harm && over_banks {
            self.places
                .iter()
                .filter(|p| floods(p.kind) && self.units[p.unit.index()].floor == 0)
                .map(|p| p.id)
                .collect()
        } else {
            self.damage
                .wet
                .iter()
                .filter(|w| w.open() && w.water_out.is_none())
                .map(|w| w.place)
                .collect()
        };
        for place in places {
            let over = self.water_over_floor(place);
            let open = self.damage.open_at(place);
            match open {
                None if over > 0 && self.water.harm => self.water_comes_in(place, over, t),
                None => {}
                Some(i) => {
                    let still = self.damage.wet[i].water_out.is_none();
                    if over > 0 && self.water.harm {
                        let w = &mut self.damage.wet[i];
                        w.deepest_mm = w.deepest_mm.max(over);
                        if !still {
                            // In again before it was put right: the drying
                            // starts over when it goes down.
                            w.water_out = None;
                            w.until = None;
                            self.damage_note(
                                place,
                                format!(
                                    "flood water came in again, {} over the floor",
                                    fmt_cm(over)
                                ),
                            );
                        }
                    } else if still {
                        self.water_goes_down(i, t);
                    }
                }
            }
        }
    }

    /// Flood water comes into `place` now, `over_mm` over its floor, as the
    /// flood step would find it (for tests and tools; the flood step itself
    /// finds water at the building).
    #[doc(hidden)]
    pub fn flood_place_now(&mut self, place: PlaceId, over_mm: i64) {
        if self.damage.open_at(place).is_none() && over_mm > 0 {
            let t = self.tick;
            self.water_comes_in(place, over_mm, t);
        }
    }

    fn water_comes_in(&mut self, place: PlaceId, over: i64, t: Tick) {
        let p = self.place(place).clone();
        let household = if p.kind == PlaceKind::Home {
            self.household_at(place)
        } else {
            None
        };
        // The shop floor's goods are spoiled.
        let mut lost = 0;
        if let Some(si) = self.shops.iter().position(|s| s.place == place) {
            let s = &self.shops[si];
            let (sid, units) = (s.id, s.shelf_units);
            if units > 0 {
                self.shops[si].shelf_units = 0;
                self.transfer(
                    Ledger::Stock,
                    Account::Shelf(sid),
                    Account::External,
                    units,
                    "spoiled by flood water",
                    None,
                );
                lost = units;
            }
        }
        let area_m2 = self.floor_m2(place);
        self.damage.wet.push(Wet {
            place,
            building: p.building,
            kind: p.kind,
            area_m2,
            water_in: t,
            water_out: None,
            deepest_mm: over,
            until: None,
            damage_p: 0,
            excess_p: 0,
            stock_lost: lost,
            done: false,
            household,
        });
        if p.kind == PlaceKind::Surgery {
            self.surgery_flooded(place);
        }
        // Anyone there, or still meaning to go there today, re-plans the day
        // without it (staff go home, shoppers go elsewhere or not at all).
        if p.kind != PlaceKind::Home {
            let mut hs: Vec<HouseholdId> = self
                .residents
                .iter()
                .filter(|r| {
                    matches!(r.state, ResState::At(x) if x == place)
                        || r.plan
                            .iter()
                            .skip(r.plan_idx as usize)
                            .any(|a| a.dest == place)
                })
                .map(|r| r.household)
                .collect();
            hs.sort();
            hs.dedup();
            for h in hs {
                self.schedule(t, crate::world::Event::Replan { household: h });
            }
        }
        self.condition_note(
            p.building,
            format!("{} flooded, {} over the floor", p.name, fmt_cm(over)),
        );
        let mut text = format!("flood water came in, {} over the floor", fmt_cm(over));
        if household.is_some() {
            text.push_str("; the family moved upstairs");
        } else if p.kind != PlaceKind::Home {
            text.push_str("; shut");
        }
        if lost > 0 {
            text.push_str(&format!("; {lost} units of stock spoiled"));
        }
        self.damage_note(place, text);
    }

    fn water_goes_down(&mut self, i: usize, t: Tick) {
        let w = self.damage.wet[i].clone();
        let bill = damage_p(w.area_m2, w.deepest_mm);
        let until = t + repair_ticks(w.deepest_mm);
        // The owner pays the excess; the insurer the rest (to builders from
        // the towns).
        let excess = if w.kind == PlaceKind::Home {
            HOME_EXCESS_P
        } else {
            BUSINESS_EXCESS_P
        }
        .min(bill);
        // One claim, one excess: water in again before the repairs were
        // done asks only for what is still owed.
        let owed = (excess - w.excess_p).max(0);
        let payer = if w.kind == PlaceKind::Home {
            self.household_at(w.place).map(Account::Household)
        } else {
            self.business_at(w.place).map(|b| self.business_account(b))
        };
        let paid = match payer {
            Some(a) if self.finance.enabled && owed > 0 => {
                self.move_money(a, Account::External, owed, "flood excess", None)
            }
            _ => 0,
        };
        {
            let x = &mut self.damage.wet[i];
            x.water_out = Some(t);
            x.until = Some(until);
            // A second flooding before the first was put right is one claim.
            x.damage_p = x.damage_p.max(bill);
            x.excess_p += paid;
        }
        let hours = (t - w.water_in) / ec_sim_core::time::TICKS_PER_HOUR;
        let mut text = format!(
            "the water went down after {hours} hours ({} at its deepest): damage {}, the insurer pays all but {}; drying out and repairs until {}",
            fmt_cm(w.deepest_mm),
            self.money_of_day(bill),
            self.money_of_day(excess),
            self.when(until)
        );
        if w.kind == PlaceKind::Home && self.household_at(w.place).is_some() {
            text.push_str("; the household lives in a caravan on the drive till then");
        } else if w.kind != PlaceKind::Home {
            text.push_str("; shut till then");
        }
        if paid < owed && payer.is_some() && self.finance.enabled {
            text.push_str(&format!(
                " ({} of the excess paid: all they had)",
                self.money_of_day(paid)
            ));
        }
        self.damage_note(w.place, text);
    }

    /// The flooded buildings, a line each (those not yet put right).
    pub fn damage_lines(&self) -> Vec<String> {
        self.damage
            .wet
            .iter()
            .filter(|w| w.open())
            .map(|w| {
                let name = &self.place(w.place).name;
                match w.until {
                    None => format!(
                        "{name}: flood water in it ({} at its deepest)",
                        fmt_cm(w.deepest_mm)
                    ),
                    Some(u) => format!(
                        "{name}: {} until {}",
                        if w.kind == PlaceKind::Home {
                            "drying out and repairs, the household in a caravan,"
                        } else {
                            "shut for flood repairs"
                        },
                        self.when(u)
                    ),
                }
            })
            .collect()
    }

    pub(crate) fn damage_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        for (i, w) in self.damage.wet.iter().enumerate() {
            if w.deepest_mm <= 0 {
                v.push(format!("flooding {i} with no water in"));
            }
            if let (Some(o), Some(u)) = (w.water_out, w.until) {
                if u < o || o < w.water_in {
                    v.push(format!("flooding {i} out of order"));
                }
            }
            if w.done && w.until.is_none() {
                v.push(format!("flooding {i} repaired before the water went"));
            }
            if w.excess_p > w.damage_p.max(0) {
                v.push(format!("flooding {i}: excess over the bill"));
            }
            let open = self
                .damage
                .wet
                .iter()
                .filter(|x| x.place == w.place && x.open())
                .count();
            if open > 1 {
                v.push(format!("{} flooded twice at once", w.place));
            }
            if self.units[self.place(w.place).unit.index()].floor > 0 {
                v.push(format!("{} flooded upstairs", w.place));
            }
        }
        v
    }
}

/// "12 cm".
pub fn fmt_cm(mm: i64) -> String {
    if mm < 10 {
        format!("{mm} mm")
    } else {
        format!("{} cm", (mm + 5) / 10)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cottage_at_sixty_centimetres_is_the_average_claim() {
        // 72 m² at 60 cm: about the ABI's £30,000.
        let p = damage_p(72, 600);
        assert!((2_900_000..=3_000_000).contains(&p), "{p}");
        assert_eq!(damage_p(72, 2_000), damage_p(72, DEEPEST_MM));
        assert!(damage_p(72, 50) < damage_p(72, 300));
    }

    #[test]
    fn repairs_take_three_months_to_a_year() {
        let day = TICKS_PER_DAY as i64;
        let real = |mm| repair_ticks(mm) as i64 * crate::farm::CROP_DAYS / day;
        assert_eq!(real(0), 91);
        assert!((180..=184).contains(&real(400)), "{}", real(400));
        assert!(real(5_000) <= 365);
    }
}
