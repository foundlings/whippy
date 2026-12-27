# Whippy handoff

The goal is fast, high-signal Rust diagnostics without compiling inspected packages. Use python3 scripts/benchmark.py for the baseline in docs/measurements.md. See the paired mode benchmarks in docs/measurements.md. Profile cold module lookup and warm file hashing separately. The changed-type closure now follows reverse edges. Run cargo test -p whippy held_types for the work bound. Use Clippy to verify individual rules, nagz as a black-box speed and design reference and rust-analyzer for selective semantic evidence. Work is tracked in qew. Read CLAUDE.md and docs/plan.md.

Whippy is an independent linter licensed under MIT OR Apache-2.0 for Cargo projects. Use only synthetic controls and the pinned upstream UI corpus. No legacy history belongs on the remote.

The scanner joins syntax, package policy and evidence by unit and source range. The worker reuses one loaded source snapshot across mode-specific crate graphs and evaluates queries on separate database handles. See tools/worker/README.md and docs/measurements.md. The disk cache holds metadata and semantic evidence. The scanner applies lint policy on every run. Test on a fresh clone with sh scripts/gate.sh.

The location-only typed control can collapse duplicate sites. The UI comparison rejects any extra Clippy site and guards the overall floor and the full pinned arithmetic site multiset. Keep semantic inference out of the scanner and do not execute proc macros during a scan.

Both GitHub repositories are public. The initial main passed scripts/gate.sh from a fresh clone with 88 Rust and 21 Python tests. The ledger and code share only published change evidence. The first new regression in scripts/check-changed-types.py distinguishes unchanged consumers from touched ones and config-only edits from source changes.

Changed mode follows reverse local path dependencies and compares previous Clippy settings through a Git-backed overlay. Run python3 scripts/check-changed-types.py for touched and untouched consumers and configuration-only changes. Name-based type propagation can overselect unrelated enums. Aliased and generated types and constant-only edits need stronger evidence.

The wildcard rule uses resolved enum variants. Run python3 scripts/check-lint.py wildcard_enum_match_arm and python3 scripts/compare-ui.py. The three direct sites match and the original wildcard comparison reached 181 found, 485 missed, zero extra. Guarded catch-alls and more complex patterns remain partial.

The changed-types control also pins E0063 at a direct initializer in an unchanged dependent and a pending needless_pass_by_value on a plain async function. The struct update and fulfilled synchronous expectation stay quiet. These are partial checks, with no general compiler error recovery or generated item support.

Run scripts/check-cache-matrix.py for worker identity, environment, unsupported globs, implicit targets and dependency edits. Run scripts/check-cache.py for fresh, reused, provider-edited, damaged and disabled caches. The worker reuses a batch only with matching project, requests and loaded text. Review cold selection costs separately from warm inference savings.

Layout reachability and initializer selection are separate. Only changed record declarations with potentially absent fields trigger new checks in untouched files. Path resolution runs for listed paths and expansions. A cached batch preserves deterministic coverage gaps alongside facts. Worker failures, changed snapshots and incomplete batches are never persisted.

Epic A prioritizes speed and diagnostic quality. The inventory and UI results identify gaps without requiring exhaustive parity. Review proposed terms and claim only a reviewed finishable delivery. Run `python3 scripts/compare-ui.py` for 675 UI matches, 66 misses and zero extras. All 131 pinned arithmetic sites match. Check configured exemptions and macro-generated operations separately before changing the partial status. Run `python3 scripts/check-widening.py` and `python3 scripts/check-wrapping.py` for the unsigned bounds and wrapper controls. Run `python3 scripts/check-nested-arithmetic.py` for nested integer expressions and signed boxed negation. Run `python3 scripts/check-integer-operator-methods.py` for direct core integer add, add_assign and sub_assign calls. The fixture also pins five Clippy sites outside this check's supported scope, including custom implementations and macro expansion. See qew 046y82veb for the remaining arithmetic cases. Direct integer widening casts and identity conversions are partial. Run `python3 scripts/check-lossless.py` and `python3 scripts/check-identity.py`. Run `python3 scripts/check-iterator.py` for redundant iterator conversions, `python3 scripts/check-indexing.py` for standard sequences and `python3 scripts/check-template-casts.py` for float casts in local declarative macros. Run `python3 scripts/check-custom-index.py`, `python3 scripts/check-integer-casts.py` and `python3 scripts/check-division.py` for custom indexing, direct narrowing and integer division. Conversions with additional generic bounds, enums with data and nested reductions remain open. Neither catalog is fully covered.

The [UI baseline and independent replay](docs/measurements.md#retained-locations-and-independent-replay) protect multiplicity. Use `python3 scripts/check-lifetimes.py` for syntax-only lifetime elision, `python3 scripts/check-needless-borrow.py` for typed call adjustments and `python3 scripts/check-replay.py` for independent integer division sites. All names in the pinned sample now have registry entries. Inspect unscored reference sites whenever the sample changes.

Run `python3 scripts/check-bounds.py` for array endpoints and lint severity, `python3 scripts/check-cast-widths.py` for integer wrap and float precision, and `python3 scripts/check-sign-loss.py` for direct signed and float casts. See [cost measurements](docs/measurements.md#cast-and-array-bounds-cost). Sign reasoning for compound expressions remains incomplete.

Run `python3 scripts/check-enum-casts.py` for fieldless enum variants and values, `python3 scripts/check-equal.py` for matching path operands and `python3 scripts/check-module-files.py` for both module layouts. These controls compare effective severity as well as locations.

Add semantic requests in `source_questions.rs` and consume their typed answers in `source_emission.rs`. Keep visit selection in `source_policy.rs`. Run `python3 scripts/check-policy.py` across all three modes. See [inference and scan scope](docs/measurements.md#inference-and-scan-scope) for module naming, numeric constraints and known Clippy differences.

Run `python3 scripts/check-mode-cache.py` for separate normal and test answers with one fingerprint per request. See [paired measurements](docs/measurements.md#one-fingerprint-per-request). Question changes within a mode preserve the other batch when positions and shared inputs stay fixed. Loaded source changes still invalidate both batches. Run `python3 scripts/check-map-fallback.py` and `python3 scripts/check-string-slice.py` for direct chains and UTF-8 ranges. Both rules remain partial and have no fixes.

The [Clippy catalog](docs/clippy-catalog.md) tracks the full pinned driver independently of the scored UI subset. Run `python3 scripts/clippy_catalog.py --check`. The driver lists 832 lints, including 791 absent from the current registry. Regenerate both tables after coverage changes as described in docs/measurements.md. The [nagz inventory](docs/nagz-inventory.md) records 184 recognized lint names, including one absent from its main README table. See docs/measurements.md for the pinned binary replay. Only the original unwrap example has positive severity and location evidence in that inventory. Keep the remaining behavior open in qew 046y82vyf.

Run `python3 scripts/check-qualified-clone.py`, `python3 scripts/check-sign-arithmetic.py` and `python3 scripts/check-forwarding.py` for live primary locations, multiplicities and severity. The pinned UI gains are 29 clone calls, 28 signed casts and five forwarding closures. Keep generated calls, bitwise expressions at runtime and lifetime-sensitive forwarding outside these claims. Even exponents follow the reference lint's heuristic and do not prove the absence of integer overflow.

Run `python3 scripts/check-conditions.py` for parenthesized nested conditions and leading versus trailing comments. The rule only reads syntax and emits no edits.

Use `python3 scripts/check-method-forwarding.py` for safe zero-argument method forwarding. Changes in borrow level, overloaded dereference, explicit receiver lifetimes and extra arguments remain excluded. Use `python3 scripts/check-map-identity.py` for identity conversions passed to standard Option, Result, ControlFlow and Iterator mapping methods. Additional bounds on generic IntoIterator arguments remain open.

Run `python3 scripts/check-primitive-methods.py` for configured integer, float, str and slice method restrictions. The live control checks primary locations, severity and the configured reason. Run `python3 scripts/check-resolved.py` for existing re-export and name resolution controls. Run `python3 scripts/ui_workspace.py fetch` before the offline gate to cache locked dependencies for the disallowed method and type fixtures. Auxiliary macro crates remain unavailable.

Run `python3 scripts/check-iterator-arguments.py` for single-use IntoIterator parameters, `python3 scripts/check-borrow-receivers.py` for built-in receiver adjustments and `python3 scripts/check-nested-lifetimes.py` for nested output references and callable bounds. Qew 046z7zc77 covers iterator arguments after borrowing or copying a dereferenced target when the projected iterator agrees. Removing the conversion may require explicit borrowing or dereferencing. No edits are emitted. Custom dereference remains excluded for needless borrow receivers. Generated receivers and ambiguous lifetime inputs remain unchecked.

Run `python3 scripts/check-macro-reexports.py` for standard macro restrictions and import aliases. Evidence retains the defining path and can include a configured export. Qew 046ywfecr covers a bare prelude call before a block-local declaration, a local call after it and a qualified call. Recovery requires a single built-in alternative and skips expansion through the later definition. Qew 046ywfeic pins local levels at statement and function scope. Whippy honors deny and allow for `matches!` where Clippy retains crate warnings.

Qew 046y1xtmc uses the existing method capture in `scripts/check-methods.py`. Build `option-unwrap` alongside both release binaries. The example consumes existing definition answers only.

Qew 046yyuw81 covers literal integer matches ending with a wildcard in `scripts/check-numeric-fallback.py`. Guards, bindings and macro input remain unchecked.

Qew 046yzp367 covers immutable local function pointers and noncapturing closures. Run `python3 scripts/check-forwarding.py` for the live controls including Qew 046z0in6p shared and mutable borrows through standard Option::map and Iterator::for_each. Custom consumers and moving stateful wrappers remain excluded. No ownership-changing edits are emitted.

Qew 046z1bw8a checks explicit receiver lifetime elision in `scripts/check-nested-lifetimes.py`. The syntax rule recognizes the spellings `Box<Self>` by value and borrowed `Arc<Self>` or `Rc<Self>` with a method-local Rust version of at least 1.81. It does not resolve aliases or infer inherited versions.

Qew 046z25vgk checks fixed unsigned parameters reduced by a literal right shift, division, remainder or mask before an unsigned cast. Run `python3 scripts/check-integer-casts.py`. The modulo 256 control avoids one known Clippy warning.

Qew 046z2zk09 extends `scripts/check-integer-casts.py` with same-sign narrowing after standard min and clamp. The endpoint check covers fixed integers through 64 bits and literal bounds. Nested calls and pointer widths remain outside this check.

Qew 046z3tjb0 checks typed reference initializers and direct match arms with `scripts/check-needless-borrow.py`. Inferred mutable matches stay quiet because removing the borrow can move a binding. Qew 046z4n80m also covers shared borrows in inferred matches with an independent reference arm, including ordinary block tails and single unlabelled loop exits. Multiple exits and labelled breaks remain unchecked.

Qew 046z5gdf1 covers shared tuple fields in typed bindings and standard Option defaults. Run `python3 scripts/check-needless-borrow.py`. Qew 046z6ab6r extends this to declared tuple parameters, including custom methods. Generic by-value fields stay quiet.

Qew 046z74dgy checks a direct shared borrow in standard `dbg!` through `scripts/check-debug-borrows.py`. Other macro shapes still depend on expansion evidence. Move captures and consuming lookalikes stay quiet.
