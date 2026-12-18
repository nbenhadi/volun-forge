use crate::{CellId, Generator, Grid, Rng};

pub(crate) fn check_contract<A: Generator<crate::SquareGrid>>(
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

pub(crate) struct DeadEnds;

impl DeadEnds {
    /// The number of cells that have a single passage.
    pub(crate) fn count<G: Grid>(maze: &crate::Maze<G>) -> u32 {
        u32::try_from(maze.dead_ends().count()).unwrap_or(u32::MAX)
    }

    /// The share of the cells that have a single passage.
    pub(crate) fn share<G: Grid>(maze: &crate::Maze<G>) -> f64 {
        let cells = u32::try_from(maze.grid().cell_count()).unwrap_or(0);
        f64::from(Self::count(maze)) / f64::from(cells)
    }
}

/// The most passages in a straight line that are closed, one after the other.
pub(crate) fn longest_straight_wall(maze: &crate::Maze<crate::SquareGrid>) -> u32 {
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
pub(crate) fn reference_distances<G: Grid>(maze: &crate::Maze<G>, from: CellId) -> Vec<u32> {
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
pub(crate) fn loopy(
    width: u32,
    height: u32,
    seed: u64,
) -> Result<crate::Maze<crate::SquareGrid>, Box<dyn std::error::Error>> {
    use crate::generators::Wilson;
    use crate::{Maze, Seed, SquareGrid};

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

pub(crate) enum Paths {
    Shortest,
    Any,
}

pub(crate) fn check_solver_contract<S: crate::Solver<crate::SquareGrid>>(
    solver: &S,
) -> Result<(), Box<dyn std::error::Error>> {
    check_paths(solver, &Paths::Shortest)
}

pub(crate) fn check_path_contract<S: crate::Solver<crate::SquareGrid>>(
    solver: &S,
) -> Result<(), Box<dyn std::error::Error>> {
    check_paths(solver, &Paths::Any)
}

fn check_paths<S: crate::Solver<crate::SquareGrid>>(
    solver: &S,
    paths: &Paths,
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
            let steps = u32::try_from(path.len())?;
            match paths {
                Paths::Shortest => assert_eq!(steps, distance + 1, "{what}: not the shortest"),
                Paths::Any => assert!(steps > distance, "{what}: shorter than the shortest"),
            }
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

/// A generator for any grid must leave out a neighbor that is not in the grid, and still make a
/// perfect maze with the cells that are.
pub(crate) fn check_ignores_outside_neighbors<A: Generator<super::Outside>>(
    generator: &A,
) -> Result<(), Box<dyn std::error::Error>> {
    use crate::{Maze, Seed, Step};

    let steps: Vec<Step> = generator
        .steps(&super::Outside, Rng::new(Seed::new(1)))
        .take(100)
        .collect();
    assert_eq!(steps.len(), 3);
    assert!(
        steps
            .iter()
            .all(|step| matches!(step, Step::Open(a, b) if a.index() < 4 && b.index() < 4))
    );
    assert!(Maze::generate(super::Outside, generator, Seed::new(1))?.is_perfect());
    Ok(())
}

pub(crate) fn check_grid_contract<G: Grid>(grid: &G) {
    for cell in grid.cells() {
        let neighbors: Vec<CellId> = grid.neighbors(cell).collect();
        assert!(neighbors.len() <= 8, "{cell:?} has too many neighbors");
        assert_eq!(neighbors, grid.neighbors(cell).collect::<Vec<_>>());
        for (position, neighbor) in neighbors.iter().enumerate() {
            assert!(grid.contains(*neighbor), "{cell:?} points outside");
            assert_ne!(*neighbor, cell, "{cell:?} is its own neighbor");
            assert!(
                !neighbors[..position].contains(neighbor),
                "{cell:?} has {neighbor:?} twice"
            );
            assert!(
                grid.neighbors(*neighbor).any(|back| back == cell),
                "{neighbor:?} does not give {cell:?} back"
            );
        }
    }
    assert!(grid.is_connected());
}

pub(crate) fn check_every_generic_generator<G: Grid + Copy + PartialEq + std::fmt::Debug>(
    grid: G,
) -> Result<(), Box<dyn std::error::Error>> {
    use crate::generators::{
        AldousBroder, DepthFirst, GrowingTree, HuntAndKill, Kruskal, OriginShift, Prim, Selection,
        Wilson,
    };

    check_generic(grid, &AldousBroder)?;
    check_generic(grid, &DepthFirst)?;
    check_generic(grid, &HuntAndKill)?;
    check_generic(grid, &Kruskal)?;
    check_generic(grid, &OriginShift::default())?;
    check_generic(grid, &Prim)?;
    check_generic(grid, &Wilson)?;
    for selection in [Selection::Newest, Selection::Random, Selection::Mixed] {
        check_generic(grid, &GrowingTree::new(selection))?;
    }
    Ok(())
}

fn check_generic<G: Grid + Copy + PartialEq + std::fmt::Debug, A: Generator<G>>(
    grid: G,
    generator: &A,
) -> Result<(), Box<dyn std::error::Error>> {
    use crate::solvers::{BidirectionalBreadthFirst, BreadthFirst, DepthFirst, Dijkstra, UnitCost};
    use crate::{Maze, Seed};

    for seed in 0..3 {
        let maze = Maze::generate(grid, generator, Seed::new(seed))?;
        assert!(maze.is_perfect(), "seed {seed} is not perfect");
        assert_eq!(maze, Maze::generate(grid, generator, Seed::new(seed))?);
        let (from, to) = (maze.entry(), maze.exit());
        let expected = maze.solve(&BreadthFirst, from, to);
        let path = expected.path().ok_or("a perfect maze has a path")?;
        assert_eq!(path.first(), Some(&from));
        assert_eq!(path.last(), Some(&to));
        assert!(path.windows(2).all(|pair| maze.is_open(pair[0], pair[1])));
        for solution in [
            maze.solve(&DepthFirst, from, to),
            maze.solve(&BidirectionalBreadthFirst, from, to),
            maze.solve(&Dijkstra::new(UnitCost), from, to),
        ] {
            assert_eq!(solution.path(), Some(path));
        }
    }
    Ok(())
}
