//! Versioned, chunked saves (ADR-07 starting point).
//!
//! Layout of a version 2 save:
//!
//! ```text
//! ECSAVE 2 <chunk count>
//! <chunk name> <byte length> <fnv64 hex>      (one line per chunk)
//! <chunk bodies, concatenated in manifest order>
//! ```
//!
//! Each chunk is one domain's state in the deterministic text codec. Loading
//! verifies every chunk hash first and names the damaged chunk if one fails.
//! Version 1 saves (single stream) still load through `World::load_v1`.
//! Chunks are per system for now; spatial partition chunks come with scale work.

use crate::world::{World, SAVE_MAGIC, SAVE_VERSION};
use ec_sim_core::{Dec, DecodeError, Enc, StateHasher};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;

pub(crate) fn chunks(w: &World) -> Vec<(&'static str, String)> {
    let mut out = Vec::new();
    let mut e = Enc::new();
    e.u64(w.seed);
    e.u64(w.tick);
    e.put(&w.motion);
    e.i64(w.depot_stock);
    e.u64(w.event_seq);
    e.nl();
    out.push(("meta", e.finish()));
    let mut e = Enc::new();
    e.put(&w.graph);
    out.push(("geography", e.finish()));
    let mut e = Enc::new();
    e.vec(&w.buildings);
    e.nl();
    e.vec(&w.units);
    e.nl();
    e.vec(&w.accesses);
    e.nl();
    e.vec(&w.places);
    e.nl();
    e.vec(&w.repairs);
    e.nl();
    out.push(("built", e.finish()));
    let mut e = Enc::new();
    e.vec(&w.shops);
    e.nl();
    e.vec(&w.ledger);
    e.nl();
    out.push(("economy", e.finish()));
    let mut e = Enc::new();
    e.vec(&w.households);
    e.nl();
    e.vec(&w.residents);
    e.nl();
    e.vec(&w.jobs);
    e.nl();
    out.push(("folk", e.finish()));
    let mut e = Enc::new();
    e.vec(&w.carts);
    e.nl();
    e.vec(&w.payloads);
    e.nl();
    e.vec(&w.shipments);
    e.nl();
    out.push(("logistics", e.finish()));
    let mut e = Enc::new();
    e.vec(&w.journal);
    e.nl();
    out.push(("journal", e.finish()));
    let mut e = Enc::new();
    e.u64(w.events.len() as u64);
    e.nl();
    for ((t, s), ev) in &w.events {
        e.u64(*t);
        e.u64(*s);
        e.put(ev);
        e.nl();
    }
    out.push(("events", e.finish()));
    let mut e = Enc::new();
    e.u64(w.building_defs.len() as u64);
    for d in &w.building_defs {
        e.str(d);
    }
    e.nl();
    e.put(&w.settlement);
    e.nl();
    out.push(("construction", e.finish()));
    let mut e = Enc::new();
    e.vec(&w.roads);
    e.nl();
    e.put(&w.junctions);
    out.push(("network", e.finish()));
    // Optional: worlds without the SYS-09 economy (the frozen G0 fixture and
    // older saves) carry no finance chunk, so their saves are unchanged.
    if w.finance != Default::default() {
        let mut e = Enc::new();
        e.put(&w.finance);
        e.nl();
        out.push(("finance", e.finish()));
    }
    // Optional, like finance: only worlds with the villagers' lifecycle.
    if w.life != Default::default() {
        let mut e = Enc::new();
        e.put(&w.life);
        e.nl();
        out.push(("life", e.finish()));
    }
    // Optional, like finance: only worlds with cars and regional work.
    if w.transport != Default::default() {
        let mut e = Enc::new();
        e.put(&w.transport);
        e.nl();
        out.push(("transport", e.finish()));
    }
    // Optional, like finance: only worlds where the county bus has run.
    if w.bus != Default::default() {
        let mut e = Enc::new();
        e.put(&w.bus);
        e.nl();
        out.push(("bus", e.finish()));
    }
    // Optional: only worlds where a vehicle has moved under junction control.
    if w.traffic != Default::default() {
        let mut e = Enc::new();
        e.put(&w.traffic);
        e.nl();
        out.push(("traffic", e.finish()));
    }
    // Optional: only once crossings matter (vehicles, lights or signals).
    if w.walkers != Default::default() {
        let mut e = Enc::new();
        e.put(&w.walkers);
        e.nl();
        out.push(("walkers", e.finish()));
    }
    // Optional: only once vehicles are on the roads.
    if w.contact != Default::default() {
        let mut e = Enc::new();
        e.put(&w.contact);
        e.nl();
        out.push(("contact", e.finish()));
    }
    // Optional: only worlds with a dog.
    if !w.dogs.is_empty() {
        let mut e = Enc::new();
        e.vec(&w.dogs);
        e.nl();
        out.push(("dogs", e.finish()));
    }
    // Optional: only worlds where people see a GP (SYS-11).
    if crate::health::wanted(w) {
        out.push(("health", crate::health::save_chunk(w)));
    }
    // Optional: only worlds where people and dogs can be hurt (SYS-27).
    if crate::emergency::wanted(w) {
        out.push(("emergency", crate::emergency::save_chunk(w)));
    }
    if crate::police::wanted(w) {
        out.push(("police", crate::police::save_chunk(w)));
    }
    if crate::aid::wanted(w) {
        out.push(("aid", crate::aid::save_chunk(w)));
    }
    if crate::detours::wanted(w) {
        out.push(("detours", crate::detours::save_chunk(w)));
    }
    if crate::controls::wanted(w) {
        out.push(("controls", crate::controls::save_chunk(w)));
    }
    if crate::weather::wanted(w) {
        out.push(("weather", crate::weather::save_chunk(w)));
    }
    if crate::water::wanted(w) {
        out.push(("water", crate::water::save_chunk(w)));
    }
    if crate::farm::wanted(w) {
        out.push(("farm", crate::farm::save_chunk(w)));
    }
    if crate::sheep::wanted(w) {
        out.push(("sheep", crate::sheep::save_chunk(w)));
    }
    if crate::damage::wanted(w) {
        out.push(("damage", crate::damage::save_chunk(w)));
    }
    if crate::works::wanted(w) {
        out.push(("works", crate::works::save_chunk(w)));
    }
    if crate::regional::wanted(w) {
        out.push(("regional", crate::regional::save_chunk(w)));
    }
    if crate::funerals::wanted(w) {
        out.push(("funerals", crate::funerals::save_chunk(w)));
    }
    if crate::eras::wanted(w) {
        out.push(("calendar", crate::eras::save_chunk(w)));
    }
    if crate::condition::wanted(w) {
        out.push(("condition", crate::condition::save_chunk(w)));
    }
    if crate::defences::wanted(w) {
        out.push(("defences", crate::defences::save_chunk(w)));
    }
    if crate::winter::wanted(w) {
        out.push(("winter", crate::winter::save_chunk(w)));
    }
    if crate::shared::wanted(w) {
        out.push(("shared", crate::shared::save_chunk(w)));
    }
    if crate::fire::wanted(w) {
        out.push(("fires", crate::fire::save_chunk(w)));
    }
    if crate::medical::wanted(w) {
        out.push(("medical", crate::medical::save_chunk(w)));
    }
    if crate::rail::wanted(w) {
        out.push(("rail", crate::rail::save_chunk(w)));
    }
    if crate::grants::wanted(w) {
        out.push(("grants", crate::grants::save_chunk(w)));
    }
    if crate::tenure::wanted(w) {
        out.push(("tenure", crate::tenure::save_chunk(w)));
    }
    if crate::gateway::wanted(w) {
        out.push(("gateway", crate::gateway::save_chunk(w)));
    }
    if crate::visitors::wanted(w) {
        out.push(("visitors", crate::visitors::save_chunk(w)));
    }
    if crate::utilities::wanted(w) {
        out.push(("utilities", crate::utilities::save_chunk(w)));
    }
    if crate::lines::wanted(w) {
        out.push(("lines", crate::lines::save_chunk(w)));
    }
    if crate::fidelity::wanted(w) {
        out.push(("fidelity", crate::fidelity::save_chunk(w)));
    }
    if crate::packs::wanted(w) {
        out.push(("packs", crate::packs::save_chunk(w)));
    }
    if crate::wildlife::wanted(w) {
        out.push(("wildlife", crate::wildlife::save_chunk(w)));
    }
    if crate::wildlife::journal_wanted(w) {
        out.push(("wildjournal", crate::wildlife::save_journal(w)));
    }
    if crate::housing::wanted(w) {
        out.push(("housing", crate::housing::save_chunk(w)));
    }
    if crate::delegation::wanted(w) {
        out.push(("delegation", crate::delegation::save_chunk(w)));
    }
    if crate::zoning::wanted(w) {
        out.push(("zoning", crate::zoning::save_chunk(w)));
    }
    if crate::placement::wanted(w) {
        out.push(("placement", crate::placement::save_chunk(w)));
    }
    if crate::jedit::wanted(w) {
        out.push(("jedit", crate::jedit::save_chunk(w)));
    }
    if crate::redevelop::wanted(w) {
        out.push(("redevelop", crate::redevelop::save_chunk(w)));
    }
    if crate::castle::wanted(w) {
        out.push(("castles", crate::castle::save_chunk(w)));
    }
    if crate::landmark::wanted(w) {
        out.push(("landmarks", crate::landmark::save_chunk(w)));
    }
    if crate::surface::wanted(w) {
        out.push(("surface", crate::surface::save_chunk(w)));
    }
    if crate::region::wanted(w) {
        out.push(("region", crate::region::save_chunk(w)));
    }
    if crate::conurbation::wanted(w) {
        out.push(("conurbations", crate::conurbation::save_chunk(w)));
    }
    if crate::masterplan::wanted(w) {
        out.push(("masterplan", crate::masterplan::save_chunk(w)));
    }
    if crate::calendar::wanted(w) {
        out.push(("community", crate::calendar::save_chunk(w)));
    }
    if crate::safety::wanted(w) {
        out.push(("safety", crate::safety::save_chunk(w)));
    }
    if crate::terrain::wanted(w) {
        out.push(("terrain", crate::terrain::save_chunk(w)));
    }
    if crate::looks::wanted(w) {
        out.push(("looks", crate::looks::save_chunk(w)));
    }
    if crate::demolition::wanted(w) {
        out.push(("demolition", crate::demolition::save_chunk(w)));
    }
    if crate::ponds::wanted(w) {
        out.push(("ponds", crate::ponds::save_chunk(w)));
    }
    if crate::props::wanted(w) {
        out.push(("props", crate::props::save_chunk(w)));
    }
    if crate::modules::wanted(w) {
        out.push(("modules", crate::modules::save_chunk(w)));
    }
    if crate::hog_ways::wanted(w) {
        out.push(("hoggaps", crate::hog_ways::save_chunk(w)));
    }
    if crate::unlocks::wanted(w) {
        out.push(("unlocks", crate::unlocks::save_chunk(w)));
    }
    if crate::build_speed::wanted(w) {
        out.push(("buildspeed", crate::build_speed::save_chunk(w)));
    }
    if crate::carers::wanted(w) {
        out.push(("carers", crate::carers::save_chunk(w)));
    }
    if crate::ground_paint::wanted(w) {
        out.push(("groundpaint", crate::ground_paint::save_chunk(w)));
    }
    if crate::road_design::wanted(w) {
        out.push(("roaddesign", crate::road_design::save_chunk(w)));
    }
    // Optional: only worlds split into districts (T-28).
    if w.partitions.cell_mm != 0 {
        out.push(("districts", crate::partition::save_chunk(w)));
    }
    out
}

/// Every chunk this build reads. A save with any other came from a newer
/// build: it is refused rather than opened without that part.
pub const KNOWN_CHUNKS: [&str; 77] = [
    "meta",
    "geography",
    "built",
    "economy",
    "folk",
    "logistics",
    "journal",
    "events",
    "construction",
    "network",
    "finance",
    "life",
    "transport",
    "bus",
    "traffic",
    "walkers",
    "contact",
    "dogs",
    "health",
    "emergency",
    "police",
    "aid",
    "detours",
    "controls",
    "weather",
    "water",
    "farm",
    "sheep",
    "damage",
    "works",
    "regional",
    "funerals",
    "calendar",
    "condition",
    "defences",
    "winter",
    "shared",
    "fires",
    "medical",
    "rail",
    "grants",
    "tenure",
    "gateway",
    "visitors",
    "utilities",
    "lines",
    "fidelity",
    "packs",
    "wildlife",
    "wildjournal",
    "housing",
    "delegation",
    "zoning",
    "placement",
    "jedit",
    "redevelop",
    "castles",
    "landmarks",
    "surface",
    "region",
    "conurbations",
    "masterplan",
    "community",
    "districts",
    "safety",
    "terrain",
    "looks",
    "demolition",
    "ponds",
    "roaddesign",
    "props",
    "groundpaint",
    "modules",
    "hoggaps",
    "unlocks",
    "buildspeed",
    "carers",
];

pub const CHUNK_ORDER: [&str; 8] = [
    "meta",
    "geography",
    "built",
    "economy",
    "folk",
    "logistics",
    "journal",
    "events",
];

impl World {
    /// Canonical version 2 save text. Also the basis of `state_hash`.
    pub fn save_string(&self) -> String {
        let cs = chunks(self);
        let mut head = format!("{SAVE_MAGIC} {SAVE_VERSION} {}\n", cs.len());
        for (name, body) in &cs {
            head.push_str(&format!(
                "{name} {} {:016x}\n",
                body.len(),
                StateHasher::of(body.as_bytes())
            ));
        }
        for (_, body) in &cs {
            head.push_str(body);
        }
        head
    }

    /// Hash of the canonical save with some chunks left out: for comparing
    /// what the simulation did between worlds that differ only in
    /// bookkeeping (districts) and in the commands that set it up.
    pub fn hash_without(&self, skip: &[&str]) -> u64 {
        let mut h = StateHasher::new();
        for (name, body) in chunks(self) {
            if !skip.contains(&name) {
                h.write(name.as_bytes());
                h.write(body.as_bytes());
            }
        }
        h.finish()
    }

    /// Load any supported save version.
    pub fn load_string(s: &str) -> Result<World, DecodeError> {
        let first = s.lines().next().unwrap_or("");
        let mut f = first.split_ascii_whitespace();
        if f.next() != Some(SAVE_MAGIC) {
            return Err(DecodeError("not an English Countryside save".into()));
        }
        match f.next() {
            Some("1") => return World::load_v1(s),
            Some("2") => {}
            Some(v) => {
                return Err(DecodeError(format!(
                    "save version {v} is newer than this build supports"
                )))
            }
            None => return Err(DecodeError("missing save version".into())),
        }
        let n: usize = f
            .next()
            .and_then(|x| x.parse().ok())
            .ok_or_else(|| DecodeError("bad chunk count".into()))?;
        let mut offset = first.len() + 1;
        let mut manifest = Vec::new();
        for _ in 0..n {
            let line = s[offset..]
                .lines()
                .next()
                .ok_or_else(|| DecodeError("truncated manifest".into()))?;
            offset += line.len() + 1;
            let parts: Vec<&str> = line.split_ascii_whitespace().collect();
            if parts.len() != 3 {
                return Err(DecodeError(format!("bad manifest line `{line}`")));
            }
            let len: usize = parts[1]
                .parse()
                .map_err(|_| DecodeError(format!("bad length in `{line}`")))?;
            let hash = u64::from_str_radix(parts[2], 16)
                .map_err(|_| DecodeError(format!("bad hash in `{line}`")))?;
            if !KNOWN_CHUNKS.contains(&parts[0]) {
                return Err(DecodeError(format!(
                    "this save has a part called `{}`, which this build does not know: it was made by a newer build. It was not opened, so nothing in it is lost",
                    parts[0]
                )));
            }
            manifest.push((parts[0].to_string(), len, hash));
        }
        let mut bodies: BTreeMap<String, &str> = BTreeMap::new();
        for (name, len, hash) in &manifest {
            let body = s
                .get(offset..offset + len)
                .ok_or_else(|| DecodeError(format!("chunk `{name}` is truncated")))?;
            if StateHasher::of(body.as_bytes()) != *hash {
                return Err(DecodeError(format!(
                    "chunk `{name}` is damaged (hash mismatch)"
                )));
            }
            bodies.insert(name.clone(), body);
            offset += len;
        }
        for c in CHUNK_ORDER {
            if !bodies.contains_key(c) {
                return Err(DecodeError(format!("missing chunk `{c}`")));
            }
        }
        let mut d = Dec::new(bodies["meta"]);
        let (seed, tick, motion, depot_stock, event_seq) =
            (d.u64()?, d.u64()?, d.get()?, d.i64()?, d.u64()?);
        let graph = Dec::new(bodies["geography"]).get()?;
        let mut d = Dec::new(bodies["built"]);
        let (buildings, units, accesses, places, repairs) =
            (d.vec()?, d.vec()?, d.vec()?, d.vec()?, d.vec()?);
        let mut d = Dec::new(bodies["economy"]);
        let (shops, ledger) = (d.vec()?, d.vec()?);
        let mut d = Dec::new(bodies["folk"]);
        let (households, residents, jobs) = (d.vec()?, d.vec()?, d.vec()?);
        let mut d = Dec::new(bodies["logistics"]);
        let (carts, payloads, shipments) = (d.vec()?, d.vec()?, d.vec()?);
        let journal = Dec::new(bodies["journal"]).vec()?;
        let mut d = Dec::new(bodies["events"]);
        let n = d.u64()?;
        let mut events = BTreeMap::new();
        for _ in 0..n {
            let t = d.u64()?;
            let s = d.u64()?;
            events.insert((t, s), d.get()?);
        }
        // Optional chunk (added within version 2): older saves predate it.
        let (building_defs, settlement) = match bodies.get("construction") {
            Some(body) => {
                let mut d = Dec::new(body);
                let n = d.u64()?;
                let mut defs = Vec::new();
                for _ in 0..n {
                    defs.push(d.str()?);
                }
                (defs, d.get()?)
            }
            None => (
                vec!["ec.legacy".to_string(); buildings.len()],
                Default::default(),
            ),
        };
        let (roads, junctions, refresh) = match bodies.get("network") {
            Some(body) => {
                let mut d = Dec::new(body);
                (d.vec()?, d.get()?, false)
            }
            None => (vec![], Default::default(), true),
        };
        let finance = match bodies.get("finance") {
            Some(body) => Dec::new(body).get()?,
            None => Default::default(),
        };
        let life = match bodies.get("life") {
            Some(body) => Dec::new(body).get()?,
            None => Default::default(),
        };
        let transport = match bodies.get("transport") {
            Some(body) => Dec::new(body).get()?,
            None => Default::default(),
        };
        let bus = match bodies.get("bus") {
            Some(body) => Dec::new(body).get()?,
            None => Default::default(),
        };
        let traffic = match bodies.get("traffic") {
            Some(body) => Dec::new(body).get()?,
            None => Default::default(),
        };
        let had_walkers = bodies.contains_key("walkers");
        let walkers = match bodies.get("walkers") {
            Some(body) => Dec::new(body).get()?,
            None => Default::default(),
        };
        let contact = match bodies.get("contact") {
            Some(body) => Dec::new(body).get()?,
            None => Default::default(),
        };
        let dogs = match bodies.get("dogs") {
            Some(body) => Dec::new(body).vec()?,
            None => Vec::new(),
        };
        let health = match bodies.get("health") {
            Some(body) => crate::health::load_chunk(body)?,
            None => Default::default(),
        };
        let emergency = match bodies.get("emergency") {
            Some(body) => crate::emergency::load_chunk(body)?,
            None => Default::default(),
        };
        let police = match bodies.get("police") {
            Some(body) => crate::police::load_chunk(body)?,
            None => Default::default(),
        };
        let aid = match bodies.get("aid") {
            Some(body) => crate::aid::load_chunk(body)?,
            None => Default::default(),
        };
        let detours = match bodies.get("detours") {
            Some(body) => crate::detours::load_chunk(body)?,
            None => Default::default(),
        };
        let controls = match bodies.get("controls") {
            Some(body) => crate::controls::load_chunk(body)?,
            None => Default::default(),
        };
        let weather = match bodies.get("weather") {
            Some(body) => crate::weather::load_chunk(body)?,
            None => Default::default(),
        };
        let water = match bodies.get("water") {
            Some(body) => crate::water::load_chunk(body)?,
            None => Default::default(),
        };
        let farm = match bodies.get("farm") {
            Some(body) => crate::farm::load_chunk(body)?,
            None => Default::default(),
        };
        let sheep = match bodies.get("sheep") {
            Some(body) => crate::sheep::load_chunk(body)?,
            None => Default::default(),
        };
        let damage = match bodies.get("damage") {
            Some(body) => crate::damage::load_chunk(body)?,
            None => Default::default(),
        };
        let works = match bodies.get("works") {
            Some(body) => crate::works::load_chunk(body)?,
            None => Default::default(),
        };
        let regional = match bodies.get("regional") {
            Some(body) => crate::regional::load_chunk(body)?,
            None => Default::default(),
        };
        let funerals = match bodies.get("funerals") {
            Some(body) => crate::funerals::load_chunk(body)?,
            None => Default::default(),
        };
        let calendar = match bodies.get("calendar") {
            Some(body) => crate::eras::load_chunk(body)?,
            None => Default::default(),
        };
        let condition = match bodies.get("condition") {
            Some(body) => crate::condition::load_chunk(body)?,
            None => Default::default(),
        };
        let defences = match bodies.get("defences") {
            Some(body) => crate::defences::load_chunk(body)?,
            None => Default::default(),
        };
        let winter = match bodies.get("winter") {
            Some(body) => crate::winter::load_chunk(body)?,
            None => Default::default(),
        };
        let region = match bodies.get("region") {
            Some(body) => crate::region::load_chunk(body)?,
            None => Default::default(),
        };
        let shared = match bodies.get("shared") {
            Some(body) => crate::shared::load_chunk(body)?,
            None => Default::default(),
        };
        let fires = match bodies.get("fires") {
            Some(body) => crate::fire::load_chunk(body)?,
            None => Default::default(),
        };
        let medical = match bodies.get("medical") {
            Some(body) => crate::medical::load_chunk(body)?,
            None => Default::default(),
        };
        let rail = match bodies.get("rail") {
            Some(body) => crate::rail::load_chunk(body)?,
            None => Default::default(),
        };
        let grants = match bodies.get("grants") {
            Some(body) => crate::grants::load_chunk(body)?,
            None => Default::default(),
        };
        let tenure = match bodies.get("tenure") {
            Some(body) => crate::tenure::load_chunk(body)?,
            None => Default::default(),
        };
        let gateway = match bodies.get("gateway") {
            Some(body) => crate::gateway::load_chunk(body)?,
            None => Default::default(),
        };
        let visitors = match bodies.get("visitors") {
            Some(body) => crate::visitors::load_chunk(body)?,
            None => Default::default(),
        };
        let utilities = match bodies.get("utilities") {
            Some(body) => crate::utilities::load_chunk(body)?,
            None => Default::default(),
        };
        let lines = match bodies.get("lines") {
            Some(body) => crate::lines::load_chunk(body)?,
            None => Default::default(),
        };
        let fidelity = match bodies.get("fidelity") {
            Some(body) => crate::fidelity::load_chunk(body)?,
            None => Default::default(),
        };
        let packs = match bodies.get("packs") {
            Some(body) => crate::packs::load_chunk(body)?,
            None => Default::default(),
        };
        let wildlife = match bodies.get("wildlife") {
            Some(body) => crate::wildlife::load_chunk(body)?,
            None => Default::default(),
        };
        let wild_journal = match bodies.get("wildjournal") {
            Some(body) => crate::wildlife::load_journal(body)?,
            None => Default::default(),
        };
        let housing = match bodies.get("housing") {
            Some(body) => crate::housing::load_chunk(body)?,
            None => Default::default(),
        };
        let delegation = match bodies.get("delegation") {
            Some(body) => crate::delegation::load_chunk(body)?,
            None => Default::default(),
        };
        let placement = match bodies.get("placement") {
            Some(body) => crate::placement::load_chunk(body)?,
            None => Default::default(),
        };
        let zoning = match bodies.get("zoning") {
            Some(body) => crate::zoning::load_chunk(body)?,
            None => Default::default(),
        };
        let jedits = match bodies.get("jedit") {
            Some(body) => crate::jedit::load_chunk(body)?,
            None => Default::default(),
        };
        let redevelop = match bodies.get("redevelop") {
            Some(body) => crate::redevelop::load_chunk(body)?,
            None => Default::default(),
        };
        let castles = match bodies.get("castles") {
            Some(body) => crate::castle::load_chunk(body)?,
            None => Default::default(),
        };
        let landmarks = match bodies.get("landmarks") {
            Some(body) => crate::landmark::load_chunk(body)?,
            None => Default::default(),
        };
        let surface = match bodies.get("surface") {
            Some(body) => crate::surface::load_chunk(body)?,
            None => Default::default(),
        };
        let had_conurbs = bodies.contains_key("conurbations");
        let conurbs = match bodies.get("conurbations") {
            Some(body) => crate::conurbation::load_chunk(body)?,
            None => Default::default(),
        };
        let masterplan = match bodies.get("masterplan") {
            Some(body) => crate::masterplan::load_chunk(body)?,
            None => Default::default(),
        };
        let community = match bodies.get("community") {
            Some(body) => crate::calendar::load_chunk(body)?,
            None => Default::default(),
        };
        let safety = match bodies.get("safety") {
            Some(body) => crate::safety::load_chunk(body)?,
            None => Default::default(),
        };
        let terrain = match bodies.get("terrain") {
            Some(body) => crate::terrain::load_chunk(body)?,
            None => Default::default(),
        };
        let looks = match bodies.get("looks") {
            Some(body) => crate::looks::load_chunk(body)?,
            None => Default::default(),
        };
        let demolition = match bodies.get("demolition") {
            Some(body) => crate::demolition::load_chunk(body)?,
            None => Default::default(),
        };
        let props = match bodies.get("props") {
            Some(body) => crate::props::load_chunk(body)?,
            None => Default::default(),
        };
        let hog_gaps = match bodies.get("hoggaps") {
            Some(body) => crate::hog_ways::load_chunk(body)?,
            None => Default::default(),
        };
        let unlocks = match bodies.get("unlocks") {
            Some(body) => crate::unlocks::load_chunk(body)?,
            None => Default::default(),
        };
        let speeds = match bodies.get("buildspeed") {
            Some(body) => crate::build_speed::load_chunk(body)?,
            None => Default::default(),
        };
        let carers = match bodies.get("carers") {
            Some(body) => crate::carers::load_chunk(body)?,
            None => Default::default(),
        };
        let modules = match bodies.get("modules") {
            Some(body) => crate::modules::load_chunk(body)?,
            None => Default::default(),
        };
        let ground_paint = match bodies.get("groundpaint") {
            Some(body) => crate::ground_paint::load_chunk(body)?,
            None => Default::default(),
        };
        let road_design = match bodies.get("roaddesign") {
            Some(body) => crate::road_design::load_chunk(body)?,
            None => Default::default(),
        };
        let ponds = match bodies.get("ponds") {
            Some(body) => crate::ponds::load_chunk(body)?,
            None => Default::default(),
        };
        let (partitions, district_checks) = match bodies.get("districts") {
            Some(body) => crate::partition::load_chunk(body)?,
            None => (Default::default(), vec![]),
        };
        let mut w = World {
            seed,
            tick,
            motion,
            graph,
            buildings,
            building_defs,
            units,
            accesses,
            places,
            shops,
            households,
            residents,
            jobs,
            carts,
            payloads,
            shipments,
            repairs,
            depot_stock,
            ledger,
            journal,
            events,
            event_seq,
            settlement,
            roads,
            junctions,
            finance,
            life,
            transport,
            bus,
            traffic,
            walkers,
            contact,
            dogs,
            partitions,
            health,
            emergency,
            police,
            aid,
            detours,
            controls,
            weather,
            water,
            water_ways: Vec::new(),
            farm,
            sheep,
            damage,
            works,
            regional,
            funerals,
            calendar,
            condition,
            defences,
            winter,
            region,
            shared,
            fires,
            medical,
            rail,
            grants,
            tenure,
            gateway,
            visitors,
            utilities,
            lines,
            fidelity,
            packs,
            wildlife,
            wild_journal,
            housing,
            delegation,
            placement,
            zoning,
            jedits,
            redevelop,
            castles,
            landmarks,
            surface,
            conurbs,
            masterplan,
            community,
            safety,
            terrain,
            looks,
            demolition,
            ponds,
            road_design,
            props,
            ground_paint,
            modules,
            hog_gaps,
            unlocks,
            speeds,
            carers,
            lie: Default::default(),
            trace: Vec::new(),
            trace_enabled: false,
            rejected_motion: 0,
            walk_comp: Default::default(),
            walk_comp_built: Default::default(),
            walk_routes: Default::default(),
            walk_kerb_cache: Default::default(),
            dog_index: Default::default(),
            places_by_kind: Default::default(),
            utility_net: Default::default(),
            school_roll: None,
            jobs_at: Default::default(),
            bus_times: Default::default(),
            rail_times: Default::default(),
            lines_cache: Default::default(),
            wild_ground: Default::default(),
            profile: None,
            incident_of_pair: None,
        };
        if refresh {
            // Saves from before junction records: derive them from the graph.
            w.refresh_junctions();
        }
        w.sync_turn_bans();
        w.placement_after_load()?;
        w.landmarks_after_load()?;
        if !had_conurbs {
            // Saves from before villages growing together were recorded.
            w.conurb_after_load();
        }
        w.water_after_load();
        // The land's heights, made again from the recipe and the edits
        // (after the brooks, whose valleys are cut into it).
        w.terrain_after_load()?;
        // The hollows and the water standing on the land beyond the
        // valleys, from the heights (Section 77).
        w.lie_rebuild();
        if w.shaped() && w.water.brooks.is_empty() && !w.water_step_queued() {
            // Saves from before rain gathered on shaped land with no brook.
            w.water_start_steps();
        }
        if !had_walkers {
            // Saves from before crossings acted on people: turn them on if
            // they already matter.
            w.walkers_from_older_save();
        } else if w
            .walkers
            .walkers
            .iter()
            .any(|x| x.kerbs.iter().any(|k| k.path.is_empty()))
        {
            // Section 9 saves: walks are laid out on the ground again.
            w.walkers_from_section9_save();
        }
        crate::partition::check_digests(&w, &district_checks)?;
        // Every building's definition is known (content packs, T-13).
        w.check_definitions()?;
        // Look at everyone from the tick the save was made, not from
        // whenever the next event happens to be.
        w.partitions_after_load();
        if had_walkers && w.walkers.tracking && !bodies.contains_key("contact") {
            // Vehicles were already about: contact is checked from now on.
            w.contact.swept_to = w.tick;
        }
        Ok(w)
    }

    /// Atomic save: write a temp file, flush to disk, keep the previous save as
    /// `.bak`, then rename into place. A crash leaves either the old or the new
    /// save intact, never a half-written one.
    pub fn save_to_path(&self, path: &Path) -> std::io::Result<()> {
        let tmp = path.with_extension("ecsave.tmp");
        {
            let mut f = std::fs::File::create(&tmp)?;
            f.write_all(self.save_string().as_bytes())?;
            f.sync_all()?;
        }
        if path.exists() {
            std::fs::rename(path, path.with_extension("ecsave.bak"))?;
        }
        std::fs::rename(&tmp, path)
    }

    pub fn load_from_path(path: &Path) -> Result<World, String> {
        let s = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        World::load_string(&s).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod known_chunks {
    use super::*;

    /// Every chunk a world can write is one the loader knows.
    #[test]
    fn every_chunk_written_is_known() {
        let (w, _) = crate::fixture::build(crate::ACCEPTANCE_SEED);
        for (name, _) in chunks(&w) {
            assert!(KNOWN_CHUNKS.contains(&name), "{name}");
        }
        let src = include_str!("persist.rs");
        for line in src.lines() {
            let t = line.trim_start();
            if let Some(rest) = t.strip_prefix("out.push((\"") {
                let name = rest.split('"').next().unwrap_or("");
                assert!(KNOWN_CHUNKS.contains(&name), "{name}");
            }
        }
    }
}
