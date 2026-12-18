//! World statistics export (register L1: GP-091; Section 91).
//!
//! PRD: "Export selected population, economy and transport metrics with
//! dates, units and documented fidelity."
//!
//! Every metric here is read from the world's own records: nothing is
//! estimated for the export. Each carries its group, its unit (and how
//! many decimals the stored whole number holds: money is kept in pence,
//! so pounds have two), whether it is a reading now or a running total
//! since the start, and its fidelity: `exact` (a count or sum of the
//! simulation's own records, the same number the game's panels show) or
//! `modelled` (an outcome of simplified rules, with the note saying
//! which). `csv` writes one row per metric with the date, the day, the time
//! and the tick, so exports appended to one file make a dated series;
//! `fidelity_doc` writes the definitions that go beside it. Reading
//! changes nothing in the world.

use crate::model::*;
use crate::world::World;
use ec_sim_core::time::{day_of, fmt_clock};

pub const FORMAT: &str = "ec-stats 1";
pub const CSV_HEADER: &str = "date,day,time,tick,group,metric,name,value,unit,kind,fidelity";

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Group {
    Population,
    Economy,
    Transport,
}

impl Group {
    pub fn name(self) -> &'static str {
        match self {
            Group::Population => "population",
            Group::Economy => "economy",
            Group::Transport => "transport",
        }
    }
}

/// Which metrics an export holds.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Selection {
    #[default]
    All,
    Only(Group),
}

impl Selection {
    pub const CYCLE: [Selection; 4] = [
        Selection::All,
        Selection::Only(Group::Population),
        Selection::Only(Group::Economy),
        Selection::Only(Group::Transport),
    ];

    pub fn next(self) -> Selection {
        let i = Self::CYCLE.iter().position(|s| *s == self).unwrap_or(0);
        Self::CYCLE[(i + 1) % Self::CYCLE.len()]
    }

    pub fn name(self) -> &'static str {
        match self {
            Selection::All => "all",
            Selection::Only(g) => g.name(),
        }
    }

    pub fn holds(self, g: Group) -> bool {
        match self {
            Selection::All => true,
            Selection::Only(x) => x == g,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fidelity {
    /// Counted or summed from the simulation's own records.
    Exact,
    /// The outcome of simplified rules (the note says which).
    Modelled,
}

impl Fidelity {
    pub fn name(self) -> &'static str {
        match self {
            Fidelity::Exact => "exact",
            Fidelity::Modelled => "modelled",
        }
    }
}

pub struct Metric {
    pub id: &'static str,
    pub group: Group,
    pub name: &'static str,
    pub unit: &'static str,
    /// Decimals in the stored whole number (pence: 2 for pounds).
    pub decimals: u32,
    /// A running total since the start (else a reading now).
    pub total: bool,
    pub fidelity: Fidelity,
    pub note: &'static str,
    pub read: fn(&World) -> i64,
}

fn n(x: usize) -> i64 {
    x as i64
}

fn village_jobs(w: &World) -> impl Iterator<Item = &Job> {
    w.jobs.iter().filter(|j| {
        !w.is_regional_job(j.id) && w.place(j.place).kind != crate::model::PlaceKind::Gone
    })
}

/// Append-only: ids are what a series is joined on.
pub const METRICS: &[Metric] = &[
    Metric {
        id: "residents",
        group: Group::Population,
        name: "Residents",
        unit: "people",
        decimals: 0,
        total: false,
        fidelity: Fidelity::Exact,
        note: "everyone living in the village now (the panel's residents)",
        read: |w| n(w.population()),
    },
    Metric {
        id: "households",
        group: Group::Population,
        name: "Households",
        unit: "households",
        decimals: 0,
        total: false,
        fidelity: Fidelity::Exact,
        note: "households living here now",
        read: |w| n(w.live_households()),
    },
    Metric {
        id: "homes",
        group: Group::Population,
        name: "Homes",
        unit: "homes",
        decimals: 0,
        total: false,
        fidelity: Fidelity::Exact,
        note: "every home, lived in or not",
        read: |w| n(w.places.iter().filter(|p| p.kind == PlaceKind::Home).count()),
    },
    Metric {
        id: "homes_empty",
        group: Group::Population,
        name: "Empty homes",
        unit: "homes",
        decimals: 0,
        total: false,
        fidelity: Fidelity::Exact,
        note: "homes nobody lives in now",
        read: |w| n(w.vacant_homes().len()),
    },
    Metric {
        id: "village_jobs",
        group: Group::Population,
        name: "Village jobs",
        unit: "posts",
        decimals: 0,
        total: false,
        fidelity: Fidelity::Exact,
        note: "posts at the village's own workplaces",
        read: |w| n(village_jobs(w).count()),
    },
    Metric {
        id: "village_jobs_filled",
        group: Group::Population,
        name: "Village jobs filled",
        unit: "posts",
        decimals: 0,
        total: false,
        fidelity: Fidelity::Exact,
        note: "village posts with someone in them",
        read: |w| n(village_jobs(w).filter(|j| j.holder.is_some()).count()),
    },
    Metric {
        id: "regional_jobs_held",
        group: Group::Population,
        name: "Jobs held in the towns",
        unit: "posts",
        decimals: 0,
        total: false,
        fidelity: Fidelity::Modelled,
        note: "posts beyond the map held by villagers; the towns are a place standing for the region, not simulated streets",
        read: |w| {
            n(w.jobs
                .iter()
                .filter(|j| w.is_regional_job(j.id) && j.holder.is_some())
                .count())
        },
    },
    Metric {
        id: "council_cash",
        group: Group::Economy,
        name: "Council account",
        unit: "GBP",
        decimals: 2,
        total: false,
        fidelity: Fidelity::Exact,
        note: "the first village's council account now, money of the day (the panel's account line)",
        read: |w| w.finance.parish.cash_p,
    },
    Metric {
        id: "household_cash",
        group: Group::Economy,
        name: "Households' money",
        unit: "GBP",
        decimals: 2,
        total: false,
        fidelity: Fidelity::Modelled,
        note: "summed over households living here; household budgets follow simplified rules (wages, rent, shop, car and fares)",
        read: |w| {
            w.households
                .iter()
                .filter(|h| !h.members.is_empty())
                .map(|h| h.cash_p)
                .sum()
        },
    },
    Metric {
        id: "shop_sales",
        group: Group::Economy,
        name: "Shop sales",
        unit: "units",
        decimals: 0,
        total: true,
        fidelity: Fidelity::Modelled,
        note: "goods sold by the village shops since the start; goods are abstract units, not products",
        read: |w| w.shops.iter().map(|s| s.sales_units as i64).sum(),
    },
    Metric {
        id: "shop_unmet",
        group: Group::Economy,
        name: "Shop visits left empty-handed",
        unit: "visits",
        decimals: 0,
        total: true,
        fidelity: Fidelity::Exact,
        note: "shop visits that found the shelf empty, since the start",
        read: |w| w.shops.iter().map(|s| s.unmet_visits as i64).sum(),
    },
    Metric {
        id: "roads",
        group: Group::Transport,
        name: "Roads",
        unit: "roads",
        decimals: 0,
        total: false,
        fidelity: Fidelity::Exact,
        note: "roads standing (removed ones not counted)",
        read: |w| n(w.roads.iter().filter(|r| !r.removed).count()),
    },
    Metric {
        id: "road_length",
        group: Group::Transport,
        name: "Road length",
        unit: "m",
        decimals: 3,
        total: false,
        fidelity: Fidelity::Exact,
        note: "length of the roads standing on the map, along their curves, in millimetres shown as metres",
        read: |w| {
            w.roads
                .iter()
                .filter(|r| !r.removed)
                .map(|r| w.road_length_mm(r.id))
                .sum()
        },
    },
    Metric {
        id: "junctions",
        group: Group::Transport,
        name: "Junctions",
        unit: "junctions",
        decimals: 0,
        total: false,
        fidelity: Fidelity::Exact,
        note: "junctions standing",
        read: |w| {
            n(w.junctions
                .junctions
                .iter()
                .filter(|j| !j.removed)
                .count())
        },
    },
    Metric {
        id: "cars",
        group: Group::Transport,
        name: "Cars",
        unit: "cars",
        decimals: 0,
        total: false,
        fidelity: Fidelity::Exact,
        note: "cars owned by households now (sold or scrapped ones not counted)",
        read: |w| {
            n(w.transport
                .vehicles
                .iter()
                .filter(|v| v.state != ec_sim_logistics::transport::VehicleState::Gone)
                .count())
        },
    },
    Metric {
        id: "car_distance",
        group: Group::Transport,
        name: "Distance driven",
        unit: "km",
        decimals: 3,
        total: true,
        fidelity: Fidelity::Modelled,
        note: "by villagers' cars since the start, in metres shown as kilometres; drives beyond the map are timed trips, not driven street by street",
        read: |w| w.transport.vehicles.iter().map(|v| v.driven_m).sum(),
    },
    Metric {
        id: "bus_boardings",
        group: Group::Transport,
        name: "Bus boardings",
        unit: "boardings",
        decimals: 0,
        total: true,
        fidelity: Fidelity::Exact,
        note: "people getting on the county bus since the start",
        read: |w| w.bus.stats.boardings as i64,
    },
    Metric {
        id: "bus_left_behind",
        group: Group::Transport,
        name: "Left behind by a full bus",
        unit: "times",
        decimals: 0,
        total: true,
        fidelity: Fidelity::Exact,
        note: "times someone was left at a stop because the bus was full, since the start",
        read: |w| w.bus.stats.left_behind as i64,
    },
    Metric {
        id: "failed_drives",
        group: Group::Transport,
        name: "Drives that could not set off",
        unit: "drives",
        decimals: 0,
        total: true,
        fidelity: Fidelity::Exact,
        note: "no car, the road closed or gone, or a wait in the towns for the road home, since the start",
        read: |w| w.transport.failed_drives as i64,
    },
];

/// A whole number with `decimals` places, as text ("1234.56").
pub fn fixed(v: i64, decimals: u32) -> String {
    if decimals == 0 {
        return v.to_string();
    }
    let p = 10i64.pow(decimals);
    let sign = if v < 0 { "-" } else { "" };
    let a = v.unsigned_abs();
    format!(
        "{sign}{}.{:0width$}",
        a / p as u64,
        a % p as u64,
        width = decimals as usize
    )
}

/// The date as the export gives it: the season and year (quoted in the
/// CSV: "Spring, year 1" has a comma).
pub fn date(w: &World) -> String {
    w.date_label(day_of(w.tick))
}

/// One row per selected metric, now.
pub fn rows(w: &World, sel: Selection) -> Vec<String> {
    let (d, day, time) = (date(w), day_of(w.tick), fmt_clock(w.tick));
    METRICS
        .iter()
        .filter(|m| sel.holds(m.group))
        .map(|m| {
            format!(
                "\"{d}\",{day},{time},{},{},{},{},{},{},{},{}",
                w.tick,
                m.group.name(),
                m.id,
                m.name,
                fixed((m.read)(w), m.decimals),
                m.unit,
                if m.total { "total" } else { "now" },
                m.fidelity.name()
            )
        })
        .collect()
}

/// A CSV file's text: a header (for a new file) and the rows.
pub fn csv(w: &World, sel: Selection, with_header: bool) -> String {
    let mut s = String::new();
    if with_header {
        s.push_str(CSV_HEADER);
        s.push('\n');
    }
    for r in rows(w, sel) {
        s.push_str(&r);
        s.push('\n');
    }
    s
}

/// What each metric means, its unit and fidelity (Markdown).
pub fn fidelity_doc() -> String {
    let mut s = format!(
        "# Statistics export ({FORMAT})\n\nOne row per metric per export: `{CSV_HEADER}`.\n\n\
         - date: the season and year; day, time and tick: when the reading was taken.\n\
         - kind: `now` is a reading at that moment; `total` a running total since the start.\n\
         - fidelity: `exact` is counted or summed from the simulation's own records (the panels show the same); \
         `modelled` is the outcome of simplified rules, as the note says.\n\
         - Money is money of the day (prices of the era when the calendar runs).\n\n\
         | Metric | Group | Unit | Kind | Fidelity | Meaning |\n| --- | --- | --- | --- | --- | --- |\n"
    );
    for m in METRICS {
        s.push_str(&format!(
            "| `{}` {} | {} | {} | {} | {} | {} |\n",
            m.id,
            m.name,
            m.group.name(),
            m.unit,
            if m.total { "total" } else { "now" },
            m.fidelity.name(),
            m.note
        ));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn whole_numbers_show_their_decimals() {
        assert_eq!(fixed(123456, 2), "1234.56");
        assert_eq!(fixed(-5, 2), "-0.05");
        assert_eq!(fixed(7, 0), "7");
        assert_eq!(fixed(1_000_001, 3), "1000.001");
        assert_eq!(fixed(i64::MIN, 2), "-92233720368547758.08");
    }

    #[test]
    fn metrics_are_one_each_documented_and_safe_in_a_csv() {
        let mut ids: Vec<&str> = METRICS.iter().map(|m| m.id).collect();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), METRICS.len());
        for g in [Group::Population, Group::Economy, Group::Transport] {
            assert!(METRICS.iter().any(|m| m.group == g));
        }
        for m in METRICS {
            for t in [m.id, m.name, m.unit] {
                assert!(!t.contains(',') && !t.contains('\n'), "{t}");
            }
            assert!(!m.note.is_empty());
        }
        let doc = fidelity_doc();
        assert!(METRICS.iter().all(|m| doc.contains(m.id)));
    }

    #[test]
    fn cars_gone_are_not_counted() {
        // Review: a car sold or scrapped kept its record and was counted.
        let mut w = crate::soak::region(0xEC37_0001, false).w;
        let cars = |w: &World| (METRICS.iter().find(|m| m.id == "cars").unwrap().read)(w);
        let before = cars(&w);
        assert!(before > 0);
        w.transport.vehicles[0].state = ec_sim_logistics::transport::VehicleState::Gone;
        assert_eq!(cars(&w), before - 1);
    }

    #[test]
    fn selections_cycle_through_the_groups() {
        let mut s = Selection::All;
        let mut seen = vec![];
        for _ in 0..4 {
            seen.push(s.name());
            s = s.next();
        }
        assert_eq!(seen, vec!["all", "population", "economy", "transport"]);
        assert_eq!(s, Selection::All);
        assert!(Selection::Only(Group::Economy).holds(Group::Economy));
        assert!(!Selection::Only(Group::Economy).holds(Group::Transport));
    }
}
