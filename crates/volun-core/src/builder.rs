use crate::{CellId, Generator, Grid, Maze, MazeError, Seed};

/// Stands for a choice that the builder has not received yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotSet;

/// Makes a maze step by step. It is made with [`Maze::builder`].
///
/// The generator and the seed are required. The builder only has `build` once
/// it has both, and the compiler says so if one is missing:
///
/// ```compile_fail
/// use volun_core::{Maze, SquareGrid};
///
/// let grid = SquareGrid::new(3, 3).unwrap();
/// Maze::builder(grid).seed(42).build();
/// ```
///
/// ```compile_fail
/// use volun_core::{Generator, Maze, SquareGrid};
/// # struct Chain;
/// # impl Generator for Chain {
/// #     fn steps<G: volun_core::Grid>(&self, _: &G, _: volun_core::Rng)
/// #         -> impl Iterator<Item = volun_core::Step> { std::iter::empty() }
/// # }
///
/// let grid = SquareGrid::new(3, 3).unwrap();
/// Maze::builder(grid).generator(Chain).build();
/// ```
///
/// ```
/// use volun_core::{CellId, Generator, Grid, Maze, Rng, SquareGrid, Step};
///
/// struct Chain;
///
/// impl Generator for Chain {
///     fn steps<G: Grid>(&self, grid: &G, _rng: Rng) -> impl Iterator<Item = Step> {
///         let cells = u32::try_from(grid.cell_count()).unwrap_or(0);
///         (1..cells)
///             .map(|next| (CellId::new(next - 1), CellId::new(next)))
///             .filter(move |(a, b)| grid.neighbors(*a).any(|other| other == *b))
///             .map(|(a, b)| Step::Open(a, b))
///     }
/// }
///
/// let maze = Maze::builder(SquareGrid::new(40, 30)?)
///     .generator(Chain)
///     .seed(42)
///     .build()?;
/// assert_eq!(maze.exit(), CellId::new(40 * 30 - 1));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone)]
pub struct MazeBuilder<G: Grid, A, S> {
    grid: G,
    generator: A,
    seed: S,
    entry: Option<CellId>,
    exit: Option<CellId>,
}

impl<G: Grid> Maze<G> {
    /// Starts a builder for a maze in `grid`.
    #[must_use]
    pub const fn builder(grid: G) -> MazeBuilder<G, NotSet, NotSet> {
        MazeBuilder {
            grid,
            generator: NotSet,
            seed: NotSet,
            entry: None,
            exit: None,
        }
    }
}

impl<G: Grid, A, S> MazeBuilder<G, A, S> {
    /// Sets the algorithm that carves the maze.
    #[must_use]
    pub fn generator<N: Generator>(self, generator: N) -> MazeBuilder<G, N, S> {
        MazeBuilder {
            grid: self.grid,
            generator,
            seed: self.seed,
            entry: self.entry,
            exit: self.exit,
        }
    }

    /// Sets the seed. The same seed gives the same maze.
    #[must_use]
    pub fn seed(self, seed: impl Into<Seed>) -> MazeBuilder<G, A, Seed> {
        MazeBuilder {
            grid: self.grid,
            generator: self.generator,
            seed: seed.into(),
            entry: self.entry,
            exit: self.exit,
        }
    }

    /// Sets the entry. It is the first cell when it is not set.
    #[must_use]
    pub fn entry(mut self, cell: CellId) -> Self {
        self.entry = Some(cell);
        self
    }

    /// Sets the exit. It is the last cell when it is not set.
    #[must_use]
    pub fn exit(mut self, cell: CellId) -> Self {
        self.exit = Some(cell);
        self
    }
}

impl<G: Grid, A: Generator> MazeBuilder<G, A, Seed> {
    /// Makes the maze.
    ///
    /// # Errors
    ///
    /// Returns [`MazeError::OutsideGrid`] when the entry or the exit is not in
    /// the grid, and [`MazeError::NotNeighbors`] when the generator gives a
    /// step between cells that do not touch.
    pub fn build(self) -> Result<Maze<G>, MazeError> {
        for cell in [self.entry, self.exit].into_iter().flatten() {
            if !self.grid.contains(cell) {
                return Err(MazeError::OutsideGrid);
            }
        }
        let mut maze = Maze::generate(self.grid, &self.generator, self.seed)?;
        if let Some(entry) = self.entry {
            maze.set_entry(entry)?;
        }
        if let Some(exit) = self.exit {
            maze.set_exit(exit)?;
        }
        Ok(maze)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{Broken, Chain, Coin};
    use crate::{GridError, SquareGrid};

    fn id(index: u32) -> CellId {
        CellId::new(index)
    }

    fn grid() -> Result<SquareGrid, GridError> {
        SquareGrid::new(4, 3)
    }

    #[test]
    fn builds_the_same_maze_as_generating_it() -> Result<(), GridError> {
        let built = Maze::builder(grid()?).generator(Coin).seed(9).build();
        let generated = Maze::generate(grid()?, &Coin, Seed::new(9));
        assert_eq!(built, generated);
        Ok(())
    }

    #[test]
    fn the_order_of_the_calls_does_not_matter() -> Result<(), GridError> {
        let first = Maze::builder(grid()?).generator(Coin).seed(9).build();
        let second = Maze::builder(grid()?).seed(9).generator(Coin).build();
        assert_eq!(first, second);
        Ok(())
    }

    #[test]
    fn takes_a_seed_or_a_number() -> Result<(), GridError> {
        let number = Maze::builder(grid()?).generator(Coin).seed(3).build();
        let seed = Maze::builder(grid()?)
            .generator(Coin)
            .seed(Seed::new(3))
            .build();
        assert_eq!(number, seed);
        Ok(())
    }

    #[test]
    fn another_seed_gives_another_maze() -> Result<(), GridError> {
        let first = Maze::builder(grid()?).generator(Coin).seed(1).build();
        let second = Maze::builder(grid()?).generator(Coin).seed(2).build();
        assert_ne!(first, second);
        Ok(())
    }

    #[test]
    fn the_entry_and_the_exit_have_defaults() -> Result<(), GridError> {
        let maze = Maze::builder(grid()?).generator(Chain).seed(1).build();
        assert_eq!(maze.as_ref().map(Maze::entry), Ok(id(0)));
        assert_eq!(maze.as_ref().map(Maze::exit), Ok(id(11)));
        Ok(())
    }

    #[test]
    fn sets_the_entry_and_the_exit() -> Result<(), GridError> {
        let maze = Maze::builder(grid()?)
            .generator(Chain)
            .seed(1)
            .entry(id(5))
            .exit(id(6))
            .build();
        assert_eq!(maze.as_ref().map(Maze::entry), Ok(id(5)));
        assert_eq!(maze.as_ref().map(Maze::exit), Ok(id(6)));
        Ok(())
    }

    #[test]
    fn an_entry_or_an_exit_outside_the_grid_is_an_error() -> Result<(), GridError> {
        let entry = Maze::builder(grid()?)
            .generator(Chain)
            .seed(1)
            .entry(id(12))
            .build();
        let exit = Maze::builder(grid()?)
            .generator(Chain)
            .seed(1)
            .exit(id(12))
            .build();
        assert_eq!(entry, Err(MazeError::OutsideGrid));
        assert_eq!(exit, Err(MazeError::OutsideGrid));
        Ok(())
    }

    #[test]
    fn a_generator_that_breaks_the_rules_is_an_error() -> Result<(), GridError> {
        let maze = Maze::builder(grid()?).generator(Broken).seed(1).build();
        assert_eq!(maze, Err(MazeError::NotNeighbors));
        Ok(())
    }
}
