// criterion_group and criterion_main write public functions that cannot carry docs
#![allow(missing_docs)]

use std::time::Duration;

use criterion::{
    BenchmarkGroup, Criterion, criterion_group, criterion_main, measurement::WallTime,
};
use volun_core::generators::{DepthFirst, Wilson};
use volun_core::solvers::DepthFirst as DepthFirstSolver;
use volun_core::solvers::{
    AStar, BidirectionalBreadthFirst, BreadthFirst, Dijkstra, FlowField, GreedyBestFirst,
    NoHeuristic, WallFollower,
};
use volun_core::{Maze, Percent, Solver, SquareGrid};

fn measure<S: Solver<SquareGrid>>(
    group: &mut BenchmarkGroup<'_, WallTime>,
    name: &str,
    maze: &Maze<SquareGrid>,
    solver: &S,
) {
    group.bench_function(name, |bencher| {
        bencher.iter(|| maze.solve(solver, maze.entry(), maze.exit()));
    });
}

fn measure_all(criterion: &mut Criterion, name: &str, maze: &Maze<SquareGrid>) {
    let mut group = criterion.benchmark_group(format!("solve/{name}"));
    group.sample_size(10);
    group.measurement_time(Duration::from_secs(5));
    measure(&mut group, "bfs", maze, &BreadthFirst);
    measure(&mut group, "dfs", maze, &DepthFirstSolver);
    measure(&mut group, "dijkstra", maze, &Dijkstra::unit());
    measure(&mut group, "wall-follower", maze, &WallFollower::default());
    measure(
        &mut group,
        "greedy-manhattan",
        maze,
        &GreedyBestFirst::manhattan(),
    );
    measure(
        &mut group,
        "bidirectional-bfs",
        maze,
        &BidirectionalBreadthFirst,
    );
    measure(&mut group, "a-star-manhattan", maze, &AStar::manhattan());
    measure(
        &mut group,
        "a-star-without-heuristic",
        maze,
        &AStar::new(NoHeuristic),
    );
    group.finish();
}

fn solvers(criterion: &mut Criterion) {
    if let Ok(grid) = SquareGrid::new(1000, 1000)
        && let Ok(maze) = Maze::builder(grid).generator(DepthFirst).seed(1).build()
    {
        measure_all(criterion, "perfect-1000x1000", &maze);
    }
    if let Ok(grid) = SquareGrid::new(200, 200)
        && let Ok(maze) = Maze::builder(grid)
            .generator(Wilson)
            .seed(1)
            .braid(Percent::new(50))
            .build()
    {
        measure_all(criterion, "with-loops-200x200", &maze);
    }
}

fn flow_field(criterion: &mut Criterion) {
    if let Ok(grid) = SquareGrid::new(100, 100)
        && let Ok(maze) = Maze::builder(grid).generator(DepthFirst).seed(1).build()
    {
        let mut group = criterion.benchmark_group("flow-field/perfect-100x100");
        group.bench_function("build", |bencher| {
            bencher.iter(|| FlowField::new(&maze, maze.exit()));
        });
        let mut field = FlowField::new(&maze, maze.exit());
        group.bench_function("rebuild", |bencher| {
            bencher.iter(|| field.rebuild(&maze));
        });
        group.finish();
    }
}

criterion_group!(benches, solvers, flow_field);
criterion_main!(benches);
