use crate::cell_set::CellSet;
use crate::{CellId, Grid, Maze, Solution, Solver, SquareGrid};

use super::{trace, trivial};

/// The hand that stays on the wall.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Hand {
    /// Keeps the left hand on the wall.
    Left,
    /// Keeps the right hand on the wall.
    #[default]
    Right,
}

/// Wall follower: it keeps one hand on a wall and walks along it.
///
/// It starts with the hand on the wall of the border if the cell touches it.
/// In a maze without loops it always finds the path. In a maze with loops it
/// finds the path between two cells of the border, but from a cell inside the
/// hand can end on a wall that goes round a loop, and then there is no path.
///
/// It does not look for the path with the fewest steps, and it takes at most
/// four steps for each cell. The path is the one along which it first reached
/// each cell. The visited cells are the ones it reached, in the order it first
/// reached them, and the search stops as soon as it reaches the destination,
/// which is then the last one. It works with a square grid.
///
/// ```
/// use volun_core::{Maze, SquareGrid};
/// use volun_core::solvers::{Hand, WallFollower};
/// use volun_core::generators::Kruskal;
///
/// let maze = Maze::builder(SquareGrid::new(10, 10)?)
///     .generator(Kruskal)
///     .seed(1)
///     .build()?;
/// let follower = WallFollower::new(Hand::Left);
/// let solution = maze.solve(&follower, maze.entry(), maze.exit());
/// assert!(solution.path().is_some());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct WallFollower {
    hand: Hand,
}

impl WallFollower {
    /// Creates the search with the hand that stays on the wall.
    #[must_use]
    pub const fn new(hand: Hand) -> Self {
        Self { hand }
    }
}

impl Solver<SquareGrid> for WallFollower {
    fn solve(&self, maze: &Maze<SquareGrid>, from: CellId, to: CellId) -> Solution {
        if let Some(solution) = trivial(maze, from, to) {
            return solution;
        }
        let mut walk = Walk::start(maze, from, self.hand);
        while let Some(cell) = walk.step(maze, self.hand) {
            if cell == to {
                let path = trace(&walk.parents, to);
                return Solution::new(walk.visited, Some(path));
            }
        }
        Solution::new(walk.visited, None)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Heading {
    North,
    East,
    South,
    West,
}

const HEADINGS: usize = 4;

impl Heading {
    const ALL: [Self; HEADINGS] = [Self::North, Self::East, Self::South, Self::West];

    const fn right(self) -> Self {
        match self {
            Self::North => Self::East,
            Self::East => Self::South,
            Self::South => Self::West,
            Self::West => Self::North,
        }
    }

    const fn left(self) -> Self {
        match self {
            Self::North => Self::West,
            Self::West => Self::South,
            Self::South => Self::East,
            Self::East => Self::North,
        }
    }

    const fn back(self) -> Self {
        self.right().right()
    }

    fn beyond(self, grid: SquareGrid, cell: CellId) -> Option<CellId> {
        let (x, y) = grid.position(cell)?;
        let (x, y) = match self {
            Self::North => (x, y.checked_sub(1)?),
            Self::East => (x.checked_add(1)?, y),
            Self::South => (x, y.checked_add(1)?),
            Self::West => (x.checked_sub(1)?, y),
        };
        grid.cell(x, y)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Touch {
    Border,
    Wall,
    Passage,
}

impl Hand {
    const fn side(self, heading: Heading) -> Heading {
        match self {
            Self::Right => heading.right(),
            Self::Left => heading.left(),
        }
    }

    fn facing(self, maze: &Maze<SquareGrid>, cell: CellId) -> Heading {
        Heading::ALL
            .into_iter()
            .min_by_key(|heading| touch(maze, cell, self.side(*heading)))
            .unwrap_or(Heading::North)
    }

    const fn order(self, heading: Heading) -> [Heading; HEADINGS] {
        match self {
            Self::Right => [heading.right(), heading, heading.left(), heading.back()],
            Self::Left => [heading.left(), heading, heading.right(), heading.back()],
        }
    }
}

fn touch(maze: &Maze<SquareGrid>, cell: CellId, side: Heading) -> Touch {
    match side.beyond(*maze.grid(), cell) {
        None => Touch::Border,
        Some(next) if maze.is_open(cell, next) => Touch::Passage,
        Some(_) => Touch::Wall,
    }
}

struct Walk {
    cell: CellId,
    heading: Heading,
    states: Vec<bool>,
    seen: CellSet,
    parents: Vec<Option<CellId>>,
    visited: Vec<CellId>,
}

impl Walk {
    fn start(maze: &Maze<SquareGrid>, from: CellId, hand: Hand) -> Self {
        let cells = maze.grid().cell_count();
        let heading = hand.facing(maze, from);
        let mut walk = Self {
            cell: from,
            heading,
            states: vec![false; cells * HEADINGS],
            seen: CellSet::new(cells),
            parents: vec![None; cells],
            visited: vec![from],
        };
        walk.seen.insert(from);
        walk.remember(from, heading);
        walk
    }

    fn step(&mut self, maze: &Maze<SquareGrid>, hand: Hand) -> Option<CellId> {
        let (heading, next) = hand
            .order(self.heading)
            .into_iter()
            .find_map(|heading| Some((heading, self.neighbor(maze, heading)?)))?;
        if !self.remember(next, heading) {
            return None;
        }
        if self.seen.insert(next) {
            self.parents[next.index()] = Some(self.cell);
            self.visited.push(next);
        }
        (self.cell, self.heading) = (next, heading);
        Some(next)
    }

    fn neighbor(&self, maze: &Maze<SquareGrid>, heading: Heading) -> Option<CellId> {
        let next = heading.beyond(*maze.grid(), self.cell)?;
        maze.is_open(self.cell, next).then_some(next)
    }

    fn remember(&mut self, cell: CellId, heading: Heading) -> bool {
        let slot = cell.index() * HEADINGS + heading as usize;
        self.states
            .get_mut(slot)
            .is_some_and(|state| !std::mem::replace(state, true))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{OpenAll, cells, id, open_maze};

    const TREE: [(u32, u32); 8] = [
        (0, 1),
        (1, 2),
        (2, 5),
        (1, 4),
        (4, 3),
        (4, 7),
        (7, 6),
        (7, 8),
    ];
    const RING: [(u32, u32); 11] = [
        (1, 2),
        (2, 6),
        (4, 8),
        (5, 6),
        (6, 7),
        (8, 9),
        (8, 12),
        (9, 10),
        (10, 14),
        (12, 13),
        (13, 14),
    ];
    const ISLAND: [(u32, u32); 9] = [
        (0, 1),
        (1, 2),
        (2, 6),
        (6, 10),
        (10, 9),
        (9, 8),
        (8, 4),
        (4, 0),
        (2, 3),
    ];
    const LOOPS: [(u32, u32); 8] = [
        (0, 1),
        (0, 3),
        (1, 2),
        (2, 5),
        (3, 4),
        (4, 5),
        (4, 7),
        (7, 8),
    ];

    fn walk(hand: Hand, maze: &Maze<SquareGrid>, from: u32, to: u32) -> Solution {
        WallFollower::new(hand).solve(maze, id(from), id(to))
    }

    #[test]
    fn gives_the_reference_walks_of_each_hand() -> Result<(), Box<dyn std::error::Error>> {
        let maze = open_maze(3, 3, &TREE)?;
        let right = walk(Hand::Right, &maze, 0, 8);
        assert_eq!(right.visited(), cells(&[0, 1, 4, 3, 7, 6, 8]));
        assert_eq!(right.path(), Some(cells(&[0, 1, 4, 7, 8]).as_slice()));
        let left = walk(Hand::Left, &maze, 0, 8);
        assert_eq!(left.visited(), cells(&[0, 1, 2, 5, 4, 7, 8]));
        assert_eq!(left.path(), Some(cells(&[0, 1, 4, 7, 8]).as_slice()));
        let back = walk(Hand::Right, &maze, 3, 5);
        assert_eq!(back.visited(), cells(&[3, 4, 7, 6, 8, 1, 2, 5]));
        assert_eq!(back.path(), Some(cells(&[3, 4, 1, 2, 5]).as_slice()));
        Ok(())
    }

    #[test]
    fn the_right_hand_is_the_default() {
        assert_eq!(WallFollower::default(), WallFollower::new(Hand::Right));
    }

    #[test]
    fn starts_with_the_hand_on_the_wall_of_the_border() -> Result<(), Box<dyn std::error::Error>> {
        let maze = open_maze(4, 3, &ISLAND)?;
        let right = walk(Hand::Right, &maze, 0, 3);
        assert_eq!(
            right.path(),
            Some(cells(&[0, 4, 8, 9, 10, 6, 2, 3]).as_slice())
        );
        let left = walk(Hand::Left, &maze, 0, 3);
        assert_eq!(left.path(), Some(cells(&[0, 1, 2, 3]).as_slice()));
        let open = Maze::initial(SquareGrid::new(4, 4)?, &OpenAll)?;
        let right = walk(Hand::Right, &open, 0, 15);
        assert_eq!(
            right.path(),
            Some(cells(&[0, 4, 8, 12, 13, 14, 15]).as_slice())
        );
        let left = walk(Hand::Left, &open, 0, 15);
        assert_eq!(
            left.path(),
            Some(cells(&[0, 1, 2, 3, 7, 11, 15]).as_slice())
        );
        Ok(())
    }

    #[test]
    fn finds_the_path_in_a_maze_with_loops() -> Result<(), Box<dyn std::error::Error>> {
        let maze = open_maze(3, 3, &LOOPS)?;
        let right = walk(Hand::Right, &maze, 0, 8);
        assert_eq!(right.visited(), cells(&[0, 3, 4, 7, 8]));
        assert_eq!(right.path(), Some(cells(&[0, 3, 4, 7, 8]).as_slice()));
        let left = walk(Hand::Left, &maze, 0, 8);
        assert_eq!(left.path(), Some(cells(&[0, 1, 2, 5, 4, 7, 8]).as_slice()));
        Ok(())
    }

    #[test]
    fn ends_when_the_hand_is_on_a_wall_that_goes_round_a_ring()
    -> Result<(), Box<dyn std::error::Error>> {
        let maze = open_maze(4, 4, &RING)?;
        let right = walk(Hand::Right, &maze, 9, 4);
        assert_eq!(right.visited(), cells(&[9, 10, 14, 13, 12, 8]));
        assert_eq!(right.path(), None);
        let left = walk(Hand::Left, &maze, 9, 4);
        assert_eq!(
            left.path(),
            Some(cells(&[9, 10, 14, 13, 12, 8, 4]).as_slice())
        );
        Ok(())
    }

    #[test]
    fn finds_no_path_when_the_cells_are_apart() -> Result<(), Box<dyn std::error::Error>> {
        let maze = open_maze(2, 2, &[(0, 1)])?;
        let solution = walk(Hand::Right, &maze, 0, 3);
        assert_eq!(solution.visited(), cells(&[0, 1]));
        assert_eq!(solution.path(), None);
        Ok(())
    }

    #[test]
    fn a_cell_with_no_passage_goes_nowhere() -> Result<(), Box<dyn std::error::Error>> {
        let maze = open_maze(2, 2, &[])?;
        let solution = walk(Hand::Left, &maze, 0, 3);
        assert_eq!(solution.visited(), cells(&[0]));
        assert_eq!(solution.path(), None);
        Ok(())
    }

    #[test]
    fn a_cell_is_its_own_path() -> Result<(), Box<dyn std::error::Error>> {
        let maze = open_maze(3, 3, &TREE)?;
        let solution = walk(Hand::Right, &maze, 4, 4);
        assert_eq!(solution.path(), Some(cells(&[4]).as_slice()));
        assert_eq!(solution.visited(), cells(&[4]));
        Ok(())
    }

    #[test]
    fn a_cell_outside_the_grid_has_no_path() -> Result<(), Box<dyn std::error::Error>> {
        let maze = open_maze(3, 3, &TREE)?;
        assert_eq!(walk(Hand::Right, &maze, 0, 9).path(), None);
        assert_eq!(walk(Hand::Right, &maze, 9, 0).visited(), cells(&[]));
        Ok(())
    }

    #[test]
    fn maze_solve_runs_the_solver() -> Result<(), Box<dyn std::error::Error>> {
        let maze = open_maze(3, 3, &TREE)?;
        let solution = maze.solve(&WallFollower::default(), id(0), id(8));
        assert_eq!(solution, walk(Hand::Right, &maze, 0, 8));
        Ok(())
    }
}
