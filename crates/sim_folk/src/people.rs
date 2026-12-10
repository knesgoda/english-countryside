//! Residents, households, jobs and trips.

use ec_sim_core::ids::*;
use ec_sim_core::Route;
use ec_sim_core::{persist_struct, persist_unit_enum, Dec, DecodeError, Enc, Persist, Tick};

// ---------------------------------------------------------------- folk

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Household {
    pub id: HouseholdId,
    pub name: String,
    pub home: PlaceId,
    pub members: Vec<ResidentId>,
    pub cash_p: i64,
    pub pantry_units: i64,
}
persist_struct!(Household {
    id,
    name,
    home,
    members,
    cash_p,
    pantry_units
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Job {
    pub id: JobId,
    pub place: PlaceId,
    pub title: String,
    pub holder: Option<ResidentId>,
    pub start_tod: Tick,
    pub end_tod: Tick,
}
persist_struct!(Job {
    id,
    place,
    title,
    holder,
    start_tod,
    end_tod
});

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Home,
    Work,
    Shopping,
    School,
    Leisure,
}
persist_unit_enum!(Purpose { Home = 0, Work = 1, Shopping = 2, School = 3, Leisure = 4 });

impl Purpose {
    pub fn label(self) -> &'static str {
        match self {
            Purpose::Home => "going home",
            Purpose::Work => "going to work",
            Purpose::Shopping => "going shopping",
            Purpose::School => "going to school",
            Purpose::Leisure => "going out",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Activity {
    /// Earliest departure tick.
    pub depart_at: Tick,
    pub dest: PlaceId,
    pub purpose: Purpose,
}
persist_struct!(Activity {
    depart_at,
    dest,
    purpose
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Trip {
    pub from: PlaceId,
    pub to: PlaceId,
    pub route: Route,
    pub depart: Tick,
    pub arrive: Tick,
    pub purpose: Purpose,
}
persist_struct!(Trip {
    from,
    to,
    route,
    depart,
    arrive,
    purpose
});

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ResState {
    At(PlaceId),
    Walking(Trip),
    /// Working with a cart; position follows the cart. `from` is where they left.
    WithCart {
        cart: CartId,
        from: PlaceId,
    },
}

impl Persist for ResState {
    fn save(&self, e: &mut Enc) {
        match self {
            ResState::At(p) => {
                e.tag("at");
                e.put(p)
            }
            ResState::Walking(t) => {
                e.tag("walk");
                e.put(t)
            }
            ResState::WithCart { cart, from } => {
                e.tag("cart");
                e.put(cart);
                e.put(from)
            }
        }
    }
    fn load(d: &mut Dec) -> Result<Self, DecodeError> {
        Ok(match d.tag()? {
            "at" => ResState::At(d.get()?),
            "walk" => ResState::Walking(d.get()?),
            "cart" => ResState::WithCart {
                cart: d.get()?,
                from: d.get()?,
            },
            t => return Err(DecodeError(format!("bad resident state `{t}`"))),
        })
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Resident {
    pub id: ResidentId,
    pub name: String,
    pub age: u32,
    pub household: HouseholdId,
    pub home: PlaceId,
    pub job: Option<JobId>,
    pub state: ResState,
    pub plan: Vec<Activity>,
    pub plan_day: u64,
    pub plan_idx: u32,
    /// Incremented on every departure so stale arrival events are ignored.
    pub trip_seq: u64,
    pub last_note: String,
}
persist_struct!(Resident {
    id,
    name,
    age,
    household,
    home,
    job,
    state,
    plan,
    plan_day,
    plan_idx,
    trip_seq,
    last_note
});
