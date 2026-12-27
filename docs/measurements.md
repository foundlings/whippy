# Reproducing the comparisons

Build both release binaries as in the README and create scratch with `mkdir -p scratch`. The standalone baseline on rustc 1.100.0 uses these commands.

| Command | Matched | Missed | Extra |
|---|---:|---:|---:|
| `python3 scripts/compare-ui.py` | 174 | 492 | 0 |
| `python3 scripts/compare-live.py` | 11 | 6 | 0 |
| `python3 scripts/check-macros.py` | 23 | 0 | 0 |
| `python3 scripts/check-resolved.py` | 23 | 0 | 0 |
| `python3 scripts/check-async-trait.py` | 42 | 0 | 0 |

UI scores use pinned Clippy stderr for selected names and preserve duplicate primary sites. A synthetic workspace cannot reproduce every auxiliary crate, feature or harness. The live comparison uses the current driver on corpus/control/main.rs. Read comparison.json in the printed directory. Never combine these populations or infer parity from a quiet run.

`python3 scripts/check-lint.py needless_pass_by_value match_same_arms must_use_candidate large_enum_variant collapsible_if dropping_copy_types too_many_arguments` checks selected locations in synthetic packages. `python3 scripts/check-changed-types.py` compares affected enum diagnostics to Clippy. The original fixture also edits the consumer package, so alone it only proves same-selection behavior.

For timings set `WHIPPY_TRACE=1` and use `/usr/bin/time -l` on macOS. Record toolchain, changed path count, CPU, elapsed time, peak RSS, diagnostics and gaps. Compare identical inputs with a fresh WHIPPY_CACHE_DIR and on reuse. Worker phase times overlap across threads. A traversal-only run omits inference and policy evaluation.
