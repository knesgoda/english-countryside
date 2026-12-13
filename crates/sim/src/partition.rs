//! Districts (partitions) and people crossing between them (T-28 G1,
//! SYS-06 scale, SYS-22 persistence).
//!
//! The map is split into square districts of a fixed size, plus one more
//! for the region beyond the map (the towns, the wholesaler). Every living
//! resident belongs to exactly one district at every second: the one they
//! are standing, walking, driving or riding in. When someone crosses into
//! another district, the district they leave packs their record and the
//! one they enter unpacks it (as it would across threads or machines), on
//! the very second they cross. The world then runs on the unpacked copy.
//!
//! District borders are bookkeeping, never player boundaries: nothing in
//! the simulation reads them, so a world runs exactly the same with no
//! districts, small ones or large ones (the T-28 report checks that).
//!
//! Finding crossings costs little: after a look, the next one is due when
//! the person could first reach the edge of their district at the fastest
//! they can move (walking, with a handcart, driving, on the bus), and
//! whenever their state changes. A look at that second is exact: they
//! cannot have left earlier.

use crate::model::*;
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::{Dec, DecodeError, Enc, PosMm, StateHasher, Tick};
use std::collections::BTreeSet;
use std::ops::RangeInclusive;

/// The region beyond the map.
pub const REGION: u32 = u32::MAX;
/// Died or moved away: in no district.
pub const GONE: u32 = u32::MAX - 1;
/// Not placed yet (joined since the last look).
pub const UNSET: u32 = u32::MAX - 2;
/// District sizes a world may use, in metres.
pub const DISTRICT_M: RangeInclusive<u32> = 50..=5_000;
/// Handoffs kept in the save (the most recent).
pub const LOG_KEEP: usize = 1_024;
const NEVER: Tick = Tick::MAX;

/// How someone crossed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum How {
    Walk,
    Cart,
    Car,
    Bus,
    /// Changed district without travelling: a jump. Must never happen.
    Jump,
}
ec_sim_core::persist_unit_enum!(How {
    Walk = 0,
    Cart = 1,
    Car = 2,
    Bus = 3,
    Jump = 4
});

impl How {
    pub fn label(self) -> &'static str {
        match self {
            How::Walk => "on foot",
            How::Cart => "with a handcart",
            How::Car => "driving",
            How::Bus => "by bus",
            How::Jump => "without travelling",
        }
    }
}

/// One person crossing from one district into another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Handoff {
    /// Handoffs in this world so far, this one included.
    pub n: u64,
    pub tick: Tick,
    pub who: ResidentId,
    /// The person's own handoff count, this one included: with `who`, the
    /// key that makes delivering it twice harmless.
    pub seq: u32,
    pub from: u32,
    pub to: u32,
    pub how: How,
    /// Hash of the packed record.
    pub digest: u64,
}
ec_sim_core::persist_struct!(Handoff {
    n,
    tick,
    who,
    seq,
    from,
    to,
    how,
    digest
});

/// When each person is next looked at. Rebuilt after loading; never saved
/// or hashed (a look is exact whenever it happens, so the schedule cannot
/// change the result).
#[derive(Clone, Debug, Default)]
pub struct Looks {
    due: BTreeSet<(Tick, u32)>,
    next: Vec<Tick>,
    pub looks: u64,
}
impl PartialEq for Looks {
    fn eq(&self, _: &Self) -> bool {
        true
    }
}
impl Eq for Looks {}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Partitions {
    /// District size; 0 means no districts.
    pub cell_mm: i64,
    /// Each resident's district (or `REGION`, `GONE`, `UNSET`).
    pub owner: Vec<u32>,
    /// Each resident's handoffs so far.
    pub seq: Vec<u32>,
    pub handoffs: u64,
    /// Handoffs by `How`.
    pub by_how: Vec<u64>,
    /// Records whose unpacked copy differed from the packed one. Must stay 0.
    pub mismatches: u64,
    /// The most recent handoffs, oldest first.
    pub log: Vec<Handoff>,
    pub looks: Looks,
}

/// A district's code from its grid square.
pub fn district(cx: i64, cy: i64) -> u32 {
    (((cx + 0x8000) as u32 & 0xFFFF) << 16) | ((cy + 0x8000) as u32 & 0xFFFF)
}

/// The grid square of a district code.
pub fn square(code: u32) -> (i64, i64) {
    (
        ((code >> 16) as i64) - 0x8000,
        ((code & 0xFFFF) as i64) - 0x8000,
    )
}

/// A district's name for people: its grid square, west to east and south
/// to north, or the region.
pub fn district_name(code: u32) -> String {
    match code {
        REGION => "the region beyond the map".into(),
        GONE => "gone".into(),
        UNSET => "not placed".into(),
        c => {
            let (x, y) = square(c);
            format!("district {x}:{y}")
        }
    }
}

/// The district a point on the map is in, for districts `cell_mm` across.
pub fn district_at(p: PosMm, cell_mm: i64) -> u32 {
    district(p.x.div_euclid(cell_mm), p.y.div_euclid(cell_mm))
}

/// The shortest move that takes a point out of its district.
fn to_edge(p: PosMm, cell_mm: i64) -> i64 {
    let (x0, y0) = (
        p.x.div_euclid(cell_mm) * cell_mm,
        p.y.div_euclid(cell_mm) * cell_mm,
    );
    (p.x - x0 + 1)
        .min(x0 + cell_mm - p.x)
        .min(p.y - y0 + 1)
        .min(y0 + cell_mm - p.y)
}

/// Where someone is for the districts: a point on the map, the region, or
/// nowhere.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Whereabouts {
    Map(PosMm),
    Region,
    Gone,
}

impl World {
    /// Where `r` is at `t`, given their state now.
    pub fn district_whereabouts(&self, r: ResidentId, t: Tick) -> Whereabouts {
        match &self.resident(r).state {
            ResState::Gone => Whereabouts::Gone,
            ResState::At(p) if self.is_region(*p) => Whereabouts::Region,
            ResState::At(p) => Whereabouts::Map(self.graph.node(self.place(*p).node).pos),
            ResState::Driving(_) => match self.drive_pos(r, t) {
                (p, true) => Whereabouts::Map(p),
                (_, false) => Whereabouts::Region,
            },
            ResState::Riding { bus, .. } => match self.bus_pos_at(*bus, t) {
                Some(p) => Whereabouts::Map(p),
                None => Whereabouts::Region,
            },
            ResState::Train { run, .. } => match self.train_pos_at(*run, t) {
                Some(p) => Whereabouts::Map(p),
                None => Whereabouts::Region,
            },
            ResState::Line { run, .. } => Whereabouts::Map(self.line_rider_pos_at(*run, t)),
            ResState::Care { .. } => match self.care_pos_at(r, t) {
                Some(p) => Whereabouts::Map(p),
                None => Whereabouts::Region,
            },
            ResState::Crew { .. } => match self.crew_pos_at(r, t) {
                Some(p) => Whereabouts::Map(p),
                None => Whereabouts::Region,
            },
            ResState::Patient { .. } => match self.patient_pos_at(r, t) {
                Some(p) => Whereabouts::Map(p),
                None => Whereabouts::Region,
            },
            ResState::Walking(_) | ResState::WithCart { .. } => {
                Whereabouts::Map(self.resident_pos_at(r, t))
            }
        }
    }

    /// The district `r` is in at `t`, given their state now.
    pub fn district_of(&self, r: ResidentId, t: Tick) -> u32 {
        match self.district_whereabouts(r, t) {
            Whereabouts::Map(p) => district_at(p, self.partitions.cell_mm),
            Whereabouts::Region => REGION,
            Whereabouts::Gone => GONE,
        }
    }

    /// The fastest `r` can move in their state now, mm a second, with a
    /// margin; `None` when they cannot move without a change of state.
    fn top_speed(&self, r: ResidentId) -> Option<i64> {
        let v = match &self.resident(r).state {
            ResState::At(_) | ResState::Gone => return None,
            ResState::Walking(_) => crate::folk::WALK_MM_PER_TICK,
            ResState::WithCart { .. } => crate::logistics::CART_MM_PER_TICK,
            ResState::Driving(_) => crate::transport::CAR_MM_PER_TICK,
            ResState::Riding { .. } => crate::bus::BUS_MM_PER_TICK,
            ResState::Train { .. } => crate::rail::LINE_MM_PER_TICK,
            ResState::Line { .. } => crate::lines::METRO_MM_PER_TICK,
            ResState::Care { .. } | ResState::Crew { .. } | ResState::Patient { .. } => {
                crate::transport::CAR_MM_PER_TICK
            }
        };
        Some(v + v / 4)
    }

    /// After a look at `t`: when to look at `r` next.
    fn next_look(&self, r: ResidentId, t: Tick, w: Whereabouts) -> Tick {
        let res = self.resident(r);
        match (&res.state, w) {
            (ResState::Gone, _) | (ResState::At(_), _) => NEVER,
            // On the bus the bus may leave the map or come back at any
            // stop: look every second (few people are on a bus at once).
            (ResState::Riding { .. }, _)
            | (ResState::Train { .. }, _)
            | (ResState::Line { .. }, _)
            | (ResState::Care { .. }, _)
            | (ResState::Crew { .. }, _)
            | (ResState::Patient { .. }, _) => t + 1,
            (ResState::Driving(trip), Whereabouts::Region) => {
                // Coming in from the towns: they reach the boundary when the
                // regional leg is over. Going out: they are in the region
                // until they arrive (a change of state).
                let dt = self.drive_times(trip.from, trip.to, trip.route.length_mm);
                let appear = trip.depart + dt.before;
                if appear > t {
                    appear
                } else {
                    NEVER
                }
            }
            (ResState::Driving(trip), _)
                if self.is_region(trip.from) || self.is_region(trip.to) =>
            {
                // Leaving the map is not at a district edge: look every second.
                t + 1
            }
            (_, Whereabouts::Map(p)) => match self.top_speed(r) {
                Some(v) => {
                    let m = to_edge(p, self.partitions.cell_mm);
                    t + ((m + v - 1) / v).max(1) as Tick
                }
                None => NEVER,
            },
            _ => t + 1,
        }
    }

    /// Something about `r` changed at the current tick (state, or they
    /// joined): look at them then.
    pub(crate) fn part_touch(&mut self, r: ResidentId) {
        if self.partitions.cell_mm == 0 {
            return;
        }
        let t = self.tick;
        let p = &mut self.partitions;
        let i = r.index();
        while p.owner.len() <= i {
            p.owner.push(UNSET);
            p.seq.push(0);
        }
        while p.looks.next.len() <= i {
            p.looks.next.push(NEVER);
        }
        let old = p.looks.next[i];
        if t < old {
            if old != NEVER {
                p.looks.due.remove(&(old, i as u32));
            }
            p.looks.due.insert((t, i as u32));
            p.looks.next[i] = t;
        }
    }

    /// A save was just loaded: the schedule of looks is not saved, so look
    /// at everyone on the tick the save was made.
    pub(crate) fn partitions_after_load(&mut self) {
        for i in 0..self.residents.len() {
            self.part_touch(ResidentId(i as u32));
        }
    }

    /// Bring every district up to date to `upto` (inclusive). Runs before
    /// any event at `upto`, so everyone's state is as it was since their
    /// last look.
    pub(crate) fn partition_sweep(&mut self, upto: Tick) {
        if self.partitions.cell_mm == 0 {
            return;
        }
        debug_assert!(
            self.partitions.looks.next.len() >= self.residents.len(),
            "someone joined without a look"
        );
        while let Some(&(t, i)) = self.partitions.looks.due.first() {
            if t > upto {
                break;
            }
            self.partitions.looks.due.pop_first();
            self.partitions.looks.looks += 1;
            let r = ResidentId(i);
            let w = self.district_whereabouts(r, t);
            let now = match w {
                Whereabouts::Map(p) => district_at(p, self.partitions.cell_mm),
                Whereabouts::Region => REGION,
                Whereabouts::Gone => GONE,
            };
            let was = self.partitions.owner[i as usize];
            if was == UNSET || now == GONE {
                self.partitions.owner[i as usize] = now;
            } else if was != now {
                self.hand_off(r, t, was, now);
            }
            let next = self.next_look(r, t, w);
            self.partitions.looks.next[i as usize] = next;
            if next != NEVER {
                self.partitions.looks.due.insert((next, i));
            }
        }
    }

    /// `r` crosses from `from` into `to` at `t`: `from` packs their record,
    /// `to` unpacks it and the world carries on with the unpacked copy.
    fn hand_off(&mut self, r: ResidentId, t: Tick, from: u32, to: u32) {
        let how = match &self.resident(r).state {
            ResState::Walking(_) => How::Walk,
            ResState::WithCart { .. } => How::Cart,
            ResState::Driving(_) => How::Car,
            ResState::Riding { .. }
            | ResState::Train { .. }
            | ResState::Line { .. }
            | ResState::Care { .. }
            | ResState::Crew { .. }
            | ResState::Patient { .. } => How::Bus,
            ResState::At(_) | ResState::Gone => How::Jump,
        };
        let mut e = Enc::new();
        e.put(self.resident(r));
        let packed = e.finish();
        let digest = StateHasher::of(packed.as_bytes());
        match Dec::new(&packed).get::<Resident>() {
            Ok(copy) if copy == *self.resident(r) => self.residents[r.index()] = copy,
            _ => self.partitions.mismatches += 1,
        }
        let p = &mut self.partitions;
        p.handoffs += 1;
        p.seq[r.index()] += 1;
        let h = Handoff {
            n: p.handoffs,
            tick: t,
            who: r,
            seq: p.seq[r.index()],
            from,
            to,
            how,
            digest,
        };
        p.owner[r.index()] = to;
        while p.by_how.len() <= how as usize {
            p.by_how.push(0);
        }
        p.by_how[how as usize] += 1;
        p.log.push(h);
        if p.log.len() > LOG_KEEP {
            let extra = p.log.len() - LOG_KEEP;
            p.log.drain(..extra);
        }
    }

    /// Deliver a handoff again (a retry after a lost acknowledgement, say).
    /// Returns whether anything changed: a handoff the person has already
    /// had changes nothing.
    pub fn redeliver(&mut self, h: &Handoff) -> bool {
        let p = &mut self.partitions;
        let Some(&seq) = p.seq.get(h.who.index()) else {
            return false;
        };
        if h.seq <= seq {
            return false;
        }
        p.seq[h.who.index()] = h.seq;
        p.owner[h.who.index()] = h.to;
        true
    }

    /// `SetDistricts`: split the map into districts `metres` across, or
    /// none (0). Everyone is placed again from now.
    pub(crate) fn cmd_set_districts(&mut self, metres: u32) -> Result<String, String> {
        if metres != 0 && !DISTRICT_M.contains(&metres) {
            return Err(format!(
                "districts are {} to {} m across (or 0 for none)",
                DISTRICT_M.start(),
                DISTRICT_M.end()
            ));
        }
        self.partitions = Partitions::default();
        if metres == 0 {
            return Ok("No districts".into());
        }
        self.partitions.cell_mm = metres as i64 * 1000;
        for i in 0..self.residents.len() {
            self.part_touch(ResidentId(i as u32));
        }
        let t = self.tick;
        self.partition_sweep(t);
        let mut used: BTreeSet<u32> = BTreeSet::new();
        for &o in &self.partitions.owner {
            if o != GONE && o != REGION && o != UNSET {
                used.insert(o);
            }
        }
        Ok(format!(
            "Districts {metres} m across: {} with people in them",
            used.len()
        ))
    }

    /// The people each district holds (live residents only), by district.
    pub fn rosters(&self) -> std::collections::BTreeMap<u32, Vec<ResidentId>> {
        let mut out: std::collections::BTreeMap<u32, Vec<ResidentId>> = Default::default();
        for (i, &o) in self.partitions.owner.iter().enumerate() {
            if o != GONE {
                out.entry(o).or_default().push(ResidentId(i as u32));
            }
        }
        out
    }

    /// Each district's checkpoint: (district, people, hash of their packed
    /// records in id order).
    pub fn district_digests(&self) -> Vec<(u32, u64, u64)> {
        self.rosters()
            .into_iter()
            .map(|(d, people)| {
                let mut h = StateHasher::new();
                for r in &people {
                    let mut e = Enc::new();
                    e.put(self.resident(*r));
                    h.write(e.finish().as_bytes());
                }
                (d, people.len() as u64, h.finish())
            })
            .collect()
    }
}

/// The districts chunk of a save: the layout, who is where, the recent
/// handoffs and each district's checkpoint.
pub(crate) fn save_chunk(w: &World) -> String {
    let p = &w.partitions;
    let mut e = Enc::new();
    e.i64(p.cell_mm);
    e.u64(p.handoffs);
    e.u64(p.mismatches);
    e.vec(&p.by_how);
    e.nl();
    e.vec(&p.owner);
    e.nl();
    e.vec(&p.seq);
    e.nl();
    e.vec(&p.log);
    e.nl();
    let d = w.district_digests();
    e.u64(d.len() as u64);
    for (code, n, h) in d {
        e.u32(code);
        e.u64(n);
        e.u64(h);
    }
    e.nl();
    e.finish()
}

/// Each district's checkpoint: (district, people, digest of their records).
pub(crate) type Checkpoints = Vec<(u32, u64, u64)>;

/// Read the districts chunk; `check_digests` against the loaded residents
/// once the world is whole.
pub(crate) fn load_chunk(s: &str) -> Result<(Partitions, Checkpoints), DecodeError> {
    let mut d = Dec::new(s);
    let cell_mm = d.i64()?;
    let handoffs = d.u64()?;
    let mismatches = d.u64()?;
    let by_how = d.vec()?;
    let owner = d.vec()?;
    let seq = d.vec()?;
    let log = d.vec()?;
    let n = d.u64()?;
    let mut digests = vec![];
    for _ in 0..n {
        digests.push((d.u32()?, d.u64()?, d.u64()?));
    }
    Ok((
        Partitions {
            cell_mm,
            owner,
            seq,
            handoffs,
            by_how,
            mismatches,
            log,
            looks: Looks::default(),
        },
        digests,
    ))
}

/// Compare each district's people with its saved checkpoint and name the
/// first district that differs.
pub(crate) fn check_digests(w: &World, saved: &[(u32, u64, u64)]) -> Result<(), DecodeError> {
    let now = w.district_digests();
    for (code, n, h) in saved {
        match now.iter().find(|x| x.0 == *code) {
            Some((_, n2, h2)) if n2 == n && h2 == h => {}
            Some((_, n2, _)) => {
                return Err(DecodeError(format!(
                    "{} does not match its checkpoint ({n2} people against {n} saved, or their records differ)",
                    district_name(*code)
                )))
            }
            None => {
                return Err(DecodeError(format!(
                    "{} is missing ({n} people saved)",
                    district_name(*code)
                )))
            }
        }
    }
    if now.len() != saved.len() {
        return Err(DecodeError(format!(
            "{} districts hold people but {} were saved",
            now.len(),
            saved.len()
        )));
    }
    Ok(())
}
