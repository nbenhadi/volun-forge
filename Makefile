.DEFAULT_GOAL := help
.PHONY: help check fmt lint test test-scripts bench bench-report demo doc clean

help: ## list the commands
	@awk -F":.*## " '/^[a-z-]+:.*## /{printf "%-14s%s\n", $$1, $$2}' $(MAKEFILE_LIST)

check: ## format, lint, tests and docs, with and without the features, the same as the CI
	cargo fmt --all --check
	cargo clippy --locked --workspace --all-targets -- -D warnings
	cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
	cargo test --locked --workspace --all-features
	RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --all-features
	make test-scripts

fmt: ## format the code
	cargo fmt --all

lint: ## run clippy, with and without the features
	cargo clippy --locked --workspace --all-targets -- -D warnings
	cargo clippy --locked --workspace --all-targets --all-features -- -D warnings

test: ## run the tests with every feature
	cargo test --locked --workspace --all-features

test-scripts: ## run the tests of the scripts
	for test in scripts/*_test.sh; do $$test || exit 1; done

bench: ## measure the generators and the solvers, it takes a few minutes
	cargo bench --locked --workspace --all-features

bench-report: bench ## write the results of the benchmarks to docs/generated
	mkdir -p docs/generated
	scripts/bench_report.sh > docs/generated/bench.md

demo: ## draw a maze as SVG and PNG in target/demo
	cargo run --locked -p volun-core --example draw --features svg,png -- target/demo

doc: ## build the documentation
	RUSTDOCFLAGS="-D warnings" cargo doc --locked --workspace --no-deps --all-features --open

clean: ## remove the build output
	cargo clean
