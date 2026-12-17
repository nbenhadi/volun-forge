use crate::union_find::UnionFind;
use crate::{CellId, Generator, Rng, SquareGrid, Step};

use super::at;

/// Eller's algorithm: it makes the maze one row at a time, and keeps only
/// that row.
///
/// Each cell of a row is in a set of cells that are joined. It joins two
/// neighbors of different sets, each time with the same chance. Then every
/// set opens at least one passage down, so that it goes on in the next row.
/// The last row joins every set that is still apart.
///
/// It visits each cell once. The memory it needs depends on the width of the
/// maze and not on its height, so a maze can be as tall as you want and still
/// be made in a small space.
///
/// It only works with [`SquareGrid`].
///
/// ```
/// use volun_core::generators::Eller;
/// use volun_core::{Maze, Seed, SquareGrid};
///
/// let maze = Maze::generate(SquareGrid::new(10, 10)?, &Eller, Seed::new(1))?;
/// assert!(maze.is_perfect());
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Eller;

impl Generator<SquareGrid> for Eller {
    fn steps(&self, grid: &SquareGrid, mut rng: Rng) -> impl Iterator<Item = Step> {
        let grid = *grid;
        let mut labels = columns(grid.width());
        (0..grid.height()).flat_map(move |y| row(grid, y, &mut labels, &mut rng))
    }
}

fn columns(width: u32) -> Vec<CellId> {
    (0..width).map(CellId::new).collect()
}

fn row(grid: SquareGrid, y: u32, labels: &mut Vec<CellId>, rng: &mut Rng) -> Vec<Step> {
    let mut sets = UnionFind::new(labels.len());
    let mut steps = join_neighbors(grid, y, labels, &mut sets, rng);
    if y + 1 < grid.height() {
        let (down, next) = choose_down(grid.width(), labels, &mut sets, rng);
        steps.extend(open_down(grid, y, &down));
        *labels = next;
    }
    steps
}

fn join_neighbors(
    grid: SquareGrid,
    y: u32,
    labels: &[CellId],
    sets: &mut UnionFind,
    rng: &mut Rng,
) -> Vec<Step> {
    let last = y + 1 == grid.height();
    let mut steps = Vec::new();
    for (x, pair) in (1..).zip(labels.windows(2)) {
        let (left, right) = (pair[0], pair[1]);
        if sets.find(left) != sets.find(right) && (last || rng.flip()) {
            sets.union(left, right);
            steps.push(Step::Open(at(grid, x - 1, y), at(grid, x, y)));
        }
    }
    steps
}

fn choose_down(
    width: u32,
    labels: &[CellId],
    sets: &mut UnionFind,
    rng: &mut Rng,
) -> (Vec<bool>, Vec<CellId>) {
    let mut down = vec![false; labels.len()];
    let mut next = columns(width);
    for group in groups(labels, sets) {
        let opened = opened_columns(&group, rng);
        let Some(&first) = opened.first() else {
            continue;
        };
        for column in opened {
            down[column.index()] = true;
            next[column.index()] = first;
        }
    }
    (down, next)
}

fn opened_columns(group: &[CellId], rng: &mut Rng) -> Vec<CellId> {
    let mut opened: Vec<CellId> = group.iter().copied().filter(|_| rng.flip()).collect();
    if opened.is_empty() {
        opened.extend(rng.choose(group));
    }
    opened
}

fn groups(labels: &[CellId], sets: &mut UnionFind) -> Vec<Vec<CellId>> {
    let mut slot_of_root = vec![None; labels.len()];
    let mut groups: Vec<Vec<CellId>> = Vec::new();
    for (column, &label) in (0..).map(CellId::new).zip(labels) {
        let Some(root) = sets.find(label) else {
            continue;
        };
        let slot = *slot_of_root[root.index()].get_or_insert(groups.len());
        if slot == groups.len() {
            groups.push(Vec::new());
        }
        groups[slot].push(column);
    }
    groups
}

fn open_down(grid: SquareGrid, y: u32, down: &[bool]) -> Vec<Step> {
    (0..grid.width())
        .zip(down)
        .filter(|(_, open)| **open)
        .map(|(x, _)| Step::Open(at(grid, x, y), at(grid, x, y + 1)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{check_contract, open_steps};
    use crate::{GridError, Maze, Seed};

    #[test]
    fn follows_the_contract_of_a_generator() -> Result<(), Box<dyn std::error::Error>> {
        check_contract(&Eller)
    }

    #[test]
    fn gives_the_reference_maze() -> Result<(), GridError> {
        assert_eq!(
            open_steps(&Eller, 4, 3, 7)?,
            [
                (2, 3),
                (0, 4),
                (1, 5),
                (3, 7),
                (6, 7),
                (4, 8),
                (5, 9),
                (6, 10),
                (7, 11),
                (8, 9),
                (9, 10)
            ]
        );
        Ok(())
    }

    #[test]
    fn gives_the_reference_maze_of_a_wider_grid() -> Result<(), GridError> {
        assert_eq!(
            open_steps(&Eller, 5, 4, 11)?,
            [
                (2, 3),
                (3, 4),
                (0, 5),
                (1, 6),
                (3, 8),
                (6, 7),
                (7, 8),
                (8, 9),
                (5, 10),
                (6, 11),
                (7, 12),
                (8, 13),
                (10, 11),
                (13, 14),
                (11, 16),
                (12, 17),
                (13, 18),
                (14, 19),
                (15, 16)
            ]
        );
        Ok(())
    }

    #[test]
    fn a_row_of_cells_is_one_corridor() -> Result<(), GridError> {
        assert_eq!(open_steps(&Eller, 4, 1, 7)?, [(0, 1), (1, 2), (2, 3)]);
        Ok(())
    }

    #[test]
    fn a_column_of_cells_is_one_corridor() -> Result<(), GridError> {
        assert_eq!(open_steps(&Eller, 1, 3, 7)?, [(0, 1), (1, 2)]);
        Ok(())
    }

    #[test]
    fn a_row_does_not_depend_on_the_rows_below_it() -> Result<(), GridError> {
        const WIDTH: u32 = 5;
        const ROWS_KEPT: usize = 2;
        let first_rows = |steps: Vec<(usize, usize)>| -> Vec<(usize, usize)> {
            let limit = ROWS_KEPT * WIDTH as usize;
            steps
                .into_iter()
                .filter(|(from, _)| *from < limit)
                .collect()
        };
        let short = first_rows(open_steps(&Eller, WIDTH, 3, 7)?);
        let tall = first_rows(open_steps(&Eller, WIDTH, 50, 7)?);
        assert_eq!(short, tall);
        Ok(())
    }

    #[test]
    fn makes_a_perfect_maze_of_every_small_size() -> Result<(), Box<dyn std::error::Error>> {
        for (width, height) in [(1, 1), (2, 2), (3, 7), (7, 3), (9, 9)] {
            for seed in 0..20 {
                let maze =
                    Maze::generate(SquareGrid::new(width, height)?, &Eller, Seed::new(seed))?;
                assert!(maze.is_perfect(), "{width}x{height} seed {seed}");
            }
        }
        Ok(())
    }
}
