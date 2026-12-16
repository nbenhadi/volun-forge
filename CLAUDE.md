# Claude Instructions

The details of the code, the comments and the documents are in `docs/conventions.md`. The flow of the work is in `CONTRIBUTING.md`. This file keeps the rules that must not be forgotten.

## Working with the user

- Wait for the OK of the user on the diff before `git add`, `commit`, `push`, `merge`, `switch`, `checkout` or `rebase`, and before opening a pull request. "Go on" starts the work only.
- Split commits by theme. Give commit messages only when asked.
- No `Co-Authored-By` or "Generated with" lines in commits or pull requests. No reference to Claude anywhere in the history.
- Write short sentences, with periods and commas. No em dashes.

## Done means

- Tests are written first, and seen to fail before the code.
- `make check` passes.
- `rust-analyzer diagnostics .` gives no error and no warning.
- The documentation and the tests of the change are in the same pull request.

## Language and format

- All code in English: names, comments, commits, pull requests, issues and docs.
- ASCII only in code and in Markdown. No alignment padding.
- Respect `rustfmt` and `clippy`. Never allow a lint without a cause written next to it.
- Markdown: a blank line after headings and between blocks, lists with `-`, a language on every code block, no inline HTML, no trailing spaces.

## Code

- No duplicated logic and no dead code. The helpers of the tests are in `crate::testing`, defined once.
- Functions are small and have one purpose. The limits are in `clippy.toml`.
- No `unwrap`, `expect` or `panic!` in the libraries for an error that can happen. Return `Result` or `Option`.
- `thiserror` in the libraries. `anyhow` only in the command line app.
- Newtypes instead of bare numbers. `#[non_exhaustive]` on enums that will grow. `#[must_use]` on results that must not be ignored.
- `pub` only for the API, `pub(crate)` for the rest. No global state. No magic values.

## Comments and documentation

- No comments by default. A `//` comment is one line, says why and is understood alone. No `TODO`, no links to issues.
- Every public item has a `///` comment that follows `docs/conventions.md`.
- A file that a command can rebuild is generated into `docs/generated/` and never edited by hand.

## Architecture

- The toolkit does not know the game exists. The game uses only the public API. If the game needs something internal, add it to the public API.
- `volun-core` has no platform code, and the workspace forbids `unsafe`.
- The same seed and the same options give the same maze on every platform. No clock and no system randomness in the core. The reference mazes of the tests are not changed without the permission of the user, because it is a breaking change.
- Every size goes through `Limits`. A `Grid` that breaks its contract must not make the library panic.
- The minimum version of Rust is the `rust-version` of `Cargo.toml`. Nothing newer is used.
- The root of `volun-core` has the essential. The algorithms are in `generators` and `solvers`, and the exports in `export`.
- Optional features are additive Cargo features. Today there is `serde`. `svg` and `parallel` are planned.
- No call per cell across the WebAssembly boundary. Give a buffer.
- Dependencies are kept to a minimum. Check the size of the `.wasm` when one is added.
- The crates are not published until the stage of the distribution (`publish = false`).

## Tests

- Unit tests in `#[cfg(test)] mod tests`. Integration tests in `tests/`. Examples in `examples/`.
- Generators and mutations have property tests with `proptest`.

## Git and pull requests

- Branch names: `feat/`, `fix/`, `hotfix/`, `chore/`, `docs/`. Commit messages are Conventional Commits, short, in English.
- No direct push to `main` or `dev`. `main` only gets stable releases.
- A pull request goes to `dev` with one `type:` label, one `area:` label and `queue`, and has `Closes #n`.
- If `dev` changed the CI after the branch was made, run `gh pr update-branch` before queueing it.
- After the merge, move the card on the Project #2 and close the issue by hand.

## Issues

- Every issue has the sections Why, What, Acceptance criteria and Out of scope.
- Every issue has one `type:` label and one `area:` label.
- A large goal is an issue with one sub-issue for each stage.

## Names

- Files and functions in snake_case, types in CamelCase, constants in SCREAMING_SNAKE_CASE.
- Acronyms are words: `Json`, not `JSON`.
- Getters have no `get_` prefix: `maze.width()`.
- Conversions: `as_*` is cheap, `to_*` costs, `into_*` consumes.
