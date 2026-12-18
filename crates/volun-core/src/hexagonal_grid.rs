use crate::shape::Segment;
use crate::{CellId, Grid, GridError, Limits, Point, Shape, SquareGrid};

const SIDES: usize = 6;

const HALF_CELL: f64 = 0.5;

const HALF_RADIUS: f64 = 0.288_675_134_594_812_9;

// Each row of steps goes NE, E, SE, SW, W, NW. The first is for even rows.
const STEPS: [[(i32, i32); SIDES]; 2] = [
    [(0, -1), (1, 0), (0, 1), (-1, 1), (-1, 0), (-1, -1)],
    [(1, -1), (1, 0), (1, 1), (0, 1), (-1, 0), (0, -1)],
];

// The corners from the center, in half cells across and half radiuses down.
const CORNERS: [(f64, f64); SIDES] = [
    (0.0, -2.0),
    (1.0, -1.0),
    (1.0, 1.0),
    (0.0, 2.0),
    (-1.0, 1.0),
    (-1.0, -1.0),
];

/// A grid of hexagons with six neighbors for each cell.
///
/// The hexagons have a corner up. Every second row moves half a cell to the
/// right, starting with the second one. The neighbors of a cell go clockwise,
/// from the one up and to the right.
///
/// ```
/// use volun_core::{Grid, HexagonalGrid};
///
/// let grid = HexagonalGrid::new(5, 5)?;
/// let middle = grid.cell(2, 2).ok_or("the cell is in the grid")?;
/// assert_eq!(grid.neighbors(middle).count(), 6);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct HexagonalGrid {
    square: SquareGrid,
}

impl HexagonalGrid {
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

    /// Creates a grid of `width` by `height` cells, with the limits that are
    /// given.
    ///
    /// # Errors
    ///
    /// Returns [`GridError::Empty`] when a side is zero, and
    /// [`GridError::TooLarge`] when the grid has more cells than the limits
    /// allow, or more than a `u32` can count.
    pub fn with_limits(width: u32, height: u32, limits: Limits) -> Result<Self, GridError> {
        SquareGrid::with_limits(width, height, limits).map(|square| Self { square })
    }

    /// Returns the number of cells in a row. It is never zero.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.square.width()
    }

    /// Returns the number of rows. It is never zero.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.square.height()
    }

    /// Returns the cell at place `x` of row `y`, if it is in the grid.
    #[must_use]
    pub fn cell(&self, x: u32, y: u32) -> Option<CellId> {
        self.square.cell(x, y)
    }

    /// Returns the place and the row of `cell`, if it is in the grid.
    #[must_use]
    pub fn position(&self, cell: CellId) -> Option<(u32, u32)> {
        self.square.position(cell)
    }

    fn toward(self, cell: CellId, side: usize) -> Option<CellId> {
        let (x, y) = self.position(cell)?;
        let (across, down) = STEPS[(y % 2) as usize].get(side)?;
        self.cell(x.checked_add_signed(*across)?, y.checked_add_signed(*down)?)
    }

    fn middle(self, cell: CellId) -> Option<(f64, f64)> {
        let (x, y) = self.position(cell)?;
        Some((
            f64::from(x) * 2.0 + 1.0 + f64::from(y % 2),
            f64::from(y) * 3.0 + 2.0,
        ))
    }

    fn side(self, cell: CellId, side: usize) -> Option<Segment> {
        let (across, down) = self.middle(cell)?;
        let corner = |index: usize| {
            let (dx, dy) = CORNERS[index % SIDES];
            Point::new((across + dx) * HALF_CELL, (down + dy) * HALF_RADIUS)
        };
        Some(Segment::new(corner(side), corner(side + 1)))
    }
}

impl Grid for HexagonalGrid {
    fn cell_count(&self) -> usize {
        self.square.cell_count()
    }

    fn neighbors(&self, cell: CellId) -> impl Iterator<Item = CellId> {
        (0..SIDES).filter_map(move |side| self.toward(cell, side))
    }
}

impl Shape for HexagonalGrid {
    fn wall(&self, first: CellId, second: CellId) -> Option<Segment> {
        let (low, high) = (first.min(second), first.max(second));
        let side = (0..SIDES).find(|&side| self.toward(low, side) == Some(high))?;
        self.side(low, side)
    }

    fn border(&self) -> impl Iterator<Item = Segment> {
        self.cells().flat_map(move |cell| {
            (0..SIDES)
                .filter(move |&side| self.toward(cell, side).is_none())
                .filter_map(move |side| self.side(cell, side))
        })
    }

    fn center(&self, cell: CellId) -> Option<Point> {
        let (across, down) = self.middle(cell)?;
        Some(Point::new(across * HALF_CELL, down * HALF_RADIUS))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::testing::{check_every_generic_generator, check_grid_contract, id, indexes};

    const RADIUS: f64 = 2.0 * HALF_RADIUS;

    fn grid(width: u32, height: u32) -> Result<HexagonalGrid, GridError> {
        HexagonalGrid::new(width, height)
    }

    fn neighbors(grid: HexagonalGrid, x: u32, y: u32) -> Vec<usize> {
        grid.cell(x, y)
            .map(|cell| indexes(grid.neighbors(cell)))
            .unwrap_or_default()
    }

    fn close(left: f64, right: f64) -> bool {
        (left - right).abs() < 1e-9
    }

    fn length(wall: Segment) -> f64 {
        (wall.end().x() - wall.start().x()).hypot(wall.end().y() - wall.start().y())
    }

    #[test]
    fn rejects_an_empty_grid_and_one_that_does_not_fit() {
        assert_eq!(HexagonalGrid::new(0, 3), Err(GridError::Empty));
        assert_eq!(HexagonalGrid::new(3, 0), Err(GridError::Empty));
        let limits = Limits::new().with_max_cells(8);
        assert!(HexagonalGrid::with_limits(4, 2, limits).is_ok());
        assert_eq!(
            HexagonalGrid::with_limits(3, 3, limits),
            Err(GridError::TooLarge)
        );
    }

    #[test]
    fn counts_and_places_the_cells_like_the_square_grid() -> Result<(), GridError> {
        let hexagons = grid(4, 3)?;
        let square = SquareGrid::new(4, 3)?;
        assert_eq!((hexagons.width(), hexagons.height()), (4, 3));
        assert_eq!(hexagons.cell_count(), square.cell_count());
        for cell in square.cells() {
            assert_eq!(hexagons.position(cell), square.position(cell));
        }
        assert_eq!(hexagons.cell(4, 0), None);
        Ok(())
    }

    #[test]
    fn a_cell_in_the_middle_has_six_neighbors_in_a_clockwise_order() -> Result<(), GridError> {
        assert_eq!(neighbors(grid(4, 3)?, 1, 1), [2, 6, 10, 9, 4, 1]);
        assert_eq!(neighbors(grid(5, 5)?, 2, 2), [7, 13, 17, 16, 11, 6]);
        Ok(())
    }

    #[test]
    fn the_rows_that_go_in_have_other_neighbors_than_the_rows_that_go_out() -> Result<(), GridError>
    {
        assert_eq!(neighbors(grid(4, 3)?, 1, 0), [2, 5, 4, 0]);
        assert_eq!(neighbors(grid(4, 3)?, 1, 1), [2, 6, 10, 9, 4, 1]);
        Ok(())
    }

    #[test]
    fn the_cells_on_the_edge_have_fewer_neighbors() -> Result<(), GridError> {
        assert_eq!(neighbors(grid(4, 3)?, 0, 0), [1, 4]);
        assert_eq!(neighbors(grid(4, 3)?, 3, 2), [7, 10, 6]);
        assert_eq!(neighbors(grid(1, 1)?, 0, 0), Vec::<usize>::new());
        Ok(())
    }

    #[test]
    fn a_cell_outside_of_the_grid_has_no_neighbors() -> Result<(), GridError> {
        assert_eq!(grid(4, 3)?.neighbors(id(12)).count(), 0);
        Ok(())
    }

    #[test]
    fn the_centers_of_a_row_are_one_unit_apart_and_an_odd_row_goes_in_half_a_unit()
    -> Result<(), GridError> {
        let hexagons = grid(4, 3)?;
        let center = |x, y| hexagons.cell(x, y).and_then(|cell| hexagons.center(cell));
        let (first, next, below) = (center(0, 0), center(1, 0), center(0, 1));
        assert!(first.is_some_and(|p| close(p.x(), 0.5) && close(p.y(), RADIUS)));
        assert!(next.is_some_and(|p| close(p.x(), 1.5) && close(p.y(), RADIUS)));
        assert!(below.is_some_and(|p| close(p.x(), 1.0) && close(p.y(), 2.5 * RADIUS)));
        assert_eq!(hexagons.center(id(12)), None);
        Ok(())
    }

    #[test]
    fn the_wall_between_two_cells_is_one_side_of_the_hexagon() -> Result<(), GridError> {
        let hexagons = grid(4, 3)?;
        let wall = hexagons.wall(id(0), id(1));
        assert!(wall.is_some_and(|w| {
            close(w.start().x(), 1.0)
                && close(w.end().x(), 1.0)
                && close(w.start().y(), HALF_RADIUS)
                && close(w.end().y(), 3.0 * HALF_RADIUS)
        }));
        for (first, second) in hexagons.edges() {
            let wall = hexagons.wall(first, second).map(length);
            assert!(wall.is_some_and(|size| close(size, RADIUS)), "{first:?}");
        }
        Ok(())
    }

    #[test]
    fn a_wall_is_the_same_from_either_side() -> Result<(), GridError> {
        let hexagons = grid(5, 4)?;
        assert!(hexagons.edges().count() > 0);
        for (first, second) in hexagons.edges() {
            let wall = hexagons.wall(first, second);
            assert!(wall.is_some());
            assert_eq!(wall, hexagons.wall(second, first));
        }
        Ok(())
    }

    #[test]
    fn cells_that_do_not_touch_have_no_wall() -> Result<(), GridError> {
        let hexagons = grid(4, 3)?;
        assert_eq!(hexagons.wall(id(0), id(5)), None);
        assert_eq!(hexagons.wall(id(0), id(0)), None);
        assert_eq!(hexagons.wall(id(0), id(12)), None);
        Ok(())
    }

    #[test]
    fn the_border_is_the_sides_that_have_no_cell_behind() -> Result<(), GridError> {
        assert_eq!(grid(1, 1)?.border().count(), 6);
        for (width, height) in [(4, 3), (1, 5), (5, 1), (6, 6)] {
            let hexagons = grid(width, height)?;
            let sides = SIDES * hexagons.cell_count() - 2 * hexagons.edges().count();
            assert_eq!(hexagons.border().count(), sides, "{width}x{height}");
        }
        Ok(())
    }

    #[test]
    fn the_border_has_no_gap() -> Result<(), GridError> {
        for (width, height) in [(1, 1), (4, 3), (1, 5), (5, 1), (6, 6)] {
            let mut ends = BTreeMap::new();
            for side in grid(width, height)?.border() {
                for end in [side.start(), side.end()] {
                    *ends
                        .entry((end.x().to_bits(), end.y().to_bits()))
                        .or_insert(0) += 1;
                }
            }
            assert!(!ends.is_empty());
            assert!(ends.values().all(|&times| times == 2), "{width}x{height}");
        }
        Ok(())
    }

    #[test]
    fn every_generator_and_solver_works_on_it() -> Result<(), Box<dyn std::error::Error>> {
        for (width, height) in [(1, 1), (1, 6), (6, 1), (2, 2), (3, 5), (8, 5)] {
            check_grid_contract(&grid(width, height)?);
            check_every_generic_generator(grid(width, height)?)?;
        }
        Ok(())
    }

    #[cfg(any(feature = "svg", feature = "png"))]
    fn maze(seed: u64) -> Result<crate::Maze<HexagonalGrid>, Box<dyn std::error::Error>> {
        Ok(crate::Maze::generate(
            grid(6, 4)?,
            &crate::generators::DepthFirst,
            crate::Seed::new(seed),
        )?)
    }

    #[cfg(feature = "svg")]
    #[test]
    fn it_is_drawn_in_svg_with_one_stroke_for_each_side() -> Result<(), Box<dyn std::error::Error>>
    {
        let maze = maze(1)?;
        let sides = maze.grid().border().count() + maze.walls().count();
        assert!(sides > 0);
        assert_eq!(maze.to_svg().matches('M').count(), sides);
        Ok(())
    }

    #[cfg(feature = "png")]
    #[test]
    fn it_is_drawn_in_png_and_the_walls_show() -> Result<(), Box<dyn std::error::Error>> {
        let (first, second) = (maze(1)?.to_png(16)?, maze(2)?.to_png(16)?);
        assert!(first.starts_with(b"\x89PNG"));
        assert_ne!(first, second);
        Ok(())
    }

    #[cfg(not(target_family = "wasm"))]
    mod properties {
        use proptest::prelude::*;

        use super::*;

        proptest! {
            #[test]
            fn keeps_the_contract_of_a_grid(width in 1_u32..=12, height in 1_u32..=12) {
                check_grid_contract(&grid(width, height)?);
            }
        }
    }
}
