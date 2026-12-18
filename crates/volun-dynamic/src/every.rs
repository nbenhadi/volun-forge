use crate::Ticks;

/// A rule of time: it is due once every so many ticks.
///
/// It is due at the multiples of its interval, so an interval of 3 is due at
/// the ticks 3, 6, 9 and so on. An interval of zero is never due.
///
/// ```
/// use volun_dynamic::{Every, Ticks};
///
/// let every = Every::new(Ticks::new(3));
/// assert!(!every.is_due(Ticks::new(2)));
/// assert!(every.is_due(Ticks::new(3)));
/// assert!(every.is_due(Ticks::new(6)));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Every {
    interval: Ticks,
}

impl Every {
    /// Creates a rule that is due once every `interval` ticks.
    #[must_use]
    pub const fn new(interval: Ticks) -> Self {
        Self { interval }
    }

    /// Returns the ticks between two due times.
    #[must_use]
    pub const fn interval(self) -> Ticks {
        self.interval
    }

    /// Tells if the rule is due at the tick `now`.
    #[must_use]
    pub const fn is_due(self, now: Ticks) -> bool {
        matches!(now.value().checked_rem(self.interval.value()), Some(0))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_due_at_the_multiples_of_its_interval() {
        let every = Every::new(Ticks::new(3));
        let due: Vec<u64> = (1..=10).filter(|n| every.is_due(Ticks::new(*n))).collect();
        assert_eq!(due, [3, 6, 9]);
    }

    #[test]
    fn an_interval_of_one_is_due_at_every_tick() {
        let every = Every::new(Ticks::new(1));
        assert!((1..=10).all(|n| every.is_due(Ticks::new(n))));
    }

    #[test]
    fn an_interval_of_zero_is_never_due() {
        let every = Every::new(Ticks::new(0));
        assert!((0..=10).all(|n| !every.is_due(Ticks::new(n))));
    }

    #[test]
    fn gives_back_its_interval() {
        assert_eq!(Every::new(Ticks::new(30)).interval(), Ticks::new(30));
    }
}
