# Semantic worker

Build with `cargo build --release --offline -p whippy-worker`. Run `target/release/whippy-worker WORKSPACE` on a locked Cargo workspace with rust-src installed. Keep the workspace immutable until EOF. Start a fresh process after edits to any input, including dependencies.

Send one JSON-encoded `whippy_evidence::Query` per line on stdin: the unit, the path and the questions about byte ranges (type, receiver type, definition, constant value, macro expansion). Use workspace-relative paths and BLAKE3 of the source bytes. Read one `whippy_evidence::Response` per line on stdout. Treat startup failure, EOF before a reply or malformed output as worker failure. A digest mismatch, including a line-ending normalization difference, gives no usable evidence.

`cargo test --offline -p whippy-worker` checks owner origin, unresolved calls, stale inputs, constant values and the switch between test and normal mode. A question without an answer names its reason. The worker identifies core integer implementations of Add, AddAssign and SubAssign. Other trait methods retain generic ownership. Build-script outputs and cross-target agreement remain outside the response. No response is a lint verdict.

With `--graph` after the workspace argument the first input line contains host-filtered Cargo metadata. The query's unit selects the mode; the worker updates the crate graph on the same database when the mode changes. All modes use the files loaded at scan start. A fresh scan loads subsequent edits. The CLI supplies package names after that flag for local base comparisons. The worker retains the resolved package identities reachable from those names, including renamed dependencies and development dependencies of the requested packages. The scanner resolves the workspace once per valid session graph. Check invalidation with `nice -n 15 python3 scripts/check-graph.py`. Only the filtered graph enters the rust-analyzer database. Run `nice -n 15 cargo test --offline -p whippy-worker selected_workspace` to check both inclusion and exclusion.

The scanner's `--serve` mode starts a private `--session` child on the first semantic request. Each request sends a sequence number and query count, a list of selected package names, the compact Cargo graph and that many queries, each on its own JSON line. An empty list selects the whole graph. The worker returns one response per query and echoes the sequence and count only after the batch is complete. Keep the input files stable until the report arrives. Every request loads the current project and sources. If the [validation checks](../../docs/incremental.md#database-retention) pass, the worker updates its existing rust-analyzer database.

Only one batch is in flight. The scanner discards incomplete replies, reports failure and can start a clean worker on the next scan. A changed worker executable or workspace root retires the process. Closing scanner input reaps the child. Run `python3 scripts/check-worker-session.py` for reuse, isolation, replacement, interrupted requests, invalid frames and shutdown. The direct EOF format remains available.

With `--serve`, set `WHIPPY_SESSION_SCANS` (default 32) and `WHIPPY_SESSION_RSS_MIB` (default 2048) to limit retention. Both accept unsigned integers. Set either to zero to discard the database after every batch. After answering, the worker samples its resident size with `ps`. A missing or unreadable measurement causes eviction. These are limits on reuse between scans. Allow memory for current requests and temporary input validation as well.

Set `WHIPPY_METRICS=1` for a `whippy.snapshot.v1` JSON line on standard error for each served semantic batch. It reports the sequence, process-local database identity, reason for loading or reusing, edited file count, source loads, executed Whippy questions, resident KiB and retention decision. Database identity is diagnostic data local to this process. Executed questions include unresolved answers. Internal Salsa queries are a separate quantity.

Set `WHIPPY_METRICS=1` for a line prefixed with `whippy.semantic.v1 ` followed by JSON on standard error per nonempty normal or test batch. `packages` counts package groups, `queries` counts input records and `questions` counts the asks in those records. `reused` counts questions answered from disk. `access` is `hit`, `partial`, `miss`, `disabled` or `read_error`. A partial hit retains some complete query replies in a mode and runs the remaining queries. A missing or invalid entry is a miss. These counters describe the response cache. Internal rust-analyzer queries have their own dependencies. Run `python3 scripts/check-semantic-metrics.py` from the repository root.

`WHIPPY_TRACE=1` prints CPU time and resident size after each phase on standard error. `WHIPPY_THREADS` overrides the four query threads.

The experimental `--inference` mode accepts one JSON file name per line and uses test configuration. `nice -n 15 python3 scripts/check-inference.py` shows why its candidate offsets cannot serve as diagnostics.

The semantic batch record's `write` field reports whether answers were
`written`, saved in part as `partial`, reused on a `full_hit`, or skipped as `disabled`,
`incomplete`, `ineligible` or `oversized`. An ineligible batch contains
a failed or changed response. A write `error` retains the separate
error message on standard error.


Each mode keeps at most 32 answer shards with a 16 MiB limit per
file. Each query always selects the same shard for its current
fingerprint. Failed or changed responses are never cached, and a
damaged shard has no effect on other valid files. Old single-file
entries are treated as misses.
