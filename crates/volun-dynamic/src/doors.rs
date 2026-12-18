use std::collections::BTreeSet;

use volun_core::{CellId, Grid, Maze, MazeError, Rng};

use crate::{Event, Mutation};

/// A mutation that opens and closes chosen walls in a cycle.
///
/// Each time it runs, every chosen wall that is open closes and every one
/// that is closed opens. A wall that starts closed is open after one run,
/// closed after two, and so on. It takes no random number, so the cycle is the
/// same on every platform.
///
/// It reports a [`Event::WallOpened`] or a [`Event::WallClosed`] for each
/// wall, in the order of its cells. It works with any grid.
///
/// ```
/// # use volun_core::{CellId, Maze, Rng, Seed, SquareGrid};
/// use volun_dynamic::{Doors, Event, Mutation};
///
/// # let mut maze = Maze::new(SquareGrid::new(2, 1)?);
/// let (a, b) = (CellId::new(0), CellId::new(1));
/// let mut doors = Doors::new([(a, b)]);
/// let mut rng = Rng::new(Seed::new(1));
/// assert_eq!(doors.mutate(&mut maze, &mut rng)?, [Event::WallOpened(a, b)]);
/// assert_eq!(doors.mutate(&mut maze, &mut rng)?, [Event::WallClosed(a, b)]);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Doors {
    walls: Vec<(CellId, CellId)>,
}

impl Doors {
    /// Creates the cycle of the walls between each pair of cells.
    ///
    /// A pair in the other order, or a pair that is given twice, is the same
    /// wall.
    #[must_use]
    pub fn new(walls: impl IntoIterator<Item = (CellId, CellId)>) -> Self {
        let walls: BTreeSet<_> = walls
            .into_iter()
            .map(|(a, b)| if b < a { (b, a) } else { (a, b) })
            .collect();
        Self {
            walls: walls.into_iter().collect(),
        }
    }

    /// Returns the walls of the cycle, once each, in the order of their cells.
    #[must_use]
    pub fn walls(&self) -> &[(CellId, CellId)] {
        &self.walls
    }
}

impl<G: Grid> Mutation<G> for Doors {
    fn mutate(&mut self, maze: &mut Maze<G>, _: &mut Rng) -> Result<Vec<Event>, MazeError> {
        let touches = |&(a, b): &(CellId, CellId)| maze.grid().neighbors(a).any(|next| next == b);
        if !self.walls.iter().all(touches) {
            return Err(MazeError::NotNeighbors);
        }
        let mut events = Vec::new();
        for &(a, b) in &self.walls {
            if maze.is_open(a, b) {
                maze.close(a, b)?;
                events.push(Event::WallClosed(a, b));
            } else {
                maze.open(a, b)?;
                events.push(Event::WallOpened(a, b));
            }
        }
        Ok(events)
    }
}

#[cfg(test)]
mod tests {
    use proptest::{prop_assert_eq, proptest};
    use volun_core::{Grid, Seed, SquareGrid};

    use super::*;
    use crate::testing::{id, maze, open_maze, passages, replay};
    use crate::{DynamicMaze, Every, Ticks};

    fn run(maze: &mut Maze<SquareGrid>, doors: &mut Doors) -> Result<Vec<Event>, MazeError> {
        doors.mutate(maze, &mut Rng::new(Seed::new(1)))
    }

    #[test]
    fn a_closed_wall_opens_and_then_closes() {
        let mut maze = open_maze(3, 1, &[]);
        let mut doors = Doors::new([(id(0), id(1))]);
        assert_eq!(
            run(&mut maze, &mut doors),
            Ok(vec![Event::WallOpened(id(0), id(1))])
        );
        assert_eq!(passages(&maze), [(0, 1)]);
        assert_eq!(
            run(&mut maze, &mut doors),
            Ok(vec![Event::WallClosed(id(0), id(1))])
        );
        assert_eq!(passages(&maze), []);
    }

    #[test]
    fn an_open_wall_closes_and_then_opens() {
        let mut maze = open_maze(3, 1, &[(0, 1)]);
        let mut doors = Doors::new([(id(0), id(1))]);
        assert_eq!(
            run(&mut maze, &mut doors),
            Ok(vec![Event::WallClosed(id(0), id(1))])
        );
        assert_eq!(
            run(&mut maze, &mut doors),
            Ok(vec![Event::WallOpened(id(0), id(1))])
        );
    }

    #[test]
    fn each_wall_follows_its_own_state() {
        let mut maze = open_maze(3, 1, &[(1, 2)]);
        let mut doors = Doors::new([(id(1), id(2)), (id(0), id(1))]);
        assert_eq!(
            run(&mut maze, &mut doors),
            Ok(vec![
                Event::WallOpened(id(0), id(1)),
                Event::WallClosed(id(1), id(2))
            ])
        );
        assert_eq!(passages(&maze), [(0, 1)]);
    }

    #[test]
    fn a_wall_is_the_same_in_either_order_and_when_it_is_given_twice() {
        let doors = Doors::new([(id(1), id(0)), (id(0), id(1)), (id(2), id(1))]);
        assert_eq!(doors.walls(), [(id(0), id(1)), (id(1), id(2))]);
    }

    #[test]
    fn walls_that_do_not_touch_are_an_error_and_nothing_changes() {
        let mut maze = open_maze(3, 1, &[]);
        let mut doors = Doors::new([(id(0), id(1)), (id(0), id(2))]);
        assert_eq!(run(&mut maze, &mut doors), Err(MazeError::NotNeighbors));
        assert_eq!(maze, open_maze(3, 1, &[]));
    }

    #[test]
    fn without_walls_nothing_changes() {
        let mut maze = open_maze(3, 1, &[(0, 1)]);
        assert_eq!(run(&mut maze, &mut Doors::new([])), Ok(Vec::new()));
    }

    #[test]
    fn a_rule_runs_the_cycle_every_so_many_ticks() {
        let doors = Doors::new([(id(0), id(1))]);
        let mut dynamic = DynamicMaze::new(open_maze(3, 1, &[]), Seed::new(1))
            .with_rule(Every::new(Ticks::new(2)), doors);
        let runs: Vec<Vec<Event>> = (0..4)
            .map(|_| dynamic.tick().expect("the wall touches"))
            .collect();
        assert_eq!(
            runs,
            [
                vec![],
                vec![Event::WallOpened(id(0), id(1))],
                vec![],
                vec![Event::WallClosed(id(0), id(1))],
            ]
        );
    }

    proptest! {
        #[test]
        fn two_runs_give_back_the_maze(picks in proptest::collection::vec(0usize..60, 0..12)) {
            let edges: Vec<_> = maze().grid().edges().collect();
            let mut doors = Doors::new(picks.iter().filter_map(|&pick| edges.get(pick).copied()));
            let mut cycled = maze();
            run(&mut cycled, &mut doors).expect("the walls touch");
            run(&mut cycled, &mut doors).expect("the walls touch");
            prop_assert_eq!(cycled, maze());
        }

        #[test]
        fn the_events_tell_how_the_maze_changed(picks in proptest::collection::vec(0usize..60, 0..12)) {
            let edges: Vec<_> = maze().grid().edges().collect();
            let mut doors = Doors::new(picks.iter().filter_map(|&pick| edges.get(pick).copied()));
            let mut cycled = maze();
            let events = run(&mut cycled, &mut doors).expect("the walls touch");
            let mut replayed = maze();
            replay(&mut replayed, &events).expect("the events touch");
            prop_assert_eq!(replayed, cycled);
        }
    }
}
