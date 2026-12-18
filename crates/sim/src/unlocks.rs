//! Custom unlock settings (register L1: GP-092; Section 92).
//!
//! PRD: "Choose immediate content unlock or progression; distinguish
//! fictional creative override from historical authenticity."
//!
//! Two separate questions, kept separate:
//!
//! - **When content opens up (unlocks).** `SetUnlocks` (journal tag
//!   "unlocks") chooses everything at once (`Immediate`, the default: every
//!   world before this section plays as it did) or `Progression`: the
//!   village opens things up as it grows, by the most residents it has had
//!   (a tier once reached stays open, however the village shrinks). The
//!   tiers are in `TIERS`; anything in none of them (content packs' own
//!   buildings among them) is open from the start. Switching back to
//!   everything at once is always allowed, and says so: it is the player's
//!   choice, not the village's growth.
//! - **Whether it is history (authenticity).** The calendar's era modes
//!   (Section 70) already decide what existed in a year. In relaxed
//!   (creative) mode anything can be built in any year; each thing built
//!   before its time is now recorded as a fictional choice (what, when,
//!   the year it was built in and the year it really began), so the village
//!   can say plainly whether it is historically authentic or has fictional
//!   choices, and which. Nothing is refused for it: creative is
//!   first-class.

use crate::eras::{command_definition, era_tag, EraMode};
use crate::world::{Command, World};
use ec_sim_core::time::day_of;
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Tick};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum UnlockMode {
    /// Everything at once (the default).
    #[default]
    Immediate,
    /// Opened up as the village grows.
    Progression,
}
persist_unit_enum!(UnlockMode {
    Immediate = 0,
    Progression = 1
});

impl UnlockMode {
    pub fn label(self) -> &'static str {
        match self {
            UnlockMode::Immediate => "everything at once",
            UnlockMode::Progression => "as the village grows",
        }
    }
}

/// One step of progression: its name, the residents it needs (the most
/// the village has had) and what it opens.
pub struct Tier {
    pub name: &'static str,
    pub residents: u32,
    pub opens: &'static [&'static str],
}

/// The tiers in order. A hamlet starts with homes, a shop, a pub, a
/// workshop, the farm, its streets and paths, signs and flood works; the
/// rest comes with people, roughly as English settlements gain them.
pub const TIERS: [Tier; 3] = [
    Tier {
        name: "village",
        residents: 50,
        opens: &[
            "ec.school",
            "ec.church",
            "ec.surgery",
            "ec.bus_stop",
            "ec.shop_with_flats",
            "crossing.zebra",
            "service.gritting",
            "service.gp",
        ],
    },
    Tier {
        name: "large village",
        residents: 150,
        opens: &[
            "ec.fire_station",
            "ec.flats_block",
            "junction.lights",
            "crossing.signal",
        ],
    },
    Tier {
        name: "town",
        residents: 400,
        opens: &["ec.station", "ec.tram_stop", "ec.metro_station"],
    },
];

/// The tier that opens `id` (none: open from the start).
pub fn tier_of(id: &str) -> Option<&'static Tier> {
    TIERS.iter().find(|t| t.opens.contains(&id))
}

/// Something built before its time as a creative choice (relaxed era
/// mode).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fiction {
    pub tick: Tick,
    /// The definition built.
    pub def: String,
    /// The calendar year it was built in, and the year it really began.
    pub year: u32,
    pub from_year: u32,
}
persist_struct!(Fiction {
    tick,
    def,
    year,
    from_year
});

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Unlocks {
    pub mode: UnlockMode,
    /// The most residents the village has had, as of its last command.
    pub peak: u32,
    pub fictions: Vec<Fiction>,
}
persist_struct!(Unlocks {
    mode,
    peak,
    fictions
});

pub(crate) fn wanted(w: &World) -> bool {
    w.unlocks != Unlocks::default()
}

pub(crate) fn save_chunk(w: &World) -> String {
    let mut e = Enc::new();
    e.put(&w.unlocks);
    e.nl();
    e.finish()
}

pub(crate) fn load_chunk(s: &str) -> Result<Unlocks, DecodeError> {
    let u: Unlocks = Dec::new(s).get()?;
    if u.fictions.windows(2).any(|f| f[0].tick > f[1].tick) {
        return Err(DecodeError("fictional choices out of order".into()));
    }
    Ok(u)
}

impl World {
    /// The most residents the village has had (now included).
    pub fn unlock_peak(&self) -> u32 {
        self.unlocks.peak.max(self.population() as u32)
    }

    /// Whether `id` is open now under the unlock setting (always, all at
    /// once).
    pub fn unlocked(&self, id: &str) -> Result<(), String> {
        if self.unlocks.mode == UnlockMode::Immediate {
            return Ok(());
        }
        let id = crate::looks::base_def(id);
        match tier_of(id) {
            Some(t) if self.unlock_peak() < t.residents => Err(format!(
                "{}: opens when the village reaches {} residents (a {}); it has had {} at most. Alt+F1: everything at once",
                era_tag(id).map_or(id.to_string(), |e| e.name.to_string()),
                t.residents,
                t.name,
                self.unlock_peak()
            )),
            _ => Ok(()),
        }
    }

    /// What a command builds or switches on, asked before it runs: a
    /// junction plan's new signs, crossings and lights (review: the
    /// editor), a replacement's building, or the command's own definition.
    pub(crate) fn unlock_defs(&self, c: &Command) -> Vec<String> {
        match c {
            Command::EditJunction { plan } => self.plan_definitions(plan),
            Command::ReplaceBuildings { to, .. } => {
                vec![crate::looks::base_def(to).to_string()]
            }
            c => command_definition(c).into_iter().collect(),
        }
    }

    /// Why a command is not open yet, if it is not.
    pub(crate) fn unlock_refusal(&self, c: &Command) -> Option<String> {
        if self.unlocks.mode == UnlockMode::Immediate {
            return None;
        }
        self.unlock_defs(c)
            .iter()
            .find_map(|id| self.unlocked(id).err())
    }

    /// After a command has run (`defs` as `unlock_defs` gave them before):
    /// the peak kept up, and anything it built before its time in relaxed
    /// mode recorded as a fictional choice.
    pub(crate) fn unlocks_after(&mut self, defs: Vec<String>) {
        let pop = self.population() as u32;
        if self.unlocks.mode == UnlockMode::Progression && pop > self.unlocks.peak {
            self.unlocks.peak = pop;
        }
        if self.calendar.mode != EraMode::Relaxed {
            return;
        }
        let Some(year) = self.calendar_year() else {
            return;
        };
        for id in defs {
            let from = match self.packs.def(&id) {
                Some(p) => p.def.from_year,
                None => match era_tag(&id) {
                    Some(t) => t.from,
                    None => continue,
                },
            };
            if from > year {
                self.unlocks.fictions.push(Fiction {
                    tick: self.tick,
                    def: id,
                    year,
                    from_year: from,
                });
            }
        }
    }

    pub(crate) fn cmd_set_unlocks(&mut self, mode: UnlockMode) -> Result<String, String> {
        if self.unlocks.mode == mode {
            return Err(format!("Unlocks are already {}", mode.label()));
        }
        self.unlocks.mode = mode;
        Ok(match mode {
            UnlockMode::Immediate => {
                "Unlocks: everything at once (your choice, not the village's growth)".into()
            }
            UnlockMode::Progression => {
                self.unlocks.peak = self.unlocks.peak.max(self.population() as u32);
                let open = TIERS
                    .iter()
                    .filter(|t| self.unlock_peak() >= t.residents)
                    .count();
                format!(
                    "Unlocks: as the village grows ({open} of {} steps open with {} residents at most; what is already built stays)",
                    TIERS.len(),
                    self.unlock_peak()
                )
            }
        })
    }

    /// Whether the village is historically authentic: none (no calendar),
    /// or the fictional choices made in it.
    pub fn fictional_choices(&self) -> Option<&[Fiction]> {
        self.calendar.on.then_some(self.unlocks.fictions.as_slice())
    }

    /// The panel's lines.
    pub fn unlock_lines(&self) -> Vec<String> {
        let mut out = Vec::new();
        match self.unlocks.mode {
            UnlockMode::Immediate => {
                out.push("Unlocks: everything at once (Alt+F1: as the village grows)".into())
            }
            UnlockMode::Progression => {
                let peak = self.unlock_peak();
                let reached = TIERS.iter().rev().find(|t| peak >= t.residents);
                let next = TIERS.iter().find(|t| peak < t.residents);
                out.push(format!(
                    "Unlocks: as the village grows: a {} ({peak} residents at most){}",
                    reached.map_or("hamlet", |t| t.name),
                    next.map_or(String::new(), |t| format!(
                        "; at {} a {}: {}",
                        t.residents,
                        t.name,
                        t.opens
                            .iter()
                            .map(|id| era_tag(id).map_or(*id, |e| e.name))
                            .collect::<Vec<_>>()
                            .join(", ")
                    ))
                ));
            }
        }
        if let Some(f) = self.fictional_choices() {
            if f.is_empty() {
                out.push(match self.calendar.mode {
                    EraMode::Relaxed => "Authenticity: historical so far (relaxed mode: anything built before its time is noted as fiction)".into(),
                    _ => "Authenticity: historical (everything built in its time)".into(),
                });
            } else {
                let last = &f[f.len() - 1];
                out.push(format!(
                    "Authenticity: {} fictional choice{} (built before their time); latest {} in {} (not until {}), day {}",
                    f.len(),
                    if f.len() == 1 { "" } else { "s" },
                    era_tag(&last.def).map_or(last.def.clone(), |e| e.name.to_string()),
                    last.year,
                    last.from_year,
                    day_of(last.tick)
                ));
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_step_opens_known_things_once() {
        let mut seen = std::collections::BTreeSet::new();
        for t in TIERS.iter() {
            for id in t.opens {
                assert!(era_tag(id).is_some(), "{id} has no era metadata");
                assert!(seen.insert(*id), "{id} in two steps");
            }
        }
        assert!(TIERS.windows(2).all(|p| p[0].residents < p[1].residents));
        assert_eq!(tier_of("ec.school").map(|t| t.residents), Some(50));
        assert!(tier_of("ec.cottage").is_none());
    }

    #[test]
    fn a_mirrored_building_is_asked_as_itself() {
        let mut w = crate::redevelop_report::street_world();
        w.unlocks.mode = UnlockMode::Progression;
        let m = format!("ec.school{}", crate::looks::MIRRORED);
        assert!(w.unlocked(&m).is_err());
        w.unlocks.peak = 50;
        assert!(w.unlocked(&m).is_ok());
    }

    fn relaxed_1940() -> World {
        let mut w = crate::eras_report::village_world(Some((2026, EraMode::Relaxed)));
        w.calendar.start_year = 1940;
        w
    }

    #[test]
    fn a_zebra_or_lights_from_the_junction_editor_wait_and_are_noted() {
        // Review: EditJunction plans passed the unlock check and were not
        // noted as fiction.
        let mut w = relaxed_1940();
        // A junction with a crossing.
        let j = w
            .junctions
            .crossings
            .iter()
            .find(|x| !x.removed)
            .map(|x| x.junction)
            .unwrap();
        let mut plan = w.junction_plan(j).unwrap();
        plan.lights = true;
        w.unlocks.mode = UnlockMode::Progression;
        let c = Command::EditJunction { plan: plan.clone() };
        assert!(w.unlock_refusal(&c).is_some_and(|e| e.contains("150")));
        w.unlocks.mode = UnlockMode::Immediate;
        // A zebra (1951) through the editor, in 1940: noted.
        let mut plan = w.junction_plan(j).unwrap();
        let x = plan
            .crossings
            .iter_mut()
            .next()
            .expect("a crossing at the junction");
        x.kind = ec_sim_geography::junction::CrossingKind::Zebra;
        w.submit(Command::EditJunction { plan }).unwrap();
        let f = w.fictional_choices().unwrap();
        assert_eq!(f.len(), 1, "{f:?}");
        assert_eq!(f[0].def, "crossing.zebra");
    }

    #[test]
    fn replacing_with_a_building_not_yet_open_waits() {
        // Review: ReplaceBuildings checked the era but not the unlocks.
        let mut w = crate::redevelop_report::street_world();
        w.unlocks.mode = UnlockMode::Progression;
        let p = ec_sim_core::PosMm::new(0, 0, 0);
        let c = Command::ReplaceBuildings {
            from: "ec.cottage".into(),
            to: "ec.school".into(),
            a: p,
            b: p,
        };
        assert!(w.unlock_refusal(&c).is_some_and(|e| e.contains("50")));
    }

    #[test]
    fn an_older_save_without_the_notes_still_rebuilds_from_its_journal() {
        // Review: replaying an older relaxed-calendar save now notes its
        // fictions, and the rebuild compared every part.
        let mut w = crate::eras_report::village_world(Some((1995, EraMode::Relaxed)));
        // Flood guards (2003) on the first home that takes them, in 1995.
        let fitted = (0..w.buildings.len() as u32).any(|b| {
            w.submit(Command::FitFloodGuards {
                building: ec_sim_core::ids::BuildingId(b),
            })
            .is_ok()
        });
        assert!(fitted);
        assert_eq!(w.unlocks.fictions.len(), 1);
        // As a build before Section 92 saved it.
        let mut old = w.clone();
        old.unlocks = Unlocks::default();
        let text = crate::savefile::file_text(&old, "old", 1);
        let damaged = crate::recovery_report::damage_part(&text, "logistics");
        let back = crate::savefile::rebuild(&damaged);
        assert!(back.is_ok(), "{:?}", back.err());
    }

    #[test]
    fn a_damaged_chunk_is_refused() {
        let mut w = crate::redevelop_report::street_world();
        for t in [5, 3] {
            w.unlocks.fictions.push(Fiction {
                tick: t,
                def: "crossing.zebra".into(),
                year: 1940,
                from_year: 1951,
            });
        }
        assert!(load_chunk(&save_chunk(&w)).is_err());
        w.unlocks.fictions.reverse();
        assert_eq!(load_chunk(&save_chunk(&w)).unwrap(), w.unlocks);
    }
}
