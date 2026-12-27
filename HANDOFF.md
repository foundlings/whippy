# Whippy handoff

The goal is fast, high-signal Rust diagnostics without compiling inspected packages. Use python3 scripts/benchmark.py for the baseline in docs/measurements.md. See the paired mode benchmarks in docs/measurements.md. Profile cold module lookup and warm file hashing separately. The changed-type closure now follows reverse edges. Run cargo test -p whippy held_types for the work bound. Use Clippy to verify individual rules, nagz as a black-box speed and design reference and rust-analyzer for selective semantic evidence. Work is tracked in qew. Read CLAUDE.md and docs/plan.md.

Whippy is an independent linter licensed under MIT OR Apache-2.0 for Cargo projects. Use only synthetic controls and the pinned upstream UI corpus. No legacy history belongs on the remote.

The scanner joins syntax, package policy and evidence by unit and source range. The worker reuses one loaded source snapshot across mode-specific crate graphs and evaluates queries on separate database handles. See tools/worker/README.md and docs/measurements.md. The disk cache holds metadata and semantic evidence. The scanner applies lint policy on every run. Test on a fresh clone with sh scripts/gate.sh.

The location-only typed control can collapse duplicate sites. The UI comparison rejects any extra Clippy site and guards the overall floor and the direct arithmetic operator sites. Keep semantic inference out of the scanner and do not execute proc macros during a scan.

Both GitHub repositories are public. The initial main passed scripts/gate.sh from a fresh clone with 88 Rust and 21 Python tests. The ledger and code share only published change evidence. The first new regression in scripts/check-changed-types.py distinguishes unchanged consumers from touched ones and config-only edits from source changes.

Changed mode follows reverse local path dependencies and compares previous Clippy settings through a Git-backed overlay. Run python3 scripts/check-changed-types.py for touched and untouched consumers and configuration-only changes. Name-based type propagation can overselect unrelated enums. Aliased and generated types and constant-only edits need stronger evidence.

The wildcard rule uses resolved enum variants. Run python3 scripts/check-lint.py wildcard_enum_match_arm and python3 scripts/compare-ui.py. The three direct sites match and the original wildcard comparison reached 181 found, 485 missed, zero extra. Guarded catch-alls and more complex patterns remain partial.

The changed-types control also pins E0063 at a direct initializer in an unchanged dependent and a pending needless_pass_by_value on a plain async function. The struct update and fulfilled synchronous expectation stay quiet. These are partial checks, with no general compiler error recovery or generated item support.

Run scripts/check-cache.py for fresh, reused, provider-edited, damaged and disabled caches. The worker reuses a batch only with matching project, requests and loaded text. Review cold selection costs separately from warm inference savings.

Layout reachability and initializer selection are separate. Only changed record declarations with potentially absent fields trigger new checks in untouched files. Path resolution runs for listed paths and expansions. A cached batch preserves deterministic coverage gaps alongside facts. Worker failures, changed snapshots and incomplete batches are never persisted.

Epic A prioritizes speed and diagnostic quality. The inventory and UI results identify gaps without requiring exhaustive parity. Review proposed terms and claim only a reviewed finishable delivery. Run `python3 scripts/compare-ui.py` for 272 UI matches, 394 misses and zero extras. Arithmetic accounts for 123 matches and eight misses. Run `python3 scripts/check-nested-arithmetic.py` for nested integer expressions and signed boxed negation. Run `python3 scripts/check-integer-operator-methods.py` for direct core integer add, add_assign and sub_assign calls. The fixture also pins five Clippy sites outside this check's supported scope, including custom implementations and macro expansion. See qew 046y82veb for the remaining arithmetic cases. Neither catalog is fully covered.

The [Clippy catalog](docs/clippy-catalog.md) tracks the full pinned driver independently of the scored UI subset. Run `python3 scripts/clippy_catalog.py --check`. The driver lists 832 lints, including 798 absent from the current registry. Regenerate both tables after coverage changes as described in docs/measurements.md. The [nagz inventory](docs/nagz-inventory.md) records 184 recognized lint names, including one absent from its main README table. See docs/measurements.md for the pinned binary replay. Only the original unwrap example has positive severity and location evidence in that inventory. Keep the remaining behavior open in qew 046y82vyf.
