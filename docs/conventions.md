# Conventions

These are the rules of the code, the comments and the documents of Volun Forge. Each one comes from a known standard or from a decision of the project.

## Standards

| Case | Standard |
| --- | --- |
| Names and style of the code | Rust API Guidelines, `rustfmt` and `clippy` |
| Documentation of the API | RFC 1574 and the Rust API Guidelines |
| Commits and titles of pull requests | Conventional Commits 1.0 |
| Versions | Semantic Versioning 2.0 |
| Changelog | Keep a Changelog 1.1 |
| Structure of `docs/` | Diataxis: tutorial, guide, reference, explanation |
| Decisions | Architecture Decision Records, by Michael Nygard |
| Issue forms | GitHub issue forms |
| Bug reports | Minimal reproducible example |
| Code of conduct | Contributor Covenant |
| Editors | EditorConfig |

## Templates

Each template in `.github` follows a known standard.

| Template | Standard |
| --- | --- |
| Bug report | GitHub issue form, with a minimal reproducible example: the seed and the options |
| Feature request | GitHub issue form, with the sections of the Rust RFCs: Motivation, Guide-level explanation and Alternatives |
| Task | GitHub issue form, with the four sections of the project: Why, What, Acceptance criteria and Out of scope |
| Pull request | Conventional Commits for the title, and the checks of `make check` |

## Code

- A function has one purpose and at most 50 lines, 5 parameters and a cognitive complexity of 15.
- A line has at most 100 characters. `rustfmt` breaks the code.
- A function that does not change its argument takes it by reference. Changes happen in the outer `&mut self` methods.
- The core has no effects: no clock, no system randomness, no files and no network.
- No `unwrap`, `expect` or `panic!` in the library for an error that can happen.
- A lint is never allowed without a cause written next to it.
- No duplicated logic. The helpers of the tests are in `crate::testing` and are defined once.

## Layout of `volun-core`

- The root has the essential: the maze and its builder, the cells, the traits `Grid`, `Generator` and `Solver`, the random numbers, the limits and the share code.
- `grids/` has the shapes of grid, and `Shape`, which says how to draw them. A new grid is a new file there.
- `generators/` and `solvers/` have one file for each algorithm.
- `export/` has the drawing and the formats: text, SVG, PNG and JSON. A new format is a new file there.
- `lib.rs` re-exports everything that is public, so moving a file does not change a path of the API.
- `testing/` has the helpers of the tests. It only exists for the unit tests.

## Documentation of the API

Every public item has a `///` comment. The reader is the person who uses the library, so a technical word is explained the first time it appears.

| Item | Summary | Body | Example | Sections |
| --- | --- | --- | --- | --- |
| Crate | Yes | What it is, for whom, the map of the modules and the features | Yes, the shortest way from start to end | |
| Module | Yes | What it groups and when to use it | No | |
| Type or trait | Yes | What it stands for and what it guarantees | Yes | `# Implementing` for a trait |
| Function or method | Yes | Only when the name is not enough | Only the main ones | `# Errors` and `# Panics` when they apply |
| Algorithm | Yes | What it does, the mark of its mazes, its cost | Yes | |
| Variant, field and constant | One line | | No | |
| Private item | No | A `//` comment only when there is a hidden reason | No | |
| Test | Never | The name of the test is the sentence | | |

How to write it:

- The first line is one sentence in the third person and the present: "Returns", "Makes", "Creates". It ends with a period and fits in one line.
- The order of the sections is the summary, the body, `# Examples`, `# Errors`, `# Panics`, `# Safety`.
- `# Errors` lists each variant and when it happens. The messages of an error are in English, in lower case and with no final period.
- The stability of the results is said once, in `# Implementing` of the trait `Generator` or `Solver`, and an algorithm does not repeat it.
- An algorithm says its cost in plain words, such as "visits each cell once".
- A doc does not name another algorithm and does not compare. No "the fastest", "the only" or "more than", because a new algorithm would make it false.
- A trait says what the one who implements it must do and what happens if it does not.
- What depends on a feature says so: "Available with the feature `serde`".
- Links use brackets, such as [`Maze`] or [`Maze::walk`]. A URL is only in a `# References` section, with the name of the source.
- The body of a function has at most 15 lines. A type or an algorithm can have more when each paragraph says something new.
- Do not repeat the name ("Gets the width"), do not tell the history and do not say who calls it.
- ASCII only, English, no long dashes, and lines of about 80 characters wrapped by hand.

## Examples

- Every example compiles and runs in the CI. That is how the documentation cannot lie.
- It shows the usual use, not the rare cases. The rare cases are tests.
- It uses `?` with a hidden `# Ok::<(), Box<dyn std::error::Error>>(())`, never `unwrap`.
- `ignore` and `no_run` need a cause written next to them. `compile_fail` is checked to fail for the right reason.
- An example is from 3 to 10 lines, not counting the hidden ones. A longer one is a file in `examples/`, which starts with `//!` and the command to run it.

## Comments in Rust

- By default there is none. The comment says why, never what.
- It is only for a hidden constraint, a workaround or a subtle invariant.
- It is one line and it is understood alone. No links to issues or pull requests.
- Not allowed: explaining the code, commented code, `TODO`, `FIXME`, `XXX`, and naming the task or the person.
- A test has no comments. A hard algorithm is explained in the `///` of its type.

## Comments outside Rust

The same rule: the why, in one line, with no link to an issue.

| Place | Rule |
| --- | --- |
| Workflows | Each job and each step has a `name:`, which is its documentation. A comment only for a hidden reason. |
| Shell in a workflow | More than about 10 lines go to `scripts/` and pass `shellcheck`. |
| Pinned actions | The comment with the version after the hash is the one exception, as Dependabot reads it. |
| `Makefile` | Each target has `## text`, which `make help` prints. Nothing else. |
| `Cargo.toml` | No comments, except the cause of a pinned version or of an `allow`. |
| `.gitignore` | One word at the head of each section. |

## Documents

| Class | Where | Rule |
| --- | --- | --- |
| Written by hand | `README.md`, `CONTRIBUTING.md`, `docs/` | The README stays minimal |
| Generated | `docs/generated/` | It starts with `@generated by <command>. Do not edit.`, and `.gitattributes` marks it `linguist-generated` |
| Decisions | `docs/decisions/0001-name.md` | One short file for each decision, with Problem, Decision, Why and Consequences |
| Not committed | The HTML of `cargo doc`, the reports of `criterion` | They are built, not stored |

- A file that a command can rebuild is not committed, or it is marked `@generated` and never edited by hand.
- A decision is not edited. A new one replaces it and says which.
- A generated file does not mix with text written by hand.
- The benchmarks are generated by `make bench-report`. The CI does not compare them, because the times change between machines.

## Markdown

- A blank line after every heading, and between paragraphs and lists.
- No trailing spaces and no non-ASCII characters.
- Lists use `-`, not `*`.
- Every code block says its language.
- No inline HTML, except the marker `@generated`.

## What the CI checks

- `cargo fmt --check`, `clippy` with `-D warnings` and the `pedantic` lints, with and without the features.
- `missing_docs`, `missing_errors_doc`, `missing_panics_doc` and `doc_markdown`.
- `cargo doc` with `-D warnings`, so a broken link fails.
- `cargo test`, which includes every doctest and every example.
- The size of a function, its parameters and its complexity, from `clippy.toml`.
