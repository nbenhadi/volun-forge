/// How big the thing that is built from data may be.
///
/// A grid whose size comes from outside, such as a share code or a JSON file,
/// could ask for more memory than a machine has. Everything that is made from
/// that kind of data takes these limits, and the default is safe. Whoever trusts
/// the source can ask for a different limit on purpose.
///
/// ```
/// use volun_core::{Limits, SquareGrid};
///
/// assert!(SquareGrid::new(4096, 4096).is_ok());
/// assert!(SquareGrid::new(5000, 5000).is_err());
///
/// let more = Limits::new().with_max_cells(100_000_000);
/// assert!(SquareGrid::with_limits(5000, 5000, more).is_ok());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Limits {
    max_cells: u32,
}

impl Limits {
    /// The most cells that a grid may have by default: 2 to the power of 24,
    /// which is a grid of 4096 by 4096.
    pub const DEFAULT_MAX_CELLS: u32 = 1 << 24;

    /// Creates the default limits.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            max_cells: Self::DEFAULT_MAX_CELLS,
        }
    }

    /// Changes the most cells that a grid may have. A `CellId` cannot hold more
    /// than `u32::MAX` cells, so a bigger limit makes no difference.
    #[must_use]
    pub const fn with_max_cells(self, max_cells: u32) -> Self {
        Self { max_cells }
    }

    /// Returns the most cells that a grid may have.
    #[must_use]
    pub const fn max_cells(self) -> u32 {
        self.max_cells
    }
}

impl Default for Limits {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_default_is_a_grid_of_4096_by_4096() {
        assert_eq!(Limits::new().max_cells(), 16_777_216);
        assert_eq!(Limits::DEFAULT_MAX_CELLS, 4096 * 4096);
        assert_eq!(Limits::default(), Limits::new());
    }

    #[test]
    fn the_most_cells_can_be_changed() {
        let limits = Limits::new().with_max_cells(100);
        assert_eq!(limits.max_cells(), 100);
        assert_eq!(Limits::new().max_cells(), Limits::DEFAULT_MAX_CELLS);
    }
}
