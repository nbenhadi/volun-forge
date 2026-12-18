use std::collections::BTreeSet;

use volun_core::{CellId, Grid, Maze};

use crate::{Event, Guarantee};

/// The guarantee that some cells can all reach one another.
///
/// It holds when each of the cells can be reached from the first one through
/// open passages. It does not say anything about the other cells. A cell that
/// is not in the grid is never connected. With no cell it always holds. It
/// works with any grid.
///
/// ```
/// # use volun_core::{CellId, Maze, SquareGrid};
/// use volun_dynamic::{Connected, Guarantee};
///
/// # let mut maze = Maze::new(SquareGrid::new(3, 1)?);
/// let cells = [CellId::new(0), CellId::new(2)];
/// let connected = Connected::new(cells);
/// assert!(!connected.holds(&maze, &[]));
/// maze.open(CellId::new(0), CellId::new(1))?;
/// maze.open(CellId::new(1), CellId::new(2))?;
/// assert!(connected.holds(&maze, &[]));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Connected {
    cells: Vec<CellId>,
}

impl Connected {
    /// Creates the guarantee for `cells`.
    #[must_use]
    pub fn new(cells: impl IntoIterator<Item = CellId>) -> Self {
        let cells: BTreeSet<_> = cells.into_iter().collect();
        Self {
            cells: cells.into_iter().collect(),
        }
    }
}

impl<G: Grid> Guarantee<G> for Connected {
    fn holds(&self, maze: &Maze<G>, _: &[Event]) -> bool {
        let Some(&first) = self.cells.first() else {
            return true;
        };
        let reached: BTreeSet<CellId> = maze.walk(first).collect();
        self.cells.iter().all(|cell| reached.contains(cell))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{id, maze, open_maze};

    fn cells(numbers: &[u32]) -> Connected {
        Connected::new(numbers.iter().map(|&number| id(number)))
    }

    #[test]
    fn holds_when_the_cells_reach_one_another() {
        let joined = open_maze(4, 1, &[(0, 1), (1, 2)]);
        assert!(cells(&[0, 2, 1]).holds(&joined, &[]));
        assert!(!cells(&[0, 1, 2, 3]).holds(&joined, &[]));
    }

    #[test]
    fn does_not_hold_when_a_cell_is_cut_off() {
        let split = open_maze(4, 1, &[(0, 1), (2, 3)]);
        assert!(!cells(&[0, 3]).holds(&split, &[]));
        assert!(cells(&[0, 1]).holds(&split, &[]));
    }

    #[test]
    fn holds_with_no_cell_or_with_one() {
        let split = open_maze(4, 1, &[]);
        assert!(cells(&[]).holds(&split, &[]));
        assert!(cells(&[2]).holds(&split, &[]));
    }

    #[test]
    fn a_cell_outside_the_grid_is_never_connected() {
        assert!(!cells(&[0, 99]).holds(&maze(), &[]));
        assert!(!cells(&[99, 0]).holds(&maze(), &[]));
        assert!(!cells(&[99]).holds(&maze(), &[]));
    }

    #[test]
    fn a_cell_given_twice_is_one_cell() {
        assert_eq!(cells(&[3, 1, 3]), cells(&[1, 3]));
    }
}
