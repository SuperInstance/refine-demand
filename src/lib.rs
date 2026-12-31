//! Occupancy-boundary demand, refine of named tiles, and a demand receipt.
//!
//! Start coarse. Build a demand set. Refine only demanded tiles. Unnamed
//! tiles stay coarse. Every refined tile is named, every named tile is
//! refined. A demand-set equality is not a t-minus policy by itself.
//!
//! ```
//! use refine_demand::{occupancy_boundary_demand, occupy_positions, Cell, Grid};
//!
//! let mut grid = Grid::filled(4, Cell::Empty).unwrap();
//! grid.set(1, 1, Cell::Occupied).unwrap();
//! let demand = occupancy_boundary_demand(&grid).unwrap();
//! assert!(demand.contains(&5));
//! let occupied = grid.occupied_indices();
//! assert_ne!(demand, occupied);
//! let _ = occupy_positions;
//! ```

#![forbid(unsafe_code)]

mod demand;
mod error;
mod grid;
mod receipt;
mod refine;
mod sha256;
mod tape;

pub use demand::{
    occupancy_boundary_demand, same_index_set, EDGE_RULE, RULE_OCCUPANCY_BOUNDARY_4,
};
pub use error::DemandError;
pub use grid::{
    cell_index, coarse_or_factor2, occupy_positions, Cell, Grid, FINE_SIDE, FIXED_SCALE,
};
pub use receipt::{canonical_demand_bytes, receipt_demand, DemandReceipt};
pub use refine::{
    apply_refine, check_named_equals_refined, refine_from_boundary, RefineRecord, TileState,
};
pub use sha256::{hex32, sha256};
pub use tape::{
    load_observe, parse_observe, ObserveRec, ObserveTape, OBSERVE_ENV, ENTITIES,
    OBSERVE_SHA256, RECORD_BYTES, SEEDS, TAPE_RECORDS, TICKS,
};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isolated_occupied_cell_and_empty_neighbors_are_demanded() {
        let mut grid = Grid::filled(4, Cell::Empty).unwrap();
        grid.set(1, 1, Cell::Occupied).unwrap();
        let demand = occupancy_boundary_demand(&grid).unwrap();
        // occupied cell index 1*4+1 = 5, plus four empty neighbors 1, 4, 6, 9
        assert_eq!(demand, vec![1, 4, 5, 6, 9]);
        assert_ne!(demand, grid.occupied_indices());
    }

    #[test]
    fn missing_neighbor_counts_as_boundary() {
        let mut grid = Grid::filled(4, Cell::Occupied).unwrap();
        grid.set(0, 0, Cell::Missing).unwrap();
        let demand = occupancy_boundary_demand(&grid).unwrap();
        // occupied neighbors of the missing cell: (1,0)=1 and (0,1)=4, torus also (3,0)=3 and (0,3)=12
        assert!(demand.contains(&1));
        assert!(demand.contains(&4));
        assert!(demand.contains(&3));
        assert!(demand.contains(&12));
        assert!(!demand.contains(&0));
    }

    #[test]
    fn interior_occupied_block_is_not_all_demanded() {
        let mut grid = Grid::filled(6, Cell::Empty).unwrap();
        for y in 1..5 {
            for x in 1..5 {
                grid.set(x, y, Cell::Occupied).unwrap();
            }
        }
        let demand = occupancy_boundary_demand(&grid).unwrap();
        // center of the 4x4 occupied block: (2,2) and (3,3) have occupied 4-neighbors
        let center_a = 2 * 6 + 2;
        let center_b = 3 * 6 + 3;
        assert!(!demand.contains(&(center_a as u32)));
        assert!(!demand.contains(&(center_b as u32)));
        assert_ne!(demand, grid.occupied_indices());
    }

    #[test]
    fn named_equals_refined_and_unnamed_stay_coarse() {
        let mut fine = Grid::filled(4, Cell::Empty).unwrap();
        fine.set(1, 1, Cell::Occupied).unwrap();
        let rec = refine_from_boundary(&fine, 0).unwrap();
        check_named_equals_refined(&rec.demand, &rec.tiles).unwrap();
        for (i, state) in rec.tiles.iter().enumerate() {
            let named = rec.demand.contains(&(i as u32));
            match state {
                TileState::Refined => assert!(named),
                TileState::Coarse => assert!(!named),
            }
        }
        assert_eq!(rec.receipt.rule, RULE_OCCUPANCY_BOUNDARY_4);
        assert_eq!(rec.receipt.edge, EDGE_RULE);
        assert_eq!(rec.receipt.digest.len(), 64);
    }

    #[test]
    fn unnamed_refine_is_refused() {
        let tiles = vec![TileState::Coarse, TileState::Refined];
        let err = check_named_equals_refined(&[], &tiles).unwrap_err();
        assert!(matches!(err, DemandError::UnnamedRefined { index: 1 }));
    }

    #[test]
    fn named_coarse_is_refused() {
        let tiles = vec![TileState::Coarse, TileState::Coarse];
        let err = check_named_equals_refined(&[1], &tiles).unwrap_err();
        assert!(matches!(err, DemandError::NamedCoarse { index: 1 }));
    }

    #[test]
    fn synthetic_grid_demand_differs_from_occupied() {
        // Solid occupied interior: occupied set includes interior cells that
        // the boundary rule does not name, and empty cells that it does name.
        let mut grid = Grid::filled(8, Cell::Empty).unwrap();
        for y in 2..6 {
            for x in 2..6 {
                grid.set(x, y, Cell::Occupied).unwrap();
            }
        }
        let demand = occupancy_boundary_demand(&grid).unwrap();
        let occupied = grid.occupied_indices();
        assert!(!same_index_set(&demand, &occupied));
        assert!(occupied.iter().any(|i| !demand.contains(i)));
        assert!(demand.iter().any(|i| !occupied.contains(i)));
    }
}
