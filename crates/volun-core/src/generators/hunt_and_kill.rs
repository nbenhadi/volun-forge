use crate::cell_set::CellSet;
use crate::{CellId, Generator, Grid, Rng, Step};

use super::{neighbors_inside, pick, random_cell};

/// The hunt and kill algorithm: a walk that, when it is stuck, hunts for a new place to start.
///
/// It starts at a random cell and goes to a random neighbor it has not seen, until it has none.
/// Then it hunts: it looks through the grid, from the first cell on, for a cell it has not seen
/// that touches one it has seen. It opens a passage between them and walks again from that cell.
/// It ends when the hunt finds no cell.
///
/// Its mazes have long winding corridors.
///
/// It works with any grid. The cells it cannot reach are left closed.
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
        let count = grid.cell_count();
        let mut seen = CellSet::new(count);
        let mut at = random_cell(count, &mut rng);
        if let Some(start) = at {
            seen.insert(start);
        }
        let mut first_unseen = 0;
        std::iter::from_fn(move || {
            if let Some(cell) = at {
                let unseen = || neighbors_inside(grid, cell).filter(|other| !seen.contains(*other));
                if let Some(next) = pick(unseen, &mut rng) {
                    seen.insert(next);
                    at = Some(next);
                    return Some(Step::Open(cell, next));
                }
            }
            let (from, cell) = hunt(grid, &seen, &mut first_unseen, &mut rng)?;
            seen.insert(cell);
            at = Some(cell);
            Some(Step::Open(from, cell))
        })
    }
}

/// Finds the first cell that is not seen and touches one that is, with a random seen neighbor of
/// it. The cells before `first_unseen` are all seen, so the next hunt does not look at them.
fn hunt<G: Grid>(
    grid: &G,
    seen: &CellSet,
    first_unseen: &mut u32,
    rng: &mut Rng,
) -> Option<(CellId, CellId)> {
    while grid.contains(CellId::new(*first_unseen)) && seen.contains(CellId::new(*first_unseen)) {
        *first_unseen = first_unseen.saturating_add(1);
    }
    (*first_unseen..)
        .map(CellId::new)
        .take_while(|cell| grid.contains(*cell))
        .filter(|cell| !seen.contains(*cell))
        .find_map(|cell| {
            let seen_neighbors =
                || neighbors_inside(grid, cell).filter(|other| seen.contains(*other));
            Some((pick(seen_neighbors, rng)?, cell))
        })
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
