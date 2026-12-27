# Whippy

Prioritize fast feedback on cold, warm and edited scans. Scan locked Rust workspaces offline. Never compile inspected packages or run their build scripts. Use stable Rust and isolate semantic analysis in whippy-worker. Keep Cargo jobs at four. Overlap small builds only with CPU and memory headroom. Run benchmarks in isolation.

- Write English identifiers and concise documentation. Cite the command behind each measurement. Use "section N" for references.
- Keep crates flat and focused. One module and test file per rule. Pass typed evidence into rules. Keep file IO and workspace traversal outside them.
- Model states and errors with enums. Propagate failures, including read and parse errors. Borrow before cloning. Use thiserror at boundaries and anyhow only in tools or tests.
- Cargo.toml denies unwrap, expect, panic and indexing across all targets. Use scoped test exemptions and reasoned expectations. Keep dependencies permissively licensed or MPL-2.0.
- Use Clippy as a per-rule oracle, nagz as a black-box performance reference and rust-analyzer libraries for selective semantic queries. Name gaps per lint and report incomplete coverage. Regenerate docs/lint-status.md with target/release/whippy --lint-status. Never copy nagz. Preserve upstream notices in THIRD_PARTY.md.
- Commit a failing control before its fix. Never weaken tests or squash changes. Run sh scripts/gate.sh. End commits with a model Co-Authored-By trailer when applicable.
- Use jj in colocated checkouts. Push only reviewed main. Never push local archives, customer inputs or private history. Releases and crate publication require the owner's approval.

## Qew

- Use this checkout's .qew/config.toml. Keep HANDOFF.md and docs/plan.md current.
- Declare every epic, issue and task. Directions use `--scope goal --goal TEXT --review-point TEXT`. Split into deliveries with `--scope finishable --problem TEXT --where BOUNDS --done-when CHECK`.
- Before filing run `qew plan review` on the proposal. Require a fixed-price boundary, exclusions and independent checks that catch plausible wrong results. Never invent or weaken checks after implementation.
- Review existing work with `qew plan review ID`. Amend incomplete terms before claiming with `qew start ID --reviewed REV`.
- Record measured outcomes with `qew evidence ID --change JJID --pass-check 1 "observed result"` or `--fail-check`. Once all checks pass and changes land, run `qew complete ID` and stop that delivery.
- File tangents separately with `--discovered-from ID`. Add dependencies only when a check cannot pass without them.
