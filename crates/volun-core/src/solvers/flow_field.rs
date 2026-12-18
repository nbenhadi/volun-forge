use std::collections::VecDeque;

use crate::{CellId, Grid, Maze};

const UNREACHED: u32 = u32::MAX;

/// A map that tells, from every cell, which way to go to reach a target.
///
/// One search from the target gives the answer for every cell, so many walkers
/// can go to the same place for the price of one search. It gives the next cell
/// and the number of steps, and it works with any grid.
///
/// A field is a picture of the maze when it was built. After a passage is
/// opened or closed, call [`rebuild`](Self::rebuild).
///
/// ```
/// use volun_core::{Maze, SquareGrid};
/// use volun_core::generators::DepthFirst;
/// use volun_core::solvers::FlowField;
///
/// let maze = Maze::builder(SquareGrid::new(10, 10)?)
///     .generator(DepthFirst)
///     .seed(1)
///     .build()?;
/// let field = FlowField::new(&maze, maze.exit());
/// assert!(field.direction(maze.entry()).is_some());
/// assert_eq!(field.distance(maze.exit()), Some(0));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FlowField {
    target: CellId,
    distances: Vec<u32>,
    directions: Vec<Option<CellId>>,
}

impl FlowField {
    /// Builds the field of a maze for a target.
    #[must_use]
    pub fn new<G: Grid>(maze: &Maze<G>, target: CellId) -> Self {
        let mut field = Self {
            target,
            distances: Vec::new(),
            directions: Vec::new(),
        };
        field.rebuild(maze);
        field
    }

    /// Builds the field again for the same target, after the maze changed.
    pub fn rebuild<G: Grid>(&mut self, maze: &Maze<G>) {
        let count = maze.grid().cell_count();
        self.distances.clear();
        self.distances.resize(count, UNREACHED);
        self.directions.clear();
        self.directions.resize(count, None);
        if !maze.grid().contains(self.target) {
            return;
        }
        self.distances[self.target.index()] = 0;
        let mut queue = VecDeque::from([self.target]);
        while let Some(cell) = queue.pop_front() {
            let steps = self.distances[cell.index()].saturating_add(1);
            for next in maze.passages(cell) {
                if self.distances[next.index()] == UNREACHED {
                    self.distances[next.index()] = steps;
                    self.directions[next.index()] = Some(cell);
                    queue.push_back(next);
                }
            }
        }
    }

    /// Returns the cell the field leads to.
    #[must_use]
    pub const fn target(&self) -> CellId {
        self.target
    }

    /// Returns the next cell on the way to the target.
    ///
    /// It is `None` at the target, outside of the grid, and from a cell that
    /// has no way to the target.
    #[must_use]
    pub fn direction(&self, cell: CellId) -> Option<CellId> {
        self.directions.get(cell.index()).copied().flatten()
    }

    /// Returns the steps from `cell` to the target, or `None` if it has no way.
    #[must_use]
    pub fn distance(&self, cell: CellId) -> Option<u32> {
        self.distances
            .get(cell.index())
            .copied()
            .filter(|steps| *steps != UNREACHED)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Ring, id, loopy, reference_distances, reference_maze};
    use crate::{GridError, Seed, SquareGrid};

    fn assert_matches_the_distances<G: Grid>(field: &FlowField, maze: &Maze<G>) {
        let expected = reference_distances(maze, field.target());
        for cell in maze.grid().cells() {
            let steps = Some(expected[cell.index()]).filter(|steps| *steps != u32::MAX);
            assert_eq!(field.distance(cell), steps, "cell {}", cell.index());
        }
    }

    fn assert_directions_lead_to_the_target<G: Grid>(field: &FlowField, maze: &Maze<G>) {
        for start in maze.grid().cells() {
            let Some(steps) = field.distance(start) else {
                continue;
            };
            let mut cell = start;
            for _ in 0..steps {
                let next = field.direction(cell);
                assert!(next.is_some_and(|next| maze.is_open(cell, next)));
                cell = next.unwrap_or(cell);
            }
            assert_eq!(cell, field.target(), "from {}", start.index());
        }
    }

    #[test]
    fn gives_the_reference_directions() -> Result<(), Box<dyn std::error::Error>> {
        let field = FlowField::new(&reference_maze()?, id(11));
        let directions: Vec<_> = (0..12)
            .map(|cell| field.direction(id(cell)).map(CellId::index))
            .collect();
        assert_eq!(
            directions,
            [
                Some(4),
                Some(0),
                Some(1),
                Some(7),
                Some(8),
                Some(6),
                Some(10),
                Some(11),
                Some(9),
                Some(5),
                Some(11),
                None
            ]
        );
        Ok(())
    }

    #[test]
    fn gives_the_distance_in_steps() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        let field = FlowField::new(&maze, id(11));
        assert_eq!(field.distance(id(11)), Some(0));
        assert_eq!(field.distance(id(0)), Some(7));
        assert_eq!(field.distance(id(2)), Some(9));
        assert_matches_the_distances(&field, &maze);
        Ok(())
    }

    #[test]
    fn the_directions_lead_to_the_target_in_as_many_steps_as_the_distance()
    -> Result<(), Box<dyn std::error::Error>> {
        let perfect = reference_maze()?;
        assert_directions_lead_to_the_target(&FlowField::new(&perfect, id(5)), &perfect);
        let with_loops = loopy(12, 9, 3)?;
        let field = FlowField::new(&with_loops, id(40));
        assert_matches_the_distances(&field, &with_loops);
        assert_directions_lead_to_the_target(&field, &with_loops);
        Ok(())
    }

    #[test]
    fn the_target_has_no_direction() -> Result<(), Box<dyn std::error::Error>> {
        let field = FlowField::new(&reference_maze()?, id(5));
        assert_eq!(field.target(), id(5));
        assert_eq!(field.direction(id(5)), None);
        assert_eq!(field.distance(id(5)), Some(0));
        Ok(())
    }

    #[test]
    fn a_cell_outside_of_the_grid_has_nothing() -> Result<(), Box<dyn std::error::Error>> {
        let field = FlowField::new(&reference_maze()?, id(5));
        assert_eq!(field.direction(id(99)), None);
        assert_eq!(field.distance(id(99)), None);
        Ok(())
    }

    #[test]
    fn a_target_outside_of_the_grid_leads_nowhere() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        let field = FlowField::new(&maze, id(99));
        assert!(
            maze.grid()
                .cells()
                .all(|cell| field.distance(cell).is_none())
        );
        assert!(
            maze.grid()
                .cells()
                .all(|cell| field.direction(cell).is_none())
        );
        Ok(())
    }

    #[test]
    fn a_cell_with_no_way_to_the_target_has_no_direction() -> Result<(), GridError> {
        let maze = Maze::new(SquareGrid::new(2, 2)?);
        let field = FlowField::new(&maze, id(0));
        assert_eq!(field.distance(id(0)), Some(0));
        assert_eq!(field.distance(id(3)), None);
        assert_eq!(field.direction(id(3)), None);
        Ok(())
    }

    #[test]
    fn works_with_a_grid_that_is_not_square() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::generate(Ring(9), &crate::generators::DepthFirst, Seed::new(2))?;
        let field = FlowField::new(&maze, id(3));
        assert_matches_the_distances(&field, &maze);
        assert_directions_lead_to_the_target(&field, &maze);
        Ok(())
    }

    #[test]
    fn a_new_passage_is_seen_after_the_rebuild() -> Result<(), Box<dyn std::error::Error>> {
        let mut maze = reference_maze()?;
        let mut field = FlowField::new(&maze, id(11));
        assert_eq!(field.distance(id(0)), Some(7));
        maze.open(id(1), id(5))?;
        assert_eq!(field.distance(id(0)), Some(7));
        field.rebuild(&maze);
        assert_eq!(field.distance(id(0)), Some(5));
        assert_eq!(field, FlowField::new(&maze, id(11)));
        assert_matches_the_distances(&field, &maze);
        Ok(())
    }

    #[test]
    fn a_closed_passage_is_seen_after_the_rebuild() -> Result<(), Box<dyn std::error::Error>> {
        let mut maze = reference_maze()?;
        let mut field = FlowField::new(&maze, id(11));
        maze.close(id(0), id(4))?;
        field.rebuild(&maze);
        assert_eq!(field.distance(id(0)), None);
        assert_eq!(field.direction(id(2)), None);
        assert_eq!(field.distance(id(4)), Some(6));
        assert_matches_the_distances(&field, &maze);
        Ok(())
    }
}
