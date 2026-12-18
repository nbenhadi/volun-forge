use crate::{CellId, Generator, Grid, Maze, MazeError, Percent, Rng, Seed, Target};

const BRAID_SALT: u64 = 0x9e37_79b9_7f4a_7c15;
const ATTEMPT_STEP: u64 = 0xbf58_476d_1ce4_e5b9;

/// Stands for a choice that the builder has not received yet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotSet;

/// Makes a maze step by step. It is made with [`Maze::builder`].
///
/// The generator and the seed are required. The builder only has `build` once
/// it has both, and the compiler says so if one is missing.
///
/// # Examples
///
/// ```
/// use volun_core::generators::DepthFirst;
/// use volun_core::{CellId, Maze, SquareGrid};
///
/// let maze = Maze::builder(SquareGrid::new(40, 30)?)
///     .generator(DepthFirst)
///     .seed(42)
///     .build()?;
/// assert_eq!(maze.exit(), CellId::new(40 * 30 - 1));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// Without the seed, it does not compile:
///
/// ```compile_fail
/// use volun_core::generators::DepthFirst;
/// use volun_core::{Maze, SquareGrid};
///
/// # fn main() -> Result<(), volun_core::GridError> {
/// Maze::builder(SquareGrid::new(3, 3)?).generator(DepthFirst).build();
/// # Ok(())
/// # }
/// ```
#[derive(Debug, Clone)]
pub struct MazeBuilder<G: Grid, A, S> {
    grid: G,
    generator: A,
    seed: S,
    entry: Option<CellId>,
    exit: Option<CellId>,
    braid: Option<Percent>,
    target: Target,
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
            braid: None,
            target: Target::new(),
        }
    }
}

impl<G: Grid, A, S> MazeBuilder<G, A, S> {
    /// Sets the algorithm that carves the maze.
    #[must_use]
    pub fn generator<N: Generator<G>>(self, generator: N) -> MazeBuilder<G, N, S> {
        MazeBuilder {
            grid: self.grid,
            generator,
            seed: self.seed,
            entry: self.entry,
            exit: self.exit,
            braid: self.braid,
            target: self.target,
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
            braid: self.braid,
            target: self.target,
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

    /// Turns a share of the dead ends into loops once the maze is made.
    ///
    /// See [`Maze::braid`](crate::Maze::braid).
    ///
    /// It has its own generator, made from the seed, so it does not change the
    /// maze that the generator makes.
    #[must_use]
    pub fn braid(mut self, percent: Percent) -> Self {
        self.braid = Some(percent);
        self
    }

    /// Asks for a maze that meets the target.
    ///
    /// [`build`](MazeBuilder::build) makes mazes with other seeds until one
    /// meets it. The target is checked on the maze at the end, with its braid,
    /// entry and exit.
    ///
    /// ```
    /// use volun_core::generators::DepthFirst;
    /// use volun_core::{Maze, SquareGrid, Target};
    ///
    /// let maze = Maze::builder(SquareGrid::new(30, 30)?)
    ///     .generator(DepthFirst)
    ///     .seed(1)
    ///     .target(Target::new().with_solution_length(200..=250))
    ///     .build()?;
    /// let steps = maze.metrics().solution_length().unwrap_or(0);
    /// assert!((200..=250).contains(&steps));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn target(mut self, target: Target) -> Self {
        self.target = target;
        self
    }
}

impl<G: Grid, A: Generator<G>> MazeBuilder<G, A, Seed> {
    /// Makes the maze.
    ///
    /// With a [`Target`], it makes mazes with other seeds, one after the
    /// other, and gives the first that meets it. The first maze is the one of
    /// the seed, so a maze that meets the target at once is the same as
    /// without it.
    ///
    /// # Errors
    ///
    /// Returns [`MazeError::OutsideGrid`] when the entry or the exit is not in
    /// the grid, [`MazeError::NotNeighbors`] when the generator gives a step
    /// between cells that do not touch, and [`MazeError::TargetNotMet`] when
    /// no maze meets the target in its attempts.
    pub fn build(self) -> Result<Maze<G>, MazeError> {
        self.check_cells()?;
        let finish = Finish {
            entry: self.entry,
            exit: self.exit,
            braid: self.braid,
        };
        let mut grid = self.grid;
        for attempt in 0..self.target.attempts().max(1) {
            let seed = attempt_seed(self.seed, attempt);
            let maze = Maze::generate(grid, &self.generator, seed)?;
            let maze = finish.apply(maze, seed)?;
            if self.target.is_met_by(&maze) {
                return Ok(maze);
            }
            grid = maze.into_grid();
        }
        Err(MazeError::TargetNotMet)
    }

    fn check_cells(&self) -> Result<(), MazeError> {
        let outside = [self.entry, self.exit]
            .into_iter()
            .flatten()
            .any(|cell| !self.grid.contains(cell));
        if outside {
            return Err(MazeError::OutsideGrid);
        }
        Ok(())
    }
}

struct Finish {
    entry: Option<CellId>,
    exit: Option<CellId>,
    braid: Option<Percent>,
}

impl Finish {
    fn apply<G: Grid>(&self, mut maze: Maze<G>, seed: Seed) -> Result<Maze<G>, MazeError> {
        if let Some(percent) = self.braid {
            maze.braid(percent, Seed::new(seed.value() ^ BRAID_SALT))?;
        }
        if let Some(entry) = self.entry {
            maze.set_entry(entry)?;
        }
        if let Some(exit) = self.exit {
            maze.set_exit(exit)?;
        }
        Ok(maze)
    }
}

fn attempt_seed(seed: Seed, attempt: u32) -> Seed {
    if attempt == 0 {
        return seed;
    }
    let spread = ATTEMPT_STEP.wrapping_mul(u64::from(attempt));
    let mut rng = Rng::new(Seed::new(seed.value().wrapping_add(spread)));
    Seed::new(rng.next_u64())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generators::{DepthFirst, Wilson};
    use crate::testing::{Broken, Chain, Coin, DeadEnds, id};
    use crate::{GridError, SquareGrid};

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
    fn a_braid_leaves_no_dead_ends_and_keeps_the_maze_connected()
    -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::builder(SquareGrid::new(10, 10)?)
            .generator(Wilson)
            .seed(4)
            .braid(Percent::ALL)
            .build()?;
        assert_eq!(DeadEnds::count(&maze), 0);
        assert_eq!(maze.walk(id(0)).count(), 100);
        assert!(!maze.is_perfect());
        Ok(())
    }

    #[test]
    fn no_braid_and_a_braid_of_none_are_the_same() -> Result<(), Box<dyn std::error::Error>> {
        let plain = Maze::builder(SquareGrid::new(10, 10)?)
            .generator(Wilson)
            .seed(4)
            .build();
        let none = Maze::builder(SquareGrid::new(10, 10)?)
            .generator(Wilson)
            .seed(4)
            .braid(Percent::NONE)
            .build();
        assert_eq!(plain, none);
        Ok(())
    }

    #[test]
    fn the_braid_has_its_own_generator_made_from_the_seed() -> Result<(), Box<dyn std::error::Error>>
    {
        let built = Maze::builder(SquareGrid::new(10, 10)?)
            .generator(Wilson)
            .seed(4)
            .braid(Percent::new(60))
            .build()?;
        let mut by_hand = Maze::generate(SquareGrid::new(10, 10)?, &Wilson, Seed::new(4))?;
        by_hand.braid(Percent::new(60), Seed::new(4 ^ BRAID_SALT))?;
        assert_eq!(built, by_hand);
        Ok(())
    }

    #[test]
    fn a_generator_that_breaks_the_rules_is_an_error() -> Result<(), GridError> {
        let maze = Maze::builder(grid()?).generator(Broken).seed(1).build();
        assert_eq!(maze, Err(MazeError::NotNeighbors));
        Ok(())
    }

    fn not_met(result: Result<Maze<SquareGrid>, Box<dyn std::error::Error>>) -> bool {
        result
            .is_err_and(|error| error.downcast_ref::<MazeError>() == Some(&MazeError::TargetNotMet))
    }

    fn long_target() -> Target {
        Target::new().with_solution_length(200..=250)
    }

    fn built(seed: u64, target: Target) -> Result<Maze<SquareGrid>, Box<dyn std::error::Error>> {
        Ok(Maze::builder(SquareGrid::new(30, 30)?)
            .generator(DepthFirst)
            .seed(seed)
            .target(target)
            .build()?)
    }

    #[test]
    fn a_target_with_no_range_changes_nothing() -> Result<(), Box<dyn std::error::Error>> {
        let plain = Maze::builder(SquareGrid::new(30, 30)?)
            .generator(DepthFirst)
            .seed(3)
            .build()?;
        assert_eq!(built(3, Target::new())?, plain);
        Ok(())
    }

    #[test]
    fn makes_other_mazes_until_the_target_is_met() -> Result<(), Box<dyn std::error::Error>> {
        for seed in 0..10 {
            let steps = built(seed, long_target())?.metrics().solution_length();
            assert!(
                steps.is_some_and(|steps| (200..=250).contains(&steps)),
                "seed {seed}: {steps:?}"
            );
        }
        Ok(())
    }

    #[test]
    fn a_maze_that_meets_the_target_at_once_is_the_one_of_the_seed()
    -> Result<(), Box<dyn std::error::Error>> {
        let plain = built(5, Target::new())?;
        let length = plain.metrics().solution_length().unwrap_or(0);
        let target = Target::new().with_solution_length(length..=length);
        assert_eq!(built(5, target)?, plain);
        Ok(())
    }

    #[test]
    fn the_same_seed_and_target_give_the_same_maze() -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(built(8, long_target())?, built(8, long_target())?);
        assert_ne!(built(8, long_target())?, built(9, long_target())?);
        Ok(())
    }

    #[test]
    fn fails_when_the_target_cannot_be_met() {
        let target = Target::new()
            .with_solution_length(100_000..=200_000)
            .with_attempts(20);
        assert!(not_met(built(1, target)));
    }

    #[test]
    fn the_attempts_are_the_most_mazes_that_it_makes() -> Result<(), Box<dyn std::error::Error>> {
        let plain = built(1, Target::new())?;
        let length = plain.metrics().solution_length().unwrap_or(0);
        let apart = Target::new().with_solution_length(0..=length.saturating_sub(1));
        assert!(not_met(built(1, apart.clone().with_attempts(1))));
        assert!(built(1, apart.with_attempts(200)).is_ok());
        Ok(())
    }

    #[test]
    fn it_always_makes_one_maze_even_with_no_attempts() -> Result<(), Box<dyn std::error::Error>> {
        let target = Target::new().with_attempts(0);
        assert_eq!(built(2, target)?, built(2, Target::new())?);
        Ok(())
    }

    #[test]
    fn the_target_is_checked_on_the_maze_with_its_braid_and_exit()
    -> Result<(), Box<dyn std::error::Error>> {
        let grid = SquareGrid::new(30, 30)?;
        let exit = CellId::new(30 * 29);
        let maze = Maze::builder(grid)
            .generator(DepthFirst)
            .seed(4)
            .braid(Percent::new(30))
            .exit(exit)
            .target(Target::new().with_solution_length(40..=60))
            .build()?;
        assert_eq!(maze.exit(), exit);
        let steps = maze.metrics().solution_length();
        assert!(steps.is_some_and(|steps| (40..=60).contains(&steps)));
        Ok(())
    }
}
