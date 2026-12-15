/// Identifies a cell inside a grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct CellId(u32);

impl CellId {
    /// Creates the identifier of the cell at `index`.
    #[must_use]
    pub const fn new(index: u32) -> Self {
        Self(index)
    }

    /// Returns the number that the cell was made with.
    #[must_use]
    pub const fn value(self) -> u32 {
        self.0
    }

    /// Returns the position of the cell in a flat vector.
    #[must_use]
    pub const fn index(self) -> usize {
        self.0 as usize
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_number_it_was_made_with() {
        assert_eq!(CellId::new(0).value(), 0);
        assert_eq!(CellId::new(41).value(), 41);
        assert_eq!(CellId::new(u32::MAX).value(), u32::MAX);
    }

    #[test]
    fn the_index_is_the_number_as_a_position() {
        assert_eq!(CellId::new(41).index(), 41);
        assert_eq!(CellId::new(u32::MAX).index(), u32::MAX as usize);
    }

    #[test]
    fn cells_are_ordered_by_their_number() {
        assert!(CellId::new(2) < CellId::new(3));
        assert_eq!(CellId::new(3), CellId::new(3));
    }
}
