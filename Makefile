.DEFAULT_GOAL := help
.PHONY: help check fmt lint test doc clean

help: ## list the commands
	@awk -F":.*## " '/^[a-z-]+:.*## /{printf "%-8s%s\n", $$1, $$2}' $(MAKEFILE_LIST)

check: ## format, lint, tests and docs, the same as the CI
	cargo fmt --all --check
	cargo clippy --locked --workspace --all-targets -- -D warnings
	cargo test --locked --workspace
	RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps

fmt: ## format the code
	cargo fmt --all

lint: ## run clippy
	cargo clippy --locked --workspace --all-targets -- -D warnings

test: ## run the tests
	cargo test --locked --workspace

doc: ## build the documentation
	RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --open

clean: ## remove the build output
	cargo clean
