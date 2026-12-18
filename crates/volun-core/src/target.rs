use std::ops::RangeInclusive;

use crate::{Grid, Maze, Metrics};

/// The goal that [`MazeBuilder::target`](crate::MazeBuilder::target) sets.
///
/// The builder asks the maze to meet it.
///
/// A target can ask for a range of steps in the shortest path and a range of
/// difficulty. A maze meets the target when it is inside every range that is
/// set. A target with no range is met by any maze.
///
/// The builder makes mazes with other seeds, one after the other, until one
/// meets the target or the attempts run out. The same seed and the same target
/// always give the same maze.
///
/// ```
/// use volun_core::Target;
///
/// let target = Target::new().with_solution_length(200..=250);
/// assert_eq!(target.solution_length(), Some(&(200..=250)));
/// assert_eq!(target.attempts(), Target::DEFAULT_ATTEMPTS);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Target {
    solution_length: Option<RangeInclusive<usize>>,
    difficulty: Option<RangeInclusive<u8>>,
    attempts: u32,
}

impl Target {
    /// The number of mazes the builder makes at most, if it is not changed.
    pub const DEFAULT_ATTEMPTS: u32 = 1000;

    /// Creates a target that any maze meets.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            solution_length: None,
            difficulty: None,
            attempts: Self::DEFAULT_ATTEMPTS,
        }
    }

    /// Asks for a shortest path with a number of steps inside the range.
    #[must_use]
    pub fn with_solution_length(self, steps: RangeInclusive<usize>) -> Self {
        Self {
            solution_length: Some(steps),
            ..self
        }
    }

    /// Asks for a difficulty inside the range, from 0 to 100.
    #[must_use]
    pub fn with_difficulty(self, difficulty: RangeInclusive<u8>) -> Self {
        Self {
            difficulty: Some(difficulty),
            ..self
        }
    }

    /// Sets the most mazes the builder makes. At least one is always made.
    #[must_use]
    pub const fn with_attempts(self, attempts: u32) -> Self {
        Self { attempts, ..self }
    }

    /// Returns the range of steps that is asked for, if any.
    #[must_use]
    pub const fn solution_length(&self) -> Option<&RangeInclusive<usize>> {
        self.solution_length.as_ref()
    }

    /// Returns the range of difficulty that is asked for, if any.
    #[must_use]
    pub const fn difficulty(&self) -> Option<&RangeInclusive<u8>> {
        self.difficulty.as_ref()
    }

    /// Returns the most mazes the builder makes.
    #[must_use]
    pub const fn attempts(&self) -> u32 {
        self.attempts
    }

    pub(crate) fn is_met_by<G: Grid>(&self, maze: &Maze<G>) -> bool {
        let unrestricted = self.solution_length.is_none() && self.difficulty.is_none();
        unrestricted || self.is_met_by_metrics(&maze.metrics())
    }

    fn is_met_by_metrics(&self, metrics: &Metrics) -> bool {
        inside(self.solution_length.as_ref(), metrics.solution_length())
            && inside(self.difficulty.as_ref(), metrics.difficulty())
    }
}

fn inside<T: PartialOrd>(range: Option<&RangeInclusive<T>>, value: Option<T>) -> bool {
    range.is_none_or(|range| value.is_some_and(|value| range.contains(&value)))
}

impl Default for Target {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generators::DepthFirst;
    use crate::{Maze, Seed, SquareGrid};

    fn metrics() -> Result<Metrics, Box<dyn std::error::Error>> {
        let maze = Maze::generate(SquareGrid::new(4, 3)?, &DepthFirst, Seed::new(7))?;
        Ok(maze.metrics())
    }

    #[test]
    fn a_target_with_no_range_is_met_by_any_maze() -> Result<(), Box<dyn std::error::Error>> {
        assert!(Target::new().is_met_by_metrics(&metrics()?));
        assert_eq!(Target::default(), Target::new());
        Ok(())
    }

    #[test]
    fn the_steps_must_be_inside_the_range() -> Result<(), Box<dyn std::error::Error>> {
        let metrics = metrics()?;
        assert_eq!(metrics.solution_length(), Some(7));
        assert!(
            Target::new()
                .with_solution_length(7..=7)
                .is_met_by_metrics(&metrics)
        );
        assert!(
            Target::new()
                .with_solution_length(5..=9)
                .is_met_by_metrics(&metrics)
        );
        assert!(
            !Target::new()
                .with_solution_length(8..=20)
                .is_met_by_metrics(&metrics)
        );
        assert!(
            !Target::new()
                .with_solution_length(0..=6)
                .is_met_by_metrics(&metrics)
        );
        Ok(())
    }

    #[test]
    fn the_difficulty_must_be_inside_the_range() -> Result<(), Box<dyn std::error::Error>> {
        let metrics = metrics()?;
        assert_eq!(metrics.difficulty(), Some(53));
        assert!(
            Target::new()
                .with_difficulty(50..=60)
                .is_met_by_metrics(&metrics)
        );
        assert!(
            !Target::new()
                .with_difficulty(54..=100)
                .is_met_by_metrics(&metrics)
        );
        assert!(
            !Target::new()
                .with_difficulty(0..=52)
                .is_met_by_metrics(&metrics)
        );
        Ok(())
    }

    #[test]
    fn every_range_that_is_set_must_be_met() -> Result<(), Box<dyn std::error::Error>> {
        let metrics = metrics()?;
        let both = Target::new()
            .with_solution_length(7..=7)
            .with_difficulty(50..=60);
        assert!(both.is_met_by_metrics(&metrics));
        let one_apart = Target::new()
            .with_solution_length(7..=7)
            .with_difficulty(0..=10);
        assert!(!one_apart.is_met_by_metrics(&metrics));
        Ok(())
    }

    #[test]
    fn a_maze_with_no_path_has_no_steps_and_no_difficulty() -> Result<(), Box<dyn std::error::Error>>
    {
        let closed = Maze::new(SquareGrid::new(3, 3)?).metrics();
        assert_eq!(closed.solution_length(), None);
        assert!(Target::new().is_met_by_metrics(&closed));
        assert!(
            !Target::new()
                .with_solution_length(0..=100)
                .is_met_by_metrics(&closed)
        );
        assert!(
            !Target::new()
                .with_difficulty(0..=100)
                .is_met_by_metrics(&closed)
        );
        Ok(())
    }

    #[test]
    fn the_attempts_can_be_changed() {
        let target = Target::new().with_attempts(5);
        assert_eq!(target.attempts(), 5);
        assert_eq!(Target::new().attempts(), Target::DEFAULT_ATTEMPTS);
    }
}
