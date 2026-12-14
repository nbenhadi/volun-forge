use crate::{CellId, Grid, Rng};

/// One change that a generator makes to a maze.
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
/// ```
/// use volun_core::{CellId, Generator, Grid, Maze, Rng, Seed, SquareGrid, Step};
///
/// struct Chain;
///
/// impl<G: Grid> Generator<G> for Chain {
///     fn steps(&self, grid: &G, _rng: Rng) -> impl Iterator<Item = Step> {
///         let cells = u32::try_from(grid.cell_count()).unwrap_or(0);
///         (1..cells)
///             .map(|next| (CellId::new(next - 1), CellId::new(next)))
///             .filter(move |(a, b)| grid.neighbors(*a).any(|other| other == *b))
///             .map(|(a, b)| Step::Open(a, b))
///     }
/// }
///
/// // To the end.
/// let maze = Maze::generate(SquareGrid::new(3, 2)?, &Chain, Seed::new(1))?;
/// assert_eq!(maze.passage_count(), 4);
///
/// // One step at a time.
/// let grid = SquareGrid::new(3, 2)?;
/// let mut steps = Chain.steps(&grid, Rng::new(Seed::new(1)));
/// assert!(matches!(steps.next(), Some(Step::Open(..))));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// The grid is a parameter of the trait, because some algorithms only make
/// sense on one shape of grid. An algorithm for any grid is written for every
/// `G`, and one for squares is written for [`SquareGrid`](crate::SquareGrid)
/// alone. Using it with another grid does not compile:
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
pub trait Generator<G: Grid> {
    /// Returns the steps that carve a maze in `grid`, starting with every wall
    /// closed.
    ///
    /// The steps depend only on the grid and on `rng`, so the same seed gives
    /// the same steps.
    fn steps(&self, grid: &G, rng: Rng) -> impl Iterator<Item = Step>;

    /// Returns whether the maze starts with every passage open, so that the
    /// steps put walls up. It is `false` when it starts with every wall
    /// closed, which is what most algorithms do.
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
    use crate::testing::{Broken, Chain, OpenAll, Shuffled};
    use crate::{GridError, Maze, MazeError, Seed, SquareGrid};

    fn id(index: u32) -> CellId {
        CellId::new(index)
    }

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
