use crate::cell_set::CellSet;
use crate::{CellId, Generator, Grid, Rng, Step};

use super::{neighbors_inside, pick, random_cell};

/// Wilson's algorithm: random walks that erase their own loops.
///
/// It puts one random cell in the maze. Then, from each cell that is not in
/// it, it walks at random until it touches the maze. If the walk crosses
/// itself, the loop is erased, because only the last way out of each cell is
/// kept. The path that is left is opened.
///
/// Every possible maze has exactly the same chance. That is not true of the
/// other algorithms. Its mazes have a mark: more dead ends than the depth first
/// search, around three in ten cells in a square grid, and no direction is
/// preferred.
///
/// It works with any grid that is connected. A grid that is not connected gives
/// no steps, because a walk could never end. It takes one number of the
/// generator for the first cell and one for each step of every walk.
///
/// ```
/// use volun_core::{Maze, SquareGrid, Wilson};
///
/// let maze = Maze::builder(SquareGrid::new(10, 10)?)
///     .generator(Wilson)
///     .seed(1)
///     .build()?;
/// assert!(maze.is_perfect());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Wilson;

impl<G: Grid> Generator<G> for Wilson {
    fn steps(&self, grid: &G, mut rng: Rng) -> impl Iterator<Item = Step> {
        let count = grid.cell_count();
        let ready = grid.is_connected();
        let mut in_maze = CellSet::new(count);
        let mut exits: Vec<Option<CellId>> = vec![None; count];
        if ready && let Some(first) = random_cell(count, &mut rng) {
            in_maze.insert(first);
        }
        let mut next_start = 0;
        let mut carving: Option<CellId> = None;
        std::iter::from_fn(move || {
            if !ready {
                return None;
            }
            loop {
                if let Some(cell) = carving {
                    let to = exits[cell.index()]?;
                    in_maze.insert(cell);
                    carving = (!in_maze.contains(to)).then_some(to);
                    return Some(Step::Open(cell, to));
                }
                let start = CellId::new(next_start);
                if !grid.contains(start) {
                    return None;
                }
                next_start += 1;
                if in_maze.contains(start) {
                    continue;
                }
                let mut cell = start;
                while !in_maze.contains(cell) {
                    let to = pick(|| neighbors_inside(grid, cell), &mut rng)?;
                    exits[cell.index()] = Some(to);
                    cell = to;
                }
                carving = Some(start);
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{DeadEnds, Islands, Outside, Ring, check_contract};
    use crate::{Maze, Seed, SquareGrid};
    use std::collections::BTreeMap;

    type Counts = BTreeMap<Vec<Vec<usize>>, u32>;

    fn opened(width: u32, height: u32, seed: u64) -> Result<Vec<(usize, usize)>, crate::GridError> {
        let grid = SquareGrid::new(width, height)?;
        Ok(Wilson
            .steps(&grid, Rng::new(Seed::new(seed)))
            .filter_map(|step| match step {
                Step::Open(a, b) => Some((a.index(), b.index())),
                Step::Close(..) => None,
            })
            .collect())
    }

    fn how_often_each_maze_appears(
        width: u32,
        height: u32,
        tries: u64,
    ) -> Result<Counts, Box<dyn std::error::Error>> {
        let mut counts = BTreeMap::new();
        for seed in 0..tries {
            let maze = Maze::generate(SquareGrid::new(width, height)?, &Wilson, Seed::new(seed))?;
            let cells = usize::try_from(width * height)?;
            let key = (0..cells)
                .map(|cell| {
                    maze.passages(CellId::new(u32::try_from(cell).unwrap_or(0)))
                        .map(CellId::index)
                        .collect()
                })
                .collect();
            *counts.entry(key).or_insert(0) += 1;
        }
        Ok(counts)
    }

    #[test]
    fn follows_the_contract_of_a_generator() -> Result<(), Box<dyn std::error::Error>> {
        check_contract(&Wilson)
    }

    #[test]
    fn gives_the_reference_maze() -> Result<(), crate::GridError> {
        assert_eq!(
            opened(4, 3, 7)?,
            [
                (0, 1),
                (1, 2),
                (2, 3),
                (4, 5),
                (5, 1),
                (6, 10),
                (10, 11),
                (11, 7),
                (7, 3),
                (8, 9),
                (9, 10)
            ]
        );
        Ok(())
    }

    #[test]
    fn every_maze_of_two_by_two_has_the_same_chance() -> Result<(), Box<dyn std::error::Error>> {
        let counts = how_often_each_maze_appears(2, 2, 4000)?;
        assert_eq!(counts.len(), 4);
        assert!(
            counts.values().all(|count| (850..=1150).contains(count)),
            "{counts:?}"
        );
        Ok(())
    }

    #[test]
    fn every_maze_of_three_by_two_has_the_same_chance() -> Result<(), Box<dyn std::error::Error>> {
        let counts = how_often_each_maze_appears(3, 2, 15_000)?;
        assert_eq!(counts.len(), 15);
        assert!(
            counts.values().all(|count| (850..=1150).contains(count)),
            "{counts:?}"
        );
        Ok(())
    }

    #[test]
    fn makes_more_dead_ends_than_the_depth_first_search() -> Result<(), Box<dyn std::error::Error>>
    {
        let mut total = 0.0;
        for seed in 1..=5 {
            let maze = Maze::generate(SquareGrid::new(30, 30)?, &Wilson, Seed::new(seed))?;
            total += DeadEnds::share(&maze);
        }
        let average = total / 5.0;
        assert!((0.25..0.33).contains(&average), "dead ends: {average}");
        Ok(())
    }

    #[test]
    fn a_neighbor_outside_the_grid_is_not_used() -> Result<(), Box<dyn std::error::Error>> {
        let steps: Vec<Step> = Wilson
            .steps(&Outside, Rng::new(Seed::new(1)))
            .take(100)
            .collect();
        assert_eq!(steps.len(), 3);
        assert!(
            steps
                .iter()
                .all(|step| matches!(step, Step::Open(a, b) if a.index() < 4 && b.index() < 4))
        );
        let maze = Maze::generate(Outside, &Wilson, Seed::new(1))?;
        assert!(maze.is_perfect());
        Ok(())
    }

    #[test]
    fn works_with_a_grid_that_is_not_square() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::generate(Ring(8), &Wilson, Seed::new(2))?;
        assert!(maze.is_perfect());
        assert_eq!(maze.passage_count(), 7);
        Ok(())
    }

    #[test]
    fn a_grid_that_is_not_connected_gives_no_steps() {
        assert_eq!(Wilson.steps(&Islands, Rng::new(Seed::new(2))).count(), 0);
    }
}
