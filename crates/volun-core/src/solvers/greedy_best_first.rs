use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::cell_set::CellSet;
use crate::{CellId, Grid, Maze, Solution, Solver};

use super::{Heuristic, Manhattan, trace, trivial};

/// Greedy best first search: it always goes on from the cell that seems
/// closest to the goal.
///
/// It uses a [`Heuristic`] to guess the steps left, and it does not count the
/// steps already taken. It finds a path, but not always the one with the
/// fewest steps. With [`Manhattan`] it looks at far fewer cells when the goal
/// is in the open.
///
/// Cells with the same guess are taken by the smaller cell first. The visited
/// cells are the ones it reached, in the order it first reached them. It
/// visits each cell once.
///
/// ```
/// use volun_core::{Maze, SquareGrid};
/// use volun_core::solvers::GreedyBestFirst;
/// use volun_core::generators::Kruskal;
///
/// let maze = Maze::builder(SquareGrid::new(10, 10)?)
///     .generator(Kruskal)
///     .seed(1)
///     .build()?;
/// let greedy = GreedyBestFirst::manhattan();
/// let solution = maze.solve(&greedy, maze.entry(), maze.exit());
/// assert!(solution.path().is_some());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GreedyBestFirst<H> {
    heuristic: H,
}

impl<H> GreedyBestFirst<H> {
    /// Creates the search with a heuristic.
    #[must_use]
    pub const fn new(heuristic: H) -> Self {
        Self { heuristic }
    }
}

impl GreedyBestFirst<Manhattan> {
    /// Creates the search for a square grid, with the Manhattan distance.
    #[must_use]
    pub const fn manhattan() -> Self {
        Self::new(Manhattan)
    }
}

impl<G: Grid, H: Heuristic<G>> Solver<G> for GreedyBestFirst<H> {
    fn solve(&self, maze: &Maze<G>, from: CellId, to: CellId) -> Solution {
        if let Some(solution) = trivial(maze, from, to) {
            return solution;
        }
        let guess = |cell| self.heuristic.estimate(maze.grid(), cell, to);
        let mut search = Search::start(maze.grid().cell_count(), from, guess(from));
        while let Some(cell) = search.take() {
            if cell == to {
                let path = trace(&search.parents, to);
                return Solution::new(search.visited, Some(path));
            }
            search.reach(maze, cell, guess);
        }
        Solution::new(search.visited, None)
    }
}

struct Search {
    seen: CellSet,
    parents: Vec<Option<CellId>>,
    visited: Vec<CellId>,
    open: BinaryHeap<Reverse<(u32, CellId)>>,
}

impl Search {
    fn start(cells: usize, from: CellId, guess: u32) -> Self {
        let mut seen = CellSet::new(cells);
        seen.insert(from);
        Self {
            seen,
            parents: vec![None; cells],
            visited: vec![from],
            open: BinaryHeap::from([Reverse((guess, from))]),
        }
    }

    fn take(&mut self) -> Option<CellId> {
        self.open.pop().map(|Reverse((_, cell))| cell)
    }

    fn reach<G: Grid>(&mut self, maze: &Maze<G>, cell: CellId, guess: impl Fn(CellId) -> u32) {
        for next in maze.passages(cell).filter(|next| self.seen.insert(*next)) {
            self.parents[next.index()] = Some(cell);
            self.visited.push(next);
            self.open.push(Reverse((guess(next), next)));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::solvers::{BreadthFirst, NoHeuristic};
    use crate::testing::{OpenAll, Ring, cells, check_path_contract, id, reference_maze};
    use crate::{GridError, SquareGrid};

    fn loops() -> Result<Maze<SquareGrid>, Box<dyn std::error::Error>> {
        let mut maze = Maze::new(SquareGrid::new(3, 3)?);
        let edges = [
            (0, 1),
            (0, 3),
            (1, 2),
            (2, 5),
            (3, 4),
            (4, 5),
            (4, 7),
            (7, 8),
        ];
        for (a, b) in edges {
            maze.open(id(a), id(b))?;
        }
        Ok(maze)
    }

    #[test]
    fn follows_the_contract_of_a_solver() -> Result<(), Box<dyn std::error::Error>> {
        check_path_contract(&GreedyBestFirst::manhattan())?;
        check_path_contract(&GreedyBestFirst::new(NoHeuristic))
    }

    #[test]
    fn gives_the_reference_searches() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        let greedy = GreedyBestFirst::manhattan();
        let far = greedy.solve(&maze, id(0), id(11));
        assert_eq!(far.visited(), cells(&[0, 1, 4, 2, 8, 9, 5, 6, 10, 11]));
        assert_eq!(
            far.path(),
            Some(cells(&[0, 4, 8, 9, 5, 6, 10, 11]).as_slice())
        );
        let near = greedy.solve(&maze, id(0), id(2));
        assert_eq!(near.visited(), cells(&[0, 1, 4, 2]));
        assert_eq!(near.path(), Some(cells(&[0, 1, 2]).as_slice()));
        Ok(())
    }

    #[test]
    fn does_not_look_for_the_shortest_path() -> Result<(), Box<dyn std::error::Error>> {
        let maze = loops()?;
        let solution = GreedyBestFirst::manhattan().solve(&maze, id(0), id(8));
        assert_eq!(solution.visited(), cells(&[0, 1, 3, 2, 5, 4, 7, 8]));
        assert_eq!(
            solution.path(),
            Some(cells(&[0, 1, 2, 5, 4, 7, 8]).as_slice())
        );
        let shortest = BreadthFirst.solve(&maze, id(0), id(8));
        assert_eq!(shortest.path().map(<[CellId]>::len), Some(5));
        Ok(())
    }

    #[test]
    fn looks_at_far_fewer_cells_than_the_search_by_levels() -> Result<(), Box<dyn std::error::Error>>
    {
        let maze = Maze::initial(SquareGrid::new(20, 20)?, &OpenAll)?;
        let greedy = GreedyBestFirst::manhattan().solve(&maze, id(0), id(399));
        let levels = BreadthFirst.solve(&maze, id(0), id(399));
        assert_eq!(greedy.visited().len(), 75);
        assert_eq!(greedy.path().map(<[CellId]>::len), Some(39));
        assert!(greedy.visited().len() < levels.visited().len());
        Ok(())
    }

    #[test]
    fn finds_no_path_when_the_cells_are_apart() -> Result<(), GridError> {
        let mut maze = Maze::new(SquareGrid::new(2, 2)?);
        assert!(maze.open(id(0), id(1)).is_ok());
        let solution = GreedyBestFirst::manhattan().solve(&maze, id(0), id(3));
        assert_eq!(solution.visited(), cells(&[0, 1]));
        assert_eq!(solution.path(), None);
        Ok(())
    }

    #[test]
    fn without_a_guess_it_works_with_any_grid() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::initial(Ring(8), &OpenAll)?;
        let solution = GreedyBestFirst::new(NoHeuristic).solve(&maze, id(0), id(5));
        let path = solution.path().unwrap_or_default();
        assert_eq!((path.first(), path.last()), (Some(&id(0)), Some(&id(5))));
        Ok(())
    }

    #[test]
    fn a_cell_is_its_own_path() -> Result<(), GridError> {
        let maze = Maze::new(SquareGrid::new(3, 3)?);
        let solution = GreedyBestFirst::manhattan().solve(&maze, id(4), id(4));
        assert_eq!(solution.path(), Some(cells(&[4]).as_slice()));
        assert_eq!(solution.visited(), cells(&[4]));
        Ok(())
    }

    #[test]
    fn manhattan_is_a_shortcut_for_the_manhattan_heuristic() {
        assert_eq!(
            GreedyBestFirst::manhattan(),
            GreedyBestFirst::new(Manhattan)
        );
    }
}
