# Fuzzing

Fuzz targets cover output escaping, JSON/CSV serialization, size formatting, and saturating aggregation.

```sh
cargo fuzz list
cargo fuzz run render -- -runs=1000
cargo fuzz run sizes -- -runs=1000
```

Corpus and crash artifacts are intentionally ignored by git. Fuzzing is a probabilistic check and does not replace unit or integration tests.
