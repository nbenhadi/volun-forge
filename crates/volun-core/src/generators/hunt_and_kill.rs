use std::cmp::Reverse;
use std::collections::BinaryHeap;

use crate::cell_set::CellSet;
use crate::{CellId, Generator, Grid, Rng, Step};

use super::{neighbors_inside, pick, random_cell};

/// The hunt and kill algorithm: a walk that, when it is stuck, hunts for a
/// new place to start.
///
/// It starts at a random cell and goes to a random neighbor it has not seen,
/// until it has none. Then it hunts: it looks through the grid, from the
/// first cell on, for a cell it has not seen that touches one it has seen.
/// It opens a passage between them and walks again from that cell. It ends
/// when the hunt finds no cell.
///
/// Its mazes have long winding corridors.
///
/// Its time grows almost in proportion to the number of cells. It works with
/// any grid. The cells it cannot reach are left closed.
///
/// ```
/// use volun_core::{Maze, SquareGrid};
/// use volun_core::generators::HuntAndKill;
///
/// let maze = Maze::builder(SquareGrid::new(10, 10)?)
///     .generator(HuntAndKill)
///     .seed(1)
///     .build()?;
/// assert!(maze.is_perfect());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct HuntAndKill;

impl<G: Grid> Generator<G> for HuntAndKill {
    fn steps(&self, grid: &G, mut rng: Rng) -> impl Iterator<Item = Step> {
        let mut border = Border::new(grid.cell_count());
        let mut at = random_cell(grid.cell_count(), &mut rng);
        if let Some(start) = at {
            border.reach(grid, start);
        }
        std::iter::from_fn(move || {
            if let Some(cell) = at {
                let unseen = || neighbors_inside(grid, cell).filter(|other| !border.seen(*other));
                if let Some(next) = pick(unseen, &mut rng) {
                    border.reach(grid, next);
                    at = Some(next);
                    return Some(Step::Open(cell, next));
                }
            }
            let (from, cell) = border.hunt(grid, &mut rng)?;
            border.reach(grid, cell);
            at = Some(cell);
            Some(Step::Open(from, cell))
        })
    }
}

struct Border {
    reached: CellSet,
    queued: CellSet,
    cells: BinaryHeap<Reverse<CellId>>,
}

impl Border {
    fn new(cell_count: usize) -> Self {
        Self {
            reached: CellSet::new(cell_count),
            queued: CellSet::new(cell_count),
            cells: BinaryHeap::new(),
        }
    }

    fn seen(&self, cell: CellId) -> bool {
        self.reached.contains(cell)
    }

    fn reach<G: Grid>(&mut self, grid: &G, cell: CellId) {
        self.reached.insert(cell);
        for other in neighbors_inside(grid, cell) {
            if !self.seen(other) && self.queued.insert(other) {
                self.cells.push(Reverse(other));
            }
        }
    }

    // The smallest queued cell is what a look from the first cell finds.
    fn hunt<G: Grid>(&mut self, grid: &G, rng: &mut Rng) -> Option<(CellId, CellId)> {
        while let Some(Reverse(cell)) = self.cells.pop() {
            if self.seen(cell) {
                continue;
            }
            let seen_neighbors = || neighbors_inside(grid, cell).filter(|other| self.seen(*other));
            if let Some(from) = pick(seen_neighbors, rng) {
                return Some((from, cell));
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{
        Counting, DeadEnds, Islands, Ring, check_contract, check_ignores_outside_neighbors,
        open_steps,
    };
    use crate::{Maze, Seed, SquareGrid};

    #[test]
    fn follows_the_contract_of_a_generator() -> Result<(), Box<dyn std::error::Error>> {
        check_contract(&HuntAndKill)
    }

    #[test]
    fn gives_the_reference_maze() -> Result<(), crate::GridError> {
        assert_eq!(
            open_steps(&HuntAndKill, 4, 3, 4)?,
            [
                (10, 11),
                (11, 7),
                (7, 3),
                (3, 2),
                (2, 1),
                (1, 5),
                (5, 4),
                (4, 8),
                (8, 9),
                (1, 0),
                (7, 6)
            ]
        );
        Ok(())
    }

    #[test]
    fn a_walk_that_never_gets_stuck_does_not_hunt() -> Result<(), crate::GridError> {
        assert_eq!(
            open_steps(&HuntAndKill, 4, 3, 7)?,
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
    fn the_hunt_does_not_look_again_at_the_cells_it_passed()
    -> Result<(), Box<dyn std::error::Error>> {
        const MOST_ASKED_FOR_A_CELL: u64 = 40;
        let maze = Maze::generate(Counting::new(1000, 1000)?, &HuntAndKill, Seed::new(1))?;
        let cells = u64::try_from(maze.grid().cell_count())?;
        assert!(maze.grid().asked() <= MOST_ASKED_FOR_A_CELL * cells);
        Ok(())
    }

    #[test]
    fn makes_long_corridors_with_few_dead_ends() -> Result<(), Box<dyn std::error::Error>> {
        let mut total = 0.0;
        for seed in 1..=5 {
            let maze = Maze::generate(SquareGrid::new(30, 30)?, &HuntAndKill, Seed::new(seed))?;
            total += DeadEnds::share(&maze);
        }
        let average = total / 5.0;
        assert!((0.05..0.14).contains(&average), "dead ends: {average}");
        Ok(())
    }

    #[test]
    fn a_neighbor_outside_the_grid_is_not_used() -> Result<(), Box<dyn std::error::Error>> {
        check_ignores_outside_neighbors(&HuntAndKill)
    }

    #[test]
    fn works_with_a_grid_that_is_not_square() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::generate(Ring(8), &HuntAndKill, Seed::new(2))?;
        assert!(maze.is_perfect());
        assert_eq!(maze.passage_count(), 7);
        Ok(())
    }

    #[test]
    fn carves_only_the_part_it_can_reach() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::generate(Islands, &HuntAndKill, Seed::new(2))?;
        assert_eq!(maze.passage_count(), 1);
        assert!(!maze.is_perfect());
        Ok(())
    }
}
