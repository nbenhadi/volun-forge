mod binary_tree;
mod sidewinder;

pub use binary_tree::BinaryTree;
pub use sidewinder::Sidewinder;

use crate::{CellId, SquareGrid};

fn at(grid: SquareGrid, x: u32, y: u32) -> CellId {
    CellId::new(y * grid.width() + x)
}
