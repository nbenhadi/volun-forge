use crate::{CellId, Grid};

/// The error of building a grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum GridError {
    /// A side of the grid is zero.
    #[error("a grid needs at least one cell")]
    Empty,
    /// The number of cells is more than a `CellId` can hold.
    #[error("the grid has too many cells")]
    TooLarge,
}

/// A grid of square cells. Each cell touches the four cells next to it.
///
/// ```
/// use volun_core::{Grid, SquareGrid};
///
/// let grid = SquareGrid::new(3, 3)?;
/// let middle = grid.cell(1, 1).ok_or("the cell is in the grid")?;
/// assert_eq!(grid.neighbors(middle).count(), 4);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SquareGrid {
    width: u32,
    height: u32,
}

impl SquareGrid {
    /// Creates a grid of `width` by `height` cells.
    ///
    /// # Errors
    ///
    /// Returns [`GridError::Empty`] when a side is zero, and
    /// [`GridError::TooLarge`] when the cells do not fit in a `u32`.
    pub fn new(width: u32, height: u32) -> Result<Self, GridError> {
        if width == 0 || height == 0 {
            return Err(GridError::Empty);
        }
        width.checked_mul(height).ok_or(GridError::TooLarge)?;
        Ok(Self { width, height })
    }

    /// Returns the number of columns. It is never zero.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Returns the number of rows. It is never zero.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
    }

    /// Returns the cell at column `x` and row `y`, if it is in the grid.
    #[must_use]
    pub fn cell(&self, x: u32, y: u32) -> Option<CellId> {
        (x < self.width && y < self.height).then(|| CellId::new(y * self.width + x))
    }

    /// Returns the column and the row of `cell`, if it is in the grid.
    #[must_use]
    pub fn position(&self, cell: CellId) -> Option<(u32, u32)> {
        let index = u32::try_from(cell.index()).ok()?;
        (index < self.width * self.height).then(|| (index % self.width, index / self.width))
    }
}

impl Grid for SquareGrid {
    fn cell_count(&self) -> usize {
        self.width as usize * self.height as usize
    }

    fn neighbors(&self, cell: CellId) -> impl Iterator<Item = CellId> {
        let (width, height) = (self.width, self.height);
        self.position(cell).into_iter().flat_map(move |(x, y)| {
            [
                y.checked_sub(1).map(|up| (x, up)),
                (x + 1 < width).then_some((x + 1, y)),
                (y + 1 < height).then_some((x, y + 1)),
                x.checked_sub(1).map(|left| (left, y)),
            ]
            .into_iter()
            .flatten()
            .map(move |(nx, ny)| CellId::new(ny * width + nx))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grid(width: u32, height: u32) -> Result<SquareGrid, GridError> {
        SquareGrid::new(width, height)
    }

    fn ids(cells: impl Iterator<Item = CellId>) -> Vec<usize> {
        cells.map(CellId::index).collect()
    }

    #[test]
    fn rejects_an_empty_grid() {
        assert_eq!(grid(0, 3), Err(GridError::Empty));
        assert_eq!(grid(3, 0), Err(GridError::Empty));
    }

    #[test]
    fn rejects_a_grid_that_does_not_fit() {
        assert_eq!(grid(65_536, 65_536), Err(GridError::TooLarge));
    }

    #[test]
    fn counts_the_cells() -> Result<(), GridError> {
        assert_eq!(grid(4, 3)?.cell_count(), 12);
        Ok(())
    }

    #[test]
    fn indexes_a_cell_by_row_then_column() -> Result<(), GridError> {
        let grid = grid(4, 3)?;
        assert_eq!(grid.cell(0, 0).map(CellId::index), Some(0));
        assert_eq!(grid.cell(3, 0).map(CellId::index), Some(3));
        assert_eq!(grid.cell(0, 1).map(CellId::index), Some(4));
        assert_eq!(grid.cell(3, 2).map(CellId::index), Some(11));
        Ok(())
    }

    #[test]
    fn finds_no_cell_outside_the_grid() -> Result<(), GridError> {
        let grid = grid(4, 3)?;
        assert_eq!(grid.cell(4, 0), None);
        assert_eq!(grid.cell(0, 3), None);
        assert_eq!(grid.position(CellId::new(12)), None);
        assert!(!grid.contains(CellId::new(12)));
        assert!(grid.contains(CellId::new(11)));
        Ok(())
    }

    #[test]
    fn gives_back_the_position_of_a_cell() -> Result<(), GridError> {
        let grid = grid(4, 3)?;
        assert_eq!(grid.position(CellId::new(0)), Some((0, 0)));
        assert_eq!(grid.position(CellId::new(6)), Some((2, 1)));
        assert_eq!(grid.position(CellId::new(11)), Some((3, 2)));
        Ok(())
    }

    #[test]
    fn a_corner_has_two_neighbors() -> Result<(), GridError> {
        let grid = grid(3, 3)?;
        assert_eq!(ids(grid.neighbors(CellId::new(0))), [1, 3]);
        assert_eq!(ids(grid.neighbors(CellId::new(8))), [5, 7]);
        Ok(())
    }

    #[test]
    fn an_edge_has_three_neighbors() -> Result<(), GridError> {
        let grid = grid(3, 3)?;
        assert_eq!(ids(grid.neighbors(CellId::new(1))), [2, 4, 0]);
        assert_eq!(ids(grid.neighbors(CellId::new(3))), [0, 4, 6]);
        Ok(())
    }

    #[test]
    fn the_middle_has_four_neighbors_in_a_fixed_order() -> Result<(), GridError> {
        let grid = grid(3, 3)?;
        assert_eq!(ids(grid.neighbors(CellId::new(4))), [1, 5, 7, 3]);
        Ok(())
    }

    #[test]
    fn a_single_cell_has_no_neighbors() -> Result<(), GridError> {
        assert_eq!(
            ids(grid(1, 1)?.neighbors(CellId::new(0))),
            Vec::<usize>::new()
        );
        Ok(())
    }

    #[test]
    fn a_cell_outside_the_grid_has_no_neighbors() -> Result<(), GridError> {
        assert_eq!(
            ids(grid(3, 3)?.neighbors(CellId::new(9))),
            Vec::<usize>::new()
        );
        Ok(())
    }

    #[test]
    fn neighbors_are_symmetric() -> Result<(), GridError> {
        let grid = grid(5, 4)?;
        for a in (0..20).map(CellId::new) {
            for b in grid.neighbors(a) {
                assert!(grid.neighbors(b).any(|c| c == a));
            }
        }
        Ok(())
    }
}
