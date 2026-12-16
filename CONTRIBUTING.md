# Contributing

## Branch strategy

```text
main        production, receives merges from dev only
dev         integration, receives pull requests from work branches
feat/*      new feature
fix/*       non-urgent bug fix
hotfix/*    urgent production fix, branches from main
chore/*     maintenance, dependencies, configuration, refactor, test, perf and ci
docs/*      documentation only
release/*   preparation of a release
```

Rules:

- Never push directly to `main` or `dev`.
- `feat/`, `fix/`, `chore/` and `docs/` branches target `dev` with a pull request.
- `dev` merges into `main` with a pull request and a merge commit.
- `hotfix/` branches target `main`, then are merged back into `dev`.
- Pull requests to `dev` are squashed. `dev` keeps a linear history.

## Commit messages

Follow [Conventional Commits](https://www.conventionalcommits.org/). Short, in English.

```text
<type>[optional scope]: <short description>

Types: feat, fix, chore, docs, refactor, test, perf, ci
```

Examples:

```text
feat(core): add the square grid
fix(dynamic): keep the maze solvable after a rotation
chore: update dependencies
```

## Pull requests

1. Branch from `dev` (or `main` for a hotfix).
2. Write or update the tests and the documentation of your change, following [docs/conventions.md](docs/conventions.md).
3. Run the checks locally.
4. Open a pull request that targets `dev` and links its issue.
5. Add the label `queue` when it is ready. The merge queue merges pull requests one at a time and sets the priority with the `priority:` labels.

```bash
make check
```

It runs the same steps as the CI: `cargo fmt --check`, `cargo clippy -- -D warnings`, `cargo test` and `cargo doc`. Run `make help` to see the other commands.

A task is done when it has tests, documentation and a green CI.

## Rust version

The minimum version of Rust is the `rust-version` of `Cargo.toml`. The CI builds the library with exactly that compiler, so nothing newer can be used by mistake. If a change needs a newer one, raise `rust-version` in the same pull request and say why.

## Issues

- A large goal is an issue with sub-issues, one for each stage.
- Every issue has the sections Why, What, Acceptance criteria and Out of scope.
- Every issue has one `type:` label and one `area:` label. Add a `priority:` label only when it is not normal.
- Issues and the project board are in the [Volun Forge project](https://github.com/users/nbenhadi/projects/2).
