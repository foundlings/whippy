//! Lints decided by what a name resolves to.
use ra_ap_syntax::{
    AstNode, AstToken, SyntaxKind, SyntaxNode, TextRange,
    ast::{self, HasArgList, HasAttrs, HasName, HasVisibility},
};
use whippy_clippy_config::settings::Restriction;
use whippy_evidence::{Ask, Span, Want};

#[derive(Clone, Debug)]
pub struct SourceEdit {
    pub range: TextRange,
    pub replacement: String,
}

mod evaluation;
mod synchronization_types;

pub mod filter_map_next;
pub mod string_lit_chars_any;
pub mod drop_bounds;
pub mod create_dir;
pub mod dyn_drop;

pub mod file_options;
pub mod exit;
pub mod if_let_mutex;
pub mod invalid_nan_comparisons;
pub mod implicit_return;
pub mod return_and_then;
pub mod let_underscore_lock;
pub mod await_holding_lock;
pub mod await_holding_refcell_ref;
pub mod arc_with_non_send_sync;
pub mod readonly_write_lock;
pub mod mut_mutex_lock;
pub mod mutex_atomic;
pub mod mutex_integer;
pub mod nonsensical_open_options;
pub mod ineffective_open_options;
pub mod suspicious_open_options;
pub mod non_octal_unix_permissions;
pub mod permissions_set_readonly_false;
pub mod unused_io_amount;
pub mod seek_from_current;
pub mod seek_to_start_instead_of_rewind;
pub mod unbuffered_bytes;
pub mod system_calls;
pub mod crosspointer_transmute;
pub mod unsound_collection_transmute;
pub mod eager_transmute;
pub mod wrong_transmute;
pub mod useless_transmute;
pub mod missing_transmute_annotations;
pub mod transmute_int_to_non_zero;
pub mod transmute_int_to_bool;
pub mod cast_slice_different_sizes;
pub mod transmuting_null;
pub mod transmute_null_to_fn;
pub mod transmute_ptr_to_ptr;
pub mod transmute_ptr_to_ref;
pub mod transmute_bytes_to_str;
pub mod transmutes_expressible_as_ptr_casts;
pub mod swap_ptr_to_ref;
pub mod size_of_in_element_count;
pub mod size_of_ref;
pub mod cast_slice_from_raw_parts;
pub mod zst_offset;
pub mod ptr_as_ptr;
pub mod as_ptr_cast_mut;
pub mod ptr_cast_constness;
pub mod ptr_offset_with_cast;
pub mod ptr_offset_by_literal;
pub mod ptr_eq;
pub mod volatile_composites;
pub mod pointer_site;
pub mod pointers_in_nomem_asm_block;
pub mod strlen_on_c_strings;
pub mod cmp_null;
pub mod cast_enum_truncation;
pub mod cast_abs_to_unsigned;
pub mod unnecessary_cast;
pub mod mismatched_bit_width_type;
pub mod non_zero_suggestions;
pub mod manual_bit_width;
pub mod unnecessary_fallible_conversions;
pub mod incompatible_msrv;
pub mod needless_nonzero_get;
pub mod approx_constant;
pub mod excessive_precision;
pub mod float_equality_without_abs;
pub mod index_refutable_slice;
pub mod expl_impl_clone_on_copy;
pub mod useless_let_if_seq;
pub mod manual_ilog2;
pub mod float_cmp;
pub mod float_cmp_const;
pub mod float_literal;
pub mod lossy_float_literal;
pub mod cast_input;
pub mod cast_lossless;
pub mod cast_possible_truncation;
pub mod cast_possible_wrap;
pub mod cast_precision_loss;
pub mod endian_bytes;
pub mod cast_sign_loss;
pub mod clone_on_copy;
pub mod redundant_clone;
pub mod iter_without_into_iter;
pub mod into_iter_without_iter;
pub mod copy_iterator;
pub mod assigning_clones;
pub mod redundant_closure;
pub mod redundant_closure_for_method_calls;
pub mod needless_borrow;
pub mod needless_update;
pub mod unnecessary_struct_initialization;
pub mod default_numeric_fallback;
pub mod needless_type_cast;
pub mod map_err_ignore;
pub mod map_unwrap_or;
pub mod manual_is_variant_and;
pub mod filter_map_identity;
pub mod flat_map_identity;
pub mod map_flatten;
pub mod needless_collect;
pub mod lines_filter_map_ok;
pub mod suspicious_map;
pub mod manual_try_fold;
pub mod result_filter_map;
pub mod manual_flatten;
pub mod inspect_for_each;
pub mod manual_inspect;
pub mod needless_for_each;
pub mod unnecessary_filter_map;
pub mod unnecessary_find_map;
pub mod filter_map_bool_then;
pub mod map_all_any_identity;
pub mod map_clone;
pub mod infinite_iter;
pub mod iter_kv_map;
pub mod unnecessary_fold;
pub mod iter_count;
pub mod iter_filter;
pub mod iter_filter_is_ok;
pub mod iter_filter_is_some;
pub mod iter_overeager_cloned;
pub mod redundant_iter_cloned;
pub mod iter_next_slice;
pub mod manual_next_back;
pub mod double_ended_iterator_last;
pub mod by_ref_peekable_peek;
pub mod skip_while_next;
pub mod manual_find_map;
pub mod iter_out_of_bounds;
pub mod search_is_some;
pub mod map_identity;
pub mod map_with_unused_argument_over_ranges;
pub mod unused_enumerate_index;
pub mod iterator_map_site;
pub mod bind_instead_of_map;
pub mod map_or_identity;
pub mod option_filter_map;
pub mod option_map_or_none;
pub mod option_transform;
pub mod option_if_let_else;
pub mod option_zip_none;
pub mod if_then_some_else_none;
pub mod expect_fun_call;
pub mod manual_option_zip;
pub mod manual_option_as_slice;
pub mod obfuscated_if_else;
pub mod option_as_ref_deref;
pub mod cmp_owned;
pub mod useless_asref;
pub mod needless_option_as_deref;
pub mod needless_option_take;
pub mod unnecessary_owned_empty_strings;
pub mod partialeq_to_none;
pub mod unnecessary_lazy_evaluations;
pub mod unnecessary_map_or;
pub mod unnecessary_map_or_bool;
pub mod unnecessary_option_map_or_else;
pub mod unnecessary_result_map_or_else;
pub mod or_then_unwrap;
pub mod or_fun_call;
pub mod result_map_or_into_option;
pub mod some_filter;
pub mod unnecessary_map_on_constructor;
pub mod useless_conversion;
pub mod iterator_steps;
pub mod future_site;
pub mod manual_async_fn;
pub mod async_yields_async;
pub mod redundant_async_block;
pub mod let_underscore_future;
pub mod manual_noop_waker;
pub mod waker_clone_wake;
pub mod iter_next_loop;
pub mod explicit_iter_loop;
pub mod explicit_into_iter_loop;
pub mod iter_skip_zero;
pub mod iterator_step_by_zero;
pub mod iter_nth_zero;
pub mod iter_skip_next;
pub mod iter_nth;
pub mod filter_next;
pub mod while_let_on_iterator;
pub mod for_unbounded_range;
pub mod disallowed_methods;
pub mod disallowed_types;
pub mod disallowed_fields;
pub mod await_holding_invalid_type;
pub mod missing_enforced_import_renames;
pub mod option_option;
pub mod ref_option;
pub mod ref_option_ref;
pub mod ref_as_ptr;
pub mod unnecessary_box_returns;
pub mod ref_binding_to_reference;
pub mod large_types_passed_by_value;
pub mod match_wild_err_arm;
pub mod pathbuf_init_then_push;
pub mod fallible_impl_from;
pub mod maybe_infinite_iter;
pub mod cast_ptr_alignment;
pub mod iter_not_returning_iterator;
pub mod return_self_not_must_use;
pub mod naive_bytecount;
pub mod format_collect;
pub mod flat_map_option;
pub mod unnecessary_join;
pub mod path_buf_push_overwrite;
pub mod verbose_file_reads;
pub mod same_length_and_capacity;
pub mod single_option_map;
pub mod coerce_container_to_any;
pub mod mixed_read_write_in_expression;
pub mod significant_drop_in_scrutinee;
pub mod uninhabited_references;
pub mod implicit_hasher;
pub mod missing_fields_in_debug;
pub mod significant_drop_tightening;
pub mod transmute_undefined_repr;
pub mod macro_precision;
pub mod str_clone_into;
pub mod async_debug_mut;
pub mod collect_push;
pub mod borrowed_temporary;
pub mod borrowed_box;
pub mod box_collection;
pub mod collection_is_never_read;
pub mod linkedlist;
pub mod vec_box;
pub mod redundant_allocation;
pub mod rc_buffer;
pub mod borrow_interior_mutable_const;
pub mod declare_interior_mutable_const;
pub mod implied_bounds_in_impls;
pub mod result_large_err;
pub mod mutable_key_type;
pub mod zero_sized_map_values;
pub mod result_unit_err;
pub mod c_void_returns;
pub mod extra_unused_type_parameters;
pub mod large_const_arrays;
pub mod box_default;
pub mod vector;
mod container_type;
pub mod unnecessary_sort_by;
pub mod map_entry;
pub mod field_reassign_with_default;
pub mod for_kv_map;
pub mod iter_over_hash_type;
pub mod iter_cloned_collect;
pub mod manual_clear;
pub mod manual_slice_fill;
pub mod redundant_slicing;
pub mod deref_by_slicing;
pub mod single_range_in_vec_init;
pub mod manual_repeat_n;
pub mod cloned_instead_of_copied;
pub mod default_instead_of_iter_empty;
pub mod chunks_exact_to_as_chunks;
pub mod range_zip_with_len;
pub mod pub_underscore_fields;
pub mod manual_slice_size_calculation;
pub mod same_item_push;
pub mod zero_repeat_side_effects;
pub mod vec_init_then_push;
pub mod reserve_after_initialization;
pub mod vec_resize_to_zero;
pub mod slow_vector_initialization;
pub mod memory_init;
mod written_msrv;
pub mod uninit_vec;
pub mod mem_replace_with_uninit;
pub mod uninit_assumed_init;
pub mod mem_replace_with_default;
pub mod mem_replace_option_with_none;
pub mod mem_replace_option_with_some;
pub mod replace_box;
pub mod manual_take;
pub mod repeat_vec_with_capacity;
pub mod rc_clone_in_vec_init;
pub mod forward_vec;
pub mod useless_vec;
pub mod extend_with_drain;
pub mod drain_collect;
pub mod clear_with_drain;
pub mod written_types;
pub mod dropping_copy_types;
pub mod dropping_references;
pub mod forgetting_copy_types;
pub mod forgetting_references;
pub mod unused_allocation;
pub mod unused_must_use;
pub mod eq_op;
pub mod extraction;
pub mod unnecessary_literal_unwrap;
pub mod panicking_unwrap;
pub mod option_env_forward;
pub mod option_env_unwrap;
pub mod ok_expect;
pub mod err_expect;
pub mod unwrap_or_default;
pub mod bit_mask;
pub mod bad_bit_mask;
pub mod ineffective_bit_mask;
pub mod verbose_bit_mask;
pub mod indexing_slicing;
pub mod out_of_bounds_indexing;
pub mod integer_division;
pub mod integer_division_remainder_used;
pub mod int_plus_one;
pub mod modulo_one;
pub mod assert_is_empty;
pub mod debug_assert_with_mut_call;
mod collection_expression;
pub mod comparison_to_empty;
pub mod get_unwrap;
pub mod std_instead_of_core;
pub mod std_instead_of_alloc;
pub mod std_reexport;
pub mod get_first;
pub mod stable_sort_primitive;
pub mod get_last_with_len;
pub mod len_zero;
pub mod unnecessary_first_then_check;
pub mod unnecessary_get_then_check;
pub mod set_contains_or_insert;
pub mod unnecessary_min_or_max;
pub mod absurd_extreme_comparisons;
pub mod checked_conversions;
pub mod erasing_op;
pub mod identity_op;
pub mod neg_multiply;
pub mod panicking_overflow_checks;
pub mod implicit_saturating_add;
pub mod implicit_saturating_sub;
pub mod redundant_comparisons;
pub mod impossible_comparisons;
pub mod invalid_upcast_comparisons;
pub mod manual_range_contains;
pub mod duration_subsec;
pub mod duration_suboptimal_units;
pub mod unchecked_time_subtraction;
pub mod const_is_empty;
pub mod ip_constant;
pub mod manual_hash_one;
pub mod missing_const_for_thread_local;
mod const_record;
pub mod missing_const_for_fn;
pub mod drop_non_drop;
pub mod forget_non_drop;
pub mod manual_is_multiple_of;
pub mod manual_is_power_of_two;
pub mod manual_rem_euclid;
pub mod manual_div_ceil;
pub mod manual_midpoint;
pub mod modulo_arithmetic;
pub mod manual_saturating_arithmetic;
pub mod manual_abs_diff;
pub mod inverted_saturating_sub;
pub mod manual_clamp;
pub mod min_max;
pub mod operator_site;
mod arithmetic_identity;
mod operator_value;
mod ordered_comparisons;
mod saturating_guard;
pub mod string_slice;
pub mod large_enum_variant;
pub mod let_underscore_must_use;
pub mod match_same_arms;
pub mod equatable_if_let;
pub mod pattern_type_mismatch;
pub mod used_underscore_items;
pub mod no_effect_underscore_binding;
pub mod rest_pattern_accessible_field;
pub mod unnecessary_rest_pattern;
pub mod rest_pat_in_fully_bound_structs;
pub mod used_underscore_binding;
pub mod mod_module_files;
pub mod self_named_module_files;
pub mod wildcard_enum_match_arm;
pub mod match_wildcard_for_single_variants;
pub mod must_use_candidate;
pub mod needless_pass_by_value;
pub mod needless_pass_by_ref_mut;
pub mod ownership_site;
pub mod implicit_clone;
pub mod clone_on_ref_ptr;
pub mod suspicious_to_owned;
pub mod default_trait_access;
pub mod borrow_as_ptr;
pub mod borrow_deref_ref;
pub mod explicit_auto_deref;
pub mod unwrap_in_result;
pub mod assertions_on_result_states;
pub mod try_err;
pub mod single_call_fn;
pub mod unnecessary_semicolon;
pub mod with_capacity_zero;
pub mod unused_peekable;
pub mod same_name_method;
pub mod iterator_calls;
pub mod iter_on_single_items;
pub mod iter_on_empty_collections;
pub mod str_to_string;
pub mod missing_trait_methods;
pub mod comparison_chain;
pub mod iter_with_drain;
pub mod while_float;
pub mod manual_instant_elapsed;
pub mod mem_forget;
pub mod filetype_is_file;
pub mod option_as_ref_cloned;
pub mod unused_result_ok;
pub mod exhaustive_items;
pub mod exhaustive_structs;
pub mod exhaustive_enums;
pub mod missing_inline_in_public_items;
pub mod rc_mutex;
pub mod error_impl_error;
pub mod inefficient_to_string;
pub mod empty_drop;
pub mod let_underscore_untyped;
pub mod panic_in_result_fn;
pub mod explicit_deref_methods;
pub mod unnecessary_to_owned;
pub mod cloned_ref_to_slice_refs;
pub mod needless_as_bytes;
pub mod redundant_as_str;
pub mod single_char_add_str;
pub mod single_char_pattern;
pub mod string_add;
pub mod string_add_assign;
pub mod format_push_string;
pub mod string_extend_chars;
pub mod string_from_utf8_as_bytes;
pub mod sliced_string_as_bytes;
pub mod trim_split_whitespace;
pub mod str_split_at_newline;
pub mod suspicious_splitn;
pub mod needless_splitn;
pub mod manual_split_once;
pub mod manual_ignore_case_cmp;
pub mod case_sensitive_file_extension_comparisons;
pub mod manual_is_ascii_check;
pub mod match_str_case_mismatch;
pub mod collapsible_str_replace;
mod chars_cmp;
pub mod chars_last_cmp;
pub mod chars_next_cmp;
pub mod repeat_once;
pub mod manual_str_repeat;
pub mod manual_string_new;
pub mod string_sites;
pub mod to_digit_is_some;
pub mod is_digit_ascii_radix;
pub mod bytes_count_to_len;
pub mod bytes_nth;
pub mod needless_character_iteration;
pub mod no_effect_replace;
pub mod manual_pattern_char_comparison;
pub mod manual_strip;
pub mod char_indices_as_byte_indices;
pub mod trait_impl;
pub mod trait_duplication_in_bounds;
pub mod non_canonical_clone_impl;
pub mod unnecessary_literal_bound;
pub mod non_canonical_partial_ord_impl;
pub mod derive_ord_xor_partial_ord;
pub mod derived_hash_with_manual_eq;
pub mod to_string_trait_impl;
pub mod from_over_into;
pub mod infallible_try_from;
mod inherent_to_string_common;
pub mod inherent_to_string;
pub mod inherent_to_string_shadow_display;
pub mod manual_pop_if;
pub mod manual_retain;
pub mod manual_memcpy;
pub mod infinite_loop;
pub mod type_names;
pub mod use_self;
pub mod needless_range_loop;
pub mod into_iter_on_ref;
pub mod array_into_iter;
pub mod boxed_slice_into_iter;
pub mod explicit_counter_loop;
pub mod manual_filter_map;
pub mod manual_find;
pub mod manual_contains;
pub mod unit_cmp;
pub mod unit_hash;
pub mod unit_return_expecting_ord;
pub mod unit_arg;
pub mod ignored_unit_patterns;
pub mod let_unit_value;
pub mod option_map_unit_fn;
pub mod result_map_unit_fn;
pub mod map_collect_result_unit;

/// How a name is referred to, which decides where Clippy points.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// A method call, reported from the method name.
    Method,
    /// A path in an expression or a type.
    Path,
    /// A leaf of an import, reported on the whole declaration.
    Import,
}

/// A name a configuration might list.
pub struct Reference {
    pub kind: Kind,
    pub name: String,
    /// The segment before the name in a path.
    pub qualifier: Option<String>,
    /// What the worker resolves.
    pub asked: TextRange,
    /// What a report underlines.
    pub range: TextRange,
    pub(crate) import_as: Option<String>,
    pub(crate) local_msrv: Option<crate::written_msrv::Msrv>,
}

/// A node's range as the compiler sees it: without the comments and attributes
/// the parser attaches in front of it.
fn code_range(node: &SyntaxNode) -> TextRange {
    let start = node
        .children_with_tokens()
        .find(|element| {
            !element.kind().is_trivia()
                && element.kind() != SyntaxKind::ATTR
                && !ast::DocComment::can_cast(element.kind())
        })
        .map_or(node.text_range().start(), |element| {
            element.text_range().start()
        });
    TextRange::new(start, node.text_range().end())
}

pub(crate) fn span(range: TextRange) -> Span {
    Span {
        start: range.start().into(),
        end: range.end().into(),
    }
}

pub(crate) fn ask(range: TextRange, want: Want) -> Ask {
    Ask {
        span: span(range),
        want,
    }
}

impl Reference {
    #[must_use]
    pub fn ask(&self) -> Ask {
        ask(self.asked, Want::Listed)
    }

    #[must_use]
    pub fn definition_ask(&self) -> Ask {
        ask(self.asked, Want::Definition)
    }

    #[must_use]
    pub fn has_local_msrv(&self) -> bool {
        matches!(
            self.local_msrv,
            Some(crate::written_msrv::Msrv::Explicit(..))
        )
    }

    /// Method calls and paths, each path once for every prefix that names something.
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        if let Some(call) = ast::MethodCallExpr::cast(node.clone()) {
            let name = call.name_ref()?;
            return Some(Self {
                kind: Kind::Method,
                name: name.text().to_string(),
                qualifier: None,
                asked: node.text_range(),
                range: TextRange::new(name.syntax().text_range().start(), node.text_range().end()),
                import_as: None,
                local_msrv: (name.text() == "is_none_or")
                    .then(|| crate::written_msrv::inherited(node))
                    .flatten(),
            });
        }
        let path = ast::Path::cast(node.clone())?;
        let name = path.segment()?.name_ref()?.text().to_string();
        let import = node.ancestors().find_map(ast::Use::cast);
        let (kind, range, import_as) = match import {
            None => (Kind::Path, node.text_range(), None),
            Some(import) => {
                // Only the path a leaf imports, not its prefixes.
                let tree = ast::UseTree::cast(node.parent()?)?;
                if tree.use_tree_list().is_some() || tree.star_token().is_some() {
                    return None;
                }
                let alias = tree.rename().and_then(|rename| {
                    if rename.underscore_token().is_some() {
                        Some(String::from("_"))
                    } else {
                        rename.name().map(|name| name.text().to_string())
                    }
                });
                (Kind::Import, code_range(import.syntax()), alias)
            },
        };
        let qualifier = path
            .qualifier()
            .and_then(|qualifier| qualifier.segment())
            .and_then(|segment| segment.name_ref())
            .map(|name| name.text().to_string());
        Some(Self {
            kind,
            name,
            qualifier,
            asked: node.text_range(),
            range,
            import_as,
            local_msrv: None,
        })
    }
}

/// The names under which a listed path can be written in one file.
pub struct Spellings<'a> {
    /// Each listed name and, for an associated item, its type.
    listed: Vec<(Option<&'a str>, &'a str)>,
    renames: &'a [(String, String)],
}

impl<'a> Spellings<'a> {
    /// `renames` are the file's `use a as b` pairs.
    #[must_use]
    pub fn new(
        restrictions: impl Iterator<Item = &'a Restriction>,
        renames: &'a [(String, String)],
    ) -> Self {
        let listed = restrictions
            .filter_map(|restriction| {
                let mut segments = restriction.path.rsplit("::");
                let name = segments.next()?;
                let owner = segments
                    .next()
                    .filter(|owner| owner.starts_with(char::is_uppercase));
                Some((owner, name))
            })
            .collect();
        Self { listed, renames }
    }

    /// Whether `written` names `listed`, directly or through a rename here.
    fn names(&self, written: &str, listed: &str) -> bool {
        written == listed
            || self
                .renames
                .iter()
                .any(|(from, to)| from == listed && to == written)
    }

    /// An associated item written as a path has to show its type, or every
    /// `new` would be asked about.
    #[must_use]
    pub fn could_name(&self, reference: &Reference) -> bool {
        self.listed.iter().any(|&(owner, name)| {
            self.names(&reference.name, name)
                && match (reference.kind, owner, &reference.qualifier) {
                    (Kind::Path, Some(owner), Some(qualifier)) => {
                        qualifier == "Self" || self.names(qualifier, owner)
                    },
                    (Kind::Path, Some(_), None) => false,
                    (Kind::Method | Kind::Import, _, _) | (Kind::Path, None, _) => true,
                }
        })
    }
}

/// The `use a as b` pair a node declares.
#[must_use]
pub fn rename(node: &SyntaxNode) -> Option<(String, String)> {
    let tree = ast::UseTree::cast(node.clone())?;
    let alias = tree.rename()?.name()?.text().to_string();
    let original = tree.path()?.segment()?.name_ref()?.text().to_string();
    Some((original, alias))
}

/// `let _ = value;`, the statement and what it discards.
#[derive(Clone, Copy)]
pub struct Discard {
    pub range: TextRange,
    pub value: TextRange,
}

impl Discard {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let statement = ast::LetStmt::cast(node.clone())?;
        if !matches!(statement.pat()?, ast::Pat::WildcardPat(_)) {
            return None;
        }
        Some(Self {
            range: code_range(node),
            value: statement.initializer()?.syntax().text_range(),
        })
    }
}

/// A parameter written with an owned-looking type, where a report would point.
#[derive(Clone, Copy)]
pub struct ByValue {
    /// The type as written.
    pub range: TextRange,
    pub binding: TextRange,
}

/// A type that is visibly a reference, a pointer or a primitive needs no question.
fn visibly_cheap(ty: &ast::Type) -> bool {
    let text = ty.syntax().text().to_string();
    matches!(
        ty,
        ast::Type::RefType(_) | ast::Type::PtrType(_) | ast::Type::FnPtrType(_)
    ) || matches!(
        text.as_str(),
        "bool"
            | "char"
            | "u8"
            | "u16"
            | "u32"
            | "u64"
            | "u128"
            | "usize"
            | "i8"
            | "i16"
            | "i32"
            | "i64"
            | "i128"
            | "isize"
            | "f32"
            | "f64"
            | "()"
    )
}

impl ByValue {
    /// The parameters of a function whose signature its author chooses: a free
    /// function or an inherent method, with the Rust ABI and no procedural
    /// macro around it.
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Vec<Self> {
        let Some(function) = ast::Fn::cast(node.clone()) else {
            return Vec::new();
        };
        let owner = node.parent().and_then(|list| list.parent());
        let chosen = match owner {
            Some(owner) => {
                !ast::Trait::can_cast(owner.kind())
                    && ast::Impl::cast(owner).is_none_or(|block| block.trait_().is_none())
            },
            None => true,
        };
        let foreign = function.abi().is_some_and(|abi| {
            abi.abi_string()
                .is_none_or(|text| text.syntax().text() != "\"Rust\"")
        });
        let procedural = function
            .attrs()
            .any(|attribute| attribute.syntax().text().to_string().contains("proc_macro"));
        let deferred = function.async_token().is_some();
        if !chosen || foreign || procedural || deferred || function.body().is_none() {
            return Vec::new();
        }
        function
            .param_list()
            .into_iter()
            .flat_map(|list| list.params())
            .filter_map(|parameter| {
                let ast::Pat::IdentPat(binding) = parameter.pat()? else {
                    return None;
                };
                let ty = parameter.ty()?;
                // A leading underscore says the value is meant to be dropped here.
                if binding
                    .name()
                    .is_some_and(|name| name.text().starts_with('_'))
                    || binding.mut_token().is_some()
                    || binding.ref_token().is_some()
                    || visibly_cheap(&ty)
                {
                    return None;
                }
                Some(Self {
                    range: ty.syntax().text_range(),
                    binding: binding.syntax().text_range(),
                })
            })
            .collect()
    }
}

/// A directly named mutable-reference parameter in a function with a written body.
#[derive(Clone, Copy)]
pub struct NeedlessMutableVecReference {
    /// The written parameter type, used as the diagnostic range.
    pub range: TextRange,
    /// The binding queried for resolved type and use evidence.
    pub binding: TextRange,
}

impl NeedlessMutableVecReference {
    /// Candidate parameters in private synchronous free functions and inherent methods.
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Vec<Self> {
        let Some(function) = ast::Fn::cast(node.clone()) else {
            return Vec::new();
        };
        let owner = node.parent().and_then(|list| list.parent());
        let chosen = match owner {
            Some(owner) => {
                !ast::Trait::can_cast(owner.kind())
                    && ast::Impl::cast(owner).is_none_or(|block| block.trait_().is_none())
            },
            None => true,
        };
        if !chosen
            || function.abi().is_some()
            || function
                .attrs()
                .any(|attribute| attribute.syntax().text().to_string().contains("proc_macro"))
            || function.async_token().is_some()
            || function.visibility().is_some()
            || function.body().is_none()
        {
            return Vec::new();
        }
        function
            .param_list()
            .into_iter()
            .flat_map(|list| list.params())
            .filter_map(|parameter| {
                let ast::Pat::IdentPat(binding) = parameter.pat()? else {
                    return None;
                };
                let ast::Type::RefType(reference) = parameter.ty()? else {
                    return None;
                };
                reference.mut_token()?;
                let name = binding.name()?;
                if name.text().trim_start_matches("r#").starts_with('_')
                    || binding.mut_token().is_some()
                {
                    return None;
                }
                Some(Self {
                    range: reference.syntax().text_range(),
                    binding: binding.syntax().text_range(),
                })
            })
            .collect()
    }
}

/// A `match` with more than one arm.
#[derive(Clone, Copy)]
pub struct Matching {
    pub range: TextRange,
}

impl Matching {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let matching = ast::MatchExpr::cast(node.clone())?;
        (matching.match_arm_list()?.arms().count() > 1).then(|| Self {
            range: node.text_range(),
        })
    }
}

/// A public function that returns something and carries no `must_use` of its own.
#[derive(Clone, Copy)]
pub struct Computing {
    pub name: TextRange,
}

impl Computing {
    /// Everything the source alone decides; reachability and types are asked.
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let function = ast::Fn::cast(node.clone())?;
        let public = function
            .visibility()
            .is_some_and(|visibility| visibility.syntax().text() == "pub");
        let in_trait = node
            .parent()
            .and_then(|list| list.parent())
            .is_some_and(|owner| {
                ast::Trait::can_cast(owner.kind())
                    || ast::Impl::cast(owner).is_some_and(|block| block.trait_().is_some())
            });
        let decided = function.attrs().any(|attribute| {
            let text = attribute.syntax().text().to_string();
            ["must_use", "no_mangle", "export_name", "proc_macro"]
                .iter()
                .any(|word| text.contains(word))
        });
        let returns = function
            .ret_type()
            .and_then(|written| written.ty())
            .is_some_and(|ty| !matches!(ty.syntax().text().to_string().as_str(), "()" | "!"));
        if !public || in_trait || decided || !returns || function.async_token().is_some() {
            return None;
        }
        Some(Self {
            name: function.name()?.syntax().text_range(),
        })
    }
}

/// An enum with at least two variants that no attribute macro rewrites.
#[derive(Clone, Copy)]
pub struct Enumeration {
    /// The whole node, which is what the worker is asked about.
    pub asked: TextRange,
    pub range: TextRange,
}

impl Enumeration {
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<Self> {
        let written = ast::Enum::cast(node.clone())?;
        let rewritten = written.attrs().any(|attribute| {
            // A tool-qualified lint name is an argument, not an attribute macro.
            if matches!(
                attribute.simple_name().as_deref(),
                Some("allow" | "expect" | "warn" | "deny" | "forbid")
            ) {
                return false;
            }
            attribute
                .meta()
                .is_some_and(|meta| meta.syntax().text().to_string().contains("::"))
        });
        let variants = written.variant_list()?.variants().count();
        (variants > 1 && !rewritten).then(|| Self {
            asked: node.text_range(),
            range: code_range(node),
        })
    }
}

/// A call of a path with one argument, which might be `drop` under some name.
#[derive(Clone, Copy)]
pub struct Calling {
    pub range: TextRange,
    pub drop_exempt_match_arm: bool,
}

impl Calling {
    /// Retain one-argument path calls until the file's aliases are known.
    #[must_use]
    pub fn lower(node: &SyntaxNode) -> Option<(String, Self)> {
        let call = ast::CallExpr::cast(node.clone())?;
        let ast::Expr::PathExpr(callee) = call.expr()? else {
            return None;
        };
        let name = callee.path()?.segment()?.name_ref()?.text().to_string();
        (call.arg_list()?.args().count() == 1).then(|| {
            let side_effecting_argument = call.arg_list().is_some_and(|arguments| {
                arguments.args().any(|argument| {
                    argument.syntax().descendants().any(|descendant| {
                        ast::CallExpr::can_cast(descendant.kind())
                            || ast::MethodCallExpr::can_cast(descendant.kind())
                            || ast::MacroExpr::can_cast(descendant.kind())
                            || ast::BinExpr::can_cast(descendant.kind())
                            || ast::IndexExpr::can_cast(descendant.kind())
                            || ast::AwaitExpr::can_cast(descendant.kind())
                            || ast::TryExpr::can_cast(descendant.kind())
                            || ast::BlockExpr::can_cast(descendant.kind())
                            || ast::IfExpr::can_cast(descendant.kind())
                            || ast::MatchExpr::can_cast(descendant.kind())
                    })
                })
            });
            (
                name,
                Self {
                    range: node.text_range(),
                    drop_exempt_match_arm: side_effecting_argument
                        && node
                            .parent()
                            .is_some_and(|parent| ast::MatchArm::can_cast(parent.kind())),
                },
            )
        })
    }
}
