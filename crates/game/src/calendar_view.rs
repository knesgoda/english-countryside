//! Markets and fêtes in the game (Section 68, T-26 at G5): the building
//! panel of a venue shows its days, and three keys list or call them off.
//!
//! With a church, school, pub, farm or open castle selected:
//! - M lists a weekly Saturday market there, 08:00 to 13:00, from the next
//!   Saturday;
//! - Shift+M lists a fête there the next Saturday afternoon, 13:30 to
//!   17:00, £3 a grown-up, going to the nearest other venue in the rain;
//! - Ctrl+M calls off the next one there (closing today's early if it has
//!   opened).
//!
//! Everything goes through the sim's commands, which say why when they
//! refuse.

use ec_sim::calendar::{venue_room, Kind, FETE_ADMISSION_P};
use ec_sim::model::PlaceKind;
use ec_sim::world::{Command, World as SimWorld};
use ec_sim_core::ids::{BuildingId, PlaceId};
use ec_sim_core::time::{day_of, TICKS_PER_HOUR, TICKS_PER_MINUTE};

const HOUR: u64 = TICKS_PER_HOUR;
const MIN: u64 = TICKS_PER_MINUTE;

/// The place in `b` that can hold a market or fête, if any.
pub fn venue_in(w: &SimWorld, b: BuildingId) -> Option<PlaceId> {
    w.places
        .iter()
        .find(|p| p.building == b && venue_room(p.kind).is_some())
        .map(|p| p.id)
}

/// The first Saturday after today.
pub fn next_saturday(w: &SimWorld) -> u64 {
    let today = day_of(w.tick);
    (today + 1..today + 8)
        .find(|d| (d - 1) % 7 == 5)
        .expect("a Saturday within the week")
}

/// M: a weekly Saturday market at `venue`.
pub fn draft_market(w: &SimWorld, venue: PlaceId) -> Command {
    Command::ScheduleEvent {
        kind: Kind::Market,
        name: String::new(),
        venue,
        wet_venue: None,
        day: next_saturday(w),
        weekly: true,
        starts: 8 * HOUR,
        ends: 13 * HOUR,
        admission_p: 0,
        capacity: 0,
    }
}

/// The nearest other place in the same village that can hold a fête in
/// the rain (not a farm: a barn is no drier than the field).
pub fn wet_venue_for(w: &SimWorld, venue: PlaceId) -> Option<PlaceId> {
    let village = w.village_of_place(venue);
    let here = w.graph.node(w.place(venue).node).pos;
    w.places
        .iter()
        .filter(|p| p.id != venue && w.village_of_place(p.id) == village)
        .filter(|p| {
            matches!(
                p.kind,
                PlaceKind::Church | PlaceKind::School | PlaceKind::Pub
            )
        })
        .min_by_key(|p| (w.graph.node(p.node).pos.dist_mm(here), p.id))
        .map(|p| p.id)
}

/// Shift+M: a fête at `venue` the next Saturday afternoon.
pub fn draft_fete(w: &SimWorld, venue: PlaceId) -> Command {
    Command::ScheduleEvent {
        kind: Kind::Fete,
        name: String::new(),
        venue,
        wet_venue: wet_venue_for(w, venue),
        day: next_saturday(w),
        weekly: false,
        starts: 13 * HOUR + 30 * MIN,
        ends: 17 * HOUR,
        admission_p: FETE_ADMISSION_P,
        capacity: 0,
    }
}

/// Ctrl+M: call off the next day held at `venue` (today's, if it is still
/// to come or under way), or say there is none.
pub fn call_off_next(w: &SimWorld, venue: PlaceId) -> Result<Command, String> {
    let today = day_of(w.tick);
    let mut best: Option<(u64, u32)> = None;
    for o in w
        .community
        .days
        .iter()
        .filter(|o| o.day == today && o.venue == venue && o.state.live())
    {
        best = Some((today, o.listing));
    }
    if best.is_none() {
        for l in w.community.list.iter().filter(|l| l.venue == venue) {
            let next = (today..today + 60).find(|d| {
                l.falls_on(*d)
                    && !l.off_days.contains(d)
                    && w.occasion(l.id, *d).is_none_or(|o| o.state.live())
            });
            if let Some(d) = next {
                if best.is_none_or(|b| (d, l.id) < b) {
                    best = Some((d, l.id));
                }
            }
        }
    }
    best.map(|(day, listing)| Command::CancelEvent { listing, day })
        .ok_or_else(|| format!("Nothing is on at {}", w.place(venue).name))
}

/// The panel's lines for a venue: today's and the next, then the keys.
pub fn panel_lines(w: &SimWorld, venue: PlaceId) -> Vec<String> {
    let mut v: Vec<String> = w.community_lines(venue);
    v.push(
        "M weekly Saturday market here, Shift+M a fête next Saturday, Ctrl+M call off the next"
            .into(),
    );
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use ec_sim_core::time::at;

    fn brookside() -> SimWorld {
        let p = ec_sim::brookside::village_with(false);
        let mut w = p.w;
        w.run_until(at(3, 9, 0));
        w
    }

    fn building_of(w: &SimWorld, kind: PlaceKind) -> BuildingId {
        w.places
            .iter()
            .find(|p| p.kind == kind)
            .map(|p| p.building)
            .expect("a place of that kind")
    }

    #[test]
    fn venues_are_found_and_shops_are_not() {
        let w = brookside();
        let pub_b = building_of(&w, PlaceKind::Pub);
        let shop_b = building_of(&w, PlaceKind::Shop);
        assert!(venue_in(&w, pub_b).is_some());
        assert!(venue_in(&w, shop_b).is_none());
        // Day 3 is a Wednesday: next Saturday is day 6.
        assert_eq!(next_saturday(&w), 6);
    }

    #[test]
    fn keys_list_a_market_and_a_fete_and_call_one_off() {
        let mut w = brookside();
        let pub_ = venue_in(&w, building_of(&w, PlaceKind::Pub)).expect("the pub");
        let school = venue_in(&w, building_of(&w, PlaceKind::School)).expect("the school");
        assert!(call_off_next(&w, pub_).is_err(), "nothing on yet");
        w.submit(draft_market(&w, pub_))
            .expect("a market at the pub");
        let f = draft_fete(&w, school);
        if let Command::ScheduleEvent { wet_venue, .. } = &f {
            assert_eq!(*wet_venue, Some(pub_), "the pub is the only other venue");
        }
        w.submit(f).expect("a fête at the school");
        let lines = panel_lines(&w, pub_).join("\n");
        assert!(
            lines.contains("Next: ") && lines.contains("(market)"),
            "{lines}"
        );
        assert!(lines.contains("Ctrl+M"), "{lines}");
        let c = call_off_next(&w, pub_).expect("the market");
        assert_eq!(c, Command::CancelEvent { listing: 1, day: 6 });
        w.submit(c).expect("called off");
        // Next time, the week after.
        assert_eq!(
            call_off_next(&w, pub_).expect("next week's"),
            Command::CancelEvent {
                listing: 1,
                day: 13
            }
        );
    }
}
