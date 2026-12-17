use crate::cell_set::CellSet;
use crate::{CellId, Generator, Grid, Rng, Step};

use super::{neighbors_inside, pick, random_cell};

/// Prim's algorithm: the maze grows from one cell, one neighbor at a time.
///
/// It starts with a random cell. The cells that touch the maze and are not in it wait in a list.
/// Each time, it takes a random cell from the list, opens a passage between it and a random cell
/// of the maze that it touches, and adds its new neighbors to the list. It ends when the list is
/// empty.
///
/// Its mazes have many short dead ends and passages that branch often.
///
/// It works with any grid. The cells it cannot reach are left closed.
///
/// ```
/// use volun_core::{Maze, SquareGrid};
/// use volun_core::generators::Prim;
///
/// let maze = Maze::builder(SquareGrid::new(10, 10)?)
///     .generator(Prim)
///     .seed(1)
///     .build()?;
/// assert!(maze.is_perfect());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Prim;

impl<G: Grid> Generator<G> for Prim {
    fn steps(&self, grid: &G, mut rng: Rng) -> impl Iterator<Item = Step> {
        let count = grid.cell_count();
        let mut in_maze = CellSet::new(count);
        let mut listed = CellSet::new(count);
        let mut frontier = Vec::new();
        if let Some(start) = random_cell(count, &mut rng) {
            in_maze.insert(start);
            listed.insert(start);
            list_neighbors(grid, start, &mut listed, &mut frontier);
        }
        std::iter::from_fn(move || {
            let index = rng.index(frontier.len())?;
            let cell = frontier.swap_remove(index);
            let from = pick(
                || neighbors_inside(grid, cell).filter(|other| in_maze.contains(*other)),
                &mut rng,
            )?;
            in_maze.insert(cell);
            list_neighbors(grid, cell, &mut listed, &mut frontier);
            Some(Step::Open(from, cell))
        })
    }
}

fn list_neighbors<G: Grid>(
    grid: &G,
    cell: CellId,
    listed: &mut CellSet,
    frontier: &mut Vec<CellId>,
) {
    for other in neighbors_inside(grid, cell) {
        if listed.insert(other) {
            frontier.push(other);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{
        DeadEnds, Islands, Ring, check_contract, check_ignores_outside_neighbors, open_steps,
    };
    use crate::{Maze, Seed, SquareGrid};

    #[test]
    fn follows_the_contract_of_a_generator() -> Result<(), Box<dyn std::error::Error>> {
        check_contract(&Prim)
    }

    #[test]
    fn gives_the_reference_maze() -> Result<(), crate::GridError> {
        assert_eq!(
            open_steps(&Prim, 4, 3, 7)?,
            [
                (3, 7),
                (3, 2),
                (2, 6),
                (6, 10),
                (10, 11),
                (10, 9),
                (6, 5),
                (5, 1),
                (1, 0),
                (5, 4),
                (9, 8)
            ]
        );
        Ok(())
    }

    #[test]
    fn makes_many_short_dead_ends() -> Result<(), Box<dyn std::error::Error>> {
        let mut total = 0.0;
        for seed in 1..=5 {
            let maze = Maze::generate(SquareGrid::new(30, 30)?, &Prim, Seed::new(seed))?;
            total += DeadEnds::share(&maze);
        }
        let average = total / 5.0;
        assert!(average > 0.3, "dead ends: {average}");
        Ok(())
    }

    #[test]
    fn a_neighbor_outside_the_grid_is_not_used() -> Result<(), Box<dyn std::error::Error>> {
        check_ignores_outside_neighbors(&Prim)
    }

    #[test]
    fn works_with_a_grid_that_is_not_square() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::generate(Ring(8), &Prim, Seed::new(2))?;
        assert!(maze.is_perfect());
        assert_eq!(maze.passage_count(), 7);
        Ok(())
    }

    #[test]
    fn carves_only_the_part_it_can_reach() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::generate(Islands, &Prim, Seed::new(2))?;
        assert_eq!(maze.passage_count(), 1);
        assert!(!maze.is_perfect());
        Ok(())
    }
}
