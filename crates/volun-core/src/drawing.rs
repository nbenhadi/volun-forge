use crate::{Maze, Segment, Shape};

/// The width of a wall, in cells.
pub(crate) const STROKE: f64 = 0.1;
/// The radius of the marks of the entry and the exit, in cells.
pub(crate) const MARK_RADIUS: f64 = 0.2;

/// A color, with the name that SVG knows and its red, green and blue.
#[cfg_attr(
    not(all(feature = "svg", feature = "png")),
    allow(
        dead_code,
        reason = "each field is read by only one of the two features"
    )
)]
pub(crate) struct Color {
    pub(crate) name: &'static str,
    pub(crate) rgb: [u8; 3],
}

pub(crate) const WALL: Color = Color {
    name: "black",
    rgb: [0, 0, 0],
};
pub(crate) const PATH: Color = Color {
    name: "royalblue",
    rgb: [65, 105, 225],
};
pub(crate) const ENTRY: Color = Color {
    name: "green",
    rgb: [0, 128, 0],
};
pub(crate) const EXIT: Color = Color {
    name: "red",
    rgb: [255, 0, 0],
};

/// The smallest box that holds a list of segments.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Bounds {
    pub(crate) left: f64,
    pub(crate) top: f64,
    pub(crate) right: f64,
    pub(crate) bottom: f64,
}

impl Bounds {
    /// The box of the border of a grid. It is empty at the origin if there is no border.
    pub(crate) fn of(border: &[Segment]) -> Self {
        let points = || border.iter().flat_map(|side| [side.start(), side.end()]);
        let (left, right) = extent(points().map(|point| point.x()));
        let (top, bottom) = extent(points().map(|point| point.y()));
        Self {
            left,
            top,
            right,
            bottom,
        }
    }
}

fn extent(values: impl Iterator<Item = f64>) -> (f64, f64) {
    values
        .fold(None, |range, value| match range {
            None => Some((value, value)),
            Some((low, high)) => Some((f64::min(low, value), f64::max(high, value))),
        })
        .unwrap_or((0.0, 0.0))
}

impl<G: Shape> Maze<G> {
    /// The walls between cells that touch and are closed.
    pub(crate) fn walls(&self) -> impl Iterator<Item = Segment> {
        self.grid()
            .edges()
            .filter(|(first, second)| !self.is_open(*first, *second))
            .filter_map(|(first, second)| self.grid().wall(first, second))
    }
}
