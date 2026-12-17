use std::cmp::Ordering;

use crate::CellId;

/// Groups of cells that can be joined. It tells fast if two cells are in the
/// same group.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct UnionFind {
    parent: Vec<usize>,
    rank: Vec<u8>,
}

impl UnionFind {
    /// Creates `cell_count` groups of one cell each.
    pub(crate) fn new(cell_count: usize) -> Self {
        Self {
            parent: (0..cell_count).collect(),
            rank: vec![0; cell_count],
        }
    }

    /// Joins the groups of two cells and returns whether they were apart. A
    /// cell outside the grid joins nothing.
    pub(crate) fn union(&mut self, a: CellId, b: CellId) -> bool {
        if a.index() >= self.parent.len() || b.index() >= self.parent.len() {
            return false;
        }
        let (a, b) = (self.root(a.index()), self.root(b.index()));
        if a == b {
            return false;
        }
        match self.rank[a].cmp(&self.rank[b]) {
            Ordering::Less => self.parent[a] = b,
            Ordering::Greater => self.parent[b] = a,
            Ordering::Equal => {
                self.parent[b] = a;
                self.rank[a] += 1;
            }
        }
        true
    }

    /// Gives the cell that stands for the group of `cell`, or nothing when the
    /// cell is outside the grid. Two cells are in the same group when they
    /// give the same cell.
    pub(crate) fn find(&mut self, cell: CellId) -> Option<CellId> {
        if cell.index() >= self.parent.len() {
            return None;
        }
        let root = self.root(cell.index());
        u32::try_from(root).ok().map(CellId::new)
    }

    fn root(&mut self, mut index: usize) -> usize {
        while self.parent[index] != index {
            self.parent[index] = self.parent[self.parent[index]];
            index = self.parent[index];
        }
        index
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::id;

    #[test]
    fn two_separate_cells_can_be_joined_once() {
        let mut groups = UnionFind::new(4);
        assert!(groups.union(id(0), id(1)));
        assert!(!groups.union(id(1), id(0)));
        assert!(!groups.union(id(0), id(1)));
    }

    #[test]
    fn joining_is_transitive() {
        let mut groups = UnionFind::new(4);
        assert!(groups.union(id(0), id(1)));
        assert!(groups.union(id(1), id(2)));
        assert!(!groups.union(id(0), id(2)));
        assert!(groups.union(id(2), id(3)));
    }

    #[test]
    fn groups_stay_apart_until_they_are_joined() {
        let mut groups = UnionFind::new(4);
        assert!(groups.union(id(0), id(1)));
        assert!(groups.union(id(2), id(3)));
        assert!(groups.union(id(1), id(2)));
        assert!(!groups.union(id(0), id(3)));
    }

    #[test]
    fn a_cell_is_in_a_group_with_itself() {
        assert!(!UnionFind::new(3).union(id(1), id(1)));
    }

    #[test]
    fn a_cell_outside_the_grid_joins_nothing() {
        let mut groups = UnionFind::new(3);
        assert!(!groups.union(id(0), id(3)));
        assert!(!groups.union(id(3), id(0)));
        assert!(groups.union(id(0), id(1)));
    }

    #[test]
    fn handles_a_long_chain() {
        let count = 20_000;
        let mut groups = UnionFind::new(count as usize);
        assert!((1..count).all(|next| groups.union(id(next - 1), id(next))));
        assert!(!groups.union(id(0), id(count - 1)));
    }

    #[test]
    fn cells_of_one_group_find_the_same_cell() {
        let mut groups = UnionFind::new(4);
        groups.union(id(0), id(1));
        assert_eq!(groups.find(id(0)), groups.find(id(1)));
        assert_ne!(groups.find(id(0)), groups.find(id(2)));
        assert!(groups.find(id(0)).is_some());
    }

    #[test]
    fn a_cell_outside_the_grid_has_no_group() {
        assert_eq!(UnionFind::new(2).find(id(2)), None);
    }
}
