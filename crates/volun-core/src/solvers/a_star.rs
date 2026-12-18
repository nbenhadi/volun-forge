use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::cell_set::CellSet;
use crate::{CellId, Grid, Maze, Solution, Solver, SquareGrid};

use super::{trace, trivial};

/// A guess of how many steps are left between a cell and the goal.
///
/// A* is only right if the guess never goes over the real distance, and never
/// drops by more than one step from a cell to its neighbor. The Manhattan
/// distance of a square grid does both.
///
/// ```
/// use volun_core::{CellId, SquareGrid, solvers::Heuristic};
///
/// struct OneStep;
///
/// impl Heuristic<SquareGrid> for OneStep {
///     fn estimate(&self, _grid: &SquareGrid, cell: CellId, goal: CellId) -> u32 {
///         u32::from(cell != goal)
///     }
/// }
///
/// let grid = SquareGrid::new(3, 3)?;
/// assert_eq!(OneStep.estimate(&grid, CellId::new(0), CellId::new(8)), 1);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
pub trait Heuristic<G: Grid> {
    /// Returns the guess of the steps from `cell` to `goal`.
    fn estimate(&self, grid: &G, cell: CellId, goal: CellId) -> u32;
}

/// The Manhattan distance between two cells, as if there were no walls.
///
/// It adds up the columns and the rows between them.
///
/// ```
/// use volun_core::solvers::{Heuristic, Manhattan};
/// use volun_core::{SquareGrid, CellId};
///
/// let grid = SquareGrid::new(5, 5)?;
/// let (from, goal) = (CellId::new(0), CellId::new(24));
/// assert_eq!(Manhattan.estimate(&grid, from, goal), 8);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Manhattan;

impl Heuristic<SquareGrid> for Manhattan {
    fn estimate(&self, grid: &SquareGrid, cell: CellId, goal: CellId) -> u32 {
        match (grid.position(cell), grid.position(goal)) {
            (Some((x, y)), Some((goal_x, goal_y))) => x.abs_diff(goal_x) + y.abs_diff(goal_y),
            _ => 0,
        }
    }
}

/// No guess at all.
///
/// A* with it looks at the cells in order of their distance from the start, and
/// it works with any grid.
///
/// ```
/// use volun_core::solvers::{Heuristic, NoHeuristic};
/// use volun_core::{CellId, SquareGrid};
///
/// let grid = SquareGrid::new(5, 5)?;
/// assert_eq!(NoHeuristic.estimate(&grid, CellId::new(0), CellId::new(24)), 0);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct NoHeuristic;

impl<G: Grid> Heuristic<G> for NoHeuristic {
    fn estimate(&self, _grid: &G, _cell: CellId, _goal: CellId) -> u32 {
        0
    }
}

/// The A* search: it looks first at the cell that seems closest to the goal.
///
/// It counts the steps already taken and a guess of the steps left.
///
/// It finds a path with the fewest steps if the heuristic is right. With
/// [`Manhattan`] it looks at fewer cells than with [`NoHeuristic`] when the
/// goal is in the open.
///
/// It keeps the steps already taken apart from the guess. Cells with the same
/// total are taken by the smaller guess first, and then by the cell. The
/// visited cells are the ones it reached, in the order it first reached them.
///
/// ```
/// use volun_core::{Maze, SquareGrid};
/// use volun_core::solvers::AStar;
/// use volun_core::generators::DepthFirst;
///
/// let maze = Maze::builder(SquareGrid::new(10, 10)?)
///     .generator(DepthFirst)
///     .seed(1)
///     .build()?;
/// let solution = maze.solve(&AStar::manhattan(), maze.entry(), maze.exit());
/// assert!(solution.path().is_some());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AStar<H> {
    heuristic: H,
}

impl<H> AStar<H> {
    /// Creates the search with a heuristic.
    #[must_use]
    pub const fn new(heuristic: H) -> Self {
        Self { heuristic }
    }
}

impl AStar<Manhattan> {
    /// Creates the search for a square grid, with the Manhattan distance.
    #[must_use]
    pub const fn manhattan() -> Self {
        Self::new(Manhattan)
    }
}

impl<G: Grid, H: Heuristic<G>> Solver<G> for AStar<H> {
    fn solve(&self, maze: &Maze<G>, from: CellId, to: CellId) -> Solution {
        if let Some(solution) = trivial(maze, from, to) {
            return solution;
        }
        let grid = maze.grid();
        let guess = |cell| self.heuristic.estimate(grid, cell, to);
        let cells = grid.cell_count();
        let mut steps = vec![u32::MAX; cells];
        let mut parents = vec![None; cells];
        let mut settled = CellSet::new(cells);
        let mut reached = CellSet::new(cells);
        let mut visited = vec![from];
        let mut open = BinaryHeap::new();
        steps[from.index()] = 0;
        reached.insert(from);
        open.push(Reverse((guess(from), guess(from), from)));
        while let Some(Reverse((_, _, cell))) = open.pop() {
            if !settled.insert(cell) {
                continue;
            }
            if cell == to {
                return Solution::new(visited, Some(trace(&parents, to)));
            }
            let taken = steps[cell.index()] + 1;
            for next in maze.passages(cell) {
                if taken < steps[next.index()] {
                    steps[next.index()] = taken;
                    parents[next.index()] = Some(cell);
                    if reached.insert(next) {
                        visited.push(next);
                    }
                    let left = guess(next);
                    open.push(Reverse((taken + left, left, next)));
                }
            }
        }
        Solution::new(visited, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::GridError;
    use crate::testing::{OpenAll, Ring, cells, check_solver_contract, id, reference_maze};

    #[test]
    fn follows_the_contract_of_a_solver() -> Result<(), Box<dyn std::error::Error>> {
        check_solver_contract(&AStar::manhattan())?;
        check_solver_contract(&AStar::new(NoHeuristic))
    }

    #[test]
    fn gives_the_reference_searches() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        let astar = AStar::manhattan();
        let far = astar.solve(&maze, id(0), id(11));
        assert_eq!(far.visited(), cells(&[0, 1, 4, 2, 8, 9, 5, 6, 10, 11]));
        assert_eq!(
            far.path(),
            Some(cells(&[0, 4, 8, 9, 5, 6, 10, 11]).as_slice())
        );
        let near = astar.solve(&maze, id(0), id(2));
        assert_eq!(near.visited(), cells(&[0, 1, 4, 2]));
        assert_eq!(near.path(), Some(cells(&[0, 1, 2]).as_slice()));
        let winding = astar.solve(&maze, id(3), id(8));
        assert_eq!(winding.visited(), cells(&[3, 7, 11, 10, 6, 5, 9, 8]));
        assert_eq!(
            winding.path(),
            Some(cells(&[3, 7, 11, 10, 6, 5, 9, 8]).as_slice())
        );
        let without = AStar::new(NoHeuristic).solve(&maze, id(0), id(11));
        assert_eq!(without.visited(), cells(&[0, 1, 4, 2, 8, 9, 5, 6, 10, 11]));
        Ok(())
    }

    #[test]
    fn looks_at_far_fewer_cells_with_the_manhattan_distance()
    -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::initial(SquareGrid::new(40, 40)?, &OpenAll)?;
        let (from, to) = (id(20 * 40 + 5), id(20 * 40 + 34));
        let guided = AStar::manhattan().solve(&maze, from, to);
        let blind = AStar::new(NoHeuristic).solve(&maze, from, to);
        assert_eq!(guided.path().map(<[CellId]>::len), Some(30));
        assert_eq!(blind.path().map(<[CellId]>::len), Some(30));
        assert_eq!((guided.visited().len(), blind.visited().len()), (89, 1020));
        Ok(())
    }

    #[test]
    fn the_manhattan_distance_adds_columns_and_rows() -> Result<(), GridError> {
        let grid = SquareGrid::new(4, 3)?;
        assert_eq!(Manhattan.estimate(&grid, id(0), id(11)), 5);
        assert_eq!(Manhattan.estimate(&grid, id(11), id(0)), 5);
        assert_eq!(Manhattan.estimate(&grid, id(5), id(5)), 0);
        assert_eq!(Manhattan.estimate(&grid, id(1), id(5)), 1);
        Ok(())
    }

    #[test]
    fn a_cell_outside_the_grid_has_no_guess() -> Result<(), GridError> {
        let grid = SquareGrid::new(4, 3)?;
        assert_eq!(Manhattan.estimate(&grid, id(12), id(0)), 0);
        assert_eq!(Manhattan.estimate(&grid, id(0), id(12)), 0);
        Ok(())
    }

    #[test]
    fn without_a_guess_it_works_with_any_grid() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::initial(Ring(8), &OpenAll)?;
        let solution = AStar::new(NoHeuristic).solve(&maze, id(0), id(5));
        assert_eq!(solution.path().map(<[CellId]>::len), Some(4));
        Ok(())
    }

    #[test]
    fn a_cell_is_its_own_path() -> Result<(), GridError> {
        let maze = Maze::new(SquareGrid::new(3, 3)?);
        let solution = AStar::manhattan().solve(&maze, id(4), id(4));
        assert_eq!(solution.path(), Some(cells(&[4]).as_slice()));
        assert_eq!(solution.visited(), cells(&[4]));
        Ok(())
    }

    #[test]
    fn manhattan_is_a_shortcut_for_the_manhattan_heuristic() {
        assert_eq!(AStar::manhattan(), AStar::new(Manhattan));
    }
}
