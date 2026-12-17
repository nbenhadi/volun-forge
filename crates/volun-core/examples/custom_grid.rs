//! Shows how to write a grid of your own: a row of cells, each one touching the next.
//!
//! Run it with `cargo run -p volun-core --example custom_grid`.

use volun_core::generators::DepthFirst;
use volun_core::{CellId, Grid, Maze, Seed};

struct Row(u32);

impl Grid for Row {
    fn cell_count(&self) -> usize {
        self.0 as usize
    }

    fn neighbors(&self, cell: CellId) -> impl Iterator<Item = CellId> {
        let index = cell.value();
        [index.checked_sub(1), index.checked_add(1)]
            .into_iter()
            .flatten()
            .filter(move |next| *next < self.0 && index < self.0)
            .map(CellId::new)
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let maze = Maze::generate(Row(5), &DepthFirst, Seed::new(1))?;
    println!(
        "A row of {} cells has {} passages",
        maze.grid().cell_count(),
        maze.passage_count()
    );
    Ok(())
}
