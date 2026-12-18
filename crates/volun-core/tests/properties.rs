//! Properties that must hold for any size, seed and share, checked with random cases.

use std::fmt::Display;
use std::ops::RangeInclusive;

use proptest::prelude::*;
use proptest::sample::select;
use proptest::test_runner::TestCaseError;
use volun_core::generators::{
    AldousBroder, BinaryTree, DepthFirst, Eller, GrowingTree, HuntAndKill, Kruskal, OriginShift,
    OriginTree, Prim, RecursiveDivision, Sidewinder, Wilson,
};
use volun_core::solvers::DepthFirst as DepthFirstSolver;
use volun_core::solvers::{
    AStar, BidirectionalBreadthFirst, BreadthFirst, Dijkstra, FlowField, GreedyBestFirst, Hand,
    NoHeuristic, WallFollower,
};
use volun_core::{
    Algorithm, CellId, Generator, Grid, GridKind, GridSize, HexagonalGrid, Limits, Maze, MazeError,
    Percent, PolarGrid, Rng, Seed, ShareCode, ShareCodeError, Solver, SquareGrid, Target,
    ToroidalGrid, TriangularGrid,
};

fn build_on_its_grid(code: &ShareCode, limits: Limits) -> Result<usize, ShareCodeError> {
    Ok(match code.grid() {
        GridKind::Toroidal => code
            .build_with_limits::<ToroidalGrid>(limits)?
            .grid()
            .cell_count(),
        GridKind::Hexagonal => code
            .build_with_limits::<HexagonalGrid>(limits)?
            .grid()
            .cell_count(),
        GridKind::Triangular => code
            .build_with_limits::<TriangularGrid>(limits)?
            .grid()
            .cell_count(),
        GridKind::Polar => code
            .build_with_limits::<PolarGrid>(limits)?
            .grid()
            .cell_count(),
        _ => code
            .build_with_limits::<SquareGrid>(limits)?
            .grid()
            .cell_count(),
    })
}

fn size_of_grid(grid: GridKind, width: u32, height: u32) -> GridSize {
    if grid == GridKind::Polar {
        GridSize::Rings(width)
    } else {
        GridSize::Rectangle { width, height }
    }
}

fn fail<E: Display>(error: E) -> TestCaseError {
    TestCaseError::fail(error.to_string())
}

fn perfect(
    algorithm: Algorithm,
    width: u32,
    height: u32,
    seed: u64,
) -> Result<Maze<SquareGrid>, TestCaseError> {
    ShareCode::new(algorithm, width, height, Seed::new(seed), Percent::NONE)
        .build::<SquareGrid>()
        .map_err(fail)
}

// The integration tests cannot use the module `testing`, which only exists for the unit tests.
fn loopy(width: u32, height: u32, seed: u64) -> Result<Maze<SquareGrid>, TestCaseError> {
    let grid = SquareGrid::new(width, height).map_err(fail)?;
    let mut maze = Maze::generate(grid, &Wilson, Seed::new(seed)).map_err(fail)?;
    let mut rng = Rng::new(Seed::new(seed.wrapping_add(1)));
    for (a, b) in grid.edges() {
        if rng.flip() && rng.flip() {
            maze.open(a, b).map_err(fail)?;
        }
    }
    Ok(maze)
}

fn with_target(
    width: u32,
    height: u32,
    seed: u64,
    steps: &RangeInclusive<usize>,
) -> Result<Result<Maze<SquareGrid>, MazeError>, TestCaseError> {
    let grid = SquareGrid::new(width, height).map_err(fail)?;
    let target = Target::new()
        .with_solution_length(steps.clone())
        .with_attempts(20);
    Ok(Maze::builder(grid)
        .generator(DepthFirst)
        .seed(seed)
        .target(target)
        .build())
}

fn cell(grid: SquareGrid, number: u32) -> CellId {
    CellId::new(number % (grid.width() * grid.height()))
}

fn border_cell(grid: SquareGrid, number: u32) -> CellId {
    let border: Vec<u32> = (0..grid.width() * grid.height())
        .filter(|index| {
            let (x, y) = (index % grid.width(), index / grid.width());
            x == 0 || y == 0 || x + 1 == grid.width() || y + 1 == grid.height()
        })
        .collect();
    CellId::new(border[number as usize % border.len()])
}

fn cheapest(
    maze: &Maze<SquareGrid>,
    cost: &impl Fn(CellId) -> u32,
    from: CellId,
    to: CellId,
) -> Option<u64> {
    let mut totals = vec![None; maze.grid().cell_count()];
    totals[from.index()] = Some(0_u64);
    let mut changed = true;
    while std::mem::take(&mut changed) {
        for (a, b) in maze.grid().edges().filter(|(a, b)| maze.is_open(*a, *b)) {
            for (start, end) in [(a, b), (b, a)] {
                let Some(total) = totals[start.index()] else {
                    continue;
                };
                let through = total + u64::from(cost(end));
                if totals[end.index()].is_none_or(|old| through < old) {
                    totals[end.index()] = Some(through);
                    changed = true;
                }
            }
        }
    }
    totals[to.index()]
}

fn same_steps_by_steps_and_at_once<A: Generator<SquareGrid>>(
    generator: &A,
    width: u32,
    height: u32,
    seed: u64,
) -> Result<(), TestCaseError> {
    let grid = SquareGrid::new(width, height).map_err(fail)?;
    let at_once = Maze::generate(grid, generator, Seed::new(seed)).map_err(fail)?;
    let mut by_steps = Maze::initial(grid, generator).map_err(fail)?;
    for step in generator.steps(&grid, Rng::new(Seed::new(seed))) {
        by_steps.apply(step).map_err(fail)?;
    }
    prop_assert_eq!(at_once, by_steps);
    Ok(())
}

#[derive(Debug, Clone)]
struct Table {
    cells: usize,
    neighbors: Vec<Vec<u32>>,
}

impl Grid for Table {
    fn cell_count(&self) -> usize {
        self.cells
    }

    fn neighbors(&self, cell: CellId) -> impl Iterator<Item = CellId> {
        self.neighbors
            .get(cell.index())
            .into_iter()
            .flatten()
            .copied()
            .map(CellId::new)
    }
}

fn tables() -> impl Strategy<Value = Table> {
    (
        1usize..=8,
        proptest::collection::vec((0u32..12, 0u32..12), 0..24),
    )
        .prop_map(|(cells, edges)| {
            let mut neighbors = vec![Vec::new(); 12];
            for (a, b) in edges {
                if a != b && !neighbors[a as usize].contains(&b) {
                    neighbors[a as usize].push(b);
                    neighbors[b as usize].push(a);
                }
            }
            Table { cells, neighbors }
        })
}

fn algorithms() -> impl Strategy<Value = Algorithm> {
    select(Algorithm::ALL.to_vec())
}

proptest! {
    #[test]
    fn every_generator_makes_a_perfect_maze(
        algorithm in algorithms(),
        width in 1u32..=24,
        height in 1u32..=24,
        seed in any::<u64>(),
    ) {
        prop_assert!(perfect(algorithm, width, height, seed)?.is_perfect());
    }

    #[test]
    fn the_same_seed_gives_the_same_maze(
        algorithm in algorithms(),
        width in 1u32..=24,
        height in 1u32..=24,
        seed in any::<u64>(),
    ) {
        prop_assert_eq!(perfect(algorithm, width, height, seed)?, perfect(algorithm, width, height, seed)?);
    }

    #[test]
    fn the_steps_one_by_one_give_the_maze_at_once(
        width in 1u32..=20,
        height in 1u32..=20,
        seed in any::<u64>(),
    ) {
        same_steps_by_steps_and_at_once(&AldousBroder, width, height, seed)?;
        same_steps_by_steps_and_at_once(&BinaryTree, width, height, seed)?;
        same_steps_by_steps_and_at_once(&Sidewinder, width, height, seed)?;
        same_steps_by_steps_and_at_once(&DepthFirst, width, height, seed)?;
        same_steps_by_steps_and_at_once(&Eller, width, height, seed)?;
        same_steps_by_steps_and_at_once(&GrowingTree::default(), width, height, seed)?;
        same_steps_by_steps_and_at_once(&HuntAndKill, width, height, seed)?;
        same_steps_by_steps_and_at_once(&Wilson, width, height, seed)?;
        same_steps_by_steps_and_at_once(&Kruskal, width, height, seed)?;
        same_steps_by_steps_and_at_once(&OriginShift::default(), width, height, seed)?;
        same_steps_by_steps_and_at_once(&Prim, width, height, seed)?;
        same_steps_by_steps_and_at_once(&RecursiveDivision, width, height, seed)?;
    }

    #[test]
    fn origin_shift_keeps_the_maze_perfect_after_each_step(
        width in 1u32..=12,
        height in 1u32..=12,
        seed in any::<u64>(),
        shifts in 0usize..=100,
    ) {
        let grid = SquareGrid::new(width, height).map_err(fail)?;
        let mut tree = OriginTree::new(&grid).ok_or_else(|| fail("the grid has cells"))?;
        let mut maze = Maze::new(grid);
        for (cell, parent) in tree.passages() {
            maze.open(cell, parent).map_err(fail)?;
        }
        let mut rng = Rng::new(Seed::new(seed));
        for _ in 0..shifts {
            let Some(shifted) = tree.shift(&grid, &mut rng) else { break };
            for step in shifted.steps() {
                maze.apply(step).map_err(fail)?;
            }
            prop_assert!(maze.is_perfect());
            prop_assert_eq!(tree.passages().count(), maze.passage_count());
            prop_assert!(tree.passages().all(|(cell, parent)| maze.is_open(cell, parent)));
        }
    }

    #[test]
    fn the_tree_of_a_perfect_maze_has_the_passages_of_the_maze(
        algorithm in algorithms(),
        width in 1u32..=16,
        height in 1u32..=16,
        seed in any::<u64>(),
        origin in any::<u32>(),
    ) {
        let maze = perfect(algorithm, width, height, seed)?;
        let origin = cell(*maze.grid(), origin);
        let tree = OriginTree::from_maze(&maze, origin).map_err(fail)?;
        prop_assert_eq!(tree.origin(), origin);
        prop_assert_eq!(tree.passages().count() + 1, maze.grid().cell_count());
        prop_assert!(tree.passages().all(|(cell, parent)| maze.is_open(cell, parent)));
    }

    #[test]
    fn the_solvers_find_paths_of_the_same_length_in_a_maze_with_loops(
        width in 2u32..=20,
        height in 2u32..=20,
        seed in any::<u64>(),
        from in any::<u32>(),
        to in any::<u32>(),
    ) {
        let maze = loopy(width, height, seed)?;
        let (from, to) = (cell(*maze.grid(), from), cell(*maze.grid(), to));
        let lengths = [
            BreadthFirst.solve(&maze, from, to),
            BidirectionalBreadthFirst.solve(&maze, from, to),
            AStar::manhattan().solve(&maze, from, to),
            AStar::new(NoHeuristic).solve(&maze, from, to),
            Dijkstra::unit().solve(&maze, from, to),
        ]
        .map(|solution| solution.path().map(<[CellId]>::to_vec));
        let first = lengths[0].clone().ok_or_else(|| fail("a maze with loops is connected"))?;
        prop_assert_eq!(first.first(), Some(&from));
        prop_assert_eq!(first.last(), Some(&to));
        prop_assert!(first.windows(2).all(|pair| maze.is_open(pair[0], pair[1])));
        for path in lengths {
            let path = path.ok_or_else(|| fail("a maze with loops is connected"))?;
            prop_assert_eq!(path.len(), first.len());
            prop_assert!(path.windows(2).all(|pair| maze.is_open(pair[0], pair[1])));
        }
    }

    #[test]
    fn the_searches_that_skip_the_shortest_path_still_find_a_valid_one(
        width in 2u32..=20,
        height in 2u32..=20,
        seed in any::<u64>(),
        from in any::<u32>(),
        to in any::<u32>(),
    ) {
        let maze = loopy(width, height, seed)?;
        let (from, to) = (cell(*maze.grid(), from), cell(*maze.grid(), to));
        let shortest = BreadthFirst.solve(&maze, from, to).path().map_or(0, <[CellId]>::len);
        let found = [
            DepthFirstSolver.solve(&maze, from, to),
            GreedyBestFirst::manhattan().solve(&maze, from, to),
            GreedyBestFirst::new(NoHeuristic).solve(&maze, from, to),
        ];
        for solution in found {
            let path = solution.path().ok_or_else(|| fail("a maze with loops is connected"))?;
            prop_assert_eq!(path.first(), Some(&from));
            prop_assert_eq!(path.last(), Some(&to));
            prop_assert!(path.windows(2).all(|pair| maze.is_open(pair[0], pair[1])));
            prop_assert!(path.len() >= shortest);
        }
    }

    #[test]
    fn dijkstra_finds_the_cheapest_path_whatever_the_costs(
        width in 2u32..=20,
        height in 2u32..=20,
        seed in any::<u64>(),
        from in any::<u32>(),
        to in any::<u32>(),
        costs in prop::collection::vec(0u32..10, 1..=400),
    ) {
        let maze = loopy(width, height, seed)?;
        let (from, to) = (cell(*maze.grid(), from), cell(*maze.grid(), to));
        let cost = |cell: CellId| costs[cell.index() % costs.len()];
        let found = Dijkstra::new(&cost).solve(&maze, from, to);
        let path = found.path().ok_or_else(|| fail("a maze with loops is connected"))?;
        prop_assert_eq!((path.first(), path.last()), (Some(&from), Some(&to)));
        prop_assert!(path.windows(2).all(|pair| maze.is_open(pair[0], pair[1])));
        let spent: u64 = path.iter().skip(1).map(|cell| u64::from(cost(*cell))).sum();
        prop_assert_eq!(Some(spent), cheapest(&maze, &cost, from, to));
    }

    #[test]
    fn the_wall_follower_finds_the_only_path_of_a_perfect_maze(
        algorithm in algorithms(),
        width in 2u32..=20,
        height in 2u32..=20,
        seed in any::<u64>(),
        from in any::<u32>(),
        to in any::<u32>(),
    ) {
        let maze = perfect(algorithm, width, height, seed)?;
        let (from, to) = (cell(*maze.grid(), from), cell(*maze.grid(), to));
        let only = BreadthFirst.solve(&maze, from, to);
        for hand in [Hand::Left, Hand::Right] {
            let found = WallFollower::new(hand).solve(&maze, from, to);
            prop_assert_eq!(found.path(), only.path());
        }
    }

    #[test]
    fn the_wall_follower_joins_two_cells_of_the_border_whatever_the_loops(
        algorithm in algorithms(),
        width in 2u32..=20,
        height in 2u32..=20,
        seed in any::<u64>(),
        braid in 0u8..=100,
        from in any::<u32>(),
        to in any::<u32>(),
    ) {
        let code = ShareCode::new(algorithm, width, height, Seed::new(seed), Percent::new(braid));
        let maze = code.build::<SquareGrid>().map_err(fail)?;
        let (from, to) = (border_cell(*maze.grid(), from), border_cell(*maze.grid(), to));
        for hand in [Hand::Left, Hand::Right] {
            let found = WallFollower::new(hand).solve(&maze, from, to);
            let path = found.path().ok_or_else(|| fail("the border is one wall"))?;
            prop_assert_eq!((path.first(), path.last()), (Some(&from), Some(&to)));
            prop_assert!(path.windows(2).all(|pair| maze.is_open(pair[0], pair[1])));
        }
    }

    #[test]
    fn the_wall_follower_ends_in_a_maze_with_loops_and_never_gives_a_wrong_path(
        width in 2u32..=20,
        height in 2u32..=20,
        seed in any::<u64>(),
        from in any::<u32>(),
        to in any::<u32>(),
    ) {
        let maze = loopy(width, height, seed)?;
        let (from, to) = (cell(*maze.grid(), from), cell(*maze.grid(), to));
        for hand in [Hand::Left, Hand::Right] {
            let found = WallFollower::new(hand).solve(&maze, from, to);
            if let Some(path) = found.path() {
                prop_assert_eq!(path.first(), Some(&from));
                prop_assert_eq!(path.last(), Some(&to));
                prop_assert!(path.windows(2).all(|pair| maze.is_open(pair[0], pair[1])));
            }
        }
    }

    #[test]
    fn the_flow_field_agrees_with_the_search_in_a_maze_with_loops(
        width in 2u32..=20,
        height in 2u32..=20,
        seed in any::<u64>(),
        from in any::<u32>(),
        target in any::<u32>(),
    ) {
        let maze = loopy(width, height, seed)?;
        let (from, target) = (cell(*maze.grid(), from), cell(*maze.grid(), target));
        let field = FlowField::new(&maze, target);
        let path = BreadthFirst.solve(&maze, from, target);
        let steps = path.path().map(|cells| cells.len() - 1);
        prop_assert_eq!(field.distance(from).map(|steps| steps as usize), steps);
        if let Some(next) = field.direction(from) {
            prop_assert!(maze.is_open(from, next));
            prop_assert_eq!(field.distance(next), field.distance(from).map(|steps| steps - 1));
        }
    }

    #[test]
    fn the_braid_never_closes_a_passage_or_breaks_the_connection(
        algorithm in algorithms(),
        width in 2u32..=20,
        height in 2u32..=20,
        seed in any::<u64>(),
        percent in 0u8..=100,
        braid_seed in any::<u64>(),
    ) {
        let before = perfect(algorithm, width, height, seed)?;
        let mut maze = before.clone();
        maze.braid(Percent::new(percent), Seed::new(braid_seed)).map_err(fail)?;
        let cells = usize::try_from(width * height).map_err(fail)?;
        prop_assert_eq!(maze.walk(CellId::new(0)).count(), cells);
        prop_assert!(maze.passage_count() >= before.passage_count());
        prop_assert!(maze.dead_ends().count() <= before.dead_ends().count());
        for a in (0..width * height).map(CellId::new) {
            prop_assert!(before.passages(a).all(|b| maze.is_open(a, b)));
        }
    }

    #[test]
    fn a_braid_of_all_leaves_no_dead_end_when_every_cell_has_two_neighbors(
        algorithm in algorithms(),
        width in 2u32..=20,
        height in 2u32..=20,
        seed in any::<u64>(),
    ) {
        let mut maze = perfect(algorithm, width, height, seed)?;
        maze.braid(Percent::ALL, Seed::new(seed)).map_err(fail)?;
        prop_assert_eq!(maze.dead_ends().count(), 0);
    }

    #[test]
    fn a_share_code_goes_and_comes_back(
        algorithm in algorithms(),
        width in any::<u32>(),
        height in any::<u32>(),
        seed in any::<u64>(),
        percent in 0u8..=100,
    ) {
        let code = ShareCode::new(algorithm, width, height, Seed::new(seed), Percent::new(percent));
        let text = code.to_string();
        prop_assert_eq!(text.parse::<ShareCode>().map_err(fail)?, code);
        prop_assert_eq!(text.to_uppercase().parse::<ShareCode>().map_err(fail)?, code);
    }

    #[test]
    fn a_share_code_of_any_grid_goes_and_comes_back(
        grid in prop::sample::select(GridKind::ALL),
        algorithm in algorithms(),
        width in any::<u32>(),
        height in any::<u32>(),
        seed in any::<u64>(),
        percent in 0u8..=100,
    ) {
        prop_assume!(algorithm.works_on(grid));
        let size = size_of_grid(grid, width, height);
        let code = ShareCode::on(grid, size, algorithm, Seed::new(seed), Percent::new(percent))
            .map_err(fail)?;
        let text = code.to_string();
        prop_assert_eq!(text.parse::<ShareCode>().map_err(fail)?, code);
        prop_assert_eq!(text.to_uppercase().parse::<ShareCode>().map_err(fail)?, code);
    }

    #[test]
    fn a_share_code_of_any_grid_is_built_inside_the_limits_and_refused_over_them(
        grid in prop::sample::select(GridKind::ALL),
        width in prop_oneof![any::<u32>(), 0u32..60],
        height in prop_oneof![any::<u32>(), 0u32..60],
        seed in any::<u64>(),
    ) {
        let size = size_of_grid(grid, width, height);
        let code = ShareCode::on(grid, size, Algorithm::Wilson, Seed::new(seed), Percent::NONE)
            .map_err(fail)?;
        let limits = Limits::new().with_max_cells(500);
        match build_on_its_grid(&code, limits) {
            Ok(cells) => prop_assert!((1..=500).contains(&cells)),
            Err(error) => prop_assert!(matches!(error, ShareCodeError::Grid(_)), "{error}"),
        }
    }

    #[test]
    fn a_grid_is_made_only_when_it_is_inside_the_limits(
        width in any::<u32>(),
        height in any::<u32>(),
    ) {
        let cells = u64::from(width) * u64::from(height);
        let fits = width > 0 && height > 0 && cells <= u64::from(Limits::DEFAULT_MAX_CELLS);
        prop_assert_eq!(SquareGrid::new(width, height).is_ok(), fits);
    }

    #[test]
    fn a_share_code_over_the_limits_is_refused_and_builds_nothing(
        algorithm in algorithms(),
        width in 1u32..=u32::MAX,
        height in 1u32..=u32::MAX,
        seed in any::<u64>(),
    ) {
        prop_assume!(u64::from(width) * u64::from(height) > u64::from(Limits::DEFAULT_MAX_CELLS));
        let code = ShareCode::new(algorithm, width, height, Seed::new(seed), Percent::NONE);
        prop_assert!(code.build::<SquareGrid>().is_err());
    }

    #[test]
    fn a_grid_that_breaks_the_contract_never_makes_the_library_panic(
        table in tables(),
        pairs in proptest::collection::vec((0u32..12, 0u32..12), 0..12),
        seed in any::<u64>(),
    ) {
        let mut maze = Maze::new(table.clone());
        for (a, b) in pairs {
            let (a, b) = (CellId::new(a), CellId::new(b));
            let _ = maze.open(a, b);
            let _ = maze.is_open(b, a);
            let _ = maze.close(a, b);
            let _ = maze.open(b, a);
            let _ = maze.solve(&BreadthFirst, a, b);
            let _ = maze.solve(&BidirectionalBreadthFirst, a, b);
            let _ = maze.solve(&AStar::new(NoHeuristic), a, b);
            let _ = maze.walk(a).count();
            let _ = maze.passages(a).count();
        }
        let _ = maze.metrics();
        let _ = maze.dead_ends().count();
        let _ = maze.is_perfect();
        let _ = maze.braid(Percent::ALL, Seed::new(seed));
        let _ = table.is_connected();
        let _ = table.edges().count();
        let _ = Maze::generate(table.clone(), &DepthFirst, Seed::new(seed));
        let _ = Maze::generate(table.clone(), &Kruskal, Seed::new(seed));
        let _ = Maze::generate(table, &Wilson, Seed::new(seed));
    }

    #[test]
    fn any_text_is_a_share_code_or_an_error(text in any::<String>()) {
        let _ = text.parse::<ShareCode>();
    }

    #[test]
    fn a_text_that_looks_like_a_share_code_never_panics(text in "[vV][fF0-9]{0,2}-[a-z-]{0,20}-?[0-9x-]{0,20}-?b?[0-9]{0,4}") {
        if let Ok(code) = text.parse::<ShareCode>() {
            let _ = build_on_its_grid(&code, Limits::new().with_max_cells(1_000));
        }
    }

    #[test]
    fn a_maze_with_a_target_meets_it_or_is_refused_and_is_always_the_same(
        width in 2u32..=16,
        height in 2u32..=16,
        seed in any::<u64>(),
        low in 0usize..=60,
        span in 0usize..=30,
    ) {
        let steps = low..=low + span;
        let first = with_target(width, height, seed, &steps)?;
        match &first {
            Ok(maze) => {
                let length = maze.metrics().solution_length();
                prop_assert!(length.is_some_and(|length| steps.contains(&length)));
            }
            Err(error) => prop_assert_eq!(error, &MazeError::TargetNotMet),
        }
        prop_assert_eq!(first, with_target(width, height, seed, &steps)?);
    }

    #[test]
    fn the_difficulty_is_from_zero_to_a_hundred(
        width in 1u32..=24,
        height in 1u32..=24,
        seed in any::<u64>(),
    ) {
        let metrics = loopy(width, height, seed)?.metrics();
        let difficulty = metrics.difficulty().ok_or_else(|| fail("a maze with loops is connected"))?;
        prop_assert!(difficulty <= 100);
    }
}

#[cfg(feature = "serde")]
proptest! {
    #[test]
    fn the_json_goes_and_comes_back(
        width in 1u32..=24,
        height in 1u32..=24,
        seed in any::<u64>(),
    ) {
        let maze = loopy(width, height, seed)?;
        prop_assert_eq!(Maze::from_json(&maze.to_json().map_err(fail)?).map_err(fail)?, maze.clone());
        prop_assert_eq!(Maze::from_json(&maze.to_json_pretty().map_err(fail)?).map_err(fail)?, maze);
    }

    #[test]
    fn any_text_is_a_maze_or_an_error(text in any::<String>()) {
        let _ = Maze::<SquareGrid>::from_json_with_limits(&text, Limits::new().with_max_cells(1_000));
    }

    #[test]
    fn a_json_that_is_cut_or_changed_never_panics(
        width in 1u32..=8,
        height in 1u32..=8,
        seed in any::<u64>(),
        cut in any::<prop::sample::Index>(),
        replacement in any::<char>(),
    ) {
        let json = loopy(width, height, seed)?.to_json().map_err(fail)?;
        let limits = Limits::new().with_max_cells(1_000);
        let at = cut.index(json.len() + 1);
        let _ = Maze::<SquareGrid>::from_json_with_limits(json.get(..at).unwrap_or(""), limits);
        let changed: String = json
            .char_indices()
            .map(|(index, found)| if index == at { replacement } else { found })
            .collect();
        let _ = Maze::<SquareGrid>::from_json_with_limits(&changed, limits);
    }
}
