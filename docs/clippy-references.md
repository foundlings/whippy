# Clippy reference locations

The [full test inventory](clippy-suite.md) has 1263 stderr files. The [index](../corpus/clippy/references.jsonl) attributes 10774 primary locations to 769 distinct Clippy lint names. These are expected diagnostics. See [measured results](measurements.md#retained-locations-and-independent-replay) for actual Whippy matches on the selected inputs.

| Classification | Files | Errors | Warnings | Indexed occurrences |
| --- | ---: | ---: | ---: | ---: |
| indexed | 1012 | 10774 | 0 | 10774 |
| internal | 15 | 66 | 0 | 0 |
| unsupported revision | 75 | 1000 | 0 | 0 |
| unmapped message | 91 | 678 | 0 | 0 |
| annotation or path mismatch | 26 | 178 | 0 | 0 |
| ambiguous attribution | 15 | 113 | 0 | 0 |
| coded compiler error | 9 | 16 | 0 | 0 |
| unlocated diagnostic | 11 | 70 | 0 | 0 |
| warning present | 9 | 5 | 14 | 0 |
| Total | 1263 | 12900 | 14 | 10774 |

Each line describes one output and its non-summary diagnostic counts. The sources map stores repeated triples of lint name, one-based line and column. All indexed locations have error severity in the upstream test harness. Default levels in the [driver catalog](clippy-catalog.md) can differ.

The index uses [Clippy test annotations](https://doc.rust-lang.org/clippy/development/adding_lints.html#testing) and the [ui_test marker rules](https://github.com/oli-obk/ui_test#supported-comment-annotations). A marked secondary line must match the displayed source excerpt. Different lints at different columns on one line require independent message checks. A Cargo case needs one unambiguous driver lint and recorded source paths. A supported 64-bit revision keeps its own output identity.

Any unresolved diagnostic excludes the entire file. The classification gives one reason per excluded file. These counts include compiler messages and internal tests. Neither a missing stderr file nor an unindexed output certifies a quiet input.

Run `python3 scripts/clippy_index.py --check` offline to validate the release inventory, names, path membership, multiplicity and the selected case comparison. Run `python3 scripts/clippy_suite.py --fetch` once, then `python3 scripts/clippy_index.py --verify` to reconstruct every record offline from the complete verified suite. Use `--write` to regenerate both files.
