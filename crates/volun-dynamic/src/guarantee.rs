use volun_core::{Grid, Maze};

use crate::Event;

/// A condition that a change to a maze must keep true.
///
/// It is given the maze after a change and the events of that change, and it
/// tells whether the change is allowed. Wrap a mutation in a
/// [`Guarded`](crate::Guarded) to refuse the changes that break it.
///
/// # Implementing
///
/// An implementation only reads the maze and the events. It gives the same
/// answer for the same maze and the same events, and it changes nothing. If it
/// does not, the same seed stops giving the same maze.
///
/// A closure with the same parameters is a guarantee too.
///
/// ```
/// # use volun_core::{Grid, Maze};
/// # use volun_dynamic::{Event, Guarantee};
/// struct NoChange;
/// impl<G: Grid> Guarantee<G> for NoChange {
///     fn holds(&self, _: &Maze<G>, events: &[Event]) -> bool {
///         events.is_empty()
///     }
/// }
/// ```
pub trait Guarantee<G: Grid> {
    /// Tells whether the change that gave `events` can stay.
    fn holds(&self, maze: &Maze<G>, events: &[Event]) -> bool;
}

impl<G, F> Guarantee<G> for F
where
    G: Grid,
    F: Fn(&Maze<G>, &[Event]) -> bool,
{
    fn holds(&self, maze: &Maze<G>, events: &[Event]) -> bool {
        self(maze, events)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::{id, maze};

    #[test]
    fn a_closure_can_be_a_guarantee() {
        let no_event = |_: &Maze<volun_core::SquareGrid>, events: &[Event]| events.is_empty();
        assert!(no_event.holds(&maze(), &[]));
        assert!(!no_event.holds(&maze(), &[Event::WallOpened(id(0), id(1))]));
    }
}
