use crate::cell_set::CellSet;
use crate::generators::at;
use crate::{CellId, Grid, Maze, Solution, SquareGrid};

impl Maze<SquareGrid> {
    /// Draws the maze as text, with plus signs, dashes and bars.
    ///
    /// Every cell is four characters wide and two lines high, and the walls
    /// that are shared by two cells are drawn once. It ends with a new line.
    ///
    /// ```
    /// use volun_core::{DepthFirst, Maze, SquareGrid};
    ///
    /// let maze = Maze::builder(SquareGrid::new(4, 3)?)
    ///     .generator(DepthFirst)
    ///     .seed(7)
    ///     .build()?;
    /// let drawing = "\
    /// +---+---+---+---+
    /// |           |   |
    /// +   +---+---+   +
    /// |   |       |   |
    /// +   +   +   +   +
    /// |       |       |
    /// +---+---+---+---+
    /// ";
    /// assert_eq!(maze.to_ascii(), drawing);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    #[must_use]
    pub fn to_ascii(&self) -> String {
        self.draw(None)
    }

    /// Draws the maze as text, with the entry as `S`, the exit as `E` and the
    /// path of the solution as dots.
    ///
    /// The entry and the exit are marked even when the solution has no path.
    #[must_use]
    pub fn to_ascii_with(&self, solution: &Solution) -> String {
        self.draw(Some(solution))
    }

    fn draw(&self, solution: Option<&Solution>) -> String {
        let grid = *self.grid();
        let mut on_path = CellSet::new(grid.cell_count());
        for cell in solution.and_then(Solution::path).unwrap_or_default() {
            on_path.insert(*cell);
        }
        let mark = |cell: CellId| {
            if solution.is_none() {
                ' '
            } else if cell == self.entry() {
                'S'
            } else if cell == self.exit() {
                'E'
            } else if on_path.contains(cell) {
                '.'
            } else {
                ' '
            }
        };
        let mut text = String::new();
        for y in 0..=grid.height() {
            for x in 0..grid.width() {
                let joined =
                    y > 0 && y < grid.height() && self.is_open(at(grid, x, y - 1), at(grid, x, y));
                text.push_str(if joined { "+   " } else { "+---" });
            }
            text.push_str("+\n");
            if y == grid.height() {
                break;
            }
            for x in 0..grid.width() {
                let cell = at(grid, x, y);
                let joined = x > 0 && self.is_open(at(grid, x - 1, y), cell);
                text.push(if joined { ' ' } else { '|' });
                text.push(' ');
                text.push(mark(cell));
                text.push(' ');
            }
            text.push_str("|\n");
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::OpenAll;
    use crate::{Bfs, DepthFirst, GridError, Seed};

    fn drawing(lines: &[&str]) -> String {
        format!("{}\n", lines.join("\n"))
    }

    fn reference_maze() -> Result<Maze<SquareGrid>, Box<dyn std::error::Error>> {
        Ok(Maze::generate(
            SquareGrid::new(4, 3)?,
            &DepthFirst,
            Seed::new(7),
        )?)
    }

    #[test]
    fn draws_the_reference_maze() -> Result<(), Box<dyn std::error::Error>> {
        assert_eq!(
            reference_maze()?.to_ascii(),
            drawing(&[
                "+---+---+---+---+",
                "|           |   |",
                "+   +---+---+   +",
                "|   |       |   |",
                "+   +   +   +   +",
                "|       |       |",
                "+---+---+---+---+",
            ])
        );
        Ok(())
    }

    #[test]
    fn draws_the_entry_the_exit_and_the_path() -> Result<(), Box<dyn std::error::Error>> {
        let maze = reference_maze()?;
        let solution = maze.solve(&Bfs, maze.entry(), maze.exit());
        assert_eq!(
            maze.to_ascii_with(&solution),
            drawing(&[
                "+---+---+---+---+",
                "| S         |   |",
                "+   +---+---+   +",
                "| . | .   . |   |",
                "+   +   +   +   +",
                "| .   . | .   E |",
                "+---+---+---+---+",
            ])
        );
        Ok(())
    }

    #[test]
    fn marks_the_entry_and_the_exit_when_there_is_no_path() -> Result<(), Box<dyn std::error::Error>>
    {
        let maze = Maze::new(SquareGrid::new(2, 2)?);
        let solution = maze.solve(&Bfs, maze.entry(), maze.exit());
        assert_eq!(solution.path(), None);
        assert_eq!(
            maze.to_ascii_with(&solution),
            drawing(&[
                "+---+---+",
                "| S |   |",
                "+---+---+",
                "|   | E |",
                "+---+---+"
            ])
        );
        Ok(())
    }

    #[test]
    fn draws_a_maze_with_every_wall_closed() -> Result<(), GridError> {
        assert_eq!(
            Maze::new(SquareGrid::new(2, 2)?).to_ascii(),
            drawing(&[
                "+---+---+",
                "|   |   |",
                "+---+---+",
                "|   |   |",
                "+---+---+"
            ])
        );
        Ok(())
    }

    #[test]
    fn draws_a_maze_with_every_passage_open() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::initial(SquareGrid::new(3, 2)?, &OpenAll)?;
        assert_eq!(
            maze.to_ascii(),
            drawing(&[
                "+---+---+---+",
                "|           |",
                "+   +   +   +",
                "|           |",
                "+---+---+---+"
            ])
        );
        Ok(())
    }

    #[test]
    fn draws_a_maze_of_one_cell() -> Result<(), GridError> {
        let maze = Maze::new(SquareGrid::new(1, 1)?);
        assert_eq!(maze.to_ascii(), drawing(&["+---+", "|   |", "+---+"]));
        let solution = maze.solve(&Bfs, maze.entry(), maze.exit());
        assert_eq!(
            maze.to_ascii_with(&solution),
            drawing(&["+---+", "| S |", "+---+"])
        );
        Ok(())
    }

    #[test]
    fn the_exit_is_drawn_over_the_path_and_the_entry_over_both()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut maze = reference_maze()?;
        maze.set_entry(CellId::new(3))?;
        maze.set_exit(CellId::new(8))?;
        let solution = maze.solve(&Bfs, maze.entry(), maze.exit());
        let text = maze.to_ascii_with(&solution);
        assert_eq!(text.matches('S').count(), 1);
        assert_eq!(text.matches('E').count(), 1);
        Ok(())
    }
}
