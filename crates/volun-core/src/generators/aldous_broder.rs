use crate::cell_set::CellSet;
use crate::{Generator, Grid, Rng, Step};

use super::{neighbors_inside, pick, random_cell};

/// The Aldous-Broder algorithm: a random walk over the whole grid.
///
/// It starts at a random cell and walks to a random neighbor each time. When
/// the walk reaches a cell it has not seen, it opens the passage it came
/// through. It ends when every cell has been seen.
///
/// Every possible maze has exactly the same chance. The walk goes back to cells
/// it has seen many times, so it takes many more moves than there are cells.
///
/// It works with any grid that is connected. A grid that is not connected gives
/// no steps, because the walk could never see every cell.
///
/// ```
/// use volun_core::{Maze, SquareGrid};
/// use volun_core::generators::AldousBroder;
///
/// let maze = Maze::builder(SquareGrid::new(10, 10)?)
///     .generator(AldousBroder)
///     .seed(1)
///     .build()?;
/// assert!(maze.is_perfect());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AldousBroder;

impl<G: Grid> Generator<G> for AldousBroder {
    fn steps(&self, grid: &G, mut rng: Rng) -> impl Iterator<Item = Step> {
        let count = grid.cell_count();
        let mut seen = CellSet::new(count);
        let mut remaining = count.saturating_sub(1);
        let mut at = grid
            .is_connected()
            .then(|| random_cell(count, &mut rng))
            .flatten();
        if let Some(start) = at {
            seen.insert(start);
        }
        std::iter::from_fn(move || {
            while remaining > 0 {
                let from = at?;
                let to = pick(|| neighbors_inside(grid, from), &mut rng)?;
                at = Some(to);
                if seen.insert(to) {
                    remaining -= 1;
                    return Some(Step::Open(from, to));
                }
            }
            None
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{
        Islands, Ring, check_contract, check_ignores_outside_neighbors,
        how_often_each_maze_appears, open_steps,
    };
    use crate::{Maze, Seed};

    #[test]
    fn follows_the_contract_of_a_generator() -> Result<(), Box<dyn std::error::Error>> {
        check_contract(&AldousBroder)
    }

    #[test]
    fn gives_the_reference_maze() -> Result<(), crate::GridError> {
        assert_eq!(
            open_steps(&AldousBroder, 4, 3, 7)?,
            [
                (3, 7),
                (3, 2),
                (2, 6),
                (7, 11),
                (11, 10),
                (10, 9),
                (9, 5),
                (5, 4),
                (4, 8),
                (4, 0),
                (0, 1)
            ]
        );
        Ok(())
    }

    #[test]
    fn every_maze_of_two_by_two_has_the_same_chance() -> Result<(), Box<dyn std::error::Error>> {
        let counts = how_often_each_maze_appears(&AldousBroder, 2, 2, 4000)?;
        assert_eq!(counts.len(), 4);
        assert!(
            counts.values().all(|count| (850..=1150).contains(count)),
            "{counts:?}"
        );
        Ok(())
    }

    #[test]
    fn every_maze_of_three_by_two_has_the_same_chance() -> Result<(), Box<dyn std::error::Error>> {
        let counts = how_often_each_maze_appears(&AldousBroder, 3, 2, 15_000)?;
        assert_eq!(counts.len(), 15);
        assert!(
            counts.values().all(|count| (850..=1150).contains(count)),
            "{counts:?}"
        );
        Ok(())
    }

    #[test]
    fn a_neighbor_outside_the_grid_is_not_used() -> Result<(), Box<dyn std::error::Error>> {
        check_ignores_outside_neighbors(&AldousBroder)
    }

    #[test]
    fn works_with_a_grid_that_is_not_square() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::generate(Ring(8), &AldousBroder, Seed::new(2))?;
        assert!(maze.is_perfect());
        assert_eq!(maze.passage_count(), 7);
        Ok(())
    }

    #[test]
    fn a_grid_that_is_not_connected_gives_no_steps() {
        assert_eq!(
            AldousBroder.steps(&Islands, Rng::new(Seed::new(2))).count(),
            0
        );
    }
}
