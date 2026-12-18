use std::f64::consts::TAU;

use crate::shape::Segment;
use crate::{CellId, Grid, GridError, Limits, Point, Shape};

const CELLS_IN_THE_FIRST_RING: u64 = 6;

/// A grid of concentric rings, with a cell in the middle.
///
/// The first ring has six cells, and the number doubles at rings 2, 4, 8, 16
/// and so on, so the cells stay about as wide as they are tall. The cells are
/// numbered from the middle out, and around each ring. A cell touches the
/// ones beside it in its ring, the one inside it and the ones outside it.
///
/// A wall that follows a circle is a straight line between its two ends, so
/// the drawing has the shape of a polygon.
///
/// ```
/// use volun_core::{Grid, PolarGrid};
///
/// let grid = PolarGrid::new(3)?;
/// assert_eq!(grid.cell_count(), 19);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct PolarGrid {
    rings: u32,
    cells: u32,
}

impl PolarGrid {
    /// Creates a grid of `rings` rings.
    ///
    /// # Errors
    ///
    /// Returns [`GridError::Empty`] when there are no rings, and
    /// [`GridError::TooLarge`] when the grid has more cells than the default
    /// [`Limits`] allow.
    pub fn new(rings: u32) -> Result<Self, GridError> {
        Self::with_limits(rings, Limits::new())
    }

    /// Creates a grid of `rings` rings, with the limits that are given.
    ///
    /// # Errors
    ///
    /// Returns [`GridError::Empty`] when there are no rings, and
    /// [`GridError::TooLarge`] when the grid has more cells than the limits
    /// allow, or more than a `u32` can count.
    pub fn with_limits(rings: u32, limits: Limits) -> Result<Self, GridError> {
        if rings == 0 {
            return Err(GridError::Empty);
        }
        let cells = first_cell(rings)
            .filter(|&cells| cells <= u64::from(limits.max_cells()))
            .and_then(|cells| u32::try_from(cells).ok())
            .ok_or(GridError::TooLarge)?;
        Ok(Self { rings, cells })
    }

    /// Returns the number of rings. It is never zero.
    #[must_use]
    pub const fn rings(&self) -> u32 {
        self.rings
    }

    /// Returns the number of cells in `ring`, if it is in the grid.
    #[must_use]
    pub fn ring_len(&self, ring: u32) -> Option<u32> {
        (ring < self.rings).then(|| u32::try_from(cells_in(ring)).ok())?
    }

    /// Returns the cell at place `index` of `ring`, if it is in the grid.
    #[must_use]
    pub fn cell(&self, ring: u32, index: u32) -> Option<CellId> {
        (index < self.ring_len(ring)?).then(|| cell_at(ring, u64::from(index)))?
    }

    /// Returns the ring and the place in it of `cell`, if it is in the grid.
    #[must_use]
    pub fn position(&self, cell: CellId) -> Option<(u32, u32)> {
        let number = u64::from(cell.value());
        if number >= u64::from(self.cells) {
            return None;
        }
        let (mut inner, mut outer) = (0, self.rings);
        while outer - inner > 1 {
            let middle = inner + (outer - inner) / 2;
            if first_cell(middle).is_some_and(|first| first <= number) {
                inner = middle;
            } else {
                outer = middle;
            }
        }
        let index = number - first_cell(inner)?;
        Some((inner, u32::try_from(index).ok()?))
    }

    fn point(self, radius: u32, along: u64, around: u64) -> Option<Point> {
        let along = along % around;
        let common = gcd(along, around);
        let turn = f64::from(u32::try_from(along / common).ok()?)
            / f64::from(u32::try_from(around / common).ok()?);
        let angle = TAU * turn;
        let (middle, radius) = (f64::from(self.rings), f64::from(radius));
        Some(Point::new(
            radius.mul_add(angle.cos(), middle),
            radius.mul_add(angle.sin(), middle),
        ))
    }

    fn chord(self, radius: u32, index: u64) -> Option<Segment> {
        let around = cells_in(radius);
        Some(Segment::new(
            self.point(radius, index, around)?,
            self.point(radius, index + 1, around)?,
        ))
    }

    fn radial(self, ring: u32, boundary: u64) -> Option<Segment> {
        let around = cells_in(ring);
        Some(Segment::new(
            self.point(ring, boundary, around)?,
            self.point(ring + 1, boundary, around)?,
        ))
    }
}

fn cell_at(ring: u32, index: u64) -> Option<CellId> {
    let number = first_cell(ring)?.checked_add(index)?;
    u32::try_from(number).ok().map(CellId::new)
}

fn cells_in(ring: u32) -> u64 {
    if ring == 0 {
        1
    } else {
        CELLS_IN_THE_FIRST_RING << ring.ilog2()
    }
}

fn first_cell(ring: u32) -> Option<u64> {
    if ring == 0 {
        return Some(0);
    }
    let doublings = ring.ilog2();
    let before_the_block = 2 * ((1_u64 << (2 * doublings)) - 1);
    let in_the_block =
        u64::from(ring - (1 << doublings)).checked_mul(CELLS_IN_THE_FIRST_RING << doublings)?;
    before_the_block.checked_add(in_the_block)?.checked_add(1)
}

fn gcd(first: u64, second: u64) -> u64 {
    if second == 0 {
        first
    } else {
        gcd(second, first % second)
    }
}

impl Grid for PolarGrid {
    fn cell_count(&self) -> usize {
        self.cells as usize
    }

    fn neighbors(&self, cell: CellId) -> impl Iterator<Item = CellId> {
        let grid = *self;
        self.position(cell)
            .into_iter()
            .flat_map(move |(ring, index)| {
                let (length, index) = (cells_in(ring), u64::from(index));
                let beside = (ring > 0)
                    .then(|| [(index + length - 1) % length, (index + 1) % length])
                    .into_iter()
                    .flatten()
                    .map(move |place| (ring, place));
                let inside = (ring > 0)
                    .then(|| (ring - 1, index * cells_in(ring - 1) / length))
                    .into_iter();
                let outside = (ring + 1 < grid.rings)
                    .then(|| cells_in(ring + 1) / length)
                    .into_iter()
                    .flat_map(move |share| index * share..(index + 1) * share)
                    .map(move |place| (ring + 1, place));
                beside
                    .chain(inside)
                    .chain(outside)
                    .filter_map(|(next, place)| cell_at(next, place))
            })
    }
}

impl Shape for PolarGrid {
    fn wall(&self, first: CellId, second: CellId) -> Option<Segment> {
        self.neighbors(first)
            .any(|cell| cell == second)
            .then_some(())?;
        let ((first_ring, first_index), (second_ring, second_index)) =
            (self.position(first)?, self.position(second)?);
        if first_ring == second_ring {
            let (low, high) = (
                u64::from(first_index.min(second_index)),
                u64::from(first_index.max(second_index)),
            );
            let boundary = if high - low == 1 { high } else { 0 };
            return self.radial(first_ring, boundary);
        }
        let (outer, index) = if first_ring > second_ring {
            (first_ring, first_index)
        } else {
            (second_ring, second_index)
        };
        self.chord(outer, u64::from(index))
    }

    fn border(&self) -> impl Iterator<Item = Segment> {
        let last = self.rings - 1;
        let length = cells_in(last);
        let share = cells_in(last + 1) / length;
        (0..length * share).filter_map(move |index| self.chord(last + 1, index))
    }

    fn center(&self, cell: CellId) -> Option<Point> {
        let (ring, index) = self.position(cell)?;
        if ring == 0 {
            let middle = f64::from(self.rings);
            return Some(Point::new(middle, middle));
        }
        let around = cells_in(ring);
        let radius = f64::from(ring) + 0.5;
        let turn = (f64::from(index) + 0.5) / f64::from(u32::try_from(around).ok()?);
        let (middle, angle) = (f64::from(self.rings), TAU * turn);
        Some(Point::new(
            radius.mul_add(angle.cos(), middle),
            radius.mul_add(angle.sin(), middle),
        ))
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;

    use super::*;
    use crate::testing::{check_every_generic_generator, check_grid_contract, id, indexes};

    fn grid(rings: u32) -> Result<PolarGrid, GridError> {
        PolarGrid::new(rings)
    }

    fn neighbors(grid: PolarGrid, cell: u32) -> Vec<usize> {
        indexes(grid.neighbors(id(cell)))
    }

    fn close(left: f64, right: f64) -> bool {
        (left - right).abs() < 1e-9
    }

    #[test]
    fn rejects_no_rings_and_a_grid_that_does_not_fit() {
        assert_eq!(PolarGrid::new(0), Err(GridError::Empty));
        assert_eq!(PolarGrid::new(100_000), Err(GridError::TooLarge));
        assert_eq!(PolarGrid::new(u32::MAX), Err(GridError::TooLarge));
        let limits = Limits::new().with_max_cells(19);
        assert!(PolarGrid::with_limits(3, limits).is_ok());
        assert_eq!(PolarGrid::with_limits(4, limits), Err(GridError::TooLarge));
    }

    #[test]
    fn has_a_cell_in_the_middle_and_six_in_the_first_ring() -> Result<(), GridError> {
        assert_eq!(grid(1)?.cell_count(), 1);
        assert_eq!(grid(2)?.cell_count(), 7);
        assert_eq!(grid(3)?.ring_len(0), Some(1));
        assert_eq!(grid(3)?.ring_len(1), Some(6));
        Ok(())
    }

    #[test]
    fn doubles_the_cells_of_a_ring_when_the_ring_number_is_a_power_of_two() -> Result<(), GridError>
    {
        let rings = grid(10)?;
        let lengths: Vec<_> = (0..10).filter_map(|ring| rings.ring_len(ring)).collect();
        assert_eq!(lengths, [1, 6, 12, 12, 24, 24, 24, 24, 48, 48]);
        assert_eq!(rings.cell_count(), lengths.iter().sum::<u32>() as usize);
        assert_eq!(rings.ring_len(10), None);
        Ok(())
    }

    #[test]
    fn numbers_the_cells_from_the_middle_out_and_around() -> Result<(), GridError> {
        let rings = grid(3)?;
        assert_eq!(rings.cell(0, 0), Some(id(0)));
        assert_eq!(rings.cell(1, 5), Some(id(6)));
        assert_eq!(rings.cell(2, 0), Some(id(7)));
        assert_eq!(rings.cell(2, 11), Some(id(18)));
        assert_eq!(rings.cell(2, 12), None);
        assert_eq!(rings.cell(3, 0), None);
        assert_eq!(rings.cell(0, 1), None);
        Ok(())
    }

    #[test]
    fn finds_the_ring_and_the_place_of_every_cell() -> Result<(), GridError> {
        let rings = grid(40)?;
        for cell in rings.cells() {
            let (ring, index) = rings.position(cell).ok_or(GridError::Empty)?;
            assert_eq!(rings.cell(ring, index), Some(cell));
        }
        assert_eq!(grid(3)?.position(id(7)), Some((2, 0)));
        assert_eq!(grid(3)?.position(id(19)), None);
        Ok(())
    }

    #[test]
    fn the_middle_touches_the_whole_first_ring() -> Result<(), GridError> {
        assert_eq!(neighbors(grid(3)?, 0), [1, 2, 3, 4, 5, 6]);
        assert_eq!(neighbors(grid(1)?, 0), Vec::<usize>::new());
        Ok(())
    }

    #[test]
    fn a_cell_touches_the_ones_beside_it_inside_it_and_outside_it() -> Result<(), GridError> {
        assert_eq!(neighbors(grid(3)?, 1), [6, 2, 0, 7, 8]);
        assert_eq!(neighbors(grid(3)?, 4), [3, 5, 0, 13, 14]);
        assert_eq!(neighbors(grid(4)?, 7), [18, 8, 1, 19]);
        Ok(())
    }

    #[test]
    fn a_cell_of_the_last_ring_has_nothing_outside() -> Result<(), GridError> {
        assert_eq!(neighbors(grid(3)?, 7), [18, 8, 1]);
        assert_eq!(neighbors(grid(3)?, 12), [11, 13, 3]);
        assert_eq!(neighbors(grid(3)?, 11), [10, 12, 3]);
        Ok(())
    }

    #[test]
    fn no_cell_has_more_than_six_neighbors() -> Result<(), GridError> {
        let rings = grid(40)?;
        assert!(rings.cells().all(|cell| rings.neighbors(cell).count() <= 6));
        assert!(rings.cells().any(|cell| rings.neighbors(cell).count() == 5));
        Ok(())
    }

    #[test]
    fn a_cell_outside_of_the_grid_has_no_neighbors() -> Result<(), GridError> {
        assert_eq!(grid(3)?.neighbors(id(19)).count(), 0);
        Ok(())
    }

    #[test]
    fn the_middle_is_at_the_center_of_the_drawing() -> Result<(), GridError> {
        let rings = grid(3)?;
        let middle = rings.center(id(0));
        assert!(middle.is_some_and(|p| close(p.x(), 3.0) && close(p.y(), 3.0)));
        assert_eq!(rings.center(id(19)), None);
        Ok(())
    }

    #[test]
    fn a_cell_is_centered_in_its_ring_and_at_the_middle_of_its_angle() -> Result<(), GridError> {
        let first = grid(3)?.center(id(1));
        let angle = TAU / 12.0;
        assert!(first.is_some_and(|p| {
            close(p.x(), 3.0 + 1.5 * angle.cos()) && close(p.y(), 3.0 + 1.5 * angle.sin())
        }));
        Ok(())
    }

    #[test]
    fn the_wall_between_rings_is_a_chord_of_the_outer_circle() -> Result<(), GridError> {
        let rings = grid(3)?;
        let wall = rings.wall(id(0), id(1));
        let corner = TAU / 6.0;
        assert!(wall.is_some_and(|w| {
            close(w.start().x(), 4.0)
                && close(w.start().y(), 3.0)
                && close(w.end().x(), 3.0 + corner.cos())
                && close(w.end().y(), 3.0 + corner.sin())
        }));
        Ok(())
    }

    #[test]
    fn the_wall_beside_a_cell_goes_from_one_circle_to_the_next() -> Result<(), GridError> {
        let corner = TAU / 6.0;
        let between = grid(3)?.wall(id(1), id(2));
        assert!(between.is_some_and(|w| {
            close(w.start().x(), 3.0 + corner.cos())
                && close(w.start().y(), 3.0 + corner.sin())
                && close(w.end().x(), 3.0 + 2.0 * corner.cos())
                && close(w.end().y(), 3.0 + 2.0 * corner.sin())
        }));
        let around = grid(3)?.wall(id(1), id(6));
        assert!(around.is_some_and(|w| {
            close(w.start().x(), 4.0)
                && close(w.start().y(), 3.0)
                && close(w.end().x(), 5.0)
                && close(w.end().y(), 3.0)
        }));
        Ok(())
    }

    #[test]
    fn every_wall_starts_and_ends_on_a_circle_of_a_whole_radius() -> Result<(), GridError> {
        let rings = grid(9)?;
        let center = 9.0;
        assert!(rings.edges().count() > 0);
        for (first, second) in rings.edges() {
            let wall = rings.wall(first, second).ok_or(GridError::Empty)?;
            for end in [wall.start(), wall.end()] {
                let radius = (end.x() - center).hypot(end.y() - center);
                assert!(close(radius, radius.round()), "{first:?} {second:?}");
            }
        }
        Ok(())
    }

    #[test]
    fn a_wall_is_the_same_from_either_side() -> Result<(), GridError> {
        let rings = grid(9)?;
        assert!(rings.edges().count() > 0);
        for (first, second) in rings.edges() {
            let wall = rings.wall(first, second);
            assert!(wall.is_some());
            assert_eq!(wall, rings.wall(second, first));
        }
        Ok(())
    }

    #[test]
    fn cells_that_do_not_touch_have_no_wall() -> Result<(), GridError> {
        let rings = grid(3)?;
        assert_eq!(rings.wall(id(1), id(3)), None);
        assert_eq!(rings.wall(id(0), id(7)), None);
        assert_eq!(rings.wall(id(1), id(1)), None);
        assert_eq!(rings.wall(id(1), id(19)), None);
        Ok(())
    }

    #[test]
    fn the_border_is_the_outside_of_the_last_ring() -> Result<(), GridError> {
        let sides: Vec<_> = [1, 2, 3, 4, 5]
            .into_iter()
            .map(|rings| grid(rings).map(|grid| grid.border().count()))
            .collect::<Result<_, _>>()?;
        assert_eq!(sides, [6, 12, 12, 24, 24]);
        Ok(())
    }

    #[test]
    fn the_border_has_no_gap() -> Result<(), GridError> {
        for rings in [1, 2, 3, 4, 5, 9, 17] {
            let mut ends = BTreeMap::new();
            for side in grid(rings)?.border() {
                for end in [side.start(), side.end()] {
                    *ends
                        .entry((end.x().to_bits(), end.y().to_bits()))
                        .or_insert(0) += 1;
                }
            }
            assert_ne!(ends.len(), 0);
            assert!(ends.values().all(|&times| times == 2), "{rings} rings");
        }
        Ok(())
    }

    #[test]
    fn every_generator_and_solver_works_on_it() -> Result<(), Box<dyn std::error::Error>> {
        for rings in [1, 2, 3, 4, 5, 9] {
            check_grid_contract(&grid(rings)?);
            check_every_generic_generator(grid(rings)?)?;
        }
        Ok(())
    }

    #[cfg(any(feature = "svg", feature = "png"))]
    fn maze(seed: u64) -> Result<crate::Maze<PolarGrid>, Box<dyn std::error::Error>> {
        Ok(crate::Maze::generate(
            grid(5)?,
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
            fn keeps_the_contract_of_a_grid(rings in 1_u32..=40) {
                check_grid_contract(&grid(rings)?);
            }
        }
    }
}
