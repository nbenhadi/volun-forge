/// A share from 0 to 100 percent, as a whole number.
///
/// It is a whole number and not a decimal because a decimal can give a
/// different result on a different platform, and the same seed must give the
/// same maze everywhere.
///
/// ```
/// use volun_core::Percent;
///
/// assert_eq!(Percent::new(20).value(), 20);
/// assert_eq!(Percent::new(250), Percent::ALL);
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Percent(u8);

impl Percent {
    /// No share at all.
    pub const NONE: Self = Self(0);

    /// The whole of it.
    pub const ALL: Self = Self(100);

    /// Creates a share. A value over 100 is taken as 100.
    #[must_use]
    pub const fn new(value: u8) -> Self {
        if value > 100 { Self(100) } else { Self(value) }
    }

    /// Returns the number, from 0 to 100.
    #[must_use]
    pub const fn value(self) -> u8 {
        self.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_a_value_up_to_a_hundred() {
        assert_eq!(Percent::new(0).value(), 0);
        assert_eq!(Percent::new(37).value(), 37);
        assert_eq!(Percent::new(100).value(), 100);
    }

    #[test]
    fn takes_a_value_over_a_hundred_as_a_hundred() {
        assert_eq!(Percent::new(101), Percent::ALL);
        assert_eq!(Percent::new(255), Percent::ALL);
    }

    #[test]
    fn has_the_two_ends_and_an_order() {
        assert_eq!(Percent::NONE.value(), 0);
        assert_eq!(Percent::ALL.value(), 100);
        assert!(Percent::new(20) < Percent::new(21));
        assert_eq!(Percent::default(), Percent::NONE);
    }
}
