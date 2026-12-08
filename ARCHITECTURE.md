# Architecture

`src/lib.rs` exposes the scanner as a library. The scanner uses an iterative depth-first traversal, `symlink_metadata` by default, saturating byte aggregation, device/inode hard-link identity on Unix, and a visited-directory set when symlinks are followed.

`--threads N` distributes root directory entries over bounded per-worker synchronous queues. Each worker uses the same iterative scanner and receives the root device identity, so `--one-file-system` remains relative to the requested root. Results are merged deterministically by size ordering at presentation time. Parallel mode performs hard-link de-duplication during the merge phase, which avoids a lock on every file but retains worker result trees until the merge.

The current tree model retains scanned nodes for JSON and tree output. Short summary output and depth-aware pruning are planned before a claim of bounded memory for million-file trees. Allocated bytes are `st_blocks * 512` on Unix and are filesystem metadata, not universal physical CoW usage.
