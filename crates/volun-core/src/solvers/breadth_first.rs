use std::collections::VecDeque;

use crate::cell_set::CellSet;
use crate::{CellId, Grid, Maze, Solution, Solver};

use super::{trace, trivial};

/// Breadth first search: it looks at the cells nearest to the start first.
///
/// It finds a path with the fewest steps. The visited cells are the ones it
/// reached, in the order it first reached them, and the search stops as soon as
/// it reaches the destination, which is then the last one. It works with any
/// grid.
///
/// ```
/// use volun_core::{Maze, SquareGrid};
/// use volun_core::solvers::BreadthFirst;
/// use volun_core::generators::DepthFirst;
///
/// let maze = Maze::builder(SquareGrid::new(10, 10)?)
///     .generator(DepthFirst)
///     .seed(1)
///     .build()?;
/// let solution = maze.solve(&BreadthFirst, maze.entry(), maze.exit());
/// assert!(solution.path().is_some());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BreadthFirst;

impl<G: Grid> Solver<G> for BreadthFirst {
    fn solve(&self, maze: &Maze<G>, from: CellId, to: CellId) -> Solution {
        if let Some(solution) = trivial(maze, from, to) {
            return solution;
        }
        let grid = maze.grid();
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
    use crate::testing::{OpenAll, Ring, cells, check_solver_contract, id, reference_maze};
    use crate::{GridError, SquareGrid};

    #[test]
    fn follows_the_contract_of_a_solver() -> Result<(), Box<dyn std::error::Error>> {
        check_solver_contract(&BreadthFirst)
    }

    #[test]
    fn gives_the_reference_search() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        let solution = BreadthFirst.solve(&maze, id(0), id(11));
        assert_eq!(solution.visited(), cells(&[0, 1, 4, 2, 8, 9, 5, 6, 10, 11]));
        assert_eq!(
            solution.path(),
            Some(cells(&[0, 4, 8, 9, 5, 6, 10, 11]).as_slice())
        );
        let near = BreadthFirst.solve(&maze, id(0), id(2));
        assert_eq!(near.visited(), cells(&[0, 1, 4, 2]));
        assert_eq!(near.path(), Some(cells(&[0, 1, 2]).as_slice()));
        Ok(())
    }

    #[test]
    fn stops_when_it_reaches_the_destination() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        let solution = BreadthFirst.solve(&maze, id(0), id(2));
        assert_eq!(solution.visited().last(), Some(&id(2)));
        Ok(())
    }

    #[test]
    fn works_with_a_grid_that_is_not_square() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::initial(Ring(8), &OpenAll)?;
        let solution = BreadthFirst.solve(&maze, id(0), id(5));
        assert_eq!(solution.path().map(<[CellId]>::len), Some(4));
        Ok(())
    }

    #[test]
    fn maze_solve_runs_the_solver() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        assert_eq!(
            maze.solve(&BreadthFirst, id(0), id(11)),
            BreadthFirst.solve(&maze, id(0), id(11))
        );
        Ok(())
    }

    #[test]
    fn a_cell_is_its_own_path() -> Result<(), GridError> {
        let maze = Maze::new(SquareGrid::new(3, 3)?);
        let solution = BreadthFirst.solve(&maze, id(4), id(4));
        assert_eq!(solution.path(), Some(cells(&[4]).as_slice()));
        assert_eq!(solution.visited(), cells(&[4]));
        Ok(())
    }
}
