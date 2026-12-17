//! Mazes, grids, generators, solvers and metrics.
//!
//! This crate re-exports everything from `volun-core`, where the
//! documentation of each item is.

pub use volun_core::*;

#[cfg(doctest)]
#[doc = include_str!("../../../README.md")]
struct ReadmeExamples;
