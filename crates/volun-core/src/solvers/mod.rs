//! The algorithms that solve a maze, all of them behind the trait
//! [`Solver`](crate::Solver).
//!
//! Each one gives the path and the cells it visited, so the search can be
//! shown. Run one with [`Maze::solve`](crate::Maze::solve).

mod a_star;
mod bidirectional_breadth_first;
mod breadth_first;
mod depth_first;
mod dijkstra;
mod flow_field;
mod greedy_best_first;
mod wall_follower;

pub use a_star::{AStar, Heuristic, Manhattan, NoHeuristic};
pub use bidirectional_breadth_first::BidirectionalBreadthFirst;
pub use breadth_first::BreadthFirst;
pub use depth_first::DepthFirst;
pub use dijkstra::{CellCost, Dijkstra, UnitCost};
pub use flow_field::FlowField;
pub use greedy_best_first::GreedyBestFirst;
pub use wall_follower::{Hand, WallFollower};

use crate::{CellId, Grid, Maze, Solution};

/// Follows the parents back from `end` and gives the cells from the start to
/// `end`.
fn trace(parents: &[Option<CellId>], end: CellId) -> Vec<CellId> {
    let mut path = vec![end];
    let mut cell = end;
    while let Some(parent) = parents.get(cell.index()).copied().flatten() {
        path.push(parent);
        cell = parent;
    }
    path.reverse();
    path
}

/// Answers the searches that need no search: a cell that is not in the grid,
/// which has nothing to visit and no path, and a cell to itself, which is its
/// own path.
fn trivial<G: Grid>(maze: &Maze<G>, from: CellId, to: CellId) -> Option<Solution> {
    let grid = maze.grid();
    if !grid.contains(from) || !grid.contains(to) {
        return Some(Solution::new(Vec::new(), None));
    }
    (from == to).then(|| Solution::new(vec![from], Some(vec![from])))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::id;

    #[test]
    fn traces_the_path_from_the_start() {
        let parents = [None, Some(id(0)), Some(id(1)), Some(id(2))];
        assert_eq!(trace(&parents, id(3)), [id(0), id(1), id(2), id(3)]);
    }

    #[test]
    fn a_cell_outside_the_grid_has_nothing_to_visit_and_no_path() -> Result<(), crate::GridError> {
        let maze = Maze::new(crate::SquareGrid::new(2, 2)?);
        for (from, to) in [(9, 0), (0, 9), (9, 9)] {
            let solution = trivial(&maze, id(from), id(to));
            assert_eq!(solution, Some(Solution::new(Vec::new(), None)));
        }
        Ok(())
    }

    #[test]
    fn a_cell_is_its_own_path() -> Result<(), crate::GridError> {
        let maze = Maze::new(crate::SquareGrid::new(2, 2)?);
        let solution = trivial(&maze, id(3), id(3));
        assert_eq!(
            solution,
            Some(Solution::new(vec![id(3)], Some(vec![id(3)])))
        );
        Ok(())
    }

    #[test]
    fn two_different_cells_need_a_search() -> Result<(), crate::GridError> {
        let maze = Maze::new(crate::SquareGrid::new(2, 2)?);
        assert_eq!(trivial(&maze, id(0), id(3)), None);
        Ok(())
    }

    #[test]
    fn the_path_to_the_start_is_the_start() {
        let parents = [None, Some(id(0))];
        assert_eq!(trace(&parents, id(0)), [id(0)]);
    }
}
