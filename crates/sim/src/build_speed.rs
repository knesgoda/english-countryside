//! Construction speeds (register L1: GP-093; Section 93).
//!
//! PRD: "Instant, accelerated and realistic construction modes preserve
//! consistent resource and occupancy outcomes for chosen mode." (SYS-16:
//! Creative "Instant/free, adjustable", Management "cost, labor/materials
//! (initially simplified time)".)
//!
//! `SetBuildSpeed` (journal tag "buildspeed") sets how long building works
//! (Section 54's projects) take:
//! - **Realistic** (the default; every world before this section): each
//!   phase its full days, as before.
//! - **Accelerated**: each phase a quarter of its days (rounded up, at
//!   least one). Materials still take their day to come.
//! - **Instant**: works begun are finished at once, the council's builders
//!   lent from any other site of theirs for it (as Creative's "finish now",
//!   Section 84), in Management too.
//!
//! What stays the same whatever the speed: the price of every phase (its
//! labour is paid in the same whole, spread over fewer days), the
//! materials, who pays, the closures and moves the works need, and what
//! the house is when they are done: its rooms, its shop, who lives there.
//! Only the time changes. A project begun keeps the days it was planned
//! with if the speed changes later.

use crate::world::World;
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum BuildSpeed {
    #[default]
    Realistic,
    Accelerated,
    Instant,
}
persist_unit_enum!(BuildSpeed {
    Realistic = 0,
    Accelerated = 1,
    Instant = 2
});

/// Accelerated works take this share of the days (1 in 4).
pub const ACCELERATED: u32 = 4;

impl BuildSpeed {
    pub fn label(self) -> &'static str {
        match self {
            BuildSpeed::Realistic => "realistic",
            BuildSpeed::Accelerated => "accelerated",
            BuildSpeed::Instant => "instant",
        }
    }

    pub fn next(self) -> BuildSpeed {
        match self {
            BuildSpeed::Realistic => BuildSpeed::Accelerated,
            BuildSpeed::Accelerated => BuildSpeed::Instant,
            BuildSpeed::Instant => BuildSpeed::Realistic,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Speeds {
    pub speed: BuildSpeed,
}
persist_struct!(Speeds { speed });

pub(crate) fn wanted(w: &World) -> bool {
    w.speeds != Speeds::default()
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.speeds);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Speeds, DecodeError> {
    Dec::new(s).get()
}

/// A phase's days at `speed`.
pub fn days_at(speed: BuildSpeed, days: u32) -> u32 {
    match speed {
        // Instant works are finished as they begin; any that cannot be
        // (held up) go on at the accelerated pace, never slower.
        BuildSpeed::Accelerated | BuildSpeed::Instant => days.div_ceil(ACCELERATED).max(1),
        BuildSpeed::Realistic => days,
    }
}

impl World {
    /// A phase of `days` at this world's speed.
    pub fn phase_days(&self, days: u32) -> u32 {
        days_at(self.speeds.speed, days)
    }

    pub(crate) fn cmd_set_build_speed(&mut self, speed: BuildSpeed) -> Result<String, String> {
        if self.speeds.speed == speed {
            return Err(format!("Building works are {} already", speed.label()));
        }
        self.speeds.speed = speed;
        Ok(format!(
            "Building works: {}{} (the same price and the same result; works under way keep their days)",
            speed.label(),
            match speed {
                BuildSpeed::Realistic => ", each phase its full days",
                BuildSpeed::Accelerated => ", each phase a quarter of its days",
                BuildSpeed::Instant => ", finished as soon as begun",
            }
        ))
    }

    pub fn build_speed_line(&self) -> String {
        format!(
            "Building works: {} (Alt+Shift+F1 to change)",
            self.speeds.speed.label()
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accelerated_is_a_quarter_rounded_up_and_never_none() {
        assert_eq!(days_at(BuildSpeed::Accelerated, 8), 2);
        assert_eq!(days_at(BuildSpeed::Accelerated, 6), 2);
        assert_eq!(days_at(BuildSpeed::Accelerated, 2), 1);
        assert_eq!(days_at(BuildSpeed::Accelerated, 0), 1);
        assert_eq!(days_at(BuildSpeed::Realistic, 8), 8);
        // Instant works that cannot finish at once go on at the quick pace.
        assert_eq!(days_at(BuildSpeed::Instant, 8), 2);
        let mut s = BuildSpeed::Realistic;
        for _ in 0..3 {
            s = s.next();
        }
        assert_eq!(s, BuildSpeed::Realistic);
    }
}
