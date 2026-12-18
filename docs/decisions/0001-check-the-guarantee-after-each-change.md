# 0001: Check the guarantee after each change

## Problem

A dynamic maze must stay solvable after each change, and the check must not cost frames. The spike #11 measured one mutation, the rotation of a sector, followed by a check and an undo when the check fails.

The experiment was thrown away. It rotates the passages that are inside an N by N sector and leaves the ones that cross its border. It ran in release mode on a maze of 100 by 100 made by Kruskal with the seed 7, entry in the corner 0 and exit in the corner 9999, on an AMD Ryzen 5 7600X. Each case is 2000 rotations of a random sector.

## Decision

Check after the change and undo when the check fails. The check is a search from the entry to the exit with a solver of the library. The undo is the list of the passages that the change closed and opened, played backwards.

The guarantee "a path exists from the entry to the exit" is the one to offer first. The guarantee "every cell is still reachable" is not a default for the rotation.

## Why

The whole step is far below the budget of 4 ms. The rotation, the search and the undo take at most 0.52 ms in the slowest rotation measured, with a sector of 20 by 20 and 30 percent of loops.

| Sector | Perfect maze, p99 | With 30 percent of loops, p99 |
| --- | --- | --- |
| 3 by 3 | 0.281 ms | 0.320 ms |
| 5 by 5 | 0.289 ms | 0.307 ms |
| 10 by 10 | 0.285 ms | 0.291 ms |
| 20 by 20 | 0.377 ms | 0.435 ms |

The p99 includes the rotations that fail and are undone. After every attempt, failed or not, the maze was compared with a copy and it was the same, in 16000 attempts.

The search alone, as the mean of 2000 searches in the perfect maze: breadth first 0.177 ms, bidirectional 0.134 ms, A* with the Manhattan distance 0.246 ms, depth first 0.212 ms and greedy 0.042 ms. The rotation itself takes from 0.001 ms with a sector of 3 by 3 to 0.121 ms with one of 20 by 20.

The guarantee that every cell is still reachable from the entry holds much less often:

| Sector | Perfect maze | With 30 percent of loops |
| --- | --- | --- |
| 3 by 3 | 27.1 percent | 68.8 percent |
| 5 by 5 | 4.1 percent | 51.0 percent |
| 10 by 10 | 0.1 percent | 18.9 percent |
| 20 by 20 | 0.0 percent | 3.9 percent |

The check of that guarantee is a flood fill, with a median of 0.23 to 0.26 ms. In the first experiment, with other random sectors, the entry stayed joined to the exit in 77.6 to 96.6 percent of the rotations of the perfect maze and in at least 99.8 percent of the rotations of the maze with loops. A path from the entry to the exit says nothing about the cells that the change cut off.

## Consequences

- The check costs about one search, so it can run after every change in a maze of 100 by 100. In a maze of 1000 by 1000 one breadth first search takes about 20 ms, as `docs/generated/bench.md` says, which is over the budget. A bigger maze needs a check that looks only at what changed. This was not measured.
- A guarantee that a caller must keep a chosen set of cells connected is the useful one, and the caller gives the cells. Asking for every cell would refuse almost every rotation in a perfect maze.
- A change that keeps a perfect maze perfect, such as Origin Shift, needs no check for the connection of the cells. The rotation of a sector does not keep it, so the rotation is for mazes with loops or for small sectors.
- What a rotation does with the passages that cross the border of the sector has to be decided and written down when the mutation is built, because it decides how often the guarantees hold.
- The `never trap` guarantee was not measured and is out of this decision.
