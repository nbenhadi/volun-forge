// criterion_group and criterion_main write public functions that cannot carry docs
#![allow(missing_docs)]

use std::hint::black_box;
use std::time::Duration;

use criterion::{BenchmarkId, Criterion, criterion_group, criterion_main};
use volun_core::generators::{
    AldousBroder, BinaryTree, DepthFirst, Eller, GrowingTree, HuntAndKill, Kruskal, OriginShift,
    Prim, RecursiveDivision, Sidewinder, Wilson,
};
use volun_core::{Generator, Maze, Seed, SquareGrid};

fn measure<A: Generator<SquareGrid>>(criterion: &mut Criterion, name: &str, generator: &A) {
    let mut group = criterion.benchmark_group(format!("generate/{name}"));
    group.sample_size(10);
    group.measurement_time(Duration::from_secs(5));
    for side in [100, 1000] {
        let Ok(grid) = SquareGrid::new(side, side) else {
            continue;
        };
        group.bench_with_input(
            BenchmarkId::from_parameter(format!("{side}x{side}")),
            &grid,
            |bencher, grid| {
                bencher.iter(|| Maze::generate(*grid, generator, black_box(Seed::new(1))));
            },
        );
    }
    group.finish();
}

fn generators(criterion: &mut Criterion) {
    measure(criterion, "aldous-broder", &AldousBroder);
    measure(criterion, "binary-tree", &BinaryTree);
    measure(criterion, "sidewinder", &Sidewinder);
    measure(criterion, "depth-first", &DepthFirst);
    measure(criterion, "wilson", &Wilson);
    measure(criterion, "eller", &Eller);
    measure(criterion, "growing-tree", &GrowingTree::default());
    measure(criterion, "hunt-and-kill", &HuntAndKill);
    measure(criterion, "kruskal", &Kruskal);
    measure(criterion, "origin-shift", &OriginShift::default());
    measure(criterion, "prim", &Prim);
    measure(criterion, "recursive-division", &RecursiveDivision);
}

criterion_group!(benches, generators);
criterion_main!(benches);
