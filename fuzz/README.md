# Fuzzing

The CLI parser and JSON/CSV boundaries should be fuzzed with `cargo fuzz` on a development host. The crate has no unsafe code. Fuzzing is not claimed to have run in the current environment because cargo-fuzz is not installed.
