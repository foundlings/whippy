<p align="center">
  <img src="assets/whip.gif" alt="Whippy’s animated whip" width="128" />
</p>

# Whippy

Whippy is an independent linter for Rust. It looks for diagnostics you would see from Clippy and rustc **without compiling the project you inspect**. Use it to review a change while another part of the workspace is broken, or to check a project before paying for a full build.

The goal is fast feedback after an edit. We check individual rules against Clippy. The [measurement guide](docs/measurements.md) separates the cost of a first scan from the cost of repeating one.

The scanner reads Cargo metadata, configuration, attributes and Rust source. A separate worker uses rust-analyzer libraries to answer questions about types, methods, constants and macros. For example, Whippy distinguishes an Option unwrap from a method named unwrap on your own type.

## Install from source

Use rustup with the pinned stable toolchain. Build both binaries and keep them in the same directory. These commands assume a Unix shell.

```sh
git clone https://github.com/foundlings/whippy.git
cd whippy
cargo build --locked --release -p whippy -p whippy-worker
mkdir -p "$HOME/.local/bin"
install -m 755 target/release/whippy target/release/whippy-worker "$HOME/.local/bin/"
export PATH="$HOME/.local/bin:$PATH"
```

## Try it

The inspected Cargo project needs a lockfile and locally available dependencies. Install rust-src for the toolchain selected by the project. Whippy runs Cargo metadata offline. Missing dependencies and broken manifests can prevent setup.

```sh
demo=$(mktemp -d)
cargo new --quiet --vcs none --name example "$demo/example"
cd "$demo/example"
rustup component add rust-src
cargo generate-lockfile --offline
printf '%s\n' '#![deny(clippy::unwrap_used)]' 'pub fn read(x: Option<u8>) -> u8 { x.unwrap() }' > src/lib.rs
whippy .
```

Expect a finding on line 2 and exit code 1. Use the same commands in a locked Rust package or workspace. For an existing Git checkout, choose a base commit present locally.

```sh
whippy . --message-format=json
whippy . --changed HEAD
whippy . --base HEAD --evidence --message-format=json
whippy --lint-status
```

- `--changed` focuses on modified and untracked Rust files and selected affected consumers. Check the reported gaps for inputs outside that scope.
- `--base` selects target units containing changes, falling back to full selection for uncertain inputs.
- `--evidence` shows the worker's answers. `--serve` reads one `scan` line per request and writes JSON lines. It reuses parsed files and keeps an isolated semantic worker. Compatible edits update its rust-analyzer database after a full source check. A worker failure is visible in the report. The next request can start a replacement. Separate runs can reuse Cargo metadata and semantic answers. A source edit invalidates answers for its source root and dependent roots. Shared macro inputs or a changed project graph can invalidate both modes. Use a full scan in CI.
- `--no-default-features` scans the workspace with Cargo's default features disabled. The selection applies to clean and served scans and changes the Cargo graph used by target filtering and semantic analysis.
- Human lint headers and JSON `severity` agree in every profile. Warn produces `warning`, and deny or forbid produces `error`. Setup and source inspection diagnostics keep their existing format. Run `python3 scripts/check-bounds.py` for level controls.
- Exit codes are 0 for complete and clean, 1 for findings, 2 for setup or usage errors and 3 for incomplete coverage without findings. Read coverage and configuration gaps even on 1.

## Lint levels

Use `whippy . -W clippy::unwrap_used -D warnings` to enable the rule and turn warnings into errors. Whippy accepts `-A` (`--allow`), `-W` (`--warn`), `-D` (`--deny`) and `-F` (`--forbid`). Use a separate name, a joined short form such as `-Dwarnings`, or a long form such as `--warn=clippy::unwrap-used`. Names accept hyphens and underscores.

Whippy applies manifest priorities, command-line options in order, then source attributes. Forbid remains in effect. The `warnings` selector affects checks at warning level. Group settings reach only the rules Whippy implements. Inspect `configuration_gaps` and the [coverage table](docs/lint-status.md) for incomplete groups and unknown names. The scanner does not implement `--force-warn`, `--cap-lints` or rustc's conflict diagnostics for overriding a forbid.

## Diagnostic profiles

Use `whippy . --compat=clippy` for Clippy’s exit convention and `too_many_arguments` location. This profile returns 0 for warnings alone or an incomplete scan with no findings, 1 for error findings and 2 for setup errors. **Exit 0 can still mean incomplete coverage.** Check the JSON outcome, coverage and configuration gaps. For gates that require a complete scan, keep the default exit policy.

The Clippy profile points to the start of the declaration. It also uses conservative integer width estimates for unsigned reductions and warns about unchecked extraction from signed `checked_abs` and `checked_isqrt` results. It can report unsuffixed closure outputs even if the result type is constrained. See `python3 scripts/check-profile-casts.py` and `python3 scripts/check-numeric-fallback.py` for controls. The Clippy profile also reports some redundant closures that call through `Deref`. Moving a dereference outside a closure can change when code runs, so these warnings have no automatic edit.

For ordered comparisons with a bit mask, the Clippy profile also reproduces [known differences in the reported truth value](docs/measurements.md#diagnostic-profiles). The default mode reports the evaluated value.

The Clippy profile works with `--serve` and `--message-format=json`. Run `python3 scripts/check-profiles.py` for the covered conventions.

For a breakdown of repeated work, set `WHIPPY_METRICS=1` and read the [semantic cache counters](tools/worker/README.md) on standard error. The [incremental analysis plan](docs/incremental.md) describes which edits invalidate results. Reproduce the [served edit measurements](docs/measurements.md#served-edits) with `python3 scripts/benchmark-edits.py --consumers 2 --samples 3`.

## Coverage and limits

The [Clippy catalog](docs/clippy-catalog.md) and [rustc catalog](docs/rustc-catalog.md)
show which checks Whippy supports and where gaps remain. The
[measurement guide](docs/measurements.md#retained-locations-and-independent-replay)
explains how we test individual rules. A match in the [ordinary replay](docs/clippy-scan.md)
confirms the lint name, starting location and severity. End positions and fix
suggestions need separate checks. Check your project’s findings before removing a compiler job.

[Compare saved Clippy and Whippy reports](docs/project-comparison.md) to see which findings a change to your CI gate would lose. The offline comparison reports missing, extra and repeated sites, severity differences, coverage gaps and missing edits.

Whippy checks selected unused imports, parameters, private functions, feature declarations, loops, semicolons, numeric and string literals, formatting, attributes, documentation, arithmetic, method calls, signatures, collection types, match arms, lint expectations and configured restrictions. It follows some declarative and built-in macro expansions. See the [Clippy inventory](docs/clippy-catalog.md), [rustc inventory](docs/rustc-catalog.md), [generated coverage table](docs/lint-status.md) for the exact scope of each check and [comparison notes](docs/measurements.md) for how to reproduce the evidence.

Read the [upstream implementation notes](docs/implementation-references.md) for the specific decisions behind each check. Human reports count exact, partial and unsupported checks in the Whippy registry. Upstream lints missing from the registry are listed as untracked in the inventories.

The [live compiler comparison](docs/measurements.md#live-compiler-controls) checks built-in diagnostics from both rustc and the Clippy driver. The [Clippy UI comparison](docs/measurements.md#retained-locations-and-independent-replay) counts expected diagnostic occurrences separately from distinct lint names. Multiple examples of the same rule contribute multiple occurrences. The [full Clippy test inventory](docs/clippy-suite.md) and [reference index](docs/clippy-references.md) show which upstream cases and fix expectations are still outside the comparison. A [broader scan](docs/clippy-scan.md) also counts missed occurrences for unimplemented rules and records missing fixture requirements.

Whippy also reports E0063 for some direct record initializers with missing fields. This compiler diagnostic is separate from configurable lints. Updates with a base expression, conditional fields and generated expressions are outside this check.

Clippy runs with the compiler. Whippy uses an independent project model and can miss target-specific features, generated code and type information. It does not run build scripts or procedural macros, borrow-check the program or prove it builds. No rule has full parity yet. **Keep running Clippy.**

Cargo may update local caches. Whippy caches resolved metadata and semantic answers under `$XDG_CACHE_HOME/whippy` or `~/.cache/whippy`. Set `WHIPPY_CACHE_DIR` to a directory you control or an empty string to disable disk reuse. Treat this directory as private. Answers may contain source paths and expansion details. New entries occupy at most 160 MiB, excluding temporary writes and older cache formats. See [cache measurements](docs/measurements.md).

## Write a rule against captured evidence

[option-unwrap](examples/option-unwrap/src/main.rs) reads a JSON report on stdin and writes matching facts by file. Build it with `cargo build --locked --release -p option-unwrap`. Run `target/release/option-unwrap < report.json` on a capture made with `whippy . --message-format=json --evidence`.

The example selects built-in `Option::unwrap` and keeps unavailable definition answers as gaps. It can only inspect questions Whippy already asked. Check the original report's outcome separately for incomplete scans. Run `python3 scripts/check-methods.py` after building the example and both release binaries to verify the rule and its dependency tree.

## License

You may use Whippy under either the MIT License or the Apache License, Version 2.0. Third-party material retains its own terms.

[Contributing](CONTRIBUTING.md) · [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE) · [Third-party notices](THIRD_PARTY.md)
