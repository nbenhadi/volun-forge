use std::io::{IsTerminal, Read, Stdin};

use anyhow::{Context, Result, ensure};
use volun_core::{Maze, SquareGrid};

use crate::cli::{Command, GenArgs, SolveArgs};
use crate::{render, solver};

pub(crate) fn run(command: Command) -> Result<()> {
    match command {
        Command::Gen(args) => generate(&args),
        Command::Solve(args) => solve(&args),
    }
}

fn generate(args: &GenArgs) -> Result<()> {
    let maze = args.maze.share_code().build()?;
    render::emit(&maze, None, &args.output)
}

fn solve(args: &SolveArgs) -> Result<()> {
    let maze = load(args)?;
    let solution = solver::solve(args.solver, &maze);
    ensure!(
        solution.path().is_some(),
        "the exit cannot be reached from the entry"
    );
    render::emit(&maze, Some(&solution), &args.output)
}

fn load(args: &SolveArgs) -> Result<Maze<SquareGrid>> {
    if let Some(code) = &args.code {
        return Ok(code.build()?);
    }
    let text = if let Some(path) = &args.input {
        std::fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?
    } else {
        read_all(&mut std::io::stdin())?
    };
    Maze::from_json(&text).context("the input is not a maze")
}

trait Input: Read {
    fn is_terminal(&self) -> bool;
}

impl Input for Stdin {
    fn is_terminal(&self) -> bool {
        IsTerminal::is_terminal(self)
    }
}

fn read_all(source: &mut impl Input) -> Result<String> {
    ensure!(
        !source.is_terminal(),
        "no maze to solve: give --code or --input, or pipe a maze in JSON"
    );
    let mut text = String::new();
    source
        .read_to_string(&mut text)
        .context("cannot read the standard input")?;
    Ok(text)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fake {
        text: &'static str,
        terminal: bool,
    }

    impl Read for Fake {
        fn read(&mut self, buffer: &mut [u8]) -> std::io::Result<usize> {
            let bytes = self.text.as_bytes();
            let count = bytes.len().min(buffer.len());
            buffer[..count].copy_from_slice(&bytes[..count]);
            self.text = &self.text[count..];
            Ok(count)
        }
    }

    impl Input for Fake {
        fn is_terminal(&self) -> bool {
            self.terminal
        }
    }

    #[test]
    fn reads_what_comes_through_a_pipe() -> Result<()> {
        let mut pipe = Fake {
            text: "{}",
            terminal: false,
        };
        assert_eq!(read_all(&mut pipe)?, "{}");
        Ok(())
    }

    #[test]
    fn does_not_wait_for_a_terminal_and_says_what_to_give() {
        let mut terminal = Fake {
            text: "{}",
            terminal: true,
        };
        let error = read_all(&mut terminal).expect_err("a terminal must be refused");
        let message = format!("{error}");
        assert!(
            message.contains("--code") && message.contains("--input"),
            "{message}"
        );
    }
}
