use crate::{Generator, Rng, SquareGrid, Step};

use super::at;

/// The sidewinder algorithm: row by row, it joins cells into runs and opens
/// one passage to the north from each run.
///
/// The top row is an open corridor from one end to the other. Its mazes have
/// a mark: long horizontal corridors, and a passage to the north from every
/// run, so the paths tend to run up and down.
///
/// For each cell that is not at the end of a row, it takes one coin flip to
/// decide if the run ends there. At the end of a row the run always ends. When
/// a run ends, it takes one more number to pick the cell that goes north.
///
/// ```
/// use volun_core::{Maze, Sidewinder, SquareGrid};
///
/// let maze = Maze::builder(SquareGrid::new(10, 10)?)
///     .generator(Sidewinder)
///     .seed(1)
///     .build()?;
/// assert!(maze.is_perfect());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Sidewinder;

impl Generator<SquareGrid> for Sidewinder {
    fn steps(&self, grid: &SquareGrid, mut rng: Rng) -> impl Iterator<Item = Step> {
        let grid = *grid;
        (0..grid.height()).flat_map(move |y| row(grid, y, &mut rng))
    }
}

fn row(grid: SquareGrid, y: u32, rng: &mut Rng) -> Vec<Step> {
    let width = grid.width();
    if y == 0 {
        return (1..width)
            .map(|x| Step::Open(at(grid, x - 1, 0), at(grid, x, 0)))
            .collect();
    }
    let mut steps = Vec::new();
    let mut run = Vec::new();
    for x in 0..width {
        run.push(x);
        if x + 1 == width || rng.flip() {
            if let Some(&up) = rng.choose(&run) {
                steps.push(Step::Open(at(grid, up, y), at(grid, up, y - 1)));
            }
            run.clear();
        } else {
            steps.push(Step::Open(at(grid, x, y), at(grid, x + 1, y)));
        }
    }
    steps
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::check_contract;
    use crate::{GridError, Maze, Seed};

    fn opened(grid: SquareGrid, seed: u64) -> Vec<(u32, u32)> {
        Sidewinder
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
        check_contract(&Sidewinder)
    }

    #[test]
    fn the_top_row_is_an_open_corridor() -> Result<(), Box<dyn std::error::Error>> {
        let grid = SquareGrid::new(9, 6)?;
        let maze = Maze::generate(grid, &Sidewinder, Seed::new(3))?;
        for x in 0..8 {
            assert!(maze.is_open(at(grid, x, 0), at(grid, x + 1, 0)));
        }
        Ok(())
    }

    #[test]
    fn every_run_goes_north_exactly_once() -> Result<(), Box<dyn std::error::Error>> {
        let grid = SquareGrid::new(9, 6)?;
        let maze = Maze::generate(grid, &Sidewinder, Seed::new(3))?;
        for y in 1..6 {
            let mut runs = 0;
            let mut ups = 0;
            for x in 0..9 {
                if x == 0 || !maze.is_open(at(grid, x - 1, y), at(grid, x, y)) {
                    runs += 1;
                }
                if maze.is_open(at(grid, x, y), at(grid, x, y - 1)) {
                    ups += 1;
                }
            }
            assert_eq!(runs, ups, "row {y}");
        }
        Ok(())
    }

    #[test]
    fn gives_the_reference_maze() -> Result<(), GridError> {
        let grid = SquareGrid::new(4, 3)?;
        assert_eq!(
            opened(grid, 7),
            [
                (0, 1),
                (1, 2),
                (2, 3),
                (4, 5),
                (5, 6),
                (4, 0),
                (7, 3),
                (8, 9),
                (9, 10),
                (10, 11),
                (9, 5)
            ]
        );
        Ok(())
    }
}
