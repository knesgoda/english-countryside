//! Flood defences (SYS-13 part 4; T-09 part 6): "manage or mitigate with
//! drainage and flood defenses".
//!
//! **Walls and banks.** The player draws a defence as a line on the ground
//! (`BuildFloodDefence`): a flood wall (a narrow concrete or brick wall, up
//! to 2.1 m) or a flood bank (an earth embankment, up to 3 m, 3 m wide
//! along its top with sides of 1 in 3, so a 2 m bank holds 18 m³ of earth a
//! metre: the Environment Agency's average). Its top stands its height
//! above the ground at its lowest point (the point nearest the brook).
//! Land is behind a defence when the way from it to the nearest point of
//! the brook crosses the line (an odd number of times). Water from that
//! brook stays off land behind a defence until the brook rises past the
//! defence's top; then it comes over and the land behind floods as if the
//! defence were not there (overtopping). When the brook falls back below
//! the top the land behind drains with it: outfalls with flap valves let
//! it out and keep the brook from backing up through them (no water is
//! left standing for ever after the weather clears: SYS-13).
//!
//! **Ends.** Water goes round a defence that stops short: an open end
//! standing on low ground lets water round behind once the brook is as
//! high as the ground there, so a defence holds the brook only to the
//! lower of its top and the ground at its two ends. Tie the ends into
//! higher ground (the valley side), or close the line into a ring.
//!
//! **Where.** Not in the brook: a wall can stand on the bank top (its
//! footing clear of the water's edge), a bank needs its own half width and
//! half a metre more (its toe clear of the channel). Not
//! through a building or a field. A defence across a road or path has a
//! flood gate there (part of its price). No building can be put up on one.
//!
//! **Prices** (Environment Agency, *Cost estimation for fluvial defences*,
//! 2015, from the Flood Risk Management Estimating Guide's unit costs,
//! 2010 prices, brought to 2026 money by the consumer prices index): walls
//! £1,419 a metre under 1.2 m high, £2,905 a metre from 1.2 to 2.1 m;
//! banks £188 a cubic metre of earth for the first 500 m³, £94 for the next
//! 4,500, £64 for the next 10,000 and £33 beyond (the guide's rates for
//! schemes of those sizes, taken a band at a time so a longer bank never
//! costs less). Built as public works: the parish pays in Management, the
//! Creative subsidy in Creative, nothing while works are off.
//!
//! **Flood guards** (`FitFloodGuards`): household flood resistance for a
//! building's ground floor: demountable door guards and airbrick covers
//! (the standard package: £1,960 a home in 2008 prices, Environment Agency,
//! *Cost estimation for household flood resistance and resilience
//! measures*, 2015, from Defra and the Environment Agency, 2008; Flood Re
//! gives £1,500 to £3,000 for entry measures in 2025). They keep water out
//! until it stands 60 cm deep against the walls; deeper, it comes over
//! them (door guards above about a metre are not recommended: the pressure
//! of the water). Fitted as public works too, as the parish's flood
//! resilience grant: after the floods of 2015 to 2016 and again after Storm
//! Babet and Storm Henk (2023 to 2024) councils paid up to £5,000 a home.

use crate::water::{flat, nearest_on_line, segment_to_line, to_line, Brook};
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, PosMm, Tick};

/// What a defence is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum DefenceKind {
    #[default]
    Wall,
    Bank,
}
persist_unit_enum!(DefenceKind { Wall = 0, Bank = 1 });

/// The lowest defence worth building (mm).
pub const MIN_CREST_MM: i64 = 300;
/// A flood wall's half width with its footing (mm).
pub const WALL_HALF_MM: i64 = 250;
/// A flood bank's top (mm) and sides (1 in this).
pub const BANK_TOP_MM: i64 = 3_000;
pub const BANK_SIDE: i64 = 3;
/// A bank's toe stands this far clear of the water's edge (mm); a wall
/// can stand on the bank top.
pub const CLEAR_MM: i64 = 500;
/// Most points in a drawn line.
pub const MAX_POINTS: usize = 64;
/// The year the defence prices are in.
pub const PRICE_YEAR: u32 = 2010;
/// A flood wall a metre: below 1.2 m high, and 1.2 to 2.1 m (pence).
pub const WALL_LOW_P_PER_M: i64 = 141_900;
pub const WALL_HIGH_P_PER_M: i64 = 290_500;
pub const WALL_LOW_MAX_MM: i64 = 1_200;
/// A flood bank: pence a cubic metre of earth, band by band (up to this
/// many cubic metres in all).
pub const BANK_BANDS: [(i64, i64); 4] = [
    (500, 18_800),
    (5_000, 9_400),
    (15_000, 6_400),
    (i64::MAX, 3_300),
];
/// Flood guards for one ground-floor home or business: price and its year.
pub const GUARDS_P: i64 = 196_000;
pub const GUARDS_YEAR: u32 = 2008;
/// Flood guards keep out water this deep against the walls (mm).
pub const GUARD_MM: i64 = 600;

impl DefenceKind {
    pub fn label(self) -> &'static str {
        match self {
            DefenceKind::Wall => "flood wall",
            DefenceKind::Bank => "flood bank",
        }
    }

    pub fn max_crest_mm(self) -> i64 {
        match self {
            DefenceKind::Wall => 2_100,
            DefenceKind::Bank => 3_000,
        }
    }

    /// Half its width on the ground (mm).
    pub fn half_width_mm(self, crest_mm: i64) -> i64 {
        match self {
            DefenceKind::Wall => WALL_HALF_MM,
            DefenceKind::Bank => (BANK_TOP_MM + 2 * BANK_SIDE * crest_mm) / 2,
        }
    }
}

/// How high a defence holds one brook (heights above its bed, mm).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reach {
    pub brook: u32,
    /// The ground at its lowest point (the point nearest the brook).
    pub foot_mm: i64,
    /// Its top there.
    pub top_mm: i64,
    /// What it holds the brook to: its top, or the ground at an open end
    /// if lower (water goes round).
    pub level_mm: i64,
}
persist_struct!(Reach {
    brook,
    foot_mm,
    top_mm,
    level_mm
});

/// A flood wall or bank.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Defence {
    pub name: String,
    pub kind: DefenceKind,
    /// Its line on the ground (first = last: a closed ring).
    pub points: Vec<PosMm>,
    /// How high it stands above the ground (mm).
    pub crest_mm: i64,
    pub built: Tick,
    pub removed: bool,
    /// What it cost (2026 pence; 0 while public works were off).
    pub price_p: i64,
    /// The brooks it stands by (worked out from the map).
    pub reaches: Vec<Reach>,
    /// The deepest water it has held back, against its foot (mm).
    pub deepest_held_mm: i64,
}
persist_struct!(Defence {
    name,
    kind,
    points,
    crest_mm,
    built,
    removed,
    price_p,
    reaches,
    deepest_held_mm
});

impl Defence {
    pub fn closed(&self) -> bool {
        self.points.len() >= 4 && self.points.first() == self.points.last()
    }

    pub fn length_mm(&self) -> i64 {
        line_length(&self.points)
    }

    pub fn reach(&self, brook: u32) -> Option<&Reach> {
        self.reaches.iter().find(|r| r.brook == brook)
    }
}

/// A brook over a defence (over its top or round its end), while it lasts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Overtop {
    pub defence: u32,
    pub brook: u32,
    pub from: Tick,
    pub to: Option<Tick>,
    /// The most the brook stood over what the defence holds it to (mm).
    pub deepest_mm: i64,
    /// It came round an open end (the top was higher).
    pub round_end: bool,
}
persist_struct!(Overtop {
    defence,
    brook,
    from,
    to,
    deepest_mm,
    round_end
});

/// Flood defences and flood guards (`defences` save chunk, written once
/// there is one).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Defences {
    pub list: Vec<Defence>,
    pub over: Vec<Overtop>,
    /// Places with flood guards fitted (sorted).
    pub guards: Vec<PlaceId>,
}
persist_struct!(Defences { list, over, guards });

impl Defences {
    pub fn guarded(&self, p: PlaceId) -> bool {
        self.guards.binary_search(&p).is_ok()
    }

    pub fn standing(&self) -> impl Iterator<Item = (usize, &Defence)> {
        self.list.iter().enumerate().filter(|(_, d)| !d.removed)
    }
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.defences);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Defences, DecodeError> {
    Dec::new(s).get()
}

pub(crate) fn wanted(w: &World) -> bool {
    w.defences != Defences::default()
}

fn line_length(points: &[PosMm]) -> i64 {
    points
        .windows(2)
        .map(|s| flat(s[0]).dist_mm(flat(s[1])))
        .sum()
}

/// How many times the segment a-c crosses the line. A stretch crosses
/// when its ends lie on opposite sides of a-c's line, a point exactly on
/// it counting with the side to its right (so a way that only grazes a
/// corner or runs along a stretch never changes sides, and a way through a
/// corner crosses once).
fn crossings(a: PosMm, c: PosMm, line: &[PosMm]) -> u32 {
    let (a, c) = (flat(a), flat(c));
    let (rx, ry) = ((c.x - a.x) as i128, (c.y - a.y) as i128);
    let left = |q: PosMm| rx * (q.y - a.y) as i128 - ry * (q.x - a.x) as i128 > 0;
    let mut n = 0;
    for s in line.windows(2) {
        let (q1, q2) = (flat(s[0]), flat(s[1]));
        if left(q1) == left(q2) {
            continue;
        }
        // Where along a-c the stretch meets its line.
        let (sx, sy) = ((q2.x - q1.x) as i128, (q2.y - q1.y) as i128);
        let (wx, wy) = ((q1.x - a.x) as i128, (q1.y - a.y) as i128);
        let mut den = rx * sy - ry * sx;
        let mut t = wx * sy - wy * sx;
        if den == 0 {
            continue;
        }
        if den < 0 {
            den = -den;
            t = -t;
        }
        if (0..=den).contains(&t) {
            n += 1;
        }
    }
    n
}

/// A footprint's four corners: its own, turned or not (not its box's).
fn corners_of(f: &crate::geo::Footprint) -> [PosMm; 4] {
    f.corners()
}

/// Is `p` behind the line, from brook `b`?
fn behind(line: &[PosMm], b: &Brook, p: PosMm) -> bool {
    crossings(p, nearest_on_line(b, p), line) % 2 == 1
}

/// The ground's height above the brook's bed at this distance from it
/// (the plain's beyond its valley).
fn ground(b: &Brook, lateral_mm: i64) -> i64 {
    b.ground_at(lateral_mm).unwrap_or_else(|| b.plain_mm())
}

/// How high a defence along `points` holds brook `b` (None: it stands
/// beyond the brook's valley).
fn reach_of(b: &Brook, bi: u32, points: &[PosMm], crest_mm: i64, closed: bool) -> Option<Reach> {
    let near = points
        .windows(2)
        .map(|s| segment_to_line(b, s[0], s[1]).0)
        .min()?;
    b.ground_at(near)?;
    let foot = ground(b, near);
    let top = foot + crest_mm;
    let mut level = top;
    if !closed {
        for end in [points[0], points[points.len() - 1]] {
            level = level.min(ground(b, to_line(b, end)));
        }
    }
    Some(Reach {
        brook: bi,
        foot_mm: foot,
        top_mm: top,
        level_mm: level,
    })
}

/// A defence's price in 2026 pence.
pub fn defence_price_p(kind: DefenceKind, crest_mm: i64, length_mm: i64) -> i64 {
    let p = match kind {
        DefenceKind::Wall => {
            let rate = if crest_mm < WALL_LOW_MAX_MM {
                WALL_LOW_P_PER_M
            } else {
                WALL_HIGH_P_PER_M
            };
            length_mm * rate / 1000
        }
        DefenceKind::Bank => {
            // Litres of earth: the bank's section (mm²) along its length.
            let section = (BANK_TOP_MM * crest_mm + BANK_SIDE * crest_mm * crest_mm) as i128;
            let litres = section * length_mm as i128 / 1_000_000;
            let mut left = litres;
            let mut before = 0i128;
            let mut p = 0i128;
            for (upto, rate) in BANK_BANDS {
                let cap = if upto == i64::MAX {
                    left
                } else {
                    (upto as i128 * 1000 - before).min(left)
                };
                p += cap * rate as i128 / 1000;
                left -= cap;
                before += cap;
                if left <= 0 {
                    break;
                }
            }
            p as i64
        }
    };
    crate::eras::buys_in_base(p, PRICE_YEAR)
}

/// Earth in a bank, cubic metres.
pub fn bank_m3(crest_mm: i64, length_mm: i64) -> i64 {
    let section = (BANK_TOP_MM * crest_mm + BANK_SIDE * crest_mm * crest_mm) as i128;
    (section * length_mm as i128 / 1_000_000_000) as i64
}

/// Flood guards for one place, 2026 pence.
pub fn guards_price_p() -> i64 {
    crate::eras::buys_in_base(GUARDS_P, GUARDS_YEAR)
}

fn fmt_m(mm: i64) -> String {
    crate::water::fmt_m(mm)
}

impl World {
    /// Check a defence before it is built (the price set later).
    pub(crate) fn plan_defence(
        &self,
        kind: DefenceKind,
        points: &[PosMm],
        crest_mm: u32,
    ) -> Result<Defence, String> {
        let crest = crest_mm as i64;
        let label = kind.label();
        if !(MIN_CREST_MM..=kind.max_crest_mm()).contains(&crest) {
            return Err(format!(
                "a {label} stands {} to {} high",
                fmt_m(MIN_CREST_MM),
                fmt_m(kind.max_crest_mm())
            ));
        }
        let points: Vec<PosMm> = points.iter().map(|p| flat(*p)).collect();
        if points.len() < 2 || points.len() > MAX_POINTS {
            return Err(format!("a {label} is drawn with 2 to {MAX_POINTS} points"));
        }
        if points.windows(2).any(|s| s[0] == s[1]) {
            return Err("two points of the line are the same".into());
        }
        let len = line_length(&points);
        if len < 2_000 {
            return Err(format!("a {label} is at least 2 m long"));
        }
        if self.water.brooks.is_empty() {
            return Err("there is no brook to hold back".into());
        }
        let closed = points.len() >= 4 && points.first() == points.last();
        let half = kind.half_width_mm(crest);
        for b in &self.water.brooks {
            let (dist, crosses) = points
                .windows(2)
                .map(|s| segment_to_line(b, s[0], s[1]))
                .fold((i64::MAX, false), |a, x| (a.0.min(x.0), a.1 || x.1));
            if crosses {
                return Err(format!("would cross {}", b.name));
            }
            // A wall can stand on the bank top; a bank's toe needs room.
            let clear = match kind {
                DefenceKind::Wall => 0,
                DefenceKind::Bank => CLEAR_MM,
            };
            let need = b.width_mm / 2 + half + clear;
            if dist < need {
                return Err(format!(
                    "too close to {}: a {label} {} high needs {} clear of the water's edge",
                    b.name,
                    fmt_m(crest),
                    fmt_m(half + clear)
                ));
            }
        }
        let reaches: Vec<Reach> = self
            .water
            .brooks
            .iter()
            .enumerate()
            .filter_map(|(i, b)| reach_of(b, i as u32, &points, crest, closed))
            .collect();
        if reaches.is_empty() {
            return Err("too far from any brook to hold its water back (up on the plain)".into());
        }
        if let Some(why) = points.windows(2).find_map(|s| {
            self.prop_near_line(s[0], s[1], half)
                .or_else(|| self.annexe_near_line(s[0], s[1], half))
        }) {
            return Err(why);
        }
        for f in &self.graph.footprints {
            let wide = f.grown(half);
            if points.windows(2).any(|s| {
                crate::geo::bbox_overlaps(s[0], s[1], &wide) && wide.blocks_segment(s[0], s[1])
            }) {
                return Err(format!(
                    "would run through {}",
                    self.buildings[f.building.index()].name
                ));
            }
        }
        // Nor through a castle's pieces (Section 58).
        for (what, f) in self.castle_footprints() {
            let wide = f.grown(half);
            if points.windows(2).any(|s| {
                crate::geo::bbox_overlaps(s[0], s[1], &wide) && wide.blocks_segment(s[0], s[1])
            }) {
                return Err(format!("would run through {what}"));
            }
        }
        if let Some(f) = self.field_by_line(&points, half) {
            return Err(format!("would run through {f}"));
        }
        // Nor through a house's garden (Section 51).
        if let Some(why) = points
            .windows(2)
            .find_map(|s| self.garden_in_way(s[0], s[1]))
        {
            return Err(why);
        }
        let n = self.defences.list.iter().filter(|d| d.kind == kind).count();
        let name = match kind {
            DefenceKind::Wall => format!("Flood wall {}", n + 1),
            DefenceKind::Bank => format!("Flood bank {}", n + 1),
        };
        Ok(Defence {
            name,
            kind,
            points,
            crest_mm: crest,
            built: self.tick,
            removed: false,
            price_p: defence_price_p(kind, crest, len),
            reaches,
            deepest_held_mm: 0,
        })
    }

    /// "Flood wall 1, 160 m, 1.0 m high"
    pub fn defence_what(d: &Defence) -> String {
        let mut s = format!(
            "{}, {} m, {} high",
            d.name,
            d.length_mm() / 1000,
            fmt_m(d.crest_mm)
        );
        if d.kind == DefenceKind::Bank {
            s.push_str(&format!(
                ", {} m\u{b3} of earth",
                bank_m3(d.crest_mm, d.length_mm())
            ));
        }
        s
    }

    /// The ways a line would cross (they get flood gates).
    fn ways_across(&self, points: &[PosMm]) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        for e in &self.graph.edges {
            if e.removed || e.kind == crate::geo::EdgeKind::Stair {
                continue;
            }
            let (a, c) = (self.graph.node(e.a).pos, self.graph.node(e.b).pos);
            if crossings(a, c, points) > 0 {
                let name = e
                    .road
                    .and_then(|r| self.roads.get(r.index()))
                    .map_or_else(|| e.label.clone(), |r| r.name.clone());
                if !v.contains(&name) {
                    v.push(name);
                }
            }
        }
        v
    }

    /// `BuildFloodDefence`.
    pub(crate) fn cmd_build_defence(
        &mut self,
        kind: DefenceKind,
        points: &[PosMm],
        crest_mm: u32,
    ) -> Result<String, String> {
        let mut d = self.plan_defence(kind, points, crest_mm)?;
        if self.works.mode == crate::works::WorksMode::Off {
            d.price_p = 0;
        }
        let gates = self.ways_across(&d.points);
        let mut msg = format!("{} built", Self::defence_what(&d));
        for r in &d.reaches {
            let b = &self.water.brooks[r.brook as usize];
            msg.push_str(&format!(
                "; holds {} to {} above its bed",
                b.name,
                fmt_m(r.level_mm)
            ));
            if r.level_mm < r.top_mm {
                msg.push_str(&format!(
                    " (water goes round its open ends at {}: tie them into higher ground to hold it to its top, {})",
                    fmt_m(r.level_mm),
                    fmt_m(r.top_mm)
                ));
            }
        }
        if !gates.is_empty() {
            msg.push_str(&format!(
                "; flood gates where it crosses {}",
                gates.join(", ")
            ));
        }
        self.log(msg.clone());
        self.defences.list.push(d);
        self.defences_changed();
        Ok(msg)
    }

    /// `RemoveFloodDefence`. A defence built with a grant still under its
    /// conditions repays the rest of it (GP-040), or stays up if its council
    /// cannot.
    pub(crate) fn cmd_remove_defence(&mut self, defence: u32) -> Result<String, String> {
        let t = self.tick;
        let Some(d) = self
            .defences
            .list
            .get(defence as usize)
            .filter(|d| !d.removed)
        else {
            return Err(format!("there is no flood defence {defence}"));
        };
        let name = d.name.clone();
        let claw = self.defence_clawback(defence);
        if let Some((i, p)) = claw {
            let a = &self.grants.awards[i];
            let has = self.balance(a.council);
            if p > has {
                let who = self.council_label(a.council);
                return Err(format!(
                    "{who} cannot take {name} down: it would repay {} of its {} (it was to stand until {}) and {who} has {}",
                    self.pounds_of_day(p),
                    a.scheme.label(),
                    self.year_label(a.until),
                    self.pounds_of_day(has)
                ));
            }
        }
        self.defences.list[defence as usize].removed = true;
        for o in self
            .defences
            .over
            .iter_mut()
            .filter(|o| o.defence == defence && o.to.is_none())
        {
            o.to = Some(t);
        }
        self.defences_changed();
        let note = match claw {
            Some((i, p)) => self.grant_repay(i, p),
            None => String::new(),
        };
        Ok(format!("{name} taken down{note}"))
    }

    /// The ground-floor places of `b` that water could get into.
    pub fn ground_places(&self, b: BuildingId) -> Vec<PlaceId> {
        self.places
            .iter()
            .filter(|p| {
                p.building == b
                    && crate::damage::floods(p.kind)
                    && self.units[p.unit.index()].floor == 0
            })
            .map(|p| p.id)
            .collect()
    }

    /// The ground-floor places a planned defence would better protect
    /// (GP-040): behind it from a brook it holds, on ground low enough for
    /// water at the level it holds to be over the floor, and not already
    /// behind a defence holding that brook as high.
    pub(crate) fn defence_protects(&self, d: &Defence) -> Vec<PlaceId> {
        let mut out = Vec::new();
        for f in &self.graph.footprints {
            let places = self.ground_places(f.building);
            if places.is_empty() {
                continue;
            }
            let corners = corners_of(f);
            let raise = self.floor_raise(f.building);
            let saved = d.reaches.iter().any(|r| {
                let bi = r.brook as usize;
                let b = &self.water.brooks[bi];
                corners.iter().any(|c| {
                    b.ground_at(to_line(b, *c)).is_some_and(|g| {
                        g + crate::damage::FLOOR_MM + raise < r.level_mm
                            && self.guard_level(bi, *c) < r.level_mm
                            && behind(&d.points, b, *c)
                    })
                })
            });
            if saved {
                out.extend(places);
            }
        }
        out.sort();
        out
    }

    /// Could a brook's flood get into `b`'s ground floor (GP-040): a corner
    /// stands in a brook's valley with its floor below the valley's top,
    /// and no defence holds that brook back as high as the floor.
    pub fn at_flood_risk(&self, b: BuildingId) -> bool {
        if self.ground_places(b).is_empty() {
            return false;
        }
        let Some(f) = self.graph.footprints.iter().find(|f| f.building == b) else {
            return false;
        };
        let corners = corners_of(f);
        let raise = self.floor_raise(b);
        self.water.brooks.iter().enumerate().any(|(bi, br)| {
            corners.iter().any(|c| {
                br.ground_at(to_line(br, *c)).is_some_and(|g| {
                    let floor = g + crate::damage::FLOOR_MM + raise;
                    floor < br.plain_mm() && self.guard_level(bi, *c) <= floor
                })
            })
        })
    }

    /// The places flood guards would go on (those without them).
    pub(crate) fn guards_wanted(&self, b: BuildingId) -> Vec<PlaceId> {
        self.ground_places(b)
            .into_iter()
            .filter(|p| !self.defences.guarded(*p))
            .collect()
    }

    /// `FitFloodGuards`.
    pub(crate) fn cmd_fit_guards(&mut self, b: BuildingId) -> Result<String, String> {
        let Some(bd) = self.buildings.get(b.index()) else {
            return Err(format!("there is no building {b}"));
        };
        let name = bd.name.clone();
        if self.ground_places(b).is_empty() {
            return Err(format!("{name} has no ground floor for water to get into"));
        }
        let want = self.guards_wanted(b);
        if want.is_empty() {
            return Err(format!("{name} has flood guards already"));
        }
        let n = want.len();
        self.defences.guards.extend(want);
        self.defences.guards.sort();
        Ok(format!(
            "flood guards fitted to {name} ({n} door{} and airbricks): they keep out water to {} against the walls",
            if n == 1 { "" } else { "s" },
            fmt_m(GUARD_MM)
        ))
    }

    /// After defences change: what they hold, and the ways and water.
    pub(crate) fn defences_changed(&mut self) {
        self.defence_reaches();
        self.water_exposures();
        self.water_closures();
    }

    /// Work out again how high each defence holds each brook (after a
    /// brook is added or a defence built).
    pub(crate) fn defence_reaches(&mut self) {
        if self.defences.list.is_empty() {
            return;
        }
        let brooks = &self.water.brooks;
        for d in self.defences.list.iter_mut() {
            let closed = d.closed();
            d.reaches = brooks
                .iter()
                .enumerate()
                .filter_map(|(i, b)| reach_of(b, i as u32, &d.points, d.crest_mm, closed))
                .collect();
        }
    }

    /// The highest any defence standing between `p` and brook `bi` holds
    /// that brook to (0: none stands between).
    pub fn guard_level(&self, bi: usize, p: PosMm) -> i64 {
        let Some(b) = self.water.brooks.get(bi) else {
            return 0;
        };
        self.defences
            .standing()
            .filter_map(|(_, d)| d.reach(bi as u32).map(|r| (d, r.level_mm)))
            .filter(|(d, _)| behind(&d.points, b, p))
            .map(|(_, l)| l)
            .max()
            .unwrap_or(0)
    }

    /// Does a defence hold brook `bi`, `depth_mm` deep, back from `p`?
    pub(crate) fn held_back(&self, bi: usize, p: PosMm, depth_mm: i64) -> bool {
        if self.defences.list.is_empty() {
            return false;
        }
        let b = &self.water.brooks[bi];
        self.defences.standing().any(|(_, d)| {
            d.reach(bi as u32).is_some_and(|r| r.level_mm >= depth_mm) && behind(&d.points, b, p)
        })
    }

    /// The half hour's water against the defences: held back, or over them.
    pub(crate) fn defences_step(&mut self, t: Tick) {
        if self.defences.list.is_empty() {
            return;
        }
        let mut notes = Vec::new();
        for di in 0..self.defences.list.len() {
            if self.defences.list[di].removed {
                continue;
            }
            for ri in 0..self.defences.list[di].reaches.len() {
                let r = self.defences.list[di].reaches[ri].clone();
                let b = &self.water.brooks[r.brook as usize];
                let (depth, bname) = (b.depth_mm, b.name.clone());
                let open =
                    self.defences.over.iter().rposition(|o| {
                        o.defence == di as u32 && o.brook == r.brook && o.to.is_none()
                    });
                let name = self.defences.list[di].name.clone();
                if depth > r.level_mm {
                    let over = depth - r.level_mm;
                    match open {
                        Some(i) => {
                            let o = &mut self.defences.over[i];
                            o.deepest_mm = o.deepest_mm.max(over);
                        }
                        None => {
                            let round_end = r.level_mm < r.top_mm;
                            self.defences.over.push(Overtop {
                                defence: di as u32,
                                brook: r.brook,
                                from: t,
                                to: None,
                                deepest_mm: over,
                                round_end,
                            });
                            notes.push(if round_end {
                                format!(
                                    "{bname} is round the open end of {name}: the land behind it floods"
                                )
                            } else {
                                format!(
                                    "{bname} is over the top of {name}: the land behind it floods"
                                )
                            });
                        }
                    }
                } else {
                    if let Some(i) = open {
                        self.defences.over[i].to = Some(t);
                        notes.push(format!(
                            "{bname} is back below {name}'s {}: the land behind drains",
                            if r.level_mm < r.top_mm { "ends" } else { "top" }
                        ));
                    }
                    if depth > r.foot_mm {
                        let d = &mut self.defences.list[di];
                        d.deepest_held_mm = d.deepest_held_mm.max(depth - r.foot_mm);
                    }
                }
            }
        }
        for n in notes {
            self.log(n);
        }
    }

    /// For the village panel: each defence and what it is doing.
    pub fn defence_lines(&self) -> Vec<String> {
        let mut v = Vec::new();
        for (di, d) in self.defences.standing() {
            let mut s = Self::defence_what(d);
            for r in &d.reaches {
                let b = &self.water.brooks[r.brook as usize];
                let over = self
                    .defences
                    .over
                    .iter()
                    .any(|o| o.defence == di as u32 && o.brook == r.brook && o.to.is_none());
                s.push_str(&format!(": holds {} to {}", b.name, fmt_m(r.level_mm)));
                if r.level_mm < r.top_mm {
                    s.push_str(&format!(
                        " (open ends on low ground; its top is {})",
                        fmt_m(r.top_mm)
                    ));
                }
                if over {
                    s.push_str(&format!(
                        "; the brook is over it ({} deep)",
                        fmt_m(b.depth_mm)
                    ));
                } else if b.depth_mm > r.foot_mm {
                    s.push_str(&format!(
                        "; holding back {} of water",
                        crate::water::fmt_mm(b.depth_mm - r.foot_mm)
                    ));
                }
            }
            v.push(s);
        }
        let n = self.defences.guards.len();
        if n > 0 {
            v.push(format!(
                "Flood guards on {n} ground floor{} (water kept out to {} against the walls)",
                if n == 1 { "" } else { "s" },
                fmt_m(GUARD_MM)
            ));
        }
        v
    }

    /// What building a defence along `points` would do, before it is
    /// built: what it holds, where its gates go and what it would cost.
    pub fn preview_defence(
        &self,
        kind: DefenceKind,
        points: &[PosMm],
        crest_mm: u32,
    ) -> Result<String, String> {
        let d = self.plan_defence(kind, points, crest_mm)?;
        let mut s = format!("would build {}", Self::defence_what(&d));
        for r in &d.reaches {
            let b = &self.water.brooks[r.brook as usize];
            s.push_str(&format!("; holds {} to {}", b.name, fmt_m(r.level_mm)));
            if r.level_mm < r.top_mm {
                s.push_str(&format!(
                    " (its open ends stand on low ground: tie them into higher ground to hold it to {})",
                    fmt_m(r.top_mm)
                ));
            }
        }
        let gates = self.ways_across(&d.points);
        if !gates.is_empty() {
            s.push_str(&format!("; flood gates on {}", gates.join(", ")));
        }
        let q = self.works_quote(&crate::world::Command::BuildFloodDefence {
            kind,
            points: points.to_vec(),
            crest_mm,
        });
        if let Some(q) = q {
            s.push_str(&format!(
                "; {}",
                self.works_price_note(q.p, q.payer, q.grant.as_ref())
            ));
        }
        Ok(s)
    }

    /// A building's flood guards, for its panel (None: no ground floor).
    pub fn guards_line(&self, b: BuildingId) -> Option<String> {
        let all = self.ground_places(b);
        if all.is_empty() {
            return None;
        }
        let want = self.guards_wanted(b).len() as i64;
        Some(if want == 0 {
            format!(
                "Flood guards fitted: door guards and airbrick covers keep out water to {} against the walls",
                fmt_m(GUARD_MM)
            )
        } else {
            let q = self.works_quote(&crate::world::Command::FitFloodGuards { building: b });
            let price = match q {
                None => String::new(),
                Some(q) => format!(
                    ", {}",
                    self.works_price_note(q.p, q.payer, q.grant.as_ref())
                ),
            };
            format!("No flood guards (U fits door guards and airbrick covers{price})")
        })
    }

    /// The defence a building with this footprint would stand on, if any.
    pub(crate) fn defence_under(&self, f: &crate::geo::Footprint) -> Option<String> {
        self.defences.standing().find_map(|(_, d)| {
            let half = d.kind.half_width_mm(d.crest_mm);
            let wide = f.grown(half);
            d.points
                .windows(2)
                .any(|s| {
                    crate::geo::bbox_overlaps(s[0], s[1], &wide) && wide.blocks_segment(s[0], s[1])
                })
                .then(|| d.name.clone())
        })
    }

    pub(crate) fn defence_violations(&self) -> Vec<String> {
        let mut v = Vec::new();
        for w in self.defences.guards.windows(2) {
            if w[0] >= w[1] {
                v.push("flood guards out of order".into());
            }
        }
        for (i, o) in self.defences.over.iter().enumerate() {
            if o.defence as usize >= self.defences.list.len() {
                v.push(format!("overtopping {i} of no defence"));
            }
            if o.to.is_some_and(|x| x < o.from) {
                v.push(format!("overtopping {i} out of order"));
            }
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(x: i64, y: i64) -> PosMm {
        PosMm::new(x * 1000, y * 1000, 0)
    }

    #[test]
    fn a_turned_building_s_corners_are_its_own_not_its_box_s() {
        // A square turned 45 degrees: its corners are mid-way along its
        // box's sides, and the box's corners are open ground.
        let c = [m(10, 0), m(20, 10), m(10, 20), m(0, 10)];
        let f = crate::geo::Footprint::from_corners(BuildingId(0), c);
        assert!(f.turn.is_some());
        assert_eq!(corners_of(&f), c);
    }

    #[test]
    fn a_way_through_a_corner_crosses_once() {
        let line = [m(10, 0), m(0, 0), m(0, 10), m(10, 10)];
        // Straight along the first stretch and past the corner at (0, 0):
        // the line never goes below y = 0, so the way never changes sides.
        assert_eq!(crossings(m(5, 0), m(-5, 0), &line), 0);
        // Through the corner at (0, 0) between its arms and out beyond.
        assert_eq!(crossings(m(5, 5), m(-5, -5), &line), 1);
        // Grazing the corner from outside its arms: no crossing.
        assert_eq!(crossings(m(5, -5), m(-5, 5), &line), 0);
        // Through the middle stretch.
        assert_eq!(crossings(m(5, 5), m(-5, 5), &line), 1);
        // Above and below the arms: none.
        assert_eq!(crossings(m(5, 20), m(-5, 20), &line), 0);
        // In at one arm and out at the other.
        assert_eq!(crossings(m(5, -5), m(5, 15), &line), 2);
    }

    #[test]
    fn a_way_that_only_touches_a_corner_does_not_cross() {
        // A diamond ring; the way from (40, 20) west to a brook along x = 0
        // grazes its top corner (20, 20) and stays outside.
        let diamond = [m(10, 10), m(20, 20), m(30, 10), m(20, 0), m(10, 10)];
        assert_eq!(crossings(m(40, 20), m(0, 20), &diamond) % 2, 0);
        // Grazing its bottom corner from below the ring: outside too.
        assert_eq!(crossings(m(40, 0), m(0, 0), &diamond) % 2, 0);
        // Through the side corners from outside: in and out again.
        assert_eq!(crossings(m(40, 10), m(0, 10), &diamond), 2);
        // From inside, out through a side corner.
        assert_eq!(crossings(m(20, 10), m(0, 10), &diamond), 1);
    }

    #[test]
    fn a_closed_ring_counts_each_point_once() {
        let ring = [m(0, 0), m(10, 0), m(10, 10), m(0, 10), m(0, 0)];
        assert_eq!(crossings(m(5, 5), m(-5, 5), &ring), 1);
        assert_eq!(crossings(m(5, 5), m(-5, -5), &ring), 1, "through (0, 0)");
        assert_eq!(crossings(m(-5, 5), m(-10, 5), &ring), 0);
    }
}
