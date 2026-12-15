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
    /// The number of cells that have a single passage.
    pub fn count<G: Grid>(maze: &crate::Maze<G>) -> u32 {
        u32::try_from(maze.dead_ends().count()).unwrap_or(u32::MAX)
    }

    /// The share of the cells that have a single passage.
    pub fn share<G: Grid>(maze: &crate::Maze<G>) -> f64 {
        let cells = u32::try_from(maze.grid().cell_count()).unwrap_or(0);
        f64::from(Self::count(maze)) / f64::from(cells)
    }
}

/// The most passages in a straight line that are closed, one after the other.
pub fn longest_straight_wall(maze: &crate::Maze<crate::SquareGrid>) -> u32 {
    let grid = maze.grid();
    let (width, height) = (grid.width(), grid.height());
    let closed = |a: (u32, u32), b: (u32, u32)| match (grid.cell(a.0, a.1), grid.cell(b.0, b.1)) {
        (Some(a), Some(b)) => !maze.is_open(a, b),
        _ => false,
    };
    let mut longest = 0;
    for column in 1..width {
        let mut run = 0;
        for row in 0..height {
            run = if closed((column - 1, row), (column, row)) {
                run + 1
            } else {
                0
            };
            longest = longest.max(run);
        }
    }
    for row in 1..height {
        let mut run = 0;
        for column in 0..width {
            run = if closed((column, row - 1), (column, row)) {
                run + 1
            } else {
                0
            };
            longest = longest.max(run);
        }
    }
    longest
}

/// The distance in steps from `from` to every cell, worked out in the slowest
/// and simplest way, so that it does not depend on any solver.
pub fn reference_distances<G: Grid>(maze: &crate::Maze<G>, from: CellId) -> Vec<u32> {
    let cells = maze.grid().cell_count();
    let mut distance = vec![u32::MAX; cells];
    if let Some(start) = distance.get_mut(from.index()) {
        *start = 0;
    }
    let mut changed = true;
    while changed {
        changed = false;
        for a in (0..cells).filter_map(|cell| u32::try_from(cell).ok()) {
            let here = distance[a as usize];
            if here == u32::MAX {
                continue;
            }
            for b in maze.passages(CellId::new(a)) {
                if here + 1 < distance[b.index()] {
                    distance[b.index()] = here + 1;
                    changed = true;
                }
            }
        }
    }
    distance
}

/// A maze with loops: a perfect one with a quarter of the walls taken down.
pub fn loopy(
    width: u32,
    height: u32,
    seed: u64,
) -> Result<crate::Maze<crate::SquareGrid>, Box<dyn std::error::Error>> {
    use crate::{Maze, Seed, SquareGrid, Wilson};

    let grid = SquareGrid::new(width, height)?;
    let mut maze = Maze::generate(grid, &Wilson, Seed::new(seed))?;
    let mut rng = Rng::new(Seed::new(seed + 1000));
    for (a, b) in grid.edges() {
        if rng.flip() && rng.flip() {
            maze.open(a, b)?;
        }
    }
    Ok(maze)
}

pub fn check_solver_contract<S: crate::Solver<crate::SquareGrid>>(
    solver: &S,
) -> Result<(), Box<dyn std::error::Error>> {
    use crate::{Maze, SquareGrid};

    for seed in 0..40 {
        let maze = loopy(12, 9, seed)?;
        for (from, to) in [(0, 107), (5, 60), (30, 30), (100, 3), (53, 54)] {
            let (from, to) = (CellId::new(from), CellId::new(to));
            let solution = solver.solve(&maze, from, to);
            let path = solution.path().ok_or("a maze with loops is connected")?;
            let distance = reference_distances(&maze, from)[to.index()];
            let what = format!("seed {seed}, {} to {}", from.index(), to.index());
            assert_eq!(path.first(), Some(&from), "{what}");
            assert_eq!(path.last(), Some(&to), "{what}");
            assert!(
                path.windows(2).all(|pair| maze.is_open(pair[0], pair[1])),
                "{what}"
            );
            assert_eq!(
                u32::try_from(path.len())?,
                distance + 1,
                "{what}: not the shortest"
            );
            let visited = solution.visited();
            assert_eq!(visited.first(), Some(&from), "{what}");
            assert!(path.iter().all(|cell| visited.contains(cell)), "{what}");
            let mut sorted: Vec<_> = visited.iter().map(|cell| cell.index()).collect();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), visited.len(), "{what}: visited twice");
        }
    }

    let closed = Maze::new(SquareGrid::new(3, 3)?);
    let apart = solver.solve(&closed, CellId::new(0), CellId::new(8));
    assert_eq!(apart.path(), None);
    let outside = solver.solve(&closed, CellId::new(0), CellId::new(9));
    assert_eq!(outside.path(), None);
    let outside = solver.solve(&closed, CellId::new(9), CellId::new(0));
    assert_eq!(outside.path(), None);
    Ok(())
}

/// A grid that breaks the contract: it has the four cells of a chain, and it also gives a neighbor
/// that is not in the grid.
pub struct Outside;

impl Grid for Outside {
    fn cell_count(&self) -> usize {
        4
    }

    fn neighbors(&self, cell: CellId) -> impl Iterator<Item = CellId> {
        let neighbors: &[u32] = match cell.index() {
            0 => &[1, 9],
            1 => &[0, 2],
            2 => &[1, 3],
            3 => &[2],
            9 => &[0],
            _ => &[],
        };
        neighbors.iter().copied().map(CellId::new)
    }
}
