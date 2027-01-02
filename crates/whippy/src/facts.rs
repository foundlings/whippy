use line_index::{LineIndex, WideEncoding};
use ra_ap_syntax::{ast, AstNode, SyntaxKind, TextRange, TextSize};
use whippy_modules::Extract;
use whippy_scopes::Scope;
use whippy_source::Parsed;
use crate::diagnostic::Position;

pub(crate) enum CandidateDetail {
    PrimaryMessage(String),
    PlaceholderEdit(whippy_resolved_rules::SourceEdit),
    BindingPrimarySpans(Vec<TextRange>),
    MachineEditsWithPrimarySpans {
        primary_spans: Vec<TextRange>,
        edits: Vec<whippy_resolved_rules::SourceEdit>,
        message: String,
    },
    MachineEdits(Vec<whippy_resolved_rules::SourceEdit>),
    MachineEditsWithRange(Vec<whippy_resolved_rules::SourceEdit>),
    MaybeIncorrectEdits(Vec<whippy_resolved_rules::SourceEdit>),
    CompatibilityOnly,
    TestRename(String),
}

pub struct File {
    pub snapshot: Option<Box<Snapshot>>,
    pub redundant_clones: Vec<whippy_resolved_rules::redundant_clone::Site>,
    pub wrapped_bool_guards: Vec<whippy_syntax_rules::needless_bool::WrappedGuard>,
    pub(crate) unit_calls: crate::unit_calls::Sites,
    pub(crate) await_sites: Vec<whippy_resolved_rules::await_holding_invalid_type::Site>,
    pub(crate) field_sites: Vec<whippy_resolved_rules::disallowed_fields::Site>,
    pub(crate) nesting_sites: Vec<whippy_syntax_rules::excessive_nesting::Site>,
    pub(crate) control_flow: crate::control_flow::Sites,
    pub(crate) maybe_flow: crate::maybe_flow::Sites,
    pub(crate) flow_checks: crate::flow_checks::Sites,
    pub collection_checks: Vec<crate::collection_checks::Site>,
    pub collection_is_never_read: Vec<whippy_resolved_rules::collection_is_never_read::Site>,
    pub macro_ranges: Vec<whippy_syntax_rules::manual_range_patterns::MacroSite>,
    pub macro_paren_sites: Vec<whippy_syntax_rules::double_parens::MacroSite>,
    pub implied_bounds: Vec<whippy_resolved_rules::implied_bounds_in_impls::Site>,
    pub nonnull_macros: Vec<whippy_syntax_rules::nonnull_unchecked_on_box_ptr::MacroSite>,
    pub boxed_returns: Vec<whippy_resolved_rules::unnecessary_box_returns::Site>,
    pub reference_bindings: Vec<whippy_resolved_rules::ref_binding_to_reference::Site>,
    pub large_arguments: Vec<whippy_resolved_rules::large_types_passed_by_value::Site>,
    pub wild_errors: Vec<whippy_resolved_rules::match_wild_err_arm::Site>,
    pub path_pushes: Vec<whippy_resolved_rules::pathbuf_init_then_push::Site>,
    pub fallible_conversions: Vec<whippy_resolved_rules::fallible_impl_from::Site>,
    pub possible_infinite_consumers: Vec<whippy_resolved_rules::maybe_infinite_iter::Site>,
    pub pointer_alignments: Vec<whippy_resolved_rules::cast_ptr_alignment::Site>,
    pub non_iterator_returns: Vec<whippy_resolved_rules::iter_not_returning_iterator::Site>,
    pub self_returns: Vec<whippy_resolved_rules::return_self_not_must_use::Site>,
    pub byte_counts: Vec<whippy_resolved_rules::naive_bytecount::Site>,
    pub format_collections: Vec<whippy_resolved_rules::format_collect::Site>,
    pub option_mappers: Vec<whippy_resolved_rules::flat_map_option::Site>,
    pub joined_strings: Vec<whippy_resolved_rules::unnecessary_join::Site>,
    pub rooted_pushes: Vec<whippy_resolved_rules::path_buf_push_overwrite::Site>,
    pub direct_file_reads: Vec<whippy_resolved_rules::verbose_file_reads::Site>,
    pub raw_constructors: Vec<whippy_resolved_rules::same_length_and_capacity::Site>,
    pub option_parameter_maps: Vec<whippy_resolved_rules::single_option_map::Site>,
    pub any_coercions: Vec<whippy_resolved_rules::coerce_container_to_any::Site>,
    pub mixed_accesses: Vec<whippy_resolved_rules::mixed_read_write_in_expression::Site>,
    pub guard_scalars: Vec<whippy_resolved_rules::significant_drop_in_scrutinee::Site>,
    pub empty_referents: Vec<whippy_resolved_rules::uninhabited_references::Site>,
    pub get_unwrap: Vec<whippy_resolved_rules::get_unwrap::Site>,
    pub ref_option: Vec<whippy_resolved_rules::ref_option::Site>,
    pub std_reexport: Vec<whippy_resolved_rules::std_reexport::Site>,
    pub print_dbg: Vec<whippy_invocation_rules::dbg_macro::Printed>,
    pub boxed_clones: Vec<whippy_resolved_rules::assigning_clones::BoxedSite>,
    pub format_clones: Vec<whippy_resolved_rules::assigning_clones::FormatSite>,
    pub implicit_hashers: Vec<whippy_resolved_rules::implicit_hasher::Site>,
    pub debug_fields: Vec<whippy_resolved_rules::missing_fields_in_debug::Site>,
    pub guard_lifetimes: Vec<whippy_resolved_rules::significant_drop_tightening::Site>,
    pub transmute_layouts: Vec<whippy_resolved_rules::transmute_undefined_repr::Site>,
    pub macro_decimals: Vec<whippy_resolved_rules::macro_precision::Site>,
    pub str_clone_into: Vec<whippy_resolved_rules::str_clone_into::Site>,
    pub async_debug_mut: Vec<whippy_resolved_rules::async_debug_mut::Site>,
    pub(crate) forwarded: Vec<crate::forwarded::Input>,
    pub collect_push: Vec<whippy_resolved_rules::collect_push::Site>,
    pub borrowed_temporary: Vec<whippy_resolved_rules::borrowed_temporary::Site>,
    pub conditional_assignments: Vec<whippy_resolved_rules::useless_let_if_seq::Site>,
    pub bounded_range_indexes: Vec<whippy_resolved_rules::needless_range_loop::Bounded>,
    pub matching: crate::matching::Sites,
    pub ownership: Vec<whippy_resolved_rules::ownership_site::Site>,
    pub booleans: Vec<whippy_syntax_rules::boolean_expression::Site>,
    pub eager_edits: Vec<whippy_resolved_rules::eager_transmute::LazyEdit>,
    pub doc_lazy_continuations: Vec<whippy_syntax_rules::doc_lazy_continuation::IndentationEdit>,
    pub pointers: Vec<whippy_resolved_rules::pointer_site::Site>,
    pub pointer_offset_edits: Vec<whippy_resolved_rules::ptr_offset_by_literal::LiteralOffsetEdit>,
    pub unit_default_edits:
        std::collections::HashMap<TextRange, [whippy_resolved_rules::SourceEdit; 2]>,
    pub reference_cast_edits: Vec<whippy_resolved_rules::ref_as_ptr::ReferenceCastEdit>,
    pub printed_pointers: Vec<whippy_syntax_rules::printed_pointer::Site>,
    pub strlen_on_c_strings: Vec<whippy_resolved_rules::strlen_on_c_strings::Site>,
    pub counters: Vec<whippy_resolved_rules::explicit_counter_loop::Site>,
    pub explicit_iter_loops: Vec<whippy_resolved_rules::explicit_iter_loop::Site>,
    pub cast_descriptions:
        std::collections::HashMap<TextRange, whippy_resolved_rules::unnecessary_cast::Description>,
    pub cast_edits: Vec<whippy_resolved_rules::unnecessary_cast::Edit>,
    pub abs_casts: Vec<whippy_resolved_rules::cast_abs_to_unsigned::Site>,
    pub lossless_casts: Vec<whippy_resolved_rules::cast_lossless::Cast>,
    pub function_casts: Vec<whippy_syntax_rules::function_cast::Site>,
    pub function_item_casts: Vec<whippy_syntax_rules::function_item_cast::Site>,
    pub tuple_array_conversions: Vec<whippy_syntax_rules::tuple_array_conversions::Site>,
    pub mismatched_bit_widths: Vec<whippy_resolved_rules::mismatched_bit_width_type::Site>,
    pub non_zero_suggestions: Vec<whippy_resolved_rules::non_zero_suggestions::Site>,
    pub unnecessary_fallible_conversions:
        Vec<whippy_resolved_rules::unnecessary_fallible_conversions::Site>,
    pub needless_nonzero_get: Vec<whippy_resolved_rules::needless_nonzero_get::Site>,
    pub legacy_numeric: Vec<whippy_syntax_rules::legacy_numeric_constants::Site>,
    pub enum_discriminants: Vec<whippy_syntax_rules::enum_clike_unportable_variant::Site>,
    pub redundant_pub_crate: Vec<whippy_syntax_rules::redundant_pub_crate::Site>,
    pub manual_bits: Vec<whippy_syntax_rules::manual_bits::Site>,
    pub useless_nonzero: Vec<whippy_syntax_rules::useless_nonzero_new_unchecked::Site>,
    pub nonnull_box_conversions: Vec<whippy_syntax_rules::nonnull_unchecked_on_box_ptr::Site>,
    pub manual_finite: Vec<whippy_syntax_rules::manual_is_finite::Site>,
    pub manual_infinite: Vec<whippy_syntax_rules::manual_is_infinite::Site>,
    pub rotations: Vec<whippy_syntax_rules::manual_rotate::Site>,
    pub manual_isolate: Vec<whippy_syntax_rules::manual_isolate_lowest_one::Site>,
    pub remainders: Vec<whippy_resolved_rules::modulo_one::Remainder>,
    pub adjusted_comparisons: Vec<whippy_resolved_rules::int_plus_one::Comparison>,
    pub divisions: Vec<whippy_resolved_rules::integer_division::Division>,
    pub duration_subsecs: Vec<whippy_resolved_rules::duration_subsec::Site>,
    pub duration_units: Vec<whippy_resolved_rules::duration_suboptimal_units::Site>,
    pub time_subtractions: Vec<whippy_resolved_rules::unchecked_time_subtraction::Site>,
    pub duration_constructors: whippy_resolved_rules::duration_suboptimal_units::Constructors,
    pub const_is_empty: Vec<whippy_resolved_rules::const_is_empty::Site>,
    pub ip_constants: Vec<whippy_resolved_rules::ip_constant::Site>,
    pub manual_hash_ones: Vec<whippy_resolved_rules::manual_hash_one::Site>,
    pub thread_local_initializers: Vec<whippy_resolved_rules::missing_const_for_thread_local::Site>,
    pub const_functions: Vec<whippy_resolved_rules::missing_const_for_fn::Site>,
    pub drop_non_drops: Vec<whippy_resolved_rules::drop_non_drop::Site>,
    pub drop_bounds: Vec<whippy_resolved_rules::drop_bounds::Site>,
    pub dyn_drops: Vec<whippy_resolved_rules::dyn_drop::Site>,
    pub forget_non_drops: Vec<whippy_resolved_rules::forget_non_drop::Site>,
    pub question_mark_wrappings: Vec<whippy_syntax_rules::needless_question_mark::Wrapping>,
    pub branch_question_returns: Vec<whippy_syntax_rules::needless_return_with_question_mark::Site>,
    pub temporary_swaps: Vec<whippy_syntax_rules::swap_with_temporary::Site>,
    pub error_mappings: Vec<whippy_resolved_rules::map_err_ignore::Mapping>,
    pub division_assertions: Vec<whippy_resolved_rules::integer_division::Assertion>,
    pub debug_assertions: Vec<whippy_resolved_rules::debug_assert_with_mut_call::Site>,
    pub typed_assign_ops: Vec<whippy_syntax_rules::assign_op_pattern::TypedSite>,
    pub multiple_unsafe_ops: Vec<whippy_syntax_rules::multiple_unsafe_ops_per_block::Site>,
    pub mismatching_type_params: Vec<whippy_syntax_rules::mismatching_type_param_order::Site>,
    pub equal_operands: Vec<whippy_resolved_rules::eq_op::Operation>,
    pub float_literals: Vec<whippy_resolved_rules::float_literal::Inferred>,
    pub float_errors: Vec<(TextRange, whippy_evidence::Reason)>,
    pub float_comparisons: Vec<whippy_resolved_rules::float_equality_without_abs::Comparison>,
    pub manual_logs: Vec<whippy_resolved_rules::manual_ilog2::Site>,
    pub explicit_clones: Vec<whippy_resolved_rules::expl_impl_clone_on_copy::Implementation>,
    pub slice_bindings: Vec<whippy_resolved_rules::index_refutable_slice::Site>,
    pub strict_float_sites: Vec<whippy_resolved_rules::float_cmp::Site>,
    pub float_const_comparisons: Vec<whippy_resolved_rules::float_cmp_const::Comparison>,
    pub nan_comparisons: Vec<whippy_resolved_rules::invalid_nan_comparisons::Comparison>,
    pub arithmetic: Vec<whippy_arithmetic_rules::Operation>,
    pub float_arithmetic: Vec<whippy_arithmetic_rules::float_arithmetic::Operation>,
    pub template_casts: bool,
    pub template_fields: bool,
    pub template_arithmetic: bool,
    pub derives: Vec<TextRange>,
    pub iter_without_into_iter: Vec<whippy_resolved_rules::iter_without_into_iter::Site>,
    pub trait_impls: Vec<whippy_resolved_rules::trait_impl::Site>,
    test_scopes: Vec<TextRange>,
    pub explicit_writes: Vec<TextRange>,
    pub invocations: Vec<whippy_invocation_rules::Invocation>,
    /// Derive and attribute macros, which are never expanded.
    pub opaque: Vec<(TextRange, String)>,
    pub option_option: Vec<whippy_resolved_rules::option_option::Site>,
    pub public_underscore_fields: Vec<whippy_resolved_rules::pub_underscore_fields::Site>,
    pub ref_option_ref: Vec<whippy_resolved_rules::ref_option_ref::Site>,
    pub borrowed_box: Vec<whippy_resolved_rules::borrowed_box::Site>,
    pub box_collection: Vec<whippy_resolved_rules::box_collection::Site>,
    pub linkedlist: Vec<whippy_resolved_rules::linkedlist::Site>,
    pub vec_box: Vec<whippy_resolved_rules::vec_box::Site>,
    pub implicit_returns: Vec<whippy_resolved_rules::implicit_return::Site>,
    pub return_and_then: Vec<whippy_resolved_rules::return_and_then::Site>,
    pub rc_buffer: Vec<whippy_resolved_rules::rc_buffer::Site>,
    pub redundant_allocations: Vec<whippy_resolved_rules::redundant_allocation::Site>,
    pub interior_const_declarations:
        Vec<whippy_resolved_rules::declare_interior_mutable_const::Site>,
    pub interior_const_borrows: Vec<whippy_resolved_rules::borrow_interior_mutable_const::Site>,
    pub large_result_errors: Vec<whippy_resolved_rules::result_large_err::Site>,
    pub mutable_key_types: Vec<whippy_resolved_rules::mutable_key_type::Site>,
    pub unit_result_errors: Vec<whippy_resolved_rules::result_unit_err::Site>,
    pub c_void_returns: Vec<whippy_resolved_rules::c_void_returns::Site>,
    pub vector_sites: Vec<whippy_resolved_rules::vector::Site>,
    pub memory_sites: Vec<whippy_resolved_rules::memory_init::Site>,
    pub box_default: Vec<whippy_resolved_rules::box_default::Site>,
    pub references: Vec<whippy_resolved_rules::Reference>,
    /// `use a as b` pairs of this file.
    pub renames: Vec<(String, String)>,
    pub discards: Vec<whippy_resolved_rules::Discard>,
    pub unused_results: Vec<whippy_resolved_rules::unused_must_use::StatementValue>,
    pub clonings: Vec<whippy_resolved_rules::clone_on_copy::Cloning>,
    pub method_forwarding:
        Vec<whippy_resolved_rules::redundant_closure_for_method_calls::MethodForwarding>,
    pub forwarding: Vec<whippy_resolved_rules::redundant_closure::Forwarding>,
    pub borrows: Vec<whippy_resolved_rules::needless_borrow::Borrow>,
    pub volatile_records: Vec<whippy_resolved_rules::volatile_composites::Site>,
    pub iterator_filters: Vec<whippy_resolved_rules::iter_filter::Site>,
    pub integer_casts: Vec<whippy_resolved_rules::needless_type_cast::Site>,
    pub numeric_fallbacks: Vec<whippy_resolved_rules::default_numeric_fallback::NumericFallback>,
    pub delayed_clones: Vec<whippy_resolved_rules::iter_overeager_cloned::Delayed>,
    pub iterator_maps: Vec<whippy_resolved_rules::iterator_map_site::Site>,
    pub needless_for_each: Vec<whippy_resolved_rules::needless_for_each::Site>,
    pub map_or_predicates: Vec<whippy_resolved_rules::unnecessary_map_or::Site>,
    pub ascii_comparisons: Vec<whippy_resolved_rules::manual_ignore_case_cmp::Site>,
    pub ascii_ranges: Vec<whippy_resolved_rules::manual_is_ascii_check::Site>,
    pub string_sites: Vec<whippy_resolved_rules::string_sites::Site>,
    pub string_additions: Vec<whippy_resolved_rules::string_add::Site>,
    pub string_add_assignments: Vec<whippy_resolved_rules::string_sites::Site>,
    pub map_fallbacks: Vec<whippy_resolved_rules::map_unwrap_or::MapFallback>,
    pub macro_map_fallbacks: Vec<whippy_resolved_rules::map_unwrap_or::MacroFallback>,
    pub extractions: Vec<whippy_resolved_rules::extraction::Site>,
    pub expression_edits: std::collections::HashMap<(&'static str, TextRange), String>,
    pub none_edits: std::collections::HashMap<TextRange, String>,
    pub option_projections: std::collections::HashMap<
        TextRange,
        whippy_resolved_rules::option_as_ref_deref::Projection,
    >,
    pub expect_messages: Vec<whippy_resolved_rules::expect_fun_call::Site>,
    pub option_transforms: Vec<whippy_resolved_rules::option_transform::Site>,
    pub or_fun_calls: Vec<whippy_resolved_rules::or_fun_call::Site>,
    pub assigning_clones: Vec<whippy_resolved_rules::assigning_clones::Site>,
    pub owned_views: Vec<whippy_resolved_rules::option_transform::Site>,
    pub identity_conversions: Vec<whippy_resolved_rules::useless_conversion::Conversion>,
    pub duplicated_trait_bounds: Vec<whippy_resolved_rules::trait_duplication_in_bounds::Site>,
    pub file_options: Vec<whippy_resolved_rules::file_options::Site>,
    pub system_calls: Vec<whippy_resolved_rules::system_calls::Site>,
    pub unwrap_in_result_sites: Vec<whippy_resolved_rules::unwrap_in_result::Site>,
    pub assertions_on_result_states_sites:
        Vec<whippy_resolved_rules::assertions_on_result_states::Site>,
    pub try_err_sites: Vec<whippy_resolved_rules::try_err::Site>,
    pub single_call_sites: Vec<whippy_resolved_rules::single_call_fn::Site>,
    pub semicolon_sites: Vec<whippy_resolved_rules::unnecessary_semicolon::Site>,
    pub capacity_zero_sites: Vec<whippy_resolved_rules::with_capacity_zero::Site>,
    pub unused_peekable_sites: Vec<whippy_resolved_rules::unused_peekable::Site>,
    pub same_name_method_sites: Vec<whippy_resolved_rules::same_name_method::Site>,
    pub iter_on_single_items_sites: Vec<whippy_resolved_rules::iter_on_single_items::Site>,
    pub iter_on_empty_collections_sites:
        Vec<whippy_resolved_rules::iter_on_empty_collections::Site>,
    pub str_to_string_sites: Vec<whippy_resolved_rules::str_to_string::Site>,
    pub missing_trait_methods_sites: Vec<whippy_resolved_rules::missing_trait_methods::Site>,
    pub comparison_chain_sites: Vec<whippy_resolved_rules::comparison_chain::Site>,
    pub iter_with_drain_sites: Vec<whippy_resolved_rules::iter_with_drain::Site>,
    pub while_float_sites: Vec<whippy_resolved_rules::while_float::Site>,
    pub manual_instant_elapsed_sites: Vec<whippy_resolved_rules::manual_instant_elapsed::Site>,
    pub mem_forget_sites: Vec<whippy_resolved_rules::mem_forget::Site>,
    pub filter_map_next_sites: Vec<whippy_resolved_rules::filter_map_next::Site>,
    pub string_lit_chars_any_sites: Vec<whippy_resolved_rules::string_lit_chars_any::Site>,
    pub filetype_is_file_sites: Vec<whippy_resolved_rules::filetype_is_file::Site>,
    pub option_as_ref_cloned_sites: Vec<whippy_resolved_rules::option_as_ref_cloned::Site>,
    pub unused_result_ok_sites: Vec<whippy_resolved_rules::unused_result_ok::Site>,
    pub exhaustive_items_sites: Vec<whippy_resolved_rules::exhaustive_items::Site>,
    pub missing_inline_in_public_items_sites:
        Vec<whippy_resolved_rules::missing_inline_in_public_items::Site>,
    pub rc_mutex_sites: Vec<whippy_resolved_rules::rc_mutex::Site>,
    pub error_impl_error_sites: Vec<whippy_resolved_rules::error_impl_error::Site>,
    pub inefficient_to_string_sites: Vec<whippy_resolved_rules::inefficient_to_string::Site>,
    pub cmp_owned_sites: Vec<whippy_resolved_rules::cmp_owned::Site>,
    pub manual_swap_sites: Vec<whippy_syntax_rules::manual_swap::Site>,
    pub empty_drop_sites: Vec<whippy_resolved_rules::empty_drop::Site>,
    pub let_underscore_untyped_sites: Vec<whippy_resolved_rules::let_underscore_untyped::Site>,
    pub panic_in_result_fn_sites: Vec<whippy_resolved_rules::panic_in_result_fn::Site>,
    pub deref_methods: Vec<whippy_resolved_rules::explicit_deref_methods::Site>,
    pub create_dirs: Vec<whippy_resolved_rules::create_dir::Site>,
    pub file_extension_comparisons:
        Vec<whippy_resolved_rules::case_sensitive_file_extension_comparisons::Site>,
    pub option_if_let_else: Vec<whippy_resolved_rules::option_if_let_else::Site>,
    pub exits: Vec<whippy_resolved_rules::exit::Site>,
    pub by_value: Vec<whippy_resolved_rules::ByValue>,
    pub needless_mutable_vec_references: Vec<whippy_resolved_rules::NeedlessMutableVecReference>,
    pub stability_sites: Vec<whippy_resolved_rules::incompatible_msrv::Site>,
    pub equatable_lets: Vec<whippy_resolved_rules::equatable_if_let::Site>,
    pub pattern_type_mismatches: Vec<whippy_resolved_rules::pattern_type_mismatch::Site>,
    pub underscore_items: Vec<whippy_resolved_rules::used_underscore_items::Site>,
    pub inert_bindings: Vec<whippy_resolved_rules::no_effect_underscore_binding::Site>,
    pub record_rests: Vec<whippy_resolved_rules::unnecessary_rest_pattern::Site>,
    pub underscore_binding_uses: Vec<whippy_resolved_rules::used_underscore_binding::Site>,
    pub object_lifetimes: Vec<whippy_syntax_rules::needless_lifetimes::Object>,
    pub updates: Vec<whippy_resolved_rules::needless_update::Update>,
    pub unnecessary_struct_initializations:
        Vec<whippy_resolved_rules::unnecessary_struct_initialization::Site>,
    pub records: Vec<crate::record::Record>,
    pub unit_patterns: Vec<whippy_syntax_rules::unneeded_struct_pattern::BracedVariant>,
    pub reference_matches: Vec<whippy_syntax_rules::match_ref_pats::ReferenceMatch>,
    pub float_log: Vec<whippy_syntax_rules::float_log::Site>,
    pub float_mul_add: Vec<whippy_syntax_rules::float_mul_add::Site>,
    pub float_abs: Vec<whippy_syntax_rules::float_abs::Site>,
    pub redundant_type_annotations: Vec<whippy_syntax_rules::redundant_type_annotations::Site>,
    pub float_angles: Vec<whippy_syntax_rules::float_angle::Site>,
    pub square_addends: Vec<whippy_syntax_rules::float_powi::Site>,
    pub float_powers: Vec<whippy_syntax_rules::float_powf::Site>,
    pub imprecise_flops: Vec<whippy_syntax_rules::imprecise_flops::Site>,
    pub min_ident_chars: Vec<whippy_syntax_rules::min_ident_chars::Site>,
    pub snake_bindings: Vec<whippy_syntax_rules::non_snake_case::Binding>,
    pub single_bindings: Vec<whippy_syntax_rules::match_single_binding::SingleBinding>,
    pub destructuring_matches:
        Vec<whippy_syntax_rules::infallible_destructuring_match::Destructuring>,
    pub let_returns: Vec<whippy_syntax_rules::let_and_return::Site>,
    pub boolean_matches: Vec<whippy_syntax_rules::match_bool::BooleanMatch>,
    pub reversed_ranges: Vec<whippy_syntax_rules::reversed_empty_ranges::Range>,
    pub range_offsets: Vec<whippy_syntax_rules::range_offset::RangeOffset>,
    pub overlaps: Vec<whippy_syntax_rules::match_overlapping_arm::Intervals>,
    pub matches: Vec<whippy_resolved_rules::Matching>,
    pub operators: Vec<whippy_resolved_rules::operator_site::Site>,
    pub masks: Vec<whippy_resolved_rules::bit_mask::Comparison>,
    pub computing: Vec<whippy_resolved_rules::Computing>,
    pub indexing: Vec<whippy_resolved_rules::indexing_slicing::Access>,
    pub enumerations: Vec<whippy_resolved_rules::Enumeration>,
    pub declarations: Vec<crate::held_types::Declaration>,
    /// One-argument calls with the callee's last name.
    pub callings: Vec<(String, whippy_resolved_rules::Calling)>,
    /// What the observation mode asks about every method call.
    pub calls: Vec<whippy_evidence::Ask>,
    pub dormant_tuple_items: whippy_syntax_rules::dormant_tuple_items::Sites,
    pub regex_sites: Vec<whippy_syntax_rules::regex_pattern::Site>,
    pub dangling_sites: Vec<whippy_syntax_rules::manual_dangling_ptr::Site>,
    pub unreferenced: Vec<(TextRange, String)>,
    pub unused_locals: Vec<TextRange>,
    pub parameters: Vec<whippy_syntax_rules::unused_variables::Parameter>,
    pub imports: Vec<whippy_syntax_rules::unused_imports::Import>,
    pub wildcard_imports: whippy_syntax_rules::wildcard_imports::Imports,
    pub slice_accessors: Vec<TextRange>,
    pub boolean_parameters: Vec<whippy_syntax_rules::fn_params_excessive_bools::BooleanParameters>,
    pub signatures: Vec<whippy_syntax_rules::too_many_arguments::Signature>,
    pub complexity: crate::complexity::Metrics,
    pub marked_items: Vec<whippy_syntax_rules::four_forward_slashes::MarkedItem>,
    pub trailing_arrays: Vec<whippy_syntax_rules::trailing_empty_array::ArrayLength>,
    pub format_literals: Vec<crate::format_literals::FormatLiterals>,
    pub character_casts: Vec<whippy_syntax_rules::char_lit_as_u8::Cast>,
    pub raw_hashes: Vec<whippy_syntax_rules::needless_raw_string_hashes::Hashes>,
    pub doc_contracts: crate::doc_sections::Contracts,
    pub struct_field_affixes:
        std::collections::HashMap<TextRange, whippy_syntax_rules::struct_field_names::CommonAffix>,
    pub candidates: Vec<whippy_candidate::Candidate>,
    pub derivable_defaults: Vec<whippy_syntax_rules::derivable_impls::Site>,
    pub special_module_names: Vec<(
        whippy_candidate::Candidate,
        whippy_attributes::Attributes<()>,
    )>,
    pub operator_references: Vec<whippy_syntax_rules::op_ref::TypedSite>,
    /// Additional diagnostic evidence keyed by the index of the corresponding written candidate.
    pub(crate) candidate_details: std::collections::BTreeMap<usize, CandidateDetail>,
    pub result_wrappers: Vec<whippy_syntax_rules::unnecessary_wraps::CheckedResult>,
    pub method_sites: crate::trait_methods::Sites,
    pub attribute_candidates: Vec<whippy_candidate::Candidate>,
    pub requests: Vec<whippy_method_rules::Request>,
    pub typed_else: Vec<whippy_syntax_rules::redundant_else::Typed>,
    pub diverging_sub_expressions: Vec<whippy_syntax_rules::diverging_sub_expression::Site>,
    pub if_let_mutex: Vec<whippy_resolved_rules::if_let_mutex::Site>,
    pub let_underscore_lock: Vec<whippy_resolved_rules::let_underscore_lock::Site>,
    pub await_holding_lock: Vec<whippy_resolved_rules::await_holding_lock::Site>,
    pub await_holding_refcell_ref: Vec<whippy_resolved_rules::await_holding_refcell_ref::Site>,
    pub arc_with_non_send_sync: Vec<whippy_resolved_rules::arc_with_non_send_sync::Site>,
    pub readonly_write_lock: Vec<whippy_resolved_rules::readonly_write_lock::Site>,
    pub mut_mutex_lock: Vec<whippy_resolved_rules::mut_mutex_lock::Site>,
    pub mutex_atomic: Vec<whippy_resolved_rules::mutex_atomic::Site>,
    pub iterator_steps: Vec<whippy_resolved_rules::iterator_steps::Site>,
    pub scopes: Vec<(TextRange, Scope)>,
    pub source_range: TextRange,
    pub written_conditions: Vec<(TextRange, whippy_candidate::Candidate)>,
    pub legacy_rustfmt: Vec<(TextRange, whippy_syntax_rules::deprecated_cfg_attr::Site)>,
    pub item_attributes: Vec<whippy_syntax_rules::attribute_facts::Item>,
    lines: LineIndex,
}

pub struct Snapshot {
    pub tree: ra_ap_syntax::GreenNode,
    pub source: String,
    pub facts: String,
}

fn snapshot(parsed: &Parsed<'_>) -> Snapshot {
    let attributes = parsed
        .file
        .syntax()
        .descendants()
        .filter_map(ast::Attr::cast)
        .map(|attr| {
            let range = attr.syntax().text_range();
            let identifiers = attr
                .syntax()
                .descendants()
                .find_map(ast::TokenTree::cast)
                .into_iter()
                .flat_map(|tree| tree.syntax().descendants_with_tokens())
                .filter_map(ra_ap_syntax::NodeOrToken::into_token)
                .filter(|token| token.kind() == SyntaxKind::IDENT)
                .map(|token| token.text().to_owned())
                .collect::<Vec<_>>();
            serde_json::json!({"path":attr.simple_name().as_deref(), "identifiers":identifiers,
                "start":u32::from(range.start()), "end":u32::from(range.end())})
        })
        .collect::<Vec<_>>();
    Snapshot {
        tree: parsed.file.syntax().green().to_owned(),
        source: parsed.text.to_owned(),
        facts: serde_json::json!({"attributes":attributes}).to_string(),
    }
}

impl File {
    fn extract_inner(parsed: &Parsed<'_>, include_snapshot: bool) -> Self {
        let chains = parsed.key.edition.at_least_2024();
        let mut booleans = Vec::new();
        let mut nesting_sites = Vec::new();
        let mut field_sites = Vec::new();
        let mut await_sites = Vec::new();
        let mut unit_calls = crate::unit_calls::Sites::default();
        let mut constructor_scope = crate::unit_constructors::Scope::default();
        let mut literal_results = whippy_resolved_rules::unit_arg::LiteralResults::default();
        let mut matching = crate::matching::Sites::default();
        let mut eager_edits = Vec::new();
        let mut doc_lazy_continuations = Vec::new();
        let mut pointers = Vec::new();
        let mut pointer_offset_edits = Vec::new();
        let mut unit_default_edits = std::collections::HashMap::new();
        let mut reference_cast_edits = Vec::new();
        let mut printed_pointers = Vec::new();
        let mut strlen_on_c_strings = Vec::new();
        let mut counters = Vec::new();
        let mut explicit_iter_loops = Vec::new();
        let mut cast_descriptions = std::collections::HashMap::new();
        let mut cast_edits = Vec::new();
        let mut abs_casts = Vec::new();
        let mut lossless_casts = Vec::new();
        let mut function_casts = Vec::new();
        let mut function_item_casts = Vec::new();
        let mut tuple_array_conversions = Vec::new();
        let mut cast_scopes = whippy_resolved_rules::cast_input::Scopes::default();
        let mut mismatched_bit_widths = Vec::new();
        let mut non_zero_suggestions = Vec::new();
        let mut unnecessary_fallible_conversions = Vec::new();
        let mut needless_nonzero_get = Vec::new();
        let mut legacy_numeric = whippy_syntax_rules::legacy_numeric_constants::Sites::default();
        let mut enum_discriminants = Vec::new();
        let mut redundant_pub_crate = Vec::new();
        let mut manual_bits = Vec::new();
        let mut useless_nonzero = Vec::new();
        let mut nonnull_box_conversions = Vec::new();
        let mut manual_finite = Vec::new();
        let mut manual_infinite = Vec::new();
        let mut rotations = Vec::new();
        let mut manual_isolate = Vec::new();
        let mut remainders = Vec::new();
        let mut adjusted_comparisons = Vec::new();
        let mut divisions = Vec::new();
        let mut duration_subsecs = Vec::new();
        let mut duration_units = Vec::new();
        let mut time_subtractions = Vec::new();
        let mut const_is_empty = Vec::new();
        let mut ip_constants = Vec::new();
        let mut manual_hash_ones = Vec::new();
        let mut thread_local_initializers = Vec::new();
        let mut const_functions = Vec::new();
        let mut drop_non_drops = Vec::new();
        let mut drop_bounds = Vec::new();
        let mut dyn_drops = Vec::new();
        let mut forget_non_drops = Vec::new();
        let mut question_mark_wrappings = Vec::new();
        let mut branch_question_returns = Vec::new();
        let mut temporary_swaps = Vec::new();
        let mut error_mappings = Vec::new();
        let mut division_assertions = Vec::new();
        let mut debug_assertions = Vec::new();
        let mut typed_assign_ops = Vec::new();
        let mut multiple_unsafe_ops = Vec::new();
        let mut mismatching_type_params = Vec::new();
        let mut inherent_blocks = whippy_syntax_rules::multiple_inherent_impl::Blocks::default();
        let mut collection_checks = Vec::new();
        let mut collection_is_never_read = Vec::new();
        let mut macro_ranges = whippy_syntax_rules::manual_range_patterns::MacroPatterns::default();
        let mut macro_paren_sites = Vec::new();
        let mut implied_bounds = Vec::new();
        let mut nonnull_macros = Vec::new();
        let mut boxed_returns = Vec::new();
        let mut reference_bindings = Vec::new();
        let mut large_arguments = Vec::new();
        let mut wild_errors = Vec::new();
        let mut path_pushes = Vec::new();
        let mut fallible_conversions = Vec::new();
        let mut possible_infinite_consumers = Vec::new();
        let mut pointer_alignments = Vec::new();
        let mut non_iterator_returns = Vec::new();
        let mut self_returns = Vec::new();
        let mut byte_counts = Vec::new();
        let mut format_collections = Vec::new();
        let mut option_mappers = Vec::new();
        let mut joined_strings = Vec::new();
        let mut rooted_pushes = Vec::new();
        let mut direct_file_reads = Vec::new();
        let mut raw_constructors = Vec::new();
        let mut option_parameter_maps = Vec::new();
        let mut any_coercions = Vec::new();
        let mut mixed_accesses = Vec::new();
        let mut guard_scalars = Vec::new();
        let mut empty_referents = Vec::new();
        let mut get_unwrap = Vec::new();
        let mut ref_option = Vec::new();
        let mut std_reexport = Vec::new();
        let mut print_dbg = Vec::new();
        let mut boxed_clones = Vec::new();
        let mut format_clones = Vec::new();
        let mut implicit_hashers = Vec::new();
        let mut debug_fields = Vec::new();
        let mut guard_lifetimes = Vec::new();
        let mut transmute_layouts = Vec::new();
        let mut macro_decimals = Vec::new();
        let mut str_clone_into = Vec::new();
        let mut async_debug_mut = Vec::new();
        let mut forwarded = Vec::new();
        let mut collect_push = Vec::new();
        let mut borrowed_temporary = Vec::new();
        let mut conditional_assignments = Vec::new();
        let mut bounded_range_indexes = Vec::new();
        let mut equal_operands = Vec::new();
        let mut equal_assertions = whippy_resolved_rules::eq_op::Assertions::default();
        let mut float_literals = Vec::new();
        let mut float_errors = Vec::new();
        let mut float_comparisons = Vec::new();
        let mut manual_logs = Vec::new();
        let mut explicit_clones = Vec::new();
        let mut slice_bindings = Vec::new();
        let mut strict_float_sites = Vec::new();
        let mut float_const_comparisons = Vec::new();
        let mut nan_comparisons = Vec::new();
        let mut operations = Vec::new();
        let mut float_arithmetic = Vec::new();
        let mut calls = Vec::new();
        let mut regex_sites = Vec::new();
        let mut dangling_sites = Vec::new();
        let mut template_casts = false;
        let mut template_fields = false;
        let mut template_arithmetic = false;
        let mut explicit_writes = Vec::new();
        let mut invocations = Vec::new();
        let mut opaque = Vec::new();
        let mut option_option = Vec::new();
        let mut public_underscore_fields = Vec::new();
        let mut ref_option_ref = Vec::new();
        let mut borrowed_box = Vec::new();
        let mut box_collection = Vec::new();
        let mut linkedlist = Vec::new();
        let mut vec_box = Vec::new();
        let mut implicit_returns = Vec::new();
        let mut return_and_then = Vec::new();
        let mut rc_buffer = Vec::new();
        let mut redundant_allocations = Vec::new();
        let mut interior_const_declarations = Vec::new();
        let mut interior_const_borrows = Vec::new();
        let mut large_result_errors = Vec::new();
        let mut mutable_key_types = Vec::new();
        let mut unit_result_errors = Vec::new();
        let mut c_void_returns = Vec::new();
        let mut vector_sites = Vec::new();
        let mut memory_sites = Vec::new();
        let mut box_default = Vec::new();
        let mut references = Vec::new();
        let mut renames = Vec::new();
        let mut discards = Vec::new();
        let mut unused_results = Vec::new();
        let mut clonings = Vec::new();
        let mut method_forwarding = Vec::new();
        let mut forwarding = Vec::new();
        let mut borrows = Vec::new();
        let mut volatile_records = Vec::new();
        let mut iterator_filters = Vec::new();
        let mut integer_casts = Vec::new();
        let mut numeric_fallbacks = Vec::new();
        let mut delayed_clones = Vec::new();
        let mut iterator_maps = Vec::new();
        let mut needless_for_each = Vec::new();
        let mut map_or_predicates = Vec::new();
        let mut ascii_comparisons = Vec::new();
        let mut ascii_ranges = Vec::new();
        let mut string_sites = Vec::new();
        let mut string_additions = Vec::new();
        let mut string_add_assignments = Vec::new();
        let mut map_fallbacks = Vec::new();
        let mut macro_map_fallbacks = Vec::new();
        let mut extractions = Vec::new();
        let mut fallback_edits = Vec::new();
        let mut expression_edits = std::collections::HashMap::new();
        let mut none_edits = std::collections::HashMap::new();
        let mut option_projections = std::collections::HashMap::new();
        let mut expect_messages = Vec::new();
        let mut option_transforms = Vec::new();
        let mut or_fun_calls = Vec::new();
        let mut assigning_clones = Vec::new();
        let mut owned_views = Vec::new();
        let mut redundant_clones = Vec::new();
        let mut identity_conversions = Vec::new();
        let mut duplicated_trait_bounds = Vec::new();
        let mut file_options = Vec::new();
        let mut system_calls = Vec::new();
        let mut unwrap_in_result_sites = Vec::new();
        let mut assertions_on_result_states_sites = Vec::new();
        let mut try_err_sites = Vec::new();
        let mut single_call_sites = Vec::new();
        let mut semicolon_sites = Vec::new();
        let stmt_expr_attributes = parsed
            .file
            .syntax()
            .children()
            .filter_map(ast::Attr::cast)
            .any(|attr| {
                attr.simple_name().as_deref() == Some("feature")
                    && attr
                        .syntax()
                        .descendants_with_tokens()
                        .filter_map(|it| it.into_token())
                        .any(|token| {
                            token.kind() == ra_ap_syntax::SyntaxKind::IDENT
                                && token.text() == "stmt_expr_attributes"
                        })
            });
        let mut capacity_zero_sites = Vec::new();
        let mut unused_peekable_sites = Vec::new();
        let mut same_name_method_sites = Vec::new();
        let mut iter_on_single_items_sites = Vec::new();
        let mut iter_on_empty_collections_sites = Vec::new();
        let mut str_to_string_sites = Vec::new();
        let mut missing_trait_methods_sites = Vec::new();
        let mut comparison_chain_sites = Vec::new();
        let mut iter_with_drain_sites = Vec::new();
        let mut while_float_sites = Vec::new();
        let mut manual_instant_elapsed_sites = Vec::new();
        let mut mem_forget_sites = Vec::new();
        let mut filter_map_next_sites = Vec::new();
        let mut string_lit_chars_any_sites = Vec::new();
        let mut filetype_is_file_sites = Vec::new();
        let mut option_as_ref_cloned_sites = Vec::new();
        let mut unused_result_ok_sites = Vec::new();
        let mut exhaustive_items_sites = Vec::new();
        let mut missing_inline_in_public_items_sites = Vec::new();
        let mut rc_mutex_sites = Vec::new();
        let mut error_impl_error_sites = Vec::new();
        let mut inefficient_to_string_sites = Vec::new();
        let mut cmp_owned_sites = Vec::new();
        let mut manual_swap_sites = Vec::new();
        let mut empty_drop_sites = Vec::new();
        let mut let_underscore_untyped_sites = Vec::new();
        let mut panic_in_result_fn_sites = Vec::new();
        let mut deref_methods = Vec::new();
        let mut create_dirs = Vec::new();
        let mut file_extension_comparisons = Vec::new();
        let mut option_if_let_else = Vec::new();
        let mut exits = Vec::new();
        let mut by_value = Vec::new();
        let mut needless_mutable_vec_references = Vec::new();
        let mut stability_sites = Vec::new();
        let written_msrv = parsed.text.contains("msrv");
        let mut equatable_lets = Vec::new();
        let mut pattern_type_mismatches = Vec::new();
        let mut underscore_items = Vec::new();
        let mut inert_bindings = Vec::new();
        let mut record_rests = Vec::new();
        let mut underscore_binding_uses = Vec::new();
        let mut object_lifetimes = Vec::new();
        let mut updates = Vec::new();
        let mut unnecessary_struct_initializations = Vec::new();
        let mut records = Vec::new();
        let mut matches = Vec::new();
        let mut unit_patterns = Vec::new();
        let mut reference_matches = Vec::new();
        let mut float_log = Vec::new();
        let mut float_mul_add = Vec::new();
        let mut float_abs = Vec::new();
        let mut redundant_type_annotations = Vec::new();
        let mut float_angles = Vec::new();
        let mut square_addends = Vec::new();
        let mut float_powers = Vec::new();
        let mut imprecise_flops = Vec::new();
        let mut min_ident_chars = Vec::new();
        let mut snake_bindings = Vec::new();
        let mut single_bindings = Vec::new();
        let mut destructuring_matches = Vec::new();
        let mut let_returns = Vec::new();
        let mut boolean_matches = Vec::new();
        let mut reversed_ranges = Vec::new();
        let mut range_offsets = Vec::new();
        let mut overlaps = Vec::new();
        let mut operators = Vec::new();
        let mut masks = Vec::new();
        let mut computing = Vec::new();
        let mut indexing = Vec::new();
        let mut enumerations = Vec::new();
        let mut declarations = Vec::new();
        let mut callings = Vec::new();
        let mut imports = whippy_syntax_rules::unused_imports::Imports::default();
        let mut wildcard_imports = whippy_syntax_rules::wildcard_imports::Imports::default();
        let mut single_component_imports =
            whippy_syntax_rules::single_component_path_imports::Imports::default();
        let mut requests = Vec::new();
        let mut typed_else = Vec::new();
        let mut diverging_sub_expressions = Vec::new();
        let mut if_let_mutex = Vec::new();
        let mut let_underscore_lock = Vec::new();
        let mut await_holding_lock = Vec::new();
        let mut await_holding_refcell_ref = Vec::new();
        let mut arc_with_non_send_sync = Vec::new();
        let mut readonly_write_lock = Vec::new();
        let mut mut_mutex_lock = Vec::new();
        let mut mutex_atomic = Vec::new();
        let mut iterator_steps = Vec::new();
        let mut unused_locals = Vec::new();
        let mut unused_local_functions =
            whippy_syntax_rules::unused_variables::LocalFunctions::default();
        let mut parameters = Vec::new();
        let mut trait_methods = crate::trait_methods::Checks::default();
        let mut async_functions = Vec::new();
        let mut functions = whippy_syntax_rules::dead_code::Functions::default();
        let mut dormant_items = whippy_syntax_rules::dormant_tuple_items::WrittenItems::default();
        let mut slice_accessors = Vec::new();
        let mut boolean_parameters = Vec::new();
        let mut signatures = Vec::new();
        let mut complexity = crate::complexity::Metrics::default();
        let mut marked_items = Vec::new();
        let mut trailing_arrays = Vec::new();
        let mut format_literals = Vec::new();
        let mut character_casts = Vec::new();
        let mut raw_hashes = Vec::new();
        let mut doc_contracts = crate::doc_sections::Contracts::default();
        let mut candidates = Vec::new();
        let mut derivable_defaults = Vec::new();
        let mut wrapped_bool_guards = Vec::new();
        let mut special_module_names = Vec::new();
        let mut operator_references = Vec::new();
        let mut binding_findings = Vec::new();
        let mut candidate_details = std::collections::BTreeMap::new();
        if !parsed.text.is_ascii() {
            let mut identifiers =
                whippy_syntax_rules::disallowed_script_idents::Identifiers::default();
            for token in parsed
                .file
                .syntax()
                .descendants_with_tokens()
                .filter_map(|part| part.into_token())
                .filter(|token| token.kind() == ra_ap_syntax::SyntaxKind::IDENT)
            {
                if let Some((candidate, message)) = identifiers.observe(&token) {
                    candidate_details
                        .insert(candidates.len(), CandidateDetail::PrimaryMessage(message));
                    candidates.push(candidate);
                }
            }
        }
        let mut bindings = whippy_syntax_rules::shadow_binding::Bindings::default();
        let mut struct_field_affixes = std::collections::HashMap::new();
        let mut control_flow = crate::control_flow::Sites::default();
        let mut maybe_flow = crate::maybe_flow::Sites::default();
        let mut flow_checks = crate::flow_checks::Sites::default();
        let mut mutable_bindings = whippy_syntax_rules::unused_mut::Sites::default();
        let mut naming = crate::naming::Naming::default();
        let discarded_constructors =
            whippy_syntax_rules::discarded_expression::Constructors::default();
        let mut ownership = Vec::new();
        let wrappers = whippy_invocation_rules::FormatWrappers::default();
        let type_names = whippy_resolved_rules::type_names::TypeNames::collect(&parsed.file);
        let derive_manual_equality =
            whippy_syntax_rules::derive_partial_eq_without_eq::ManualEquality::collect(
                parsed.file.syntax(),
            );
        let mut attribute_candidates = Vec::new();
        let mut derives = Vec::new();
        let mut iter_without_into_iter = Vec::new();
        let mut trait_impls = Vec::new();
        let mut placeholder_names = whippy_syntax_rules::disallowed_names::Names::default();
        let mut test_scopes: Vec<TextRange> = Vec::new();
        let mut scopes = Vec::new();
        let mut written_conditions = Vec::new();
        let mut legacy_rustfmt = Vec::new();
        let mut item_attributes = Vec::new();
        let mut attribute_owners = std::collections::HashSet::new();
        let mut predicates = Vec::new();
        let mut last = None;
        for attr in
            parsed
                .file
                .syntax()
                .descendants()
                .inspect(|node| {
                    if let Some(site) = whippy_resolved_rules::c_void_returns::Site::lower(node) {
                        c_void_returns.push(site);
                    }
                    if ast::MacroCall::can_cast(node.kind()) || ast::MacroRules::can_cast(node.kind()) {
                        macro_paren_sites.extend(whippy_syntax_rules::double_parens::macro_sites(node));
                    }
                    if let Some(call) = ast::MacroCall::cast(node.clone()) {
                        extractions.extend(whippy_resolved_rules::option_env_forward::lower(&call));
                    }
                    extractions.extend(whippy_resolved_rules::panicking_unwrap::lower_macro(node));
                    unit_calls.observe(node, &mut literal_results, &mut constructor_scope);
                    trait_methods.observe(node);
                    if ast::IfExpr::can_cast(node.kind())
                        && let Some(site) = whippy_resolved_rules::if_let_mutex::Site::lower(node, parsed.key.edition)
                    {
                        if_let_mutex.push(site);
                    }
                    if ast::IfExpr::can_cast(node.kind()) {
                        option_transforms.extend(
                            whippy_resolved_rules::if_then_some_else_none::lower(node),
                        );
                    }
                    if ast::Static::can_cast(node.kind())
                        && let Some(site) = whippy_resolved_rules::mutex_atomic::Site::static_item(node)
                    {
                        mutex_atomic.push(site);
                    }
                    if ast::LetStmt::can_cast(node.kind()) {
                        let_underscore_untyped_sites.extend(whippy_resolved_rules::let_underscore_untyped::Site::lower(node));
                        if let Some(site) = whippy_resolved_rules::let_underscore_lock::Site::lower(node) {
                            let_underscore_lock.push(site);
                        }
                        if let Some(site) = whippy_resolved_rules::mutex_atomic::Site::local(node) {
                            mutex_atomic.push(site);
                        }
                        if let Some(site) = whippy_resolved_rules::await_holding_lock::Site::lower(node) {
                            await_holding_lock.push(site);
                        }
                        if let Some(site) = whippy_resolved_rules::await_holding_refcell_ref::Site::lower(node) {
                            await_holding_refcell_ref.push(site);
                        }
                    }
                    if (ast::BinExpr::can_cast(node.kind()) || ast::MacroExpr::can_cast(node.kind()))
                        && let Some(site) = whippy_syntax_rules::diverging_sub_expression::Site::lower(node)
                    {
                        diverging_sub_expressions.push(site);
                    }
                    if ast::BinExpr::can_cast(node.kind()) {
                        if let Some(site) =
                            whippy_resolved_rules::assigning_clones::Site::lower(node)
                        {
                            assigning_clones.push(site);
                        }
                        option_transforms.extend(
                            whippy_resolved_rules::manual_is_variant_and::comparison(node),
                        );
                    }
                    if ast::BinExpr::can_cast(node.kind()) || ast::MethodCallExpr::can_cast(node.kind()) {
                        manual_logs.extend(whippy_resolved_rules::manual_ilog2::Site::lower(node));
                        needless_nonzero_get.extend(
                            whippy_resolved_rules::needless_nonzero_get::Site::lower(node).filter(|site| whippy_syntax_rules::msrv::supports_at(node, site.minimum())),
                        );
                    }
                    if ast::MatchExpr::can_cast(node.kind()) || ast::IfExpr::can_cast(node.kind()) {
                        option_transforms.extend(whippy_resolved_rules::manual_option_as_slice::lower(node));
                    }
                    if ast::MethodCallExpr::can_cast(node.kind())
                        || ast::CallExpr::can_cast(node.kind())
                    {
                        regex_sites.extend(whippy_syntax_rules::regex_pattern::Site::lower(node));
                        if let Some(site) = whippy_resolved_rules::arc_with_non_send_sync::Site::lower(node) {
                            arc_with_non_send_sync.push(site);
                        }
                        if let Some(site) = whippy_resolved_rules::readonly_write_lock::Site::lower(node) {
                            readonly_write_lock.push(site);
                        }
                        if let Some(site) = whippy_resolved_rules::mut_mutex_lock::Site::lower(node) {
                            mut_mutex_lock.push(site);
                        }
                        unnecessary_fallible_conversions.extend(
                            whippy_resolved_rules::unnecessary_fallible_conversions::Site::lower(node),
                        );
                        calls.extend(whippy_call_site::CallSite::lower(node).map(|_call| {
                            let range = node.text_range();
                            whippy_evidence::Ask {
                                span: whippy_evidence::Span {
                                    start: range.start().into(),
                                    end: range.end().into(),
                                },
                                want: whippy_evidence::Want::Definition,
                            }
                        }));
                        requests.extend(whippy_method_rules::Request::lower(node));
                        explicit_writes.extend(whippy_invocation_rules::explicit_write::lower(node));
                        crate::option_transforms::collect(node, &mut option_transforms, &mut option_projections);
                        if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
                            if let Some(name) = call.name_ref() {
                                match name.text() {
                                    "next" => filter_map_next_sites.extend(whippy_resolved_rules::filter_map_next::Site::lower(&call)),
                                    "any" => string_lit_chars_any_sites.extend(whippy_resolved_rules::string_lit_chars_any::Site::lower(&call)),
                                    "to_string" => inefficient_to_string_sites.extend(whippy_resolved_rules::inefficient_to_string::Site::lower(&call)),
                                    "is_file" => filetype_is_file_sites.extend(whippy_resolved_rules::filetype_is_file::Site::lower(&call)),
                                    "cloned" => option_as_ref_cloned_sites.extend(whippy_resolved_rules::option_as_ref_cloned::Site::lower(&call)),
                                    "ok" => unused_result_ok_sites.extend(whippy_resolved_rules::unused_result_ok::Site::lower(&call)),
                                    _ => {},
                                }
                            }
                            if let Some(mut site) = whippy_resolved_rules::return_and_then::Site::lower(node) {
                                if let Some(edit) = site.take_break_replacement() {
                                    fallback_edits.push(((whippy_resolved_rules::return_and_then::LINT.name, site.range), edit));
                                }
                                return_and_then.push(site);
                            }
                            if let Some(site) =
                                whippy_resolved_rules::or_fun_call::Site::lower(&call)
                            {
                                if let Some(edit) = whippy_resolved_rules::or_fun_call::nested_edit(&call) {
                                    fallback_edits.push(((whippy_resolved_rules::or_fun_call::LINT.name,site.range),edit));
                                }
                                or_fun_calls.push(site);
                            }
                            expect_messages.extend(whippy_resolved_rules::expect_fun_call::lower(&call));
                            extractions.extend(whippy_resolved_rules::unnecessary_literal_unwrap::lower(&call));
                            extractions.extend(whippy_resolved_rules::panicking_unwrap::lower(&call));
                            extractions.extend(whippy_resolved_rules::option_env_unwrap::lower(&call));
                            extractions.extend(whippy_resolved_rules::ok_expect::lower(&call));
                            extractions.extend(whippy_resolved_rules::err_expect::lower(&call));
                            extractions.extend(whippy_resolved_rules::unwrap_or_default::lower(&call));
                            extractions.extend(whippy_resolved_rules::clear_with_drain::lower(&call));
                        }
                    }
                    owned_views.extend(whippy_resolved_rules::cmp_owned::lower(node));
                    if ast::BinExpr::can_cast(node.kind()) { cmp_owned_sites.extend(whippy_resolved_rules::cmp_owned::Site::lower(node)); }
                    if let Some(site) = whippy_resolved_rules::useless_asref::lower(node) {
                        owned_views.push(site);
                    }
                    if let Some(site) = whippy_resolved_rules::needless_option_as_deref::lower(node) {
                        owned_views.push(site);
                    }
                    if let Some(site) = whippy_resolved_rules::needless_option_take::lower(node) {
                        owned_views.push(site);
                    }
                    if let Some(site) = whippy_resolved_rules::unnecessary_owned_empty_strings::lower(node) {
                        owned_views.push(site);
                    }
                    if let Some((site, replacement)) = whippy_resolved_rules::partialeq_to_none::lower(node) {
                        if let Some(edit) = replacement {
                            none_edits.insert(site.range, edit);
                        }
                        owned_views.push(site);
                    }
                })
                .inspect(|node| {
                    use whippy_syntax_rules::{
                        unsafe_code, as_conversions, too_many_arguments::Signature,
                    };
                    candidates.extend(whippy_syntax_rules::crate_in_macro_def::check(node));
                    redundant_pub_crate.extend(
                        whippy_syntax_rules::redundant_pub_crate::Site::lower(node),
                    );
                    candidates.extend(whippy_syntax_rules::manual_c_str_literals::check(
                        node,
                        parsed.key.edition.at_least_2021(),
                    ));
                    candidates.extend(whippy_syntax_rules::macro_metavars_in_unsafe::check(
                        node,
                        parsed.file.syntax(),
                    ));
                    candidates.extend(whippy_syntax_rules::nonstandard_macro_braces::check(node));
                    candidates.extend(whippy_syntax_rules::double_negations::check(node));
                    candidates.extend(whippy_syntax_rules::default_union_representation::check(node));
                    if let Some((candidate, replacement)) = whippy_syntax_rules::suspicious_xor_used_as_pow::check(node) {
                        let edit = whippy_resolved_rules::SourceEdit { range: candidate.range, replacement };
                        candidate_details.insert(candidates.len(), CandidateDetail::MaybeIncorrectEdits(vec![edit]));
                        candidates.push(candidate);
                    }
                    if let Some(call) = ast::MethodCallExpr::cast(node.clone())
                        && let Some((candidate, replacement)) = whippy_syntax_rules::unused_rounding::check(&call) {
                        let edit = whippy_resolved_rules::SourceEdit { range: candidate.range, replacement };
                        candidate_details.insert(candidates.len(), CandidateDetail::MachineEditsWithRange(vec![edit]));
                        candidates.push(candidate);
                    }
                    if let Some((candidate, replacement)) = whippy_syntax_rules::string_lit_as_bytes::check(node) {
                        let edit = whippy_resolved_rules::SourceEdit { range: candidate.range, replacement };
                        candidate_details.insert(candidates.len(), CandidateDetail::MachineEditsWithRange(vec![edit]));
                        candidates.push(candidate);
                    }
                    if ast::Fn::can_cast(node.kind()) {
                        for (candidate, range, replacement) in whippy_syntax_rules::impl_trait_in_params::check(node) {
                            let edit = whippy_resolved_rules::SourceEdit { range, replacement };
                            candidate_details.insert(candidates.len(), CandidateDetail::PlaceholderEdit(edit));
                            candidates.push(candidate);
                        }
                    }
                    if ast::Struct::can_cast(node.kind()) || ast::Enum::can_cast(node.kind()) {
                        candidates.extend(whippy_syntax_rules::partial_pub_fields::check(node));
                        exhaustive_items_sites.extend(whippy_resolved_rules::exhaustive_items::Site::lower(node));
                    }
                    if ast::Fn::can_cast(node.kind()) {
                        missing_inline_in_public_items_sites.extend(whippy_resolved_rules::missing_inline_in_public_items::Site::lower(node));
                    }
                    if ast::PathType::can_cast(node.kind()) {
                        rc_mutex_sites.extend(whippy_resolved_rules::rc_mutex::Site::lower(node));
                    }
                    if ast::Adt::can_cast(node.kind()) || ast::TypeAlias::can_cast(node.kind()) {
                        error_impl_error_sites.extend(whippy_resolved_rules::error_impl_error::Site::lower(node));
                    }
                    if ast::Impl::can_cast(node.kind()) {
                        empty_drop_sites.extend(whippy_resolved_rules::empty_drop::Site::lower(node));
                    }
                    candidates.extend(whippy_syntax_rules::ref_patterns::check(node));
                    candidates.extend(whippy_syntax_rules::question_mark_used::check(node));
                    candidates.extend(whippy_syntax_rules::missing_abi::check(node));
                    if let Some(site) = whippy_syntax_rules::special_module_name::lower(node) {
                        let attrs = whippy_attributes::Attributes::lower(
                            site.attributes.into_iter(),
                            |meta| (meta.simple_name().as_deref() == Some("path")).then_some(()),
                        );
                        special_module_names.push((site.candidate, attrs));
                    }
                    candidates.extend(
                        whippy_syntax_rules::deprecated_where_clause_location::check(node),
                    );
                    candidates.extend(whippy_syntax_rules::unused_parens::check(node));
                    candidates.extend(whippy_syntax_rules::unused_braces::check(node));
                    candidates.extend(whippy_syntax_rules::blocks_in_conditions::check(node));
                    if !chains {
                        candidates.extend(whippy_syntax_rules::block_scrutinee::check(node));
                    }
                    candidates.extend(whippy_syntax_rules::needless_ifs::check(node));
                    candidates.extend(whippy_syntax_rules::unused_unit::check(node));
                    candidates.extend(whippy_syntax_rules::redundant_guards::check(node));
                    candidates.extend(whippy_syntax_rules::needless_bool_assign::check(node));

                    candidates.extend(whippy_syntax_rules::unused_labels::check(node));
                    candidates.extend(whippy_syntax_rules::unused_doc_comments::check(node));
                    candidates.extend(whippy_syntax_rules::path_statements::check(node));
                    candidates.extend(whippy_syntax_rules::op_ref::check(node));
                    if let Some(site) = whippy_syntax_rules::op_ref::TypedSite::lower(node) {
                        operator_references.push(site);
                    }
                    candidates.extend(whippy_syntax_rules::ptr_arg::check(node));
                    candidates.extend(whippy_syntax_rules::unnecessary_mut_passed::check(node));
                    candidates.extend(whippy_syntax_rules::needless_borrows_for_generic_args::check(node));
                    candidates.extend(whippy_syntax_rules::owned_cow::check(node));
                    if ast::MacroCall::can_cast(node.kind()) {
                        whippy_resolved_rules::explicit_deref_methods::macro_sites(node,&mut deref_methods);
                    } else if ast::CallExpr::can_cast(node.kind()) || ast::MethodCallExpr::can_cast(node.kind()){
                        deref_methods.extend(whippy_resolved_rules::explicit_deref_methods::lower(node));
                    }
                    if ast::MethodCallExpr::can_cast(node.kind()) || ast::CallExpr::can_cast(node.kind()) {
                        unwrap_in_result_sites.extend(whippy_resolved_rules::unwrap_in_result::Site::lower(node));
                    }
                    if ast::MacroCall::can_cast(node.kind()) {
                        assertions_on_result_states_sites.extend(whippy_resolved_rules::assertions_on_result_states::Site::lower(node));
                    }
                    if ast::TryExpr::can_cast(node.kind()) {
                        try_err_sites.extend(whippy_resolved_rules::try_err::Site::lower(node));
                    }
                    if ast::Fn::can_cast(node.kind()) {
                        single_call_sites.extend(whippy_resolved_rules::single_call_fn::Site::lower(node));
                    }
                    if ast::ExprStmt::can_cast(node.kind()) {
                        semicolon_sites.extend(whippy_resolved_rules::unnecessary_semicolon::Site::lower(node,chains,stmt_expr_attributes));
                    }
                    if ast::CallExpr::can_cast(node.kind()) {
                        capacity_zero_sites.extend(whippy_resolved_rules::with_capacity_zero::Site::lower(node));
                    }
                    if ast::LetStmt::can_cast(node.kind()) {
                        unused_peekable_sites.extend(whippy_resolved_rules::unused_peekable::Site::lower(node));
                    }
                    if ast::MethodCallExpr::can_cast(node.kind()) || ast::MacroCall::can_cast(node.kind()) {
                        whippy_resolved_rules::iterator_calls::collect(node, &mut iter_on_empty_collections_sites, &mut iter_on_single_items_sites);
                    }
                    if ast::MethodCallExpr::can_cast(node.kind()) || ast::PathExpr::can_cast(node.kind()) {
                        str_to_string_sites.extend(whippy_resolved_rules::str_to_string::Site::lower(node));
                    }
                    if ast::Impl::can_cast(node.kind()) {
                        missing_trait_methods_sites.extend(whippy_resolved_rules::missing_trait_methods::Site::lower(node));
                    }
                    if ast::IfExpr::can_cast(node.kind()) {
                        comparison_chain_sites.extend(whippy_resolved_rules::comparison_chain::Site::lower(node));
                    }
                    if ast::MethodCallExpr::can_cast(node.kind()) {
                        iter_with_drain_sites.extend(whippy_resolved_rules::iter_with_drain::Site::lower(node));
                    }
                    if ast::WhileExpr::can_cast(node.kind()) {
                        while_float_sites.extend(whippy_resolved_rules::while_float::Site::lower(node));
                    }
                    if ast::BinExpr::can_cast(node.kind()) || ast::MethodCallExpr::can_cast(node.kind()) {
                        manual_instant_elapsed_sites.extend(whippy_resolved_rules::manual_instant_elapsed::Site::lower(node));
                    }
                    if ast::CallExpr::can_cast(node.kind()) {
                        mem_forget_sites.extend(whippy_resolved_rules::mem_forget::Site::lower(node));
                    }
                    if ast::Fn::can_cast(node.kind()) {
                        panic_in_result_fn_sites.extend(whippy_resolved_rules::panic_in_result_fn::Site::lower(node));
                    }
                    if let Some(site) = whippy_resolved_rules::redundant_clone::Site::lower(node) {
                        redundant_clones.push(site);
                    }
                    candidates.extend(whippy_syntax_rules::boxed_local::check(node));
                    for site in [
                        whippy_syntax_rules::bool_comparison::lower(node),
                        whippy_syntax_rules::double_comparisons::lower(node),
                        whippy_syntax_rules::needless_bitwise_bool::lower(node),
                        whippy_syntax_rules::overly_complex_bool_expr::lower(node),
                        whippy_syntax_rules::nonminimal_bool::lower(node),
                    ].into_iter().flatten() {
                        if site.asks().next().is_none() {
                            candidates.extend(site.check(&whippy_evidence::Facts::default()));
                        } else {
                            if site.lint().name == whippy_syntax_rules::nonminimal_bool::LINT.name && let Some(edit) = whippy_syntax_rules::nonminimal_bool::cast_edit(node) {
                                expression_edits.insert((site.lint().name,site.range()),edit);
                            }
                            booleans.push(site);
                        }
                    }
                    let kind = node.kind();
                    if ast::CallExpr::can_cast(kind) {
                        useless_nonzero.extend(whippy_syntax_rules::useless_nonzero_new_unchecked::Site::lower(node));
                    }
                    manual_isolate.extend(whippy_syntax_rules::manual_isolate_lowest_one::Site::lower(node));
                    rotations.extend(whippy_syntax_rules::manual_rotate::Site::lower(node));
                    manual_finite.extend(whippy_syntax_rules::manual_is_finite::Site::lower(node));
                    manual_infinite.extend(whippy_syntax_rules::manual_is_infinite::Site::lower(node));
                    candidates.extend(whippy_syntax_rules::manual_checked_ops::check(node));
                    candidates.extend(whippy_syntax_rules::neg_cmp_op_on_partial_ord::check(node));
                    candidates.extend(whippy_syntax_rules::suspicious_arithmetic_impl::check(node));
                    candidates.extend(whippy_syntax_rules::suspicious_op_assign_impl::check(node));
                    candidates.extend(whippy_syntax_rules::impl_hash_borrow_with_str_and_bytes::check(node));
                    candidates.extend(whippy_syntax_rules::should_implement_trait::check(node));
                    candidates.extend(whippy_syntax_rules::type_id_on_box::check(node));
                    candidates.extend(whippy_syntax_rules::confusing_method_to_numeric_cast::check(node));
                    let cast = whippy_resolved_rules::cast_lossless::Cast::lower_in(node, &mut cast_scopes);
                    eager_edits.extend(whippy_resolved_rules::eager_transmute::lazy_edit(node));
                    let previous_pointers = pointers.len();
                    crate::pointers::collect(
                        node,
                        cast.as_ref(),
                        &mut pointers,
                        &mut pointer_offset_edits,
                        &mut reference_cast_edits,
                        &mut candidates,
                    );
                    for site in pointers.iter().skip(previous_pointers) {
                        if site.lint.name == whippy_resolved_rules::ptr_cast_constness::LINT.name && let Some(edit) = whippy_resolved_rules::ptr_cast_constness::null_edit(node)
                            .or_else(|| whippy_resolved_rules::ptr_cast_constness::inferred_edit(node)) {
                            expression_edits.insert((site.lint.name,site.range),edit);
                        }
                    }
                    if ast::Fn::can_cast(kind) {
                        candidates.extend(whippy_method_rules::unused_self::check(node));
                        printed_pointers.extend(whippy_syntax_rules::printed_pointer::Site::lower(node));
                        candidates.extend(whippy_syntax_rules::not_unsafe_ptr_arg_deref::check(node));
                        candidates.extend(whippy_syntax_rules::mut_from_ref::check(node));
                    }
                    if ast::CallExpr::can_cast(kind) {
                        duration_units.extend(whippy_resolved_rules::duration_suboptimal_units::Site::lower(node));
                        strlen_on_c_strings.extend(
                            whippy_resolved_rules::strlen_on_c_strings::Site::lower(node),
                        );
                        nonnull_box_conversions.extend(
                            whippy_syntax_rules::nonnull_unchecked_on_box_ptr::Site::lower(node),
                        );
                        candidates.extend(whippy_syntax_rules::from_raw_with_void_ptr::check(node));
                    }
                    if (ast::BinExpr::can_cast(kind) || ast::MethodCallExpr::can_cast(kind))
                        && let Some(site) =
                            whippy_resolved_rules::unchecked_time_subtraction::Site::lower(node)
                    {
                        time_subtractions.push(site);
                    }
                    if ast::CastExpr::can_cast(kind) {
                        candidates.extend(whippy_syntax_rules::cast_nan_to_int::check(node));
                        candidates.extend(whippy_syntax_rules::manual_dangling_ptr::check(node));
                        dangling_sites.extend(whippy_syntax_rules::manual_dangling_ptr::Site::lower(node));
                        function_casts.extend(whippy_syntax_rules::function_cast::Site::lower(node));
                        function_item_casts.extend(
                            whippy_syntax_rules::function_item_cast::Site::lower(node),
                        );
                        candidates.extend(whippy_syntax_rules::cast_enum_constructor::check(node));
                    }
                    if ast::ArrayExpr::can_cast(kind) || ast::TupleExpr::can_cast(kind) {
                        tuple_array_conversions.extend(
                            whippy_syntax_rules::tuple_array_conversions::Site::lower(node),
                        );
                    }
                    if let Some(value) = cast {
                        if let Some(description) = whippy_resolved_rules::unnecessary_cast::Description::lower(node, &value) {
                            cast_descriptions.insert(value.same_type_range(), description);
                        }
                        cast_edits.extend(whippy_resolved_rules::unnecessary_cast::Edit::written(node));
                        abs_casts.extend(whippy_resolved_rules::cast_abs_to_unsigned::Site::lower(node,value));
                    }
                    lossless_casts.extend(cast);
                    candidates.extend(whippy_resolved_rules::needless_range_loop::check(node));
                    counters.extend(whippy_resolved_rules::explicit_counter_loop::Site::lower(node));
                    candidates.extend(whippy_resolved_rules::manual_find::check(node));
                    candidates.extend(whippy_resolved_rules::manual_contains::check(node));
                    maybe_flow.observe(node);
                    complexity.observe(node);
                    crate::collection_checks::Site::collect(node, &mut collection_checks);
                    if let Some(statement) = ast::LetStmt::cast(node.clone())
                        && let Some(site) =
                            whippy_resolved_rules::collection_is_never_read::Site::lower(&statement)
                    {
                        collection_is_never_read.push(site);
                    }
                    if ast::MacroCall::can_cast(kind) || ast::BlockExpr::can_cast(kind) {
                        nonnull_macros.extend(whippy_syntax_rules::nonnull_unchecked_on_box_ptr::MacroSite::lower(node));
                    }
                    boxed_returns.extend(whippy_resolved_rules::unnecessary_box_returns::Site::lower(node));
                    reference_bindings.extend(whippy_resolved_rules::ref_binding_to_reference::Site::lower(node));
                    large_arguments.extend(whippy_resolved_rules::large_types_passed_by_value::Site::lower(node));
                    wild_errors.extend(whippy_resolved_rules::match_wild_err_arm::Site::lower(node));
                    path_pushes.extend(whippy_resolved_rules::pathbuf_init_then_push::Site::lower(node));
                    fallible_conversions.extend(whippy_resolved_rules::fallible_impl_from::Site::lower(node));
                    possible_infinite_consumers.extend(whippy_resolved_rules::maybe_infinite_iter::Site::lower(node));
                    pointer_alignments.extend(whippy_resolved_rules::cast_ptr_alignment::Site::lower(node));
                    non_iterator_returns.extend(whippy_resolved_rules::iter_not_returning_iterator::Site::lower(node));
                    self_returns.extend(whippy_resolved_rules::return_self_not_must_use::Site::lower(node));
                    byte_counts.extend(whippy_resolved_rules::naive_bytecount::Site::lower(node));
                    format_collections.extend(whippy_resolved_rules::format_collect::Site::lower(node));
                    option_mappers.extend(whippy_resolved_rules::flat_map_option::Site::lower(node));
                    joined_strings.extend(whippy_resolved_rules::unnecessary_join::Site::lower(node));
                    rooted_pushes.extend(whippy_resolved_rules::path_buf_push_overwrite::Site::lower(node));
                    direct_file_reads.extend(whippy_resolved_rules::verbose_file_reads::Site::lower(node));
                    raw_constructors.extend(whippy_resolved_rules::same_length_and_capacity::Site::lower(node));
                    option_parameter_maps.extend(whippy_resolved_rules::single_option_map::Site::lower(node));
                    any_coercions.extend(whippy_resolved_rules::coerce_container_to_any::Site::lower(node));
                    mixed_accesses.extend(whippy_resolved_rules::mixed_read_write_in_expression::Site::lower(node));
                    guard_scalars.extend(whippy_resolved_rules::significant_drop_in_scrutinee::Site::lower(node));
                    empty_referents.extend(whippy_resolved_rules::uninhabited_references::Site::lower(node));
                    get_unwrap.extend(whippy_resolved_rules::get_unwrap::Site::lower(node));
                    ref_option.extend(whippy_resolved_rules::ref_option::Site::lower(node));
                    std_reexport.extend(whippy_resolved_rules::std_reexport::Site::lower(node));
                    boxed_clones.extend(whippy_resolved_rules::assigning_clones::BoxedSite::lower(node));
                    format_clones.extend(whippy_resolved_rules::assigning_clones::FormatSite::lower(node));
                    implicit_hashers.extend(whippy_resolved_rules::implicit_hasher::Site::lower(node));
                    debug_fields.extend(whippy_resolved_rules::missing_fields_in_debug::Site::lower(node));
                    guard_lifetimes.extend(whippy_resolved_rules::significant_drop_tightening::Site::lower(node));
                    transmute_layouts.extend(whippy_resolved_rules::transmute_undefined_repr::Site::lower(node));
                    macro_decimals.extend(whippy_resolved_rules::macro_precision::Site::lower(node,&mut float_errors));
                    str_clone_into.extend(whippy_resolved_rules::str_clone_into::Site::lower(node));
                    async_debug_mut.extend(whippy_resolved_rules::async_debug_mut::Site::lower(node));
                    if let Some(call)=ast::MacroCall::cast(node.clone()) {crate::forwarded::collect(&call,&mut forwarded);}
                    collect_push.extend(whippy_resolved_rules::collect_push::Site::lower(node));
                    borrowed_temporary.extend(whippy_resolved_rules::borrowed_temporary::Site::lower(node));
                    conditional_assignments.extend(whippy_resolved_rules::useless_let_if_seq::Site::lower(node));
                    bounded_range_indexes.extend(whippy_resolved_rules::needless_range_loop::Bounded::lower(node));
                    naming.observe(node, &mut candidates);
                    if ast::CallExpr::can_cast(kind)
                        && let Some(site) = whippy_resolved_rules::ip_constant::Site::lower(node)
                    {
                        ip_constants.push(site);
                    }
                    if ast::BinExpr::can_cast(kind) {
                        duration_subsecs.extend(
                            whippy_resolved_rules::duration_subsec::Site::lower(node),
                        );
                        mismatched_bit_widths.extend(
                            whippy_resolved_rules::mismatched_bit_width_type::Site::lower(node),
                        );
                        remainders.extend(
                            whippy_resolved_rules::modulo_one::Remainder::lower(node),
                        );
                        adjusted_comparisons.extend(
                            whippy_resolved_rules::int_plus_one::Comparison::lower(node),
                        );
                        candidates.extend(
                            whippy_syntax_rules::decimal_bitwise_operands::check(node),
                        );
                        if let Some(site) = whippy_syntax_rules::manual_bits::Site::lower(node) {
                            if let Some(edit) = site.replacement() {
                                expression_edits.insert((whippy_syntax_rules::manual_bits::LINT.name, site.range), edit);
                            }
                            manual_bits.push(site);
                        }
                        candidates.extend(whippy_syntax_rules::precedence::check(node));
                        candidates.extend(whippy_syntax_rules::precedence_bits::check(node));
                        candidates.extend(whippy_syntax_rules::zero_divided_by_zero::check(node));
                    } else if ast::MethodCallExpr::can_cast(kind) {
                        if let Some(site) =
                            whippy_resolved_rules::const_is_empty::Site::lower(node)
                        {
                            const_is_empty.push(site);
                        }
                        candidates.extend(whippy_syntax_rules::precedence::check(node));
                    } else if ast::RangeExpr::can_cast(kind) {
                        candidates.extend(
                            whippy_syntax_rules::needless_parens_on_range_literals::check(node),
                        );
                    }
                    candidates.extend(whippy_syntax_rules::from_str_radix_10::check(node));
                    legacy_numeric.observe(node, parsed.key.edition);
                    candidates.extend(
                        whippy_syntax_rules::enum_clike_unportable_variant::check(node),
                    );
                    enum_discriminants.extend(
                        whippy_syntax_rules::enum_clike_unportable_variant::Site::lower(node),
                    );
                    divisions.extend(whippy_resolved_rules::integer_division::Division::lower(
                        node,
                    ));
                    question_mark_wrappings.extend(whippy_syntax_rules::needless_question_mark::Wrapping::lower(node));
                    branch_question_returns.extend(whippy_syntax_rules::needless_return_with_question_mark::Site::lower(node));
                    temporary_swaps.extend(whippy_syntax_rules::swap_with_temporary::Site::lower(node));
                    error_mappings.extend(whippy_resolved_rules::map_err_ignore::Mapping::lower(node));
 division_assertions.extend(
                        whippy_resolved_rules::integer_division::Assertion::lower(node),
                    );
                    debug_assertions.extend(
                        whippy_resolved_rules::debug_assert_with_mut_call::Site::lower(node),
                    );
                    typed_assign_ops.extend(
                        whippy_syntax_rules::assign_op_pattern::TypedSite::lower(node),
                    );
                    multiple_unsafe_ops.extend(
                        whippy_syntax_rules::multiple_unsafe_ops_per_block::Site::lower(node),
                    );
                    mismatching_type_params.extend(
                        whippy_syntax_rules::mismatching_type_param_order::Site::lower(node),
                    );
                    if ast::MacroCall::can_cast(kind) || ast::MacroRules::can_cast(kind) {
                        equal_assertions.collect(node, parsed.key.edition, &mut equal_operands);
                    }
                    equal_operands.extend(whippy_resolved_rules::eq_op::Operation::lower(node));
                    match whippy_resolved_rules::float_literal::check(
                        node,
                        &mut candidates,
                        |minimum| whippy_syntax_rules::msrv::supports_at(node, minimum),
                    ) {
                        Ok(inferred) => float_literals.extend(inferred),
                        Err(reason) => float_errors.push((node.text_range(), reason)),
                    }
                    float_comparisons.extend(
                        whippy_resolved_rules::float_equality_without_abs::Comparison::lower(node),
                    );
                    strict_float_sites.extend(whippy_resolved_rules::float_cmp::Site::lower(node));
                    float_const_comparisons.extend(
                        whippy_resolved_rules::float_cmp_const::Comparison::lower(node),
                    );
                    nan_comparisons.extend(
                        whippy_resolved_rules::invalid_nan_comparisons::Comparison::lower(node),
                    );
                    operations
                        .extend(whippy_arithmetic_rules::Operation::lower(node).or_else(|| {
                            whippy_arithmetic_rules::Operation::overloaded_shift(node)
                        }));
                    if let Some(operation) = whippy_arithmetic_rules::float_arithmetic::Operation::lower(node) {
                        float_arithmetic.push(operation);
                    }
                    if !template_fields && ast::MacroRules::can_cast(node.kind()) {
                        template_fields = whippy_syntax_rules::redundant_field_names::may_expand(node);
                    }
                    if !template_casts && ast::MacroRules::can_cast(node.kind()) {
                        template_casts = node.descendants_with_tokens().any(|token| {
                            token.as_token().is_some_and(|token| token.text() == "as")
                        });
                    }
                    if !template_arithmetic && ast::MacroRules::can_cast(node.kind()) {
                        template_arithmetic = node.descendants_with_tokens().any(|element| {
                            element.as_token().is_some_and(|token| {
                                matches!(token.text(), "+" | "-" | "*" | "/" | "%")
                            })
                        });
                    }
                    if let Some(mut invocation) = whippy_invocation_rules::Invocation::lower_with_arguments(
                        node, parsed.key.edition, &wrappers, |expr, source| {
                            whippy_resolved_rules::unnecessary_cast::Edit::assertion(&expr, source, &mut cast_edits);
                            abs_casts.extend(whippy_resolved_rules::cast_abs_to_unsigned::Site::assertion(node, expr, source));
                        },
                        |expr, source| {
                            print_dbg.extend(whippy_invocation_rules::dbg_macro::Printed::lower(&expr, source));
                            collection_checks.extend(
                                whippy_resolved_rules::comparison_to_empty::Site::printed(node, &expr, source)
                                    .map(crate::collection_checks::Site::EmptyComparison),
                            );
                        },
                    ) {
                        invocation.apply_msrv(|minimum| whippy_syntax_rules::msrv::supports_at(node, minimum));
                        print_dbg.extend(whippy_invocation_rules::dbg_macro::Printed::forwarded(node));
                        if invocation.mentions_map_fallback {
                            macro_map_fallbacks.push(whippy_resolved_rules::map_unwrap_or::MacroFallback::lower(node));
                        }
                        invocations.push(invocation);
                    }
                    thread_local_initializers.extend(
                        whippy_resolved_rules::missing_const_for_thread_local::Site::lower(node),
                    );
                    const_functions.extend(
                        whippy_resolved_rules::missing_const_for_fn::Site::lower(node),
                    );
                    opaque.extend(whippy_invocation_rules::opaque::macros(node));
                    if let Some(ty) = ast::Type::cast(node.clone()) {
                        complexity.observe_type(&ty);
                        option_option.extend(whippy_resolved_rules::option_option::Site::lower(&ty));
                        ref_option_ref.extend(whippy_resolved_rules::ref_option_ref::Site::lower(&ty));
                        borrowed_box.extend(whippy_resolved_rules::borrowed_box::Site::lower(&ty));
                        box_collection.extend(whippy_resolved_rules::box_collection::Site::lower(&ty));
                        linkedlist.extend(whippy_resolved_rules::linkedlist::Site::lower(&ty));
                        vec_box.extend(whippy_resolved_rules::vec_box::Site::lower(&ty));
                        rc_buffer.extend(whippy_resolved_rules::rc_buffer::Site::lower(&ty));
                        redundant_allocations.extend(whippy_resolved_rules::redundant_allocation::Site::lower(&ty));
                        mutable_key_types.extend(whippy_resolved_rules::mutable_key_type::Site::lower(&ty));
                    }
                    if let Some(site) =
                        whippy_resolved_rules::mutable_key_type::Site::lower_expression(node)
                    {
                        mutable_key_types.push(site);
                    }
                    public_underscore_fields.extend(
                        whippy_resolved_rules::pub_underscore_fields::Site::lower(node),
                    );
                    crate::vectors::lower(node, &mut vector_sites);
                    crate::memory::lower(node, &mut memory_sites);
                    box_default.extend(whippy_resolved_rules::box_default::Site::lower(node));
                    if written_msrv {
                        stability_sites.extend(whippy_resolved_rules::incompatible_msrv::Site::lower(node));
                    }
                    references.extend(whippy_resolved_rules::Reference::lower(node));
                    nesting_sites.extend(whippy_syntax_rules::excessive_nesting::Site::lower(node));
                    field_sites.extend(whippy_resolved_rules::disallowed_fields::Site::lower(node));
                    await_sites.extend(whippy_resolved_rules::await_holding_invalid_type::Site::lower(node));
                    renames.extend(whippy_resolved_rules::rename(node));
                    discards.extend(whippy_resolved_rules::Discard::lower(node));
                    unused_results.extend(
                        whippy_resolved_rules::unused_must_use::StatementValue::lower(node),
                    );
                    clonings.extend(whippy_resolved_rules::clone_on_copy::Cloning::lower(node));
                    crate::ownership::lower(node, &mut ownership, &type_names);
                    method_forwarding.extend(whippy_resolved_rules::redundant_closure_for_method_calls::MethodForwarding::lower(node));
                    forwarding.extend(whippy_resolved_rules::redundant_closure::Forwarding::lower(
                        node,
                    ));
                    if ast::MacroCall::can_cast(kind) {
                        borrows.extend(whippy_resolved_rules::needless_borrow::Borrow::macro_patterns(node));
                    }
                    borrows.extend(
                        whippy_resolved_rules::needless_borrow::Borrow::lower(node),
                    );
                    volatile_records.extend(whippy_resolved_rules::volatile_composites::Site::lower(node));
                    iterator_filters.extend(whippy_resolved_rules::iter_filter::Site::lower(node));
                    integer_casts.extend(whippy_resolved_rules::needless_type_cast::Site::lower(node));
                    numeric_fallbacks.extend(
                        whippy_resolved_rules::default_numeric_fallback::NumericFallback::lower(
                            node,
                        ),
                    );
                    if let Some(loop_expression) = ast::ForExpr::cast(node.clone()) {
                        if let Some(site) =
                            whippy_resolved_rules::explicit_iter_loop::Site::lower(loop_expression)
                        {
                            explicit_iter_loops.push(site);
                        }
                    }
                    crate::iterator_maps::collect(
                        node,
                        &mut iterator_maps,
                        &mut needless_for_each,
                        &mut delayed_clones,
                        &mut candidates,
                        &mut candidate_details,
                    );
                    map_fallbacks.extend(whippy_resolved_rules::map_unwrap_or::MapFallback::lower(
                        node,
                    ));
                    if ast::MethodCallExpr::can_cast(kind) || ast::CallExpr::can_cast(kind) {
                        whippy_resolved_rules::file_options::lower(node, &mut file_options, |minimum| {
                            whippy_syntax_rules::msrv::supports_at(node, minimum)
                        });
                    }
                    if ast::MethodCallExpr::can_cast(kind)
                        || ast::CallExpr::can_cast(kind)
                        || ast::TryExpr::can_cast(kind)
                    {
                        if ast::CallExpr::can_cast(kind)
                            && let Some(site) = whippy_resolved_rules::create_dir::Site::lower(node)
                        {

                            create_dirs.push(site);
                        }
                        system_calls.extend(whippy_resolved_rules::system_calls::lower(node, |minimum| {
                            whippy_syntax_rules::msrv::supports_at(node, minimum)
                        }));
                    }
                    if ast::MethodCallExpr::can_cast(kind)
                        && let Some(site) = whippy_resolved_rules::case_sensitive_file_extension_comparisons::Site::lower(node)
                    {
                        file_extension_comparisons.push(site);
                    }
                    if (ast::IfExpr::can_cast(kind) || ast::MatchExpr::can_cast(kind))
                        && let Some(site) = whippy_resolved_rules::option_if_let_else::lower(node)
                    {
                        option_if_let_else.push(site);
                    }
                    if ast::CallExpr::can_cast(kind)
                        && let Some(site) = whippy_resolved_rules::exit::Site::lower(node)
                    {
                        exits.push(site);
                    }
                    if let Some(site) = whippy_resolved_rules::declare_interior_mutable_const::Site::lower(node) {
                        interior_const_declarations.push(site);
                    }
                    if let Some(site) = whippy_resolved_rules::borrow_interior_mutable_const::Site::lower(node) {
                        interior_const_borrows.push(site);
                    }
                    if let Some(site) = whippy_resolved_rules::result_large_err::Site::lower(node) {
                        large_result_errors.push(site);
                    }
                    if let Some(site) = whippy_resolved_rules::result_unit_err::Site::lower(node) {
                        unit_result_errors.push(site);
                    }
                    implied_bounds.extend(whippy_resolved_rules::implied_bounds_in_impls::Site::lower(node));
                    candidates.extend(whippy_resolved_rules::extra_unused_type_parameters::check(node));
                    crate::iterator_steps::lower(node, &mut iterator_steps);
                    identity_conversions
                        .extend(whippy_resolved_rules::useless_conversion::Conversion::lower(node));
                    if let Some(site) =
                        whippy_resolved_rules::trait_duplication_in_bounds::Site::lower(node)
                    {
                        duplicated_trait_bounds.push(site);
                    }
                    if ast::Fn::can_cast(node.kind()) {
                        duplicated_trait_bounds.extend(whippy_resolved_rules::trait_duplication_in_bounds::Site::cross_list(node));
                    }
                    by_value.extend(whippy_resolved_rules::ByValue::lower(node));
                    needless_mutable_vec_references.extend(
                        whippy_resolved_rules::NeedlessMutableVecReference::lower(node),
                    );
                    if let Some(site) = whippy_resolved_rules::equatable_if_let::Site::lower(node) {
                        equatable_lets.push(site);
                    }
                    if let Some(site) = whippy_resolved_rules::pattern_type_mismatch::Site::lower(node) {
                        pattern_type_mismatches.push(site);
                    }
                    underscore_items.extend(whippy_resolved_rules::used_underscore_items::Site::lower(node));
                    inert_bindings.extend(whippy_resolved_rules::no_effect_underscore_binding::Site::lower(node));
                    record_rests.extend(whippy_resolved_rules::unnecessary_rest_pattern::Site::lower(node));
                    if let Some(site) = whippy_resolved_rules::used_underscore_binding::Site::lower(node) {
                        underscore_binding_uses.push(site);
                    }
                    updates.extend(whippy_resolved_rules::needless_update::Update::lower(node));
                    if let Some(site) = whippy_resolved_rules::unnecessary_struct_initialization::Site::lower(node) { unnecessary_struct_initializations.push(site); }
                    records.extend(crate::record::Record::lower(node));
                    matches.extend(whippy_resolved_rules::Matching::lower(node));
                    whippy_resolved_rules::operator_site::Site::lower(node, &mut operators, || {
                        whippy_syntax_rules::msrv::supports_at(node, (1, 47))
                    });
                    if let Some(mask) = whippy_resolved_rules::bit_mask::Comparison::lower(node) {
                        candidates.extend(whippy_resolved_rules::verbose_bit_mask::lower(node));
                        masks.push(mask);
                    }
                    computing.extend(whippy_resolved_rules::Computing::lower(node));
                    indexing.extend(whippy_resolved_rules::indexing_slicing::Access::lower(node));
                    enumerations.extend(whippy_resolved_rules::Enumeration::lower(node));
                    declarations.extend(crate::held_types::Declaration::lower(node));
                    whippy_resolved_rules::unnecessary_map_or::Site::collect(node, parsed.key.edition, &mut map_or_predicates);
                    ascii_comparisons.extend(whippy_resolved_rules::manual_ignore_case_cmp::Site::lower(node));
                    ascii_ranges.extend(whippy_resolved_rules::manual_is_ascii_check::Site::lower(node, parsed.key.edition));
                    if let Some(site) = whippy_resolved_rules::string_add::Site::lower(node) {
                        string_additions.push(site);
                    }
                    if let Some(site) = whippy_resolved_rules::string_add_assign::lower(node) {
                        string_add_assignments.push(site);
                    }
                    string_sites.extend(
                        whippy_resolved_rules::string_sites::lower(node)
                            .into_iter()
                            .flatten()
                            .filter(|site| {
                                site.lint.name != whippy_resolved_rules::manual_str_repeat::LINT.name
                                    || whippy_syntax_rules::msrv::supports_at(node, (1, 16))
                            }),
                    );
                    callings.extend(whippy_resolved_rules::Calling::lower(node));
                    drop_non_drops.extend(
                        whippy_resolved_rules::drop_non_drop::Site::lower(node),
                    );
                    if let Some(site) = whippy_resolved_rules::drop_bounds::Site::lower(node) {
                        drop_bounds.push(site);
                    }
                    if let Some(site) = whippy_resolved_rules::dyn_drop::Site::lower(node) {
                        dyn_drops.push(site);
                    }
                    forget_non_drops.extend(
                        whippy_resolved_rules::forget_non_drop::Site::lower(node),
                    );
                    manual_hash_ones.extend(
                        whippy_resolved_rules::manual_hash_one::Site::lower(node),
                    );
                    imports.observe(node);
                    wildcard_imports.observe(node);
                    if parsed.key.edition.at_least_2018() {
                        single_component_imports.observe(node);
                    }
                    if ast::Visibility::can_cast(node.kind())
                        && let Some(visibility) =
                            whippy_syntax_rules::restricted_visibility::RestrictedVisibility::lower(node)
                    {
                        candidates.extend(whippy_syntax_rules::needless_pub_self::check(
                            &visibility,
                        ));
                        candidates.extend(whippy_syntax_rules::pub_with_shorthand::check(
                            &visibility,
                        ));
                        candidates.extend(whippy_syntax_rules::pub_without_shorthand::check(
                            &visibility,
                        ));
                    }
                    if ast::Use::can_cast(node.kind()) {
                        candidates.extend(whippy_syntax_rules::pub_use::check(node));
                        whippy_syntax_rules::unnecessary_self_imports::check(node, &mut candidates);
                    }
                    if ast::Module::can_cast(node.kind()) {
                        candidates.extend(whippy_syntax_rules::module_inception::check(node));
                    }
                    if node.kind() == ra_ap_syntax::SyntaxKind::SOURCE_FILE
                        || node.kind() == ra_ap_syntax::SyntaxKind::ITEM_LIST
                    {
                        whippy_syntax_rules::duplicate_mod::check(node, &mut candidates);
                    }
                    functions.observe(node);
                    if ast::Struct::can_cast(node.kind()) || ast::Impl::can_cast(node.kind()) {
                        dormant_items.observe(node);
                    }
                    candidates.extend(unsafe_code::check(node));
                    if let Some(site) =
                        whippy_syntax_rules::undocumented_unsafe_blocks::UnsafeBlock::lower(
                            node,
                            parsed.text,
                        )
                    {
                        candidates.extend(whippy_syntax_rules::undocumented_unsafe_blocks::check(
                            site,
                        ));
                    }
                    marked_items.extend(whippy_syntax_rules::four_forward_slashes::check(
                        node, parsed.text,
                    ));
                    doc_contracts.observe_source(node, &mut candidates);
                    candidates.extend(whippy_syntax_rules::doc_include_without_cfg::check(node));
                    if let Some(document) =
                        whippy_syntax_rules::documentation::Document::lower(node)
                    {
                        candidates.extend(whippy_syntax_rules::empty_docs::check(&document));
                        let markup = whippy_syntax_rules::doc_markup::Markup::lower(&document);
                        whippy_syntax_rules::doc_broken_link::check(
                            &markup,
                            parsed.text,
                            &mut candidates,
                        );
                        doc_lazy_continuations.extend(
                            whippy_syntax_rules::doc_lazy_continuation::check(
                                &markup,
                                &mut candidates,
                            ),
                        );
                        whippy_syntax_rules::doc_nested_refdefs::check(&markup, &mut candidates);
                        whippy_syntax_rules::doc_overindented_list_items::check(&markup, &mut candidates);
                        candidates.extend(
                            whippy_syntax_rules::doc_comment_double_space_linebreaks::check(&markup),
                        );
                        whippy_syntax_rules::doc_link_with_quotes::check(&markup, &mut candidates);
                        whippy_syntax_rules::doc_suspicious_footnotes::check_document(
                            &document, &markup, &mut candidates,
                        );
                        whippy_syntax_rules::needless_doctest_main::check(&markup, &mut candidates);
                        if !whippy_syntax_rules::doc_contract::has_conditional_docs(node) {
                            whippy_syntax_rules::doc_markdown::check(&markup, &mut candidates);
                        }
                        whippy_syntax_rules::doc_paragraphs_missing_punctuation::check(
                            &markup,
                            &mut candidates,
                        );
                        whippy_syntax_rules::test_attr_in_doctest::check(&markup, &mut candidates);
                        candidates.extend(whippy_syntax_rules::too_long_first_doc_paragraph::check(
                            node, &markup,
                        ));
                        doc_contracts.observe_owner(node, Some((&document, &markup)), &mut candidates);
                    } else {
                        doc_contracts.observe_owner(node, None, &mut candidates);
                    }
                    candidates.extend(whippy_syntax_rules::while_true::check(node));
                    candidates.extend(whippy_syntax_rules::while_immutable_condition::check(node));
                    if let Some(site) = whippy_syntax_rules::mut_mut::check(node) {
                        let index = candidates.len();
                        candidates.push(site.candidate);
                        if let Some(edit) = site.edit {
                            candidate_details.insert(
                                index,
                                CandidateDetail::MaybeIncorrectEdits(vec![
                                    whippy_resolved_rules::SourceEdit {
                                        range: edit.range,
                                        replacement: edit.replacement,
                                    },
                                ]),
                            );
                        }
                    }
                    if let Some(operation) = whippy_syntax_rules::discarded_expression::Discard::lower(node, &discarded_constructors) {
                        if let Some(finding) = whippy_syntax_rules::no_effect::check(&operation) {
                            let primary = TextRange::new(finding.range.start(), node.text_range().end());
                            candidate_details.insert(candidates.len(), CandidateDetail::BindingPrimarySpans(vec![primary]));
                            candidates.push(finding);
                        }
                        candidates.extend(whippy_syntax_rules::unnecessary_operation::check(&operation));
                    }
                    if let Some(finding) = whippy_syntax_rules::diverging_sub_expression::check(node) {
                        let primary = finding.range;
                        candidate_details.insert(candidates.len(), CandidateDetail::BindingPrimarySpans(vec![primary]));
                        candidates.push(finding);
                    }
                    candidates.extend(whippy_syntax_rules::short_circuit_statement::check(node));
                    candidates.extend(whippy_syntax_rules::while_let_loop::check(node));
                    candidates.extend(whippy_syntax_rules::main_recursion::check(node));
                    candidates.extend(whippy_syntax_rules::unconditional_recursion::check(node));
                    candidates.extend(whippy_syntax_rules::only_used_in_recursion::check(node));
                    candidates.extend(whippy_syntax_rules::mut_range_bound::check(node));
                    candidates.extend(whippy_syntax_rules::redundant_closure_call::check(node));
                    float_log.extend(whippy_syntax_rules::float_log::Site::lower(node));
                    float_mul_add.extend(whippy_syntax_rules::float_mul_add::Site::lower(node));
                    float_abs.extend(whippy_syntax_rules::float_abs::Site::lower(node));
                    redundant_type_annotations.extend(whippy_syntax_rules::redundant_type_annotations::Site::lower(node));
                    float_angles.extend(whippy_syntax_rules::float_angle::Site::lower(node));
                    square_addends.extend(whippy_syntax_rules::float_powi::Site::lower(node));
                    float_powers.extend(whippy_syntax_rules::float_powf::Site::lower(node));
                    imprecise_flops.extend(whippy_syntax_rules::imprecise_flops::Site::lower(node));
                    min_ident_chars.extend(whippy_syntax_rules::min_ident_chars::Site::lower(node));
                    if let Some(site) = whippy_syntax_rules::non_snake_case::lower(node) {
                        use whippy_syntax_rules::non_snake_case::Site;
                        match site {
                            Site::Item(candidate) => candidates.push(candidate),
                            Site::Pattern(binding) => snake_bindings.push(binding),
                        }
                    }
                    candidates.extend(whippy_syntax_rules::non_camel_case_types::check(node));
                    candidates.extend(whippy_syntax_rules::non_upper_case_globals::check(node));
                    candidates.extend(whippy_syntax_rules::non_shorthand_field_patterns::check(node));
                    if let Some(token) = whippy_syntax_rules::numeric_token::NumericToken::lower(node) {
                        use whippy_syntax_rules::{
                            digit_grouping::GroupingIssue, inconsistent_digit_grouping,
                            large_digit_groups, mistyped_literal_suffixes, mixed_case_hex_literals,
                            separated_literal_suffix, unreadable_literal, unseparated_literal_suffix,
                            unusual_byte_groupings, zero_prefixed_literal,
                        };
                        let literal = token.spelling();
                        candidates.extend(mixed_case_hex_literals::check(&literal));
                        candidates.extend(zero_prefixed_literal::check(&literal));
                        candidates.extend(separated_literal_suffix::check(&literal));
                        candidates.extend(unseparated_literal_suffix::check(&literal));
                        if let Some(site) = whippy_syntax_rules::decimal_literal_representation::check(node) {
                            let index = candidates.len();
                            let range = site.candidate.range;
                            candidates.push(site.candidate);
                            candidate_details.insert(
                                index,
                                CandidateDetail::MaybeIncorrectEdits(vec![
                                    whippy_resolved_rules::SourceEdit {
                                        range,
                                        replacement: site.replacement,
                                    },
                                ]),
                            );
                        }
                        if let Some(candidate) = mistyped_literal_suffixes::check(&literal) {
                            candidates.push(candidate);
                        } else if let Some(grouping) = GroupingIssue::lower(&literal) {
                            candidates.extend(inconsistent_digit_grouping::check(&grouping));
                            candidates.extend(unusual_byte_groupings::check(&grouping));
                            candidates.extend(large_digit_groups::check(&grouping));
                            candidates.extend(unreadable_literal::check(&grouping));
                        }
                    }
                    candidates.extend(whippy_syntax_rules::almost_complete_range::check(node));
                    candidates.extend(whippy_syntax_rules::manual_range_patterns::check(node));
                    if ast::MacroRules::can_cast(node.kind()) || ast::MacroCall::can_cast(node.kind()) {
                        macro_ranges.collect(node, parsed.key.edition);
                    }
                    candidates.extend(whippy_syntax_rules::single_element_loop::check(node));
                    if ast::RangeExpr::can_cast(node.kind()) {
                        if let Some(site) = whippy_syntax_rules::reversed_empty_ranges::Range::lower(node) {
                            if site.asks().next().is_none() {
                                candidates.extend(site.check(&whippy_evidence::Facts::default()));
                            } else {
                                reversed_ranges.push(site);
                            }
                        }
                        for site in whippy_syntax_rules::range_plus_one::lower(node)
                            .into_iter()
                            .chain(whippy_syntax_rules::range_minus_one::lower(node))
                        {
                            if site.asks().next().is_none() {
                                candidates.extend(site.check(&whippy_evidence::Facts::default()));
                            } else {
                                range_offsets.push(site);
                            }
                        }
                    }
                    candidates.extend(whippy_syntax_rules::needless_arbitrary_self_type::check(node));
                    whippy_syntax_rules::multiple_bound_locations::check(node, &mut candidates);
                    whippy_syntax_rules::extra_unused_lifetimes::check(node, &mut candidates);
                    whippy_syntax_rules::single_char_lifetime_names::check(node, &mut candidates);
                    whippy_syntax_rules::elidable_lifetime_names::check(node, &mut candidates);
                    whippy_syntax_rules::redundant_static_lifetimes::check(node, &mut candidates);
                    whippy_syntax_rules::needless_maybe_sized::check(node, &mut candidates);
                    whippy_syntax_rules::type_repetition_in_bounds::check(node, &mut candidates);
                    whippy_syntax_rules::redundant_semicolons::check(node, &mut candidates);
                    if let Some(site) =
                        whippy_syntax_rules::operator_spacing::AdjacentOperators::lower(node)
                    {
                        candidates.extend(
                            whippy_syntax_rules::suspicious_assignment_formatting::check(&site),
                        );
                        candidates.extend(
                            whippy_syntax_rules::suspicious_unary_op_formatting::check(&site),
                        );
                    }
                    candidates.extend(whippy_syntax_rules::suspicious_else_formatting::check(
                        node, parsed.text,
                    ));
                    if let Some((candidate, edit)) = whippy_syntax_rules::suspicious_operation_groupings::repeated_receiver(node) {
                        expression_edits.insert((candidate.lint.name, candidate.range), edit);
                        candidates.push(candidate);
                    } else {
                        candidates.extend(whippy_syntax_rules::suspicious_operation_groupings::lower(node));
                    }
                    whippy_syntax_rules::possible_missing_else::check(
                        node, parsed.text, &mut candidates,
                    );
                    whippy_syntax_rules::possible_missing_comma::check(
                        node, parsed.text, &mut candidates,
                    );
                    if let Some(gap) = whippy_syntax_rules::attachment_gap::Gap::lower(node) {
                        candidates.extend(whippy_syntax_rules::empty_line_after_outer_attr::check(&gap));
                        candidates.extend(whippy_syntax_rules::empty_line_after_doc_comments::check(&gap));
                    }
                    candidates.extend(as_conversions::check(node));
                    candidates.extend(whippy_syntax_rules::as_underscore::check(node));
                    candidates.extend(whippy_syntax_rules::as_pointer_underscore::check(node));
                    candidates.extend(whippy_syntax_rules::byte_char_slices::check(node));
                    format_literals.extend(crate::format_literals::FormatLiterals::lower(node));
                    character_casts.extend(whippy_syntax_rules::char_lit_as_u8::Cast::lower(node));
                    if (ast::Literal::can_cast(node.kind()) || ast::MacroCall::can_cast(node.kind()))
                        && let Some(site) = whippy_syntax_rules::literal_string_with_formatting_args::check(node)
                    {
                        let index = candidates.len();
                        candidates.push(site.candidate);
                        candidate_details.insert(index, CandidateDetail::BindingPrimarySpans(site.primary_spans));
                    }
                    if let Some(token) = whippy_syntax_rules::literal_spelling::token(node) {
                        whippy_syntax_rules::octal_escapes::check(&token, &mut candidates);
                        candidates.extend(whippy_syntax_rules::needless_raw_strings::check(&token));
                        raw_hashes.extend(whippy_syntax_rules::needless_raw_string_hashes::check(&token));
                        if !node.parent().is_some_and(|parent| {
                            ast::LiteralPat::can_cast(parent.kind())
                                || ast::Meta::can_cast(parent.kind())
                                || ast::Attr::can_cast(parent.kind())
                        }) {
                            candidates.extend(whippy_syntax_rules::invisible_characters::check(&token));
                            candidates.extend(whippy_syntax_rules::non_ascii_literal::check(&token));
                            candidates.extend(whippy_syntax_rules::unicode_not_nfc::check(&token));
                        }
                    }
                    if let Some(elision) = whippy_syntax_rules::needless_lifetimes::check(node) {
                        use whippy_syntax_rules::needless_lifetimes::Elision;
                        match elision {
                            Elision::Direct(candidate) => candidates.push(candidate),
                            Elision::Object(site) => object_lifetimes.push(site),
                            Elision::Impl(site) => {
                                let index = candidates.len();
                                let primary_spans = vec![site.candidate.range, site.reference];
                                let edits = vec![
                                    whippy_resolved_rules::SourceEdit {
                                        range: site.generic_edit,
                                        replacement: String::new(),
                                    },
                                    whippy_resolved_rules::SourceEdit {
                                        range: site.reference_edit,
                                        replacement: String::new(),
                                    },
                                ];
                                candidates.push(site.candidate);
                                candidate_details.insert(
                                    index,
                                    CandidateDetail::MachineEditsWithPrimarySpans {
                                        primary_spans,
                                        edits,
                                        message: site.message,
                                    },
                                );
                            },
                        }
                    }
                    for finding in whippy_syntax_rules::missing_asserts_for_indexing::check(node) {
                        candidate_details.insert(
                            candidates.len(),
                            CandidateDetail::MachineEditsWithPrimarySpans {
                                primary_spans: finding.primary_spans,
                                edits: vec![whippy_resolved_rules::SourceEdit {
                                    range: finding.edit_range,
                                    replacement: finding.replacement,
                                }],
                                message: finding.candidate.message.to_owned(),
                            },
                        );
                        candidates.push(finding.candidate);
                    }
                    matching.collect(&type_names, node, &mut candidates);
                    whippy_syntax_rules::unreachable_patterns::check(node, &mut candidates);
                    candidates.extend(whippy_syntax_rules::redundant_at_rest_pattern::check(node));
                    whippy_syntax_rules::unneeded_field_pattern::check(node, &mut candidates);
                    unit_patterns.extend(whippy_syntax_rules::unneeded_struct_pattern::BracedVariant::lower(node));
                    if let Some(site) = whippy_syntax_rules::match_ref_pats::ReferenceMatch::lower(node) {
                        if site.question().is_none() {
                            candidates.extend(site.check(&whippy_evidence::Facts::default()));
                        } else {
                            reference_matches.push(site);
                        }
                    }
                    if let Some(site) = whippy_syntax_rules::match_single_binding::SingleBinding::lower(node) {
                        if site.question().is_none() {
                            candidates.extend(site.check(&whippy_evidence::Facts::default()));
                        } else {
                            single_bindings.push(site);
                        }
                    }
                    destructuring_matches.extend(whippy_syntax_rules::infallible_destructuring_match::Destructuring::lower(node));
                    if let Some(site) = whippy_syntax_rules::match_bool::BooleanMatch::lower(node) {
                        if site.question().is_none() {
                            candidates.extend(site.check(&whippy_evidence::Facts::default()));
                        } else {
                            boolean_matches.push(site);
                        }
                    }
                    if let Some(intervals) = whippy_syntax_rules::match_overlapping_arm::Intervals::lower(node) {
                        if intervals.asks().next().is_none() {
                            candidates.extend(intervals.check(&whippy_evidence::Facts::default()));
                        } else {
                            overlaps.push(intervals);
                        }
                    }
                    control_flow.observe(node, &mut candidates);
                    flow_checks.observe(node, &mut candidates);
                    mutable_bindings.observe(node);
                    if let Some(site) = whippy_syntax_rules::let_and_return::lower(node, chains) {
                        match site {
                            whippy_syntax_rules::let_and_return::Site::Immediate(range) => {
                                candidates.push(whippy_syntax_rules::let_and_return::candidate(range));
                            },
                            deferred @ whippy_syntax_rules::let_and_return::Site::RequiresOutputEvidence { .. } => {
                                let_returns.push(deferred);
                            },
                        }
                    }
                    if let Some(binary) = ast::BinExpr::cast(node.clone())
                        && matches!(binary.op_kind(), Some(ast::BinaryOp::Assignment { .. }))
                    {
                        candidates.extend(whippy_syntax_rules::self_assignment::check(node));
                        candidates.extend(whippy_syntax_rules::assign_op_pattern::check(node));
                        candidates.extend(whippy_syntax_rules::misrefactored_assign_op::check(node));
                        whippy_syntax_rules::multi_assignments::check(node, &mut candidates);
                        candidates.extend(whippy_syntax_rules::temporary_assignment::check(node));
                    }
                    if let Some(site) = whippy_resolved_rules::non_zero_suggestions::Site::lower(node) {
                        non_zero_suggestions.push(site);
                    }
                    if ast::Stmt::can_cast(node.kind()) {
                        candidates.extend(whippy_syntax_rules::almost_swapped::check(node));
                        if let Some(candidate) = whippy_syntax_rules::manual_swap::check(node) {
                            candidates.push(candidate);
                        } else if ast::LetStmt::can_cast(node.kind()) {
                            manual_swap_sites.extend(whippy_syntax_rules::manual_swap::Site::lower(node));
                        }
                    }
                    candidates.extend(whippy_syntax_rules::needless_continue::check(node));
                    candidates.extend(whippy_syntax_rules::needless_return::check(node, chains));
                    candidates.extend(whippy_syntax_rules::semicolon_inside_block::check(node));
                    candidates.extend(whippy_syntax_rules::semicolon_outside_block::check(node));
                    if let Some(candidate) = whippy_syntax_rules::collapsible_if::check(node, chains) {
                        let index = candidates.len();
                        candidates.push(candidate);
                        if let Some(edits) = whippy_syntax_rules::collapsible_if::machine_edits(node) {
                            candidate_details.insert(
                                index,
                                CandidateDetail::MachineEdits(
                                    edits.into_iter().map(|edit| whippy_resolved_rules::SourceEdit {
                                        range: edit.range,
                                        replacement: edit.replacement,
                                    }).collect(),
                                ),
                            );
                        }
                    }
                    if let Some(site) = whippy_syntax_rules::unnecessary_safety_comment::SafetyCommentSite::lower(node, parsed.text) {
                        candidate_details.insert(candidates.len(), CandidateDetail::PrimaryMessage(site.message.to_owned()));
                        candidates.push(whippy_syntax_rules::unnecessary_safety_comment::check(site));
                    }
                    if let Some(branch) = ast::IfExpr::cast(node.clone()) {
                        slice_bindings.extend(whippy_resolved_rules::index_refutable_slice::Site::lower(&branch));
                        candidates.extend(whippy_syntax_rules::collapsible_else_if::check(&branch));
                        candidates.extend(whippy_syntax_rules::needless_else::check(&branch));
                        if let Some(candidate) = whippy_syntax_rules::redundant_else::check(&branch) {
                            let index = candidates.len();
                            if let Some(edit) = whippy_syntax_rules::redundant_else::simple_statement_edit(&branch)
                                && edit.range == candidate.range
                            {
                                candidate_details.insert(index, CandidateDetail::MachineEditsWithRange(vec![
                                    whippy_resolved_rules::SourceEdit {
                                        range: edit.range,
                                        replacement: edit.replacement,
                                    },
                                ]));
                            }
                            candidates.push(candidate);
                        } else {
                            typed_else.extend(whippy_syntax_rules::redundant_else::Typed::lower(&branch));
                        }
                        candidates.extend(whippy_syntax_rules::else_if_without_else::check(&branch));
                        candidates.extend(whippy_syntax_rules::if_not_else::check(&branch));
                        if let Some(site) =
                            whippy_syntax_rules::needless_bool::WrappedGuard::lower(&branch)
                        {
                            wrapped_bool_guards.push(site);
                        }
                        candidates.extend(whippy_syntax_rules::needless_bool::check(&branch));
                        candidates.extend(whippy_syntax_rules::bool_to_int_with_if::check(&branch));
                    }
                    candidates.extend(whippy_syntax_rules::empty_loop::check(node));
                    candidates.extend(whippy_syntax_rules::double_parens::check(node));
                    candidates.extend(whippy_syntax_rules::deref_addrof::check(node));
                    candidates.extend(whippy_syntax_rules::needless_borrowed_reference::check(node));
                    candidates.extend(whippy_syntax_rules::redundant_field_names::check(node));
                    if let Some(binding) = ast::IdentPat::cast(node.clone()) {
                        candidates.extend(whippy_syntax_rules::just_underscores_and_digits::check(&binding));
                        candidates.extend(whippy_syntax_rules::redundant_pattern::check(&binding));
                    }
                    if let Some(parameters) = ast::ParamList::cast(node.clone()) {
                        whippy_syntax_rules::duplicate_underscore_argument::check(&parameters, &mut candidates);
                    }
                    if let Some(statement) = ast::LetStmt::cast(node.clone()) {
                        candidates.extend(whippy_syntax_rules::let_with_type_underscore::check(&statement));
                        candidates.extend(whippy_syntax_rules::redundant_locals::check(&statement));
                    }
                    if let Some(function) = ast::Fn::cast(node.clone()) {
                        implicit_returns.extend(
                            whippy_resolved_rules::implicit_return::Site::function(&function),
                        );
                        if function.async_token().is_some() {
                            async_functions.push(function.clone());
                        }
                        candidates.extend(
                            whippy_resolved_rules::unnecessary_literal_bound::lower(&function),
                        );
                        if let Some(site) =
                            whippy_syntax_rules::inline_trait_bounds::check(&function)
                        {
                            candidate_details.insert(
                                candidates.len(),
                                CandidateDetail::MachineEditsWithRange(
                                    site.edits.into_iter().map(|edit| whippy_resolved_rules::SourceEdit {
                                        range: edit.range,
                                        replacement: edit.replacement,
                                    }).collect(),
                                ),
                            );
                            candidates.push(site.candidate);
                        }
                        whippy_syntax_rules::many_single_char_names::check(&function, &mut binding_findings);
                        for finding in binding_findings.drain(..) {
                            candidate_details.insert(candidates.len(), CandidateDetail::BindingPrimarySpans(finding.primary_spans));
                            candidates.push(finding.candidate);
                        }
                        candidates.extend(whippy_syntax_rules::tests_outside_test_module::check(&function));
                        if let Some(candidate) = whippy_syntax_rules::redundant_test_prefix::check(&function) {
                            if let Some(rename) = whippy_syntax_rules::redundant_test_prefix::replacement(&function) {
                                candidate_details.insert(candidates.len(), CandidateDetail::TestRename(rename));
                            }
                            candidates.push(candidate);
                        }
                    }
                    if let Some(closure) = ast::ClosureExpr::cast(node.clone()) {
                        implicit_returns.extend(
                            whippy_resolved_rules::implicit_return::Site::closure(&closure),
                        );
                    }
                    placeholder_names.observe(node);
                    whippy_syntax_rules::items_after_statements::check(node, &mut candidates);
                    candidates.extend(whippy_syntax_rules::items_after_test_module::check(node));
                    candidates.extend(whippy_syntax_rules::manual_non_exhaustive::check(node));
                    candidates.extend(whippy_syntax_rules::partialeq_ne_impl::check(node));
                    if let Some(candidate) = whippy_syntax_rules::derive_partial_eq_without_eq::check(node, &derive_manual_equality) {
                        let edit = whippy_resolved_rules::SourceEdit {
                            range: candidate.range,
                            replacement: "PartialEq, Eq".to_owned(),
                        };
                        candidate_details.insert(candidates.len(), CandidateDetail::MachineEditsWithRange(vec![edit]));
                        candidates.push(candidate);
                    }
                    inherent_blocks.observe(node);
                    if let Some(implementation) = ast::Impl::cast(node.clone()) {
                        explicit_clones.extend(whippy_resolved_rules::expl_impl_clone_on_copy::Implementation::lower(node));
                        crate::trait_impls::collect(&implementation, &mut trait_impls, &mut iter_without_into_iter, &mut same_name_method_sites);
                    }
                    if let Some(structure) = ast::Struct::cast(node.clone())
                        && let Some((range, affix)) =
                            whippy_syntax_rules::struct_field_names::check(&structure, &mut candidates)
                    {
                        struct_field_affixes.insert(range, affix);
                    }
                    candidates.extend(whippy_syntax_rules::struct_excessive_bools::check(node));
                    candidates.extend(
                        whippy_syntax_rules::field_scoped_visibility_modifiers::check(node),
                    );
                    if let Some(candidate) = whippy_syntax_rules::default_constructed_unit_structs::check(node) {
                        if let Some(ranges) = whippy_syntax_rules::default_constructed_unit_structs::qualified_removals(node) {
                            unit_default_edits.insert(candidate.range,ranges.map(|range| whippy_resolved_rules::SourceEdit {range,replacement:String::new()}));
                        }
                        candidates.push(candidate);
                    }
                    derivable_defaults.extend(whippy_syntax_rules::derivable_impls::lower(node));
                    candidates.extend(whippy_syntax_rules::serde_api::check(node));
                    candidates.extend(whippy_syntax_rules::builtin_type_shadow::check(node));
                    if let Some((candidate,message)) = bindings.check(node) {
                        candidate_details.insert(candidates.len(), CandidateDetail::PrimaryMessage(message));
                        candidates.push(candidate);
                    }
                    for (candidate, message) in whippy_syntax_rules::unsafe_removed_from_name::check(node) {
                        candidate_details.insert(candidates.len(), CandidateDetail::PrimaryMessage(message));
                        candidates.push(candidate);
                    }
                    candidates.extend(whippy_syntax_rules::init_numbered_fields::check(node));
                    if let Some(length) = whippy_syntax_rules::trailing_empty_array::lower(node) {
                        use whippy_syntax_rules::trailing_empty_array::Length;
                        match length {
                            Length::Literal(candidate) => candidates.push(candidate),
                            Length::Expression(length) => trailing_arrays.push(length),
                        }
                    }
                    signatures.extend(Signature::lower(node));
                    slice_accessors.extend(whippy_syntax_rules::unfulfilled_lint_expectations::slice_accessor(node));
                    boolean_parameters.extend(whippy_syntax_rules::fn_params_excessive_bools::BooleanParameters::lower(node));
                    for range in whippy_syntax_rules::unused_variables::locals(
                        node,
                        &mut unused_local_functions,
                    ) {
                        if let Some(name) = parsed.text.get(usize::from(range.start())..usize::from(range.end())) {
                            let spelling = name.strip_prefix("r#").unwrap_or(name);
                            expression_edits.insert((whippy_syntax_rules::unused_variables::LINT.name, range), format!("_{spelling}"));
                            unused_locals.push(range);
                        }
                    }
                    whippy_syntax_rules::unused_variables::Parameter::collect(node, parsed.text, &mut parameters);
                })
                .filter_map(ast::AnyAttr::cast)
        {
            use whippy_syntax_rules::attribute_facts::Item;
            let owner = Item::owner(&attr);
            if let Some(owner) = &owner
                && attribute_owners.insert(owner.text_range())
            {
                item_attributes.extend(Item::lower(owner));
            }
            let ast::AnyAttr::Attr(attr) = attr else {
                continue;
            };
            if let Some(meta) = attr.meta() {
                if attr.excl_token().is_none() {
                    attribute_candidates.extend(whippy_syntax_rules::cfg_not_test::check(
                        &meta,
                        attr.syntax().text_range(),
                    ));
                }
                attribute_candidates.extend(whippy_syntax_rules::unnecessary_clippy_cfg::check_all(&attr));
                attribute_candidates.extend(whippy_syntax_rules::blanket_clippy_restriction_lints::check(&attr));
                whippy_syntax_rules::non_minimal_cfg::check(&meta, &mut predicates);
                whippy_syntax_rules::deprecated_clippy_cfg_attr::check(&meta, &mut predicates);
                let legacy = whippy_syntax_rules::deprecated_cfg_attr::Site::lower(&attr, &meta);
                if !predicates.is_empty() || legacy.is_some() {
                    let scope = owner.as_ref().map_or(attr.syntax().text_range(), Item::scope);
                    written_conditions.extend(
                        predicates.drain(..).map(|candidate| (scope, candidate)),
                    );
                    legacy_rustfmt.extend(legacy.map(|site| (scope, site)));
                }
            }
            let Some(owner) = attr.syntax().parent() else {
                continue;
            };
            attribute_candidates.extend(whippy_syntax_rules::useless_attribute::check(&attr));
            use whippy_syntax_rules::{
                allow_attributes, allow_attributes_without_reason, deprecated_semver,
                ignore_without_reason, inline_always, inline_fn_without_body,
                should_panic_without_expect,
            };
            match attr.simple_name().as_deref() {
                Some("allow") => {
                    attribute_candidates.extend(allow_attributes::check(&attr));
                    attribute_candidates.extend(allow_attributes_without_reason::check(&attr));
                },
                Some("expect") => {
                    attribute_candidates.extend(allow_attributes_without_reason::check(&attr));
                },
                Some("ignore") => attribute_candidates.extend(ignore_without_reason::check(&attr)),
                Some("should_panic") => {
                    attribute_candidates.extend(should_panic_without_expect::check(&attr));
                },
                Some("inline") => {
                    attribute_candidates.extend(inline_always::check(&attr));
                    attribute_candidates.extend(inline_fn_without_body::check(&attr));
                },
                Some("deprecated") => attribute_candidates.extend(deprecated_semver::check(&attr)),
                Some("derive") => derives.push(attr.syntax().text_range()),
                Some(_) | None => {},
            }
            let range = owner.text_range();
            // Source order lets us retain only disjoint outer test scopes.
            if test_scopes.last().is_none_or(|outer| !outer.contains_range(range))
                && whippy_invocation_rules::panic::test_scope(&attr) {
                test_scopes.push(range);
            }
            if last == Some(range) {
                continue;
            }
            last = Some(range);
            attribute_candidates.extend(
                whippy_syntax_rules::repr_packed_without_abi::check(&owner),
            );
            scopes.push((
                range,
                Scope::lower(owner.children().filter_map(ast::Attr::cast)),
            ));
        }
        equal_assertions.finish(parsed.file.syntax(), &mut equal_operands);
        candidates.extend(whippy_syntax_rules::unused_async::collect(
            parsed.file.syntax(),
            &async_functions,
        ));
        candidates.extend(whippy_syntax_rules::async_fn_in_trait::collect(
            parsed.file.syntax(),
        ));
        candidates.extend(inherent_blocks.finish());
        candidates.extend(whippy_syntax_rules::unused_async_trait_impl::collect(
            &async_functions,
        ));
        for candidate in
            whippy_syntax_rules::unused_async_trait_impl::collect_inherent(&async_functions)
        {
            let index = candidates.len();
            candidates.push(candidate);
            candidate_details.insert(index, CandidateDetail::CompatibilityOnly);
        }
        placeholder_names.finish(&test_scopes, &mut candidates);
        wildcard_imports.finish(parsed.file.syntax());
        candidates.extend(single_component_imports.finish());
        candidates.extend(whippy_syntax_rules::enum_glob_use::collect(
            parsed.file.syntax(),
        ));
        let method_sites = trait_methods.finish(&mut candidates);
        let words = whippy_syntax_rules::spellings::Spellings::new(parsed.text);
        let result_wrappers = naming.finish(&mut candidates);
        mutable_bindings.finish(&mut candidates);
        raw_hashes.sort_by_key(|hashes| hashes.range.start());
        min_ident_chars.sort_unstable_by_key(|site| site.range.start());
        expression_edits.extend(fallback_edits);
        Self {
            snapshot: include_snapshot.then(|| Box::new(snapshot(parsed))),
            redundant_clones,
            wrapped_bool_guards,
            dormant_tuple_items: dormant_items.finish(),
            source_range: parsed.file.syntax().text_range(),
            unit_calls,
            nesting_sites,
            field_sites,
            await_sites,
            control_flow,
            maybe_flow,
            flow_checks,
            matching,
            unreferenced: functions
                .finish(&words)
                .into_iter()
                .filter_map(|range| {
                    let name = parsed
                        .text
                        .get(usize::from(range.start())..usize::from(range.end()))?;
                    Some((
                        range,
                        format!(
                            "function `{}` is never used",
                            name.strip_prefix("r#").unwrap_or(name)
                        ),
                    ))
                })
                .collect(),
            booleans,
            eager_edits,
            doc_lazy_continuations,
            pointers,
            pointer_offset_edits,
            unit_default_edits,
            reference_cast_edits,
            printed_pointers,
            strlen_on_c_strings,
            counters,
            explicit_iter_loops,
            cast_descriptions,
            cast_edits,
            abs_casts,
            lossless_casts,
            function_casts,
            function_item_casts,
            tuple_array_conversions,
            mismatched_bit_widths,
            non_zero_suggestions,
            unnecessary_fallible_conversions,
            needless_nonzero_get,
            legacy_numeric: legacy_numeric.finish(parsed.file.syntax()),
            enum_discriminants,
            redundant_pub_crate,
            manual_bits,
            useless_nonzero,
            nonnull_box_conversions,
            manual_finite,
            manual_infinite,
            rotations,
            manual_isolate,
            remainders,
            adjusted_comparisons,
            divisions,
            duration_subsecs,
            duration_units,
            time_subtractions,
            duration_constructors:
                whippy_resolved_rules::duration_suboptimal_units::Constructors::from_crate_root(
                    parsed.file.syntax(),
                ),
            const_is_empty,
            ip_constants,
            manual_hash_ones,
            thread_local_initializers,
            const_functions,
            drop_non_drops,
            drop_bounds,
            dyn_drops,
            forget_non_drops,
            question_mark_wrappings,
            branch_question_returns,
            temporary_swaps,
            error_mappings,
            division_assertions,
            debug_assertions,
            typed_assign_ops,
            multiple_unsafe_ops,
            mismatching_type_params,
            collection_checks,
            collection_is_never_read,
            macro_ranges: macro_ranges.finish(parsed.file.syntax()),
            macro_paren_sites,
            implied_bounds,
            nonnull_macros,
            boxed_returns,
            reference_bindings,
            large_arguments,
            wild_errors,
            path_pushes,
            fallible_conversions,
            possible_infinite_consumers,
            pointer_alignments,
            non_iterator_returns,
            self_returns,
            byte_counts,
            format_collections,
            option_mappers,
            joined_strings,
            rooted_pushes,
            direct_file_reads,
            raw_constructors,
            option_parameter_maps,
            any_coercions,
            mixed_accesses,
            guard_scalars,
            empty_referents,
            get_unwrap,
            ref_option,
            std_reexport,
            print_dbg,
            boxed_clones,
            format_clones,
            implicit_hashers,
            debug_fields,
            guard_lifetimes,
            transmute_layouts,
            macro_decimals,
            str_clone_into,
            async_debug_mut,
            forwarded,
            collect_push,
            borrowed_temporary,
            conditional_assignments,
            bounded_range_indexes,
            equal_operands,
            float_literals,
            float_errors,
            float_comparisons,
            manual_logs,
            explicit_clones,
            slice_bindings,
            strict_float_sites,
            float_const_comparisons,
            nan_comparisons,
            arithmetic: operations,
            float_arithmetic,
            calls,
            regex_sites,
            dangling_sites,
            template_casts,
            template_fields,
            template_arithmetic,
            derives,
            iter_without_into_iter,
            trait_impls,
            test_scopes,
            explicit_writes,
            invocations,
            opaque,
            option_option,
            public_underscore_fields,
            ref_option_ref,
            borrowed_box,
            box_collection,
            linkedlist,
            vec_box,
            implicit_returns,
            return_and_then,
            rc_buffer,
            redundant_allocations,
            interior_const_declarations,
            interior_const_borrows,
            large_result_errors,
            mutable_key_types,
            unit_result_errors,
            c_void_returns,
            box_default,
            vector_sites,
            memory_sites,
            references,
            renames,
            discards,
            unused_results,
            clonings,
            ownership,
            method_forwarding,
            forwarding,
            borrows,
            volatile_records,
            iterator_filters,
            integer_casts,
            numeric_fallbacks,
            delayed_clones,
            iterator_maps,
            needless_for_each,
            map_or_predicates,
            ascii_comparisons,
            ascii_ranges,
            string_sites,
            string_additions,
            string_add_assignments,
            map_fallbacks,
            macro_map_fallbacks,
            extractions,
            expression_edits,
            none_edits,
            option_projections,
            expect_messages,
            option_transforms,
            or_fun_calls,
            assigning_clones,
            owned_views,
            identity_conversions,
            duplicated_trait_bounds,
            file_options,
            system_calls,
            unwrap_in_result_sites,
            assertions_on_result_states_sites,
            try_err_sites,
            single_call_sites,
            semicolon_sites,
            capacity_zero_sites,
            unused_peekable_sites,
            same_name_method_sites,
            iter_on_single_items_sites,
            iter_on_empty_collections_sites,
            str_to_string_sites,
            missing_trait_methods_sites,
            comparison_chain_sites,
            iter_with_drain_sites,
            while_float_sites,
            manual_instant_elapsed_sites,
            mem_forget_sites,
            filter_map_next_sites,
            string_lit_chars_any_sites,
            filetype_is_file_sites,
            option_as_ref_cloned_sites,
            unused_result_ok_sites,
            exhaustive_items_sites,
            missing_inline_in_public_items_sites,
            rc_mutex_sites,
            error_impl_error_sites,
            inefficient_to_string_sites,
            cmp_owned_sites,
            manual_swap_sites,
            empty_drop_sites,
            let_underscore_untyped_sites,
            panic_in_result_fn_sites,
            deref_methods,
            create_dirs,
            file_extension_comparisons,
            option_if_let_else,
            exits,
            by_value,
            needless_mutable_vec_references,
            stability_sites,
            equatable_lets,
            pattern_type_mismatches,
            underscore_items,
            inert_bindings,
            record_rests,
            underscore_binding_uses,
            object_lifetimes,
            updates,
            unnecessary_struct_initializations,
            records,
            matches,
            unit_patterns,
            reference_matches,
            float_log,
            float_mul_add,
            float_abs,
            redundant_type_annotations,
            float_angles,
            square_addends,
            float_powers,
            imprecise_flops,
            min_ident_chars,
            snake_bindings,
            single_bindings,
            destructuring_matches,
            let_returns,
            boolean_matches,
            reversed_ranges,
            range_offsets,
            overlaps,
            operators,
            masks,
            computing,
            indexing,
            enumerations,
            declarations,
            callings,
            imports: imports.finish(&words),
            wildcard_imports,
            slice_accessors,
            boolean_parameters,
            signatures,
            complexity,
            unused_locals,
            parameters,
            marked_items,
            trailing_arrays,
            format_literals,
            character_casts,
            raw_hashes,
            doc_contracts,
            struct_field_affixes,
            candidates,
            derivable_defaults,
            special_module_names,
            operator_references,
            candidate_details,
            result_wrappers,
            method_sites,
            attribute_candidates,
            requests,
            typed_else,
            diverging_sub_expressions,
            if_let_mutex,
            let_underscore_lock,
            await_holding_lock,
            await_holding_refcell_ref,
            arc_with_non_send_sync,
            readonly_write_lock,
            mut_mutex_lock,
            mutex_atomic,
            iterator_steps,
            scopes,
            written_conditions,
            legacy_rustfmt,
            item_attributes,
            lines: LineIndex::new(parsed.text),
        }
    }
}

impl Extract for File {
    fn extract(parsed: &Parsed<'_>) -> Self {
        Self::extract_inner(parsed, false)
    }

    fn extract_snapshot(parsed: &Parsed<'_>) -> Self {
        Self::extract_inner(parsed, true)
    }
}

impl File {
    pub(crate) fn in_test_scope(&self, range: TextRange) -> bool {
        let index = self
            .test_scopes
            .partition_point(|scope| scope.end() <= range.start());
        self.test_scopes
            .get(index)
            .is_some_and(|scope| scope.contains_range(range))
    }

    pub fn position(&self, offset: TextSize) -> Option<Position> {
        let pos = self
            .lines
            .to_wide(WideEncoding::Utf32, self.lines.try_line_col(offset)?)?;
        Some(Position {
            line: usize::from(TextSize::from(pos.line)).saturating_add(1),
            column: usize::from(TextSize::from(pos.col)).saturating_add(1),
        })
    }
}
