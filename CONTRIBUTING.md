# Contributing

Read the [pinned implementation](docs/implementation-references.md) and its shared helpers first. Check the upstream license and retain applicable notices in [THIRD_PARTY.md](THIRD_PARTY.md) for adapted code. Prefer useful coverage across default and explicitly configured rules. Keep syntax-only checks cheap and report unresolved semantic requirements. Use only published documentation and independent black-box controls for nagz.

Start with a minimal Rust program that should produce a diagnostic and a similar example that should stay quiet. Compare lint name, path, line, column and multiplicity against the installed Clippy driver. Use invented or appropriately licensed inputs. Never include another project's logs, paths, proprietary fixtures or build output.

## Choose the check you need

Install rustup, Git and Python 3.11+. Use the pinned Rust toolchain. Fetch the
implementation dependencies with `cargo fetch --locked` and the UI dependencies
with `python3 scripts/ui_workspace.py fetch`. Repeat after lockfile changes.
All gate modes run offline from the repository root.

| Command | Work |
| --- | --- |
| `sh scripts/gate.sh` | Check formatting, the saved UI inventory, reference index and recorded comparison. No build, tests or live drivers. |
| `sh scripts/gate.sh --test whippy-levels` | Run the selected package’s Rust tests. Omit the package to test the workspace. |
| `sh scripts/gate.sh --clippy whippy` | Check all targets of the named package with warnings denied. Omit the package to check the workspace. |
| `sh scripts/gate.sh --full` | Verify a combined integration, including all-target Clippy, a shared release build, parallel Rust tests, generated reports, Python tests, live comparisons and cache and edit controls. |

A quick pass leaves the implementation and live diagnostics unverified. Use
the focused modes when an edit warrants them. Run an individual control such
as `python3 scripts/check-bools.py` against the matching release build.
The full check can compile independent reference controls. Whippy itself
must never compile the inspected package.

The ordinary and selected UI commands remove their staged files on exit,
including on a failed comparison. For diagnosis, add `--keep-replay` to
`python3 scripts/scan_ui.py --scan` or `python3 scripts/compare-ui.py`.
Use `python3 scripts/compare-ui.py --both` for the full selected comparison.
With `--keep-replay`, its reports live under `native/` and `clippy/` in the
printed directory. Only the native single-profile command accepts
`--write-baseline`.
Save the evidence you need and remove the printed directory after review.

Rust tests use Cargo’s built-in harness with four test threads in each
test executable. Keep related tests in modules of the existing target so
they share one process. Avoid a separate integration executable per lint.
During parallel work, rule authors write code and tests. The lead runs
compilation and checks on the combined changes.

Keep reusable syntax facts separate from type evidence and lint decisions. Put a narrow question in crates/evidence, implement the answer in tools/worker and apply policy in the scanner. Use typed errors and preserve unknown evidence. Update the coverage registry and regenerate the table with `target/release/whippy --lint-status > docs/lint-status.md`. Commit failing controls separately from implementation.

Use GitHub issues for discussion. Maintainers track work with [qew](https://github.com/foundlings/qew). The issue mirror is configured in .qew/config.toml. A ledger checkout is unnecessary for building, scanning or testing.

Unless you explicitly state otherwise, contributions you intentionally submit for inclusion in Whippy are licensed under both MIT and Apache-2.0, allowing recipients to choose either license.

## Planning with Qew

For parallel work, keep one reviewed branch and PR per contributor. Use
`qew pr open ID --head BRANCH --remains ID --body-file FILE` when the
acceptance checks include combined verification. Link the Qew item and
GitHub issue, name the separate failing and implementation changes, and
list individual checks under `## Progress`. Use `qew pr check NUMBER ID`
for verified results. Preserve the change IDs in merge commits. Leave
the issue open until public verification passes.

- Use `qew plan review --from-file plan.jsonl` to review a proposed batch. State the expected result for each check.
- Declare every epic, issue and task. Directions use `--scope goal --goal TEXT --review-point TEXT`. Split into deliveries with `--scope finishable --problem TEXT --where BOUNDS --done-when CHECK`.
- Before filing run `qew plan review` on the proposal. Require a fixed-price boundary, exclusions and independent checks that catch plausible wrong results. Never invent or weaken checks after implementation.
- Review existing work with `qew plan review ID`. Amend incomplete terms before claiming with `qew start ID --reviewed REV`.
- Record measured outcomes with `qew evidence ID --change JJID --pass-check 1 "observed result"` or `--fail-check`. Once all checks pass and changes land, run `qew complete ID` and stop that delivery.
- File tangents separately with `--discovered-from ID`. Add dependencies only when a check cannot pass without them.
