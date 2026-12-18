use volun_core::{CellId, Grid, Maze, MazeError};

use crate::Event;

pub(crate) type Edge = (CellId, CellId);

pub(crate) fn permute<G: Grid>(
    maze: &mut Maze<G>,
    moves: &[(Edge, Edge)],
) -> Result<Vec<Event>, MazeError> {
    let states: Vec<bool> = moves
        .iter()
        .map(|&((a, b), _)| maze.is_open(a, b))
        .collect();
    let mut events = Vec::new();
    for (&(_, (a, b)), open) in moves.iter().zip(states) {
        if maze.is_open(a, b) == open {
            continue;
        }
        if open {
            maze.open(a, b)?;
            events.push(Event::WallOpened(a, b));
        } else {
            maze.close(a, b)?;
            events.push(Event::WallClosed(a, b));
        }
    }
    Ok(events)
}
