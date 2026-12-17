//! Editing a junction as one change (Section 53: T-30 G3, with T-31 G3).
//!
//! Since Sections 2, 8 and 9 each control at a junction had its own command
//! (a sign, a crossing, the lights, a plan, a turn ban). The G3 editor works
//! on a whole junction at once, as the PRD asks (SYS-02 FD-24, SYS-17):
//!
//! - **A plan** (`JunctionPlan`) is every control at one junction: the sign
//!   on each arm, the kind of crossing on each arm, the banned turns, and the
//!   traffic lights with their plan. The player edits a draft of it; nothing
//!   changes in the world until it is applied.
//! - **Preview** (`World::preview_junction`) says what the draft would
//!   change, which movements and crossings it affects, what it costs, whose
//!   drives get longer, and why it would be refused, before anything
//!   happens. With an **estimate** it also runs the next half hour of the
//!   village's own traffic twice on copies of the world, as it is and with
//!   the change, and compares them. That is an estimate, and is labelled as
//!   one: what is observed after the change is kept separately.
//! - **Apply** (`Command::EditJunction`) checks the whole plan and then
//!   changes every control together, or nothing at all, with the reason.
//!   Cancel is simply not applying. Undo is applying the plan the junction
//!   had before (it carries the junction's own IDs, so it is refused, with
//!   the reason, if the junction's arms have changed since). A plan that is
//!   the automatic defaults puts the junction back on automatic controls.
//! - **Refused combinations**: more than two arms with priority (only the
//!   main road has it), a zebra at traffic lights (a signal crossing is the
//!   one that goes with them), a signal plan without lights, green times out
//!   of range, an arm left with no way out, and the turn-ban checks of
//!   Section 8 (homes, bus stops, vehicles on the road). Odd but lawful
//!   set-ups (nobody with priority, as at an unmarked crossroads) are
//!   allowed with a warning.
//! - **Road edits** around a junction the player has set up keep every
//!   control that still applies (arms keep their IDs when a road is split)
//!   and flag what needs a look: a new arm (it gets Give Way, the automatic
//!   default), an arm that has gone with its sign, crossing or bans, a banned
//!   turn that has become another kind of turn. Applying a plan (even an
//!   unchanged one) clears the flags.
//! - **Before and after**: from its first edit a junction is watched. Each
//!   edit closes one window of what was seen (vehicles through, waits,
//!   queues, people crossing and their waits) and opens the next.
//! - **Tight gaps** (T-31 G3, a surrogate measure of safety): a vehicle
//!   entering the junction a second or less after a vehicle making a
//!   conflicting movement left it, and a vehicle and a person on foot
//!   within a second of each other on the same crossing. This is the
//!   post-encroachment time of traffic conflict studies (the time between
//!   one road user leaving a conflict area and the next arriving), counted
//!   over the whole junction box, which is coarser than real conflict
//!   points: it is for comparing set-ups under the same demand, not a
//!   crash rate. Compliant traffic never collides in this model.

use crate::geo::{CrossingKind, Mode, Sign, Turn};
use crate::lights::{MAX_GREEN, MIN_GREEN, PLAN_MAX, PLAN_MIN};
use crate::model::*;
use crate::world::{Command, World};
use ec_sim_core::codec::{Dec, DecodeError, Enc};
use ec_sim_core::ids::*;
use ec_sim_core::{persist_struct, Tick};

/// A gap this short or shorter is tight (seconds).
pub const TIGHT: Tick = 1;
/// How far ahead the preview's estimate runs.
pub const ESTIMATE_FOR: Tick = 30 * 60;
/// Recent exits and crossings are kept this long for the tight-gap check.
const KEEP: Tick = 10;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanSign {
    pub approach: ApproachId,
    pub sign: Sign,
}
persist_struct!(PlanSign { approach, sign });

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PlanCrossing {
    pub crossing: CrossingId,
    pub kind: CrossingKind,
}
persist_struct!(PlanCrossing { crossing, kind });

/// Every control at one junction.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JunctionPlan {
    pub junction: JunctionId,
    /// One for each live arm, in the junction's order.
    pub signs: Vec<PlanSign>,
    /// One for each live arm's crossing, in the junction's order.
    pub crossings: Vec<PlanCrossing>,
    /// Banned turns, sorted.
    pub banned: Vec<MovementId>,
    pub lights: bool,
    /// The signal plan (seconds); the default plan when there are no lights.
    pub min_green: u32,
    pub max_green: u32,
}
persist_struct!(JunctionPlan {
    junction,
    signs,
    crossings,
    banned,
    lights,
    min_green,
    max_green
});

impl JunctionPlan {
    pub fn sign(&self, a: ApproachId) -> Option<Sign> {
        self.signs.iter().find(|s| s.approach == a).map(|s| s.sign)
    }
    pub fn set_sign(&mut self, a: ApproachId, sign: Sign) {
        if let Some(s) = self.signs.iter_mut().find(|s| s.approach == a) {
            s.sign = sign;
        }
    }
    pub fn crossing(&self, c: CrossingId) -> Option<CrossingKind> {
        self.crossings
            .iter()
            .find(|x| x.crossing == c)
            .map(|x| x.kind)
    }
    pub fn set_crossing(&mut self, c: CrossingId, kind: CrossingKind) {
        if let Some(x) = self.crossings.iter_mut().find(|x| x.crossing == c) {
            x.kind = kind;
        }
    }
    pub fn is_banned(&self, m: MovementId) -> bool {
        self.banned.binary_search(&m).is_ok()
    }
    pub fn set_banned(&mut self, m: MovementId, banned: bool) {
        match (self.banned.binary_search(&m), banned) {
            (Err(i), true) => self.banned.insert(i, m),
            (Ok(i), false) => {
                self.banned.remove(i);
            }
            _ => {}
        }
    }
    /// Lights on or off; off puts the plan back to the default.
    pub fn set_lights(&mut self, on: bool) {
        self.lights = on;
        if !on {
            self.min_green = MIN_GREEN as u32;
            self.max_green = MAX_GREEN as u32;
        }
    }
}

/// What was seen at a junction between two edits.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Window {
    pub from: Tick,
    /// When it closed (0: still open).
    pub to: Tick,
    pub through: u64,
    pub waited: Tick,
    pub longest: Tick,
    pub most_queued: u32,
    pub across: u64,
    pub walk_waited: Tick,
    pub walk_longest: Tick,
    pub tight_vehicles: u64,
    pub tight_people: u64,
}
persist_struct!(Window {
    from,
    to,
    through,
    waited,
    longest,
    most_queued,
    across,
    walk_waited,
    walk_longest,
    tight_vehicles,
    tight_people
});

impl Window {
    pub fn mean_wait_tenths(&self) -> u64 {
        (self.waited * 10).checked_div(self.through).unwrap_or(0)
    }
    pub fn mean_walk_tenths(&self) -> u64 {
        (self.walk_waited * 10)
            .checked_div(self.across)
            .unwrap_or(0)
    }
    /// "40 through, mean wait 2.1 s, longest 9 s, longest queue 3; 12
    /// crossed on foot, mean wait 1.0 s; tight gaps 2 between vehicles, 0
    /// with people on foot"
    pub fn line(&self) -> String {
        format!(
            "{} through, mean wait {}.{} s, longest {} s, longest queue {}; {} crossed on foot, mean wait {}.{} s, longest {} s; tight gaps: {} between vehicles, {} with people on foot",
            self.through,
            self.mean_wait_tenths() / 10,
            self.mean_wait_tenths() % 10,
            self.longest,
            self.most_queued,
            self.across,
            self.mean_walk_tenths() / 10,
            self.mean_walk_tenths() % 10,
            self.walk_longest,
            self.tight_vehicles,
            self.tight_people
        )
    }
}

/// A vehicle through a watched junction (tight gaps): it is over the
/// crossing of the arm it comes from as it goes in, and over the crossing of
/// the arm it leaves by as it comes out.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Recent {
    pub movement: MovementId,
    pub entered: Tick,
    pub until: Tick,
}
persist_struct!(Recent {
    movement,
    entered,
    until
});

/// Someone on foot over one arm's crossing, from `from` to `until`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Clear {
    pub leg: ApproachId,
    pub from: Tick,
    pub until: Tick,
}
persist_struct!(Clear { leg, from, until });

/// Is a vehicle over a crossing at `t` within a second of someone on foot
/// over it from `from` to `until`?
fn near(t: Tick, from: Tick, until: Tick) -> bool {
    t + TIGHT >= from && t <= until + TIGHT
}

/// A junction watched since its first edit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Watched {
    pub junction: JunctionId,
    pub edits: u32,
    /// The last edit, in words.
    pub last_edit: String,
    pub now: Window,
    pub before: Option<Window>,
    pub exits: Vec<Recent>,
    pub clear: Vec<Clear>,
}
persist_struct!(Watched {
    junction,
    edits,
    last_edit,
    now,
    before,
    exits,
    clear
});

/// Something about a junction the player set up that needs a look after a
/// road edit.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Review {
    pub junction: JunctionId,
    pub since: Tick,
    pub what: String,
    /// The arms it is about (a flag goes when its arm goes).
    pub arms: Vec<ApproachId>,
    /// A new arm the player has not looked at yet.
    pub new_arm: bool,
}
persist_struct!(Review {
    junction,
    since,
    what,
    arms,
    new_arm
});

/// The editor's state. Default (no `jedit` chunk) until a junction is
/// edited as a whole or a road edit flags one the player set up.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JEdits {
    /// Sorted by junction.
    pub watched: Vec<Watched>,
    pub reviews: Vec<Review>,
}
persist_struct!(JEdits { watched, reviews });

pub(crate) fn wanted(w: &World) -> bool {
    w.jedits != JEdits::default()
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.jedits);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<JEdits, DecodeError> {
    let j: JEdits = Dec::new(s).get()?;
    if j.watched.windows(2).any(|p| p[0].junction >= p[1].junction) {
        return Err(DecodeError("watched junctions out of order".into()));
    }
    Ok(j)
}

/// What a draft would do, before anything happens.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JunctionPreview {
    /// Why applying it would be refused (None: it would be accepted).
    pub refused: Option<String>,
    pub warnings: Vec<String>,
    /// Each control that changes.
    pub changes: Vec<String>,
    /// Movements whose rules change.
    pub movements: Vec<String>,
    /// People on foot: what changes, and whether every arm can still be
    /// crossed.
    pub crossings: Vec<String>,
    /// Drives to and from the towns that get longer (turn bans).
    pub routes: Vec<String>,
    /// The price, if public works are on and it costs anything.
    pub cost: Option<String>,
    pub estimate: Option<Estimate>,
}

/// The next stretch of the village's own traffic, run as it is and with
/// the change. An estimate: people's plans can change.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Estimate {
    pub minutes: u64,
    pub as_is: Window,
    pub changed: Window,
}

/// Plan of junction `j` from junction records and its lights.
fn plan_of(js: &crate::geo::Junctions, lights: Option<&Lights>, j: JunctionId) -> JunctionPlan {
    let jn = &js.junctions[j.index()];
    let signs = jn
        .approaches
        .iter()
        .map(|a| PlanSign {
            approach: *a,
            sign: js.approach(*a).sign,
        })
        .collect();
    let crossings = jn
        .approaches
        .iter()
        .filter_map(|a| js.crossing_on(*a))
        .map(|c| PlanCrossing {
            crossing: c.id,
            kind: c.kind,
        })
        .collect();
    let mut banned: Vec<MovementId> = js
        .live_movements(j)
        .filter(|m| !m.allowed)
        .map(|m| m.id)
        .collect();
    banned.sort();
    let (lights, min_green, max_green) = match lights {
        Some(l) => (true, l.min_green as u32, l.max_green as u32),
        None => (false, MIN_GREEN as u32, MAX_GREEN as u32),
    };
    JunctionPlan {
        junction: j,
        signs,
        crossings,
        banned,
        lights,
        min_green,
        max_green,
    }
}

fn crossing_word(k: CrossingKind) -> &'static str {
    match k {
        CrossingKind::Unmarked => "unmarked crossing",
        CrossingKind::Zebra => "zebra crossing",
        CrossingKind::Signal => "signal crossing",
    }
}

/// A snapshot of a junction the player set up, before a road edit.
struct Snap {
    junction: JunctionId,
    approaches: Vec<(ApproachId, Sign, Option<CrossingKind>)>,
    banned: Vec<(MovementId, Turn)>,
    lit: bool,
}

impl World {
    /// The controls junction `j` has now.
    pub fn junction_plan(&self, j: JunctionId) -> Option<JunctionPlan> {
        self.junctions
            .junctions
            .get(j.index())
            .filter(|x| !x.removed)?;
        Some(plan_of(&self.junctions, self.traffic.lights(j), j))
    }

    /// The automatic defaults for junction `j` (what a reset gives).
    pub fn default_plan(&self, j: JunctionId) -> Option<JunctionPlan> {
        let mut js = self.junctions.clone();
        js.reset(j).ok()?;
        Some(plan_of(&js, None, j))
    }

    /// The command that puts junction `j`'s controls back as they are now
    /// (the editor's undo).
    pub fn junction_restore(&self, j: JunctionId) -> Option<Command> {
        Some(Command::EditJunction {
            plan: self.junction_plan(j)?,
        })
    }

    /// Does the plan still describe the junction's arms, crossings and
    /// turns?
    fn plan_shape(&self, p: &JunctionPlan) -> Result<(), String> {
        let j = p.junction;
        let jn = self
            .junctions
            .junctions
            .get(j.index())
            .filter(|x| !x.removed)
            .ok_or_else(|| format!("{j} is not a junction"))?;
        let stale = || {
            format!("{j} has changed since this plan was made (its arms are not the same): look at it again")
        };
        let arms: Vec<ApproachId> = p.signs.iter().map(|s| s.approach).collect();
        if arms != jn.approaches {
            return Err(stale());
        }
        let xs: Vec<CrossingId> = jn
            .approaches
            .iter()
            .filter_map(|a| self.junctions.crossing_on(*a))
            .map(|c| c.id)
            .collect();
        if p.crossings.iter().map(|x| x.crossing).collect::<Vec<_>>() != xs {
            return Err(stale());
        }
        if p.banned.windows(2).any(|w| w[0] >= w[1]) {
            return Err("the banned turns must be listed once each, in order".into());
        }
        for m in &p.banned {
            let ok = self
                .junctions
                .movements
                .get(m.index())
                .is_some_and(|x| !x.removed && x.junction == j);
            if !ok {
                return Err(stale());
            }
        }
        Ok(())
    }

    /// The rules a plan must keep; Ok with warnings for odd but lawful
    /// set-ups.
    fn plan_rules(&self, p: &JunctionPlan) -> Result<Vec<String>, String> {
        let j = p.junction;
        let mut warn = Vec::new();
        let priority: Vec<ApproachId> = p
            .signs
            .iter()
            .filter(|s| s.sign == Sign::None)
            .map(|s| s.approach)
            .collect();
        if priority.len() > 2 {
            let names: Vec<String> = priority.iter().map(|a| self.approach_label(*a)).collect();
            return Err(format!(
                "{} arms would have priority ({}): only the main road's two arms can have it, so give the others Give Way or Stop",
                priority.len(),
                names.join(", ")
            ));
        }
        if p.lights {
            if let Some(x) = p.crossings.iter().find(|x| x.kind == CrossingKind::Zebra) {
                let a = self.junctions.crossings[x.crossing.index()].approach;
                return Err(format!(
                    "a zebra cannot be part of traffic lights ({}): make it a signal crossing (the green man) or keep the signs",
                    self.approach_label(a)
                ));
            }
            let range = PLAN_MIN as u32..=PLAN_MAX as u32;
            if !range.contains(&p.min_green) || !range.contains(&p.max_green) {
                return Err(format!(
                    "green times must be {PLAN_MIN} to {PLAN_MAX} seconds"
                ));
            }
            if p.max_green < p.min_green {
                return Err("the longest green cannot be shorter than the shortest".into());
            }
        } else if (p.min_green, p.max_green) != (MIN_GREEN as u32, MAX_GREEN as u32) {
            return Err("a signal plan needs traffic lights".into());
        }
        for s in &p.signs {
            let out = self
                .junctions
                .live_movements(j)
                .any(|m| m.from == s.approach && !p.is_banned(m.id));
            if !out {
                return Err(format!(
                    "no way out of {}: every turn from it would be banned",
                    self.approach_label(s.approach)
                ));
            }
        }
        if !p.lights {
            match priority.len() {
                0 => warn.push(
                    "no arm has priority: everyone gives way to everyone, as at an unmarked crossroads"
                        .to_string(),
                ),
                1 => warn.push(format!(
                    "only {} has priority: traffic from every other arm gives way to it",
                    self.approach_label(priority[0])
                )),
                _ => {}
            }
            if p.crossings.iter().any(|x| x.kind == CrossingKind::Signal) {
                warn.push(
                    "pedestrian lights: traffic stops when someone presses the button".into(),
                );
            }
        } else {
            warn.push("the signs stay for when the lights are off".into());
        }
        Ok(warn)
    }

    /// Each control that differs, in words.
    pub fn plan_changes(&self, cur: &JunctionPlan, p: &JunctionPlan) -> Vec<String> {
        let mut out = Vec::new();
        for (a, b) in cur.signs.iter().zip(&p.signs) {
            if a.sign != b.sign {
                out.push(format!(
                    "{}: from {} to {}",
                    self.approach_label(b.approach),
                    a.sign.label(),
                    b.sign.label()
                ));
            }
        }
        for (a, b) in cur.crossings.iter().zip(&p.crossings) {
            if a.kind != b.kind {
                let leg = self.junctions.crossings[b.crossing.index()].approach;
                out.push(format!(
                    "crossing {}: from {} to {}",
                    self.approach_label(leg),
                    crossing_word(a.kind),
                    crossing_word(b.kind)
                ));
            }
        }
        for m in &p.banned {
            if !cur.is_banned(*m) {
                out.push(format!("{} banned", self.movement_words(*m)));
            }
        }
        for m in &cur.banned {
            if !p.is_banned(*m) {
                out.push(format!("{} allowed again", self.movement_words(*m)));
            }
        }
        match (cur.lights, p.lights) {
            (false, true) => out.push(format!(
                "traffic lights on (green {} to {} s)",
                p.min_green, p.max_green
            )),
            (true, false) => out.push("traffic lights off: the signs apply".into()),
            (true, true) if (cur.min_green, cur.max_green) != (p.min_green, p.max_green) => out
                .push(format!(
                    "signal plan: green {} to {} s (was {} to {})",
                    p.min_green, p.max_green, cur.min_green, cur.max_green
                )),
            _ => {}
        }
        out
    }

    /// "the right turn from Mill Lane from the south into High Street"
    pub fn movement_words(&self, m: MovementId) -> String {
        let mv = &self.junctions.movements[m.index()];
        format!(
            "the {} turn from {} into {}",
            mv.turn.label(),
            self.approach_label(mv.from),
            self.approach_name(mv.to)
        )
    }

    /// Player edit: every control at a junction at once, or nothing.
    pub(crate) fn cmd_edit_junction(&mut self, p: &JunctionPlan) -> Result<String, String> {
        self.plan_shape(p)?;
        let warnings = self.plan_rules(p)?;
        let j = p.junction;
        let cur = self.junction_plan(j).expect("shape checked");
        let changes = self.plan_changes(&cur, p);
        let defaults = self.default_plan(j).as_ref() == Some(p);
        let manual = self.junctions.junctions[j.index()].manual;
        if changes.is_empty() {
            // Looking at a flagged junction keeps the player's controls,
            // even ones that happen to be the defaults.
            if self.jedits.reviews.iter().any(|r| r.junction == j) {
                self.jedits.reviews.retain(|r| r.junction != j);
                return Ok(format!("{j} looked at: its controls stay as they are"));
            }
            if defaults && manual {
                self.junctions.junctions[j.index()].manual = false;
                self.jedit_done(j, "back on automatic controls");
                return Ok(format!("{j} back on automatic controls"));
            }
            return Err("nothing to change: that is what the junction has now".into());
        }
        // Who is in the junction now finishes crossing under the rules that
        // let them in (no vehicle enters while a conflicting one is inside,
        // whatever the controls).
        let now = self.tick;
        let inside = self
            .traffic
            .at(j)
            .map_or(0, |t| t.inside.iter().filter(|x| x.until > now).count());
        // Turn bans can still be refused (a home cut off, a vehicle with no
        // way on): those go first, on a copy to come back to.
        let new_bans: Vec<MovementId> = p
            .banned
            .iter()
            .filter(|m| !cur.is_banned(**m))
            .copied()
            .collect();
        let lifted: Vec<MovementId> = cur
            .banned
            .iter()
            .filter(|m| !p.is_banned(**m))
            .copied()
            .collect();
        let backup = (!new_bans.is_empty()).then(|| Box::new(self.clone()));
        // Emergency vehicles' reach before the plan: its new bans are judged
        // against this, not against the world with its old bans lifted.
        let reach = (!new_bans.is_empty()).then(|| self.service_reach());
        let routes_before = self.mover_routes();
        for m in &lifted {
            self.cmd_set_turn(*m, true)
                .expect("lifting a ban is always allowed");
        }
        for m in &new_bans {
            if let Err(e) = self.set_turn_against(*m, false, reach.as_deref()) {
                let words = self.movement_words(*m);
                if let Some(b) = backup {
                    *self = *b;
                }
                return Err(format!("{words} cannot be banned: {e}"));
            }
        }
        let rerouted = self
            .mover_routes()
            .iter()
            .filter(|(id, r)| {
                routes_before
                    .iter()
                    .find(|(x, _)| x == id)
                    .is_some_and(|(_, old)| old != r)
            })
            .count();
        for (a, b) in cur.signs.iter().zip(&p.signs) {
            if a.sign != b.sign {
                self.junctions
                    .set_sign(b.approach, b.sign)
                    .expect("shape checked");
            }
        }
        let mut xings = false;
        for (a, b) in cur.crossings.iter().zip(&p.crossings) {
            if a.kind != b.kind {
                self.junctions
                    .set_crossing(b.crossing, b.kind)
                    .expect("shape checked");
                xings = true;
            }
        }
        if xings {
            self.crossings_changed(j);
        }
        match (cur.lights, p.lights) {
            (false, true) => {
                self.cmd_set_lights(j, true).expect("no lights before");
                if (p.min_green, p.max_green) != (MIN_GREEN as u32, MAX_GREEN as u32) {
                    self.cmd_set_plan(j, p.min_green as Tick, p.max_green as Tick)
                        .expect("plan checked");
                }
                self.crossings_changed(j);
            }
            (true, false) => {
                self.cmd_set_lights(j, false).expect("lights before");
                self.crossings_changed(j);
            }
            (true, true) if (cur.min_green, cur.max_green) != (p.min_green, p.max_green) => {
                self.cmd_set_plan(j, p.min_green as Tick, p.max_green as Tick)
                    .expect("plan checked");
            }
            _ => {}
        }
        // Whoever waits at the lines looks again under the new controls.
        self.wake_heads(j);
        self.junctions.junctions[j.index()].manual = !defaults;
        let what = changes.join("; ");
        self.jedit_done(j, &what);
        let mut msg = format!("{j} changed: {what}");
        if defaults {
            msg.push_str(" (back on automatic controls)");
        }
        if inside > 0 {
            msg.push_str(&format!(
                "; {inside} {} in the junction finish crossing first",
                if inside == 1 { "vehicle" } else { "vehicles" }
            ));
        }
        if rerouted > 0 {
            msg.push_str(&format!(
                "; {rerouted} {} on the road take another way",
                if rerouted == 1 { "driver" } else { "drivers" }
            ));
        }
        for w in warnings {
            msg.push_str(&format!("; note: {w}"));
        }
        Ok(msg)
    }

    /// Every vehicle on the road and the edges of its route.
    fn mover_routes(&self) -> Vec<(MoverId, Vec<EdgeId>)> {
        self.traffic
            .movers
            .iter()
            .filter_map(|m| Some((m.id, self.mover_route_now(m.id)?.edges)))
            .collect()
    }

    /// A reset (the old single command): flags cleared, and a watched
    /// junction rolls over to a new window.
    pub(crate) fn jedit_reset(&mut self, j: JunctionId) {
        self.jedit_touched(j, "back on automatic controls");
    }

    /// A control at `j` was changed outside the editor (one at a time, or a
    /// reset): its flags are cleared and, if it is watched, the watch rolls
    /// over. An unwatched junction is not started on a watch.
    pub(crate) fn jedit_touched(&mut self, j: JunctionId, what: &str) {
        if self.watched(j).is_some() {
            self.jedit_done(j, what);
        } else {
            self.jedits.reviews.retain(|r| r.junction != j);
        }
    }

    /// An edit was made at `j`: its flags are cleared and its watch rolls
    /// over to a new window.
    fn jedit_done(&mut self, j: JunctionId, what: &str) {
        let now = self.tick;
        self.jedits.reviews.retain(|r| r.junction != j);
        let (i, was_watched) = match self.jedits.watched.binary_search_by_key(&j, |x| x.junction) {
            Ok(i) => (i, true),
            Err(i) => {
                self.jedits.watched.insert(
                    i,
                    Watched {
                        junction: j,
                        edits: 0,
                        last_edit: String::new(),
                        now: Window {
                            from: now,
                            ..Default::default()
                        },
                        before: None,
                        exits: vec![],
                        clear: vec![],
                    },
                );
                (i, false)
            }
        };
        let w = &mut self.jedits.watched[i];
        w.edits += 1;
        w.last_edit = what.to_string();
        // What was seen since the last edit (or since watching began) is
        // kept as the window before this one.
        if was_watched {
            let mut old = std::mem::take(&mut w.now);
            old.to = now;
            w.before = Some(old);
        }
        w.now = Window {
            from: now,
            ..Default::default()
        };
    }

    /// Start watching junction `j` without editing it (fixtures and the
    /// preview's estimate: the same counts on both sides of a comparison).
    pub fn watch_junction(&mut self, j: JunctionId) {
        if let Err(i) = self.jedits.watched.binary_search_by_key(&j, |x| x.junction) {
            self.jedits.watched.insert(
                i,
                Watched {
                    junction: j,
                    edits: 0,
                    last_edit: String::new(),
                    now: Window {
                        from: self.tick,
                        ..Default::default()
                    },
                    before: None,
                    exits: vec![],
                    clear: vec![],
                },
            );
        }
    }

    pub fn watched(&self, j: JunctionId) -> Option<&Watched> {
        self.jedits
            .watched
            .binary_search_by_key(&j, |x| x.junction)
            .ok()
            .map(|i| &self.jedits.watched[i])
    }

    fn watched_mut(&mut self, j: JunctionId) -> Option<&mut Watched> {
        if self.jedits.watched.is_empty() {
            return None;
        }
        self.jedits
            .watched
            .binary_search_by_key(&j, |x| x.junction)
            .ok()
            .map(|i| &mut self.jedits.watched[i])
    }

    /// A vehicle went into watched junction `j` after waiting `wait` at the
    /// line; it is inside until `until`.
    pub(crate) fn watch_in(
        &mut self,
        j: JunctionId,
        movement: MovementId,
        wait: Tick,
        until: Tick,
    ) {
        let now = self.tick;
        let Some(w) = self.watched(j) else {
            return;
        };
        // The last conflicting vehicle to leave, and how long ago.
        let tight_v = w.exits.iter().any(|e| {
            e.until <= now && now - e.until <= TIGHT && self.conflicting(e.movement, movement)
        });
        let mv = &self.junctions.movements[movement.index()];
        let (from, to) = (mv.from, mv.to);
        // Over the crossing it comes from now, the one it leaves by as it
        // comes out: near anyone on foot there?
        let tight_p = w.clear.iter().any(|c| {
            (c.leg == from && near(now, c.from, c.until))
                || (c.leg == to && near(until, c.from, c.until))
        });
        let w = self.watched_mut(j).unwrap();
        w.exits.retain(|e| e.until + KEEP >= now);
        w.clear.retain(|c| c.until + KEEP >= now);
        w.exits.push(Recent {
            movement,
            entered: now,
            until,
        });
        let n = &mut w.now;
        n.through += 1;
        n.waited += wait;
        n.longest = n.longest.max(wait);
        n.tight_vehicles += tight_v as u64;
        n.tight_people += tight_p as u64;
    }

    /// `n` vehicles are queued on one arm of junction `j`.
    pub(crate) fn watch_queue(&mut self, j: JunctionId, n: u32) {
        if let Some(w) = self.watched_mut(j) {
            w.now.most_queued = w.now.most_queued.max(n);
        }
    }

    /// Someone stepped off the kerb at junction `j` after waiting `wait`;
    /// they are over each leg's crossing in turn (`legs`: the leg, when
    /// they reach it and when they are over it).
    pub(crate) fn watch_on_foot(
        &mut self,
        j: JunctionId,
        legs: &[(ApproachId, Tick, Tick)],
        wait: Tick,
    ) {
        let now = self.tick;
        let Some(w) = self.watched(j) else {
            return;
        };
        let tight = w.exits.iter().any(|e| {
            let mv = &self.junctions.movements[e.movement.index()];
            legs.iter().any(|(l, a, b)| {
                (mv.from == *l && near(e.entered, *a, *b)) || (mv.to == *l && near(e.until, *a, *b))
            })
        });
        let w = self.watched_mut(j).unwrap();
        w.clear.retain(|c| c.until + KEEP >= now);
        for (leg, from, until) in legs {
            w.clear.push(Clear {
                leg: *leg,
                from: *from,
                until: *until,
            });
        }
        let n = &mut w.now;
        n.across += 1;
        n.walk_waited += wait;
        n.walk_longest = n.walk_longest.max(wait);
        n.tight_people += tight as u64;
    }

    // ------------------------------------------------------ road edits

    /// Junctions the player set up, before the network changes.
    fn manual_snaps(&self) -> Vec<Snap> {
        let js = &self.junctions;
        js.junctions
            .iter()
            .filter(|j| j.manual && !j.removed)
            .map(|jn| Snap {
                junction: jn.id,
                approaches: jn
                    .approaches
                    .iter()
                    .map(|a| (*a, js.approach(*a).sign, js.crossing_on(*a).map(|c| c.kind)))
                    .collect(),
                banned: js
                    .live_movements(jn.id)
                    .filter(|m| !m.allowed)
                    .map(|m| (m.id, m.turn))
                    .collect(),
                lit: self.traffic.lights(jn.id).is_some(),
            })
            .collect()
    }

    /// After a network change: flag what needs a look at junctions the
    /// player set up.
    fn review_snaps(&mut self, snaps: Vec<Snap>) {
        let now = self.tick;
        for s in snaps {
            let j = s.junction;
            let jn = self.junctions.junctions[j.index()].clone();
            if jn.removed {
                let mut had: Vec<String> = s
                    .approaches
                    .iter()
                    .filter(|(_, sign, _)| *sign == Sign::Stop)
                    .map(|_| "a Stop sign".to_string())
                    .collect();
                had.extend(
                    s.approaches
                        .iter()
                        .filter_map(|(_, _, k)| k.filter(|k| *k != CrossingKind::Unmarked))
                        .map(|k| format!("a {}", crossing_word(k))),
                );
                if !s.banned.is_empty() {
                    had.push(format!("{} banned turns", s.banned.len()));
                }
                if s.lit {
                    had.push("traffic lights".into());
                }
                self.jedits.reviews.retain(|r| r.junction != j);
                self.log(format!(
                    "{j} is no longer a junction (fewer than three arms){}",
                    if had.is_empty() {
                        String::new()
                    } else {
                        format!(": its controls went with it ({})", had.join(", "))
                    }
                ));
                continue;
            }
            // (what, the arms it is about, a new arm)
            let mut notes: Vec<(String, Vec<ApproachId>, bool)> = Vec::new();
            for a in &jn.approaches {
                if !s.approaches.iter().any(|(x, _, _)| x == a) {
                    notes.push((
                        format!(
                            "a new arm, {}, has Give Way (the automatic default){}: check it",
                            self.approach_label(*a),
                            if s.lit {
                                " and joins the lights' cycle"
                            } else {
                                ""
                            }
                        ),
                        vec![*a],
                        true,
                    ));
                }
            }
            for (a, sign, kind) in &s.approaches {
                if jn.approaches.contains(a) {
                    continue;
                }
                // Flags about this arm go with it. An arm that came since
                // the player last looked, and went again, leaves the
                // junction as they left it: nothing to flag.
                let unseen = self
                    .jedits
                    .reviews
                    .iter()
                    .any(|r| r.junction == j && r.new_arm && r.arms.contains(a));
                self.jedits
                    .reviews
                    .retain(|r| !(r.junction == j && r.arms.contains(a)));
                if unseen {
                    continue;
                }
                let mut went = Vec::new();
                if *sign == Sign::Stop {
                    went.push("its Stop sign".to_string());
                }
                if let Some(k) = kind.filter(|k| *k != CrossingKind::Unmarked) {
                    went.push(format!("its {}", crossing_word(k)));
                }
                let bans = s
                    .banned
                    .iter()
                    .filter(|(m, _)| {
                        let mv = &self.junctions.movements[m.index()];
                        mv.from == *a || mv.to == *a
                    })
                    .count();
                if bans > 0 {
                    went.push(format!(
                        "{bans} banned turn{}",
                        if bans == 1 { "" } else { "s" }
                    ));
                }
                notes.push((
                    format!(
                        "the arm {} has gone{}",
                        self.approach_label(*a),
                        if went.is_empty() {
                            String::new()
                        } else {
                            format!(", with {}", went.join(" and "))
                        }
                    ),
                    vec![*a],
                    false,
                ));
            }
            for (m, turn) in &s.banned {
                let mv = &self.junctions.movements[m.index()];
                if !mv.removed && mv.turn != *turn {
                    notes.push((
                        format!(
                            "the banned {} turn from {} into {} is now a {} turn: check it",
                            turn.label(),
                            self.approach_label(mv.from),
                            self.approach_name(mv.to),
                            mv.turn.label()
                        ),
                        vec![mv.from, mv.to],
                        false,
                    ));
                }
            }
            for (what, arms, new_arm) in notes {
                self.log(format!("{j} needs a look: {what}"));
                self.jedits.reviews.push(Review {
                    junction: j,
                    since: now,
                    what,
                    arms,
                    new_arm,
                });
            }
        }
    }

    /// Bring junction records in line with the network, flagging what needs
    /// a look at junctions the player set up.
    pub(crate) fn refresh_junctions_reviewed(&mut self) {
        let snaps = self.manual_snaps();
        self.refresh_junctions();
        if !snaps.is_empty() {
            self.review_snaps(snaps);
        }
    }

    pub fn junction_reviews(&self, j: JunctionId) -> Vec<&Review> {
        self.jedits
            .reviews
            .iter()
            .filter(|r| r.junction == j)
            .collect()
    }

    // ------------------------------------------------------- preview

    /// What applying `plan` would do, without doing it. With `estimate`,
    /// also run the next `ESTIMATE_FOR` of the village's own traffic as it
    /// is and with the change, on copies of the world.
    pub fn preview_junction(&self, p: &JunctionPlan, estimate: bool) -> JunctionPreview {
        let mut out = JunctionPreview::default();
        if let Err(e) = self.plan_shape(p) {
            out.refused = Some(e);
            return out;
        }
        match self.plan_rules(p) {
            Ok(w) => out.warnings = w,
            Err(e) => {
                out.refused = Some(e);
                return out;
            }
        }
        let j = p.junction;
        let cur = self.junction_plan(j).unwrap();
        out.changes = self.plan_changes(&cur, p);
        out.movements = self.movement_lines(&cur, p);
        out.crossings = self.crossing_access_lines(&cur, p);
        let cmd = Command::EditJunction { plan: p.clone() };
        if let Some(q) = self.works_quote(&cmd) {
            out.cost = Some(format!(
                "{} {}",
                q.what,
                self.works_price_note(q.p, q.payer, q.grant.as_ref())
            ));
        }
        // The real command, on a copy: accepted or refused exactly as it
        // would be.
        let mut changed = self.clone();
        if let Err(e) = changed.submit(cmd) {
            out.refused = Some(e);
            return out;
        }
        out.routes = self.route_lines(&changed);
        if estimate {
            // Both copies counted the same way from now (a plan that
            // changes nothing starts no watch of its own).
            changed.watch_junction(j);
            if let Some(w) = changed.watched_mut(j) {
                w.now = Window {
                    from: self.tick,
                    ..Default::default()
                };
            }
            let mut as_is = self.clone();
            as_is.watch_junction(j);
            if let Some(w) = as_is.watched_mut(j) {
                w.now = Window {
                    from: self.tick,
                    ..Default::default()
                };
            }
            let end = self.tick + ESTIMATE_FOR;
            as_is.run_until(end);
            changed.run_until(end);
            out.estimate = Some(Estimate {
                minutes: ESTIMATE_FOR / 60,
                as_is: as_is.watched(j).unwrap().now.clone(),
                changed: changed.watched(j).unwrap().now.clone(),
            });
        }
        out
    }

    /// Movements whose rules change, in words.
    fn movement_lines(&self, cur: &JunctionPlan, p: &JunctionPlan) -> Vec<String> {
        let mut out = Vec::new();
        let j = p.junction;
        if !cur.lights && p.lights {
            out.push(
                "every arm has green in turn: nobody on green gives way, and amber then red and amber hold every arm for 5 s between greens"
                    .into(),
            );
        }
        if cur.lights && !p.lights {
            out.push(
                "the signs apply again: Give Way and Stop arms give way to the main road".into(),
            );
        }
        if !p.lights {
            for (a, b) in cur.signs.iter().zip(&p.signs) {
                if a.sign == b.sign {
                    continue;
                }
                let n = self
                    .junctions
                    .live_movements(j)
                    .filter(|m| m.from == b.approach && !p.is_banned(m.id))
                    .count();
                let rule = match b.sign {
                    Sign::None => "go without stopping (they have priority; turning right, they give way to oncoming traffic)",
                    Sign::GiveWay => "give way to traffic on the main road",
                    Sign::Stop => "stop at the line for 3 s, then give way to traffic on the main road",
                };
                out.push(format!(
                    "{n} {} from {}: {rule}",
                    if n == 1 { "turn" } else { "turns" },
                    self.approach_label(b.approach)
                ));
            }
        }
        for m in &p.banned {
            if !cur.is_banned(*m) {
                out.push(format!(
                    "no {}: drivers who would make it go another way",
                    self.movement_words(*m).trim_start_matches("the ")
                ));
            }
        }
        out
    }

    /// People on foot: what changes on each arm, and whether every arm can
    /// still be crossed.
    fn crossing_access_lines(&self, cur: &JunctionPlan, p: &JunctionPlan) -> Vec<String> {
        // (kind, rule, arms): arms under the same rule share one line.
        let mut groups: Vec<(CrossingKind, &str, Vec<String>)> = Vec::new();
        for (a, b) in cur.crossings.iter().zip(&p.crossings) {
            let lights_change = cur.lights != p.lights;
            if a.kind == b.kind && !lights_change {
                continue;
            }
            let leg = self.junctions.crossings[b.crossing.index()].approach;
            let rule = match (b.kind, p.lights) {
                (CrossingKind::Zebra, _) => "people on foot have priority; drivers stop for them",
                (CrossingKind::Signal, true) => {
                    "people press the button and cross on the green man, with every arm on red"
                }
                (CrossingKind::Signal, false) => {
                    "people press the button; traffic stops for the green man"
                }
                (CrossingKind::Unmarked, true) => {
                    "people wait for a gap in traffic with green (no green man)"
                }
                (CrossingKind::Unmarked, false) => {
                    "people wait for a gap; turning traffic gives way to them (Highway Code H2)"
                }
            };
            let arm = self.approach_label(leg);
            match groups.iter_mut().find(|g| g.0 == b.kind && g.1 == rule) {
                Some(g) => g.2.push(arm),
                None => groups.push((b.kind, rule, vec![arm])),
            }
        }
        let mut out: Vec<String> = groups
            .into_iter()
            .map(|(kind, rule, arms)| {
                format!(
                    "{}{} on {}: {rule}",
                    crossing_word(kind),
                    if arms.len() > 1 { "s" } else { "" },
                    crate::eras::and_list(&arms.iter().map(|a| a.as_str()).collect::<Vec<_>>())
                )
            })
            .collect();
        if !out.is_empty() || cur.crossings != p.crossings {
            out.push(format!(
                "every arm can still be crossed on foot ({} of {}; an unmarked crossing is still a lawful one)",
                p.crossings.len(),
                p.signs.len()
            ));
        }
        out
    }

    /// Drives to and from the towns that the change makes longer (homes
    /// with a car), comparing `changed` with this world.
    fn route_lines(&self, changed: &World) -> Vec<String> {
        if self.graph.turn_bans == changed.graph.turn_bans {
            return vec![];
        }
        let Some(gw) = self.gateway_place() else {
            return vec![];
        };
        let Some(g) = crate::transport::kerb_path(&self.graph, self.place(gw).node)
            .map(|k| *k.nodes.last().unwrap())
        else {
            return vec![];
        };
        let mut homes: Vec<PlaceId> = self
            .transport
            .vehicles
            .iter()
            .filter(|v| v.state != VehicleState::Gone)
            .map(|v| self.households[v.owner.index()].home)
            .collect();
        homes.sort();
        homes.dedup();
        let (mut longer, mut shorter, mut extra, mut most) = (0u32, 0u32, 0i64, 0i64);
        for h in homes {
            let Some(k) = crate::transport::kerb_path(&self.graph, self.place(h).node)
                .map(|k| *k.nodes.last().unwrap())
            else {
                continue;
            };
            let len = |w: &World, a: NodeId, b: NodeId| {
                w.graph
                    .route_through_closures(a, b, Mode::Car)
                    .map(|r| r.length_mm)
            };
            for (a, b) in [(k, g), (g, k)] {
                if let (Some(x), Some(y)) = (len(self, a, b), len(changed, a, b)) {
                    if y > x {
                        longer += 1;
                        extra += y - x;
                        most = most.max(y - x);
                    } else if y < x {
                        shorter += 1;
                    }
                }
            }
        }
        let mut out = Vec::new();
        if longer > 0 {
            out.push(format!(
                "{longer} drives to or from the towns (homes with a car) get longer: {} m further on average, {} m at most",
                extra / longer as i64 / 1000,
                most / 1000
            ));
        } else {
            out.push("no drive to or from the towns gets longer".into());
        }
        if shorter > 0 {
            out.push(format!("{shorter} get shorter (a ban lifted)"));
        }
        out
    }

    // ------------------------------------------------------- inspector

    /// The junction panel's editor lines: what needs a look, and what was
    /// seen before and after the last edit.
    pub fn junction_edit_lines(&self, j: JunctionId) -> Vec<String> {
        let mut out = Vec::new();
        for r in self.junction_reviews(j) {
            out.push(format!(
                "Needs a look (since {}): {}",
                ec_sim_core::time::fmt_tick(r.since),
                r.what
            ));
        }
        if let Some(w) = self.watched(j) {
            let span = |a: Tick, b: Tick| {
                let s = b.saturating_sub(a);
                format!("{} min", s / 60)
            };
            if w.edits > 0 {
                out.push(format!("Last edit ({} so far): {}", w.edits, w.last_edit));
            }
            out.push(format!(
                "Seen since {} ({}): {}",
                if w.edits > 0 {
                    "the last edit"
                } else {
                    "watching began"
                },
                span(w.now.from, self.tick),
                w.now.line()
            ));
            match &w.before {
                Some(b) => out.push(format!(
                    "Seen before it ({}): {}",
                    span(b.from, b.to),
                    b.line()
                )),
                None if w.edits > 0 => {
                    let aps = &self.junctions.junctions[j.index()].approaches;
                    let (mut through, mut waited) = (0u64, 0);
                    for a in aps {
                        let s = self.traffic.stats(*a);
                        through += s.through;
                        waited += s.waited;
                    }
                    out.push(format!(
                        "Before the first edit, all told (counted from when the junction was made, so including the time since): {} through, mean wait {}.{} s (tight gaps were not counted then)",
                        through,
                        (waited * 10).checked_div(through).unwrap_or(0) / 10,
                        (waited * 10).checked_div(through).unwrap_or(0) % 10
                    ));
                }
                None => {}
            }
        }
        out
    }

    /// Collisions at or near junction `j`, with their cause and what the
    /// police made of them (T-31 G3: inspect the cause).
    pub fn junction_incident_lines(&self, j: JunctionId) -> Vec<String> {
        let Some(jn) = self.junctions.junctions.get(j.index()) else {
            return vec![];
        };
        let c = self.graph.node(jn.node).pos;
        let near = 25_000i64;
        self.contact
            .incidents
            .iter()
            .filter(|i| (i.pos.x - c.x).abs() <= near && (i.pos.y - c.y).abs() <= near)
            .map(|i| {
                let police = self
                    .police
                    .investigations
                    .iter()
                    .find(|v| v.evidence.iter().any(|e| e.incident == i.id))
                    .map(|v| {
                        if v.decided.is_some() {
                            format!("; police: {} ({})", v.outcome.label(), v.reason)
                        } else {
                            "; police: under investigation".into()
                        }
                    })
                    .unwrap_or_default();
                format!("{}{police}", crate::contact::incident_line(self, i))
            })
            .collect()
    }

    /// Era limits on what a plan newly puts in (a sign, a crossing, the
    /// lights): the definitions to check.
    pub(crate) fn plan_definitions(&self, p: &JunctionPlan) -> Vec<String> {
        let Some(cur) = self.junction_plan(p.junction) else {
            return vec![];
        };
        let mut out = Vec::new();
        for (a, b) in cur.signs.iter().zip(&p.signs) {
            if a.sign != b.sign {
                out.push(
                    match b.sign {
                        Sign::None => "sign.none",
                        Sign::GiveWay => "sign.give_way",
                        Sign::Stop => "sign.stop",
                    }
                    .to_string(),
                );
            }
        }
        for (a, b) in cur.crossings.iter().zip(&p.crossings) {
            if a.kind != b.kind {
                out.push(
                    match b.kind {
                        CrossingKind::Unmarked => "crossing.unmarked",
                        CrossingKind::Zebra => "crossing.zebra",
                        CrossingKind::Signal => "crossing.signal",
                    }
                    .to_string(),
                );
            }
        }
        if p.lights && !cur.lights {
            out.push("junction.lights".into());
        }
        out.sort();
        out.dedup();
        out
    }
}
