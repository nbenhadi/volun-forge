//! Mazes that change over time, with rules that say when.
//!
//! A [`DynamicMaze`] wraps a [`Maze`](volun_core::Maze) and a list of rules.
//! Each rule pairs a time, such as [`Every`], with a [`Mutation`] that changes
//! the maze. Each call to [`DynamicMaze::tick`] moves the clock and returns the
//! [`Event`]s of what changed.
//!
//! Time is counted in [`Ticks`], which have no length. The same maze, the same
//! seed and the same rules give the same changes at the same tick, so
//! [`DynamicMaze::announce`] can tell what will change in the next ticks.
//!
//! ```
//! use volun_core::generators::DepthFirst;
//! use volun_core::{Maze, Seed, SquareGrid};
//! use volun_dynamic::DynamicMaze;
//!
//! let maze = Maze::generate(SquareGrid::new(6, 6)?, &DepthFirst, Seed::new(1))?;
//! let mut dynamic = DynamicMaze::new(maze, Seed::new(2));
//! assert!(dynamic.tick()?.is_empty());
//! assert_eq!(dynamic.now().value(), 1);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod announcement;
mod connected;
mod doors;
mod dynamic_maze;
mod event;
mod every;
mod guarantee;
mod guarded;
mod mutation;
mod permutation;
mod protected;
mod rotation;
mod shift;
mod shift_origin;
mod solvable;
mod ticks;

#[cfg(test)]
mod testing;

pub use announcement::Announcement;
pub use connected::Connected;
pub use doors::Doors;
pub use dynamic_maze::DynamicMaze;
pub use event::Event;
pub use every::Every;
pub use guarantee::Guarantee;
pub use guarded::Guarded;
pub use mutation::Mutation;
pub use protected::Protected;
pub use rotation::{Rotation, Turn};
pub use shift::{Line, Shift, Way};
pub use shift_origin::ShiftOrigin;
pub use solvable::Solvable;
pub use ticks::Ticks;
