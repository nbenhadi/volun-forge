mod a_star;
mod bidirectional_breadth_first;
mod breadth_first;

pub use a_star::{AStar, Heuristic, Manhattan, NoHeuristic};
pub use bidirectional_breadth_first::BidirectionalBfs;
pub use breadth_first::Bfs;

use crate::CellId;

/// Follows the parents back from `end` and gives the cells from the start to
/// `end`.
fn trace(parents: &[Option<CellId>], end: CellId) -> Vec<CellId> {
    let mut path = vec![end];
    let mut cell = end;
    while let Some(parent) = parents.get(cell.index()).copied().flatten() {
        path.push(parent);
        cell = parent;
    }
    path.reverse();
    path
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(index: u32) -> CellId {
        CellId::new(index)
    }

    #[test]
    fn traces_the_path_from_the_start() {
        let parents = [None, Some(id(0)), Some(id(1)), Some(id(2))];
        assert_eq!(trace(&parents, id(3)), [id(0), id(1), id(2), id(3)]);
    }

    #[test]
    fn the_path_to_the_start_is_the_start() {
        let parents = [None, Some(id(0))];
        assert_eq!(trace(&parents, id(0)), [id(0)]);
    }
}
