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
