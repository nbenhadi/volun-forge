use crate::{CellId, Generator, Grid, Rng, Step};

pub(crate) struct Chain;

impl<G: Grid> Generator<G> for Chain {
    fn steps(&self, grid: &G, _rng: Rng) -> impl Iterator<Item = Step> {
        let cells = u32::try_from(grid.cell_count()).unwrap_or(0);
        (1..cells)
            .map(|next| (CellId::new(next - 1), CellId::new(next)))
            .filter(move |(a, b)| grid.neighbors(*a).any(|other| other == *b))
            .map(|(a, b)| Step::Open(a, b))
    }
}

pub(crate) struct Shuffled;

impl<G: Grid> Generator<G> for Shuffled {
    fn steps(&self, grid: &G, mut rng: Rng) -> impl Iterator<Item = Step> {
        let mut steps: Vec<Step> = Chain.steps(grid, rng.clone()).collect();
        rng.shuffle(&mut steps);
        steps.into_iter()
    }
}

pub(crate) struct OpenAll;

impl<G: Grid> Generator<G> for OpenAll {
    fn steps(&self, _grid: &G, _rng: Rng) -> impl Iterator<Item = Step> {
        std::iter::empty()
    }

    fn starts_open(&self) -> bool {
        true
    }
}

pub(crate) struct Coin;

impl<G: Grid> Generator<G> for Coin {
    fn steps(&self, grid: &G, mut rng: Rng) -> impl Iterator<Item = Step> {
        Chain
            .steps(grid, rng.clone())
            .filter(move |_| rng.index(2) == Some(0))
    }
}

pub(crate) struct Broken;

impl<G: Grid> Generator<G> for Broken {
    fn steps(&self, _grid: &G, _rng: Rng) -> impl Iterator<Item = Step> {
        [Step::Open(CellId::new(0), CellId::new(5))].into_iter()
    }
}
