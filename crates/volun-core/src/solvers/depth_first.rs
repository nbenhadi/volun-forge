use crate::cell_set::CellSet;
use crate::{CellId, Grid, Maze, Solution, Solver};

use super::trivial;

/// Depth first search: it goes on along a passage until it is stuck.
///
/// Then it goes back to the last cell that had another way.
///
/// It finds a path, but not always the one with the fewest steps. It takes the
/// passages in the order the grid lists them. The visited cells are the ones it
/// reached, in the order it first reached them, and the search stops as soon as
/// it reaches the destination, which is then the last one. It works with any
/// grid.
///
/// It visits each cell once, and it does not use recursion, so a long path does
/// not overflow the stack.
///
/// ```
/// use volun_core::{Maze, SquareGrid};
/// use volun_core::solvers::DepthFirst;
/// use volun_core::generators::Kruskal;
///
/// let maze = Maze::builder(SquareGrid::new(10, 10)?)
///     .generator(Kruskal)
///     .seed(1)
///     .build()?;
/// let solution = maze.solve(&DepthFirst, maze.entry(), maze.exit());
/// assert!(solution.path().is_some());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DepthFirst;

impl<G: Grid> Solver<G> for DepthFirst {
    fn solve(&self, maze: &Maze<G>, from: CellId, to: CellId) -> Solution {
        if let Some(solution) = trivial(maze, from, to) {
            return solution;
        }
        let mut search = Search::start(maze, from);
        while let Some(cell) = search.advance(maze) {
            if cell == to {
                let path = search.path();
                return Solution::new(search.visited, Some(path));
            }
        }
        Solution::new(search.visited, None)
    }
}

struct Search {
    seen: CellSet,
    visited: Vec<CellId>,
    stack: Vec<(CellId, std::vec::IntoIter<CellId>)>,
}

impl Search {
    fn start<G: Grid>(maze: &Maze<G>, from: CellId) -> Self {
        let mut seen = CellSet::new(maze.grid().cell_count());
        seen.insert(from);
        Self {
            seen,
            visited: vec![from],
            stack: vec![(from, ways(maze, from))],
        }
    }

    fn advance<G: Grid>(&mut self, maze: &Maze<G>) -> Option<CellId> {
        loop {
            let (_, ways_on) = self.stack.last_mut()?;
            if let Some(next) = ways_on.find(|next| self.seen.insert(*next)) {
                self.visited.push(next);
                self.stack.push((next, ways(maze, next)));
                return Some(next);
            }
            self.stack.pop();
        }
    }

    fn path(&self) -> Vec<CellId> {
        self.stack.iter().map(|(cell, _)| *cell).collect()
    }
}

fn ways<G: Grid>(maze: &Maze<G>, cell: CellId) -> std::vec::IntoIter<CellId> {
    maze.passages(cell).collect::<Vec<_>>().into_iter()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solvers::BreadthFirst;
    use crate::testing::{OpenAll, Ring, cells, check_path_contract, id, reference_maze};
    use crate::{GridError, SquareGrid};

    #[test]
    fn follows_the_contract_of_a_solver() -> Result<(), Box<dyn std::error::Error>> {
        check_path_contract(&DepthFirst)
    }

    #[test]
    fn gives_the_reference_search() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        let solution = DepthFirst.solve(&maze, id(0), id(11));
        assert_eq!(solution.visited(), cells(&[0, 1, 2, 4, 8, 9, 5, 6, 10, 11]));
        assert_eq!(
            solution.path(),
            Some(cells(&[0, 4, 8, 9, 5, 6, 10, 11]).as_slice())
        );
        let near = DepthFirst.solve(&maze, id(0), id(2));
        assert_eq!(near.visited(), cells(&[0, 1, 2]));
        assert_eq!(near.path(), Some(cells(&[0, 1, 2]).as_slice()));
        Ok(())
    }

    #[test]
    fn does_not_look_for_the_shortest_path() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::initial(SquareGrid::new(3, 3)?, &OpenAll)?;
        let solution = DepthFirst.solve(&maze, id(0), id(3));
        assert_eq!(
            solution.path(),
            Some(cells(&[0, 1, 2, 5, 8, 7, 4, 3]).as_slice())
        );
        let shortest = BreadthFirst.solve(&maze, id(0), id(3));
        assert_eq!(shortest.path().map(<[CellId]>::len), Some(2));
        Ok(())
    }

    #[test]
    fn ends_in_a_maze_with_loops() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::initial(SquareGrid::new(2, 2)?, &OpenAll)?;
        let solution = DepthFirst.solve(&maze, id(0), id(3));
        assert_eq!(solution.visited(), cells(&[0, 1, 3]));
        assert_eq!(solution.path(), Some(cells(&[0, 1, 3]).as_slice()));
        Ok(())
    }

    #[test]
    fn finds_no_path_when_the_cells_are_apart() -> Result<(), GridError> {
        let mut maze = Maze::new(SquareGrid::new(2, 2)?);
        assert!(maze.open(id(0), id(1)).is_ok());
        let solution = DepthFirst.solve(&maze, id(0), id(3));
        assert_eq!(solution.visited(), cells(&[0, 1]));
        assert_eq!(solution.path(), None);
        Ok(())
    }

    #[test]
    fn a_long_path_does_not_overflow_the_stack() -> Result<(), Box<dyn std::error::Error>> {
        let cells = 100_000;
        let maze = Maze::initial(SquareGrid::new(1, cells)?, &OpenAll)?;
        let solution = DepthFirst.solve(&maze, id(0), id(cells - 1));
        let steps = usize::try_from(cells)?;
        assert_eq!(solution.path().map(<[CellId]>::len), Some(steps));
        Ok(())
    }

    #[test]
    fn works_with_a_grid_that_is_not_square() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::initial(Ring(8), &OpenAll)?;
        let solution = DepthFirst.solve(&maze, id(0), id(5));
        let path = solution.path().unwrap_or_default();
        assert_eq!((path.first(), path.last()), (Some(&id(0)), Some(&id(5))));
        Ok(())
    }

    #[test]
    fn maze_solve_runs_the_solver() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        assert_eq!(
            maze.solve(&DepthFirst, id(0), id(11)),
            DepthFirst.solve(&maze, id(0), id(11))
        );
        Ok(())
    }

    #[test]
    fn a_cell_is_its_own_path() -> Result<(), GridError> {
        let maze = Maze::new(SquareGrid::new(3, 3)?);
        let solution = DepthFirst.solve(&maze, id(4), id(4));
        assert_eq!(solution.path(), Some(cells(&[4]).as_slice()));
        assert_eq!(solution.visited(), cells(&[4]));
        Ok(())
    }
}
