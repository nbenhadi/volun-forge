use crate::generators::pick;
use crate::{CellId, Grid, Maze, MazeError, Percent, Rng, Seed, Step};

impl<G: Grid> Maze<G> {
    /// Turns a share of the dead ends into loops and returns the passages it opened.
    ///
    /// It opens one more passage from each dead end it picks.
    ///
    /// A dead end prefers to join another dead end, so a single passage can
    /// fix two of them. A share of none changes nothing.
    ///
    /// A passage is never closed, so a maze that is connected stays connected.
    /// A cell that has a single neighbor in the grid stays a dead end.
    ///
    /// ```
    /// use volun_core::generators::DepthFirst;
    /// use volun_core::{Maze, Percent, Seed, SquareGrid};
    ///
    /// let mut maze = Maze::generate(SquareGrid::new(10, 10)?, &DepthFirst, Seed::new(1))?;
    /// let before = maze.dead_ends().count();
    /// maze.braid(Percent::new(50), Seed::new(2))?;
    /// assert!(maze.dead_ends().count() < before);
    /// # Ok::<(), Box<dyn std::error::Error>>(())
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`MazeError::NotNeighbors`] if the grid gives a neighbor that
    /// does not touch back.
    pub fn braid(&mut self, percent: Percent, seed: Seed) -> Result<Vec<Step>, MazeError> {
        let mut opened = Vec::new();
        if percent == Percent::NONE {
            return Ok(opened);
        }
        let mut rng = Rng::new(seed);
        let dead_ends: Vec<CellId> = self.dead_ends().collect();
        for cell in dead_ends {
            if self.passages(cell).count() != 1 {
                continue;
            }
            if rng
                .index(100)
                .is_none_or(|roll| roll >= usize::from(percent.value()))
            {
                continue;
            }
            let closed = || {
                self.grid()
                    .neighbors(cell)
                    .filter(|other| !self.is_open(cell, *other))
            };
            let dead = || closed().filter(|other| self.passages(*other).count() == 1);
            let chosen = if dead().next().is_some() {
                pick(dead, &mut rng)
            } else {
                pick(closed, &mut rng)
            };
            if let Some(other) = chosen {
                let step = Step::Open(cell, other);
                self.apply(step)?;
                opened.push(step);
            }
        }
        Ok(opened)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::generators::{DepthFirst, Wilson};
    use crate::testing::{DeadEnds, Ring, id, open_step};
    use crate::{GridError, SquareGrid};

    fn wilson(
        width: u32,
        height: u32,
        seed: u64,
    ) -> Result<Maze<SquareGrid>, Box<dyn std::error::Error>> {
        Ok(Maze::generate(
            SquareGrid::new(width, height)?,
            &Wilson,
            Seed::new(seed),
        )?)
    }

    fn depth_first(
        width: u32,
        height: u32,
        seed: u64,
    ) -> Result<Maze<SquareGrid>, Box<dyn std::error::Error>> {
        Ok(Maze::generate(
            SquareGrid::new(width, height)?,
            &DepthFirst,
            Seed::new(seed),
        )?)
    }

    #[test]
    fn a_braid_of_none_changes_nothing() -> Result<(), Box<dyn std::error::Error>> {
        let mut maze = wilson(12, 9, 3)?;
        let before = maze.clone();
        assert_eq!(maze.braid(Percent::NONE, Seed::new(1))?, []);
        assert_eq!(maze, before);
        Ok(())
    }

    #[test]
    fn a_braid_of_all_leaves_no_dead_ends() -> Result<(), Box<dyn std::error::Error>> {
        for seed in 1..=10 {
            let mut maze = wilson(20, 15, seed)?;
            maze.braid(Percent::ALL, Seed::new(seed))?;
            assert_eq!(DeadEnds::count(&maze), 0, "seed {seed}");
        }
        Ok(())
    }

    #[test]
    fn keeps_the_maze_connected_and_never_closes_a_passage()
    -> Result<(), Box<dyn std::error::Error>> {
        let mut maze = wilson(20, 15, 2)?;
        let before = maze.clone();
        maze.braid(Percent::new(70), Seed::new(8))?;
        assert_eq!(maze.walk(id(0)).count(), 300);
        for a in (0..300).map(id) {
            assert!(before.passages(a).all(|b| maze.is_open(a, b)));
        }
        assert!(maze.passage_count() > before.passage_count());
        Ok(())
    }

    #[test]
    fn is_deterministic_for_a_seed() -> Result<(), Box<dyn std::error::Error>> {
        let braided = |seed| -> Result<_, Box<dyn std::error::Error>> {
            let mut maze = wilson(20, 15, 5)?;
            maze.braid(Percent::new(50), Seed::new(seed))?;
            Ok(maze)
        };
        assert_eq!(braided(1)?, braided(1)?);
        assert_ne!(braided(1)?, braided(2)?);
        Ok(())
    }

    #[test]
    fn a_half_braid_fixes_some_dead_ends_and_not_all() -> Result<(), Box<dyn std::error::Error>> {
        let mut maze = wilson(30, 30, 6)?;
        let before = DeadEnds::count(&maze);
        maze.braid(Percent::new(50), Seed::new(3))?;
        let after = DeadEnds::count(&maze);
        assert!(
            0 < after && after < before,
            "{before} dead ends and then {after}"
        );
        Ok(())
    }

    #[test]
    fn one_passage_can_fix_two_dead_ends() -> Result<(), Box<dyn std::error::Error>> {
        let mut maze = wilson(30, 30, 6)?;
        let before = DeadEnds::count(&maze);
        let opened = maze.braid(Percent::ALL, Seed::new(3))?;
        let opened = u32::try_from(opened.len())?;
        assert!(opened < before, "{opened} passages for {before} dead ends");
        Ok(())
    }

    #[test]
    fn gives_the_reference_passages() -> Result<(), Box<dyn std::error::Error>> {
        let mut near = depth_first(4, 3, 7)?;
        assert_eq!(near.braid(Percent::ALL, Seed::new(5))?, [open_step(2, 3)]);
        for percent in [Percent::ALL, Percent::new(50)] {
            let mut maze = depth_first(5, 4, 3)?;
            assert_eq!(
                maze.braid(percent, Seed::new(9))?,
                [
                    open_step(0, 1),
                    open_step(4, 3),
                    open_step(13, 8),
                    open_step(15, 16)
                ]
            );
            assert_eq!(DeadEnds::count(&maze), 0);
        }
        Ok(())
    }

    #[test]
    fn works_with_a_grid_that_is_not_square() -> Result<(), Box<dyn std::error::Error>> {
        let mut maze = Maze::generate(Ring(8), &DepthFirst, Seed::new(2))?;
        assert_eq!(maze.passage_count(), 7);
        assert_eq!(maze.braid(Percent::ALL, Seed::new(1))?.len(), 1);
        assert_eq!(maze.passage_count(), 8);
        assert_eq!(DeadEnds::count(&maze), 0);
        Ok(())
    }

    #[test]
    fn a_dead_end_with_no_closed_neighbor_stays() -> Result<(), GridError> {
        let mut maze = Maze::new(SquareGrid::new(2, 1)?);
        assert_eq!(maze.open(id(0), id(1)), Ok(()));
        assert_eq!(maze.braid(Percent::ALL, Seed::new(1)), Ok(Vec::new()));
        assert_eq!(DeadEnds::count(&maze), 2);
        Ok(())
    }
}
