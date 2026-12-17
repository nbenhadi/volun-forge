use crate::{CellId, Maze, Segment, Shape, Solution};

const STROKE: f64 = 0.1;
const MARK_RADIUS: f64 = 0.2;
const WALL_COLOR: &str = "black";
const PATH_COLOR: &str = "royalblue";
const ENTRY_COLOR: &str = "green";
const EXIT_COLOR: &str = "red";

impl<G: Shape> Maze<G> {
    /// Draws the maze as SVG, with its border and its walls.
    ///
    /// The drawing has no size of its own, so it fits any space it is put in.
    ///
    /// ```
    /// use volun_core::generators::DepthFirst;
    /// use volun_core::{Maze, SquareGrid};
    ///
    /// let maze = Maze::builder(SquareGrid::new(4, 3)?)
    ///     .generator(DepthFirst)
    ///     .seed(7)
    ///     .build()?;
    /// assert!(maze.to_svg().starts_with("<svg"));
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn to_svg(&self) -> String {
        self.write_svg(None)
    }

    /// Draws the maze as SVG, with the entry in green, the exit in red and the
    /// path of the solution as a line.
    ///
    /// The entry and the exit are marked even when the solution has no path.
    #[must_use]
    pub fn to_svg_with(&self, solution: &Solution) -> String {
        self.write_svg(Some(solution))
    }

    fn write_svg(&self, solution: Option<&Solution>) -> String {
        let border: Vec<Segment> = self.grid().border().collect();
        let walls: String = border
            .iter()
            .copied()
            .chain(self.walls())
            .map(command)
            .collect();
        let marks = solution
            .map(|solution| self.marks(solution))
            .unwrap_or_default();
        format!(
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="{}"><path d="{walls}" {}/>{marks}</svg>"#,
            view_box(&border),
            line(WALL_COLOR),
        ) + "\n"
    }

    fn walls(&self) -> impl Iterator<Item = Segment> {
        self.grid()
            .edges()
            .filter(|(first, second)| !self.is_open(*first, *second))
            .filter_map(|(first, second)| self.grid().wall(first, second))
    }

    fn marks(&self, solution: &Solution) -> String {
        let path = solution
            .path()
            .map(|cells| self.polyline(cells))
            .unwrap_or_default();
        let entry = self.circle(self.entry(), ENTRY_COLOR);
        let exit = self.circle(self.exit(), EXIT_COLOR);
        format!("{path}{entry}{exit}")
    }

    fn polyline(&self, cells: &[CellId]) -> String {
        let points: Vec<String> = cells
            .iter()
            .filter_map(|cell| self.grid().center(*cell))
            .map(|point| format!("{},{}", point.x(), point.y()))
            .collect();
        format!(
            r#"<polyline points="{}" {} stroke-linejoin="round"/>"#,
            points.join(" "),
            line(PATH_COLOR),
        )
    }

    fn circle(&self, cell: CellId, color: &str) -> String {
        self.grid().center(cell).map_or_else(String::new, |point| {
            format!(
                r#"<circle cx="{}" cy="{}" r="{MARK_RADIUS}" fill="{color}"/>"#,
                point.x(),
                point.y(),
            )
        })
    }
}

fn line(color: &str) -> String {
    format!(r#"fill="none" stroke="{color}" stroke-width="{STROKE}" stroke-linecap="round""#)
}

fn command(segment: Segment) -> String {
    let (start, end) = (segment.start(), segment.end());
    format!("M{} {}L{} {}", start.x(), start.y(), end.x(), end.y())
}

fn view_box(border: &[Segment]) -> String {
    let points = || border.iter().flat_map(|side| [side.start(), side.end()]);
    let (left, right) = extent(points().map(|point| point.x()));
    let (top, bottom) = extent(points().map(|point| point.y()));
    format!(
        "{} {} {} {}",
        left - STROKE,
        top - STROKE,
        right - left + 2.0 * STROKE,
        bottom - top + 2.0 * STROKE,
    )
}

fn extent(values: impl Iterator<Item = f64>) -> (f64, f64) {
    values
        .fold(None, |range, value| match range {
            None => Some((value, value)),
            Some((low, high)) => Some((f64::min(low, value), f64::max(high, value))),
        })
        .unwrap_or((0.0, 0.0))
}

#[cfg(test)]
mod tests {
    use crate::Maze;
    use crate::solvers::BreadthFirst;
    use crate::testing::{Ell, id, reference_maze};

    const HEAD: &str = r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox=""#;
    const LINE: &str = r#"fill="none" stroke="black" stroke-width="0.1" stroke-linecap="round""#;

    #[test]
    fn draws_the_walls_of_the_reference_maze() -> Result<(), Box<dyn std::error::Error>> {
        let walls = "M0 0L4 0M4 0L4 3M4 3L0 3M0 3L0 0\
                     M1 1L2 1M3 0L3 1M2 1L3 1M1 1L1 2M3 1L3 2M2 2L2 3";
        assert_eq!(
            reference_maze()?.to_svg(),
            format!("{HEAD}-0.1 -0.1 4.2 3.2\"><path d=\"{walls}\" {LINE}/></svg>\n")
        );
        Ok(())
    }

    #[test]
    fn draws_the_entry_the_exit_and_the_path() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        let solution = maze.solve(&BreadthFirst, maze.entry(), maze.exit());
        let svg = maze.to_svg_with(&solution);
        let points = "0.5,0.5 0.5,1.5 0.5,2.5 1.5,2.5 1.5,1.5 2.5,1.5 2.5,2.5 3.5,2.5";
        assert!(svg.contains(&format!(r#"<polyline points="{points}""#)));
        assert!(svg.contains(r#"<circle cx="0.5" cy="0.5" r="0.2" fill="green"/>"#));
        assert!(svg.contains(r#"<circle cx="3.5" cy="2.5" r="0.2" fill="red"/>"#));
        assert!(svg.ends_with("</svg>\n"));
        Ok(())
    }

    #[test]
    fn marks_the_entry_and_the_exit_when_there_is_no_path() {
        let maze = Maze::new(Ell);
        let solution = maze.solve(&BreadthFirst, maze.entry(), maze.exit());
        let svg = maze.to_svg_with(&solution);
        assert!(!svg.contains("<polyline"));
        assert_eq!(svg.matches("<circle").count(), 2);
    }

    #[test]
    fn draws_a_grid_that_is_not_square() {
        let walls = "M0 0L2 0M2 0L2 2M2 2L1 2M1 2L1 1M1 1L0 1M0 1L0 0M1 0L1 1M1 1L2 1";
        assert_eq!(
            Maze::new(Ell).to_svg(),
            format!("{HEAD}-0.1 -0.1 2.2 2.2\"><path d=\"{walls}\" {LINE}/></svg>\n")
        );
    }

    #[test]
    fn a_passage_has_no_wall() -> Result<(), Box<dyn std::error::Error>> {
        let mut maze = Maze::new(Ell);
        maze.open(id(0), id(1))?;
        let walls = "M0 0L2 0M2 0L2 2M2 2L1 2M1 2L1 1M1 1L0 1M0 1L0 0M1 1L2 1";
        assert_eq!(
            maze.to_svg(),
            format!("{HEAD}-0.1 -0.1 2.2 2.2\"><path d=\"{walls}\" {LINE}/></svg>\n")
        );
        Ok(())
    }
}
