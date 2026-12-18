use std::fmt;

/// The shapes of grid that the library has.
///
/// ```
/// use volun_core::GridKind;
///
/// assert_eq!(GridKind::from_name("hexagonal"), Some(GridKind::Hexagonal));
/// assert_eq!(GridKind::Polar.name(), "polar");
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum GridKind {
    /// [`SquareGrid`](crate::SquareGrid).
    Square,
    /// [`ToroidalGrid`](crate::ToroidalGrid).
    Toroidal,
    /// [`HexagonalGrid`](crate::HexagonalGrid).
    Hexagonal,
    /// [`TriangularGrid`](crate::TriangularGrid).
    Triangular,
    /// [`PolarGrid`](crate::PolarGrid).
    Polar,
}

impl GridKind {
    /// Every shape, in the order of the list above.
    pub const ALL: &[Self] = &[
        Self::Square,
        Self::Toroidal,
        Self::Hexagonal,
        Self::Triangular,
        Self::Polar,
    ];

    /// Returns the name used in files and codes, in lower case.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Square => "square",
            Self::Toroidal => "toroidal",
            Self::Hexagonal => "hexagonal",
            Self::Triangular => "triangular",
            Self::Polar => "polar",
        }
    }

    /// Returns the shape that has this name, or `None` if there is none.
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.iter().copied().find(|kind| kind.name() == name)
    }
}

impl fmt::Display for GridKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.name())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_every_shape_once() {
        assert_eq!(GridKind::ALL.len(), 5);
        for (position, kind) in GridKind::ALL.iter().enumerate() {
            assert!(!GridKind::ALL[..position].contains(kind));
        }
    }

    #[test]
    fn a_name_gives_back_its_shape() {
        for &kind in GridKind::ALL {
            assert_eq!(GridKind::from_name(kind.name()), Some(kind));
            assert_eq!(kind.to_string(), kind.name());
        }
        assert_eq!(GridKind::from_name("hex"), None);
        assert_eq!(GridKind::from_name("Square"), None);
        assert_eq!(GridKind::from_name(""), None);
    }

    #[test]
    fn the_names_are_the_ones_of_the_files() {
        let names: Vec<_> = GridKind::ALL.iter().map(|kind| kind.name()).collect();
        assert_eq!(
            names,
            ["square", "toroidal", "hexagonal", "triangular", "polar"]
        );
    }
}
