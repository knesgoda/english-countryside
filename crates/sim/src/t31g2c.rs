//! T-31 at G2, part 3 (SYS-27 COL-03): a blocked road and busy services.
//! The same street, driver and neighbour as parts 1 and 2, with a back
//! lane added behind the north row so that there is a way round. Drivers
//! go round an open scene when they can and wait behind the cordon when
//! they cannot; when every ambulance or police car in the county is busy,
//! the next county sends one.

use crate::acceptance::Check;
use crate::emergency::{Hurt, Service, Stage};
use crate::geo::EdgeKind;
use crate::model::*;
use crate::t31g2::{
    check, keep, mins, note_at, play, track_of, Act, G2Report, Plan, Run, Split, G2,
};
use crate::world::World;
use ec_sim_core::ids::*;
use ec_sim_core::time::{fmt_tick, TICKS_PER_DAY, TICKS_PER_HOUR, TICKS_PER_MINUTE};
use ec_sim_core::{PosMm, Tick};

const MIN: Tick = TICKS_PER_MINUTE;
const HOUR: Tick = TICKS_PER_HOUR;
const DAY: Tick = TICKS_PER_DAY;

/// The back lane: up from the street at -265 m, along 40 m behind the
/// north row, and down again at -90 m.
const LANE_Y_M: i64 = 40;
const LANE_WEST_M: i64 = -265;
const LANE_EAST_M: i64 = -90;

/// The part 1 street with the back lane, and Robin's step-out worked out
/// again on it.
pub fn with_lane(seed: u64) -> (G2, Vec<EdgeId>) {
    let mut g = crate::t31g2::build(seed);
    let before = g.f.w.graph.edges.len();
    {
        let w = &mut g.f.w;
        let road = crate::t31::road;
        road(
            w,
            (LANE_WEST_M, 0),
            (LANE_WEST_M, LANE_Y_M),
            EdgeKind::Street,
            false,
        );
        road(
            w,
            (LANE_WEST_M, LANE_Y_M),
            (LANE_EAST_M, LANE_Y_M),
            EdgeKind::Street,
            false,
        );
        road(
            w,
            (LANE_EAST_M, LANE_Y_M),
            (LANE_EAST_M, 0),
            EdgeKind::Street,
            false,
        );
    }
    let gr = &g.f.w.graph;
    let lane: Vec<EdgeId> = gr.edges[before..]
        .iter()
        .filter(|e| {
            !e.removed
                && e.kind == EdgeKind::Street
                && (gr.node(e.a).pos.y > 1_000 || gr.node(e.b).pos.y > 1_000)
        })
        .map(|e| e.id)
        .collect();
    // Only Robin's step-out is used on this street (the family and the
    // dog are on the street with no lane).
    g.hit = crate::t31g2::no_time_to_stop(&g.f);
    (g, lane)
}

/// The first watched second a westbound vehicle's front is at or past `x`
/// (mm) on the street.
fn reaches_west(track: &[(Tick, PosMm)], x: i64) -> Option<Tick> {
    track
        .iter()
        .find(|(_, p)| p.x <= x && p.y.abs() < 5_000)
        .map(|(t, _)| *t)
}

/// Seconds a vehicle stood still on the village street before `until`
/// (not counting where it parked at the end).
fn stood(track: &[(Tick, PosMm)], until: Tick) -> Vec<(Tick, PosMm)> {
    let parked = track.last().map(|p| p.1);
    track
        .windows(2)
        .filter(|p| {
            p[0].1 == p[1].1 && p[1].0 < until && p[1].1.x.abs() < 290_000 && Some(p[1].1) != parked
        })
        .map(|p| p[1])
        .collect()
}

fn cleared(w: &World, ci: usize) -> Option<Tick> {
    w.emergency.cases.get(ci).and_then(|c| c.scene.cleared)
}

/// When the neighbour got home (the last watched second of their car).
fn home_at(run: &Run, g: &G2) -> Option<Tick> {
    let w = &run.w;
    (w.resident(g.oncoming).state == ResState::At(g.oncoming_home))
        .then(|| {
            track_of(run, MoverId::Car(g.oncoming_car))
                .last()
                .map(|p| p.0)
        })
        .flatten()
}

fn on_lane(track: &[(Tick, PosMm)]) -> bool {
    track.iter().any(|(_, p)| p.y > (LANE_Y_M - 5) * 1000)
}

pub fn report(seed: u64) -> G2Report {
    let (g, lane) = with_lane(seed);
    let base = crate::t31g2::build(seed);
    let mut rep = G2Report {
        seed,
        ..Default::default()
    };
    let mut bad: Vec<String> = Vec::new();
    let (hx, robin, tc) = g.hit;
    let robin_a = Actor::Resident(robin);
    let t_hit = tc - 3;
    let lane_name = g.f.w.graph.edge(lane[1]).label.clone();
    rep.notes.push(format!(
        "The street of parts 1 and 2 with a back lane ({lane_name}) from {LANE_WEST_M} m up behind the north row to {LANE_EAST_M} m. Robin steps out at {hx} m at {}; the neighbour's home is at {} m, west of the scene, and they come home from the towns along the street from the east (a {} min drive on the county road). Help from the next county: asked after {} min with every county vehicle busy; {} min on blue lights to the village; {} min back afterwards.",
        fmt_tick(t_hit),
        g.f.north[0].0,
        crate::transport::REGION_LEG / MIN,
        crate::aid::AID_AFTER / MIN,
        crate::aid::AID_LEG / MIN,
        crate::aid::AID_HOME / MIN,
    ));

    // ------------------------------------------------ R1 a way round
    let plan_r1 = Plan {
        name: "A way round",
        what: "Robin steps out and is badly hurt; the neighbour drives home from the towns 5 minutes later while the scene is open",
        harm: true,
        scripted: vec![Hurt::Serious],
        acts: vec![
            (t_hit, Act::StepOut(vec![robin_a])),
            (t_hit + 5 * MIN, Act::Drive(g.oncoming, g.oncoming_home)),
        ],
        peek: None,
        end: t_hit + 4 * HOUR,
    };
    let r1 = play(&g, &plan_r1, &Split::Seconds);
    let r1_home = home_at(&r1, &g);
    {
        let w = &r1.w;
        let tr = track_of(&r1, MoverId::Car(g.oncoming_car));
        let clr = cleared(w, 0);
        let stopped = stood(&tr, clr.unwrap_or(Tick::MAX));
        let note = note_at(w, 0, "another way round");
        let n = w.detours.went_round.first().copied().unwrap_or(0);
        let extra = w.detours.extra_m.first().copied().unwrap_or(0);
        rep.checks.push(check(
            "A way round: a driver setting off for home while the scene is open plans round it by the back lane, never stops in the street, and is home before the scene is cleared",
            on_lane(&tr)
                && stopped.is_empty()
                && r1_home.zip(clr).is_some_and(|(h, c)| h < c)
                && n == 1
                && note.is_some(),
            format!(
                "home at {} (scene cleared {}); by the lane: {}; stood still {} s; {} driver(s) went round, {} m further",
                r1_home.map(fmt_tick).unwrap_or_default(),
                clr.map(fmt_tick).unwrap_or_default(),
                if on_lane(&tr) { "yes" } else { "no" },
                stopped.len(),
                n,
                extra
            ),
        ));
        // The services are not sent round: they go to the scene.
        let c = w.emergency.cases.first();
        let arrived: Vec<String> = c
            .map(|c| {
                c.needs
                    .iter()
                    .map(|n| {
                        let name = n
                            .unit
                            .map(|u| w.emergency.responders[u.index()].name.clone())
                            .unwrap_or_default();
                        format!(
                            "{name} {}",
                            n.arrived
                                .zip(c.reported)
                                .map(|(a, r)| mins(a - r))
                                .unwrap_or("-".into())
                        )
                    })
                    .collect()
            })
            .unwrap_or_default();
        let all_came = c.is_some_and(|c| c.needs.iter().all(|n| n.arrived.is_some()));
        // The same on the street with no lane.
        let mut plan_b = plan_r1.clone();
        plan_b.acts = vec![
            (
                t_hit_of(&base),
                Act::StepOut(vec![Actor::Resident(base.hit.1)]),
            ),
            (
                t_hit_of(&base) + 5 * MIN,
                Act::Drive(base.oncoming, base.oncoming_home),
            ),
        ];
        let rb = play(&base, &plan_b, &Split::Jump);
        let p1: Vec<String> = rb.w.emergency.cases[0]
            .needs
            .iter()
            .map(|n| {
                n.arrived
                    .zip(rb.w.emergency.cases[0].reported)
                    .map(|(a, r)| mins(a - r))
                    .unwrap_or("-".into())
            })
            .collect();
        let p1 = p1.join(", ");
        rep.checks.push(check(
            "The ambulance and the police are not sent round: they come along the street to the scene as before",
            all_came && arrived.len() == 2,
            format!(
                "after the call: {}; part 1 (no lane): {p1}",
                arrived.join(", ")
            ),
        ));
    }
    keep(&mut rep, &mut bad, plan_r1.name, plan_r1.what, &r1);

    // ------------------------------------------------ R2 no way round
    let mut plan_r2 = plan_r1.clone();
    plan_r2.name = "No way round";
    plan_r2.what = "The same, but the back lane is closed for works when it happens: no way round";
    plan_r2
        .acts
        .insert(1, (t_hit + 1, Act::Works(lane[1], 240)));
    let r2 = play(&g, &plan_r2, &Split::Seconds);
    let r2_home = home_at(&r2, &g);
    {
        let w = &r2.w;
        let tr = track_of(&r2, MoverId::Car(g.oncoming_car));
        let clr = cleared(w, 0);
        let stopped = stood(&tr, clr.unwrap_or(Tick::MAX));
        let scene_x = w
            .emergency
            .cases
            .first()
            .map(|c| c.scene.pos.x)
            .unwrap_or(0);
        let short = stopped.first().map(|(_, p)| p.x - scene_x).unwrap_or(0);
        let n = w.detours.went_round.first().copied().unwrap_or(0);
        rep.checks.push(check(
            "No way round (the back lane closed for works): the driver waits behind the cordon and goes home once the scene is cleared",
            !on_lane(&tr)
                && stopped.len() > 60
                && short >= crate::emergency::CORDON_MM - 1_000
                && r2_home.zip(clr).is_some_and(|(h, c)| h > c)
                && n == 0,
            format!(
                "waited {} s with its front {} m from the scene; home at {} (scene cleared {}); going round saved {} min",
                stopped.len(),
                short / 1000,
                r2_home.map(fmt_tick).unwrap_or_default(),
                clr.map(fmt_tick).unwrap_or_default(),
                r1_home
                    .zip(r2_home)
                    .map(|(a, b)| ((b - a) / MIN).to_string())
                    .unwrap_or("-".into())
            ),
        ));
    }
    keep(&mut rep, &mut bad, plan_r2.name, plan_r2.what, &r2);

    // ------------------------------------------------ R3 set off before
    // The neighbour sets off from the towns as the driver sets off, so
    // they are on the county road when it happens: word gets round.
    let plan_r3 = Plan {
        name: "Set off before it happened",
        what: "The neighbour sets off home from the towns half a minute before Robin is hit, planning the usual way along the street",
        harm: true,
        scripted: vec![Hurt::Serious],
        acts: vec![
            (g.f.t0, Act::Drive(g.oncoming, g.oncoming_home)),
            (t_hit, Act::StepOut(vec![robin_a])),
        ],
        peek: None,
        end: t_hit + 4 * HOUR,
    };
    let r3 = play(&g, &plan_r3, &Split::Seconds);
    {
        let w = &r3.w;
        let tr = track_of(&r3, MoverId::Car(g.oncoming_car));
        let impact = w.emergency.cases.first().map(|c| c.at).unwrap_or(0);
        let clr = cleared(w, 0);
        let stopped = stood(&tr, clr.unwrap_or(Tick::MAX));
        let home = home_at(&r3, &g);
        let n = w.detours.went_round.first().copied().unwrap_or(0);
        rep.checks.push(check(
            "Set off before it happened: a driver already on the way is told and goes round",
            g.f.t0 < impact
                && on_lane(&tr)
                && stopped.is_empty()
                && home.zip(clr).is_some_and(|(h, c)| h < c)
                && n == 1,
            format!(
                "set off {}, Robin hit {}; by the lane: {}; stood still {} s; home at {}",
                fmt_tick(g.f.t0),
                fmt_tick(impact),
                if on_lane(&tr) { "yes" } else { "no" },
                stopped.len(),
                home.map(fmt_tick).unwrap_or_default()
            ),
        ));
    }
    keep(&mut rep, &mut bad, plan_r3.name, plan_r3.what, &r3);

    // ------------------------------------------------ R4 lane reopens
    // The back lane is closed for works when the neighbour plans the drive
    // (so they plan the usual way) and opens just after they come onto the
    // street: they turn off at the lane's junction.
    let opens = t_hit + 11 + 25 * MIN;
    let mut plan_r4 = plan_r1.clone();
    plan_r4.name = "The lane opens on the way";
    plan_r4.what = "As 'A way round', but the back lane is closed for works until just after the neighbour comes onto the street";
    plan_r4
        .acts
        .insert(1, (t_hit + 11, Act::Works(lane[1], 25)));
    let r4 = play(&g, &plan_r4, &Split::Seconds);
    {
        let w = &r4.w;
        let tr = track_of(&r4, MoverId::Car(g.oncoming_car));
        let at_open = tr.iter().find(|(t, _)| *t >= opens).map(|(_, p)| p.x);
        let clr = cleared(w, 0);
        let stopped = stood(&tr, clr.unwrap_or(Tick::MAX));
        let home = home_at(&r4, &g);
        let n = w.detours.went_round.first().copied().unwrap_or(0);
        rep.checks.push(check(
            "The lane opens while a driver is on the street heading for the cordon: they turn off at the lane's junction and go round",
            at_open.is_some_and(|x| x > LANE_EAST_M * 1000)
                && on_lane(&tr)
                && stopped.is_empty()
                && home.zip(clr).is_some_and(|(h, c)| h < c)
                && n == 1,
            format!(
                "at {} m when the lane opened ({}); by the lane: {}; stood still {} s; home at {}",
                at_open.map(|x| x / 1000).unwrap_or(0),
                fmt_tick(opens),
                if on_lane(&tr) { "yes" } else { "no" },
                stopped.len(),
                home.map(fmt_tick).unwrap_or_default()
            ),
        ));
    }
    keep(&mut rep, &mut bad, plan_r4.name, plan_r4.what, &r4);

    // ------------------------------------------------ A1 ambulance help
    let fam: Vec<Actor> = base.family.iter().map(|r| Actor::Resident(*r)).collect();
    let plan_a = Plan {
        name: "An ambulance from the next county",
        what: "The family of three step out together and are all badly hurt; the county has two ambulances",
        harm: true,
        scripted: vec![Hurt::Serious; 3],
        acts: vec![(base.family_t, Act::StepOut(fam))],
        peek: Some(base.family_t + 3 * HOUR),
        end: base.family_t + 13 * DAY,
    };
    let a = play(&base, &plan_a, &Split::Seconds);
    {
        let w = &a.w;
        let c = &w.emergency.cases[0];
        let call = c.reported.unwrap_or(0);
        let amb: Vec<&crate::emergency::Need> = c
            .needs
            .iter()
            .filter(|n| n.service == Service::Ambulance)
            .collect();
        let aid: Vec<&crate::emergency::Need> = amb
            .iter()
            .copied()
            .filter(|n| n.unit.is_some_and(|u| w.is_aid(u)))
            .collect();
        let asked = note_at(w, 0, "the next county asked");
        let third = aid.first();
        rep.checks.push(check(
            "Every ambulance in the county busy: after 10 minutes the next county is asked and sends one, which gets there in well under the 87 minutes the third casualty waited before (Section 14)",
            amb.len() == 3
                && aid.len() == 1
                && asked == Some(call + crate::aid::AID_AFTER)
                && third.is_some_and(|n| n.arrived.is_some_and(|t| t - call < 60 * MIN)),
            format!(
                "asked {}; {} sent {}, there after {} min",
                asked.map(fmt_tick).unwrap_or_default(),
                third
                    .and_then(|n| n.unit)
                    .map(|u| w.emergency.responders[u.index()].name.clone())
                    .unwrap_or_default(),
                third.and_then(|n| n.sent).map(fmt_tick).unwrap_or_default(),
                third
                    .and_then(|n| n.arrived)
                    .map(|t| mins(t - call))
                    .unwrap_or_default()
            ),
        ));
        let u = third.and_then(|n| n.unit);
        let r = u.map(|u| &w.emergency.responders[u.index()]);
        let peek_stage = u.and_then(|u| {
            a.peek
                .as_ref()
                .map(|p| p.emergency.responders[u.index()].phase)
        });
        let all_home = base
            .family
            .iter()
            .all(|r| matches!(w.resident(*r).state, ResState::At(_)));
        let home_by: Vec<String> = c
            .notes
            .iter()
            .filter(|n| n.text.contains("to bring them home"))
            .map(|n| n.text.clone())
            .collect();
        let county_only = home_by.len() == 3 && home_by.iter().all(|t| !t.contains("next county"));
        rep.checks.push(check(
            "The next county's ambulance takes its patient to hospital and goes back to its own county; only the county's own ambulances bring people home",
            r.is_some_and(|r| r.jobs == 1 && r.phase == Stage::Base)
                && peek_stage == Some(Stage::Base)
                && note_at(w, 0, "took Poppy Fairley to hospital").is_some()
                && county_only
                && all_home
                && w.emergency.stats.home_again == 3,
            format!(
                "{}: {} job, at base in the next county three hours later: {}; brought home by {}",
                r.map(|r| r.name.clone()).unwrap_or_default(),
                r.map(|r| r.jobs).unwrap_or(0),
                if peek_stage == Some(Stage::Base) { "yes" } else { "no" },
                home_by
                    .iter()
                    .map(|t| t.split(" collecting").next().unwrap_or("").to_string())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        ));
    }
    keep(&mut rep, &mut bad, plan_a.name, plan_a.what, &a);

    // ------------------------------------------------ P police help
    // Robin badly hurt (the police car stays until the ambulance has them,
    // then goes back to the towns); the neighbour comes home along the
    // street (no lane here) and Kit, from a cottage on the south side (the
    // side they drive on), steps out in front of them.
    let (kit_x, kit) = base.f.south[9];
    let kit_a = Actor::Resident(kit);
    let first = vec![
        (
            t_hit_of(&base),
            Act::StepOut(vec![Actor::Resident(base.hit.1)]),
        ),
        (
            t_hit_of(&base) + 5 * MIN,
            Act::Drive(base.oncoming, base.oncoming_home),
        ),
    ];
    let probe = Plan {
        name: "",
        what: "",
        harm: true,
        scripted: vec![Hurt::Serious, Hurt::Serious],
        acts: first.clone(),
        peek: None,
        end: t_hit_of(&base) + 40 * MIN,
    };
    let pr = play(&base, &probe, &Split::Seconds);
    let reach = reaches_west(
        &track_of(&pr, MoverId::Car(base.oncoming_car)),
        kit_x * 1000,
    )
    .expect("the neighbour passes Kit's house");
    let mut plan_p = None;
    for lead in -3..15i64 {
        let mut acts = first.clone();
        acts.push(((reach as i64 - lead) as Tick, Act::StepOut(vec![kit_a])));
        let p = Plan {
            name: "A police car from the next county",
            what: "Robin is badly hurt; while the police car is busy with that, the neighbour comes home along the street and Kit steps out in front of them and is badly hurt too",
            harm: true,
            scripted: vec![Hurt::Serious, Hurt::Serious],
            acts,
            peek: None,
            end: t_hit_of(&base) + 6 * HOUR,
        };
        let run = play(&base, &p, &Split::Jump);
        if run.w.emergency.cases.len() == 2
            && run.w.emergency.cases[1]
                .casualties
                .iter()
                .any(|x| x.actor == kit_a && x.hurt == Hurt::Serious)
        {
            plan_p = Some(p);
            break;
        }
    }
    let plan_p = plan_p.expect("a moment for Kit to step out in front of the neighbour");
    let p = play(&base, &plan_p, &Split::Seconds);
    {
        let w = &p.w;
        let c = &w.emergency.cases[1];
        let call = c.reported.unwrap_or(0);
        let pol: Vec<&crate::emergency::Need> = c
            .needs
            .iter()
            .filter(|n| n.service == Service::Police)
            .collect();
        let n = pol.first();
        let from_aid = n.and_then(|n| n.unit).is_some_and(|u| w.is_aid(u));
        let asked = note_at(w, 1, "the next county asked");
        let decided = w
            .police
            .investigations
            .iter()
            .filter(|v| v.decided.is_some())
            .count();
        rep.checks.push(check(
            "Two collisions and one police car: the second waits, says why, and after 10 minutes the next county's police car comes; both are investigated and cleared",
            pol.len() == 1
                && from_aid
                && note_at(w, 1, "the police must wait").is_some()
                && asked == Some(call + crate::aid::AID_AFTER)
                && decided == 2
                && w.emergency.cases.iter().all(|c| c.scene.cleared.is_some()),
            format!(
                "second call {}; asked the next county {}; {} there after {} min; {} investigations decided; both scenes cleared: {}",
                fmt_tick(call),
                asked.map(fmt_tick).unwrap_or_default(),
                n.and_then(|n| n.unit)
                    .map(|u| w.emergency.responders[u.index()].name.clone())
                    .unwrap_or_default(),
                n.and_then(|n| n.arrived).map(|t| mins(t - call)).unwrap_or_default(),
                decided,
                if w.emergency.cases.iter().all(|c| c.scene.cleared.is_some()) {
                    "yes"
                } else {
                    "no"
                }
            ),
        ));
    }
    keep(&mut rep, &mut bad, plan_p.name, plan_p.what, &p);

    // ------------------------------------------------ saves for pictures
    // The neighbour on the back lane, and the next county's ambulance just
    // pulled up at the family's.
    let lane_t = track_of(&r1, MoverId::Car(g.oncoming_car))
        .iter()
        .find(|(_, p)| p.y > (LANE_Y_M - 5) * 1000)
        .map(|p| p.0);
    let aid_t = a.w.emergency.cases[0]
        .needs
        .iter()
        .find(|n| n.unit.is_some_and(|u| a.w.is_aid(u)))
        .and_then(|n| n.arrived);
    for (slug, gw, plan, t) in [
        ("going_round", &g, &plan_r1, lane_t),
        (
            "next_county_ambulance",
            &base,
            &plan_a,
            aid_t.map(|t| t + 30),
        ),
    ] {
        if let Some(t) = t {
            let mut p = plan.clone();
            p.peek = None;
            p.end = t;
            let run = play(gw, &p, &Split::Jump);
            rep.snaps.push((slug.into(), t, run.w.save_string()));
        }
    }

    // ------------------------------------------------ S splits and saves
    let mut plan_s = plan_r1.clone();
    plan_s.end = t_hit + 2 * HOUR;
    let s1 = play(&g, &plan_s, &Split::Jump);
    let s2 = play(&g, &plan_s, &Split::Seconds);
    let at: Vec<Tick> = [6 * MIN, 25 * MIN + 20, 26 * MIN, 40 * MIN]
        .iter()
        .map(|d| t_hit + d)
        .collect();
    let s3 = play(&g, &plan_s, &Split::Saves(at));
    let mut plan_s2 = plan_a.clone();
    plan_s2.end = base.family_t + 2 * DAY;
    plan_s2.peek = None;
    let s4 = play(&base, &plan_s2, &Split::Jump);
    let at: Vec<Tick> = [12 * MIN, 20 * MIN, 45 * MIN, 90 * MIN, 3 * HOUR]
        .iter()
        .map(|d| base.family_t + d)
        .collect();
    let s5 = play(&base, &plan_s2, &Split::Saves(at));
    rep.checks.push(check(
        "A second at a time, one jump, or saved and loaded while a driver goes round and while the next county's ambulance is on its way: the same world",
        s1.hash == s2.hash && s1.hash == s3.hash && s4.hash == s5.hash,
        format!(
            "going round {:016x} / {:016x} / {:016x}; help {:016x} / {:016x}",
            s1.hash, s2.hash, s3.hash, s4.hash, s5.hash
        ),
    ));
    for r in [&s1, &s2, &s3, &s4, &s5] {
        for v in &r.violations {
            bad.push(format!("splits: {v}"));
        }
    }

    // ------------------------------------------------ K invariants
    rep.checks.push(check(
        "Nothing duplicated and nobody lost: people, cars, cases and every vehicle from the next county check out in every scenario, every step",
        bad.is_empty(),
        if bad.is_empty() {
            "every run; invariants checked every watched second and every minute after".into()
        } else {
            bad.join("; ")
        },
    ));
    rep
}

/// When Robin steps out on `g`'s street.
fn t_hit_of(g: &G2) -> Tick {
    g.hit.2 - 3
}

pub fn markdown(rep: &G2Report, build: &str, wall: &str) -> String {
    crate::t31g2::markdown_titled(
        rep,
        build,
        wall,
        "T-31 G2 part 3: a blocked road and busy services",
        "drivers go round a scene when they can; the next county helps when the county cannot",
    )
}

/// The checks, for tests.
pub fn checks(seed: u64) -> Vec<Check> {
    report(seed).checks
}
