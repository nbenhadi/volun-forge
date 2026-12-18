use crate::shape::outline;
use crate::{CellId, Grid, Limits, Point, Segment, Shape};

/// The error of building a grid.
///
/// ```
/// use volun_core::{GridError, SquareGrid};
///
/// assert_eq!(SquareGrid::new(0, 3), Err(GridError::Empty));
/// assert_eq!(SquareGrid::new(100_000, 100_000), Err(GridError::TooLarge));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum GridError {
    /// A side of the grid is zero.
    #[error("a grid needs at least one cell")]
    Empty,
    /// The grid has more cells than the limits allow, or than a `CellId` can
    /// hold.
    #[error("the grid has too many cells")]
    TooLarge,
    /// The shape cannot have its cells touch one another, so no maze can reach
    /// all of them.
    #[error("the cells of the grid do not all touch")]
    Disconnected,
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
    /// [`GridError::TooLarge`] when the grid has more cells than the default
    /// [`Limits`] allow. It does not ask for memory: it only keeps the two
    /// numbers.
    pub fn new(width: u32, height: u32) -> Result<Self, GridError> {
        Self::with_limits(width, height, Limits::new())
    }

    /// Creates a grid of `width` by `height` cells, with the limits that are
    /// given. Use it when the source of the size can be trusted and a bigger
    /// grid is needed on purpose.
    ///
    /// # Errors
    ///
    /// Returns [`GridError::Empty`] when a side is zero, and
    /// [`GridError::TooLarge`] when the grid has more cells than the limits
    /// allow, or more than a `u32` can count.
    pub fn with_limits(width: u32, height: u32, limits: Limits) -> Result<Self, GridError> {
        if width == 0 || height == 0 {
            return Err(GridError::Empty);
        }
        let cells = width.checked_mul(height).ok_or(GridError::TooLarge)?;
        if cells > limits.max_cells() {
            return Err(GridError::TooLarge);
        }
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
        let index = cell.value();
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

impl Shape for SquareGrid {
    fn wall(&self, first: CellId, second: CellId) -> Option<Segment> {
        let (first_x, first_y) = self.position(first)?;
        let (second_x, second_y) = self.position(second)?;
        let (x, y) = (
            f64::from(first_x.max(second_x)),
            f64::from(first_y.max(second_y)),
        );
        match (first_x.abs_diff(second_x), first_y.abs_diff(second_y)) {
            (1, 0) => Some(Segment::new(Point::new(x, y), Point::new(x, y + 1.0))),
            (0, 1) => Some(Segment::new(Point::new(x, y), Point::new(x + 1.0, y))),
            _ => None,
        }
    }

    fn border(&self) -> impl Iterator<Item = Segment> {
        let (width, height) = (f64::from(self.width), f64::from(self.height));
        outline([(0.0, 0.0), (width, 0.0), (width, height), (0.0, height)])
    }

    fn center(&self, cell: CellId) -> Option<Point> {
        let (x, y) = self.position(cell)?;
        Some(Point::new(f64::from(x) + 0.5, f64::from(y) + 0.5))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::indexes;

    fn grid(width: u32, height: u32) -> Result<SquareGrid, GridError> {
        SquareGrid::new(width, height)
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
    fn a_grid_at_the_default_limit_is_accepted_and_one_cell_over_it_is_not() {
        assert!(grid(4096, 4096).is_ok());
        assert!(grid(1, 16_777_216).is_ok());
        assert_eq!(grid(4097, 4096), Err(GridError::TooLarge));
        assert_eq!(grid(1, 16_777_217), Err(GridError::TooLarge));
        assert_eq!(grid(65_535, 65_535), Err(GridError::TooLarge));
    }

    #[test]
    fn a_grid_only_keeps_its_two_sides_so_it_asks_for_no_memory() {
        assert_eq!(
            std::mem::size_of::<SquareGrid>(),
            2 * std::mem::size_of::<u32>()
        );
    }

    #[test]
    fn the_limits_can_be_raised_on_purpose() {
        let more = Limits::new().with_max_cells(u32::MAX);
        assert!(SquareGrid::with_limits(5000, 5000, more).is_ok());
        assert!(SquareGrid::with_limits(65_535, 65_535, more).is_ok());
    }

    #[test]
    fn the_limits_can_be_lowered_on_purpose() {
        let less = Limits::new().with_max_cells(100);
        assert!(SquareGrid::with_limits(10, 10, less).is_ok());
        assert_eq!(
            SquareGrid::with_limits(10, 11, less),
            Err(GridError::TooLarge)
        );
    }

    #[test]
    fn what_a_cell_id_cannot_count_is_refused_whatever_the_limits() {
        let most = Limits::new().with_max_cells(u32::MAX);
        assert_eq!(
            SquareGrid::with_limits(65_536, 65_536, most),
            Err(GridError::TooLarge)
        );
        assert_eq!(
            SquareGrid::with_limits(u32::MAX, u32::MAX, most),
            Err(GridError::TooLarge)
        );
    }

    #[test]
    fn an_empty_grid_is_empty_whatever_the_limits() {
        let none = Limits::new().with_max_cells(0);
        assert_eq!(SquareGrid::with_limits(0, 3, none), Err(GridError::Empty));
        assert_eq!(
            SquareGrid::with_limits(1, 1, none),
            Err(GridError::TooLarge)
        );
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
        assert_eq!(indexes(grid.neighbors(CellId::new(0))), [1, 3]);
        assert_eq!(indexes(grid.neighbors(CellId::new(8))), [5, 7]);
        Ok(())
    }

    #[test]
    fn an_edge_has_three_neighbors() -> Result<(), GridError> {
        let grid = grid(3, 3)?;
        assert_eq!(indexes(grid.neighbors(CellId::new(1))), [2, 4, 0]);
        assert_eq!(indexes(grid.neighbors(CellId::new(3))), [0, 4, 6]);
        Ok(())
    }

    #[test]
    fn the_middle_has_four_neighbors_in_a_fixed_order() -> Result<(), GridError> {
        let grid = grid(3, 3)?;
        assert_eq!(indexes(grid.neighbors(CellId::new(4))), [1, 5, 7, 3]);
        Ok(())
    }

    #[test]
    fn a_single_cell_has_no_neighbors() -> Result<(), GridError> {
        assert_eq!(
            indexes(grid(1, 1)?.neighbors(CellId::new(0))),
            Vec::<usize>::new()
        );
        Ok(())
    }

    #[test]
    fn a_cell_outside_the_grid_has_no_neighbors() -> Result<(), GridError> {
        assert_eq!(
            indexes(grid(3, 3)?.neighbors(CellId::new(9))),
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
