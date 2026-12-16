# Benchmarks

The speed of the generators and the solvers is measured with `criterion`, in `crates/volun-core/benches`. The CI does not run it, because the time of a shared machine is noisy.

## How to measure

```bash
make bench
```

This takes a few minutes. `criterion` writes its own report to `target/criterion`, which is not committed.

To write the results as tables, run:

```bash
make bench-report
```

The tables are written to [generated/bench.md](generated/bench.md), with the date, the machine and the compiler.

## How to read the results

- The figures change with the code and the machine. They show an order of magnitude, not a promise.
- Compare only figures made on the same machine and with the same compiler.
- Run the report again after a change that touches the speed, and compare it with the one before.
