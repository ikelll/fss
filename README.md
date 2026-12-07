# FSS

FSS is a Rust file-space scanner. It performs an iterative traversal so deeply nested directories cannot exhaust the call stack, does not follow symbolic links by default, and reports apparent and allocated bytes.

## Build and run

```sh
cargo build --release
./target/release/fss --depth 2 /var
./target/release/fss --allocated-size --format json /home
./target/release/fss --one-file-system --exclude node_modules .
```

`--apparent-size` is the default. `--allocated-size` uses `st_blocks * 512` on Unix. This describes filesystem allocation metadata and cannot represent unique physical space on every CoW, compressed, or deduplicating filesystem. Hard links are counted once unless `--count-links` is supplied. Symlinks are inspected as directory entries and are never traversed unless `-L` is used.

## CLI

`-d, --depth N` limits tree display. `-L, --follow-symlinks` follows links. `-x, --one-file-system` stays on the root device. `--exclude PATTERN` excludes paths containing a pattern. `--format tree|plain|json|csv` selects output. `--reverse` reverses size ordering. `--count-links` counts every directory entry. Multiple paths are accepted. Results go to stdout and errors to stderr. JSON and CSV contain no terminal escape sequences.

A scan may encounter files that disappear or directories that deny access. Such entries are skipped and the `errors` field reports incomplete traversal. Exit status 2 indicates an error opening or scanning at least one requested path.

## Development

```sh
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
cargo test
```

The Linux-specific filesystem matrix and performance comparisons require a Linux test host. No benchmark claim is made without measurements on that host.
