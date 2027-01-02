# Whippy

Prioritize fast feedback on cold, warm and edited scans. Scan locked Rust workspaces offline. Never compile inspected packages or run their build scripts. Use stable Rust and isolate semantic analysis in whippy-worker. Keep Cargo jobs at four. Use Luna for delegated code and test design. Only the lead builds and runs checks. Keep coding in parallel during benchmarks. On shared machines report host contention and validate cache counters and clean equivalence independently of wall time. Reserve speed claims for controlled runs.

- Write English identifiers and concise documentation. Cite the command behind each measurement. Use "section N" for references.
- Keep crates flat and focused. One module and test file per rule. Pass typed evidence into rules. Keep file IO and workspace traversal outside them.
- Model states and errors with enums. Propagate failures, including read and parse errors. Borrow before cloning. Use thiserror at boundaries and anyhow only in tools or tests.
- Cargo.toml denies unwrap, expect, panic and indexing across all targets. Use scoped test exemptions and reasoned expectations. Keep dependencies permissively licensed or MPL-2.0.
- Prioritize breadth for default and project-enabled lints. Read the pinned Clippy and rustc checks and their guards. Adapt them to written syntax and selective rust-analyzer evidence. Preserve applicable notices in THIRD_PARTY.md. Use only published documentation and original black-box controls for nagz.
- Compare original positive and negative cases with the pinned driver. Name gaps per lint and regenerate docs/lint-status.md with target/release/whippy --lint-status.
- Commit a failing control before its fix. Never weaken tests or squash changes. Use sh scripts/gate.sh for edits, --test or --clippy for focused checks and --full for combined verification. End commits with a model Co-Authored-By trailer when applicable.
- Use jj. Push only reviewed main or reviewed PR branches. Never push local archives, customer inputs or private history. Releases and crate publication require the owner's approval.
- Keep Whippy project-independent. Public code, docs, Qew evidence, issues and PRs use synthetic examples only for private integrations. Keep downstream names, paths, links, IDs, fixtures and adoption work in the private repository and ledger.

## Qew

- Use this checkout's .qew/config.toml. Keep HANDOFF.md, docs/plan.md and GitHub issue checklists current.
- One PR per agent. Use `qew pr open ID --head BRANCH --remains ID --body-file FILE` for work awaiting combined verification. Link the issue and Qew ID, separate red and green jj changes and checkable results. Tick verified boxes with `qew pr check`. Preserve merge commits.
- Work in parallel on independent tasks with Luna-only agents in isolated jj workspaces. Open one PR per agent with its Qew item, issue and checklist. The lead alone builds and runs checks in the default workspace, using one target directory and four Cargo jobs. Clean up each workspace promptly once its PR is reachable.
- If a gate exceeds 60 seconds, run `qew pr union --dry-run LEAD OTHER...`, then `qew pr union LEAD OTHER...` for compatible PRs. Verify the combined head once before merge, preserving change IDs and per-item evidence.
- Declare every epic, issue and task. Directions use `--scope goal --goal TEXT --review-point TEXT`. Split into deliveries with `--scope finishable --problem TEXT --where BOUNDS --done-when CHECK`.
- Before filing run `qew plan review` on the proposal. Require a fixed-price boundary, exclusions and independent checks that catch plausible wrong results. Never invent or weaken checks after implementation.
- Review existing work with `qew plan review ID`. Amend incomplete terms before claiming with `qew start ID --reviewed REV`.
- Record measured outcomes with `qew evidence ID --change JJID --pass-check 1 "observed result"` or `--fail-check`. Once all checks pass and changes land, run `qew complete ID` and stop that delivery.
- File tangents separately with `--discovered-from ID`. Add dependencies only when a check cannot pass without them.
