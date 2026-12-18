use std::collections::BTreeMap;

use crate::{Grid, Segment, Shape};

pub(crate) fn close(left: f64, right: f64) -> bool {
    (left - right).abs() < 1e-9
}

pub(crate) fn length(wall: Segment) -> f64 {
    (wall.end().x() - wall.start().x()).hypot(wall.end().y() - wall.start().y())
}

pub(crate) fn check_walls_are_the_same_from_either_side<G: Grid + Shape>(grid: &G) {
    assert_ne!(grid.edges().count(), 0);
    for (first, second) in grid.edges() {
        let wall = grid.wall(first, second);
        assert!(wall.is_some());
        assert_eq!(wall, grid.wall(second, first));
    }
}

pub(crate) fn check_border_has_no_gap<G: Shape>(grid: &G) {
    let mut ends = BTreeMap::new();
    for side in grid.border() {
        for end in [side.start(), side.end()] {
            *ends
                .entry((end.x().to_bits(), end.y().to_bits()))
                .or_insert(0) += 1;
        }
    }
    assert_ne!(ends.len(), 0);
    assert!(ends.values().all(|&times| times == 2));
}
