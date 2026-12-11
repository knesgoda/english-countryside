//! Villagers' lifecycle (SYS-08): the villager calendar, birthdays, births,
//! partnerships, leaving home, deaths and departures, and the archive of
//! people who have died or moved away.
//!
//! Founder decision (2026-12-11): a villager year passes every 28 game days,
//! a week per season. Daily routines keep the ordinary clock.

use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, persist_unit_enum, SimRng, Tick};

/// Game days in a villager year.
pub const YEAR_DAYS: u64 = 28;
/// Game days in a season.
pub const SEASON_DAYS: u64 = 7;

pub const SEASONS: [&str; 4] = ["Spring", "Summer", "Autumn", "Winter"];

/// Villager year of game day `day` (day 1 is the first day of spring, year 1).
pub fn year_of(day: u64) -> u64 {
    (day.max(1) - 1) / YEAR_DAYS + 1
}

/// Day of the villager year, 0..28.
pub fn day_of_year(day: u64) -> u64 {
    (day.max(1) - 1) % YEAR_DAYS
}

/// "Spring, year 1" style label for a game day.
pub fn season_label(day: u64) -> String {
    let d = day_of_year(day);
    format!(
        "{}, year {}",
        SEASONS[(d / SEASON_DAYS) as usize],
        year_of(day)
    )
}

/// A birthday (day of the villager year) in words: "Summer day 3".
pub fn birthday_label(day_of_year: u64) -> String {
    format!(
        "{} day {}",
        SEASONS[((day_of_year % YEAR_DAYS) / SEASON_DAYS) as usize],
        day_of_year % SEASON_DAYS + 1
    )
}

/// Chance of dying within a year at this age, parts per million.
/// Rounded from recent English life tables (both sexes together).
pub fn mortality_ppm(age: u32) -> u64 {
    match age {
        0 => 2_000,
        1..=14 => 100,
        15..=24 => 400,
        25..=34 => 700,
        35..=44 => 1_300,
        45..=54 => 2_800,
        55..=64 => 6_500,
        65..=74 => 16_000,
        75..=84 => 45_000,
        85..=94 => 130_000,
        _ => 330_000,
    }
}

/// Why someone is no longer in the village.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Departure {
    Died,
    MovedAway,
}
persist_unit_enum!(Departure {
    Died = 0,
    MovedAway = 1
});

/// A compact record kept for every person who has died or moved away. The
/// resident record itself stays (IDs are never reused), marked gone.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Archived {
    pub who: ResidentId,
    pub name: String,
    pub age: u32,
    pub household: HouseholdId,
    pub at: Tick,
    pub how: Departure,
    /// In plain words: "old age", "no home free in the village", ...
    pub reason: String,
}
persist_struct!(Archived {
    who,
    name,
    age,
    household,
    at,
    how,
    reason
});

/// Counts for one villager year.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct YearBook {
    pub year: u64,
    pub births: u32,
    pub deaths: u32,
    pub couples: u32,
    pub new_households: u32,
    pub moved_away: u32,
    pub retirements: u32,
    pub came_of_age: u32,
}
persist_struct!(YearBook {
    year,
    births,
    deaths,
    couples,
    new_households,
    moved_away,
    retirements,
    came_of_age
});

/// A household expecting a baby.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Expecting {
    pub household: HouseholdId,
    /// The parents (one or two).
    pub parents: Vec<ResidentId>,
    pub due_day: u64,
}
persist_struct!(Expecting {
    household,
    parents,
    due_day
});

/// Someone who wants a home of their own but none is free yet.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Waiting {
    pub who: ResidentId,
    /// With their partner, if they are a couple living apart.
    pub with: Option<ResidentId>,
    pub since_day: u64,
}
persist_struct!(Waiting {
    who,
    with,
    since_day
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Lifecycle {
    pub enabled: bool,
    /// People born in the village: who, and the game day they were born.
    /// Everyone else's birthday is drawn from their own seeded stream.
    pub born: Vec<(ResidentId, u64)>,
    pub expecting: Vec<Expecting>,
    pub waiting: Vec<Waiting>,
    /// Residents walking out of the village for good.
    pub leaving: Vec<ResidentId>,
    /// Children whose last adult died, until the relative caring for them
    /// arrives. A relative walking to them counts as being looked after.
    pub bereaved: Vec<(ResidentId, ResidentId)>,
    pub archive: Vec<Archived>,
    /// One entry per villager year so far (the last one is this year).
    pub years: Vec<YearBook>,
}
persist_struct!(Lifecycle {
    enabled,
    born,
    expecting,
    waiting,
    leaving,
    bereaved,
    archive,
    years
});

impl Lifecycle {
    /// Day of the villager year (0..28) on which `who` has their birthday.
    pub fn birthday(&self, seed: u64, who: ResidentId) -> u64 {
        match self.born.binary_search_by_key(&who, |b| b.0) {
            Ok(i) => day_of_year(self.born[i].1),
            Err(_) => SimRng::stream(seed, "birthday", who.0 as u64).below(YEAR_DAYS),
        }
    }

    /// The game day `who` was born, if they were born in the village.
    pub fn born_on(&self, who: ResidentId) -> Option<u64> {
        self.born
            .binary_search_by_key(&who, |b| b.0)
            .ok()
            .map(|i| self.born[i].1)
    }

    pub fn year_mut(&mut self, year: u64) -> &mut YearBook {
        if self.years.last().map(|y| y.year) != Some(year) {
            self.years.push(YearBook {
                year,
                ..Default::default()
            });
        }
        self.years.last_mut().expect("year")
    }

    pub fn archived(&self, who: ResidentId) -> Option<&Archived> {
        self.archive.iter().find(|a| a.who == who)
    }

    pub fn is_leaving(&self, who: ResidentId) -> bool {
        self.leaving.contains(&who)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calendar_runs_a_week_per_season() {
        assert_eq!(season_label(1), "Spring, year 1");
        assert_eq!(season_label(8), "Summer, year 1");
        assert_eq!(season_label(28), "Winter, year 1");
        assert_eq!(season_label(29), "Spring, year 2");
        assert_eq!(birthday_label(0), "Spring day 1");
        assert_eq!(birthday_label(27), "Winter day 7");
    }

    #[test]
    fn mortality_rises_with_age() {
        let mut last = 0;
        for age in [1, 20, 30, 40, 50, 60, 70, 80, 90, 100] {
            assert!(mortality_ppm(age) >= last);
            last = mortality_ppm(age);
        }
    }
}
