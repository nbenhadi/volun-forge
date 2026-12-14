use std::collections::VecDeque;

use crate::cell_set::CellSet;
use crate::{CellId, Grid, Maze, Solution, Solver};

use super::trace;

/// Breadth first search: it looks at the cells nearest to the start first.
///
/// It finds a path with the fewest steps. The visited cells are the ones it
/// reached, in the order it first reached them, and the search stops as soon as
/// it reaches the destination, which is then the last one. It works with any
/// grid.
///
/// ```
/// use volun_core::{Bfs, DepthFirst, Maze, SquareGrid};
///
/// let maze = Maze::builder(SquareGrid::new(10, 10)?)
///     .generator(DepthFirst)
///     .seed(1)
///     .build()?;
/// let solution = maze.solve(&Bfs, maze.entry(), maze.exit());
/// assert!(solution.path().is_some());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Bfs;

impl<G: Grid> Solver<G> for Bfs {
    fn solve(&self, maze: &Maze<G>, from: CellId, to: CellId) -> Solution {
        let grid = maze.grid();
        if !grid.contains(from) || !grid.contains(to) {
            return Solution::new(Vec::new(), None);
        }
        if from == to {
            return Solution::new(vec![from], Some(vec![from]));
        }
        let mut seen = CellSet::new(grid.cell_count());
        let mut parents = vec![None; grid.cell_count()];
        let mut visited = vec![from];
        let mut queue = VecDeque::from([from]);
        seen.insert(from);
        while let Some(cell) = queue.pop_front() {
            for next in maze.passages(cell) {
                if seen.insert(next) {
                    parents[next.index()] = Some(cell);
                    visited.push(next);
                    if next == to {
                        return Solution::new(visited, Some(trace(&parents, to)));
                    }
                    queue.push_back(next);
                }
            }
        }
        Solution::new(visited, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{OpenAll, Ring, check_solver_contract};
    use crate::{DepthFirst, GridError, Seed, SquareGrid};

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
        check_solver_contract(&Bfs)
    }

    #[test]
    fn gives_the_reference_search() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        let solution = Bfs.solve(&maze, id(0), id(11));
        assert_eq!(solution.visited(), cells(&[0, 1, 4, 2, 8, 9, 5, 6, 10, 11]));
        assert_eq!(
            solution.path(),
            Some(cells(&[0, 4, 8, 9, 5, 6, 10, 11]).as_slice())
        );
        let near = Bfs.solve(&maze, id(0), id(2));
        assert_eq!(near.visited(), cells(&[0, 1, 4, 2]));
        assert_eq!(near.path(), Some(cells(&[0, 1, 2]).as_slice()));
        Ok(())
    }

    #[test]
    fn stops_when_it_reaches_the_destination() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        let solution = Bfs.solve(&maze, id(0), id(2));
        assert_eq!(solution.visited().last(), Some(&id(2)));
        Ok(())
    }

    #[test]
    fn works_with_a_grid_that_is_not_square() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::initial(Ring(8), &OpenAll)?;
        let solution = Bfs.solve(&maze, id(0), id(5));
        assert_eq!(solution.path().map(<[CellId]>::len), Some(4));
        Ok(())
    }

    #[test]
    fn maze_solve_runs_the_solver() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        assert_eq!(
            maze.solve(&Bfs, id(0), id(11)),
            Bfs.solve(&maze, id(0), id(11))
        );
        Ok(())
    }

    #[test]
    fn a_cell_is_its_own_path() -> Result<(), GridError> {
        let maze = Maze::new(SquareGrid::new(3, 3)?);
        let solution = Bfs.solve(&maze, id(4), id(4));
        assert_eq!(solution.path(), Some(cells(&[4]).as_slice()));
        assert_eq!(solution.visited(), cells(&[4]));
        Ok(())
    }
}
