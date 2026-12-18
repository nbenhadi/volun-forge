//! Mazes, grids, generators, solvers and metrics.
//!
//! It is for programs that need a maze, such as games and tools. The same seed
//! and the same options give the same maze on every platform.
//!
//! - [`generators`] has the algorithms that make a maze.
//! - [`solvers`] has the algorithms that find a path.
//! - [`Maze`] holds a maze, and [`Metrics`] measures it.
//! - [`export`] has what goes with writing a maze out and reading it back.
//!
//! # Examples
//!
//! ```
//! use volun_core::generators::DepthFirst;
//! use volun_core::solvers::BreadthFirst;
//! use volun_core::{Maze, SquareGrid};
//!
//! let maze = Maze::builder(SquareGrid::new(20, 10)?)
//!     .generator(DepthFirst)
//!     .seed(42)
//!     .build()?;
//! let solution = maze.solve(&BreadthFirst, maze.entry(), maze.exit());
//! assert!(solution.path().is_some());
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
//!
//! # Features
//!
//! - `serde`: writes a maze as JSON and reads it back.
//! - `svg`: draws a maze as SVG, on any grid that is a [`Shape`].
//! - `png`: draws a maze as a PNG image, on any grid that is a [`Shape`].

mod braid;
mod builder;
mod cell;
mod cell_set;
pub mod export;
mod generator;
pub mod generators;
mod grid;
mod grids;
mod limits;
mod maze;
mod metrics;
mod percent;
mod rng;
mod share_code;
mod solver;
pub mod solvers;
mod target;
#[cfg(test)]
mod testing;
mod union_find;

pub use builder::{MazeBuilder, NotSet};
pub use cell::CellId;
#[cfg(feature = "png")]
pub use export::PngError;
pub use generator::{Generator, Step};
pub use grid::Grid;
pub use grids::{
    GridError, GridKind, HexagonalGrid, Point, PolarGrid, Segment, Shape, SquareGrid, ToroidalGrid,
    TriangularGrid,
};
pub use limits::Limits;
pub use maze::{Maze, MazeError, Walk};
pub use metrics::Metrics;
pub use percent::Percent;
pub use rng::{Rng, Seed};
pub use share_code::{Algorithm, CodeGrid, GridSize, ShareCode, ShareCodeError};
pub use solver::{Solution, Solver};
pub use target::Target;
