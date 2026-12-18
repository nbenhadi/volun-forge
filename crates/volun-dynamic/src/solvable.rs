use volun_core::{Grid, Maze};

use crate::{Event, Guarantee};

/// The guarantee that the entry and the exit of the maze are joined by a path.
///
/// It holds when the exit can be reached from the entry through open
/// passages. It works with any grid.
///
/// ```
/// # use volun_core::{CellId, Maze, SquareGrid};
/// use volun_dynamic::{Guarantee, Solvable};
///
/// # let mut maze = Maze::new(SquareGrid::new(3, 1)?);
/// # maze.open(CellId::new(0), CellId::new(1))?;
/// assert!(!Solvable.holds(&maze, &[]));
/// maze.open(CellId::new(1), CellId::new(2))?;
/// assert!(Solvable.holds(&maze, &[]));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Solvable;

impl<G: Grid> Guarantee<G> for Solvable {
    fn holds(&self, maze: &Maze<G>, _: &[Event]) -> bool {
        maze.walk(maze.entry()).any(|cell| cell == maze.exit())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{maze, open_maze};

    #[test]
    fn holds_in_a_perfect_maze() {
        assert!(Solvable.holds(&maze(), &[]));
    }

    #[test]
    fn holds_when_a_path_joins_the_entry_and_the_exit() {
        assert!(Solvable.holds(&open_maze(3, 1, &[(0, 1), (1, 2)]), &[]));
    }

    #[test]
    fn does_not_hold_when_the_exit_cannot_be_reached() {
        assert!(!Solvable.holds(&open_maze(3, 1, &[(0, 1)]), &[]));
        assert!(!Solvable.holds(&open_maze(3, 1, &[]), &[]));
    }

    #[test]
    fn holds_in_a_maze_of_one_cell() {
        assert!(Solvable.holds(&open_maze(1, 1, &[]), &[]));
    }
}
