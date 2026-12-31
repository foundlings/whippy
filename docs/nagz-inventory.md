# nagz release inventory

[Release 0.1.0](https://github.com/tinkworks/nagz/releases/tag/v0.1.0) for aarch64-apple-darwin and its [README](https://raw.githubusercontent.com/tinkworks/nagz/v0.1.0/README.md). Reproduce with the [inventory instructions](measurements.md#nagz-inventory).

- Archive SHA-256 `e74b77fe365b7050b2198f12481b5b202250891ddcc0dffd4a8c0616be20580f`
- Executable SHA-256 `fbe7f72a87793377e0dd3f48264a9ab3983abd2e70d56935052534fc381f3370`
- README SHA-256 `08bf0f6ceb61bda02872c046ad6dc9ee2a70ae8a4828e41cd2cdc088559b4b7c`

The README claims 184 lints. Its main scoreboard names 183. The executable accepted 184 of 1083 candidate lint names under `-W`. Candidates combine scoreboard names with Clippy and rustc checks from `clippy 0.1.100 (0ef1bc3860 2026-11-09)`. Unlisted names outside this vocabulary remain unknown.

The main scoreboard omits `clippy::macro_use_imports`. The README discusses `macro_use_imports` separately in its batch 12 notes. There is no positive finding for that lint in this inventory.

Recognition alone does not prove behavior, default level, group membership or parity. The release rejects `--help`, `-h` and `-W help` with exit 2. It exposes no catalog there.

## Options and levels

The README usage examples supply the option names. The observations below use an original one-file Rust package. Only the unwrap control was checked across levels. It produced no default finding, a warning at warn and an error at deny or forbid.

| Option | Observation |
| --- | --- |
| `--base` | Clean HEAD accepted |
| `--cache` | One warm hit after a cold miss |
| `--doc-links` | Unavailable without the types feature |
| `--document-private-items` | Unavailable without the types feature |
| `--force-warn` | force warn |
| `--package` | Unavailable without the types feature |
| `--threads` | One requested thread reported |
| `--version` | Version 0.1.0 |
| `-A` | allow |
| `-D` | deny |
| `-F` | forbid |
| `-V` | Version 0.1.0 |
| `-W` | warn |

## Group and level selectors

Probed the Clippy driver's group names, `clippy::all` and the special `warnings` selector. Acceptance does not establish which members fired.

| Selector | Accepted by `-W` |
| --- | --- |
| `clippy::all` | yes |
| `clippy::cargo` | no |
| `clippy::complexity` | yes |
| `clippy::correctness` | yes |
| `clippy::default` | no |
| `clippy::nursery` | no |
| `clippy::pedantic` | yes |
| `clippy::perf` | yes |
| `clippy::restriction` | yes |
| `clippy::style` | yes |
| `clippy::suspicious` | yes |
| `warnings` | yes |

## Pedantic selector

Run `python3 scripts/check-nagz-pedantic.py PATH_TO_NAGZ` with the
pinned binary. The original shared package compares warn and deny group
selection with exact locations, levels and multiplicity. In the Nagz
profile this group selects lints from the pinned inventory. A directly
named Whippy lint can still be enabled. The original quiet and explicit
override controls check this distinction for `must_use_candidate`.

## Configured restriction notice

Run `python3 scripts/check-nagz-restriction-notice.py PATH_TO_NAGZ` on
the original locked library with a child module. Nagz emits one notice
at the library root for configured group enablement, including an
enable followed by a group allow. The notice's individual level
controls its emission and severity. A written group independently
reports at its selector, including when configuration also enables
the group. The notice control compares these sites and levels.

## Wrapped boolean guards

Run `python3 scripts/check-nagz-wrapped-bool.py PATH_TO_NAGZ` with the pinned
binary. The original library covers standard Option and Result constructors
and a local tuple constructor. It verifies exact locations, severity and exit
status for Cargo warn and deny. The original vector-repeat probe separately
observed exit 2 for `-W clippy::zero_repeat_side_effects` on this release.

## Lint names

Names absent from both columns are omitted.

| Name | Main scoreboard | Accepted by `-W` |
| --- | --- | --- |
| `clippy::allow_attributes` | yes | yes |
| `clippy::allow_attributes_without_reason` | yes | yes |
| `clippy::almost_complete_range` | yes | yes |
| `clippy::approx_constant` | yes | yes |
| `clippy::blanket_clippy_restriction_lints` | yes | yes |
| `clippy::block_scrutinee` | yes | yes |
| `clippy::blocks_in_conditions` | yes | yes |
| `clippy::borrowed_box` | yes | yes |
| `clippy::box_collection` | yes | yes |
| `clippy::builtin_type_shadow` | yes | yes |
| `clippy::byte_char_slices` | yes | yes |
| `clippy::chars_last_cmp` | yes | yes |
| `clippy::chars_next_cmp` | yes | yes |
| `clippy::checked_conversions` | yes | yes |
| `clippy::cmp_null` | yes | yes |
| `clippy::cognitive_complexity` | yes | yes |
| `clippy::collapsible_else_if` | yes | yes |
| `clippy::collapsible_if` | yes | yes |
| `clippy::crate_in_macro_def` | yes | yes |
| `clippy::dbg_macro` | yes | yes |
| `clippy::decimal_bitwise_operands` | yes | yes |
| `clippy::default_instead_of_iter_empty` | yes | yes |
| `clippy::deprecated_cfg_attr` | yes | yes |
| `clippy::deprecated_clippy_cfg_attr` | yes | yes |
| `clippy::deprecated_semver` | yes | yes |
| `clippy::disallowed_methods` | yes | yes |
| `clippy::disallowed_names` | yes | yes |
| `clippy::doc_broken_link` | yes | yes |
| `clippy::doc_comment_double_space_linebreaks` | yes | yes |
| `clippy::doc_lazy_continuation` | yes | yes |
| `clippy::doc_link_with_quotes` | yes | yes |
| `clippy::doc_markdown` | yes | yes |
| `clippy::doc_nested_refdefs` | yes | yes |
| `clippy::doc_overindented_list_items` | yes | yes |
| `clippy::doc_suspicious_footnotes` | yes | yes |
| `clippy::double_comparisons` | yes | yes |
| `clippy::double_parens` | yes | yes |
| `clippy::duplicate_mod` | yes | yes |
| `clippy::duplicate_underscore_argument` | yes | yes |
| `clippy::duplicated_attributes` | yes | yes |
| `clippy::elidable_lifetime_names` | yes | yes |
| `clippy::empty_docs` | yes | yes |
| `clippy::empty_line_after_doc_comments` | yes | yes |
| `clippy::empty_line_after_outer_attr` | yes | yes |
| `clippy::empty_loop` | yes | yes |
| `clippy::enum_glob_use` | yes | yes |
| `clippy::enum_variant_names` | yes | yes |
| `clippy::excessive_nesting` | yes | yes |
| `clippy::exit` | yes | yes |
| `clippy::explicit_write` | yes | yes |
| `clippy::extra_unused_lifetimes` | yes | yes |
| `clippy::extra_unused_type_parameters` | yes | yes |
| `clippy::fn_params_excessive_bools` | yes | yes |
| `clippy::four_forward_slashes` | yes | yes |
| `clippy::if_not_else` | yes | yes |
| `clippy::if_same_then_else` | yes | yes |
| `clippy::ignore_without_reason` | yes | yes |
| `clippy::inconsistent_digit_grouping` | yes | yes |
| `clippy::ineffective_open_options` | yes | yes |
| `clippy::infallible_destructuring_match` | yes | yes |
| `clippy::init_numbered_fields` | yes | yes |
| `clippy::inline_always` | yes | yes |
| `clippy::inline_fn_without_body` | yes | yes |
| `clippy::int_plus_one` | yes | yes |
| `clippy::invisible_characters` | yes | yes |
| `clippy::items_after_statements` | yes | yes |
| `clippy::items_after_test_module` | yes | yes |
| `clippy::just_underscores_and_digits` | yes | yes |
| `clippy::large_digit_groups` | yes | yes |
| `clippy::legacy_numeric_constants` | yes | yes |
| `clippy::let_with_type_underscore` | yes | yes |
| `clippy::linkedlist` | yes | yes |
| `clippy::lint_groups_priority` | yes | yes |
| `clippy::macro_use_imports` | no | yes |
| `clippy::main_recursion` | yes | yes |
| `clippy::manual_assert` | yes | yes |
| `clippy::manual_c_str_literals` | yes | yes |
| `clippy::manual_non_exhaustive` | yes | yes |
| `clippy::manual_noop_waker` | yes | yes |
| `clippy::manual_range_patterns` | yes | yes |
| `clippy::manual_take` | yes | yes |
| `clippy::many_single_char_names` | yes | yes |
| `clippy::map_unwrap_or` | yes | yes |
| `clippy::match_single_binding` | yes | yes |
| `clippy::misrefactored_assign_op` | yes | yes |
| `clippy::missing_safety_doc` | yes | yes |
| `clippy::mistyped_literal_suffixes` | yes | yes |
| `clippy::mixed_attributes_style` | yes | yes |
| `clippy::mixed_case_hex_literals` | yes | yes |
| `clippy::module_inception` | yes | yes |
| `clippy::modulo_one` | yes | yes |
| `clippy::multi_assignments` | yes | yes |
| `clippy::multiple_bound_locations` | yes | yes |
| `clippy::mut_from_ref` | yes | yes |
| `clippy::needless_arbitrary_self_type` | yes | yes |
| `clippy::needless_bool` | yes | yes |
| `clippy::needless_bool_assign` | yes | yes |
| `clippy::needless_borrowed_reference` | yes | yes |
| `clippy::needless_doctest_main` | yes | yes |
| `clippy::needless_else` | yes | yes |
| `clippy::needless_ifs` | yes | yes |
| `clippy::needless_lifetimes` | yes | yes |
| `clippy::needless_parens_on_range_literals` | yes | yes |
| `clippy::needless_pub_self` | yes | yes |
| `clippy::needless_range_loop` | yes | yes |
| `clippy::needless_raw_string_hashes` | yes | yes |
| `clippy::needless_raw_strings` | yes | yes |
| `clippy::needless_return` | yes | yes |
| `clippy::no_mangle_with_rust_abi` | yes | yes |
| `clippy::non_ascii_literal` | yes | yes |
| `clippy::non_minimal_cfg` | yes | yes |
| `clippy::nonsensical_open_options` | yes | yes |
| `clippy::nonstandard_macro_braces` | yes | yes |
| `clippy::octal_escapes` | yes | yes |
| `clippy::option_env_unwrap` | yes | yes |
| `clippy::option_option` | yes | yes |
| `clippy::partialeq_ne_impl` | yes | yes |
| `clippy::permissions_set_readonly_false` | yes | yes |
| `clippy::possible_missing_comma` | yes | yes |
| `clippy::possible_missing_else` | yes | yes |
| `clippy::precedence` | yes | yes |
| `clippy::print_literal` | yes | yes |
| `clippy::print_stderr` | yes | yes |
| `clippy::print_stdout` | yes | yes |
| `clippy::print_with_newline` | yes | yes |
| `clippy::println_empty_string` | yes | yes |
| `clippy::pub_underscore_fields` | yes | yes |
| `clippy::redundant_at_rest_pattern` | yes | yes |
| `clippy::redundant_field_names` | yes | yes |
| `clippy::redundant_pattern` | yes | yes |
| `clippy::redundant_static_lifetimes` | yes | yes |
| `clippy::ref_option_ref` | yes | yes |
| `clippy::repr_packed_without_abi` | yes | yes |
| `clippy::reserve_after_initialization` | yes | yes |
| `clippy::same_functions_in_if_condition` | yes | yes |
| `clippy::self_assignment` | yes | yes |
| `clippy::serde_api_misuse` | yes | yes |
| `clippy::should_panic_without_expect` | yes | yes |
| `clippy::similar_names` | yes | yes |
| `clippy::single_component_path_imports` | yes | yes |
| `clippy::single_element_loop` | yes | yes |
| `clippy::some_filter` | yes | yes |
| `clippy::struct_excessive_bools` | yes | yes |
| `clippy::struct_field_names` | yes | yes |
| `clippy::suspicious_arithmetic_impl` | yes | yes |
| `clippy::suspicious_assignment_formatting` | yes | yes |
| `clippy::suspicious_doc_comments` | yes | yes |
| `clippy::suspicious_else_formatting` | yes | yes |
| `clippy::suspicious_op_assign_impl` | yes | yes |
| `clippy::suspicious_open_options` | yes | yes |
| `clippy::suspicious_unary_op_formatting` | yes | yes |
| `clippy::tabs_in_doc_comments` | yes | yes |
| `clippy::test_attr_in_doctest` | yes | yes |
| `clippy::to_string_trait_impl` | yes | yes |
| `clippy::todo` | yes | yes |
| `clippy::too_many_arguments` | yes | yes |
| `clippy::too_many_lines` | yes | yes |
| `clippy::toplevel_ref_arg` | yes | yes |
| `clippy::type_complexity` | yes | yes |
| `clippy::undocumented_unsafe_blocks` | yes | yes |
| `clippy::unicode_not_nfc` | yes | yes |
| `clippy::unnecessary_clippy_cfg` | yes | yes |
| `clippy::unnecessary_literal_bound` | yes | yes |
| `clippy::unneeded_wildcard_pattern` | yes | yes |
| `clippy::unnested_or_patterns` | yes | yes |
| `clippy::unreadable_literal` | yes | yes |
| `clippy::unsafe_removed_from_name` | yes | yes |
| `clippy::unused_async` | yes | yes |
| `clippy::unused_async_trait_impl` | yes | yes |
| `clippy::unused_self` | yes | yes |
| `clippy::unused_unit` | yes | yes |
| `clippy::unusual_byte_groupings` | yes | yes |
| `clippy::unwrap_used` | yes | yes |
| `clippy::upper_case_acronyms` | yes | yes |
| `clippy::useless_attribute` | yes | yes |
| `clippy::useless_concat` | yes | yes |
| `clippy::verbose_bit_mask` | yes | yes |
| `clippy::wildcard_imports` | yes | yes |
| `clippy::write_literal` | yes | yes |
| `clippy::write_with_newline` | yes | yes |
| `clippy::writeln_empty_string` | yes | yes |
| `clippy::zero_prefixed_literal` | yes | yes |
| `clippy::zero_ptr` | yes | yes |
| `unsafe_code` | yes | yes |

## Aggregate selector checks

Run `python3 scripts/check-all-group.py PATH_TO_NAGZ` with the pinned
Clippy driver and release Whippy binaries. The original locked package
checks the aggregate selector independently against each driver.
Allow suppresses the default-category findings. Warn downgrades
`approx_constant` and `modulo_one` to warnings alongside
`needless_return`. Deny and forbid report errors. The aggregate selection
leaves `unwrap_used` quiet, and an explicit lint selector can enable it.
The quiet edit agrees with both drivers.

## Group forbid precedence

Run `python3 scripts/check-nagz-group-forbid.py PATH_TO_NAGZ` with the
pinned executable. In the original controls an aggregate or restriction
group forbid leaves the matched lint at error severity, but a later
source-level allow can suppress it. A directly named forbid is sticky.
When two equally strong forbids apply in sequence, the later one
determines whether a source override can apply. The original controls
check CLI, Cargo, and source attributes separately.

## Restriction selector checks

Run `python3 scripts/check-nagz-restriction-group.py PATH_TO_NAGZ` with the
pinned executable and release Whippy binaries. The original locked package
checks exact sites, severities, multiplicity and exits for warn, deny and
forbid, including the blanket restriction notice and a scoped quiet
control. The Nagz profile limits group membership to names in the pinned
inventory. An explicit selector can still enable a Whippy-only lint.
Native and Clippy retain their full Whippy restriction membership.
