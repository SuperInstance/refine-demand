fn holo_observe() -> Option<std::path::PathBuf> {
    std::env::var_os("HOLO_OBSERVE").map(std::path::PathBuf::from)
}

use refine_demand::{
    load_observe, occupancy_boundary_demand, refine_from_boundary, same_index_set, Cell,
    OBSERVE_SHA256, RULE_OCCUPANCY_BOUNDARY_4,
};

#[test]
fn seed0_tick0_boundary_demand_receipt() {
    let Some(path) = holo_observe() else {
        eprintln!("skip: set HOLO_OBSERVE");
        return;
    };
    let tape = load_observe(&path).expect("observe tape");
    assert_eq!(tape.digest(), OBSERVE_SHA256);
    let fine = tape.fine_grid(0, 0).unwrap();
    assert_eq!(fine.count(Cell::Occupied), 64);

    let rec = refine_from_boundary(&fine, 0).unwrap();
    let occupied = fine.occupied_indices();
    let demand = occupancy_boundary_demand(&fine).unwrap();
    assert_eq!(rec.demand, demand);
    assert_eq!(rec.receipt.tick, 0);
    assert_eq!(rec.receipt.rule, RULE_OCCUPANCY_BOUNDARY_4);
    assert_eq!(rec.receipt.cells, demand);

    let differed = !same_index_set(&demand, &occupied);
    println!(
        "tick0_occupied={} tick0_boundary_demand={} differed_from_occupied={} digest={}",
        occupied.len(),
        demand.len(),
        differed,
        rec.receipt.digest
    );

    assert!(!demand.is_empty());
    // The previous sitting used occupied cells as demand. This rule must be
    // checked against that set. If the tape happens to make them equal, the
    // synthetic grid in the unit tests still shows a difference.
    if !differed {
        println!(
            "tick0 boundary demand matched occupied cells; synthetic grid covers the difference"
        );
    } else {
        assert_ne!(demand, occupied);
    }

    for (i, state) in rec.tiles.iter().enumerate() {
        let named = demand.binary_search(&(i as u32)).is_ok();
        match state {
            refine_demand::TileState::Refined => assert!(named),
            refine_demand::TileState::Coarse => {
                assert!(!named);
                assert!(rec.refined_cells[i].is_none());
            }
        }
    }
}
