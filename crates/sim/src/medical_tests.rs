//! Small cases for Section 34 (medical emergencies).

use super::*;

#[test]
fn spans_read_in_minutes_then_hours() {
    assert_eq!(long_span(59), "59 s");
    assert_eq!(long_span(17 * MIN + 39), "17 min 39 s");
    assert_eq!(long_span(6 * HOUR), "6 h 0 min");
    // Part minutes round up past the hour.
    assert_eq!(long_span(6 * HOUR + 61), "6 h 2 min");
}

#[test]
fn categories_index_and_urgency() {
    assert_eq!(Category::Cat1.index(), 0);
    assert_eq!(Category::Cat4.index(), 3);
    assert!(Category::Cat1.emergency() && Category::Cat2.emergency());
    assert!(!Category::Cat3.emergency() && !Category::Phone.emergency());
}

#[test]
fn kit_and_upkeep_in_todays_money() {
    // £3,300 and £350 a year in 2024 money, brought forward by CPI.
    assert!(kit_p() > KIT_P_2024);
    assert_eq!(
        upkeep_week_p(),
        crate::eras::buys_in_base(UPKEEP_P_2024, 2024) / 52
    );
}
