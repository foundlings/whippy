# Ordinary Clippy UI scan

Run `python3 scripts/scan_ui.py --verify` with the [verified suite](clippy-suite.md) and
release binaries. Use `--scan` for a fresh comparison without changing the record.
Use `--write` to update the record after reviewing differences. The normal gate
runs `--check` to reconcile the checked-in [observations](../corpus/clippy/scan.jsonl)
with the [reference index](clippy-references.md). It does not repeat this scan.

Whippy inspected 949 sources with 10,491 indexed occurrences from
752 distinct Clippy names. 747 names are registered in this build
and 5 are untracked. Untracked names account for 24
of the unmatched occurrences on completed scans.

| Exact starts and levels | Wrong level | Unmatched | Failed input | Extra |
| ---: | ---: | ---: | ---: | ---: |
| 10,108 | 0 | 383 | 0 | 0 |

Match by tool code, relative source path, line, column and error level. Subtract
occurrences one at a time. A shifted location contributes one unmatched and one
extra. A repeated observation needs a separate expectation. A warning at an
otherwise matching site counts once under wrong level. Failed setups and roots
with read or parse failures contribute unobserved expectations. An error reading
an auxiliary module remains visible under other diagnostics.

## Limits

Scan the ordinary indexed `ui/` cases in sorted groups of at most 32 using
`whippy --compat=clippy -Dwarnings --message-format=json`. Each file is a target
in a disposable offline locked package. The importer of the pinned
`interior_mutable_const.rs` auxiliary runs separately with that path dependency.
Use edition 2024 unless overridden. Use a test target for an explicit
`--test`, standalone `--cfg test` or `--cfg=test`, or a line whose trimmed text
is `#[test]`. The test target approximates these inputs. Explicit test cfg
still counts as an additional flag because it does not request a harness.
Keep other compiler flags, auxiliary crates, additional modules, revision selection, target filters
and specialized Cargo or TOML projects outside the model. No build scripts,
procedural macros, driver or upstream test commands run on these sources.

An unmatched or extra site can reflect a fixture requirement, a gap in a rule
or an indexing problem. A matching start says nothing about end spans, messages
or fixes. Keep the [smaller controlled comparison](measurements.md#retained-locations-and-independent-replay)
for regression checks. Raw JSON and stderr stay under the printed scratch directory.

## Batches by exit status and outcome

| Kind | Count |
| --- | ---: |
| `1 findings` | 36 |

## Sources with omitted requirements

| Kind | Count |
| --- | ---: |
| `aux-build` | 136 |
| `ignore-bitwidth` | 9 |
| `additional compiler flags` | 4 |
| `needs-asm-support` | 3 |
| `revisions` | 3 |
| `ignore-target` | 2 |
| `only-target` | 1 |

## Other diagnostics by code

| Kind | Count |
| --- | ---: |
| `unused_must_use` | 441 |
| `dead_code` | 397 |
| `unused_variables` | 282 |
| `path_statements` | 57 |
| `unexpected_cfgs` | 31 |
| `unreachable_code` | 20 |
| `redundant_semicolons` | 17 |
| `unused_imports` | 17 |
| `unused_mut` | 13 |
| `non_snake_case` | 5 |
| `unused_braces` | 4 |
| `non_camel_case_types` | 3 |
| `unused_doc_comments` | 3 |
| `unused_labels` | 3 |
| `read` | 1 |
| `unused_parens` | 1 |

## Reported configuration gaps by kind

| Kind | Count |
| --- | ---: |
| `unanswered` | 253 |
| `unchecked_expectation` | 159 |
| `unexpanded` | 72 |
| `untracked` | 40 |
| `declared_features` | 36 |
| `unavailable` | 1 |

## Occurrences by lint

| Clippy name | Registered | Exact | Wrong level | Unmatched | Failed | Extra |
| --- | --- | ---: | ---: | ---: | ---: | ---: |
| `clippy::absurd_extreme_comparisons` | yes | 17 | 0 | 0 | 0 | 0 |
| `clippy::allow_attributes` | yes | 3 | 0 | 1 | 0 | 0 |
| `clippy::allow_attributes_without_reason` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::almost_complete_range` | yes | 21 | 0 | 6 | 0 | 0 |
| `clippy::almost_swapped` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::approx_constant` | yes | 37 | 0 | 0 | 0 | 0 |
| `clippy::arc_with_non_send_sync` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::arithmetic_side_effects` | yes | 131 | 0 | 0 | 0 | 0 |
| `clippy::as_conversions` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::as_pointer_underscore` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::as_ptr_cast_mut` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::as_underscore` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::assert_is_empty` | yes | 17 | 0 | 0 | 0 | 0 |
| `clippy::assertions_on_constants` | yes | 16 | 0 | 1 | 0 | 0 |
| `clippy::assertions_on_result_states` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::assign_op_pattern` | yes | 16 | 0 | 2 | 0 | 0 |
| `clippy::assigning_clones` | yes | 25 | 0 | 5 | 0 | 0 |
| `clippy::await_holding_refcell_ref` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::bad_bit_mask` | yes | 38 | 0 | 0 | 0 | 0 |
| `clippy::big_endian_bytes` | yes | 42 | 0 | 6 | 0 | 0 |
| `clippy::bind_instead_of_map` | yes | 6 | 0 | 3 | 0 | 0 |
| `clippy::bool_assert_comparison` | yes | 38 | 0 | 1 | 0 | 0 |
| `clippy::bool_comparison` | yes | 31 | 0 | 1 | 0 | 0 |
| `clippy::bool_to_int_with_if` | yes | 10 | 0 | 1 | 0 | 0 |
| `clippy::borrow_as_ptr` | yes | 13 | 0 | 0 | 0 | 0 |
| `clippy::borrow_deref_ref` | yes | 8 | 0 | 2 | 0 | 0 |
| `clippy::borrow_interior_mutable_const` | yes | 29 | 0 | 0 | 0 | 0 |
| `clippy::borrowed_box` | yes | 10 | 0 | 0 | 0 | 0 |
| `clippy::box_collection` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::box_default` | yes | 9 | 0 | 1 | 0 | 0 |
| `clippy::boxed_local` | yes | 2 | 0 | 2 | 0 | 0 |
| `clippy::branches_sharing_code` | yes | 33 | 0 | 0 | 0 | 0 |
| `clippy::by_ref_peekable_peek` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::byte_char_slices` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::bytes_count_to_len` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::bytes_nth` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::case_sensitive_file_extension_comparisons` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::cast_abs_to_unsigned` | yes | 18 | 0 | 0 | 0 | 0 |
| `clippy::cast_enum_constructor` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::cast_enum_truncation` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::cast_lossless` | yes | 68 | 0 | 0 | 0 | 0 |
| `clippy::cast_nan_to_int` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::cast_possible_truncation` | yes | 41 | 0 | 1 | 0 | 0 |
| `clippy::cast_possible_wrap` | yes | 17 | 0 | 0 | 0 | 0 |
| `clippy::cast_precision_loss` | yes | 12 | 0 | 0 | 0 | 0 |
| `clippy::cast_ptr_alignment` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::cast_sign_loss` | yes | 41 | 0 | 0 | 0 | 0 |
| `clippy::cast_slice_different_sizes` | yes | 14 | 0 | 0 | 0 | 0 |
| `clippy::cast_slice_from_raw_parts` | yes | 26 | 0 | 0 | 0 | 0 |
| `clippy::cfg_not_test` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::char_indices_as_byte_indices` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::char_lit_as_u8` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::chars_last_cmp` | yes | 10 | 0 | 0 | 0 | 0 |
| `clippy::chars_next_cmp` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::checked_conversions` | yes | 17 | 0 | 1 | 0 | 0 |
| `clippy::chunks_exact_to_as_chunks` | yes | 15 | 0 | 0 | 0 | 0 |
| `clippy::clear_with_drain` | yes | 15 | 0 | 0 | 0 | 0 |
| `clippy::clone_on_copy` | yes | 38 | 0 | 0 | 0 | 0 |
| `clippy::clone_on_ref_ptr` | yes | 13 | 0 | 0 | 0 | 0 |
| `clippy::cloned_instead_of_copied` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::cloned_ref_to_slice_refs` | yes | 10 | 0 | 1 | 0 | 0 |
| `clippy::cmp_null` | yes | 6 | 0 | 1 | 0 | 0 |
| `clippy::cmp_owned` | yes | 21 | 0 | 1 | 0 | 0 |
| `clippy::coerce_container_to_any` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::cognitive_complexity` | yes | 24 | 0 | 1 | 0 | 0 |
| `clippy::collapsible_else_if` | yes | 12 | 0 | 0 | 0 | 0 |
| `clippy::collapsible_if` | yes | 12 | 0 | 0 | 0 | 0 |
| `clippy::collapsible_match` | yes | 29 | 0 | 1 | 0 | 0 |
| `clippy::collapsible_str_replace` | yes | 14 | 0 | 0 | 0 | 0 |
| `clippy::collection_is_never_read` | yes | 15 | 0 | 5 | 0 | 0 |
| `clippy::comparison_chain` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::comparison_to_empty` | yes | 21 | 0 | 0 | 0 | 0 |
| `clippy::confusing_method_to_numeric_cast` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::const_is_empty` | yes | 11 | 0 | 0 | 0 | 0 |
| `clippy::copy_iterator` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::crate_in_macro_def` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::create_dir` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::crosspointer_transmute` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::dbg_macro` | yes | 16 | 0 | 4 | 0 | 0 |
| `clippy::debug_assert_with_mut_call` | yes | 28 | 0 | 0 | 0 | 0 |
| `clippy::decimal_bitwise_operands` | yes | 25 | 0 | 0 | 0 | 0 |
| `clippy::decimal_literal_representation` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::declare_interior_mutable_const` | yes | 28 | 0 | 0 | 0 | 0 |
| `clippy::default_constructed_unit_structs` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::default_instead_of_iter_empty` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::default_numeric_fallback` | yes | 49 | 0 | 2 | 0 | 0 |
| `clippy::default_trait_access` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::default_union_representation` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::deprecated_cfg_attr` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::deprecated_clippy_cfg_attr` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::deprecated_semver` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::deref_addrof` | yes | 21 | 0 | 0 | 0 | 0 |
| `clippy::deref_by_slicing` | yes | 10 | 0 | 0 | 0 | 0 |
| `clippy::derivable_impls` | yes | 13 | 0 | 1 | 0 | 0 |
| `clippy::derive_ord_xor_partial_ord` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::derive_partial_eq_without_eq` | yes | 12 | 0 | 1 | 0 | 0 |
| `clippy::derived_hash_with_manual_eq` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::disallowed_names` | yes | 14 | 0 | 0 | 0 | 0 |
| `clippy::disallowed_script_idents` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::diverging_sub_expression` | yes | 14 | 0 | 0 | 0 | 0 |
| `clippy::doc_comment_double_space_linebreaks` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::doc_include_without_cfg` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::doc_link_with_quotes` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::doc_markdown` | yes | 50 | 0 | 0 | 0 | 0 |
| `clippy::doc_paragraphs_missing_punctuation` | yes | 20 | 0 | 0 | 0 | 0 |
| `clippy::doc_suspicious_footnotes` | yes | 11 | 0 | 1 | 0 | 0 |
| `clippy::double_comparisons` | yes | 12 | 0 | 0 | 0 | 0 |
| `clippy::double_must_use` | yes | 9 | 0 | 4 | 0 | 0 |
| `clippy::double_parens` | yes | 13 | 0 | 0 | 0 | 0 |
| `clippy::drain_collect` | yes | 11 | 0 | 0 | 0 | 0 |
| `clippy::drop_non_drop` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::duplicate_underscore_argument` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::duplicated_attributes` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::duration_suboptimal_units` | yes | 22 | 0 | 2 | 0 | 0 |
| `clippy::duration_subsec` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::eager_transmute` | yes | 17 | 0 | 0 | 0 | 0 |
| `clippy::elidable_lifetime_names` | yes | 1 | 0 | 2 | 0 | 0 |
| `clippy::else_if_without_else` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::empty_docs` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::empty_drop` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::empty_enum_variants_with_brackets` | yes | 11 | 0 | 0 | 0 | 0 |
| `clippy::empty_enums` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::empty_line_after_doc_comments` | yes | 12 | 0 | 0 | 0 | 0 |
| `clippy::empty_line_after_outer_attr` | yes | 11 | 0 | 0 | 0 | 0 |
| `clippy::empty_loop` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::empty_structs_with_brackets` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::enum_clike_unportable_variant` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::enum_glob_use` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::enum_variant_names` | yes | 17 | 0 | 0 | 0 | 0 |
| `clippy::eq_op` | yes | 42 | 0 | 0 | 0 | 0 |
| `clippy::equatable_if_let` | yes | 20 | 0 | 0 | 0 | 0 |
| `clippy::erasing_op` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::err_expect` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::error_impl_error` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::excessive_precision` | yes | 19 | 0 | 0 | 0 | 0 |
| `clippy::exhaustive_enums` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::exhaustive_structs` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::exit` | yes | 4 | 0 | 2 | 0 | 0 |
| `clippy::expect_fun_call` | yes | 18 | 0 | 0 | 0 | 0 |
| `clippy::expect_used` | yes | 15 | 0 | 0 | 0 | 0 |
| `clippy::expl_impl_clone_on_copy` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::explicit_auto_deref` | yes | 46 | 0 | 0 | 0 | 0 |
| `clippy::explicit_counter_loop` | yes | 18 | 0 | 0 | 0 | 0 |
| `clippy::explicit_deref_methods` | yes | 13 | 0 | 0 | 0 | 0 |
| `clippy::explicit_into_iter_loop` | yes | 6 | 0 | 1 | 0 | 0 |
| `clippy::explicit_iter_loop` | yes | 19 | 0 | 1 | 0 | 0 |
| `clippy::explicit_write` | yes | 13 | 0 | 0 | 0 | 0 |
| `clippy::extend_with_drain` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::extra_unused_lifetimes` | yes | 12 | 0 | 0 | 0 | 0 |
| `clippy::extra_unused_type_parameters` | yes | 12 | 0 | 0 | 0 | 0 |
| `clippy::fallible_impl_from` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::field_reassign_with_default` | yes | 11 | 0 | 0 | 0 | 0 |
| `clippy::field_scoped_visibility_modifiers` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::filetype_is_file` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::filter_map_bool_then` | yes | 16 | 0 | 0 | 0 | 0 |
| `clippy::filter_map_identity` | yes | 22 | 0 | 0 | 0 | 0 |
| `clippy::filter_map_next` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::filter_next` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::flat_map_identity` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::flat_map_option` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::float_arithmetic` | yes | 17 | 0 | 0 | 0 | 0 |
| `clippy::float_cmp` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::float_cmp_const` | yes | 11 | 0 | 0 | 0 | 0 |
| `clippy::float_equality_without_abs` | yes | 13 | 0 | 0 | 0 | 0 |
| `clippy::fn_to_numeric_cast` | yes | 10 | 0 | 0 | 0 | 0 |
| `clippy::fn_to_numeric_cast_any` | yes | 16 | 0 | 0 | 0 | 0 |
| `clippy::fn_to_numeric_cast_with_truncation` | yes | 13 | 0 | 0 | 0 | 0 |
| `clippy::for_kv_map` | yes | 11 | 0 | 0 | 0 | 0 |
| `clippy::for_unbounded_range` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::forget_non_drop` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::format_collect` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::format_in_format_args` | yes | 25 | 0 | 0 | 0 | 0 |
| `clippy::format_push_string` | yes | 17 | 0 | 0 | 0 | 0 |
| `clippy::four_forward_slashes` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::from_over_into` | yes | 12 | 0 | 0 | 0 | 0 |
| `clippy::from_raw_with_void_ptr` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::from_str_radix_10` | yes | 10 | 0 | 0 | 0 | 0 |
| `clippy::get_first` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::get_last_with_len` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::host_endian_bytes` | yes | 42 | 0 | 6 | 0 | 0 |
| `clippy::identity_op` | yes | 70 | 0 | 0 | 0 | 0 |
| `clippy::if_not_else` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::if_same_then_else` | yes | 35 | 0 | 0 | 0 | 0 |
| `clippy::if_then_some_else_none` | yes | 16 | 0 | 0 | 0 | 0 |
| `clippy::ifs_same_cond` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::ignore_without_reason` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::impl_trait_in_params` | yes | 4 | 0 | 2 | 0 | 0 |
| `clippy::implicit_clone` | yes | 15 | 0 | 0 | 0 | 0 |
| `clippy::implicit_hasher` | yes | 11 | 0 | 1 | 0 | 0 |
| `clippy::implicit_return` | yes | 21 | 0 | 3 | 0 | 0 |
| `clippy::implicit_saturating_add` | yes | 24 | 0 | 0 | 0 | 0 |
| `clippy::implicit_saturating_sub` | yes | 34 | 0 | 1 | 0 | 0 |
| `clippy::implied_bounds_in_impls` | yes | 24 | 0 | 0 | 0 | 0 |
| `clippy::impossible_comparisons` | yes | 19 | 0 | 0 | 0 | 0 |
| `clippy::imprecise_flops` | yes | 34 | 0 | 0 | 0 | 0 |
| `clippy::incompatible_msrv` | yes | 19 | 0 | 0 | 0 | 0 |
| `clippy::inconsistent_digit_grouping` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::inconsistent_struct_constructor` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::index_refutable_slice` | yes | 10 | 0 | 0 | 0 | 0 |
| `clippy::indexing_slicing` | yes | 24 | 0 | 0 | 0 | 0 |
| `clippy::ineffective_bit_mask` | yes | 92 | 0 | 0 | 0 | 0 |
| `clippy::ineffective_open_options` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::inefficient_to_string` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::infallible_destructuring_match` | yes | 3 | 0 | 1 | 0 | 0 |
| `clippy::infallible_try_from` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::infinite_iter` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::infinite_loop` | yes | 32 | 0 | 0 | 0 | 0 |
| `clippy::inherent_to_string` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::inherent_to_string_shadow_display` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::init_numbered_fields` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::inline_always` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::inline_asm_x86_att_syntax` | no | 0 | 0 | 3 | 0 | 0 |
| `clippy::inline_asm_x86_intel_syntax` | no | 0 | 0 | 5 | 0 | 0 |
| `clippy::inline_fn_without_body` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::inline_trait_bounds` | yes | 14 | 0 | 0 | 0 | 0 |
| `clippy::inspect_for_each` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::int_plus_one` | yes | 14 | 0 | 0 | 0 | 0 |
| `clippy::integer_division` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::integer_division_remainder_used` | yes | 11 | 0 | 1 | 0 | 0 |
| `clippy::into_iter_on_ref` | yes | 26 | 0 | 0 | 0 | 0 |
| `clippy::into_iter_without_iter` | yes | 5 | 0 | 1 | 0 | 0 |
| `clippy::invalid_upcast_comparisons` | yes | 27 | 0 | 1 | 0 | 0 |
| `clippy::inverted_saturating_sub` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::invisible_characters` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::ip_constant` | yes | 20 | 0 | 1 | 0 | 0 |
| `clippy::is_digit_ascii_radix` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::items_after_statements` | yes | 2 | 0 | 1 | 0 | 0 |
| `clippy::items_after_test_module` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::iter_cloned_collect` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::iter_count` | yes | 25 | 0 | 0 | 0 | 0 |
| `clippy::iter_filter_is_ok` | yes | 12 | 0 | 0 | 0 | 0 |
| `clippy::iter_filter_is_some` | yes | 10 | 0 | 0 | 0 | 0 |
| `clippy::iter_kv_map` | yes | 51 | 0 | 0 | 0 | 0 |
| `clippy::iter_next_loop` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::iter_next_slice` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::iter_not_returning_iterator` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::iter_nth` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::iter_nth_zero` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::iter_on_empty_collections` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::iter_on_single_items` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::iter_out_of_bounds` | yes | 14 | 0 | 0 | 0 | 0 |
| `clippy::iter_over_hash_type` | yes | 13 | 0 | 0 | 0 | 0 |
| `clippy::iter_overeager_cloned` | yes | 14 | 0 | 0 | 0 | 0 |
| `clippy::iter_skip_next` | yes | 10 | 0 | 0 | 0 | 0 |
| `clippy::iter_skip_zero` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::iter_with_drain` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::iter_without_into_iter` | yes | 7 | 0 | 1 | 0 | 0 |
| `clippy::iterator_step_by_zero` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::join_absolute_paths` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::just_underscores_and_digits` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::large_const_arrays` | yes | 12 | 0 | 1 | 0 | 0 |
| `clippy::large_digit_groups` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::large_enum_variant` | yes | 20 | 0 | 0 | 0 | 0 |
| `clippy::large_futures` | no | 0 | 0 | 8 | 0 | 0 |
| `clippy::large_stack_frames` | no | 0 | 0 | 4 | 0 | 0 |
| `clippy::large_types_passed_by_value` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::legacy_numeric_constants` | yes | 23 | 0 | 0 | 0 | 0 |
| `clippy::len_without_is_empty` | yes | 12 | 0 | 0 | 0 | 0 |
| `clippy::len_zero` | yes | 21 | 0 | 0 | 0 | 0 |
| `clippy::let_and_return` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::let_underscore_future` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::let_underscore_must_use` | yes | 15 | 0 | 0 | 0 | 0 |
| `clippy::let_underscore_untyped` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::let_unit_value` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::let_with_type_underscore` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::lines_filter_map_ok` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::linkedlist` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::literal_string_with_formatting_args` | yes | 13 | 0 | 0 | 0 | 0 |
| `clippy::little_endian_bytes` | yes | 42 | 0 | 6 | 0 | 0 |
| `clippy::lossy_float_literal` | yes | 11 | 0 | 0 | 0 | 0 |
| `clippy::macro_use_imports` | no | 0 | 0 | 4 | 0 | 0 |
| `clippy::main_recursion` | yes | 1 | 0 | 1 | 0 | 0 |
| `clippy::manual_abs_diff` | yes | 12 | 0 | 0 | 0 | 0 |
| `clippy::manual_assert_eq` | yes | 8 | 0 | 1 | 0 | 0 |
| `clippy::manual_async_fn` | yes | 13 | 0 | 0 | 0 | 0 |
| `clippy::manual_bit_width` | yes | 20 | 0 | 0 | 0 | 0 |
| `clippy::manual_bits` | yes | 28 | 0 | 1 | 0 | 0 |
| `clippy::manual_checked_ops` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::manual_clamp` | yes | 39 | 0 | 0 | 0 | 0 |
| `clippy::manual_clear` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::manual_contains` | yes | 14 | 0 | 0 | 0 | 0 |
| `clippy::manual_dangling_ptr` | yes | 11 | 0 | 0 | 0 | 0 |
| `clippy::manual_div_ceil` | yes | 47 | 0 | 3 | 0 | 0 |
| `clippy::manual_filter` | yes | 21 | 0 | 0 | 0 | 0 |
| `clippy::manual_filter_map` | yes | 16 | 0 | 2 | 0 | 0 |
| `clippy::manual_find` | yes | 16 | 0 | 0 | 0 | 0 |
| `clippy::manual_find_map` | yes | 41 | 0 | 0 | 0 | 0 |
| `clippy::manual_flatten` | yes | 9 | 0 | 1 | 0 | 0 |
| `clippy::manual_hash_one` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::manual_ignore_case_cmp` | yes | 51 | 0 | 0 | 0 | 0 |
| `clippy::manual_ilog2` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::manual_inspect` | yes | 13 | 0 | 0 | 0 | 0 |
| `clippy::manual_instant_elapsed` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::manual_is_ascii_check` | yes | 31 | 0 | 0 | 0 | 0 |
| `clippy::manual_is_finite` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::manual_is_infinite` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::manual_is_multiple_of` | yes | 12 | 0 | 0 | 0 | 0 |
| `clippy::manual_is_power_of_two` | yes | 10 | 0 | 0 | 0 | 0 |
| `clippy::manual_is_variant_and` | yes | 38 | 0 | 0 | 0 | 0 |
| `clippy::manual_isolate_lowest_one` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::manual_let_else` | yes | 52 | 0 | 8 | 0 | 0 |
| `clippy::manual_main_separator_str` | yes | 3 | 0 | 1 | 0 | 0 |
| `clippy::manual_map` | yes | 28 | 0 | 0 | 0 | 0 |
| `clippy::manual_memcpy` | yes | 29 | 0 | 0 | 0 | 0 |
| `clippy::manual_midpoint` | yes | 13 | 0 | 0 | 0 | 0 |
| `clippy::manual_next_back` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::manual_non_exhaustive` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::manual_ok_err` | yes | 13 | 0 | 0 | 0 | 0 |
| `clippy::manual_ok_or` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::manual_option_as_slice` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::manual_option_zip` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::manual_pattern_char_comparison` | yes | 10 | 0 | 0 | 0 | 0 |
| `clippy::manual_pop_if` | yes | 45 | 0 | 0 | 0 | 0 |
| `clippy::manual_range_contains` | yes | 23 | 0 | 0 | 0 | 0 |
| `clippy::manual_range_patterns` | yes | 19 | 0 | 0 | 0 | 0 |
| `clippy::manual_rem_euclid` | yes | 9 | 0 | 1 | 0 | 0 |
| `clippy::manual_repeat_n` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::manual_retain` | yes | 38 | 0 | 0 | 0 | 0 |
| `clippy::manual_rotate` | yes | 17 | 0 | 0 | 0 | 0 |
| `clippy::manual_saturating_arithmetic` | yes | 25 | 0 | 0 | 0 | 0 |
| `clippy::manual_slice_fill` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::manual_slice_size_calculation` | yes | 10 | 0 | 1 | 0 | 0 |
| `clippy::manual_split_once` | yes | 17 | 0 | 2 | 0 | 0 |
| `clippy::manual_str_repeat` | yes | 10 | 0 | 0 | 0 | 0 |
| `clippy::manual_string_new` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::manual_swap` | yes | 22 | 0 | 1 | 0 | 0 |
| `clippy::manual_take` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::manual_try_fold` | yes | 2 | 0 | 2 | 0 | 0 |
| `clippy::manual_unwrap_or` | yes | 20 | 0 | 0 | 0 | 0 |
| `clippy::manual_unwrap_or_default` | yes | 15 | 0 | 0 | 0 | 0 |
| `clippy::manual_while_let_some` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::many_single_char_names` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::map_all_any_identity` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::map_clone` | yes | 15 | 0 | 0 | 0 | 0 |
| `clippy::map_collect_result_unit` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::map_entry` | yes | 23 | 0 | 0 | 0 | 0 |
| `clippy::map_err_ignore` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::map_flatten` | yes | 14 | 0 | 0 | 0 | 0 |
| `clippy::map_identity` | yes | 22 | 0 | 0 | 0 | 0 |
| `clippy::map_or_identity` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::map_unwrap_or` | yes | 34 | 0 | 0 | 0 | 0 |
| `clippy::map_with_unused_argument_over_ranges` | yes | 21 | 0 | 0 | 0 | 0 |
| `clippy::match_as_ref` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::match_bool` | yes | 14 | 0 | 0 | 0 | 0 |
| `clippy::match_like_matches_macro` | yes | 15 | 0 | 0 | 0 | 0 |
| `clippy::match_overlapping_arm` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::match_ref_pats` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::match_result_ok` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::match_same_arms` | yes | 12 | 0 | 0 | 0 | 0 |
| `clippy::match_single_binding` | yes | 48 | 0 | 2 | 0 | 0 |
| `clippy::match_str_case_mismatch` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::match_wild_err_arm` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::match_wildcard_for_single_variants` | yes | 10 | 0 | 0 | 0 | 0 |
| `clippy::maybe_infinite_iter` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::mem_forget` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::mem_replace_option_with_none` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::mem_replace_option_with_some` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::mem_replace_with_default` | yes | 24 | 0 | 2 | 0 | 0 |
| `clippy::mem_replace_with_uninit` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::min_ident_chars` | yes | 54 | 0 | 0 | 0 | 0 |
| `clippy::min_max` | yes | 13 | 0 | 0 | 0 | 0 |
| `clippy::mismatched_bit_width_type` | yes | 40 | 0 | 0 | 0 | 0 |
| `clippy::mismatching_type_param_order` | yes | 10 | 0 | 0 | 0 | 0 |
| `clippy::misnamed_getters` | yes | 19 | 0 | 0 | 0 | 0 |
| `clippy::misrefactored_assign_op` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::missing_asserts_for_indexing` | yes | 15 | 0 | 0 | 0 | 0 |
| `clippy::missing_const_for_fn` | yes | 18 | 0 | 15 | 0 | 0 |
| `clippy::missing_const_for_thread_local` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::missing_errors_doc` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::missing_fields_in_debug` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::missing_inline_in_public_items` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::missing_panics_doc` | yes | 18 | 0 | 0 | 0 | 0 |
| `clippy::missing_safety_doc` | yes | 9 | 0 | 1 | 0 | 0 |
| `clippy::missing_spin_loop` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::missing_trait_methods` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::missing_transmute_annotations` | yes | 15 | 0 | 1 | 0 | 0 |
| `clippy::mistyped_literal_suffixes` | yes | 16 | 0 | 0 | 0 | 0 |
| `clippy::mixed_attributes_style` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::mixed_case_hex_literals` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::mixed_read_write_in_expression` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::module_inception` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::module_name_repetitions` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::modulo_arithmetic` | yes | 50 | 0 | 0 | 0 | 0 |
| `clippy::modulo_one` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::multi_assignments` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::multiple_bound_locations` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::multiple_inherent_impl` | yes | 15 | 0 | 0 | 0 | 0 |
| `clippy::multiple_unsafe_ops_per_block` | yes | 27 | 0 | 0 | 0 | 0 |
| `clippy::must_use_candidate` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::must_use_unit` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::mut_from_ref` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::mut_mut` | yes | 11 | 0 | 2 | 0 | 0 |
| `clippy::mut_mutex_lock` | yes | 1 | 0 | 1 | 0 | 0 |
| `clippy::mut_range_bound` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::mutable_key_type` | yes | 15 | 0 | 0 | 0 | 0 |
| `clippy::mutex_atomic` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::mutex_integer` | yes | 10 | 0 | 1 | 0 | 0 |
| `clippy::naive_bytecount` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::needless_arbitrary_self_type` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::needless_as_bytes` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::needless_bitwise_bool` | yes | 2 | 0 | 1 | 0 | 0 |
| `clippy::needless_bool` | yes | 36 | 0 | 0 | 0 | 0 |
| `clippy::needless_borrow` | yes | 44 | 0 | 0 | 0 | 0 |
| `clippy::needless_borrowed_reference` | yes | 17 | 0 | 0 | 0 | 0 |
| `clippy::needless_borrows_for_generic_args` | yes | 6 | 0 | 5 | 0 | 0 |
| `clippy::needless_character_iteration` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::needless_collect` | yes | 36 | 0 | 7 | 0 | 0 |
| `clippy::needless_continue` | yes | 15 | 0 | 1 | 0 | 0 |
| `clippy::needless_doctest_main` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::needless_else` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::needless_for_each` | yes | 15 | 0 | 0 | 0 | 0 |
| `clippy::needless_late_init` | yes | 25 | 0 | 0 | 0 | 0 |
| `clippy::needless_lifetimes` | yes | 43 | 0 | 2 | 0 | 0 |
| `clippy::needless_match` | yes | 15 | 0 | 0 | 0 | 0 |
| `clippy::needless_maybe_sized` | yes | 20 | 0 | 0 | 0 | 0 |
| `clippy::needless_nonzero_get` | yes | 39 | 0 | 0 | 0 | 0 |
| `clippy::needless_option_as_deref` | yes | 2 | 0 | 1 | 0 | 0 |
| `clippy::needless_option_take` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::needless_parens_on_range_literals` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::needless_pass_by_ref_mut` | yes | 28 | 0 | 9 | 0 | 0 |
| `clippy::needless_pass_by_value` | yes | 28 | 0 | 0 | 0 | 0 |
| `clippy::needless_pub_self` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::needless_question_mark` | yes | 14 | 0 | 1 | 0 | 0 |
| `clippy::needless_range_loop` | yes | 28 | 0 | 0 | 0 | 0 |
| `clippy::needless_raw_string_hashes` | yes | 18 | 0 | 0 | 0 | 0 |
| `clippy::needless_raw_strings` | yes | 10 | 0 | 0 | 0 | 0 |
| `clippy::needless_return` | yes | 64 | 0 | 0 | 0 | 0 |
| `clippy::needless_splitn` | yes | 12 | 0 | 2 | 0 | 0 |
| `clippy::needless_type_cast` | yes | 20 | 0 | 2 | 0 | 0 |
| `clippy::needless_update` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::neg_cmp_op_on_partial_ord` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::neg_multiply` | yes | 17 | 0 | 0 | 0 | 0 |
| `clippy::never_loop` | yes | 42 | 0 | 0 | 0 | 0 |
| `clippy::new_ret_no_self` | yes | 13 | 0 | 0 | 0 | 0 |
| `clippy::new_without_default` | yes | 16 | 0 | 0 | 0 | 0 |
| `clippy::no_effect` | yes | 30 | 0 | 2 | 0 | 0 |
| `clippy::no_effect_replace` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::no_effect_underscore_binding` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::no_mangle_with_rust_abi` | yes | 11 | 0 | 0 | 0 | 0 |
| `clippy::non_ascii_literal` | yes | 8 | 0 | 1 | 0 | 0 |
| `clippy::non_canonical_clone_impl` | yes | 6 | 0 | 1 | 0 | 0 |
| `clippy::non_canonical_partial_ord_impl` | yes | 6 | 0 | 1 | 0 | 0 |
| `clippy::non_minimal_cfg` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::non_octal_unix_permissions` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::non_zero_suggestions` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::nonminimal_bool` | yes | 65 | 0 | 5 | 0 | 0 |
| `clippy::nonnull_unchecked_on_box_ptr` | yes | 17 | 0 | 0 | 0 | 0 |
| `clippy::nonsensical_open_options` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::not_unsafe_ptr_arg_deref` | yes | 12 | 0 | 0 | 0 | 0 |
| `clippy::obfuscated_if_else` | yes | 24 | 0 | 0 | 0 | 0 |
| `clippy::octal_escapes` | yes | 11 | 0 | 0 | 0 | 0 |
| `clippy::ok_expect` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::only_used_in_recursion` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::op_ref` | yes | 4 | 0 | 2 | 0 | 0 |
| `clippy::option_as_ref_cloned` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::option_as_ref_deref` | yes | 18 | 0 | 0 | 0 | 0 |
| `clippy::option_env_unwrap` | yes | 3 | 0 | 4 | 0 | 0 |
| `clippy::option_filter_map` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::option_if_let_else` | yes | 16 | 0 | 13 | 0 | 0 |
| `clippy::option_map_or_none` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::option_map_unit_fn` | yes | 29 | 0 | 0 | 0 | 0 |
| `clippy::option_option` | yes | 12 | 0 | 0 | 0 | 0 |
| `clippy::option_zip_none` | yes | 6 | 0 | 1 | 0 | 0 |
| `clippy::or_fun_call` | yes | 26 | 0 | 4 | 0 | 0 |
| `clippy::or_then_unwrap` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::out_of_bounds_indexing` | yes | 17 | 0 | 0 | 0 | 0 |
| `clippy::overly_complex_bool_expr` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::panic` | yes | 4 | 0 | 3 | 0 | 0 |
| `clippy::panic_in_result_fn` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::panicking_overflow_checks` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::panicking_unwrap` | yes | 37 | 0 | 0 | 0 | 0 |
| `clippy::partial_pub_fields` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::partialeq_ne_impl` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::partialeq_to_none` | yes | 15 | 0 | 0 | 0 | 0 |
| `clippy::path_buf_push_overwrite` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::path_ends_with_ext` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::pathbuf_init_then_push` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::pattern_type_mismatch` | yes | 29 | 0 | 3 | 0 | 0 |
| `clippy::permissions_set_readonly_false` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::pointer_format` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::pointers_in_nomem_asm_block` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::possible_missing_comma` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::possible_missing_else` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::precedence` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::precedence_bits` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::print_in_format_impl` | yes | 6 | 0 | 1 | 0 | 0 |
| `clippy::print_literal` | yes | 25 | 0 | 0 | 0 | 0 |
| `clippy::print_stderr` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::print_stdout` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::print_with_newline` | yes | 18 | 0 | 0 | 0 | 0 |
| `clippy::println_empty_string` | yes | 20 | 0 | 1 | 0 | 0 |
| `clippy::ptr_as_ptr` | yes | 35 | 0 | 0 | 0 | 0 |
| `clippy::ptr_cast_constness` | yes | 11 | 0 | 4 | 0 | 0 |
| `clippy::ptr_eq` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::ptr_offset_by_literal` | yes | 12 | 0 | 0 | 0 | 0 |
| `clippy::ptr_offset_with_cast` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::pub_use` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::pub_with_shorthand` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::pub_without_shorthand` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::question_mark` | yes | 51 | 0 | 0 | 0 | 0 |
| `clippy::question_mark_used` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::range_minus_one` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::range_plus_one` | yes | 10 | 0 | 3 | 0 | 0 |
| `clippy::range_zip_with_len` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::rc_buffer` | yes | 18 | 0 | 0 | 0 | 0 |
| `clippy::rc_clone_in_vec_init` | yes | 16 | 0 | 0 | 0 | 0 |
| `clippy::rc_mutex` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::read_line_without_trim` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::readonly_write_lock` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::recursive_format_impl` | yes | 10 | 0 | 0 | 0 | 0 |
| `clippy::redundant_allocation` | yes | 32 | 0 | 0 | 0 | 0 |
| `clippy::redundant_as_str` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::redundant_async_block` | yes | 8 | 0 | 2 | 0 | 0 |
| `clippy::redundant_at_rest_pattern` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::redundant_clone` | yes | 17 | 0 | 13 | 0 | 0 |
| `clippy::redundant_closure` | yes | 31 | 0 | 0 | 0 | 0 |
| `clippy::redundant_closure_call` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::redundant_closure_for_method_calls` | yes | 16 | 0 | 0 | 0 | 0 |
| `clippy::redundant_comparisons` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::redundant_else` | yes | 26 | 0 | 9 | 0 | 0 |
| `clippy::redundant_field_names` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::redundant_iter_cloned` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::redundant_locals` | yes | 13 | 0 | 1 | 0 | 0 |
| `clippy::redundant_pattern` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::redundant_pattern_matching` | yes | 149 | 0 | 0 | 0 | 0 |
| `clippy::redundant_pub_crate` | yes | 18 | 0 | 0 | 0 | 0 |
| `clippy::redundant_slicing` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::redundant_static_lifetimes` | yes | 28 | 0 | 0 | 0 | 0 |
| `clippy::redundant_test_prefix` | yes | 52 | 0 | 0 | 0 | 0 |
| `clippy::redundant_type_annotations` | yes | 17 | 0 | 0 | 0 | 0 |
| `clippy::ref_as_ptr` | yes | 47 | 0 | 0 | 0 | 0 |
| `clippy::ref_binding_to_reference` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::ref_option_ref` | yes | 11 | 0 | 0 | 0 | 0 |
| `clippy::ref_patterns` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::repeat_once` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::repeat_vec_with_capacity` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::replace_box` | yes | 12 | 0 | 0 | 0 | 0 |
| `clippy::repr_packed_without_abi` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::reserve_after_initialization` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::rest_pat_in_fully_bound_structs` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::rest_pattern_accessible_field` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::result_filter_map` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::result_large_err` | yes | 16 | 0 | 0 | 0 | 0 |
| `clippy::result_map_or_into_option` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::result_map_unit_fn` | yes | 24 | 0 | 0 | 0 | 0 |
| `clippy::result_unit_err` | yes | 10 | 0 | 1 | 0 | 0 |
| `clippy::return_and_then` | yes | 14 | 0 | 3 | 0 | 0 |
| `clippy::return_self_not_must_use` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::reversed_empty_ranges` | yes | 15 | 0 | 0 | 0 | 0 |
| `clippy::same_functions_in_if_condition` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::same_item_push` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::same_length_and_capacity` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::same_name_method` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::search_is_some` | yes | 114 | 0 | 0 | 0 | 0 |
| `clippy::seek_from_current` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::seek_to_start_instead_of_rewind` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::self_assignment` | yes | 11 | 0 | 0 | 0 | 0 |
| `clippy::self_named_constructors` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::semicolon_if_nothing_returned` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::semicolon_inside_block` | yes | 4 | 0 | 1 | 0 | 0 |
| `clippy::semicolon_outside_block` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::separated_literal_suffix` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::serde_api_misuse` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::set_contains_or_insert` | yes | 15 | 0 | 0 | 0 | 0 |
| `clippy::shadow_reuse` | yes | 8 | 0 | 3 | 0 | 0 |
| `clippy::shadow_same` | yes | 4 | 0 | 1 | 0 | 0 |
| `clippy::shadow_unrelated` | yes | 5 | 0 | 5 | 0 | 0 |
| `clippy::short_circuit_statement` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::should_panic_without_expect` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::significant_drop_in_scrutinee` | yes | 21 | 0 | 10 | 0 | 0 |
| `clippy::significant_drop_tightening` | yes | 4 | 0 | 3 | 0 | 0 |
| `clippy::similar_names` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::single_call_fn` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::single_char_add_str` | yes | 21 | 0 | 0 | 0 | 0 |
| `clippy::single_char_lifetime_names` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::single_char_pattern` | yes | 35 | 0 | 0 | 0 | 0 |
| `clippy::single_component_path_imports` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::single_element_loop` | yes | 10 | 0 | 0 | 0 | 0 |
| `clippy::single_match` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::single_match_else` | yes | 18 | 0 | 1 | 0 | 0 |
| `clippy::single_option_map` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::single_range_in_vec_init` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::size_of_in_element_count` | yes | 23 | 0 | 0 | 0 | 0 |
| `clippy::size_of_ref` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::skip_while_next` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::sliced_string_as_bytes` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::slow_vector_initialization` | yes | 13 | 0 | 0 | 0 | 0 |
| `clippy::some_filter` | yes | 9 | 0 | 1 | 0 | 0 |
| `clippy::stable_sort_primitive` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::str_split_at_newline` | yes | 10 | 0 | 0 | 0 | 0 |
| `clippy::str_to_string` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::string_add` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::string_add_assign` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::string_extend_chars` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::string_from_utf8_as_bytes` | yes | 1 | 0 | 1 | 0 | 0 |
| `clippy::string_lit_as_bytes` | yes | 5 | 0 | 2 | 0 | 0 |
| `clippy::string_lit_chars_any` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::string_slice` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::struct_excessive_bools` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::suboptimal_flops` | yes | 111 | 0 | 0 | 0 | 0 |
| `clippy::suspicious_arithmetic_impl` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::suspicious_assignment_formatting` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::suspicious_command_arg_space` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::suspicious_doc_comments` | yes | 11 | 0 | 0 | 0 | 0 |
| `clippy::suspicious_else_formatting` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::suspicious_map` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::suspicious_op_assign_impl` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::suspicious_open_options` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::suspicious_operation_groupings` | yes | 21 | 0 | 3 | 0 | 0 |
| `clippy::suspicious_splitn` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::suspicious_to_owned` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::suspicious_unary_op_formatting` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::suspicious_xor_used_as_pow` | yes | 6 | 0 | 1 | 0 | 0 |
| `clippy::swap_ptr_to_ref` | yes | 6 | 0 | 1 | 0 | 0 |
| `clippy::tabs_in_doc_comments` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::temporary_assignment` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::test_attr_in_doctest` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::tests_outside_test_module` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::to_digit_is_some` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::to_string_in_format_args` | yes | 26 | 0 | 0 | 0 | 0 |
| `clippy::to_string_trait_impl` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::todo` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::too_long_first_doc_paragraph` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::too_many_arguments` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::too_many_lines` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::toplevel_ref_arg` | yes | 6 | 0 | 2 | 0 | 0 |
| `clippy::trailing_empty_array` | yes | 9 | 0 | 2 | 0 | 0 |
| `clippy::trait_duplication_in_bounds` | yes | 16 | 0 | 4 | 0 | 0 |
| `clippy::transmute_bytes_to_str` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::transmute_int_to_bool` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::transmute_int_to_non_zero` | yes | 10 | 0 | 0 | 0 | 0 |
| `clippy::transmute_null_to_fn` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::transmute_ptr_to_ptr` | yes | 30 | 0 | 0 | 0 | 0 |
| `clippy::transmute_ptr_to_ref` | yes | 41 | 0 | 0 | 0 | 0 |
| `clippy::transmute_undefined_repr` | yes | 6 | 0 | 6 | 0 | 0 |
| `clippy::transmutes_expressible_as_ptr_casts` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::transmuting_null` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::trim_split_whitespace` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::try_err` | yes | 8 | 0 | 3 | 0 | 0 |
| `clippy::tuple_array_conversions` | yes | 13 | 0 | 0 | 0 | 0 |
| `clippy::type_complexity` | yes | 15 | 0 | 0 | 0 | 0 |
| `clippy::type_id_on_box` | yes | 5 | 0 | 1 | 0 | 0 |
| `clippy::type_repetition_in_bounds` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::unbuffered_bytes` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::unchecked_time_subtraction` | yes | 18 | 0 | 0 | 0 | 0 |
| `clippy::unicode_not_nfc` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::unimplemented` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::uninhabited_references` | yes | 2 | 0 | 2 | 0 | 0 |
| `clippy::uninit_assumed_init` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::uninit_vec` | yes | 22 | 0 | 0 | 0 | 0 |
| `clippy::uninlined_format_args` | yes | 71 | 0 | 4 | 0 | 0 |
| `clippy::unit_arg` | yes | 23 | 0 | 0 | 0 | 0 |
| `clippy::unit_cmp` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::unit_hash` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::unit_return_expecting_ord` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_box_returns` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_cast` | yes | 74 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_clippy_cfg` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_debug_formatting` | yes | 16 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_fallible_conversions` | yes | 10 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_filter_map` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_find_map` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_first_then_check` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_fold` | yes | 47 | 0 | 2 | 0 | 0 |
| `clippy::unnecessary_get_then_check` | yes | 10 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_join` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_lazy_evaluations` | yes | 69 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_literal_bound` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_literal_unwrap` | yes | 105 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_map_on_constructor` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_map_or` | yes | 40 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_min_or_max` | yes | 25 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_mut_passed` | yes | 18 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_operation` | yes | 21 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_option_map_or_else` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_owned_empty_strings` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_rest_pattern` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_result_map_or_else` | yes | 7 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_safety_comment` | yes | 9 | 0 | 1 | 0 | 0 |
| `clippy::unnecessary_safety_doc` | yes | 9 | 0 | 1 | 0 | 0 |
| `clippy::unnecessary_self_imports` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_semicolon` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_sort_by` | yes | 24 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_struct_initialization` | yes | 7 | 0 | 4 | 0 | 0 |
| `clippy::unnecessary_to_owned` | yes | 92 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_trailing_comma` | yes | 20 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_unwrap` | yes | 44 | 0 | 0 | 0 | 0 |
| `clippy::unnecessary_unwrap_unchecked` | yes | 4 | 0 | 3 | 0 | 0 |
| `clippy::unnecessary_wraps` | yes | 3 | 0 | 4 | 0 | 0 |
| `clippy::unneeded_field_pattern` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::unneeded_struct_pattern` | yes | 31 | 0 | 2 | 0 | 0 |
| `clippy::unneeded_wildcard_pattern` | yes | 18 | 0 | 0 | 0 | 0 |
| `clippy::unnested_or_patterns` | yes | 26 | 0 | 3 | 0 | 0 |
| `clippy::unreachable` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::unreadable_literal` | yes | 14 | 0 | 0 | 0 | 0 |
| `clippy::unsafe_removed_from_name` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::unseparated_literal_suffix` | yes | 8 | 0 | 2 | 0 | 0 |
| `clippy::unsound_collection_transmute` | yes | 18 | 0 | 0 | 0 | 0 |
| `clippy::unused_async` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::unused_async_trait_impl` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::unused_enumerate_index` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::unused_format_specs` | yes | 25 | 0 | 1 | 0 | 0 |
| `clippy::unused_io_amount` | yes | 28 | 0 | 0 | 0 | 0 |
| `clippy::unused_peekable` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::unused_result_ok` | yes | 2 | 0 | 2 | 0 | 0 |
| `clippy::unused_rounding` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::unused_self` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::unusual_byte_groupings` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::unwrap_in_result` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::unwrap_or_default` | yes | 36 | 0 | 0 | 0 | 0 |
| `clippy::unwrap_used` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::upper_case_acronyms` | yes | 12 | 0 | 0 | 0 | 0 |
| `clippy::use_debug` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::use_self` | yes | 70 | 0 | 0 | 0 | 0 |
| `clippy::used_underscore_binding` | yes | 16 | 0 | 8 | 0 | 0 |
| `clippy::used_underscore_items` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::useless_asref` | yes | 23 | 0 | 0 | 0 | 0 |
| `clippy::useless_attribute` | yes | 3 | 0 | 0 | 0 | 0 |
| `clippy::useless_borrows_in_formatting` | yes | 44 | 0 | 0 | 0 | 0 |
| `clippy::useless_concat` | yes | 14 | 0 | 0 | 0 | 0 |
| `clippy::useless_conversion` | yes | 60 | 0 | 0 | 0 | 0 |
| `clippy::useless_format` | yes | 30 | 0 | 0 | 0 | 0 |
| `clippy::useless_let_if_seq` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::useless_nonzero_new_unchecked` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::useless_transmute` | yes | 9 | 0 | 1 | 0 | 0 |
| `clippy::useless_vec` | yes | 21 | 0 | 0 | 0 | 0 |
| `clippy::vec_box` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::vec_init_then_push` | yes | 8 | 0 | 0 | 0 | 0 |
| `clippy::vec_resize_to_zero` | yes | 1 | 0 | 0 | 0 | 0 |
| `clippy::verbose_bit_mask` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::verbose_file_reads` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::volatile_composites` | yes | 11 | 0 | 3 | 0 | 0 |
| `clippy::waker_clone_wake` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::while_float` | yes | 2 | 0 | 0 | 0 | 0 |
| `clippy::while_immutable_condition` | yes | 11 | 0 | 0 | 0 | 0 |
| `clippy::while_let_loop` | yes | 13 | 0 | 0 | 0 | 0 |
| `clippy::while_let_on_iterator` | yes | 32 | 0 | 2 | 0 | 0 |
| `clippy::wildcard_enum_match_arm` | yes | 7 | 0 | 1 | 0 | 0 |
| `clippy::wildcard_imports` | yes | 11 | 0 | 11 | 0 | 0 |
| `clippy::wildcard_in_or_patterns` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::write_literal` | yes | 32 | 0 | 0 | 0 | 0 |
| `clippy::write_with_newline` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::writeln_empty_string` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::wrong_self_convention` | yes | 29 | 0 | 0 | 0 | 0 |
| `clippy::wrong_transmute` | yes | 6 | 0 | 0 | 0 | 0 |
| `clippy::zero_divided_by_zero` | yes | 4 | 0 | 0 | 0 | 0 |
| `clippy::zero_prefixed_literal` | yes | 5 | 0 | 0 | 0 | 0 |
| `clippy::zero_ptr` | yes | 9 | 0 | 0 | 0 | 0 |
| `clippy::zero_repeat_side_effects` | yes | 16 | 0 | 0 | 0 | 0 |
| `clippy::zero_sized_map_values` | yes | 27 | 0 | 0 | 0 | 0 |
| `clippy::zombie_processes` | yes | 12 | 0 | 0 | 0 | 0 |
| `clippy::zst_offset` | yes | 11 | 0 | 0 | 0 | 0 |
