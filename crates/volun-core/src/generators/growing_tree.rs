use crate::cell_set::CellSet;
use crate::{Generator, Grid, Rng, Step};

use super::{neighbors_inside, pick, random_cell};

/// Which cell of the active list the generator grows from.
///
/// It decides the look of the maze. The newest cell makes long corridors, a
/// random one makes many short branches, and a mix of both is in between.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Selection {
    /// The cell that was added last.
    Newest,
    /// Any cell of the list, with the same chance.
    Random,
    /// The newest cell or a random one, with the same chance each time.
    #[default]
    Mixed,
}

/// The growing tree algorithm: the maze grows from a list of active cells,
/// and the cell it grows from is up to you.
///
/// It starts with a random cell in the list. Each time, it picks a cell of
/// the list as the [`Selection`] says. If the cell has a neighbor that is not
/// in the maze, it opens a passage to a random one and adds it to the list.
/// If not, the cell leaves the list. It ends when the list is empty.
///
/// It adds each cell to the list once.
///
/// It works with any grid. The cells it cannot reach are left closed.
///
/// ```
/// use volun_core::generators::{GrowingTree, Selection};
/// use volun_core::{Maze, Seed, SquareGrid};
///
/// let grid = SquareGrid::new(10, 10)?;
/// let generator = GrowingTree::new(Selection::Newest);
/// let maze = Maze::generate(grid, &generator, Seed::new(1))?;
/// assert!(maze.is_perfect());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct GrowingTree {
    selection: Selection,
}

impl GrowingTree {
    /// Makes a generator that picks the cell as `selection` says.
    #[must_use]
    pub const fn new(selection: Selection) -> Self {
        Self { selection }
    }

    /// Returns how the generator picks the cell to grow from.
    #[must_use]
    pub const fn selection(&self) -> Selection {
        self.selection
    }
}

impl Selection {
    fn index(self, len: usize, rng: &mut Rng) -> Option<usize> {
        match self {
            Self::Newest => len.checked_sub(1),
            Self::Random => rng.index(len),
            Self::Mixed => {
                if rng.flip() {
                    Self::Newest.index(len, rng)
                } else {
                    Self::Random.index(len, rng)
                }
            }
        }
    }
}

impl<G: Grid> Generator<G> for GrowingTree {
    fn steps(&self, grid: &G, mut rng: Rng) -> impl Iterator<Item = Step> {
        let selection = self.selection;
        let mut seen = CellSet::new(grid.cell_count());
        let mut active = Vec::new();
        if let Some(start) = random_cell(grid.cell_count(), &mut rng) {
            seen.insert(start);
            active.push(start);
        }
        std::iter::from_fn(move || {
            loop {
                let index = selection.index(active.len(), &mut rng)?;
                let cell = active[index];
                let free = || neighbors_inside(grid, cell).filter(|other| !seen.contains(*other));
                if let Some(next) = pick(free, &mut rng) {
                    seen.insert(next);
                    active.push(next);
                    return Some(Step::Open(cell, next));
                }
                active.remove(index);
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{
        DeadEnds, Islands, Ring, check_contract, check_ignores_outside_neighbors, open_steps,
    };
    use crate::{Maze, Seed, SquareGrid};

    fn reference(selection: Selection) -> Result<Vec<(usize, usize)>, crate::GridError> {
        open_steps(&GrowingTree::new(selection), 4, 3, 7)
    }

    #[test]
    fn mixed_is_the_default() {
        assert_eq!(GrowingTree::default().selection(), Selection::Mixed);
    }

    #[test]
    fn follows_the_contract_of_a_generator() -> Result<(), Box<dyn std::error::Error>> {
        for selection in [Selection::Newest, Selection::Random, Selection::Mixed] {
            check_contract(&GrowingTree::new(selection))?;
        }
        Ok(())
    }

    #[test]
    fn gives_the_reference_maze_of_the_mixed_selection() -> Result<(), crate::GridError> {
        assert_eq!(
            reference(Selection::Mixed)?,
            [
                (3, 2),
                (2, 6),
                (6, 5),
                (3, 7),
                (7, 11),
                (11, 10),
                (10, 9),
                (9, 8),
                (2, 1),
                (1, 0),
                (5, 4)
            ]
        );
        Ok(())
    }

    #[test]
    fn gives_the_reference_maze_of_the_newest_selection() -> Result<(), crate::GridError> {
        assert_eq!(
            reference(Selection::Newest)?,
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
    fn gives_the_reference_maze_of_the_random_selection() -> Result<(), crate::GridError> {
        assert_eq!(
            reference(Selection::Random)?,
            [
                (3, 7),
                (7, 11),
                (3, 2),
                (11, 10),
                (10, 6),
                (2, 1),
                (1, 0),
                (6, 5),
                (10, 9),
                (0, 4),
                (4, 8)
            ]
        );
        Ok(())
    }

    #[test]
    fn the_selection_sets_how_many_dead_ends_there_are() -> Result<(), Box<dyn std::error::Error>> {
        let share = |selection| -> Result<f64, Box<dyn std::error::Error>> {
            let mut total = 0.0;
            for seed in 1..=5 {
                let generator = GrowingTree::new(selection);
                let maze = Maze::generate(SquareGrid::new(30, 30)?, &generator, Seed::new(seed))?;
                total += DeadEnds::share(&maze);
            }
            Ok(total / 5.0)
        };
        let (newest, mixed, random) = (
            share(Selection::Newest)?,
            share(Selection::Mixed)?,
            share(Selection::Random)?,
        );
        assert!(
            newest < mixed && mixed < random,
            "{newest} {mixed} {random}"
        );
        Ok(())
    }

    #[test]
    fn a_neighbor_outside_the_grid_is_not_used() -> Result<(), Box<dyn std::error::Error>> {
        check_ignores_outside_neighbors(&GrowingTree::default())
    }

    #[test]
    fn works_with_a_grid_that_is_not_square() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::generate(Ring(8), &GrowingTree::default(), Seed::new(2))?;
        assert!(maze.is_perfect());
        Ok(())
    }

    #[test]
    fn carves_only_the_part_it_can_reach() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::generate(Islands, &GrowingTree::default(), Seed::new(2))?;
        assert_eq!(maze.passage_count(), 1);
        assert!(!maze.is_perfect());
        Ok(())
    }
}
