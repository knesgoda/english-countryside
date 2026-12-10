use ec_sim::*;
use ec_sim_core::time::{at, fmt_hm};
fn main() {
    let (mut w, r) = build_fixture(ACCEPTANCE_SEED);
    w.trace_enabled = true;
    for (h, m) in [(8, 30), (9, 5), (12, 0), (18, 0)] {
        w.run_until(at(1, h, m));
        println!(
            "== {} shelf={} inv={:?}",
            fmt_hm(w.tick),
            w.shops[0].shelf_units,
            w.check_invariants()
        );
        for s in &r.shipments {
            let d = w.diagnose(*s);
            println!(
                "  {} {:?} {:?} owner={}",
                s,
                w.shipment(*s).phase,
                d.state,
                d.payload_owner
            );
            for c in &d.causes {
                println!("     {:?}: {}", c.0, c.1);
            }
        }
        for l in w.shop_report(r.shop) {
            println!("  | {l}");
        }
    }
    let res = w.submit(Command::PlaceTemporaryAccess {
        a: r.street_in_front,
        b: r.rear_yard,
    });
    println!("bad attempt: {res:?}");
    let res = w.submit(Command::PlaceTemporaryAccess {
        a: r.side_passage_street,
        b: r.yard_side_gate,
    });
    println!("good attempt: {res:?}");
    w.run_until(at(1, 18, 30));
    println!(
        "== {} shelf={} inv={:?}",
        fmt_hm(w.tick),
        w.shops[0].shelf_units,
        w.check_invariants()
    );
    for s in &r.shipments {
        println!("{s} {:?}", w.shipment(*s).history);
    }
    w.run_until(at(2, 12, 0));
    println!(
        "== {} shelf={} inv={:?}",
        fmt_hm(w.tick),
        w.shops[0].shelf_units,
        w.check_invariants()
    );
    for s in &r.shipments {
        println!("{s} {:?} {:?}", w.shipment(*s).phase, w.diagnose(*s).state);
    }
    println!("trace lines {}", w.trace.len());
    for l in w
        .trace
        .iter()
        .filter(|l| l.contains("SHP") || l.contains("REP"))
    {
        println!("{l}");
    }
}
