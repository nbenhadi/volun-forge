use crate::{CellId, Generator, Grid, Rng, Step};

pub struct Chain;

impl Generator for Chain {
    fn steps<G: Grid>(&self, grid: &G, _rng: Rng) -> impl Iterator<Item = Step> {
        let cells = u32::try_from(grid.cell_count()).unwrap_or(0);
        (1..cells)
            .map(|next| (CellId::new(next - 1), CellId::new(next)))
            .filter(move |(a, b)| grid.neighbors(*a).any(|other| other == *b))
            .map(|(a, b)| Step::Open(a, b))
    }
}

pub struct Shuffled;

impl Generator for Shuffled {
    fn steps<G: Grid>(&self, grid: &G, mut rng: Rng) -> impl Iterator<Item = Step> {
        let mut steps: Vec<Step> = Chain.steps(grid, rng.clone()).collect();
        rng.shuffle(&mut steps);
        steps.into_iter()
    }
}

pub struct Coin;

impl Generator for Coin {
    fn steps<G: Grid>(&self, grid: &G, mut rng: Rng) -> impl Iterator<Item = Step> {
        Chain
            .steps(grid, rng.clone())
            .filter(move |_| rng.index(2) == Some(0))
    }
}

pub struct Broken;

impl Generator for Broken {
    fn steps<G: Grid>(&self, _grid: &G, _rng: Rng) -> impl Iterator<Item = Step> {
        [Step::Open(CellId::new(0), CellId::new(5))].into_iter()
    }
}
