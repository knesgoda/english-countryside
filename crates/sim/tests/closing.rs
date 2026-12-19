//! Section 94: winding down a business as its premises come down.

use ec_sim::closing_report::{run, world};
use ec_sim::model::PlaceKind;
use ec_sim::world::{Command, World};
use ec_sim_core::ids::BuildingId;
use ec_sim_core::time::{day_of, TICKS_PER_DAY, TICKS_PER_HOUR};
use ec_sim_economy::finance::Accrual;

fn building_of(w: &World, k: PlaceKind) -> BuildingId {
    w.places.iter().find(|p| p.kind == k).unwrap().building
}

#[test]
fn the_report_passes() {
    let r = run();
    for c in &r.checks {
        assert!(c.pass, "{}: {}", c.name, c.detail);
    }
}

#[test]
fn a_pub_holding_a_fete_stays_until_it_is_off_the_calendar() {
    let (mut w, _) = world();
    let pub_b = building_of(&w, PlaceKind::Pub);
    let venue = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::Pub)
        .unwrap()
        .id;
    let day = day_of(w.tick) + 3;
    w.submit(Command::ScheduleEvent {
        kind: ec_sim::calendar::Kind::Fete,
        name: "Summer fete".into(),
        venue,
        wet_venue: None,
        day,
        weekly: false,
        starts: 11 * TICKS_PER_HOUR,
        ends: 16 * TICKS_PER_HOUR,
        admission_p: 200,
        capacity: 100,
    })
    .expect("a fete");
    let r = w.submit(Command::Demolish { building: pub_b });
    assert_eq!(
        r,
        Err("Summer fete is held at Pub 1: take it off the calendar first".to_string())
    );
    assert!(!w.demolished(pub_b));
    let listing = w.community.list.last().unwrap().id;
    w.submit(Command::CancelEvent { listing, day: 0 })
        .expect("called off");
    w.submit(Command::Demolish { building: pub_b })
        .expect("down");
}

#[test]
fn a_shop_with_a_delivery_on_its_way_waits_for_it() {
    let (mut w, _) = world();
    let end = w.tick + 7 * TICKS_PER_DAY;
    let mut seen = None;
    while w.tick < end && seen.is_none() {
        let t = w.tick;
        w.run_until(t + TICKS_PER_HOUR / 4);
        seen = w
            .shipments
            .iter()
            .find(|s| s.phase != ec_sim::model::Phase::Done)
            .map(|s| s.shop);
    }
    let shop = seen.expect("a delivery under way within a week");
    let b = w.place(w.shops[shop.index()].place).building;
    let name = w.buildings[b.index()].name.clone();
    let r = w.clone().submit(Command::Demolish { building: b });
    assert_eq!(
        r,
        Err(format!("a delivery is on its way to {name}: let it arrive"))
    );
}

#[test]
fn wages_owed_are_paid_when_the_business_closes() {
    let (mut w, new) = world();
    let wb = new[0];
    let place = w.places.iter().find(|p| p.building == wb).unwrap().id;
    let biz = w.business_at(place).unwrap();
    // An employee who worked eight hours since payday.
    let job = w
        .jobs
        .iter()
        .find(|j| j.place == place && !w.is_proprietor_job(j.id))
        .unwrap()
        .id;
    let r = w
        .residents
        .iter()
        .find(|r| r.job.is_none() && r.age >= 25 * 28 && r.age < 60 * 28)
        .map(|r| r.id);
    let r = r.unwrap_or_else(|| w.residents.iter().find(|r| r.job.is_none()).unwrap().id);
    w.jobs[job.index()].holder = Some(r);
    w.residents[r.index()].job = Some(job);
    w.finance.accruals.push(Accrual {
        job,
        resident: r,
        ticks: 8 * TICKS_PER_HOUR,
    });
    let due = 8 * ec_sim::content::wage_rate_p(&w.jobs[job.index()].title);
    w.finance.businesses[biz.index()].cash_p += due;
    let h = w.resident(r).household;
    let cash = w.households[h.index()].cash_p;
    let m = w.submit(Command::Demolish { building: wb }).expect("down");
    assert!(m.contains("out of work"), "{m}");
    assert_eq!(w.households[h.index()].cash_p - cash, due);
    assert!(!w.finance.accruals.iter().any(|a| a.job == job));
    assert!(w.resident(r).job.is_none() && w.resident(r).seeking_work);
    assert!(!w.hiring(job));
}

fn employ(
    w: &mut World,
    wb: BuildingId,
    hours: u64,
) -> (ec_sim_core::ids::JobId, ec_sim_core::ids::ResidentId) {
    let place = w.places.iter().find(|p| p.building == wb).unwrap().id;
    let job = w
        .jobs
        .iter()
        .find(|j| j.place == place && !w.is_proprietor_job(j.id) && j.holder.is_none())
        .unwrap()
        .id;
    let r = w.residents.iter().find(|r| r.job.is_none()).unwrap().id;
    w.jobs[job.index()].holder = Some(r);
    w.residents[r.index()].job = Some(job);
    w.finance.accruals.push(Accrual {
        job,
        resident: r,
        ticks: hours * TICKS_PER_HOUR,
    });
    (job, r)
}

#[test]
fn a_workshop_closing_is_paid_for_the_joinery_its_staff_did() {
    let (mut w, new) = world();
    let wb = new[0];
    let (job, _) = employ(&mut w, wb, 8);
    let place = w.jobs[job.index()].place;
    let biz = w.business_at(place).unwrap();
    // Nothing in hand: the joinery done pays the wages.
    let acct = w.business_account(biz);
    let hours: u64 = w
        .finance
        .accruals
        .iter()
        .filter(|a| w.jobs[a.job.index()].place == place)
        .map(|a| a.ticks)
        .sum();
    let n = w.ledger.len();
    w.submit(Command::Demolish { building: wb }).expect("down");
    let sold: i64 = w.ledger[n..]
        .iter()
        .filter(|e| e.reason == "joinery sold to the region" && e.to == acct)
        .map(|e| e.amount)
        .sum();
    assert!(hours >= 8 * TICKS_PER_HOUR);
    assert_eq!(
        sold,
        hours as i64 * ec_sim::economy::JOINERY_P_PER_HOUR / TICKS_PER_HOUR as i64
    );
}

#[test]
fn wages_the_business_cannot_pay_are_noted_and_said() {
    let (mut w, new) = world();
    // The shop: no work sold to the region, and an empty till.
    let wb = new[2];
    let (job, r) = employ(&mut w, wb, 40);
    let place = w.jobs[job.index()].place;
    let biz = w.business_at(place).unwrap();
    let sid = w.business(biz).shop.unwrap();
    w.shops[sid.index()].till_p = 0;
    let m = w.submit(Command::Demolish { building: wb }).expect("down");
    assert!(m.contains("wages short"), "{m}");
    assert!(w.finance.businesses[biz.index()].week.wages_short_p > 0);
    assert!(
        w.resident(r).last_note.contains("of"),
        "{}",
        w.resident(r).last_note
    );
}

#[test]
fn clearing_an_area_says_which_businesses_close() {
    let (mut w, new) = world();
    let f = w
        .graph
        .footprints
        .iter()
        .find(|f| f.building == new[0])
        .unwrap()
        .clone();
    let a = ec_sim_core::PosMm::new(f.min.x - 500, f.min.y - 500, 0);
    let b = ec_sim_core::PosMm::new(f.max.x + 500, f.max.y + 500, 0);
    let pv = w.preview_clear(a, b, ec_sim::demolition::PICK_BUILDINGS);
    assert!(
        pv.line(&w).contains("Joiner's workshop 1 closes"),
        "{}",
        pv.line(&w)
    );
    let m = w
        .submit(Command::ClearArea {
            a,
            b,
            pick: ec_sim::demolition::PICK_BUILDINGS,
        })
        .expect("cleared");
    assert!(m.contains("out of work"), "{m}");
}

#[test]
fn nobody_new_takes_a_job_at_a_demolished_workshop() {
    let (mut w, new) = world();
    let wb = new[0];
    let title = {
        let place = w.places.iter().find(|p| p.building == wb).unwrap().id;
        w.jobs
            .iter()
            .find(|j| j.place == place)
            .unwrap()
            .title
            .clone()
    };
    w.submit(Command::Demolish { building: new[0] })
        .expect("down");
    w.submit(Command::Demolish { building: new[1] })
        .expect("down");
    if let Some(j) = w.open_job_titled(&title) {
        assert_ne!(w.place(w.jobs[j].place).kind, PlaceKind::Gone);
    }
}

#[test]
fn a_held_delivery_does_not_stop_the_shop_coming_down_forever() {
    let (w, _) = world();
    let mut held = w.clone();
    let Some(s) = held
        .shipments
        .iter()
        .position(|s| s.phase != ec_sim::model::Phase::Done)
    else {
        return;
    };
    held.shipments[s].on_hold = true;
    held.shipments[s].phase = ec_sim::model::Phase::Scheduled;
    let shop = held.shipments[s].shop;
    let b = held.place(held.shops[shop.index()].place).building;
    let r = held.demolish_refusal(b).unwrap_or_default();
    assert!(!r.contains("delivery"), "{r}");
}

#[test]
fn premises_shut_for_flood_repairs_wait_for_them() {
    let (w, new) = world();
    let wb = new[0];
    let place = w.places.iter().find(|p| p.building == wb).unwrap().id;
    let mut f = w.clone();
    f.damage.wet.push(ec_sim::damage::Wet {
        place,
        building: wb,
        kind: PlaceKind::Workshop,
        area_m2: 40,
        water_in: f.tick,
        water_out: Some(f.tick),
        deepest_mm: 200,
        until: Some(f.tick + 5 * TICKS_PER_DAY),
        damage_p: 0,
        excess_p: 0,
        stock_lost: 0,
        done: false,
        household: None,
    });
    let r = f.demolish_refusal(wb).unwrap_or_default();
    assert!(r.contains("repair"), "{r}");
}

// Section 95: carriers' yards, post offices and churches.

#[test]
fn a_carriers_yard_comes_down_once_its_handcart_is_home_and_free() {
    let (mut w, _) = world();
    let yards: Vec<BuildingId> = w
        .places
        .iter()
        .filter(|p| p.kind == PlaceKind::Depot)
        .map(|p| p.building)
        .collect();
    assert!(yards.len() >= 2);
    // Run until one yard may come down, noting any refusal about its cart.
    let mut said = vec![];
    let end = w.tick + 3 * TICKS_PER_DAY;
    let mut free = None;
    while w.tick < end {
        for b in &yards {
            match w.demolish_refusal(*b) {
                None => free = Some(*b),
                Some(r) => said.push(r),
            }
        }
        if free.is_some() {
            break;
        }
        let t = w.tick;
        w.run_until(t + TICKS_PER_HOUR);
    }
    let b = free.unwrap_or_else(|| panic!("no yard free in 3 days: {said:?}"));
    let place = w.places.iter().find(|p| p.building == b).unwrap().id;
    let biz = w.business_at(place).unwrap();
    let cart = w.business(biz).cart.unwrap();
    let m = w.submit(Command::Demolish { building: b }).expect("down");
    assert!(m.contains("demolished"), "{m}");
    // No crate is ever ordered for its cart again, and the books balance.
    let orders = w.finance.orders.len();
    let t = w.tick;
    w.run_until(t + 4 * TICKS_PER_DAY);
    assert!(!w.finance.orders[orders..]
        .iter()
        .any(|o| o.cart == Some(cart)));
    assert!(!w
        .shipments
        .iter()
        .any(|s| s.cart == cart && s.dispatch_at > t));
    assert_eq!(w.check_invariants(), Vec::<String>::new());
}

#[test]
fn a_busy_handcart_keeps_its_yard_standing() {
    let (mut w, _) = world();
    let end = w.tick + 7 * TICKS_PER_DAY;
    while w.tick < end {
        let t = w.tick;
        w.run_until(t + TICKS_PER_HOUR / 4);
        if let Some(s) = w
            .shipments
            .iter()
            .find(|s| s.phase != ec_sim::model::Phase::Done)
        {
            let depot = w.carts[s.cart.index()].depot;
            let b = w.place(depot).building;
            let r = w.demolish_refusal(b).unwrap_or_default();
            assert!(r.contains("handcart has a delivery on"), "{r}");
            return;
        }
    }
    panic!("no delivery in a week");
}

#[test]
fn a_church_with_graves_stays() {
    let (mut w, _) = world();
    let church = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::Church)
        .unwrap()
        .clone();
    // An empty churchyard: it may come down (when nobody is there).
    let r = w.demolish_refusal(church.building);
    assert!(
        r.is_none() || !r.as_ref().unwrap().contains("public building"),
        "{r:?}"
    );
    w.funerals.graves.push(ec_sim::funerals::Grave {
        church: church.id,
        number: 1,
        buried: vec![],
    });
    let r = w.demolish_refusal(church.building).unwrap_or_default();
    assert!(r.contains("1 grave in its churchyard"), "{r}");
}

#[test]
fn a_landmark_is_still_refused() {
    use ec_sim::landmark_report::{museum, restored_world};
    let mut w = restored_world();
    w.submit(museum()).expect("open");
    let b = building_of(&w, PlaceKind::Landmark);
    let r = w.demolish_refusal(b).unwrap_or_default();
    assert!(r.contains("only homes"), "{r}");
}

/// Brookside with a fire station covering Netherby too (40%), fires on,
/// two days on so its crew are recruited.
fn fire_station_world() -> (World, BuildingId) {
    use ec_sim::villages_report::{brookside_managed, build_netherby, found_netherby};
    let (mut w, day) = brookside_managed();
    found_netherby(&mut w);
    assert!(build_netherby(&mut w).is_empty());
    let (x, y) = ec_sim::fire_report::STATION_AT;
    w.submit(Command::PlaceBuilding {
        def: "ec.fire_station".into(),
        front: ec_sim_core::PosMm::new(x * 1000, y * 1000, 0),
        rot: 0,
    })
    .unwrap();
    w.submit(Command::SetFires { on: true }).unwrap();
    let station = ec_sim::fire_report::station_place(&w);
    w.submit(Command::ShareStation {
        station,
        partner: ec_sim_core::ids::VillageId(1),
        share_pct: 40,
    })
    .unwrap();
    w.run_until(ec_sim_core::time::at(day + 2, 11, 0));
    assert!(!w.fires.stations[0].roster.is_empty(), "a crew");
    let b = w.place(station).building;
    (w, b)
}

fn occupied_home(w: &World) -> ec_sim_core::ids::PlaceId {
    w.households
        .iter()
        .find(|h| !h.members.is_empty() && w.village_of_place(h.home).0 == 0)
        .map(|h| h.home)
        .unwrap()
}

#[test]
fn a_fire_station_comes_down_and_its_crew_stand_down() {
    let (mut w, b) = fire_station_world();
    quiet_moment(&mut w, b);
    let roster = w.fires.stations[0].roster.len();
    let engine = w.fires.stations[0].engine;
    let mark = w.ledger.len();
    let r = w.submit(Command::Demolish { building: b }).unwrap();
    assert!(r.contains(&format!("{roster} on-call")), "{r}");
    assert!(r.contains("stood down"), "{r}");
    assert!(r.contains("no longer covered"), "{r}");
    assert!(w.fires.stations.is_empty());
    // The retainer since payday is paid, and the partner pays its share.
    let crew: i64 = w.ledger[mark..]
        .iter()
        .filter(|e| e.reason == "on-call firefighters' pay")
        .map(|e| e.amount)
        .sum();
    assert!(crew > 0, "retainers to date paid: {r}");
    assert!(
        w.ledger[mark..]
            .iter()
            .any(|e| e.reason.starts_with("fire cover from") && e.amount == crew * 40 / 100),
        "the partner's 40%"
    );
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
    // A fire now: the station's engine is never sent; the county's is.
    let home = occupied_home(&w);
    w.start_fire_now(home).unwrap();
    let t = w.tick;
    w.run_until(t + 2 * TICKS_PER_HOUR);
    let f = w.fires.fires.last().unwrap();
    assert_ne!(f.engine, Some(engine));
    assert_eq!(f.engine, w.fires.county);
    let doing = w.engine_doing(&w.emergency.responders[engine.index()]);
    assert!(doing.contains("stood down"), "{doing}");
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn a_fire_station_stays_while_its_engine_is_out() {
    let (mut w, b) = fire_station_world();
    // At night, when the crew are at home near the station.
    let d = day_of(w.tick);
    w.run_until(ec_sim_core::time::at(d + 1, 2, 0));
    let home = occupied_home(&w);
    w.start_fire_now(home).unwrap();
    // Until the page goes out.
    for _ in 0..3_600 {
        let st = &w.fires.stations[0];
        if st.fire.is_some() || !st.paged.is_empty() {
            break;
        }
        let t = w.tick;
        w.run_until(t + TICKS_PER_HOUR / 3_600);
    }
    let st = &w.fires.stations[0];
    assert!(
        st.fire.is_some() || !st.paged.is_empty(),
        "paged: {:?} {:?}",
        w.fires.fires.last(),
        w.tick
    );
    let r = w.demolish_refusal(b).unwrap_or_default();
    assert!(
        r.contains("engine is out") || r.contains("crew are turning out"),
        "{r}"
    );
    assert!(w.clone().submit(Command::Demolish { building: b }).is_err());
}

#[test]
fn the_post_office_comes_down_and_its_staff_are_out_of_work() {
    let (mut w, _) = ec_sim::fixture::build(7);
    let po = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::PostOffice)
        .unwrap()
        .clone();
    let staff: Vec<_> = w
        .jobs
        .iter()
        .filter(|j| j.place == po.id)
        .filter_map(|j| j.holder)
        .collect();
    let r = w.submit(Command::Demolish {
        building: po.building,
    });
    assert!(r.is_ok(), "{r:?}");
    assert!(staff.iter().all(|s| w.resident(*s).job.is_none()));
    assert_eq!(w.place(po.id).kind, PlaceKind::Gone);
}

/// Review (Section 95): a crate held at the depot does not keep a yard
/// standing, and once its shop has come down it cannot be retried there.
#[test]
fn a_held_crate_neither_keeps_a_yard_nor_goes_to_a_gone_shop() {
    let (w, _) = world();
    let mut held = w.clone();
    let Some(s) = held
        .shipments
        .iter()
        .position(|s| s.phase != ec_sim::model::Phase::Done)
    else {
        // Find one by running on.
        let mut w = w;
        let end = w.tick + 7 * TICKS_PER_DAY;
        while w.tick < end
            && !w
                .shipments
                .iter()
                .any(|s| s.phase != ec_sim::model::Phase::Done)
        {
            let t = w.tick;
            w.run_until(t + TICKS_PER_HOUR / 4);
        }
        return check_held(w);
    };
    held.shipments[s].on_hold = true;
    held.shipments[s].phase = ec_sim::model::Phase::Scheduled;
    check_held(held);
}

fn check_held(mut w: World) {
    let s = w
        .shipments
        .iter()
        .position(|s| s.phase != ec_sim::model::Phase::Done)
        .expect("a delivery");
    let cart = w.shipments[s].cart;
    // Every crate for that handcart held at the depot.
    for x in w.shipments.iter_mut().filter(|x| x.cart == cart) {
        if x.phase != ec_sim::model::Phase::Done {
            x.on_hold = true;
            x.phase = ec_sim::model::Phase::Scheduled;
        }
    }
    let yard = w.place(w.carts[cart.index()].depot).building;
    let r = w.demolish_refusal(yard).unwrap_or_default();
    assert!(!r.contains("handcart"), "{r}");
    // Its shop comes down (in a copy where nobody is about): no retry.
    let shop = w.shipments[s].shop;
    let sp = w.shops[shop.index()].place;
    w.places[sp.index()].kind = PlaceKind::Gone;
    let r = w.submit(Command::RetryDelivery {
        shipment: ec_sim_core::ids::ShipmentId(s as u32),
    });
    assert!(r.as_ref().is_err_and(|e| e.contains("came down")), "{r:?}");
}

// Section 96: schools and surgeries.

fn quiet_moment(w: &mut World, b: BuildingId) {
    let end = w.tick + 2 * TICKS_PER_DAY;
    while w.tick < end {
        if w.demolish_refusal(b).is_none() {
            return;
        }
        let t = w.tick;
        w.run_until(t + TICKS_PER_HOUR / 2);
    }
    panic!("{:?}", w.demolish_refusal(b));
}

#[test]
fn a_school_comes_down_and_its_pupils_look_again() {
    let (mut w, _) = world();
    let sp = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::School)
        .unwrap()
        .id;
    let b = w.place(sp).building;
    quiet_moment(&mut w, b);
    let pupils: Vec<_> = w
        .residents
        .iter()
        .filter(|r| r.school == Some(sp))
        .map(|r| r.id)
        .collect();
    assert!(!pupils.is_empty());
    let m = w.submit(Command::Demolish { building: b }).expect("down");
    assert!(m.contains("go to another school, or none"), "{m}");
    assert!(pupils.iter().all(|r| w.resident(*r).school != Some(sp)));
    let t = w.tick;
    w.run_until(t + 2 * TICKS_PER_DAY);
    assert!(!w.residents.iter().any(|r| r.school == Some(sp)));
    assert!(!w
        .residents
        .iter()
        .any(|r| r.state == ec_sim_folk::people::ResState::At(sp)));
    assert_eq!(w.check_invariants(), Vec::<String>::new());
}

#[test]
fn a_surgery_comes_down_and_its_appointments_are_booked_again() {
    let (mut w, _) = world();
    let sp = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::Surgery)
        .unwrap()
        .id;
    let b = w.place(sp).building;
    // Run until an appointment is booked there and nobody is about.
    let end = w.tick + 10 * TICKS_PER_DAY;
    let mut booked = None;
    while w.tick < end {
        booked = w
            .health
            .open
            .iter()
            .find(|q| matches!(q.state, ec_sim::health::ReqState::Booked { at, .. } if at == sp))
            .map(|q| q.id);
        if booked.is_some() && w.demolish_refusal(b).is_none() {
            break;
        }
        let t = w.tick;
        w.run_until(t + TICKS_PER_HOUR / 2);
    }
    let id = booked.expect("an appointment within 10 days");
    let m = w.submit(Command::Demolish { building: b }).expect("down");
    assert!(m.contains("booked again elsewhere"), "{m}");
    let q = w
        .health
        .open
        .iter()
        .chain(w.health.done.iter())
        .find(|q| q.id == id)
        .unwrap();
    assert!(!matches!(q.state, ec_sim::health::ReqState::Booked { at, .. } if at == sp));
    let t = w.tick;
    w.run_until(t + 3 * TICKS_PER_DAY);
    assert!(!w
        .health
        .open
        .iter()
        .any(|q| { matches!(q.state, ec_sim::health::ReqState::Booked { at, .. } if at == sp) }));
    assert_eq!(w.check_invariants(), Vec::<String>::new());
}

#[test]
fn a_school_s_modules_come_down_with_it() {
    let (mut w, b, _, _) = ec_sim::modules_report::services();
    w.submit(Command::SetPublicWorks {
        mode: ec_sim::works::WorksMode::Creative,
        grant_p: 0,
    })
    .ok();
    w.submit(Command::AddModule { building: b })
        .expect("a classroom");
    assert!(w.modules.list.iter().any(|m| m.building == b));
    let r = w.submit(Command::Demolish { building: b });
    assert!(r.is_ok(), "{r:?}");
    assert!(!w.modules.list.iter().any(|m| m.building == b));
}

// Section 96 review.

#[test]
fn those_meaning_to_go_later_replan_their_day() {
    let (mut w, _) = world();
    let sp = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::School)
        .unwrap()
        .id;
    let b = w.place(sp).building;
    // A weekday morning before school: children planning to go.
    let end = w.tick + 7 * TICKS_PER_DAY;
    let planning = |w: &World| {
        w.residents.iter().any(|r| {
            r.plan
                .iter()
                .skip(r.plan_idx as usize)
                .any(|a| a.dest == sp)
        })
    };
    while w.tick < end && !(planning(&w) && w.demolish_refusal(b).is_none()) {
        let t = w.tick;
        w.run_until(t + TICKS_PER_HOUR / 4);
    }
    assert!(
        planning(&w) && w.demolish_refusal(b).is_none(),
        "no quiet planned moment"
    );
    w.submit(Command::Demolish { building: b }).expect("down");
    let t = w.tick;
    w.run_until(t + 1);
    assert!(!planning(&w), "plans still go to the school");
}

#[test]
fn a_surgery_s_staff_hours_are_still_funded_as_a_practice() {
    let (mut w, _) = world();
    let sp = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::Surgery)
        .unwrap()
        .id;
    let b = w.place(sp).building;
    let end = w.tick + 7 * TICKS_PER_DAY;
    let owed = |w: &World| {
        w.finance
            .accruals
            .iter()
            .any(|a| w.jobs[a.job.index()].place == sp)
    };
    while w.tick < end && !(owed(&w) && w.demolish_refusal(b).is_none()) {
        let t = w.tick;
        w.run_until(t + TICKS_PER_HOUR / 2);
    }
    assert!(owed(&w), "no hours owed");
    let n = w.ledger.len();
    w.submit(Command::Demolish { building: b }).expect("down");
    let t = w.tick;
    w.run_until(t + 8 * TICKS_PER_DAY);
    let edu: i64 = w.ledger[n..]
        .iter()
        .filter(|e| e.reason == "county education grant")
        .map(|e| e.amount)
        .sum();
    let nhs: i64 = w.ledger[n..]
        .iter()
        .filter(|e| e.reason == "NHS practice funding")
        .map(|e| e.amount)
        .sum();
    assert!(nhs > 0, "no practice funding for the hours worked");
    // The school's grant is only the school's own staff.
    let _ = edu;
    assert!(!w
        .finance
        .accruals
        .iter()
        .any(|a| w.jobs[a.job.index()].place == sp));
}

#[test]
fn what_a_partner_owes_for_shared_places_is_settled_when_the_school_goes() {
    let (mut w, _) = world();
    let sp = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::School)
        .unwrap()
        .id;
    let b = w.place(sp).building;
    let i = w
        .shared
        .agreements
        .iter()
        .position(|a| a.school == sp)
        .expect("the region shares its school");
    w.shared.agreements[i].owed_p = 300_000;
    let (host, partner) = (w.shared.agreements[i].host, w.shared.agreements[i].partner);
    quiet_moment(&mut w, b);
    let n = w.ledger.len();
    let m = w.submit(Command::Demolish { building: b }).expect("down");
    let settled: i64 = w.ledger[n..]
        .iter()
        .filter(|e| e.from == partner && e.to == host && e.reason.contains("owed"))
        .map(|e| e.amount)
        .sum();
    assert_eq!(settled, 300_000, "{m}");
    assert!(m.contains("owed"), "{m}");
}

#[test]
fn demolishing_charges_for_the_modules_too() {
    let (mut w, b, _, _) = ec_sim::modules_report::services();
    let bare = w.demolish_p(b);
    w.submit(Command::AddModule { building: b })
        .expect("a classroom");
    assert!(w.demolish_p(b) > bare);
}

#[test]
fn a_station_closing_at_payday_still_pays_the_week() {
    let (mut w, b) = fire_station_world();
    let mut d = day_of(w.tick) + 1;
    while ec_sim::daily::weekday(d) != 4 {
        d += 1;
    }
    // Up to Friday 18:00 itself, its payday not yet run.
    w.run_until(ec_sim_core::time::at(d, 18, 0));
    quiet_moment(&mut w, b);
    assert_eq!(
        w.tick,
        ec_sim_core::time::at(d, 18, 0),
        "still the payday tick"
    );
    let st = w.fires.stations[0].clone();
    let mark = w.ledger.len();
    w.submit(Command::Demolish { building: b }).unwrap();
    let crew: i64 = w.ledger[mark..]
        .iter()
        .filter(|e| e.reason == "on-call firefighters' pay")
        .map(|e| e.amount)
        .sum();
    let due: i64 = st.pay_due.iter().map(|x| x.1).sum();
    assert_eq!(
        crew,
        st.roster.len() as i64 * ec_sim::fire::retainer_week_p() + due,
        "the whole week's retainers"
    );
}

#[test]
fn one_paged_who_never_came_does_not_keep_the_station_up() {
    let (mut w, b) = fire_station_world();
    quiet_moment(&mut w, b);
    // Paged for a call long over (turned back by water, say): still listed.
    let r = w.fires.stations[0].roster[0];
    let t = w.tick - TICKS_PER_HOUR;
    w.fires.stations[0].paged.push((r, t));
    assert_eq!(w.demolish_refusal(b), None);
}

// ------------------------------------------------------------ Section 98

fn brookside_station(f: &ec_sim::rail_report::Fixture) -> BuildingId {
    f.w.place(f.brookside_station).building
}

/// The railway fixture in Creative (in Management the owners in the towns
/// keep their stations).
fn rail() -> ec_sim::rail_report::Fixture {
    let mut f = ec_sim::rail_report::build();
    f.w.submit(Command::SetPublicWorks {
        mode: ec_sim::works::WorksMode::Creative,
        grant_p: 0,
    })
    .unwrap();
    f
}

#[test]
fn a_railway_station_comes_down_and_trains_stop_calling() {
    let mut f = rail();
    let b = brookside_station(&f);
    // Monday 03:00: nobody about, no train out.
    f.w.run_until(ec_sim_core::time::at(f.day, 3, 0));
    assert_eq!(f.w.demolish_refusal(b), None);
    let r = f.w.submit(Command::Demolish { building: b }).unwrap();
    assert!(r.contains("trains no longer call at"), "{r}");
    let times = f.w.rail_times();
    assert!(!times.stations.iter().any(|s| s.0 == f.brookside_station));
    assert!(times.stations.iter().any(|s| s.0 == f.thornley_station));
    // The morning: no train calls at the gone station, nobody goes there.
    let gone_at = f.w.tick;
    f.w.run_until(ec_sim_core::time::at(f.day, 11, 0));
    let mut ran = 0;
    for run in
        f.w.rail
            .runs
            .iter()
            .chain(f.w.rail.past.iter())
            .filter(|r| r.leaves > gone_at && r.ran())
    {
        ran += 1;
        assert!(
            !run.calls.iter().any(|c| c.station == f.brookside_station),
            "a train called"
        );
    }
    assert!(ran > 0, "trains still ran to Thornley");
    assert!(!f.w.residents.iter().any(|r| matches!(
        &r.state,
        ec_sim_folk::people::ResState::Train { to, .. } if *to == f.brookside_station
    )));
    assert!(
        f.w.check_invariants().is_empty(),
        "{:?}",
        f.w.check_invariants()
    );
}

#[test]
fn the_last_station_stays_while_it_is_the_way_to_work() {
    let mut f = rail();
    f.w.run_until(ec_sim_core::time::at(f.day, 3, 0));
    let a = brookside_station(&f);
    let b = f.w.place(f.thornley_station).building;
    // Brookside's commuters also reach Thornley's station on foot.
    f.w.submit(Command::Demolish { building: a }).unwrap();
    let r = f.w.demolish_refusal(b).unwrap_or_default();
    assert!(r.contains("is their way to work"), "{r}");
    assert!(
        f.w.check_invariants().is_empty(),
        "{:?}",
        f.w.check_invariants()
    );
}

#[test]
fn a_station_with_a_train_due_or_people_waiting_stays() {
    let mut f = rail();
    let b = brookside_station(&f);
    let mut seen_train = false;
    let mut seen_people = false;
    let end = ec_sim_core::time::at(f.day, 10, 0);
    f.w.run_until(ec_sim_core::time::at(f.day, 5, 30));
    while f.w.tick < end && !(seen_train && seen_people) {
        if let Some(r) = f.w.demolish_refusal(b) {
            seen_train |= r.contains("a train is due");
            seen_people |= r.contains("waiting at");
        }
        let t = f.w.tick;
        f.w.run_until(t + TICKS_PER_HOUR / 60);
    }
    assert!(seen_train, "refused for a train due");
    assert!(seen_people, "refused for people waiting");
}

fn bus_stop(w: &World) -> BuildingId {
    building_of(w, PlaceKind::BusStop)
}

#[test]
fn a_bus_stop_comes_down_and_buses_stop_calling() {
    let (mut w, _) = world();
    let b = bus_stop(&w);
    let stop = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::BusStop)
        .unwrap()
        .id;
    quiet_moment(&mut w, b);
    let r = w.submit(Command::Demolish { building: b }).unwrap();
    assert!(
        r.contains("buses no longer call at") || r.contains("no bus calls"),
        "{r}"
    );
    assert!(w.bus_times().offset(stop).is_none());
    let t = w.tick;
    w.run_until(t + TICKS_PER_DAY);
    assert!(!w.bus.runs.iter().any(|r| r
        .calls
        .iter()
        .any(|c| c.stop == stop && c.arrived.is_some())));
    assert!(!w.residents.iter().any(|r| match &r.state {
        ec_sim_folk::people::ResState::At(q) => *q == stop,
        ec_sim_folk::people::ResState::Walking(x) => x.to == stop,
        ec_sim_folk::people::ResState::Riding { to, .. } => *to == stop,
        _ => false,
    }));
    assert!(
        w.check_invariants().is_empty(),
        "{:?}",
        w.check_invariants()
    );
}

#[test]
fn clearing_both_stations_at_once_keeps_the_way_to_work() {
    let mut f = rail();
    f.w.run_until(ec_sim_core::time::at(f.day, 3, 0));
    let m = |x: i64, y: i64| ec_sim_core::PosMm::new(x * 1000, y * 1000, 0);
    let r = f.w.submit(Command::ClearArea {
        a: m(-2440, -250),
        b: m(100, -190),
        pick: 1,
    });
    let gone = |p| f.w.place(p).kind == PlaceKind::Gone;
    assert!(
        !(gone(f.brookside_station) && gone(f.thornley_station)),
        "both came down: {r:?}"
    );
    assert!(
        f.w.check_invariants().is_empty(),
        "{:?}",
        f.w.check_invariants()
    );
}

#[test]
fn someone_waiting_in_the_towns_for_a_train_there_keeps_the_station() {
    let mut f = rail();
    f.w.run_until(ec_sim_core::time::at(f.day, 3, 0));
    let b = brookside_station(&f);
    let who = f.townsfolk[0];
    let towns = f.w.transport.region.unwrap();
    f.w.rail.waiting.push(ec_sim::rail::RailWaiter {
        who,
        at: towns,
        to: f.brookside_station,
        since: f.w.tick,
        carry: vec![],
    });
    let r = f.w.demolish_refusal(b).unwrap_or_default();
    assert!(r.contains("waiting"), "{r}");
}

// ------------------------------------------------------------ Section 99

/// The transit city in Creative, at 01:00 on its first weekday (no line
/// running).
fn transit() -> ec_sim::lines_report::Transit {
    let mut t = ec_sim::lines_report::transit_city();
    t.p.w
        .submit(Command::SetPublicWorks {
            mode: ec_sim::works::WorksMode::Creative,
            grant_p: 0,
        })
        .unwrap();
    t.p.w.run_until(ec_sim_core::time::at(t.day, 1, 0));
    t
}

#[test]
fn a_metro_station_comes_down_and_its_line_no_longer_calls() {
    let mut t = transit();
    let b = t.p.w.place(t.market).building;
    let r = t.p.w.submit(Command::Demolish { building: b }).unwrap();
    assert!(r.contains("Westworks line no longer calls at"), "{r}");
    assert_eq!(t.p.w.line(t.metro).stops, vec![t.westworks, t.spine_north]);
    let gone_at = t.p.w.tick;
    t.p.w.run_until(ec_sim_core::time::at(t.day, 10, 0));
    let mut ran = 0;
    for run in
        t.p.w
            .lines
            .runs
            .iter()
            .chain(t.p.w.lines.past.iter())
            .filter(|r| r.line == t.metro && r.leaves > gone_at && r.ran())
    {
        ran += 1;
        assert!(!run.calls.iter().any(|c| c.stop == t.market));
    }
    assert!(ran > 0, "the line still runs");
    assert!(
        t.p.w.check_invariants().is_empty(),
        "{:?}",
        t.p.w.check_invariants()
    );
}

#[test]
fn a_tram_line_left_with_one_stop_closes() {
    let mut t = transit();
    let a = t.p.w.place(t.northfield_stop).building;
    let b = t.p.w.place(t.market_cross).building;
    t.p.w.submit(Command::Demolish { building: a }).unwrap();
    let r = t.p.w.submit(Command::Demolish { building: b }).unwrap();
    assert!(r.contains("Northfield line closes"), "{r}");
    assert!(t.p.w.line(t.tram).stops.is_empty());
    let gone_at = t.p.w.tick;
    t.p.w.run_until(ec_sim_core::time::at(t.day, 10, 0));
    assert!(!t
        .p
        .w
        .lines
        .runs
        .iter()
        .chain(t.p.w.lines.past.iter())
        .any(|r| r.line == t.tram && r.leaves > gone_at && r.ran()));
    assert!(t
        .p
        .w
        .line_summary_lines()
        .iter()
        .any(|l| l.contains("Northfield line (tram): closed")));
    // The stop left can start a new line.
    assert!(
        t.p.w.check_invariants().is_empty(),
        "{:?}",
        t.p.w.check_invariants()
    );
}

#[test]
fn a_stop_stays_while_its_line_is_running() {
    let mut t = transit();
    t.p.w.run_until(ec_sim_core::time::at(t.day, 8, 3));
    let b = t.p.w.place(t.market).building;
    let r = t.p.w.demolish_refusal(b).unwrap_or_default();
    assert!(r.contains("line is running"), "{r}");
}
