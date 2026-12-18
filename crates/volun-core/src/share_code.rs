use std::fmt;
use std::str::FromStr;

use crate::generators::{
    AldousBroder, BinaryTree, DepthFirst, Eller, GrowingTree, HuntAndKill, Kruskal, OriginShift,
    Prim, RecursiveDivision, Sidewinder, Wilson,
};
use crate::{
    Grid, GridError, GridKind, HexagonalGrid, Limits, Maze, MazeError, Percent, PolarGrid, Seed,
    SquareGrid, ToroidalGrid, TriangularGrid,
};

const ECHO_LIMIT: usize = 32;
const GENERATION: u32 = 1;

/// A generator that a share code can name.
///
/// ```
/// use volun_core::Algorithm;
///
/// assert_eq!(Algorithm::Wilson.name(), "wilson");
/// assert!(Algorithm::ALL.contains(&Algorithm::DepthFirst));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Algorithm {
    /// [`AldousBroder`](crate::generators::AldousBroder).
    AldousBroder,
    /// [`BinaryTree`](crate::generators::BinaryTree).
    BinaryTree,
    /// [`DepthFirst`](crate::generators::DepthFirst).
    DepthFirst,
    /// [`Eller`](crate::generators::Eller).
    Eller,
    /// [`GrowingTree`](crate::generators::GrowingTree), with its default selection.
    GrowingTree,
    /// [`HuntAndKill`](crate::generators::HuntAndKill).
    HuntAndKill,
    /// [`Kruskal`](crate::generators::Kruskal).
    Kruskal,
    /// [`OriginShift`](crate::generators::OriginShift), with its default steps.
    OriginShift,
    /// [`Prim`](crate::generators::Prim).
    Prim,
    /// [`RecursiveDivision`](crate::generators::RecursiveDivision).
    RecursiveDivision,
    /// [`Sidewinder`](crate::generators::Sidewinder).
    Sidewinder,
    /// [`Wilson`](crate::generators::Wilson).
    Wilson,
}

impl Algorithm {
    /// Every algorithm a share code can name.
    pub const ALL: &[Self] = &[
        Self::AldousBroder,
        Self::BinaryTree,
        Self::DepthFirst,
        Self::Eller,
        Self::GrowingTree,
        Self::HuntAndKill,
        Self::Kruskal,
        Self::OriginShift,
        Self::Prim,
        Self::RecursiveDivision,
        Self::Sidewinder,
        Self::Wilson,
    ];

    /// Returns whether the algorithm can make a maze on a grid of this shape.
    ///
    /// The four that go row by row work on the square grid only.
    ///
    /// ```
    /// use volun_core::{Algorithm, GridKind};
    ///
    /// assert!(Algorithm::Wilson.works_on(GridKind::Polar));
    /// assert!(!Algorithm::Sidewinder.works_on(GridKind::Polar));
    /// assert!(Algorithm::Sidewinder.works_on(GridKind::Square));
    /// ```
    #[must_use]
    pub const fn works_on(self, grid: GridKind) -> bool {
        match self {
            Self::BinaryTree | Self::Eller | Self::RecursiveDivision | Self::Sidewinder => {
                matches!(grid, GridKind::Square)
            }
            _ => true,
        }
    }

    /// Returns the name used in a share code, in lower case.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::AldousBroder => "aldous-broder",
            Self::BinaryTree => "binary-tree",
            Self::DepthFirst => "depth-first",
            Self::Eller => "eller",
            Self::GrowingTree => "growing-tree",
            Self::HuntAndKill => "hunt-and-kill",
            Self::Kruskal => "kruskal",
            Self::OriginShift => "origin-shift",
            Self::Prim => "prim",
            Self::RecursiveDivision => "recursive-division",
            Self::Sidewinder => "sidewinder",
            Self::Wilson => "wilson",
        }
    }

    /// Returns the algorithm that has this name, or `None` if there is none.
    ///
    /// ```
    /// use volun_core::Algorithm;
    ///
    /// assert_eq!(Algorithm::from_name("wilson"), Some(Algorithm::Wilson));
    /// assert_eq!(Algorithm::from_name("maze"), None);
    /// ```
    #[must_use]
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL
            .iter()
            .copied()
            .find(|algorithm| algorithm.name() == name)
    }
}

/// The error of reading or building a share code.
///
/// The text that is wrong is shown escaped and cut to 32 characters, so a long
/// or hostile code cannot fill a screen.
///
/// ```
/// use volun_core::{ShareCode, ShareCodeError};
///
/// assert_eq!("nonsense".parse::<ShareCode>(), Err(ShareCodeError::NotACode));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub enum ShareCodeError {
    /// The text is not a share code.
    #[error("a share code looks like VF1-wilson-40x30-42")]
    NotACode,
    /// The code was made by a generation that this version does not know.
    #[error("the generation {0:?} of the share code is not known, this version reads generation 1")]
    UnsupportedGeneration(String),
    /// The name of the algorithm is not known.
    #[error("unknown algorithm {0:?}")]
    UnknownAlgorithm(String),
    /// The size is not two numbers joined by an x.
    #[error("{0:?} is not a size, a size looks like 40x30")]
    BadSize(String),
    /// The seed is not a whole number.
    #[error("{0:?} is not a seed, a seed is a whole number")]
    BadSeed(String),
    /// The braid is not a b followed by a number from 0 to 100.
    #[error("{0:?} is not a braid, a braid looks like b20")]
    BadBraid(String),
    /// The algorithm cannot make a maze on that shape of grid.
    #[error("the algorithm {} does not work on a {grid} grid", .algorithm.name())]
    NotForGrid {
        /// The algorithm of the code.
        algorithm: Algorithm,
        /// The shape of the grid of the code.
        grid: GridKind,
    },
    /// The size is not the kind of size that the shape of grid takes.
    #[error("a {grid} grid does not take a size like that")]
    SizeNotForGrid {
        /// The shape of the grid of the code.
        grid: GridKind,
    },
    /// The code is for another shape of grid than the one asked for.
    #[error("the code is for a {found} grid, not for a {wanted} grid")]
    WrongGrid {
        /// The shape of the grid in the code.
        found: GridKind,
        /// The shape of the grid that was asked for.
        wanted: GridKind,
    },
    /// The size does not make a grid.
    #[error(transparent)]
    Grid(#[from] GridError),
    /// The maze could not be made.
    #[error(transparent)]
    Maze(#[from] MazeError),
}

/// The size of the grid of a share code.
///
/// ```
/// use volun_core::GridSize;
///
/// let size = GridSize::Rectangle { width: 40, height: 30 };
/// assert_ne!(size, GridSize::Rings(12));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum GridSize {
    /// The columns and the rows of every grid but the polar one.
    Rectangle {
        /// The number of columns.
        width: u32,
        /// The number of rows.
        height: u32,
    },
    /// The rings of a polar grid.
    Rings(u32),
}

impl GridSize {
    const fn fits(self, grid: GridKind) -> bool {
        matches!(grid, GridKind::Polar) == matches!(self, Self::Rings(_))
    }
}

/// A short text that rebuilds a maze.
///
/// It holds the generation, the algorithm, the grid, the size, the seed and, if
/// there is one, the braid.
///
/// ```text
/// VF1-wilson-40x30-42-b20
/// VF1-wilson-hexagonal-40x30-42
/// VF1-wilson-polar-12-42
/// ```
///
/// The square grid is the one that is left out, so the codes of before still
/// work. The generation goes up only if the maze that some algorithm makes for
/// a seed changes, so a code of a generation always gives the same maze. The
/// code does not keep a custom entry or exit, only the default ones.
///
/// ```
/// use volun_core::{ShareCode, SquareGrid};
///
/// let code: ShareCode = "VF1-depth-first-4x3-7".parse()?;
/// let maze = code.build::<SquareGrid>()?;
/// assert!(maze.is_perfect());
/// assert_eq!(code.to_string(), "VF1-depth-first-4x3-7");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShareCode {
    algorithm: Algorithm,
    grid: GridKind,
    size: GridSize,
    seed: Seed,
    braid: Percent,
}

impl ShareCode {
    /// Creates a code for a maze of a square grid.
    #[must_use]
    pub const fn new(
        algorithm: Algorithm,
        width: u32,
        height: u32,
        seed: Seed,
        braid: Percent,
    ) -> Self {
        Self {
            algorithm,
            grid: GridKind::Square,
            size: GridSize::Rectangle { width, height },
            seed,
            braid,
        }
    }

    /// Creates a code for a maze of any shape of grid.
    ///
    /// ```
    /// use volun_core::{Algorithm, GridKind, GridSize, Percent, Seed, ShareCode};
    ///
    /// let (seed, braid) = (Seed::new(42), Percent::NONE);
    /// let code = ShareCode::on(GridKind::Polar, GridSize::Rings(12), Algorithm::Wilson, seed, braid)?;
    /// assert_eq!(code.to_string(), "VF1-wilson-polar-12-42");
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ShareCodeError::SizeNotForGrid`] when the size is rings and the
    /// grid is not polar, or the other way round, and
    /// [`ShareCodeError::NotForGrid`] when the algorithm cannot make a maze on
    /// that shape of grid.
    pub fn on(
        grid: GridKind,
        size: GridSize,
        algorithm: Algorithm,
        seed: Seed,
        braid: Percent,
    ) -> Result<Self, ShareCodeError> {
        if !size.fits(grid) {
            return Err(ShareCodeError::SizeNotForGrid { grid });
        }
        if !algorithm.works_on(grid) {
            return Err(ShareCodeError::NotForGrid { algorithm, grid });
        }
        Ok(Self {
            algorithm,
            grid,
            size,
            seed,
            braid,
        })
    }

    /// Returns the algorithm.
    #[must_use]
    pub const fn algorithm(&self) -> Algorithm {
        self.algorithm
    }

    /// Returns the shape of the grid.
    #[must_use]
    pub const fn grid(&self) -> GridKind {
        self.grid
    }

    /// Returns the size of the grid.
    #[must_use]
    pub const fn size(&self) -> GridSize {
        self.size
    }

    /// Returns the seed.
    #[must_use]
    pub const fn seed(&self) -> Seed {
        self.seed
    }

    /// Returns the braid. It is none when the code has no braid.
    #[must_use]
    pub const fn braid(&self) -> Percent {
        self.braid
    }

    /// Makes the maze of the code, with the default [`Limits`].
    ///
    /// A code can come from anywhere, so a size over the default limit gives an
    /// error and asks for no memory. The type of the grid must be the shape that
    /// the code names, which [`grid`](Self::grid) tells.
    ///
    /// ```
    /// use volun_core::{ShareCode, SquareGrid};
    ///
    /// let code: ShareCode = "VF1-wilson-8x6-42".parse()?;
    /// assert!(code.build::<SquareGrid>()?.is_perfect());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ShareCodeError::WrongGrid`] when the code is for another shape
    /// of grid than `G`, and [`ShareCodeError::Grid`] when the size does not
    /// make a grid or is over the limits.
    pub fn build<G: CodeGrid>(&self) -> Result<Maze<G>, ShareCodeError> {
        self.build_with_limits(Limits::new())
    }

    /// Makes the maze of the code, with the limits that are given.
    ///
    /// Use it only when the source of the code can be trusted.
    ///
    /// # Errors
    ///
    /// Returns [`ShareCodeError::WrongGrid`] when the code is for another shape
    /// of grid than `G`, and [`ShareCodeError::Grid`] when the size does not
    /// make a grid or is over the limits.
    pub fn build_with_limits<G: CodeGrid>(
        &self,
        limits: Limits,
    ) -> Result<Maze<G>, ShareCodeError> {
        if G::KIND != self.grid {
            return Err(ShareCodeError::WrongGrid {
                found: self.grid,
                wanted: G::KIND,
            });
        }
        let grid = G::from_size(self.size, limits)?;
        G::carve(self, grid)
    }
}

/// A grid that a share code can build a maze on.
///
/// It is implemented by the grids of the library only.
pub trait CodeGrid: sealed::CodeGridParts {}

impl<G: sealed::CodeGridParts> CodeGrid for G {}

mod sealed {
    use super::{GridKind, GridSize, Limits, Maze, ShareCode, ShareCodeError};
    use crate::Grid;

    pub trait CodeGridParts: Grid + Copy {
        const KIND: GridKind;

        fn from_size(size: GridSize, limits: Limits) -> Result<Self, ShareCodeError>;

        fn carve(code: &ShareCode, grid: Self) -> Result<Maze<Self>, ShareCodeError>;
    }
}

fn rectangle_of(size: GridSize, grid: GridKind) -> Result<(u32, u32), ShareCodeError> {
    match size {
        GridSize::Rectangle { width, height } => Ok((width, height)),
        GridSize::Rings(_) => Err(ShareCodeError::SizeNotForGrid { grid }),
    }
}

fn carve_generic<G: Grid>(code: &ShareCode, grid: G) -> Result<Maze<G>, ShareCodeError> {
    let builder = Maze::builder(grid).seed(code.seed).braid(code.braid);
    Ok(match code.algorithm {
        Algorithm::AldousBroder => builder.generator(AldousBroder).build()?,
        Algorithm::DepthFirst => builder.generator(DepthFirst).build()?,
        Algorithm::GrowingTree => builder.generator(GrowingTree::default()).build()?,
        Algorithm::HuntAndKill => builder.generator(HuntAndKill).build()?,
        Algorithm::Kruskal => builder.generator(Kruskal).build()?,
        Algorithm::OriginShift => builder.generator(OriginShift::default()).build()?,
        Algorithm::Prim => builder.generator(Prim).build()?,
        Algorithm::Wilson => builder.generator(Wilson).build()?,
        Algorithm::BinaryTree
        | Algorithm::Eller
        | Algorithm::RecursiveDivision
        | Algorithm::Sidewinder => {
            return Err(ShareCodeError::NotForGrid {
                algorithm: code.algorithm,
                grid: code.grid,
            });
        }
    })
}

impl sealed::CodeGridParts for SquareGrid {
    const KIND: GridKind = GridKind::Square;

    fn from_size(size: GridSize, limits: Limits) -> Result<Self, ShareCodeError> {
        let (width, height) = rectangle_of(size, Self::KIND)?;
        Ok(Self::with_limits(width, height, limits)?)
    }

    fn carve(code: &ShareCode, grid: Self) -> Result<Maze<Self>, ShareCodeError> {
        let builder = Maze::builder(grid).seed(code.seed).braid(code.braid);
        Ok(match code.algorithm {
            Algorithm::BinaryTree => builder.generator(BinaryTree).build()?,
            Algorithm::Eller => builder.generator(Eller).build()?,
            Algorithm::RecursiveDivision => builder.generator(RecursiveDivision).build()?,
            Algorithm::Sidewinder => builder.generator(Sidewinder).build()?,
            _ => carve_generic(code, grid)?,
        })
    }
}

macro_rules! rectangular_code_grid {
    ($grid:ty, $kind:expr) => {
        impl sealed::CodeGridParts for $grid {
            const KIND: GridKind = $kind;

            fn from_size(size: GridSize, limits: Limits) -> Result<Self, ShareCodeError> {
                let (width, height) = rectangle_of(size, Self::KIND)?;
                Ok(Self::with_limits(width, height, limits)?)
            }

            fn carve(code: &ShareCode, grid: Self) -> Result<Maze<Self>, ShareCodeError> {
                carve_generic(code, grid)
            }
        }
    };
}

rectangular_code_grid!(ToroidalGrid, GridKind::Toroidal);
rectangular_code_grid!(HexagonalGrid, GridKind::Hexagonal);
rectangular_code_grid!(TriangularGrid, GridKind::Triangular);

impl sealed::CodeGridParts for PolarGrid {
    const KIND: GridKind = GridKind::Polar;

    fn from_size(size: GridSize, limits: Limits) -> Result<Self, ShareCodeError> {
        match size {
            GridSize::Rings(rings) => Ok(Self::with_limits(rings, limits)?),
            GridSize::Rectangle { .. } => Err(ShareCodeError::SizeNotForGrid { grid: Self::KIND }),
        }
    }

    fn carve(code: &ShareCode, grid: Self) -> Result<Maze<Self>, ShareCodeError> {
        carve_generic(code, grid)
    }
}

impl fmt::Display for GridSize {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Rectangle { width, height } => write!(formatter, "{width}x{height}"),
            Self::Rings(rings) => write!(formatter, "{rings}"),
        }
    }
}

impl fmt::Display for ShareCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "VF{GENERATION}-{}", self.algorithm.name())?;
        if self.grid != GridKind::Square {
            write!(formatter, "-{}", self.grid)?;
        }
        write!(formatter, "-{}-{}", self.size, self.seed.value())?;
        if self.braid != Percent::NONE {
            write!(formatter, "-b{}", self.braid.value())?;
        }
        Ok(())
    }
}

impl FromStr for ShareCode {
    type Err = ShareCodeError;

    fn from_str(text: &str) -> Result<Self, Self::Err> {
        let text = text.to_ascii_lowercase();
        let rest = text.strip_prefix("vf").ok_or(ShareCodeError::NotACode)?;
        let (generation, body) = rest.split_once('-').ok_or(ShareCodeError::NotACode)?;
        if generation.is_empty() || !generation.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(ShareCodeError::NotACode);
        }
        if generation != GENERATION.to_string() {
            return Err(ShareCodeError::UnsupportedGeneration(echo(generation)));
        }
        let (body, braid) = match body.rsplit_once('-') {
            Some((head, tail)) if is_braid(tail) => (head, read_braid(tail)?),
            _ => (body, Percent::NONE),
        };
        let (body, seed) = body
            .rsplit_once('-')
            .ok_or_else(|| ShareCodeError::BadSeed(echo(body)))?;
        let seed = number(seed).ok_or_else(|| ShareCodeError::BadSeed(echo(seed)))?;
        let (head, size) = body
            .rsplit_once('-')
            .ok_or_else(|| ShareCodeError::BadSize(echo(body)))?;
        let (name, grid) = split_grid(head);
        let size = read_size(size, grid).ok_or_else(|| ShareCodeError::BadSize(echo(size)))?;
        let algorithm = Algorithm::from_name(name)
            .ok_or_else(|| ShareCodeError::UnknownAlgorithm(echo(name)))?;
        Self::on(grid, size, algorithm, Seed::new(seed), braid)
    }
}

fn split_grid(head: &str) -> (&str, GridKind) {
    head.rsplit_once('-')
        .and_then(|(name, grid)| Some((name, GridKind::from_name(grid)?)))
        .unwrap_or((head, GridKind::Square))
}

fn read_size(text: &str, grid: GridKind) -> Option<GridSize> {
    if grid == GridKind::Polar {
        return number(text).map(GridSize::Rings);
    }
    let (width, height) = text.split_once('x')?;
    Some(GridSize::Rectangle {
        width: number(width)?,
        height: number(height)?,
    })
}

fn echo(text: &str) -> String {
    let mut shown: String = text.chars().take(ECHO_LIMIT).collect();
    if shown.len() < text.len() {
        shown.push_str("...");
    }
    shown
}

fn number<T: FromStr>(text: &str) -> Option<T> {
    if text.is_empty() || !text.bytes().all(|byte| byte.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

fn is_braid(segment: &str) -> bool {
    segment
        .strip_prefix('b')
        .is_some_and(|digits| digits.bytes().all(|byte| byte.is_ascii_digit()))
}

fn read_braid(segment: &str) -> Result<Percent, ShareCodeError> {
    segment
        .strip_prefix('b')
        .and_then(number::<u8>)
        .filter(|value| *value <= 100)
        .map(Percent::new)
        .ok_or_else(|| ShareCodeError::BadBraid(echo(segment)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn code(text: &str) -> Result<ShareCode, ShareCodeError> {
        text.parse()
    }

    #[test]
    fn writes_the_code_with_and_without_a_braid() {
        let plain = ShareCode::new(Algorithm::DepthFirst, 4, 3, Seed::new(7), Percent::NONE);
        assert_eq!(plain.to_string(), "VF1-depth-first-4x3-7");
        let braided = ShareCode::new(Algorithm::Wilson, 40, 30, Seed::new(42), Percent::new(20));
        assert_eq!(braided.to_string(), "VF1-wilson-40x30-42-b20");
    }

    #[test]
    fn the_list_of_algorithms_is_a_slice_that_can_grow() {
        let all: &[Algorithm] = Algorithm::ALL;
        assert_eq!(all.len(), 12);
    }

    #[test]
    fn every_algorithm_has_its_name_and_comes_back_from_it() {
        let names: Vec<_> = Algorithm::ALL
            .iter()
            .map(|algorithm| algorithm.name())
            .collect();
        assert_eq!(
            names,
            [
                "aldous-broder",
                "binary-tree",
                "depth-first",
                "eller",
                "growing-tree",
                "hunt-and-kill",
                "kruskal",
                "origin-shift",
                "prim",
                "recursive-division",
                "sidewinder",
                "wilson"
            ]
        );
        for &algorithm in Algorithm::ALL {
            assert_eq!(Algorithm::from_name(algorithm.name()), Some(algorithm));
        }
        assert_eq!(Algorithm::from_name("maze"), None);
    }

    #[test]
    fn reading_what_was_written_gives_the_same_code() -> Result<(), ShareCodeError> {
        for &algorithm in Algorithm::ALL {
            for braid in [Percent::NONE, Percent::new(35), Percent::ALL] {
                let original = ShareCode::new(algorithm, 40, 30, Seed::new(u64::MAX), braid);
                assert_eq!(code(&original.to_string())?, original);
            }
        }
        Ok(())
    }

    #[test]
    fn reads_the_parts_of_a_code() -> Result<(), ShareCodeError> {
        let parsed = code("VF1-recursive-division-12x7-99-b5")?;
        assert_eq!(parsed.algorithm(), Algorithm::RecursiveDivision);
        assert_eq!(parsed.size(), rectangle(12, 7));
        assert_eq!(parsed.seed(), Seed::new(99));
        assert_eq!(parsed.braid(), Percent::new(5));
        assert_eq!(code("VF1-sidewinder-3x3-0")?.braid(), Percent::NONE);
        Ok(())
    }

    #[test]
    fn does_not_mind_the_case() -> Result<(), ShareCodeError> {
        assert_eq!(
            code("vf1-WILSON-40X30-42-B20")?,
            code("VF1-wilson-40x30-42-b20")?
        );
        Ok(())
    }

    #[test]
    fn says_when_the_text_is_not_a_code() {
        assert_eq!(code(""), Err(ShareCodeError::NotACode));
        assert_eq!(code("hello"), Err(ShareCodeError::NotACode));
        assert_eq!(code("wilson-4x3-7"), Err(ShareCodeError::NotACode));
        assert_eq!(code("VF-wilson-4x3-7"), Err(ShareCodeError::NotACode));
    }

    #[test]
    fn says_when_the_generation_is_not_known() {
        assert_eq!(
            code("VF2-wilson-4x3-7"),
            Err(ShareCodeError::UnsupportedGeneration("2".to_owned()))
        );
    }

    #[test]
    fn says_what_part_is_wrong() {
        assert_eq!(
            code("VF1-maze-4x3-7"),
            Err(ShareCodeError::UnknownAlgorithm("maze".to_owned()))
        );
        assert_eq!(
            code("VF1-wilson-4-7"),
            Err(ShareCodeError::BadSize("4".to_owned()))
        );
        assert_eq!(
            code("VF1-wilson-4x-7"),
            Err(ShareCodeError::BadSize("4x".to_owned()))
        );
        assert_eq!(
            code("VF1-wilson-4x3"),
            Err(ShareCodeError::BadSeed("4x3".to_owned()))
        );
        assert_eq!(
            code("VF1-wilson-4x3-x"),
            Err(ShareCodeError::BadSeed("x".to_owned()))
        );
        assert_eq!(
            code("VF1-wilson-4x3--7"),
            Err(ShareCodeError::BadSize(String::new()))
        );
        assert_eq!(
            code("VF1-wilson-4x3-18446744073709551616"),
            Err(ShareCodeError::BadSeed("18446744073709551616".to_owned()))
        );
        assert_eq!(
            code("VF1-wilson-4x3-7-b101"),
            Err(ShareCodeError::BadBraid("b101".to_owned()))
        );
        assert_eq!(
            code("VF1-wilson-4x3-7-b"),
            Err(ShareCodeError::BadBraid("b".to_owned()))
        );
    }

    #[test]
    fn a_code_of_a_huge_size_is_refused_and_builds_nothing() -> Result<(), ShareCodeError> {
        let hostile = code("VF1-depth-first-65535x65535-1")?;
        assert_eq!(
            hostile.build::<SquareGrid>(),
            Err(ShareCodeError::Grid(GridError::TooLarge))
        );
        let over = code("VF1-wilson-4097x4096-1")?;
        assert_eq!(
            over.build::<SquareGrid>(),
            Err(ShareCodeError::Grid(GridError::TooLarge))
        );
        Ok(())
    }

    #[test]
    fn the_limits_of_a_code_can_be_changed_on_purpose() -> Result<(), Box<dyn std::error::Error>> {
        let ten_by_eleven = code("VF1-wilson-11x10-1")?;
        let less = Limits::new().with_max_cells(109);
        assert_eq!(
            ten_by_eleven.build_with_limits::<SquareGrid>(less),
            Err(ShareCodeError::Grid(GridError::TooLarge))
        );
        let exact = Limits::new().with_max_cells(110);
        assert!(
            ten_by_eleven
                .build_with_limits::<SquareGrid>(exact)?
                .is_perfect()
        );
        Ok(())
    }

    #[test]
    fn a_size_of_zero_is_read_but_does_not_build() -> Result<(), ShareCodeError> {
        assert_eq!(
            code("VF1-wilson-0x3-7")?.build::<SquareGrid>(),
            Err(ShareCodeError::Grid(GridError::Empty))
        );
        Ok(())
    }

    #[test]
    fn builds_the_maze_that_the_builder_makes() -> Result<(), Box<dyn std::error::Error>> {
        let built = code("VF1-depth-first-4x3-7")?.build()?;
        let made = Maze::generate(SquareGrid::new(4, 3)?, &DepthFirst, Seed::new(7))?;
        assert_eq!(built, made);
        let braided = code("VF1-wilson-12x9-5-b40")?.build()?;
        let by_builder = Maze::builder(SquareGrid::new(12, 9)?)
            .generator(Wilson)
            .seed(5)
            .braid(Percent::new(40))
            .build()?;
        assert_eq!(braided, by_builder);
        Ok(())
    }

    #[test]
    fn every_algorithm_builds_a_perfect_maze() -> Result<(), Box<dyn std::error::Error>> {
        for &algorithm in Algorithm::ALL {
            let maze = ShareCode::new(algorithm, 10, 8, Seed::new(3), Percent::NONE)
                .build::<SquareGrid>()?;
            assert!(maze.is_perfect(), "{}", algorithm.name());
        }
        Ok(())
    }

    #[test]
    fn an_error_shows_the_text_with_its_control_characters_escaped() {
        let message = code("VF1-wi\u{1b}[2Jn-4x3-7").map_err(|error| error.to_string());
        assert_eq!(
            message,
            Err("unknown algorithm \"wi\\u{1b}[2jn\"".to_owned())
        );
    }

    #[test]
    fn an_error_keeps_only_the_start_of_a_long_text() {
        for text in [
            format!("VF1-{}-4x3-7", "a".repeat(100_000)),
            format!("VF1-wilson-{}-7", "4".repeat(100_000)),
            format!("VF1-wilson-4x3-{}", "7".repeat(100_000)),
            format!("VF1-wilson-4x3-7-b{}", "1".repeat(100_000)),
            format!("VF{}-wilson-4x3-7", "2".repeat(100_000)),
        ] {
            let message = code(&text).map_err(|error| error.to_string());
            assert!(
                matches!(&message, Err(shown) if shown.len() < 200),
                "{message:?}"
            );
        }
    }

    fn rectangle(width: u32, height: u32) -> GridSize {
        GridSize::Rectangle { width, height }
    }

    fn on(grid: GridKind, size: GridSize, algorithm: Algorithm) -> ShareCode {
        let made = ShareCode::on(grid, size, algorithm, Seed::new(42), Percent::NONE);
        made.unwrap_or_else(|error| panic!("{grid} {algorithm:?}: {error}"))
    }

    #[test]
    fn writes_the_grid_in_the_code_unless_it_is_square() {
        let plain = |grid, size| on(grid, size, Algorithm::Wilson).to_string();
        assert_eq!(
            plain(GridKind::Square, rectangle(40, 30)),
            "VF1-wilson-40x30-42"
        );
        assert_eq!(
            plain(GridKind::Hexagonal, rectangle(40, 30)),
            "VF1-wilson-hexagonal-40x30-42"
        );
        assert_eq!(
            plain(GridKind::Toroidal, rectangle(8, 6)),
            "VF1-wilson-toroidal-8x6-42"
        );
        assert_eq!(
            plain(GridKind::Triangular, rectangle(9, 5)),
            "VF1-wilson-triangular-9x5-42"
        );
        assert_eq!(
            plain(GridKind::Polar, GridSize::Rings(12)),
            "VF1-wilson-polar-12-42"
        );
        let braided = ShareCode::on(
            GridKind::Polar,
            GridSize::Rings(12),
            Algorithm::DepthFirst,
            Seed::new(7),
            Percent::new(20),
        );
        assert_eq!(
            braided.map(|code| code.to_string()),
            Ok("VF1-depth-first-polar-12-7-b20".to_owned())
        );
    }

    #[test]
    fn a_code_of_a_square_grid_made_with_new_has_no_grid_in_it() {
        let made = ShareCode::new(Algorithm::Wilson, 4, 3, Seed::new(7), Percent::NONE);
        assert_eq!(made.grid(), GridKind::Square);
        assert_eq!(made.size(), rectangle(4, 3));
        assert_eq!(made.to_string(), "VF1-wilson-4x3-7");
    }

    #[test]
    fn reading_what_was_written_gives_the_same_code_on_every_grid() -> Result<(), ShareCodeError> {
        for &grid in GridKind::ALL {
            let size = if grid == GridKind::Polar {
                GridSize::Rings(9)
            } else {
                rectangle(7, 5)
            };
            for &algorithm in Algorithm::ALL.iter().filter(|a| a.works_on(grid)) {
                for braid in [Percent::NONE, Percent::new(35), Percent::ALL] {
                    let original =
                        ShareCode::on(grid, size, algorithm, Seed::new(u64::MAX), braid)?;
                    assert_eq!(code(&original.to_string())?, original, "{original}");
                }
            }
        }
        Ok(())
    }

    #[test]
    fn reads_the_parts_of_a_code_with_a_grid() -> Result<(), ShareCodeError> {
        let hexagonal = code("VF1-hunt-and-kill-hexagonal-12x7-99-b5")?;
        assert_eq!(hexagonal.algorithm(), Algorithm::HuntAndKill);
        assert_eq!(hexagonal.grid(), GridKind::Hexagonal);
        assert_eq!(hexagonal.size(), rectangle(12, 7));
        assert_eq!(hexagonal.seed(), Seed::new(99));
        assert_eq!(hexagonal.braid(), Percent::new(5));
        let polar = code("VF1-prim-polar-12-0")?;
        assert_eq!(
            (polar.grid(), polar.size()),
            (GridKind::Polar, GridSize::Rings(12))
        );
        Ok(())
    }

    #[test]
    fn a_code_may_say_square_and_it_reads_the_same() -> Result<(), ShareCodeError> {
        assert_eq!(code("VF1-wilson-square-4x3-7")?, code("VF1-wilson-4x3-7")?);
        assert_eq!(
            code("vf1-WILSON-POLAR-12-42")?,
            code("VF1-wilson-polar-12-42")?
        );
        Ok(())
    }

    #[test]
    fn says_when_the_algorithm_cannot_work_on_the_grid() {
        for name in ["binary-tree", "eller", "recursive-division", "sidewinder"] {
            for grid in ["toroidal", "hexagonal", "triangular"] {
                let text = format!("VF1-{name}-{grid}-4x3-7");
                assert!(
                    matches!(code(&text), Err(ShareCodeError::NotForGrid { .. })),
                    "{text}"
                );
            }
            assert!(matches!(
                code(&format!("VF1-{name}-polar-4-7")),
                Err(ShareCodeError::NotForGrid { .. })
            ));
            assert!(code(&format!("VF1-{name}-4x3-7")).is_ok());
        }
        assert_eq!(
            code("VF1-sidewinder-hexagonal-4x3-7"),
            Err(ShareCodeError::NotForGrid {
                algorithm: Algorithm::Sidewinder,
                grid: GridKind::Hexagonal
            })
        );
        assert_eq!(
            ShareCode::on(
                GridKind::Polar,
                GridSize::Rings(4),
                Algorithm::Eller,
                Seed::new(1),
                Percent::NONE
            ),
            Err(ShareCodeError::NotForGrid {
                algorithm: Algorithm::Eller,
                grid: GridKind::Polar
            })
        );
    }

    #[test]
    fn says_when_the_size_is_not_the_one_of_the_grid() {
        assert_eq!(
            code("VF1-wilson-polar-4x3-7"),
            Err(ShareCodeError::BadSize("4x3".to_owned()))
        );
        assert_eq!(
            code("VF1-wilson-hexagonal-12-7"),
            Err(ShareCodeError::BadSize("12".to_owned()))
        );
        assert_eq!(
            code("VF1-wilson-polar--7"),
            Err(ShareCodeError::BadSize(String::new()))
        );
        for (grid, size) in [
            (GridKind::Polar, rectangle(4, 3)),
            (GridKind::Hexagonal, GridSize::Rings(4)),
            (GridKind::Square, GridSize::Rings(4)),
        ] {
            assert_eq!(
                ShareCode::on(grid, size, Algorithm::Wilson, Seed::new(1), Percent::NONE),
                Err(ShareCodeError::SizeNotForGrid { grid })
            );
        }
    }

    #[test]
    fn builds_a_perfect_maze_on_each_grid_and_the_same_one_each_time()
    -> Result<(), Box<dyn std::error::Error>> {
        fn check<G: CodeGrid + PartialEq + std::fmt::Debug>(
            text: &str,
            cells: usize,
        ) -> Result<(), ShareCodeError> {
            let first = code(text)?.build::<G>()?;
            assert!(first.is_perfect(), "{text}");
            assert_eq!(first.grid().cell_count(), cells, "{text}");
            assert_eq!(first, code(text)?.build::<G>()?, "{text}");
            Ok(())
        }
        check::<SquareGrid>("VF1-wilson-8x6-42", 48)?;
        check::<ToroidalGrid>("VF1-wilson-toroidal-8x6-42", 48)?;
        check::<HexagonalGrid>("VF1-kruskal-hexagonal-8x6-42", 48)?;
        check::<TriangularGrid>("VF1-prim-triangular-8x6-42", 48)?;
        check::<PolarGrid>("VF1-depth-first-polar-5-42", 1 + 6 + 12 + 12 + 24)?;
        Ok(())
    }

    #[test]
    fn a_code_builds_only_on_its_own_grid() {
        let text = "VF1-wilson-hexagonal-8x6-42";
        assert_eq!(
            code(text).map(|parsed| parsed.build::<SquareGrid>().map(|_| ())),
            Ok(Err(ShareCodeError::WrongGrid {
                found: GridKind::Hexagonal,
                wanted: GridKind::Square
            }))
        );
        assert_eq!(
            code("VF1-wilson-8x6-42").map(|parsed| parsed.build::<PolarGrid>().map(|_| ())),
            Ok(Err(ShareCodeError::WrongGrid {
                found: GridKind::Square,
                wanted: GridKind::Polar
            }))
        );
    }

    #[test]
    fn a_code_of_a_huge_grid_is_refused_on_each_grid_and_builds_nothing() {
        let refused = |text: &str, grid: GridKind| {
            let parsed = code(text).map_err(|error| error.to_string());
            let outcome = match grid {
                GridKind::Toroidal => parsed.map(|c| c.build::<ToroidalGrid>().map(|_| ())),
                GridKind::Hexagonal => parsed.map(|c| c.build::<HexagonalGrid>().map(|_| ())),
                GridKind::Triangular => parsed.map(|c| c.build::<TriangularGrid>().map(|_| ())),
                _ => parsed.map(|c| c.build::<PolarGrid>().map(|_| ())),
            };
            matches!(outcome, Ok(Err(ShareCodeError::Grid(GridError::TooLarge))))
        };
        assert!(refused(
            "VF1-wilson-toroidal-100000x100000-1",
            GridKind::Toroidal
        ));
        assert!(refused(
            "VF1-wilson-hexagonal-100000x100000-1",
            GridKind::Hexagonal
        ));
        assert!(refused(
            "VF1-wilson-triangular-100000x100000-1",
            GridKind::Triangular
        ));
        assert!(refused("VF1-wilson-polar-4294967295-1", GridKind::Polar));
    }

    #[test]
    fn a_code_rebuilds_the_drawing_of_the_reference_maze() -> Result<(), Box<dyn std::error::Error>>
    {
        let maze = code("VF1-depth-first-4x3-7")?.build()?;
        assert_eq!(
            maze.to_ascii(),
            "+---+---+---+---+\n|           |   |\n+   +---+---+   +\n|   |       |   |\n+   +   +   +   +\n|       |       |\n+---+---+---+---+\n"
        );
        Ok(())
    }
}
