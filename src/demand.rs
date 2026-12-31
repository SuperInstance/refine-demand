use crate::error::DemandError;
use crate::grid::{Cell, Grid};

/// Rule name written into the demand receipt.
pub const RULE_OCCUPANCY_BOUNDARY_4: &str = "occupancy-boundary-4";

/// Edge rule: 4-neighbors wrap on a torus. Documented for spasim's 2D torus.
pub const EDGE_RULE: &str = "torus";

fn wrap(i: isize, side: usize) -> usize {
    let s = side as isize;
    (((i % s) + s) % s) as usize
}

fn neighbors4(x: usize, y: usize, side: usize) -> [(usize, usize); 4] {
    let xi = x as isize;
    let yi = y as isize;
    [
        (wrap(xi - 1, side), y),
        (wrap(xi + 1, side), y),
        (x, wrap(yi - 1, side)),
        (x, wrap(yi + 1, side)),
    ]
}

/// Occupancy-boundary demand on a fine grid.
///
/// A fine cell is demanded when:
/// - it is occupied and at least one 4-neighbor is empty or missing, or
/// - it is empty and at least one 4-neighbor is occupied.
///
/// Missing neighbors count as boundary. A missing cell itself is not named
/// by this rule. Edges wrap: the grid is a torus.
pub fn occupancy_boundary_demand(grid: &Grid) -> Result<Vec<u32>, DemandError> {
    let side = grid.side();
    let mut demand = Vec::new();
    for y in 0..side {
        for x in 0..side {
            let cell = grid.get(x, y)?;
            let mut neighbor_empty_or_missing = false;
            let mut neighbor_occupied = false;
            for (nx, ny) in neighbors4(x, y, side) {
                match grid.get(nx, ny)? {
                    Cell::Empty | Cell::Missing => neighbor_empty_or_missing = true,
                    Cell::Occupied => neighbor_occupied = true,
                }
            }
            let named = match cell {
                Cell::Occupied => neighbor_empty_or_missing,
                Cell::Empty => neighbor_occupied,
                Cell::Missing => false,
            };
            if named {
                demand.push((y * side + x) as u32);
            }
        }
    }
    Ok(demand)
}

/// True when two index lists name the same set.
pub fn same_index_set(a: &[u32], b: &[u32]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut aa = a.to_vec();
    let mut bb = b.to_vec();
    aa.sort_unstable();
    bb.sort_unstable();
    aa == bb
}
