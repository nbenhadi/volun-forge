/// Identifies a cell inside a grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CellId(u32);

impl CellId {
    /// Creates the identifier of the cell at `index`.
    #[must_use]
    pub const fn new(index: u32) -> Self {
        Self(index)
    }

    /// Returns the position of the cell in a flat vector.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}
