use volun_core::generators::DepthFirst;
use volun_core::{CellId, Grid, Maze, MazeError, Rng, Seed, SquareGrid};

use crate::{Event, Mutation};

pub(crate) fn id(index: u32) -> CellId {
    CellId::new(index)
}

pub(crate) fn maze() -> Maze<SquareGrid> {
    let grid = SquareGrid::new(6, 6).expect("a grid of 6 by 6 is inside the limits");
    Maze::generate(grid, &DepthFirst, Seed::new(1)).expect("a generator gives steps that touch")
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Pulse(pub(crate) CellId, pub(crate) CellId);

impl Mutation<SquareGrid> for Pulse {
    fn mutate(&mut self, _: &mut Maze<SquareGrid>, _: &mut Rng) -> Result<Vec<Event>, MazeError> {
        Ok(vec![Event::WallClosed(self.0, self.1)])
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Wander;

impl Mutation<SquareGrid> for Wander {
    fn mutate(
        &mut self,
        maze: &mut Maze<SquareGrid>,
        rng: &mut Rng,
    ) -> Result<Vec<Event>, MazeError> {
        let edges: Vec<(CellId, CellId)> = maze.grid().edges().collect();
        let Some(&(a, b)) = rng.choose(&edges) else {
            return Ok(Vec::new());
        };
        if maze.is_open(a, b) {
            maze.close(a, b)?;
            Ok(vec![Event::WallClosed(a, b)])
        } else {
            maze.open(a, b)?;
            Ok(vec![Event::WallOpened(a, b)])
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub(crate) struct Failing;

impl Mutation<SquareGrid> for Failing {
    fn mutate(&mut self, _: &mut Maze<SquareGrid>, _: &mut Rng) -> Result<Vec<Event>, MazeError> {
        Err(MazeError::NotNeighbors)
    }
}
