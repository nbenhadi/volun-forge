use crate::{CellId, Grid, Maze};

impl<G: Grid> Maze<G> {
    /// Returns the cells that have a single passage, by cell.
    pub fn dead_ends(&self) -> impl Iterator<Item = CellId> {
        (0..self.grid().cell_count())
            .filter_map(|cell| u32::try_from(cell).ok())
            .map(CellId::new)
            .filter(|cell| self.passages(*cell).count() == 1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DepthFirst, GridError, Seed, SquareGrid};

    #[test]
    fn lists_the_dead_ends_by_cell() -> Result<(), Box<dyn std::error::Error>> {
        let maze = Maze::generate(SquareGrid::new(4, 3)?, &DepthFirst, Seed::new(7))?;
        let cells: Vec<_> = maze.dead_ends().map(CellId::index).collect();
        assert_eq!(cells, [2, 3]);
        Ok(())
    }

    #[test]
    fn a_closed_maze_has_no_dead_ends() -> Result<(), GridError> {
        assert_eq!(Maze::new(SquareGrid::new(3, 3)?).dead_ends().count(), 0);
        Ok(())
    }
}
