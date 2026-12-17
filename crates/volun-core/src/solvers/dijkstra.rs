use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::cell_set::CellSet;
use crate::{CellId, Grid, Maze, Solution, Solver};

use super::{trace, trivial};

/// The cost of entering a cell.
///
/// The start of a path does not cost anything, and a cost of 0 is allowed. The
/// cost of a cell must be the same every time it is asked, or the path may not
/// be the cheapest. A function from a cell to a number is a cost.
///
/// ```
/// use volun_core::CellId;
/// use volun_core::solvers::CellCost;
///
/// let mud = |cell: CellId| if cell.value() % 2 == 0 { 5 } else { 1 };
/// assert_eq!(mud.cost(CellId::new(2)), 5);
/// ```
pub trait CellCost {
    /// Returns the cost of entering `cell`.
    fn cost(&self, cell: CellId) -> u32;
}

impl<F: Fn(CellId) -> u32> CellCost for F {
    fn cost(&self, cell: CellId) -> u32 {
        self(cell)
    }
}

/// Every cell costs one step.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct UnitCost;

impl CellCost for UnitCost {
    fn cost(&self, _cell: CellId) -> u32 {
        1
    }
}

/// Dijkstra's algorithm: it looks first at the cell that costs the least to
/// reach.
///
/// It finds the path with the lowest total cost, where each cell it enters
/// adds its [`CellCost`]. With [`UnitCost`] that is a path with the fewest
/// steps. Cells with the same total are taken by the smaller cell first.
///
/// It looks at each cell once. The visited cells are the ones it reached, in
/// the order it first reached them. It works with any grid.
///
/// ```
/// use volun_core::{CellId, Maze, SquareGrid};
/// use volun_core::solvers::Dijkstra;
/// use volun_core::generators::Kruskal;
///
/// let maze = Maze::builder(SquareGrid::new(10, 10)?)
///     .generator(Kruskal)
///     .seed(1)
///     .build()?;
/// let dijkstra = Dijkstra::new(|cell: CellId| 1 + cell.value() % 3);
/// let solution = maze.solve(&dijkstra, maze.entry(), maze.exit());
/// assert!(solution.path().is_some());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Dijkstra<C> {
    costs: C,
}

impl<C> Dijkstra<C> {
    /// Creates the search with the cost of entering each cell.
    #[must_use]
    pub const fn new(costs: C) -> Self {
        Self { costs }
    }
}

impl Dijkstra<UnitCost> {
    /// Creates the search where every cell costs one step.
    #[must_use]
    pub const fn unit() -> Self {
        Self::new(UnitCost)
    }
}

impl<G: Grid, C: CellCost> Solver<G> for Dijkstra<C> {
    fn solve(&self, maze: &Maze<G>, from: CellId, to: CellId) -> Solution {
        if let Some(solution) = trivial(maze, from, to) {
            return solution;
        }
        let cells = maze.grid().cell_count();
        let mut spent = vec![u64::MAX; cells];
        let mut parents = vec![None; cells];
        let mut settled = CellSet::new(cells);
        let mut reached = CellSet::new(cells);
        let mut visited = vec![from];
        let mut open = BinaryHeap::from([Reverse((0_u64, from))]);
        spent[from.index()] = 0;
        reached.insert(from);
        while let Some(Reverse((total, cell))) = open.pop() {
            if !settled.insert(cell) {
                continue;
            }
            if cell == to {
                return Solution::new(visited, Some(trace(&parents, to)));
            }
            for next in maze.passages(cell) {
                let through = total.saturating_add(u64::from(self.costs.cost(next)));
                if through < spent[next.index()] {
                    spent[next.index()] = through;
                    parents[next.index()] = Some(cell);
                    if reached.insert(next) {
                        visited.push(next);
                    }
                    open.push(Reverse((through, next)));
                }
            }
        }
        Solution::new(visited, None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::SquareGrid;
    use crate::testing::{
        OpenAll, Ring, cells, check_solver_contract, id, open_maze, reference_maze,
    };

    const LOOPS: [(u32, u32); 9] = [
        (0, 1),
        (0, 3),
        (1, 2),
        (2, 5),
        (3, 4),
        (4, 5),
        (4, 7),
        (7, 8),
        (5, 8),
    ];

    #[test]
    fn follows_the_contract_of_a_solver() -> Result<(), Box<dyn std::error::Error>> {
        check_solver_contract(&Dijkstra::unit())
    }

    #[test]
    fn gives_the_reference_searches() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        let far = Dijkstra::unit().solve(&maze, id(0), id(11));
        assert_eq!(far.visited(), cells(&[0, 1, 4, 2, 8, 9, 5, 6, 10, 11]));
        assert_eq!(
            far.path(),
            Some(cells(&[0, 4, 8, 9, 5, 6, 10, 11]).as_slice())
        );
        let near = Dijkstra::unit().solve(&maze, id(0), id(2));
        assert_eq!(near.visited(), cells(&[0, 1, 4, 2, 8]));
        assert_eq!(near.path(), Some(cells(&[0, 1, 2]).as_slice()));
        Ok(())
    }

    #[test]
    fn goes_round_a_cell_that_costs_more() -> Result<(), Box<dyn std::error::Error>> {
        let maze = open_maze(3, 3, &LOOPS)?;
        let cost = |cell: CellId| if cell == id(5) { 9 } else { 1 };
        let solution = Dijkstra::new(cost).solve(&maze, id(0), id(8));
        assert_eq!(solution.visited(), cells(&[0, 1, 3, 2, 4, 5, 7, 8]));
        assert_eq!(solution.path(), Some(cells(&[0, 3, 4, 7, 8]).as_slice()));
        let unit = Dijkstra::unit().solve(&maze, id(0), id(8));
        assert_eq!(unit.path(), Some(cells(&[0, 1, 2, 5, 8]).as_slice()));
        Ok(())
    }

    #[test]
    fn takes_more_steps_when_they_cost_less() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::initial(SquareGrid::new(3, 3)?, &OpenAll)?;
        let cost = |cell: CellId| if cell == id(1) { 10 } else { 1 };
        let solution = Dijkstra::new(cost).solve(&maze, id(0), id(2));
        assert_eq!(solution.visited(), cells(&[0, 1, 3, 4, 6, 5, 7, 2, 8]));
        assert_eq!(solution.path(), Some(cells(&[0, 3, 4, 5, 2]).as_slice()));
        Ok(())
    }

    #[test]
    fn a_cell_that_costs_nothing_is_allowed() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::initial(SquareGrid::new(3, 3)?, &OpenAll)?;
        let solution = Dijkstra::new(|_: CellId| 0).solve(&maze, id(0), id(8));
        assert_eq!(solution.visited(), cells(&[0, 1, 3, 2, 4, 5, 6, 7, 8]));
        assert_eq!(solution.path(), Some(cells(&[0, 1, 2, 5, 8]).as_slice()));
        Ok(())
    }

    #[test]
    fn a_total_cost_does_not_overflow() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::initial(SquareGrid::new(4, 1)?, &OpenAll)?;
        let solution = Dijkstra::new(|_: CellId| u32::MAX).solve(&maze, id(0), id(3));
        assert_eq!(solution.path(), Some(cells(&[0, 1, 2, 3]).as_slice()));
        Ok(())
    }

    #[test]
    fn finds_no_path_when_the_cells_are_apart() -> Result<(), Box<dyn std::error::Error>> {
        let maze = open_maze(2, 2, &[(0, 1)])?;
        let solution = Dijkstra::unit().solve(&maze, id(0), id(3));
        assert_eq!(solution.visited(), cells(&[0, 1]));
        assert_eq!(solution.path(), None);
        Ok(())
    }

    #[test]
    fn works_with_a_grid_that_is_not_square() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::initial(Ring(8), &OpenAll)?;
        let solution = Dijkstra::unit().solve(&maze, id(0), id(5));
        assert_eq!(solution.path().map(<[CellId]>::len), Some(4));
        Ok(())
    }

    #[test]
    fn a_cell_is_its_own_path() -> Result<(), Box<dyn std::error::Error>> {
        let maze = open_maze(3, 3, &LOOPS)?;
        let solution = Dijkstra::unit().solve(&maze, id(4), id(4));
        assert_eq!(solution.path(), Some(cells(&[4]).as_slice()));
        assert_eq!(solution.visited(), cells(&[4]));
        Ok(())
    }

    #[test]
    fn a_cell_outside_the_grid_has_no_path() -> Result<(), Box<dyn std::error::Error>> {
        let maze = open_maze(3, 3, &LOOPS)?;
        assert_eq!(Dijkstra::unit().solve(&maze, id(0), id(9)).path(), None);
        assert_eq!(
            Dijkstra::unit().solve(&maze, id(9), id(0)).visited(),
            cells(&[])
        );
        Ok(())
    }

    #[test]
    fn unit_is_a_shortcut_for_the_unit_cost() {
        assert_eq!(Dijkstra::unit(), Dijkstra::new(UnitCost));
        assert_eq!(Dijkstra::unit(), Dijkstra::default());
    }

    #[test]
    fn maze_solve_runs_the_solver() -> Result<(), Box<dyn std::error::Error>> {
        let maze = open_maze(3, 3, &LOOPS)?;
        let solution = maze.solve(&Dijkstra::unit(), id(0), id(8));
        assert_eq!(solution, Dijkstra::unit().solve(&maze, id(0), id(8)));
        Ok(())
    }
}
