use crate::grids::outline;
use crate::{CellId, Grid, Point, Segment, Shape};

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

/// A square grid that counts how many times its cells are asked about.
pub(crate) struct Counting {
    grid: crate::SquareGrid,
    asked: std::cell::Cell<u64>,
}

impl Counting {
    pub(crate) fn new(width: u32, height: u32) -> Result<Self, crate::GridError> {
        Ok(Self {
            grid: crate::SquareGrid::new(width, height)?,
            asked: std::cell::Cell::new(0),
        })
    }

    pub(crate) fn asked(&self) -> u64 {
        self.asked.get()
    }
}

impl Grid for Counting {
    fn cell_count(&self) -> usize {
        self.grid.cell_count()
    }

    fn neighbors(&self, cell: CellId) -> impl Iterator<Item = CellId> {
        self.asked.set(self.asked.get() + 1);
        self.grid.neighbors(cell)
    }

    fn contains(&self, cell: CellId) -> bool {
        self.asked.set(self.asked.get() + 1);
        self.grid.contains(cell)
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

/// A grid of three square cells in the shape of an L: 0 and 1 side by side, and 2 under 1.
pub(crate) struct Ell;

impl Grid for Ell {
    fn cell_count(&self) -> usize {
        3
    }

    fn neighbors(&self, cell: CellId) -> impl Iterator<Item = CellId> {
        let neighbors: &[u32] = match cell.index() {
            1 => &[0, 2],
            0 | 2 => &[1],
            _ => &[],
        };
        neighbors.iter().copied().map(CellId::new)
    }
}

impl Shape for Ell {
    fn wall(&self, first: CellId, second: CellId) -> Option<Segment> {
        let pair = (
            first.index().min(second.index()),
            first.index().max(second.index()),
        );
        match pair {
            (0, 1) => Some(Segment::new(Point::new(1.0, 0.0), Point::new(1.0, 1.0))),
            (1, 2) => Some(Segment::new(Point::new(1.0, 1.0), Point::new(2.0, 1.0))),
            _ => None,
        }
    }

    fn border(&self) -> impl Iterator<Item = Segment> {
        outline([
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 2.0),
            (1.0, 2.0),
            (1.0, 1.0),
            (0.0, 1.0),
        ])
    }

    fn center(&self, cell: CellId) -> Option<Point> {
        match cell.index() {
            0 => Some(Point::new(0.5, 0.5)),
            1 => Some(Point::new(1.5, 0.5)),
            2 => Some(Point::new(1.5, 1.5)),
            _ => None,
        }
    }
}
