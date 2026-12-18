use volun_core::{Maze, MazeError, Rng, SquareGrid};

use crate::permutation::{Edge, permute};
use crate::{Event, Mutation};

/// The direction of a turn.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Turn {
    /// A quarter turn like the hands of a clock.
    Clockwise,
    /// A quarter turn against the hands of a clock.
    CounterClockwise,
}

impl Turn {
    /// Returns the opposite turn.
    #[must_use]
    pub const fn reversed(self) -> Self {
        match self {
            Self::Clockwise => Self::CounterClockwise,
            Self::CounterClockwise => Self::Clockwise,
        }
    }
}

/// A mutation that turns a square sector of the grid by a quarter.
///
/// The passages between two cells of the sector turn with it. The ones that
/// cross the border of the sector stay where they are. The number of passages
/// does not change, and the opposite turn gives back the maze.
///
/// It reports a [`Event::SectorRotated`], and then a [`Event::WallOpened`] or
/// a [`Event::WallClosed`] for each passage that is not as it was. A sector of
/// less than two cells reports nothing. It works with a [`SquareGrid`].
///
/// ```
/// # use volun_core::{CellId, Maze, MazeError, Rng, Seed, SquareGrid};
/// use volun_dynamic::{Mutation, Rotation, Turn};
///
/// # let mut maze = Maze::new(SquareGrid::new(2, 2)?);
/// # maze.open(CellId::new(0), CellId::new(1))?;
/// let mut rotation = Rotation::new(0, 0, 2, Turn::Clockwise);
/// rotation.mutate(&mut maze, &mut Rng::new(Seed::new(1)))?;
/// assert!(maze.is_open(CellId::new(1), CellId::new(3)));
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rotation {
    x: u32,
    y: u32,
    size: u32,
    turn: Turn,
}

impl Rotation {
    /// Creates a turn of the sector of `size` by `size` cells whose top left
    /// cell is at `x`, `y`.
    #[must_use]
    pub const fn new(x: u32, y: u32, size: u32, turn: Turn) -> Self {
        Self { x, y, size, turn }
    }

    /// Returns the rotation that undoes this one.
    #[must_use]
    pub const fn reversed(self) -> Self {
        Self {
            turn: self.turn.reversed(),
            ..self
        }
    }

    fn moves(self, grid: SquareGrid) -> Result<Vec<(Edge, Edge)>, MazeError> {
        let Self { x, y, size, turn } = self;
        let fits = |start: u32, side: u32| start.checked_add(size).is_some_and(|end| end <= side);
        if !fits(x, grid.width()) || !fits(y, grid.height()) {
            return Err(MazeError::OutsideGrid);
        }
        let turned = |lx: u32, ly: u32| match turn {
            Turn::Clockwise => (size - 1 - ly, lx),
            Turn::CounterClockwise => (ly, size - 1 - lx),
        };
        let cell = |(lx, ly): (u32, u32)| grid.cell(x + lx, y + ly).ok_or(MazeError::OutsideGrid);
        let mut moves = Vec::new();
        for ly in 0..size {
            for lx in 0..size {
                for (dx, dy) in [(1, 0), (0, 1)] {
                    let (nx, ny) = (lx + dx, ly + dy);
                    if nx < size && ny < size {
                        let from = (cell((lx, ly))?, cell((nx, ny))?);
                        let to = (cell(turned(lx, ly))?, cell(turned(nx, ny))?);
                        moves.push((from, to));
                    }
                }
            }
        }
        Ok(moves)
    }
}

impl Mutation<SquareGrid> for Rotation {
    fn mutate(
        &mut self,
        maze: &mut Maze<SquareGrid>,
        _: &mut Rng,
    ) -> Result<Vec<Event>, MazeError> {
        let moves = self.moves(*maze.grid())?;
        let mut events = permute(maze, &moves)?;
        if self.size > 1 {
            let Self { x, y, size, turn } = *self;
            events.insert(0, Event::SectorRotated { x, y, size, turn });
        }
        Ok(events)
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::{Just, Strategy};
    use proptest::{prop_assert_eq, prop_oneof, proptest};
    use volun_core::{Grid, Seed};

    use super::*;
    use crate::testing::{id, maze, open_maze, passages, replay};

    fn rotate(maze: &mut Maze<SquareGrid>, rotation: Rotation) -> Result<Vec<Event>, MazeError> {
        let mut rotation = rotation;
        rotation.mutate(maze, &mut Rng::new(Seed::new(1)))
    }

    #[test]
    fn a_clockwise_turn_takes_the_top_passage_to_the_right_side() {
        let mut maze = open_maze(3, 3, &[(0, 1)]);
        rotate(&mut maze, Rotation::new(0, 0, 2, Turn::Clockwise))
            .expect("the sector is in the grid");
        assert_eq!(passages(&maze), [(1, 4)]);
    }

    #[test]
    fn a_counter_clockwise_turn_takes_the_top_passage_to_the_left_side() {
        let mut maze = open_maze(3, 3, &[(0, 1)]);
        rotate(&mut maze, Rotation::new(0, 0, 2, Turn::CounterClockwise))
            .expect("the sector is in the grid");
        assert_eq!(passages(&maze), [(0, 3)]);
    }

    #[test]
    fn tells_that_the_sector_turned_and_what_opened_and_closed_in_order() {
        let mut maze = open_maze(3, 3, &[(0, 1)]);
        let events = rotate(&mut maze, Rotation::new(0, 0, 2, Turn::Clockwise))
            .expect("the sector is in the grid");
        assert_eq!(
            events,
            [
                Event::SectorRotated {
                    x: 0,
                    y: 0,
                    size: 2,
                    turn: Turn::Clockwise
                },
                Event::WallOpened(id(1), id(4)),
                Event::WallClosed(id(1), id(0)),
            ]
        );
    }

    #[test]
    fn tells_that_the_sector_turned_even_when_no_wall_changed() {
        let mut maze = open_maze(3, 3, &[]);
        let events = rotate(&mut maze, Rotation::new(1, 1, 2, Turn::CounterClockwise))
            .expect("the sector is in the grid");
        assert_eq!(
            events,
            [Event::SectorRotated {
                x: 1,
                y: 1,
                size: 2,
                turn: Turn::CounterClockwise
            }]
        );
    }

    #[test]
    fn the_passages_that_cross_the_border_of_the_sector_stay() {
        let mut maze = open_maze(3, 3, &[(1, 2), (4, 7), (0, 1)]);
        rotate(&mut maze, Rotation::new(0, 0, 2, Turn::Clockwise))
            .expect("the sector is in the grid");
        assert_eq!(passages(&maze), [(1, 2), (1, 4), (4, 7)]);
    }

    #[test]
    fn four_turns_give_back_the_maze() {
        let first = open_maze(4, 4, &[(0, 1), (1, 5), (5, 6), (6, 10), (2, 6)]);
        let mut maze = first.clone();
        for _ in 0..4 {
            rotate(&mut maze, Rotation::new(0, 0, 3, Turn::Clockwise))
                .expect("the sector is in the grid");
        }
        assert_eq!(maze, first);
    }

    #[test]
    fn the_reverse_rotation_gives_back_the_maze() {
        let first = open_maze(4, 4, &[(0, 1), (1, 5), (5, 6), (6, 10), (2, 6)]);
        let mut maze = first.clone();
        let rotation = Rotation::new(1, 1, 3, Turn::Clockwise);
        rotate(&mut maze, rotation).expect("the sector is in the grid");
        rotate(&mut maze, rotation.reversed()).expect("the sector is in the grid");
        assert_eq!(maze, first);
    }

    #[test]
    fn the_reverse_of_a_turn_is_the_other_turn() {
        assert_eq!(Turn::Clockwise.reversed(), Turn::CounterClockwise);
        assert_eq!(Turn::CounterClockwise.reversed(), Turn::Clockwise);
    }

    #[test]
    fn a_sector_outside_the_grid_is_an_error() {
        let mut maze = open_maze(3, 3, &[(0, 1)]);
        let outside = Rotation::new(2, 2, 2, Turn::Clockwise);
        assert_eq!(rotate(&mut maze, outside), Err(MazeError::OutsideGrid));
        assert_eq!(maze, open_maze(3, 3, &[(0, 1)]));
    }

    #[test]
    fn a_sector_of_one_cell_has_nothing_to_turn() {
        let mut maze = open_maze(3, 3, &[(0, 1)]);
        assert_eq!(
            rotate(&mut maze, Rotation::new(0, 0, 1, Turn::Clockwise)),
            Ok(Vec::new())
        );
    }

    fn turns() -> impl Strategy<Value = Turn> {
        prop_oneof![Just(Turn::Clockwise), Just(Turn::CounterClockwise)]
    }

    proptest! {
        #[test]
        fn a_rotation_keeps_the_number_of_passages_and_can_be_undone(
            x in 0u32..=3, y in 0u32..=3, size in 0u32..=3, turn in turns(),
        ) {
            let rotation = Rotation::new(x, y, size, turn);
            let mut turned = maze();
            rotate(&mut turned, rotation).expect("the sector is in the grid");
            prop_assert_eq!(turned.passage_count(), maze().passage_count());
            rotate(&mut turned, rotation.reversed()).expect("the sector is in the grid");
            prop_assert_eq!(turned, maze());
        }

        #[test]
        fn the_events_of_a_rotation_tell_how_the_maze_changed(
            x in 0u32..=3, y in 0u32..=3, size in 0u32..=3, turn in turns(),
        ) {
            let mut turned = maze();
            let events = rotate(&mut turned, Rotation::new(x, y, size, turn))
                .expect("the sector is in the grid");
            let mut replayed = maze();
            replay(&mut replayed, &events).expect("the events touch");
            prop_assert_eq!(replayed, turned);
        }

        #[test]
        fn the_passages_outside_the_sector_do_not_move(x in 0u32..3, y in 0u32..3, turn in turns()) {
            let mut turned = maze();
            rotate(&mut turned, Rotation::new(x, y, 3, turn)).expect("the sector is in the grid");
            let inside = |cell: volun_core::CellId| {
                let (cx, cy) = turned.grid().position(cell).expect("the cell is in the grid");
                (x..x + 3).contains(&cx) && (y..y + 3).contains(&cy)
            };
            for (a, b) in turned.grid().edges().filter(|&(a, b)| !(inside(a) && inside(b))) {
                prop_assert_eq!(turned.is_open(a, b), maze().is_open(a, b));
            }
        }
    }
}
