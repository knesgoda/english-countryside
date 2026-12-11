//! Household dogs (SYS-08 basic animals; their bodies are SYS-27).
//!
//! Some households that move in bring a dog (one in four, on the dog's own
//! seeded stream, so nothing else in the world changes because of it). A
//! dog lives at its household's home. When one of the grown-ups walks out
//! from home for the pub or to visit family, the dog goes with them on a
//! lead and comes home with them. A dog leaves the village with the last of
//! its household.

use crate::model::*;
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::rng::SimRng;
use ec_sim_core::{PosMm, Tick};
use std::collections::BTreeMap;

/// One household in this many that move in bring a dog (percent).
pub const DOG_CHANCE: u64 = 25;

const DOG_NAMES: [&str; 24] = [
    "Biscuit", "Bramble", "Toby", "Meg", "Bess", "Rex", "Skip", "Fly", "Moss", "Nell", "Patch",
    "Scamp", "Barney", "Tess", "Jasper", "Poppy", "Rufus", "Bonnie", "Dougal", "Hattie", "Pip",
    "Ziggy", "Monty", "Willow",
];

impl World {
    /// The dogs of household `h` (gone ones included), from a transient
    /// index rebuilt after a dog joins.
    fn dogs_of(&self, h: HouseholdId) -> &[DogId] {
        let idx = self.dog_index.get_or_init(|| {
            let mut m: BTreeMap<HouseholdId, Vec<DogId>> = BTreeMap::new();
            for d in &self.dogs {
                m.entry(d.household).or_default().push(d.id);
            }
            std::sync::Arc::new(m)
        });
        idx.get(&h).map(|v| v.as_slice()).unwrap_or(&[])
    }

    /// The dog out with `rid`, if any. A dog only goes out with someone of
    /// its own household (an invariant), so only theirs are looked at.
    pub fn dog_with(&self, rid: ResidentId) -> Option<DogId> {
        if self.dogs.is_empty() {
            return None;
        }
        let h = self.resident(rid).household;
        self.dogs_of(h).iter().copied().find(|d| {
            let d = &self.dogs[d.index()];
            !d.gone && d.with == Some(rid)
        })
    }

    /// A dog of `h` at home (not out, and not at the vet or on its way
    /// there or back after a collision).
    pub fn dog_at_home(&self, h: HouseholdId) -> Option<DogId> {
        self.dogs_of(h).iter().copied().find(|d| {
            let dog = &self.dogs[d.index()];
            !dog.gone && dog.with.is_none() && !self.dog_away(*d)
        })
    }

    /// A household moving in may bring a dog (worlds with the lifecycle).
    pub(crate) fn maybe_dog(&mut self, h: HouseholdId) {
        if !self.life.enabled {
            return;
        }
        let mut rng = SimRng::stream(self.seed, "dog", h.0 as u64);
        if rng.chance(DOG_CHANCE) {
            let name = DOG_NAMES[rng.below(DOG_NAMES.len() as u64) as usize];
            self.give_dog(h, name);
        }
    }

    /// Test and fixture hook: household `h` gets a dog called `name`.
    #[doc(hidden)]
    pub fn give_dog(&mut self, h: HouseholdId, name: &str) -> DogId {
        let id = DogId(self.dogs.len() as u32);
        self.dog_index = Default::default();
        self.dogs.push(Dog {
            id,
            name: name.to_string(),
            household: h,
            with: None,
            gone: false,
        });
        id
    }

    /// `rid` sets off walking from `from`: the dog comes if this is a walk
    /// out from home to the pub or family.
    pub(crate) fn dog_comes(&mut self, rid: ResidentId, from: PlaceId, purpose: Purpose) {
        if self.dogs.is_empty() || !matches!(purpose, Purpose::Leisure | Purpose::Visit) {
            return;
        }
        let r = self.resident(rid);
        let h = r.household;
        if !is_adult(r.age) || self.households[h.index()].home != from {
            return;
        }
        if let Some(d) = self.dog_at_home(h) {
            self.dogs[d.index()].with = Some(rid);
        }
    }

    /// `rid` has arrived at `at`: home again, the dog stays in.
    pub(crate) fn dog_arrives(&mut self, rid: ResidentId, at: PlaceId) {
        if self.dogs.is_empty() {
            return;
        }
        let h = self.resident(rid).household;
        if self.households[h.index()].home != at {
            return;
        }
        if let Some(d) = self.dog_with(rid) {
            self.dogs[d.index()].with = None;
        }
    }

    /// `rid` has died or left the village: a dog with them is at home, and
    /// a household with nobody left takes its dog with it.
    pub(crate) fn dogs_person_gone(&mut self, rid: ResidentId) {
        if self.dogs.is_empty() {
            return;
        }
        let h = self.resident(rid).household;
        let empty = self.households[h.index()]
            .members
            .iter()
            .all(|m| *m == rid || self.resident(*m).state == ResState::Gone);
        for d in &mut self.dogs {
            if d.with == Some(rid) {
                d.with = None;
            }
            if d.household == h && empty {
                d.gone = true;
            }
        }
    }

    /// Where dog `d` is at `t` (None once gone).
    pub fn dog_pos_at(&self, d: DogId, t: Tick) -> Option<PosMm> {
        self.actor_body_at(Actor::Dog(d), t)
    }

    /// "Bess (DOG-0001), the Ford household's dog: out with Pat Ford".
    pub fn dog_line(&self, d: DogId) -> String {
        let dog = &self.dogs[d.index()];
        let hh = &self.households[dog.household.index()].name;
        let care = self.care_line(Actor::Dog(d));
        let doing = if let Some(c) =
            care.filter(|_| dog.gone || self.dog_away(d) || self.is_down(Actor::Dog(d)))
        {
            c
        } else if dog.gone {
            "left the village".to_string()
        } else {
            match dog.with {
                Some(r) => format!("out with {}", self.resident(r).name),
                None => "at home".to_string(),
            }
        };
        format!("{} ({}), {}'s dog: {}", dog.name, dog.id, hh, doing)
    }
}
