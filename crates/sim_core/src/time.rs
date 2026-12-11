//! Authoritative integer time. One tick is one simulated second. The wall clock
//! never enters the simulation; a front end decides how many ticks to request.

pub type Tick = u64;
pub const TICKS_PER_MINUTE: Tick = 60;
pub const TICKS_PER_HOUR: Tick = 3_600;
pub const TICKS_PER_DAY: Tick = 86_400;

/// Day 1 starts at tick 0, midnight.
pub fn day_of(t: Tick) -> u64 {
    t / TICKS_PER_DAY + 1
}
pub fn time_of_day(t: Tick) -> Tick {
    t % TICKS_PER_DAY
}
pub fn at(day: u64, hour: u64, minute: u64) -> Tick {
    (day - 1) * TICKS_PER_DAY + hour * TICKS_PER_HOUR + minute * TICKS_PER_MINUTE
}
/// "Day 2 09:05:30"
pub fn fmt_tick(t: Tick) -> String {
    let tod = time_of_day(t);
    format!(
        "Day {} {:02}:{:02}:{:02}",
        day_of(t),
        tod / TICKS_PER_HOUR,
        (tod % TICKS_PER_HOUR) / TICKS_PER_MINUTE,
        tod % TICKS_PER_MINUTE
    )
}
/// "Day 2 09:05"
pub fn fmt_hm(t: Tick) -> String {
    let tod = time_of_day(t);
    format!(
        "Day {} {:02}:{:02}",
        day_of(t),
        tod / TICKS_PER_HOUR,
        (tod % TICKS_PER_HOUR) / TICKS_PER_MINUTE
    )
}
/// "09:05" (time of day only)
pub fn fmt_clock(t: Tick) -> String {
    let tod = time_of_day(t);
    format!(
        "{:02}:{:02}",
        tod / TICKS_PER_HOUR,
        (tod % TICKS_PER_HOUR) / TICKS_PER_MINUTE
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formatting() {
        assert_eq!(fmt_tick(at(2, 9, 5) + 30), "Day 2 09:05:30");
    }
}
