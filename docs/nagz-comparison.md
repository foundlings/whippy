# nagz diagnostic comparison

Run `python3 scripts/compare-nagz.py PATH_TO_NAGZ --check` with the pinned [0.1.0 binary](nagz-inventory.md) and release Whippy binaries. See [setup](measurements.md#nagz-inventory).

The [original controls](../corpus/black-box) use one locked package and explicit Cargo levels. Matches require the same code, path, line, column and severity, including multiplicity. This comparison excludes diagnostic prose and edits.

| Level | Control | nagz | Whippy | Native matches | Profile matches | nagz exit | Native exit | Profile exit |
| --- | --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| warn | shared | 23 | 23 | 22 | 23 | 0 | 1 | 0 |
| warn | quiet | 0 | 0 | 0 | 0 | 0 | 3 | 0 |
| deny | shared | 23 | 23 | 22 | 23 | 1 | 1 | 1 |
| deny | quiet | 0 | 0 | 0 | 0 | 0 | 3 | 0 |

## Positive locations in src/lib.rs

| Lint | nagz | Whippy |
| --- | --- | --- |
| `clippy::redundant_field_names` | 3:12 | 3:12 |
| `clippy::redundant_field_names` | 3:24 | 3:24 |
| `clippy::collapsible_if` | 6:5 | 6:5 |
| `clippy::print_stdout` | 7:22 | 7:22 |
| `clippy::print_stderr` | 9:5 | 9:5 |
| `clippy::unwrap_used` | 11:40 | 11:40 |
| `clippy::map_unwrap_or` | 12:43 | 12:43 |
| `clippy::needless_lifetimes` | 13:17 | 13:17 |
| `clippy::too_many_arguments` | 14:8 | 14:1 |
| `clippy::disallowed_methods` | 17:25 | 17:25 |
| `unsafe_code` | 20:1 | 20:1 |
| `clippy::just_underscores_and_digits` | 23:9 | 23:9 |
| `clippy::double_parens` | 24:13 | 24:13 |
| `clippy::almost_complete_range` | 25:13 | 25:13 |
| `clippy::empty_loop` | 29:5 | 29:5 |
| `clippy::collapsible_else_if` | 33:21 | 33:21 |
| `clippy::double_comparisons` | 37:5 | 37:5 |
| `clippy::if_not_else` | 41:5 | 41:5 |
| `clippy::if_same_then_else` | 45:10 | 45:10 |
| `clippy::manual_range_patterns` | 49:19 | 49:19 |
| `clippy::needless_return` | 53:5 | 53:5 |
| `clippy::needless_bool` | 57:5 | 57:5 |
| `clippy::unneeded_wildcard_pattern` | 60:22 | 60:22 |

For `too_many_arguments`, nagz points at the function name and Whippy at the start of the declaration. nagz returns success for warnings and quiet scans. Whippy returns 1 for findings and 3 for an otherwise quiet scan with incomplete coverage. The `--compat=nagz` column and exit conventions match the reference in these controls. The profile keeps Whippy coverage and gap reporting.
