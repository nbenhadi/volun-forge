use crate::{CellId, Grid, Maze};

/// What a solver found: the cells it visited, in order, and the path if there is one.
///
/// ```
/// use volun_core::generators::DepthFirst;
/// use volun_core::solvers::BreadthFirst;
/// use volun_core::{Maze, Seed, SquareGrid};
///
/// let maze = Maze::generate(SquareGrid::new(10, 10)?, &DepthFirst, Seed::new(1))?;
/// let solution = maze.solve(&BreadthFirst, maze.entry(), maze.exit());
/// let path = solution.path().ok_or("a perfect maze has a path")?;
/// assert_eq!(path.last(), Some(&maze.exit()));
/// assert!(solution.visited().len() >= path.len());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Solution {
    visited: Vec<CellId>,
    path: Option<Vec<CellId>>,
}

impl Solution {
    /// Creates a solution from the cells that were visited and the path.
    #[must_use]
    pub const fn new(visited: Vec<CellId>, path: Option<Vec<CellId>>) -> Self {
        Self { visited, path }
    }

    /// Returns the cells the solver visited, in the order it visited them.
    #[must_use]
    pub fn visited(&self) -> &[CellId] {
        &self.visited
    }

    /// Returns the path from the start to the end, both included.
    ///
    /// It is `None` when there is no path.
    #[must_use]
    pub fn path(&self) -> Option<&[CellId]> {
        self.path.as_deref()
    }
}

/// An algorithm that looks for a path between two cells of a maze.
///
/// The solution keeps the cells the solver visited as well as the path, so a
/// caller can show how the search went.
///
/// # Examples
///
/// ```
/// use volun_core::{CellId, Grid, Maze, Solution, Solver, SquareGrid, generators::DepthFirst};
///
/// struct Adjacent;
///
/// impl<G: Grid> Solver<G> for Adjacent {
///     fn solve(&self, maze: &Maze<G>, from: CellId, to: CellId) -> Solution {
///         Solution::new(vec![from], maze.is_open(from, to).then(|| vec![from, to]))
///     }
/// }
///
/// let maze = Maze::builder(SquareGrid::new(2, 1)?).generator(DepthFirst).seed(1).build()?;
/// let solution = maze.solve(&Adjacent, CellId::new(0), CellId::new(1));
/// assert_eq!(solution.path().map(<[CellId]>::len), Some(2));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
///
/// The example solver finds a path only between two cells that touch.
///
/// # Implementing
///
/// The grid is a parameter of the trait, as it is in
/// [`Generator`](crate::Generator). Write the impl for every `G` to work on
/// any grid, or for [`SquareGrid`](crate::SquareGrid) alone when the solver
/// needs its coordinates.
///
/// The solution must depend only on the maze and on the two cells, so the same
/// maze gives the same visited cells and the same path on every platform.
pub trait Solver<G: Grid> {
    /// Looks for a path from `from` to `to`.
    ///
    /// The path has no value when the cells are not joined, or when one of
    /// them is not in the grid.
    fn solve(&self, maze: &Maze<G>, from: CellId, to: CellId) -> Solution;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::cells;

    #[test]
    fn keeps_the_visited_cells_and_the_path() {
        let solution = Solution::new(cells(&[0, 1, 4]), Some(cells(&[0, 1])));
        assert_eq!(solution.visited(), cells(&[0, 1, 4]));
        assert_eq!(solution.path(), Some(cells(&[0, 1]).as_slice()));
    }

    #[test]
    fn a_solution_can_have_no_path() {
        let solution = Solution::new(cells(&[0]), None);
        assert_eq!(solution.visited(), cells(&[0]));
        assert_eq!(solution.path(), None);
    }
}
