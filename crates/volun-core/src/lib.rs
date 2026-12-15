//! Mazes, grids, generators, solvers and metrics.

mod ascii;
mod braid;
mod builder;
mod cell;
mod cell_set;
#[cfg(feature = "serde")]
pub mod export;
mod generator;
pub mod generators;
mod grid;
#[cfg(feature = "serde")]
mod json;
mod limits;
mod maze;
mod metrics;
mod percent;
mod rng;
mod share_code;
mod solver;
pub mod solvers;
mod square_grid;
#[cfg(test)]
mod testing;
mod union_find;

pub use builder::{MazeBuilder, NotSet};
pub use cell::CellId;
pub use generator::{Generator, Step};
pub use grid::Grid;
pub use limits::Limits;
pub use maze::{Maze, MazeError, Walk};
pub use metrics::Metrics;
pub use percent::Percent;
pub use rng::{Rng, Seed};
pub use share_code::{Algorithm, ShareCode, ShareCodeError};
pub use solver::{Solution, Solver};
pub use square_grid::{GridError, SquareGrid};
