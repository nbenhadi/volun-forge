use volun_core::{Grid, Maze, MazeError, Rng};

use crate::Event;

/// A change that a dynamic maze makes to its maze when a rule is due.
///
/// # Implementing
///
/// A mutation changes the maze only through the methods of [`Maze`], and
/// returns an event for each change it made, in the order it made them. An
/// event that sums up several changes, as [`Event::SectorRotated`] does, comes
/// before them. It takes every random choice from the generator it is given
/// and from nowhere else. If it does not, the events do not tell the truth and
/// the same seed stops giving the same maze.
///
/// A closure with the same parameters is a mutation too.
///
/// ```
/// # use volun_core::{Grid, Maze, MazeError, Rng};
/// # use volun_dynamic::{Event, Mutation};
/// struct Nothing;
/// impl<G: Grid> Mutation<G> for Nothing {
///     fn mutate(
///         &mut self,
///         _: &mut Maze<G>,
///         _: &mut Rng,
///     ) -> Result<Vec<Event>, MazeError> {
///         Ok(Vec::new())
///     }
/// }
/// ```
pub trait Mutation<G: Grid> {
    /// Changes the maze and returns what changed.
    ///
    /// # Errors
    ///
    /// Returns the error of [`Maze`] when it asks for a change that the maze
    /// does not allow, such as a wall between cells that do not touch.
    fn mutate(&mut self, maze: &mut Maze<G>, rng: &mut Rng) -> Result<Vec<Event>, MazeError>;
}

impl<G, F> Mutation<G> for F
where
    G: Grid,
    F: FnMut(&mut Maze<G>, &mut Rng) -> Result<Vec<Event>, MazeError>,
{
    fn mutate(&mut self, maze: &mut Maze<G>, rng: &mut Rng) -> Result<Vec<Event>, MazeError> {
        self(maze, rng)
    }
}
