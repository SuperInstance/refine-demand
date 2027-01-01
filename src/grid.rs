use crate::error::DemandError;

/// Fine grid side used for the spasim observe tape.
pub const FINE_SIDE: usize = 128;
/// Fixed-point scale: `round(x * 65536)`.
pub const FIXED_SCALE: f64 = 65536.0;

/// One occupancy cell. Missing is distinct from empty and occupied.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Missing,
    Empty,
    Occupied,
}

/// Square occupancy grid, row-major.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    side: usize,
    cells: Vec<Cell>,
}

impl Grid {
    pub fn filled(side: usize, fill: Cell) -> Result<Self, DemandError> {
        if side == 0 {
            return Err(DemandError::BadGrid { side });
        }
        Ok(Self {
            side,
            cells: vec![fill; side * side],
        })
    }

    pub fn side(&self) -> usize {
        self.side
    }

    pub fn len(&self) -> usize {
        self.cells.len()
    }

    pub fn is_empty(&self) -> bool {
        self.cells.is_empty()
    }

    pub fn cells(&self) -> &[Cell] {
        &self.cells
    }

    fn offset(&self, x: usize, y: usize) -> Result<usize, DemandError> {
        if x >= self.side || y >= self.side {
            return Err(DemandError::IndexOutOfRange {
                index: y.saturating_mul(self.side).saturating_add(x),
                cells: self.cells.len(),
            });
        }
        Ok(y * self.side + x)
    }

    pub fn get(&self, x: usize, y: usize) -> Result<Cell, DemandError> {
        Ok(self.cells[self.offset(x, y)?])
    }

    pub fn set(&mut self, x: usize, y: usize, cell: Cell) -> Result<(), DemandError> {
        let i = self.offset(x, y)?;
        self.cells[i] = cell;
        Ok(())
    }

    pub fn get_index(&self, index: usize) -> Result<Cell, DemandError> {
        self.cells
            .get(index)
            .copied()
            .ok_or(DemandError::IndexOutOfRange {
                index,
                cells: self.cells.len(),
            })
    }

    pub fn count(&self, want: Cell) -> usize {
        self.cells.iter().filter(|c| **c == want).count()
    }

    /// Occupied cell indices, row-major order.
    pub fn occupied_indices(&self) -> Vec<u32> {
        self.cells
            .iter()
            .enumerate()
            .filter(|(_, c)| **c == Cell::Occupied)
            .map(|(i, _)| i as u32)
            .collect()
    }
}

/// Map a world coordinate to a fine cell index.
pub fn cell_index(x: f64, y: f64) -> (usize, usize) {
    (axis_cell(x), axis_cell(y))
}

fn axis_cell(v: f64) -> usize {
    let xf = (v * FIXED_SCALE).round() as i64;
    if xf < 0 {
        0
    } else {
        ((xf >> 24) as usize).min(FINE_SIDE - 1)
    }
}

/// Mark listed world positions occupied on an otherwise empty fine grid.
pub fn occupy_positions(positions: &[(f64, f64)]) -> Result<Grid, DemandError> {
    let mut grid = Grid::filled(FINE_SIDE, Cell::Empty)?;
    for &(x, y) in positions {
        let (cx, cy) = cell_index(x, y);
        grid.set(cx, cy, Cell::Occupied)?;
    }
    Ok(grid)
}

/// Coarse OR hull at factor 2. Occupied if any child is occupied.
/// Empty only if every child is empty. Otherwise missing.
pub fn coarse_or_factor2(fine: &Grid) -> Result<Grid, DemandError> {
    if fine.side() % 2 != 0 {
        return Err(DemandError::BadGrid { side: fine.side() });
    }
    let coarse_side = fine.side() / 2;
    let mut coarse = Grid::filled(coarse_side, Cell::Missing)?;
    for cy in 0..coarse_side {
        for cx in 0..coarse_side {
            let mut any_occ = false;
            let mut all_empty = true;
            for dy in 0..2 {
                for dx in 0..2 {
                    match fine.get(cx * 2 + dx, cy * 2 + dy)? {
                        Cell::Occupied => {
                            any_occ = true;
                            all_empty = false;
                        }
                        Cell::Empty => {}
                        Cell::Missing => all_empty = false,
                    }
                }
            }
            let cell = if any_occ {
                Cell::Occupied
            } else if all_empty {
                Cell::Empty
            } else {
                Cell::Missing
            };
            coarse.set(cx, cy, cell)?;
        }
    }
    Ok(coarse)
}
