use crate::shape::Segment;
use crate::{CellId, Grid, GridError, Limits, Point, Shape, SquareGrid};

const ROW_HEIGHT: f64 = 0.866_025_403_784_438_6;

const HALF_CELL: f64 = 0.5;

const MOST_TRIANGLES_IN_A_COLUMN: u32 = 2;

#[derive(Debug, Clone, Copy)]
enum Side {
    Left,
    Right,
    Flat,
}

const SIDES: [Side; 3] = [Side::Left, Side::Right, Side::Flat];

/// A grid of triangles with three neighbors for each cell.
///
/// The triangles of a row point up and down in turn, and the first one of the
/// first row points up. A triangle that points up touches the one below it,
/// and one that points down touches the one above it. The neighbors of a cell
/// are the one on the left, the one on the right and the one above or below.
///
/// ```
/// use volun_core::{Grid, TriangularGrid};
///
/// let grid = TriangularGrid::new(4, 3)?;
/// let cell = grid.cell(1, 1).ok_or("the cell is in the grid")?;
/// assert_eq!(grid.neighbors(cell).count(), 3);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct TriangularGrid {
    square: SquareGrid,
}

impl TriangularGrid {
    /// Creates a grid of `width` by `height` cells.
    ///
    /// # Errors
    ///
    /// Returns [`GridError::Empty`] when a side is zero,
    /// [`GridError::TooLarge`] when the grid has more cells than the default
    /// [`Limits`] allow, and [`GridError::Disconnected`] for a column of more
    /// than two triangles, because the rows would touch only in a point.
    pub fn new(width: u32, height: u32) -> Result<Self, GridError> {
        Self::with_limits(width, height, Limits::new())
    }

    /// Creates a grid of `width` by `height` cells, with the limits that are
    /// given.
    ///
    /// # Errors
    ///
    /// Returns [`GridError::Empty`] when a side is zero,
    /// [`GridError::TooLarge`] when the grid has more cells than the limits
    /// allow, or more than a `u32` can count, and [`GridError::Disconnected`]
    /// for a column of more than two triangles.
    pub fn with_limits(width: u32, height: u32, limits: Limits) -> Result<Self, GridError> {
        let square = SquareGrid::with_limits(width, height, limits)?;
        if width == 1 && height > MOST_TRIANGLES_IN_A_COLUMN {
            return Err(GridError::Disconnected);
        }
        Ok(Self { square })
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

    fn toward(self, cell: CellId, side: Side) -> Option<CellId> {
        let (x, y) = self.position(cell)?;
        match side {
            Side::Left => self.cell(x.checked_sub(1)?, y),
            Side::Right => self.cell(x.checked_add(1)?, y),
            Side::Flat if points_up(x, y) => self.cell(x, y.checked_add(1)?),
            Side::Flat => self.cell(x, y.checked_sub(1)?),
        }
    }

    fn side(self, cell: CellId, side: Side) -> Option<Segment> {
        let (column, row) = self.position(cell)?;
        let (x, y) = (f64::from(column), f64::from(row));
        let (from, to) = match (points_up(column, row), side) {
            (true, Side::Left) => ((x + 1.0, y), (x, y + 1.0)),
            (true, Side::Right) => ((x + 1.0, y), (x + 2.0, y + 1.0)),
            (true, Side::Flat) => ((x, y + 1.0), (x + 2.0, y + 1.0)),
            (false, Side::Left) => ((x, y), (x + 1.0, y + 1.0)),
            (false, Side::Right) => ((x + 2.0, y), (x + 1.0, y + 1.0)),
            (false, Side::Flat) => ((x, y), (x + 2.0, y)),
        };
        Some(Segment::new(corner(from), corner(to)))
    }
}

fn points_up(x: u32, y: u32) -> bool {
    x % 2 == y % 2
}

fn corner((across, down): (f64, f64)) -> Point {
    Point::new(across * HALF_CELL, down * ROW_HEIGHT)
}

impl Grid for TriangularGrid {
    fn cell_count(&self) -> usize {
        self.square.cell_count()
    }

    fn neighbors(&self, cell: CellId) -> impl Iterator<Item = CellId> {
        SIDES
            .into_iter()
            .filter_map(move |side| self.toward(cell, side))
    }
}

impl Shape for TriangularGrid {
    fn wall(&self, first: CellId, second: CellId) -> Option<Segment> {
        let side = SIDES
            .into_iter()
            .find(|&side| self.toward(first, side) == Some(second))?;
        self.side(first, side)
    }

    fn border(&self) -> impl Iterator<Item = Segment> {
        self.cells().flat_map(move |cell| {
            SIDES
                .into_iter()
                .filter(move |&side| self.toward(cell, side).is_none())
                .filter_map(move |side| self.side(cell, side))
        })
    }

    fn center(&self, cell: CellId) -> Option<Point> {
        let (x, y) = self.position(cell)?;
        let towards_base = if points_up(x, y) { 2.0 } else { 1.0 } / 3.0;
        Some(Point::new(
            (f64::from(x) + 1.0) * HALF_CELL,
            (f64::from(y) + towards_base) * ROW_HEIGHT,
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::testing::{check_every_generic_generator, check_grid_contract, id, indexes};

    fn grid(width: u32, height: u32) -> Result<TriangularGrid, GridError> {
        TriangularGrid::new(width, height)
    }

    fn neighbors(grid: TriangularGrid, x: u32, y: u32) -> Vec<usize> {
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
        assert_eq!(TriangularGrid::new(0, 3), Err(GridError::Empty));
        assert_eq!(TriangularGrid::new(3, 0), Err(GridError::Empty));
        let limits = Limits::new().with_max_cells(8);
        assert!(TriangularGrid::with_limits(4, 2, limits).is_ok());
        assert_eq!(
            TriangularGrid::with_limits(3, 3, limits),
            Err(GridError::TooLarge)
        );
    }

    #[test]
    fn rejects_a_column_of_more_than_two_triangles_because_the_rows_would_only_meet_in_a_point()
    -> Result<(), GridError> {
        assert_eq!(TriangularGrid::new(1, 3), Err(GridError::Disconnected));
        assert_eq!(TriangularGrid::new(1, 50), Err(GridError::Disconnected));
        for (width, height) in [(1, 1), (1, 2), (2, 3), (2, 50), (3, 3)] {
            assert!(grid(width, height)?.is_connected(), "{width}x{height}");
        }
        Ok(())
    }

    #[test]
    fn counts_and_places_the_cells_like_the_square_grid() -> Result<(), GridError> {
        let triangles = grid(4, 3)?;
        let square = SquareGrid::new(4, 3)?;
        assert_eq!((triangles.width(), triangles.height()), (4, 3));
        assert_eq!(triangles.cell_count(), square.cell_count());
        for cell in square.cells() {
            assert_eq!(triangles.position(cell), square.position(cell));
        }
        assert_eq!(triangles.cell(4, 0), None);
        Ok(())
    }

    #[test]
    fn a_triangle_that_points_up_touches_the_one_below_it() -> Result<(), GridError> {
        assert_eq!(neighbors(grid(4, 3)?, 0, 0), [1, 4]);
        assert_eq!(neighbors(grid(4, 3)?, 1, 1), [4, 6, 9]);
        Ok(())
    }

    #[test]
    fn a_triangle_that_points_down_touches_the_one_above_it() -> Result<(), GridError> {
        assert_eq!(neighbors(grid(4, 3)?, 1, 0), [0, 2]);
        assert_eq!(neighbors(grid(4, 3)?, 2, 1), [5, 7, 2]);
        assert_eq!(neighbors(grid(4, 3)?, 3, 2), [10, 7]);
        Ok(())
    }

    #[test]
    fn a_cell_in_the_middle_has_three_neighbors() -> Result<(), GridError> {
        let triangles = grid(6, 6)?;
        let middle = triangles.cell(2, 2).ok_or(GridError::Empty)?;
        assert_eq!(triangles.neighbors(middle).count(), 3);
        assert!(
            triangles
                .cells()
                .all(|cell| triangles.neighbors(cell).count() <= 3)
        );
        Ok(())
    }

    #[test]
    fn a_cell_outside_of_the_grid_has_no_neighbors() -> Result<(), GridError> {
        assert_eq!(grid(4, 3)?.neighbors(id(12)).count(), 0);
        assert_eq!(grid(1, 1)?.neighbors(id(0)).count(), 0);
        Ok(())
    }

    #[test]
    fn the_centers_are_half_a_cell_apart_along_a_row() -> Result<(), GridError> {
        let triangles = grid(4, 3)?;
        let center = |x, y| triangles.cell(x, y).and_then(|cell| triangles.center(cell));
        let (up, down, below) = (center(0, 0), center(1, 0), center(0, 1));
        assert!(up.is_some_and(|p| close(p.x(), 0.5) && close(p.y(), ROW_HEIGHT * 2.0 / 3.0)));
        assert!(down.is_some_and(|p| close(p.x(), 1.0) && close(p.y(), ROW_HEIGHT / 3.0)));
        assert!(below.is_some_and(|p| close(p.x(), 0.5) && close(p.y(), ROW_HEIGHT * 4.0 / 3.0)));
        assert_eq!(triangles.center(id(12)), None);
        Ok(())
    }

    #[test]
    fn the_wall_between_two_cells_is_one_side_of_the_triangle() -> Result<(), GridError> {
        let triangles = grid(4, 3)?;
        let wall = triangles.wall(id(0), id(1));
        assert!(wall.is_some_and(|w| {
            close(w.start().x(), 0.5)
                && close(w.start().y(), 0.0)
                && close(w.end().x(), 1.0)
                && close(w.end().y(), ROW_HEIGHT)
        }));
        let edges: Vec<_> = triangles.edges().collect();
        assert_ne!(edges.len(), 0);
        for (first, second) in edges {
            let wall = triangles.wall(first, second);
            assert!(
                wall.is_some_and(|side| close(length(side), 1.0)),
                "{first:?}"
            );
        }
        Ok(())
    }

    #[test]
    fn a_wall_is_the_same_from_either_side() -> Result<(), GridError> {
        let triangles = grid(5, 4)?;
        assert!(triangles.edges().count() > 0);
        for (first, second) in triangles.edges() {
            let wall = triangles.wall(first, second);
            assert!(wall.is_some());
            assert_eq!(wall, triangles.wall(second, first));
        }
        Ok(())
    }

    #[test]
    fn cells_that_do_not_touch_have_no_wall() -> Result<(), GridError> {
        let triangles = grid(4, 3)?;
        assert_eq!(triangles.wall(id(0), id(5)), None);
        assert_eq!(triangles.wall(id(0), id(0)), None);
        assert_eq!(triangles.wall(id(0), id(12)), None);
        Ok(())
    }

    #[test]
    fn the_border_is_the_sides_that_have_no_cell_behind() -> Result<(), GridError> {
        assert_eq!(grid(1, 1)?.border().count(), 3);
        for (width, height) in [(4, 3), (1, 2), (5, 1), (6, 6)] {
            let triangles = grid(width, height)?;
            let sides = 3 * triangles.cell_count() - 2 * triangles.edges().count();
            assert_eq!(triangles.border().count(), sides, "{width}x{height}");
        }
        Ok(())
    }

    #[test]
    fn the_border_has_no_gap() -> Result<(), GridError> {
        for (width, height) in [(1, 1), (4, 3), (1, 2), (5, 1), (6, 6)] {
            let mut ends = BTreeMap::new();
            for side in grid(width, height)?.border() {
                for end in [side.start(), side.end()] {
                    *ends
                        .entry((end.x().to_bits(), end.y().to_bits()))
                        .or_insert(0) += 1;
                }
            }
            assert_ne!(ends.len(), 0);
            assert!(ends.values().all(|&times| times == 2), "{width}x{height}");
        }
        Ok(())
    }

    #[test]
    fn every_generator_and_solver_works_on_it() -> Result<(), Box<dyn std::error::Error>> {
        for (width, height) in [(1, 1), (1, 2), (6, 1), (2, 2), (3, 5), (8, 5)] {
            check_grid_contract(&grid(width, height)?);
            check_every_generic_generator(grid(width, height)?)?;
        }
        Ok(())
    }

    #[cfg(any(feature = "svg", feature = "png"))]
    fn maze(seed: u64) -> Result<crate::Maze<TriangularGrid>, Box<dyn std::error::Error>> {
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
            fn keeps_the_contract_of_a_grid(width in 2_u32..=12, height in 1_u32..=12) {
                check_grid_contract(&grid(width, height)?);
            }
        }
    }
}
