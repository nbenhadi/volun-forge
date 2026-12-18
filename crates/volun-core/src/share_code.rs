use std::fmt;
use std::str::FromStr;

use crate::generators::{
    AldousBroder, BinaryTree, DepthFirst, Eller, GrowingTree, HuntAndKill, Kruskal, OriginShift,
    Prim, RecursiveDivision, Sidewinder, Wilson,
};
use crate::{GridError, Limits, Maze, MazeError, Percent, Seed, SquareGrid};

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
    /// The size does not make a grid.
    #[error(transparent)]
    Grid(#[from] GridError),
    /// The maze could not be made.
    #[error(transparent)]
    Maze(#[from] MazeError),
}

/// A short text that rebuilds a maze.
///
/// It holds the generation, the algorithm, the size, the seed and, if there is
/// one, the braid.
///
/// ```text
/// VF1-wilson-40x30-42-b20
/// ```
///
/// The generation goes up only if the maze that some algorithm makes for a
/// seed changes, so a code of a generation always gives the same maze. The
/// code does not keep a custom entry or exit, only the default ones.
///
/// ```
/// use volun_core::ShareCode;
///
/// let code: ShareCode = "VF1-depth-first-4x3-7".parse()?;
/// let maze = code.build()?;
/// assert!(maze.is_perfect());
/// assert_eq!(code.to_string(), "VF1-depth-first-4x3-7");
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct ShareCode {
    algorithm: Algorithm,
    width: u32,
    height: u32,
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
            width,
            height,
            seed,
            braid,
        }
    }

    /// Returns the algorithm.
    #[must_use]
    pub const fn algorithm(&self) -> Algorithm {
        self.algorithm
    }

    /// Returns the number of columns.
    #[must_use]
    pub const fn width(&self) -> u32 {
        self.width
    }

    /// Returns the number of rows.
    #[must_use]
    pub const fn height(&self) -> u32 {
        self.height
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
    /// error and asks for no memory.
    ///
    /// ```
    /// use volun_core::ShareCode;
    ///
    /// let code: ShareCode = "VF1-wilson-8x6-42".parse()?;
    /// assert!(code.build()?.is_perfect());
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`ShareCodeError::Grid`] when the size does not make a grid or is
    /// over the limits.
    pub fn build(&self) -> Result<Maze<SquareGrid>, ShareCodeError> {
        self.build_with_limits(Limits::new())
    }

    /// Makes the maze of the code, with the limits that are given.
    ///
    /// Use it only when the source of the code can be trusted.
    ///
    /// # Errors
    ///
    /// Returns [`ShareCodeError::Grid`] when the size does not make a grid or is
    /// over the limits.
    pub fn build_with_limits(&self, limits: Limits) -> Result<Maze<SquareGrid>, ShareCodeError> {
        let builder = Maze::builder(SquareGrid::with_limits(self.width, self.height, limits)?)
            .seed(self.seed)
            .braid(self.braid);
        Ok(match self.algorithm {
            Algorithm::AldousBroder => builder.generator(AldousBroder).build()?,
            Algorithm::BinaryTree => builder.generator(BinaryTree).build()?,
            Algorithm::DepthFirst => builder.generator(DepthFirst).build()?,
            Algorithm::Eller => builder.generator(Eller).build()?,
            Algorithm::GrowingTree => builder.generator(GrowingTree::default()).build()?,
            Algorithm::HuntAndKill => builder.generator(HuntAndKill).build()?,
            Algorithm::Kruskal => builder.generator(Kruskal).build()?,
            Algorithm::OriginShift => builder.generator(OriginShift::default()).build()?,
            Algorithm::Prim => builder.generator(Prim).build()?,
            Algorithm::RecursiveDivision => builder.generator(RecursiveDivision).build()?,
            Algorithm::Sidewinder => builder.generator(Sidewinder).build()?,
            Algorithm::Wilson => builder.generator(Wilson).build()?,
        })
    }
}

impl fmt::Display for ShareCode {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "VF{GENERATION}-{}-{}x{}-{}",
            self.algorithm.name(),
            self.width,
            self.height,
            self.seed.value()
        )?;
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
        let (name, size) = body
            .rsplit_once('-')
            .ok_or_else(|| ShareCodeError::BadSize(echo(body)))?;
        let (width, height) = size
            .split_once('x')
            .and_then(|(width, height)| Some((number(width)?, number(height)?)))
            .ok_or_else(|| ShareCodeError::BadSize(echo(size)))?;
        let algorithm = Algorithm::from_name(name)
            .ok_or_else(|| ShareCodeError::UnknownAlgorithm(echo(name)))?;
        Ok(Self::new(algorithm, width, height, Seed::new(seed), braid))
    }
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
        assert_eq!((parsed.width(), parsed.height()), (12, 7));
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
            hostile.build(),
            Err(ShareCodeError::Grid(GridError::TooLarge))
        );
        let over = code("VF1-wilson-4097x4096-1")?;
        assert_eq!(over.build(), Err(ShareCodeError::Grid(GridError::TooLarge)));
        Ok(())
    }

    #[test]
    fn the_limits_of_a_code_can_be_changed_on_purpose() -> Result<(), Box<dyn std::error::Error>> {
        let ten_by_eleven = code("VF1-wilson-11x10-1")?;
        let less = Limits::new().with_max_cells(109);
        assert_eq!(
            ten_by_eleven.build_with_limits(less),
            Err(ShareCodeError::Grid(GridError::TooLarge))
        );
        let exact = Limits::new().with_max_cells(110);
        assert!(ten_by_eleven.build_with_limits(exact)?.is_perfect());
        Ok(())
    }

    #[test]
    fn a_size_of_zero_is_read_but_does_not_build() -> Result<(), ShareCodeError> {
        assert_eq!(
            code("VF1-wilson-0x3-7")?.build(),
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
            let maze = ShareCode::new(algorithm, 10, 8, Seed::new(3), Percent::NONE).build()?;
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
