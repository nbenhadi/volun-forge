use crate::{CellId, Generator, Rng, SquareGrid, Step};

use super::at;

/// The binary tree algorithm: every cell opens a passage to the north or to
/// the west.
///
/// It is the fastest generator and needs no memory. Its mazes have a mark: the
/// top row and the left column are open corridors from one end to the other,
/// and the paths tend to run diagonally.
///
/// A cell that has a neighbor both to the north and to the west takes one coin
/// flip of the generator to pick one of them. The other cells take none.
///
/// ```
/// use volun_core::{BinaryTree, Maze, SquareGrid};
///
/// let maze = Maze::builder(SquareGrid::new(10, 10)?)
///     .generator(BinaryTree)
///     .seed(1)
///     .build()?;
/// assert!(maze.is_perfect());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BinaryTree;

impl Generator<SquareGrid> for BinaryTree {
    fn steps(&self, grid: &SquareGrid, mut rng: Rng) -> impl Iterator<Item = Step> {
        let grid = *grid;
        let width = grid.width();
        (0..width * grid.height()).filter_map(move |index| {
            let (x, y) = (index % width, index / width);
            let north = (y > 0).then(|| at(grid, x, y - 1));
            let west = (x > 0).then(|| at(grid, x - 1, y));
            let other = match (north, west) {
                (Some(north), Some(west)) => {
                    if rng.flip() {
                        north
                    } else {
                        west
                    }
                }
                (Some(only), None) | (None, Some(only)) => only,
                (None, None) => return None,
            };
            Some(Step::Open(CellId::new(index), other))
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::check_contract;
    use crate::{GridError, Maze, Seed};

    fn opened(grid: SquareGrid, seed: u64) -> Vec<(u32, u32)> {
        BinaryTree
            .steps(&grid, Rng::new(Seed::new(seed)))
            .filter_map(|step| match step {
                Step::Open(a, b) => Some((
                    u32::try_from(a.index()).ok()?,
                    u32::try_from(b.index()).ok()?,
                )),
                Step::Close(..) => None,
            })
            .collect()
    }

    #[test]
    fn follows_the_contract_of_a_generator() -> Result<(), Box<dyn std::error::Error>> {
        check_contract(&BinaryTree)
    }

    #[test]
    fn every_cell_opens_to_its_north_or_its_west() -> Result<(), GridError> {
        let grid = SquareGrid::new(9, 6)?;
        for (cell, other) in opened(grid, 3) {
            assert!(
                other + 9 == cell || other + 1 == cell,
                "{cell} opens to {other}"
            );
        }
        Ok(())
    }

    #[test]
    fn the_top_row_and_the_left_column_are_open_corridors() -> Result<(), Box<dyn std::error::Error>>
    {
        let grid = SquareGrid::new(9, 6)?;
        let maze = Maze::generate(grid, &BinaryTree, Seed::new(3))?;
        for x in 0..8 {
            assert!(maze.is_open(at(grid, x, 0), at(grid, x + 1, 0)));
        }
        for y in 0..5 {
            assert!(maze.is_open(at(grid, 0, y), at(grid, 0, y + 1)));
        }
        Ok(())
    }

    #[test]
    fn gives_the_reference_maze() -> Result<(), GridError> {
        let grid = SquareGrid::new(4, 3)?;
        assert_eq!(
            opened(grid, 7),
            [
                (1, 0),
                (2, 1),
                (3, 2),
                (4, 0),
                (5, 4),
                (6, 5),
                (7, 3),
                (8, 4),
                (9, 5),
                (10, 9),
                (11, 10)
            ]
        );
        Ok(())
    }
}
