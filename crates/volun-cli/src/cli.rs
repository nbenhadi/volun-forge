use std::path::PathBuf;

use clap::{Args, Parser, Subcommand, ValueEnum};
use volun_core::{Algorithm, Percent, Seed, ShareCode};

use crate::solver::SolverName;

const DEFAULT_ALGORITHM: &str = "wilson";
const DEFAULT_WIDTH: u32 = 20;
const DEFAULT_HEIGHT: u32 = 10;
const DEFAULT_SEED: u64 = 0;
const DEFAULT_BRAID: u8 = 0;
const DEFAULT_CELL_SIZE: u32 = 16;

#[derive(Debug, Parser)]
#[command(version, about = "Make mazes and solve them")]
pub(crate) struct Cli {
    #[command(subcommand)]
    pub(crate) command: Command,
}

#[derive(Debug, Subcommand)]
pub(crate) enum Command {
    #[command(about = "Make a maze and print it")]
    Gen(GenArgs),
    #[command(about = "Solve a maze and draw the path")]
    Solve(SolveArgs),
}

#[derive(Debug, Args)]
pub(crate) struct GenArgs {
    #[command(flatten)]
    pub(crate) maze: MazeArgs,
    #[command(flatten)]
    pub(crate) output: OutputArgs,
}

#[derive(Debug, Args)]
pub(crate) struct SolveArgs {
    #[arg(
        long,
        conflicts_with = "input",
        help = "Solve the maze of a share code"
    )]
    pub(crate) code: Option<ShareCode>,
    #[arg(
        long,
        help = "Read the maze, as JSON, from this file. Without it, from the standard input"
    )]
    pub(crate) input: Option<PathBuf>,
    #[arg(long, value_enum, default_value_t = SolverName::Bfs, help = "The solver to use")]
    pub(crate) solver: SolverName,
    #[command(flatten)]
    pub(crate) output: OutputArgs,
}

#[derive(Debug, Args)]
pub(crate) struct MazeArgs {
    #[arg(
        long,
        conflicts_with_all = ["algo", "width", "height", "seed", "braid"],
        help = "Make the maze of a share code, as VF1-wilson-20x10-42"
    )]
    pub(crate) code: Option<ShareCode>,
    #[arg(
        long,
        default_value = DEFAULT_ALGORITHM,
        value_parser = parse_algorithm,
        help = "The algorithm that makes the maze"
    )]
    algo: Algorithm,
    #[arg(long, default_value_t = DEFAULT_WIDTH, help = "Cells in a row")]
    width: u32,
    #[arg(long, default_value_t = DEFAULT_HEIGHT, help = "Cells in a column")]
    height: u32,
    #[arg(long, default_value_t = DEFAULT_SEED, help = "The number that decides the maze")]
    seed: u64,
    #[arg(
        long,
        default_value_t = DEFAULT_BRAID,
        value_parser = clap::value_parser!(u8).range(0..=100),
        help = "The share of dead ends that become loops, from 0 to 100"
    )]
    braid: u8,
}

#[derive(Debug, Args)]
pub(crate) struct OutputArgs {
    #[arg(long, value_enum, default_value_t = Format::Ascii, help = "How to draw the maze")]
    pub(crate) format: Format,
    #[arg(long, help = "Write to this file. Without it, to the standard output")]
    pub(crate) output: Option<PathBuf>,
    #[arg(
        long,
        default_value_t = DEFAULT_CELL_SIZE,
        help = "Pixels on a side of a cell, for png"
    )]
    pub(crate) cell_size: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub(crate) enum Format {
    Ascii,
    Svg,
    Png,
    Json,
}

impl MazeArgs {
    pub(crate) fn share_code(&self) -> ShareCode {
        self.code.unwrap_or_else(|| {
            ShareCode::new(
                self.algo,
                self.width,
                self.height,
                Seed::new(self.seed),
                Percent::new(self.braid),
            )
        })
    }
}

fn parse_algorithm(name: &str) -> Result<Algorithm, String> {
    Algorithm::from_name(name).ok_or_else(|| {
        let names: Vec<&str> = Algorithm::ALL
            .iter()
            .map(|algorithm| algorithm.name())
            .collect();
        format!(
            "unknown algorithm \"{name}\", use one of: {}",
            names.join(", ")
        )
    })
}
