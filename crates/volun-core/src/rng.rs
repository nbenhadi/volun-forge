/// The number that decides every random choice.
///
/// The same seed always gives the same maze.
///
/// ```
/// use volun_core::generators::DepthFirst;
/// use volun_core::{Maze, Seed, SquareGrid};
///
/// let grid = SquareGrid::new(5, 5)?;
/// let first = Maze::generate(grid, &DepthFirst, Seed::new(7))?;
/// let again = Maze::generate(grid, &DepthFirst, Seed::new(7))?;
/// assert_eq!(first, again);
/// # Ok::<(), Box<dyn std::error::Error>>(())
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Seed(u64);

impl Seed {
    /// Creates a seed from a number.
    #[must_use]
    pub const fn new(value: u64) -> Self {
        Self(value)
    }

    /// Returns the number of the seed.
    #[must_use]
    pub const fn value(self) -> u64 {
        self.0
    }
}

impl From<u64> for Seed {
    fn from(value: u64) -> Self {
        Self::new(value)
    }
}

/// A random number generator that gives the same numbers on every platform.
///
/// It is the `SplitMix64` generator. Its numbers for a seed are part of the
/// contract of the library and do not change between versions.
///
/// ```
/// use volun_core::{Rng, Seed};
///
/// let mut a = Rng::new(Seed::new(42));
/// let mut b = Rng::new(Seed::new(42));
/// assert_eq!(a.next_u64(), b.next_u64());
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rng {
    state: u64,
}

impl Rng {
    /// Creates the generator of a seed.
    #[must_use]
    pub const fn new(seed: Seed) -> Self {
        Self {
            state: seed.value(),
        }
    }

    /// Returns the next number.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut mixed = self.state;
        mixed = (mixed ^ (mixed >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        mixed = (mixed ^ (mixed >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        mixed ^ (mixed >> 31)
    }

    /// Returns `true` or `false`, each with the same chance.
    pub fn flip(&mut self) -> bool {
        self.next_u64() >> 63 == 1
    }

    /// Returns a number from 0 up to, but not including, `len`.
    ///
    /// Every number has the same chance. It returns `None` when `len` is zero.
    pub fn index(&mut self, len: usize) -> Option<usize> {
        if len == 0 {
            return None;
        }
        let below = self.below(u64::try_from(len).ok()?);
        usize::try_from(below).ok()
    }

    /// Returns one of the items, picked at random.
    ///
    /// Every item has the same chance. It returns `None` when there are no
    /// items.
    pub fn choose<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        self.index(items.len()).and_then(|index| items.get(index))
    }

    /// Puts the items in a random order. Every order has the same chance.
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for last in (1..items.len()).rev() {
            if let Some(other) = self.index(last + 1) {
                items.swap(last, other);
            }
        }
    }

    fn below(&mut self, bound: u64) -> u64 {
        let lowest_fair = bound.wrapping_neg() % bound;
        loop {
            let value = self.next_u64();
            if value >= lowest_fair {
                return value % bound;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rng(seed: u64) -> Rng {
        Rng::new(Seed::new(seed))
    }

    fn numbers(seed: u64, count: usize) -> Vec<u64> {
        let mut rng = rng(seed);
        (0..count).map(|_| rng.next_u64()).collect()
    }

    #[test]
    fn a_seed_keeps_its_number() {
        assert_eq!(Seed::new(7).value(), 7);
        assert_eq!(Seed::from(7), Seed::new(7));
    }

    #[test]
    fn gives_the_reference_numbers_of_splitmix64() {
        assert_eq!(
            numbers(0, 4),
            [
                0xe220_a839_7b1d_cdaf,
                0x6e78_9e6a_a1b9_65f4,
                0x06c4_5d18_8009_454f,
                0xf88b_b8a8_724c_81ec,
            ]
        );
        assert_eq!(
            numbers(42, 4),
            [
                0xbdd7_3226_2feb_6e95,
                0x28ef_e333_b266_f103,
                0x4752_6757_130f_9f52,
                0x581c_e1ff_0e4a_e394,
            ]
        );
    }

    #[test]
    fn the_same_seed_gives_the_same_numbers() {
        assert_eq!(numbers(9, 100), numbers(9, 100));
    }

    #[test]
    fn different_seeds_give_different_numbers() {
        assert_ne!(numbers(1, 4), numbers(2, 4));
    }

    #[test]
    fn a_copy_goes_on_from_the_same_point() {
        let mut first = rng(5);
        first.next_u64();
        let mut copy = first.clone();
        assert_eq!(first.next_u64(), copy.next_u64());
    }

    #[test]
    fn flips_with_the_reference_bits() {
        let mut rng = rng(0);
        let flips: Vec<_> = (0..4).map(|_| rng.flip()).collect();
        assert_eq!(flips, [true, false, false, true]);
    }

    #[test]
    fn an_index_of_nothing_does_not_exist() {
        assert_eq!(rng(1).index(0), None);
    }

    #[test]
    fn an_index_of_one_is_always_zero() {
        let mut rng = rng(1);
        assert!((0..50).all(|_| rng.index(1) == Some(0)));
    }

    #[test]
    fn gives_the_reference_indexes() {
        let mut rng = rng(7);
        let indexes: Vec<_> = (0..6).map(|_| rng.index(10)).collect();
        assert_eq!(
            indexes,
            [Some(7), Some(4), Some(6), Some(3), Some(4), Some(5)]
        );
    }

    #[test]
    fn an_index_stays_below_the_length_and_reaches_every_value() {
        let mut rng = rng(3);
        let mut seen = [false; 5];
        for _ in 0..1000 {
            let index = rng.index(5).unwrap_or(usize::MAX);
            assert!(index < 5);
            seen[index.min(4)] = true;
        }
        assert!(seen.iter().all(|reached| *reached));
    }

    #[test]
    fn chooses_nothing_from_nothing() {
        let none: [u32; 0] = [];
        assert_eq!(rng(1).choose(&none), None);
    }

    #[test]
    fn chooses_the_only_item() {
        assert_eq!(rng(1).choose(&[9]), Some(&9));
    }

    #[test]
    fn chooses_the_item_of_the_reference_index() {
        let items: Vec<u32> = (10..20).collect();
        let mut rng = rng(7);
        let chosen: Vec<_> = (0..6).map(|_| rng.choose(&items).copied()).collect();
        assert_eq!(
            chosen,
            [Some(17), Some(14), Some(16), Some(13), Some(14), Some(15)]
        );
    }

    #[test]
    fn shuffles_in_the_reference_order() {
        let mut items: Vec<u32> = (0..8).collect();
        rng(42).shuffle(&mut items);
        assert_eq!(items, [3, 1, 6, 2, 4, 0, 7, 5]);
    }

    #[test]
    fn a_shuffle_keeps_the_same_items() {
        let mut items: Vec<u32> = (0..50).collect();
        rng(11).shuffle(&mut items);
        items.sort_unstable();
        assert_eq!(items, (0..50).collect::<Vec<_>>());
    }

    #[test]
    fn shuffles_nothing_and_one_item() {
        let mut none: Vec<u32> = Vec::new();
        rng(1).shuffle(&mut none);
        assert_eq!(none, Vec::<u32>::new());
        let mut one: Vec<u32> = vec![9];
        rng(1).shuffle(&mut one);
        assert_eq!(one, [9]);
    }
}
