use volun_core::{CellId, Step};

/// A change that happened in a dynamic maze.
///
/// The two cells are neighbors, and their order is the order of the change.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Event {
    /// The wall between the two cells opened, so there is a passage.
    WallOpened(CellId, CellId),
    /// The wall between the two cells closed, so there is no passage.
    WallClosed(CellId, CellId),
}

impl Event {
    pub(crate) const fn from_step(step: Step) -> Option<Self> {
        match step {
            Step::Open(a, b) => Some(Self::WallOpened(a, b)),
            Step::Close(a, b) => Some(Self::WallClosed(a, b)),
            _ => None,
        }
    }

    pub(crate) const fn cells(&self) -> (CellId, CellId) {
        match *self {
            Self::WallOpened(a, b) | Self::WallClosed(a, b) => (a, b),
        }
    }
}
