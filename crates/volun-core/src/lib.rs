//! Mazes, grids, generators, solvers and metrics.

mod cell;
mod grid;
mod square_grid;

pub use cell::CellId;
pub use grid::Grid;
pub use square_grid::{GridError, SquareGrid};
