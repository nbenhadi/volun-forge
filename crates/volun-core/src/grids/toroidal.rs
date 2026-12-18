use crate::{CellId, Grid, GridError, Limits, SquareGrid};

/// A rectangular grid whose edges touch the opposite edges.
///
/// The last column touches the first, and the last row touches the first.
///
/// Every cell has four neighbors, also those on the edges. A side of one or
/// two cells has no cell that wraps to a different neighbor, so it gives
/// fewer.
///
/// ```
/// use volun_core::{Grid, ToroidalGrid};
///
/// let grid = ToroidalGrid::new(4, 3)?;
/// let corner = grid.cell(0, 0).ok_or("the cell is in the grid")?;
/// assert_eq!(grid.neighbors(corner).count(), 4);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ToroidalGrid {
    square: SquareGrid,
}

impl ToroidalGrid {
    /// Creates a grid of `width` by `height` cells.
    ///
    /// # Errors
    ///
    /// Returns [`GridError::Empty`] when a side is zero, and
    /// [`GridError::TooLarge`] when the grid has more cells than the default
    /// [`Limits`] allow.
    pub fn new(width: u32, height: u32) -> Result<Self, GridError> {
        Self::with_limits(width, height, Limits::new())
    }

    /// Creates a grid of `width` by `height` cells, with the limits that are given.
    ///
    /// # Errors
    ///
    /// Returns [`GridError::Empty`] when a side is zero, and
    /// [`GridError::TooLarge`] when the grid has more cells than the limits
    /// allow, or more than a `u32` can count.
    pub fn with_limits(width: u32, height: u32, limits: Limits) -> Result<Self, GridError> {
        SquareGrid::with_limits(width, height, limits).map(|square| Self { square })
    }

    /// Returns the number of columns. It is never zero.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.square.width()
    }

    /// Returns the number of rows. It is never zero.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.square.height()
    }

    /// Returns the cell at column `x` and row `y`, if it is in the grid.
    #[must_use]
    pub fn cell(&self, x: u32, y: u32) -> Option<CellId> {
        self.square.cell(x, y)
    }

    /// Returns the column and the row of `cell`, if it is in the grid.
    #[must_use]
    pub fn position(&self, cell: CellId) -> Option<(u32, u32)> {
        self.square.position(cell)
    }
}

impl Grid for ToroidalGrid {
    fn cell_count(&self) -> usize {
        self.square.cell_count()
    }

    fn neighbors(&self, cell: CellId) -> impl Iterator<Item = CellId> {
        let (width, height) = (self.width(), self.height());
        let around = self.position(cell).map(|(x, y)| {
            [
                (x, before(y, height)),
                (after(x, width), y),
                (x, after(y, height)),
                (before(x, width), y),
            ]
            .map(|(nx, ny)| CellId::new(ny * width + nx))
        });
        around.into_iter().flat_map(move |ids| {
            (0..ids.len())
                .filter(move |&at| ids[at] != cell && !ids[..at].contains(&ids[at]))
                .map(move |at| ids[at])
        })
    }
}

fn before(value: u32, length: u32) -> u32 {
    value.checked_sub(1).unwrap_or(length - 1)
}

fn after(value: u32, length: u32) -> u32 {
    if value + 1 == length { 0 } else { value + 1 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{check_every_generic_generator, check_grid_contract, id, indexes};

    fn grid(width: u32, height: u32) -> Result<ToroidalGrid, GridError> {
        ToroidalGrid::new(width, height)
    }

    fn neighbors(grid: ToroidalGrid, x: u32, y: u32) -> Vec<usize> {
        grid.cell(x, y)
            .map(|cell| indexes(grid.neighbors(cell)))
            .unwrap_or_default()
    }

    #[test]
    fn rejects_an_empty_grid() {
        assert_eq!(ToroidalGrid::new(0, 3), Err(GridError::Empty));
        assert_eq!(ToroidalGrid::new(3, 0), Err(GridError::Empty));
    }

    #[test]
    fn rejects_a_grid_that_does_not_fit() {
        assert_eq!(ToroidalGrid::new(u32::MAX, 2), Err(GridError::TooLarge));
        let limits = Limits::new().with_max_cells(8);
        assert!(ToroidalGrid::with_limits(4, 2, limits).is_ok());
        assert_eq!(
            ToroidalGrid::with_limits(3, 3, limits),
            Err(GridError::TooLarge)
        );
    }

    #[test]
    fn counts_and_places_the_cells_like_the_square_grid() -> Result<(), GridError> {
        let torus = grid(4, 3)?;
        let square = SquareGrid::new(4, 3)?;
        assert_eq!((torus.width(), torus.height()), (4, 3));
        assert_eq!(torus.cell_count(), square.cell_count());
        for cell in square.cells() {
            assert_eq!(torus.position(cell), square.position(cell));
        }
        assert_eq!(torus.cell(4, 0), None);
        assert_eq!(torus.cell(0, 3), None);
        Ok(())
    }

    #[test]
    fn a_cell_in_a_corner_wraps_to_the_other_side() -> Result<(), GridError> {
        assert_eq!(neighbors(grid(4, 3)?, 0, 0), [8, 1, 4, 3]);
        assert_eq!(neighbors(grid(4, 3)?, 3, 2), [7, 8, 3, 10]);
        Ok(())
    }

    #[test]
    fn a_cell_in_the_middle_has_the_neighbors_of_a_square_grid() -> Result<(), GridError> {
        assert_eq!(neighbors(grid(5, 5)?, 2, 2), [7, 13, 17, 11]);
        Ok(())
    }

    #[test]
    fn every_cell_has_four_neighbors_when_both_sides_are_longer_than_two() -> Result<(), GridError>
    {
        let torus = grid(5, 4)?;
        assert!(torus.cells().all(|cell| torus.neighbors(cell).count() == 4));
        assert_eq!(torus.edges().count(), 2 * 5 * 4);
        Ok(())
    }

    #[test]
    fn a_side_of_two_does_not_give_a_neighbor_twice() -> Result<(), GridError> {
        assert_eq!(neighbors(grid(2, 5)?, 0, 0), [8, 1, 2]);
        assert_eq!(neighbors(grid(2, 2)?, 0, 0), [2, 1]);
        Ok(())
    }

    #[test]
    fn a_side_of_one_does_not_make_a_cell_its_own_neighbor() -> Result<(), GridError> {
        assert_eq!(neighbors(grid(1, 5)?, 0, 0), [4, 1]);
        assert_eq!(neighbors(grid(5, 1)?, 0, 0), [1, 4]);
        assert_eq!(neighbors(grid(1, 1)?, 0, 0), Vec::<usize>::new());
        Ok(())
    }

    #[test]
    fn a_cell_outside_of_the_grid_has_no_neighbors() -> Result<(), GridError> {
        assert_eq!(grid(4, 3)?.neighbors(id(12)).count(), 0);
        Ok(())
    }

    #[test]
    fn every_generator_and_solver_works_on_it() -> Result<(), Box<dyn std::error::Error>> {
        for (width, height) in [(1, 1), (1, 6), (6, 1), (2, 2), (2, 7), (3, 3), (8, 5)] {
            check_grid_contract(&grid(width, height)?);
            check_every_generic_generator(grid(width, height)?)?;
        }
        Ok(())
    }

    #[cfg(not(target_family = "wasm"))]
    mod properties {
        use proptest::prelude::*;

        use super::*;

        proptest! {
            #[test]
            fn keeps_the_contract_of_a_grid(width in 1_u32..=12, height in 1_u32..=12) {
                let torus = grid(width, height)?;
                check_grid_contract(&torus);
            }
        }
    }
}
