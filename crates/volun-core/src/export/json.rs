use serde::{Deserialize, Serialize};

use crate::{
    CellId, GridError, GridKind, HexagonalGrid, Limits, Maze, MazeError, PolarGrid, SquareGrid,
    ToroidalGrid, TriangularGrid,
};

const FORMAT: u32 = 1;

/// The error of reading a maze from JSON.
///
/// ```
/// use volun_core::export::JsonError;
/// use volun_core::{Maze, SquareGrid};
///
/// let maze = Maze::<SquareGrid>::from_json("this is not json");
/// assert!(matches!(maze, Err(JsonError::Syntax(_))));
/// ```
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum JsonError {
    /// The text is not JSON, or it does not have the fields of a maze.
    #[error("invalid json: {0}")]
    Syntax(#[from] serde_json::Error),
    /// The number of the format is not one that this version can read.
    #[error("the format {0} is not known, this version reads format 1")]
    UnsupportedFormat(u32),
    /// The grid cannot be made.
    #[error(transparent)]
    Grid(#[from] GridError),
    /// The file holds a grid of another shape than the one it is read as.
    #[error("the file holds a {found} grid and not a {wanted} grid")]
    WrongGrid {
        /// The shape that the file holds.
        found: GridKind,
        /// The shape that it was read as.
        wanted: GridKind,
    },
    /// A passage, the entry or the exit does not fit in the grid.
    #[error(transparent)]
    Maze(#[from] MazeError),
}

#[derive(Debug, Deserialize)]
struct Header {
    format: u32,
}

#[derive(Debug, Serialize, Deserialize)]
struct File {
    format: u32,
    #[serde(default)]
    volun_forge: String,
    grid: GridFile,
    entry: u32,
    exit: u32,
    passages: Vec<[u32; 2]>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum GridFile {
    Square { width: u32, height: u32 },
    Toroidal { width: u32, height: u32 },
    Hexagonal { width: u32, height: u32 },
    Triangular { width: u32, height: u32 },
    Polar { rings: u32 },
}

impl GridFile {
    const fn kind(&self) -> GridKind {
        match self {
            Self::Square { .. } => GridKind::Square,
            Self::Toroidal { .. } => GridKind::Toroidal,
            Self::Hexagonal { .. } => GridKind::Hexagonal,
            Self::Triangular { .. } => GridKind::Triangular,
            Self::Polar { .. } => GridKind::Polar,
        }
    }
}

#[derive(Debug, Deserialize)]
struct Peek {
    grid: GridFile,
}

mod sealed {
    use super::{GridFile, JsonError, Limits};

    pub trait FileGrid: crate::Grid + Sized {
        fn describe(&self) -> GridFile;

        fn build(file: &GridFile, limits: Limits) -> Result<Self, JsonError>;
    }
}

use sealed::FileGrid;

/// A grid that a maze can be written on as JSON.
///
/// It is implemented by the grids of the library only.
pub trait JsonGrid: FileGrid + Copy {}

impl<G: FileGrid + Copy> JsonGrid for G {}

macro_rules! sided_grid {
    ($grid:ident, $variant:ident) => {
        impl sealed::FileGrid for $grid {
            fn describe(&self) -> GridFile {
                GridFile::$variant {
                    width: self.width(),
                    height: self.height(),
                }
            }

            fn build(file: &GridFile, limits: Limits) -> Result<Self, JsonError> {
                match *file {
                    GridFile::$variant { width, height } => {
                        Ok(Self::with_limits(width, height, limits)?)
                    }
                    ref other => Err(JsonError::WrongGrid {
                        found: other.kind(),
                        wanted: GridKind::$variant,
                    }),
                }
            }
        }
    };
}

sided_grid!(SquareGrid, Square);
sided_grid!(ToroidalGrid, Toroidal);
sided_grid!(HexagonalGrid, Hexagonal);
sided_grid!(TriangularGrid, Triangular);

impl sealed::FileGrid for PolarGrid {
    fn describe(&self) -> GridFile {
        GridFile::Polar {
            rings: self.rings(),
        }
    }

    fn build(file: &GridFile, limits: Limits) -> Result<Self, JsonError> {
        match *file {
            GridFile::Polar { rings } => Ok(Self::with_limits(rings, limits)?),
            ref other => Err(JsonError::WrongGrid {
                found: other.kind(),
                wanted: GridKind::Polar,
            }),
        }
    }
}

fn file_of<G: JsonGrid>(maze: &Maze<G>) -> File {
    let grid = *maze.grid();
    let mut passages: Vec<[u32; 2]> = grid
        .cells()
        .flat_map(|first| {
            maze.passages(first)
                .filter(move |second| *second > first)
                .map(move |second| [first.value(), second.value()])
        })
        .collect();
    passages.sort_unstable();
    File {
        format: FORMAT,
        volun_forge: env!("CARGO_PKG_VERSION").to_owned(),
        grid: grid.describe(),
        entry: maze.entry().value(),
        exit: maze.exit().value(),
        passages,
    }
}

fn read<G: JsonGrid>(text: &str, limits: Limits) -> Result<Maze<G>, JsonError> {
    check_format(text)?;
    let file: File = serde_json::from_str(text)?;
    let mut maze = Maze::new(G::build(&file.grid, limits)?);
    for [first, second] in file.passages {
        maze.open(CellId::new(first), CellId::new(second))?;
    }
    maze.set_entry(CellId::new(file.entry))?;
    maze.set_exit(CellId::new(file.exit))?;
    Ok(maze)
}

fn check_format(text: &str) -> Result<(), JsonError> {
    let header: Header = serde_json::from_str(text)?;
    if header.format == 0 || header.format > FORMAT {
        return Err(JsonError::UnsupportedFormat(header.format));
    }
    Ok(())
}

impl GridKind {
    /// Tells which grid a maze in JSON is on, without reading the maze.
    ///
    /// Use it to choose the type to read the text with.
    ///
    /// ```
    /// use volun_core::GridKind;
    ///
    /// let text = r#"{"format":1,"grid":{"type":"polar","rings":3}}"#;
    /// assert_eq!(GridKind::of_json(text)?, GridKind::Polar);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns a [`JsonError`] if the text is not JSON, if its format is not
    /// known, or if it has no grid that the library knows.
    pub fn of_json(text: &str) -> Result<Self, JsonError> {
        check_format(text)?;
        let peek: Peek = serde_json::from_str(text)?;
        Ok(peek.grid.kind())
    }
}

impl<G: JsonGrid> Maze<G> {
    /// Writes the maze as JSON, in one line.
    ///
    /// The text has the number of the format, the version of the library, the
    /// grid, the entry, the exit and the open passages as ordered pairs of
    /// cells. The same maze always gives the same text.
    ///
    /// Only the number of the format says if a file can be read.
    ///
    /// ```
    /// use volun_core::{Maze, SquareGrid};
    /// use volun_core::generators::DepthFirst;
    ///
    /// let maze = Maze::builder(SquareGrid::new(4, 3)?)
    ///     .generator(DepthFirst)
    ///     .seed(7)
    ///     .build()?;
    /// let json = maze.to_json()?;
    /// assert_eq!(Maze::from_json(&json)?, maze);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`JsonError::Syntax`] if the text cannot be written, which does
    /// not happen with the data of a maze.
    pub fn to_json(&self) -> Result<String, JsonError> {
        Ok(serde_json::to_string(&file_of(self))?)
    }

    /// Writes the maze as JSON, with one value on each line.
    ///
    /// # Errors
    ///
    /// Returns [`JsonError::Syntax`] if the text cannot be written, which does
    /// not happen with the data of a maze.
    pub fn to_json_pretty(&self) -> Result<String, JsonError> {
        Ok(serde_json::to_string_pretty(&file_of(self))?)
    }

    /// Reads a maze from the JSON that [`to_json`](Self::to_json) writes.
    ///
    /// It uses the default [`Limits`].
    ///
    /// It checks that the format is known, that the file holds this grid, that
    /// the grid can be made and is not over the limits, that every passage
    /// joins two cells that touch, and that the entry and the exit are in the
    /// grid. The version of the library is not used. The text can come from
    /// anywhere, so a size over the limit gives an error and asks for no
    /// memory.
    ///
    /// # Errors
    ///
    /// Returns a [`JsonError`] that says which part is wrong.
    pub fn from_json(text: &str) -> Result<Self, JsonError> {
        Self::from_json_with_limits(text, Limits::new())
    }

    /// Reads a maze from JSON with the limits that are given.
    ///
    /// Use it only when the source of the text can be trusted.
    ///
    /// # Errors
    ///
    /// Returns a [`JsonError`] that says which part is wrong.
    pub fn from_json_with_limits(text: &str, limits: Limits) -> Result<Self, JsonError> {
        read(text, limits)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Grid;
    use crate::generators::{
        BinaryTree, DepthFirst, Kruskal, RecursiveDivision, Sidewinder, Wilson,
    };
    use crate::testing::reference_maze;
    use crate::{GridKind, HexagonalGrid, Percent, PolarGrid, Seed, ToroidalGrid, TriangularGrid};
    use serde_json::Value;

    fn reference_json() -> String {
        format!(
            concat!(
                r#"{{"format":1,"volun_forge":"{}","#,
                r#""grid":{{"type":"square","width":4,"height":3}},"#,
                r#""entry":0,"exit":11,"#,
                r#""passages":[[0,1],[0,4],[1,2],[3,7],[4,8],[5,6],[5,9],[6,10],[7,11],[8,9],[10,11]]}}"#
            ),
            env!("CARGO_PKG_VERSION")
        )
    }

    fn read(text: &str) -> Result<Maze<SquareGrid>, JsonError> {
        Maze::from_json(text)
    }

    #[test]
    fn writes_the_reference_maze() -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(reference_maze()?.to_json()?, reference_json());
        Ok(())
    }

    #[test]
    fn the_same_maze_always_gives_the_same_text() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        assert_eq!(maze.to_json()?, maze.to_json()?);
        assert_eq!(maze.to_json_pretty()?, maze.to_json_pretty()?);
        Ok(())
    }

    #[test]
    fn the_pretty_text_has_the_same_content_on_several_lines()
    -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        let pretty = maze.to_json_pretty()?;
        assert!(pretty.lines().count() > 10);
        let compact: Value = serde_json::from_str(&maze.to_json()?)?;
        let spread: Value = serde_json::from_str(&pretty)?;
        assert_eq!(compact, spread);
        Ok(())
    }

    #[test]
    fn says_the_format_and_the_version_of_the_library() -> Result<(), Box<dyn std::error::Error>> {
        let value: Value = serde_json::from_str(&reference_maze()?.to_json()?)?;
        assert_eq!(value["format"], 1);
        assert_eq!(value["volun_forge"], env!("CARGO_PKG_VERSION"));
        assert_eq!(value["grid"]["type"], "square");
        Ok(())
    }

    #[test]
    fn the_passages_are_pairs_in_order_with_the_smaller_cell_first()
    -> Result<(), Box<dyn std::error::Error>> {
        let value: Value = serde_json::from_str(&crate::testing::loopy(9, 7, 3)?.to_json()?)?;
        let pairs: Vec<(u64, u64)> = value["passages"]
            .as_array()
            .ok_or("passages is a list")?
            .iter()
            .map(|pair| {
                (
                    pair[0].as_u64().unwrap_or(u64::MAX),
                    pair[1].as_u64().unwrap_or(0),
                )
            })
            .collect();
        assert!(pairs.iter().all(|(a, b)| a < b));
        assert!(pairs.windows(2).all(|two| two[0] < two[1]));
        Ok(())
    }

    #[test]
    fn reading_what_was_written_gives_the_same_maze() -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(read(&reference_maze()?.to_json()?)?, reference_maze()?);
        let grid = || SquareGrid::new(12, 9);
        let mazes = [
            Maze::generate(grid()?, &BinaryTree, Seed::new(1))?,
            Maze::generate(grid()?, &Sidewinder, Seed::new(2))?,
            Maze::generate(grid()?, &DepthFirst, Seed::new(3))?,
            Maze::generate(grid()?, &Wilson, Seed::new(4))?,
            Maze::generate(grid()?, &Kruskal, Seed::new(5))?,
            Maze::generate(grid()?, &RecursiveDivision, Seed::new(6))?,
            Maze::builder(grid()?)
                .generator(Wilson)
                .seed(7)
                .braid(Percent::new(50))
                .entry(CellId::new(5))
                .exit(CellId::new(60))
                .build()?,
            Maze::new(grid()?),
        ];
        for maze in mazes {
            assert_eq!(read(&maze.to_json()?)?, maze);
            assert_eq!(read(&maze.to_json_pretty()?)?, maze);
        }
        Ok(())
    }

    #[test]
    fn reads_a_file_written_by_hand() -> Result<(), JsonError> {
        let text = r#"{"format":1,"grid":{"type":"square","width":2,"height":1},
            "entry":0,"exit":1,"passages":[[0,1]],"note":"not used"}"#;
        let maze = read(text)?;
        assert_eq!(maze.passage_count(), 1);
        assert!(maze.is_open(CellId::new(0), CellId::new(1)));
        Ok(())
    }

    #[test]
    fn says_when_the_text_is_not_json() {
        assert!(matches!(read("{"), Err(JsonError::Syntax(_))));
        assert!(matches!(read(""), Err(JsonError::Syntax(_))));
        assert!(matches!(read("[1,2]"), Err(JsonError::Syntax(_))));
    }

    #[test]
    fn says_when_a_field_is_missing() {
        let text =
            r#"{"format":1,"grid":{"type":"square","width":2,"height":1},"entry":0,"exit":1}"#;
        assert!(matches!(read(text), Err(JsonError::Syntax(_))));
    }

    #[test]
    fn says_when_the_format_is_not_known() {
        for format in [0, 2, 99] {
            let text = format!(
                r#"{{"format":{format},"grid":{{"type":"square","width":2,"height":1}},"entry":0,"exit":1,"passages":[]}}"#
            );
            assert!(
                matches!(read(&text), Err(JsonError::UnsupportedFormat(found)) if found == format)
            );
        }
    }

    #[test]
    fn a_format_that_is_not_known_is_reported_even_if_the_rest_is_different() {
        let future = r#"{"format":2,"shape":"something new","cells":[1,2,3]}"#;
        assert!(matches!(read(future), Err(JsonError::UnsupportedFormat(2))));
    }

    #[test]
    fn says_when_the_grid_is_not_known_or_cannot_be_made() {
        let hex =
            r#"{"format":1,"grid":{"type":"hex","width":2},"entry":0,"exit":1,"passages":[]}"#;
        assert!(
            matches!(read(hex), Err(JsonError::Syntax(error)) if error.to_string().contains("hex"))
        );
        let empty = r#"{"format":1,"grid":{"type":"square","width":0,"height":3},"entry":0,"exit":1,"passages":[]}"#;
        assert!(matches!(
            read(empty),
            Err(JsonError::Grid(GridError::Empty))
        ));
    }

    #[test]
    fn a_grid_of_a_huge_size_is_refused_and_builds_nothing() {
        let hostile = r#"{"format":1,"grid":{"type":"square","width":65535,"height":65535},"entry":0,"exit":1,"passages":[]}"#;
        assert!(matches!(
            read(hostile),
            Err(JsonError::Grid(GridError::TooLarge))
        ));
    }

    #[test]
    fn the_limits_of_a_file_can_be_changed_on_purpose() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::generate(SquareGrid::new(10, 10)?, &DepthFirst, Seed::new(1))?;
        let text = maze.to_json()?;
        let less = Limits::new().with_max_cells(99);
        assert!(matches!(
            Maze::<SquareGrid>::from_json_with_limits(&text, less),
            Err(JsonError::Grid(GridError::TooLarge))
        ));
        let exact = Limits::new().with_max_cells(100);
        assert_eq!(Maze::from_json_with_limits(&text, exact)?, maze);
        Ok(())
    }

    #[test]
    fn says_when_a_passage_does_not_fit() {
        let apart = r#"{"format":1,"grid":{"type":"square","width":3,"height":3},"entry":0,"exit":8,"passages":[[0,4]]}"#;
        assert!(matches!(
            read(apart),
            Err(JsonError::Maze(MazeError::NotNeighbors))
        ));
        let outside = r#"{"format":1,"grid":{"type":"square","width":3,"height":3},"entry":0,"exit":8,"passages":[[8,9]]}"#;
        assert!(matches!(
            read(outside),
            Err(JsonError::Maze(MazeError::NotNeighbors))
        ));
    }

    #[test]
    fn says_when_the_entry_or_the_exit_is_outside_the_grid() {
        let entry = r#"{"format":1,"grid":{"type":"square","width":3,"height":3},"entry":9,"exit":8,"passages":[]}"#;
        let exit = r#"{"format":1,"grid":{"type":"square","width":3,"height":3},"entry":0,"exit":9,"passages":[]}"#;
        assert!(matches!(
            read(entry),
            Err(JsonError::Maze(MazeError::OutsideGrid))
        ));
        assert!(matches!(
            read(exit),
            Err(JsonError::Maze(MazeError::OutsideGrid))
        ));
    }

    #[test]
    fn the_errors_say_what_is_wrong() {
        let error = read(
            r#"{"format":7,"grid":{"type":"square","width":2,"height":1},"entry":0,"exit":1,"passages":[]}"#,
        );
        assert_eq!(
            error.map(|_| ()).err().map(|error| error.to_string()),
            Some("the format 7 is not known, this version reads format 1".to_owned())
        );
    }

    fn maze_on<G: Grid + Copy>(grid: G) -> Result<Maze<G>, MazeError> {
        Maze::generate(grid, &DepthFirst, Seed::new(7))
    }

    #[test]
    fn a_maze_on_any_grid_is_read_back_equal() -> Result<(), Box<dyn std::error::Error>> {
        let square = maze_on(SquareGrid::new(5, 4)?)?;
        assert_eq!(Maze::from_json(&square.to_json()?)?, square);
        assert_eq!(Maze::from_json(&square.to_json_pretty()?)?, square);
        let torus = maze_on(ToroidalGrid::new(5, 4)?)?;
        assert_eq!(Maze::from_json(&torus.to_json()?)?, torus);
        let hexagons = maze_on(HexagonalGrid::new(5, 4)?)?;
        assert_eq!(Maze::from_json(&hexagons.to_json()?)?, hexagons);
        let triangles = maze_on(TriangularGrid::new(5, 4)?)?;
        assert_eq!(Maze::from_json(&triangles.to_json_pretty()?)?, triangles);
        let rings = maze_on(PolarGrid::new(4)?)?;
        assert_eq!(Maze::from_json(&rings.to_json()?)?, rings);
        Ok(())
    }

    #[test]
    fn the_file_says_which_grid_it_holds() -> Result<(), Box<dyn std::error::Error>> {
        let types = [
            (maze_on(SquareGrid::new(5, 4)?)?.to_json()?, "square"),
            (maze_on(ToroidalGrid::new(5, 4)?)?.to_json()?, "toroidal"),
            (maze_on(HexagonalGrid::new(5, 4)?)?.to_json()?, "hexagonal"),
            (
                maze_on(TriangularGrid::new(5, 4)?)?.to_json()?,
                "triangular",
            ),
            (maze_on(PolarGrid::new(4)?)?.to_json()?, "polar"),
        ];
        for (text, name) in types {
            let value: Value = serde_json::from_str(&text)?;
            assert_eq!(value["grid"]["type"], name);
            assert_eq!(GridKind::of_json(&text)?.name(), name);
        }
        let polar: Value = serde_json::from_str(&maze_on(PolarGrid::new(4)?)?.to_json()?)?;
        assert_eq!(polar["grid"]["rings"], 4);
        Ok(())
    }

    #[test]
    fn reading_a_grid_as_another_is_an_error_that_names_both()
    -> Result<(), Box<dyn std::error::Error>> {
        let hexagons = maze_on(HexagonalGrid::new(5, 4)?)?.to_json()?;
        let error = Maze::<SquareGrid>::from_json(&hexagons).err();
        assert!(matches!(
            error,
            Some(JsonError::WrongGrid {
                found: GridKind::Hexagonal,
                wanted: GridKind::Square
            })
        ));
        assert_eq!(
            error.map(|error| error.to_string()),
            Some("the file holds a hexagonal grid and not a square grid".to_owned())
        );
        let square = maze_on(SquareGrid::new(5, 4)?)?.to_json()?;
        assert!(matches!(
            Maze::<PolarGrid>::from_json(&square),
            Err(JsonError::WrongGrid {
                found: GridKind::Square,
                wanted: GridKind::Polar
            })
        ));
        Ok(())
    }

    #[test]
    fn tells_the_grid_of_a_text_and_refuses_what_is_not_a_maze() {
        let unknown =
            r#"{"format":1,"grid":{"type":"hex","width":2},"entry":0,"exit":1,"passages":[]}"#;
        assert!(matches!(
            GridKind::of_json(unknown),
            Err(JsonError::Syntax(_))
        ));
        assert!(matches!(
            GridKind::of_json("nonsense"),
            Err(JsonError::Syntax(_))
        ));
        let future = r#"{"format":2,"grid":{"type":"square","width":2,"height":1}}"#;
        assert!(matches!(
            GridKind::of_json(future),
            Err(JsonError::UnsupportedFormat(2))
        ));
        let bare = r#"{"format":1,"grid":{"type":"polar","rings":3}}"#;
        assert_eq!(GridKind::of_json(bare).ok(), Some(GridKind::Polar));
    }

    #[test]
    fn the_limits_hold_on_every_grid() {
        let huge = [
            r#"{"type":"toroidal","width":65535,"height":65535}"#,
            r#"{"type":"hexagonal","width":65535,"height":65535}"#,
            r#"{"type":"triangular","width":65535,"height":65535}"#,
            r#"{"type":"polar","rings":100000}"#,
            r#"{"type":"polar","rings":5000}"#,
        ];
        for grid in huge {
            let text = format!(r#"{{"format":1,"grid":{grid},"entry":0,"exit":1,"passages":[]}}"#);
            let kind = GridKind::of_json(&text).ok();
            let error = match kind {
                Some(GridKind::Toroidal) => Maze::<ToroidalGrid>::from_json(&text).err(),
                Some(GridKind::Hexagonal) => Maze::<HexagonalGrid>::from_json(&text).err(),
                Some(GridKind::Triangular) => Maze::<TriangularGrid>::from_json(&text).err(),
                _ => Maze::<PolarGrid>::from_json(&text).err(),
            };
            assert!(
                matches!(error, Some(JsonError::Grid(GridError::TooLarge))),
                "{grid}"
            );
        }
        let empty =
            r#"{"format":1,"grid":{"type":"polar","rings":0},"entry":0,"exit":0,"passages":[]}"#;
        assert!(matches!(
            Maze::<PolarGrid>::from_json(empty),
            Err(JsonError::Grid(GridError::Empty))
        ));
        let column = concat!(
            r#"{"format":1,"grid":{"type":"triangular","width":1,"height":9},"#,
            r#""entry":0,"exit":1,"passages":[]}"#
        );
        assert!(matches!(
            Maze::<TriangularGrid>::from_json(column),
            Err(JsonError::Grid(GridError::Disconnected))
        ));
    }

    #[test]
    fn a_passage_that_wraps_is_only_valid_on_the_toroidal_grid() {
        let wrapped = concat!(
            r#"{"format":1,"grid":{"type":"toroidal","width":3,"height":3},"#,
            r#""entry":0,"exit":2,"passages":[[0,2]]}"#
        );
        assert!(Maze::<ToroidalGrid>::from_json(wrapped).is_ok());
        let flat = wrapped.replace("toroidal", "square");
        assert!(matches!(
            Maze::<SquareGrid>::from_json(&flat),
            Err(JsonError::Maze(MazeError::NotNeighbors))
        ));
    }

    #[test]
    fn the_file_of_a_square_grid_is_the_same_as_before() -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(reference_maze()?.to_json()?, reference_json());
        Ok(())
    }
}
