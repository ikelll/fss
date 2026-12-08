# Fuzzing

Fuzz targets cover output escaping, JSON/CSV serialization, size formatting, and saturating aggregation. The targets were run locally with Rust nightly on macOS ARM64 for 1,000 executions each with no crashes found.

```sh
cargo fuzz list
cargo fuzz run render -- -runs=1000
cargo fuzz run sizes -- -runs=1000
```

Corpus and crash artifacts are intentionally ignored by git. Fuzzing is a probabilistic check and does not replace unit or integration tests.
