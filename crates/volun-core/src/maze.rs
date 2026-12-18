use std::collections::VecDeque;

use crate::cell_set::CellSet;
use crate::{CellId, Generator, Grid, Rng, Seed, Solution, Solver, Step};

/// The error of changing a passage.
///
/// ```
/// use volun_core::{CellId, Maze, MazeError, SquareGrid};
///
/// let mut maze = Maze::new(SquareGrid::new(3, 1)?);
/// let far = maze.open(CellId::new(0), CellId::new(2));
/// assert_eq!(far, Err(MazeError::NotNeighbors));
/// assert_eq!(maze.set_entry(CellId::new(9)), Err(MazeError::OutsideGrid));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum MazeError {
    /// The two cells do not touch, or one of them is not in the grid.
    #[error("the cells do not touch")]
    NotNeighbors,
    /// The cell is not in the grid.
    #[error("the cell is not in the grid")]
    OutsideGrid,
    /// No maze met the target before the attempts ran out.
    #[error("no maze met the target")]
    TargetNotMet,
    /// The maze is not perfect: it is not a spanning tree.
    #[error("the maze is not perfect")]
    NotPerfect,
}

/// A maze: a grid and the passages that are open between its cells.
///
/// Every wall is closed when the maze is made. A passage joins two cells that
/// touch, and it is open from both sides at once.
///
/// A maze also has an entry and an exit. They are the first and the last cell
/// until they are changed.
///
/// ```
/// use volun_core::{Maze, SquareGrid};
///
/// let mut maze = Maze::new(SquareGrid::new(3, 3)?);
/// let (a, b) = (maze.grid().cell(0, 0), maze.grid().cell(1, 0));
/// let (a, b) = (a.ok_or("in the grid")?, b.ok_or("in the grid")?);
/// maze.open(a, b)?;
/// assert!(maze.is_open(b, a));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Maze<G: Grid> {
    grid: G,
    passages: Vec<u8>,
    entry: CellId,
    exit: CellId,
}

impl<G: Grid> Maze<G> {
    /// Creates a maze with every wall closed.
    #[must_use]
    pub fn new(grid: G) -> Self {
        let passages = vec![0; grid.cell_count()];
        let last = u32::try_from(grid.cell_count().saturating_sub(1)).unwrap_or(0);
        Self {
            grid,
            passages,
            entry: CellId::new(0),
            exit: CellId::new(last),
        }
    }

    /// Makes a maze in `grid` with a generator, from the first step to the last.
    ///
    /// ```
    /// use volun_core::generators::DepthFirst;
    /// use volun_core::{Maze, Seed, SquareGrid};
    ///
    /// let maze = Maze::generate(SquareGrid::new(8, 8)?, &DepthFirst, Seed::new(1))?;
    /// assert!(maze.is_perfect());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`MazeError::NotNeighbors`] when the generator gives a step
    /// between cells that do not touch.
    pub fn generate<A: Generator<G>>(
        grid: G,
        generator: &A,
        seed: Seed,
    ) -> Result<Self, MazeError> {
        let mut maze = Self::initial(grid, generator)?;
        let Self { grid, passages, .. } = &mut maze;
        for step in generator.steps(&*grid, Rng::new(seed)) {
            Self::change(grid, passages, step)?;
        }
        Ok(maze)
    }

    /// Returns the maze that the steps of a generator are meant for.
    ///
    /// Every wall is closed, or every passage is open if the generator says so.
    ///
    /// # Errors
    ///
    /// Returns [`MazeError::NotNeighbors`] if the grid gives an edge between
    /// cells that do not touch.
    pub fn initial<A: Generator<G>>(grid: G, generator: &A) -> Result<Self, MazeError> {
        let mut maze = Self::new(grid);
        if generator.starts_open() {
            let Self { grid, passages, .. } = &mut maze;
            for (a, b) in grid.edges() {
                Self::change(grid, passages, Step::Open(a, b))?;
            }
        }
        Ok(maze)
    }

    /// Applies one step of a generator.
    ///
    /// # Errors
    ///
    /// Returns [`MazeError::NotNeighbors`] when the cells do not touch.
    pub fn apply(&mut self, step: Step) -> Result<(), MazeError> {
        Self::change(&self.grid, &mut self.passages, step)
    }

    /// Returns the grid of the maze.
    #[must_use]
    pub const fn grid(&self) -> &G {
        &self.grid
    }

    /// Returns the cell where a path begins.
    #[must_use]
    pub const fn entry(&self) -> CellId {
        self.entry
    }

    /// Returns the cell where a path ends.
    #[must_use]
    pub const fn exit(&self) -> CellId {
        self.exit
    }

    /// Changes the entry.
    ///
    /// # Errors
    ///
    /// Returns [`MazeError::OutsideGrid`] when the cell is not in the grid.
    pub fn set_entry(&mut self, cell: CellId) -> Result<(), MazeError> {
        self.entry = self.inside(cell)?;
        Ok(())
    }

    /// Changes the exit.
    ///
    /// # Errors
    ///
    /// Returns [`MazeError::OutsideGrid`] when the cell is not in the grid.
    pub fn set_exit(&mut self, cell: CellId) -> Result<(), MazeError> {
        self.exit = self.inside(cell)?;
        Ok(())
    }

    /// Opens the passage between two cells that touch.
    ///
    /// # Errors
    ///
    /// Returns [`MazeError::NotNeighbors`] when the cells do not touch.
    pub fn open(&mut self, a: CellId, b: CellId) -> Result<(), MazeError> {
        self.apply(Step::Open(a, b))
    }

    /// Closes the passage between two cells that touch.
    ///
    /// # Errors
    ///
    /// Returns [`MazeError::NotNeighbors`] when the cells do not touch.
    pub fn close(&mut self, a: CellId, b: CellId) -> Result<(), MazeError> {
        self.apply(Step::Close(a, b))
    }

    /// Returns whether the passage between two cells is open.
    ///
    /// Two cells that do not touch have no passage.
    #[must_use]
    pub fn is_open(&self, a: CellId, b: CellId) -> bool {
        Self::bits(&self.grid, a, b).is_ok_and(|(from, _)| self.passages[a.index()] & from != 0)
    }

    /// Returns the cells that can be reached from `cell` in one step.
    ///
    /// Every cell it gives is in the grid, because a passage is only opened
    /// between cells of the grid. The solvers rely on it to index their lists.
    pub fn passages(&self, cell: CellId) -> impl Iterator<Item = CellId> {
        let open = self.passages.get(cell.index()).copied().unwrap_or(0);
        self.grid
            .neighbors(cell)
            .enumerate()
            .filter(move |(slot, _)| slot_bit(*slot).is_some_and(|bit| open & bit != 0))
            .map(|(_, neighbor)| neighbor)
    }

    /// Gives back the grid and drops the passages.
    #[must_use]
    pub fn into_grid(self) -> G {
        self.grid
    }

    /// Returns the number of open passages.
    #[must_use]
    pub fn passage_count(&self) -> usize {
        let sides: usize = self
            .passages
            .iter()
            .map(|open| open.count_ones() as usize)
            .sum();
        sides / 2
    }

    /// Looks for a path between two cells with a solver.
    ///
    /// ```
    /// use volun_core::generators::DepthFirst;
    /// use volun_core::solvers::BreadthFirst;
    /// use volun_core::{Maze, Seed, SquareGrid};
    ///
    /// let maze = Maze::generate(SquareGrid::new(8, 8)?, &DepthFirst, Seed::new(1))?;
    /// let solution = maze.solve(&BreadthFirst, maze.entry(), maze.exit());
    /// assert!(solution.path().is_some());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn solve<S: Solver<G>>(&self, solver: &S, from: CellId, to: CellId) -> Solution {
        solver.solve(self, from, to)
    }

    /// Walks over the cells that can be reached from `start`, nearest first.
    ///
    /// The walk begins with `start`. A cell outside the grid has no walk.
    #[must_use]
    pub fn walk(&self, start: CellId) -> Walk<'_, G> {
        let mut seen = CellSet::new(self.grid.cell_count());
        let mut queue = VecDeque::new();
        if seen.insert(start) {
            queue.push_back(start);
        }
        Walk {
            maze: self,
            seen,
            queue,
        }
    }

    /// Returns whether there is exactly one path between any two cells.
    ///
    /// That is a spanning tree: every cell is reachable and there are no loops.
    #[must_use]
    pub fn is_perfect(&self) -> bool {
        let cells = self.grid.cell_count();
        cells > 0 && self.passage_count() + 1 == cells && self.walk(CellId::new(0)).count() == cells
    }

    fn inside(&self, cell: CellId) -> Result<CellId, MazeError> {
        self.grid
            .contains(cell)
            .then_some(cell)
            .ok_or(MazeError::OutsideGrid)
    }

    fn change(grid: &G, passages: &mut [u8], step: Step) -> Result<(), MazeError> {
        let (a, b, open) = match step {
            Step::Open(a, b) => (a, b, true),
            Step::Close(a, b) => (a, b, false),
        };
        let (from, back) = Self::bits(grid, a, b)?;
        if open {
            passages[a.index()] |= from;
            passages[b.index()] |= back;
        } else {
            passages[a.index()] &= !from;
            passages[b.index()] &= !back;
        }
        Ok(())
    }

    fn bits(grid: &G, a: CellId, b: CellId) -> Result<(u8, u8), MazeError> {
        if !grid.contains(a) || !grid.contains(b) {
            return Err(MazeError::NotNeighbors);
        }
        let from = Self::bit(grid, a, b).ok_or(MazeError::NotNeighbors)?;
        let back = Self::bit(grid, b, a).ok_or(MazeError::NotNeighbors)?;
        Ok((from, back))
    }

    fn bit(grid: &G, cell: CellId, neighbor: CellId) -> Option<u8> {
        let slot = grid.neighbors(cell).position(|next| next == neighbor)?;
        slot_bit(slot)
    }
}

fn slot_bit(slot: usize) -> Option<u8> {
    1u8.checked_shl(u32::try_from(slot).ok()?)
}

/// The cells reached by [`Maze::walk`], nearest first.
///
/// ```
/// use volun_core::generators::DepthFirst;
/// use volun_core::{Maze, SquareGrid};
///
/// let maze = Maze::builder(SquareGrid::new(4, 3)?)
///     .generator(DepthFirst)
///     .seed(7)
///     .build()?;
/// assert_eq!(maze.walk(maze.entry()).count(), 12);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug)]
pub struct Walk<'a, G: Grid> {
    maze: &'a Maze<G>,
    seen: CellSet,
    queue: VecDeque<CellId>,
}

impl<G: Grid> Iterator for Walk<'_, G> {
    type Item = CellId;

    fn next(&mut self) -> Option<CellId> {
        let cell = self.queue.pop_front()?;
        for next in self.maze.passages(cell) {
            if self.seen.insert(next) {
                self.queue.push_back(next);
            }
        }
        Some(cell)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Chain, Line, OpenAll, Outside, id, indexes};
    use crate::{GridError, SquareGrid};

    fn maze(width: u32, height: u32) -> Result<Maze<SquareGrid>, GridError> {
        Ok(Maze::new(SquareGrid::new(width, height)?))
    }

    #[test]
    fn starts_with_every_wall_closed() -> Result<(), GridError> {
        let maze = maze(3, 3)?;
        assert_eq!(maze.passage_count(), 0);
        assert!(!maze.is_open(id(0), id(1)));
        assert_eq!(maze.passages(id(4)).count(), 0);
        Ok(())
    }

    #[test]
    fn a_passage_is_open_from_both_sides() -> Result<(), GridError> {
        let mut maze = maze(3, 3)?;
        assert_eq!(maze.open(id(0), id(1)), Ok(()));
        assert!(maze.is_open(id(0), id(1)));
        assert!(maze.is_open(id(1), id(0)));
        assert_eq!(maze.passage_count(), 1);
        Ok(())
    }

    #[test]
    fn opening_a_passage_twice_changes_nothing() -> Result<(), GridError> {
        let mut maze = maze(3, 3)?;
        assert_eq!(maze.open(id(0), id(1)), Ok(()));
        assert_eq!(maze.open(id(1), id(0)), Ok(()));
        assert_eq!(maze.passage_count(), 1);
        Ok(())
    }

    #[test]
    fn closing_a_passage_closes_both_sides() -> Result<(), GridError> {
        let mut maze = maze(3, 3)?;
        assert_eq!(maze.open(id(0), id(1)), Ok(()));
        assert_eq!(maze.close(id(1), id(0)), Ok(()));
        assert!(!maze.is_open(id(0), id(1)));
        assert!(!maze.is_open(id(1), id(0)));
        assert_eq!(maze.passage_count(), 0);
        Ok(())
    }

    #[test]
    fn cells_that_do_not_touch_cannot_be_joined() -> Result<(), GridError> {
        let mut maze = maze(3, 3)?;
        assert_eq!(maze.open(id(0), id(4)), Err(MazeError::NotNeighbors));
        assert_eq!(maze.open(id(0), id(2)), Err(MazeError::NotNeighbors));
        assert_eq!(maze.open(id(0), id(0)), Err(MazeError::NotNeighbors));
        assert_eq!(maze.close(id(0), id(4)), Err(MazeError::NotNeighbors));
        assert!(!maze.is_open(id(0), id(4)));
        Ok(())
    }

    #[test]
    fn cells_outside_the_grid_cannot_be_joined() -> Result<(), GridError> {
        let mut maze = maze(3, 3)?;
        assert_eq!(maze.open(id(8), id(9)), Err(MazeError::NotNeighbors));
        assert_eq!(maze.open(id(9), id(8)), Err(MazeError::NotNeighbors));
        assert!(!maze.is_open(id(9), id(8)));
        Ok(())
    }

    #[test]
    fn lists_the_open_passages_of_a_cell_in_grid_order() -> Result<(), GridError> {
        let mut maze = maze(3, 3)?;
        for other in [3, 5, 1] {
            assert_eq!(maze.open(id(4), id(other)), Ok(()));
        }
        assert_eq!(indexes(maze.passages(id(4))), [1, 5, 3]);
        assert_eq!(indexes(maze.passages(id(1))), [4]);
        Ok(())
    }

    #[test]
    fn walks_only_over_the_cells_that_can_be_reached() -> Result<(), GridError> {
        let mut maze = maze(3, 3)?;
        for (a, b) in [(0, 1), (1, 2), (1, 4)] {
            assert_eq!(maze.open(id(a), id(b)), Ok(()));
        }
        assert_eq!(indexes(maze.walk(id(0))), [0, 1, 2, 4]);
        assert_eq!(indexes(maze.walk(id(8))), [8]);
        Ok(())
    }

    #[test]
    fn walks_nearest_cells_first_and_visits_each_cell_once() -> Result<(), GridError> {
        let mut maze = maze(2, 2)?;
        for (a, b) in [(0, 1), (1, 3), (3, 2), (2, 0)] {
            assert_eq!(maze.open(id(a), id(b)), Ok(()));
        }
        assert_eq!(indexes(maze.walk(id(0))), [0, 1, 2, 3]);
        Ok(())
    }

    #[test]
    fn a_walk_from_outside_the_grid_is_empty() -> Result<(), GridError> {
        assert_eq!(maze(3, 3)?.walk(id(9)).count(), 0);
        Ok(())
    }

    #[test]
    fn a_maze_of_one_cell_is_perfect() -> Result<(), GridError> {
        assert!(maze(1, 1)?.is_perfect());
        Ok(())
    }

    #[test]
    fn a_tree_of_passages_is_perfect() -> Result<(), GridError> {
        let mut maze = maze(2, 2)?;
        for (a, b) in [(0, 1), (1, 3), (3, 2)] {
            assert_eq!(maze.open(id(a), id(b)), Ok(()));
        }
        assert!(maze.is_perfect());
        Ok(())
    }

    #[test]
    fn a_loop_is_not_perfect() -> Result<(), GridError> {
        let mut maze = maze(2, 2)?;
        for (a, b) in [(0, 1), (1, 3), (3, 2), (2, 0)] {
            assert_eq!(maze.open(id(a), id(b)), Ok(()));
        }
        assert!(!maze.is_perfect());
        Ok(())
    }

    #[test]
    fn a_maze_with_a_cell_that_cannot_be_reached_is_not_perfect() -> Result<(), GridError> {
        let mut maze = maze(2, 2)?;
        for (a, b) in [(0, 1), (1, 3)] {
            assert_eq!(maze.open(id(a), id(b)), Ok(()));
        }
        assert!(!maze.is_perfect());
        Ok(())
    }

    #[test]
    fn the_initial_maze_of_most_generators_has_every_wall_closed()
    -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::initial(SquareGrid::new(3, 3)?, &Chain)?;
        assert_eq!(maze.passage_count(), 0);
        Ok(())
    }

    #[test]
    fn the_initial_maze_of_a_generator_that_starts_open_has_every_passage_open()
    -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::initial(SquareGrid::new(3, 3)?, &OpenAll)?;
        assert_eq!(maze.passage_count(), 12);
        assert!(maze.is_open(id(0), id(1)));
        assert!(maze.is_open(id(4), id(7)));
        Ok(())
    }

    #[test]
    fn the_entry_and_the_exit_are_the_first_and_the_last_cell() -> Result<(), GridError> {
        let maze = maze(4, 3)?;
        assert_eq!(maze.entry(), id(0));
        assert_eq!(maze.exit(), id(11));
        Ok(())
    }

    #[test]
    fn a_maze_of_one_cell_has_the_same_entry_and_exit() -> Result<(), GridError> {
        let maze = maze(1, 1)?;
        assert_eq!((maze.entry(), maze.exit()), (id(0), id(0)));
        Ok(())
    }

    #[test]
    fn changes_the_entry_and_the_exit() -> Result<(), GridError> {
        let mut maze = maze(4, 3)?;
        assert_eq!(maze.set_entry(id(5)), Ok(()));
        assert_eq!(maze.set_exit(id(6)), Ok(()));
        assert_eq!((maze.entry(), maze.exit()), (id(5), id(6)));
        Ok(())
    }

    #[test]
    fn the_entry_and_the_exit_must_be_in_the_grid() -> Result<(), GridError> {
        let mut maze = maze(4, 3)?;
        assert_eq!(maze.set_entry(id(12)), Err(MazeError::OutsideGrid));
        assert_eq!(maze.set_exit(id(12)), Err(MazeError::OutsideGrid));
        assert_eq!((maze.entry(), maze.exit()), (id(0), id(11)));
        Ok(())
    }

    #[test]
    fn a_passage_to_a_cell_outside_the_grid_is_an_error_and_not_a_panic() {
        let mut maze = Maze::new(Outside);
        assert_eq!(maze.open(id(0), id(9)), Err(MazeError::NotNeighbors));
        assert_eq!(maze.open(id(9), id(0)), Err(MazeError::NotNeighbors));
        assert_eq!(maze.close(id(0), id(9)), Err(MazeError::NotNeighbors));
        assert!(!maze.is_open(id(0), id(9)));
        assert!(!maze.is_open(id(9), id(0)));
        assert_eq!(maze.passage_count(), 0);
    }

    #[test]
    fn a_neighbor_outside_the_grid_does_not_stop_the_good_passages() {
        let mut maze = Maze::new(Outside);
        assert_eq!(maze.open(id(0), id(1)), Ok(()));
        assert_eq!(indexes(maze.passages(id(0))), [1]);
        assert_eq!(indexes(maze.walk(id(0))), [0, 1]);
    }

    #[test]
    fn a_maze_that_starts_open_on_a_grid_that_breaks_the_contract_is_an_error() {
        assert!(matches!(
            Maze::initial(Outside, &OpenAll),
            Err(MazeError::NotNeighbors)
        ));
    }

    #[test]
    fn works_with_any_grid() {
        let mut maze = Maze::new(Line(4));
        assert_eq!(maze.open(id(0), id(1)), Ok(()));
        assert_eq!(maze.open(id(1), id(2)), Ok(()));
        assert_eq!(maze.open(id(2), id(3)), Ok(()));
        assert_eq!(maze.open(id(0), id(2)), Err(MazeError::NotNeighbors));
        assert!(maze.is_perfect());
        assert_eq!(indexes(maze.walk(id(3))), [3, 2, 1, 0]);
    }

    #[test]
    fn gives_back_the_grid_it_was_made_with() -> Result<(), crate::GridError> {
        let grid = SquareGrid::new(3, 2)?;
        assert_eq!(Maze::new(grid).into_grid(), grid);
        Ok(())
    }
}
