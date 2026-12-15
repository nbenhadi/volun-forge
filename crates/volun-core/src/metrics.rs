use crate::{Bfs, CellId, Grid, Maze};

/// What can be measured in a maze.
///
/// The difficulty is a whole number from 0 to 100, made of three terms that
/// are each worked out from 0 to 100, with whole numbers only:
///
/// - The length: the steps of the shortest path against half of the cells.
///   A path that crosses half of the maze or more has 100.
/// - The forks: the cells of the path where there is more than one way on,
///   against the steps. A fork at every step has 100. The entry is a fork if it
///   has two passages or more, and any other cell if it has three or more.
/// - The dead ends: the cells with a single passage against 40 percent of the
///   cells. A maze with 40 percent of dead ends or more has 100.
///
/// The difficulty is four tenths of the length, four tenths of the forks and
/// two tenths of the dead ends, rounded down. It does not go down when the
/// path is longer, when it has more forks or when there are more dead ends.
/// A maze with no path from the entry to the exit has no difficulty.
///
/// The formula is part of the contract of the library: a change in it changes
/// the level of a maze.
///
/// ```
/// use volun_core::{DepthFirst, Maze, SquareGrid};
///
/// let maze = Maze::builder(SquareGrid::new(4, 3)?)
///     .generator(DepthFirst)
///     .seed(7)
///     .build()?;
/// let metrics = maze.metrics();
/// assert_eq!(metrics.solution_length(), Some(7));
/// assert_eq!(metrics.difficulty(), Some(53));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Metrics {
    cells: usize,
    passages: usize,
    dead_ends: usize,
    solution_length: Option<usize>,
    forks: Option<usize>,
    difficulty: Option<u8>,
}

impl Metrics {
    /// Returns the number of cells.
    #[must_use]
    pub const fn cells(&self) -> usize {
        self.cells
    }

    /// Returns the number of open passages.
    #[must_use]
    pub const fn passages(&self) -> usize {
        self.passages
    }

    /// Returns the number of cells with a single passage.
    #[must_use]
    pub const fn dead_ends(&self) -> usize {
        self.dead_ends
    }

    /// Returns the steps of the shortest path from the entry to the exit, or
    /// `None` if there is no path.
    #[must_use]
    pub const fn solution_length(&self) -> Option<usize> {
        self.solution_length
    }

    /// Returns the cells of the shortest path, the exit not included, where
    /// there is more than one way on, or `None` if there is no path.
    #[must_use]
    pub const fn forks(&self) -> Option<usize> {
        self.forks
    }

    /// Returns the difficulty from 0 to 100, or `None` if there is no path.
    #[must_use]
    pub const fn difficulty(&self) -> Option<u8> {
        self.difficulty
    }
}

fn term(part: usize, whole: usize, scale: u128) -> u128 {
    let part = u128::try_from(part).unwrap_or(u128::MAX);
    let whole = u128::try_from(whole.max(1)).unwrap_or(u128::MAX);
    (part.saturating_mul(scale) / whole).min(100)
}

fn difficulty(cells: usize, steps: usize, forks: usize, dead_ends: usize) -> u8 {
    let length = term(steps, cells / 2, 100);
    let branching = term(forks, steps, 100);
    let dead = term(dead_ends, cells, 250);
    u8::try_from((4 * length + 4 * branching + 2 * dead) / 10).unwrap_or(100)
}

impl<G: Grid> Maze<G> {
    /// Returns the cells that have a single passage, by cell.
    pub fn dead_ends(&self) -> impl Iterator<Item = CellId> {
        (0..self.grid().cell_count())
            .filter_map(|cell| u32::try_from(cell).ok())
            .map(CellId::new)
            .filter(|cell| self.passages(*cell).count() == 1)
    }

    /// Measures the maze, with the shortest path from the entry to the exit.
    #[must_use]
    pub fn metrics(&self) -> Metrics {
        let cells = self.grid().cell_count();
        let dead_ends = self.dead_ends().count();
        let solution = self.solve(&Bfs, self.entry(), self.exit());
        let path = solution.path();
        let solution_length = path.map(|path| path.len().saturating_sub(1));
        let forks = path.map(|path| self.forks_on(path));
        let difficulty = solution_length
            .zip(forks)
            .map(|(steps, forks)| difficulty(cells, steps, forks, dead_ends));
        Metrics {
            cells,
            passages: self.passage_count(),
            dead_ends,
            solution_length,
            forks,
            difficulty,
        }
    }

    fn forks_on(&self, path: &[CellId]) -> usize {
        path.iter()
            .take(path.len().saturating_sub(1))
            .enumerate()
            .filter(|(position, cell)| {
                let arrived_by = usize::from(*position > 0);
                self.passages(**cell).count().saturating_sub(arrived_by) >= 2
            })
            .count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{OpenAll, Ring};
    use crate::{DepthFirst, GridError, Percent, Seed, SquareGrid, Wilson};

    fn id(index: u32) -> CellId {
        CellId::new(index)
    }

    fn maze(
        width: u32,
        height: u32,
        passages: &[(u32, u32)],
    ) -> Result<Maze<SquareGrid>, Box<dyn std::error::Error>> {
        let mut maze = Maze::new(SquareGrid::new(width, height)?);
        for (a, b) in passages {
            maze.open(id(*a), id(*b))?;
        }
        Ok(maze)
    }

    fn reference_maze() -> Result<Maze<SquareGrid>, Box<dyn std::error::Error>> {
        Ok(Maze::generate(
            SquareGrid::new(4, 3)?,
            &DepthFirst,
            Seed::new(7),
        )?)
    }

    #[test]
    fn measures_the_reference_maze() -> Result<(), Box<dyn std::error::Error>> {
        let metrics = reference_maze()?.metrics();
        assert_eq!(metrics.cells(), 12);
        assert_eq!(metrics.passages(), 11);
        assert_eq!(metrics.dead_ends(), 2);
        assert_eq!(metrics.solution_length(), Some(7));
        assert_eq!(metrics.forks(), Some(1));
        assert_eq!(metrics.difficulty(), Some(53));
        Ok(())
    }

    #[test]
    fn lists_the_dead_ends_by_cell() -> Result<(), Box<dyn std::error::Error>> {
        let cells: Vec<_> = reference_maze()?.dead_ends().map(CellId::index).collect();
        assert_eq!(cells, [2, 3]);
        Ok(())
    }

    #[test]
    fn a_closed_maze_has_no_dead_ends() -> Result<(), GridError> {
        assert_eq!(Maze::new(SquareGrid::new(3, 3)?).dead_ends().count(), 0);
        Ok(())
    }

    #[test]
    fn measures_a_corridor() -> Result<(), Box<dyn std::error::Error>> {
        let corridor: Vec<_> = (0..7).map(|cell| (cell, cell + 1)).collect();
        let metrics = maze(8, 1, &corridor)?.metrics();
        assert_eq!(metrics.dead_ends(), 2);
        assert_eq!(metrics.solution_length(), Some(7));
        assert_eq!(metrics.forks(), Some(0));
        assert_eq!(metrics.difficulty(), Some(52));
        assert_eq!(maze(2, 1, &[(0, 1)])?.metrics().difficulty(), Some(60));
        Ok(())
    }

    #[test]
    fn measures_a_maze_with_every_passage_open() -> Result<(), Box<dyn std::error::Error>> {
        let metrics = Maze::initial(SquareGrid::new(3, 3)?, &OpenAll)?.metrics();
        assert_eq!(metrics.dead_ends(), 0);
        assert_eq!(metrics.solution_length(), Some(4));
        assert_eq!(metrics.forks(), Some(3));
        assert_eq!(metrics.difficulty(), Some(70));
        Ok(())
    }

    #[test]
    fn the_entry_is_a_fork_when_it_has_two_ways() -> Result<(), Box<dyn std::error::Error>> {
        let metrics = Maze::initial(Ring(8), &OpenAll)?.metrics();
        assert_eq!(metrics.solution_length(), Some(1));
        assert_eq!(metrics.forks(), Some(1));
        assert_eq!(metrics.difficulty(), Some(50));
        Ok(())
    }

    #[test]
    fn a_cell_that_is_both_entry_and_exit_has_a_difficulty_of_zero()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut open = Maze::initial(SquareGrid::new(3, 3)?, &OpenAll)?;
        open.set_entry(id(4))?;
        open.set_exit(id(4))?;
        let metrics = open.metrics();
        assert_eq!(metrics.solution_length(), Some(0));
        assert_eq!(metrics.forks(), Some(0));
        assert_eq!(metrics.difficulty(), Some(0));
        Ok(())
    }

    #[test]
    fn a_maze_with_no_path_has_no_difficulty() -> Result<(), GridError> {
        let metrics = Maze::new(SquareGrid::new(3, 3)?).metrics();
        assert_eq!(metrics.cells(), 9);
        assert_eq!(metrics.solution_length(), None);
        assert_eq!(metrics.forks(), None);
        assert_eq!(metrics.difficulty(), None);
        Ok(())
    }

    #[test]
    fn the_same_maze_gives_the_same_metrics() -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(reference_maze()?.metrics(), reference_maze()?.metrics());
        Ok(())
    }

    #[test]
    fn a_braid_takes_dead_ends_away_and_adds_passages() -> Result<(), Box<dyn std::error::Error>> {
        let mut maze = Maze::generate(SquareGrid::new(20, 15)?, &Wilson, Seed::new(4))?;
        let before = maze.metrics();
        maze.braid(Percent::ALL, Seed::new(2))?;
        let after = maze.metrics();
        assert!(after.dead_ends() < before.dead_ends());
        assert!(after.passages() > before.passages());
        assert_eq!(after.dead_ends(), 0);
        Ok(())
    }

    #[test]
    fn the_difficulty_does_not_go_down_with_a_longer_path() {
        for steps in 0..200 {
            assert!(difficulty(100, steps, 0, 10) <= difficulty(100, steps + 1, 0, 10));
        }
    }

    #[test]
    fn the_difficulty_does_not_go_down_with_more_forks() {
        for forks in 0..50 {
            assert!(difficulty(100, 50, forks, 10) <= difficulty(100, 50, forks + 1, 10));
        }
    }

    #[test]
    fn the_difficulty_does_not_go_down_with_more_dead_ends() {
        for dead_ends in 0..100 {
            assert!(difficulty(100, 50, 5, dead_ends) <= difficulty(100, 50, 5, dead_ends + 1));
        }
    }

    #[test]
    fn the_difficulty_is_between_zero_and_a_hundred_even_with_huge_numbers() {
        assert_eq!(difficulty(0, 0, 0, 0), 0);
        assert!(difficulty(1, usize::MAX, usize::MAX, usize::MAX) <= 100);
        assert_eq!(difficulty(2, usize::MAX, usize::MAX, usize::MAX), 100);
        assert_eq!(
            difficulty(usize::MAX, usize::MAX, usize::MAX, usize::MAX),
            100
        );
    }
}
