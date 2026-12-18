use volun_core::{Grid, Maze, MazeError, Rng};

use crate::{Event, Guarantee, Mutation};

/// A mutation that is undone when it breaks a guarantee.
///
/// It runs the mutation. If the [`Guarantee`] holds for the change, the events
/// are returned. If not, the change is undone, so the maze is as it was, and
/// no event is returned. The mutation has run, so the random numbers it took
/// and what it remembers are not given back.
///
/// ```
/// # use volun_core::{CellId, Maze, Rng, Seed, SquareGrid};
/// use volun_dynamic::{Doors, Guarded, Mutation, Solvable};
///
/// # let mut maze = Maze::new(SquareGrid::new(3, 1)?);
/// # maze.open(CellId::new(0), CellId::new(1))?;
/// # maze.open(CellId::new(1), CellId::new(2))?;
/// let doors = Doors::new([(CellId::new(1), CellId::new(2))]);
/// let mut guarded = Guarded::new(doors, Solvable);
/// let events = guarded.mutate(&mut maze, &mut Rng::new(Seed::new(1)))?;
/// assert!(events.is_empty());
/// assert!(maze.is_open(CellId::new(1), CellId::new(2)));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Guarded<M, A> {
    mutation: M,
    guarantee: A,
}

impl<M, A> Guarded<M, A> {
    /// Creates a mutation that runs `mutation` and keeps `guarantee`.
    #[must_use]
    pub const fn new(mutation: M, guarantee: A) -> Self {
        Self {
            mutation,
            guarantee,
        }
    }
}

impl<G, M, A> Mutation<G> for Guarded<M, A>
where
    G: Grid,
    M: Mutation<G>,
    A: Guarantee<G>,
{
    fn mutate(&mut self, maze: &mut Maze<G>, rng: &mut Rng) -> Result<Vec<Event>, MazeError> {
        let events = self.mutation.mutate(maze, rng)?;
        if self.guarantee.holds(maze, &events) {
            return Ok(events);
        }
        undo(maze, &events)?;
        Ok(Vec::new())
    }
}

fn undo<G: Grid>(maze: &mut Maze<G>, events: &[Event]) -> Result<(), MazeError> {
    for event in events.iter().rev() {
        match *event {
            Event::WallOpened(a, b) => maze.close(a, b)?,
            Event::WallClosed(a, b) => maze.open(a, b)?,
            Event::SectorRotated { .. } => {}
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use proptest::{prop_assert, prop_assert_eq, proptest};
    use volun_core::{Seed, SquareGrid};

    use super::*;
    use crate::testing::{CloseWall, Wander, id, maze, open_maze};
    use crate::{Connected, Doors, DynamicMaze, Every, Protected, Rotation, Solvable, Ticks, Turn};

    fn run<M: Mutation<SquareGrid>>(
        maze: &mut Maze<SquareGrid>,
        mutation: &mut M,
    ) -> Result<Vec<Event>, MazeError> {
        mutation.mutate(maze, &mut Rng::new(Seed::new(1)))
    }

    fn line() -> Maze<SquareGrid> {
        open_maze(3, 1, &[(0, 1), (1, 2)])
    }

    #[test]
    fn lets_a_change_through_when_the_guarantee_holds() {
        let mut maze = open_maze(3, 1, &[(0, 1), (1, 2)]);
        maze.open(id(0), id(1)).expect("the cells touch");
        let mut guarded = Guarded::new(
            Doors::new([(id(0), id(1))]),
            |_: &Maze<SquareGrid>, _: &[Event]| true,
        );
        assert_eq!(
            run(&mut maze, &mut guarded),
            Ok(vec![Event::WallClosed(id(0), id(1))])
        );
        assert!(!maze.is_open(id(0), id(1)));
    }

    #[test]
    fn undoes_a_change_that_breaks_the_guarantee() {
        let mut maze = line();
        let mut guarded = Guarded::new(CloseWall(id(1), id(2)), Solvable);
        assert_eq!(run(&mut maze, &mut guarded), Ok(Vec::new()));
        assert_eq!(maze, line());
    }

    #[test]
    fn undoes_every_wall_of_a_change_that_opens_and_closes() {
        let mut maze = open_maze(3, 1, &[(0, 1)]);
        let mut guarded = Guarded::new(Doors::new([(id(0), id(1)), (id(1), id(2))]), Solvable);
        assert_eq!(run(&mut maze, &mut guarded), Ok(Vec::new()));
        assert_eq!(maze, open_maze(3, 1, &[(0, 1)]));
    }

    #[test]
    fn undoes_in_the_opposite_order_of_the_changes() {
        let mut maze = line();
        let flicker = |maze: &mut Maze<SquareGrid>, _: &mut Rng| -> Result<_, MazeError> {
            maze.close(id(1), id(2))?;
            maze.open(id(1), id(2))?;
            Ok(vec![
                Event::WallClosed(id(1), id(2)),
                Event::WallOpened(id(1), id(2)),
            ])
        };
        let mut guarded = Guarded::new(flicker, |_: &Maze<SquareGrid>, _: &[Event]| false);
        assert_eq!(run(&mut maze, &mut guarded), Ok(Vec::new()));
        assert_eq!(maze, line());
    }

    #[test]
    fn undoes_a_rotation_that_breaks_the_guarantee() {
        let before = open_maze(2, 2, &[(0, 1), (1, 3)]);
        let mut maze = before.clone();
        let rotation = Rotation::new(0, 0, 2, Turn::Clockwise);
        let mut guarded = Guarded::new(rotation, Solvable);
        assert_eq!(run(&mut maze, &mut guarded), Ok(Vec::new()));
        assert_eq!(maze, before);
    }

    #[test]
    fn gives_the_error_of_the_mutation() {
        let mut maze = line();
        let mut guarded = Guarded::new(crate::testing::Failing, Solvable);
        assert_eq!(run(&mut maze, &mut guarded), Err(MazeError::NotNeighbors));
    }

    #[test]
    fn two_guarantees_are_two_wrappers() {
        let mut maze = line();
        let protected = Guarded::new(CloseWall(id(1), id(2)), Protected::new([id(2)]));
        let mut both = Guarded::new(protected, Solvable);
        assert_eq!(run(&mut maze, &mut both), Ok(Vec::new()));
        assert_eq!(maze, line());
    }

    fn play(seed: u64, guarantee_ticks: u32) -> DynamicMaze<SquareGrid> {
        let guarded = Guarded::new(Wander, Solvable);
        let mut dynamic =
            DynamicMaze::new(maze(), Seed::new(seed)).with_rule(Every::new(Ticks::new(1)), guarded);
        for _ in 0..guarantee_ticks {
            dynamic.tick().expect("a wander is always valid");
        }
        dynamic
    }

    #[test]
    fn a_guarded_rule_gives_the_same_changes_for_the_same_seed() {
        assert_eq!(play(3, 200).maze(), play(3, 200).maze());
        assert_ne!(play(3, 200).maze(), play(4, 200).maze());
    }

    proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig::with_cases(32))]

        #[test]
        fn the_maze_stays_solvable_over_thousands_of_ticks(seed in proptest::prelude::any::<u64>()) {
            let mut dynamic = DynamicMaze::new(maze(), Seed::new(seed))
                .with_rule(Every::new(Ticks::new(1)), Guarded::new(Wander, Solvable));
            for _ in 0..2000 {
                dynamic.tick().expect("a wander is always valid");
                prop_assert!(Solvable.holds(dynamic.maze(), &[]));
            }
        }

        #[test]
        fn some_cells_stay_connected_over_thousands_of_ticks(seed in proptest::prelude::any::<u64>()) {
            let connected = Connected::new([id(0), id(17), id(35)]);
            let mut dynamic = DynamicMaze::new(maze(), Seed::new(seed))
                .with_rule(Every::new(Ticks::new(1)), Guarded::new(Wander, Connected::new([id(0), id(17), id(35)])));
            for _ in 0..2000 {
                dynamic.tick().expect("a wander is always valid");
                prop_assert!(connected.holds(dynamic.maze(), &[]));
            }
        }

        #[test]
        fn a_protected_region_never_changes(seed in proptest::prelude::any::<u64>()) {
            let region = [id(0), id(1), id(6), id(7)];
            let mut dynamic = DynamicMaze::new(maze(), Seed::new(seed))
                .with_rule(Every::new(Ticks::new(1)), Guarded::new(Wander, Protected::new(region)));
            for _ in 0..2000 {
                dynamic.tick().expect("a wander is always valid");
            }
            for &cell in &region {
                for next in dynamic.maze().grid().neighbors(cell) {
                    prop_assert_eq!(dynamic.maze().is_open(cell, next), maze().is_open(cell, next));
                }
            }
        }
    }
}
