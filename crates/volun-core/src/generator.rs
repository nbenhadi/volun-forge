use crate::{CellId, Grid, Rng};

/// One change that a generator makes to a maze.
///
/// It opens or closes the passage between two cells.
///
/// ```
/// use volun_core::{CellId, Maze, SquareGrid, Step};
///
/// let mut maze = Maze::new(SquareGrid::new(2, 1)?);
/// let (a, b) = (CellId::new(0), CellId::new(1));
/// maze.apply(Step::Open(a, b))?;
/// assert!(maze.is_open(a, b));
/// maze.apply(Step::Close(a, b))?;
/// assert!(!maze.is_open(a, b));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Step {
    /// Opens the passage between two cells that touch.
    Open(CellId, CellId),
    /// Closes the passage between two cells that touch.
    Close(CellId, CellId),
}

/// An algorithm that carves a maze, one step at a time.
///
/// A generator does not change a maze itself. It gives the steps, and the
/// caller applies them. That way the same code makes the maze at once or
/// shows it being made.
///
/// # Examples
///
/// ```
/// use volun_core::{CellId, Generator, Grid, Maze, Rng, Seed, SquareGrid, Step};
///
/// struct First;
///
/// impl<G: Grid> Generator<G> for First {
///     fn steps(&self, grid: &G, _rng: Rng) -> impl Iterator<Item = Step> {
///         let first = CellId::new(0);
///         grid.neighbors(first).next().map(|next| Step::Open(first, next)).into_iter()
///     }
/// }
///
/// let maze = Maze::generate(SquareGrid::new(3, 2)?, &First, Seed::new(1))?;
/// assert_eq!(maze.passage_count(), 1);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// The example generator opens one passage, from the first cell to its first neighbor.
///
/// # Implementing
///
/// The grid is a parameter of the trait, because some algorithms only make
/// sense on one shape. Write the impl for every `G` to work on any grid, or
/// for [`SquareGrid`](crate::SquareGrid) alone. Using it with another grid
/// does not compile:
///
/// ```compile_fail
/// use volun_core::{CellId, Generator, Grid, Maze, Rng, Seed, SquareGrid, Step};
/// # struct Single;
/// # impl Grid for Single {
/// #     fn cell_count(&self) -> usize { 1 }
/// #     fn neighbors(&self, _: CellId) -> impl Iterator<Item = CellId> { std::iter::empty() }
/// # }
/// struct OnlyForSquares;
///
/// impl Generator<SquareGrid> for OnlyForSquares {
///     fn steps(&self, _: &SquareGrid, _: Rng) -> impl Iterator<Item = Step> {
///         std::iter::empty()
///     }
/// }
///
/// let _ = Maze::generate(Single, &OnlyForSquares, Seed::new(1));
/// ```
///
/// The steps must depend only on the grid and on `rng`, with no clock and no
/// system randomness. That way the same seed and the same options give the same
/// maze on every platform, and changing that is a breaking change.
pub trait Generator<G: Grid> {
    /// Returns the steps that carve a maze in `grid`, starting with every wall closed.
    ///
    /// The steps depend only on the grid and on `rng`, so the same seed gives
    /// the same steps.
    fn steps(&self, grid: &G, rng: Rng) -> impl Iterator<Item = Step>;

    /// Returns whether the maze starts with every passage open.
    ///
    /// The steps then put walls up. It is `false` when the maze starts with
    /// every wall closed, which is the usual case.
    ///
    /// Use [`Maze::initial`](crate::Maze::initial) to get the maze that the
    /// steps are meant for.
    fn starts_open(&self) -> bool {
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Broken, Chain, OpenAll, Shuffled, id};
    use crate::{GridError, Maze, MazeError, Seed, SquareGrid};

    fn grid() -> Result<SquareGrid, GridError> {
        SquareGrid::new(3, 3)
    }

    fn steps_of(generator: &impl Generator<SquareGrid>, seed: u64) -> Result<Vec<Step>, GridError> {
        Ok(generator
            .steps(&grid()?, Rng::new(Seed::new(seed)))
            .collect())
    }

    #[test]
    fn a_generator_starts_with_every_wall_closed_unless_it_says_otherwise() {
        assert!(!Generator::<SquareGrid>::starts_open(&Chain));
        assert!(Generator::<SquareGrid>::starts_open(&OpenAll));
    }

    #[test]
    fn a_step_can_open_and_close_a_passage() -> Result<(), GridError> {
        let mut maze = Maze::new(grid()?);
        assert_eq!(maze.apply(Step::Open(id(0), id(1))), Ok(()));
        assert!(maze.is_open(id(0), id(1)));
        assert_eq!(maze.apply(Step::Close(id(1), id(0))), Ok(()));
        assert!(!maze.is_open(id(0), id(1)));
        Ok(())
    }

    #[test]
    fn a_step_between_cells_that_do_not_touch_is_an_error() -> Result<(), GridError> {
        let mut maze = Maze::new(grid()?);
        assert_eq!(
            maze.apply(Step::Open(id(0), id(4))),
            Err(MazeError::NotNeighbors)
        );
        Ok(())
    }

    #[test]
    fn generates_a_maze_at_once() -> Result<(), GridError> {
        let maze = Maze::generate(grid()?, &Chain, Seed::new(1));
        assert_eq!(maze.map(|maze| maze.passage_count()), Ok(6));
        Ok(())
    }

    #[test]
    fn the_steps_make_the_same_maze_one_by_one() -> Result<(), GridError> {
        let at_once = Maze::generate(grid()?, &Chain, Seed::new(1));
        let mut by_steps = Maze::new(grid()?);
        let board = grid()?;
        let steps = Chain.steps(&board, Rng::new(Seed::new(1)));
        for (done, step) in steps.enumerate() {
            assert_eq!(by_steps.passage_count(), done);
            assert_eq!(by_steps.apply(step), Ok(()));
        }
        assert_eq!(at_once, Ok(by_steps));
        Ok(())
    }

    #[test]
    fn the_same_seed_gives_the_same_steps() -> Result<(), GridError> {
        assert_eq!(steps_of(&Shuffled, 5)?, steps_of(&Shuffled, 5)?);
        Ok(())
    }

    #[test]
    fn another_seed_gives_other_steps() -> Result<(), GridError> {
        assert_ne!(steps_of(&Shuffled, 1)?, steps_of(&Shuffled, 2)?);
        Ok(())
    }

    #[test]
    fn the_same_seed_gives_the_same_maze() -> Result<(), GridError> {
        let first = Maze::generate(grid()?, &Shuffled, Seed::new(8));
        let second = Maze::generate(grid()?, &Shuffled, Seed::new(8));
        assert_eq!(first, second);
        Ok(())
    }

    #[test]
    fn a_generator_that_breaks_the_rules_is_an_error() -> Result<(), GridError> {
        let maze = Maze::generate(grid()?, &Broken, Seed::new(1));
        assert_eq!(maze, Err(MazeError::NotNeighbors));
        Ok(())
    }
}
