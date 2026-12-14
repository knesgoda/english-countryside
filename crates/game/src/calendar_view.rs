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
//!
//! On the map (placeholder art): while a market is on, its stalls stand in
//! a row behind the venue (the pub garden, the school field), a striped
//! awning over each, green for a village shop's, red for a trader's; a
//! fête has its tea tent there. A stall packed up is gone.

use bevy::prelude::Vec3;
use ec_sim::calendar::{venue_room, Kind, StallPhase, FETE_ADMISSION_P};
use ec_sim::model::PlaceKind;
use ec_sim::world::{Command, World as SimWorld};
use ec_sim_core::ids::{BuildingId, PlaceId};
use ec_sim_core::time::{day_of, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::PosMm;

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

/// A stall (or a fête's tea tent) on the map.
#[derive(Clone, Debug, PartialEq)]
pub struct StallSpot {
    /// (listing, day, stall number; 0 for the tea tent).
    pub key: (u32, u64, u32),
    /// Centre at ground level (view metres).
    pub at: Vec3,
    /// Its front runs along x (else along z).
    pub along_x: bool,
    /// A village shop's stall (else a trader's, or the tent).
    pub shop: bool,
    pub tent: bool,
}

/// A stall's width along the row, depth and gap (m).
pub const STALL_WIDE: f32 = 3.0;
pub const STALL_DEEP: f32 = 2.0;
pub const STALL_GAP: f32 = 1.0;
/// A fête's tea tent (m).
pub const TENT_WIDE: f32 = 6.0;
pub const TENT_DEEP: f32 = 4.0;
/// Clear ground between the back of the venue and the row (m).
pub const BEHIND: f32 = 3.0;
/// A stall's centre is at least this much more than half its width from
/// a road's middle or a building (m): a lane's half width and a little.
pub const ROAD_CLEAR: f32 = 3.5;

fn view(x: i64, y: i64) -> Vec3 {
    Vec3::new(x as f32 / 1000.0, 0.0, -(y as f32) / 1000.0)
}

/// Every stall trading and every fête open today, in a row behind its
/// venue's building.
pub fn stall_spots(w: &SimWorld) -> Vec<StallSpot> {
    let today = day_of(w.tick);
    let mut out = vec![];
    // One row a venue: a market packing up as a fête opens there share it.
    let mut venues: Vec<PlaceId> = w
        .community
        .days
        .iter()
        .filter(|o| o.day == today)
        .map(|o| o.venue)
        .collect();
    venues.sort();
    venues.dedup();
    for venue in venues {
        let mut row: Vec<((u32, u64, u32), bool, bool)> = vec![];
        for o in w
            .community
            .days
            .iter()
            .filter(|o| o.day == today && o.venue == venue)
        {
            let Some(l) = w.listing(o.listing) else {
                continue;
            };
            row.extend(
                o.stalls
                    .iter()
                    .filter(|s| s.phase == StallPhase::Trading)
                    .map(|s| ((o.listing, o.day, s.n), s.shop.is_some(), false)),
            );
            // Moved in out of the rain, it is held indoors: no tent.
            if l.kind == Kind::Fete && o.state == ec_sim::calendar::State::Open && !o.moved {
                row.push(((o.listing, o.day, 0), false, true));
            }
        }
        if row.is_empty() {
            continue;
        }
        let place = w.place(venue);
        let Some(f) = w
            .graph
            .footprints
            .iter()
            .find(|f| f.building == place.building)
        else {
            continue;
        };
        let door = w.graph.node(w.access(place.access).node).pos;
        let (cx, cy) = ((f.min.x + f.max.x) / 2, (f.min.y + f.max.y) / 2);
        let (dx, dy) = (door.x - cx, door.y - cy);
        // The front faces along x (door left or right of centre) or y.
        let front_x = dx.abs() > dy.abs();
        let (half_deep, half_wide) = if front_x {
            ((f.max.x - f.min.x) / 2, (f.max.y - f.min.y) / 2)
        } else {
            ((f.max.y - f.min.y) / 2, (f.max.x - f.min.x) / 2)
        };
        let out_sign = if front_x { dx.signum() } else { dy.signum() };
        let out_sign = if out_sign == 0 { 1 } else { out_sign };
        let mm = |m: f32| (m * 1000.0) as i64;
        let step = mm(STALL_WIDE + STALL_GAP);
        let n = row.len() as i64;
        // Where each sits along the row, from its middle: side by side,
        // a gap between (a tent is wider than a stall).
        let widths: Vec<i64> = row
            .iter()
            .map(|r| mm(if r.2 { TENT_WIDE } else { STALL_WIDE }))
            .collect();
        let gap = mm(STALL_GAP);
        let total: i64 = widths.iter().sum::<i64>() + gap * (n - 1);
        let mut centres = vec![];
        let mut edge = -total / 2;
        for wd in &widths {
            centres.push(edge + wd / 2);
            edge += wd + gap;
        }
        let deep = if row.iter().any(|r| r.2) {
            TENT_DEEP
        } else {
            STALL_DEEP
        };
        // Candidate rows, in (out, across) from the centre (out toward the
        // front door): behind, further behind, then down either side. The
        // first clear of every road and building is used (else the first).
        let mut rows: Vec<(Vec<(i64, i64)>, bool)> = vec![];
        // Behind, shifted to one side or the other to keep off a lane.
        for extra in [0.0, 4.0, 8.0, 12.0] {
            let back = -(half_deep + mm(BEHIND + extra + deep / 2.0));
            for k in 0..=n {
                for sign in [1, -1] {
                    let shift = sign * k * step;
                    let slots = centres.iter().map(|c| (back, shift + c)).collect();
                    rows.push((slots, false));
                }
            }
        }
        for side in [1, -1] {
            let across = side * (half_wide + mm(BEHIND + deep / 2.0));
            let slots = centres.iter().map(|c| (*c, across)).collect();
            rows.push((slots, true));
        }
        let to_map = |(o, a): (i64, i64)| -> (i64, i64) {
            if front_x {
                (cx + out_sign * o, cy + a)
            } else {
                (cx + a, cy + out_sign * o)
            }
        };
        // Half the width of each thing in the row (a tent is wider).
        let halves: Vec<f32> = row
            .iter()
            .map(|r| {
                if r.2 {
                    TENT_WIDE / 2.0
                } else {
                    STALL_WIDE / 2.0
                }
            })
            .collect();
        let near_way = |(o, a): (i64, i64), within: i64| {
            let (x, y) = to_map((o, a));
            w.way_at(PosMm::new(x, y, 0), within).is_some()
        };
        let clear = |slots: &[(i64, i64)], down_side: bool| {
            slots.iter().zip(&halves).all(|(s, hw)| {
                let (x, y) = to_map(*s);
                let r = mm(hw + ROAD_CLEAR);
                let b = mm(hw + 0.5);
                // Reached from the building without crossing a road or a
                // railway: nothing put out across the line from the venue.
                let from = if down_side {
                    (s.0, s.1.signum() * half_wide)
                } else {
                    (-half_deep, s.1)
                };
                let len = (s.0 - from.0).abs() + (s.1 - from.1).abs();
                let n_steps = (len / 1_000).max(1);
                let crosses = (0..=n_steps).any(|k| {
                    let p = (
                        from.0 + (s.0 - from.0) * k / n_steps,
                        from.1 + (s.1 - from.1) * k / n_steps,
                    );
                    near_way(p, 1_500)
                });
                !crosses
                    && !near_way(*s, r)
                    && !w.graph.footprints.iter().any(|g| {
                        g.building != f.building
                            && x > g.min.x - b
                            && x < g.max.x + b
                            && y > g.min.y - b
                            && y < g.max.y + b
                    })
            })
        };
        let (slots, down_side) = rows
            .iter()
            .find(|(s, d)| clear(s, *d))
            .unwrap_or(&rows[0])
            .clone();
        for ((k, shop, tent), slot) in row.into_iter().zip(slots) {
            let (x, y) = to_map(slot);
            // A row behind runs across the front direction; one down a
            // side runs along it.
            let along_x = if down_side { front_x } else { !front_x };
            out.push(StallSpot {
                key: k,
                at: view(x, y),
                along_x,
                shop,
                tent,
            });
        }
    }
    out
}

/// What to take down and put up so the map shows `wanted`: indexes into
/// `have` no longer wanted exactly as drawn (moved along the row as others
/// come and go, or gone), and indexes into `wanted` not yet drawn there.
pub fn redraw(have: &[StallSpot], wanted: &[StallSpot]) -> (Vec<usize>, Vec<usize>) {
    let down = (0..have.len())
        .filter(|i| !wanted.contains(&have[*i]))
        .collect();
    let up = (0..wanted.len())
        .filter(|i| !have.contains(&wanted[*i]))
        .collect();
    (down, up)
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

    #[test]
    fn stalls_stand_behind_the_venue_while_trading_then_are_gone() {
        let mut w = brookside();
        let pub_b = building_of(&w, PlaceKind::Pub);
        let pub_ = venue_in(&w, pub_b).expect("the pub");
        w.submit(draft_market(&w, pub_)).expect("listed");
        w.run_until(at(6, 5, 0));
        assert!(stall_spots(&w).is_empty(), "nothing before setting up");
        w.run_until(at(6, 10, 0));
        let spots = stall_spots(&w);
        let o = w.occasion(1, 6).expect("today's market");
        let trading = o
            .stalls
            .iter()
            .filter(|s| s.phase == StallPhase::Trading)
            .count();
        assert!(trading > 0);
        assert_eq!(spots.len(), trading);
        assert!(spots.iter().any(|s| s.shop) && spots.iter().any(|s| !s.shop));
        // Clear of the pub itself, and of each other.
        let f = w
            .graph
            .footprints
            .iter()
            .find(|f| f.building == pub_b)
            .expect("the pub's footprint");
        for s in &spots {
            let (x, y) = (s.at.x * 1000.0, -s.at.z * 1000.0);
            let inside = x > f.min.x as f32 - 1_500.0
                && x < f.max.x as f32 + 1_500.0
                && y > f.min.y as f32 - 1_000.0
                && y < f.max.y as f32 + 1_000.0;
            assert!(!inside, "a stall on the pub: {s:?} {f:?}");
            // Off the roads, the pub's service lane behind it included.
            let p = PosMm::new(x as i64, y as i64, 0);
            assert!(w.way_at(p, 3_000).is_none(), "a stall on a road: {s:?}");
        }
        for (i, a) in spots.iter().enumerate() {
            for b in &spots[i + 1..] {
                assert!(a.at.distance(b.at) >= STALL_WIDE, "{a:?} {b:?}");
            }
        }
        w.run_until(at(7, 0, 0));
        assert!(stall_spots(&w).is_empty(), "packed up and gone");
    }

    #[test]
    fn a_fetes_tent_is_put_up_on_the_venues_side_of_any_line() {
        let mut w = brookside();
        let school_b = building_of(&w, PlaceKind::School);
        let school = venue_in(&w, school_b).expect("the school");
        w.submit(draft_fete(&w, school)).expect("listed");
        w.run_until(at(6, 15, 0));
        let spots = stall_spots(&w);
        // The tent, and the village shops' stalls beside it, none
        // overlapping.
        let tents: Vec<&StallSpot> = spots.iter().filter(|s| s.tent).collect();
        assert_eq!(tents.len(), 1, "{spots:?}");
        let half = |s: &StallSpot| {
            if s.tent {
                TENT_WIDE / 2.0
            } else {
                STALL_WIDE / 2.0
            }
        };
        for (i, a) in spots.iter().enumerate() {
            for b in &spots[i + 1..] {
                assert!(a.at.distance(b.at) >= half(a) + half(b), "{a:?} {b:?}");
            }
        }
        let spots: Vec<StallSpot> = tents.into_iter().cloned().collect();
        let f = w
            .graph
            .footprints
            .iter()
            .find(|f| f.building == school_b)
            .expect("the school's footprint");
        let (x, y) = (spots[0].at.x * 1000.0, -spots[0].at.z * 1000.0);
        // From the nearest point of the school to the tent, no road or
        // railway on the way.
        let nx = x.clamp(f.min.x as f32, f.max.x as f32);
        let ny = y.clamp(f.min.y as f32, f.max.y as f32);
        for k in 0..=20 {
            let t = k as f32 / 20.0;
            let p = PosMm::new((nx + (x - nx) * t) as i64, (ny + (y - ny) * t) as i64, 0);
            assert!(
                w.way_at(p, 1_000).is_none(),
                "a way between the school and its tent at {p:?}: {:?}",
                spots[0]
            );
        }
        w.run_until(at(6, 18, 0));
        assert!(stall_spots(&w).is_empty(), "taken down after");
    }

    #[test]
    fn a_fete_moved_indoors_for_the_rain_puts_up_no_tent() {
        let mut w = brookside();
        let school = venue_in(&w, building_of(&w, PlaceKind::School)).expect("the school");
        w.submit(Command::SetWeather { on: true }).expect("weather");
        w.submit(draft_fete(&w, school)).expect("listed");
        w.run_until(at(6, 9, 0));
        w.submit(Command::HoldWeather {
            sky: Some(ec_sim::weather::Sky::Rain),
        })
        .expect("held");
        w.run_until(at(6, 15, 0));
        let o = w.occasion(1, 6).expect("held");
        assert!(o.moved, "{}", o.note);
        assert!(stall_spots(&w).iter().all(|s| !s.tent));
    }

    /// Review 3: a market packing up while a fête opens at the same venue
    /// laid out two rows on top of each other.
    #[test]
    fn two_things_at_one_venue_share_one_row() {
        let mut w = brookside();
        let pub_ = venue_in(&w, building_of(&w, PlaceKind::Pub)).expect("the pub");
        w.submit(draft_market(&w, pub_)).expect("market");
        w.submit(draft_fete(&w, pub_)).expect("fête");
        w.run_until(at(6, 10, 0));
        // The fête open early, while the market trades.
        let oi = w
            .community
            .days
            .iter()
            .position(|o| o.listing == 2 && o.day == 6)
            .expect("the fête arranged");
        w.community.days[oi].state = ec_sim::calendar::State::Open;
        let spots = stall_spots(&w);
        assert!(spots.iter().any(|s| s.tent) && spots.iter().any(|s| !s.tent));
        let half = |s: &StallSpot| {
            if s.tent {
                TENT_WIDE / 2.0
            } else {
                STALL_WIDE / 2.0
            }
        };
        for (i, a) in spots.iter().enumerate() {
            for b in &spots[i + 1..] {
                assert!(a.at.distance(b.at) >= half(a) + half(b), "{a:?} {b:?}");
            }
        }
    }

    /// Review 3: a stall already drawn stayed where it was when the row
    /// was laid out again (another stall setting up), overlapping the new.
    #[test]
    fn a_stall_moved_along_the_row_is_drawn_again_where_it_now_stands() {
        let spot = |n: u32, x: f32| StallSpot {
            key: (1, 6, n),
            at: Vec3::new(x, 0.0, 0.0),
            along_x: true,
            shop: true,
            tent: false,
        };
        let have = vec![spot(1, 0.0)];
        let wanted = vec![spot(1, -2.0), spot(2, 2.0)];
        assert_eq!(redraw(&have, &wanted), (vec![0], vec![0, 1]));
        assert_eq!(redraw(&wanted, &wanted), (vec![], vec![]));
        assert_eq!(redraw(&wanted, &[]), (vec![0, 1], vec![]));
    }
}
