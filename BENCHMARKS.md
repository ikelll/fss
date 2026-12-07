# Benchmarks

Run `scripts/benchmark.sh` on a native Linux host. It creates a reproducible tree and reports wall, user, and system time for each thread count. Peak RSS and syscall counts require `/usr/bin/time -v` and `strace -c` and are intentionally not fabricated here.

Results from macOS or a virtualized filesystem are not Linux filesystem measurements. Comparisons with GNU `du`, dust, gdu, dua-cli, and ncdu must be run on the same host, dataset, cache state, and output mode. No comparative result is claimed until those tools are available and measured.
