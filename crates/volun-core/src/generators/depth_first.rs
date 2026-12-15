use crate::cell_set::CellSet;
use crate::{CellId, Generator, Grid, Rng, Step};

use super::{neighbors_inside, pick, random_cell};

/// The depth first search algorithm, also called the recursive backtracker.
///
/// It starts at a random cell and keeps going to a random neighbor it has not
/// seen. When it has none, it goes back until it finds a cell that has one.
///
/// Its mazes have a mark: long winding corridors and few dead ends, around a
/// tenth of the cells in a square grid.
///
/// It works with any grid. The cells it cannot reach are left closed. It takes
/// one number of the generator for the first cell, and one for each passage it
/// opens. Going back takes none.
///
/// ```
/// use volun_core::{DepthFirst, Maze, SquareGrid};
///
/// let maze = Maze::builder(SquareGrid::new(10, 10)?)
///     .generator(DepthFirst)
///     .seed(1)
///     .build()?;
/// assert!(maze.is_perfect());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct DepthFirst;

impl<G: Grid> Generator<G> for DepthFirst {
    fn steps(&self, grid: &G, mut rng: Rng) -> impl Iterator<Item = Step> {
        let mut visited = CellSet::new(grid.cell_count());
        let mut stack: Vec<CellId> = random_cell(grid.cell_count(), &mut rng)
            .into_iter()
            .collect();
        for first in &stack {
            visited.insert(*first);
        }
        std::iter::from_fn(move || {
            while let Some(&cell) = stack.last() {
                let unseen =
                    || neighbors_inside(grid, cell).filter(|other| !visited.contains(*other));
                if let Some(next) = pick(unseen, &mut rng) {
                    visited.insert(next);
                    stack.push(next);
                    return Some(Step::Open(cell, next));
                }
                stack.pop();
            }
            None
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{DeadEnds, Islands, Outside, Ring, check_contract};
    use crate::{Maze, Seed, SquareGrid};

    fn opened(width: u32, height: u32, seed: u64) -> Result<Vec<(usize, usize)>, crate::GridError> {
        let grid = SquareGrid::new(width, height)?;
        Ok(DepthFirst
            .steps(&grid, Rng::new(Seed::new(seed)))
            .filter_map(|step| match step {
                Step::Open(a, b) => Some((a.index(), b.index())),
                Step::Close(..) => None,
            })
            .collect())
    }

    #[test]
    fn follows_the_contract_of_a_generator() -> Result<(), Box<dyn std::error::Error>> {
        check_contract(&DepthFirst)
    }

    #[test]
    fn gives_the_reference_maze() -> Result<(), crate::GridError> {
        assert_eq!(
            opened(4, 3, 7)?,
            [
                (3, 7),
                (7, 11),
                (11, 10),
                (10, 6),
                (6, 5),
                (5, 9),
                (9, 8),
                (8, 4),
                (4, 0),
                (0, 1),
                (1, 2)
            ]
        );
        Ok(())
    }

    #[test]
    fn makes_long_corridors_with_few_dead_ends() -> Result<(), Box<dyn std::error::Error>> {
        let mut total = 0.0;
        for seed in 1..=5 {
            let maze = Maze::generate(SquareGrid::new(30, 30)?, &DepthFirst, Seed::new(seed))?;
            total += DeadEnds::share(&maze);
        }
        let average = total / 5.0;
        assert!(average < 0.14, "dead ends: {average}");
        Ok(())
    }

    #[test]
    fn a_neighbor_outside_the_grid_is_not_used() -> Result<(), Box<dyn std::error::Error>> {
        let steps: Vec<Step> = DepthFirst
            .steps(&Outside, Rng::new(Seed::new(1)))
            .take(100)
            .collect();
        assert_eq!(steps.len(), 3);
        assert!(
            steps
                .iter()
                .all(|step| matches!(step, Step::Open(a, b) if a.index() < 4 && b.index() < 4))
        );
        let maze = Maze::generate(Outside, &DepthFirst, Seed::new(1))?;
        assert!(maze.is_perfect());
        Ok(())
    }

    #[test]
    fn works_with_a_grid_that_is_not_square() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::generate(Ring(8), &DepthFirst, Seed::new(2))?;
        assert!(maze.is_perfect());
        assert_eq!(maze.passage_count(), 7);
        Ok(())
    }

    #[test]
    fn carves_only_the_part_it_can_reach() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::generate(Islands, &DepthFirst, Seed::new(2))?;
        assert_eq!(maze.passage_count(), 1);
        assert!(!maze.is_perfect());
        Ok(())
    }
}
