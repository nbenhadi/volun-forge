use crate::union_find::UnionFind;
use crate::{CellId, Generator, Grid, Rng, Step};

/// Kruskal's algorithm: it shuffles every wall and takes down the ones that
/// join two cells that are not yet joined.
///
/// Its mazes have a mark: many short dead ends, around three in ten cells in a
/// square grid, and no direction is preferred. They are not drawn with the
/// same chance, as Wilson's are.
///
/// It works with any grid. It keeps every wall of the grid in memory while it
/// works. It takes one number of the generator for each wall minus one, to
/// shuffle them.
///
/// ```
/// use volun_core::{Kruskal, Maze, SquareGrid};
///
/// let maze = Maze::builder(SquareGrid::new(10, 10)?)
///     .generator(Kruskal)
///     .seed(1)
///     .build()?;
/// assert!(maze.is_perfect());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Kruskal;

impl<G: Grid> Generator<G> for Kruskal {
    fn steps(&self, grid: &G, mut rng: Rng) -> impl Iterator<Item = Step> {
        let mut walls: Vec<(CellId, CellId)> = grid.edges().collect();
        rng.shuffle(&mut walls);
        let mut groups = UnionFind::new(grid.cell_count());
        walls
            .into_iter()
            .filter_map(move |(a, b)| groups.union(a, b).then_some(Step::Open(a, b)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{DeadEnds, Outside, Ring, check_contract};
    use crate::{Maze, Seed, SquareGrid};
    use std::collections::BTreeMap;

    type Counts = BTreeMap<Vec<Vec<usize>>, u32>;

    fn opened(width: u32, height: u32, seed: u64) -> Result<Vec<(usize, usize)>, crate::GridError> {
        let grid = SquareGrid::new(width, height)?;
        Ok(Kruskal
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
        let mut counts = Counts::new();
        for seed in 0..tries {
            let maze = Maze::generate(SquareGrid::new(width, height)?, &Kruskal, Seed::new(seed))?;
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
        check_contract(&Kruskal)
    }

    #[test]
    fn gives_the_reference_maze() -> Result<(), crate::GridError> {
        assert_eq!(
            opened(4, 3, 7)?,
            [
                (4, 5),
                (6, 7),
                (7, 11),
                (2, 6),
                (10, 11),
                (2, 3),
                (8, 9),
                (9, 10),
                (4, 8),
                (1, 2),
                (0, 4)
            ]
        );
        Ok(())
    }

    #[test]
    fn makes_many_short_dead_ends() -> Result<(), Box<dyn std::error::Error>> {
        let mut total = 0.0;
        for seed in 1..=5 {
            let maze = Maze::generate(SquareGrid::new(30, 30)?, &Kruskal, Seed::new(seed))?;
            total += DeadEnds::share(&maze);
        }
        let average = total / 5.0;
        assert!((0.27..0.35).contains(&average), "dead ends: {average}");
        Ok(())
    }

    #[test]
    fn does_not_give_every_maze_the_same_chance() -> Result<(), Box<dyn std::error::Error>> {
        let counts = how_often_each_maze_appears(3, 2, 15_000)?;
        let (most, least) = (counts.values().max(), counts.values().min());
        assert_eq!(counts.len(), 15);
        let ratio = f64::from(*most.unwrap_or(&0)) / f64::from(*least.unwrap_or(&1));
        assert!(ratio > 1.15, "ratio: {ratio}");
        Ok(())
    }

    #[test]
    fn a_neighbor_outside_the_grid_is_not_used() -> Result<(), Box<dyn std::error::Error>> {
        let steps: Vec<Step> = Kruskal
            .steps(&Outside, Rng::new(Seed::new(1)))
            .take(100)
            .collect();
        assert_eq!(steps.len(), 3);
        assert!(
            steps
                .iter()
                .all(|step| matches!(step, Step::Open(a, b) if a.index() < 4 && b.index() < 4))
        );
        let maze = Maze::generate(Outside, &Kruskal, Seed::new(1))?;
        assert!(maze.is_perfect());
        Ok(())
    }

    #[test]
    fn works_with_a_grid_that_is_not_square() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::generate(Ring(8), &Kruskal, Seed::new(2))?;
        assert!(maze.is_perfect());
        assert_eq!(maze.passage_count(), 7);
        Ok(())
    }
}
