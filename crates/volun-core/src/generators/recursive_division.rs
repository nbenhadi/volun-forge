use std::cmp::Ordering;
use std::collections::VecDeque;

use crate::{Generator, Rng, SquareGrid, Step};

use super::at;

/// Recursive division: it starts with no walls and divides the maze in two
/// with a wall that has a single gap, then does the same with each half.
///
/// It is the only generator that puts walls up and does not take them down.
/// For that, it starts with every passage open. Each wall goes across the
/// longest side of its chamber, and a square chamber flips a coin, so the
/// chambers do not turn into long thin strips. Its mazes have a mark: long
/// straight walls, which look like rooms.
///
/// A chamber takes one number of the generator for the place of the wall and
/// one for the gap, and one more flip when it is square.
///
/// ```
/// use volun_core::{Maze, RecursiveDivision, SquareGrid};
///
/// let maze = Maze::builder(SquareGrid::new(10, 10)?)
///     .generator(RecursiveDivision)
///     .seed(1)
///     .build()?;
/// assert!(maze.is_perfect());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RecursiveDivision;

#[derive(Debug, Clone, Copy)]
struct Chamber {
    left: u32,
    top: u32,
    right: u32,
    bottom: u32,
}

impl Chamber {
    fn whole(grid: SquareGrid) -> Self {
        Self {
            left: 0,
            top: 0,
            right: grid.width(),
            bottom: grid.height(),
        }
    }

    fn width(self) -> u32 {
        self.right - self.left
    }

    fn height(self) -> u32 {
        self.bottom - self.top
    }
}

fn below(rng: &mut Rng, bound: u32) -> Option<u32> {
    u32::try_from(rng.index(usize::try_from(bound).ok()?)?).ok()
}

fn divide(grid: SquareGrid, room: Chamber, rng: &mut Rng) -> Option<(Vec<Step>, Chamber, Chamber)> {
    let (width, height) = (room.width(), room.height());
    if width == 1 && height == 1 {
        return None;
    }
    let vertical = match width.cmp(&height) {
        Ordering::Greater => true,
        Ordering::Less => false,
        Ordering::Equal => rng.flip(),
    };
    if vertical {
        let wall = room.left + 1 + below(rng, width - 1)?;
        let gap = room.top + below(rng, height)?;
        let steps = (room.top..room.bottom)
            .filter(|row| *row != gap)
            .map(|row| Step::Close(at(grid, wall - 1, row), at(grid, wall, row)))
            .collect();
        Some((
            steps,
            Chamber {
                right: wall,
                ..room
            },
            Chamber { left: wall, ..room },
        ))
    } else {
        let wall = room.top + 1 + below(rng, height - 1)?;
        let gap = room.left + below(rng, width)?;
        let steps = (room.left..room.right)
            .filter(|column| *column != gap)
            .map(|column| Step::Close(at(grid, column, wall - 1), at(grid, column, wall)))
            .collect();
        Some((
            steps,
            Chamber {
                bottom: wall,
                ..room
            },
            Chamber { top: wall, ..room },
        ))
    }
}

impl Generator<SquareGrid> for RecursiveDivision {
    fn steps(&self, grid: &SquareGrid, mut rng: Rng) -> impl Iterator<Item = Step> {
        let grid = *grid;
        let mut chambers = vec![Chamber::whole(grid)];
        let mut walls: VecDeque<Step> = VecDeque::new();
        std::iter::from_fn(move || {
            loop {
                if let Some(step) = walls.pop_front() {
                    return Some(step);
                }
                let room = chambers.pop()?;
                if let Some((steps, first, second)) = divide(grid, room, &mut rng) {
                    walls.extend(steps);
                    chambers.push(second);
                    chambers.push(first);
                }
            }
        })
    }

    fn starts_open(&self) -> bool {
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{DeadEnds, check_contract, longest_straight_wall};
    use crate::{GridError, Maze, Seed};

    fn closed(width: u32, height: u32, seed: u64) -> Result<Vec<(usize, usize)>, GridError> {
        let grid = SquareGrid::new(width, height)?;
        Ok(RecursiveDivision
            .steps(&grid, Rng::new(Seed::new(seed)))
            .filter_map(|step| match step {
                Step::Close(a, b) => Some((a.index(), b.index())),
                Step::Open(..) => None,
            })
            .collect())
    }

    #[test]
    fn follows_the_contract_of_a_generator() -> Result<(), Box<dyn std::error::Error>> {
        check_contract(&RecursiveDivision)
    }

    #[test]
    fn starts_with_every_passage_open() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::initial(SquareGrid::new(5, 4)?, &RecursiveDivision)?;
        assert_eq!(maze.passage_count(), 5 * 3 + 4 * 4);
        Ok(())
    }

    #[test]
    fn only_puts_walls_up() -> Result<(), GridError> {
        let grid = SquareGrid::new(9, 6)?;
        let steps: Vec<_> = RecursiveDivision
            .steps(&grid, Rng::new(Seed::new(3)))
            .collect();
        assert_eq!(steps.len(), 9 * 5 + 6 * 8 - (9 * 6 - 1));
        assert!(steps.iter().all(|step| matches!(step, Step::Close(..))));
        Ok(())
    }

    #[test]
    fn gives_the_reference_maze() -> Result<(), GridError> {
        assert_eq!(
            closed(4, 3, 7)?,
            [(4, 5), (8, 9), (1, 5), (2, 6), (9, 10), (7, 11)]
        );
        Ok(())
    }

    #[test]
    fn the_first_wall_goes_across_the_longest_side() -> Result<(), GridError> {
        let wide = closed(8, 2, 3)?;
        assert!(wide.iter().take(1).all(|(a, b)| b - a == 1));
        let tall = closed(2, 8, 3)?;
        assert!(tall.iter().take(1).all(|(a, b)| b - a == 2));
        Ok(())
    }

    #[test]
    fn makes_long_straight_walls() -> Result<(), Box<dyn std::error::Error>> {
        for seed in 1..=5 {
            let maze = Maze::generate(
                SquareGrid::new(30, 30)?,
                &RecursiveDivision,
                Seed::new(seed),
            )?;
            let longest = longest_straight_wall(&maze);
            assert!(longest >= 15, "seed {seed}: {longest}");
        }
        Ok(())
    }

    #[test]
    fn makes_fewer_dead_ends_than_wilson() -> Result<(), Box<dyn std::error::Error>> {
        let mut total = 0.0;
        for seed in 1..=5 {
            let maze = Maze::generate(
                SquareGrid::new(30, 30)?,
                &RecursiveDivision,
                Seed::new(seed),
            )?;
            total += DeadEnds::share(&maze);
        }
        let average = total / 5.0;
        assert!((0.24..0.30).contains(&average), "dead ends: {average}");
        Ok(())
    }
}
