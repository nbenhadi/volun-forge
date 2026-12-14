use crate::{CellId, Grid, Maze};

/// What a solver found: the cells it visited, in order, and the path if there
/// is one.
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

    /// Returns the path from the start to the end, both included, or `None`
    /// when there is no path.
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
/// The grid is a parameter of the trait, as it is in [`Generator`](crate::Generator).
/// A solver that works with any grid is written for every `G`, and one that
/// needs the coordinates of a square grid is written for
/// [`SquareGrid`](crate::SquareGrid) alone.
///
/// ```
/// use volun_core::{CellId, Generator, Grid, Maze, Rng, Seed, Solution, Solver, SquareGrid, Step};
///
/// struct Chain;
///
/// impl<G: Grid> Generator<G> for Chain {
///     fn steps(&self, grid: &G, _rng: Rng) -> impl Iterator<Item = Step> {
///         let cells = u32::try_from(grid.cell_count()).unwrap_or(0);
///         (1..cells)
///             .map(|next| Step::Open(CellId::new(next - 1), CellId::new(next)))
///     }
/// }
///
/// /// Right for a corridor, where the visited cells are the path.
/// struct Corridor;
///
/// impl<G: Grid> Solver<G> for Corridor {
///     fn solve(&self, maze: &Maze<G>, from: CellId, to: CellId) -> Solution {
///         let mut visited = Vec::new();
///         for cell in maze.walk(from) {
///             visited.push(cell);
///             if cell == to {
///                 return Solution::new(visited.clone(), Some(visited));
///             }
///         }
///         Solution::new(visited, None)
///     }
/// }
///
/// let maze = Maze::generate(SquareGrid::new(4, 1)?, &Chain, Seed::new(1))?;
/// let solution = maze.solve(&Corridor, CellId::new(0), CellId::new(3));
/// assert_eq!(solution.path().map(<[CellId]>::len), Some(4));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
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

    fn cells(indexes: &[u32]) -> Vec<CellId> {
        indexes.iter().copied().map(CellId::new).collect()
    }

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
