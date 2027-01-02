# Whippy handoff

## Current checkpoint

### Direct const calls in array lengths

#1730, Qew `047bavx5u`. The worker reads the final field's array type
for direct calls. Unknown lengths remain unanswered. Run
`python3 scripts/check-array-call.py` for pinned primary spans, levels,
messages, no edits and daemon body changes in both profiles.
`python3 scripts/scan_ui.py --check` verifies 10,193 matches and 298
misses. Only trailing_empty_array.rs lines 48 and 57 changed. No indexed
extras, wrong levels or failed inputs. The 24 untracked sites remain.

### Native file policy and baseline comparison

#1626, Qew `047anyk2a`. Run `python3 scripts/check-native-policy.py`
with the syntax fixture and release CLI for seven policy cases. Run
`python3 scripts/check-native-contract.py` for baseline decisions with
loaded rules. `cargo test --locked -p whippy-lint-host` passed 20 tests.
The optional host API requires a stable logical owner, subject and
occurrence. No application baseline is loaded automatically.

### Result matches with owned strings

#1727, Qew `047ba00c7`. Run `python3 scripts/check-result-string.py`.
Matching the pinned driver, the review-only suggestion can remove a
standalone line comment before the first arm. Comments between arms
still prevent the edit. `python3 scripts/scan_ui.py --check` records
10,191 matches, 300 misses, zero indexed extras, wrong levels or failed
inputs. The replay gained only option_if_let_else.rs at 390:13.

### Workspace diagnostic locations

#1625, Qew `047anyk0d`. Build the release CLI and
`cargo build --locked -p whippy-fixture-join`, then run
`python3 scripts/check-native-targets.py`. The 20 CLI and daemon comparisons
cover full inventory scans, warm repeats, an edit and reversal. Successful
scans recorded 2, 0, 2, 0 callbacks. Malformed target batches recorded
2, 1, 2, 1 and left the independent rule active. See docs/lint-abi.md
for the optional checked symbols. Joined facts still use the original API.

### Associated constant equalities

#1723, Qew `047b8yg02`. Run `python3 scripts/check-assoc-const-pair.py`
for directly declared decimal equalities, aliases and missing evidence.
`python3 scripts/scan_ui.py --check` records 10,190 matches, 301 misses,
zero indexed extras, wrong levels or failed inputs. The only gain was
trait_duplication_in_bounds_assoc_const_eq.rs at 11:8. Inherited constants
and general constant evaluation remain outside this comparison.

### Bracketed const bounds

#1722, Qew `047b8sz0b`. Run `python3 scripts/check-const-trait-pair.py`
for duplicate and renamed traits. The replay gained only 172:36 in
trait_duplication_in_bounds.rs. `python3 scripts/scan_ui.py --check`
records 10,189 matches, 302 misses and zero indexed extras, wrong levels
or failed inputs.

### Native planning cache

#1582, Qew `047aewney`. The release run of
`python3 scripts/check-native-semantic.py` recorded 4, 0, 2, 0 planning
callbacks and 4, 0, 4, 0 scan callbacks on initial load, repeat, dependency
signature edit and reversal. Each mode kept 16 worker questions.
`python3 scripts/check-native-branches.py` switches a disposable Git project
between two branches, including a file rename. Restart the host after
changing trusted plugin selections or options.

### Projected Item bounds

#1718, Qew `047b7wecs`. Run `python3 scripts/check-projected-item.py` to
compare resolved pairs in where clauses, including renamed traits and
distinct projections. The ordinary replay gained only 179:8 in
trait_duplication_in_bounds.rs. `python3 scripts/scan_ui.py --check`
records 10,188 matches, 303 misses and zero indexed extras, wrong levels
or failed inputs.

### Borrowed trait objects

#1717, Qew `047b7ozg1`. Run `python3 scripts/check-borrowed-dyn.py` for
both profiles and served reversals. The ordinary replay recovered
trait_duplication_in_bounds.rs at 125:33. `python3 scripts/scan_ui.py --check`
records 10,187 matches, 304 misses and zero indexed extras, wrong levels
or failed inputs. See #1718 for the subsequent projection comparison.

### Native semantic requests

#1627, Qew `047anyk75`. The two-rule fixture requests the same receiver
type and method definition through the existing worker. Run
`python3 scripts/check-native-semantic.py` after building the release host
and worker and debug fixture. Compare clean and served reports with a
built-in rule, dependency edits and reversals. Cancellation, missing
answers and unsupported macros must report gaps on every attempt.
The session now reuses successful syntax plans separately from findings.

### Private glob imports through reexports

`python3 scripts/scan_ui.py --check` records 10,186 matches and 305 misses.
The replay gained wildcard_imports.rs lines 193 and 203 with no losses,
indexed extras, level mismatches or failed scans. The 24 untracked sites,
1,329 other diagnostics and 561 gaps remain.

#1714. `python3 scripts/check-glob-reexports.py` checks exact replacement
order and whitespace for file-local public glob reexports. The worker must
confirm every referenced member before an edit is offered.

### Earlier const arithmetic and generic array returns

`python3 scripts/scan_ui.py --check` records 10,184 matches and 307 misses.
Two new matches, no losses, indexed extras, wrong levels or failed scans.
The 24 untracked sites, 1,329 other diagnostics and 561 gaps remain.

- #1710. `python3 scripts/check-const-arith.py` compares five integer
  arithmetic tails. The worker verifies the operand type before suggesting
  const, including on functions inside static initializers.
- #1711. `python3 scripts/check-const-array.py` checks the Rust 1.61
  boundary for Copy bounds. Only direct in-bounds decimal indexing
  with worker evidence that the array is Copy qualifies.

Run `python3 scripts/check-const-mutations.py` to compare clean and served
results through partial const edits and reversals across 43 functions.

### Earlier explicit map dereferences

#1708. `python3 scripts/check-map-key.py` matches the pinned driver on
`(*reply)["notices"]` for shared and mutable standard HashMap parameters.
Both tools stay quiet on `reply["notices"]` when the parameter is a reference.
The two new controls are outside the indexed UI counts.

### Callable const functions and forwarded debugging macros

`python3 scripts/scan_ui.py --check` records 10,182 matches and 309 misses.
Five new matches, no losses, indexed extras, wrong levels or failed scans.
The 24 untracked sites, 1,329 other diagnostics and 561 gaps remain.

- #1703. `python3 scripts/check-runtime-panic.py` distinguishes direct
  panics in callable const functions from always-constant initializers.
  Replay gained panicking_macros.rs lines 36, 39 and 42.
- #1704. `python3 scripts/check-forward-debug.py` checks empty dbg calls
  passed through local declarative macros. Replay gained dbg_macro/dbg_macro.rs
  lines 61 and 64. Generated calls and arbitrary arguments remain open.

### Earlier inclusive range arguments and lazy arithmetic fallbacks

`python3 scripts/scan_ui.py --check` records 10,177 matches and 314 misses.
Four new matches, no losses, indexed extras, wrong levels or failed scans.
The 24 untracked sites, 1,329 other diagnostics and 561 gaps remain.

- #1699. `python3 scripts/check-range-arguments.py` checks inclusive edits
  in Vec::drain and selected independent Iterator arguments. Replay gained
  range_plus_minus_one.rs lines 86, 90 and 94. General arguments remain open.
  Explicit concrete Range arguments stay quiet. Clippy 1.100 suggests two
  inclusive edits in the same script that rustc rejects with E0308.
- #1700. `python3 scripts/check-fallback-arguments.py` checks map_or_else
  suggestions preserving closed arithmetic fallback blocks. Replay gained
  option_if_let_else.rs line 83. General captures remain open.

### Earlier record reconstruction and redundant clones

`python3 scripts/scan_ui.py --check` records 10,173 matches and 318 misses.
The six gains came with no losses, indexed extras, level differences or failed
scans. The 24 untracked sites, 1,329 other diagnostics and 561 gaps remain.

- #1695. `python3 scripts/check-record-source.py` checks copying self,
  updating from a boxed temporary and rebuilding a standard range.
  The replay gained unnecessary_struct_initialization.rs lines 37, 62, 82
  and 110. Other range kinds and general dereferences remain open.
- #1696. `python3 scripts/check-clone-source.py` checks owned tuple fields
  and PathBuf clones before a shared join. The replay gained
  redundant_clone.rs lines 51 and 168. General liveness remains open.

### Earlier mutable receivers and inferred pointer casts

`python3 scripts/scan_ui.py --check` records 10,167 matches and 324 misses.
The seven gains came with no losses, indexed extras, level differences or failed
scans. The 24 untracked sites, 1,329 other diagnostics and 561 gaps remain.

- #1691. `python3 scripts/check-mut-receiver.py` checks unused receivers in
  empty inherent methods and separates receiver and argument writes inside a
  directly awaited block. The replay gained needless_pass_by_ref_mut.rs lines
  43, 329, 332 twice and 341. General closure data flow remains open.
- #1692. `python3 scripts/check-inferred-pointer.py` checks address macros and
  cast chains with a primitive pointer annotation. It applies all three fixes
  and compares served edits with clean scans. The replay gained
  ptr_cast_constness.rs lines 101 and 107. Generic pointee edits remain open.

### Earlier returned breaks and discarded collection operations

`python3 scripts/scan_ui.py --check` records 10,160 matches and 331 misses.
The six gains came with no losses, indexed extras, level differences or failed
scans. The 24 untracked sites, 1,329 other diagnostics and 561 gaps remain.

- #1685. `python3 scripts/check-break-return.py` checks returned loops and
  labeled blocks, exact edits and redirecting a break to a discarded loop.
  `python3 scripts/check-return-and-then.py` now checks all 17 pinned sites
  including lines 142, 147 and 152. Complex closure edits remain open.
- #1686. `python3 scripts/check-discarded-read.py` checks discarded is_empty,
  reverse followed by a unit clear and discarded Option insert. The replay
  gained collection_is_never_read.rs lines 96, 156 and 223. The write-only
  comparison also requires reverse and push on literal vectors. Captured
  writes and general data flow remain open.

### Earlier loop consumers and integer aliases

`python3 scripts/scan_ui.py --check` records 10,154 matches and 337 misses.
There were no lost matches, indexed extras, severity differences or failed
scans. The 24 untracked sites, 1,329 other diagnostics and 561 gaps remain.

- #1681. `python3 scripts/check-collect-loop.py` checks the two edits for
  single-use collection lengths in tail loop headers and membership checks
  after a sibling collection. The replay gained needless_collect_indirect.rs
  lines 149, 176, 207, 245, 272, 296 and 320. General control flow and
  arbitrary intervening work remain outside this comparison.
- #1684. `python3 scripts/check-bits-alias.py` checks resolved integer
  arguments and BITS edits preserving the written name. A local alias of
  u32 to bool stays quiet. The replay gained manual_bits.rs line 68.
  Cast and method contexts still lack edits.

### Earlier last-use moves and clone assignments

`python3 scripts/scan_ui.py --check` records 10,146 matches and 345 misses.
The replay added only the seven sites below. No matches were lost and
there were no indexed extras, severity mismatches or failed scans.
The 24 untracked sites, 1,329 other diagnostics and 561 gaps are unchanged.

- #1679. `python3 scripts/check-clone-move.py` compares exact clone deletions
  for push and assignment through a later read and its reversal. The replay
  gained redundant_clone.rs lines 322, 356, 361 and 374. This requires an
  adjacent immutable local. General data flow and field moves remain open.
- #1680. `python3 scripts/check-deref-clone.py` compares method and qualified
  replacements through removal and restoration of the payload's clone_from.
  The replay gained assigning_clones.rs lines 200, 205 and 220. The worker
  requires a mutable owned wrapper implementing DerefMut and a separate
  parameter matching its dereferenced type.

### Earlier pattern scopes and lazy string lengths

`python3 scripts/scan_ui.py --check` records 10,139 matches and 352 misses.
There were no lost matches, extras, severity differences or failed scans.
The 24 untracked sites, 1,329 other diagnostics and 561 gaps are unchanged.

- #1675. `python3 scripts/check-pattern-shadow.py` verifies direct Some
  patterns and single array closure parameters. The replay gained shadow.rs
  lines 74, 81, 83, 85, 91 and 135. The prior local must be in scope in
  the same statement list. General pattern and macro scopes remain open.
- #1676. `python3 scripts/check-cast-length.py` verifies eager string length
  casts in map_or at or_fun_call.rs lines 298 and 443. The placeholder
  edit takes no argument for Option and ignores one error for Result.
  Both comparisons include clean and served edits and reversals in both
  profiles. Arbitrary nested expressions remain open.

### Earlier direct map keys, call results and unused functions

- #1666. `python3 scripts/check-map-key.py` compares messages, levels and
  full ranges in both profiles through an import change and reversal.
  The new case needs a standard HashMap<String, usize> parameter and a
  string literal key. JSON values and arbitrary map types remain outside it.
- #1667. `python3 scripts/check-call-local.py` checks name ranges and edits
  against rustc and Clippy. Direct calls to sibling functions with a written
  u8 return type are covered. A same-name method remains driver-only.
- #1668. `python3 scripts/check-method-spelling.py` separates method calls
  from private free function references and tests an independent expectation.
  `python3 scripts/check-dead-functions.py` retains the module and macro controls.

`python3 scripts/scan_ui.py --check` records 10,131 matches and 360 misses,
zero extras, severity differences or failed scans, 24 untracked sites and
561 gaps. The 1,329 other diagnostics include two new dead_code findings
confirmed by rustc and clippy-driver with `-Ddead-code` in
match_single_binding2.rs at 12:8 and single_char_lifetime_names.rs at 38:4.

The ordinary UI index does not measure these examples directly. Run the
three comparisons above alongside `python3 scripts/scan_ui.py --check`.
Strict CLI Clippy debt remains open in #1661. The separate strict
`cargo clippy --locked --no-deps -p whippy-syntax-rules -p whippy-resolved-rules -p whippy-worker --all-targets -- -D warnings`
run still fails outside the edited rule files. See #1672, #1673 and #1674.

### Earlier borrowed matches and workspace callbacks

`python3 scripts/scan_ui.py --check` records 10,131 matches, 360 misses,
zero extras, level differences or failed inputs. The indexed replay gained
only option_if_let_else.rs lines 294 and 302. The 24 untracked sites,
1,327 other diagnostics and 561 gaps remain.

- #1660. `python3 scripts/check-reference-matches.py` compares shared and
  mutable matches, replacements and applicability in both profiles.
  The owned and captured argument examples remain Clippy-only.
- #1624. `python3 scripts/check-native-join.py` checks full and incremental
  workspace rules. Cold, warm, add, edit, delete, rename and reversal used
  9, 0, 5, 5, 3, 5 and 0 callbacks. See docs/lint-abi.md for fallback.
  Facts live in one session. Workspace edits and semantic queries remain open.
- #1662. `python3 -m unittest discover -s scripts` checks disk graph counts
  and rejects an equal-total redistribution. The previous positive control
  still used the old query counts.
- #1661 remains open. `cargo clippy --locked --no-deps -p whippy --all-targets -- -D warnings`
  reported 117 errors. The host and join fixture passed the same check.

## Previous checkpoint

### Typed exits and native units

`python3 scripts/scan_ui.py --check` records 10,129 matches, 362 misses,
zero extras, level differences or failed inputs. The indexed replay gained
redundant_else.rs lines 289 and 304. The 24 untracked sites, 1,327 other
diagnostics and 561 gaps are unchanged.

- #1652. `python3 scripts/check-never-branches.py` compares both profiles,
  a missing worker and a served Add::Output edit and reversal. A written
  type alias change refreshes the semantic database. Both Clippy suggestion
  groups are still missing.
- #1623. `python3 scripts/check-native-units.py` exercises opt-in schema 2
  crate and manifest rules. File plugins use their existing ABI. Workspace
  joins, generated configuration and partial scans remain outside this path.
- #1655. `python3 scripts/check-database.py` checks 9, 9 and 16 normal
  questions and another 9 for the test-only module. The warm disk hit
  executes zero queries. `python3 scripts/check-query-reuse.py` verifies
  85 reused questions on its idle two-consumer fixture. A private body
  edit reuses 27 and still revisits both consumers.

### Previous checkpoint · Direct unused locals and indexing expectations

`python3 scripts/scan_ui.py --check` records 10,127 indexed Clippy
matches, 364 misses and zero extras, level differences or failed inputs.
There are 32 more Rust unused-variable diagnostics. The indexed Clippy
score counts these separately. All 32 matched both drivers on three
complete fixtures and three isolated functions from macro-dependent files.

- #1648. `python3 scripts/check-unused-local.py` compares three direct
  integer-literal bindings and their underscore edits with rustc and
  Clippy. The proof needs a resolved binding and no possible read.
- #1647. `python3 scripts/check-index-expect.py` checks stale expectations
  on direct slice first and get calls, fulfilled indexing and suppression.
  A ban on all string-key map indexing goes beyond the pinned Clippy rule.

### Previous checkpoint · Declared plugin inputs and early returns

`python3 scripts/scan_ui.py --check` records 10,127 matches, 364 misses,
zero extras, wrong levels or failed inputs. The full replay retained all
10,123 previous matches and added unnecessary_wraps.rs lines 7, 22,
113 and 128. The new controls match signature ranges and levels.
Whippy omits eight Clippy suggestion groups across four functions.

- #1619. Build the debug `whippy-fixture-auxiliary` library and run
  `python3 scripts/check-native-auxiliary.py`. This Unix-only fixture checks
  missing and unreadable inputs, membership edits and content restoration.
  See docs/lint-abi.md for the manifest and cache limits.
- #1646. Run `python3 scripts/check-wrap-exits.py` and
  `python3 scripts/check-result-wraps.py` with the release scanner.

### Previous checkpoint · Source inventory and Result matches

`python3 scripts/scan_ui.py --check` records 10,123 matches, 368 misses,
zero extras, wrong levels or failures. The full replay retained 10,119
prior matches. The new sites are manual_let_else.rs lines 516 and 524
and option_if_let_else.rs lines 154 and 163.

- #1641. `python3 scripts/check-discard-match.py` checks discarded assignments
  with unsafe and labelled error blocks. Whippy omits two Clippy placeholder fixes.
- #1642. `python3 scripts/check-result-owned.py` compares both owned byte-slice
  rewrites including MaybeIncorrect applicability.
- #1622. `python3 scripts/check-inventory.py` compares fresh and served
  inventories on Unix. Rules with an explicit directory selection use the
  shared parse cache and request-scoped file handles. See docs/lint-abi.md.

Continue with auxiliary input invalidation and the remaining lint gaps.
Broad Clippy checks still fail. Use the focused controls and default gate.

### Previous checkpoint · Shared syntax and empty constructors

`python3 scripts/scan_ui.py --check` records 10,119 matches and 372 misses.
The full replay added only could_be_const.rs lines 38, 175 and 187 with
zero extras, wrong levels or failed inputs. Run `python3 scripts/check-const-empty.py`
for the 1.46 threshold, resolved constructors, shadowing and edits (#1637).

For #1621, build the debug whippy-fixture-syntax library and run
`python3 scripts/check-native-syntax.py`. The two visitors share the cached
tree. Repeats require no callbacks or parses. Invalid handles and requests
beyond 128 distinct nodes or tokens fail the rule. See docs/lint-abi.md.

The default gate checks formatting and saved inventories. Broader Clippy
checks still fail in the resolved rules crate.

### Previous checkpoint · Diverging statements

`python3 scripts/scan_ui.py --check` records 10,116 matches and 375 misses with zero extras, wrong levels or failed inputs.
The full replay recovered four sites in manual_let_else_unfixable.rs and retained all 10,112 previous matches.
`python3 scripts/check-early-never.py` checks calls, loop exits, suppression and a later shadow macro.
It matches five diagnostics. Clippy has five suggestion groups and Whippy has none.
Run `python3 scripts/check-nested-divergence.py` for prior controls.


### Local globs, mutable updates and native contracts

The previous checkpoint recorded 10,112 matches, 379 misses and zero extras, wrong levels or failed inputs.
That replay retained all 10,108 earlier matches and recovered three glob imports and one mutable update.
`python3 scripts/check-glob-leaves.py` and `python3 scripts/check-const-updates.py` compare original controls, edits and served reversals.
Reexports and general constant evaluation remain incomplete.

`python3 scripts/check-native-contract.py` checks per-rule metadata and typed refusals.
`python3 scripts/check-lint-abi.py` checks both host versions and empty output buffers in the new SDK.
Wider scopes are inspection only. Declared inputs do not yet drive scheduling.
PRs #1632 through #1635 passed a fresh main gate and public evidence checks.

### Native lint binary conformance

PR #1615 adds the [v1 contract](docs/lint-abi.md).
`python3 scripts/check-lint-abi.py` checks unchanged synthetic libraries against two host versions.
PRs #1616, #1617 and #1618 add trusted file rules to CLI and served scans.
`python3 scripts/check-native-lints.py` checks selection, PID, suppression, fixes, rejected inputs and warm reuse.
See #1582 for semantic reuse, invalidation and forced eviction controls.
Keep private adoption details and evidence in their own ledger.

### Floating-point constants

PRs #1613 and #1614 add four indexed matches.
`python3 scripts/scan_ui.py --verify` checks 10,108 matches, 383 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 804 partial lints, 28 untracked and zero exact.

- `python3 scripts/check-float-assertions.py` checks direct equality and inequality assertions and shadowing.
- `python3 scripts/check-float-arrays.py` checks array operators, assertions, zeros and infinities.

Debug assertion spans, repeated arrays and computed constants remain incomplete.

### Temporary lock guards

PRs #1609 and #1610 add four indexed matches.
`python3 scripts/scan_ui.py --verify` checks 10,104 matches, 387 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 804 partial lints, 28 untracked and zero exact.

- `python3 scripts/check-guard-condition.py` checks copied and popped integers, including the absence of a loop fix.
- `python3 scripts/check-guard-return.py` checks closure and asynchronous guard returns.

Custom guards, let chains and additional control flow remain incomplete.

### Macro and indirect MSRV checks

PRs #1605 and #1606 add four indexed matches.
`python3 scripts/scan_ui.py --verify` checks 10,100 matches, 391 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 804 partial lints, 28 untracked and zero exact.

- `python3 scripts/check-msrv-macro.py` checks assertion arguments and selected declarative macro templates.
- `python3 scripts/check-msrv-indirect.py` checks local function items in const calls and runtime exclusions.

Nested expansions, function pointers and inherited stability remain incomplete.

The replay records one additional unanswered query in `ui/manual_is_multiple_of.rs`.
Allowing only `incompatible_msrv` on the unresolved `proc_macros::external!` invocation removes that gap in an isolated replay. Whippy never runs the procedural macro.

### Standard library stability

PRs #1599, #1600 and #1602 add 15 indexed matches.
`python3 scripts/scan_ui.py --verify` checks 10,096 matches, 395 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 804 partial lints, 28 untracked and zero exact.

- `python3 scripts/check-stable-path.py` checks aliases, free calls, type names and variants.
- `python3 scripts/check-stable-method.py` checks runtime and const methods, patch versions, local names and supported overrides.

Macro output, indirect calls and inherited stability remain incomplete.

### Test placement and pattern equality

PRs #1595 and #1596 add 21 indexed matches.
`python3 scripts/scan_ui.py --verify` checks 10,081 matches, 410 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 804 partial lints, 28 untracked and zero exact.

- `python3 scripts/check-outside-test.py` checks test targets, guarded scopes and ordinary builds.
- `python3 scripts/check-pattern-equality.py` checks equality, reference adjustments and const replacements.

Macro output and cross-file test ancestry remain incomplete.

### Reference coverage and borrowed slices

`python3 scripts/clippy_index.py --verify` attributes 10,827 locations. Two pattern equality outputs and one test placement output add 21. Excluding continuation notes from primary counts also recovers one no_effect_replace, 19 incompatible_msrv and 12 single_match_else locations.

`python3 scripts/scan_ui.py --write` replayed 949 sources. All 10,048 earlier matches remain. The additional 53 expectations yielded 12 matches and 41 misses. The final 10,060 matches and 431 misses have zero extras, wrong levels or failed inputs. Configuration gaps increased from 559 to 564. Of the misses, 45 belong to untracked lints.

- `python3 scripts/check-slice-next.py` covers three borrowed-slice exclusions and six exact edits on arrays, vectors and open-ended ranges. Two extras on the new pattern inputs were removed. Nonzero mutable range edits remain withheld because the pinned suggestion drops mutability.
- `python3 -m unittest discover -s scripts` checks independent verification routes. Eight previously missing scripts now run in the combined gate. The default gate stays unchanged. The MSRV check stays scheduled alongside the newly indexed UI input.

### Const constructors and collection queries

PRs #1587 and #1588 add three indexed matches.
`python3 scripts/scan_ui.py --verify` checks 10,048 matches, 390 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 802 partial lints, 30 untracked and zero exact.

- `python3 scripts/check-const-move.py` checks shorthand and named moves with runtime and unused-argument controls.
- `python3 scripts/check-wrapper-query.py` checks emptiness and membership replacements through Vec dereference.

General const evaluation and other custom collections remain incomplete.

### Vector writes and unsafe fallbacks

PRs #1583 and #1584 add four indexed matches.
`python3 scripts/scan_ui.py --verify` checks 10,045 matches, 393 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 802 partial lints, 30 untracked and zero exact.

- `python3 scripts/check-vec-usage.py` checks replacement, self-assignment and later reads.
- `python3 scripts/check-unsafe-fallback.py` checks unsafe calls, whitespace and non-call controls.

Projected writes, captures and general fallback expressions remain incomplete.

### String allocation edits

PRs #1574 and #1575 add six indexed matches.
`python3 scripts/scan_ui.py --verify` checks 10,041 matches, 397 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 802 partial lints, 30 untracked and zero exact.

- `python3 scripts/check-format-clone.py` compares method and trait forms for Clone and ToOwned.
- `python3 scripts/check-literal-fallback.py` checks Option fallbacks and custom methods.

Other macros, complex destinations and general fallback expressions remain incomplete.

### Local macro operations and union projections

PRs #1570 and #1571 add six indexed matches.
`python3 scripts/scan_ui.py --verify` checks 10,035 matches, 403 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 802 partial lints, 30 untracked and zero exact.

- `python3 scripts/check-unsafe-generated.py` checks local macro call sites including nested assertions.
- `python3 scripts/check-unsafe-projections.py` checks simple, dereferenced and adjusted union fields.

External macros, assembly operands and complex projections remain incomplete.

### Unsafe operations in macros

PRs #1566 and #1567 add six indexed matches.
`python3 scripts/scan_ui.py --verify` checks 10,029 matches, 409 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 802 partial lints, 30 untracked and zero exact.

- `python3 scripts/check-unsafe-assembly.py` checks mixed operations and separate blocks.
- `python3 scripts/check-unsafe-arguments.py` checks repeated, ignored and distinct arguments.

Other macro expansions, assembly operands and adjusted union projections remain incomplete.

### Debug calls inside print macros

PR #1563 recovers two indexed sites. `python3 scripts/scan_ui.py --verify` checks
10,023 matches, 415 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/check-print-dbg.py` compares direct identifier arguments in
all four standard print macros, including fixes and shadowing. Other nested
expressions and generated calls remain incomplete.
`python3 scripts/clippy_catalog.py --check` records 802 partial lints, 30 untracked and zero exact.

### Boxed clones and awaited mutations

PRs #1560 and #1561 add six indexed matches.
`python3 scripts/scan_ui.py --verify` checks 10,021 matches, 417 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 802 partial lints, 30 untracked and zero exact.

- `python3 scripts/check-box-clone.py` compares method and function forms of clone_from.
- `python3 scripts/check-await-mut.py` compares both parameter positions and a block mutating both.

Custom dereferences, general alias analysis and arbitrary async bodies remain incomplete.

### Standard library reexports

PRs #1556 and #1557 cover two previously untracked lints.
`python3 scripts/clippy_catalog.py --check` records 802 partial, 30 untracked and zero exact.
`python3 scripts/scan_ui.py --verify` checks 10,015 matches, 423 misses and zero extras, incorrect levels or failed inputs.

- `python3 scripts/check-std-instead-of-core.py` checks six core replacements.
- `python3 scripts/check-std-instead-of-alloc.py` checks six alloc replacements.

Grouped imports, general MSRV checks and other reexports remain open.

### Indexing and borrowed Option signatures

PRs #1552 and #1553 cover two previously untracked lints.
`python3 scripts/clippy_catalog.py --check` records 800 partial, 32 untracked and zero exact.
`python3 scripts/scan_ui.py --verify` checks 10,015 matches, 423 misses and zero extras, incorrect levels or failed inputs.

- `python3 scripts/check-get-unwrap.py` checks five indexing edits. Other containers and complex receivers remain open.
- `python3 scripts/check-ref-option.py` checks three parameter and return edits. Multiple affected types and closures remain open.

### Inline modules and ignored unit patterns

PRs #1548 and #1549 cover two previously untracked lints.
`python3 scripts/clippy_catalog.py --check` records 798 partial, 34 untracked and zero exact.
`python3 scripts/scan_ui.py --verify` checks 10,015 matches, 423 misses and zero extras, incorrect levels or failed inputs.

- `python3 scripts/check-inline-modules.py` checks three module spans and suppressions. File move help and general conditional modules remain open.
- `python3 scripts/check-ignored-unit-patterns.py` checks three wildcard edits. Other patterns and implicit references remain open.

### Array borrows and lazy fallbacks

PRs #1544 and #1545 add two indexed matches.
`python3 scripts/scan_ui.py --verify` checks 10,015 matches, 423 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 796 partial lints, 36 untracked and zero exact.

- `python3 scripts/check-array-borrow.py` compares both const insertions.
- `python3 scripts/check-lazy-option.py` checks that fallback calls remain lazy.

General const evaluation, complex fallback blocks and generated expressions remain incomplete.

### Guard assignments and implicit hashers

PRs #1540 and #1541 add eleven indexed matches.
`python3 scripts/scan_ui.py --verify` checks 10,013 matches, 425 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 796 partial lints, 36 untracked and zero exact.

- `python3 scripts/check-guard-assignment.py` compares both operands of plain and compound assignments.
- `python3 scripts/check-impl-hasher.py` compares standard map, tuple and set implementations.

Other control flow, custom guards, generated implementations and general constructor inference remain incomplete.

### Panic arguments and length APIs

PRs #1536 and #1537 add four indexed matches.
`python3 scripts/scan_ui.py --verify` checks 10,002 matches, 436 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 796 partial lints, 36 untracked and zero exact.

- `python3 scripts/check-panic-argument.py` compares written panic invocation spans.
- `python3 scripts/check-length-api.py` checks local supertraits and aliases.

Other argument forms, generic aliases and cross-file resolution remain incomplete.

### Conditional attributes and opaque constructors

PRs #1532 and #1533 add four indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,998 matches, 440 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 796 partial lints, 36 untracked and zero exact.

- `python3 scripts/check-unit-cfg.py` checks position and activation of must-use payloads.
- `python3 scripts/check-opaque-new.py` checks associated and positional arguments in return bounds.

Other cfg predicates, imported type aliases and general opaque type resolution remain incomplete.

### Nested divergence and eager indexing

PRs #1528 and #1529 add seven indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,994 matches, 444 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 796 partial lints, 36 untracked and zero exact.

- `python3 scripts/check-nested-divergence.py` checks five divergent branches.
- `python3 scripts/check-map-index.py` checks both standard maps and placeholder edits.

The five manual let-else placeholder edits remain missing. Other indexing and arbitrary control flow remain incomplete.

### Identifier scripts and zero capacity

PRs #1524 and #1525 add two indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,987 matches, 451 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 796 partial lints, 36 untracked and zero exact.

- `python3 scripts/check-script-idents.py` checks repeated Cyrillic and Katakana identifiers.
- `python3 scripts/check-capacity-zero.py` checks eight standard constructors and custom factories.

Whippy deliberately skips the pinned Clippy suggestion for a custom factory returning a vector because the factory has no `new` method. The nine upstream capacity examples were checked separately outside the index. Custom script lists, cross-file deduplication, expansions and comment-bearing edits remain outside this coverage.

### Single-use functions and redundant semicolons

PRs #1520 and #1521 add seven indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,985 matches, 453 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 794 partial lints, 38 untracked and zero exact.

- `python3 scripts/check-single-call-fn.py` checks resolved function path uses.
- `python3 scripts/check-unnecessary-semicolon.py` checks unit statements and attribute guards.

General method dispatch, use-site notes and pre-2024 temporary lifetime analysis remain outside the verified coverage.

### Ancestor imports and extended remainders

PRs #1516 and #1517 add twelve indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,978 matches, 460 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 792 partial lints, 40 untracked and zero exact.

- `python3 scripts/check-ancestor-globs.py` checks ancestor import edits.
- `python3 scripts/check-wide-remainder.py` checks f16 and f128 remainder operations.

General reexports, grouped imports and extended floating constant evaluation remain outside the verified coverage.

### Negated predicates and borrowed iteration

PRs #1512 and #1513 add five indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,966 matches, 472 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 792 partial lints, 40 untracked and zero exact.

- `python3 scripts/check-negated-pair.py` checks Option and custom predicate edits.
- `python3 scripts/check-local-borrowed-iter.py` checks borrow adjustments and iterator equivalence.

General Boolean minimization, expanded receivers and alternate reborrow policies remain outside the verified coverage.

### Unit assignments and chained intervals

PRs #1508 and #1509 add four indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,961 matches, 477 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 792 partial lints, 40 untracked and zero exact.

- `python3 scripts/check-unit-discard.py` checks assignment prefix removals.
- `python3 scripts/check-interval-chain.py` checks adjacent interval replacements.

General binding rewrites, custom operators and expanded conditions remain outside the verified coverage.

### Range maps and repeated trait bounds

PRs #1504 and #1505 add sixteen indexed matches. The unused range parameter in `ui/suspicious_map.rs` now fulfills its expectation, leaving 564 coverage gaps.
`python3 scripts/scan_ui.py --verify` checks 9,957 matches, 481 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 792 partial lints, 40 untracked and zero exact.

- `python3 scripts/check-dynamic-range-map.py` checks dynamic upper bounds and multipart review edits.
- `python3 scripts/check-cross-list-bounds.py` checks inline bounds and repeated supertraits.

General closure capture analysis, eager edits and complex projections remain outside the verified coverage.

### Const suggestions for extern functions and constructors

PRs #1500 and #1501 add eleven indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,941 matches, 497 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 792 partial lints, 40 untracked and zero exact.

- `python3 scripts/check-const-abi.py` checks ABI version thresholds and insertion points.
- `python3 scripts/check-const-record.py` checks generic bounds and literal record fields.

General const evaluation, complex bounds and arbitrary calls remain outside the verified coverage.

### Discarded unions and nested breaks

PRs #1496 and #1497 add two indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,930 matches, 508 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 792 partial lints, 40 untracked and zero exact.

- `python3 scripts/check-discard-union.py` checks primitive fields and effectful calls.
- `python3 scripts/check-break-value.py` checks local and outer break targets.

General destructor analysis and arbitrary control flow remain outside the verified coverage.

### Intermediate collections and borrowed temporaries

PRs #1492 and #1493 add eleven indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,928 matches, 510 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 792 partial lints, 40 untracked and zero exact.

- `python3 scripts/check-collect-push.py` checks collection edits in both profiles.
- `python3 scripts/check-borrowed-temporary.py` checks temporary conversion deletions.

Successive push_front calls reverse insertion order. Native suggestions preserve that behavior. The Clippy profile reproduces the pinned source-order suggestion for review.
Nonadjacent mutations and general clone dataflow remain outside the verified coverage.

### Forwarded format and vector inputs

PRs #1488 and #1489 add seven indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,917 matches, 521 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 792 partial lints, 40 untracked and zero exact.

- `python3 scripts/check-forward-format.py` checks format calls in expression and block tails.
- `python3 scripts/check-forward-vec.py` checks array edits across repeated uses.

Arbitrary wrappers and procedural macro expansion remain outside the verified coverage.

### Field products and integer cast initializers

PRs #1484 and #1485 add fifteen indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,910 matches, 528 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 792 partial lints, 40 untracked and zero exact.

- `python3 scripts/check-product-receiver.py` checks field product repairs.
- `python3 scripts/check-cast-initializers.py` checks single and multipart cast edits.

Arbitrary nested receivers and pointer casts remain outside the verified coverage.

### String assignments and async parameters

PRs #1480 and #1481 add sixteen indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,895 matches, 543 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 792 partial lints, 40 untracked and zero exact.

- `python3 scripts/check-str-clone-into.py` checks str assignments and clone_into edits.
- `python3 scripts/check-async-debug-mut.py` checks debug-only parameters and mut removal.

General alias analysis and arbitrary async bodies remain outside the verified coverage.

### Generic error sizes and decimal macro arguments

PRs #1476 and #1477 add seven indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,879 matches, 559 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 792 partial lints, 40 untracked and zero exact.

- `python3 scripts/check-generic-result-error.py` checks the default threshold on partially known types.
- `python3 scripts/check-macro-precision.py` checks rounded decimal suggestions.

Replay also recorded one additional unanswered query, bringing reported gaps to 565.
Custom thresholds and arbitrary macro expansions remain outside the verified coverage.

### Guard lifetimes and unordered layouts

PRs #1472 and #1473 add ten indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,872 matches, 566 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 792 partial lints, 40 untracked and zero exact.

- `python3 scripts/check-significant-drop-tightening.py` checks early drops and merged statements.
- `python3 scripts/check-transmute-undefined-repr.py` checks directional layout diagnostics.

Other guard types and generic layout comparisons remain outside the verified coverage.

### Hash collection inputs and Debug fields

PRs #1468 and #1469 add seven indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,862 matches, 576 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 790 partial lints, 42 untracked and zero exact.

- `python3 scripts/check-implicit-hasher.py` checks exported parameters and multipart suggestions.
- `python3 scripts/check-missing-fields-in-debug.py` checks manual Debug builders.

Generated code and trait implementations for hash collections remain outside the verified coverage.

### Temporary lock guards and empty enums

PRs #1464 and #1465 add fifteen indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,855 matches, 583 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 788 partial lints, 44 untracked and zero exact.

- `python3 scripts/check-significant-drop-in-scrutinee.py` checks independent lock guards and multipart suggestions.
- `python3 scripts/check-uninhabited-references.py` checks return types and dereferences.

Generated references and custom guard types remain outside the verified coverage.

### Any coercions and mixed reads and writes

PRs #1460 and #1461 add nine indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,840 matches, 598 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 786 partial lints, 46 untracked and zero exact.

- `python3 scripts/check-coerce-container-to-any.py` checks dereference edits and mutability.
- `python3 scripts/check-mixed-read-write-in-expression.py` checks sibling reads and local identity.

Generated code and general control flow remain outside the verified coverage.

### Raw constructors and Option mapping

PRs #1456 and #1457 add five indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,831 matches, 607 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 784 partial lints, 48 untracked and zero exact.

- `python3 scripts/check-same-length-and-capacity.py` checks repeated values and custom constructors.
- `python3 scripts/check-single-option-map.py` checks Option arguments and forwarding closures.

Generated code and arbitrary expression equivalence remain outside the verified coverage.

### Debug formatting and file reads

PRs #1452 and #1453 add five indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,826 matches, 612 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 782 partial lints, 50 untracked and zero exact.

- `python3 scripts/check-use-debug.py` checks placeholder spans and formatting contexts.
- `python3 scripts/check-verbose-file-reads.py` checks direct reads and unrelated receivers.

Generated invocations, computed templates and indirect file expressions remain outside the verified coverage.

### Option mapping, empty joins and rooted paths

PRs #1447, #1448 and #1449 add five indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,821 matches, 617 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 780 partial lints, 52 untracked and zero exact.

- `python3 scripts/check-flat-map-option.py`
- `python3 scripts/check-unnecessary-join.py`
- `python3 scripts/check-path-buf-push-overwrite.py`

`python3 scripts/check-grouped-join.py` checks one and two parenthesis layers. The pinned suggestion drops closing parentheses. Whippy retains the diagnostic range and restores the closing parentheses in the replacement.

Generated calls, unresolved callback types and platform-specific path behavior remain incomplete.

### Byte counts, formatted strings and ref patterns

PRs #1440, #1441 and #1442 add nine indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,816 matches, 622 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 777 partial lints, 55 untracked and zero exact.

- `python3 scripts/check-byte-count.py` checks byte slices, comparisons and replacement text.
- `python3 scripts/check-format-collect.py` checks formatting macros and collection types.
- `python3 scripts/check-ref-patterns.py` checks binding spans and derived code.

All three lints remain partial. The controls exclude wrapper macros and generated bindings. Complex closure patterns remain incomplete.

### Iterator methods and Self returns

PRs #1435 and #1436 add six indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,807 matches, 631 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 774 partial lints, 58 untracked and zero exact.

- `python3 scripts/check-iter-return.py` checks inherent and trait iterator signatures.
- `python3 scripts/check-self-use.py` checks public methods, traits and must_use attributes.

Both lints remain partial. Generated methods, indirect exports and aliases remain unchecked.

### Potentially infinite iterators and pointer alignment

PRs #1431 and #1432 add eleven indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,801 matches, 637 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 772 partial lints, 60 untracked and zero exact.

- `python3 scripts/check-maybe-iter.py` checks bounded and unbounded iterator chains.
- `python3 scripts/check-cast-align.py` checks alignment messages and unaligned operations.

Both lints remain partial. Generated code, custom iterator bodies and cfg-dependent aliases remain unchecked. The pointer rule can miss qualified or lowercase type aliases.

### PathBuf initialization and fallible conversions

PRs #1427 and #1428 add eight indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,790 matches, 648 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 770 partial lints, 62 untracked and zero exact.

- `python3 scripts/check-path-push.py` checks typed bindings, reassignments and suggested edits.
- `python3 scripts/check-fallible-from.py` checks trait and panic identity and multiple failing calls.

Both lints remain partial. Generated statements, arbitrary macro wrappers and secondary notes remain unchecked.

### Large Copy arguments and wildcard error arms

PRs #1423 and #1424 add twelve indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,782 matches, 656 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 768 partial lints, 64 untracked and zero exact.

- `python3 scripts/check-large-value.py` checks the size boundary, Copy and signature exclusions.
- `python3 scripts/check-wild-error.py` checks panic identity, binding use and shadowing.

Both lints remain partial. General expansions, indirect exports and configured size limits remain unchecked.

### Associated constants and NonNull macro arguments

PRs #1419 and #1420 add eight indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,770 matches, 668 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 766 partial lints, 66 untracked and zero exact.

- `python3 scripts/check-cell-aliases.py` checks union fields and active enum variants.
- `python3 scripts/check-nonnull-identity.py` checks local identity macros and whole-block edits.

The replay recorded one additional unanswered query in the batch containing the constant declarations. Its exact source is unconfirmed. Both lints remain partial. General expansions, arbitrary transformations and full constant evaluation remain unchecked.

### Boxed returns and shared reference patterns

PRs #1415 and #1416 add ten indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,762 matches, 676 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 766 partial lints, 66 untracked and zero exact.

- `python3 scripts/check-box-returns.py` checks layout, visibility and return type edits.
- `python3 scripts/check-ref-binding.py` checks multipart edits, macros and shadowing.

Both lints remain partial. General expansions, indirect exports and configured size limits remain unchecked.

### Range loops and conditional assignments

PRs #1411 and #1412 add nine indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,752 matches, 686 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 764 partial lints, 68 untracked and zero exact.

- `python3 scripts/check-range-items.py` checks multipart edits on constant, static and tuple-field arrays.
- `python3 scripts/check-let-sequence.py` checks effects, macros, mutability and shadowing.

Both lints remain partial. General expansions and custom types remain unchecked.

### Integer logarithms and explicit Clone implementations

PRs #1407 and #1408 add ten indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,743 matches, 695 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 763 partial lints, 69 untracked and zero exact.

- `python3 scripts/check-manual-ilog2.py` checks integer widths and replacements. Run `python3 scripts/check-ilog2-msrv.py` and `python3 scripts/check-ilog2-macros.py` for version and macro behavior.
- `python3 scripts/check-expl-impl-clone-on-copy.py` checks trait bounds. `python3 scripts/check-copy-scopes.py` checks aliases and declaration and implementation levels.

Both lints remain partial. Generated operations, complex expansions and cross-file type declarations remain unchecked.

### Slice bindings and safety comments

PRs #1403 and #1404 add 19 indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,733 matches, 705 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 761 partial lints, 71 untracked and zero exact.

- `python3 scripts/check-index-refutable-slice.py` compares multipart replacements. `python3 scripts/check-slice-limit.py` changes and restores the configured limit.
- `python3 scripts/check-unnecessary-safety-comment.py` checks items, statements and tail expressions.

Both lints remain partial. General constant evaluation and arbitrary macro expansions remain unchecked.

### Floating comparisons and pointer formatting

PRs #1399 and #1400 add 13 indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,714 matches, 724 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 759 partial lints, 73 untracked and zero exact.

- `python3 scripts/check-float-cmp.py` checks float equality, excluded constants and scalar replacement applicability.
- `python3 scripts/check-pointer-format.py` checks pointer specifiers and derived versus manual Debug.

Both lints remain partial. General constant evaluation, custom formatting and arbitrary macro expansions remain unchecked.

### Trait method conflicts and singleton iterators

PRs #1395 and #1396 add 12 indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,701 matches, 737 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 757 partial lints, 75 untracked and zero exact.

- `python3 scripts/check-same-name-method.py` checks trait defaults, declaration order and repeated locations.
- `python3 scripts/check-single-iterators.py` checks array and Option receivers, constrained uses and replacement applicability.

Both lints remain partial. Secondary notes, general argument unification and arbitrary macro expansions remain unchecked.

### Borrowed iterator APIs

PRs #1391 and #1392 add 12 indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,689 matches, 749 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 755 partial lints, 77 untracked and zero exact.

- `python3 scripts/check-borrowed-iter.py` checks shared and mutable methods, iterator returns and visibility edits.
- `python3 scripts/check-inherent-iter.py` checks trait identity, aliases, slice dereferencing and adding a missing method.

Both lints remain partial. Generated implementations and methods account for two indexed misses. Suggestions remain unchecked.

### Record patterns and visible fields

PRs #1386, #1387 and #1388 add 12 indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,677 matches, 761 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 753 partial lints, 79 untracked and zero exact.

- `python3 scripts/check-bound-record.py` checks exhaustive record bindings.
- `python3 scripts/check-accessible-record.py` checks field order, hidden fields and assignment.
- `PYTHONPATH=scripts python3 -m unittest test_ui_scan` checks isolated helper imports.

Generated patterns and unresolved external definitions remain incomplete.

### Direct and forwarded environment lookups

PRs #1381 and #1382 cover five original option_env cases with exact primary spans and messages.
`python3 scripts/scan_ui.py --verify` checks 9,665 matches, 773 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 751 partial lints, 81 untracked and zero exact.

- `python3 scripts/check-env-direct.py` checks direct calls at warning and error levels.
- `python3 scripts/check-env-wrapper.py` compares expressions forwarded or discarded by a declarative macro.

Four indexed procedural macro cases remain missed. The replay reports one additional unexpanded record and one additional unanswered record in their batch. Whippy does not execute procedural macros.

### Explicit allocators and indexed addition

PRs #1377 and #1378 add four default-enabled matches.
`python3 scripts/scan_ui.py --verify` checks 9,665 matches, 773 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 751 partial lints, 81 untracked and zero exact.

- `python3 scripts/check-allocator-pairs.py` checks default and matching allocators with payload suggestions.
- `python3 scripts/check-index-sums.py` checks integer vector additions and rejects overlapping and overloaded cases.

Configured layout limits, dynamic index expressions and general operator implementations remain incomplete.

### Underscore names and record patterns

PRs #1372, #1373 and #1374 add 23 indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,661 matches, 777 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 751 partial lints, 81 untracked and zero exact.

- `python3 scripts/check-underscore-items.py` checks local item uses and exclusions.
- `python3 scripts/check-quiet-binding.py` compares unused and subsequently read bindings.
- `python3 scripts/check-rest-fields.py` checks removal of redundant rest tokens.

Generated expressions, general effect analysis and external record definitions remain incomplete.

### Arc pointers, character bindings and unit constructors

PRs #1366, #1367 and #1368 add three indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,638 matches, 800 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 748 partial lints, 84 untracked and zero exact.

- `python3 scripts/check-arc-pointer.py` checks const and mutable raw pointer casts.
- `python3 scripts/check-char-binding.py` compares both orders of a character comparison.
- `python3 scripts/check-qualified-unit.py` checks two-part edits for bracketed default calls.

General auto trait resolution, complex character predicates and generated constructors remain incomplete.

### Equivalent replacements and local bindings

PRs #1360, #1361 and #1362 add five indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,635 matches, 803 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 748 partial lints, 84 untracked and zero exact.

- `python3 scripts/check-literal-replace.py` checks character, raw string and escaped literal equality.
- `python3 scripts/check-ascii-alias.py` compares ASCII checks through an immutable alias.
- `python3 scripts/check-local-map.py` checks local closures passed to map before count.

Macro expansions, indirect aliases and complex control flow remain incomplete.

### Integer comparisons, eager fallbacks and null pointers

PRs #1354, #1355 and #1356 add eleven indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,630 matches, 808 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 748 partial lints, 84 untracked and zero exact.

- `python3 scripts/check-cast-order.py` checks negated integer comparisons and float exclusions.
- `python3 scripts/check-nested-fallback.py` compares eager calls in blocks and additions.
- `python3 scripts/check-null-casts.py` checks standard null pointer casts and method calls.

Macro expansions, general constant evaluation and overloaded order comparisons remain incomplete.

### Default expression checks

PRs #1348, #1349 and #1350 add eight indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,619 matches, 819 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 748 partial lints, 84 untracked and zero exact.

- `python3 scripts/check-match-guards.py` checks simple guards, bound variants and early returns.
- `python3 scripts/check-owned-operands.py` compares standard conversion and char dereference edits.
- `python3 scripts/check-projected-swaps.py` checks temporary preservation and disjoint field swaps.

Generated expressions, general borrow analysis and complex guards remain incomplete.

### Standard types and shared references

PRs #1342, #1343 and #1344 add 14 indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,611 matches, 827 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 748 partial lints, 84 untracked and zero exact.

- `python3 scripts/check-rc-mutex.py` compares private fields and parameters with exported API exclusions.
- `python3 scripts/check-visible-error.py` checks declaration names and trait resolution for visible types and aliases.
- `python3 scripts/check-string-refs.py` checks dereferences for str, String and Cow across the Rust 1.82 boundary.

Generated types, nondefault API configuration and mutable string receivers remain incomplete.

### Iterator chains and literal methods

PRs #1336, #1337 and #1338 add 14 indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,597 matches, 841 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 745 partial lints, 87 untracked and zero exact.

- `python3 scripts/check-filter-next.py` compares find_map suggestions across the Rust 1.30 boundary.
- `python3 scripts/check-literal-any.py` checks escaped character patterns, binding identity and the Rust 1.42 boundary.
- `python3 scripts/check-whole-rounding.py` checks exact receiver spelling for three rounding methods.

Generated expressions and general fix applicability remain incomplete.

### Imports, borrowed Options and destructors

PRs #1330, #1331 and #1332 add seven indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,583 matches, 855 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 742 partial lints, 90 untracked and zero exact.

- `python3 scripts/check-grouped-unsafe.py` checks separate warnings at the same import span.
- `python3 scripts/check-borrowed-none.py` compares predicate edits and excludes unrelated comparisons.
- `python3 scripts/check-empty-drop.py` checks deletion ranges and custom trait exclusions.

Generated imports and impls, qualified None paths and complex predicate edits remain incomplete.

### Public visibility

PRs #1324, #1325 and #1326 add 14 indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,576 matches, 862 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 741 partial lints, 91 untracked and zero exact.

- `python3 scripts/check-field-visibility.py` compares the first differing field and empty visibility spans.
- `python3 scripts/check-exhaustive-items.py` checks non_exhaustive suggestions and removing and restoring reexports.
- `python3 scripts/check-public-inline.py` compares exported methods and checks a procedural macro target offline.

The stable live comparison omits the nightly default-field declaration. The indexed replay checks the original fixture.

### Standard receiver types

PRs #1318, #1319 and #1320 add eight indexed matches using existing type queries.
`python3 scripts/scan_ui.py --verify` checks 9,562 matches, 876 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 737 partial lints, 95 untracked and zero exact.

- `python3 scripts/check-file-predicates.py` compares direct and chained negation spans.
- `python3 scripts/check-option-clones.py` checks MachineApplicable edits including borrowed receivers.
- `python3 scripts/check-discarded-ok.py` checks MaybeIncorrect edits and semicolon statements.

Live comparisons cover written Result calls. The indexed replay retains two macro misses for unused_result_ok.

### Literal conversions and public parameter suggestions

PRs #1312, #1313 and #1314 add 15 indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,554 matches, 884 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 734 partial lints, 98 untracked and zero exact.

- `python3 scripts/check-literal-xor.py` compares numeric spelling and MaybeIncorrect edits.
- `python3 scripts/check-byte-literals.py` checks MachineApplicable edits and the 32-byte boundary.
- `python3 scripts/check-impl-params.py` checks HasPlaceholders insertion points and public visibility.

Live edit comparisons cover direct cases. The full replay retains five misses for two local macro diagnostics, include_str and two nested generic bindings.

### Try expressions, union layouts and wildcard lets

PRs #1306, #1307 and #1308 add ten indexed matches.
`python3 scripts/scan_ui.py --verify` checks 9,539 matches, 899 misses and zero extras, incorrect levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 731 partial lints, 101 untracked and zero exact.

- `python3 scripts/check-question-marks.py` compares overlapping try expressions.
- `python3 scripts/check-union-repr.py` checks representations and zero-sized fields.
- `python3 scripts/check-untyped-lets.py` checks inferred types and opaque returns.

The indexed replay uses the original fixtures. Separate live stable-driver comparisons omitted nightly transparent unions and an unavailable auxiliary procedural macro, preserving compared line numbers.

### Panic and assertion macros

PRs #1300, #1301 and #1302 add 14 indexed matches.
`python3 scripts/scan_ui.py --verify` checks the recorded replay with
9,529 matches, 909 misses and zero extras, wrong levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 728 partial lints,
104 untracked and zero exact.

- `python3 scripts/check-panic-macros.py` compares direct, qualified and aliased calls.
- `python3 scripts/check-assert-messages.py` checks assertion arity and supplied messages.
- `python3 scripts/check-result-panics.py` checks one diagnostic per Result function.

### Byte orders, float loops, elapsed time and forgotten values

PRs #1293, #1294, #1295 and #1296 add 22 indexed matches.
`python3 scripts/scan_ui.py --verify` checks the recorded replay with
9,515 matches, 923 misses and zero extras, wrong levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 724 partial lints,
108 untracked and zero exact.

- `python3 scripts/check-extended-endian.py` compares 12 extended float conversions.
- `python3 scripts/check-endian-alternatives.py` checks independent suggestions as restrictions change.
- `python3 scripts/check-float-loops.py` requires floating operands on both sides.
- `python3 scripts/check-instant-elapsed.py` verifies machine edits and precedence.
- `python3 scripts/check-forgotten-values.py` distinguishes destructors from drop fields.

The 18 remaining byte-order fixture misses involve procedural macro spans.

### Trait methods, comparison chains and full drains

PRs #1285, #1286 and #1287 add 20 indexed matches.
`python3 scripts/scan_ui.py --verify` checks the recorded replay with
9,493 matches, 945 misses and zero extras, wrong levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 721 partial lints,
111 untracked and zero exact.

- `python3 scripts/check-default-methods.py` compares overlapping diagnostics and scoped Rust versions.
- `python3 scripts/check-ordered-chains.py` checks fixed and transposed comparisons.
- `python3 scripts/check-full-drains.py` checks full ranges and receiver ownership.

### Iterator bindings and string conversions

PRs #1279, #1280 and #1281 add 22 indexed matches.
`python3 scripts/scan_ui.py --verify` with the release binaries reproduces
9,473 matches, 965 misses and zero extras, wrong levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 718 partial lints,
114 untracked and zero exact.

- `python3 scripts/check-peek-bindings.py` checks local transfer and peeking boundaries.
- `python3 scripts/check-empty-iterators.py` checks array and Option methods and concrete type constraints.
- `python3 scripts/check-string-converters.py` covers string slice methods and mapper input types.

### Fallible functions and Result assertions

PRs #1273, #1274 and #1275 add 25 indexed matches.
`python3 scripts/scan_ui.py --verify` with the release binaries reproduces
9,451 matches, 987 misses and zero extras, wrong levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 715 partial lints,
117 untracked and zero exact.

- `python3 scripts/check-fallible-unwrap.py` checks matching function return types and body boundaries.
- `python3 scripts/check-result-assertions.py` covers statement, tail and match contexts.
- `python3 scripts/check-return-errors.py` covers conversions, Poll wrappers and existing returns. The stable driver copy skips procedural macro sections and the unstable try block while preserving line numbers. Whippy scans the unchanged fixture. Lines 91, 99 and 120 remain gaps.

### Explicit dereferences, directory creation and decimal masks

PRs #1267, #1268 and #1269 add 25 indexed matches.
`python3 scripts/scan_ui.py --verify` with the release binaries reproduces
9,426 matches, 1,012 misses and zero extras, wrong levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 712 partial lints,
120 untracked and zero exact.

- `python3 scripts/check-recursive-dir.py` verifies ordered insertions for bare imports.
- `python3 scripts/check-decimal-masks.py` checks default thresholds, grouping and suffixes.
- `python3 scripts/check-deref-methods.py` covers written calls and macro arguments. The live driver comparison removes the external procedural macro import and calls while preserving line numbers. Whippy scans the untouched fixture.

### Cloned items, NonZero conversions and redundant clones

PRs #1261, #1262 and #1263 add 29 indexed matches.
`python3 scripts/scan_ui.py --verify` with the release binaries reproduces
9,401 matches, 1,037 misses and zero extras, wrong levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 709 partial lints,
123 untracked and zero exact.

- `python3 scripts/check-copy-items.py` checks Copy payloads and separate Rust 1.35 and 1.36 thresholds.
- `python3 scripts/check-nonzero-conversions.py` distinguishes unsigned divisor edits from standalone conversions requiring review.
- `python3 scripts/check-owned-clones.py` covers owned strings and paths. General control flow and field moves remain open.

### Single-use collections and borrowed Option branches

PRs #1256 and #1257 add 16 indexed matches.
`python3 scripts/scan_ui.py --verify` with the release binaries reproduces
9,372 matches, 1,066 misses and zero extras, wrong levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 706 partial lints,
126 untracked and zero exact.

- `python3 scripts/check-local-collect.py` checks two-part replacements for four adjacent consumers. Nonadjacent uses and general control flow remain open.
- `python3 scripts/check-borrow-option.py` checks shared and mutable receiver adjustments. General captures and lazy fallback closures remain open.

### Generic argument positions and empty strings

PRs #1252 and #1253 add 19 indexed matches.
`python3 scripts/scan_ui.py --verify` with the release binaries reproduces
9,356 matches, 1,082 misses and zero extras, wrong levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 706 partial lints,
126 untracked and zero exact.

- `python3 scripts/check-param-order.py` checks individual argument positions, lifetimes and declaration identity. Qualified targets and const generics remain open.
- `python3 scripts/check-empty-string.py` checks standard String results and complete replacements. Aliases and macro expansion remain open.

### Reference casts and named float constants

PRs #1248 and #1249 add 18 indexed matches.
`python3 scripts/scan_ui.py --verify` with the release binaries reproduces
9,337 matches, 1,101 misses and zero extras, wrong levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 704 partial lints,
128 untracked and zero exact.

- `python3 scripts/check-pointer-values.py` compares shared and mutable references, inferred pointees and the Rust 1.76 threshold. The fixes use std paths. Check no_std projects separately.
- `python3 scripts/check-float-constants.py` compares scalar equality and inequality suggestions. Assertions, arrays and computed constants remain open.

### Full-range borrows, record updates and signed conversions

PRs #1245, #1246 and #1247 add 28 indexed matches.
`python3 scripts/scan_ui.py --verify` with the release binaries reproduces
9,319 matches, 1,119 misses and zero extras, wrong levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 703 partial lints,
129 untracked and zero exact.

- `python3 scripts/check-deref-slices.py` compares reference depth and mutable reborrows. Custom dereference targets remain open.
- `python3 scripts/check-record-rebuild.py` checks owned locals and borrow guards. Temporary sources and desugared ranges remain open.
- `python3 scripts/check-conversion-bounds.py` compares signed bounds and the Rust 1.34 threshold. Macro operands remain open.

### Unsigned powers, newline splitting, mutexes and shadowing

PRs #1236 through #1239 add 52 indexed matches.
`python3 scripts/scan_ui.py --verify` with the release binaries reproduces
9,291 matches, 1,147 misses and zero extras, wrong levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 701 partial lints,
131 untracked and zero exact.

- `python3 scripts/check-power-two.py` compares unsigned checks, casts and the Rust 1.32 const boundary.
- `python3 scripts/check-trim-split.py` compares LF and CRLF replacements on three receiver types.
- `python3 scripts/check-mutex-payload.py` compares constructors and multipart edits. Reassignment at UI line 59 remains open.
- `python3 scripts/check-shadow-binding.py` compares three classes of local rebinding. General patterns, nested scopes and expansion remain incomplete.

### Concrete annotations, set inserts and equality derives

PRs #1231 through #1233 add 44 indexed matches. Run
`python3 scripts/scan_ui.py --verify` with release binaries to reproduce
9,239 matches, 1,199 misses and zero extras, wrong levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 694 partial lints,
138 untracked and zero exact.

- `python3 scripts/check-concrete-annotations.py` checks full let statements.
  Generic inference, projections and expansions remain incomplete.
- `python3 scripts/check-set-insert.py` checks both method spans with no edits.
  Complex mutations and binding changes need deeper analysis.
- `python3 scripts/check-derive-eq.py` compares token edits and guards
  non-exhaustive fields and variants. The projection at UI line 192 remains open.

### Floating-point expressions, slices and raw addresses

PRs #1222 through #1225 add 36 indexed matches. Run
`python3 scripts/scan_ui.py --verify` with release binaries to reproduce
9,195 matches, 1,243 misses and zero extras, wrong levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` records 691 partial lints,
141 untracked and zero exact.

- `python3 scripts/check-float-abs.py` and `python3 scripts/check-float-angle.py`
  compare primitive float fixes. Clippy also reports integer absolute values
  and an overloaded multiplication that Whippy deliberately skips.
- `python3 scripts/check-slice-index.py` checks ordered spans and fixes.
  Unguarded indexing and general control flow remain incomplete.
- `python3 scripts/check-raw-fields.py` checks counts for raw addresses.
  Adjusted projections and union fields remain incomplete.

### Result branches

PR #1219 adds three indexed Result sites. With release binaries,
`python3 scripts/scan_ui.py --verify` records 9,159 matches, 1,279 misses
and zero extras, wrong levels or failed inputs. The earlier 9,156 sites
are retained. `python3 scripts/check-option-matches.py` compares six
fixes including served edits and reversals. Result support covers simple
Ok arithmetic and ignored errors. Captures and reference adjustments
remain incomplete.

### Aliases, literals and branches

PRs #1212 through #1215 added 13 indexed matches. Reproduce with
`python3 scripts/scan_ui.py --verify` using the release binaries.
The replay retained 9,143 earlier sites and reached 9,156 matches,
1,282 misses and zero extras, wrong levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` still counts 690 partial
lints, 142 untracked and zero exact.

- `python3 scripts/check-result-aliases.py` checks resolved aliases
  and explicit Ok arguments. General closure inference remains open.
- `python3 scripts/check-path-literals.py` compares escaped literal fixes
  for Path::join. General generic argument inference remains open.
- `python3 scripts/check-option-matches.py` checks simple Some and None
  arms and selected Ok and Err arms.
- `python3 scripts/check-diverging-else.py` checks panic branches, complete
  exits and single-statement suggestions. Macro expansion, typed divergence
  and complex edits remain incomplete.

### Collection keys and conditional process waits

PRs #1207, #1208 and #1209 retain all 9,135 prior matches. Run
`python3 scripts/scan_ui.py --verify` with release binaries to reproduce
9,143 matches, 1,295 misses and zero extras, wrong levels or failed inputs.
These are indexed sites. Neither rule has complete semantic coverage.

`python3 scripts/check-key-fields.py` covers direct fields of local structs
including standard atomic aliases. Nested wrappers remain incomplete.
`python3 scripts/check-child-branches.py` covers partial waits, returned
children and transfers. Complex control flow remains incomplete.
`python3 scripts/check-system_calls.py` checks that discarded IO calls
remain eligible while the worker resolves possible child results.
`cargo check --locked --workspace --tests` checks exhaustive evidence
fixtures including arithmetic.

### Write-only collections and array length matches

PRs #1201 and #1202 preserve all 9,120 previous matches. Run
`python3 scripts/scan_ui.py --verify` with release binaries to reproduce
9,135 matches, 1,303 misses and zero extras, wrong levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` verifies 690 partial lints,
142 untracked and zero exact.

`python3 scripts/check-write-only.py` compares nine standard collection
families and served read edits. Seven indexed collection cases remain.
Macros in the binding's active scope can suppress a finding.
`python3 scripts/check-array-matches.py` compares direct and block-wrapped
length suggestions including MaybeIncorrect applicability. Two macro
cases remain for match_single_binding.

### Lint groups and volatile enums

PRs #1195, #1196 and #1197 preserve all 9,117 previous indexed matches.
Run `python3 scripts/scan_ui.py --verify` with release binaries to reproduce
9,120 matches, 1,318 misses and zero extras, wrong levels or failed inputs.

`python3 scripts/check-cloned-selector.py` checks style versus perf.
`python3 scripts/check-default-selectors.py` compares default and all
with an explicit override and a nursery control. The aggregate selectors
now work in either direction, including declarations listing only all.

`python3 scripts/check-volatile-enums.py` checks three enum accesses and
served representation edits. The worker excludes generic definitions
even when instantiated with concrete types. The three remaining indexed
volatile cases involve a transparent wrapper, a wide pointer and String.

### Volatile access and collection defaults

PRs #1190 and #1191 preserve all 9,109 previous indexed matches.
Run `python3 scripts/scan_ui.py --verify` with release binaries to reproduce
9,117 matches, 1,321 misses and zero extras, wrong levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` verifies 689 partial lints,
143 untracked and zero exact.

`python3 scripts/check-volatile-composites.py` compares eight accesses and
served edits against clean scans. Coverage is limited to concrete repr(C)
records with multiple integer fields. Six indexed sites remain.
`python3 scripts/check-needless-collect.py` checks 14 consumers and six
level settings.

### Iterator filters and lifetime declarations

PRs #1184 and #1185 recovered five lifetime declarations, ten Option filters
and twelve Result filters. Run `python3 scripts/scan_ui.py --verify` with
release binaries to reproduce 9,109 matches, 1,329 misses and zero extras,
wrong levels or failed inputs. All 9,082 previous matches survived.
`python3 scripts/clippy_catalog.py --check` verifies 688 partial lints,
144 untracked and zero exact.

`python3 scripts/check-filter-lifetime.py` compares spans, messages,
levels, suggestions and served edit reversals against independent controls.
The flatten suggestions carry HasPlaceholders. General closure bodies and
macro expansions remain unchecked.

### Integer annotations and const functions

PRs #1180 and #1181 recover 12 integer cast sites and five const function
sites. The release replay preserved all 9,065 previous matches.
Run `python3 scripts/scan_ui.py --verify` to reproduce 9,082 matches,
1,356 misses and zero extras, wrong levels or failed inputs.
`python3 scripts/clippy_catalog.py --check` verifies 685 partial driver
lints, 147 untracked and zero exact.

`python3 scripts/check-cast-const-edits.py` compares five cast and six
const suggestions with pinned Clippy, then applies and reverses edits.
Whippy deliberately suppresses the driver's suggestion to annotate
300 as u8. Pointer-sized targets must fit even on 16-bit targets.
General initializers and complex generic bounds remain gaps, including
a const-eligible empty function with a Copy bound.

### Direct iterator arguments and Option branches

PRs #1176 and #1177 recover four direct collect arguments and three
Option branches. Run `python3 scripts/scan_ui.py --verify` with release
binaries to verify 9,065 matches, 1,373 misses and zero extras, wrong
levels or failed inputs. All preceding matches survived.

`python3 scripts/check-collect-option-edits.py` compares complete spans,
messages, levels, replacements and served edit reversal. Removing a
collect suffix is machine-applicable. The map_or rewrites need review.
General captures, Result, match, reference adjustments and indirect
collection uses remain outside these controls.

`python3 scripts/clippy_catalog.py --check` verifies 683 partially
covered driver lints, 149 untracked and zero exact.

### Underscore fields and nested exits

PRs #1172 and #1173 recover six field accesses and one nested return.
Run `python3 scripts/scan_ui.py --verify` with release binaries to
verify 9,058 matches, 1,380 misses and zero extras, wrong levels or
failed inputs. All preceding matches survived.

`python3 scripts/check-fields-and-exits.py` compares whole projection
and else ranges, levels, messages and served edits against clean runs.
Clippy suggests three edits for the nested exits. Whippy emits the
diagnostics only. Generated field uses, typed divergence and nested
branches still need separate controls.

The tuple evidence change also exposed incomplete test doubles.
`cargo test --locked --release -p whippy-arithmetic-rules -p whippy-resolved-rules --lib`
passed all 534 tests after the repair.

### Tuple conversions, impl blocks and test cfg

PRs #1165 through #1167 recovered 15 repeated inherent impls and 13
tuple and array conversions. Run `python3 scripts/scan_ui.py --verify`
with release binaries to verify 9,051 matches, 1,387 misses and zero
extras, wrong levels or failed inputs. All preceding matches survived.

The test partition fixture reports two sites without test cfg and five
with it. The replay approximates explicit test cfg using a test target.
Only this file changed target among the 943 ordinary indexed inputs.
The conversion worker distinguishes direct Copy projections from
single-use destructured bindings, which can move non-Copy values.
Cross-file impl identity, compound cfg and generated expressions remain
outside this comparison.

### Midpoint edits and literal format arguments

PRs #1160 and #1161 cover written primitive midpoint arithmetic and
format arguments in ordinary strings. The pinned driver emitted 13
midpoint suggestions and 13 formatting warnings with 16 primary spans.
The comparison checks ordered spans and grouped edits. The first full
replay gained 26 sites for 9,023 matches and 1,415 misses with no losses,
extras, wrong levels or failed inputs. Run `python3 scripts/scan_ui.py --verify`
to compare the saved observations with release binaries.

The midpoint rewrite retains comments between operands where Clippy
may remove them. Nested format fields, malformed formats and exact MIR
visibility remain partial. Both lints default to allow.

### Written method diagnostics

PRs #1155, #1156 and #1157 implement literal raw-pointer offsets,
case-sensitive file-extension comparisons, and direct Iterator
for_each suggestions. The original controls match pinned Clippy
diagnostics, suggestion groups and served reversals. The indexed
replay recovered 12 pointer offsets, seven extension comparisons
and 15 iterator sites for 8,997 matches and 1,441 misses. It retained
all prior matches with zero extras, wrong levels or failed inputs.
Generated code stays outside these written-source deliveries.

### Written floating-point arithmetic and integer division

PR #1150, Qew `047823oba`, matches primitive float arithmetic,
including reference operands, compound assignments and supported
unary negation. PR #1151, Qew `047823wan`, matches written primitive
integer division and remainder including assignments. The original
pinned controls matched full spans, messages, levels and served
reversals in both profiles. The ordinary indexed replay added 17
float sites and 11 written integer sites for 8,963 matches and 1,475
misses, with zero extras, wrong levels or failed inputs. The indexed
integer macro expansion remains unmatched.

### Inline bounds and mutable reference chains

PR #1146, Qew `047807025`, matches the written function inline-bound
diagnostics and machine edits. PR #1147, Qew `047808bg2`, matches
written mutable borrow and type-reference chains and preserves the
pinned review applicability. Both original controls pass with pinned
Clippy locations, edits, levels and served reversal. The ordinary
indexed replay recovered 14 inline-bound sites and 11 mutable-chain
sites for 8,929 matches and 1,509 misses, with zero extras, wrong
levels or failed inputs. Inferred reborrows and macro-generated syntax
remain outside these deliveries.

### Nested-if edits, integer identity edits and fixture repair

PRs #1140, #1141 and #1143 track the two edit paths and the dormant
question fixtures. The checksum-verified memchr 2.8.4 library comparison
matched all 152 diagnostics and all 152 edit parts in each feature mode.
The original nested-if and integer-product controls also passed their
pinned comparisons and served reversals. The full ordinary indexed replay
retained all 8,904 matches and 1,534 misses, with no extras or wrong
levels. It reports two additional unanswered evidence gaps.

### Explicit IntoIterator in for loops

PR #1142, Qew `0477y1ue2`, proves the required receiver adjustment for
written standard `IntoIterator` calls. The worker's usual lookup misses
reference impls for block-local types because the reference lookup key
drops the referent definition. The block declaration query exposes
those same impls. The worker uses that evidence when the nominal type,
standard trait, active impl and receiver adaptation all resolve. It
skips competing methods, ambiguous cases and macro receivers.
`python3 scripts/check-explicit-into-iter-loop.py` matched the pinned
spans and edits, and the served edit and reversal matched clean scans.
The full ordinary replay recovered all six written scoped sites for
8,935 matches and 1,503 misses with zero extras, wrong levels or failed
inputs. The indexed macro receiver remains unmatched.

### Scoped field visibility and Copy iterators

PR #1133 joins #1134. The original controls
`python3 scripts/check-field-scoped-visibility-modifiers.py` and
`python3 scripts/check-copy-iterator.py` matched pinned primary spans,
levels and served reversals. The ordinary indexed replay through
`scripts/scan_ui.py` added four matches for 8,904 matches and 1,534 misses,
with zero extras, wrong levels or failed inputs. The pinned Nagz report
verification passed.

### Dormant tuple items

PR #1135, Qew `0477tt2g4`, matched the original rustc controls for a dormant tuple
struct and private method, including builtin derives, an inline method,
cfg activation and served reversal. The checksum-verified memchr 2.8.4
comparison now matches 152 diagnostics in both feature modes,
with zero missing or extra diagnostics. Nine edit parts still differ.
Requiring a resolved cfg-disabled reference preserved all 8,904 indexed
Clippy matches and kept every non-indexed diagnostic count unchanged.
The default gate passed. Qew `0477xvc3g` and `0477xvj8u` track the
remaining memchr edits for `collapsible_if` and `identity_op`.

PR #1127 joins #1128. `python3 scripts/check-empty-enums.py` matched
exact pinned spans and levels for written empty enums. `python3
scripts/check-manual-assert-eq.py` matched the runtime-method assertion
spans and paired edits. Both verified served reversals. The ordinary
indexed replay via `scripts/scan_ui.py` recovered three sites for 8,900
matches and 1,538 misses, with zero extras, wrong levels or failed inputs.
The pinned Nagz report still verifies.

PR #1130, Qew `0477vk2d7`, restores the builtin type question to the
mode-reply fixture. The focused controls and all 147 Python unit tests
passed with `python3 -m unittest discover -s scripts`. The default gate
passed on the integrated branch.

### Documentation fixes, borrowed trait impl lifetimes and Cargo feature selection

The Qew union of PRs #1122, #1123 and #1124 passed the default gate.
`python3 scripts/check-trait-impl-lifetime.py` matched the pinned Clippy
primary spans and paired deletions, including served edits and reversals.
`python3 scripts/check-doc-lazy-continuations.py` verified 16 original
indentation edits with allow, deny and incremental controls.

The checksum-verified memchr 2.8.4 library comparison matched 150
diagnostics and 143 edit parts in each feature mode, with zero extra
diagnostics or edits. The oracle used
`cargo clippy --lib --offline --locked --message-format=json` and Whippy
used `--compat=clippy --message-format=json`, adding
`--no-default-features` to both commands for the second mode. Two
dead-code diagnostics and nine edit parts remain unmatched. Qew
`0477tt2g4` tracks the dead-code cases.

The ordinary indexed replay via `scripts/scan_ui.py` preserved all
8,897 matched sites and 1,541 misses, with zero extras, wrong levels or
failed inputs. The only recorded change was four fewer unchecked
expectations. The pinned Nagz report verification also passed.

### Memchr defaults and resolved Box conversions

PR #1116 combines #1117 and #1118. The checksum-verified memchr 2.8.4
default library comparison went from 94 matches, 58 misses and one extra
to 149 matches, three misses and zero extras. Both copies used the same
offline manifest with unused optional dependencies and test dependencies
removed. The oracle used `cargo clippy --lib --offline --locked
--message-format=json`. Whippy used `--compat=clippy --message-format=json`.
The Clippy artifact identifies normal mode with alloc, default and std.

Consecutive list continuation checks recovered all 55 missing diagnostics.
Effective enum Default MSRV removed the one extra diagnostic. Two dead code
diagnostics, one borrowed trait implementation lifetime diagnostic, and
152 suggested edit parts remain unmatched. Direct `--no-default-features`
support is tracked in Qew `0477qn40z`. The borrowed trait implementation
lifetime issue is Qew `0477swe28`.

The separate NonNull control verifies standard aliases and excludes
same-spelled custom functions on either side. Run
`python3 scripts/check-nonnull-unchecked-on-box-ptr.py`,
`python3 scripts/check-doc-lazy-continuations.py`, and
`python3 scripts/check-derivable-enum-msrv.py` for the original controls.

### Semver integration-test comparison

Qew `0477pon73` and `0477pon4f` track inner cfg diagnostics on loaded test
modules and typed manual assertion comparisons. The original controls are
`scripts/check-inner-test-cfg.py` and `scripts/check-manual-assert-eq.py`.
The mode-qualified comparison on the checksum-verified semver 1.0.28
integration tests matched all three default findings and all six pedantic
findings, including six exact edit parts. The oracle command was
`cargo clippy --tests --offline --locked --message-format=json`.
Add `-- -Wclippy::pedantic` for the pedantic run and pass `-Wclippy::pedantic`
directly to Whippy. Both copies used the same offline manifest with the
unavailable benchmark dependency omitted.
The inspected copy produced no compilation artifacts.
The ordinary indexed replay recovered six assertion sites and retained
all 8,891 previous matches with zero extras or wrong levels. The remaining
assertion cases are visible in the pinned replay report.

### Semver library comparison

PR #1105 combines #1106 and #1107. The independent default and pedantic
comparisons on semver 1.0.28 library mode each went from five extra Whippy
diagnostics to zero. The comparison used a checksum-verified registry
archive and removed the offline-unavailable benchmark dependency from both
copies. The fixes honor the effective MSRV for manual_div_ceil, recognize
Cargo's bare docsrs cfg, and skip local items when selecting the first
unreachable statement. The original driver controls are
`scripts/check-div-ceil-package-msrv.py`, `scripts/check-cargo-docsrs.py`,
and `scripts/check-unreachable-after-item.py`.

### Standard iteration and Option branches

PR #1102 combines #1103 and #1104. The ordinary replay adds the 13
hash-iteration sites, 14 Option-branch sites and 15 scoped explicit
iteration sites, plus three occurrences in separate fixtures. The
explicit-iteration rule honors the Rust 1.47
minimum for arrays longer than 32 elements. Custom IntoIterator
projections and generated receivers remain open.

### Formatting, returned closures and arrayvec edits

PR #1094 combines #1095, #1096 and #1097. The ordinary Clippy replay
matches 31 additional sites. These include all 15 scoped format_push_string
sites, two separate no_std format sites, and all 14 scoped return_and_then
sites. The three return_and_then break values remain open.

The arrayvec library comparison matches all 17 primary diagnostics and
three exact edits. The test comparison matches all 18 primary diagnostics
and four exact edits. Both have zero extra edits. The while-let edit is
verified for direct sized owned locals and mutable self, including a
label and explicit reuse after the loop.

Run `python3 scripts/check-format-push-string.py`,
`python3 scripts/check-return-and-then.py`, and
`python3 scripts/check-while-iterator-edit.py` for driver and served
controls. Run `python3 scripts/check-replay.py` for the independent
arrayvec and itoa checks. The exact worker protocol test
`python3 scripts/check-mode-cache.py` includes written type queries and
retains both per-mode and shared cache checks.

### Pointer formatting and c_void return types

PR #1082 joins #1083. Both pinned drivers and Whippy agree on the
scoped full primary spans. The ordinary Clippy replay retained every
prior match with no indexed extras, wrong levels or failed inputs.

Standard pointer placeholders now request
typed evidence for references to function items. A separate check resolves
return type paths to standard c_void in free functions, foreign declarations
and bare function pointer signatures.

Run `python3 scripts/check-function-item-references.py` and
`python3 scripts/check-c-void-returns.py` to compare full primary spans,
lint levels and served reversals. Generic Pointer bounds, transmute,
unresolved aliases, generated signatures and fixes remain gaps.

### Function item casts and borrowed iteration

PR #1077 joins #1078. The ordinary Clippy replay recovered four indexed
iterator starts and retained all prior matches. It reached 8,815 matches
and 1,623 misses with zero indexed extras, wrong levels or failed inputs.

The builtin cast warning distinguishes
resolved function items from pointers and records the complete primary
span. Borrowed iteration uses the standard trait identity and adjusted
receiver type for Rc and Arc slices, Path and PathBuf.

Run `python3 scripts/check-function-item-casts.py` and
`python3 scripts/check-implicit-iter.py` for driver controls and served
edit reversals. Generated forms, other implicit receivers and fixes
remain gaps.

### Compiler iteration and formatting diagnostics

PR #1073 joins #1074. Both compiler drivers and Whippy match the three
diagnostics in the shared Rust 2018 control. The ordinary Clippy replay
retained every prior match without indexed extras, level differences or
failed inputs.

The iteration checks use resolved core
IntoIterator and one implicit borrow. The format check distinguishes
positional value references from explicit names and uses crate lint levels.

Run `python3 scripts/check-edition-iter.py` and
`python3 scripts/check-positional-names.py` for both pinned drivers,
lint levels, negative controls and served edit reversals. Nested dereference
chains, generated calls, numeric format counts, repeated named-operand
references and fixes remain gaps.

### Marked formatting wrappers and live boxed places

PR #1070 joins #1069. The ordinary replay recovered all seven scoped
starts and retained every previous match. It recorded 8,811 matches and
1,627 misses with zero indexed extras, severity differences or failed inputs.

The worker compares the original source of
the forwarded template before resolving a named formatting capture. The
boxed-place scan stops at the nearest binding while keeping the following
bare-use guard. Generated arguments, full move analysis and fixes remain
unchecked.

Run `python3 scripts/check-marked-format-specs-controls.py` and
`python3 scripts/check-replace-box-fields.py` for exact driver controls,
lint levels and served reversals.

### Zero-repeat vectors and wrapped boolean guards

PR #1064 combines #1065. The ordinary replay recovered eight pinned
starts and retained every prior match. It reached 8,804 matches and
1,634 misses with zero indexed extras, severity differences or failed
inputs. Run `python3 scripts/check-zero-repeat-side-effects.py` and
`python3 scripts/check-wrapped-bool.py` for original driver controls
and served reversals.

Run `python3 scripts/check-nagz-wrapped-bool.py PATH_TO_NAGZ` separately.
The pinned nagz binary recognizes the three original wrapped guards and rejects
the zero-repeat vector lint name.

### Never-returning calls and matching unchecked siblings

PR #1060 combines #1061. The ordinary replay recovered six pinned starts
and kept every previous match. It reached 8,796 matches and 1,642 misses
with zero indexed extras, severity differences or failed inputs.

Use `python3 scripts/check-never-calls.py` and
`python3 scripts/check-unchecked-sibling.py` for the original driver and served controls.
The worker distinguishes function pointers from closures and checks local
same-impl sibling signatures before reporting an unchecked method.

### Inferred cast targets and standard as_ptr casts

PR #1056 combines #1057. The ordinary replay matched all eight intended
Clippy starts, retained every previous match, and reached 8,790 matches
and 1,648 misses. It recorded zero indexed extras, severity differences
and failed inputs. The separate live multi-file control also exercises
`special_module_name` against both pinned drivers.

Run `python3 scripts/check-inferred-cast-controls.py` and
`python3 scripts/check-as-ptr-cast-mut.py` after the release build. The typed
rule covers standard String, Vec and slice calls and requires inherent method
identity and a const pointer result. Generated casts, custom and other
receivers, general target shapes and fixes remain outside the deliveries.

### Macro divisors, discarded child handles and reserved module names

PR #1051 combines #1052 and #1053. The ordinary Clippy replay recovered
`ui/manual_div_ceil.rs:62:13` and `ui/zombie_processes_fixable.rs:13:5`.
It retained all prior indexed sites, reaching 8,782 matches and 1,656 misses
with zero indexed extras, wrong levels or failed inputs. The final binary
recovered both sites again in a separate replay.

Run `python3 scripts/check-macro-divisor.py`,
`python3 scripts/check-discarded-child.py` and
`python3 scripts/check-special-module.py` for the original controls.
The reserved-module rule uses crate lint levels and excludes active path
overrides. Other macro shapes, general child flow, generated module
declarations and fixes remain gaps.

Use only the main Whippy checkout's `target` directory with four Cargo jobs.
Code-only lanes use separate jj workspaces, which are removed once their work
is reachable. Keep replay output only as long as needed for verification.

### Typed operator references

PR #1048 added written right shared borrow checks for addition, multiplication
and bitwise and, using standard trait and Copy evidence with the recursive
implementation guard. The ordinary replay reached 8,780 matches and 1,658
misses with zero indexed extras, wrong levels or failed files.
Run `python3 scripts/check-typed-op-ref.py` for original driver and served
controls. Comparisons and macro-produced operands remain unchecked.

### Explicit closure error layouts

PR #1045 recovered the explicit closure at `ui/result_large_err.rs:148:25`.
It retained all previous indexed matches for a total of 8,777 matched and
1,661 missing, with zero indexed extras, level differences or failed files.
Run `python3 scripts/check-closure-err.py` for the original stable controls.
Inferred return types, generic layouts, expansions and fixes remain unchecked.

### Dynamic format counts, shared divisors and strings

PR #1041 combines #1042 and #1044. The ordinary Clippy replay retained
all previous matches and recorded 8,776 matches and 1,662 misses
with zero indexed extras, severity differences or failed files. Run
`python3 scripts/scan_ui.py --verify` for the indexed comparison.

The focused commands are `python3 scripts/check-format-counts.py`,
`python3 scripts/check-div-ref.py` and `python3 scripts/check-empty-const.py`.
They cover written dynamic format counts, a single shared unsigned divisor
reference, and immutable local strings. Macro expansion and fixes remain
outside the scope of these changes.

### Getter, documentation, macro and compiler warnings

The ordinary replay kept every prior indexed match and reached 8,764 of 10,438.
It recorded 1,674 misses with zero indexed extras, severity differences or failed files.
Run `python3 scripts/scan_ui.py --verify` to reproduce the primary start and level comparison.

Run `python3 scripts/compare-live.py` for 39 built-in and 10 tool diagnostics
against the pinned Clippy driver. Standalone rustc matched 38 built-ins with
the documented expectation difference.

PR #1032 combines #1033 through #1036 and #1037. The focused reports cover
one explicit standard dereference, raw and escaped documentation fragments,
written macro parentheses, standard Drop bounds and objects, and primitive NaN
comparisons. Conditional documentation and broader macro expansion remain gaps.

### Array fills, byte lengths, callbacks and declarations

PR #1016 combines #1017 through #1021, #1023 and #1025. The
[ordinary replay](docs/clippy-scan.md) retained 8,732 indexed matches and added 20.
Of 10,438 indexed occurrences, 8,752 matched and 1,686 remained missing.
No indexed extras, level mismatches or failed files were observed.
Run `python3 scripts/scan_ui.py --verify` with release binaries to compare starts
and levels. This does not check end positions, suggestions or general expansion.

Run `python3 scripts/compare-live.py` for 36 built-in diagnostics and 10 tool
diagnostics from the pinned Clippy driver. The independent rustc run omits one
Clippy-specific expectation. See [live controls](docs/measurements.md#live-compiler-controls).

Run `python3 scripts/check-replay.py` with matches 0.1.10 cached for the
offline test oracle. Five itoa and 17 arrayvec library sites matched. The
arrayvec test run matched 18 sites including a test-only array fill. Four
suggested edits remain missing in that run.

Reproduce the written controls with release binaries.

- `python3 scripts/check-fill-array.py`
- `python3 scripts/check-bytes-len.py`
- `python3 scripts/check-result-ident.py`
- `python3 scripts/check-push-const.py`
- `python3 scripts/check-extern-abi.py`
- `python3 scripts/check-where-assoc.py`

Clippy checks the concrete String receiver even if a trait supplies `bytes()`.
Whippy reports that case without a replacement. A macro-generated leading
where clause remains outside the associated type check.

### Iterator callbacks, chunk sizes and built-in warnings

PR #1004 combines #1003 and #1005 through #1009. The
[ordinary replay](docs/clippy-scan.md) retained 8,710 matches and added 22.
Of 10,438 indexed occurrences, 8,732 matched and 1,706 remained missing.
No indexed extras, severity differences or failed files were observed.
Run `python3 scripts/scan_ui.py --verify` with release binaries to repeat it.
These counts cover starts and levels. They exclude end spans and fixes.

The [rustc catalog](docs/rustc-catalog.md) now includes partial coverage of
`double_negations` and `async_fn_in_trait`. The latter checks explicit public
inline module paths. Re-exports and external module reachability remain open.

Reproduce the original controls with release binaries.

- `python3 scripts/check-slice-vec.py`
- `python3 scripts/check-inspect-map.py`
- `python3 scripts/check-map-ident.py`
- `python3 scripts/check-chunk-const.py`
- `python3 scripts/check-negpair.py`
- `python3 scripts/check-asynctrait.py`

### Drains, clones, mutable borrows, must-use attributes and pointer casts

PR #989 combines #988, #990, #992, #993, #994 and #995.
The [ordinary replay](docs/clippy-scan.md) retained 8,666 starts and added 44.
Of 10,438 indexed occurrences, 8,710 matched and 1,728 remained missing.
There were no indexed extras, severity differences or failed files.
Run `python3 scripts/scan_ui.py --verify` with the release binaries to repeat
the comparison. This checks starting positions and levels. End positions,
suggestions and expansion coverage need separate verification.

Reproduce the original controls with release binaries.

- `python3 scripts/check-clear-with-drain.py`
- `python3 scripts/check-clone-on-ref-ptr.py`
- `python3 scripts/check-mut-param.py`
- `python3 scripts/check-must-flow.py`
- `python3 scripts/check-ptr-constness.py`

### Boolean chains, formatting, slices, clones and casts

The [ordinary replay](docs/clippy-scan.md) retained 8,624 starts and added 42.
Of 10,438 indexed occurrences, 8,666 matched and 1,772 remained missing.
No indexed extras, level mismatches or failed files were observed.
These counts cover starts and levels. End spans, fixes and expansions need separate checks.

Reproduce the original controls with release binaries.

- `python3 scripts/check-obfuscated-bool-then.py`
- `python3 scripts/check-boolean-receiver.py`
- `python3 scripts/check-manual-option-as-slice.py`
- `python3 scripts/check-fn-to-numeric-cast-any.py`
- `python3 scripts/check-redundant-iter-cloned-reads.py`
- `python3 scripts/check-format-tag.py`

### Function casts, identity maps and arithmetic

The [ordinary replay](docs/clippy-scan.md) retained 8,592 starts and added 32.
Of 10,438 indexed occurrences, 8,624 matched and 1,814 remained missing.
No indexed extras, level mismatches or failed files were observed. This checks
diagnostic starts and levels. End spans, fixes and expansions need separate checks.

Reproduce the original controls with release binaries.

- `python3 scripts/check-fn-to-numeric-casts.py`
- `python3 scripts/check-map-identity-structs.py`
- `python3 scripts/check-manual-abs-diff.py`
- `python3 scripts/check-manual-saturating-128.py`
- `python3 scripts/check-map-err-identity.py`

### Async I/O, temporary borrows, constants and assignments

Qew joined #957, #958, #959 and #960 into #954. The [ordinary replay](docs/clippy-scan.md)
retained all 8,569 previous starts and added 23. Of 10,438 indexed occurrences,
8,592 matched and 1,846 remained missing. There were no indexed extras,
level mismatches or failed files. This comparison covers starts and levels.
Suggestions, fixes and expansion behavior still need separate checks.

Reproduce the focused comparisons with the release binaries.

- `python3 scripts/check-async-io-amount.py`
- `python3 scripts/check-needless-borrows-for-generic-args-temporary.py`
- `python3 scripts/check-cell-projection-const.py`
- `python3 scripts/check-assign-standard.py`
- `python3 scripts/check-string-add-pair.py`

### Unsafe blocks, tail loops, clone assignments and formatted unwraps

Qew joined PRs #948, #949 and #950 into #946. The [ordinary replay](docs/clippy-scan.md)
retained 8,538 matches and added 31. Of 10,438 indexed occurrences,
8,569 matched and 1,869 remain missing. There were no indexed extras,
wrong levels or failed files. The replay compares starts and levels.
It does not establish fix equivalence or full macro coverage.

With release binaries, run these checks in addition to the existing
implicit return and checked unwrap controls.

- `python3 scripts/check-multiple-unsafe-ops-per-block.py`
- `python3 scripts/check-implicit-return-loop-returns.py`
- `python3 scripts/check-assigning-clones.py`
- `python3 scripts/check-fmt-panicking-unwrap.py`

The [plan](docs/plan.md) links the individual issues and Qew items.

### Trait bounds and implicit returns (PRs #939 and #942)

Qew joined #942 into #939. The [ordinary replay](docs/clippy-scan.md)
retained 8,514 prior matches and added eight duplicate bounds and 16
implicit returns. Of 10,438 indexed occurrences, 8,538 matched and
1,900 remain missing. No indexed extras, level mismatches or failed
files were observed. Untracked diagnostics and gaps remain.

Run `python3 scripts/check-trait-duplication-in-bounds.py` and
`python3 scripts/check-implicit-return.py` with the release binaries
to check both profiles, edits and reversals. Callable trait signatures,
outer async block diagnostics and fixes remain unchecked.

### Combined verification for PRs #932 through #935

Qew joined all four branches on #932. Both profiles matched the pinned
driver for all four rules. Run the following controls with the release
CLI and worker to check edits and reversals.

- `python3 scripts/check-rc-buffer.py` checks the slice repair.
- `python3 scripts/check-unchecked-time-subtraction.py` checks underflow,
  including two diagnostics at each chained expression.
- `python3 scripts/check-needless-pass-by-ref-mut.py` checks independent
  writes through a scalar reference and a Vec reference.
- `python3 scripts/check-redundant-pub-crate.py` removes and restores a
  re-export that changes a nested module's visibility.

The [ordinary replay](docs/clippy-scan.md) retained all 8,448 earlier
matches and added 66. Of 10,438 indexed occurrences, 8,514 matched
and 1,924 remain missing. No indexed extras, wrong levels or failed
inputs were observed. Untracked diagnostics and coverage gaps remain.
See the [plan](docs/plan.md) for Qew IDs and the [coverage table](docs/lint-status.md)
for exclusions.

### Local reads and eager fallbacks (PRs #927 and #928)

Qew joined #921 (`0476knkfw`) and #922 (`0476kufdd`) on #927.
The targeted replay matched ten underscore reads and 16 eager calls.
The [ordinary replay](docs/clippy-scan.md) retained 8,422 matches and
added 26, leaving 1,990 misses. Both profiles agreed with Rust 1.100
on the original controls, repairs and reversals.
Run `python3 scripts/check-used-underscore-binding.py` and
`python3 scripts/check-or-fun-call.py` for the original controls.
Generated reads, field names, general const evaluation, Entry APIs and
fixes remain outside these checks.

### Trailing commas (#920, PR #924, Qew `0476kkh1z`)

The combined [ordinary replay](docs/clippy-scan.md) for #923 and #924
retained 8,374 earlier matches and added 48. Run
`python3 scripts/scan_ui.py --verify` to reproduce 8,422 matches,
2,016 misses and no extras, wrong levels or failed inputs.

`python3 scripts/check-unnecessary-trailing-comma.py` compares seven
original sites, six after repair and seven after reversal. The check
covers resolved standard println calls. Other format macros, aliases
and fixes remain outside this delivery.

### Mutable calls in debug assertions (#914, PR #923, Qew `0476ive2j`)

Run `python3 scripts/check-debug-assert-with-mut-call.py` for 12 original
findings, 11 after repair and 12 on reversal at warn and deny in both
profiles. An unresolved receiver has its own coverage gap. Run
`cargo test --locked -p whippy-worker debug_assert_mutation` for the
eight prelude calls before a local macro declaration. Later invocations
of the local macro must stay quiet. The fallback resolves direct calls
and local receivers at the invocation offset. It cannot recover arbitrary
expansions or infer every receiver type. In the shadowing fixture both
profiles match Clippy's eight starts and retain an unresolved gap for
the outer closure call.

The combined replay includes all 28 pinned debug assertion starts.

### Implicit reference patterns (#913, PR #919)

The [ordinary replay](docs/clippy-scan.md) gained all 29 scoped pattern
starts and retained 8,345 previous matches. Run
`python3 scripts/scan_ui.py --verify` with the release pair to check
8,374 matches and 2,064 misses. There were no extras, wrong levels or
failed inputs. The remaining pattern misses are the for-loop at line 71
and local macro sites at lines 124 and 145 of `syntax.rs`.
`python3 scripts/check-pattern-type-mismatch.py` checks nine findings,
the eight after repair, reversal and unanswered evidence in both profiles.

### Four lint changes (#915–#918)

The [ordinary replay](docs/clippy-scan.md) retained all 8,319 previous
matches and added 26 across 943 sources. It left 2,093 unmatched sites,
with no extras, wrong levels or failed inputs. Reproduce with
`python3 scripts/scan_ui.py --verify` against the pinned suite and release
pair. The default `sh scripts/gate.sh` checked the saved results.
This comparison checks starts and levels. It does not establish fix parity.

The [plan](docs/plan.md) links the four issues. Inherent async checks
apply only in compatibility modes. Shared reads of mutable Vec parameters
and fallible identity conversions need resolved evidence. For operation
groupings, keep the nested product controls when changing prefix handling.

### Syn daemon and fresh-process checks (#806)

The [three paired Syn runs](docs/syn-edits.md) used the release pair
at `671e50ac`. The independent report check verified all 18 reports
against clean output and found no inspected build artifacts. The daemon
extracted facts on zero visits for an unchanged scan and on one visit
per edit or reversal. Each fresh process extracted facts on 80 visits
after a disk-cache seed. The edit preserved the diagnostics, so check
the counters as well as report equality. Shared-host timings do not
establish a latency target.

### Eight additional opt-in rules (#899–#906)

The eight PRs landed in #899 at `99934a65a337`. A fresh public clone
passed `sh scripts/gate.sh`. See [the plan](docs/plan.md)
for the per-PR controls and Qew IDs. The generated Clippy catalog has
638 partial and 194 untracked lint names. No lint is marked exact.

Run `python3 scripts/check-import-and-method-edits.py "$NAGZ"`.
With the release pair, both references and their Whippy profiles
reported eight selected diagnostics for relative imports, zero after
editing and eight on reversal. With a crate-qualified glob, Clippy
reported eight and nagz seven. Both dropped to zero and returned to
their original counts. Both pinned tools also diagnose a nonempty
inherent async method in an independent control. For #907 (`0476g8z5y`),
run `python3 scripts/check-unused-async-trait-impl.py --nagz "$NAGZ"`.
The compatibility profiles cover written inherent methods with no arguments
beyond an optional receiver, a primitive non-unit return type and a tail
expression. The native rule still checks only trait implementations.

The revised release pair passed `python3 scripts/check-enum-glob-use.py`
after changing a root import to an explicit variant. The nested module
still uses its glob.
Keep `ui/unnecessary_safety_comment.rs` line 120 quiet in the full
replay. The comment above the destructuring assignment covers its
unsafe value. The corrected `python3 scripts/scan_ui.py` replay kept all
8,287 matches from #801 and added 32, including all 25 required sites.
The 8,319 matches left 2,119 misses and no extra diagnostics, failed
inputs or wrong levels. A fresh clone of the public ledger at `9e73b226`
confirmed passing observations and main-branch completions for all 52
items across #801 and #899. Their issue and PR mirrors were verified.

### Combined lint verification (#801)

The 44-PR union landed at `767d2104779d`. A fresh public clone passed
`sh scripts/gate.sh`. Run
`python3 scripts/check-opt-in-edits.py "$NAGZ"` with the pinned binary.
The six selected diagnostics matched Clippy and nagz in native and both
compatibility profiles, disappeared after edits and returned after reversal.
These controls compare counts, primary starts and levels. They do not
establish full coverage of suggestions or semantic behavior.

At that revision `python3 scripts/clippy_catalog.py --check` verified
630 partially covered Clippy names and 202 untracked names. All 44 PR checklists passed before merge.

The release pair built at `c5ee2cad` passed
`python3 scripts/check-projection-boundaries.py` and
`python3 scripts/check-manual-ok-err.py`. The printed comparisons missed
at `91308f43` now pass `python3 scripts/check-printed-empty.py` and
`python3 scripts/check-lengths.py`. Keep the printed control separate from
the UI replay because pruning expansion can hide the macro identity.

The release replay (`python3 scripts/scan_ui.py --write`) retained all
8,050 baseline matches and added 237, including all 211 required starts.
It also retained all 8,277 matches from the rejected replay, recovered
the three missing `manual_ok_err` sites and removed all ten extras.
Across 943 sources, 2,151 occurrences remained unmatched. There were no
wrong levels, failed inputs or extra diagnostics. This was the
baseline for #899. The scan compares primary starts and severity only.

### Test name suggestions (#382)

Run `python3 scripts/check-test-prefix.py`. The pinned driver and Whippy
agree on six review-only renames and four invalid suffixes without edits.
The normal target stays quiet. Written references can overestimate
collisions because the rule does not resolve bindings.
The repair in #793 passed integration in #792 together with #820, #842
and #844. The fresh public clone passed `sh scripts/gate.sh` at 6d77accf.
The same tracked files passed `sh scripts/gate.sh --full` in the build
workspace with 847 Rust tests and 128 Python tests. Fixture builds shared
one target directory and used separate debug profiles for config changes.

### Strict workspace checks (#791)

Run `cargo clippy --locked --workspace --all-targets -- -D warnings`.
The CLI, resolved rules and worker passed 423 tests with
`cargo test --locked --release -p whippy-resolved-rules -p whippy-worker -p whippy --tests`.
The combined gate passed on #792.

### Parallel delivery workflow

Work in parallel on independent tasks with Luna-only agents in isolated jj workspaces. Open one PR per agent with its Qew item, issue and checklist. The lead alone builds and runs checks in the default workspace, using one target directory and four Cargo jobs. Clean up each workspace promptly once its PR is reachable.

When a gate exceeds 60 seconds, run `qew pr union --dry-run LEAD OTHER...`, then `qew pr union LEAD OTHER...` for compatible PRs. Verify the combined head once before merge, preserving change IDs and per-item evidence.

### Generic borrow lookup (#463)

The syntax rule now rejects ineligible calls before file lookup.
Keep the counter test and `python3 scripts/check-argument_borrows.py`
together when changing the filter. The [Syn samples](docs/measurements.md#generic-borrow-lookup)
show considerable timing noise. No workspace speedup has been established.

### Shared selected replay (#365)

Run `python3 scripts/compare-ui.py --both` to verify and prepare the
selected inputs once for three scans. The [timings](docs/measurements.md#shared-selected-ui-preparation)
include staging. The nine comparisons in #160 still leave ordinary misses
and independent driver gaps. Keep those separate from the selected score.

### Written matches (#357)

`python3 scripts/check-written-matches-pattern.py` checks 11 warning
starts, levels and messages in both profiles. A raw pointer to Option
warns on the None pattern. A nested let chain suppresses the warning.
All three edits reverse cleanly. Span ends and fixes remain unverified.

### Policy settings (#290)

`python3 scripts/check-policy_settings.py` compares 11 configuration
states in each profile, including individual removals and reversals for
renames, fields, invalid types across await and nesting depth. All four
malformed values fail setup with `clippy_config_parse`. This finishes
the selected comparisons in #273 through #292.

### Recursive equality (#282)

`python3 scripts/check-recursive_calls.py` matches the pinned warning
for direct comparisons with either `rhs` or `other`. Both profiles stay
quiet on pointer equality and match clean reports on reversal. The rule
still needs resolved trait and operand identity for general cases.

### Imported Hash (#280)

`python3 scripts/check-trait_contracts.py` matches the pinned warning for
qualified and grouped Hash with both borrowed views. Removing the byte
borrow or switching to a local trait clears the warning. All six served
reversals match clean reports. Keep the rule partial for aliases and
cross-module resolution.

### Ledger review at 53f1cc7e

After #776, Qew and GitHub agree on 22 open items, including five epics.
The 87-item review completed 57, closed seven as covered, dropped prebuilt
macro execution and narrowed 13 deliveries. The fixed list in #160 ends
with nine deliveries. It does not establish general Clippy parity.

At the review, the ordinary replay had 8,040 matches and 2,398 misses. On 68cd2da90b0e,
`python3 scripts/compare-project.py` matched 205 target starts and ten
edit parts with 128 missing. Cold and warm reports agreed. The edit gate
passed. The #291 comparison is corrected below.

Run `python3 scripts/check-query-reuse.py` for #293 and #782. The
five-file fixture reuses 39 answers when idle. Preserve the separate
normal and test counts in `python3 scripts/check-database.py` (#294).
The old aggregate counted only the test graph. See the
[shard measurements](docs/measurements.md#incremental-evidence-checks).
Build only in the default workspace with four jobs and one target directory.

- Qew `0473vwc81` matches all 14 targeted squared-power sites. The
  pinned original controls and served reversal preserve two simultaneous
  warnings, quiet custom methods, and hypotenuse precedence. The full
  ordinary replay reaches 6,921 exact locations with only those 14
  additions. The selected diagnostic reports are unchanged. [PR #548](https://github.com/foundlings/whippy/pull/548)
  merged as `673a80fc028c`, passed the same-tree public fresh-clone gate,
  and Qew `0473vwc81` is complete.
- Qew `0473wb84s` matches all 12 targeted logarithm warnings. Original
  controls and served reversal passed. User-defined aliases remain quiet
  for specialized bases. Both selected reports are unchanged. The full
  ordinary replay reaches 6,933 exact locations. [PR #550](https://github.com/foundlings/whippy/pull/550)
  merged as `df1ba2f6da9a`, passed the same-tree public fresh-clone gate,
  and Qew `0473wb84s` is complete.
- Qew `0473xrsd8` matches all seven targeted redundant casts after
  inherent floating-point `powi` calls. Pinned original controls and
  served reversal passed. The selected native and Clippy-compatible reports
  each add exactly those seven diagnostics and preserve every prior diagnostic.
  The full ordinary replay reaches 6,940 exact matches with only those
  seven additions, zero extras and zero wrong levels. [PR #552](https://github.com/foundlings/whippy/pull/552)
  merged as `d7d5f2cfc9bf`, passed the same-tree public fresh-clone gate,
  and Qew `0473xrsd8` is complete.
- Qew `0473yhwdi` matches all six targeted borrowed unwrap locations and
  preserves the corresponding panic diagnostics. Pinned original controls,
  including quiet mutation and custom methods, match locations, levels and
  messages. Clean and served diagnostics agree through guard removal and
  reversal. Both selected profiles add exactly six locations and update
  six existing panic messages. The full ordinary replay reaches 6,946
  exact matches with only those six additions. The three focused Rust
  suites passed all 676 tests. [PR #555](https://github.com/foundlings/whippy/pull/555)
  merged as `620eba8cf5cf`, passed the same-tree public fresh-clone gate,
  and Qew `0473yhwdi` is complete.
- Direct checked extraction in Qew `0473z5nau` passes pinned original
  controls and served reversal. The targeted replay matches the ten
  planned sites and an additional pinned immutable-borrow case. The
  selected profiles preserve all prior sites and levels and each update
  one previous message to match Clippy. The full ordinary replay reaches
  6,957 exact locations with only those 11 additions and resolves one
  unnecessary_unwrap expectation. [PR #560](https://github.com/foundlings/whippy/pull/560)
  merged as `11ec3afda5d4` and passed the public fresh-clone gate.
- Qew `0473zuo6c` matches all 24 targeted standard `NonZero` bit-width
  locations and preserves the 16 existing primitive matches. Pinned
  original controls pass for local, configured and manifest MSRV as
  well as served edit and reversal. Independent scans with Rust 1.96.1
  and 1.97.1 selected by the fixture report zero and one matching
  diagnostics respectively, with no target artifacts.
  Both selected profiles and the full ordinary replay add only the
  expected 24 locations, reaching 6,981 ordinary matches with zero
  extras, wrong levels or failed inputs. [PR #563](https://github.com/foundlings/whippy/pull/563)
  merged as `f5094adbe0d2`.
- Qew `047417y8s` matches all 16 targeted indexed-copy and clone
  locations. Original controls and served reversal pass. The selected
  profiles add only those 16 warnings and preserve all prior diagnostics.
  The full ordinary replay reaches 6,997 exact matches with no other
  additions or losses, zero extras and zero wrong levels.
  [PR #565](https://github.com/foundlings/whippy/pull/565) merged as
  `90d05ddc82c0` and passed the public fresh-clone edit gate. Qew is complete.
- Qew `04741r2df` matches all 11 targeted indexed-copy loops with trailing
  unit-step counters in the pinned fixture. Original positive and negative
  controls and served reversal pass. Both selected profiles add only these
  11 warnings while preserving all previous diagnostics.
  The full ordinary replay reaches 7,008 exact matches and 3,430 misses
  with zero extras, wrong levels or failed inputs.
  [PR #566](https://github.com/foundlings/whippy/pull/566) merged as
  `3ce0c7d23a40` and passed the public fresh-clone edit gate. Qew is complete.
- Qew `04742a99b` matches all eight targeted Boolean `map(...).unwrap_or_default()`
  locations in the pinned fixture. Original controls and served reversal match
  the driver. Non-Boolean outputs, custom receivers, generated map calls and
  versions below Rust 1.70 stay quiet.
  Configured and manifest controls match the Rust 1.70 cutoff. The ordinary
  replay reaches 7,016 matches with exactly the eight expected additions and
  zero extras, wrong levels or failed inputs. The fixture uses the ordinary
  replay route.
  Both selected diagnostic sets are unchanged. [PR #569](https://github.com/foundlings/whippy/pull/569)
  merged as `460e82df31ac` and passed the fresh public main gate. Qew is complete.
- Qew `04742j7fe` matches the 22 written Boolean map comparisons in the
  pinned fixture. The initial census omitted the equality at Rust 1.81.
  Its adjacent inequality remains quiet, and original pinned controls and
  served reversal pass. Both selected profiles preserve all diagnostics.
  The ordinary replay reaches 7,038 exact matches and 3,400 misses
  with zero extras, wrong levels or failed inputs.
  [PR #571](https://github.com/foundlings/whippy/pull/571) merged as
  `3107e45b3655` and passed the public fresh-clone edit gate. Qew is complete.
- Qew `04742xx0m` matches all six targeted written predicate chains. The
  combined build matches 36 of 38 sites in the pinned fixture. Original
  positive and negative controls and served reversal match pinned Clippy.
  Both selected profiles preserve all diagnostics.
  The full ordinary replay reaches 7,044 exact matches and 3,394 misses
  with zero extras, wrong levels or failed inputs.
  [PR #574](https://github.com/foundlings/whippy/pull/574) merged as
  `03ebedddc31b` and passed the public fresh-clone edit gate.
- Qew `04743852z` matches both declarative macro operands in the pinned
  fixture. The original Option and Result controls match pinned Clippy,
  including edit and reversal after changing the macro body.
  [PR #577](https://github.com/foundlings/whippy/pull/577) merged as
  `abe9e9d1693e` and passed the public fresh-clone gate. Qew is complete. The ordinary replay adds just two sites, reaching 7,046
  exact matches, and both selected reports are unchanged.
- Qew `04743g93t` and `04743yv9e` match all 26 targeted synchronous and three
  targeted async infinite loops. Original controls for labels, diverging
  calls, immediate awaits and unawaited bodies pass. Served edit and reversal
  match clean scans. Both selected reports preserve all diagnostics.
  The ordinary replay adds only the 29 target sites, reaching 7,075 exact
  matches and 3,363 misses with zero extras, wrong levels or failed inputs.
  [PR #579](https://github.com/foundlings/whippy/pull/579) merged as
  `26c26898080e` and passed the fresh public main gate. Both Qew items are complete.
- Qew `047444b7f` matches all three macro-bearing infinite loops in the
  pinned fixture and preserves all 29 prior locations. Original controls pass
  for supported formatting and pattern macros, reachable exits, and daemon
  macro edit and reversal. Both selected reports are unchanged. The ordinary replay
  reaches 7,078 exact matches and 3,360 misses with zero extras, wrong levels or failed inputs.
  [PR #581](https://github.com/foundlings/whippy/pull/581) merged as
  `d563e19df752` and passed the public fresh-clone gate. Qew is complete.
- Qew `04744dbe7` adds 18 stable fixture warnings and two exact matches in the
  days and weeks fixture. Original controls and served reversal passed. The
  ordinary replay reaches 7,098 matches, 3,340 misses, zero extras, wrong
  levels or failed inputs. Both selected profiles preserve all diagnostics.
  The gated unit follow-up `04744pe5w` depends on per-target shared source
  evidence in `047451nf1`.
- Qew `047451nf1` distinguishes semantic queries for a module shared by
  distinct named binary targets. The original control swaps the target types
  and the warning moves with them. Same-target logical ambiguity remains
  explicit. The cold shared control loaded two isolated views, the cold
  single-target control loaded none, and the warm shared control reused the
  semantic cache. One local run of
  `python3 scripts/check-shared-source-ownership.py` measured 3.637 s cold and
  0.499 s warm for the shared control, with 573,984 KiB worker RSS at the
  end of the cold worker phase. The separate single-target control took 3.757 s and 599,232 KiB.
  The same written call can resolve differently in normal and test mode.
  In `python3 scripts/check-query-reuse.py`, the cold control goes from five
  source queries to nine and the idle scan still performs zero source
  lookups. A pinned `cfg(test)` control verifies why the four additional
  queries need separate answers.
  Ordinary replay and both selected reports preserve all prior diagnostics.
- Qew `04744pe5w` recovers both remaining day and week sites in
  `ui/duration_suboptimal_units_days_weeks.rs`. Original controls using two
  crate roots and the same external module report only from the root
  declaring the feature. The served feature edit and reversal match clean
  scans. Both selected reports are unchanged. The ordinary replay adds
  exactly the two expected diagnostics with zero extras, severity
  mismatches, or failed inputs.

- The multiply-add check in Qew `0473v8ddn` matches all 40 targeted ordinary
  sites. Pinned controls passed for local and configured MSRV, crate-wide
  `no_std`, custom operators and hypotenuse precedence. Both selected
  reports are unchanged. The full ordinary replay reaches 6,907 exact
  locations with only those 40 additions. [PR #546](https://github.com/foundlings/whippy/pull/546)
  merged as `6b175cf8e6bb` and passed the same-tree fresh-clone gate.
  Qew `0473v8ddn` is complete.

- [Hypotenuse diagnostics](https://github.com/foundlings/whippy/issues/541),
  Qew `0473upqfa`, reproduces four baseline misses with pinned original
  controls. The implementation compares resolved stable places and primitive
  operands. The pinned messages and served reversal passed, all four
  targeted ordinary sites matched, and both selected reports are unchanged.
  The full ordinary replay reaches 6,867 exact matches with only those
  four additions. [PR #544](https://github.com/foundlings/whippy/pull/544)
  merged as `b80972b780bd`. The same-tree fresh-clone gate passed and
  Qew `0473upqfa` is complete.

- [Floating-point accuracy](https://github.com/foundlings/whippy/issues/537),
  Qew `0473tpy4k`, matches the pinned exponential subtraction and logarithm
  controls and served reversal. The targeted ordinary run matched all 25
  scoped locations with zero extras. Both written and cfg-gated `no_std`
  negatives passed. The integration replay reaches 6,831 ordinary matches
  with only the expected 25 additions. Both selected reports are unchanged.
  [PR #540](https://github.com/foundlings/whippy/pull/540) merged as
  `a21397174977`. The same-tree fresh-clone gate passed and Qew
  `0473tpy4k` is complete.

- Qew `0473u9ka9` matches all 32 targeted `powf` warnings, including
  independent simultaneous findings. Original messages and served reversal
  passed. Main integration reaches 6,863 ordinary matches and preserves
  every selected diagnostic. [PR #542](https://github.com/foundlings/whippy/pull/542)
  merged as `794c2bd2453c` and passed the fresh-clone edit gate.

- [Written identifier length](https://github.com/foundlings/whippy/issues/532),
  Qew `0473rgt1g`, matches the pinned driver on threshold, allowlist, nested
  bindings and irrefutable unit-struct patterns. The served edit and reversal
  and focused Clippy check passed. The main integration adds exactly 53
  sites for 6,805 ordinary matches, with zero extras, wrong levels or failed
  inputs. Both selected profiles retain every diagnostic. [PR #535](https://github.com/foundlings/whippy/pull/535)
  merged as `a5be05d15199`. The merged tree passed the fresh-clone edit gate
  and Qew `0473rgt1g` is complete.
- Qew `0473rtjch` matched the five pinned trait implementation configuration
  sites and local and standard trait controls on the combined revision.
  On the branch base, the full ordinary replay adds only the trait rename
  at 137:19 and exposes one unresolved declaration in the same fixture.
  Main integration matches 6,806 ordinary sites with zero extras, wrong
  levels or failed inputs. Both selected profiles retain every diagnostic.
  [PR #536](https://github.com/foundlings/whippy/pull/536) merged as
  `40431524e66b`, and the same-tree public fresh-clone gate passed.
  Configured diagnostic wording matches at thresholds 1, 2 and 4 on
  the integration head. The full ordinary replay and both selected
  diagnostic reports are unchanged. [PR #538](https://github.com/foundlings/whippy/pull/538)
  merged as `9cdd5bfa80ca`. The same-tree fresh-clone gate passed and
  Qew `0473ss5ez` is complete.

- [Checkpoint #345](https://github.com/foundlings/whippy/pull/345) at
  `9bf4a8f4be64` passed both selected comparisons in the current fresh-clone
  full gate. Native matched 5,602 and Clippy-compatible matched 5,611, both
  with zero extras. The rest of the gate is in progress.
- [Combined draft #369](https://github.com/foundlings/whippy/pull/369) at
  `4a7cddd570d0` passed 805 Rust tests and a fresh-clone edit gate. Its
  separate full gate is in progress.
- [Endian #372](https://github.com/foundlings/whippy/pull/372) and
  [map iterator #374](https://github.com/foundlings/whippy/pull/374) passed
  their scoped driver, corpus and fresh-clone edit checks. They recovered
  114 and 33 ordinary sites respectively. Qew `04729fw0w` and `0472bgz0j`
  remain open pending combined verification and landing.
- [Needless collect #375](https://github.com/foundlings/whippy/pull/375)
  retained all previous sites and gained 15 ordinary diagnostics, with zero
  extras or severity differences after the dynamic-iterator guard. Both
  selected profiles and the fresh-clone edit gate passed at `7c32af7ace1d`.
- [Manual pop #376](https://github.com/foundlings/whippy/pull/376)
  passed its driver controls and both selected profiles. Its ordinary replay
  gained 37 diagnostics and lost none, with zero extras or severity
  differences. The published baseline `68d9c5db8eeb` passed the
  fresh-clone edit gate.
- Qew `0472exrf1` tracks the integration of #369 and the four new coverage
  drafts. The parent receipts contain 6,329 ordinary, 5,767 native selected
  and 5,776 compatible selected matches. The integrated replay must retain
  every one of those sites and their multiplicity.

[Qew 0470xrx82](https://github.com/foundlings/whippy/issues/249) separates [edit and integration checks](CONTRIBUTING.md#choose-the-check-you-need). Run `sh scripts/gate.sh` for edits. The lead runs focused checks or `--full` against shared builds. The quick path verifies only formatting and saved data.

[Qew epic C](https://github.com/foundlings/whippy/issues/160) lists the active deliveries. [Qew 0470uhies](https://github.com/foundlings/whippy/issues/240) verified the first 78 child links and their reviewed terms. Qew 0470umq59 verified 20 separate merged PRs for #220 through #239. Preserve each red and green jj change, link the issue and Qew ID, and tick only verified checks. Keep the issue open until the integrated local and public gates pass.

The 20 deliveries for issues #220 through #239 add 133 Clippy and 19
built-in checks. The project comparison adds three more Clippy checks.
Keep all 501 registered checks partial. Run
`python3 scripts/compare-ui.py` with and without `--compat clippy` to check
the 5,527 native and 5,536 compatible matches. The [ordinary scan](docs/clippy-scan.md)
matched 5,544 of 10,438 indexed sites with no extras or level differences.
[Qew 04715cpnj](https://github.com/foundlings/whippy/issues/251) covers
the two unobserved expectations in one experimental syntax input.

The [query controls](https://github.com/foundlings/whippy/issues/293) and
[unit argument controls](https://github.com/foundlings/whippy/issues/294)
limit unnecessary worker requests. Run `python3 scripts/check-key-demand.py`
and `python3 scripts/check-unit-demand.py` before adjusting those filters.
[Qew 0471cb79d](https://github.com/foundlings/whippy/issues/300) checks direct
unit constructors with `python3 scripts/check-constructor-demand.py`.
[Qew 0471cb7ca](https://github.com/foundlings/whippy/issues/301) and
[0471ciy29](https://github.com/foundlings/whippy/issues/302) use
`python3 scripts/check-cast-demand.py` to check worker questions and
same-type casts against the driver. Keep `check-module-files.py` and
`check-policy.py` unchanged when testing these filters.

Issues #295 through #298 cover retain chains, map iteration and bare
pattern names. The [measurements](docs/measurements.md#checking-the-expanded-rules)
include the added UI locations. Issues #273 through #292 are a separate
batch in review. Keep them out of the verified totals until checked.

[Qew 04715cpfj](https://github.com/foundlings/whippy/issues/250) checks
all 29 built-in names in `python3 scripts/compare-live.py`. Keep the
one Clippy-only expectation and the `blocks_in_conditions` miss visible.
Run `PYTHONPATH=scripts python3 -m unittest test_rule_counts test_live test_ui_workspace`
for multiplicity controls, helper dependencies and the selected lockfile.

Qew 0470qi1b7 integrates 159 Clippy checks. Qew 0470sdt2r and 0470se0h4
address the extra UI findings and the separate Cow diagnostic.
Run `python3 scripts/compare-ui.py` in both profiles and
`python3 scripts/scan_ui.py --verify` for the [broader replay](docs/clippy-scan.md).

Qew 0470sjg4h and 0470t1ygj check trait coercions and exported constructors.
Use `python3 scripts/check-replay.py` and the [project comparison](docs/project-comparison.md)
before changing CI. Run `python3 scripts/compare-project.py` as described there.
Qew 0470vi73v separates strict occurrence counts from distinct keys.
Issues #243 and #245 through #248 close the previous 15 distinct misses.
Cold and warm scans match all 121 distinct keys. Keep the strict comparison
open for 84 repeated occurrences, 138 edits and missing mode information.
Qew 0470t55a3 protects exact worker demand in observation mode with
`python3 scripts/check-query-reuse.py` and `python3 scripts/check-database.py`.

Qew 0470s0v99 checks the driver distinction between unwrap and expect on signed checked powers. Run `python3 scripts/check-checked-powers.py` before changing cast profiles.

Qew 0470ri67a compares wrapping powers in both cast profiles with `python3 scripts/check-wrapping-powers.py`. Retain the native zero-exponent distinction.

Qew 0470sok6i checks the scanner’s full evidence request, including literal extraction, in `python3 scripts/check-mode-cache.py`. Keep the question counts in `scripts/edit_workspace.py` consistent with the capture and the database controls.

Qew 0470rhy52 verifies both primary arm locations with `python3 scripts/check-arm-values.py`. Keep integer spellings comparable by value and negative patterns conservative.

Qew 0470r1pcv checks both indexing exemptions. Run `python3 scripts/check-index-context.py` for test targets, constant expressions and configuration-only edits. Preserve bounds errors in tests and string slice warnings in ordinary functions.

Qew 0470pa4ab and 0470qnzco link the [upstream decisions](docs/implementation-references.md) for the first 176 Clippy and ten built-in checks. Read each implementation and its shared helpers when expanding coverage. Qew 0470ppx2h corrects eight reproduced differences. Run `python3 scripts/check-decision-guards.py` for shifts, array operators, binding comments, lifetimes, imports, panic handlers, derives and packed types. Use only public documentation and original black-box controls for nagz.

Qew 0470oqw4b combines 20 rule families and the wildcard split. Compare both [selected profiles](docs/measurements.md) and the [broad scan](docs/clippy-scan.md). Reproduce the separate [project results](docs/project-comparison.md) before using a rule count to assess migration. The `type_complexity` check now suppresses nested `vec_box` findings on complex types. Keep `python3 scripts/check-complexity.py` in the gate.

Qew 0470nuvdp distinguishes a single uncovered variant from several. Run `python3 scripts/check-wildcards.py` after changing the shared enum answer. Keep references and aliases in the controls and skip unproven matches.

Qew 0470mhb7m compares saved project reports with [the offline command](docs/project-comparison.md). Run `python3 scripts/check-replay.py` and `python3 -m unittest discover -s scripts -p test_project_comparison.py`. Keep aggregate counts separate from lint completeness and leave private inputs local.

Qew 0470nb99s checks Cargo feature names against all declared features, including disabled ones. Run `python3 scripts/check-cfg-features.py` for live drivers, manifest edits and reversal. Keep the feature vocabulary package-local and separate from active features.

Limit concurrent builds and keep the full comparison work in epics A and B visible.

Qew 0470kh27e adds two default mask checks. Run `python3 scripts/check-masks.py`
for the generated operator matrix and [truth table](docs/measurements.md#diagnostic-profiles).

Qew 0470k2x7c checks literal `while true` and groups of redundant semicolons. Run `python3 scripts/check-statements.py` for both drivers, levels and edits. Preserve the statement terminator and skip macro tokens.

Qew 0470jo7co measures all indexed ordinary Clippy cases. Run `python3 scripts/scan_ui.py --verify` after staging the [full suite](docs/clippy-suite.md). Keep [broad observations](docs/clippy-scan.md) separate from selected regression checks. Investigate `eq_op`, `cast_lossless`, `map_unwrap_or` and `needless_borrow` first among the unmatched registered checks. Count read and parse errors separately.

Qew 0470jda9y classifies the [Clippy reference locations](docs/clippy-references.md). Run `python3 scripts/clippy_index.py --check` and use `--verify` with the full cached suite. Keep unassigned files visible and separate these upstream counts from actual scanner results.

Qew 0470iks14 pins the [complete Clippy test inventory](docs/clippy-suite.md). Run `python3 scripts/clippy_suite.py --check`. Use `--fetch` to stage all verified test data under scratch and `--verify` to check it again. Keep the selected and complete sets distinct. Regenerate the inventory with `--write` when changing the selected inputs.

Qew 0470ibd46 validates inputs before reusing the semantic database. Run `python3 scripts/check-database.py`. Check both disabled and enabled disk answers and the [retention limits](tools/worker/README.md). The temporary input load still scans the project. The [measured edit speedup](docs/measurements.md#reusing-the-semantic-worker-and-database) came with higher peak RSS and slower idle scans.

Qew 0470hw1di retains one worker across semantic requests in `--serve`. Run `python3 scripts/check-worker-session.py` and `python3 scripts/check-graph.py`. Keep direct worker input and one-shot scan behavior intact.

Qew 0470h7w50 checks integer arm overlaps. Run `python3 scripts/check-overlap.py` and both UI profiles. Retain the first crossing in endpoint order. Literal cases require no worker evidence.

Qew 0470h1a3b keeps all three registered coverage counts visible in human reports. Run `cargo test -p whippy report::tests`.

Qew 0470gnp4v checks private functions in self-contained roots. Run `python3 scripts/check-dead-functions.py` and `python3 scripts/compare-live.py`. Keep the [live compiler totals](docs/measurements.md#live-compiler-controls) separate from catalog coverage.

Qew 0470g904j checks names in reached conditions with `python3 scripts/check-cfg-names.py`. Check the predicate under parent lint levels before excluding the item. Keep value validation and generated flags separate.

Qew 0470fu320 covers simple parameters and direct identity expectations. Run `python3 scripts/check-parameters.py`. Require a resolved local binding and keep unproved macro uses and unchecked expectations visible.

Qew 0470fcrcs checks ordered command-line lint levels with `python3 scripts/check-levels.py`. Set `WHIPPY_NAGZ` to include the black-box reference. The Clippy UI comparison now repeats with `-Dwarnings` and rejects changes to the site multiset.

Qew 0470ezo1h separates compiler and tool lint inventories and example counts. Run `python3 scripts/compare-live.py` for [rustc and Clippy driver differences](docs/measurements.md#live-compiler-controls). Keep untracked findings visible. Regenerate `docs/rustc-catalog.md` with `python3 scripts/rustc_catalog.py` after a compiler coverage change.

See the [incremental analysis plan](docs/incremental.md) in Qew 0470dj4c6. Task 0470dk6fm measures repeated, whitespace, body, signature and reverted inputs with `python3 scripts/benchmark-edits.py --consumers 2 --samples 3`. Require identical complete reports for each clean and served state. Measure disk answer reuse separately from rust-analyzer inference. Run benchmarks in isolation.

The goal is fast, high-signal Rust diagnostics without compiling inspected packages. Use python3 scripts/benchmark.py for the baseline in docs/measurements.md. See the paired mode benchmarks in docs/measurements.md. Profile cold module lookup and warm file hashing separately. The changed-type closure now follows reverse edges. Run cargo test -p whippy held_types for the work bound. Use Clippy to verify individual rules, the pinned nagz binary for black-box comparisons and rust-analyzer for selective semantic evidence. Work is tracked in qew. Read CLAUDE.md and docs/plan.md.

Whippy is an independent linter licensed under MIT OR Apache-2.0 for Cargo projects. Use only synthetic controls and the pinned upstream UI corpus. No legacy history belongs on the remote.

The scanner joins syntax, package policy and evidence by unit and source range. The worker reuses one loaded source snapshot across mode-specific crate graphs and evaluates queries on separate database handles. See tools/worker/README.md and docs/measurements.md. The disk cache holds metadata and semantic evidence. The scanner applies lint policy on every run. Verify integrated changes from a fresh clone with `sh scripts/gate.sh --full`.

The location-only typed control can collapse duplicate sites. The UI comparison rejects any extra Clippy site and guards the overall floor and the full pinned arithmetic site multiset. Keep semantic inference out of the scanner and do not execute proc macros during a scan.

Both GitHub repositories are public. The initial main passed scripts/gate.sh from a fresh clone with 88 Rust and 21 Python tests. The ledger and code share only published change evidence. The first new regression in scripts/check-changed-types.py distinguishes unchanged consumers from touched ones and config-only edits from source changes.

Changed mode follows reverse local path dependencies and compares previous Clippy settings through a Git-backed overlay. Run python3 scripts/check-changed-types.py for touched and untouched consumers and configuration-only changes. Name-based type propagation can overselect unrelated enums. Aliased and generated types and constant-only edits need stronger evidence.

The wildcard rule uses resolved enum variants. Run python3 scripts/check-lint.py wildcard_enum_match_arm and python3 scripts/compare-ui.py. The three direct sites match and the original wildcard comparison reached 181 found, 485 missed, zero extra. Guarded catch-alls and more complex patterns remain partial.

The changed-types control also pins E0063 at a direct initializer in an unchanged dependent and a pending needless_pass_by_value on a plain async function. The struct update and fulfilled synchronous expectation stay quiet. These are partial checks, with no general compiler error recovery or generated item support.

Run scripts/check-cache-matrix.py for worker identity, environment, unsupported globs, implicit targets and dependency edits. Run scripts/check-cache.py for fresh, reused, provider-edited, damaged and disabled caches. Qew 0470en9fw checks per-query reuse against complete fresh reports with `python3 scripts/check-query-reuse.py`. The worker validates shared inputs, source roots and transitive dependencies. Review cold selection costs separately from warm inference savings.

Layout reachability and initializer selection are separate. Only changed record declarations with potentially absent fields trigger new checks in untouched files. Path resolution runs for listed paths and expansions. A cached batch preserves deterministic coverage gaps alongside facts. Worker failures, changed snapshots and incomplete batches are never persisted.

Qew 0470csk94 verifies mixed input lifetimes. Qew 0470cjcfx compares `Deref` and `LazyCell` forwarding warnings with `python3 scripts/check-profile-forwarding.py`. Qew 0470cdte3 checks direct numeric closure outputs with `python3 scripts/check-numeric-fallback.py`. Qew 0470c1u1k checks Clippy cast behavior and profile cache switches with `python3 scripts/check-profile-casts.py`. Run `python3 scripts/compare-ui.py --compat clippy` alongside the native comparison. Qew 0470czzae verifies same-file field templates with `python3 scripts/check-template-fields.py`. The two remaining Clippy-profile location misses occur in inputs to procedural macro helpers. Compare severity independently of locations.

Epic A prioritizes speed and diagnostic quality. Qew 0470as644 covers written field shorthand with `python3 scripts/check-field-names.py`. Qew 04707jzc0 checks bounded answer encoding and file limits with `cargo test --locked --release -p whippy-worker reuse::tests`. Qew 047067s3r checks reuse across mode-local target changes with `python3 scripts/check-mode-cache.py`. Loaded source edits still invalidate both batches. Qew 0470daefz verifies native human and JSON warning severity independently of exit status. Qew 0470bsucj checks `--compat=clippy` and `--compat=nagz` positions and exit behavior with `python3 scripts/check-profiles.py`. Coverage remains partial in both profiles. Qew 0470bj0gz compares ten shared names and records the nagz column and exit differences in [the live comparison](docs/nagz-comparison.md). Track full Clippy and nagz compatibility separately with `qew plan status B`. The pinned UI subset alone cannot establish parity. Review proposed terms and claim only a reviewed finishable delivery. Run `python3 scripts/compare-ui.py` for 738 UI matches, 12 misses and zero extras. Qew 04709hnbk checks unchecked signed payloads with `python3 scripts/check-sign-loss.py`. See docs/measurements.md for the sign-loss differences at cast.rs lines 169 and 185. Qew 04704rydf checks independent shared inputs with `python3 scripts/check-forwarding.py`. Qew 047035q53 checks exact unsigned reductions with `python3 scripts/check-integer-casts.py`. Two UI misses are intentional safe results at cast.rs lines 566 and 569. All 131 pinned arithmetic sites match. Qew 04701ea0f checks foreign enum wildcards with `python3 scripts/check-lint.py wildcard_enum_match_arm`. Qew 046zzx3c4 checks immediately invoked forwarding closures with `python3 scripts/check-forwarding.py`. Qew 046zycpef checks borrowed function items with `python3 scripts/check-forwarding.py`. Qew 046zx0ecq checks static Option fallbacks with `python3 scripts/check-forwarding.py`. Qew 046zvzs9z checks empty vector closures with `python3 scripts/check-forwarding.py`. Qew 046zuwfe1 checks derive identities without procedural execution with `python3 scripts/check-derives.py`. Qew 046ztwz76 checks borrowed trait objects with `python3 scripts/check-nested-lifetimes.py`. Qew 046zrxecr and 046zsxn1i check panic macro and panic_any test exemptions with `python3 scripts/check-panic-context.py`. Qew 046zqx26w covers flat numeric vec lists with `python3 scripts/check-numeric-fallback.py`. Qew 046zpzr4j checks signed extraction chains with `python3 scripts/check-sign-loss.py`. Qew 046zp1zen checks borrowed binary callbacks in Iterator::reduce with `python3 scripts/check-forwarding.py`. Qew 046zo4fd0 adds partial map_err_ignore support. Run `python3 scripts/check-error-mapping.py` for direct and printed wildcard callbacks. Qew 046zn35gt adds partial needless_update support for complete written updates. Run `python3 scripts/check-record-updates.py` for live base spans and incomplete source controls. Qew 046zidgeq checks known tuple payloads in generic enums with `scripts/check-variant-tuples.py`. Qew 046zhhe3r checks borrowed zero-argument callbacks at synchronous free functions. Qew 046zgnog7 covers single-argument borrowed generic callbacks at immediate consumers in `scripts/check-forwarding.py`. Check configured exemptions and macro-generated operations separately before changing the partial status. Run `python3 scripts/check-widening.py` and `python3 scripts/check-wrapping.py` for the unsigned bounds and wrapper controls. Run `python3 scripts/check-nested-arithmetic.py` for nested integer expressions and signed boxed negation. Run `python3 scripts/check-integer-operator-methods.py` for direct core integer add, add_assign and sub_assign calls. The fixture also pins five Clippy sites outside this check's supported scope, including custom implementations and macro expansion. See qew 046y82veb for the remaining arithmetic cases. Direct integer widening casts and identity conversions are partial. Run `python3 scripts/check-lossless.py` and `python3 scripts/check-identity.py`. Run `python3 scripts/check-iterator.py` for redundant iterator conversions, `python3 scripts/check-indexing.py` for standard sequences and `python3 scripts/check-template-casts.py` for integer widening, sign loss and truncation in local declarative macros. Run `python3 scripts/check-custom-index.py`, `python3 scripts/check-integer-casts.py` and `python3 scripts/check-division.py` for custom indexing, direct narrowing and integer division. Conversions with multiple extra bounds, enums with data and nested reductions remain open. Neither catalog is fully covered.

The [UI baseline and independent replay](docs/measurements.md#retained-locations-and-independent-replay) protect multiplicity. Use `python3 scripts/check-lifetimes.py` for syntax-only lifetime elision, `python3 scripts/check-needless-borrow.py` for typed call adjustments and `python3 scripts/check-replay.py` for independent integer division sites. All names in the pinned sample now have registry entries. Inspect unscored reference sites whenever the sample changes.

Run `python3 scripts/check-bounds.py` for array endpoints and lint severity, `python3 scripts/check-cast-widths.py` for integer wrap and float precision, and `python3 scripts/check-sign-loss.py` for direct signed and float casts. See [cost measurements](docs/measurements.md#cast-and-array-bounds-cost). Sign reasoning for compound expressions remains incomplete.

Run `python3 scripts/check-enum-casts.py` for fieldless enum variants and values, `python3 scripts/check-equal.py` for matching path operands and `python3 scripts/check-module-files.py` for both module layouts. These controls compare effective severity as well as locations.

Add semantic requests in `source_questions.rs` and consume their typed answers in `source_emission.rs`. Keep visit selection in `source_policy.rs`. Run `python3 scripts/check-policy.py` across all three modes. See [inference and scan scope](docs/measurements.md#inference-and-scan-scope) for module naming, numeric constraints and known Clippy differences.

Run `python3 scripts/check-mode-cache.py` for separate normal and test answers with one fingerprint per request. See [paired measurements](docs/measurements.md#one-fingerprint-per-request). Transport order can change. The worker reuses matching questions in the same mode and rechecks affected source roots. Global macro inputs still invalidate both modes. Run `python3 scripts/check-map-fallback.py` and `python3 scripts/check-string-slice.py` for direct chains and UTF-8 ranges. Both rules remain partial and have no fixes.

The [Clippy catalog](docs/clippy-catalog.md) tracks the full pinned driver independently of the scored UI subset. Run `python3 scripts/clippy_catalog.py --check`. The driver lists 832 lints, including 360 absent from the current registry. Regenerate both tables after coverage changes as described in docs/measurements.md. The [nagz inventory](docs/nagz-inventory.md) records 184 recognized lint names, including one absent from its main README table. See docs/measurements.md for the pinned binary replay. Only the original unwrap example has positive severity and location evidence in that inventory. Keep the remaining behavior open in qew 046y82vyf.

Run `python3 scripts/check-qualified-clone.py`, `python3 scripts/check-sign-arithmetic.py` and `python3 scripts/check-forwarding.py` for live primary locations, multiplicities and severity. The pinned UI gains are 29 clone calls, 28 signed casts and five forwarding closures. Keep generated calls, bitwise expressions at runtime and lifetime-sensitive forwarding outside these claims. Even exponents follow the reference lint's heuristic and do not prove the absence of integer overflow.

Run `python3 scripts/check-conditions.py` for parenthesized nested conditions and leading versus trailing comments. The rule only reads syntax and emits no edits.

Use `python3 scripts/check-method-forwarding.py` for safe zero-argument method forwarding. Changes in borrow level, overloaded dereference, explicit receiver lifetimes and extra arguments remain excluded. Use `python3 scripts/check-map-identity.py` for identity conversions passed to standard Option, Result, ControlFlow and Iterator mapping methods. Qew 046z8tb2k covers one additional unary trait bound for selected free functions in both directions. Run `python3 scripts/check-iterator-arguments.py` for the six removal controls. Multiple additional bounds, fixed iterator arguments and unresolved substitutions stay quiet.

Run `python3 scripts/check-primitive-methods.py` for configured integer, float, str and slice method restrictions. The live control checks primary locations, severity and the configured reason. Run `python3 scripts/check-resolved.py` for existing re-export and name resolution controls. Run `python3 scripts/ui_workspace.py fetch` before the offline gate to cache locked dependencies for the disallowed method and type fixtures. Auxiliary macro crates remain unavailable.

Run `python3 scripts/check-iterator-arguments.py` for single-use IntoIterator parameters, `python3 scripts/check-borrow-receivers.py` for built-in receiver adjustments and mutable union field reborrows and `python3 scripts/check-nested-lifetimes.py` for nested output references and callable bounds. Qew 046z7zc77 covers iterator arguments after borrowing or copying a dereferenced target when the projected iterator agrees. Removing the conversion may require explicit borrowing or dereferencing. No edits are emitted. Custom dereference remains excluded for needless borrow receivers. Generated receivers and ambiguous lifetime inputs remain unchecked.

Run `python3 scripts/check-macro-reexports.py` for standard macro restrictions and import aliases. Evidence retains the defining path and can include a configured export. Qew 046ywfecr covers a bare prelude call before a block-local declaration, a local call after it and a qualified call. Recovery requires a single built-in alternative and skips expansion through the later definition. Qew 046ywfeic pins local levels at statement and function scope. Whippy honors deny and allow for `matches!` where Clippy retains crate warnings.

Qew 046y1xtmc uses the existing method capture in `scripts/check-methods.py`. Build `option-unwrap` alongside both release binaries. The example consumes existing definition answers only.

Qew 046zd5j1w covers discarded generic record and tuple constructors with a single independent field. Qew 046zcarbw checks unconstrained method arguments on ordinary receivers. Qew 046zbg73z checks inferred closure results and excludes concrete output annotations, later calls and early returns. Qew 046yyuw81 covers literal integer matches ending with a wildcard in `scripts/check-numeric-fallback.py`. Guards, bindings and macro input remain unchecked.

Qew 046yzp367 covers immutable local function pointers and noncapturing closures. Run `python3 scripts/check-forwarding.py` for the live controls including Qew 046z0in6p shared and mutable borrows through standard Option::map and Iterator::for_each. Custom consumers and moving stateful wrappers remain excluded. No ownership-changing edits are emitted.

Qew 046z1bw8a checks explicit receiver lifetime elision in `scripts/check-nested-lifetimes.py`. The syntax rule recognizes the spellings `Box<Self>` by value and borrowed `Arc<Self>` or `Rc<Self>` with a method-local Rust version of at least 1.81. It does not resolve aliases or infer inherited versions.

Qew 046z25vgk checks fixed unsigned parameters reduced by a literal right shift, division, remainder or mask before an unsigned cast. Run `python3 scripts/check-integer-casts.py`. The modulo 256 control avoids one known Clippy warning.

Qew 046z2zk09 extends `scripts/check-integer-casts.py` with same-sign narrowing after standard min and clamp. The endpoint check covers fixed integers through 64 bits and literal bounds. Nested calls and pointer widths remain outside this check.

Qew 046z3tjb0 checks typed reference initializers and direct match arms with `scripts/check-needless-borrow.py`. Inferred mutable matches stay quiet because removing the borrow can move a binding. Qew 046z4n80m also covers shared borrows in inferred matches with an independent reference arm, including ordinary block tails and single unlabelled loop exits. Multiple exits and labelled breaks remain unchecked.

Qew 046z5gdf1 covers shared tuple fields in typed bindings and standard Option defaults. Run `python3 scripts/check-needless-borrow.py`. Qew 046z6ab6r extends this to declared tuple parameters, including custom methods. Generic by-value fields stay quiet.

Qew 046zk77ch and 046zm4p5p check named and impl Trait inputs and argument-specific reference implementations in `scripts/check-generic-by-value.py`. Qew 046z74dgy checks a direct shared borrow in standard `dbg!` through `scripts/check-debug-borrows.py`. Other macro shapes still depend on expansion evidence. Move captures and consuming lookalikes stay quiet.

Qew `04744ws0u` matches 14 written constructor patterns in `ui/use_self.rs`
and retains all prior findings. The ordinary replay reaches 7,112 exact
matches and 3,326 misses, with zero extras, wrong levels or failed inputs.
Both selected profiles preserve every diagnostic. Original controls and served
reversal match pinned Clippy, including the Rust 1.37 boundary.

Qew `04745oz0m` matches nine written inherent method signature sites in
`ui/use_self.rs`. Original pinned controls cover the declared MSRV, matching
and differing lifetimes, opaque capture and nearby syntax. The daemon
signature edit and reversal match clean scans. Both selected profiles
preserve their prior diagnostics and the ordinary replay adds exactly nine
matches.

Qew `04746hwen` covers written `transmute_ptr_to_ptr` diagnostics. Original
controls match seven warnings including accessible wrapper fields and an
expanded argument. Const reference, same-type, inaccessible-field and
byte-to-str cases retain their independent decisions. Targeted replay
recovers all 30 sites across four fixtures, while both selected profiles
add only the two expected sites at `ui/transmutes_expressible_as_ptr_casts.rs`
lines 22 and 29.

Qew `047470u43` records the [pinned base comparison](docs/nagz-base.md).
The release emits a whole warning group when its count grows for a path,
lint and named function. Whippy's analysis modes produce different reports
for shifted findings and orphan Rust files. Preserve the fixture for the
compatibility work.

Qew `04747mn17` recovers all 16 written `eq_op` sites. Constant folding
checks integer widths, structural equality preserves nested diagnostics,
and parenthesized sites match pinned starts. The pinned original
comparison and served reversal pass. Both selected reports are unchanged.
The ordinary replay reaches 7,169 matches, with zero extras, severity
mismatches or failed inputs. A previously unchecked `eq_op` expectation
in the suspicious-operation batch is now satisfied.

Qew `04747g7do` applies the count comparison in `--compat=nagz --base`
for written standard output macros in supported locked packages. The
pinned comparisons match increased groups, shifted locations, detached
and renamed files, inline module and impl owners, lint levels and a
divergent base. The served edit and reversal match clean reports.
Native and Clippy selection remain distinct. Unsupported package and
source contexts are reported as coverage gaps.

Qew `04748xbfj` resolves the constant's identity at the written borrow and
checks the selected subobject. Original pinned controls and served
reversal agree. The targeted ordinary replay recovers 18 locations and
preserves the existing enum warning. The full ordinary replay matched
7,187 sites with 3,251 misses and zero extras, severity mismatches or failed
inputs. Both selected profiles gained the same 18 sites and matched the
pinned message on the existing enum warning. The ordinary report records
one additional unanswered value query. Trait defaults and overrides are
tracked in `04749b292`.

The original `python3 scripts/check-replay.py` holdouts matched all five
itoa and all 17 arrayvec primary diagnostics with identical cold, warm and
served reports. Three arrayvec edit suggestions remain unmatched.

Qew `04749b292` resolves written trait constant defaults for selected
implementations. A standard `Some` with a proven mutable payload reports,
and an overriding `None` stays quiet. The pinned original controls and
served reversal agree. The ordinary replay matched 7,189 sites with
3,249 misses and zero extras, severity mismatches or failed inputs. Both
selected profiles gained exactly 128:17 and 145:21, with no other
diagnostic changes. Aggregate value projections are tracked in `0474a455d`.

Qew `0474a455d` follows active values in tuple structs, tuples, and arrays,
including builtin index and field projections. Semantic source registration
keeps cross-file initializer analysis working. The original pinned controls
and served reversal pass. The ordinary replay reached 7,195 matches and
3,243 misses, with zero extras, wrong levels or failed inputs. Both selected
profiles add the same six sites without changing earlier diagnostics.
Original itoa and arrayvec project replays retain their 5 and 17 primary
matches and identical cold, warm and served reports. Three arrayvec
suggested edits remain unmatched.

Qew `0474axp3p` reports the implicit borrow of a written constant receiver
by an overloaded Index operation. Original positives, quiet builtin
elements and the served edit and reversal agree with pinned Clippy.
Both selected diagnostic sets add only 173:18 of
`ui/borrow_interior_mutable_const.rs`. The ordinary replay records 7,196 exact matches and 3,242 misses with
zero extras, severity mismatches or failed inputs. Imported private variants are tracked
in `0474b50e4` and shared match tails in `0474bcv0m`.

Qew `0474bucgy` wires the pinned interior-mutable auxiliary library as an
offline path dependency for its isolated ordinary case. The read-only
workspace replay retains every one of the 7,196 diagnostics, reports no
extras or severity mismatches, and removes the borrow fixture's unanswered
type query. Splitting the package adds two declared-feature records and a
second occurrence of the existing unchecked needless-borrow expectation
in separate batches. The selected harness is unchanged.

Qew `0474b50e4` checks the active private enum payload in imported
constant products. Pinned original atomic, integer and frozen variants
and the served dependency reversal agree. The ordinary and both selected
profiles add only 198:17 of the interior-mutable borrow fixture.
The full ordinary replay records 7,197 exact matches and 3,241 misses
with zero extras, severity mismatches or failed inputs.

Qew `0474bcv0m` registers the Clippy nursery check for tail-position
matches with equal written arm tails and proven shared bindings.
Arm-local Drop guards stay quiet. Pinned originals and served reversal
agree on locations, wording and levels. The integrated ordinary replay
adds exactly 17:5, 36:5, 120:5 and 143:5 of the shared match-tail fixture,
bringing it to 7,201 matches and 3,237 misses with zero extras, wrong
levels or failed inputs. Both selected diagnostic multisets are unchanged.
Common if-branch code and multipart suggestions remain open.

Qew `0474csnca` confines the Nagz pedantic selector to names recognized
by the pinned executable. In the original shared control this removes
17 `must_use_candidate` and one `missing_panics_doc` extra findings.
Pinned warn and deny groups, the quiet control and explicit lint overrides
agree. Native and Clippy pedantic selection retain their existing behavior.
The existing independent Nagz comparison is unchanged.

Qew `0474cmj5x` applies the aggregate Clippy selector to the default
categories even when a rule declares only its canonical default
metadata. Both pinned drivers agree on the original allow, warn, deny,
forbid and explicit overrides. The Nagz profile limits aggregate
expansion to the pinned inventory, so the Clippy-only `unit_arg`
control remains quiet in that profile. Both selected diagnostic sets
and the original Nagz comparison are unchanged.

Qew `0474d7m63` reports the configured blanket restriction notice in
Nagz library scans. The pinned original two-module package matches the
root anchor, the notice's explicit level and suppression, and the
distinct written-attribute anchor. The restriction group inventory
and group-origin forbid precedence are tracked separately in
`0474df3es` and `0474dxa0p`.

Qew `0474dxa0p` distinguishes group-origin and directly named forbids
in the Nagz profile. The original CLI, Cargo and written-attribute
controls confirm that a later source allow can suppress a group
forbid. An individual forbid is sticky. Reversing two equally strong
forbids changes the controlling origin without downgrading severity.
Native and Clippy retain their prior selector behavior.

[PR #622](https://github.com/foundlings/whippy/pull/622) merged as
`60c35c77214d`. The fresh public clone passed the edit gate and Qew
`0474dxa0p` is complete. The live ordinary replay preserved 7,201 exact
matches with zero extras or severity mismatches and 3,237 misses. Both
selected diagnostic sets and the existing Nagz comparison were unchanged.

Qew `0474df3es` reproduced 22 extra restriction-group findings across
three lint names outside the pinned Nagz inventory. The failing control
is `wlsmyuun`. The Nagz profile uses that inventory for restriction
membership. The new control checks warn, deny and forbid against the
pinned executable and independently checks explicit overrides and
the native and Clippy profiles.
[PR #623](https://github.com/foundlings/whippy/pull/623) merged as
`66227fddbca0` and Qew `0474df3es` is complete. Each configured
restriction level matches all 39 pinned diagnostic sites, with explicit
overrides and other profiles preserved. The ordinary and selected
replays preserved their prior evidence and the fresh public gate passed.

Qew `0474fewa5` adds shared start and end checks for written if chains.
The five pinned fixture files match all 39 target and precedence
diagnostics including messages. The original controls and served
reversal passed. The full ordinary replay adds exactly 29 diagnostics, for
7,230 exact matches, 3,208 misses, and zero extras or severity mismatches.
Both selected profiles preserve all prior diagnostics and each add seven.
[PR #625](https://github.com/foundlings/whippy/pull/625) merged as
`2a6a0afc8a84`, and the fresh public edit gate passed.


Qew `0474g6qfm` checks concrete callable parameter types for
`explicit_auto_deref`. The pinned fixture gains the 12 planned sites and
one additional typed closure receiving a dereferenced nested reference at
line 297. The original callable controls passed, including quiet inferred
closures and clean versus served reversal. The ordinary replay adds only
13 sites, reaching 7,243 exact matches and 3,195 misses with zero extras,
wrong levels or failed inputs. Both selected profiles add only those 13.


[PR #628](https://github.com/foundlings/whippy/pull/628) merged as
`ad08d18223d6`. The fresh public gate passed and Qew `0474g6qfm` is
complete.

Qew `0474gjp2p` extends explicit auto-dereference checking to tuple and
record fields in struct and enum constructors. The pinned fixture adds all
six planned sites without changing prior results. The original generic
controls remain quiet, and served edit and reversal match clean scans.
The ordinary replay adds only six sites, reaching 7,249 exact matches
and 3,189 misses with zero extras, wrong levels or failed cases. Both
selected profiles also add only those six sites.


[PR #630](https://github.com/foundlings/whippy/pull/630) merged as
`c55d7cd07648`. Qew `0474gusd3` adds all three pinned typed
closure return sites in focused replay. Inferred and trait object
controls stayed quiet, and served edit and reversal passed.
The constructor fresh public gate passed and Qew `0474gjp2p` is complete.
The closure-return ordinary replay reaches 7,252 exact matches and
3,186 misses with zero extras, wrong levels or failed cases. Both selected
profiles preserve prior results and add exactly the three intended sites.


[PR #632](https://github.com/foundlings/whippy/pull/632) merged as
`cc30f2d5e5bd`. Qew `0474h3x64` captures the last four pinned
`explicit_auto_deref` fixture misses. The fixed locations and original
positive and quiet controls passed with exact diagnostic levels and no
extras. Clean and served scans agreed after edit and reversal.
The fresh public gate passed for PR #632 and its Qew item is complete.
The full ordinary replay adds only those four sites, reaching 7,256
exact matches and 3,182 misses with no extras, wrong levels or failed
inputs. Both selected profiles add the same four and preserve every
prior finding. The ordinary explicit_auto_deref fixture has no misses.

[PR #634](https://github.com/foundlings/whippy/pull/634) merged as
`8ec8fdfce2dd` and passed the fresh public gate. Qew `0474h3x64`
is complete. Qew `0474hg5fg` targets ten casts of inference-stable
trait results. The pinned fixture matches all ten sites without
extras or lost matches. Original controls verify generic placeholders,
forwarded locals, and clean versus served reversal.
The ordinary replay adds only those ten sites, reaching 7,266 exact
matches and 3,172 misses with zero extras, wrong levels or failed cases.
Both selected profiles also add only the ten confirmed diagnostics.

[PR #636](https://github.com/foundlings/whippy/pull/636) merged as
`532a5e75be5f` and passed the fresh public gate. Qew `0474hg5fg`
is complete. Qew `0474hx10b` covers immediate iteration over borrowed
slices copied with standard ownership conversions. All five planned
fixture locations and six original controls matched, including
served edit and reversal.
The ordinary replay adds exactly those five sites, reaching 7,271 exact
matches and 3,167 misses with zero extras, wrong levels or failed cases.
Both selected profiles add the same five sites and retain prior results.

[PR #638](https://github.com/foundlings/whippy/pull/638) merged as
`73129335ce63`. Qew `0474i9954` matches all three pinned temporary
UTF-8 allocation diagnostics, including messages. The original unwrap
and expect positives, quiet String and custom controls, and served
reversal passed.
The fresh public gate passed for PR #638 and Qew `0474hx10b` is complete.
The UTF-8 ordinary replay adds only three sites to reach 7,274 exact
matches and 3,164 misses with zero extras, wrong levels or failed cases.
Both selected profiles add the same three sites.

[PR #640](https://github.com/foundlings/whippy/pull/640) merged as
`1e8274213dea` and passed the fresh public gate. Qew `0474ik77v`
detects needless owned HashSet keys. Five exact pinned locations,
messages and levels matched, and served reversal agreed with clean
scans on original controls.

The live selected HashSet replays with `python3 scripts/compare-ui.py`
and `python3 scripts/compare-ui.py --compat clippy` each add exactly the
five expected diagnostics and preserve every previous diagnostic. The
reported totals are 6,823 native and 6,832 Clippy-compatible diagnostics.

The full HashSet ordinary replay with `python3 scripts/scan_ui.py --write`
adds the same five sites for 7,279 exact matches and 3,159 misses. It
preserves prior findings and has zero extras, wrong levels or failed cases.

[PR #643](https://github.com/foundlings/whippy/pull/643) merged as
`2b205d4e1ebd` and passed the same-tree fresh public gate. Qew `0474iwne5`
matches all five pinned copied and cloned loop diagnostics, including
messages and levels. Original shared-read and quiet consumption, mutation
and custom controls matched pinned Clippy, with served edit and reversal
matching clean reports.

Both integrated selected replays with `python3 scripts/compare-ui.py`
and `python3 scripts/compare-ui.py --compat clippy` add only the five
borrowed-loop diagnostics. They preserve every preceding diagnostic,
reaching 6,828 native and 6,837 Clippy-compatible diagnostics.

The live ordinary replay with `python3 scripts/scan_ui.py --write` adds the
same five borrowed-loop sites, reaching 7,284 exact matches and 3,154
misses with zero extras, wrong levels or failed cases.

[PR #644](https://github.com/foundlings/whippy/pull/644) merged as
`8751ba8ebab9` and passed the same-tree fresh public gate. Qew `0474jdr2a`
matches four pinned custom ToString diagnostics, including an independent
generic result boxed as a trait object. Original controls and served
reversal matched pinned Clippy, including quiet cases with inherent
methods, non-string AsRef targets and a boxed trait requiring String.

Both live selected profiles with `python3 scripts/compare-ui.py` and
`python3 scripts/compare-ui.py --compat clippy` preserve all preceding
diagnostics and add only the four expected custom string findings,
reaching 6,832 native and 6,841 Clippy-compatible diagnostics.

The complete ordinary replay with `python3 scripts/scan_ui.py --write`
adds only those four sites and reaches 7,288 exact matches and 3,150
misses. There are zero extras, wrong levels or failed cases.

[PR #647](https://github.com/foundlings/whippy/pull/647) merged as
`532ffe557f98`. Qew `0474k0799` matches the pinned single opaque return
at 460:12 with the exact message and severity. Original controls keep
alternate and concrete return paths quiet and match clean output through
a served edit and reversal.

Both live selected profiles with `python3 scripts/compare-ui.py` and
`python3 scripts/compare-ui.py --compat clippy` add only the opaque-return
diagnostic and preserve every previous finding, reaching 6,833 native and
6,842 Clippy-compatible diagnostics.

The full ordinary replay with `python3 scripts/scan_ui.py --write` adds
one site for 7,289 exact matches and 3,149 misses. It preserves every
previous finding and has zero extras, wrong levels or failed cases.

[PR #649](https://github.com/foundlings/whippy/pull/649) merged as
`e38aa0093329` and passed the same-tree public main gate. Qew `0474k7e33`
matches all 27 pinned zero-sized map sites, including both static types,
inferred type annotations and constructor paths. Original controls and
served reversal passed. The separate map-lint ordinary replay exposed
one unresolved type coverage entry in each pinned fixture. The previous
registry did not track this lint.

The integrated ordinary replay with `python3 scripts/scan_ui.py --write`
adds only the 27 map sites, reaching 7,316 exact matches and 3,122 misses.
Both selected profiles preserve the preceding diagnostic multisets. The
ordinary run has zero wrong levels, extras or failed cases.

[PR #651](https://github.com/foundlings/whippy/pull/651) merged as
`f20481f667cc` and passed the same-tree fresh public main gate. Qew
`0474kp0dn` matches all 12 pinned recursive use_self field diagnostics.
Original positive and quiet cases and served source and configuration
reversals passed.

Both live selected recursive-field comparisons preserve all diagnostics
from the integrated map baseline. The recursive field fixture remains
covered by the ordinary replay.

The integrated ordinary replay with `python3 scripts/scan_ui.py --write`
adds only those 12 sites and reaches 7,328 exact matches and 3,110
misses, with zero extras, wrong levels or failed cases.

[PR #653](https://github.com/foundlings/whippy/pull/653) merged as
`5ecf3576461b`. Qew `0474m5m7u` matches all 18 targeted expression sites
and three additional expressions in trait method bodies. Original controls
and served reversal passed. The isolated ordinary replay preserved all
prior diagnostics and added exactly those 21 sites.

Both integrated selected expression comparisons preserve the entire
preceding diagnostic multiset. The 21 additions belong to ordinary
fixtures, including the three expressions in trait method bodies.

The full integrated expression replay with `python3 scripts/scan_ui.py
--write` adds exactly 21 sites and reaches 7,349 exact matches and 3,089
misses, with zero extras, wrong levels or failed cases.

[PR #655](https://github.com/foundlings/whippy/pull/655) merged as
`1833e3dbf705` and passed the same-tree fresh public gate. Qew
`0474mhm6h` matches 14 pinned trait declaration diagnostics and preserves
concretely named trait signature slots and generic receiver exclusions.
The original controls and served reversal passed.

The integrated selected trait-declaration replays preserve the full
preceding diagnostic multisets in both profiles. The 14 additions are
covered by the ordinary fixtures. [PR #656](https://github.com/foundlings/whippy/pull/656)
merged as `f709a39495ef`. The same-tree fresh public edit gate passed
and Qew `0474mhm6h` is complete.

The full ordinary replay with `python3 scripts/scan_ui.py --write`
adds only the 14 trait declaration findings and reaches 7,363 exact
matches and 3,075 misses, with zero extras, wrong levels or failed cases.

Qew `0474mxg2v` covers direct indexing into one resolved array, slice or
Vec from a bounded range. The original controls agree with pinned Clippy,
including quiet copy and swap loops, and served edits agree with clean
scans. Both selected profiles add exactly the same 11 pinned warnings
without changing prior diagnostics. Qew `0474nt523` tracks nested indexing.
The ordinary replay reaches 7,374 exact matches and 3,064 misses, with
zero extras, level mismatches or failed cases.
[PR #658](https://github.com/foundlings/whippy/pull/658) merged as
`8dbdb231b5c5`. The same-tree public edit gate passed and Qew
`0474mxg2v` is complete.

Qew `0474nt523` covers nested standard array and vector indexing,
including diagonal reads and writes. The four added sites match pinned
Clippy messages and levels. The original controls and served reversal
passed. Both selected reports add only these sites. The ordinary replay
reaches 7,378 exact matches and 3,060 misses with zero extras, level
mismatches or failed cases.
[PR #659](https://github.com/foundlings/whippy/pull/659) merged as
`d1dffac7ed4e`; the same-tree public edit gate passed. Qew `0474nt523`
is complete.

Qew `0474oc040` matches all 12 guarded None sites in written standard
matches calls. The original pinned controls and served edit and reversal
passed, including generic function tails and quiet qualified patterns,
alternations, custom enums and the local macro control.
Both selected replays add exactly the same 12 sites and preserve all
other diagnostics. The ordinary replay reaches 7,390 exact matches and
3,048 misses with zero extras, level mismatches or failed cases.
Qew `0474owi9a` tracks the 12 other written matches invocations.
[PR #662](https://github.com/foundlings/whippy/pull/662) merged as
`6090225674d9` and passed the same-tree fresh public gate. Qew
`0474oc040` is complete.

Qew `0474owi9a` covers Boolean and discarded standard variant patterns
in written matches calls. The 12 pinned primary sites match the driver
in location, message and level. Original controls for all four enum
families and both Boolean values passed, including served edits and the
prior guarded None controls. Both selected profiles add only those
12 locations.
The ordinary replay reaches 7,402 exact matches and 3,036 misses.
There are zero remaining ordinary misses for redundant_pattern_matching
and three fewer unchecked expectations for that lint. The replay has
zero extras, level mismatches or failed cases.
[PR #663](https://github.com/foundlings/whippy/pull/663) merged as
`8fa80090ef0d`. The same-tree fresh public edit gate passed and Qew
`0474owi9a` is complete.

Qew `0474pjhd9` adds the nine pinned standard sort comparator sites for
direct unstable ordering and equivalent integer keys. Original controls
for forward and reverse order passed, including quiet asymmetric and
borrowing keys, custom sort and cmp methods, and served reversal.
Both selected profiles add only the nine pinned sites and correct the
message on the existing stable comparator.
The ordinary replay reaches 7,411 exact matches and 3,027 misses,
with zero extras, level mismatches or failed cases.

Qew `0474r0udi` covers copied integer fields and tuple projections,
owned String accessors and clones. `python3 scripts/check-sort-integer-key.py`
passed the original controls, edited projection and served reversal.
Both runs of `python3 scripts/compare-ui.py` (default and `--compat clippy`)
added only the seven expected warnings. Destructured closure parameters
and automatic fixes remain open.
`python3 scripts/scan_ui.py --write` recorded 7,418 matches and 3,020
misses with no extras, level mismatches or failed cases.

Qew `0474rhfao` pairs bindings in mirrored sort comparator patterns.
`python3 scripts/check-sort-integer-key.py` passed the original controls
and served edit reversal. The seven remaining sites in
`ui/unnecessary_sort_by.rs` matched pinned messages, levels and positions.
Rest patterns and automatic replacements remain open.
Both profiles of `python3 scripts/compare-ui.py` gained only those
seven warnings. `python3 scripts/scan_ui.py --write` reached 7,425
matches and 3,013 misses with zero extras, level mismatches or failures.

Qew `0474rx62v` covers primitive arithmetic inside `bool::then`.
`python3 scripts/check-lazy-arithmetic.py` compared nine warnings and
quiet cases with pinned Clippy and checked served operand edits and
reversal. The focused replay gained all 23 arithmetic sites in
`ui/unnecessary_lazy_eval.rs`. Constant overflow cases follow Clippy's
diagnostic behavior. No automatic replacements are emitted.
Both profiles of `python3 scripts/compare-ui.py` added exactly these
23 warnings. `python3 scripts/scan_ui.py --write` recorded 7,448 matches
and 2,990 misses with no extras, level mismatches or failed cases.

Qew `0474sc2fc` covers integer clamps written as guarded matches,
adjacent assignments and chained branches. Zero equality returning
one requires unsigned input. `python3 scripts/check-integer-clamp.py`
matched six original positives, quiet examples and served reversal.
The focused replay matched 14 new sites in `ui/manual_clamp.rs`.
Floating-point bounds and automatic replacements remain open.
Both profiles of `python3 scripts/compare-ui.py` added the same 14
warnings and corrected the wording of 16 existing clamp diagnostics.
`python3 scripts/scan_ui.py --write` recorded 7,462 matches and 2,976
misses without extras, level mismatches or failed cases.

Qew `0474ssm85` resolves f32 and f64 bounds for value branches and
nested primitive min/max calls. `python3 scripts/check-float-clamp.py`
matched six Clippy and five native sites and verified a served constant
edit and reversal in each profile. Equal bounds warn only in Clippy mode.
The focused replay gained all nine floating sites in `ui/manual_clamp.rs`.
Floating method chains and automatic replacements remain open.
Both profiles of `python3 scripts/compare-ui.py` gained only these nine
diagnostics. `python3 scripts/scan_ui.py --write` recorded 7,471 matches
and 2,967 misses with no extras, level mismatches or failed cases.

Qew `0474tp647` resolves direct supertraits and positional type arguments.
`python3 scripts/check-implied-bounds.py` matched six warnings, then five
after a type edit, and checked served results through restoration.
`python3 scripts/compare-ui.py` matched 6,187 selected sites and
`python3 scripts/compare-ui.py --compat clippy` matched 6,196, both
with zero extras. Each gained 23 sites and corrected the message at
`ui/implied_bounds_in_impls.rs:164:21`. All 24 messages matched the pin.
General normalization, where clauses and automatic fixes remain open.
`python3 scripts/scan_ui.py --write` recorded 7,494 matches and 2,944
misses. Exactly 23 sites changed, with zero extras, severity errors or
fixture failures.

Qew `0474u8va1` restored eight missing evidence variants in three test
helpers. `sh scripts/gate.sh --test whippy-resolved-rules` passed 348
tests and `sh scripts/gate.sh --test whippy-arithmetic-rules` passed two.

Qew `0474w6och` changes ordinary and selected UI staging. Default runs
remove the temporary tree on normal return and exceptions. Pass
`--keep-replay` for inspection, then remove the printed directory after
saving the necessary evidence. Forced process termination can leave a
tree behind. `python3 -m unittest discover -s scripts -p 'test_replay*.py'`
passed 11 tests, including cleanup and retention in both selected profiles.
The live `scripts/scan_ui.py --verify` run matched 7,494 sites across 943
sources with 2,944 misses. `python3 scripts/compare-ui.py` matched 6,187
sites and its `--compat clippy` run matched 6,196. All three had zero
extras and left no staging directories.

Qew `0474wyca5` applies the same cleanup to `python3 scripts/check-cache.py`
and `python3 scripts/check-cache-matrix.py`. Both passed against the release
pair and left no new scratch trees. The replay test suite passed 12 tests.
Use `--keep-replay` to retain a failed run for diagnosis.

Qew `0474vjoao` covers contiguous integer alternatives in standard
`matches!` and fixed patterns in invoked local macro arms.
`python3 scripts/check-matches-ranges.py` passed the pinned driver and
served edit comparisons. `python3 scripts/scan_ui.py --write --keep-replay`
matched 7,512 sites with 2,926 misses and no extras or level differences.
`python3 scripts/compare-ui.py --keep-replay` matched 6,205 sites in
native mode and 6,214 with `--compat clippy`. All three gained exactly 18
sites. Generated pattern fragments and fixes remain unchecked.

Qew `0474wk59r` resolves labeled breaks relative to the checked loop.
`python3 scripts/check-loop-labels.py` matched pinned Clippy and clean
reports through a label edit and restore. `sh scripts/gate.sh --test whippy-syntax-rules`
passed 326 tests on the isolated change. `python3 scripts/scan_ui.py --write --keep-replay`
matched 7,516 sites with 2,922 misses and zero extras or level changes.
`python3 scripts/compare-ui.py --keep-replay` matched 6,209 sites in native
mode and 6,218 with `--compat clippy`. All gained the same four diagnostics.
The remaining 18 ordinary never_loop misses include macros, inferred
divergence and iterator reductions.

Qew `0474x6ud9` recovered 17 Option dereference mappings and corrected
the existing message. `python3 scripts/check-option-deref.py REPORT`
verified all 18 replacements against pinned stderr and fixed source.
`python3 scripts/check-option-deref-controls.py` passed clean and served
checks at Rust 1.39 and 1.40. `sh scripts/gate.sh --test whippy-resolved-rules`
passed 349 tests. `python3 scripts/scan_ui.py --write --keep-replay` matched
7,533 sites with 2,905 misses, zero extras and no level errors.
`python3 scripts/compare-ui.py --keep-replay` matched 6,226 sites in native
mode and 6,235 with `--compat clippy`. Generated expressions and unresolved
receiver adjustments remain outside the rule.

Qew `0474zefde` covers the 17 written signed abs casts.
`python3 scripts/check-abs-casts.py REPORT` checks the exact replacements
and fixed main function. `python3 scripts/check-abs-casts-controls.py`
compares clean and served scans at Rust 1.50 and 1.51 with pinned Clippy.
`sh scripts/gate.sh --test whippy-resolved-rules` passed 350 tests.
`python3 scripts/compare-ui.py --keep-replay` matched 6,241 sites in native
mode and 6,250 with `--compat clippy`, each with zero extras. Qew
`047509o43` tracks the remaining `assert_eq!` argument on line 58.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,548 sites
with 2,890 misses, no extras, no level mismatches and no failed cases.
All 8,822 unrelated ordinary diagnostics matched the previous replay.

Qew `047509o43` covers both comparison operands of standard `assert_eq!`.
`python3 scripts/check-abs-casts.py REPORT` verified all 18 replacements
and the full fixed source. `python3 scripts/check-abs-casts-controls.py`
matched pinned Clippy and served edit reversals including a shadowing
declaration. `sh scripts/gate.sh --test whippy-resolved-rules` passed 350
tests and `sh scripts/gate.sh --test whippy-invocation-rules` passed 26.
`python3 scripts/compare-ui.py --keep-replay` matched 6,242 sites and
6,251 with `--compat clippy`, with no extras. Other macros, generated
expressions and const contexts remain outside this check.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,549 sites
with 2,889 misses. Only line 58 changed. The previous 17 fixes and all
8,822 unrelated ordinary diagnostics were unchanged.

Qew `04751hc0h` covers 15 additional manual_map sites.
`python3 scripts/check-manual-map.py REPORT` verified the pinned replacement
ranges, messages, applicability and fixed lines. The original controls in
`python3 scripts/check-manual-map-controls.py` and
`python3 scripts/check-maybe_flow.py` passed clean and served checks.
`sh scripts/gate.sh --test whippy-syntax-rules` passed 328 tests.
`python3 scripts/compare-ui.py --keep-replay` matched 6,257 native sites
and 6,266 with `--compat clippy`, with no extras. The seven remaining pinned
misses concern unit results, unsafe blocks, captures and coercions.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,564 sites
with 2,874 misses. All 15 additions matched the intended branches.
The other 8,836 diagnostics and the four previous sites in that fixture
were unchanged.

Qew `04751r87a` checks the effective option_map_unit_fn level before
suggesting a unit-returning method in manual_map.
`python3 scripts/check-manual-map.py REPORT` verified the mutable
projection at line 87 and silence at line 80.
`python3 scripts/check-manual-map-controls.py` compared scoped and CLI
levels with pinned Clippy and checked a served edit and reversal.
`sh scripts/gate.sh --test whippy-syntax-rules` passed 329 tests.
`python3 scripts/compare-ui.py --keep-replay` matched 6,258 native
sites and 6,267 with `--compat clippy`, with no extras.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,565 sites
with 2,873 misses. Only line 87 changed. The previous 19 manual_map
diagnostics in that fixture and all 8,836 other records were unchanged.

Qew `04751rh22` preserves unsafe contexts in manual_map fixes.
`python3 scripts/check-manual-map.py REPORT` verified lines 65, 71 and 76
of manual_map_option_2.rs. `python3 scripts/check-manual-map-controls.py`
matched the pinned driver and served reversal for safe and unsafe calls.
`sh scripts/gate.sh --test PACKAGE` passed 330 whippy-syntax-rules,
350 whippy-resolved-rules and 2 whippy-arithmetic-rules tests.
`python3 scripts/compare-ui.py --keep-replay` matched 6,260 native sites
and 6,269 with `--compat clippy`, each with zero extras.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,567 sites
with 2,871 misses. Lines 71 and 76 gained diagnostics and line 65 gained
only its edit. All 8,854 unrelated records were unchanged.

Qew `04751rr3x` checks captures and result adjustments in mapped blocks,
nested matches and simple vec expressions. `python3 scripts/check-manual-map.py REPORT`
verified all 28 pinned locations and the four new edits in both selected modes.
`python3 scripts/check-manual-map-controls.py` and
`python3 scripts/check-maybe_flow.py` passed driver and served edit controls.
`sh scripts/gate.sh --test whippy-syntax-rules` passed 330 tests.
`python3 scripts/compare-ui.py --keep-replay` matched 6,264 native sites
and 6,273 with `--compat clippy`, each with zero extras. The 24 previous
manual_map records and unrelated diagnostics stayed unchanged, including
under denied levels.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,571 sites
with 2,867 misses. Only the four targeted sites changed. All 8,834
unrelated records were unchanged.

Qew `04754mj8n` adds occupied and vacant HashMap branch edits.
`python3 scripts/check-map-entry.py` matched four independent Clippy
positives and five negatives, then verified served edit and reversal.
`sh scripts/gate.sh --test whippy-resolved-rules` passed 351 tests.
`python3 scripts/compare-ui.py --keep-replay` matched 6,271 native sites
and 6,280 with `--compat clippy`, each with zero extras.
`python3 scripts/check-map-entry.py REPORT LEVEL` verified seven new
edits against pinned fixed source, including under denied levels.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,578 sites
with 2,860 misses and zero extras. All 8,862 unrelated records were unchanged.

Qew `047557de0` covers direct and conditional vacant insertions.
`python3 scripts/check-map-entry.py` checked seven vacant and four
occupied/else positives plus eleven negatives against the driver and
verified clean versus served reports after key edits and restoration.
The mixed branch control requires None after a vacant insertion when
its sibling produces an Option. `sh scripts/gate.sh --test whippy-resolved-rules`
passed 351 tests. The macro at entry.rs line 126 still lacks an edit.
`python3 scripts/check-map-entry.py REPORT LEVEL` verified twelve vacant
edits. `python3 scripts/compare-ui.py --keep-replay` matched 6,282 native
sites and 6,291 with `--compat clippy`, both with zero extras.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,589 sites
with 2,849 misses. Eleven sites gained diagnostics and one gained its edit.
All 8,868 unrelated records were unchanged.

Qew `04755szgc` reports reused non-Copy keys without proposing a move.
`python3 scripts/check-map-entry.py` matched four new independent positives
and five negatives, including a competing insertion. Served scans matched
clean reports after key edits and restoration. `sh scripts/gate.sh --test PACKAGE`
passed 351 whippy-resolved-rules, 2 whippy-arithmetic-rules and 5 whippy-evidence
tests. `python3 scripts/compare-ui.py --keep-replay` matched 6,285 native
and 6,294 with `--compat clippy`, both with zero extras.
`python3 scripts/check-map-entry.py REPORT LEVEL` verified the three new
diagnostics and preserved 19 existing edits, including under denied levels.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,592 sites
with 2,846 misses and zero extras. All 23 map_entry sites matched and
8,880 unrelated records stayed unchanged. Macro edits remain partial.

Qew `04756twdf` adds grouped match guard edits.
`python3 scripts/check-collapse-guards.py REPORT LEVEL` applied eight
groups to reproduce the pinned fixed file byte for byte. Without arguments
the same script compared five positives and four negatives with the driver
and checked served edit reversal. `sh scripts/gate.sh --test whippy-syntax-rules`
passed 331 tests. `python3 scripts/compare-ui.py --keep-replay` matched
6,293 native and 6,302 with `--compat clippy`, each with zero extras.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,600 sites
with 2,838 misses and zero extras. All 8,883 unrelated records were unchanged.

Qew `04757rw2q` extends nested patterns to reference operators, independent
guards, Option None and versioned or-patterns. `python3 scripts/check-collapse-patterns.py`
matched seven positives and six negatives and verified served edit reversal.
`python3 scripts/check-collapse-guards.py`, `python3 scripts/check-control_flow.py`
and 331 tests via `sh scripts/gate.sh --test whippy-syntax-rules` passed.
`python3 scripts/compare-ui.py --keep-replay` matched 6,303 native sites
and 6,312 with `--compat clippy`, both with zero extras. The macro at
collapsible_match2.rs line 31 remains outside the written-pattern check.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,610 sites
with 2,828 misses and zero extras. All 8,891 unrelated records were unchanged.

### Borrowed Option bindings (#712, Qew 04758nkeg)

`python3 scripts/check-borrowed-question.py` matched five driver warnings,
four quiet controls and all five MaybeIncorrect replacements through a served
borrow edit and reversal. The pinned fixed source includes these changes,
but the driver requires review. `python3 scripts/check-maybe_flow.py` and
332 tests via `sh scripts/gate.sh --test whippy-syntax-rules` passed.
`python3 scripts/compare-ui.py --keep-replay` matched 6,308 native sites
and 6,317 with `--compat clippy`, both with zero extras. The five new
diagnostics were the only changes, including under denied levels.
Next queued delivery is Qew 047599x6a for explicit_counter_loop.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,615 sites
with 2,823 misses and zero extras. All 8,901 unrelated records were unchanged.

### Explicit loop counters (#714, Qew 047599x6a)

`python3 scripts/check-explicit-counter.py` compared four positive and
seven negative loops with the driver and verified served edit reversal.
The first comparison found 12 extra warnings on 11 manual copies. Reusing
the worker's contiguous copy answer removed them. The header suggestions
remain MaybeIncorrect because they leave the increment in the body.
`sh scripts/gate.sh --test whippy-resolved-rules` passed 353 tests.
`python3 scripts/compare-ui.py --keep-replay` matched 6,325 native sites
and 6,334 with `--compat clippy`, both with zero extras. All 18 headers
matched pinned stderr including denied levels. Custom iterators, aliasing
and macro expansion still need broader coverage.
`python3 scripts/check-iter_loops.py` passed all nine controls.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,632 sites
with 2,806 misses and zero extras. All 8,905 unrelated records were unchanged.
Next is #716, manual_rotate, Qew 04759ygao.

### Manual rotations (#716, Qew 04759ygao)

`python3 scripts/check-manual-rotate.py --pinned` matched all 17 edits and
the fixed source in native, Clippy compatibility and denied profiles.
The selected replay omits this file. `python3 scripts/compare-ui.py --keep-replay`
and its `--compat clippy` run left all selected records unchanged.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,647 sites with
2,791 misses, zero extras and 8,921 unchanged unrelated records.
`python3 scripts/check-manual-rotate.py` matched eight driver positives,
five negatives and a served width edit and reversal. Numeric regressions via
`python3 scripts/check-numeric_patterns.py` and 334 tests via
`sh scripts/gate.sh --test whippy-syntax-rules` passed. Macro support is
limited to simple visible field projections.

### ASCII ranges (#718, Qew 0475aiicg)

`python3 scripts/check-ascii-ranges.py --pinned` matched all 31 sites and
reproduced the fixed source for native, compatibility and denied runs.
`python3 scripts/check-ascii-ranges.py` matched eight driver positives and
eight quiet cases through a served edit and reversal. Inferred closure
parameter edits use reference layers from the worker. Arbitrary expansion
and complex patterns remain partial. `python3 scripts/check-text_patterns.py`
and 355 tests via `sh scripts/gate.sh --test whippy-resolved-rules` passed.
`python3 scripts/compare-ui.py --keep-replay` matched 6,343 native sites
and 6,352 with `--compat clippy`. Both had zero extras.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,665 sites with
2,773 misses and zero extras. All 8,925 unrelated rows stayed unchanged.
`python3 scripts/check-worker-session.py` passed reuse, isolation and recovery.
Next is #720 for never_loop, Qew 0475b3q1v.

## #720 — never_loop (0475b3q1v)

Red change `nuoplqkk` missed eight of nine original driver sites.
`python3 scripts/check-loop-divergence.py` now passes the driver comparison,
including the closure edit, reversal and both suggestion groups. The three
target fixtures produced 40 diagnostics with the denied profile. Two previous
sites in never_loop_fixable.rs are checked separately by the full replay.
`python3 scripts/check-loop-labels.py`, `python3 scripts/check-control_flow.py`
and `cargo test --locked -p whippy-syntax-rules --quiet` passed (334 Rust tests).
The worker resolves macro identity and the rule uses the original expression
type. Opaque transfers, general multipart fixes and other iterator reductions
remain partial. The query regression in `zwuuqnvt` requested five facts.
After `mkzwuvmm` it requests one. All 335 syntax tests passed on rerun.

`python3 scripts/scan_ui.py --write --keep-replay` matched 7,683 sites with
2,755 misses and zero extras. All 42 never_loop sites matched. The new
queries raised unanswered entries from 207 to 220 after a first pass of 230.
Unchecked expectations fell from 201 to 199 in batches containing never_loop
expectations. `python3 scripts/compare-ui.py --keep-replay` matched 6,361
native and 6,370 with `--compat clippy`, with zero extras. Both profiles
report nine more unresolved entries. Keep these coverage gaps visible.

Next is #722 for eager_transmute, Qew 0475bu543.

## #722 — eager_transmute (0475bu543)

Red `vlqssrvk` missed four driver sites and matched an unrelated binding.
`python3 scripts/check-eager-transmute.py` verifies exact driver diagnostics,
two-part lazy edits and served reversal. With `--pinned` all 17 edits produce
the reference lines. `python3 scripts/check-move_bits.py` and 356 tests via
`sh scripts/gate.sh --test whippy-resolved-rules` passed.
The worker compares local projections and layout constraints. Equal counts
of excluded values can hide different ranges. The single-value check covers
NonZero and supported pattern wrappers. General validity ranges, renamed
calls, complex indices and opaque expansions remain partial.
`python3 scripts/compare-ui.py --keep-replay` matched 6,377 native sites and
6,386 with `--compat clippy`. Both had zero extras.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,699 sites with
2,739 misses and zero extras. All 8,973 unrelated rows stayed unchanged.
Next is #724 for unnecessary_map_or, Qew 0475cmcb8.

## #724 — unnecessary_map_or (0475cmcb8)

`python3 scripts/check-map-or-guards.py` reproduces seven original misses
on `rukxyrkx`. The updated rule matches ten original controls and nine after
an edit, including served reversal. With `--pinned`, all 30 changes reproduce
the fixed file. `python3 scripts/check-closure_values.py`,
`python3 scripts/check-result-map-or-bool.py`,
`python3 scripts/check-ascii-ranges.py --pinned` and
`python3 scripts/check-worker-session.py` passed.
`sh scripts/gate.sh --test whippy-resolved-rules` passed 357 tests.
Comparisons require matching operands, Copy, PartialEq and no receiver
adjustment. General eager operands and generated receivers remain partial.
`python3 scripts/compare-ui.py --keep-replay` matched 6,396 native sites
and 6,405 with `--compat clippy`. Both had zero extras.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,718 sites
with 2,720 misses, zero extras and 8,979 unrelated rows unchanged.
Next is #726 for if_same_then_else, Qew 0475da100.

## Equivalent adjacent blocks (#726)

`python3 scripts/check-swapped-branches.py` reproduced six missing warnings
on `nlpkuwut`. The updated rule matches all six and five after an edit,
including served reversal. Swapped arithmetic requires primitive operands.
Loop comparisons pair local definitions and uses. General equivalence,
generated branches and secondary locations remain partial.
`python3 scripts/check-branches.py`, `python3 scripts/check-control_flow.py`
and `python3 scripts/check-worker-session.py` passed.
`cargo test --locked -p whippy-syntax-rules -p whippy-evidence -p whippy-arithmetic-rules --quiet`
passed 342 tests. `python3 scripts/compare-ui.py --keep-replay` matched
6,414 native sites and 6,423 with `--compat clippy`, both with zero extras.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,736 sites
with 2,702 misses and zero extras. All 35 if_same_then_else sites matched.
The two fixtures gained 18 exact diagnostics. The other 8,998 rows were
unchanged. Next is #728 for needless_late_init, Qew 0475dsv2j.

## Late initialization (#728)

`python3 scripts/check-late-init.py` reproduced five misses on `psxtksyz`.
Clean and served scans now match five driver warnings, four after an edit
and five on reversal. Grouped assignments must agree in order. A later
read excludes the earlier assignment from the group. The worker checks
intervening drop order and terminating macros. General name resolution,
secondary spans and fixes remain partial.
`python3 scripts/check-control_paths.py`, `python3 scripts/check-operation-guards.py`
and `python3 scripts/check-worker-session.py` passed.
`cargo test --locked -p whippy-syntax-rules -p whippy-evidence -p whippy-arithmetic-rules --quiet`
passed 343 tests. `python3 scripts/compare-ui.py --keep-replay` matched
6,431 sites and 6,440 with `--compat clippy`, both with zero extras.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,753 sites
with 2,685 misses, zero extras and 9,019 unrelated diagnostic rows unchanged.
All 25 primary sites matched. A previously unchecked expectation for this
lint is now satisfied. The worker cannot prove divergence of `inline!` in
the procedural macro fixture. Substituting its written assignments removed
the new unresolved query in an isolated scan. No procedural macro ran.
Next is #730 for legacy_numeric_constants, Qew 0475e7r9j.

## Legacy numeric constants (#730)

`python3 scripts/check-legacy-numeric.py` reproduced eight misses and
a false positive on a shadowed standard module on `kmoyvkro`. The updated
rule matches nine driver warnings, seven after changing an import to a local
constant, and nine on reversal. With `--pinned`, applying all 23 edits
reproduced the fixed file in native, compatibility and denied scans.
Cross-file aliases and generated expressions remain partial.
`python3 scripts/check-number_types.py` and
`python3 scripts/check-worker-session.py` passed.
`cargo test --locked -p whippy-syntax-rules -p whippy-evidence -p whippy-arithmetic-rules --quiet`
passed 344 tests. `python3 scripts/compare-ui.py --keep-replay` matched
6,447 sites and 6,456 with `--compat clippy`, both with zero extras.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,769 sites
with 2,669 misses, zero extras and 9,037 unrelated rows unchanged.
Three unchecked expectations cleared in the legacy numeric constants,
checked conversions and suspicious arithmetic fixtures. Next is #732
for len_zero, Qew 0475etofn.

## Length comparisons (#732)

`python3 scripts/check-len-zero.py` reproduced seven misses and one extra
under MSRV 1.46 on `volyqklr`. Eight original driver findings and two after
method removal matched clean and served scans through reversal. With
`--pinned`, all 21 edits reproduce the length comparison changes in the two
fixed files. Both literal range edits require review. Nested macro expansion
and general method stability history remain partial.
`python3 scripts/check-lengths.py` and `python3 scripts/check-worker-session.py`
passed. `cargo test --locked -p whippy-resolved-rules -p whippy-evidence --quiet`
passed 364 tests. `python3 scripts/compare-ui.py --keep-replay` matched
6,463 sites and 6,472 with `--compat clippy`, both with zero extras.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,785 sites
with 2,653 misses and zero extras. All 21 length comparisons matched
and 9,055 unrelated diagnostic rows were unchanged. The original controls
also check incomplete input with a recursive Deref target, without running
the driver on invalid Rust. Next is #734 for expect_fun_call, Qew 0475f9uaf.

## Eager expect messages (#734)

`python3 scripts/check-expect-messages.py` reproduced seven misses on
`qroupxpq`. All seven driver warnings and six after editing match clean and
served scans through reversal on `ymzyqknv`. With `--pinned`, applying
18 machine edits reproduces the fixed file. Identity queries account for
later block-local format declarations. Mixed macros, expansion-only calls
and custom string adapters remain partial.
`python3 scripts/check-closure_values.py` and `python3 scripts/check-worker-session.py`
passed. `cargo test --locked -p whippy-resolved-rules -p whippy-evidence --quiet`
passed 364 tests. `python3 scripts/compare-ui.py --keep-replay` matched
6,478 sites and 6,487 with `--compat clippy`, both with zero extras.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,800 sites
with 2,638 misses and zero extras. The 15 additions were all expect messages.
All 9,073 unrelated rows were unchanged. Next is #736 for manual_filter,
Qew 0475fpj2h.

## Option filters (#736)

`python3 scripts/check-manual-filter.py` reproduced four misses on
`olovtwpt`. Seven original warnings and six after editing now match the
driver through served reversal on `tkmvktqp`. With `--pinned`, all 21 sites
match, 20 edits reproduce the fixed file and the comment-sensitive edit
requires review. Implicit reference receivers, coercions, complex captures
and expansions remain partial. `python3 scripts/check-maybe_flow.py`
and `python3 scripts/check-worker-session.py` passed.
`cargo test --locked -p whippy-syntax-rules -p whippy-resolved-rules -p whippy-evidence -p whippy-arithmetic-rules --quiet`
passed 703 tests.
`python3 scripts/compare-ui.py --keep-replay` matched 6,493 sites and
6,502 with `--compat clippy`, both with zero extras.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,815 sites
with 2,623 misses and zero extras. All 9,085 unrelated rows were unchanged.
Next is #738 for manual_ignore_case_cmp, Qew 0475g4m3t.

## ASCII comparisons (#738)

`python3 scripts/check-ascii-comparisons.py` reproduced seven misses on
`xrmyntxo`. Nine driver warnings and eight after editing matched clean and
served scans through reversal on `yuzsqrwz`. With `--pinned`, all 51 edits
reproduce the fixed file. Expansion-only comparisons and unresolved receivers
remain partial. `python3 scripts/check-ascii-literal.py` and
`python3 scripts/check-text_patterns.py` passed.
`cargo test --locked -p whippy-resolved-rules -p whippy-evidence -p whippy-arithmetic-rules --quiet`
passed 366 tests. `python3 scripts/compare-ui.py --keep-replay` matched
6,508 sites and 6,517 with `--compat clippy`, both with zero extras.
`python3 scripts/check-worker-session.py` passed.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,830 sites
with 2,608 misses and zero extras. All 9,070 unrelated rows were unchanged.
Next is #740 for manual_unwrap_or, Qew 0475gimbs.

## Option and Result fallbacks (#740)

`python3 scripts/check-unwrap-fallbacks.py` reproduced six misses on
`twvoqqxp`. On `nmyzntpw` the expanded controls match seven driver
warnings and six after adding a later use of a non-Copy Result. Reversing
the edit restores the warning in the served scan. Inferred string bindings
and explicitly typed reference contexts have separate controls.
With `--pinned`, all nine Option and 11 Result edits reproduce the fixed
file. Complex constants, indirect ownership and expanded branches remain
partial.
`python3 scripts/check-maybe_flow.py`, `python3 scripts/check-manual-filter.py`
and `python3 scripts/check-worker-session.py` passed.
`cargo test --locked -p whippy-syntax-rules -p whippy-resolved-rules -p whippy-evidence -p whippy-arithmetic-rules --quiet`
passed 703 tests. `python3 scripts/compare-ui.py --keep-replay` matched
6,523 sites and 6,532 with `--compat clippy`, both with zero extras.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,845 sites
with 2,593 misses and zero extras. All 9,116 unrelated rows were unchanged.
Next is #742 for question_mark, Qew 0475h1f54.

## Question mark propagation (#742)

`python3 scripts/check-question-propagation.py` matched 11 driver warnings
and 10 after an edit. Reversal restored the original served diagnostics.
With `--pinned`, 47 primary and four companion sites matched, including
14 new edits. General macro expansion remains partial.
`python3 scripts/check-worker-session.py` passed recovery checks.
`cargo test --locked -p whippy-syntax-rules -p whippy-resolved-rules -p whippy-evidence -p whippy-arithmetic-rules --quiet`
passed 703 tests. `python3 scripts/compare-ui.py --keep-replay` matched
6,537 sites and 6,546 with `--compat clippy`, both with zero extras.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,859 sites
with 2,579 misses and zero extras. All 9,099 unrelated rows were unchanged.
Next is #744 for unnecessary_cast, Qew 0475hqj2t.

## Cast receivers (#744)

`python3 scripts/check-cast-receivers.py` matched 14 original and 13
edited driver sites and their correction groups. Native and compatible
served scans agreed with clean scans through reversal. With `--pinned`,
72 primary sites and two companion sites matched by location, message
and severity in three profiles. Applying the 14 new edits matched the
fixed lines. A block preserves a borrowed temporary. Dereference and
unary receivers keep grouping. General expansion and pointer fixes
remain partial.
`cargo test --locked -p whippy-resolved-rules -p whippy-invocation-rules --quiet`
passed 385 tests. `python3 scripts/compare-ui.py --keep-replay` matched
6,551 sites and 6,560 with `--compat clippy`, both with zero extras.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,873 sites
with 2,565 misses and zero extras. All 9,090 unrelated rows were unchanged.
Next is #746 for checked unwraps, Qew 0475ivqcx.

## Checked unwraps (#746)

`python3 scripts/check-checked-unwrap.py` matched seven driver warnings
and six after changing a sibling assignment to a write to the guarded
field. Both served profiles matched their clean reports through reversal.
With `--pinned`, all 44 sites across four inputs matched by start, level
and multiplicity. The 13 new messages matched pinned stderr. General
macro expansion, complex mutations and automatic edits remain partial.
`cargo test --locked -p whippy-syntax-rules -p whippy-resolved-rules -p whippy-evidence -p whippy-arithmetic-rules --quiet`
passed 703 tests. `python3 scripts/check-worker-session.py` passed.
`python3 scripts/compare-ui.py --keep-replay` matched 6,564 sites and
6,573 with `--compat clippy`, both with zero extras.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,886 sites,
with 2,552 misses and zero extras. All 9,133 unrelated rows were unchanged.
Next is #748 for needless_borrow, Qew 0475jkudp.

## Shared reference patterns and trait receivers

For #748 (Qew 0475jkudp), `python3 scripts/check-borrow-pattern.py`
matched seven initial and six edited driver warnings, including grouped
fixes, in clean and served scans through reversal. With `--pinned`, all
44 sites matched across three profiles. The 13 new fixes reproduced the
pinned source edits. A shared receiver check excludes by-value conversions
that can switch trait implementations. General expansion remains partial.
`python3 scripts/check-needless-borrow.py`,
`python3 scripts/check-borrow-receivers.py` and
`python3 scripts/check-worker-session.py` passed.
`python3 scripts/compare-ui.py --keep-replay` matched 6,564 sites and
6,573 with `--compat clippy`, both with zero extras. This narrower suite
contains 28 of the 31 previous borrow sites.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,899 sites,
with 2,539 misses and zero extras. All 9,146 unrelated rows and the
762 coverage gaps were unchanged. The worker skips edits when a macro
supplies a dereference without a corresponding written source range.
Next is #750 for assertion macros in eq_op, Qew 0475k9i62.

## Equal arguments in standard assertions

For #750 (Qew 0475k9i62), `python3 scripts/check-equal-assertions.py`
matched 12 initial warnings and 11 after an edit. Clean and served scans
agreed through reversal in native and compatible modes. With `--pinned`,
all 12 sites matched in three profiles including local template positions.
`python3 scripts/check-eq-op-written.py` and
`python3 scripts/check-scalar-equal.py` passed. The separate
`python3 scripts/check-equal.py` excludes the driver finding on line 51
even though Whippy reports it. Track that correction in #752, Qew 0475m9j6k.
`python3 scripts/compare-ui.py --keep-replay` matched 6,564 sites and
6,573 with `--compat clippy`, both with zero extras. The smaller comparison
suite does not include the assertion fixture.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,911 sites
with 2,527 misses and zero extras. All 9,190 unrelated rows were unchanged.
Three unchecked expectations cleared in double_parens, format_args and
format_in_format_args_unfixable. Removing only the eq_op expectations
from temporary copies exposed five findings across the three files.

## Typed equality control

For #752 (Qew 0475m9j6k), `python3 scripts/check-equal.py` now compares
all 17 pinned driver diagnostics directly with zero misses or extras.
Isolated copies that removed line 51 or changed its severity to warning
both exited 1 naming line 51. The Rust implementation and fixture are unchanged.

## Delayed iterator cloning

For #755 (Qew 0475movgk), `python3 scripts/check-eager-clone.py`
matched eight initial and seven edited warnings including machine edits.
Clean and served diagnostics agreed through reversal in both modes.
With `--pinned`, all 14 sites matched across three profiles and the 12
new edits reproduced pinned fixed source. Take and skip still have no edits.
`python3 scripts/check-iter_streams.py` matched ten iterator findings.
`python3 scripts/compare-ui.py --keep-replay` matched 6,576 sites and
6,585 with `--compat clippy`, both with zero extras.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,923 sites
with 2,515 misses and zero extras. All 9,200 unrelated rows were unchanged.
Next is #756 for manual_unwrap_or_default, Qew 0475mwveu.

## Default fallbacks

For #756 (Qew 0475mwveu), `python3 scripts/check-unwrap-default.py`
matched eight initial and seven edited warnings. Clean and served scans
agreed through reversal in native and compatible modes. With `--pinned`,
15 diagnostics matched in three profiles and the 12 new edits matched
driver ranges, text and applicability. The unconstrained parse suggestion
is Unspecified. Explicit Some/None matches still lack edits.
`python3 scripts/check-maybe_flow.py` and
`python3 scripts/check-unwrap-fallbacks.py` passed.
`python3 scripts/compare-ui.py --keep-replay` matched 6,588 sites and
6,597 with `--compat clippy`, both with zero extras.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,935 sites
with 2,503 misses and zero extras. All 9,211 unrelated rows were unchanged.
Two unchecked expectations cleared. Removing the default lint expectations
from temporary copies exposed match_result_ok lines 7 and 12 and
useless_conversion_try line 49.
Next is #758 for option_map_unit_fn, Qew 0475nabac.

## Discarded Option maps (#758)

Qew 0475nabac. Red lulwpnql and green nxxwuvuv.
`python3 scripts/check-option-unit.py` verified six warnings, five after
using one result and six after reversal in both served modes. The
`--pinned` run checked 29 diagnostics including twelve new statement
edits against the driver. Existing unit closures still lack fixes.
`python3 scripts/check-unit_calls.py` passed.
`python3 scripts/compare-ui.py --keep-replay` matched 6,600 sites
and 6,609 with `--compat clippy`, both with zero extras. All 7,348
unrelated native rows and 7,357 compatible and denied rows were unchanged.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,947 sites
with 2,491 misses and zero extras. All 9,209 unrelated rows were unchanged.
Next is #760 for iter_out_of_bounds, Qew 0475ntd75.

## Iterator bounds (#760)

Qew 0475ntd75. Red vplnpkso and green yttqwsyq.
`python3 scripts/check-iter-bounds.py` matched eight warnings, seven
after edit and eight after reversal in both served profiles. The repeated
array at exact length stayed quiet. Textual macro scope distinguished
standard vec calls from a later local macro.
`python3 scripts/check-iter_streams.py` matched ten findings.
`python3 scripts/compare-ui.py --keep-replay` matched 6,611 sites and
6,620 with `--compat clippy`, both with zero extras.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,958 sites
with 2,480 misses and zero extras. All 14 pinned iterator warnings matched
by primary start, message and level. All 9,235 unrelated rows were unchanged.
Next is #762 for min_max, Qew 0475o8a77.

## Constant min and max results (#762)

Qew 0475o8a77. Initial red qvprtlop and implementation syyzksto.
The native replay exposed one more miss for a float without a decimal
point. Red yoruonsm and green syxprxkq cover that spelling.
`python3 scripts/check-min-max-bounds.py` matched ten warnings, nine
after edit and ten on reversal in both served profiles.
`python3 scripts/check-range_math.py` passed.
`python3 scripts/compare-ui.py --keep-replay` matched 6,622 sites
and 6,631 with `--compat clippy`, both with zero extras. The two retained
integer warnings now use the exact pinned message.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,969 sites
with 2,469 misses and zero extras. All 13 pinned min_max warnings matched
by start, level and message. All 9,247 unrelated rows were unchanged.
Next is #764 for wrong_self_convention, Qew 0475opj2t.

## Receiver conventions (#764)

Qew 0475opj2t. Red wkxwonqm and green qzlostlz.
`python3 scripts/check-self-convention.py` matched seven warnings, six
after edit and seven after reversal in both served profiles. Derived
and manual Copy, Copy-bound traits and trait impl overrides stayed quiet.
`python3 scripts/check-trait_methods.py` matched eight initial and six
edited diagnostics. `python3 scripts/compare-ui.py --keep-replay`
matched 6,633 sites and 6,642 with `--compat clippy`, both with zero extras.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,980 sites,
2,458 misses and zero extras. All 13 retained receiver rows and 9,247
unrelated rows stayed unchanged. One unchecked expectation cleared.
Removing just the wrong_self_convention expectation in a temporary
copy of ui/as_ptr_cast_mut.rs exposed the receiver on line 13.
Next is #766 for transmute_ptr_to_ref, Qew 0475p6020.

## Pointer wrappers (#766)

Qew 0475p6020. Red ovsktotv and green msvvzptz.
`python3 scripts/check-wrapped-pointer.py` matched eight warnings and
edits, seven after hiding one field and eight on reversal in both profiles.
`python3 scripts/check-transmute_refs.py` passed.
`python3 scripts/compare-ui.py --keep-replay` matched 6,644 sites and
6,653 with `--compat clippy`, both with zero extras. All eleven new
suggestions matched pinned driver ranges, text and applicability,
including Rust 1.37 casts and the wide pointer requiring review.
`python3 scripts/scan_ui.py --write --keep-replay` matched 7,991 sites,
2,447 misses and zero extras. The 30 existing pointer diagnostics and
9,241 unrelated rows stayed unchanged. Private field line 86 stayed quiet.
Next is #768 for impossible_comparisons, Qew 0475pmp5a.

## Ordered bounds (#768)

Qew 0475pmp5a. Controls oxtwolyv and luytlnom, implementation zoxvwswy.
The first replay produced four extra range warnings on float disjunctions.
Control pqrmtkwk and fix vqtswymp keep that rule on integer bounds.
`python3 scripts/check-impossible-bounds.py` matched 11 warnings, 10 after
relaxing a bound, then 11 on reversal in both served profiles.
`python3 scripts/check-operators.py` matched 38 and 29 diagnostics.
`python3 scripts/compare-ui.py --keep-replay` matched 6,654 sites and
6,663 with `--compat clippy`, both with zero extras. Native, compatible
and denied reports preserved every unrelated diagnostic.
`python3 scripts/scan_ui.py --write --keep-replay` matched 8,001 sites,
2,437 misses and zero extras. All 19 impossible comparison sites matched,
including ten new warnings with pinned messages and no suggestions.
The remaining 9,273 diagnostic rows stayed unchanged.

## Projected borrows (#771)

Qew 0475qkv0k. Controls yptznomw and kxnqvtom, implementation klxuqzlo.
`python3 scripts/check-projected-borrows.py` matched eight warnings and
edits, seven after removing one borrow and eight on reversal in both
profiles. A shared union read keeps the field. An immediate mutable
adjustment requires an explicit dereference. Delayed mutable access stays
quiet. `python3 scripts/check-ownership.py` matched 17 and eight.
`python3 scripts/compare-ui.py --keep-replay` matched 6,664 sites and
6,673 with `--compat clippy`, both with zero extras. All ten new edits
matched pinned ranges, replacement text and applicability. The 7,423
unrelated native rows and 7,432 compatible and denied rows stayed unchanged.
`python3 scripts/scan_ui.py --write --keep-replay` matched 8,011 sites,
2,427 misses and zero extras. All 18 starts in deref_addrof.rs matched,
with eight existing and 9,284 unrelated diagnostics unchanged.
Next is #772 for unsigned NonZero operators, Qew 0475qvc47.

## Unsigned NonZero operators (#772)

Qew 0475qvc47. Control nzxvxpux, implementation ssxurklv.
`python3 scripts/check-nonzero-operators.py` matched six warnings and
edits, five after lowering the assignment MSRV and six on reversal in
both profiles. `python3 scripts/check-number_types.py` matched nine
existing numeric controls.
`python3 scripts/compare-ui.py --keep-replay` matched 6,674 sites and
6,683 with `--compat clippy`, both with zero extras. All ten new grouped
edits matched the driver. Eight are machine applicable and two require
review because the removal would delete a comment. The driver comparison
omitted unrelated procedural macro imports and the with_span invocation,
preserving line numbers. The pinned scan used the original files.
`python3 scripts/scan_ui.py --write --keep-replay` matched 8,021 sites,
2,417 misses and zero extras. All 39 primary starts matched, with 29
prior and 9,273 unrelated diagnostics unchanged.
Next is #774 for written slice size calculations, Qew 0475r76f3.

## Slice byte counts (#774)

Qew 0475r76f3. Controls uulrqqqx and snqvmtrn, implementation syummotn.
`python3 scripts/check-slice-bytes.py` matched seven warnings and edits,
six after changing one element type and seven on reversal in both modes.
A shadowed receiver no longer receives an edit. Saved lengths require an
immutable local still visible at the multiplication. The control for
`python3 scripts/check-sequence_calls.py` passed.
The selected suite omits this fixture. `python3 scripts/compare-ui.py
--keep-replay` matched 6,674 sites and 6,683 with `--compat clippy`.
All 7,451 native and 7,460 compatible and denied rows stayed unchanged.
`python3 scripts/scan_ui.py --write --keep-replay` matched 8,030 sites,
2,408 misses and zero extras. All nine new edits matched the pinned
driver with external macro lines blanked for the driver comparison.
Line 64 and 9,311 unrelated diagnostics stayed unchanged. The original
fixture still misses the external macro receiver on line 44.
Next is #776 for field reassignments, Qew 0475rm4g1.

## Default field assignments (#776)

Qew 0475rm4g1. Control yuytyxyw and implementation xrkkolll.
`python3 scripts/check-default-fields.py` matched five warnings, four
after making the RHS read the binding and five on reversal in both
profiles. `python3 scripts/check-container_idioms.py` passed nine
collection controls and map_uses. One focused test passed with
`cargo test --release --locked -p whippy-resolved-rules --lib field_reassign_with_default`.
`python3 scripts/compare-ui.py --keep-replay` matched 6,684 sites and
6,693 with `--compat clippy`, both with zero extras. All 7,450 unrelated
native rows and 7,459 compatible and denied rows stayed unchanged.
`python3 scripts/scan_ui.py --write --keep-replay` matched 8,040 sites,
2,398 misses and zero extras. All eleven field assignments matched the
pinned starts and messages without edits. The driver comparison blanked
unrelated procedural macros while preserving line numbers. The original
scan preserved line 57 and 9,320 unrelated diagnostics.
The ledger review is recorded at the top of this file.

## Entry defaults (#778)

Qew 0475ry76f. Red xkpoqlnt and green slupwvoo.
`python3 scripts/check-entry-defaults.py` compared eight suggestions,
seven after a nonempty insertion and eight after reversal in both modes.
`cargo test --release --locked -p whippy-resolved-rules --lib unwrap_or_default`
passed two controls. `python3 scripts/compare-ui.py --keep-replay` matched
6,694 sites and 6,703 with `--compat clippy`, both with zero extras.
The selected native, compatible and denied reports retained every prior
diagnostic. All ten new method edits match the pinned driver.

`python3 scripts/scan_ui.py --write --keep-replay` reached 8,050 ordinary
matches, 2,388 misses and zero extras. The 36 default fallback sites include
seven new `or_default()` and three new `unwrap_or_default()` edits. The
other 9,331 diagnostic rows stayed identical to the #776 checkpoint.

## Manifest priority controls (#291)

Qew 04716h84j. Red yurkknzp and green rrorsqky.
`python3 scripts/check-version_policy.py` matched both conflict sites at
14:1 and 18:1. Bare clippy-driver emits errors. Cargo applies the package
all-group warning level. Explicit deny gives two errors and allow gives
zero findings. Both profiles matched fresh reports through all five
manifest states for each policy. Suppressed native output still carries
configuration gaps and exits 3. The shared status validator passed all
five tests in `python3 -m unittest discover -s scripts -p test_nagz_differential.py`.
