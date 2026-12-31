# Reproducing the comparisons

Build both release binaries as in the README and create scratch with `mkdir -p scratch`. The standalone comparison on rustc 1.100.0 uses these commands.

| Command | Matched | Missed | Extra |
|---|---:|---:|---:|
| `python3 scripts/compare-ui.py` | 5527 | 1615 | 0 |
| `python3 scripts/compare-ui.py --compat clippy` | 5536 | 1606 | 0 |
| `python3 scripts/check-decision-guards.py` (original) | 15 | 0 | 0 |
| `python3 scripts/check-decision-guards.py` (edited) | 18 | 0 | 0 |
| `python3 scripts/check-index-context.py` (two targets, four settings combinations) | 53 | 0 | 0 |
| `python3 scripts/check-template-fields.py` | 3 | 0 | 0 |
| `python3 scripts/check-profile-forwarding.py` (mixed lifetimes, Clippy profile) | 3 | 0 | 0 |
| `python3 scripts/check-profile-forwarding.py` (Clippy profile) | 5 | 0 | 0 |
| `python3 scripts/check-profile-casts.py` (Clippy profile) | 11 | 0 | 0 |
| `python3 scripts/check-macro-reexports.py` (export paths) | 10 | 0 | 0 |
| `python3 scripts/check-iterator-arguments.py` | 15 | 3 | 0 |
| `python3 scripts/check-borrow-receivers.py` (mutable union projections) | 4 | 0 | 0 |
| `python3 scripts/check-borrow-receivers.py` (built-in adjustments only) | 9 | 0 | 0 |
| `python3 scripts/check-nested-lifetimes.py` (borrowed trait objects) | 3 | 0 | 0 |
| `python3 scripts/check-nested-lifetimes.py` | 17 | 0 | 0 |
| `python3 scripts/check-primitive-methods.py` | 6 | 0 | 0 |
| `python3 scripts/check-map-identity.py` | 11 | 0 | 0 |
| `python3 scripts/check-method-forwarding.py` | 6 | 0 | 0 |
| `python3 scripts/check-field-names.py` | 8 | 0 | 0 |
| `python3 scripts/check-conditions.py` | 8 | 0 | 0 |
| `python3 scripts/check-qualified-clone.py` | 15 | 0 | 0 |
| `python3 scripts/check-sign-arithmetic.py` | 12 | 0 | 0 |
| `python3 scripts/check-forwarding.py` (independent shared inputs) | 2 | 3 | 0 |
| `python3 scripts/check-forwarding.py` (immediate calls) | 3 | 0 | 0 |
| `python3 scripts/check-forwarding.py` (borrowed function items) | 2 | 0 | 0 |
| `python3 scripts/check-forwarding.py` (static Option fallbacks) | 2 | 0 | 0 |
| `python3 scripts/check-forwarding.py` (empty vector closures) | 3 | 0 | 0 |
| `python3 scripts/check-forwarding.py` (Iterator::reduce) | 3 | 0 | 0 |
| `python3 scripts/check-forwarding.py` (borrowed zero-argument callbacks) | 4 | 0 | 0 |
| `python3 scripts/check-forwarding.py` (borrowed generic callbacks) | 4 | 0 | 0 |
| `python3 scripts/check-error-mapping.py` | 2 | 0 | 0 |
| `python3 scripts/check-record-updates.py` | 3 | 0 | 0 |
| `python3 scripts/check-variant-tuples.py` | 3 | 0 | 0 |
| `python3 scripts/check-forwarding.py` | 9 | 0 | 0 |
| `python3 scripts/check-enum-casts.py` | 8 | 0 | 0 |
| `python3 scripts/check-equal.py` (primitive path operands) | 16 | 0 | 0 |
| `python3 scripts/check-cast-widths.py` (direct casts) | 23 | 0 | 0 |
| `python3 scripts/check-sign-loss.py` (unchecked extraction) | 4 | 5 | 0 |
| `python3 scripts/check-sign-loss.py` (standard extraction chains) | 4 | 0 | 0 |
| `python3 scripts/check-sign-loss.py` | 11 | 0 | 0 |
| `python3 scripts/check-bounds.py` (array sites and level controls) | 14 | 0 | 0 |
| `python3 scripts/check-lifetimes.py` | 9 | 0 | 0 |
| `python3 scripts/check-generic-by-value.py` (inline bounds) | 9 | 0 | 0 |
| `python3 scripts/check-debug-borrows.py` | 4 | 0 | 0 |
| `python3 scripts/check-needless-borrow.py` | 27 | 0 | 0 |
| `python3 scripts/check-replay.py` (integer division in itoa and arrayvec) | 3 | 0 | 0 |
| `python3 scripts/check-derives.py` | 2 | 0 | 0 |
| `python3 scripts/check-panic-context.py` (exemptions enabled) | 5 | 0 | 0 |
| `python3 scripts/check-panic-context.py` (exemptions disabled) | 9 | 0 | 0 |
| `python3 scripts/check-numeric-fallback.py` (independent vector elements) | 5 | 0 | 0 |
| `python3 scripts/check-numeric-fallback.py` (independent literals) | 14 | 0 | 0 |
| `python3 scripts/check-numeric-fallback.py` (inferred closure results) | 2 | 0 | 0 |
| `python3 scripts/check-numeric-fallback.py` (independent method arguments) | 2 | 0 | 0 |
| `python3 scripts/check-numeric-fallback.py` (independent constructor fields) | 4 | 0 | 0 |
| `python3 scripts/check-numeric-fallback.py` (literal matches) | 6 | 0 | 0 |
| `python3 scripts/check-module-files.py` (both layout rules across original and pinned targets) | 11 | 0 | 0 |
| `python3 scripts/check-map-fallback.py` | 12 | 0 | 0 |
| `python3 scripts/check-string-slice.py` (six original and four pinned sites) | 10 | 0 | 0 |
| `python3 scripts/check-custom-index.py` | 5 | 0 | 0 |
| `python3 scripts/check-integer-casts.py` (direct) | 16 | 0 | 0 |
| `python3 scripts/check-integer-casts.py` (reductions) | 5 | 1 | 0 |
| `python3 scripts/check-integer-casts.py` (literal reductions and mask order) | 7 | 5 | 0 |
| `python3 scripts/check-integer-casts.py` (min and clamp) | 7 | 1 | 0 |
| `python3 scripts/check-division.py` (synthetic, grouped and pinned, excluding the separate level check) | 20 | 0 | 0 |
| `python3 scripts/check-indexing.py` | 14 | 0 | 0 |
| `python3 scripts/check-iterator.py` | 11 | 0 | 0 |
| `python3 scripts/check-float-casts.py` (float and chained integer cases) | 17 | 0 | 0 |
| `python3 scripts/check-template-casts.py` (runtime widening) | 3 | 0 | 0 |
| `python3 scripts/check-template-casts.py` (combined sign and truncation levels) | 8 | 0 | 0 |
| `python3 scripts/check-template-casts.py` (float and integer template sites) | 11 | 0 | 0 |
| `python3 scripts/check-lossless.py` | 14 | 0 | 0 |
| `python3 scripts/check-identity.py` | 11 | 0 | 0 |
| `python3 scripts/check-wrapping.py` | 20 | 0 | 0 |
| `python3 scripts/check-widening.py` | 13 | 0 | 0 |
| `python3 scripts/check-nested-arithmetic.py` | 9 | 0 | 0 |
| `python3 scripts/compare-live.py` (Clippy driver, all names) | 41 | 1 | 0 |
| `python3 scripts/check-integer-operator-methods.py` (direct core integer calls only) | 12 | 0 | 0 |
| `python3 scripts/check-integer-methods.py` | 16 | 0 | 0 |
| `python3 scripts/check-macros.py` | 23 | 0 | 0 |
| `python3 scripts/check-resolved.py` | 23 | 0 | 0 |
| `python3 scripts/check-async-trait.py` | 42 | 0 | 0 |

The iterator comparison checks six candidate removals in the standalone `iterator_obligations.rs` control. The reference driver accepts two. Whippy reports both and skips the four invalid replacements. Clippy warns on three of those invalid replacements (lines 26, 27 and 36), counted as misses above. Each produces E0308 when the conversion is removed. This substitution test runs only on the control, outside Whippy.

The borrow comparison checks tuple fields independently. It includes a custom `unwrap_or` with a declared reference tuple, a generic lookalike, and mixed reference depths in nonfirst function and method arguments.

The min and clamp row includes one intentional difference. Clippy warns on `x.clamp(-128, 127) as i8`. Whippy checks both inclusive endpoints and reports only values that can fall outside the destination range.

The literal reduction control checks exact results. Five Clippy warnings or errors concern values that fit in u8. Two also occur at `ui/cast.rs` lines 566 and 569, where `256 & 999999u64` yields 0 and `255 % 999999u64` yields 255. They remain counted as misses in the UI table. The live control requires silence there and a diagnostic for each neighboring lossy case.

The one parameter reduction difference is intentional. Clippy warns about `(x % 256) as u8` for a `u32` input. Whippy computes a maximum of 255 and stays quiet. The same check requires a warning for modulus 257 and tests invalid divisors, oversized shifts and an overloaded operator separately.

The same macro script checks statement and function levels separately. Six diagnostics agree. For `matches!`, Whippy honors both local denies as errors and both allows as suppressions. Clippy reports all four as crate-level warnings. The control expects eight Whippy diagnostics and ten Clippy diagnostics across `vec!` and `matches!`.

The UI comparison matches all 39 directly written fixed-width widening casts in `ui/cast_lossless_integer.rs`. The macro cast at line 159 also matches. The live template comparison checks repeated calls, denied widening and constants introduced by nested expansions. Eleven direct identity conversions match in `ui/useless_conversion.rs`. Sixteen more sites match redundant iterator conversions. Generic argument bounds and conversion function items still need analysis. The live checks compare primary locations with multiplicity and exercise negative controls for constant contexts, type aliases, generic arguments and unrelated methods.

The UI check covers 21 standard indexing and slicing sites including both ranges on line 114. All three local custom index controls at lines 163, 167 and 171 match. Each has an applicable inherent get returning Option. In `ui/cast.rs` the float rule covers nine direct casts and the same-file macro definition at line 538. Ten integer sites also match, including the outer cast at line 68. Both casts have the same start location. Fieldless enum values account for five additional possible truncations and explicit variants account for two definite truncations. The integer template check covers literals and primitive limits, including sign loss at line 532 and the narrowing of `u32::MAX` at line 535. Computed macro operands and data-carrying enums remain outside this check. The template control also checks two direct and two macro findings enabled by individual and group attributes. Unannotated truncations stay quiet. Templates with generated lint-level scopes are conservatively skipped.

The arithmetic control `python3 scripts/check-lint.py arithmetic_side_effects` compares nine primary locations and quiet counterparts. The UI comparison requires all 131 pinned arithmetic sites at their exact primary locations, including multiplicity. Run `cargo test --offline --release -p whippy-worker extended_float_widths` after creating scratch to check direct and borrowed f16 and f128 against f32 and f64. These typed controls use the worker without compiling the fixture. The integer method control compares location multisets from a single binary target. It distinguishes direct constants from local bindings and checks custom methods with the same names.

Live ordinary and selected corpus runs copy the scanner and its sibling worker into a private directory and print both SHA-256 digests. Compare those digests when reproducing a report.

UI scores use pinned Clippy stderr for selected names and preserve duplicate primary sites. A synthetic workspace cannot reproduce every auxiliary crate, feature or harness. The live comparison uses the current driver on corpus/control/main.rs. Read comparison.json in the printed directory. Never combine these populations or infer parity from a quiet run.

The record update check compares ordinary, shorthand and aliased literals at the base expression. It also runs Whippy on unfinished code with duplicate and unresolved fields alongside a valid positive control.

The generic by-value comparison checks both mixed bound orders and distinguishes reference implementations by type argument. It checks aliased standard Borrow and RangeBounds against same-named local traits. Copy types and ownership transfers stay quiet.

`python3 scripts/check-lint.py needless_pass_by_value match_same_arms must_use_candidate large_enum_variant collapsible_if dropping_copy_types too_many_arguments` checks selected locations in synthetic packages. The tuple controls check direct and nested generic fields, the exact threshold and balanced payloads. Whippy uses complete layouts when available and visits at most 256 parts per field for generic estimates. `python3 scripts/check-changed-types.py` compares affected enum diagnostics to Clippy. It also checks an untouched dependent, configuration changes, E0063 and an unmet expectation.

For timings set `WHIPPY_TRACE=1` and use `/usr/bin/time -l` on macOS. Record toolchain, changed path count, CPU, elapsed time, peak RSS, diagnostics and gaps. Compare identical inputs with a fresh WHIPPY_CACHE_DIR and on reuse. Worker phase times overlap across threads. A traversal-only run omits inference and policy evaluation.

## Generic borrow lookup

For #463 the test `lookup_requires_a_candidate_argument` measured 100
expensive lookups before filtering and zero afterwards on 100 ineligible
calls. The direct Copy borrow and Command array each retain one lookup
and one warning. Reproduce with `cargo test --release --locked -p whippy-syntax-rules --lib lookup_requires_a_candidate_argument`.

Use the published Syn 3.0.10 source (revision
`97ec37dda8a893a460066da694fd1eb7cb30538a`, Cargo.lock SHA-256
`a520598f761ea734d76b2f256a5a44d5116018c3b5ea86ee6aee8f6c00e83b77`)
outside the workspace. Build whippy and whippy-worker in release mode
with Rust 1.100 and run three separate processes per revision.

```sh
WHIPPY_METRICS=1 WHIPPY_CACHE_DIR="" WHIPPY_THREADS=2 RAYON_NUM_THREADS=2 \
  RUSTUP_TOOLCHAIN=1.100 CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=4 \
  CARGO_TARGET_DIR="$PWD/target" target/release/whippy "$syn" --message-format=json
```

| Revision | Wall seconds | Summed extraction seconds |
| --- | --- | --- |
| b75d4a34 | 61.29, 60.90, 62.64 | 65.55, 64.58, 66.57 |
| Filtered | 55.70, 64.53, 106.36 | 53.11, 68.78, 120.37 |

All six JSON reports agreed, with 69 diagnostics and 37 configuration
gaps. The scanner summed 80 extractions across threads, so extraction
time can exceed elapsed time. Median elapsed time rose from 61.29 to
64.53 seconds. Whippy ran serially but another project's tests overlapped
the slowest sample. These results establish no end-to-end speedup.

## Scanner traversal metrics

Set `WHIPPY_METRICS=1` to emit a `whippy.scanner.v1` JSON record
on standard error for an action that traverses sources. `traversal_ns`
measures elapsed module-walk time, including repeated walks within
one action. `read_hash_ns`, `parse_ns` and `fact_extraction_ns` sum
elapsed time across parallel tasks, so they can exceed wall time.
`source_visits` counts read requests, `reads` counts successful reads,
and `parse_attempts` includes unsuccessful parses. `fact_extractions`
counts syntax extraction after a successful parse or recovery.
`cache_hits` counts requests that reuse a successful extraction from
the current or preceding traversal. This record carries no file paths.
Run `python3 scripts/check-scanner-metrics.py` with release binaries to
check the counters and diagnostic equality. On an idle host, add
`--measure` to record three alternating samples per mode, with elapsed
time and peak RSS.

On the two-module smoke fixture, `python3 scripts/check-scanner-metrics.py
--measure` on change `ktzuyoqr` produced the following observations.
No other Whippy scan or Rust build was active. The host still had
other applications running. All six reports matched byte for byte.

| Metrics | Wall time for each sample (ms) | Peak RSS range (bytes) |
| --- | --- | --- |
| Disabled | 67.67, 70.42, 69.92 | 37,666,816 |
| Enabled | 68.19, 66.91, 68.12 | 37,650,432 to 37,699,584 |

The fixture is a smoke check for telemetry overhead and cannot
establish overhead on a large workspace.

## Command-line lint levels

Run `WHIPPY_NAGZ=/path/to/nagz python3 scripts/check-levels.py` with the [pinned binary](nagz-inventory.md). Independent Clippy and nagz controls check `-A`, `-W`, `-D` and `-F` on one eight-argument function. Both exit with 0, 0, 1 and 1 in that order. The profiles preserve their respective columns 1 and 8. The remaining controls check Clippy precedence, group ordering, warnings, manifest and source overrides, expectations, argument errors, repeated requests and severity changes on cached semantic answers.

`python3 scripts/compare-ui.py --compat clippy` also runs the same cases with `-Dwarnings`. In an earlier snapshot, the profile produced 5,289 warnings and 247 errors for 472 selected names. With warnings denied, all 5,536 matched Clippy occurrences were errors at the same locations. That run missed 1,606 occurrences and did not establish suggestion or configuration coverage.

## Boolean predicates

Run `python3 scripts/check-boolean-predicates.py`. The pinned driver and Whippy are compared on 18 original and 14 edited sites, including the lint level and primary start after leading whitespace or comments. The control checks direct assertions, receiver identity, an ordered comparison, minimum versions, quiet overloads and served reversal.

## Checking the expanded rules

The first expansion below added 133 Clippy and 19 built-in checks. The two selected
profiles retained the previous 4,054 and 4,063 matches respectively. Each gained
1,415 sites, including five for earlier rules on newly selected inputs. The
broader replay retained all 4,076 earlier matches. The new checks added 1,410.

Of those additions, the last 28 include three map iterations and 25 retain assignments.
`python3 scripts/check-container_idioms.py` exercises map keys and values
consumed by macros. `python3 scripts/check-iter_loops.py` checks borrowed
sequences and strings and rejects nested filters and lookalike methods.
`python3 scripts/check-rust_names.py` distinguishes new bindings from
constants and unit variants against both rustc and Clippy.

The [frozen project](project-comparison.md#rechecking-the-frozen-workspace)
then identified five gaps. Both selected profiles and the broader replay
retained every previous match and gained 58 sites. These include 34 negated
predicates, 16 debug format arguments, seven primitive sorts and one Unicode
literal. The success-wrapper change kept its three existing UI matches.

Run `python3 scripts/clippy_suite.py --check` to verify the selected manifest.
Together the changes add 171 source and output pairs plus three verified
auxiliary sources. The [workspace test](../scripts/test_ui_workspace.py)
checks their paths, bytes and lockfile. The one ordinary file that fails to
parse stays in the broader replay. Selecting it for the aggregate Cargo
workspace would prevent the location comparison from finishing.

The [decision map](implementation-references.md) links each rule to the relevant
pinned Rust implementation. The individual scripts in `sh scripts/gate.sh --full` compare
original controls, including negative cases, against the installed driver. They
check levels, edits and reversal independently of the UI baseline.

| Command | What the control verified |
| --- | --- |
| `python3 scripts/check-rule-boundaries.py` | Nine sites before and after changing comments, numeric extrema, documentation fences and vectors |
| `python3 scripts/check-cow-owned.py` | Four specific Cow findings and one ordinary clone, with no overlap even when a check is allowed |
| `python3 scripts/check-trait-coercion.py` | Three fixed coercions and five quiet arguments with inferred targets |
| `python3 scripts/check-constructor-visibility.py` | Two reachable constructors before and after the public alias changes |

`python3 scripts/scan_ui.py --verify` includes 943 ordinary sources, even for names
outside the registry. See the [current ordinary replay](clippy-scan.md) for matches, misses and failed scans.

**Earlier snapshot.** The ordinary replay found 5,544 of 10,438
indexed primary sites with matching levels and no extra Clippy sites. It missed
4,892 sites, including 3,171 for unregistered names. Two further sites were
unobserved because the parser rejected experimental `async use` closures in
`ui/redundant_closure_call_early.rs` ([#251](https://github.com/foundlings/whippy/issues/251)). The samples overlap with the
selected comparison. Do not add their counts.

## Live compiler controls

Run `python3 scripts/check-cfg-features.py` for seven policies with both drivers and five served scans. Declaring the disabled feature removes three of seven findings. `python3 scripts/check-replay.py` also checks the three missing-feature warnings in the itoa source replay and nine in the arrayvec replay against the fixed test manifests.

Run `python3 scripts/check-statements.py` on the [statement control](../corpus/statements/main.rs).
Both drivers and Whippy produced the same six `while_true` and five
`redundant_semicolons` locations at the expected levels. Only the second
lint inherits the `unused` group. Five served requests matched clean scans
through an equal-length edit, a single-iteration loop, a quiet repair and
reversal. The loop triggers `clippy::never_loop` at line 1, column 13.

Run `python3 scripts/compare-live.py` on [the original control](../corpus/control/main.rs). The reference commands use `rustc` and `clippy-driver` with `-Dwarnings`, the same edition and the same check-cfg setting. The scanner reads a locked copy of the source without building it. The counts compare primary lint IDs, file names, lines, columns and multiplicity. The tool records both reference sets and actual sites in `comparison.json`. They are independent comparisons on a single file.

| Reference | Distinct reference lint names | Expected occurrences | Matched | Missed | Extra |
| --- | ---: | ---: | ---: | ---: | ---: |
| rustc alone, built-ins | 36 | 38 | 38 | 0 | 1 |
| Clippy driver, built-ins | 36 | 39 | 39 | 0 | 0 |
| Clippy driver, tool lints | 10 | 10 | 10 | 0 | 0 |

Whippy matched both `clippy::blocks_in_conditions` and `unused_braces` at line 75, column 8. The comparison checks each diagnostic separately. The extra against rustc alone is `unfulfilled_lint_expectations` at line 47. Only the Clippy driver checks the expectation on `clippy::too_many_arguments`. The gate retains both primary sites on the repeated zero pattern. Rust reports the unreachable second arm and Clippy reports the overlapping first arm. Keep untracked reference lints in the totals.

Run `python3 scripts/check-overlap.py` on the [integer patterns](../corpus/overlap/main.rs). The driver reported 148 findings across 325 generated combinations. The script checks exact sites, levels and multiplicity, six named endpoint or catch-all examples, and a constant edit and reversal. The pinned UI pair adds eight overlap locations. Secondary spans and non-integer patterns remain open.

Run `python3 scripts/check-dead-functions.py` on [private functions](../corpus/dead-functions/main.rs). Both drivers and Whippy reported five warnings and one error. A same-length edit changes the unused function. The script checks clean and served results, indirect calls, external modules and uncertain macros. The absence check covers single-file roots and selected nested functions. It cannot establish general reachability.

Run `python3 scripts/check-cfg-names.py` on the [conditional control](../corpus/cfg-names/main.rs). Both drivers and Whippy emitted 11 warnings and one error. Declaring one more name through workspace lint inheritance removed exactly one warning. The test replays the change and reversal on one server. The rule uses [compiler names](https://doc.rust-lang.org/rustc/check-cfg.html#well-known-names-and-values) and [Cargo declarations](https://doc.rust-lang.org/rustc/check-cfg/cargo-specifics.html). A build script or unsupported declaration leaves a gap. It does not check values.

Run `python3 scripts/check-parameters.py` on the [parameter control](../corpus/parameters/main.rs). Both drivers and Whippy reported seven unused parameters and one unfulfilled expectation at the same positions and levels. The gate compares four served reports to clean scans, including an equal-length edit and its reversal. Removing the worker or encountering an unresolved macro must leave a gap. This covers simple function parameters, with local bindings, methods and fixes still open.

Run `python3 scripts/rustc_catalog.py --check` and `python3 scripts/clippy_catalog.py --check` for the pinned [compiler catalog](rustc-catalog.md) and [Clippy catalog](clippy-catalog.md). A catalog row records an upstream check and its Whippy support status. Test counts report individual test functions. One integration script can check hundreds of occurrences. Run `sh scripts/gate.sh --full` for the test suites and the live and UI comparisons. The default gate checks formatting and saved data.

## Broad comparison

Run `python3 scripts/scan_ui.py --verify` on the [verified suite](clippy-suite.md) to
replay the [ordinary UI scan](clippy-scan.md). This measures even those Clippy
expectations whose names Whippy has never registered. The denser sample below
uses additional dependencies and auxiliary inputs. The two sets overlap, so
adding their totals would double count many occurrences. A read or parse error
can leave a target partially inspected even if the batch returned findings.
The other diagnostics table includes those errors and built-in Rust findings.
Only the [live controls](#live-compiler-controls) compare against the compiler.

## Resolved wildcard arms

`python3 scripts/check-wildcards.py` compares 11 primary diagnostics against the pinned driver. Editing a partial pattern changes which rule reports on the arm. The complete served reports agree with clean scans across that edit and its reversal. On the [fixed workspace comparison](project-comparison.md), the same saved driver report and source copy went from eight extra `wildcard_enum_match_arm` findings to zero. The 205 unmatched diagnostics in that comparison remained open.

## Shared selected UI preparation

On Rust 1.100 with the same scanner and worker from #785, run each command
sequentially with `WHIPPY_THREADS=2` and `WHIPPY_CACHE_DIR=""`. The first two
timings used the previous gate at `633f34cb93ff`. The last used #365.

| Command | Preparations | Scans | Wall seconds |
|---|---:|---:|---:|
| `/usr/bin/time -p python3 scripts/compare-ui.py --keep-replay` | 1 | 1 | 17.46 |
| `/usr/bin/time -p python3 scripts/compare-ui.py --compat clippy --keep-replay` | 1 | 2 | 24.83 |
| `/usr/bin/time -p python3 scripts/compare-ui.py --both --keep-replay` | 1 | 3 | 32.95 |

One trial saved 9.34 seconds of the previous 42.29. This measures the replay
commands including setup. It does not establish a scanner latency improvement.
The combined trace verified 1,210 blobs once. Each scan had a distinct
metadata directory. Compare the two `report.json` files, two `comparison.json`
files and the compatible `denied.json` with `cmp` against the separate runs.
All five were byte-identical. Native matched 6,694 sites and compatible matched
6,703 of 7,162, both with zero extras. Each routed 476 names to selected
fixtures, 101 to ordinary fixtures only and 42 to independent controls only.

## Incremental evidence checks

`python3 scripts/check-query-reuse.py` compares 20 complete reports to clean scans.
The two-consumer fixture requests 17 normal and 22 test answers. Both graphs
resolve shared files independently. The test graph also sees five questions
in the test-only module. An idle repeat reused all 39 answers with zero
source lookups. A private provider edit reused 15 independent answers across
the two graphs and revisited the provider and both consumers in each graph.

`python3 scripts/check-database.py` exercises 23 requests on a separate fixture
with one consumer. Each graph asks four questions about the provider and
five each about the consumer and independent library. The test graph adds
five for the test module. The cold cache held 14 normal and 19 test answers.
A full hit executed zero questions. After database eviction and a provider
edit, the disk cache reused five normal and ten test answers, leaving 18
questions to execute. The check compares restored keys in each graph.
These are work counts. Measure latency separately on the intended workspace.

## Retained locations and independent replay

Run `python3 scripts/ui_workspace.py fetch` once to populate the local Cargo cache using [the UI lockfile](../corpus/control/ui-Cargo.lock). Run `PYTHONPATH=scripts python3 -m unittest test_ui_workspace` to check the dependency graph against UI auxiliary directives. The UI proc_macros helper depends on syn and quote and stays separate from the TOML macro fixture, which uses serde. Whippy resolves their manifests without executing procedural macros. The methods fixture uses regex and futures. The types fixture uses syn with full syntax, quote and proc-macro2. No implementation dependencies change. The offline comparison checks the original sources and uses Cargo metadata for resolution. The output check rejects a fixture target directory or new rlib and rmeta files in the isolated output directory. It permits older cached artifacts restored by metadata. This check alone cannot detect every possible compiler invocation.

The redundant field name fixture contributes eight direct matches and one template match at `ui/redundant_field_names.rs:77:25`. `python3 scripts/check-template-fields.py` checks repeated and suppressed calls, raw identifiers, inactive arms, substitutions, changed arm selection and cache reuse. Each call selects its lint level and points back to three verified definition tokens. The syntax pass checks function-local version overrides and leaves inherited MSRV and fixes uncovered.

The UI workspace includes the pinned `macros.rs` path dependency. Restoring it accounts for ten additional matches with unchanged lint logic. The pinned auxiliary `proc_macros.rs` and locked Serde dependency let the worker resolve both disallowed derives. Run `python3 scripts/check-derives.py` to compare direct and aliased locations and verify that only the Clippy reference executes the control macro.

For each registered Clippy lint, `scripts/ui_coverage_routes.py` looks first for
a selected UI example, then for an indexed ordinary source location. If neither
exists, the lint needs an independent driver control in the combined gate.
Run `PYTHONPATH=scripts python3 -m unittest test_ui_cases` to check these routes.
A route identifies a test population. Consult the replay results for actual matches.

**Earlier snapshot.** `python3 scripts/compare-ui.py` scored 7,142 occurrences across 472 registered Clippy names. Each of those names had at least one matched site. Whippy found every selected occurrence for 299 names. Another 66 locations for 9 unregistered checks appear in `unscored_reference` in comparison.json. This sample covers a subset of the [driver catalog](clippy-catalog.md). Run `python3 scripts/clippy_suite.py --check` for the [release-wide file counts](clippy-suite.md), including expectations and fixes outside the selection. The [reference index](clippy-references.md) identifies additional expected locations for independent scans. At that point the [baseline](../corpus/control/ui-matches.json) protected 5,527 occurrences at 5,522 distinct lint and location pairs.

The primary-location comparison leaves severity, wording and suggestions unscored. The comparison allows new matches. To review a candidate, run `python3 scripts/compare-ui.py --write-baseline scratch/candidate.json` with a new path and compare it to the checked-in file. Review each added location before replacing the baseline.

`python3 scripts/check-replay.py` checks a standalone [itoa module](../corpus/holdout/NOTICE.txt) and the [arrayvec source tree](../corpus/holdout/arrayvec/NOTICE.txt) in synthetic packages. Clippy and Whippy must agree on both grouped and assertion argument divisions in itoa and one division in arrayvec. The comparison also requires all five primary sites on itoa and all 17 on the arrayvec library without a missing, extra or changed-level finding. The separate arrayvec test reference requires 18 matches including the test-only fill at `src/char.rs:65:13`. Its offline Clippy package needs `matches` 0.1.10 in the Cargo cache. The library comparison matches three exact edits and the test comparison matches four. The combined set covers manual slice fill, the canonical PartialOrd body, the Clone clone_from deletion, and the while-let header. The [project comparison](project-comparison.md) reports missing edits separately. `python3 scripts/test_replay.py` checks missing and extra duplicates, shifted primary locations and a different lint at the same location.

An earlier four-rule comparison accounted for 70 previously unscored positions. All 14 wrap, six precision, nine array bounds and nine of 41 sign-loss sites match. The remaining 32 sign-loss sites contribute to the missed count. The separate live width control excludes a macro operand on line 80. The bounds control substitutes an empty local macro for an unavailable auxiliary procedural macro. It compares warning and error levels by primary site, including source and group overrides.

The borrow receiver control also pins three excluded Clippy reports, two through custom Deref and one shared borrow of a union. The mutable union fixture verifies four inner borrow removals and retains both direct ManuallyDrop borrows. Whippy stays silent at those locations. The lifetime control checks that hidden input lifetimes, nested references and explicit higher-ranked bindings do not cause extra warnings.

The equal-operand comparison includes a warning, deny-level errors and a test-only suppression. It keeps the custom comparison at line 51 as an explicit Clippy finding outside the primitive rule. Module checks compare severity and multiplicity separately by target and repeat the layout scan with a standalone scanner to verify that no worker is needed.

## Inference and scan scope

The literal match row excludes one Clippy warning on a scrutinee constrained by an `i32` pattern suffix. The script checks that Whippy stays quiet there.

Run `python3 scripts/check-inference.py` to see why the final numeric type alone cannot establish fallback. In `python3 scripts/check-numeric-fallback.py`, a separate constrained fixture yields five Clippy warnings and zero Whippy warnings. The closure fixture matches two inferred results in native and nagz modes. The Clippy profile matches all eight locations and levels, including five warnings and one denial where other constraints fix the output type. The method fixture excludes four Clippy warnings involving receiver substitutions, explicit type arguments, bounds or a coupled return type. For constructors the same script checks four independent fields and excludes seven reference warnings on aliases, explicit arguments, bounds or contextual uses. Explicit type arguments, an annotated generic result and later calls constrain those literals. Whippy reports `unknown_numeric_origin` when it cannot prove independence. The pinned UI totals and independent-literal row exclude this separate fixture.

Run `python3 scripts/check-policy.py` to compare selection modes against fixed primary spans, target and module identities, multiplicities and configuration gaps. The fixture expects eight diagnostics and four gaps on a full scan, two and three with `--changed`, and seven and three with `--base`. Run `python3 scripts/check-module-files.py` to verify that an unavailable generated file produces a read diagnostic.

## Disk reuse

Both `scripts/check-cache.py` and `scripts/check-cache-matrix.py` remove their temporary projects and caches on success or failure. Pass `--keep-replay` to print and retain the directory for inspection.

Run `nice -n 15 python3 scripts/check-cache.py` after building. It creates a standalone project, verifies an Option unwrap, compares cold and warm reports, edits the provider to return a custom type and checks damaged and disabled caches. For a larger project, run the same command line twice with the same environment and an initially empty cache directory. Compare JSON and look for `semantic cache hit` in the second trace.

The graph store has two replaceable slots of up to 64 MiB each. A collision requires a fresh graph when workspace identity differs. The worker stores one normal and one test batch of up to 16 MiB each. The 16 MiB includes the 32-byte tag. Serialization stops before a chunk would exceed the remaining body budget and leaves the previous entry intact. The reader rejects trailing bytes even after a valid full-size prefix. Older files and temporary writes are outside these limits.

Run `cargo test --locked --release -p whippy-worker reuse::tests -- --nocapture --test-threads=1` to check these boundaries. With a 65,536-byte test budget and a single 1 MiB string, the previous encoder (jj change mlruxxol) retained 1,048,708 bytes with capacity 2,097,402. The bounded encoder retained 125 bytes with capacity 128 before rejecting the string. These are JSON buffer measurements for that input. Many small chunks can fill the budget. The limit excludes the original responses, inference database and allocator overhead.

A hit still loads the project. Each mode validates the worker binary, supplied metadata, selected packages, toolchain settings, environment, the union of shared macro targets, loaded paths, library text and global macro inputs. Each query also validates its ordered questions, spans, unit, source and transitive input fingerprints. Ambiguous inputs require the whole snapshot. Only a digest of environment variables is used. Truncated or mismatched answers require fresh inference. The cache assumes a trusted local directory. It provides no protection against another writer with access to that directory.

For a checkout with a known changed-file diagnostic, run `nice -n 15 python3 scripts/measure-reuse.py PATH --changed BASE --control clippy::unwrap_used` with the expected code. The script keeps local reports under scratch, requires the positive control on both runs and checks equality.

## Clippy inventory

The [driver catalog](clippy-catalog.md) measures breadth separately from the UI suite. Generate it with `python3 scripts/clippy_catalog.py > docs/clippy-catalog.md` after regenerating lint status. Check it with `python3 scripts/clippy_catalog.py --check`. The script reads the pinned driver's `-W help`, preserves overlapping groups and converts the diagnostic spelling from hyphens to underscores. The driver lists the group `clippy::default`. Group aliases are outside this inventory.

The table uses the existing generated coverage registry. Its smaller population cannot detect missing driver entries by itself. The gate adds two local driver queries and a text comparison without building an inspected crate. Run `python3 -m unittest discover -s scripts -p test_clippy_catalog.py` for independent readback and malformed input controls. A matching catalog proves the inventory only. It cannot establish diagnostic parity or distinguish silent changes to lint behavior.

## Diagnostic profiles

Run `python3 scripts/check-masks.py` to compare `bad_bit_mask` and
`ineffective_bit_mask` on 756 generated comparisons. The driver emits 282
constant verdicts and 104 ineffective mask findings. Whippy matches the sites,
levels and multiplicities. The script evaluates all 256 byte inputs for each
finding. In 70 ordered comparisons the driver's message reverses the truth
value. For example, `x & 1 > 1` is always false. Whippy reports that result by
default and reproduces the pinned wording only with `--compat=clippy`. The
selected files add 38 and 92 matched locations. Fixes remain unchecked.

Run `python3 scripts/check-profiles.py` to compare the Clippy declaration anchor and statuses with live Clippy and verify both profiles in JSON, human output and repeated scans. The control checks setup and parse failures and requires incomplete coverage to remain visible. The [nagz comparison](nagz-comparison.md) verifies that profile independently. The native location and exit defaults are preserved.

## nagz inventory

The [independent comparison](nagz-comparison.md) pins positive and quiet cases at warn and deny. Run `WHIPPY_NAGZ=/absolute/path/to/nagz sh scripts/gate.sh --full` to include the release executable in the gate. Without it, only the parser tests run for this comparison.

The [release inventory](nagz-inventory.md) records which selectors the pinned executable accepts. It also checks severity and location for an original unwrap example. The executable has no working help listing. No upstream source, fixture or binary is included in Whippy.

On Apple Silicon macOS with Git, Python and this checkout's Clippy toolchain, run the following from the project root. Use the [published archive](https://github.com/tinkworks/nagz/releases/tag/v0.1.0) and its pinned README. Keep both under ignored scratch.

```sh
set -e
mkdir -p scratch
probe=$(mktemp -d "$PWD/scratch/nagz.XXXXXXXX")
curl -fsSL https://github.com/tinkworks/nagz/releases/download/v0.1.0/nagz-aarch64-apple-darwin-v0.1.0.tar.gz -o "$probe/release.tgz"
printf '%s  %s\n' e74b77fe365b7050b2198f12481b5b202250891ddcc0dffd4a8c0616be20580f "$probe/release.tgz" | shasum -a 256 -c -
tar -xzf "$probe/release.tgz" -C "$probe" nagz
curl -fsSL https://raw.githubusercontent.com/tinkworks/nagz/v0.1.0/README.md -o "$probe/README.md"
nice -n 15 python3 scripts/nagz_inventory.py "$probe/nagz" "$probe/README.md" > "$probe/report.md"
cmp "$probe/report.md" docs/nagz-inventory.md
python3 scripts/compare-nagz.py "$probe/nagz" --check
```

The script verifies the executable and documentation hashes before launching any probes. The default test suite checks the parser on original examples without downloading anything. Reproducing the inventory separately exercises the real binary. A rejected name counts as negative evidence only with the specific unknown-selector response. A successful name lookup cannot tell whether a lint emits correct findings. The optional documentation checks require a feature absent from the binary and remain unverified.

Run `python3 scripts/check-standard-todo.py PATH_TO_NAGZ` with the pinned
executables and release Whippy binaries. The original single-package
control has six exact `todo` findings on unshadowed standard macros,
including a qualified path, an alias, a const context and a nested call.
Both pinned drivers stay quiet when the input contains only a local
lookalike. When a separate function declares a local `todo` macro in the
same file, Nagz reports only the qualified and aliased calls. Clippy and
both Whippy profiles retain all six standard macro findings. Served edit
and reversal reports match their clean scans in both Whippy profiles.

## Full scans and a provider edit

Run `nice -n 15 python3 scripts/benchmark.py` after the release build. This sample used change ywzoxrms, rustc 1.100.0 and a 32 GiB M1 Max. Each row is one process. Cold starts with an empty Whippy cache, leaving OS caches alone. CPU columns and wall time are seconds from macOS time -l. RSS is its maximum resident set size in bytes, not a sum across processes. Cache size counts file contents in bytes.

| Project and phase | Wall | User | System | RSS | Cache | Findings | Configuration gaps |
|---|---:|---:|---:|---:|---:|---|---:|
| Whippy cold | 9.88 | 11.71 | 1.25 | 1437876224 | 1162369 | 5 wildcard_enum_match_arm | 28 |
| Whippy warm | 0.95 | 0.64 | 0.89 | 212451328 | 1162369 | 5 wildcard_enum_match_arm | 28 |
| Synthetic cold | 3.33 | 2.55 | 0.41 | 617496576 | 2300 | 1 unwrap_used | 1 |
| Synthetic warm | 0.47 | 0.27 | 0.22 | 113098752 | 2300 | 1 unwrap_used | 1 |
| Synthetic edited | 2.68 | 2.38 | 0.32 | 633208832 | 2284 | 0 | 1 |
| Edited with reuse disabled | 3.19 | 2.47 | 0.37 | 609632256 | 0 | 0 | 1 |

Both warm reports matched the cold JSON. Replacing the provider's Option with a custom type removed the unwrap finding at the unchanged call. The edited reports matched with reuse on and off. Both were incomplete. Inspect the JSON and stderr in the printed scratch directory for gaps and traces. The Whippy cold trace spent 9.1 seconds through the second query mode, including project loading. Source timings overlap across workers and cannot be added to wall time.

### Worker source lookup

Run `nice -n 15 python3 scripts/benchmark.py` and inspect `whippy-cold.stderr` in the reported directory. At wqkpkwwm on the same machine, the cold scan took 10.00 seconds and the warm scan took 0.99 seconds. The final cumulative Source trace covered 130 calls in 23.6 thread-seconds. ModuleLookup accounted for 23.6 thread-seconds, including time waiting for shared queries. EditionSelection and ParseValidation each recorded 130 calls and rounded to 0.0 seconds. These are overlapping elapsed intervals across threads. The trace does not distinguish the cost of computing module definitions from waiting for them. The warm scan reused both semantic batches. Run `python3 scripts/check-cache.py` to verify that a cache hit skips these steps.

### One source snapshot across modes

Compare release binaries built at b31f8da9 and 5a74db1e on the same b31f8da9 checkout. Keep each worker beside its matching scanner. Run `nice -n 15 python3 scripts/benchmark.py --binary PATH/whippy` in order A, B, B, A, A, B, where A is the parent. Compare each matching project and phase by parsing the saved JSON reports. The full reports agreed across all runs, including the edited provider and cache-disabled control.

The table gives per-column medians for three Whippy self-scans per binary on the same M1 Max. CPU and wall times are seconds. Peak RSS and cache sizes are bytes.

| Release | Phase | Wall | User | System | Peak RSS | Cache |
|---|---|---:|---:|---:|---:|---:|
| Parent | Cold | 9.89 | 11.72 | 1.34 | 1343176704 | 1164316 |
| Reuse | Cold | 5.95 | 6.92 | 0.81 | 1374683136 | 1164316 |
| Parent | Warm | 0.96 | 0.64 | 0.90 | 175325184 | 1164316 |
| Reuse | Warm | 0.78 | 0.57 | 0.59 | 173309952 | 1164316 |

Cold wall time fell by about 40% while cold peak RSS rose by about 2.3%. The worker retains one database per scan and updates its graph for each mode. Run `cargo test --offline --release -p whippy-worker mode_switch_keeps_the_loaded_dependency_sources` to check a dependency edit between modes, digest rejection and freshness on the following scan.

### One fingerprint per request

On an M1 Max with 32 GiB RAM, run `python3 scripts/benchmark.py --binary PATH` on checkout 727255f6 with release binaries from A (727255f6) and B (3252f594) in order ABBAAB. Each row shows medians of three self-scans. All six runs had identical JSON reports for both projects in cold, warm and edited phases. The warm median dropped by 0.14 seconds with a small increase in peak RSS. The sample measures this checkout only.

| Binary | Phase | Wall s | User s | System s | Peak RSS bytes | Cache bytes |
|---|---|---:|---:|---:|---:|---:|
| A | Cold | 6.50 | 7.56 | 0.99 | 1380139008 | 1227033 |
| B | Cold | 6.37 | 7.42 | 1.02 | 1385168896 | 1227033 |
| A | Warm | 0.89 | 0.61 | 0.69 | 221954048 | 1227033 |
| B | Warm | 0.75 | 0.50 | 0.69 | 224657408 | 1227033 |

Run `python3 scripts/check-mode-cache.py` to verify separate normal and test entries, warm graph reuse, recovery of either damaged entry and identical output with caching disabled.

The same command captures the two worker requests from the scanner and replays them with and without caching. It checks the resolved Option methods and adds a question about the return type of each call in turn. A test-only question change keeps the normal batch and a normal-only change keeps the test batch. Swapping their request positions must retain both hits and return replies in the new order. Changing the union of names, direct invocations or template cast requests invalidates both modes. Repeating an existing contribution in the other mode only invalidates the changed batch. Listed paths and unwrap selection are local to each query. The replay checks which batch bytes changed and compares replies with caching disabled. Run `python3 scripts/check-query-reuse.py` for an independent branch that survives provider-only edits.

### Cast and array bounds cost

On the same M1 Max, run `python3 scripts/benchmark.py --binary PATH --workspace CHECKOUT` on checkout fb8917de with adjacent release scanner and worker binaries from A (fb8917de) and B (b1ee9a29) in order ABBAAB. Each row shows three-run medians. On this checkout the new rules added 0.12 seconds to the cold median and 0.01 seconds to the warm median. The small sample does not establish a general performance trend. All six runs agreed on findings and configuration gaps across the measured phases after excluding the changed registry and the new diagnostic severity field.

| Binary | Phase | Wall s | User s | System s | Peak RSS bytes | Cache bytes |
|---|---|---:|---:|---:|---:|---:|
| A | Cold | 6.37 | 7.76 | 0.99 | 1396129792 | 1350087 |
| B | Cold | 6.49 | 7.93 | 1.00 | 1368702976 | 1350087 |
| A | Warm | 0.76 | 0.51 | 0.69 | 241139712 | 1350087 |
| B | Warm | 0.77 | 0.52 | 0.69 | 222445568 | 1350087 |

### Enum casts, operand checks and module layout

Run `python3 scripts/benchmark.py --binary PATH --workspace CHECKOUT` on checkout 7a4fac8a, with release binaries from A (7a4fac8a) and B (b8f1b049) in order ABBAAB on the same M1 Max. Three-run medians are close on this input. Warm peak RSS increased by about 9 MB. Across the six runs, JSON reports excluding registry coverage were identical within each phase, including diagnostic severity and configuration gaps.

| Binary | Phase | Wall s | User s | System s | Peak RSS bytes | Cache bytes |
|---|---|---:|---:|---:|---:|---:|
| A | Cold | 6.41 | 8.13 | 1.00 | 1404715008 | 1367924 |
| B | Cold | 6.44 | 8.13 | 1.04 | 1404567552 | 1367924 |
| A | Warm | 0.76 | 0.52 | 0.66 | 222216192 | 1367924 |
| B | Warm | 0.76 | 0.52 | 0.67 | 231243776 | 1367924 |

### Cache invalidation matrix

Run `nice -n 15 python3 scripts/check-cache-matrix.py` with both release binaries available. Each fixture checks a warm semantic hit, then compares the edited report with a cache-disabled scan. The script changes a scratch copy of the worker, an environment variable, the workspace member pattern, an implicit binary target and a dependency source in separate workspaces. The glob control requires a repeated locked, host-filtered Cargo metadata call. Membership grew from one to two packages, the implicit target increased units from two to four, and the dependency edit removed the unwrap finding.

### Local callable boundaries

In `numeric_vectors.rs`, Clippy also reports five sites with a suffixed sibling, a later type constraint or a shadowed macro. Whippy excludes these from the independent vector comparison.

In `unchecked_sign.rs`, Whippy matches the signed Option payload, both Result branches and a nested extraction. It excludes two nonnegative results, two custom methods and a block with statements. The reference driver emits metadata without running the fixture.

The two sign-loss differences in `ui/cast.rs` remain counted as misses. At line 169 the checked absolute value is positive. At line 185 the negative input makes `checked_isqrt` return None, so `unwrap_unchecked` has no defined result. Neither site demonstrates a negative value reaching an unsigned cast. Whippy does not verify unsafe preconditions here.

In `extracted_sign.rs`, Clippy also flags two custom methods returning positive values. Whippy requires standard Option or Result methods throughout the chain.

In `forwarding_regions.rs`, `python3 scripts/check-profile-forwarding.py` compares callback signatures in both argument orders. The Clippy profile accepts a fixed generic reference paired with an independently borrowed input. It rejects linked lifetimes, two universally borrowed inputs passed to an early-bound function, argument reordering and array-to-slice adjustment.

In `forwarding_shared.rs`, Whippy accepts same-type shared reborrows and excludes the three driver findings involving a static input, a mutable input and a borrowed output. Both tools reject reordered inputs and type-changing coercions.

In `forwarding_borrowed.rs`, the driver also warns on a custom Deref wrapper. The original and direct function replacements both print twice. Moving the custom dereference outside the closure prints once. Native and nagz modes skip that case. The Clippy profile reports the warning without offering a rewrite. `python3 scripts/check-profile-forwarding.py` verifies concrete and generic wrappers, a nested chain, a lazy callback and profile cache isolation.

In `forwarding_static.rs`, Clippy also flags a shorter receiver lifetime and a custom consumer. The script compiles both static replacements, then checks that the shorter receiver fails with E0521 and both reborrows fail with E0597.

In `forwarding_vec.rs`, both tools flag unqualified standard `vec![]` wrappers and leave qualified, renamed, shadowed and nonempty invocations quiet. The expected wrapper satisfies its lint expectation.

In `forwarding_reduce.rs`, Clippy also flags a custom consumer outside the Iterator comparison. Swapped arguments and transformed results stay quiet.

The forwarding comparison checks four borrowed generic callbacks in `forwarding_generic.rs`. Whippy skips the consuming FnOnce case where Clippy warns. Indirect and adjusted calls stay quiet. The comparison checks `forwarding_state.rs` separately. Both tools report six sites including repeated mutable borrows and leave the unsafe pointer and indirect call alone. Whippy skips three Clippy sites involving a custom consumer, an explicit move and a callback that consumes its state. Single-argument borrowing is checked for standard `Option::map` and `Iterator::for_each`. In `forwarding_nullary.rs`, four borrowed calls match at synchronous free functions with a single callable bound. Four Clippy warnings involving ownership, retention or extra bounds remain excluded. No edits are emitted.

### Qualified clones, signed arithmetic and forwarding closures

Run `python3 scripts/benchmark.py --binary PATH --workspace CHECKOUT` on Whippy checkout 2bfa3203 using release binaries A (2bfa3203) and B (758ce9d7) in order ABBAAB on the same M1 Max. These are three-run medians. The 0.01 s differences give little evidence of a speed change. JSON reports agreed within each phase after excluding registry coverage. Cache size grew by 1,652 bytes.

| Binary | Phase | Wall s | User s | System s | Peak RSS bytes | Cache bytes |
|---|---|---:|---:|---:|---:|---:|
| A | Cold | 6.41 | 8.62 | 0.96 | 1462812672 | 1381571 |
| B | Cold | 6.42 | 8.65 | 1.02 | 1430962176 | 1383223 |
| A | Warm | 0.77 | 0.52 | 0.68 | 221265920 | 1381571 |
| B | Warm | 0.76 | 0.52 | 0.68 | 185860096 | 1383223 |

### Method forwarding and identity mapping

Run `python3 scripts/benchmark.py --binary PATH --workspace CHECKOUT` on Whippy checkout 9395bfba with release binaries A (9395bfba) and B (7b7a6622) in order ABBAAB on the same M1 Max. The three-run medians show small wall-time differences and higher peak RSS, especially for warm scans (about 33 MB more). This sample cannot establish the cause. Cache size grew by 6,588 bytes. JSON reports agreed within each phase after excluding registry coverage.

| Binary | Phase | Wall s | User s | System s | Peak RSS bytes | Cache bytes |
|---|---|---:|---:|---:|---:|---:|
| A | Cold | 6.70 | 9.03 | 1.04 | 1460387840 | 1393023 |
| B | Cold | 6.72 | 9.09 | 1.04 | 1485520896 | 1399611 |
| A | Warm | 0.75 | 0.53 | 0.67 | 177946624 | 1393023 |
| B | Warm | 0.76 | 0.53 | 0.68 | 210927616 | 1399611 |

### Per-mode request keys

Run `python3 scripts/benchmark.py --binary PATH --workspace CHECKOUT` on Whippy checkout b6f95dac with release binaries A (b6f95dac) and B (85aefc78) in order ABBAAB on the same M1 Max. The three-run medians below show little change in ordinary cold and warm scans. The two projects produced matching reports across binaries within each phase, excluding registry coverage. The unchanged warm run exercises two hits. Use `python3 scripts/check-mode-cache.py` to exercise a partial hit when one mode changes its questions.

| Binary | Phase | Wall s | User s | System s | Peak RSS bytes | Cache bytes |
|---|---|---:|---:|---:|---:|---:|
| A | Cold | 6.74 | 9.10 | 0.91 | 1542160384 | 1402004 |
| B | Cold | 6.71 | 9.07 | 0.89 | 1529430016 | 1402004 |
| A | Warm | 0.68 | 0.51 | 0.56 | 207732736 | 1402004 |
| B | Warm | 0.69 | 0.51 | 0.58 | 209584128 | 1402004 |

### Iterator arguments, receiver borrows and nested lifetime elision

Run `python3 scripts/benchmark.py --binary PATH --workspace CHECKOUT` on Whippy checkout f30be518 with release binaries A (f30be518) and B (6233a785) in order ABBAAB on the same M1 Max. Three-run median wall times were within 0.02 seconds. The cache size was unchanged. Reports excluding registry coverage agreed within each project and phase. Peak RSS varies between runs, so the lower median here does not establish a memory saving.

| Binary | Phase | Wall s | User s | System s | Peak RSS bytes | Cache bytes |
|---|---|---:|---:|---:|---:|---:|
| A | Cold | 7.06 | 9.45 | 0.99 | 1514717184 | 1402929 |
| B | Cold | 7.08 | 9.46 | 1.00 | 1499070464 | 1402929 |
| A | Warm | 0.76 | 0.53 | 0.68 | 222674944 | 1402929 |
| B | Warm | 0.74 | 0.53 | 0.69 | 182321152 | 1402929 |


### Mode-local semantic targets

Run `python3 scripts/benchmark.py --workspace CHECKOUT` on checkout b83f17bc with release binaries A (b83f17bc) then B (jj change mrkwopts). These are single runs on the same M1 Max. The synthetic edit changes loaded source and requires fresh analysis. Timing differences vary in direction and do not establish a speedup. Use `python3 scripts/check-mode-cache.py` to verify the five avoided batch recomputations independently.

| Binary | Project | Phase | Wall s | Peak RSS bytes | Cache bytes |
|---|---|---|---:|---:|---:|
| A | whippy | cold | 11.05 | 1814183936 | 1481315 |
| A | whippy | warm | 0.80 | 223428608 | 1481315 |
| A | synthetic | cold | 3.72 | 625852416 | 2300 |
| A | synthetic | warm | 0.54 | 127123456 | 2300 |
| A | synthetic | edited | 2.70 | 608354304 | 2284 |
| A | synthetic | edited-cache-disabled | 3.15 | 609927168 | 0 |
| B | whippy | cold | 10.93 | 1785233408 | 1481315 |
| B | whippy | warm | 0.76 | 224837632 | 1481315 |
| B | synthetic | cold | 4.08 | 611729408 | 2300 |
| B | synthetic | warm | 0.51 | 113295360 | 2300 |
| B | synthetic | edited | 3.09 | 608894976 | 2284 |
| B | synthetic | edited-cache-disabled | 3.39 | 607191040 | 0 |

### Served edits

Run `nice -n 15 python3 scripts/benchmark-edits.py --consumers 2 --samples 3` after building the two release binaries. The harness creates a locked provider, two path dependents and an independent crate with a test-only module. Increase `--consumers` and `--modules` to vary the fan-out and extra files per dependent. Each session has a new private cache. The output directory holds raw reports, stderr and `results.json`. The CLI reports only after a full scan. Latency includes transport and reply reading, with process launch included for cold requests. The cold measurement refers to Whippy caches, not the OS page cache.

Baseline from jj change `tstxrtll` on an M1 Max with 32 GiB RAM, macOS 26.7.5, rustc 1.100.0 and four worker threads. The benchmark ran serially, separately from Whippy builds and tests. Other applications were active on this machine. These three observations per phase are a smoke test. Both high percentiles are the maximum sample and cannot establish tail latency or performance on a large workspace.

| Phase | p50 ms | p95 ms | p99 ms | Questions reused per request | Cache bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Cold | 4792 | 5088 | 5088 | 0/8 | 7815 |
| Idle | 599 | 800 | 800 | 8/8 | 7815 |
| Blank line | 3354 | 4740 | 4740 | 0/8 | 7815 |
| Private body | 3313 | 3502 | 3502 | 0/8 | 7815 |
| Public signature | 4112 | 4459 | 4459 | 0/8 | 7747 |
| Revert | 3266 | 3521 | 3521 | 0/8 | 7815 |

Across six requests per session, `/usr/bin/time -l` reported median CPU of 15.43 s user and 2.74 s system, with median peak RSS 622,608,384 bytes. Both high percentiles were 16.61 s user, 2.96 s system and 623,149,056 bytes. Peak RSS is the maximum reported by the timer, not the sum of simultaneous process footprints.

All 18 served reports equalled the corresponding cache-disabled report for the same source. Object key order and JSON formatting are ignored. The full evidence, diagnostic order, multiplicity, levels, coverage and declared-feature gap must agree. Changing the public return type from `Option` to a custom type removes both dependent findings. The independent normal and test findings survive. Even the blank line invalidated six normal and two test questions, including four independent ones. These are disk response counts, separate from inference within rust-analyzer. The [next experiment](incremental.md) checks which independent replies can be retained.

### Source-root dependency comparison

Run `nice -n 15 python3 scripts/benchmark-edits.py --consumers 2 --samples 3` on the same M1 Max with the release binaries at jj change `ymunmuvz`. Use the geometry, timer and sample caveats from [served edits](#served-edits). This run was separate from other Whippy commands. Other host activity can affect wall time. The three-sample maxima reported as p95 and p99 are not tail estimates.

| Phase | p50 ms | p95 ms | p99 ms | Questions reused per request | Median cache bytes |
| --- | ---: | ---: | ---: | ---: | ---: |
| Cold | 4634 | 8381 | 8381 | 0/8 | 8269 |
| Idle | 427 | 595 | 595 | 8/8 | 8269 |
| Blank line | 2957 | 3105 | 3105 | 4/8 | 8271 |
| Private body | 3066 | 3191 | 3191 | 4/8 | 8272 |
| Public signature | 3306 | 4185 | 4185 | 4/8 | 8208 |
| Revert | 3281 | 3513 | 3513 | 4/8 | 8269 |

Median CPU per six-request session was 13.43 s user and 2.16 s system. Median peak RSS was 632,127,488 bytes. Both high percentiles were 13.70 s user, 2.22 s system and 645,152,768 bytes. The new keys cost extra disk space. These timings do not establish a general speedup.

All 18 complete reports matched both their clean references and the corresponding baseline reports. Compare the parsed JSON for each `sample-*/PHASE.json` under the two result directories. Each provider edit kept two normal and two test questions in the independent crate. The normal batch was a partial hit, and the test batch was a full hit. Run `python3 scripts/check-query-reuse.py` to verify two source lookups after each provider edit, recovery after corruption, and invalidation through renamed transitive paths. The scan still loads a worker and hashes the workspace on every request.

### Reusing the semantic worker and database

Run `nice -n 15 python3 scripts/benchmark-edits.py --binary DIR/whippy --consumers 2 --samples 3` for each pair of release binaries, keeping each worker next to its scanner. Compare the [served edit](#served-edits) fixture and timer settings. These runs were serial, separate from other Whippy scans, tests and builds on the same M1 Max. Other machine activity varied. There are three observations per cell. Both high percentiles are the observed maximum.

The first pair uses one process per semantic request. The second retains the process and loads a fresh database. The third also retains inference across compatible edits after checking current inputs.

| Change | Phase | p50 ms | p95 ms | p99 ms | Reused per request | Median cache bytes |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `tnmprnmv` | Cold | 12553 | 18284 | 18284 | 0/8 | 8261 |
| `tnmprnmv` | Idle | 676 | 847 | 847 | 8/8 | 8261 |
| `tnmprnmv` | Blank line | 5904 | 6808 | 6808 | 4/8 | 8270 |
| `tnmprnmv` | Private body | 5886 | 6097 | 6097 | 4/8 | 8269 |
| `tnmprnmv` | Public signature | 4916 | 6771 | 6771 | 4/8 | 8191 |
| `tnmprnmv` | Revert | 5050 | 6875 | 6875 | 4/8 | 8261 |
| `kyzyurvp` | Cold | 15189 | 16240 | 16240 | 0/8 | 8270 |
| `kyzyurvp` | Idle | 771 | 955 | 955 | 8/8 | 8270 |
| `kyzyurvp` | Blank line | 8239 | 8313 | 8313 | 4/8 | 8276 |
| `kyzyurvp` | Private body | 7342 | 7995 | 7995 | 4/8 | 8277 |
| `kyzyurvp` | Public signature | 7432 | 7476 | 7476 | 4/8 | 8207 |
| `kyzyurvp` | Revert | 7860 | 7907 | 7907 | 4/8 | 8270 |
| `qluvostq` | Cold | 7713 | 13270 | 13270 | 0/8 | 8263 |
| `qluvostq` | Idle | 846 | 880 | 880 | 8/8 | 8263 |
| `qluvostq` | Blank line | 1184 | 1666 | 1666 | 4/8 | 8258 |
| `qluvostq` | Private body | 983 | 1815 | 1815 | 4/8 | 8266 |
| `qluvostq` | Public signature | 911 | 1512 | 1512 | 4/8 | 8199 |
| `qluvostq` | Revert | 1361 | 1728 | 1728 | 4/8 | 8263 |

| Change | Six-request session | p50 | p95 | p99 |
| --- | --- | ---: | ---: | ---: |
| `tnmprnmv` | User CPU (s) | 14.49 | 14.93 | 14.93 |
| `tnmprnmv` | System CPU (s) | 2.28 | 2.31 | 2.31 |
| `tnmprnmv` | Peak RSS (MiB) | 597.53 | 604.19 | 604.19 |
| `kyzyurvp` | User CPU (s) | 15.90 | 16.01 | 16.01 |
| `kyzyurvp` | System CPU (s) | 2.24 | 2.26 | 2.26 |
| `kyzyurvp` | Peak RSS (MiB) | 736.61 | 756.52 | 756.52 |
| `qluvostq` | User CPU (s) | 6.36 | 6.56 | 6.56 |
| `qluvostq` | System CPU (s) | 2.09 | 2.14 | 2.14 |
| `qluvostq` | Peak RSS (MiB) | 818.12 | 819.02 | 819.02 |

All 54 requests matched their own clean references. Parsed reports for each phase were equal across all nine sessions, including evidence, gaps, ordering, levels and primary locations. Compare `sample-*/PHASE.json` from each output directory. The database identities in the final three `session.stderr` files each stayed constant. The worker applied no text on idle and one changed file for each edit. The number of executed Whippy questions was eight on cold, zero on idle and four on each edit. Reuse within rust-analyzer does not change those counts.

Retaining the process alone did not improve edited scans here. With database retention, the median private edit took 983 ms and the median signature edit took 911 ms. Median user CPU for all six requests fell from 14.49 s to 6.36 s compared with the original worker. Median peak RSS rose from 598 to 818 MiB. The median idle scan took 846 ms, up from 676 ms. Keep the [admission limits](../tools/worker/README.md) in mind when running several sessions. Set `WHIPPY_SESSION_SCANS=1` to discard inference after each batch.

Every warm request still loads current inputs for validation. Idle cost and memory growth across longer edit streams need further measurement. The small workspace and changing host load preclude a throughput or tail-latency claim for large projects.

## Public underscore fields

Run `python3 scripts/check-public-underscore-fields.py PATH_TO_NAGZ` with
the pinned drivers. Both modes matched the original directly public
field controls and their scoped levels. Pinned Clippy exempts an alias
of the standard `PhantomData` marker. Pinned Nagz and Whippy's Nagz mode
report that alias. In a separate re-export control, pinned Clippy
reported an indirectly public field that pinned Nagz skipped. Whippy
currently requires directly established public visibility. Generated
fields and configured visibility variants remain outside this check.

## Nagz default eligibility

The default eligibility boundary uses the 184 names accepted by the
pinned binary. Whippy applies its default levels within that boundary
and honors explicit settings. Run
`python3 scripts/check-nagz-default-surface.py PATH_TO_NAGZ` for two
shared default findings, two excluded defaults, explicit overrides and
served edit reversal. The inventory does not establish every upstream
default level.
