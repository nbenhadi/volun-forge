# Claude Instructions

## Communication style

No em dashes. Use short sentences, periods, commas.

## Language

All code in English: variables, functions, types, constants, file names, comments, commits, pull requests, issues and docs.

## Formatting

No alignment padding.
No non-ASCII characters in code: no accents, no emojis, no special symbols.
Respect `rustfmt` and `clippy`. Never allow a lint without a cause written next to it.

## Comments

Write no comments by default.
Only comment when the WHY is non-obvious: a hidden constraint, a workaround, a subtle invariant.
Never explain what the code does. Well-named identifiers do that.
Never reference the task, the fix, or the caller.
One line max for `//` comments.
Public items have a `///` doc comment with a doctest when it helps. That is documentation, not a comment.

## Code quality

No duplicated logic. Extract before copy-pasting.
No dead code, no unused variables, no commented-out blocks.
Keep functions small and single-purpose.
No `unwrap`, `expect` or `panic!` in library code for errors that can happen. Return `Result` or `Option`.
`thiserror` in the libraries. `anyhow` only in the command line app and in applications.
Newtypes instead of bare numbers, such as `CellId(u32)`.
`#[non_exhaustive]` on enums that will grow. `#[must_use]` on results that must not be ignored.
Visibility is minimal: `pub` only for the API, `pub(crate)` for the rest.
No global state. State is passed as a parameter.
No magic values. Use enums and named constants.

## Architecture

The toolkit does not know the game exists. The game uses only the public API.
If the game needs something internal, add it to the public API.
`volun-core` has `#![forbid(unsafe_code)]` and no platform code.
Same seed and same options give the same result on every platform. No clock and no system randomness in the core.
Optional features stay behind additive Cargo features: `serde`, `svg`, `parallel`.
No call per cell across the WebAssembly boundary. Give a buffer.
Dependencies are kept to a minimum. Check the size of the `.wasm` when one is added.

## Tests

Tests first, and see them fail before writing the code.
Unit tests in `#[cfg(test)] mod tests`. Integration tests in `tests/`. Examples in `examples/`.
Generators and mutations have property tests with `proptest`.

## Markdown

Blank line after every heading.
Blank line between paragraphs and list blocks.
No trailing spaces.
No non-ASCII characters.
Lists use `-` not `*`.
Code blocks always specify the language.
No inline HTML unless strictly necessary.

## Git

Branch names: `feat/`, `fix/`, `hotfix/`, `chore/`, `docs/`.
Commit messages: Conventional Commits format. Short, in English.
No direct push to `main` or `dev`.
Never run `git add`, `commit`, `push`, `merge`, `switch`, `checkout` or `rebase` without the permission of the user. Only provide commit messages when asked.
No `Co-Authored-By` or "Generated with" lines in commits or pull request descriptions. No reference to Claude anywhere in the history.

## Issues

Every issue has the sections Why, What, Acceptance criteria and Out of scope.
Every issue has one `type:` label and one `area:` label.
A large goal is an issue with one sub-issue for each stage.

## Project structure

One responsibility per file.
File names in snake_case. Types in CamelCase. Functions and variables in snake_case. Constants in SCREAMING_SNAKE_CASE.
Acronyms are words: `Json`, not `JSON`.
Getters have no `get_` prefix: `maze.width()`.
Conversions: `as_*` is cheap, `to_*` costs, `into_*` consumes.
