use crate::CellId;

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
}
