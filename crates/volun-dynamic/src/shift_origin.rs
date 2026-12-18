use volun_core::generators::OriginTree;
use volun_core::{CellId, Grid, Maze, MazeError, Rng};

use crate::{Event, Mutation};

/// A mutation that changes a perfect maze with the steps of Origin Shift.
///
/// The maze is a tree, and the tree has an origin. Each step moves the origin
/// to a neighbor and rewires the tree around it: a passage opens and another
/// closes. The maze is still perfect after every step, so every cell can be
/// reached from every other, and the paths of the maze change a little each
/// time.
///
/// Each time it runs it takes the number of steps it was made with, and it
/// remembers where the origin is for the next run. It needs a perfect maze,
/// and it reads the maze each time, so it takes time in proportion to the
/// number of cells plus the number of steps.
///
/// It reports each passage that opens and each one that closes, in order. It
/// works with any grid.
///
/// ```
/// # use volun_core::generators::OriginShift;
/// # use volun_core::{CellId, Maze, Rng, Seed, SquareGrid};
/// use volun_dynamic::{Mutation, ShiftOrigin};
///
/// # let grid = SquareGrid::new(6, 6)?;
/// # let mut maze = Maze::generate(grid, &OriginShift::default(), Seed::new(1))?;
/// let mut shift = ShiftOrigin::new(CellId::new(0), 5);
/// shift.mutate(&mut maze, &mut Rng::new(Seed::new(2)))?;
/// assert!(maze.is_perfect());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ShiftOrigin {
    origin: CellId,
    steps: u32,
}

impl ShiftOrigin {
    /// Creates the mutation, with the origin at `origin` and `steps` steps in
    /// each run.
    #[must_use]
    pub const fn new(origin: CellId, steps: u32) -> Self {
        Self { origin, steps }
    }

    /// Returns where the origin is now.
    #[must_use]
    pub const fn origin(&self) -> CellId {
        self.origin
    }
}

impl<G: Grid> Mutation<G> for ShiftOrigin {
    fn mutate(&mut self, maze: &mut Maze<G>, rng: &mut Rng) -> Result<Vec<Event>, MazeError> {
        let mut tree = OriginTree::from_maze(maze, self.origin)?;
        let mut events = Vec::new();
        for _ in 0..self.steps {
            let Some(shifted) = tree.shift(maze.grid(), rng) else {
                break;
            };
            for step in shifted.steps() {
                maze.apply(step)?;
                events.extend(Event::from_step(step));
            }
        }
        self.origin = tree.origin();
        Ok(events)
    }
}

#[cfg(test)]
mod tests {
    use proptest::{prop_assert, prop_assert_eq, proptest, strategy::Strategy};
    use volun_core::{Seed, SquareGrid};

    use super::*;
    use crate::testing::{id, maze, open_maze, replay};
    use crate::{DynamicMaze, Every, Ticks};

    fn run(
        maze: &mut Maze<SquareGrid>,
        shift: &mut ShiftOrigin,
        seed: u64,
    ) -> Result<Vec<Event>, MazeError> {
        shift.mutate(maze, &mut Rng::new(Seed::new(seed)))
    }

    #[test]
    fn keeps_the_maze_perfect() {
        let mut shifted = maze();
        let mut shift = ShiftOrigin::new(id(0), 40);
        run(&mut shifted, &mut shift, 1).expect("the maze is perfect");
        assert!(shifted.is_perfect());
        assert_ne!(shifted, maze());
    }

    #[test]
    fn moves_the_origin_and_remembers_it() {
        let mut shifted = maze();
        let mut shift = ShiftOrigin::new(id(0), 1);
        run(&mut shifted, &mut shift, 1).expect("the maze is perfect");
        assert!(matches!(shift.origin().value(), 1 | 6));
    }

    #[test]
    fn without_steps_nothing_changes() {
        let mut shifted = maze();
        let mut shift = ShiftOrigin::new(id(5), 0);
        assert_eq!(run(&mut shifted, &mut shift, 1), Ok(Vec::new()));
        assert_eq!(shifted, maze());
        assert_eq!(shift.origin(), id(5));
    }

    #[test]
    fn a_maze_that_is_not_perfect_is_an_error_and_nothing_changes() {
        let mut shifted = open_maze(3, 1, &[(0, 1)]);
        let mut shift = ShiftOrigin::new(id(0), 5);
        assert_eq!(run(&mut shifted, &mut shift, 1), Err(MazeError::NotPerfect));
        assert_eq!(shifted, open_maze(3, 1, &[(0, 1)]));
    }

    #[test]
    fn an_origin_outside_the_grid_is_an_error() {
        let mut shifted = maze();
        let mut shift = ShiftOrigin::new(id(99), 5);
        assert_eq!(
            run(&mut shifted, &mut shift, 1),
            Err(MazeError::OutsideGrid)
        );
        assert_eq!(shifted, maze());
    }

    #[test]
    fn a_maze_of_one_cell_has_nowhere_to_go() {
        let mut shifted = open_maze(1, 1, &[]);
        let mut shift = ShiftOrigin::new(id(0), 5);
        assert_eq!(run(&mut shifted, &mut shift, 1), Ok(Vec::new()));
        assert_eq!(shift.origin(), id(0));
    }

    #[test]
    fn a_rule_gives_the_same_changes_for_the_same_seed() {
        let play = |seed| {
            let mut dynamic = DynamicMaze::new(maze(), Seed::new(seed))
                .with_rule(Every::new(Ticks::new(2)), ShiftOrigin::new(id(0), 3));
            let events: Vec<_> = (0..20)
                .map(|_| dynamic.tick().expect("the maze is perfect"))
                .collect();
            (dynamic.maze().clone(), events)
        };
        assert_eq!(play(4), play(4));
        assert_ne!(play(4), play(5));
        assert!(play(4).0.is_perfect());
    }

    fn origins() -> impl Strategy<Value = u32> {
        0u32..36
    }

    proptest! {
        #[test]
        fn the_maze_is_perfect_after_every_run(
            origin in origins(), steps in 0u32..=60, seed in proptest::prelude::any::<u64>(),
        ) {
            let mut shifted = maze();
            let mut shift = ShiftOrigin::new(id(origin), steps);
            for run_seed in 0..3 {
                run(&mut shifted, &mut shift, seed.wrapping_add(run_seed)).expect("the maze is perfect");
                prop_assert!(shifted.is_perfect());
            }
        }

        #[test]
        fn the_events_tell_how_the_maze_changed(
            origin in origins(), steps in 0u32..=60, seed in proptest::prelude::any::<u64>(),
        ) {
            let mut shifted = maze();
            let events = run(&mut shifted, &mut ShiftOrigin::new(id(origin), steps), seed)
                .expect("the maze is perfect");
            let mut replayed = maze();
            replay(&mut replayed, &events).expect("the events touch");
            prop_assert_eq!(replayed, shifted);
        }
    }
}
