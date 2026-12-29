# Compare a project with its existing Clippy job

Before changing a CI gate, check which warnings and errors it would lose.
Keep a Cargo JSON stream from a trusted Clippy job and a full Whippy JSON
report from the same source revision. Use the same toolchain, lint flags,
targets, configuration and features wherever supported. Look for differences
in test selection and unsupported settings. The comparison reads saved data
offline. It never runs a compiler, reads project source, applies fixes or
contacts a service.

Use `--diagnostic-occurrences=target` when the reference includes each
target compilation. The option preserves findings from normal and test
units independently, including in `--serve`. The default compact report
shows a shared source finding once across those modes.

Use the existing job's `--message-format=json` output, including the final
`build-finished` record. Capture a Whippy report with
`whippy . --compat=clippy --message-format=json > whippy.json` and retain it
even when the scanner exits with findings. Run the following from the Whippy
checkout, substituting your own paths.

```sh
python3 scripts/compare-project.py --root /path/to/workspace \
  --cargo cargo.jsonl --whippy whippy.json > comparison.json
```

Exit 2 means an invalid input or command. Exit 1 signals a discrepancy,
incomplete scan, missing mode, configuration gap, unlocated message, multiple
primary spans or missing edit. Exit 0 means the observed sites agree under
the comparison below. No exit code certifies coverage of unexercised checks.
Check that the inputs really share a revision. The tool cannot verify that.

The output contains totals and one row per diagnostic code. It leaves out
source text, paths, target names, replacement text and messages. Keep raw
reports private. Check diagnostic names before sharing aggregate results.

## Interpreting a comparison

- An occurrence has a code, workspace-relative path, target, first primary
  line and column, mode and severity. Repeated occurrences count separately.
  A shifted primary start produces a missing site and an extra site.
- The top-level `counts` and `lints` preserve all occurrences and determine
  the exit status. Within `distinct`, `reference` and `observed` count unique
  keys on each side. Its `counts` and `lints` compare each key once. A key
  keeps the recorded mode, including an unknown mode, and the severity.
  Use this view to prioritize missing checks. Review suggestions, multiple
  primary spans and unlocated messages in the top-level report.
- Known modes are matched first at each severity. Cargo often omits
  `profile.test` on messages. Such a record can consume one remaining
  occurrence in either mode and contributes to `unspecified_mode`. It cannot
  prove the test harness was the same.
- `wrong_level` pairs unmatched locations with the opposite severity.
  `unregistered` is the subset of reference sites missing from the registry.
  `coverage` counts registry entries by support level. An unregistered site
  may already be counted in `missing`. Do not add the two.
- `unobserved` counts sites lost to a failed Whippy setup. Review
  `cargo_success`, `whippy_outcome`, `whippy_issues`, `unlocated` and `gaps`
  before drawing conclusions. Locations outside the supplied root and paths
  containing parent traversal stay unlocated. No path remapping is inferred.
- `multiple_primary` counts messages with more than one primary span. The
  primary-start counts use the first span. Separate matched, missing and
  extra primary-sequence totals compare all reported ranges in order.
  `suggested_edits` counts spans carrying replacements,
  including deletions and child suggestions. Edit groups must agree on the
  diagnostic anchor, full edit ranges, replacements and applicability.
  `matched_edits`, `missing_edits` and `extra_edits` count the individual
  parts of matched or unmatched groups. Message wording is outside this
  comparison.

## Initial observations

These historical results use Rust 1.100 and Whippy at `68cd2da90b0e`.
Run `python3 scripts/check-replay.py` to repeat the licensed source controls
with the current build. They use isolated manifests and independent
directories for the driver and scanner. The gate checks the three pinned
integer divisions and requires cold, warm and two served reports to agree.

| Input | Matched | Missing | Unregistered | Extra | Missing edits |
| --- | ---: | ---: | ---: | ---: | ---: |
| itoa source | 2 | 3 | 0 | 0 | 0 |
| arrayvec source | 1 | 16 | 7 | 0 | 3 |
| Whippy workspace with pedantic enabled | 0 | 205 | 205 | 8 | 138 |

Twelve misses were `unexpected_cfgs` on features omitted by the replay
manifests. Their counts describe these manifests only. The other seven
were in arrayvec, including four missing safety sections.

For the workspace row, use two clean copies of the indicated revision and
the command above. The reference job ran
`cargo clippy --offline --locked --message-format=json --workspace --all-targets -- -Wclippy::pedantic`
on one copy. The unbuilt copy used
`whippy . --compat=clippy --message-format=json -Wclippy::pedantic`.
The scan visited 22 members and 44 target units. Cold and warm reports
agreed. The largest missing groups were 44 `missing_errors_doc`, 24
`too_many_lines`, 21 `implicit_clone` and 20 `doc_markdown` sites. All eight
extra errors were `wildcard_enum_match_arm`. There were no paired severity
differences. Cargo omitted the mode in all three comparisons.

## Expanded rule set

Repeating the same commands on the frozen inputs after adding feature checks,
the wildcard split and 20 rule families gave these results.

| Input | Matched | Missing | Unregistered | Extra | Missing edits |
| --- | ---: | ---: | ---: | ---: | ---: |
| itoa source | 5 | 0 | 0 | 0 | 0 |
| arrayvec source | 10 | 7 | 7 | 0 | 3 |
| Whippy workspace with pedantic enabled | 12 | 193 | 171 | 0 | 138 |

The source replays now match all twelve feature warnings. The third row
uses the same saved Clippy report from the earlier run. Five matches came
from item placement, five from raw string delimiters, one from binding
names and one from a Boolean-heavy struct. Cold and warm results agreed.
The workspace still needs its existing Clippy job.

## Complete primary comparisons on the source replays

After the documentation, method and trait checks landed, `python3 scripts/check-replay.py`
matched all five primary diagnostics on itoa and all 17 on arrayvec. The comparison
checks the target, primary location, level and multiplicity. It rejects extra or
missing diagnostics. Cold, warm and both served reports agreed. The arrayvec
comparison still lacks three suggested edits. These inputs contain selected
source files with controlled manifests. The results apply only to those inputs.

Before the five targeted changes, the frozen Whippy comparison with pedantic checks
matched 106 of 205 primary occurrences. Both cold and warm scans give the same
report. The 99 misses include 22 `missing_errors_doc`, 17 `nonminimal_bool`
and 11 `too_many_lines`. Four misses are for unregistered lints. No extra sites
or severity differences remain in this run. All 138 suggested edits are still
missing. The driver omitted the mode on all 205 occurrences, so mode agreement is
unverified. A constructor in a private module had produced an extra finding.
`python3 scripts/check-constructor-visibility.py` checks when re-exporting its
type makes the constructor reachable.

Running `python3 scripts/compare-project.py` on those same saved reports
shows why the distinction matters. The 205 reference occurrences have 121
distinct keys. Whippy matched 106, missed 15 and added none. Ten distinct
misses came from `nonminimal_bool`, two from `unnecessary_wraps` and one each
from `stable_sort_primitive`, `unicode_not_nfc` and `unnecessary_debug_formatting`.
The cause of the other 84 repeated occurrences is unknown. Matching a key
once does not establish that all builds or test configurations were covered.

## Rechecking the frozen workspace

On the same source and saved Cargo stream, `python3 scripts/compare-project.py`
now matches **121 of 121 distinct keys** on cold and warm scans. Neither scan
added a key or changed a level. The two Whippy JSON reports agree. The strict
comparison still fails. Whippy reported 121 of 205 occurrences and supplied
none of the 138 expected edits. Cargo omitted the mode from every record.
There is no evidence that the 84 repeated occurrences are redundant.

| Change | Additional distinct keys | Independent comparison |
| --- | ---: | --- |
| Negated standard predicates | 10 | `python3 scripts/check-boolean-predicates.py` |
| Success constructors and aliases | 2 | `python3 scripts/check-result-wraps.py` |
| Standard slice sorting | 1 | `python3 scripts/check-primitive-sort.py` |
| Literal normalization | 1 | `python3 scripts/check-nfc.py` |
| Debug formatting of OS strings | 1 | `python3 scripts/check-debug-output.py` |

This is one workspace at one revision. Use the existing project job and a
matching Whippy scan to repeat the comparison before changing a merge gate.

## Attributing the repeated diagnostics

A separate Clippy 1.100 run used an archive of Whippy
`68cd2da90b0e87d8b0655a5e898dbf4ed1f8f93c` and a fresh reference target
directory. The reference command was:

```sh
cargo +1.100 clippy --offline --locked --message-format=json --workspace --all-targets -- -Wclippy::pedantic
```

A reference-only compiler wrapper captured the arguments, exit status and
diagnostic JSON for each Clippy invocation. It read the mode from the
presence of `--test` and associated messages by crate name, crate root and
diagnostic payload. Matching normalized checkout paths and removed rendered
text. The original diagnostic multiset reconciled with the fresh capture
without any unpaired messages. All 84 repeated payloads occurred once in
each mode. A control with both artifacts and a normal-only warning checked
the danger of inferring mode from artifact presence. A separate control
kept two identical messages emitted within normal mode as two occurrences.

| Mode | Reference occurrences | Matched | Missing | Extra | Wrong level | Missing edits |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Normal | 84 | 84 | 0 | 0 | 0 | 45 |
| Test | 121 | 37 | 84 | 0 | 0 | 93 |
| Total | 205 | 121 | 84 | 0 | 0 | 138 |

Both saved Whippy reports, cold and warm, produced these counts. The
original comparison remains available with all modes recorded as unknown.
All missing primaries in this frozen workspace were from test builds.

## Comparing target occurrences

On the frozen workspace above, the target-occurrence report from
`whippy . --compat=clippy --message-format=json -Wclippy::pedantic --diagnostic-occurrences=target`
matched the mode-attributed reference at all 84 normal and 121 test
primary starts. There were zero extras, misses or severity differences.
The comparison still reports 138 missing edits and one message with a
second primary span. Compact output matched 121 occurrences.

## Grouped raw-pointer casts in ArrayVec

Use two copies of the published ArrayVec 0.7.8 crate at
`0cb664cf505844348538230479b0040b44f3faf1`, keeping its lockfile
unchanged. The lockfile SHA-256 is
`836fac8a5903ba3577f902daba4399cedd0ef50dfd62a83dbe0c5abdafceea37`.
Stage the locked dependencies and run each command in its own copy
with separate target directories.

```sh
cargo +1.100 clippy --offline --locked --lib --message-format=json -- -Wclippy::ptr_as_ptr
CARGO_NET_OFFLINE=true whippy . --compat=clippy --message-format=json -Wclippy::ptr_as_ptr
```

For normal-mode `ptr_as_ptr` diagnostics, all seven primary locations
and warning levels matched. The two grouped casts start at the
opening parenthesis. Whippy's complete cold and warm reports agreed.
