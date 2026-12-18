//! The algorithms that make a maze, all of them behind the trait
//! [`Generator`](crate::Generator).
//!
//! Each algorithm leaves its own mark on its mazes, which its documentation
//! describes. Run one with [`Maze::builder`](crate::Maze::builder) or
//! [`Maze::generate`](crate::Maze::generate).

mod aldous_broder;
mod binary_tree;
mod depth_first;
mod eller;
mod growing_tree;
mod hunt_and_kill;
mod kruskal;
mod origin_shift;
mod prim;
mod recursive_division;
mod sidewinder;
mod wilson;

pub use aldous_broder::AldousBroder;
pub use binary_tree::BinaryTree;
pub use depth_first::DepthFirst;
pub use eller::Eller;
pub use growing_tree::{GrowingTree, Selection};
pub use hunt_and_kill::HuntAndKill;
pub use kruskal::Kruskal;
pub use origin_shift::{OriginShift, OriginTree, Shifted};
pub use prim::Prim;
pub use recursive_division::RecursiveDivision;
pub use sidewinder::Sidewinder;
pub use wilson::Wilson;

use crate::{CellId, Grid, Rng, SquareGrid};

pub(crate) fn at(grid: SquareGrid, x: u32, y: u32) -> CellId {
    CellId::new(y * grid.width() + x)
}

/// Picks one item of a list that is made again each time it is needed. It
/// takes one number of the generator, whatever the length is.
pub(crate) fn pick<I: Iterator>(make: impl Fn() -> I, rng: &mut Rng) -> Option<I::Item> {
    let index = rng.index(make().count())?;
    make().nth(index)
}

/// Gives the neighbors of a cell that are in the grid, and leaves out any other
/// that a grid that breaks its contract could give.
pub(crate) fn neighbors_inside<G: Grid>(grid: &G, cell: CellId) -> impl Iterator<Item = CellId> {
    grid.neighbors(cell)
        .filter(move |other| grid.contains(*other))
}

/// Picks a cell of a grid of `count` cells, with one number of the generator.
fn random_cell(count: usize, rng: &mut Rng) -> Option<CellId> {
    u32::try_from(rng.index(count)?).ok().map(CellId::new)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Seed;

    #[test]
    fn picks_the_item_of_the_reference_index() {
        let mut rng = Rng::new(Seed::new(7));
        let picked: Vec<_> = (0..6).map(|_| pick(|| 10..20, &mut rng)).collect();
        assert_eq!(
            picked,
            [Some(17), Some(14), Some(16), Some(13), Some(14), Some(15)]
        );
    }

    #[test]
    fn picks_nothing_from_nothing() {
        assert_eq!(pick(|| 0..0, &mut Rng::new(Seed::new(1))), None);
    }

    #[test]
    fn picks_a_random_cell_inside_the_grid() {
        let mut rng = Rng::new(Seed::new(7));
        let cells: Vec<_> = (0..6)
            .map(|_| random_cell(10, &mut rng).map(CellId::index))
            .collect();
        assert_eq!(
            cells,
            [Some(7), Some(4), Some(6), Some(3), Some(4), Some(5)]
        );
        assert_eq!(random_cell(0, &mut rng), None);
    }
}
