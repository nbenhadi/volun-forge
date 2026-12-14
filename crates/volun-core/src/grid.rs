use std::collections::VecDeque;

use crate::CellId;
use crate::cell_set::CellSet;

/// The shape of a maze: how many cells it has and which ones touch.
pub trait Grid {
    /// Returns the number of cells.
    ///
    /// Their identifiers go from 0 to one less than this number.
    fn cell_count(&self) -> usize;

    /// Returns the cells that touch `cell`, in a stable order.
    ///
    /// A cell has at most eight neighbors.
    ///
    /// A cell that is not in the grid has no neighbors.
    fn neighbors(&self, cell: CellId) -> impl Iterator<Item = CellId>;

    /// Returns whether `cell` is in the grid.
    fn contains(&self, cell: CellId) -> bool {
        cell.index() < self.cell_count()
    }

    /// Returns whether every cell can be reached from every other cell by
    /// going from neighbor to neighbor.
    ///
    /// A grid with no cells is connected.
    fn is_connected(&self) -> bool {
        let count = self.cell_count();
        if count == 0 {
            return true;
        }
        let start = CellId::new(0);
        let mut seen = CellSet::new(count);
        seen.insert(start);
        let mut queue = VecDeque::from([start]);
        let mut reached = 1;
        while let Some(cell) = queue.pop_front() {
            for next in self.neighbors(cell) {
                if seen.insert(next) {
                    reached += 1;
                    queue.push_back(next);
                }
            }
        }
        reached == count
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SquareGrid;
    use crate::testing::{Islands, Ring};

    #[test]
    fn a_square_grid_is_connected() {
        assert!(SquareGrid::new(5, 4).is_ok_and(|grid| grid.is_connected()));
        assert!(SquareGrid::new(1, 1).is_ok_and(|grid| grid.is_connected()));
    }

    #[test]
    fn a_ring_is_connected() {
        assert!(Ring(6).is_connected());
    }

    #[test]
    fn two_separate_pairs_are_not_connected() {
        assert!(!Islands.is_connected());
    }

    #[test]
    fn a_grid_with_no_cells_is_connected() {
        assert!(Ring(0).is_connected());
    }
}
