use std::collections::VecDeque;

use crate::cell_set::CellSet;
use crate::{CellId, Generator, Grid, Maze, MazeError, Rng, Step};

use super::{neighbors_inside, pick};

// From about this many steps for each cell the dead ends match a uniform tree.
const DEFAULT_STEPS_PER_CELL: u32 = 30;

/// The origin shift algorithm: it moves the root of a tree over the cells.
///
/// The root moves one step at a time.
///
/// It starts with a tree and a root, the origin. Each step moves the origin to
/// a random neighbor and rewires the tree around it. After every step the
/// maze is still perfect, so the same steps can change a maze that already
/// exists. It makes a number of steps for each cell, and with more steps the
/// maze forgets the tree it started from.
///
/// Its mazes have no direction that they prefer, and about three cells in ten
/// are dead ends.
///
/// Each step takes the same time, so its time grows in proportion to the
/// number of cells.
///
/// It works with any grid. The cells it cannot reach are left closed.
///
/// ```
/// use volun_core::generators::OriginShift;
/// use volun_core::{Maze, Seed, SquareGrid};
///
/// let grid = SquareGrid::new(10, 10)?;
/// let maze = Maze::generate(grid, &OriginShift::default(), Seed::new(1))?;
/// assert!(maze.is_perfect());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OriginShift {
    steps_per_cell: u32,
}

impl OriginShift {
    /// Makes a generator that takes `steps_per_cell` steps for each cell.
    #[must_use]
    pub const fn new(steps_per_cell: u32) -> Self {
        Self { steps_per_cell }
    }

    /// Returns the number of steps for each cell.
    #[must_use]
    pub const fn steps_per_cell(self) -> u32 {
        self.steps_per_cell
    }
}

impl Default for OriginShift {
    fn default() -> Self {
        Self::new(DEFAULT_STEPS_PER_CELL)
    }
}

/// The tree that [`OriginShift`] keeps, and its origin.
///
/// Each cell but the origin has a parent: the next cell on the way to the
/// origin. A step of the tree moves the origin to a neighbor, and says which
/// passages of the maze to open and close so that the maze is the new tree.
///
/// ```
/// use volun_core::generators::OriginTree;
/// use volun_core::{Maze, Rng, Seed, SquareGrid};
///
/// let grid = SquareGrid::new(6, 6)?;
/// let mut tree = OriginTree::new(&grid).ok_or("the grid is empty")?;
/// let mut maze = Maze::new(grid);
/// for (a, b) in tree.passages() { maze.open(a, b)?; }
/// let mut rng = Rng::new(Seed::new(1));
/// let shifted = tree.shift(&grid, &mut rng).ok_or("no neighbor")?;
/// for step in shifted.steps() { maze.apply(step)?; }
/// assert!(maze.is_perfect());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OriginTree {
    parents: Vec<Option<CellId>>,
    origin: CellId,
}

/// A step of an [`OriginTree`]: the origin moved to a neighbor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Shifted {
    from: CellId,
    to: CellId,
    old: Option<CellId>,
}

impl OriginTree {
    /// Makes the tree that [`OriginShift`] starts with, or `None` if the grid is empty.
    ///
    /// It reaches every cell from the last one, the origin.
    #[must_use]
    pub fn new<G: Grid>(grid: &G) -> Option<Self> {
        let count = grid.cell_count();
        let origin = CellId::new(u32::try_from(count.checked_sub(1)?).ok()?);
        let parents = grow(count, origin, |cell| neighbors_inside(grid, cell));
        Some(Self { parents, origin })
    }

    /// Makes the tree of a perfect maze, with `origin` as its origin.
    ///
    /// # Errors
    ///
    /// Returns [`MazeError::OutsideGrid`] when `origin` is not in the grid,
    /// and [`MazeError::NotPerfect`] when the maze is not a spanning tree.
    pub fn from_maze<G: Grid>(maze: &Maze<G>, origin: CellId) -> Result<Self, MazeError> {
        if !maze.grid().contains(origin) {
            return Err(MazeError::OutsideGrid);
        }
        if !maze.is_perfect() {
            return Err(MazeError::NotPerfect);
        }
        let parents = grow(maze.grid().cell_count(), origin, |cell| maze.passages(cell));
        Ok(Self { parents, origin })
    }

    /// Returns the origin.
    #[must_use]
    pub const fn origin(&self) -> CellId {
        self.origin
    }

    /// Returns the passages of the tree, each as a cell and its parent.
    ///
    /// They come in the order of the number of the cell.
    pub fn passages(&self) -> impl Iterator<Item = (CellId, CellId)> {
        self.parents
            .iter()
            .enumerate()
            .filter_map(|(index, parent)| {
                let cell = CellId::new(u32::try_from(index).ok()?);
                Some((cell, (*parent)?))
            })
    }

    /// Moves the origin to a random neighbor and rewires the tree.
    ///
    /// It returns `None` when the origin has no neighbor.
    pub fn shift<G: Grid>(&mut self, grid: &G, rng: &mut Rng) -> Option<Shifted> {
        let from = self.origin;
        let to = pick(|| neighbors_inside(grid, from), rng)?;
        let old = self.parents.get_mut(to.index())?.take();
        *self.parents.get_mut(from.index())? = Some(to);
        self.origin = to;
        Some(Shifted { from, to, old })
    }
}

impl Shifted {
    /// Returns the steps that turn the maze of the tree before into the one after.
    ///
    /// There is none when the passage was there already.
    pub fn steps(self) -> impl Iterator<Item = Step> {
        let moved = self.old != Some(self.from);
        [
            moved.then_some(Step::Open(self.from, self.to)),
            self.old
                .filter(|_| moved)
                .map(|parent| Step::Close(self.to, parent)),
        ]
        .into_iter()
        .flatten()
    }
}

impl<G: Grid> Generator<G> for OriginShift {
    fn steps(&self, grid: &G, rng: Rng) -> impl Iterator<Item = Step> {
        let mut tree = OriginTree::new(grid);
        let opens: Vec<Step> = tree
            .iter()
            .flat_map(OriginTree::passages)
            .map(|(cell, parent)| Step::Open(cell, parent))
            .collect();
        let per_cell = usize::try_from(self.steps_per_cell).unwrap_or(usize::MAX);
        let total = grid.cell_count().saturating_mul(per_cell);
        let mut rng = rng;
        let shifts = (0..total)
            .map_while(move |_| tree.as_mut()?.shift(grid, &mut rng))
            .flat_map(Shifted::steps);
        opens.into_iter().chain(shifts)
    }
}

fn grow<I: Iterator<Item = CellId>>(
    count: usize,
    root: CellId,
    next: impl Fn(CellId) -> I,
) -> Vec<Option<CellId>> {
    let mut parents = vec![None; count];
    let mut reached = CellSet::new(count);
    reached.insert(root);
    let mut queue = VecDeque::from([root]);
    while let Some(cell) = queue.pop_front() {
        for other in next(cell) {
            if reached.insert(other)
                && let Some(parent) = parents.get_mut(other.index())
            {
                *parent = Some(cell);
                queue.push_back(other);
            }
        }
    }
    parents
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{DeadEnds, Outside, check_contract, close_step, id, open_step};
    use crate::{GridError, Seed, SquareGrid};

    fn steps_of(
        generator: OriginShift,
        width: u32,
        height: u32,
        seed: u64,
    ) -> Result<Vec<Step>, GridError> {
        let grid = SquareGrid::new(width, height)?;
        Ok(generator.steps(&grid, Rng::new(Seed::new(seed))).collect())
    }

    fn mean_dead_ends(
        generator: OriginShift,
        side: u32,
    ) -> Result<f64, Box<dyn std::error::Error>> {
        const MAZES: u32 = 40;
        let grid = SquareGrid::new(side, side)?;
        let mut total = 0.0;
        for seed in 0..MAZES {
            let maze = Maze::generate(grid, &generator, Seed::new(u64::from(seed)))?;
            total += DeadEnds::share(&maze);
        }
        Ok(total / f64::from(MAZES))
    }

    #[test]
    fn follows_the_contract_of_a_generator() -> Result<(), Box<dyn std::error::Error>> {
        check_contract(&OriginShift::default())
    }

    #[test]
    fn makes_the_tree_it_starts_with_when_it_takes_no_step() -> Result<(), GridError> {
        assert_eq!(
            steps_of(OriginShift::new(0), 4, 3, 7)?,
            [
                open_step(0, 1),
                open_step(1, 2),
                open_step(2, 3),
                open_step(3, 7),
                open_step(4, 5),
                open_step(5, 6),
                open_step(6, 7),
                open_step(7, 11),
                open_step(8, 9),
                open_step(9, 10),
                open_step(10, 11),
            ]
        );
        Ok(())
    }

    #[test]
    fn gives_the_reference_steps_of_a_small_maze() -> Result<(), GridError> {
        let steps = steps_of(OriginShift::new(2), 4, 3, 7)?;
        assert_eq!(
            steps[11..],
            [
                open_step(10, 6),
                close_step(6, 7),
                open_step(6, 7),
                close_step(7, 11),
                open_step(5, 1),
                close_step(1, 2),
                open_step(1, 2),
                close_step(2, 3),
                open_step(2, 6),
                close_step(6, 5),
                open_step(6, 5),
                close_step(5, 1),
                open_step(4, 8),
                close_step(8, 9),
                open_step(7, 11),
                close_step(11, 10),
            ]
        );
        Ok(())
    }

    #[test]
    fn has_the_dead_ends_of_a_uniform_tree_with_its_default_steps()
    -> Result<(), Box<dyn std::error::Error>> {
        let share = mean_dead_ends(OriginShift::default(), 30)?;
        assert!((0.27..0.31).contains(&share), "{share}");
        Ok(())
    }

    #[test]
    fn keeps_the_shape_of_the_start_with_few_steps() -> Result<(), Box<dyn std::error::Error>> {
        let share = mean_dead_ends(OriginShift::new(1), 30)?;
        assert!(share < 0.2, "{share}");
        Ok(())
    }

    #[test]
    fn leaves_out_the_neighbors_that_are_not_in_the_grid() -> Result<(), Box<dyn std::error::Error>>
    {
        let generator = OriginShift::default();
        let steps: Vec<Step> = generator.steps(&Outside, Rng::new(Seed::new(1))).collect();
        assert!(steps.iter().all(|step| matches!(step, Step::Open(a, b) | Step::Close(a, b) if a.index() < 4 && b.index() < 4)));
        assert!(Maze::generate(Outside, &generator, Seed::new(1))?.is_perfect());
        Ok(())
    }

    #[test]
    fn takes_the_number_of_steps_it_is_given() {
        assert_eq!(OriginShift::new(5).steps_per_cell(), 5);
        assert_eq!(
            OriginShift::default().steps_per_cell(),
            DEFAULT_STEPS_PER_CELL
        );
    }

    #[test]
    fn the_tree_starts_at_the_last_cell() -> Result<(), GridError> {
        let tree = OriginTree::new(&SquareGrid::new(4, 3)?);
        assert_eq!(tree.as_ref().map(OriginTree::origin), Some(id(11)));
        assert_eq!(tree.map(|tree| tree.passages().count()), Some(11));
        Ok(())
    }

    #[test]
    fn an_empty_grid_has_no_tree() {
        assert_eq!(OriginTree::new(&crate::testing::Line(0)), None);
    }

    #[test]
    fn moving_to_a_child_keeps_the_passage() -> Result<(), GridError> {
        let grid = SquareGrid::new(2, 1)?;
        let mut tree = OriginTree::new(&grid).ok_or(GridError::Empty)?;
        let shifted = tree.shift(&grid, &mut Rng::new(Seed::new(1)));
        assert_eq!(shifted.map(|shifted| shifted.steps().count()), Some(0));
        assert_eq!(tree.origin(), id(0));
        assert_eq!(tree.passages().collect::<Vec<_>>(), [(id(1), id(0))]);
        Ok(())
    }

    #[test]
    fn a_cell_without_neighbors_cannot_move_the_origin() -> Result<(), GridError> {
        let grid = SquareGrid::new(1, 1)?;
        let mut tree = OriginTree::new(&grid).ok_or(GridError::Empty)?;
        assert_eq!(tree.shift(&grid, &mut Rng::new(Seed::new(1))), None);
        Ok(())
    }

    #[test]
    fn the_tree_of_a_perfect_maze_points_to_the_origin() -> Result<(), Box<dyn std::error::Error>> {
        let mut maze = Maze::new(SquareGrid::new(3, 1)?);
        maze.open(id(0), id(1))?;
        maze.open(id(1), id(2))?;
        let tree = OriginTree::from_maze(&maze, id(0))?;
        assert_eq!(tree.origin(), id(0));
        assert_eq!(
            tree.passages().collect::<Vec<_>>(),
            [(id(1), id(0)), (id(2), id(1))]
        );
        Ok(())
    }

    #[test]
    fn the_tree_of_a_maze_that_is_not_perfect_is_an_error() -> Result<(), Box<dyn std::error::Error>>
    {
        let maze = Maze::new(SquareGrid::new(3, 1)?);
        assert_eq!(
            OriginTree::from_maze(&maze, id(0)),
            Err(MazeError::NotPerfect)
        );
        Ok(())
    }

    #[test]
    fn an_origin_outside_the_grid_is_an_error() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::generate(
            SquareGrid::new(3, 1)?,
            &OriginShift::default(),
            Seed::new(1),
        )?;
        assert_eq!(
            OriginTree::from_maze(&maze, id(3)),
            Err(MazeError::OutsideGrid)
        );
        Ok(())
    }
}
