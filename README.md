# Volun Forge

A fast, modular maze library in Rust. Generate, solve and change mazes over time.

![CI](https://github.com/nbenhadi/volun-forge/actions/workflows/ci.yml/badge.svg)
![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)

## Example

```rust
use volun::generators::DepthFirst;
use volun::solvers::BreadthFirst;
use volun::{Maze, SquareGrid};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let maze = Maze::builder(SquareGrid::new(20, 10)?)
        .generator(DepthFirst)
        .seed(42)
        .build()?;
    let solution = maze.solve(&BreadthFirst, maze.entry(), maze.exit());
    println!("{}", maze.to_ascii_with(&solution));
    Ok(())
}
```

## Command line

```bash
cargo run -p volun-cli -- gen --algo wilson --seed 42
cargo run -p volun-cli -- gen --code VF1-wilson-20x10-42 --format svg --output maze.svg
cargo run -p volun-cli -- gen --format json | cargo run -p volun-cli -- solve --solver a-star
```

The formats are `ascii`, `svg`, `png` and `json`. The `png` format needs `--output`. Run `volun --help` to see every option.

## Try it

```bash
git clone https://github.com/nbenhadi/volun-forge
cd volun-forge
make demo   # draws a maze as SVG and PNG in target/demo
make doc    # opens the documentation of the API
```

## More

- [Contributing](CONTRIBUTING.md)
- [Conventions](docs/conventions.md)
- [Benchmarks](docs/benchmarks.md)

## License

Licensed under either of [MIT](LICENSE-MIT) or [Apache 2.0](LICENSE-APACHE), at your option.
