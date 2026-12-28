# Contributing

Read the [pinned implementation](docs/implementation-references.md) and its shared helpers first. Check the upstream license and retain applicable notices in [THIRD_PARTY.md](THIRD_PARTY.md) for adapted code. Prefer useful coverage across default and explicitly configured rules. Keep syntax-only checks cheap and report unresolved semantic requirements. Use only published documentation and independent black-box controls for nagz.

Start with a minimal Rust program that should produce a diagnostic and a similar example that should stay quiet. Compare lint name, path, line, column and multiplicity against the installed Clippy driver. Use invented or appropriately licensed inputs. Never include another project's logs, paths, proprietary fixtures or build output.

Install rustup, Git, Python 3.11+ and cargo-nextest. From the root, run `cargo fetch --locked` for the implementation and `python3 scripts/ui_workspace.py fetch` for the pinned UI dependencies. Repeat after lockfile changes. Run `sh scripts/gate.sh` offline. The gate runs formatting, Clippy on all targets, release build, nextest, generated coverage verification, Python tests and live, UI, change, cache, method and macro controls. Synthetic controls may be compiled by Clippy. Whippy itself must never compile the inspected package.

Keep reusable syntax facts separate from type evidence and lint decisions. Put a narrow question in crates/evidence, implement the answer in tools/worker and apply policy in the scanner. Use typed errors and preserve unknown evidence. Update the coverage registry and regenerate the table with `target/release/whippy --lint-status > docs/lint-status.md`. Commit failing controls separately from implementation.

Use GitHub issues for discussion. Maintainers track work with [qew](https://github.com/foundlings/qew). The issue mirror is configured in .qew/config.toml. A ledger checkout is unnecessary for building, scanning or testing.

Unless you explicitly state otherwise, contributions you intentionally submit for inclusion in Whippy are licensed under both MIT and Apache-2.0, allowing recipients to choose either license.

## Planning with Qew

- Use `qew plan review --from-file plan.jsonl` to review a proposed batch. State the expected result for each check.
- Declare every epic, issue and task. Directions use `--scope goal --goal TEXT --review-point TEXT`. Split into deliveries with `--scope finishable --problem TEXT --where BOUNDS --done-when CHECK`.
- Before filing run `qew plan review` on the proposal. Require a fixed-price boundary, exclusions and independent checks that catch plausible wrong results. Never invent or weaken checks after implementation.
- Review existing work with `qew plan review ID`. Amend incomplete terms before claiming with `qew start ID --reviewed REV`.
- Record measured outcomes with `qew evidence ID --change JJID --pass-check 1 "observed result"` or `--fail-check`. Once all checks pass and changes land, run `qew complete ID` and stop that delivery.
- File tangents separately with `--discovered-from ID`. Add dependencies only when a check cannot pass without them.
