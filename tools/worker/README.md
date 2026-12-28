# Semantic worker

Build with `cargo build --release --offline -p whippy-worker`. Run `target/release/whippy-worker WORKSPACE` on a locked Cargo workspace with rust-src installed. Keep the workspace immutable until EOF. Start a fresh process after edits to any input, including dependencies.

Send one JSON-encoded `whippy_evidence::Query` per line on stdin: the unit, the path and the questions about byte ranges (type, receiver type, definition, constant value, macro expansion). Use workspace-relative paths and BLAKE3 of the source bytes. Read one `whippy_evidence::Response` per line on stdout. Treat startup failure, EOF before a reply or malformed output as worker failure. A digest mismatch, including a line-ending normalization difference, gives no usable evidence.

`cargo test --offline -p whippy-worker` checks owner origin, unresolved calls, stale inputs, constant values and the switch between test and normal mode. A question without an answer names its reason. The worker identifies core integer implementations of Add, AddAssign and SubAssign. Other trait methods retain generic ownership. Build-script outputs and cross-target agreement remain outside the response. No response is a lint verdict.

With `--graph` after the workspace argument the first input line contains host-filtered Cargo metadata. The query's unit selects the mode; the worker updates the crate graph on the same database when the mode changes. All modes use the files loaded at scan start. A fresh scan loads subsequent edits. The CLI supplies package names after that flag for local base comparisons. The worker retains the resolved package identities reachable from those names, including renamed dependencies and development dependencies of the requested packages. The scanner resolves the workspace once per valid session graph. Check invalidation with `nice -n 15 python3 scripts/check-graph.py`. Only the filtered graph enters the rust-analyzer database. Run `nice -n 15 cargo test --offline -p whippy-worker selected_workspace` to check both inclusion and exclusion.

Set `WHIPPY_METRICS=1` for a line prefixed with `whippy.semantic.v1 ` followed by JSON on standard error per nonempty normal or test batch. `packages` counts package groups, `queries` counts input records and `questions` counts the asks in those records. `reused` counts questions answered from disk. `access` is `hit`, `miss`, `disabled` or `read_error`. A missing or invalid entry is a miss. These counters describe the response cache. Internal rust-analyzer queries have their own dependencies. Run `python3 scripts/check-semantic-metrics.py` from the repository root.

`WHIPPY_TRACE=1` prints CPU time and resident size after each phase on standard error. `WHIPPY_THREADS` overrides the four query threads.

The experimental `--inference` mode accepts one JSON file name per line and uses test configuration. `nice -n 15 python3 scripts/check-inference.py` shows why its candidate offsets cannot serve as diagnostics.
