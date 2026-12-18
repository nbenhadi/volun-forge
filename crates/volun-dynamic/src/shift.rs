use volun_core::{Maze, MazeError, Rng, SquareGrid};

use crate::permutation::{Edge, permute};
use crate::{Event, Mutation};

/// A row or a column of a square grid.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Line {
    /// The row with this number, counted from the top.
    Row(u32),
    /// The column with this number, counted from the left.
    Column(u32),
}

/// The way of a shift.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Way {
    /// Towards the end of the line: to the right in a row, down in a column.
    Forward,
    /// Towards the start of the line: to the left in a row, up in a column.
    Backward,
}

impl Way {
    /// Returns the opposite way.
    #[must_use]
    pub const fn reversed(self) -> Self {
        match self {
            Self::Forward => Self::Backward,
            Self::Backward => Self::Forward,
        }
    }
}

/// A mutation that shifts the passages of a row or a column by one place.
///
/// The passages that move are the ones between two cells of the line and the
/// ones that cross it, to the line before and to the line after. The ones of a
/// kind move one place in the way of the shift, and the one at the end goes
/// to the other end. No passage is lost, so the opposite shift gives back the
/// maze, and the number of passages does not change.
///
/// It reports a [`Event::WallOpened`] and a [`Event::WallClosed`] for each
/// passage that is not as it was. It works with a [`SquareGrid`].
///
/// ```
/// # use volun_core::{CellId, Maze, MazeError, Rng, Seed, SquareGrid};
/// use volun_dynamic::{Line, Mutation, Shift, Way};
///
/// # let mut maze = Maze::new(SquareGrid::new(4, 1)?);
/// # maze.open(CellId::new(0), CellId::new(1))?;
/// let mut shift = Shift::new(Line::Row(0), Way::Forward);
/// shift.mutate(&mut maze, &mut Rng::new(Seed::new(1)))?;
/// assert!(maze.is_open(CellId::new(1), CellId::new(2)));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Shift {
    line: Line,
    way: Way,
}

impl Shift {
    /// Creates a shift of `line` by one place in `way`.
    #[must_use]
    pub const fn new(line: Line, way: Way) -> Self {
        Self { line, way }
    }

    /// Returns the shift that undoes this one.
    #[must_use]
    pub const fn reversed(self) -> Self {
        Self {
            line: self.line,
            way: self.way.reversed(),
        }
    }

    fn moves(self, grid: SquareGrid) -> Result<Vec<(Edge, Edge)>, MazeError> {
        let (index, length, depth) = match self.line {
            Line::Row(y) => (y, grid.width(), grid.height()),
            Line::Column(x) => (x, grid.height(), grid.width()),
        };
        if index >= depth {
            return Err(MazeError::OutsideGrid);
        }
        let at = |along: u32, across: u32| match self.line {
            Line::Row(_) => grid.cell(along, across),
            Line::Column(_) => grid.cell(across, along),
        };
        let family = |count: u32, edge: &dyn Fn(u32) -> Option<Edge>| {
            (0..count)
                .map(edge)
                .collect::<Option<Vec<_>>>()
                .ok_or(MazeError::OutsideGrid)
        };
        let inner = family(length.saturating_sub(1), &|i| {
            Some((at(i, index)?, at(i + 1, index)?))
        })?;
        let before = match index.checked_sub(1) {
            Some(up) => family(length, &|i| Some((at(i, up)?, at(i, index)?)))?,
            None => Vec::new(),
        };
        let after = if index + 1 < depth {
            family(length, &|i| Some((at(i, index)?, at(i, index + 1)?)))?
        } else {
            Vec::new()
        };
        Ok([inner, before, after]
            .iter()
            .flat_map(|edges| one_place(edges, self.way))
            .collect())
    }
}

fn one_place(edges: &[Edge], way: Way) -> impl Iterator<Item = (Edge, Edge)> {
    let skip = match way {
        Way::Forward => 1,
        Way::Backward => edges.len().saturating_sub(1),
    };
    edges
        .iter()
        .copied()
        .zip(edges.iter().copied().cycle().skip(skip))
}

impl Mutation<SquareGrid> for Shift {
    fn mutate(
        &mut self,
        maze: &mut Maze<SquareGrid>,
        _: &mut Rng,
    ) -> Result<Vec<Event>, MazeError> {
        let moves = self.moves(*maze.grid())?;
        permute(maze, &moves)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::{Just, Strategy, any};
    use proptest::{prop_assert_eq, prop_oneof, proptest};
    use volun_core::Seed;

    use super::*;
    use crate::testing::{id, maze, open_maze, passages, replay};

    fn run(maze: &mut Maze<SquareGrid>, shift: Shift) -> Result<Vec<Event>, MazeError> {
        let mut shift = shift;
        shift.mutate(maze, &mut Rng::new(Seed::new(1)))
    }

    fn shift(maze: &mut Maze<SquareGrid>, line: Line, way: Way) -> Result<Vec<Event>, MazeError> {
        run(maze, Shift::new(line, way))
    }

    fn sample() -> Maze<SquareGrid> {
        open_maze(3, 3, &[(3, 4), (0, 3), (4, 7)])
    }

    #[test]
    fn a_row_moves_its_passages_one_place_forward() {
        let mut maze = sample();
        shift(&mut maze, Line::Row(1), Way::Forward).expect("the row is in the grid");
        assert_eq!(passages(&maze), [(1, 4), (4, 5), (5, 8)]);
    }

    #[test]
    fn a_passage_at_the_start_goes_to_the_end_when_the_way_is_backward() {
        let mut maze = open_maze(4, 1, &[(0, 1)]);
        shift(&mut maze, Line::Row(0), Way::Backward).expect("the row is in the grid");
        assert_eq!(passages(&maze), [(2, 3)]);
    }

    #[test]
    fn a_column_moves_its_passages_like_a_row() {
        let mut maze = open_maze(3, 3, &[(1, 4), (0, 1), (4, 5)]);
        shift(&mut maze, Line::Column(1), Way::Forward).expect("the column is in the grid");
        assert_eq!(passages(&maze), [(3, 4), (4, 7), (7, 8)]);
    }

    #[test]
    fn tells_what_opened_and_what_closed_in_order() {
        let mut maze = sample();
        let events = shift(&mut maze, Line::Row(1), Way::Forward).expect("the row is in the grid");
        assert_eq!(
            events,
            [
                Event::WallOpened(id(4), id(5)),
                Event::WallClosed(id(3), id(4)),
                Event::WallOpened(id(1), id(4)),
                Event::WallClosed(id(0), id(3)),
                Event::WallClosed(id(4), id(7)),
                Event::WallOpened(id(5), id(8)),
            ]
        );
    }

    #[test]
    fn the_reverse_shift_gives_back_the_maze() {
        let mut maze = sample();
        let forward = Shift::new(Line::Row(1), Way::Forward);
        let events = run(&mut maze, forward).expect("the row is in the grid");
        assert_eq!(events.len(), 6);
        run(&mut maze, forward.reversed()).expect("the row is in the grid");
        assert_eq!(maze, sample());
    }

    #[test]
    fn the_reverse_of_a_way_is_the_other_way() {
        assert_eq!(Way::Forward.reversed(), Way::Backward);
        assert_eq!(Way::Backward.reversed(), Way::Forward);
    }

    #[test]
    fn a_line_outside_the_grid_is_an_error() {
        let mut maze = sample();
        assert_eq!(
            shift(&mut maze, Line::Row(3), Way::Forward),
            Err(MazeError::OutsideGrid)
        );
        assert_eq!(
            shift(&mut maze, Line::Column(3), Way::Forward),
            Err(MazeError::OutsideGrid)
        );
        assert_eq!(maze, sample());
    }

    #[test]
    fn a_line_of_one_cell_has_nothing_to_move() {
        let mut maze = open_maze(1, 3, &[(0, 1)]);
        assert_eq!(shift(&mut maze, Line::Row(1), Way::Forward), Ok(Vec::new()));
    }

    fn lines() -> impl Strategy<Value = Line> {
        prop_oneof![
            (0u32..6).prop_map(Line::Row),
            (0u32..6).prop_map(Line::Column)
        ]
    }

    fn ways() -> impl Strategy<Value = Way> {
        prop_oneof![Just(Way::Forward), Just(Way::Backward)]
    }

    proptest! {
        #[test]
        fn a_shift_keeps_the_number_of_passages_and_can_be_undone(line in lines(), way in ways()) {
            let mut shifted = maze();
            run(&mut shifted, Shift::new(line, way)).expect("the line is in the grid");
            prop_assert_eq!(shifted.passage_count(), maze().passage_count());
            run(&mut shifted, Shift::new(line, way.reversed())).expect("the line is in the grid");
            prop_assert_eq!(shifted, maze());
        }

        #[test]
        fn the_events_of_a_shift_tell_how_the_maze_changed(line in lines(), way in ways()) {
            let mut shifted = maze();
            let events = run(&mut shifted, Shift::new(line, way)).expect("the line is in the grid");
            let mut replayed = maze();
            replay(&mut replayed, &events).expect("the events touch");
            prop_assert_eq!(replayed, shifted);
        }

        #[test]
        fn a_shift_by_the_length_of_the_line_gives_back_the_maze(row in 0u32..6, seed in any::<u64>()) {
            let mut shifted = maze();
            let mut shift = Shift::new(Line::Row(row), Way::Forward);
            let mut rng = Rng::new(Seed::new(seed));
            for _ in 0..30 {
                shift.mutate(&mut shifted, &mut rng).expect("the row is in the grid");
            }
            prop_assert_eq!(shifted, maze());
        }
    }
}
