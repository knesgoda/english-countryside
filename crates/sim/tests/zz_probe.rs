use ec_sim::winter_report::*;
use ec_sim::works::WorksMode;
use ec_sim::model::*;
use ec_sim::winter::*;
use ec_sim_core::time::at;

#[test]
fn probe() {
    let (mut w, d0) = village(WorksMode::Management, 0, true);
    let first = at(winter_start(d0) + 3, 18, 0);
    println!("first {first} parish {}", w.balance(Account::Parish));
    w.run_until(first - 3600);
    let all = w.balance(Account::Parish);
    let _ = all;
    let e = w.graph.edges.iter().find(|e| !e.removed && e.road.is_some_and(|r| w.on_grit_route(r))).map(|e| e.id);
    println!("edge {e:?} runs {:?}", w.winter.runs.iter().map(|r| (r.at, r.went)).collect::<Vec<_>>());
    let mut t = first - 1800;
    while t < first + 16 * 3600 {
        t += 1800;
        w.run_until(t + 1);
        println!("{t} surf {:?} street {:?} salted {} until {} road {}", w.winter.surface, e.map(|e| w.edge_surface(e)), w.salted_now(), w.winter.salted_until, w.road_temp_now());
    }
}
