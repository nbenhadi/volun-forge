//! What goes with drawing a maze, writing it out and reading it back.

mod ascii;
#[cfg(any(feature = "svg", feature = "png"))]
mod drawing;
#[cfg(feature = "serde")]
mod json;
#[cfg(feature = "png")]
mod png;
#[cfg(feature = "png")]
mod raster;
#[cfg(feature = "svg")]
mod svg;

#[cfg(feature = "serde")]
pub use json::{JsonError, JsonGrid};
#[cfg(feature = "png")]
pub use png::PngError;
