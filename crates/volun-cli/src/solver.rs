use clap::ValueEnum;
use volun_core::solvers::{
    AStar, BidirectionalBreadthFirst, BreadthFirst, DepthFirst, Dijkstra, GreedyBestFirst,
};
use volun_core::{Maze, Solution, SquareGrid};

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum SolverName {
    Bfs,
    BidirectionalBfs,
    AStar,
    Dijkstra,
    Dfs,
    Greedy,
}

pub(crate) fn solve(name: SolverName, maze: &Maze<SquareGrid>) -> Solution {
    let (from, to) = (maze.entry(), maze.exit());
    match name {
        SolverName::Bfs => maze.solve(&BreadthFirst, from, to),
        SolverName::BidirectionalBfs => maze.solve(&BidirectionalBreadthFirst, from, to),
        SolverName::AStar => maze.solve(&AStar::manhattan(), from, to),
        SolverName::Dijkstra => maze.solve(&Dijkstra::unit(), from, to),
        SolverName::Dfs => maze.solve(&DepthFirst, from, to),
        SolverName::Greedy => maze.solve(&GreedyBestFirst::manhattan(), from, to),
    }
}
