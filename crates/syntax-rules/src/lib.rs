pub mod unused_rounding;
pub mod op_ref;
pub mod derive_partial_eq_without_eq;
pub mod literal_string_with_formatting_args;
pub mod special_module_name;
pub mod tuple_array_conversions;
pub mod ptr_arg;
pub mod unnecessary_mut_passed;
pub mod needless_borrows_for_generic_args;
pub mod owned_cow;
pub mod boxed_local;
pub mod zero_ptr;
pub mod crate_in_macro_def;
pub mod manual_c_str_literals;
pub mod nonstandard_macro_braces;
pub mod macro_metavars_in_unsafe;
mod constant_context;
pub mod unsafe_code;
pub mod undocumented_unsafe_blocks;
pub mod multiple_unsafe_ops_per_block;
pub mod as_conversions;
pub mod as_underscore;
pub mod as_pointer_underscore;
pub mod let_and_return;
pub mod needless_continue;
pub mod deref_addrof;
pub mod needless_borrowed_reference;
pub mod unnecessary_safety_comment;
pub mod needless_question_mark;
mod maybe_flow_support;
pub mod manual_map;
pub mod manual_assert;
pub mod manual_filter;
pub mod question_mark;
pub mod unnecessary_unwrap;
pub mod manual_unwrap_or;
pub mod manual_unwrap_or_default;
pub mod manual_ok_err;
pub mod manual_ok_or;
pub mod unnecessary_unwrap_unchecked;
pub mod needless_return;
pub mod semicolon_inside_block;
pub mod semicolon_outside_block;
mod tail_position;
pub mod collapsible_if;
pub mod msrv;
pub mod needless_lifetimes;
pub mod redundant_field_names;
pub mod redundant_pub_crate;
pub mod redundant_semicolons;
pub mod while_true;
pub mod double_negations;
pub mod deprecated_where_clause_location;
mod written_mutation;
pub mod mut_mut;
pub mod while_immutable_condition;
pub mod discarded_expression;
pub mod no_effect;
pub mod unnecessary_operation;
pub mod needless_late_init;
pub mod diverging_sub_expression;
pub mod short_circuit_statement;
pub mod while_let_loop;
pub mod main_recursion;
pub mod unconditional_recursion;
pub mod only_used_in_recursion;
pub mod mut_range_bound;
pub mod missing_spin_loop;
pub mod manual_while_let_some;
pub mod redundant_closure_call;
pub mod redundant_else;
pub mod non_snake_case;
pub mod min_ident_chars;
pub mod float_log;
pub mod float_mul_add;
pub mod float_abs;
pub mod redundant_type_annotations;
pub mod mismatching_type_param_order;
pub mod float_angle;
pub mod float_powf;
pub mod float_powi;
pub mod imprecise_flops;
pub mod non_camel_case_types;
pub mod non_upper_case_globals;
pub mod non_shorthand_field_patterns;
pub mod too_many_arguments;
pub mod fn_params_excessive_bools;
pub mod too_many_lines;
pub mod cognitive_complexity;
pub mod excessive_nesting;
pub mod type_complexity;
pub mod suspicious_assignment_formatting;
pub mod suspicious_unary_op_formatting;
pub mod suspicious_operation_groupings;
pub mod suspicious_else_formatting;
pub mod possible_missing_else;
pub mod possible_missing_comma;
pub mod empty_line_after_outer_attr;
pub mod empty_line_after_doc_comments;
pub mod attachment_gap;
pub mod operator_spacing;

use ra_ap_syntax::{
    AstNode, NodeOrToken, SyntaxNode, SyntaxToken, TextRange, TextSize,
    ast::{self, HasGenericArgs},
};

fn item_span(node: &SyntaxNode) -> Option<TextRange> {
    let start = node
        .children_with_tokens()
        .find(|element| {
            !element.kind().is_trivia()
                && !ast::Attr::can_cast(element.kind())
                && !ast::DocComment::can_cast(element.kind())
        })?
        .text_range()
        .start();
    Some(TextRange::new(start, node.text_range().end()))
}
pub mod unfulfilled_lint_expectations;
pub mod unreachable_patterns;
pub mod match_overlapping_arm;
pub mod redundant_at_rest_pattern;
pub mod unneeded_field_pattern;
pub mod unneeded_struct_pattern;
pub mod match_ref_pats;
pub mod match_single_binding;
mod pattern_sites;
pub mod infallible_destructuring_match;
pub mod match_bool;
pub mod spellings;
pub mod dead_code;
pub mod dormant_tuple_items;
pub mod unused_imports;
pub mod wildcard_imports;
pub mod unused_variables;
pub mod unused_async;
pub mod unused_async_trait_impl;
pub mod missing_abi;
pub mod async_fn_in_trait;
pub mod unused_parens;
pub mod unused_braces;
pub mod blocks_in_conditions;
pub mod block_scrutinee;
pub mod needless_ifs;
pub mod unused_unit;
pub mod redundant_guards;
pub mod needless_bool_assign;
pub mod needless_return_with_question_mark;
pub mod swap_with_temporary;
pub mod unused_labels;
pub mod unused_doc_comments;
pub mod path_statements;
mod cfg_declarations;
pub mod unexpected_cfgs;
pub mod decimal_bitwise_operands;
pub mod decimal_literal_representation;
pub mod from_str_radix_10;
pub mod legacy_numeric_constants;
pub mod manual_bits;
pub mod enum_clike_unportable_variant;
pub mod enum_glob_use;
pub mod needless_parens_on_range_literals;
pub mod precedence;
pub mod precedence_bits;
pub mod zero_divided_by_zero;

fn spelling(node: &SyntaxNode, expected: &[&str]) -> bool {
    let mut tokens = node
        .descendants_with_tokens()
        .filter_map(NodeOrToken::into_token)
        .filter(|token| !token.kind().is_trivia());
    expected
        .iter()
        .all(|part| tokens.next().is_some_and(|token| token.text() == *part))
        && tokens.next().is_none()
}

mod attribute_arguments;
pub mod allow_attributes;
pub mod allow_attributes_without_reason;
pub mod ignore_without_reason;
pub mod should_panic_without_expect;
pub mod inline_always;
pub mod inline_fn_without_body;
pub mod inline_trait_bounds;
pub mod repr_packed_without_abi;
pub mod deprecated_semver;

fn conditional(node: &SyntaxNode) -> bool {
    node.children().map_while(ast::Attr::cast).any(|attr| {
        matches!(
            attr.meta(),
            Some(ast::Meta::CfgMeta(_) | ast::Meta::CfgAttrMeta(_))
        )
    })
}

pub mod just_underscores_and_digits;
pub mod duplicate_underscore_argument;
pub mod let_with_type_underscore;
pub mod disallowed_names;
pub mod many_single_char_names;
pub mod redundant_pattern;
pub mod tests_outside_test_module;
pub mod redundant_test_prefix;

fn function_body(function: &ast::Fn) -> Option<ast::BlockExpr> {
    if let Some(owner) = function.syntax().parent().and_then(|list| list.parent())
        && ast::Trait::can_cast(owner.kind())
    {
        return None;
    }
    function.body()
}

pub mod bool_comparison;
pub mod boolean_expression;
pub mod double_comparisons;
pub mod needless_bitwise_bool;
pub mod nonminimal_bool;
pub mod overly_complex_bool_expr;
pub mod collapsible_else_if;
pub mod needless_else;
pub mod else_if_without_else;
pub mod if_not_else;
pub mod needless_bool;
pub mod bool_to_int_with_if;
pub mod empty_loop;
pub mod double_parens;

fn without_parens(mut expr: ast::Expr) -> Option<ast::Expr> {
    loop {
        if expr
            .syntax()
            .children()
            .any(|child| ast::Attr::can_cast(child.kind()))
        {
            return None;
        }
        let ast::Expr::ParenExpr(group) = expr else {
            return Some(expr);
        };
        group.r_paren_token()?;
        expr = group.expr()?;
    }
}

fn binds_pattern(branch: &ast::IfExpr) -> bool {
    branch.condition().is_none_or(|condition| {
        condition
            .syntax()
            .descendants()
            .any(|node| ast::LetExpr::can_cast(node.kind()))
    })
}

pub mod deprecated_cfg_attr;
pub mod deprecated_clippy_cfg_attr;
pub mod non_minimal_cfg;
pub mod cfg_not_test;
pub mod attribute_facts;
pub mod duplicated_attributes;
pub mod useless_attribute;
pub mod unnecessary_clippy_cfg;
pub mod blanket_clippy_restriction_lints;
pub mod duplicate_mod;
pub mod mixed_attributes_style;
pub mod no_mangle_with_rust_abi;

pub mod doc_comment_double_space_linebreaks;
pub mod doc_broken_link;
pub mod doc_link_with_quotes;
pub mod doc_markup;
pub mod doc_include_without_cfg;
pub mod doc_markdown;
pub mod doc_lazy_continuation;
pub mod doc_nested_refdefs;
pub mod doc_overindented_list_items;
pub mod doc_paragraphs_missing_punctuation;
pub mod test_attr_in_doctest;
pub mod too_long_first_doc_paragraph;
pub mod doc_suspicious_footnotes;
pub mod documentation;
pub mod doc_contract;
pub mod missing_asserts_for_indexing;
pub mod missing_errors_doc;
pub mod missing_panics_doc;
pub mod missing_safety_doc;
pub mod unnecessary_safety_doc;
pub mod suspicious_doc_comments;
pub mod tabs_in_doc_comments;
pub mod empty_docs;
pub mod four_forward_slashes;
pub mod needless_doctest_main;

pub mod items_after_statements;
pub mod items_after_test_module;
pub mod manual_non_exhaustive;
pub mod partialeq_ne_impl;
pub mod struct_excessive_bools;
pub mod struct_field_names;
pub mod field_scoped_visibility_modifiers;
pub mod default_constructed_unit_structs;
pub mod derivable_impls;
pub mod serde_api;
pub mod builtin_type_shadow;
pub mod unsafe_removed_from_name;
pub mod init_numbered_fields;
pub mod trailing_empty_array;
pub mod disallowed_script_idents;
pub mod shadow_binding;
pub mod shadow_same;
pub mod shadow_reuse;
pub mod shadow_unrelated;

fn is_test_cfg(attr: &ast::Attr) -> bool {
    spelling(attr.syntax(), &["#", "[", "cfg", "(", "test", ")", "]"])
}

fn has_cfg_attribute(node: &SyntaxNode) -> bool {
    node.children()
        .filter_map(ast::Attr::cast)
        .any(|attr| matches!(attr.simple_name().as_deref(), Some("cfg" | "cfg_attr")))
}

fn source_between(source: &str, start: TextSize, end: TextSize) -> Option<&str> {
    source.get(usize::from(start)..usize::from(end))
}

pub mod numeric_token;
pub mod manual_isolate_lowest_one;
pub mod manual_rotate;
mod float_infinities;
pub mod manual_is_finite;
pub mod manual_is_infinite;
pub mod cast_nan_to_int;
pub mod manual_checked_ops;
pub mod neg_cmp_op_on_partial_ord;
pub mod useless_nonzero_new_unchecked;
pub mod digit_grouping;
pub mod mistyped_literal_suffixes;
pub mod mixed_case_hex_literals;
pub mod zero_prefixed_literal;
pub mod inconsistent_digit_grouping;
pub mod unusual_byte_groupings;
pub mod large_digit_groups;
pub mod unreadable_literal;
pub mod separated_literal_suffix;
pub mod unseparated_literal_suffix;
pub mod invalid_regex;
pub mod regex_creation_in_loops;
pub mod regex_pattern;

pub mod almost_complete_range;
pub mod manual_range_patterns;
mod range_literals;
pub mod single_element_loop;
mod range_context;
pub mod range_offset;
pub mod range_minus_one;
pub mod range_plus_one;
pub mod reversed_empty_ranges;

pub mod extra_unused_lifetimes;
pub mod elidable_lifetime_names;
pub mod single_char_lifetime_names;
pub mod multiple_bound_locations;
pub mod needless_arbitrary_self_type;
pub mod needless_maybe_sized;
pub mod redundant_static_lifetimes;
pub mod type_repetition_in_bounds;
pub mod not_unsafe_ptr_arg_deref;
pub mod printed_pointer;
pub mod mut_from_ref;
pub mod nonnull_unchecked_on_box_ptr;
pub mod manual_dangling_ptr;
pub mod from_raw_with_void_ptr;
pub mod function_cast;
pub mod function_item_cast;
pub mod fn_to_numeric_cast;
pub mod fn_to_numeric_cast_any;
pub mod fn_to_numeric_cast_with_truncation;
pub mod cast_enum_constructor;

fn plain_type_name(ty: &ast::Type) -> Option<SyntaxToken> {
    let ast::Type::PathType(path) = ty else {
        return None;
    };
    let path = path.path()?;
    let segment = path.segment()?;
    if path.qualifier().is_some()
        || path.coloncolon_token().is_some()
        || segment.generic_arg_list().is_some()
        || segment.parenthesized_arg_list().is_some()
    {
        return None;
    }
    let name = segment.name_ref()?;
    name.syntax().first_token()
}

fn identifier(token: &SyntaxToken) -> &str {
    let text = token.text();
    let name = text.strip_prefix('\'').unwrap_or(text);
    name.strip_prefix("r#").unwrap_or(name)
}

fn syntax_cast<N: AstNode>(node: &SyntaxNode) -> Option<N> {
    if N::can_cast(node.kind()) {
        N::cast(node.clone())
    } else {
        None
    }
}
pub mod byte_char_slices;
pub mod char_lit_as_u8;
pub mod invisible_characters;
pub mod literal_spelling;
pub mod needless_raw_string_hashes;
pub mod needless_raw_strings;
pub mod non_ascii_literal;
pub mod unicode_not_nfc;
pub mod octal_escapes;

pub mod module_inception;
pub mod needless_pub_self;
pub mod pub_use;
pub mod pub_with_shorthand;
pub mod pub_without_shorthand;
pub mod restricted_visibility;
pub mod single_component_path_imports;
pub mod unnecessary_self_imports;

mod assignment_syntax;
mod assignment_binding;
pub mod almost_swapped;
pub mod self_assignment;
pub mod assign_op_pattern;
pub mod misrefactored_assign_op;
pub mod multi_assignments;
pub mod manual_swap;
pub mod temporary_assignment;
pub mod redundant_locals;
mod assignment_sequence;
pub mod semicolon_if_nothing_returned;
pub mod branches_sharing_code;
pub mod if_same_then_else;
pub mod ifs_same_cond;
pub mod same_functions_in_if_condition;
pub mod never_loop;
pub mod single_match;
pub mod single_match_else;
pub mod collapsible_match;
pub mod needless_match;

pub mod unnested_or_patterns;
pub mod wildcard_in_or_patterns;
pub mod unneeded_wildcard_pattern;
pub mod match_like_matches_macro;
pub mod match_as_ref;
pub mod match_result_ok;
pub mod manual_let_else;
pub mod redundant_pattern_matching;
pub mod toplevel_ref_arg;
pub mod similar_names;
pub mod upper_case_acronyms;
pub mod enum_variant_names;
pub mod inline_modules;
pub mod empty_enums;
pub mod default_union_representation;
pub mod partial_pub_fields;
pub mod ref_patterns;
pub mod question_mark_used;
pub mod suspicious_xor_used_as_pow;
pub mod string_lit_as_bytes;
pub mod impl_trait_in_params;
pub mod inconsistent_struct_constructor;
pub mod unnecessary_wraps;
pub mod empty_enum_variants_with_brackets;
pub mod empty_structs_with_brackets;
pub mod module_name_repetitions;

pub mod method_signature;
pub mod method_types;
pub mod double_must_use;
pub mod len_without_is_empty;
pub mod misnamed_getters;
pub mod must_use_unit;
pub mod new_ret_no_self;
pub mod new_without_default;
pub mod self_named_constructors;
pub mod wrong_self_convention;

pub mod unreachable_code;
pub mod unused_mut;
pub mod irrefutable_let_patterns;
pub mod unused_comparisons;
pub mod for_loops_over_fallibles;

pub mod suspicious_arithmetic_impl;
pub mod suspicious_op_assign_impl;
pub mod impl_hash_borrow_with_str_and_bytes;
pub mod multiple_inherent_impl;
pub mod should_implement_trait;
pub mod type_id_on_box;
pub mod confusing_method_to_numeric_cast;
