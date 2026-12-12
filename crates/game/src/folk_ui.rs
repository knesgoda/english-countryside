//! Inspector text for people and households (SYS-08): today's itinerary with
//! planned and actual times, wellbeing and what drives it, family, and what
//! went wrong. Text only; the sim owns every fact shown here.

use ec_sim::model::*;
use ec_sim::World as SimWorld;
use ec_sim_core::ids::{BuildingId, ResidentId};
use ec_sim_core::time::{day_of, fmt_clock};

/// What one wellbeing factor means, in words.
pub fn factor_words(r: &Resident, f: &Factor) -> &'static str {
    let up = f.score > 0;
    match f.kind {
        FactorKind::Home => "has a home",
        FactorKind::Food => {
            if up {
                "ate well"
            } else {
                "went hungry"
            }
        }
        FactorKind::Work => match (up, is_retired(r.age), school_age(r.age)) {
            (true, true, _) => "enjoying retirement",
            (true, _, true) => "has a school place",
            (true, ..) => "has work",
            (false, _, true) => "no school place",
            (false, ..) => "looking for work",
        },
        FactorKind::Commute => "long walk to work",
        FactorKind::Care => "trouble with childcare",
        FactorKind::Services => {
            if up {
                "shop within reach"
            } else {
                "no shop or school within reach"
            }
        }
        FactorKind::Social => {
            if up {
                "seeing people"
            } else {
                "lonely"
            }
        }
        FactorKind::Money => "short of money",
        FactorKind::Missed => "plans fell through",
        FactorKind::Housing => "damp or cold home",
    }
}

fn names(w: &SimWorld, ids: &[ResidentId]) -> String {
    ids.iter()
        .map(|i| w.resident(*i).name.clone())
        .collect::<Vec<_>>()
        .join(", ")
}

/// Full inspector text for one person.
pub fn person_text(w: &SimWorld, rid: ResidentId) -> String {
    let Some(r) = w.residents.get(rid.index()) else {
        return "That person is not here.".into();
    };
    let hh = &w.households[r.household.index()];
    let now = match &r.state {
        ResState::At(p) => match w.bus.waiter(rid) {
            Some(_) => r.last_note.clone(),
            None if w.rail.waiting.iter().any(|x| x.who == rid) => r.last_note.clone(),
            None => format!("at {}", w.place(*p).name),
        },
        ResState::Walking(t) => {
            let dog = w
                .dog_with(rid)
                .map(|d| format!(", with {} the dog", w.dogs[d.index()].name))
                .unwrap_or_default();
            match w
                .walker_wait_line(rid)
                .or_else(|| w.on_stairs_line(rid))
                .or_else(|| w.walker_replan_line(rid))
            {
                Some(l) => format!("{}{dog}\n  {l}", t.purpose.towards(&w.place(t.to).name)),
                None => format!(
                    "{}{dog} (arrives {})",
                    t.purpose.towards(&w.place(t.to).name),
                    fmt_clock(t.arrive)
                ),
            }
        }
        ResState::Driving(t) => format!(
            "driving to {} (arrives {}){}",
            w.place(t.to).name,
            fmt_clock(t.arrive),
            w.driver_wait_line(rid)
                .map(|l| format!("\n  {l}"))
                .unwrap_or_default()
        ),
        ResState::Riding { bus, to, .. } => format!(
            "on the county bus ({bus}) to {} (due {}){}",
            w.place(*to).name,
            fmt_clock(w.ride_due(*bus, *to)),
            w.mover_wait_line(MoverId::Bus(*bus))
                .map(|l| format!("\n  {l}"))
                .unwrap_or_default()
        ),
        ResState::Train { run, to, .. } => w.train_line(*run, *to),
        ResState::WithCart { .. } => "working with a cart".into(),
        ResState::Gone => "no longer in the village".into(),
        ResState::Care { .. } => w
            .care_line(Actor::Resident(rid))
            .unwrap_or_else(|| "in the care of the emergency services".into()),
        ResState::Crew { unit } => format!(
            "on call, out with {}: {}",
            w.emergency.responders[unit.index()].name,
            w.engine_doing(&w.emergency.responders[unit.index()])
        ),
        ResState::Patient { call } => w
            .medical
            .calls
            .get(*call as usize)
            .map(|c| w.call_line(c))
            .unwrap_or_else(|| "in the ambulance service's care".into()),
    };
    // Stopped at the scene of a collision, or out in the road on a scripted
    // fault (T-31): that, before anything.
    let now = if w.at_scene(Actor::Resident(rid)) {
        format!(
            "{}\n  (otherwise {now})",
            w.care_line(Actor::Resident(rid)).unwrap_or_default()
        )
    } else {
        match w.in_road_line(Actor::Resident(rid)) {
            Some(l) => format!("{l}\n  (otherwise {now})"),
            None => now,
        }
    };
    let role = r
        .job
        .map(|j| {
            let j = &w.jobs[j.index()];
            let at = if w.is_region(j.place) { "in" } else { "at" };
            format!("{} {at} {}", j.title, w.place(j.place).name)
        })
        .or_else(|| r.school.map(|s| format!("pupil at {}", w.place(s).name)))
        .unwrap_or_else(|| {
            if r.seeking_work {
                "looking for work".into()
            } else {
                "none".into()
            }
        });
    let mut s = format!(
        "PERSON {}  {} ({}, {})\n{}  home {}\nDoes: {role}\nNow: {now}\n",
        r.id,
        r.name,
        r.age,
        stage_label(r.age),
        hh.name,
        w.place(r.home).name,
    );
    // Birthday, a baby on the way, waiting for a home, or how they left.
    for l in w.life_story(rid) {
        s.push_str(&l);
        s.push('\n');
    }
    // After a collision: hurt today, home again, or killed (SYS-27).
    if !w.at_scene(Actor::Resident(rid)) && !matches!(r.state, ResState::Care { .. }) {
        if let Some(l) = w.care_line(Actor::Resident(rid)) {
            s.push_str(&l);
            s.push('\n');
        }
    }
    // A first responder: their evening on duty, or the call they are on.
    if let Some(l) = w.volunteer_line(rid) {
        s.push_str(&l);
        s.push('\n');
    }
    if let Some(ci) = w.cfr_call(rid) {
        s.push_str(&format!(
            "Answering: {}\n",
            w.call_line(&w.medical.calls[ci])
        ));
    }
    // Their GP, and any appointment (SYS-11).
    if r.state != ResState::Gone {
        for l in w.health_lines(rid) {
            s.push_str(&l);
            s.push('\n');
        }
    }
    let gone = r.state == ResState::Gone;
    // Wellbeing and the reasons for it, biggest first. (Someone who died or
    // moved away shows their story and family only.)
    if !gone {
        s.push_str(&format!("Wellbeing {}/100", r.wellbeing / 10));
        if r.factors.is_empty() {
            s.push_str(" (settling in)\n");
        } else {
            s.push('\n');
            for f in r.factors.iter().take(4) {
                s.push_str(&format!("  {:+} {}\n", f.score / 10, factor_words(r, f)));
            }
        }
    }
    // Family, in and beyond the household.
    if !r.kin.is_empty() {
        let fam: Vec<String> = r
            .kin
            .iter()
            .map(|k| {
                let o = w.resident(k.who);
                let away = match w.life.archived(k.who).map(|a| a.how) {
                    Some(ec_sim::life::Departure::Died) => ", died",
                    Some(ec_sim::life::Departure::MovedAway) => ", moved away",
                    None if o.household != r.household => ", lives elsewhere",
                    None => "",
                };
                format!("{} ({}{away})", o.name, k.rel.inverse().label())
            })
            .collect();
        s.push_str(&format!("Family: {}\n", fam.join(", ")));
    }
    if gone {
        return s;
    }
    // Today, planned against what happened.
    let today = day_of(w.tick);
    if r.plan_day == today {
        s.push_str(&format!("Today (up at {}):\n", fmt_clock(r.wake_at)));
    } else if r.itinerary.is_empty() {
        s.push_str("Today: not planned yet\n");
    } else {
        s.push_str("Today: not planned yet. Last plan:\n");
    }
    let mut from = r.home;
    for st in r.itinerary.iter().take(9) {
        let with = st
            .with
            .map(|x| format!(" with {}", w.resident(x).name))
            .unwrap_or_default();
        // Late: well after the time the planner allowed for the way there.
        let by_bus = w.is_bus_leg(from, st.dest) && w.rides_bus(rid);
        let due = w.reach_at(from, st.dest, r.home, by_bus, st.at);
        let how = if !st.note.is_empty() {
            format!(": {}", st.note)
        } else {
            match st.done {
                Some(t) if t > due + 20 * 60 => format!(" (got there {}, late)", fmt_clock(t)),
                Some(t) => format!(" (got there {})", fmt_clock(t)),
                None => String::new(),
            }
        };
        let mode = if by_bus { "taking the bus" } else { "driving" };
        let what = if w.is_region(st.dest) && st.purpose == Purpose::Work {
            format!("{mode} to work in {}", w.place(st.dest).name)
        } else if w.is_region(from) && st.dest == r.home {
            format!("{mode} home to {}", w.place(st.dest).name)
        } else if w.is_region(from) && by_bus {
            format!(
                "taking the bus back, then {}",
                st.purpose.towards(&w.place(st.dest).name)
            )
        } else {
            st.purpose.towards(&w.place(st.dest).name)
        };
        s.push_str(&format!(" {} {what}{with}{how}\n", fmt_clock(st.at)));
        from = st.dest;
    }
    if !r.exceptions.is_empty() {
        s.push_str("Went wrong lately:\n");
        for (t, e) in r.exceptions.iter().rev().take(4) {
            s.push_str(&format!(" day {} {} {e}\n", day_of(*t), fmt_clock(*t)));
        }
    }
    s
}

/// One line per household living in building `b`.
pub fn household_lines(w: &SimWorld, b: BuildingId) -> Vec<String> {
    let mut v = Vec::new();
    for p in w.places.iter().filter(|p| p.building == b) {
        for hh in w
            .households
            .iter()
            .filter(|h| h.home == p.id && !h.members.is_empty())
        {
            let avg = hh
                .members
                .iter()
                .map(|m| w.resident(*m).wellbeing)
                .sum::<i64>()
                / hh.members.len().max(1) as i64;
            v.push(format!(
                " {}: {} (wellbeing {}), larder {}, to buy {}, \u{a3}{}.{:02}",
                hh.name,
                names(w, &hh.members),
                avg / 10,
                hh.pantry_units,
                hh.shop_list,
                hh.cash_p / 100,
                hh.cash_p % 100
            ));
            for l in w.budget_lines(hh.id) {
                v.push(format!("   {l}"));
            }
            for l in w.car_lines(hh.id) {
                v.push(format!("   {l}"));
            }
            if let Some(l) = w.household_visitor_line(hh.id) {
                v.push(format!("   {l}"));
            }
            for d in w.dogs.iter().filter(|d| d.household == hh.id && !d.gone) {
                v.push(format!("   {}", w.dog_line(d.id)));
            }
            if let Some(e) = w.life.expecting.iter().find(|e| e.household == hh.id) {
                v.push(format!(
                    "   Expecting a baby ({})",
                    ec_sim::life::birthday_label(ec_sim::life::day_of_year(e.due_day))
                ));
            }
        }
    }
    v
}

/// People who live in or are now inside building `b`, for the P key.
pub fn people_here(w: &SimWorld, b: BuildingId) -> Vec<ResidentId> {
    let mut v: Vec<ResidentId> = w
        .residents
        .iter()
        .filter(|r| r.state != ResState::Gone)
        .filter(|r| {
            w.place(r.home).building == b
                || matches!(r.state, ResState::At(p) if w.place(p).building == b)
        })
        .map(|r| r.id)
        .collect();
    v.sort();
    v.dedup();
    v
}

/// Village-wide summary: where people are, average wellbeing, the most
/// common worry, and how many things went wrong today.
pub fn village_folk_lines(w: &SimWorld) -> Vec<String> {
    if w.residents.is_empty() {
        return vec![];
    }
    let mut home = 0;
    let mut work = 0;
    let mut school = 0;
    let mut out = 0;
    let mut walking = 0;
    let mut driving = 0;
    let mut on_bus = 0;
    let here = || w.residents.iter().filter(|r| r.state != ResState::Gone);
    for r in here() {
        match &r.state {
            ResState::At(p) => {
                let pl = w.place(*p);
                if *p == r.home {
                    home += 1;
                } else if r.job.is_some_and(|j| w.jobs[j.index()].place == *p) {
                    work += 1;
                } else if pl.kind == PlaceKind::School {
                    school += 1;
                } else {
                    out += 1;
                }
            }
            ResState::Driving(_) => driving += 1,
            ResState::Riding { .. } | ResState::Train { .. } => on_bus += 1,
            _ => walking += 1,
        }
    }
    let n = (w.population() as i64).max(1);
    let avg = here().map(|r| r.wellbeing).sum::<i64>() / n;
    let mut worries: std::collections::BTreeMap<&'static str, u32> = Default::default();
    for r in here() {
        if let Some(f) = r
            .factors
            .iter()
            .filter(|f| f.score < 0)
            .min_by_key(|f| f.score)
        {
            *worries.entry(factor_words(r, f)).or_default() += 1;
        }
    }
    let worry = worries
        .iter()
        .max_by_key(|(k, c)| (**c, std::cmp::Reverse(**k)))
        .map(|(k, c)| format!("{k} ({c} people)"))
        .unwrap_or_else(|| "none".into());
    let today = day_of(w.tick);
    let wrong = w
        .residents
        .iter()
        .filter(|r| r.state != ResState::Gone)
        .flat_map(|r| r.exceptions.iter())
        .filter(|e| day_of(e.0) == today)
        .count();
    vec![
        if driving > 0 || on_bus > 0 {
            format!("People: {home} at home, {work} at work, {school} at school, {out} out, {walking} walking, {driving} driving, {on_bus} on the bus or train")
        } else {
            format!("People: {home} at home, {work} at work, {school} at school, {out} out, {walking} walking")
        },
        format!("Wellbeing: average {}/100   main worry: {worry}", avg / 10),
        format!("Went wrong today: {wrong} (click a person to see why)"),
    ]
}
