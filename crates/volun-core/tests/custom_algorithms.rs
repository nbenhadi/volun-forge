//! Algorithms written outside the crate, with the public API only.

use std::collections::VecDeque;

use volun_core::{
    CellId, Generator, Grid, GridError, Maze, MazeError, Rng, Seed, Solution, Solver, SquareGrid,
    Step,
};

struct DepthFirst;

impl<G: Grid> Generator<G> for DepthFirst {
    fn steps(&self, grid: &G, mut rng: Rng) -> impl Iterator<Item = Step> {
        let mut seen = vec![false; grid.cell_count()];
        let mut stack = Vec::new();
        if grid.cell_count() > 0 {
            seen[0] = true;
            stack.push(CellId::new(0));
        }
        std::iter::from_fn(move || {
            while let Some(&cell) = stack.last() {
                let free: Vec<CellId> = grid
                    .neighbors(cell)
                    .filter(|next| !seen[next.index()])
                    .collect();
                if let Some(next) = rng
                    .index(free.len())
                    .and_then(|pick| free.get(pick).copied())
                {
                    seen[next.index()] = true;
                    stack.push(next);
                    return Some(Step::Open(cell, next));
                }
                stack.pop();
            }
            None
        })
    }
}

struct Breadth;

impl<G: Grid> Solver<G> for Breadth {
    fn solve(&self, maze: &Maze<G>, from: CellId, to: CellId) -> Solution {
        let grid = maze.grid();
        if !grid.contains(from) || !grid.contains(to) {
            return Solution::new(Vec::new(), None);
        }
        let mut seen = vec![false; grid.cell_count()];
        let mut parent: Vec<Option<CellId>> = vec![None; grid.cell_count()];
        let mut visited = Vec::new();
        let mut queue = VecDeque::from([from]);
        seen[from.index()] = true;
        while let Some(cell) = queue.pop_front() {
            visited.push(cell);
            if cell == to {
                let mut path = vec![to];
                let mut at = to;
                while let Some(previous) = parent[at.index()] {
                    path.push(previous);
                    at = previous;
                }
                path.reverse();
                return Solution::new(visited, Some(path));
            }
            for next in maze.passages(cell) {
                if !seen[next.index()] {
                    seen[next.index()] = true;
                    parent[next.index()] = Some(cell);
                    queue.push_back(next);
                }
            }
        }
        Solution::new(visited, None)
    }
}

fn square(
    width: u32,
    height: u32,
    seed: u64,
) -> Result<Maze<SquareGrid>, Box<dyn std::error::Error>> {
    let grid = SquareGrid::new(width, height)?;
    Ok(Maze::generate(grid, &DepthFirst, Seed::new(seed))?)
}

#[test]
fn an_outside_generator_makes_perfect_mazes() -> Result<(), Box<dyn std::error::Error>> {
    for (width, height, seed) in [(1, 1, 0), (2, 2, 1), (7, 5, 2), (30, 20, 3), (1, 9, 4)] {
        assert!(square(width, height, seed)?.is_perfect());
    }
    Ok(())
}

#[test]
fn an_outside_generator_is_deterministic() -> Result<(), Box<dyn std::error::Error>> {
    assert_eq!(square(8, 8, 5)?, square(8, 8, 5)?);
    assert_ne!(square(8, 8, 5)?, square(8, 8, 6)?);
    Ok(())
}

#[test]
fn an_outside_generator_gives_one_step_for_each_passage() -> Result<(), GridError> {
    let grid = SquareGrid::new(6, 4)?;
    let steps = DepthFirst.steps(&grid, Rng::new(Seed::new(1))).count();
    assert_eq!(steps, 6 * 4 - 1);
    Ok(())
}

#[test]
fn an_outside_solver_finds_the_path() -> Result<(), Box<dyn std::error::Error>> {
    let maze = square(10, 10, 7)?;
    let (from, to) = (CellId::new(0), CellId::new(99));
    let solution = Breadth.solve(&maze, from, to);
    let path = solution.path().ok_or("the maze is perfect")?;
    assert_eq!(path.first(), Some(&from));
    assert_eq!(path.last(), Some(&to));
    assert!(path.windows(2).all(|pair| maze.is_open(pair[0], pair[1])));
    assert_eq!(solution.visited().last(), Some(&to));
    assert!(path.iter().all(|cell| solution.visited().contains(cell)));
    Ok(())
}

#[test]
fn an_outside_solver_says_when_there_is_no_path() -> Result<(), GridError> {
    let maze = Maze::new(SquareGrid::new(2, 2)?);
    let solution = Breadth.solve(&maze, CellId::new(0), CellId::new(3));
    assert_eq!(solution.path(), None);
    assert_eq!(solution.visited(), [CellId::new(0)]);
    Ok(())
}

#[test]
fn an_outside_solver_has_nothing_to_do_outside_the_grid() -> Result<(), GridError> {
    let maze = Maze::new(SquareGrid::new(2, 2)?);
    let solution = Breadth.solve(&maze, CellId::new(0), CellId::new(9));
    assert_eq!(solution.path(), None);
    assert_eq!(solution.visited(), Vec::<CellId>::new());
    Ok(())
}

#[test]
fn the_error_of_a_step_can_be_matched_outside_the_crate() -> Result<(), GridError> {
    let mut maze = Maze::new(SquareGrid::new(2, 2)?);
    let error = maze.apply(Step::Open(CellId::new(0), CellId::new(3)));
    assert!(matches!(error, Err(MazeError::NotNeighbors)));
    Ok(())
}
