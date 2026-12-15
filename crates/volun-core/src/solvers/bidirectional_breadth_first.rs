use crate::cell_set::CellSet;
use crate::{CellId, Grid, Maze, Solution, Solver};

use super::trace;

/// Bidirectional breadth first search: two searches, one from the start and one
/// from the end, that go on until they meet.
///
/// Each time it takes the search with the smaller border and goes over a whole
/// layer of it, and the start goes first when they are the same. When the layer
/// ends with a cell that the other search has reached, it keeps the meeting
/// cell that makes the shortest path. So the path has the fewest steps, as
/// with [`Bfs`](crate::Bfs), and it looks at fewer cells when the path is
/// short compared with the size of the maze.
///
/// The visited cells are the ones either search reached, in the order they
/// were first reached, starting with the start and the end. It works with any
/// grid.
///
/// ```
/// use volun_core::{BidirectionalBfs, DepthFirst, Maze, SquareGrid};
///
/// let maze = Maze::builder(SquareGrid::new(10, 10)?)
///     .generator(DepthFirst)
///     .seed(1)
///     .build()?;
/// let solution = maze.solve(&BidirectionalBfs, maze.entry(), maze.exit());
/// assert!(solution.path().is_some());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BidirectionalBfs;

#[derive(Debug)]
struct Side {
    seen: CellSet,
    parents: Vec<Option<CellId>>,
    distance: Vec<u32>,
    border: Vec<CellId>,
}

impl Side {
    fn new(cells: usize, start: CellId) -> Self {
        let mut seen = CellSet::new(cells);
        seen.insert(start);
        Self {
            seen,
            parents: vec![None; cells],
            distance: vec![0; cells],
            border: vec![start],
        }
    }
}

fn go_over_layer<G: Grid>(
    maze: &Maze<G>,
    mine: &mut Side,
    theirs: &Side,
    reached: &mut CellSet,
    visited: &mut Vec<CellId>,
) -> Option<CellId> {
    let mut next = Vec::new();
    let mut best: Option<(u32, CellId)> = None;
    for cell in std::mem::take(&mut mine.border) {
        for neighbor in maze.passages(cell) {
            if !mine.seen.insert(neighbor) {
                continue;
            }
            mine.parents[neighbor.index()] = Some(cell);
            mine.distance[neighbor.index()] = mine.distance[cell.index()] + 1;
            if reached.insert(neighbor) {
                visited.push(neighbor);
            }
            next.push(neighbor);
            if theirs.seen.contains(neighbor) {
                let total = mine.distance[neighbor.index()] + theirs.distance[neighbor.index()];
                if best.is_none_or(|(least, _)| total < least) {
                    best = Some((total, neighbor));
                }
            }
        }
    }
    mine.border = next;
    best.map(|(_, cell)| cell)
}

impl<G: Grid> Solver<G> for BidirectionalBfs {
    fn solve(&self, maze: &Maze<G>, from: CellId, to: CellId) -> Solution {
        let grid = maze.grid();
        if !grid.contains(from) || !grid.contains(to) {
            return Solution::new(Vec::new(), None);
        }
        if from == to {
            return Solution::new(vec![from], Some(vec![from]));
        }
        let cells = grid.cell_count();
        let mut reached = CellSet::new(cells);
        reached.insert(from);
        reached.insert(to);
        let mut visited = vec![from, to];
        let mut sides = [Side::new(cells, from), Side::new(cells, to)];
        let mut meeting = None;
        while meeting.is_none() {
            let [start, end] = &mut sides;
            if start.border.is_empty() || end.border.is_empty() {
                break;
            }
            let (mine, theirs) = if start.border.len() <= end.border.len() {
                (start, end)
            } else {
                (end, start)
            };
            meeting = go_over_layer(maze, mine, theirs, &mut reached, &mut visited);
        }
        let Some(meeting) = meeting else {
            return Solution::new(visited, None);
        };
        let mut path = trace(&sides[0].parents, meeting);
        let mut back = trace(&sides[1].parents, meeting);
        back.reverse();
        path.extend(back.into_iter().skip(1));
        Solution::new(visited, Some(path))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{OpenAll, Ring, check_solver_contract};
    use crate::{Bfs, DepthFirst, GridError, Seed, SquareGrid};

    fn id(index: u32) -> CellId {
        CellId::new(index)
    }

    fn cells(indexes: &[u32]) -> Vec<CellId> {
        indexes.iter().copied().map(id).collect()
    }

    fn reference_maze() -> Result<Maze<SquareGrid>, Box<dyn std::error::Error>> {
        Ok(Maze::generate(
            SquareGrid::new(4, 3)?,
            &DepthFirst,
            Seed::new(7),
        )?)
    }

    #[test]
    fn follows_the_contract_of_a_solver() -> Result<(), Box<dyn std::error::Error>> {
        check_solver_contract(&BidirectionalBfs)
    }

    #[test]
    fn gives_the_reference_searches() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        let far = BidirectionalBfs.solve(&maze, id(0), id(11));
        assert_eq!(far.visited(), cells(&[0, 11, 1, 4, 7, 10, 2, 8, 9, 5, 6]));
        assert_eq!(
            far.path(),
            Some(cells(&[0, 4, 8, 9, 5, 6, 10, 11]).as_slice())
        );
        let near = BidirectionalBfs.solve(&maze, id(0), id(2));
        assert_eq!(near.visited(), cells(&[0, 2, 1, 4]));
        assert_eq!(near.path(), Some(cells(&[0, 1, 2]).as_slice()));
        let winding = BidirectionalBfs.solve(&maze, id(3), id(8));
        assert_eq!(winding.visited(), cells(&[3, 8, 7, 11, 10, 6, 5, 9]));
        assert_eq!(
            winding.path(),
            Some(cells(&[3, 7, 11, 10, 6, 5, 9, 8]).as_slice())
        );
        Ok(())
    }

    #[test]
    fn looks_at_fewer_cells_than_the_breadth_first_search() -> Result<(), Box<dyn std::error::Error>>
    {
        let maze = Maze::initial(SquareGrid::new(40, 40)?, &OpenAll)?;
        let (from, to) = (id(20 * 40 + 5), id(20 * 40 + 34));
        let two = BidirectionalBfs.solve(&maze, from, to);
        let one = Bfs.solve(&maze, from, to);
        assert_eq!(
            two.path().map(<[CellId]>::len),
            one.path().map(<[CellId]>::len)
        );
        assert_eq!((two.visited().len(), one.visited().len()), (720, 981));
        Ok(())
    }

    #[test]
    fn works_with_a_grid_that_is_not_square() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::initial(Ring(8), &OpenAll)?;
        assert_eq!(
            BidirectionalBfs
                .solve(&maze, id(0), id(5))
                .path()
                .map(<[CellId]>::len),
            Some(4)
        );
        assert_eq!(
            BidirectionalBfs
                .solve(&maze, id(0), id(4))
                .path()
                .map(<[CellId]>::len),
            Some(5)
        );
        Ok(())
    }

    #[test]
    fn a_cell_is_its_own_path() -> Result<(), GridError> {
        let maze = Maze::new(SquareGrid::new(3, 3)?);
        let solution = BidirectionalBfs.solve(&maze, id(4), id(4));
        assert_eq!(solution.path(), Some(cells(&[4]).as_slice()));
        assert_eq!(solution.visited(), cells(&[4]));
        Ok(())
    }

    #[test]
    fn two_cells_that_cannot_meet_only_visit_themselves() -> Result<(), GridError> {
        let maze = Maze::new(SquareGrid::new(3, 3)?);
        let solution = BidirectionalBfs.solve(&maze, id(0), id(8));
        assert_eq!(solution.path(), None);
        assert_eq!(solution.visited(), cells(&[0, 8]));
        Ok(())
    }
}
