//! T-11 first-session playtest (G1). Both presets start from the same
//! hamlet, built from a blank map with the ordinary commands: a village street
//! off the county road, cottages, a pub, a school, a joiner's workshop and a
//! carrier's yard, and the households who live and work there. There is no
//! shop. The player lays out a short high street and places the village
//! shop with its flat above.
//!
//! - Creative: a peaceful start. Nothing goes wrong on its own.
//! - Management: the first time a crate for the player's shop sets off from
//!   the county road on the carrier's handcart, the water board digs up a
//!   street the cart needs (a journaled `ScheduleWorks`). The cart stops
//!   where it is with the crate on board and the reason; the player finds
//!   the cause in the inspector and builds a way round.
//!
//! `Session` watches the live world and records what the PRD asks the
//! facilitator to record (T-11): when the player first placed something and
//! first saw it used, the cause the game showed, the change they made, and
//! the trip and stock change that followed. The game adds what only it can
//! see (which panels the player read, who they followed).

use crate::geo::{EdgeKind, Mode};
use crate::model::*;
use crate::settlement::{KinSpec, MemberSpec};
use crate::world::{command_label, Command, World};
use ec_sim_core::ids::*;
use ec_sim_core::time::{at, fmt_tick};
use ec_sim_core::{PosMm, Tick};

pub const PLAYTEST_SEED: u64 = 0xEC00_0011_0001;
pub const PLAYTEST_NAME: &str = "t11-first-session";
pub const PLAYTEST_VERSION: u32 = 1;
/// Monday 17:00: the hamlet is coming home from work.
pub const SESSION_START: (u64, u64, u64) = (1, 17, 0);
pub const WORKS_LABEL: &str = "Water main repair";
/// Long enough that waiting it out costs the shop most of a day.
pub const WORKS_MINUTES: u32 = 8 * 60;
/// The same limit as the builder's newcomers key.
pub const MAX_HOUSEHOLDS: u32 = 500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Preset {
    Creative,
    Management,
}

impl Preset {
    pub fn label(self) -> &'static str {
        match self {
            Preset::Creative => "Creative",
            Preset::Management => "Management",
        }
    }
    pub fn parse(s: &str) -> Option<Preset> {
        match s.to_ascii_lowercase().as_str() {
            "creative" => Some(Preset::Creative),
            "management" => Some(Preset::Management),
            _ => None,
        }
    }
    /// The session's task, as the facilitator reads it out (PRD 2,
    /// First-session playtest).
    pub fn task(self) -> &'static str {
        match self {
            Preset::Creative => {
                "Lay out a short high street, place the village shop and adjust it until you like it, look at both the shop and the flat above it, and follow someone using your street. There is no hurry: keep the place as small as you like."
            }
            Preset::Management => {
                "Lay out a short high street, place the village shop, and follow a resident's journey and the shop's first delivery. If something goes wrong, find out why and put it right."
            }
        }
    }

    /// The task at a gate: at G3 the player also saves and opens the save
    /// again (T-11 G3).
    pub fn task_at(self, gate: &str) -> String {
        if gate == "G3" {
            format!(
                "{} When you are done, save the game (F5) and open your save again (F9).",
                self.task()
            )
        } else {
            self.task().to_string()
        }
    }
}

/// What existed before the player touched anything: everything at or past
/// these counts is the player's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Baseline {
    pub roads: usize,
    pub edges: usize,
    pub buildings: usize,
    pub journal: usize,
}

impl Baseline {
    /// A section of a road the player drew. Joining a new street to the
    /// middle of an old one splits the old section into new edges that keep
    /// the old road, so ownership goes by road, not by edge age.
    pub fn is_players(&self, w: &World, e: EdgeId) -> bool {
        w.graph
            .edge(e)
            .road
            .is_some_and(|r| r.index() >= self.roads)
    }

    pub fn of(w: &World) -> Baseline {
        Baseline {
            roads: w.roads.len(),
            edges: w.graph.edges.len(),
            buildings: w.buildings.len(),
            journal: w.journal.len(),
        }
    }
}

fn m(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

fn submit(w: &mut World, c: Command) {
    let label = command_label(&c);
    w.submit(c)
        .unwrap_or_else(|e| panic!("T-11 hamlet: {label}: {e}"));
}

fn street(w: &mut World, a: (i64, i64), b: (i64, i64)) {
    submit(
        w,
        Command::BuildRoad {
            a: m(a.0, a.1),
            b: m(b.0, b.1),
            kind: EdgeKind::Street,
            bend: None,
            raised: false,
        },
    );
}

fn place(w: &mut World, def: &str, x: i64, y: i64, rot: u32) -> PlaceId {
    submit(
        w,
        Command::PlaceBuilding {
            def: def.into(),
            front: m(x, y),
            rot,
        },
    );
    let b = BuildingId(w.buildings.len() as u32 - 1);
    w.places
        .iter()
        .find(|p| p.building == b)
        .map(|p| p.id)
        .expect("a new building has a place")
}

fn member(given: &str, age: u32, job: Option<&str>, sociable: Option<u32>) -> MemberSpec {
    MemberSpec {
        given: given.into(),
        age,
        job: job.map(str::to_string),
        sociable,
    }
}

fn invite(
    w: &mut World,
    home: PlaceId,
    surname: &str,
    members: Vec<MemberSpec>,
    kin: Option<KinSpec>,
) {
    submit(
        w,
        Command::InviteHousehold {
            home,
            surname: surname.into(),
            members,
            kin,
        },
    );
}

/// The hamlet as it stands at Monday midnight: built, its households on
/// their way in from the region, newcomers welcome (there is no empty home
/// until the player builds one).
pub fn hamlet(seed: u64) -> World {
    let mut w = World::blank(seed);
    street(&mut w, (300, 0), (280, 0));
    street(&mut w, (280, 0), (120, 0));
    place(&mut w, "ec.workshop", 250, 6, 0);
    let homes: Vec<PlaceId> = [225, 212, 199, 186]
        .iter()
        .map(|x| place(&mut w, "ec.cottage", *x, 6, 0))
        .collect();
    place(&mut w, "ec.yard", 262, -6, 2);
    place(&mut w, "ec.pub", 237, -6, 2);
    place(&mut w, "ec.school", 205, -6, 2);
    let shah = place(&mut w, "ec.cottage", 176, -6, 2);
    invite(
        &mut w,
        homes[0],
        "Webb",
        vec![
            member("Sam", 45, Some("Carter"), Some(4)),
            member("Ruth", 19, Some("Apprentice joiner"), Some(6)),
        ],
        None,
    );
    invite(
        &mut w,
        homes[1],
        "Hartwell",
        vec![
            member("Tom", 34, Some("Joiner"), Some(9)),
            member("Lily", 7, None, None),
        ],
        None,
    );
    let tom = ResidentId(w.residents.len() as u32 - 2);
    invite(
        &mut w,
        homes[2],
        "Pryor",
        vec![
            member("Joan", 68, None, Some(4)),
            member("Arthur", 71, None, Some(3)),
        ],
        Some(KinSpec {
            member: 0,
            of: tom,
            rel: Rel::Parent,
        }),
    );
    invite(
        &mut w,
        homes[3],
        "Dawes",
        vec![
            member("Frank", 58, Some("Landlord"), Some(7)),
            member("Molly", 26, Some("Bar staff"), Some(5)),
        ],
        None,
    );
    invite(
        &mut w,
        shah,
        "Shah",
        vec![
            member("Dev", 46, Some("Teacher"), Some(3)),
            member("Priya", 44, Some("Teacher"), Some(5)),
            member("Asha", 14, None, None),
        ],
        None,
    );
    submit(
        &mut w,
        Command::SetSettlement {
            enabled: true,
            max_households: MAX_HOUSEHOLDS,
        },
    );
    w
}

/// A session's starting world: the hamlet at Monday 17:00.
pub struct Start {
    pub w: World,
    pub preset: Preset,
    pub base: Baseline,
    /// The gate the session is for: "G1", or "G3" (with the integrated
    /// tools and who pays set by the preset).
    pub gate: &'static str,
}

pub fn start(preset: Preset) -> Start {
    let mut w = hamlet(PLAYTEST_SEED);
    w.run_until(at(SESSION_START.0, SESSION_START.1, SESSION_START.2));
    let base = Baseline::of(&w);
    Start {
        w,
        preset,
        base,
        gate: "G1",
    }
}

/// The street to dig up under a crate on its way to the shop: a street or
/// lane section on the cart's way whose closure leaves no other cart route
/// to the goods-in. The player's own roads first (where their high street
/// leaves the village street, say), then the hamlet's; never the sections touching
/// the county road or the goods-in itself, so a way round can always be
/// built.
pub fn works_target(w: &World, sid: ShipmentId, base: &Baseline) -> Option<EdgeId> {
    let sh = w.shipments.get(sid.index())?;
    let cart = &w.carts[sh.cart.index()];
    let leg = cart.leg.as_ref()?;
    let goal = w.access(w.shop(sh.shop).service_access).node;
    let from = cart.node;
    let county: Vec<NodeId> = w
        .graph
        .edges
        .iter()
        .filter(|e| e.label == "Regional road")
        .flat_map(|e| [e.a, e.b])
        .collect();
    let ahead: Vec<EdgeId> = leg.route.edges[leg.idx as usize + 1..].to_vec();
    let candidate = |e: &EdgeId| {
        let ed = w.graph.edge(*e);
        matches!(ed.kind, EdgeKind::Street | EdgeKind::ServiceLane)
            && ed.closed_by.is_none()
            && ![ed.a, ed.b]
                .iter()
                .any(|n| county.contains(n) || *n == goal)
    };
    let blocks = |e: &EdgeId| {
        let mut g = w.graph.clone();
        g.edges[e.index()].removed = true;
        g.route(from, goal, Mode::Cart).is_err()
    };
    let players = ahead
        .iter()
        .filter(|e| base.is_players(w, **e))
        .find(|e| candidate(e) && blocks(e));
    players
        .or_else(|| ahead.iter().find(|e| candidate(e) && blocks(e)))
        .copied()
}

/// One thing that happened in the session: game time, seconds since the
/// session began (real time in the game, modelled in the rehearsal), what.
#[derive(Clone, Debug, PartialEq)]
pub struct Moment {
    pub tick: Tick,
    pub wall: f64,
    pub what: String,
}

#[derive(Clone, Debug)]
pub struct Session {
    pub preset: Preset,
    pub gate: &'static str,
    pub base: Baseline,
    pub start_tick: Tick,
    seen_journal: usize,
    /// Game time at the last look: if it goes back, the player loaded an
    /// earlier save.
    last_tick: Tick,
    pub first_placement: Option<Moment>,
    /// The first time anyone used something the player built.
    pub first_use: Option<Moment>,
    pub shop: Option<(BuildingId, ShopId)>,
    pub shop_placed: Option<Moment>,
    pub flat_taken: Option<Moment>,
    pub shopkeeper: Option<Moment>,
    pub first_sale: Option<Moment>,
    pub order: Option<Moment>,
    pub shipment: Option<ShipmentId>,
    pub crate_waiting: Option<Moment>,
    pub cart_out: Option<Moment>,
    pub works: Option<Moment>,
    pub works_edge: Option<EdgeId>,
    /// Management only: the works could not be placed (the network already
    /// had a way round every section).
    pub works_skipped: Option<Moment>,
    pub held: Option<Moment>,
    /// The game saw the held reason on a panel the player had open.
    pub cause_seen: Option<Moment>,
    pub change: Option<Moment>,
    pub moving_again: Option<Moment>,
    pub delivered: Option<Moment>,
    /// The works ended before the player changed anything.
    pub waited_out: bool,
    pub followed: Option<Moment>,
    pub followed_on_new_street: Option<Moment>,
    pub inspected_shop: Option<Moment>,
    pub rejected: Vec<Moment>,
    pub saves: Vec<Moment>,
    pub ui: Vec<Moment>,
}

impl Session {
    pub fn new(s: &Start) -> Session {
        Session {
            preset: s.preset,
            gate: s.gate,
            base: s.base,
            start_tick: s.w.tick,
            seen_journal: s.base.journal,
            last_tick: s.w.tick,
            first_placement: None,
            first_use: None,
            shop: None,
            shop_placed: None,
            flat_taken: None,
            shopkeeper: None,
            first_sale: None,
            order: None,
            shipment: None,
            crate_waiting: None,
            cart_out: None,
            works: None,
            works_edge: None,
            works_skipped: None,
            held: None,
            cause_seen: None,
            change: None,
            moving_again: None,
            delivered: None,
            waited_out: false,
            followed: None,
            followed_on_new_street: None,
            inspected_shop: None,
            rejected: vec![],
            saves: vec![],
            ui: vec![],
        }
    }

    fn mark(slot: &mut Option<Moment>, w: &World, wall: f64, what: impl Into<String>) {
        if slot.is_none() {
            *slot = Some(Moment {
                tick: w.tick,
                wall,
                what: what.into(),
            });
        }
    }

    fn uses_new(&self, w: &World, route: &ec_sim_core::Route) -> bool {
        route.edges.iter().any(|e| self.base.is_players(w, *e))
    }

    /// The player loaded a save from before `w.tick`: what happened after
    /// it is undone in the world, so it is undone here too (and noted, so
    /// the record still shows it), and the Management works can happen
    /// again.
    fn rolled_back(&mut self, w: &World, wall: f64) {
        let t = w.tick;
        let mut undone: Vec<String> = vec![];
        let slots: [(&str, &mut Option<Moment>); 19] = [
            ("first placement", &mut self.first_placement),
            ("first use", &mut self.first_use),
            ("shop placed", &mut self.shop_placed),
            ("flat taken", &mut self.flat_taken),
            ("shopkeeper", &mut self.shopkeeper),
            ("first sale", &mut self.first_sale),
            ("order", &mut self.order),
            ("crate waiting", &mut self.crate_waiting),
            ("cart out", &mut self.cart_out),
            ("road works", &mut self.works),
            ("no road works", &mut self.works_skipped),
            ("delivery held", &mut self.held),
            ("reason on screen", &mut self.cause_seen),
            ("change after the hold", &mut self.change),
            ("cart moving again", &mut self.moving_again),
            ("stock delivered", &mut self.delivered),
            ("followed a resident", &mut self.followed),
            (
                "followed on the new street",
                &mut self.followed_on_new_street,
            ),
            ("looked at the shop", &mut self.inspected_shop),
        ];
        for (name, slot) in slots {
            if let Some(m) = slot.as_ref().filter(|m| m.tick > t) {
                undone.push(format!("{name} ({}, {})", clock(m.wall), fmt_tick(m.tick)));
                *slot = None;
            }
        }
        if self.works.is_none() {
            self.works_edge = None;
        }
        if self.delivered.is_none() || self.works.is_none() {
            self.waited_out = false;
        }
        let what = if undone.is_empty() {
            format!("Loaded a save from {}", fmt_tick(t))
        } else {
            format!(
                "Loaded a save from {}; undone: {}",
                fmt_tick(t),
                undone.join(", ")
            )
        };
        self.ui.push(Moment {
            tick: t,
            wall,
            what,
        });
    }

    /// Look at the world after a frame (or a step of the rehearsal).
    /// Returns the works to start, in Management, when the moment comes;
    /// the caller submits it like any command.
    pub fn observe(&mut self, w: &World, wall: f64) -> Option<Command> {
        if w.tick < self.last_tick {
            self.rolled_back(w, wall);
        }
        self.last_tick = w.tick;
        // Works already in the world (a later save loaded): take them as
        // this session's, so they are not started twice.
        if self.works.is_none() {
            if let Some(r) = w.repairs.iter().find(|r| r.label == WORKS_LABEL) {
                self.works_edge = Some(r.edge);
                self.works = Some(Moment {
                    tick: r.start,
                    wall,
                    what: format!(
                        "{WORKS_LABEL} on {} (in the loaded save)",
                        w.graph.edge(r.edge).label
                    ),
                });
            }
        }
        // The player's commands since last time (after loading an earlier
        // save the journal is shorter: carry on from its end).
        self.seen_journal = self.seen_journal.min(w.journal.len());
        while self.seen_journal < w.journal.len() {
            let j = &w.journal[self.seen_journal];
            self.seen_journal += 1;
            let label = command_label(&j.command);
            if matches!(j.command, Command::ScheduleWorks { .. }) {
                continue;
            }
            if !j.accepted {
                self.rejected.push(Moment {
                    tick: j.tick,
                    wall,
                    what: format!("{label}: {}", j.message),
                });
                continue;
            }
            if matches!(
                j.command,
                Command::BuildRoad { .. }
                    | Command::PlaceBuilding { .. }
                    | Command::PlaceBuildingAt { .. }
                    | Command::PlaceBuildingFree { .. }
            ) {
                Self::mark(&mut self.first_placement, w, wall, label.clone());
            }
            if self.held.is_some() && self.change.is_none() && self.delivered.is_none() {
                Self::mark(
                    &mut self.change,
                    w,
                    wall,
                    format!("{label} ({})", j.message),
                );
            }
        }
        // After loading an earlier save, the shop or the crate the session
        // was watching may not exist (yet): look for them again.
        if let Some((b, s)) = self.shop {
            let still = w
                .shops
                .get(s.index())
                .is_some_and(|x| w.place(x.place).building == b);
            if !still {
                self.shop = None;
                self.shipment = None;
            }
        }
        if let (Some(sid), Some((_, s))) = (self.shipment, self.shop) {
            if w.shipments.get(sid.index()).is_none_or(|x| x.shop != s) {
                self.shipment = None;
            }
        }
        if self.shop.is_none() {
            let base = self.base.buildings;
            self.shop = w
                .shops
                .iter()
                .map(|s| (w.place(s.place).building, s.id))
                .find(|(b, _)| b.index() >= base);
            if let Some((b, _)) = self.shop {
                let name = w.buildings[b.index()].name.clone();
                Self::mark(&mut self.shop_placed, w, wall, name);
            }
        }
        if self.first_use.is_none() {
            let used = w.residents.iter().find(|r| match &r.state {
                ResState::Walking(t) | ResState::Driving(t) => {
                    self.uses_new(w, &t.route)
                        || w.place(t.to).building.index() >= self.base.buildings
                }
                _ => false,
            });
            if let Some(r) = used {
                let what = match &r.state {
                    ResState::Walking(t) | ResState::Driving(t) => {
                        format!("{} on the way to {}", r.name, w.place(t.to).name)
                    }
                    _ => r.name.clone(),
                };
                Self::mark(&mut self.first_use, w, wall, what);
            }
        }
        let (b, s) = self.shop?;
        if self.flat_taken.is_none() {
            if let Some(h) = w
                .households
                .iter()
                .find(|h| !h.members.is_empty() && w.place(h.home).building == b)
            {
                Self::mark(&mut self.flat_taken, w, wall, h.name.clone());
            }
        }
        if self.shopkeeper.is_none() {
            let holder = w
                .business_of_shop(s)
                .and_then(|biz| w.business(biz).proprietor)
                .and_then(|j| w.jobs[j.index()].holder);
            if let Some(r) = holder {
                Self::mark(&mut self.shopkeeper, w, wall, w.resident(r).name.clone());
            }
        }
        if w.shop(s).sales_units > 0 {
            Self::mark(&mut self.first_sale, w, wall, "");
        }
        if self.order.is_none() {
            if let Some(o) = w.finance.orders.iter().find(|o| o.shop == s) {
                let what = format!(
                    "{} units, due at the county road {}",
                    o.units,
                    fmt_tick(o.due_at)
                );
                Self::mark(&mut self.order, w, wall, what);
            }
        }
        if self.shipment.is_none() {
            self.shipment = w.shipments.iter().find(|x| x.shop == s).map(|x| x.id);
        }
        let sid = self.shipment?;
        let sh = &w.shipments[sid.index()];
        let units = w.payloads[sh.payload.index()].units;
        Self::mark(
            &mut self.crate_waiting,
            w,
            wall,
            format!("{units} units for {}", w.shop(s).name),
        );
        if sh.phase != Phase::Scheduled {
            Self::mark(&mut self.cart_out, w, wall, "");
        }
        if sh.committed_at.is_some() {
            Self::mark(
                &mut self.delivered,
                w,
                wall,
                format!("{units} units on the shelf"),
            );
        }
        let on_the_road = matches!(sh.phase, Phase::Travel | Phase::WaitingForAccess);
        if let Some(why) = sh.blocked.as_ref().filter(|_| on_the_road) {
            Self::mark(&mut self.held, w, wall, why.clone());
        }
        if let (Some(h), None) = (&self.held, &self.moving_again) {
            let resumed = sh.history.iter().any(|(t, n)| {
                *t >= h.tick && (n.starts_with("Replanned") || n.starts_with("Repath"))
            });
            if resumed || (sh.blocked.is_none() && sh.phase != Phase::WaitingForAccess) {
                Self::mark(&mut self.moving_again, w, wall, "");
            }
        }
        if let Some(e) = self.works_edge {
            let over = w
                .repairs
                .iter()
                .any(|r| r.edge == e && r.state == RepairState::Finished);
            if over && self.change.is_none() && self.held.is_some() && self.moving_again.is_some() {
                self.waited_out = true;
            }
        }
        // Management: dig up the street under the first crate.
        if self.preset == Preset::Management
            && self.works.is_none()
            && self.works_skipped.is_none()
            && sh.phase == Phase::Travel
            && w.carts[sh.cart.index()].leg.is_some()
        {
            match works_target(w, sid, &self.base) {
                Some(e) => {
                    self.works_edge = Some(e);
                    Self::mark(
                        &mut self.works,
                        w,
                        wall,
                        format!("{WORKS_LABEL} on {}", w.graph.edge(e).label),
                    );
                    return Some(Command::ScheduleWorks {
                        edge: e,
                        minutes: WORKS_MINUTES,
                        label: WORKS_LABEL.into(),
                    });
                }
                None => Self::mark(
                    &mut self.works_skipped,
                    w,
                    wall,
                    "every street on the cart's way already has a way round",
                ),
            }
        }
        None
    }

    /// The game shows `panel` to the player: note it if it gives the reason
    /// the delivery is held.
    pub fn saw_panel(&mut self, w: &World, wall: f64, panel: &str) {
        if let Some(h) = &self.held {
            if self.moving_again.is_none() && panel.contains(h.what.as_str()) {
                Self::mark(&mut self.cause_seen, w, wall, h.what.clone());
            }
        }
    }

    /// The player is following `r` with the camera.
    pub fn following(&mut self, w: &World, wall: f64, r: ResidentId) {
        let res = w.resident(r);
        Self::mark(&mut self.followed, w, wall, res.name.clone());
        if let ResState::Walking(t) | ResState::Driving(t) = &res.state {
            if self.uses_new(w, &t.route) {
                let what = format!("{} on the way to {}", res.name, w.place(t.to).name);
                Self::mark(&mut self.followed_on_new_street, w, wall, what);
            }
        }
    }

    /// The player opened the panel of building `b`.
    pub fn inspected(&mut self, w: &World, wall: f64, b: BuildingId) {
        if self.shop.is_some_and(|(sb, _)| sb == b) {
            Self::mark(&mut self.inspected_shop, w, wall, "");
        }
    }

    pub fn note(&mut self, w: &World, wall: f64, what: impl Into<String>) {
        self.ui.push(Moment {
            tick: w.tick,
            wall,
            what: what.into(),
        });
    }

    /// The task list for the record, in session order: (task, moment).
    pub fn tasks(&self) -> Vec<(&'static str, &Option<Moment>)> {
        let mut t = vec![
            ("First placement (road or building)", &self.first_placement),
            ("First effect: someone uses what was built", &self.first_use),
            ("Village shop placed", &self.shop_placed),
            (
                "Looked at the shop and the flat above it",
                &self.inspected_shop,
            ),
            ("A household moved into the flat", &self.flat_taken),
            ("The shop has a shopkeeper", &self.shopkeeper),
            ("First sale in the shop", &self.first_sale),
            ("Followed a resident", &self.followed),
            (
                "Followed someone using the new street",
                &self.followed_on_new_street,
            ),
            ("The shop ordered a crate", &self.order),
            ("The crate waits at the county road", &self.crate_waiting),
            ("The carrier's handcart set out for it", &self.cart_out),
        ];
        if self.preset == Preset::Management {
            t.extend([
                ("Road works began on the cart's way", &self.works),
                ("The delivery is held, with a reason", &self.held),
                ("The player had the reason on screen", &self.cause_seen),
                ("The player's change after the hold", &self.change),
                ("The cart moves again", &self.moving_again),
            ]);
        }
        t.push(("Stock delivered to the shelf", &self.delivered));
        t
    }
}

/// mm:ss.
pub fn clock(secs: f64) -> String {
    let s = secs.max(0.0).round() as u64;
    format!("{}:{:02}", s / 60, s % 60)
}

/// The session record, ready for the facilitator to finish by hand.
pub fn record_markdown(s: &Session, w: &World, build: &str, ended_wall: f64) -> String {
    let mut o = String::new();
    o.push_str(&format!(
        "# Playtest record (T-11 {}, {} preset)\n\n- Fixture: {PLAYTEST_NAME} v{PLAYTEST_VERSION}, seed 0x{PLAYTEST_SEED:X}\n- Build: {build}\n- Session started at {} game time; this record written at {} real time, {} game time\n- Task read to the player: \"{}\"\n\n",
        s.gate,
        s.preset.label(),
        fmt_tick(s.start_tick),
        clock(ended_wall),
        fmt_tick(w.tick),
        s.preset.task_at(s.gate)
    ));
    o.push_str(
        "## What the game saw\n\n| Task | Real time | Game time | Detail |\n|---|---|---|---|\n",
    );
    for (name, m) in s.tasks() {
        match m {
            Some(m) => o.push_str(&format!(
                "| {name} | {} | {} | {} |\n",
                clock(m.wall),
                fmt_tick(m.tick),
                m.what.replace('|', "/")
            )),
            None => o.push_str(&format!("| {name} | not yet | | |\n")),
        }
    }
    if let Some(m) = &s.works_skipped {
        o.push_str(&format!(
            "\nNo road works were started ({} at {}): {}.\n",
            clock(m.wall),
            fmt_tick(m.tick),
            m.what
        ));
    }
    if s.waited_out {
        o.push_str("\nThe works ended before the player changed anything: the delivery recovered by waiting.\n");
    }
    o.push_str(&format!(
        "\n## Commands the game turned down ({})\n\n",
        s.rejected.len()
    ));
    if s.rejected.is_empty() {
        o.push_str("None.\n");
    }
    for m in &s.rejected {
        o.push_str(&format!(
            "- {} ({}): {}\n",
            clock(m.wall),
            fmt_tick(m.tick),
            m.what
        ));
    }
    if !s.saves.is_empty() || !s.ui.is_empty() {
        o.push_str("\n## Other moments\n\n");
        for m in s.saves.iter().chain(&s.ui) {
            o.push_str(&format!(
                "- {} ({}): {}\n",
                clock(m.wall),
                fmt_tick(m.tick),
                m.what
            ));
        }
    }
    o.push_str("\n## For the facilitator to fill in\n\n- Player (first name or code), and have they played a city builder before?\n- Completed without help (yes / no, and which task stopped them):\n- The cause the player named, in their words:\n- Coaching given (time, what was said, why):\n- Where time, tools or feedback got in the way:\n- Anything they enjoyed or wanted to do next:\n");
    o
}
