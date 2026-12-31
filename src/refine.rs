use crate::demand::occupancy_boundary_demand;
use crate::error::DemandError;
use crate::grid::{coarse_or_factor2, Cell, Grid};
use crate::receipt::{receipt_demand, DemandReceipt};

/// Tile state after a refine pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TileState {
    Coarse,
    Refined,
}

/// Result of starting coarse and refining only demanded tiles.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RefineRecord {
    pub tick: u64,
    pub coarse: Grid,
    pub demand: Vec<u32>,
    pub tiles: Vec<TileState>,
    pub refined_cells: Vec<Option<Cell>>,
    pub receipt: DemandReceipt,
}

/// Start coarse. Build the occupancy-boundary demand set. Refine only named tiles.
/// Unnamed tiles stay coarse.
pub fn refine_from_boundary(fine: &Grid, tick: u64) -> Result<RefineRecord, DemandError> {
    let coarse = coarse_or_factor2(fine)?;
    let demand = occupancy_boundary_demand(fine)?;
    apply_refine(fine, &coarse, tick, &demand)
}

/// Apply a caller-supplied demand set. Every named tile is refined.
/// Every refined tile must be named.
pub fn apply_refine(
    fine: &Grid,
    coarse: &Grid,
    tick: u64,
    demand: &[u32],
) -> Result<RefineRecord, DemandError> {
    let n = fine.len();
    let mut tiles = vec![TileState::Coarse; n];
    let mut refined_cells = vec![None; n];
    for &idx in demand {
        let i = idx as usize;
        if i >= n {
            return Err(DemandError::IndexOutOfRange { index: i, cells: n });
        }
        tiles[i] = TileState::Refined;
        refined_cells[i] = Some(fine.get_index(i)?);
    }
    check_named_equals_refined(demand, &tiles)?;
    let receipt = receipt_demand(tick, fine.side() as u32, demand)?;
    Ok(RefineRecord {
        tick,
        coarse: coarse.clone(),
        demand: demand.to_vec(),
        tiles,
        refined_cells,
        receipt,
    })
}

/// Every refined tile is named, every named tile is refined.
pub fn check_named_equals_refined(demand: &[u32], tiles: &[TileState]) -> Result<(), DemandError> {
    let mut named = vec![false; tiles.len()];
    for &idx in demand {
        let i = idx as usize;
        if i >= tiles.len() {
            return Err(DemandError::IndexOutOfRange {
                index: i,
                cells: tiles.len(),
            });
        }
        named[i] = true;
        if tiles[i] != TileState::Refined {
            return Err(DemandError::NamedCoarse { index: i });
        }
    }
    for (i, state) in tiles.iter().enumerate() {
        if *state == TileState::Refined && !named[i] {
            return Err(DemandError::UnnamedRefined { index: i });
        }
        if named[i] && *state != TileState::Refined {
            return Err(DemandError::NamedCoarse { index: i });
        }
    }
    Ok(())
}
