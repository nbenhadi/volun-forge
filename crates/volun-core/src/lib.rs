//! Mazes, grids, generators, solvers and metrics.
//!
//! It is for programs that need a maze, such as games and tools. The same seed
//! and the same options give the same maze on every platform.
//!
//! - [`generators`] has the algorithms that make a maze.
//! - [`solvers`] has the algorithms that find a path.
//! - [`Maze`] holds a maze, and [`Metrics`] measures it.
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

mod ascii;
mod braid;
mod builder;
mod cell;
mod cell_set;
#[cfg(any(feature = "svg", feature = "png"))]
mod drawing;
#[cfg(feature = "serde")]
pub mod export;
mod generator;
pub mod generators;
mod grid;
mod grid_kind;
mod hexagonal_grid;
#[cfg(feature = "serde")]
mod json;
mod limits;
mod maze;
mod metrics;
mod percent;
#[cfg(feature = "png")]
mod png;
mod polar_grid;
#[cfg(feature = "png")]
mod raster;
mod rng;
mod shape;
mod share_code;
mod solver;
pub mod solvers;
mod square_grid;
#[cfg(feature = "svg")]
mod svg;
mod target;
#[cfg(test)]
mod testing;
mod toroidal_grid;
mod triangular_grid;
mod union_find;

pub use builder::{MazeBuilder, NotSet};
pub use cell::CellId;
pub use generator::{Generator, Step};
pub use grid::Grid;
pub use grid_kind::GridKind;
pub use hexagonal_grid::HexagonalGrid;
pub use limits::Limits;
pub use maze::{Maze, MazeError, Walk};
pub use metrics::Metrics;
pub use percent::Percent;
#[cfg(feature = "png")]
pub use png::PngError;
pub use polar_grid::PolarGrid;
pub use rng::{Rng, Seed};
pub use shape::{Point, Segment, Shape};
pub use share_code::{Algorithm, ShareCode, ShareCodeError};
pub use solver::{Solution, Solver};
pub use square_grid::{GridError, SquareGrid};
pub use target::Target;
pub use toroidal_grid::ToroidalGrid;
pub use triangular_grid::TriangularGrid;
