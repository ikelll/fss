# FSS

**FSS (File Space Scanner)** is a read-only disk-usage scanner written in Rust.
It walks directory trees iteratively, reports apparent or allocated space, and
keeps the terminal output compact enough for everyday use and scripting.

## Why FSS

- Compact tree table with right-aligned sizes and percentages
- Apparent-size and allocated-block reporting
- Hard-link de-duplication by device and inode
- Symbolic links are not followed by default
- Iterative traversal for very deep directory trees
- Optional parallel scanning with `--threads`
- Stable `tree`, `plain`, `json`, and `csv` output
- No changes to scanned files or directories
- No ANSI escape sequences in JSON or CSV

## Quick start

Build the optimized binary and scan the current directory.

```sh
cargo build --release
./target/release/fss .
```

Typical commands:

```sh
# Show two levels of the tree
fss --depth 2 /var

# Use filesystem allocation metadata instead of logical file length
fss --allocated-size /home

# Stay on the filesystem containing the requested path
fss --one-file-system /

# Skip matching paths and show the ten largest children per directory
fss --exclude node_modules --top 10 .

# Produce data for another program
fss --format json --summary /srv
fss --format csv /srv > usage.csv
```

## Terminal output

The default format is `tree`.

```text
 FSS · File Space Scanner

 Path:  .
 Total: 3.12 GiB

        SIZE   SHARE  USAGE                 NAME
 ──────────────────────────────────────────────────────────────
   1.86 GiB   59.6%  ████████████░░░░░░░░  ├─ directory1/
  390.72 MiB   12.2%  ██▍░░░░░░░░░░░░░░░░  ├─ directory2/
  192.23 MiB    6.0%  █▏░░░░░░░░░░░░░░░░░  └─ directory3/
 ──────────────────────────────────────────────────────────────
  123 files · 18 dirs · 0 errors · 0.42s · 8 threads
```

The percentage is relative to the requested root. Directory names end with
`/`, and control characters in names are escaped before they reach the
terminal. Output is automatically uncolored when stdout is redirected.

Use `--ascii` for terminals without Unicode support. Use `--no-color` or set
`NO_COLOR=1` to disable ANSI color explicitly. Broken pipes are handled as a
normal termination, so commands such as `fss /var | head` are safe.

## Size accounting

`--apparent-size` reports the logical length of files and is the default mode.
`--allocated-size` reports allocated filesystem blocks. On Unix this uses
`st_blocks * 512`.

Allocated blocks describe filesystem metadata. They cannot represent unique
physical space on every copy-on-write, compressed, or deduplicating filesystem.
Hard links are counted once by default. Pass `--count-links` to count every
directory entry. Symbolic links are inspected as entries and are not traversed
unless `--follow-symlinks` is enabled. Symlink cycles are detected while
following links.

## Command-line reference

Run `fss --help` for the complete generated reference.

| Option | Description |
| --- | --- |
| `PATH...` | Files or directories to scan. Defaults to `.` |
| `-d, --depth N` | Maximum depth shown in text output. The scan remains complete |
| `-j, --threads N` | Number of scanning workers. Defaults to available CPUs |
| `-L, --follow-symlinks` | Follow symbolic links and detect cycles |
| `-x, --one-file-system` | Do not descend across filesystem boundaries |
| `--apparent-size` | Use logical file lengths |
| `--allocated-size` | Use allocated filesystem blocks |
| `--count-links` | Count every hard-link entry |
| `--exclude PATTERN` | Skip paths containing a pattern. Repeatable |
| `--top N` | Show at most `N` children per directory in text formats |
| `--summary` | Show only the total for each requested root in text formats |
| `--format FORMAT` | `tree`, `plain`, `json`, or `csv` |
| `--reverse` | Reverse text-output ordering |
| `--ascii` | Use ASCII tree characters and bars |
| `--no-color` | Disable ANSI color |

## Machine-readable formats

`json` and `csv` are written to stdout. Diagnostics are written to stderr.
JSON preserves the existing recursive node schema with `path`, `apparent`,
`allocated`, `files`, `errors`, and `children`. CSV emits the root summary with
the columns `path,apparent,allocated,files,errors`.

These formats are intended for automation and never contain terminal styling.
Use `--summary` when a root total is sufficient.

## Library usage

The scanner is also exposed as a Rust library.

```rust
use std::path::Path;
use fss::{scan, ScanOptions};

let result = scan(Path::new("/var"), &ScanOptions::default())?;
println!("{} bytes", result.apparent);
# Ok::<(), std::io::Error>(())
```

The scanner returns a `Node` tree for callers that need structured output.
The CLI renderer is kept in a separate module so library users can choose
their own presentation.

## Installation

Install from source with Cargo:

```sh
cargo install --path .
```

The project also includes `install.sh` for the published Linux x86_64 glibc
artifact. It installs to `$HOME/.local/bin` by default and accepts
`FSS_INSTALL_DIR` for another destination. Build from source when a published
artifact is unavailable for the host platform.

## Development

```sh
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
cargo build --release
```

The repository includes shell completions in [`completions/`](completions/),
a Debian man page in [`debian/fss.1`](debian/fss.1), and additional notes in
[`ARCHITECTURE.md`](ARCHITECTURE.md), [`SECURITY.md`](SECURITY.md), and
[`BENCHMARKS.md`](BENCHMARKS.md).

## Operational limits

Filesystem contents can change while a scan is running. Files that disappear
or become inaccessible are skipped and counted in `errors`. A requested root
that cannot be opened produces exit status `2`.

Cancellation is checked between filesystem operations. If the kernel is
currently blocked in a network or FUSE filesystem call, termination waits for
that call to return.

Allocated size is filesystem metadata and should not be interpreted as a
universal measurement of unique physical storage.

## License

FSS is distributed under the MIT license. See [`LICENSE`](LICENSE).
