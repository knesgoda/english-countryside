//! Section 59 report: a restored castle reopened, drawing real visitors,
//! spending and jobs; an inaccessible or unused castle drawing nothing
//! (T-10 at G4): `ec_headless landmarks`.

use crate::acceptance::Check;
use crate::castle::{Design, Job, Kind, Plan, Spec, Work};
use crate::castle_report::{ruin_world, run_works};
use crate::geo::EdgeKind;
use crate::landmark::{pool_pm, Phase, Use, GOING_RATE_P, PARTY};
use crate::model::PlaceKind;
use crate::placement::EditHistory;
use crate::playtest::Preset;
use crate::settlement::MemberSpec;
use crate::works::WorksMode;
use crate::world::{Command, World};
use ec_sim_core::time::TICKS_PER_DAY;
use ec_sim_core::PosMm;
use ec_sim_economy::ledger::{Account, Ledger};

#[derive(Clone, Debug, Default)]
pub struct LandmarkReport {
    pub checks: Vec<Check>,
    pub panels: Vec<(String, Vec<String>)>,
}

impl LandmarkReport {
    pub fn all_pass(&self) -> bool {
        !self.checks.is_empty() && self.checks.iter().all(|c| c.pass)
    }
}

fn check(r: &mut LandmarkReport, name: &str, pass: bool, detail: String) {
    r.checks.push(Check {
        name: name.into(),
        pass,
        detail,
    });
}

fn mm(x: i64, y: i64) -> PosMm {
    PosMm::new(x * 1000, y * 1000, 0)
}

/// The restoration: make safe what stands and restore the gatehouse.
pub fn gatehouse_plan(w: &World) -> Plan {
    let c = &w.castles.list[0];
    let jobs = (0..c.pieces.len() as u32)
        .map(|i| Job {
            piece: i,
            work: if i == 9 {
                Work::Restore
            } else {
                Work::Consolidate
            },
        })
        .filter(|j| crate::castle::estimate(c, j.piece as usize, j.work).total_p() > 0)
        .collect();
    Plan {
        castle: 0,
        jobs,
        instant: false,
    }
}

/// The ruin made safe with its gatehouse restored, in Management, the works
/// done.
pub fn restored_world() -> World {
    let mut w = ruin_world(Preset::Management);
    let p = gatehouse_plan(&w);
    w.submit(Command::RestoreCastle { plan: p })
        .expect("the works");
    run_works(&mut w, 60);
    w
}

/// The museum's staff come to live in a new cottage built for them.
pub fn invite_staff(w: &mut World) -> Result<String, String> {
    w.submit(Command::PlaceBuilding {
        def: "ec.cottage".into(),
        front: mm(150, 6),
        rot: 0,
    })?;
    let home = w
        .places
        .iter()
        .rev()
        .find(|p| p.kind == PlaceKind::Home)
        .expect("the cottage")
        .id;
    let one = |g: &str, a: u32, j: &str| MemberSpec {
        given: g.into(),
        age: a,
        job: Some(j.into()),
        sociable: None,
    };
    w.submit(Command::InviteHousehold {
        home,
        surname: "Marsh".into(),
        members: vec![
            one("Ada", 41, "Museum manager"),
            one("Ben", 38, "Visitor assistant"),
            one("Cal", 22, "Visitor assistant"),
        ],
        kin: None,
    })
}

pub fn museum() -> Command {
    Command::ReopenCastle {
        castle: 0,
        opening: Use::Museum,
        admission_p: 1_200,
    }
}

/// Ledger money entries with this reason, and their total.
fn entries(w: &World, reason: &str, since: usize) -> (usize, i64) {
    let e: Vec<_> = w.ledger[since..]
        .iter()
        .filter(|e| e.ledger == Ledger::Money && e.reason == reason)
        .collect();
    (e.len(), e.iter().map(|x| x.amount).sum())
}

fn refused(w: &World, c: Command, want: &str) -> (bool, String) {
    let mut t = w.clone();
    let r = t.submit(c);
    t.journal.clear();
    let mut u = w.clone();
    u.journal.clear();
    let same = t.save_string() == u.save_string();
    match r {
        Err(why) => (why.contains(want) && same, why),
        Ok(m) => (false, format!("accepted: {m}")),
    }
}

fn days(w: &mut World, n: u64) {
    let t = w.tick;
    w.run_until(t + n * TICKS_PER_DAY);
}

/// A keep to stand on its own beside a street running west of the hamlet:
/// door `x` m along it.
fn far_keep(x: i64, name: &str) -> Command {
    Command::BuildCastle {
        design: Design {
            name: name.into(),
            pieces: vec![Spec::new(
                Kind::Keep,
                mm(x, -8),
                mm(x, -22),
                12_000,
                18_000,
            )],
        },
    }
}

pub fn run() -> LandmarkReport {
    let mut r = LandmarkReport::default();

    // 1. A ruin left as it is draws nobody.
    {
        let mut w = ruin_world(Preset::Management);
        let before = w.ledger.len();
        days(&mut w, 7);
        let (n, _) = entries(&w, "admission to Ashendell Castle", before);
        check(
            &mut r,
            "A ruin nobody has reopened draws no visitors and earns nothing",
            w.landmarks.visits.is_empty() && n == 0 && w.landmarks.list.is_empty(),
            format!(
                "a week on: {} castle visits, {n} admissions",
                w.landmarks.visits.len()
            ),
        );
    }

    // 2. Refusals, each with its reason, and nothing changed.
    let mut why = Vec::new();
    let mut all = true;
    {
        let w = ruin_world(Preset::Management);
        for (c, want) in [
            (
                museum(),
                "its way in, the gatehouse, is unsafe: make it safe first",
            ),
            (
                Command::ReopenCastle {
                    castle: 0,
                    opening: Use::Museum,
                    admission_p: 6_000,
                },
                "an admission is £0 to £50",
            ),
        ] {
            let (ok, m) = refused(&w, c, want);
            all &= ok;
            why.push(m);
        }
        let mut busy = w.clone();
        busy.submit(Command::RestoreCastle {
            plan: gatehouse_plan(&busy),
        })
        .expect("works");
        let (ok, m) = refused(&busy, museum(), "has works under way (making safe)");
        all &= ok;
        why.push(m);
        // Only the gatehouse made safe: an open ruin needs it all safe; a
        // museum needs a roof.
        let mut safe = ruin_world(Preset::Creative);
        safe.submit(Command::RestoreCastle {
            plan: Plan {
                castle: 0,
                jobs: vec![Job {
                    piece: 9,
                    work: Work::Consolidate,
                }],
                instant: true,
            },
        })
        .expect("the gatehouse made safe");
        for (c, want) in [
            (
                Command::ReopenCastle {
                    castle: 0,
                    opening: Use::OpenRuin,
                    admission_p: 500,
                },
                "the north-east tower is unsafe: an open ruin is made safe throughout first",
            ),
            (
                museum(),
                "a museum needs a roofed piece: restore the keep, the gatehouse or the hall",
            ),
        ] {
            let (ok, m) = refused(&safe, c, want);
            all &= ok;
            why.push(m);
        }
        let mut open = restored_world();
        open.submit(museum()).expect("open");
        let (ok, m) = refused(
            &open,
            Command::ReopenCastle {
                castle: 0,
                opening: Use::Attraction,
                admission_p: 1_400,
            },
            "Ashendell Castle is open as a museum already",
        );
        all &= ok;
        why.push(m);
    }
    check(
        &mut r,
        "A castle that cannot open as asked is refused with the reason, and nothing changes",
        all,
        why.join(" | "),
    );

    // 3. Reopened as a museum: a place on the network, posts, the fit-out.
    let mut w = restored_world();
    let before = w.ledger.len();
    let parish_before = w.balance(Account::Parish);
    let opened = w.submit(museum());
    let o = w.opening_of(0).cloned();
    let place_ok = o.as_ref().is_some_and(|o| {
        w.place(o.place).kind == PlaceKind::Landmark
            && w.graph
                .edges
                .iter()
                .any(|e| e.label == "Ashendell Castle path" && !e.removed)
            && o.jobs.len() == 3
    });
    let (fits, fit_p) = entries(
        &w,
        "public works: Ashendell Castle: fitting out as a museum",
        before,
    );
    check(
        &mut r,
        "Reopened as a museum, its way in becomes a place with a path to the street and three posts; the fit-out is paid from the parish",
        opened.is_ok()
            && place_ok
            && fits == 1
            && fit_p == 43_200_00
            && w.balance(Account::Parish) == parish_before - fit_p,
        format!("{opened:?}; fit-out £{}", fit_p / 100),
    );

    // 4. No staff yet: visitors find it shut and pay nothing.
    {
        let mut v = w.clone();
        let before = v.ledger.len();
        days(&mut v, 3);
        let b = &v.opening_of(0).expect("open").book;
        let (n, _) = entries(&v, "admission to Ashendell Castle", before);
        check(
            &mut r,
            "With its posts vacant nobody is on duty: visitors who come find it shut, and nobody pays",
            b.closed > 0 && b.admitted == 0 && n == 0,
            format!(
                "3 days: {} parties came and found it shut; {} admitted",
                b.closed, b.admitted
            ),
        );
    }

    // 5. Staff come; a week of visitors.
    let invited = invite_staff(&mut w);
    let start = w.ledger.len();
    let gw_before = w.gateway.book.clone();
    days(&mut w, 7);
    let o = w.opening_of(0).expect("open").clone();
    let b = o.book.clone();
    let staffed = o
        .jobs
        .iter()
        .all(|j| w.jobs[j.index()].holder.is_some());
    check(
        &mut r,
        "The staff move in and take the three posts: villagers with jobs at the castle",
        invited.is_ok() && staffed,
        format!("{invited:?}; {}", w.landmark_lines(0)[1]),
    );
    let here = w.landmark_visitors_here();
    check(
        &mut r,
        "Visitors are real: every party crosses the county boundary in and out, and those in less those out are those here",
        b.parties_in > 0
            && b.people_in == b.people_out + here
            && b.people_in == b.parties_in * PARTY
            && w.check_invariants().is_empty(),
        format!(
            "a week: {} parties ({} people) came in, {} went out, {here} here; {} found it full; county road busiest hour {} vehicles (was {})",
            b.parties_in, b.people_in, b.parties_out, b.full, w.gateway.book.peak, gw_before.peak
        ),
    );
    let (n_adm, adm) = entries(&w, "admission to Ashendell Castle", start);
    let adm_to_parish = w.ledger[start..]
        .iter()
        .filter(|e| e.reason == "admission to Ashendell Castle")
        .all(|e| e.from == Account::External && e.to == Account::Parish);
    check(
        &mut r,
        "Admission is paid at the door into the parish's account, £12 a visitor, and the ledger and the castle's book agree",
        n_adm > 0
            && adm_to_parish
            && adm == b.admission_p
            && adm == 1_200 * b.admitted as i64,
        format!(
            "{} admitted, {n_adm} ledger entries, £{}",
            b.admitted,
            adm / 100
        ),
    );
    let pub_place = w
        .places
        .iter()
        .find(|p| p.kind == PlaceKind::Pub)
        .expect("the pub")
        .id;
    let pub_biz = w.business_at(pub_place).expect("the pub's business");
    let pub_acct = w.business_account(pub_biz);
    let (n_sp, sp) = entries(&w, "visitors' spend (Ashendell Castle)", start);
    let to_pub = w.ledger[start..]
        .iter()
        .filter(|e| e.reason == "visitors' spend (Ashendell Castle)")
        .all(|e| e.to == pub_acct);
    check(
        &mut r,
        "Visitors call at the pub when it is open and spend there: the pub's takings, in the ledger",
        n_sp > 0 && to_pub && sp == b.spend_p,
        format!("{n_sp} parties at the pub, £{} spent", sp / 100),
    );
    let (n_up, up) = entries(&w, "upkeep of Ashendell Castle", start);
    let marsh: Vec<_> = o
        .jobs
        .iter()
        .filter_map(|j| w.jobs[j.index()].holder)
        .map(|rid| w.resident(rid).household)
        .collect();
    let wages: i64 = w.ledger[start..]
        .iter()
        .filter(|e| {
            e.reason == "wages"
                && e.from == Account::Parish
                && marsh
                    .iter()
                    .any(|h| e.to == Account::Household(*h))
        })
        .map(|e| e.amount)
        .sum();
    check(
        &mut r,
        "The staff are paid at payday from the parish, with no education grant for them, and the castle's upkeep is billed",
        wages > 0 && wages == b.wages_p && n_up > 0 && up == b.upkeep_p,
        format!(
            "wages £{:.2}, upkeep £{:.2} ({n_up} paydays); since it opened: {}",
            wages as f64 / 100.0,
            up as f64 / 100.0,
            w.landmark_lines(0)[3]
        ),
    );
    r.panels
        .push(("Ashendell Castle a week after its staff came".into(), w.landmark_lines(0)));

    // 6. Inaccessible: a castle visitors cannot drive to draws nobody, and
    //    takes nothing from the one they can.
    {
        let mut v = w.clone();
        let alone = v.shared_people_a_year()[0];
        // An isolated footpath, and a keep by it, far from any road.
        v.submit(Command::BuildRoad {
            a: mm(-300, 200),
            b: mm(-260, 200),
            kind: EdgeKind::Footpath,
            bend: None,
            raised: false,
        })
        .expect("a footpath on its own");
        let k = v.submit(Command::BuildCastle {
            design: Design {
                name: "Lonely Keep".into(),
                pieces: vec![Spec::new(
                    Kind::Keep,
                    mm(-280, 190),
                    mm(-280, 176),
                    12_000,
                    18_000,
                )],
            },
        });
        let open = v.submit(Command::ReopenCastle {
            castle: 1,
            opening: Use::OpenRuin,
            admission_p: 0,
        });
        let before = v.landmarks.next_id;
        days(&mut v, 7);
        let lonely = v.opening_of(1).expect("open").book.clone();
        let came = v
            .landmarks
            .visits
            .iter()
            .filter(|x| x.castle == 1 && x.id >= before)
            .count();
        let shared = v.shared_people_a_year();
        check(
            &mut r,
            "A castle nobody can drive to draws no visitors and earns nothing, and takes nothing from one they can reach",
            k.is_ok()
                && open.is_ok()
                && came == 0
                && lonely.admission_p == 0
                && lonely.unreachable > 0
                && shared[0] == alone
                && shared[1] == 0,
            format!(
                "{k:?}; {open:?}; a week: {came} parties came, {} could not drive there; Ashendell draws {} a year (alone {alone})",
                lonely.unreachable, shared[0]
            ),
        );
    }

    // 7. Many castles: unused ones draw nothing; open ones share the
    //    region's visitors, never more than twice the best alone.
    {
        let mut v = w.clone();
        v.submit(Command::SetPublicWorks {
            mode: WorksMode::Creative,
            grant_p: 0,
        })
        .expect("Creative");
        let alone = v.shared_people_a_year()[0];
        v.submit(Command::BuildRoad {
            a: mm(120, 0),
            b: mm(-150, 0),
            kind: EdgeKind::Street,
            bend: None,
            raised: false,
        })
        .expect("a street west");
        let names = ["Ash Keep", "Birch Keep", "Cedar Keep", "Damson Keep"];
        let mut built = 0;
        for (k, n) in names.iter().enumerate() {
            if v.submit(far_keep(80 - 60 * k as i64, n)).is_ok() {
                built += 1;
            }
        }
        let unused_same = v.shared_people_a_year() == vec![alone];
        let before = v.landmarks.next_id;
        days(&mut v, 3);
        let to_unused = v
            .landmarks
            .visits
            .iter()
            .filter(|x| x.castle != 0 && x.id >= before)
            .count();
        let mut opened = 0;
        for c in 1..=built as u32 {
            // A whole new keep: roofed, so a museum.
            if v
                .submit(Command::ReopenCastle {
                    castle: c,
                    opening: Use::Museum,
                    admission_p: 1_200,
                })
                .is_ok()
            {
                opened += 1;
            }
        }
        let shared = v.shared_people_a_year();
        let best = (0..v.landmarks.list.len() as u32)
            .map(|c| v.alone_people_a_year(c))
            .max()
            .unwrap_or(0);
        let total: i64 = shared.iter().sum();
        let bound = best * pool_pm(shared.len()) / 1000;
        check(
            &mut r,
            "Castles nobody opens draw nothing; open ones share the region's visitors, all together at most twice the best alone",
            built == 4
                && unused_same
                && to_unused == 0
                && opened == 4
                && total <= bound + shared.len() as i64
                && total < 2 * best
                && shared[0] < alone,
            format!(
                "{built} keeps built, unused: Ashendell still {alone} a year, {to_unused} visits to them; all {} open: {total} a year together (best alone {best}, at most {bound}), Ashendell now {}",
                shared.len(),
                shared[0]
            ),
        );
    }

    // 8. Price and use: at three times the going rate nobody comes; an open
    //    ruin draws fewer than a museum.
    {
        let mut v = w.clone();
        let museum_a_year = v.alone_people_a_year(0);
        let high = v.submit(Command::ReopenCastle {
            castle: 0,
            opening: Use::Museum,
            admission_p: 3 * GOING_RATE_P,
        });
        let before = v.landmarks.next_id;
        days(&mut v, 7);
        let came = v
            .landmarks
            .visits
            .iter()
            .filter(|x| x.id >= before)
            .count();
        let mut ruin = ruin_world(Preset::Creative);
        let mut p = gatehouse_plan(&ruin);
        for j in p.jobs.iter_mut() {
            j.work = Work::Consolidate;
        }
        p.instant = true;
        ruin.submit(Command::RestoreCastle { plan: p })
            .expect("made safe");
        let open = ruin.submit(Command::ReopenCastle {
            castle: 0,
            opening: Use::OpenRuin,
            admission_p: 500,
        });
        let ruin_a_year = ruin.alone_people_a_year(0);
        check(
            &mut r,
            "Too dear, nobody comes; left an open ruin, it draws fewer than as a museum",
            high.is_ok() && came == 0 && open.is_ok() && 0 < ruin_a_year && ruin_a_year < museum_a_year,
            format!(
                "{high:?}; a week at £37.23: {came} parties; {open:?}: open ruin {ruin_a_year} a year, museum {museum_a_year}"
            ),
        );
    }

    // 9. Saved with visitors looking round, reopened: the same day follows.
    {
        let mut v = w.clone();
        let noon = (v.tick / TICKS_PER_DAY) * TICKS_PER_DAY + TICKS_PER_DAY + 13 * 3_600;
        v.run_until(noon);
        let seeing = v
            .landmarks
            .visits
            .iter()
            .filter(|x| x.phase == Phase::Seeing)
            .count();
        let mut back = World::load_string(&v.save_string()).expect("reloads");
        let t = v.tick + 2 * TICKS_PER_DAY;
        v.run_until(t);
        back.run_until(t);
        check(
            &mut r,
            "Saved with visitors looking round and reopened, the days that follow are the same",
            seeing > 0 && v.state_hash() == back.state_hash() && v.landmarks == back.landmarks,
            format!(
                "{seeing} parties looking round at 13:00; hash after 2 days {:016x} / {:016x}",
                v.state_hash(),
                back.state_hash()
            ),
        );
    }

    // 10. Determinism, invariants, undo.
    {
        let mut a = restored_world();
        let mut b = restored_world();
        for x in [&mut a, &mut b] {
            x.submit(museum()).expect("open");
            invite_staff(x).expect("staff");
            days(x, 5);
        }
        let mut u = restored_world();
        let saved = u.save_string();
        let mut h = EditHistory::new();
        let did = h.submit(&mut u, museum());
        let undone = h.undo(&mut u);
        check(
            &mut r,
            "Two runs give the same visitors; every invariant holds; reopening undoes exactly",
            a.state_hash() == b.state_hash()
                && a.landmarks == b.landmarks
                && a.check_invariants().is_empty()
                && did.is_ok()
                && undone.is_ok()
                && u.save_string() == saved,
            format!(
                "{:016x} / {:016x}; {} violations; {undone:?}",
                a.state_hash(),
                b.state_hash(),
                a.check_invariants().len()
            ),
        );
    }
    r
}

pub fn markdown(r: &LandmarkReport, build: &str, wall: &str) -> String {
    let pass = r.checks.iter().filter(|c| c.pass).count();
    let mut s = format!(
        "# Section 59: a restored castle reopened to visitors (T-10)\n\nBuild {build}, {wall}. {pass}/{} checks pass.\n\n",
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
    for (title, lines) in &r.panels {
        s.push_str(&format!("\n## {title}\n\n```\n{}\n```\n", lines.join("\n")));
    }
    s
}
