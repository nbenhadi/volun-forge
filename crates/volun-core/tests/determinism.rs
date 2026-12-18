//! The same share code must give the same maze on every platform, and these fingerprints prove it.
//!
//! The CI runs this file on Linux, macOS, Windows and WebAssembly. A fingerprint that changes means
//! that an algorithm gives another maze for the same seed, and then the generation of the share
//! code goes up.

use volun_core::{Algorithm, Grid, Maze, Percent, Seed, ShareCode, SquareGrid};

const FNV_OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0000_0100_0000_01b3;

fn mix(hash: u64, number: u32) -> u64 {
    number.to_le_bytes().iter().fold(hash, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(FNV_PRIME)
    })
}

fn fingerprint(maze: &Maze<SquareGrid>) -> u64 {
    let grid = maze.grid();
    let mut hash = mix(mix(FNV_OFFSET, grid.width()), grid.height());
    hash = mix(mix(hash, maze.entry().value()), maze.exit().value());
    for first in grid.cells() {
        for second in maze.passages(first).filter(|second| *second > first) {
            hash = mix(mix(hash, first.value()), second.value());
        }
    }
    hash
}

fn made(algorithm: Algorithm, braid: u8) -> Result<u64, Box<dyn std::error::Error>> {
    let code = ShareCode::new(
        algorithm,
        37,
        23,
        Seed::new(20_261_215),
        Percent::new(braid),
    );
    Ok(fingerprint(&code.build()?))
}

const EXPECTED: [(Algorithm, u8, u64); 24] = [
    (Algorithm::AldousBroder, 0, 0x90bd_4ea8_7ab5_b2d4),
    (Algorithm::AldousBroder, 35, 0x99e6_28d5_9395_a230),
    (Algorithm::BinaryTree, 0, 0xa774_e655_4205_1a12),
    (Algorithm::BinaryTree, 35, 0x8e24_d638_c13d_3aa7),
    (Algorithm::DepthFirst, 0, 0xd242_8fe0_d4d6_326d),
    (Algorithm::DepthFirst, 35, 0x793c_8d43_f26a_63db),
    (Algorithm::Eller, 0, 0x62a8_dd88_d528_bd05),
    (Algorithm::Eller, 35, 0x4e4d_e471_f197_d313),
    (Algorithm::GrowingTree, 0, 0x4d0a_3485_97bc_0d50),
    (Algorithm::GrowingTree, 35, 0xede8_c52a_773c_24c4),
    (Algorithm::HuntAndKill, 0, 0xd5fc_3c91_f461_b209),
    (Algorithm::HuntAndKill, 35, 0xc8ba_dc1c_346b_59b0),
    (Algorithm::Kruskal, 0, 0xb8a6_9e70_2f0e_4584),
    (Algorithm::Kruskal, 35, 0xbaca_5264_2293_d827),
    (Algorithm::OriginShift, 0, 0xdd23_4bef_3433_730e),
    (Algorithm::OriginShift, 35, 0xe740_7625_1f69_f859),
    (Algorithm::Prim, 0, 0x9b53_f662_acb1_f684),
    (Algorithm::Prim, 35, 0xfa6f_b028_31a2_0d36),
    (Algorithm::RecursiveDivision, 0, 0x6423_42f0_daf2_eac2),
    (Algorithm::RecursiveDivision, 35, 0x6be2_f0a9_b65e_184a),
    (Algorithm::Sidewinder, 0, 0xaa2d_9152_c5c3_52fb),
    (Algorithm::Sidewinder, 35, 0x3759_7599_2f47_d289),
    (Algorithm::Wilson, 0, 0x648a_7fb7_f91d_3c05),
    (Algorithm::Wilson, 35, 0xe37e_c251_55a8_da44),
];

#[test]
fn every_algorithm_gives_the_same_maze_on_every_platform() -> Result<(), Box<dyn std::error::Error>>
{
    for (algorithm, braid, expected) in EXPECTED {
        assert_eq!(
            made(algorithm, braid)?,
            expected,
            "{} with a braid of {braid}",
            algorithm.name()
        );
    }
    Ok(())
}

#[test]
fn every_algorithm_is_in_the_table_with_and_without_a_braid() {
    for &algorithm in Algorithm::ALL {
        for braid in [0, 35] {
            let rows = EXPECTED
                .iter()
                .filter(|(found, kind, _)| *found == algorithm && *kind == braid)
                .count();
            assert_eq!(rows, 1, "{} with a braid of {braid}", algorithm.name());
        }
    }
}

#[test]
fn the_fingerprint_changes_with_the_maze() -> Result<(), Box<dyn std::error::Error>> {
    let fingerprints: std::collections::BTreeSet<u64> =
        EXPECTED.iter().map(|(_, _, hash)| *hash).collect();
    assert_eq!(fingerprints.len(), EXPECTED.len());
    let other = ShareCode::new(
        Algorithm::Wilson,
        37,
        23,
        Seed::new(20_261_216),
        Percent::NONE,
    );
    assert_ne!(fingerprint(&other.build()?), made(Algorithm::Wilson, 0)?);
    Ok(())
}

#[cfg(feature = "png")]
#[test]
fn the_pixels_of_a_png_are_the_same_on_every_platform() -> Result<(), Box<dyn std::error::Error>> {
    use volun_core::solvers::BreadthFirst;

    let code = ShareCode::new(
        Algorithm::DepthFirst,
        37,
        23,
        Seed::new(20_261_215),
        Percent::NONE,
    );
    let maze = code.build::<SquareGrid>()?;
    let solution = maze.solve(&BreadthFirst, maze.entry(), maze.exit());
    // The bytes of the file depend on the compressor, so the pixels are what is compared.
    let mut reader =
        png::Decoder::new(std::io::Cursor::new(maze.to_png_with(&solution, 7)?)).read_info()?;
    let mut pixels = vec![0; reader.output_buffer_size().ok_or("the image is too big")?];
    reader.next_frame(&mut pixels)?;
    let hash = pixels.iter().fold(FNV_OFFSET, |hash, byte| {
        (hash ^ u64::from(*byte)).wrapping_mul(FNV_PRIME)
    });
    assert_eq!(hash, 0x47a0_a9be_929d_fb1f);
    Ok(())
}
