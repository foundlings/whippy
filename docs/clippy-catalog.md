# Clippy catalog

Generated with `python3 scripts/clippy_catalog.py` from `clippy 0.1.100 (0ef1bc3860 2026-11-09)`.

Of 832 driver lints, 0 are exact, 19 partial, 15 unsupported and 798 untracked.

Untracked means absent from the [coverage registry](lint-status.md). The driver reports the defaults and groups. Whippy support is a separate column. Rustc lints are checked against the compiler list and excluded from these totals.

| Lint | Default | Driver groups | Whippy |
| --- | --- | --- | --- |
| `clippy::absolute_paths` | allow | clippy::restriction | untracked |
| `clippy::absurd_extreme_comparisons` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::alloc_instead_of_core` | allow | clippy::restriction | untracked |
| `clippy::allow_attributes` | allow | clippy::restriction | untracked |
| `clippy::allow_attributes_without_reason` | allow | clippy::restriction | untracked |
| `clippy::almost_complete_range` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::almost_swapped` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::approx_constant` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::arbitrary_source_item_ordering` | allow | clippy::restriction | untracked |
| `clippy::arc_with_non_send_sync` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::arithmetic_side_effects` | allow | clippy::restriction | partial |
| `clippy::as_conversions` | allow | clippy::restriction | partial |
| `clippy::as_pointer_underscore` | allow | clippy::restriction | untracked |
| `clippy::as_ptr_cast_mut` | allow | clippy::nursery | untracked |
| `clippy::as_underscore` | allow | clippy::restriction | untracked |
| `clippy::assert_is_empty` | allow | clippy::pedantic | untracked |
| `clippy::assertions_on_constants` | warn | clippy::default, clippy::style | untracked |
| `clippy::assertions_on_result_states` | allow | clippy::restriction | untracked |
| `clippy::assign_op_pattern` | warn | clippy::default, clippy::style | untracked |
| `clippy::assigning_clones` | allow | clippy::pedantic | untracked |
| `clippy::async_yields_async` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::await_holding_invalid_type` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::await_holding_lock` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::await_holding_refcell_ref` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::bad_bit_mask` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::big_endian_bytes` | allow | clippy::restriction | untracked |
| `clippy::bind_instead_of_map` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::blanket_clippy_restriction_lints` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::block_scrutinee` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::blocks_in_conditions` | warn | clippy::default, clippy::style | untracked |
| `clippy::bool_assert_comparison` | warn | clippy::default, clippy::style | untracked |
| `clippy::bool_comparison` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::bool_to_int_with_if` | allow | clippy::pedantic | untracked |
| `clippy::borrow_as_ptr` | allow | clippy::pedantic | untracked |
| `clippy::borrow_deref_ref` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::borrow_interior_mutable_const` | warn | clippy::default, clippy::style | untracked |
| `clippy::borrowed_box` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::box_collection` | warn | clippy::default, clippy::perf | untracked |
| `clippy::box_default` | warn | clippy::default, clippy::style | untracked |
| `clippy::boxed_local` | warn | clippy::default, clippy::perf | untracked |
| `clippy::branches_sharing_code` | allow | clippy::nursery | untracked |
| `clippy::builtin_type_shadow` | warn | clippy::default, clippy::style | untracked |
| `clippy::by_ref_peekable_peek` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::byte_char_slices` | warn | clippy::default, clippy::style | untracked |
| `clippy::bytes_count_to_len` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::bytes_nth` | warn | clippy::default, clippy::style | untracked |
| `clippy::cargo_common_metadata` | allow | clippy::cargo | untracked |
| `clippy::case_sensitive_file_extension_comparisons` | allow | clippy::pedantic | untracked |
| `clippy::cast_abs_to_unsigned` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::cast_enum_constructor` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::cast_enum_truncation` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::cast_lossless` | allow | clippy::pedantic | unsupported |
| `clippy::cast_nan_to_int` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::cast_possible_truncation` | allow | clippy::pedantic | unsupported |
| `clippy::cast_possible_wrap` | allow | clippy::pedantic | untracked |
| `clippy::cast_precision_loss` | allow | clippy::pedantic | untracked |
| `clippy::cast_ptr_alignment` | allow | clippy::pedantic | untracked |
| `clippy::cast_sign_loss` | allow | clippy::pedantic | untracked |
| `clippy::cast_slice_different_sizes` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::cast_slice_from_raw_parts` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::cfg_not_test` | allow | clippy::restriction | untracked |
| `clippy::char_indices_as_byte_indices` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::char_lit_as_u8` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::chars_last_cmp` | warn | clippy::default, clippy::style | untracked |
| `clippy::chars_next_cmp` | warn | clippy::default, clippy::style | untracked |
| `clippy::checked_conversions` | allow | clippy::pedantic | untracked |
| `clippy::chunks_exact_to_as_chunks` | warn | clippy::default, clippy::style | untracked |
| `clippy::clear_with_drain` | allow | clippy::nursery | untracked |
| `clippy::clone_on_copy` | warn | clippy::complexity, clippy::default | partial |
| `clippy::clone_on_ref_ptr` | allow | clippy::restriction | untracked |
| `clippy::cloned_instead_of_copied` | allow | clippy::pedantic | untracked |
| `clippy::cloned_ref_to_slice_refs` | warn | clippy::default, clippy::perf | untracked |
| `clippy::cmp_null` | warn | clippy::default, clippy::style | untracked |
| `clippy::cmp_owned` | warn | clippy::default, clippy::perf | untracked |
| `clippy::coerce_container_to_any` | allow | clippy::nursery | untracked |
| `clippy::cognitive_complexity` | allow | clippy::restriction | untracked |
| `clippy::collapsible_else_if` | allow | clippy::pedantic | untracked |
| `clippy::collapsible_if` | warn | clippy::default, clippy::style | partial |
| `clippy::collapsible_match` | warn | clippy::default, clippy::style | untracked |
| `clippy::collapsible_str_replace` | warn | clippy::default, clippy::perf | untracked |
| `clippy::collection_is_never_read` | allow | clippy::nursery | untracked |
| `clippy::comparison_chain` | allow | clippy::pedantic | untracked |
| `clippy::comparison_to_empty` | warn | clippy::default, clippy::style | untracked |
| `clippy::confusing_method_to_numeric_cast` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::const_is_empty` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::copy_iterator` | allow | clippy::pedantic | untracked |
| `clippy::crate_in_macro_def` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::create_dir` | allow | clippy::restriction | untracked |
| `clippy::crosspointer_transmute` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::dbg_macro` | allow | clippy::restriction | untracked |
| `clippy::debug_assert_with_mut_call` | allow | clippy::nursery | untracked |
| `clippy::decimal_bitwise_operands` | allow | clippy::pedantic | untracked |
| `clippy::decimal_literal_representation` | allow | clippy::restriction | untracked |
| `clippy::declare_interior_mutable_const` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::default_constructed_unit_structs` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::default_instead_of_iter_empty` | warn | clippy::default, clippy::style | untracked |
| `clippy::default_numeric_fallback` | allow | clippy::restriction | unsupported |
| `clippy::default_trait_access` | allow | clippy::pedantic | untracked |
| `clippy::default_union_representation` | allow | clippy::restriction | untracked |
| `clippy::definition_in_module_root` | allow | clippy::restriction | untracked |
| `clippy::deprecated_cfg_attr` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::deprecated_clippy_cfg_attr` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::deprecated_semver` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::deref_addrof` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::deref_by_slicing` | allow | clippy::restriction | untracked |
| `clippy::derivable_impls` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::derive_ord_xor_partial_ord` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::derive_partial_eq_without_eq` | allow | clippy::nursery | untracked |
| `clippy::derived_hash_with_manual_eq` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::disallowed_fields` | warn | clippy::default, clippy::style | untracked |
| `clippy::disallowed_macros` | warn | clippy::default, clippy::style | partial |
| `clippy::disallowed_methods` | warn | clippy::default, clippy::style | partial |
| `clippy::disallowed_names` | warn | clippy::default, clippy::style | untracked |
| `clippy::disallowed_script_idents` | allow | clippy::restriction | untracked |
| `clippy::disallowed_types` | warn | clippy::default, clippy::style | partial |
| `clippy::diverging_sub_expression` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::doc_broken_link` | allow | clippy::pedantic | untracked |
| `clippy::doc_comment_double_space_linebreaks` | allow | clippy::pedantic | untracked |
| `clippy::doc_include_without_cfg` | allow | clippy::restriction | untracked |
| `clippy::doc_lazy_continuation` | warn | clippy::default, clippy::style | untracked |
| `clippy::doc_link_code` | allow | clippy::nursery | untracked |
| `clippy::doc_link_with_quotes` | allow | clippy::pedantic | untracked |
| `clippy::doc_markdown` | allow | clippy::pedantic | untracked |
| `clippy::doc_nested_refdefs` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::doc_overindented_list_items` | warn | clippy::default, clippy::style | untracked |
| `clippy::doc_paragraphs_missing_punctuation` | allow | clippy::restriction | untracked |
| `clippy::doc_suspicious_footnotes` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::double_comparisons` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::double_ended_iterator_last` | warn | clippy::default, clippy::perf | untracked |
| `clippy::double_must_use` | warn | clippy::default, clippy::style | untracked |
| `clippy::double_parens` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::drain_collect` | warn | clippy::default, clippy::perf | untracked |
| `clippy::drop_non_drop` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::duplicate_mod` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::duplicate_underscore_argument` | warn | clippy::default, clippy::style | untracked |
| `clippy::duplicated_attributes` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::duration_suboptimal_units` | allow | clippy::pedantic | untracked |
| `clippy::duration_subsec` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::eager_transmute` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::elidable_lifetime_names` | allow | clippy::pedantic | untracked |
| `clippy::else_if_without_else` | allow | clippy::restriction | untracked |
| `clippy::empty_docs` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::empty_drop` | allow | clippy::restriction | untracked |
| `clippy::empty_enum_variants_with_brackets` | allow | clippy::restriction | untracked |
| `clippy::empty_enums` | allow | clippy::nursery | untracked |
| `clippy::empty_line_after_doc_comments` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::empty_line_after_outer_attr` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::empty_loop` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::empty_structs_with_brackets` | allow | clippy::restriction | untracked |
| `clippy::enum_clike_unportable_variant` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::enum_glob_use` | allow | clippy::pedantic | untracked |
| `clippy::enum_variant_names` | warn | clippy::default, clippy::style | untracked |
| `clippy::eq_op` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::equatable_if_let` | allow | clippy::nursery | untracked |
| `clippy::erasing_op` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::err_expect` | warn | clippy::default, clippy::style | untracked |
| `clippy::error_impl_error` | allow | clippy::restriction | untracked |
| `clippy::excessive_nesting` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::excessive_precision` | warn | clippy::default, clippy::style | untracked |
| `clippy::exhaustive_enums` | allow | clippy::restriction | untracked |
| `clippy::exhaustive_structs` | allow | clippy::restriction | untracked |
| `clippy::exit` | allow | clippy::restriction | untracked |
| `clippy::expect_fun_call` | warn | clippy::default, clippy::perf | untracked |
| `clippy::expect_used` | allow | clippy::restriction | partial |
| `clippy::expl_impl_clone_on_copy` | allow | clippy::pedantic | untracked |
| `clippy::explicit_auto_deref` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::explicit_counter_loop` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::explicit_deref_methods` | allow | clippy::pedantic | untracked |
| `clippy::explicit_into_iter_loop` | allow | clippy::pedantic | untracked |
| `clippy::explicit_iter_loop` | allow | clippy::pedantic | untracked |
| `clippy::explicit_write` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::extend_with_drain` | warn | clippy::default, clippy::perf | untracked |
| `clippy::extra_unused_lifetimes` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::extra_unused_type_parameters` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::fallible_impl_from` | allow | clippy::nursery | untracked |
| `clippy::field_reassign_with_default` | warn | clippy::default, clippy::style | untracked |
| `clippy::field_scoped_visibility_modifiers` | allow | clippy::restriction | untracked |
| `clippy::filetype_is_file` | allow | clippy::restriction | untracked |
| `clippy::filter_map_bool_then` | warn | clippy::default, clippy::style | untracked |
| `clippy::filter_map_identity` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::filter_map_next` | allow | clippy::pedantic | untracked |
| `clippy::filter_next` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::flat_map_identity` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::flat_map_option` | allow | clippy::pedantic | untracked |
| `clippy::float_arithmetic` | allow | clippy::restriction | untracked |
| `clippy::float_cmp` | allow | clippy::pedantic | untracked |
| `clippy::float_cmp_const` | allow | clippy::restriction | untracked |
| `clippy::float_equality_without_abs` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::fn_params_excessive_bools` | allow | clippy::pedantic | untracked |
| `clippy::fn_to_numeric_cast` | warn | clippy::default, clippy::style | untracked |
| `clippy::fn_to_numeric_cast_any` | allow | clippy::restriction | untracked |
| `clippy::fn_to_numeric_cast_with_truncation` | warn | clippy::default, clippy::style | untracked |
| `clippy::for_kv_map` | warn | clippy::default, clippy::style | untracked |
| `clippy::for_unbounded_range` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::forget_non_drop` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::format_collect` | allow | clippy::pedantic | untracked |
| `clippy::format_in_format_args` | warn | clippy::default, clippy::perf | untracked |
| `clippy::format_push_string` | allow | clippy::pedantic | untracked |
| `clippy::four_forward_slashes` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::from_over_into` | warn | clippy::default, clippy::style | untracked |
| `clippy::from_raw_with_void_ptr` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::from_str_radix_10` | warn | clippy::default, clippy::style | untracked |
| `clippy::future_not_send` | allow | clippy::nursery | untracked |
| `clippy::get_first` | warn | clippy::default, clippy::style | untracked |
| `clippy::get_last_with_len` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::get_unwrap` | allow | clippy::restriction | untracked |
| `clippy::host_endian_bytes` | allow | clippy::restriction | untracked |
| `clippy::identity_op` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::if_let_mutex` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::if_not_else` | allow | clippy::pedantic | untracked |
| `clippy::if_same_then_else` | warn | clippy::default, clippy::style | untracked |
| `clippy::if_then_some_else_none` | allow | clippy::restriction | untracked |
| `clippy::ifs_same_cond` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::ignore_without_reason` | allow | clippy::pedantic | untracked |
| `clippy::ignored_unit_patterns` | allow | clippy::pedantic | untracked |
| `clippy::impl_hash_borrow_with_str_and_bytes` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::impl_trait_in_params` | allow | clippy::restriction | untracked |
| `clippy::implicit_clone` | allow | clippy::pedantic | untracked |
| `clippy::implicit_hasher` | allow | clippy::pedantic | untracked |
| `clippy::implicit_return` | allow | clippy::restriction | untracked |
| `clippy::implicit_saturating_add` | warn | clippy::default, clippy::style | untracked |
| `clippy::implicit_saturating_sub` | warn | clippy::default, clippy::style | untracked |
| `clippy::implied_bounds_in_impls` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::impossible_comparisons` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::imprecise_flops` | allow | clippy::nursery | untracked |
| `clippy::incompatible_msrv` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::inconsistent_digit_grouping` | warn | clippy::default, clippy::style | untracked |
| `clippy::inconsistent_struct_constructor` | allow | clippy::pedantic | untracked |
| `clippy::index_refutable_slice` | allow | clippy::pedantic | untracked |
| `clippy::indexing_slicing` | allow | clippy::restriction | unsupported |
| `clippy::ineffective_bit_mask` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::ineffective_open_options` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::inefficient_to_string` | allow | clippy::pedantic | untracked |
| `clippy::infallible_destructuring_match` | warn | clippy::default, clippy::style | untracked |
| `clippy::infallible_try_from` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::infinite_iter` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::infinite_loop` | allow | clippy::restriction | untracked |
| `clippy::inherent_to_string` | warn | clippy::default, clippy::style | untracked |
| `clippy::inherent_to_string_shadow_display` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::init_numbered_fields` | warn | clippy::default, clippy::style | untracked |
| `clippy::inline_always` | allow | clippy::pedantic | untracked |
| `clippy::inline_asm_x86_att_syntax` | allow | clippy::restriction | untracked |
| `clippy::inline_asm_x86_intel_syntax` | allow | clippy::restriction | untracked |
| `clippy::inline_fn_without_body` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::inline_modules` | allow | clippy::restriction | untracked |
| `clippy::inline_trait_bounds` | allow | clippy::restriction | untracked |
| `clippy::inspect_for_each` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::int_plus_one` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::integer_division` | allow | clippy::restriction | unsupported |
| `clippy::integer_division_remainder_used` | allow | clippy::restriction | untracked |
| `clippy::into_iter_on_ref` | warn | clippy::default, clippy::style | untracked |
| `clippy::into_iter_without_iter` | allow | clippy::pedantic | untracked |
| `clippy::invalid_regex` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::invalid_upcast_comparisons` | allow | clippy::pedantic | untracked |
| `clippy::inverted_saturating_sub` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::invisible_characters` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::io_other_error` | warn | clippy::default, clippy::style | untracked |
| `clippy::ip_constant` | allow | clippy::pedantic | untracked |
| `clippy::is_digit_ascii_radix` | warn | clippy::default, clippy::style | untracked |
| `clippy::items_after_statements` | allow | clippy::pedantic | untracked |
| `clippy::items_after_test_module` | warn | clippy::default, clippy::style | untracked |
| `clippy::iter_cloned_collect` | warn | clippy::default, clippy::style | untracked |
| `clippy::iter_count` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::iter_filter_is_ok` | allow | clippy::pedantic | untracked |
| `clippy::iter_filter_is_some` | allow | clippy::pedantic | untracked |
| `clippy::iter_kv_map` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::iter_next_loop` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::iter_next_slice` | warn | clippy::default, clippy::style | untracked |
| `clippy::iter_not_returning_iterator` | allow | clippy::pedantic | untracked |
| `clippy::iter_nth` | warn | clippy::default, clippy::style | untracked |
| `clippy::iter_nth_zero` | warn | clippy::default, clippy::style | untracked |
| `clippy::iter_on_empty_collections` | allow | clippy::nursery | untracked |
| `clippy::iter_on_single_items` | allow | clippy::nursery | untracked |
| `clippy::iter_out_of_bounds` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::iter_over_hash_type` | allow | clippy::restriction | untracked |
| `clippy::iter_overeager_cloned` | warn | clippy::default, clippy::perf | untracked |
| `clippy::iter_skip_next` | warn | clippy::default, clippy::style | untracked |
| `clippy::iter_skip_zero` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::iter_with_drain` | allow | clippy::nursery | untracked |
| `clippy::iter_without_into_iter` | allow | clippy::pedantic | untracked |
| `clippy::iterator_step_by_zero` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::join_absolute_paths` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::just_underscores_and_digits` | warn | clippy::default, clippy::style | untracked |
| `clippy::large_const_arrays` | warn | clippy::default, clippy::perf | untracked |
| `clippy::large_digit_groups` | allow | clippy::pedantic | untracked |
| `clippy::large_enum_variant` | warn | clippy::default, clippy::perf | partial |
| `clippy::large_futures` | allow | clippy::pedantic | untracked |
| `clippy::large_include_file` | allow | clippy::restriction | untracked |
| `clippy::large_stack_arrays` | allow | clippy::pedantic | untracked |
| `clippy::large_stack_frames` | allow | clippy::nursery | untracked |
| `clippy::large_types_passed_by_value` | allow | clippy::pedantic | untracked |
| `clippy::legacy_numeric_constants` | warn | clippy::default, clippy::style | untracked |
| `clippy::len_without_is_empty` | warn | clippy::default, clippy::style | untracked |
| `clippy::len_zero` | warn | clippy::default, clippy::style | untracked |
| `clippy::let_and_return` | warn | clippy::default, clippy::style | untracked |
| `clippy::let_underscore_future` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::let_underscore_lock` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::let_underscore_must_use` | allow | clippy::restriction | partial |
| `clippy::let_underscore_untyped` | allow | clippy::restriction | untracked |
| `clippy::let_unit_value` | warn | clippy::default, clippy::style | untracked |
| `clippy::let_with_type_underscore` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::lines_filter_map_ok` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::linkedlist` | allow | clippy::pedantic | untracked |
| `clippy::lint_groups_priority` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::literal_string_with_formatting_args` | allow | clippy::nursery | untracked |
| `clippy::little_endian_bytes` | allow | clippy::restriction | untracked |
| `clippy::lossy_float_literal` | allow | clippy::restriction | untracked |
| `clippy::macro_metavars_in_unsafe` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::macro_use_imports` | allow | clippy::pedantic | untracked |
| `clippy::main_recursion` | warn | clippy::default, clippy::style | untracked |
| `clippy::manual_abs_diff` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_assert` | allow | clippy::pedantic | untracked |
| `clippy::manual_assert_eq` | allow | clippy::pedantic | untracked |
| `clippy::manual_async_fn` | warn | clippy::default, clippy::style | untracked |
| `clippy::manual_bit_width` | allow | clippy::pedantic | untracked |
| `clippy::manual_bits` | warn | clippy::default, clippy::style | untracked |
| `clippy::manual_c_str_literals` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_checked_ops` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_clamp` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_clear` | warn | clippy::default, clippy::perf | untracked |
| `clippy::manual_contains` | warn | clippy::default, clippy::perf | untracked |
| `clippy::manual_dangling_ptr` | warn | clippy::default, clippy::style | untracked |
| `clippy::manual_div_ceil` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_filter` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_filter_map` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_find` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_find_map` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_flatten` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_hash_one` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_ignore_case_cmp` | warn | clippy::default, clippy::perf | untracked |
| `clippy::manual_ilog2` | allow | clippy::pedantic | untracked |
| `clippy::manual_inspect` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_instant_elapsed` | allow | clippy::pedantic | untracked |
| `clippy::manual_is_ascii_check` | warn | clippy::default, clippy::style | untracked |
| `clippy::manual_is_finite` | warn | clippy::default, clippy::style | untracked |
| `clippy::manual_is_infinite` | warn | clippy::default, clippy::style | untracked |
| `clippy::manual_is_multiple_of` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_is_power_of_two` | allow | clippy::pedantic | untracked |
| `clippy::manual_is_variant_and` | allow | clippy::pedantic | untracked |
| `clippy::manual_isolate_lowest_one` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_let_else` | allow | clippy::pedantic | untracked |
| `clippy::manual_main_separator_str` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_map` | warn | clippy::default, clippy::style | untracked |
| `clippy::manual_memcpy` | warn | clippy::default, clippy::perf | untracked |
| `clippy::manual_midpoint` | allow | clippy::pedantic | untracked |
| `clippy::manual_next_back` | warn | clippy::default, clippy::style | untracked |
| `clippy::manual_non_exhaustive` | warn | clippy::default, clippy::style | untracked |
| `clippy::manual_noop_waker` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_ok_err` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_ok_or` | warn | clippy::default, clippy::style | untracked |
| `clippy::manual_option_as_slice` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_option_zip` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_pattern_char_comparison` | warn | clippy::default, clippy::style | untracked |
| `clippy::manual_pop_if` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_range_contains` | warn | clippy::default, clippy::style | untracked |
| `clippy::manual_range_patterns` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_rem_euclid` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_repeat_n` | warn | clippy::default, clippy::style | untracked |
| `clippy::manual_retain` | warn | clippy::default, clippy::perf | untracked |
| `clippy::manual_rotate` | warn | clippy::default, clippy::style | untracked |
| `clippy::manual_saturating_arithmetic` | warn | clippy::default, clippy::style | untracked |
| `clippy::manual_slice_fill` | warn | clippy::default, clippy::style | untracked |
| `clippy::manual_slice_size_calculation` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_split_once` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_str_repeat` | warn | clippy::default, clippy::perf | untracked |
| `clippy::manual_string_new` | allow | clippy::pedantic | untracked |
| `clippy::manual_strip` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_swap` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_take` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_try_fold` | warn | clippy::default, clippy::perf | untracked |
| `clippy::manual_unwrap_or` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::manual_unwrap_or_default` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::manual_while_let_some` | warn | clippy::default, clippy::style | untracked |
| `clippy::many_single_char_names` | allow | clippy::pedantic | untracked |
| `clippy::map_all_any_identity` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::map_clone` | warn | clippy::default, clippy::style | untracked |
| `clippy::map_collect_result_unit` | warn | clippy::default, clippy::style | untracked |
| `clippy::map_entry` | warn | clippy::default, clippy::perf | untracked |
| `clippy::map_err_ignore` | allow | clippy::restriction | unsupported |
| `clippy::map_flatten` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::map_identity` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::map_or_identity` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::map_unwrap_or` | allow | clippy::pedantic | unsupported |
| `clippy::map_with_unused_argument_over_ranges` | allow | clippy::restriction | untracked |
| `clippy::match_as_ref` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::match_bool` | allow | clippy::pedantic | untracked |
| `clippy::match_like_matches_macro` | warn | clippy::default, clippy::style | untracked |
| `clippy::match_overlapping_arm` | warn | clippy::default, clippy::style | untracked |
| `clippy::match_ref_pats` | warn | clippy::default, clippy::style | untracked |
| `clippy::match_result_ok` | warn | clippy::default, clippy::style | untracked |
| `clippy::match_same_arms` | allow | clippy::pedantic | partial |
| `clippy::match_single_binding` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::match_str_case_mismatch` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::match_wild_err_arm` | allow | clippy::pedantic | untracked |
| `clippy::match_wildcard_for_single_variants` | allow | clippy::pedantic | untracked |
| `clippy::maybe_infinite_iter` | allow | clippy::pedantic | untracked |
| `clippy::mem_forget` | allow | clippy::restriction | untracked |
| `clippy::mem_replace_option_with_none` | warn | clippy::default, clippy::style | untracked |
| `clippy::mem_replace_option_with_some` | warn | clippy::default, clippy::style | untracked |
| `clippy::mem_replace_with_default` | warn | clippy::default, clippy::style | untracked |
| `clippy::mem_replace_with_uninit` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::min_ident_chars` | allow | clippy::restriction | untracked |
| `clippy::min_max` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::mismatched_bit_width_type` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::mismatching_type_param_order` | allow | clippy::pedantic | untracked |
| `clippy::misnamed_getters` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::misrefactored_assign_op` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::missing_assert_message` | allow | clippy::restriction | untracked |
| `clippy::missing_asserts_for_indexing` | allow | clippy::restriction | untracked |
| `clippy::missing_const_for_fn` | allow | clippy::nursery | untracked |
| `clippy::missing_const_for_thread_local` | warn | clippy::default, clippy::perf | untracked |
| `clippy::missing_docs_in_private_items` | allow | clippy::restriction | untracked |
| `clippy::missing_enforced_import_renames` | warn | clippy::default, clippy::style | untracked |
| `clippy::missing_errors_doc` | allow | clippy::pedantic | untracked |
| `clippy::missing_fields_in_debug` | allow | clippy::pedantic | untracked |
| `clippy::missing_inline_in_public_items` | allow | clippy::restriction | untracked |
| `clippy::missing_panics_doc` | allow | clippy::pedantic | untracked |
| `clippy::missing_safety_doc` | warn | clippy::default, clippy::style | untracked |
| `clippy::missing_spin_loop` | warn | clippy::default, clippy::perf | untracked |
| `clippy::missing_trait_methods` | allow | clippy::restriction | untracked |
| `clippy::missing_transmute_annotations` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::mistyped_literal_suffixes` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::mixed_attributes_style` | warn | clippy::default, clippy::style | untracked |
| `clippy::mixed_case_hex_literals` | warn | clippy::default, clippy::style | untracked |
| `clippy::mixed_read_write_in_expression` | allow | clippy::restriction | untracked |
| `clippy::mod_module_files` | allow | clippy::restriction | unsupported |
| `clippy::module_inception` | warn | clippy::default, clippy::style | untracked |
| `clippy::module_name_repetitions` | allow | clippy::restriction | untracked |
| `clippy::modulo_arithmetic` | allow | clippy::restriction | untracked |
| `clippy::modulo_one` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::multi_assignments` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::multiple_bound_locations` | warn | clippy::default, clippy::style | untracked |
| `clippy::multiple_crate_versions` | allow | clippy::cargo | untracked |
| `clippy::multiple_inherent_impl` | allow | clippy::restriction | untracked |
| `clippy::multiple_unsafe_ops_per_block` | allow | clippy::restriction | untracked |
| `clippy::must_use_candidate` | allow | clippy::pedantic | partial |
| `clippy::must_use_unit` | warn | clippy::default, clippy::style | untracked |
| `clippy::mut_from_ref` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::mut_mut` | allow | clippy::pedantic | untracked |
| `clippy::mut_mutex_lock` | warn | clippy::default, clippy::style | untracked |
| `clippy::mut_range_bound` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::mutable_key_type` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::mutex_atomic` | allow | clippy::restriction | untracked |
| `clippy::mutex_integer` | allow | clippy::restriction | untracked |
| `clippy::naive_bytecount` | allow | clippy::pedantic | untracked |
| `clippy::needless_arbitrary_self_type` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::needless_as_bytes` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::needless_bitwise_bool` | allow | clippy::pedantic | untracked |
| `clippy::needless_bool` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::needless_bool_assign` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::needless_borrow` | warn | clippy::default, clippy::style | unsupported |
| `clippy::needless_borrowed_reference` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::needless_borrows_for_generic_args` | warn | clippy::default, clippy::style | untracked |
| `clippy::needless_character_iteration` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::needless_collect` | allow | clippy::nursery | untracked |
| `clippy::needless_continue` | allow | clippy::pedantic | untracked |
| `clippy::needless_doctest_main` | warn | clippy::default, clippy::style | untracked |
| `clippy::needless_else` | warn | clippy::default, clippy::style | untracked |
| `clippy::needless_for_each` | allow | clippy::pedantic | untracked |
| `clippy::needless_ifs` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::needless_late_init` | warn | clippy::default, clippy::style | untracked |
| `clippy::needless_lifetimes` | warn | clippy::complexity, clippy::default | unsupported |
| `clippy::needless_match` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::needless_maybe_sized` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::needless_nonzero_get` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::needless_option_as_deref` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::needless_option_take` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::needless_parens_on_range_literals` | warn | clippy::default, clippy::style | untracked |
| `clippy::needless_pass_by_ref_mut` | allow | clippy::nursery | untracked |
| `clippy::needless_pass_by_value` | allow | clippy::pedantic | partial |
| `clippy::needless_pub_self` | warn | clippy::default, clippy::style | untracked |
| `clippy::needless_question_mark` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::needless_range_loop` | warn | clippy::default, clippy::style | untracked |
| `clippy::needless_raw_string_hashes` | allow | clippy::pedantic | untracked |
| `clippy::needless_raw_strings` | allow | clippy::restriction | untracked |
| `clippy::needless_return` | warn | clippy::default, clippy::style | untracked |
| `clippy::needless_return_with_question_mark` | warn | clippy::default, clippy::style | untracked |
| `clippy::needless_splitn` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::needless_type_cast` | allow | clippy::nursery | untracked |
| `clippy::needless_update` | warn | clippy::complexity, clippy::default | unsupported |
| `clippy::neg_cmp_op_on_partial_ord` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::neg_multiply` | warn | clippy::default, clippy::style | untracked |
| `clippy::negative_feature_names` | allow | clippy::cargo | untracked |
| `clippy::never_loop` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::new_ret_no_self` | warn | clippy::default, clippy::style | untracked |
| `clippy::new_without_default` | warn | clippy::default, clippy::style | untracked |
| `clippy::no_effect` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::no_effect_replace` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::no_effect_underscore_binding` | allow | clippy::pedantic | untracked |
| `clippy::no_mangle_with_rust_abi` | allow | clippy::pedantic | untracked |
| `clippy::non_ascii_literal` | allow | clippy::restriction | untracked |
| `clippy::non_canonical_clone_impl` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::non_canonical_partial_ord_impl` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::non_minimal_cfg` | warn | clippy::default, clippy::style | untracked |
| `clippy::non_octal_unix_permissions` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::non_send_fields_in_send_ty` | allow | clippy::nursery | untracked |
| `clippy::non_std_lazy_statics` | allow | clippy::pedantic | untracked |
| `clippy::non_zero_suggestions` | allow | clippy::restriction | untracked |
| `clippy::nonminimal_bool` | allow | clippy::pedantic | untracked |
| `clippy::nonnull_unchecked_on_box_ptr` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::nonsensical_open_options` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::nonstandard_macro_braces` | warn | clippy::default, clippy::style | untracked |
| `clippy::not_unsafe_ptr_arg_deref` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::obfuscated_if_else` | warn | clippy::default, clippy::style | untracked |
| `clippy::octal_escapes` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::ok_expect` | warn | clippy::default, clippy::style | untracked |
| `clippy::only_used_in_recursion` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::op_ref` | warn | clippy::default, clippy::style | untracked |
| `clippy::option_as_ref_cloned` | allow | clippy::pedantic | untracked |
| `clippy::option_as_ref_deref` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::option_env_unwrap` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::option_filter_map` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::option_if_let_else` | allow | clippy::nursery | untracked |
| `clippy::option_map_or_none` | warn | clippy::default, clippy::style | untracked |
| `clippy::option_map_unit_fn` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::option_option` | allow | clippy::pedantic | untracked |
| `clippy::option_zip_none` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::or_fun_call` | allow | clippy::nursery | untracked |
| `clippy::or_then_unwrap` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::out_of_bounds_indexing` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::overly_complex_bool_expr` | allow | clippy::pedantic | untracked |
| `clippy::owned_cow` | warn | clippy::default, clippy::style | untracked |
| `clippy::panic` | allow | clippy::restriction | partial |
| `clippy::panic_in_result_fn` | allow | clippy::restriction | untracked |
| `clippy::panicking_overflow_checks` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::panicking_unwrap` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::partial_pub_fields` | allow | clippy::restriction | untracked |
| `clippy::partialeq_ne_impl` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::partialeq_to_none` | warn | clippy::default, clippy::style | untracked |
| `clippy::path_buf_push_overwrite` | allow | clippy::nursery | untracked |
| `clippy::path_ends_with_ext` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::pathbuf_init_then_push` | allow | clippy::restriction | untracked |
| `clippy::pattern_type_mismatch` | allow | clippy::restriction | untracked |
| `clippy::permissions_set_readonly_false` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::pointer_format` | allow | clippy::restriction | untracked |
| `clippy::pointers_in_nomem_asm_block` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::possible_missing_comma` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::possible_missing_else` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::precedence` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::precedence_bits` | allow | clippy::restriction | untracked |
| `clippy::print_in_format_impl` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::print_literal` | warn | clippy::default, clippy::style | untracked |
| `clippy::print_stderr` | allow | clippy::restriction | partial |
| `clippy::print_stdout` | allow | clippy::restriction | partial |
| `clippy::print_with_newline` | warn | clippy::default, clippy::style | untracked |
| `clippy::println_empty_string` | warn | clippy::default, clippy::style | untracked |
| `clippy::ptr_arg` | warn | clippy::default, clippy::style | untracked |
| `clippy::ptr_as_ptr` | allow | clippy::pedantic | untracked |
| `clippy::ptr_cast_constness` | allow | clippy::pedantic | untracked |
| `clippy::ptr_eq` | warn | clippy::default, clippy::style | untracked |
| `clippy::ptr_offset_by_literal` | allow | clippy::pedantic | untracked |
| `clippy::ptr_offset_with_cast` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::pub_underscore_fields` | allow | clippy::pedantic | untracked |
| `clippy::pub_use` | allow | clippy::restriction | untracked |
| `clippy::pub_with_shorthand` | allow | clippy::restriction | untracked |
| `clippy::pub_without_shorthand` | allow | clippy::restriction | untracked |
| `clippy::question_mark` | warn | clippy::default, clippy::style | untracked |
| `clippy::question_mark_used` | allow | clippy::restriction | untracked |
| `clippy::range_minus_one` | allow | clippy::pedantic | untracked |
| `clippy::range_plus_one` | allow | clippy::pedantic | untracked |
| `clippy::range_zip_with_len` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::rc_buffer` | allow | clippy::restriction | untracked |
| `clippy::rc_clone_in_vec_init` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::rc_mutex` | allow | clippy::restriction | untracked |
| `clippy::read_line_without_trim` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::read_zero_byte_vec` | allow | clippy::nursery | untracked |
| `clippy::readonly_write_lock` | warn | clippy::default, clippy::perf | untracked |
| `clippy::recursive_format_impl` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::redundant_allocation` | warn | clippy::default, clippy::perf | untracked |
| `clippy::redundant_as_str` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::redundant_async_block` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::redundant_at_rest_pattern` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::redundant_clone` | allow | clippy::nursery | untracked |
| `clippy::redundant_closure` | warn | clippy::default, clippy::style | unsupported |
| `clippy::redundant_closure_call` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::redundant_closure_for_method_calls` | allow | clippy::pedantic | unsupported |
| `clippy::redundant_comparisons` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::redundant_else` | allow | clippy::pedantic | untracked |
| `clippy::redundant_feature_names` | allow | clippy::cargo | untracked |
| `clippy::redundant_field_names` | warn | clippy::default, clippy::style | untracked |
| `clippy::redundant_guards` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::redundant_iter_cloned` | warn | clippy::default, clippy::perf | untracked |
| `clippy::redundant_locals` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::redundant_pattern` | warn | clippy::default, clippy::style | untracked |
| `clippy::redundant_pattern_matching` | warn | clippy::default, clippy::style | untracked |
| `clippy::redundant_pub_crate` | allow | clippy::nursery | untracked |
| `clippy::redundant_slicing` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::redundant_static_lifetimes` | warn | clippy::default, clippy::style | untracked |
| `clippy::redundant_test_prefix` | allow | clippy::restriction | untracked |
| `clippy::redundant_type_annotations` | allow | clippy::restriction | untracked |
| `clippy::ref_as_ptr` | allow | clippy::pedantic | untracked |
| `clippy::ref_binding_to_reference` | allow | clippy::pedantic | untracked |
| `clippy::ref_option` | allow | clippy::pedantic | untracked |
| `clippy::ref_option_ref` | allow | clippy::pedantic | untracked |
| `clippy::ref_patterns` | allow | clippy::restriction | untracked |
| `clippy::regex_creation_in_loops` | warn | clippy::default, clippy::perf | untracked |
| `clippy::renamed_function_params` | allow | clippy::restriction | untracked |
| `clippy::repeat_once` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::repeat_vec_with_capacity` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::replace_box` | warn | clippy::default, clippy::perf | untracked |
| `clippy::repr_packed_without_abi` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::reserve_after_initialization` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::rest_pat_in_fully_bound_structs` | allow | clippy::restriction | untracked |
| `clippy::rest_pattern_accessible_field` | allow | clippy::restriction | untracked |
| `clippy::result_filter_map` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::result_large_err` | warn | clippy::default, clippy::perf | untracked |
| `clippy::result_map_or_into_option` | warn | clippy::default, clippy::style | untracked |
| `clippy::result_map_unit_fn` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::result_unit_err` | warn | clippy::default, clippy::style | untracked |
| `clippy::return_and_then` | allow | clippy::restriction | untracked |
| `clippy::return_self_not_must_use` | allow | clippy::pedantic | untracked |
| `clippy::reversed_empty_ranges` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::same_functions_in_if_condition` | allow | clippy::pedantic | untracked |
| `clippy::same_item_push` | warn | clippy::default, clippy::style | untracked |
| `clippy::same_length_and_capacity` | allow | clippy::pedantic | untracked |
| `clippy::same_name_method` | allow | clippy::restriction | untracked |
| `clippy::search_is_some` | allow | clippy::nursery | untracked |
| `clippy::seek_from_current` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::seek_to_start_instead_of_rewind` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::self_assignment` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::self_named_constructors` | warn | clippy::default, clippy::style | untracked |
| `clippy::self_named_module_files` | allow | clippy::restriction | untracked |
| `clippy::self_only_used_in_recursion` | allow | clippy::pedantic | untracked |
| `clippy::semicolon_if_nothing_returned` | allow | clippy::pedantic | untracked |
| `clippy::semicolon_inside_block` | allow | clippy::restriction | untracked |
| `clippy::semicolon_outside_block` | allow | clippy::restriction | untracked |
| `clippy::separated_literal_suffix` | allow | clippy::restriction | untracked |
| `clippy::serde_api_misuse` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::set_contains_or_insert` | allow | clippy::nursery | untracked |
| `clippy::shadow_reuse` | allow | clippy::restriction | untracked |
| `clippy::shadow_same` | allow | clippy::restriction | untracked |
| `clippy::shadow_unrelated` | allow | clippy::restriction | untracked |
| `clippy::short_circuit_statement` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::should_implement_trait` | warn | clippy::default, clippy::style | untracked |
| `clippy::should_panic_without_expect` | allow | clippy::pedantic | untracked |
| `clippy::significant_drop_in_scrutinee` | allow | clippy::nursery | untracked |
| `clippy::significant_drop_tightening` | allow | clippy::nursery | untracked |
| `clippy::similar_names` | allow | clippy::pedantic | untracked |
| `clippy::single_call_fn` | allow | clippy::restriction | untracked |
| `clippy::single_char_add_str` | warn | clippy::default, clippy::style | untracked |
| `clippy::single_char_lifetime_names` | allow | clippy::restriction | untracked |
| `clippy::single_char_pattern` | allow | clippy::pedantic | untracked |
| `clippy::single_component_path_imports` | warn | clippy::default, clippy::style | untracked |
| `clippy::single_element_loop` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::single_match` | warn | clippy::default, clippy::style | untracked |
| `clippy::single_match_else` | allow | clippy::pedantic | untracked |
| `clippy::single_option_map` | allow | clippy::nursery | untracked |
| `clippy::single_range_in_vec_init` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::size_of_in_element_count` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::size_of_ref` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::skip_while_next` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::sliced_string_as_bytes` | warn | clippy::default, clippy::perf | untracked |
| `clippy::slow_vector_initialization` | warn | clippy::default, clippy::perf | untracked |
| `clippy::some_filter` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::stable_sort_primitive` | allow | clippy::pedantic | untracked |
| `clippy::std_instead_of_alloc` | allow | clippy::restriction | untracked |
| `clippy::std_instead_of_core` | allow | clippy::restriction | untracked |
| `clippy::str_split_at_newline` | allow | clippy::pedantic | untracked |
| `clippy::str_to_string` | allow | clippy::restriction | untracked |
| `clippy::string_add` | allow | clippy::restriction | untracked |
| `clippy::string_add_assign` | allow | clippy::pedantic | untracked |
| `clippy::string_extend_chars` | warn | clippy::default, clippy::style | untracked |
| `clippy::string_from_utf8_as_bytes` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::string_lit_as_bytes` | allow | clippy::nursery | untracked |
| `clippy::string_lit_chars_any` | allow | clippy::restriction | untracked |
| `clippy::string_slice` | allow | clippy::restriction | unsupported |
| `clippy::strlen_on_c_strings` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::struct_excessive_bools` | allow | clippy::pedantic | untracked |
| `clippy::struct_field_names` | allow | clippy::pedantic | untracked |
| `clippy::suboptimal_flops` | allow | clippy::nursery | untracked |
| `clippy::suspicious_arithmetic_impl` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::suspicious_assignment_formatting` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::suspicious_command_arg_space` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::suspicious_doc_comments` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::suspicious_else_formatting` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::suspicious_map` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::suspicious_op_assign_impl` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::suspicious_open_options` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::suspicious_operation_groupings` | allow | clippy::nursery | untracked |
| `clippy::suspicious_splitn` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::suspicious_to_owned` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::suspicious_unary_op_formatting` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::suspicious_xor_used_as_pow` | allow | clippy::restriction | untracked |
| `clippy::swap_ptr_to_ref` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::swap_with_temporary` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::tabs_in_doc_comments` | warn | clippy::default, clippy::style | untracked |
| `clippy::temporary_assignment` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::test_attr_in_doctest` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::tests_outside_test_module` | allow | clippy::restriction | untracked |
| `clippy::to_digit_is_some` | warn | clippy::default, clippy::style | untracked |
| `clippy::to_string_in_format_args` | warn | clippy::default, clippy::perf | untracked |
| `clippy::to_string_trait_impl` | warn | clippy::default, clippy::style | untracked |
| `clippy::todo` | allow | clippy::restriction | untracked |
| `clippy::too_long_first_doc_paragraph` | allow | clippy::nursery | untracked |
| `clippy::too_many_arguments` | warn | clippy::complexity, clippy::default | partial |
| `clippy::too_many_lines` | allow | clippy::pedantic | untracked |
| `clippy::toplevel_ref_arg` | warn | clippy::default, clippy::style | untracked |
| `clippy::trailing_empty_array` | allow | clippy::nursery | untracked |
| `clippy::trait_duplication_in_bounds` | allow | clippy::nursery | untracked |
| `clippy::transmute_bytes_to_str` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::transmute_int_to_bool` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::transmute_int_to_non_zero` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::transmute_null_to_fn` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::transmute_ptr_to_ptr` | allow | clippy::pedantic | untracked |
| `clippy::transmute_ptr_to_ref` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::transmute_undefined_repr` | allow | clippy::nursery | untracked |
| `clippy::transmutes_expressible_as_ptr_casts` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::transmuting_null` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::trim_split_whitespace` | warn | clippy::default, clippy::style | untracked |
| `clippy::trivial_regex` | allow | clippy::nursery | untracked |
| `clippy::trivially_copy_pass_by_ref` | allow | clippy::pedantic | untracked |
| `clippy::try_err` | allow | clippy::restriction | untracked |
| `clippy::tuple_array_conversions` | allow | clippy::nursery | untracked |
| `clippy::type_complexity` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::type_id_on_box` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::type_repetition_in_bounds` | allow | clippy::nursery | untracked |
| `clippy::unbuffered_bytes` | warn | clippy::default, clippy::perf | untracked |
| `clippy::unchecked_time_subtraction` | allow | clippy::pedantic | untracked |
| `clippy::unconditional_recursion` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::undocumented_unsafe_blocks` | allow | clippy::restriction | untracked |
| `clippy::unicode_not_nfc` | allow | clippy::pedantic | untracked |
| `clippy::unimplemented` | allow | clippy::restriction | untracked |
| `clippy::uninhabited_references` | allow | clippy::nursery | untracked |
| `clippy::uninit_assumed_init` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::uninit_vec` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::uninlined_format_args` | allow | clippy::pedantic | untracked |
| `clippy::unit_arg` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::unit_cmp` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::unit_hash` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::unit_return_expecting_ord` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::unnecessary_box_returns` | allow | clippy::pedantic | untracked |
| `clippy::unnecessary_cast` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::unnecessary_clippy_cfg` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::unnecessary_debug_formatting` | allow | clippy::pedantic | untracked |
| `clippy::unnecessary_fallible_conversions` | warn | clippy::default, clippy::style | untracked |
| `clippy::unnecessary_filter_map` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::unnecessary_find_map` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::unnecessary_first_then_check` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::unnecessary_fold` | warn | clippy::default, clippy::style | untracked |
| `clippy::unnecessary_get_then_check` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::unnecessary_join` | allow | clippy::pedantic | untracked |
| `clippy::unnecessary_lazy_evaluations` | warn | clippy::default, clippy::style | untracked |
| `clippy::unnecessary_literal_bound` | allow | clippy::pedantic | untracked |
| `clippy::unnecessary_literal_unwrap` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::unnecessary_map_on_constructor` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::unnecessary_map_or` | warn | clippy::default, clippy::style | untracked |
| `clippy::unnecessary_min_or_max` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::unnecessary_mut_passed` | warn | clippy::default, clippy::style | untracked |
| `clippy::unnecessary_operation` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::unnecessary_option_map_or_else` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::unnecessary_owned_empty_strings` | warn | clippy::default, clippy::style | untracked |
| `clippy::unnecessary_rest_pattern` | allow | clippy::restriction | untracked |
| `clippy::unnecessary_result_map_or_else` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::unnecessary_safety_comment` | allow | clippy::restriction | untracked |
| `clippy::unnecessary_safety_doc` | allow | clippy::restriction | untracked |
| `clippy::unnecessary_self_imports` | allow | clippy::restriction | untracked |
| `clippy::unnecessary_semicolon` | allow | clippy::pedantic | untracked |
| `clippy::unnecessary_sort_by` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::unnecessary_struct_initialization` | allow | clippy::nursery | untracked |
| `clippy::unnecessary_to_owned` | warn | clippy::default, clippy::perf | untracked |
| `clippy::unnecessary_trailing_comma` | allow | clippy::pedantic | untracked |
| `clippy::unnecessary_unwrap` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::unnecessary_unwrap_unchecked` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::unnecessary_wraps` | allow | clippy::pedantic | untracked |
| `clippy::unneeded_field_pattern` | allow | clippy::restriction | untracked |
| `clippy::unneeded_struct_pattern` | warn | clippy::default, clippy::style | untracked |
| `clippy::unneeded_wildcard_pattern` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::unnested_or_patterns` | allow | clippy::pedantic | untracked |
| `clippy::unreachable` | allow | clippy::restriction | untracked |
| `clippy::unreadable_literal` | allow | clippy::pedantic | untracked |
| `clippy::unsafe_derive_deserialize` | allow | clippy::pedantic | untracked |
| `clippy::unsafe_removed_from_name` | warn | clippy::default, clippy::style | untracked |
| `clippy::unseparated_literal_suffix` | allow | clippy::restriction | untracked |
| `clippy::unsound_collection_transmute` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::unused_async` | allow | clippy::pedantic | untracked |
| `clippy::unused_async_trait_impl` | allow | clippy::pedantic | untracked |
| `clippy::unused_enumerate_index` | warn | clippy::default, clippy::style | untracked |
| `clippy::unused_format_specs` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::unused_io_amount` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::unused_peekable` | allow | clippy::nursery | untracked |
| `clippy::unused_result_ok` | allow | clippy::restriction | untracked |
| `clippy::unused_rounding` | allow | clippy::nursery | untracked |
| `clippy::unused_self` | allow | clippy::pedantic | untracked |
| `clippy::unused_trait_names` | allow | clippy::restriction | untracked |
| `clippy::unused_unit` | warn | clippy::default, clippy::style | untracked |
| `clippy::unusual_byte_groupings` | warn | clippy::default, clippy::style | untracked |
| `clippy::unwrap_in_result` | allow | clippy::restriction | untracked |
| `clippy::unwrap_or_default` | warn | clippy::default, clippy::style | untracked |
| `clippy::unwrap_used` | allow | clippy::restriction | partial |
| `clippy::upper_case_acronyms` | warn | clippy::default, clippy::style | untracked |
| `clippy::use_debug` | allow | clippy::restriction | untracked |
| `clippy::use_self` | allow | clippy::nursery | untracked |
| `clippy::used_underscore_binding` | allow | clippy::pedantic | untracked |
| `clippy::used_underscore_items` | allow | clippy::pedantic | untracked |
| `clippy::useless_asref` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::useless_attribute` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::useless_borrows_in_formatting` | warn | clippy::default, clippy::perf | untracked |
| `clippy::useless_concat` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::useless_conversion` | warn | clippy::complexity, clippy::default | unsupported |
| `clippy::useless_format` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::useless_let_if_seq` | allow | clippy::nursery | untracked |
| `clippy::useless_nonzero_new_unchecked` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::useless_transmute` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::useless_vec` | warn | clippy::default, clippy::perf | untracked |
| `clippy::vec_box` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::vec_init_then_push` | warn | clippy::default, clippy::perf | untracked |
| `clippy::vec_resize_to_zero` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::verbose_bit_mask` | allow | clippy::pedantic | untracked |
| `clippy::verbose_file_reads` | allow | clippy::restriction | untracked |
| `clippy::volatile_composites` | allow | clippy::nursery | untracked |
| `clippy::waker_clone_wake` | warn | clippy::default, clippy::perf | untracked |
| `clippy::while_float` | allow | clippy::nursery | untracked |
| `clippy::while_immutable_condition` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::while_let_loop` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::while_let_on_iterator` | warn | clippy::default, clippy::style | untracked |
| `clippy::wildcard_dependencies` | allow | clippy::cargo | untracked |
| `clippy::wildcard_enum_match_arm` | allow | clippy::restriction | partial |
| `clippy::wildcard_imports` | allow | clippy::pedantic | untracked |
| `clippy::wildcard_in_or_patterns` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::with_capacity_zero` | allow | clippy::pedantic | untracked |
| `clippy::write_literal` | warn | clippy::default, clippy::style | untracked |
| `clippy::write_with_newline` | warn | clippy::default, clippy::style | untracked |
| `clippy::writeln_empty_string` | warn | clippy::default, clippy::style | untracked |
| `clippy::wrong_self_convention` | warn | clippy::default, clippy::style | untracked |
| `clippy::wrong_transmute` | deny | clippy::correctness, clippy::default | untracked |
| `clippy::zero_divided_by_zero` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::zero_prefixed_literal` | warn | clippy::complexity, clippy::default | untracked |
| `clippy::zero_ptr` | warn | clippy::default, clippy::style | untracked |
| `clippy::zero_repeat_side_effects` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::zero_sized_map_values` | allow | clippy::pedantic | untracked |
| `clippy::zombie_processes` | warn | clippy::default, clippy::suspicious | untracked |
| `clippy::zst_offset` | deny | clippy::correctness, clippy::default | untracked |
