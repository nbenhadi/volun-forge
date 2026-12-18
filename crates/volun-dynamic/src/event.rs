use volun_core::{CellId, Step};

use crate::Turn;

/// A change that happened in a dynamic maze.
///
/// The two cells of a wall are neighbors, and their order is the order of the
/// change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Event {
    /// The wall between the two cells opened, so there is a passage.
    WallOpened(CellId, CellId),
    /// The wall between the two cells closed, so there is no passage.
    WallClosed(CellId, CellId),
    /// The sector of `size` by `size` cells with its top left cell at `x`,
    /// `y` turned a quarter. The walls that changed come after it, each in its
    /// own event.
    SectorRotated {
        /// The column of the top left cell of the sector.
        x: u32,
        /// The row of the top left cell of the sector.
        y: u32,
        /// The cells on a side of the sector.
        size: u32,
        /// The direction of the turn.
        turn: Turn,
    },
}

impl Event {
    pub(crate) const fn from_step(step: Step) -> Option<Self> {
        match step {
            Step::Open(a, b) => Some(Self::WallOpened(a, b)),
            Step::Close(a, b) => Some(Self::WallClosed(a, b)),
            _ => None,
        }
    }

    pub(crate) const fn cells(&self) -> Option<(CellId, CellId)> {
        match *self {
            Self::WallOpened(a, b) | Self::WallClosed(a, b) => Some((a, b)),
            Self::SectorRotated { .. } => None,
        }
    }
}
