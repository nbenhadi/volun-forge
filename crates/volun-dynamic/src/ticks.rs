/// An amount of ticks, the unit of time of a dynamic maze.
///
/// A tick has no length. The program that uses the maze decides how many
/// seconds it lasts.
///
/// ```
/// use volun_dynamic::Ticks;
///
/// assert_eq!(Ticks::new(30).value(), 30);
/// assert!(Ticks::new(2) < Ticks::new(3));
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Ticks(u64);

impl Ticks {
    /// Creates an amount of ticks.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the number of ticks.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }

    pub(crate) const fn next(self) -> Self {
        Self(self.0.saturating_add(1))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_its_value() {
        assert_eq!(Ticks::new(0).value(), 0);
        assert_eq!(Ticks::new(41).value(), 41);
    }

    #[test]
    fn has_an_order_and_starts_at_zero() {
        assert!(Ticks::new(2) < Ticks::new(3));
        assert_eq!(Ticks::default(), Ticks::new(0));
    }

    #[test]
    fn the_next_one_is_one_more() {
        assert_eq!(Ticks::new(7).next(), Ticks::new(8));
    }

    #[test]
    fn the_next_one_of_the_last_is_the_last() {
        assert_eq!(Ticks::new(u64::MAX).next(), Ticks::new(u64::MAX));
    }
}
