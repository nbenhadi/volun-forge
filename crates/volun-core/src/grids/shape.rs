use crate::{CellId, Grid};

/// A place on the drawing of a grid.
///
/// ```
/// use volun_core::Point;
///
/// let point = Point::new(1.5, 2.0);
/// assert_eq!((point.x(), point.y()), (1.5, 2.0));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Point {
    x: f64,
    y: f64,
}

impl Point {
    /// Creates a point. `x` grows to the right and `y` grows downward.
    #[must_use]
    pub const fn new(x: f64, y: f64) -> Self {
        Self { x, y }
    }

    /// Returns the distance from the left.
    #[must_use]
    pub const fn x(&self) -> f64 {
        self.x
    }

    /// Returns the distance from the top.
    #[must_use]
    pub const fn y(&self) -> f64 {
        self.y
    }
}

/// A straight line between two points, such as a wall.
///
/// ```
/// use volun_core::{Point, Segment};
///
/// let wall = Segment::new(Point::new(1.0, 0.0), Point::new(1.0, 1.0));
/// assert_eq!(wall.end(), Point::new(1.0, 1.0));
/// ```
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Segment {
    start: Point,
    end: Point,
}

impl Segment {
    /// Creates a segment from `start` to `end`.
    #[must_use]
    pub const fn new(start: Point, end: Point) -> Self {
        Self { start, end }
    }

    /// Returns where the segment begins.
    #[must_use]
    pub const fn start(&self) -> Point {
        self.start
    }

    /// Returns where the segment ends.
    #[must_use]
    pub const fn end(&self) -> Point {
        self.end
    }
}

/// The sides of a closed shape with these corners, in order.
pub(crate) fn outline<const N: usize>(corners: [(f64, f64); N]) -> impl Iterator<Item = Segment> {
    (0..N).map(move |index| {
        let (x, y) = corners[index];
        let (next_x, next_y) = corners[(index + 1) % N];
        Segment::new(Point::new(x, y), Point::new(next_x, next_y))
    })
}

/// A grid that can say where its cells and its walls are, so a maze on it can
/// be drawn.
///
/// A grid that does not have it still works with the generators and the
/// solvers.
///
/// ```
/// use volun_core::{CellId, Point, Shape, SquareGrid};
///
/// let grid = SquareGrid::new(2, 2)?;
/// assert_eq!(grid.center(CellId::new(3)), Some(Point::new(1.5, 1.5)));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// # Implementing
///
/// - A cell is about one unit wide, so the drawing can be scaled by one number.
/// - The wall between two cells that touch is the same from either side.
/// - The border is the outline of the grid, and it has no gap.
pub trait Shape: Grid {
    /// Returns the segment that separates two cells that touch, or `None` if
    /// they do not touch.
    fn wall(&self, first: CellId, second: CellId) -> Option<Segment>;

    /// Returns the segments of the outline of the grid.
    fn border(&self) -> impl Iterator<Item = Segment>;

    /// Returns the middle of `cell`, or `None` if it is not in the grid.
    fn center(&self, cell: CellId) -> Option<Point>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SquareGrid;
    use crate::testing::{Ell, id};

    fn segment(from: (f64, f64), to: (f64, f64)) -> Segment {
        Segment::new(Point::new(from.0, from.1), Point::new(to.0, to.1))
    }

    #[test]
    fn a_square_grid_has_the_center_of_each_cell() -> Result<(), crate::GridError> {
        let grid = SquareGrid::new(3, 2)?;
        assert_eq!(grid.center(id(0)), Some(Point::new(0.5, 0.5)));
        assert_eq!(grid.center(id(5)), Some(Point::new(2.5, 1.5)));
        Ok(())
    }

    #[test]
    fn a_cell_outside_of_the_grid_has_no_center() -> Result<(), crate::GridError> {
        assert_eq!(SquareGrid::new(3, 2)?.center(id(6)), None);
        Ok(())
    }

    #[test]
    fn a_wall_between_cells_of_a_row_is_vertical() -> Result<(), crate::GridError> {
        let grid = SquareGrid::new(3, 2)?;
        assert_eq!(
            grid.wall(id(1), id(2)),
            Some(segment((2.0, 0.0), (2.0, 1.0)))
        );
        assert_eq!(
            grid.wall(id(3), id(4)),
            Some(segment((1.0, 1.0), (1.0, 2.0)))
        );
        Ok(())
    }

    #[test]
    fn a_wall_between_cells_of_a_column_is_horizontal() -> Result<(), crate::GridError> {
        let grid = SquareGrid::new(3, 2)?;
        assert_eq!(
            grid.wall(id(0), id(3)),
            Some(segment((0.0, 1.0), (1.0, 1.0)))
        );
        assert_eq!(
            grid.wall(id(2), id(5)),
            Some(segment((2.0, 1.0), (3.0, 1.0)))
        );
        Ok(())
    }

    #[test]
    fn a_wall_is_the_same_from_either_side() -> Result<(), crate::GridError> {
        let grid = SquareGrid::new(3, 2)?;
        assert_eq!(grid.wall(id(1), id(4)), grid.wall(id(4), id(1)));
        assert!(grid.wall(id(1), id(4)).is_some());
        Ok(())
    }

    #[test]
    fn cells_that_do_not_touch_have_no_wall() -> Result<(), crate::GridError> {
        let grid = SquareGrid::new(3, 2)?;
        assert_eq!(grid.wall(id(0), id(4)), None);
        assert_eq!(grid.wall(id(0), id(2)), None);
        assert_eq!(grid.wall(id(2), id(3)), None);
        assert_eq!(grid.wall(id(0), id(0)), None);
        assert_eq!(grid.wall(id(0), id(6)), None);
        Ok(())
    }

    #[test]
    fn the_border_of_a_square_grid_is_its_four_sides() -> Result<(), crate::GridError> {
        let border: Vec<_> = SquareGrid::new(3, 2)?.border().collect();
        assert_eq!(
            border,
            [
                segment((0.0, 0.0), (3.0, 0.0)),
                segment((3.0, 0.0), (3.0, 2.0)),
                segment((3.0, 2.0), (0.0, 2.0)),
                segment((0.0, 2.0), (0.0, 0.0)),
            ]
        );
        Ok(())
    }

    #[test]
    fn a_grid_that_is_not_square_describes_its_own_shape() {
        assert_eq!(Ell.center(id(2)), Some(Point::new(1.5, 1.5)));
        assert_eq!(
            Ell.wall(id(1), id(2)),
            Some(segment((1.0, 1.0), (2.0, 1.0)))
        );
        assert_eq!(Ell.border().count(), 6);
    }
}
