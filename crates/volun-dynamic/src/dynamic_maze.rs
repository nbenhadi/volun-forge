use std::fmt;

use volun_core::{Grid, Maze, MazeError, Rng, Seed};

use crate::{Announcement, Event, Every, Mutation, Ticks};

trait CloneMutation<G: Grid>: Mutation<G> {
    fn clone_box(&self) -> Box<dyn CloneMutation<G>>;
}

impl<G: Grid, M: Mutation<G> + Clone + 'static> CloneMutation<G> for M {
    fn clone_box(&self) -> Box<dyn CloneMutation<G>> {
        Box::new(self.clone())
    }
}

struct Rule<G: Grid> {
    every: Every,
    mutation: Box<dyn CloneMutation<G>>,
}

impl<G: Grid> Clone for Rule<G> {
    fn clone(&self) -> Self {
        Self {
            every: self.every,
            mutation: self.mutation.clone_box(),
        }
    }
}

/// A maze that changes as ticks go by.
///
/// It owns a maze and a list of rules. Each rule has a time, an [`Every`], and
/// a [`Mutation`] that it runs when that time is due. [`DynamicMaze::tick`]
/// moves the clock one tick and runs the rules that are due, in the order they
/// were added.
///
/// The same maze, the same seed and the same rules give the same changes at
/// the same tick, on every platform.
///
/// ```
/// # use volun_core::generators::DepthFirst;
/// # use volun_core::{CellId, Maze, MazeError, Rng, Seed, SquareGrid};
/// use volun_dynamic::{DynamicMaze, Event, Every, Ticks};
///
/// # let maze = Maze::generate(SquareGrid::new(4, 4)?, &DepthFirst, Seed::new(1))?;
/// let (a, b) = (CellId::new(0), CellId::new(1));
/// let close = move |maze: &mut Maze<SquareGrid>, _: &mut Rng| {
///     maze.close(a, b)?;
///     Ok::<_, MazeError>(vec![Event::WallClosed(a, b)])
/// };
/// let every = Every::new(Ticks::new(2));
/// let mut dynamic = DynamicMaze::new(maze, Seed::new(7)).with_rule(every, close);
/// assert!(dynamic.tick()?.is_empty());
/// assert_eq!(dynamic.tick()?, [Event::WallClosed(a, b)]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub struct DynamicMaze<G: Grid> {
    maze: Maze<G>,
    rng: Rng,
    now: Ticks,
    rules: Vec<Rule<G>>,
}

impl<G: Grid> DynamicMaze<G> {
    /// Creates a dynamic maze at the tick zero, with no rules.
    #[must_use]
    pub fn new(maze: Maze<G>, seed: Seed) -> Self {
        Self {
            maze,
            rng: Rng::new(seed),
            now: Ticks::default(),
            rules: Vec::new(),
        }
    }

    /// Adds a rule: `mutation` runs each time `every` is due.
    ///
    /// The mutation is cloned when the changes are announced, so it must be
    /// [`Clone`].
    #[must_use]
    pub fn with_rule<M: Mutation<G> + Clone + 'static>(
        mut self,
        every: Every,
        mutation: M,
    ) -> Self {
        self.rules.push(Rule {
            every,
            mutation: Box::new(mutation),
        });
        self
    }

    /// Returns the maze as it is now.
    #[must_use]
    pub const fn maze(&self) -> &Maze<G> {
        &self.maze
    }

    /// Returns the ticks that have gone by.
    #[must_use]
    pub const fn now(&self) -> Ticks {
        self.now
    }

    /// Moves the clock one tick and runs the rules that are due.
    ///
    /// It returns the events of every rule, in the order the rules were added.
    ///
    /// # Errors
    ///
    /// Returns the error of the first mutation that fails. The tick has gone
    /// by, and the rules before it have already changed the maze.
    pub fn tick(&mut self) -> Result<Vec<Event>, MazeError> {
        self.now = self.now.next();
        let mut events = Vec::new();
        for rule in &mut self.rules {
            if rule.every.is_due(self.now) {
                events.extend(rule.mutation.mutate(&mut self.maze, &mut self.rng)?);
            }
        }
        Ok(events)
    }
}

impl<G: Grid + Clone> DynamicMaze<G> {
    /// Tells what will change in the next `ticks` ticks, without changing the
    /// maze.
    ///
    /// The changes are made on a copy of the maze, of the rules and of the
    /// random numbers, so the announced changes are the ones that happen when
    /// the ticks go by, in the same order. It costs as much as the ticks it
    /// looks at.
    ///
    /// ```
    /// # use volun_core::{CellId, Maze, Seed, SquareGrid};
    /// use volun_dynamic::{Doors, DynamicMaze, Every, Ticks};
    ///
    /// # let maze = Maze::new(SquareGrid::new(2, 1)?);
    /// let doors = Doors::new([(CellId::new(0), CellId::new(1))]);
    /// let every = Every::new(Ticks::new(3));
    /// let dynamic = DynamicMaze::new(maze, Seed::new(1)).with_rule(every, doors);
    /// let announced = dynamic.announce(Ticks::new(3))?;
    /// assert_eq!(announced[0].at(), Ticks::new(3));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns the error of the first mutation that fails in those ticks.
    pub fn announce(&self, ticks: Ticks) -> Result<Vec<Announcement>, MazeError> {
        let mut copy = self.clone();
        let mut announced = Vec::new();
        for _ in 0..ticks.value() {
            let at = copy.now.next();
            announced.extend(
                copy.tick()?
                    .into_iter()
                    .map(|event| Announcement::new(at, event)),
            );
        }
        Ok(announced)
    }
}

impl<G: Grid + Clone> Clone for DynamicMaze<G> {
    fn clone(&self) -> Self {
        Self {
            maze: self.maze.clone(),
            rng: self.rng.clone(),
            now: self.now,
            rules: self.rules.clone(),
        }
    }
}

impl<G: Grid + fmt::Debug> fmt::Debug for DynamicMaze<G> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("DynamicMaze")
            .field("maze", &self.maze)
            .field("now", &self.now)
            .field("rules", &self.rules.len())
            .finish_non_exhaustive()
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::any;
    use proptest::test_runner::TestCaseError;
    use proptest::{prop_assert_eq, proptest};
    use volun_core::SquareGrid;

    use super::*;
    use crate::testing::{Failing, Pulse, Wander, id, maze};

    fn run(seed: u64, ticks: u32) -> (DynamicMaze<SquareGrid>, Vec<Event>) {
        let mut dynamic = DynamicMaze::new(maze(), Seed::new(seed))
            .with_rule(Every::new(Ticks::new(1)), Wander)
            .with_rule(Every::new(Ticks::new(3)), Wander);
        let mut events = Vec::new();
        for _ in 0..ticks {
            events.extend(dynamic.tick().expect("a wander is always valid"));
        }
        (dynamic, events)
    }

    #[test]
    fn starts_at_the_tick_zero_with_the_maze_it_was_given() {
        let dynamic = DynamicMaze::new(maze(), Seed::new(1));
        assert_eq!(dynamic.now(), Ticks::new(0));
        assert_eq!(dynamic.maze(), &maze());
    }

    #[test]
    fn each_tick_moves_the_clock_one_tick() {
        let mut dynamic = DynamicMaze::new(maze(), Seed::new(1));
        dynamic.tick().expect("no rules, no errors");
        dynamic.tick().expect("no rules, no errors");
        assert_eq!(dynamic.now(), Ticks::new(2));
    }

    #[test]
    fn without_rules_nothing_changes() {
        let mut dynamic = DynamicMaze::new(maze(), Seed::new(1));
        assert_eq!(dynamic.tick(), Ok(Vec::new()));
        assert_eq!(dynamic.maze(), &maze());
    }

    #[test]
    fn a_rule_runs_every_so_many_ticks() {
        let mut dynamic = DynamicMaze::new(maze(), Seed::new(1))
            .with_rule(Every::new(Ticks::new(3)), Pulse(id(0), id(1)));
        let runs: Vec<usize> = (0..7)
            .map(|_| dynamic.tick().expect("a pulse is always valid").len())
            .collect();
        assert_eq!(runs, [0, 0, 1, 0, 0, 1, 0]);
        assert_eq!(dynamic.tick(), Ok(Vec::new()));
    }

    #[test]
    fn the_rules_run_in_the_order_they_were_added() {
        let mut dynamic = DynamicMaze::new(maze(), Seed::new(1))
            .with_rule(Every::new(Ticks::new(1)), Pulse(id(0), id(1)))
            .with_rule(Every::new(Ticks::new(1)), Pulse(id(2), id(3)));
        assert_eq!(
            dynamic.tick(),
            Ok(vec![
                Event::WallClosed(id(0), id(1)),
                Event::WallClosed(id(2), id(3)),
            ])
        );
    }

    #[test]
    fn a_mutation_that_fails_gives_its_error() {
        let mut dynamic =
            DynamicMaze::new(maze(), Seed::new(1)).with_rule(Every::new(Ticks::new(1)), Failing);
        assert_eq!(dynamic.tick(), Err(MazeError::NotNeighbors));
        assert_eq!(dynamic.now(), Ticks::new(1));
    }

    #[test]
    fn a_closure_can_be_a_rule() {
        let mut dynamic = DynamicMaze::new(maze(), Seed::new(1)).with_rule(
            Every::new(Ticks::new(1)),
            |maze: &mut Maze<SquareGrid>, _: &mut Rng| -> Result<_, MazeError> {
                maze.close(id(0), id(1))?;
                Ok(vec![Event::WallClosed(id(0), id(1))])
            },
        );
        assert_eq!(dynamic.tick(), Ok(vec![Event::WallClosed(id(0), id(1))]));
        assert!(!dynamic.maze().is_open(id(0), id(1)));
    }

    #[test]
    fn the_same_seed_gives_the_same_changes() {
        let (first, first_events) = run(5, 60);
        let (again, again_events) = run(5, 60);
        assert_eq!(first.maze(), again.maze());
        assert_eq!(first_events, again_events);
    }

    #[test]
    fn another_seed_gives_other_changes() {
        assert_ne!(run(5, 60).1, run(6, 60).1);
    }

    #[test]
    fn announces_the_events_of_the_next_ticks_with_their_tick() {
        let dynamic = DynamicMaze::new(maze(), Seed::new(1))
            .with_rule(Every::new(Ticks::new(2)), Pulse(id(0), id(1)));
        let announced = dynamic
            .announce(Ticks::new(5))
            .expect("a pulse is always valid");
        let at: Vec<u64> = announced.iter().map(|one| one.at().value()).collect();
        assert_eq!(at, [2, 4]);
        assert_eq!(announced[0].event(), Event::WallClosed(id(0), id(1)));
    }

    #[test]
    fn announcing_changes_nothing() {
        let dynamic =
            DynamicMaze::new(maze(), Seed::new(1)).with_rule(Every::new(Ticks::new(1)), Wander);
        let before = dynamic.clone();
        dynamic
            .announce(Ticks::new(30))
            .expect("a wander is always valid");
        assert_eq!(dynamic.maze(), before.maze());
        assert_eq!(dynamic.now(), Ticks::new(0));
    }

    #[test]
    fn announces_nothing_for_zero_ticks() {
        let dynamic =
            DynamicMaze::new(maze(), Seed::new(1)).with_rule(Every::new(Ticks::new(1)), Wander);
        assert_eq!(dynamic.announce(Ticks::new(0)), Ok(Vec::new()));
    }

    #[test]
    fn announces_the_error_of_a_mutation_that_fails() {
        let dynamic =
            DynamicMaze::new(maze(), Seed::new(1)).with_rule(Every::new(Ticks::new(3)), Failing);
        assert_eq!(dynamic.announce(Ticks::new(2)), Ok(Vec::new()));
        assert_eq!(
            dynamic.announce(Ticks::new(3)),
            Err(MazeError::NotNeighbors)
        );
    }

    #[test]
    fn announces_in_the_order_of_the_rules() {
        let dynamic = DynamicMaze::new(maze(), Seed::new(1))
            .with_rule(Every::new(Ticks::new(1)), Pulse(id(0), id(1)))
            .with_rule(Every::new(Ticks::new(1)), Pulse(id(2), id(3)));
        let events: Vec<Event> = dynamic
            .announce(Ticks::new(2))
            .expect("a pulse is always valid")
            .iter()
            .map(Announcement::event)
            .collect();
        assert_eq!(
            events,
            [
                Event::WallClosed(id(0), id(1)),
                Event::WallClosed(id(2), id(3)),
                Event::WallClosed(id(0), id(1)),
                Event::WallClosed(id(2), id(3)),
            ]
        );
    }

    #[test]
    fn a_copy_changes_apart_from_the_original() {
        let dynamic =
            DynamicMaze::new(maze(), Seed::new(1)).with_rule(Every::new(Ticks::new(1)), Wander);
        let mut copy = dynamic.clone();
        copy.tick().expect("a wander is always valid");
        assert_eq!(dynamic.now(), Ticks::new(0));
        assert_eq!(copy.now(), Ticks::new(1));
    }

    #[test]
    fn shows_its_clock_and_its_rules_in_debug() {
        let dynamic =
            DynamicMaze::new(maze(), Seed::new(1)).with_rule(Every::new(Ticks::new(1)), Wander);
        let text = format!("{dynamic:?}");
        assert!(text.contains("now: Ticks(0)"));
        assert!(text.contains("rules: 1"));
    }

    proptest! {
        #[test]
        fn the_events_tell_how_the_maze_changed(seed in any::<u64>(), ticks in 0u32..=80) {
            let (dynamic, events) = run(seed, ticks);
            let mut replay = maze();
            for event in events {
                match event {
                    Event::WallOpened(a, b) => replay.open(a, b),
                    Event::WallClosed(a, b) => replay.close(a, b),
                    Event::SectorRotated { .. } => Ok(()),
                }
                .map_err(|error| TestCaseError::fail(error.to_string()))?;
            }
            prop_assert_eq!(&replay, dynamic.maze());
        }

        #[test]
        fn the_announced_changes_are_the_changes_that_happen(seed in any::<u64>(), ticks in 0u64..=60) {
            let mut dynamic = DynamicMaze::new(maze(), Seed::new(seed))
                .with_rule(Every::new(Ticks::new(1)), Wander)
                .with_rule(Every::new(Ticks::new(3)), Wander);
            let announced = dynamic.announce(Ticks::new(ticks)).map_err(|error| TestCaseError::fail(error.to_string()))?;
            let mut happened = Vec::new();
            for _ in 0..ticks {
                let events = dynamic.tick().map_err(|error| TestCaseError::fail(error.to_string()))?;
                happened.extend(events.into_iter().map(|event| (dynamic.now(), event)));
            }
            let announced: Vec<_> = announced.iter().map(|one| (one.at(), one.event())).collect();
            prop_assert_eq!(announced, happened);
        }

        #[test]
        fn the_same_seed_gives_the_same_maze(seed in any::<u64>(), ticks in 0u32..=80) {
            let (first, _) = run(seed, ticks);
            let (again, _) = run(seed, ticks);
            prop_assert_eq!(first.maze(), again.maze());
        }
    }
}
