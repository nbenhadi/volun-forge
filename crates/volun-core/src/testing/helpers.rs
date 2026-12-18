use std::collections::BTreeMap;

use crate::generators::DepthFirst;
use crate::{CellId, Generator, Grid, GridError, Maze, Rng, Seed, SquareGrid, Step};

pub(crate) type Counts = BTreeMap<Vec<Vec<usize>>, u32>;

pub(crate) fn id(index: u32) -> CellId {
    CellId::new(index)
}

pub(crate) fn cells(numbers: &[u32]) -> Vec<CellId> {
    numbers.iter().copied().map(CellId::new).collect()
}

pub(crate) fn indexes(cells: impl Iterator<Item = CellId>) -> Vec<usize> {
    cells.map(CellId::index).collect()
}

// Many tests have a result worked out by hand or with another program for this maze.
pub(crate) fn reference_maze() -> Result<Maze<SquareGrid>, Box<dyn std::error::Error>> {
    Ok(Maze::generate(
        SquareGrid::new(4, 3)?,
        &DepthFirst,
        Seed::new(7),
    )?)
}

pub(crate) fn open_maze(
    width: u32,
    height: u32,
    passages: &[(u32, u32)],
) -> Result<Maze<SquareGrid>, Box<dyn std::error::Error>> {
    let mut maze = Maze::new(SquareGrid::new(width, height)?);
    for &(a, b) in passages {
        maze.open(id(a), id(b))?;
    }
    Ok(maze)
}

fn pairs<A: Generator<SquareGrid>>(
    generator: &A,
    width: u32,
    height: u32,
    seed: u64,
    wanted: fn(Step) -> Option<(CellId, CellId)>,
) -> Result<Vec<(usize, usize)>, GridError> {
    let grid = SquareGrid::new(width, height)?;
    Ok(generator
        .steps(&grid, Rng::new(Seed::new(seed)))
        .filter_map(wanted)
        .map(|(a, b)| (a.index(), b.index()))
        .collect())
}

pub(crate) fn open_steps<A: Generator<SquareGrid>>(
    generator: &A,
    width: u32,
    height: u32,
    seed: u64,
) -> Result<Vec<(usize, usize)>, GridError> {
    pairs(generator, width, height, seed, |step| match step {
        Step::Open(a, b) => Some((a, b)),
        Step::Close(..) => None,
    })
}

pub(crate) fn close_steps<A: Generator<SquareGrid>>(
    generator: &A,
    width: u32,
    height: u32,
    seed: u64,
) -> Result<Vec<(usize, usize)>, GridError> {
    pairs(generator, width, height, seed, |step| match step {
        Step::Close(a, b) => Some((a, b)),
        Step::Open(..) => None,
    })
}

pub(crate) fn how_often_each_maze_appears<A: Generator<SquareGrid>>(
    generator: &A,
    width: u32,
    height: u32,
    tries: u64,
) -> Result<Counts, Box<dyn std::error::Error>> {
    let mut counts = Counts::new();
    for seed in 0..tries {
        let maze = Maze::generate(SquareGrid::new(width, height)?, generator, Seed::new(seed))?;
        let key = maze
            .grid()
            .cells()
            .map(|cell| maze.passages(cell).map(CellId::index).collect())
            .collect();
        *counts.entry(key).or_insert(0) += 1;
    }
    Ok(counts)
}

pub(crate) fn open_step(first: u32, second: u32) -> Step {
    Step::Open(id(first), id(second))
}

pub(crate) fn close_step(first: u32, second: u32) -> Step {
    Step::Close(id(first), id(second))
}
