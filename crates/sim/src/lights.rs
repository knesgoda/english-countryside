//! Traffic lights at a junction (SYS-10 part 2b, T-30 G2).
//!
//! Each approach has green in turn (split phasing), so no two approaches
//! ever have green together and nobody on green has to give way. The lights
//! change for traffic that is waiting, as UK vehicle-actuated signals do:
//!
//! - green lasts at least `MIN_GREEN`; it ends early when nobody else is
//!   using it and someone is waiting elsewhere, and after `MAX_GREEN` when
//!   others are waiting;
//! - then amber (`AMBER`) for the approach losing green, and red and amber
//!   (`RED_AMBER`) for the next approach with traffic, while everyone else
//!   has red: nobody may enter for those five seconds, which clears the
//!   junction;
//! - with nobody waiting anywhere else the lights rest on green.
//!
//! Vehicles go only on green (amber means stop). A vehicle waiting at red is
//! woken when its approach turns green; the queue then follows through at
//! the usual headway until the lights change again.

use crate::model::*;
use crate::traffic::GAP;
use crate::world::{Event, World};
use ec_sim_core::ids::*;
use ec_sim_core::Tick;

/// Shortest green, once given (default plan).
pub const MIN_GREEN: Tick = 7;
/// Longest green while others are waiting (default plan).
pub const MAX_GREEN: Tick = 30;
/// Limits on a plan the player sets.
pub const PLAN_MIN: Tick = 5;
pub const PLAN_MAX: Tick = 120;
/// Amber for the approach losing green.
pub const AMBER: Tick = 3;
/// Red and amber for the approach about to get green.
pub const RED_AMBER: Tick = 2;
/// The green man at a junction's signal crossings (every approach red),
/// then time for those already crossing to finish.
pub const WALK_GREEN: Tick = 7;
pub const WALK_CLEAR: Tick = 5;

impl World {
    pub(crate) fn cmd_set_lights(&mut self, j: JunctionId, on: bool) -> Result<String, String> {
        let jn = self
            .junctions
            .junctions
            .get(j.index())
            .filter(|x| !x.removed)
            .ok_or_else(|| format!("{j} is not a junction"))?;
        let order = jn.approaches.clone();
        if !on {
            if self.traffic.lights(j).is_none() {
                return Err(format!("{j} has no traffic lights"));
            }
            self.lights_off(j);
            return Ok(format!(
                "traffic lights at {j} switched off; the signs apply"
            ));
        }
        if self.traffic.lights(j).is_some() {
            return Err(format!("{j} already has traffic lights"));
        }
        let l = Lights {
            junction: j,
            order,
            phase: 0,
            state: LightState::RedAmber,
            since: self.tick,
            step: 0,
            pending: false,
            greens: 0,
            min_green: MIN_GREEN,
            max_green: MAX_GREEN,
        };
        let i = self
            .traffic
            .lights
            .binary_search_by_key(&j, |x| x.junction)
            .unwrap_err();
        self.traffic.lights.insert(i, l);
        self.lights_step_at(j, self.tick + RED_AMBER);
        // Anyone waiting now looks at the lights instead of the signs.
        self.wake_heads(j);
        Ok(format!("traffic lights at {j}"))
    }

    /// Change the signal plan. It applies from the lights' next decision;
    /// whoever is crossing or waiting carries on under the same rules.
    pub(crate) fn cmd_set_plan(
        &mut self,
        j: JunctionId,
        min: Tick,
        max: Tick,
    ) -> Result<String, String> {
        if self.traffic.lights(j).is_none() {
            return Err(format!("{j} has no traffic lights"));
        }
        if !(PLAN_MIN..=PLAN_MAX).contains(&min) || !(PLAN_MIN..=PLAN_MAX).contains(&max) {
            return Err(format!(
                "green times must be {PLAN_MIN} to {PLAN_MAX} seconds"
            ));
        }
        if max < min {
            return Err("the longest green cannot be shorter than the shortest".into());
        }
        let l = self.traffic.lights_mut(j).unwrap();
        l.min_green = min;
        l.max_green = max;
        // Resting or not, look again now under the new plan.
        if l.state == LightState::Green {
            self.lights_step_at(j, self.tick);
        }
        Ok(format!("signal plan at {j}: green {min} to {max} seconds"))
    }

    /// Take the lights away (the signs apply again).
    pub(crate) fn lights_off(&mut self, j: JunctionId) {
        if let Ok(i) = self.traffic.lights.binary_search_by_key(&j, |x| x.junction) {
            self.traffic.lights.remove(i);
            self.wake_heads(j);
        }
    }

    /// The head of every queue at `j` tries again next second.
    pub(crate) fn wake_heads(&mut self, j: JunctionId) {
        let heads: Vec<MoverId> = self
            .traffic
            .at(j)
            .map(|t| {
                t.queues
                    .iter()
                    .filter_map(|q| q.waiting.first().copied())
                    .collect()
            })
            .unwrap_or_default();
        for h in heads {
            self.traffic_step_at(h, self.tick + 1);
        }
    }

    fn lights_step_at(&mut self, j: JunctionId, t: Tick) {
        let Some(l) = self.traffic.lights_mut(j) else {
            return;
        };
        l.step += 1;
        l.pending = true;
        let step = l.step;
        self.schedule(t, Event::LightsStep { junction: j, step });
    }

    /// A vehicle is waiting at red: make sure the lights will change.
    pub(crate) fn lights_demand(&mut self, j: JunctionId) {
        if self.traffic.lights(j).is_some_and(|l| !l.pending) {
            self.lights_step_at(j, self.tick);
        }
    }

    /// What approach `a` at `j` shows, if `j` has lights.
    pub fn aspect(&self, j: JunctionId, a: ApproachId) -> Option<Aspect> {
        self.traffic.lights(j).map(|l| l.aspect(a))
    }

    /// Does approach `a` at `j` have traffic waiting or about to arrive?
    fn has_demand(&self, j: JunctionId, a: ApproachId) -> bool {
        let now = self.tick;
        self.traffic.at(j).is_some_and(|t| {
            !t.queue(a).is_empty() || t.coming.iter().any(|c| c.approach == a && c.at < now + GAP)
        })
    }

    /// The next approach after the current one, in turn, with traffic.
    fn next_with_demand(&self, l: &Lights) -> Option<u32> {
        let n = l.order.len() as u32;
        (1..n)
            .map(|k| (l.phase + k) % n)
            .find(|i| self.has_demand(l.junction, l.order[*i as usize]))
    }

    pub(crate) fn on_lights_step(&mut self, j: JunctionId, step: u64) {
        let now = self.tick;
        let Some(l) = self.traffic.lights(j).cloned() else {
            return;
        };
        if l.step != step {
            return;
        }
        self.traffic.lights_mut(j).unwrap().pending = false;
        match l.state {
            LightState::Green => {
                if self.next_with_demand(&l).is_none() && !self.ped_demand(j) {
                    return; // rest on green
                }
                let on = now - l.since;
                if on < l.min_green {
                    self.lights_step_at(j, l.since + l.min_green);
                } else if on >= l.max_green || !self.has_demand(j, l.current()) {
                    let x = self.traffic.lights_mut(j).unwrap();
                    x.state = LightState::Amber;
                    x.since = now;
                    self.lights_step_at(j, now + AMBER);
                } else {
                    self.lights_step_at(j, now + 1);
                }
            }
            LightState::Amber if self.ped_demand(j) => {
                // People are waiting at a signal crossing: the green man,
                // with every approach on red.
                let x = self.traffic.lights_mut(j).unwrap();
                x.state = LightState::Walk;
                x.since = now;
                self.lights_step_at(j, now + WALK_GREEN);
                self.walk_stage_started(j);
            }
            LightState::Walk => {
                let x = self.traffic.lights_mut(j).unwrap();
                x.state = LightState::Clear;
                x.since = now;
                self.lights_step_at(j, now + WALK_CLEAR);
            }
            LightState::Amber | LightState::Clear => {
                let n = l.order.len() as u32;
                let next = self.next_with_demand(&l).unwrap_or((l.phase + 1) % n);
                let x = self.traffic.lights_mut(j).unwrap();
                x.phase = next;
                x.state = LightState::RedAmber;
                x.since = now;
                self.lights_step_at(j, now + RED_AMBER);
            }
            LightState::RedAmber => {
                let x = self.traffic.lights_mut(j).unwrap();
                x.state = LightState::Green;
                x.since = now;
                x.greens += 1;
                let a = x.current();
                if let Some(h) = self.traffic.at(j).and_then(|t| t.queue(a).first().copied()) {
                    self.traffic_step_at(h, now);
                }
                let min = self.traffic.lights(j).unwrap().min_green;
                self.lights_step_at(j, now + min);
            }
        }
    }

    /// The junction's approaches changed: the lights start again from the
    /// first approach (after red and amber), or go if the junction has.
    pub(crate) fn lights_network_changed(&mut self) {
        let js: Vec<JunctionId> = self.traffic.lights.iter().map(|l| l.junction).collect();
        for j in js {
            let live = self
                .junctions
                .junctions
                .get(j.index())
                .filter(|x| !x.removed)
                .map(|x| x.approaches.clone());
            match live {
                None => {
                    let i = self
                        .traffic
                        .lights
                        .binary_search_by_key(&j, |x| x.junction)
                        .unwrap();
                    self.traffic.lights.remove(i);
                }
                Some(order) => {
                    let now = self.tick;
                    let l = self.traffic.lights_mut(j).unwrap();
                    if l.order != order {
                        l.order = order;
                        l.phase = 0;
                        l.state = LightState::RedAmber;
                        l.since = now;
                        self.lights_step_at(j, now + RED_AMBER);
                    }
                }
            }
        }
    }

    /// The panel line for a junction with lights.
    pub fn lights_line(&self, j: JunctionId) -> Option<String> {
        let l = self.traffic.lights(j)?;
        let a = l.current();
        let what = match l.state {
            LightState::Green => "green",
            LightState::Amber => "amber",
            LightState::RedAmber => "red and amber",
            LightState::Walk => {
                return Some(format!(
                    "  Traffic lights: red everywhere, green man at the signal crossings ({}s); green {} to {}s; {} greens so far",
                    self.tick.saturating_sub(l.since),
                    l.min_green,
                    l.max_green,
                    l.greens
                ))
            }
            LightState::Clear => {
                return Some(format!(
                    "  Traffic lights: red everywhere while people finish crossing ({}s); green {} to {}s; {} greens so far",
                    self.tick.saturating_sub(l.since),
                    l.min_green,
                    l.max_green,
                    l.greens
                ))
            }
        };
        Some(format!(
            "  Traffic lights: {what} for {} ({}s); green {} to {}s; {} greens so far",
            self.approach_label(a),
            self.tick.saturating_sub(l.since),
            l.min_green,
            l.max_green,
            l.greens
        ))
    }
}
