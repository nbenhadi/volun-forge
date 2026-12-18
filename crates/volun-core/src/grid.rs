use std::collections::VecDeque;

use crate::CellId;
use crate::cell_set::CellSet;

/// The shape of a maze: how many cells it has and which ones touch.
///
/// A grid must keep this contract:
///
/// - Its cells are numbered from 0 to one less than `cell_count`.
/// - The neighbors of a cell are cells of the grid, and a cell is not its own
///   neighbor.
/// - If a cell is a neighbor of another, the other is a neighbor of it.
/// - The order of the neighbors of a cell never changes, and there are at most
///   eight.
///
/// The library does not panic if a grid breaks the contract. A neighbor outside
/// of the grid is left out, and a passage to it is an error. The results are
/// not right, though, and an algorithm may not end on a grid whose neighbors do
/// not go both ways.
///
/// ```
/// use volun_core::{Grid, SquareGrid};
///
/// let grid = SquareGrid::new(3, 2)?;
/// assert_eq!(grid.cell_count(), 6);
/// assert_eq!(grid.edges().count(), 7);
/// assert!(grid.is_connected());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// The example `custom_grid` shows how to write a grid of your own.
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

    /// Returns every cell of the grid, from the first to the last.
    fn cells(&self) -> impl Iterator<Item = CellId> {
        (0..self.cell_count())
            .filter_map(|cell| u32::try_from(cell).ok())
            .map(CellId::new)
    }

    /// Returns whether `cell` is in the grid.
    fn contains(&self, cell: CellId) -> bool {
        cell.index() < self.cell_count()
    }

    /// Returns whether every cell can be reached from every other cell.
    ///
    /// The cells are reached by going from neighbor to neighbor.
    ///
    /// A grid with no cells is connected.
    fn is_connected(&self) -> bool {
        let count = self.cell_count();
        if count == 0 {
            return true;
        }
        // It goes over a grid and not over a maze, so it cannot use `Maze::walk`.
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

    /// Returns every pair of cells that touch, once, with the smaller cell first.
    ///
    /// The pairs go by the first cell and then by the order of its neighbors.
    fn edges(&self) -> impl Iterator<Item = (CellId, CellId)> {
        self.cells().flat_map(move |first| {
            self.neighbors(first)
                .filter(move |other| *other > first)
                .map(move |other| (first, other))
        })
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
    fn gives_every_cell_in_order() -> Result<(), crate::GridError> {
        let cells: Vec<_> = SquareGrid::new(3, 2)?.cells().map(CellId::index).collect();
        assert_eq!(cells, [0, 1, 2, 3, 4, 5]);
        assert_eq!(
            Ring(4).cells().map(CellId::value).collect::<Vec<_>>(),
            [0, 1, 2, 3]
        );
        Ok(())
    }

    #[test]
    fn a_grid_with_no_cells_has_no_cells() {
        assert_eq!(Ring(0).cells().count(), 0);
    }

    #[test]
    fn the_cells_are_as_many_as_the_grid_says() -> Result<(), crate::GridError> {
        assert_eq!(SquareGrid::new(30, 20)?.cells().count(), 600);
        assert_eq!(Islands.cells().count(), Islands.cell_count());
        Ok(())
    }

    #[test]
    fn the_edges_of_a_square_grid_go_by_cell_and_neighbor() -> Result<(), crate::GridError> {
        let edges: Vec<_> = SquareGrid::new(2, 2)?
            .edges()
            .map(|(a, b)| (a.index(), b.index()))
            .collect();
        assert_eq!(edges, [(0, 1), (0, 2), (1, 3), (2, 3)]);
        Ok(())
    }

    #[test]
    fn counts_every_edge_once() -> Result<(), crate::GridError> {
        assert_eq!(SquareGrid::new(3, 2)?.edges().count(), 7);
        assert_eq!(SquareGrid::new(30, 20)?.edges().count(), 30 * 19 + 20 * 29);
        assert_eq!(Ring(5).edges().count(), 5);
        assert_eq!(Islands.edges().count(), 2);
        Ok(())
    }

    #[test]
    fn the_smaller_cell_comes_first() {
        assert!(Ring(7).edges().all(|(a, b)| a < b));
    }

    #[test]
    fn a_grid_with_no_cells_has_no_edges() {
        assert_eq!(Ring(0).edges().count(), 0);
    }

    #[test]
    fn a_grid_with_no_cells_is_connected() {
        assert!(Ring(0).is_connected());
    }
}
