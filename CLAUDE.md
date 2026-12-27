# Whippy

Scan locked Rust workspaces offline. Never compile inspected packages or run their build scripts. Use stable Rust and isolate semantic analysis in whippy-worker. Keep jobs at four and run one Cargo command at a time.

- Write English identifiers and concise documentation. Cite the command behind each measurement. Use "section N" for references.
- Keep crates flat and focused. One module and test file per rule. Pass typed evidence into rules. Keep file IO and workspace traversal outside them.
- Model states and errors with enums. Propagate failures, including read and parse errors. Borrow before cloning. Use thiserror at boundaries and anyhow only in tools or tests.
- Cargo.toml denies unwrap, expect, panic and indexing across all targets. Use scoped test exemptions and reasoned expectations. Keep dependencies permissively licensed or MPL-2.0.
- Keep Clippy alongside Whippy. Name gaps per lint and report incomplete coverage. Regenerate docs/lint-status.md with target/release/whippy --lint-status. Never copy nagz. Preserve upstream notices in THIRD_PARTY.md.
- Commit a failing control before its fix. Never weaken tests or squash changes. Run sh scripts/gate.sh. End commits with a model Co-Authored-By trailer when applicable.
- Use jj in colocated checkouts. Push only reviewed main. Never push local archives, customer inputs or private history. Releases and crate publication require the owner's approval.
- Track work in qew using .qew/config.toml. Run qew ready, start, evidence and complete. Keep HANDOFF.md and docs/plan.md current.
