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

pub struct OpenAll;

impl<G: Grid> Generator<G> for OpenAll {
    fn steps(&self, _grid: &G, _rng: Rng) -> impl Iterator<Item = Step> {
        std::iter::empty()
    }

    fn starts_open(&self) -> bool {
        true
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

        let mut by_steps = Maze::initial(grid, generator)?;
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

/// A grid in a circle: every cell touches the next one and the previous one.
pub struct Ring(pub u32);

impl Grid for Ring {
    fn cell_count(&self) -> usize {
        self.0 as usize
    }

    fn neighbors(&self, cell: CellId) -> impl Iterator<Item = CellId> {
        let count = self.0;
        let index = u32::try_from(cell.index()).unwrap_or(u32::MAX);
        let inside = index < count;
        [
            (index + 1) % count.max(1),
            (index + count.max(1) - 1) % count.max(1),
        ]
        .into_iter()
        .filter(move |_| inside)
        .map(CellId::new)
    }
}

/// A grid of two separate pairs of cells: 0 with 1, and 2 with 3.
pub struct Islands;

impl Grid for Islands {
    fn cell_count(&self) -> usize {
        4
    }

    fn neighbors(&self, cell: CellId) -> impl Iterator<Item = CellId> {
        [(0, 1), (1, 0), (2, 3), (3, 2)]
            .into_iter()
            .filter(move |(from, _)| *from == cell.index())
            .map(|(_, to)| CellId::new(to))
    }
}

pub struct DeadEnds;

impl DeadEnds {
    /// The share of the cells that have a single passage.
    pub fn share<G: Grid>(maze: &crate::Maze<G>) -> f64 {
        let cells = u32::try_from(maze.grid().cell_count()).unwrap_or(0);
        let dead: u32 = (0..cells)
            .filter(|cell| maze.passages(CellId::new(*cell)).count() == 1)
            .map(|_| 1)
            .sum();
        f64::from(dead) / f64::from(cells)
    }
}
