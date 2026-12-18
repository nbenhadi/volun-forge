//! The shapes of grid that a maze can be on.

mod hexagonal;
mod kind;
mod polar;
mod shape;
mod square;
mod toroidal;
mod triangular;

pub use hexagonal::HexagonalGrid;
pub use kind::GridKind;
pub use polar::PolarGrid;
pub(crate) use shape::outline;
pub use shape::{Point, Segment, Shape};
pub use square::{GridError, SquareGrid};
pub use toroidal::ToroidalGrid;
pub use triangular::TriangularGrid;
