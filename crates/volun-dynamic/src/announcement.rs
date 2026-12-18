use crate::{Event, Ticks};

/// A change that is announced: the event and the tick at which it will happen.
///
/// [`DynamicMaze::announce`](crate::DynamicMaze::announce) gives them.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Announcement {
    at: Ticks,
    event: Event,
}

impl Announcement {
    pub(crate) const fn new(at: Ticks, event: Event) -> Self {
        Self { at, event }
    }

    /// Returns the tick at which the event will happen.
    ///
    /// It is counted from the start of the dynamic maze.
    #[must_use]
    pub const fn at(&self) -> Ticks {
        self.at
    }

    /// Returns the event that will happen.
    #[must_use]
    pub const fn event(&self) -> Event {
        self.event
    }
}
