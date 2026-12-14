use crate::CellId;

/// A set of the cells of a grid. It is the "seen" list of the algorithms.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CellSet {
    members: Vec<bool>,
}

impl CellSet {
    /// Creates an empty set for a grid of `cell_count` cells.
    pub(crate) fn new(cell_count: usize) -> Self {
        Self {
            members: vec![false; cell_count],
        }
    }

    /// Adds a cell and returns whether it was not there before. A cell outside
    /// the grid is never added.
    pub(crate) fn insert(&mut self, cell: CellId) -> bool {
        self.members
            .get_mut(cell.index())
            .is_some_and(|member| !std::mem::replace(member, true))
    }

    /// Returns whether the cell is in the set.
    pub(crate) fn contains(&self, cell: CellId) -> bool {
        self.members.get(cell.index()).copied().unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn id(index: u32) -> CellId {
        CellId::new(index)
    }

    #[test]
    fn starts_empty() {
        let set = CellSet::new(4);
        assert!((0..4).all(|index| !set.contains(id(index))));
    }

    #[test]
    fn remembers_what_it_is_given() {
        let mut set = CellSet::new(4);
        assert!(set.insert(id(2)));
        assert!(set.contains(id(2)));
        assert!(!set.contains(id(1)));
    }

    #[test]
    fn says_if_a_cell_was_new() {
        let mut set = CellSet::new(4);
        assert!(set.insert(id(1)));
        assert!(!set.insert(id(1)));
    }

    #[test]
    fn never_holds_a_cell_outside_the_grid() {
        let mut set = CellSet::new(4);
        assert!(!set.insert(id(4)));
        assert!(!set.contains(id(4)));
    }
}
