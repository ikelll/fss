# Benchmarks

Run `scripts/benchmark.sh` on a native Linux host. It creates a reproducible tree and reports wall, user, and system time for each thread count. Peak RSS and syscall counts require `/usr/bin/time -v` and `strace -c` and are intentionally not fabricated here.

The script uses `FSS_BIN`, `FSS_DATASET`, and `FSS_FILES` environment variables. Example: `FSS_FILES=1000000 FSS_BIN=target/release/fss scripts/benchmark.sh`. Run GNU `du` with equivalent apparent-size and depth settings in a separate invocation, then record raw outputs and host details beside the results.

Results from macOS or a virtualized filesystem are not Linux filesystem measurements. Comparisons with GNU `du`, dust, gdu, dua-cli, and ncdu must be run on the same host, dataset, cache state, and output mode. No comparative result is claimed until those tools are available and measured.
