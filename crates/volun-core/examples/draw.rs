//! Draws a maze as SVG and as PNG, with the path from the entry to the exit.
//!
//! Run it with `make demo`, which writes `maze.svg` and `maze.png` to `target/demo`.

use std::fs;
use std::path::Path;

use volun_core::generators::DepthFirst;
use volun_core::solvers::BreadthFirst;
use volun_core::{Maze, SquareGrid};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let folder = std::env::args().nth(1).ok_or("usage: draw <folder>")?;
    let folder = Path::new(&folder);
    fs::create_dir_all(folder)?;
    let maze = Maze::builder(SquareGrid::new(30, 20)?)
        .generator(DepthFirst)
        .seed(7)
        .build()?;
    let solution = maze.solve(&BreadthFirst, maze.entry(), maze.exit());
    fs::write(folder.join("maze.svg"), maze.to_svg_with(&solution))?;
    fs::write(folder.join("maze.png"), maze.to_png_with(&solution, 20)?)?;
    println!("Wrote maze.svg and maze.png to {}", folder.display());
    Ok(())
}
