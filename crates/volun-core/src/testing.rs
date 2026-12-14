use crate::{CellId, Generator, Grid, Rng, Step};

pub struct Chain;

impl<G: Grid> Generator<G> for Chain {
    fn steps(&self, grid: &G, _rng: Rng) -> impl Iterator<Item = Step> {
        let cells = u32::try_from(grid.cell_count()).unwrap_or(0);
        (1..cells)
            .map(|next| (CellId::new(next - 1), CellId::new(next)))
            .filter(move |(a, b)| grid.neighbors(*a).any(|other| other == *b))
            .map(|(a, b)| Step::Open(a, b))
    }
}

pub struct Shuffled;

impl<G: Grid> Generator<G> for Shuffled {
    fn steps(&self, grid: &G, mut rng: Rng) -> impl Iterator<Item = Step> {
        let mut steps: Vec<Step> = Chain.steps(grid, rng.clone()).collect();
        rng.shuffle(&mut steps);
        steps.into_iter()
    }
}

pub struct Coin;

impl<G: Grid> Generator<G> for Coin {
    fn steps(&self, grid: &G, mut rng: Rng) -> impl Iterator<Item = Step> {
        Chain
            .steps(grid, rng.clone())
            .filter(move |_| rng.index(2) == Some(0))
    }
}

pub struct Broken;

impl<G: Grid> Generator<G> for Broken {
    fn steps(&self, _grid: &G, _rng: Rng) -> impl Iterator<Item = Step> {
        [Step::Open(CellId::new(0), CellId::new(5))].into_iter()
    }
}

pub fn check_contract<A: Generator<crate::SquareGrid>>(
    generator: &A,
) -> Result<(), Box<dyn std::error::Error>> {
    use crate::{Maze, Seed, SquareGrid};

    for (width, height, seed) in [
        (1, 1, 0),
        (1, 7, 1),
        (7, 1, 2),
        (2, 2, 3),
        (9, 6, 4),
        (20, 15, 5),
    ] {
        let grid = SquareGrid::new(width, height)?;
        let seed = Seed::new(seed);
        let maze = Maze::generate(grid, generator, seed)?;
        assert!(maze.is_perfect(), "{width}x{height} is not perfect");
        assert_eq!(
            maze,
            Maze::generate(grid, generator, seed)?,
            "{width}x{height} changes"
        );

        let mut by_steps = Maze::new(grid);
        for step in generator.steps(&grid, Rng::new(seed)) {
            by_steps.apply(step)?;
        }
        assert_eq!(maze, by_steps, "{width}x{height} differs step by step");
    }
    let grid = SquareGrid::new(20, 15)?;
    let first = Maze::generate(grid, generator, Seed::new(1))?;
    let second = Maze::generate(grid, generator, Seed::new(2))?;
    assert_ne!(first, second, "two seeds give the same maze");
    Ok(())
}
