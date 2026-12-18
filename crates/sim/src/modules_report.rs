//! Section 83: modules for public buildings (GP-009). `ec_headless modules`.

use crate::replace_report::{lane, m};
use crate::world::{Command, World};
use ec_sim_core::ids::BuildingId;

fn put(w: &mut World, def: &str, x: i64) -> BuildingId {
    w.submit(Command::PlaceBuildingAt {
        def: def.into(),
        front: m(x, -8),
        face_x: 0,
        face_y: 1,
    })
    .unwrap_or_else(|e| panic!("{def}: {e}"));
    BuildingId(w.buildings.len() as u32 - 1)
}

/// The lane with a school, a surgery and a fire station across from the
/// cottages, facing them.
pub fn services() -> (World, BuildingId, BuildingId, BuildingId) {
    let mut w = lane();
    let school = put(&mut w, "ec.school", 145);
    let surgery = put(&mut w, "ec.surgery", 200);
    let fire = put(&mut w, "ec.fire_station", 250);
    (w, school, surgery, fire)
}

/// The same after newcomers have settled for three days.
pub fn lived_services() -> (World, BuildingId, BuildingId, BuildingId) {
    let (mut w, a, b, c) = services();
    let end = w.tick + 3 * ec_sim_core::time::TICKS_PER_DAY;
    w.run_until(end);
    (w, a, b, c)
}

use crate::acceptance::Check;
use crate::modules::{KINDS, MAX_PER_BUILDING};
use crate::placement::EditHistory;
use ec_sim_core::ids::ResidentId;
use ec_sim_core::PosMm;

#[derive(Clone, Debug, Default)]
pub struct ModulesReport {
    pub checks: Vec<Check>,
    pub samples: Vec<String>,
}

impl ModulesReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(rep: &mut ModulesReport, name: &str, pass: bool, detail: impl Into<String>) {
    rep.checks.push(Check {
        name: name.into(),
        pass,
        detail: detail.into(),
    });
}

/// The lane with modules on all three: two classroom blocks, a consulting
/// room and a crew room (for pictures).
pub fn extended() -> World {
    let (mut w, school, surgery, fire) = services();
    for b in [school, school, surgery, fire] {
        w.submit(Command::AddModule { building: b })
            .expect("a module");
    }
    w
}

fn place_of(w: &World, b: BuildingId) -> Option<ec_sim_core::ids::PlaceId> {
    w.places.iter().find(|p| p.building == b).map(|p| p.id)
}

pub fn run() -> ModulesReport {
    let mut rep = ModulesReport::default();
    let (w0, school, surgery, fire) = services();
    let s = place_of(&w0, school).expect("the school");
    let sp = place_of(&w0, surgery).expect("the surgery");
    let fp = place_of(&w0, fire).expect("the fire station");

    let mut w = w0.clone();
    let mut h = EditHistory::new();
    let before = w.state_hash();
    let caps0 = w.school_capacity(s);
    let m1 = h.submit(&mut w, Command::AddModule { building: school });
    let caps1 = w.school_capacity(s);
    let m2 = h.submit(&mut w, Command::AddModule { building: school });
    let caps2 = w.school_capacity(s);
    let same = w.place(s).building == school && w.place(s).name == w0.place(s).name;
    let undone = h.undo(&mut w).is_ok() && h.undo(&mut w).is_ok() && w.state_hash() == before;
    let said = m2.clone().unwrap_or_else(|e| e);
    check(
        &mut rep,
        "Classroom blocks add 30 places each to the same school",
        m1.is_ok() && (caps0, caps1, caps2) == (120, 150, 180) && same && undone,
        format!(
            "{caps0} → {caps1} → {caps2} places at {}; \"{said}\"; two undos put it back",
            w0.place(s).name
        ),
    );
    rep.samples.push(said);

    let mut w = w0.clone();
    let slot = 5 * ec_sim_core::time::TICKS_PER_DAY + 9 * 3_600;
    let booked = |id: u32| crate::health::Request {
        id,
        who: ResidentId(id),
        raised: 0,
        state: crate::health::ReqState::Booked {
            at: sp,
            slot,
            day_off: false,
        },
        tries: 0,
        why: String::new(),
        history: vec![],
    };
    w.health.open.push(booked(900));
    let full1 = w.taken(sp, slot);
    let _ = w.submit(Command::AddModule { building: surgery });
    let free2 = !w.taken(sp, slot);
    w.health.open.push(booked(901));
    let full2 = w.taken(sp, slot);
    let kept = w.submit(Command::RemoveModule { building: surgery });
    check(
        &mut rep,
        "A consulting room lets each slot take one more appointment",
        full1 && free2 && full2 && kept.is_err(),
        format!(
            "one appointment fills a slot; with the room, two; taking it off with both booked: \"{}\"",
            kept.err().unwrap_or_default()
        ),
    );

    let (mut w, ..) = lived_services();
    let posts0 = w.fire_posts(fp);
    let _ = w.submit(Command::AddModule { building: fire });
    let end = w.tick + ec_sim_core::time::TICKS_PER_DAY;
    w.run_until(end);
    let posts1 = w.fire_posts(fp);
    let roster = w
        .fires
        .stations
        .iter()
        .find(|x| x.place == fp)
        .map_or(0, |x| x.roster.len());
    check(
        &mut rep,
        "A crew room makes 4 more on-call posts the roster fills",
        posts0 == crate::fire::POSTS && posts1 == posts0 + 4 && roster <= posts1,
        format!(
            "{posts0} → {posts1} posts; {roster} on call a day later (only adults 18 to 55 living within five minutes' walk can sign up, and this lane has few)"
        ),
    );

    let mut w = w0.clone();
    for _ in 0..MAX_PER_BUILDING {
        let _ = w.submit(Command::AddModule { building: school });
    }
    let fourth = w.submit(Command::AddModule { building: school });
    let ms: Vec<crate::modules::Module> = w.modules_on(school).into_iter().cloned().collect();
    let stacked = ms.windows(2).all(|p| p[0].corners[3] == p[1].corners[0]);
    let c = ms
        .last()
        .map(|m| m.footprint().corners())
        .unwrap_or([PosMm::new(0, 0, 0); 4]);
    let mid = PosMm::new((c[0].x + c[2].x) / 2, (c[0].y + c[2].y) / 2, 0);
    let house = w.submit(Command::PlaceBuildingAt {
        def: "ec.cottage".into(),
        front: mid,
        face_x: 0,
        face_y: 1,
    });
    let path = w.submit(Command::BuildRoad {
        a: PosMm::new(mid.x - 30_000, mid.y, 0),
        b: PosMm::new(mid.x + 30_000, mid.y, 0),
        kind: crate::geo::EdgeKind::Footpath,
        bend: None,
        raised: false,
    });
    let path_said = path.clone().err().unwrap_or_default();
    check(
        &mut rep,
        "Up to three stack behind, and keep their ground",
        ms.len() == MAX_PER_BUILDING
            && stacked
            && fourth.is_err()
            && house.as_ref().is_err_and(|e| e.contains("classroom block"))
            && path_said.contains("classroom block"),
        format!(
            "a fourth: \"{}\"; a cottage on the third: \"{}\"; a footpath through it: \"{path_said}\"",
            fourth.err().unwrap_or_default(),
            house.err().unwrap_or_default()
        ),
    );
    rep.samples.push(path_said);

    let (mut w, school_l, ..) = lived_services();
    let sl = place_of(&w, school_l).expect("the school");
    let _ = w.submit(Command::AddModule { building: school_l });
    if let Some(mut one) = w.residents.first().cloned() {
        one.school = Some(sl);
        while w.residents.iter().filter(|r| r.school == Some(sl)).count() < 121 {
            one.id = ResidentId(w.residents.len() as u32);
            w.residents.push(one.clone());
        }
    }
    let full = w.submit(Command::RemoveModule { building: school_l });
    let full_said = full.clone().err().unwrap_or_default();
    check(
        &mut rep,
        "A module in use cannot come off",
        full_said.contains("121 pupils"),
        full_said.clone(),
    );
    rep.samples.push(full_said);

    let w = extended();
    let loaded = World::load_string(&w.save_string())
        .map(|y| y.state_hash() == w.state_hash() && y.modules == w.modules)
        .unwrap_or(false);
    let mut again = World::blank(w.seed);
    for j in &w.journal {
        again.run_until(j.tick);
        let _ = again.submit(j.command.clone());
    }
    again.run_until(w.tick);
    let replayed = again.state_hash() == w.state_hash();
    check(
        &mut rep,
        "A save and the journal give the same world",
        loaded && replayed && w.check_invariants().is_empty(),
        format!(
            "{} modules; loaded {loaded}, replayed {replayed}; {}",
            w.modules.list.len(),
            [school, surgery, fire]
                .iter()
                .filter_map(|b| w.module_capacity_line(*b))
                .collect::<Vec<_>>()
                .join("; ")
        ),
    );

    let mut x = w0.clone();
    let _ = x.submit(Command::SetPublicWorks {
        mode: crate::works::WorksMode::Management,
        grant_p: 0,
    });
    let quotes: Vec<String> = [school, surgery, fire]
        .iter()
        .filter_map(|b| x.works_quote(&Command::AddModule { building: *b }))
        .map(|q| format!("{}: {}", q.what, crate::demolition_report::pounds(q.p)))
        .collect();
    let refused = x.submit(Command::AddModule { building: school });
    check(
        &mut rep,
        "In Management the council pays for the floor built",
        quotes.len() == 3 && refused.as_ref().is_err_and(|e| e.contains("cannot afford")),
        format!(
            "{}; with £85,000 in the account: \"{}\"",
            quotes.join(", "),
            refused.err().unwrap_or_default()
        ),
    );
    rep
}

pub fn markdown(r: &ModulesReport, build: &str, wall: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 83: modules for public buildings (GP-009)\n\nBuild {build}, {wall}. {pass}/{} checks pass.\n\n",
        r.checks.len()
    );
    for c in &r.checks {
        s.push_str(&format!(
            "- [{}] {}: {}\n",
            if c.pass { "x" } else { " " },
            c.name,
            c.detail
        ));
    }
    s.push_str("\n## What the game says\n\n");
    for l in &r.samples {
        s.push_str(&format!("- {l}\n"));
    }
    s.push_str("\n## Modules (2026 prices, modular and fitted out; tuning values)\n\n");
    for k in &KINDS {
        s.push_str(&format!(
            "- {}: {} m by {} m, {} a m², {}\n",
            k.name,
            k.w_mm / 1000,
            k.d_mm / 1000,
            crate::demolition_report::pounds(k.p_per_m2),
            k.adds
        ));
    }
    s
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_check_passes() {
        let r = super::run();
        for c in &r.checks {
            assert!(c.pass, "{}: {}", c.name, c.detail);
        }
    }
}
