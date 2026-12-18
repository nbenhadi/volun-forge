use std::collections::BTreeSet;

use volun_core::{CellId, Grid, Maze};

use crate::{Event, Guarantee};

/// The guarantee that a region of the maze does not change.
///
/// It holds when no wall of a cell of the region opens or closes. A wall
/// between a cell of the region and another cell is a wall of the region. It
/// works with any grid.
///
/// ```
/// # use volun_core::{CellId, Maze, SquareGrid};
/// use volun_dynamic::{Event, Guarantee, Protected};
///
/// # let maze = Maze::new(SquareGrid::new(3, 1)?);
/// let (a, b, c) = (CellId::new(0), CellId::new(1), CellId::new(2));
/// let protected = Protected::new([a, b]);
/// assert!(!protected.holds(&maze, &[Event::WallOpened(b, c)]));
/// assert!(protected.holds(&maze, &[]));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Protected {
    cells: BTreeSet<CellId>,
}

impl Protected {
    /// Creates the guarantee for the region made of `cells`.
    #[must_use]
    pub fn new(cells: impl IntoIterator<Item = CellId>) -> Self {
        Self {
            cells: cells.into_iter().collect(),
        }
    }
}

impl<G: Grid> Guarantee<G> for Protected {
    fn holds(&self, _: &Maze<G>, events: &[Event]) -> bool {
        let touches =
            |&(a, b): &(CellId, CellId)| self.cells.contains(&a) || self.cells.contains(&b);
        !events
            .iter()
            .filter_map(Event::cells)
            .any(|cells| touches(&cells))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{id, maze};

    fn region() -> Protected {
        Protected::new([id(0), id(1)])
    }

    #[test]
    fn holds_when_nothing_changes() {
        assert!(region().holds(&maze(), &[]));
    }

    #[test]
    fn holds_when_the_changes_are_outside_the_region() {
        let events = [
            Event::WallOpened(id(8), id(9)),
            Event::WallClosed(id(9), id(10)),
        ];
        assert!(region().holds(&maze(), &events));
    }

    #[test]
    fn does_not_hold_when_a_wall_of_a_cell_of_the_region_changes() {
        assert!(!region().holds(&maze(), &[Event::WallOpened(id(1), id(2))]));
        assert!(!region().holds(&maze(), &[Event::WallClosed(id(6), id(0))]));
    }

    #[test]
    fn does_not_hold_if_one_event_among_many_touches_the_region() {
        let events = [
            Event::WallOpened(id(8), id(9)),
            Event::WallClosed(id(0), id(1)),
        ];
        assert!(!region().holds(&maze(), &events));
    }

    #[test]
    fn an_empty_region_protects_nothing() {
        let nothing = Protected::new([]);
        assert!(nothing.holds(&maze(), &[Event::WallOpened(id(0), id(1))]));
    }
}
