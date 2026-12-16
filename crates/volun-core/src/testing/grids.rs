use crate::{CellId, Grid};

/// A grid in a circle: every cell touches the next one and the previous one.
pub(crate) struct Ring(pub u32);

impl Grid for Ring {
    fn cell_count(&self) -> usize {
        self.0 as usize
    }

    fn neighbors(&self, cell: CellId) -> impl Iterator<Item = CellId> {
        let count = self.0;
        let index = u32::try_from(cell.index()).unwrap_or(u32::MAX);
        let inside = index < count;
        [
            (index + 1) % count.max(1),
            (index + count.max(1) - 1) % count.max(1),
        ]
        .into_iter()
        .filter(move |_| inside)
        .map(CellId::new)
    }
}

/// A grid of two separate pairs of cells: 0 with 1, and 2 with 3.
pub(crate) struct Islands;

impl Grid for Islands {
    fn cell_count(&self) -> usize {
        4
    }

    fn neighbors(&self, cell: CellId) -> impl Iterator<Item = CellId> {
        [(0, 1), (1, 0), (2, 3), (3, 2)]
            .into_iter()
            .filter(move |(from, _)| *from == cell.index())
            .map(|(_, to)| CellId::new(to))
    }
}

/// A grid that breaks the contract: it has the four cells of a chain, and it also gives a neighbor
/// that is not in the grid.
pub(crate) struct Outside;

impl Grid for Outside {
    fn cell_count(&self) -> usize {
        4
    }

    fn neighbors(&self, cell: CellId) -> impl Iterator<Item = CellId> {
        let neighbors: &[u32] = match cell.index() {
            0 => &[1, 9],
            1 => &[0, 2],
            2 => &[1, 3],
            3 => &[2],
            9 => &[0],
            _ => &[],
        };
        neighbors.iter().copied().map(CellId::new)
    }
}

/// A grid in a line: every cell touches the one before and the one after.
pub(crate) struct Line(pub u32);

impl Grid for Line {
    fn cell_count(&self) -> usize {
        self.0 as usize
    }

    fn neighbors(&self, cell: CellId) -> impl Iterator<Item = CellId> {
        let index = cell.value();
        let count = self.0;
        [index.checked_sub(1), index.checked_add(1)]
            .into_iter()
            .flatten()
            .filter(move |next| *next < count && index < count)
            .map(CellId::new)
    }
}
