use volun_core::CellId;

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
