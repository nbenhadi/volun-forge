# Benchmarks

The generators and the solvers are measured with `criterion`. They are not run in the CI, because the time of a shared machine is noisy. To run them:

```bash
make bench
```

## How they were measured

- Date: 2026-12-15
- Machine: AMD Ryzen 5 7600X, 6 cores and 12 threads
- Compiler: rustc 1.100.1, with the profile of `cargo bench`
- Each figure is the middle estimate of `criterion` with 10 samples, and a seed of 1

These figures show an order of magnitude on one machine. They are not a promise.

## Generators

Time to make a perfect maze with `Maze::generate`, in milliseconds.

| Generator | 100 by 100 | 1000 by 1000 |
| --- | --- | --- |
| Binary tree | 0.163 | 17.1 |
| Sidewinder | 0.188 | 20.8 |
| Depth first | 0.536 | 55.4 |
| Kruskal | 0.637 | 86.9 |
| Recursive division | 0.886 | 90.1 |
| Wilson | 1.354 | 270.7 |

A grid of 1000 by 1000 has a million cells. Every generator makes it in less than a third of a second, which is the goal of the library.

Wilson is the slowest, because its walks go over the same cells many times before they reach the maze. Kruskal keeps every wall in memory and shuffles them. Binary tree and sidewinder need no memory and give their steps one by one.

## Solvers

Time to find the path from the entry to the exit, in milliseconds.

| Solver | Perfect maze, 1000 by 1000 | Maze with loops, 200 by 200 |
| --- | --- | --- |
| Breadth first | 21.2 | 1.14 |
| Bidirectional breadth first | 35.5 | 0.97 |
| A\* with Manhattan | 37.3 | 1.92 |
| A\* without a heuristic | 38.9 | 2.18 |

The perfect maze is made with the depth first search, so its only path winds through most of the maze. The maze with loops is made with Wilson and a braid of 50 percent.

## What they say

- The breadth first search is the best choice for a maze. It is the fastest in a perfect maze and close to the best in a maze with loops.
- The bidirectional search only wins in a maze with loops, and only by a little. In a perfect maze there is a single path, and both searches end up going over most of it.
- A\* with the Manhattan distance does not help in a maze. The distance in a straight line says little when the walls make the path wind, so it looks at as many cells as the search without a heuristic, and it pays for the queue. It looks at far fewer cells in open ground, as the tests of the solver show, but a maze is not open ground.
