use crate::CellId;

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CellSet {
    members: Vec<bool>,
}

impl CellSet {
    pub(crate) fn new(cell_count: usize) -> Self {
        Self {
            members: vec![false; cell_count],
        }
    }

    pub(crate) fn insert(&mut self, cell: CellId) -> bool {
        self.members
            .get_mut(cell.index())
            .is_some_and(|member| !std::mem::replace(member, true))
    }

    pub(crate) fn contains(&self, cell: CellId) -> bool {
        self.members.get(cell.index()).copied().unwrap_or(false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::testing::id;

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
