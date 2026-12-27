# Contributing

Start with a minimal Rust program that should produce a diagnostic and a similar example that should stay quiet. Compare lint name, path, line, column and multiplicity against the installed Clippy driver. Use invented or appropriately licensed inputs. Never include another project's logs, paths, proprietary fixtures or build output.

Install rustup, Git, Python 3.11+ and cargo-nextest. Run `cargo fetch --locked` once for the implementation, then `sh scripts/gate.sh` from the root. The gate runs formatting, Clippy on all targets, release build, nextest, generated coverage verification, Python tests and live, UI, change, cache, method and macro controls. Synthetic controls may be compiled by Clippy. Whippy itself must never compile the inspected package.

Keep reusable syntax facts separate from type evidence and lint decisions. Put a narrow question in crates/evidence, implement the answer in tools/worker and apply policy in the scanner. Use typed errors and preserve unknown evidence. Update the coverage registry and regenerate the table with `target/release/whippy --lint-status > docs/lint-status.md`. Commit failing controls separately from implementation.

Use GitHub issues for discussion. Maintainers track work with [qew](https://github.com/foundlings/qew). The issue mirror is configured in .qew/config.toml. From this checkout run `qew ready`, `qew start ID`, then `qew evidence ID --change CHANGE` and `qew complete ID` after the change lands. A ledger checkout is unnecessary for building, scanning or testing.

Unless you explicitly state otherwise, contributions you intentionally submit for inclusion in Whippy are licensed under both MIT and Apache-2.0, allowing recipients to choose either license.
