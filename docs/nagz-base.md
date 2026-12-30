# Changed diagnostics against nagz 0.1.0

Run `python3 scripts/compare-nagz-base.py PATH_TO_NAGZ --require-compat --check` with the
[digest-pinned binary](nagz-inventory.md) and the release Whippy pair.

These controls use an original Git package and explicit warning levels.
Each Whippy column gives total diagnostics and matches against the release's
base comparison. Matches require exact paths, line and column starts, lint
names, severity and multiplicity.

| Edit | Changed paths | nagz base | Whippy full | Whippy changed | Whippy base |
| --- | ---: | ---: | ---: | ---: | ---: |
| Clean HEAD | 0 | 0 | 2 / 0 | 0 / 0 | 0 / 0 |
| Shifted warning | 1 | 0 | 2 / 0 | 1 / 0 | 0 / 0 |
| Added occurrence | 1 | 2 | 3 / 2 | 2 / 2 | 2 / 2 |
| Changed lint | 1 | 1 | 2 / 1 | 1 / 1 | 1 / 1 |
| Changed function | 1 | 1 | 2 / 1 | 1 / 1 | 1 / 1 |
| Removed warning | 1 | 0 | 1 / 0 | 0 / 0 | 0 / 0 |
| Untracked Rust file | 1 | 1 | 2 / 0 | 0 / 0 | 1 / 1 |
| Staged Rust file | 1 | 1 | 2 / 0 | 0 / 0 | 1 / 1 |
| Renamed Rust file | 3 | 1 | 2 / 1 | 1 / 1 | 1 / 1 |
| Inline module owner | 1 | 1 | 2 / 1 | 1 / 1 | 1 / 1 |
| Denied inherent method | 1 | 1 | 2 / 1 | 1 / 1 | 1 / 1 |
| Shadowed macro | 1 | 1 | 2 / 1 | 1 / 1 | 1 / 1 |
| Divergent base | 1 | 0 | 2 / 0 | 2 / 0 | 0 / 0 |
| Repeat divergent base | 1 | 0 | 2 / 0 | 2 / 0 | 0 / 0 |

Moving a warning within its function keeps the count unchanged. Increasing
the count from one to two emits both current diagnostics. Changing the lint
or function name creates a new count. The release also sees staged and
untracked Rust files and counts a renamed file at its new path.

Whippy's changed selection checks selected reachable files. In the nagz
profile, base comparison counts written standard output macros by path, lint
and named owner in the supported package shape. JSON reports put the
counts for emitted groups in `diagnostic_counts`; they include the current
and previous counts. Other base inputs retain affected-target analysis with
a coverage gap. Native and Clippy base selection use affected-target analysis.
An invalid base exits with status 3 in nagz and 3 in Whippy.
