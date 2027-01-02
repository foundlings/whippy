mod string_facts;
mod standard_trait;
mod mutex_atomic;
mod operator_reference;
mod regex_pattern;
mod answer;
mod adt_type_parameter_names;
mod same_boolean_constructor;
mod diverging_call;
mod ascii_receiver;
mod pointer_pairs;
mod range_argument;
mod wrapped_pointer;
mod eager_transmute;
mod pointers;
mod print_dbg;
mod printed_pointer;
mod standard_assign_operator;
mod unsafe_arguments;
mod unsafe_assembly;
mod unsafe_generated;
mod unsafe_operations;
mod unsafe_projections;
mod unchecked_sibling;
mod ptr_as_ptr;
mod borrow_match;
mod borrow_pattern;
mod borrow_receiver;
mod const_borrow;
mod const_borrow_value;
mod cell_initializer;
mod copy_clone;
mod cloned_copy_item;
mod assigning_clone;
mod equal_assertions;
mod equal_operands;
mod epsilon;
mod assertion_division;
mod assertion_constant;
mod explicit_write;
mod macro_operand;
mod assertion_condition;
mod assertion_emptiness;
mod debug_assert_mutation;
mod predicate_negation;
mod collection_use;
mod collection_write_only;
mod mutable_key_fields;
mod length_comparison;
mod integer_bound;
mod legacy_numeric;
mod constant;
mod const_is_empty;
mod const_evaluatable;
mod time_duration;
mod integer_boundary;
mod primitive_nan;
mod consumption;
mod needless_pass_by_ref_mut;
mod parameter;
mod stability;
mod stable_macro;
mod stable_method;
mod stable_path;
mod equatable_if_let;
mod pattern_type_mismatch;
mod used_underscore_items;
mod no_effect_underscore_binding;
mod record_assignment;
mod unnecessary_rest_pattern;
mod underscore_binding;
mod value_bounds;
mod variants;
mod candidate;
mod redundant_pub_crate;
mod redundant_type_annotation;
mod initialization;
mod documentation;
mod cast_limits;
mod cast_operand;
mod clear_with_drain;
mod manual_slice_fill;
mod function_pointer_cast;
mod function_item_cast;
mod tuple_array_bindings;
mod tuple_array_conversion;
mod trait_result_cast;
mod unnecessary_cast;
mod c_string_length;
mod cast_sign;
mod same_arms;
mod wildcard;
mod pattern_shape;
mod trait_parameter_name;
mod float_accuracy;
mod implied_bounds;
mod matches_calls;
mod float_clamp;
mod float_hypot;
mod float_log;
mod float_mul_add;
mod float_abs;
mod index_refutable_slice;
mod expl_impl_clone_on_copy;
mod float_cmp;
mod pointer_format;
mod float_cmp_const;
mod float_assertions;
mod float_angle;
mod float_powi;
mod float_power;
mod debug_display;
mod definition;
mod file_io;
mod float_infinities;
mod forwarding;
mod forwarding_deref;
mod forwarding_regions;
mod static_fallback;
mod method_forwarding;
mod enum_cast;
mod redundant_raw_pointer_cast;
mod derives;
mod expansion;
mod listed;
mod macro_scope;
mod resolved;
mod dropping_references;
mod forgetting_copy_types;
mod forgetting_references;
mod unused_allocation;
mod zero_sized_map_values;
mod unnecessary_box_returns;
mod ref_binding_to_reference;
mod nonnull_identity;
mod large_types_passed_by_value;
mod match_wild_err_arm;
mod pathbuf_init_then_push;
mod fallible_impl_from;
mod maybe_infinite_iter;
mod cast_ptr_alignment;
mod iter_not_returning_iterator;
mod return_self_not_must_use;
mod naive_bytecount;
mod format_collect;
mod flat_map_option;
mod unnecessary_join;
mod path_buf_push_overwrite;
mod verbose_file_reads;
mod single_option_map;
mod coerce_container_to_any;
mod significant_drop_in_scrutinee;
mod uninhabited_references;
mod implicit_hasher;
mod missing_fields_in_debug;
mod significant_drop_tightening;
mod transmute_undefined_repr;
mod generic_result_error;
mod macro_precision;
mod str_clone_into;
mod async_debug_mut;
mod forward_format;
mod forward_vec;
mod forwarded;
mod collect_push;
mod borrowed_temporary;
mod written_types;
mod public_underscore_field;
mod boxed_defaults;
mod eager_deref;
mod eager_fallback;
mod vector;
mod slice_vec_collect;
mod useless_vec;
mod reach;
mod record_update;
mod unnecessary_struct_initialization;
mod view;
mod parallel;
mod trace;
mod thread_local_const;
mod types;
mod unit_result;
mod non_borrowing_call_outputs;
mod template;
mod template_cast;
mod iter_without_into_iter;
mod into_iter_without_iter;
mod trait_impls;
mod trait_bound_duplicates;
mod formatting_borrow;
mod unsigned;
mod inference;
mod nullary_consumer;
mod numeric_fallback;
mod integer_cast_target;
mod dormant_tuple_item;
mod numeric_vector;
mod numeric_parameter;
mod identity;
mod identity_match;
mod fallback_borrow;
mod needless_borrow;
mod temporary_generic_borrow;
mod implicit_clone;
mod clone_on_ref_ptr;
mod default_equivalent_borrow;
mod default_equivalent_constructor;
mod default_trait_access;
mod default_field_update;
mod borrow_deref_ref;
mod explicit_auto_deref;
mod unwrap_in_result;
mod assertions_on_result_states;
mod try_err;
mod single_call_fn;
mod unused_peekable;
mod same_name_method;
mod iter_on_single_items;
mod iter_on_empty_collections;
mod str_to_string;
mod missing_trait_methods;
mod comparison_chain;
mod iter_with_drain;
mod while_float;
mod manual_instant_elapsed;
mod error_impl_error;
mod inefficient_to_string;
mod swap_place;
mod mem_forget;
mod let_underscore_untyped;
mod panic_in_result_fn;
mod explicit_deref_method;
mod borrowed_loop_adapter;
mod opaque_tail_ownership;
mod boxed_string_argument;
mod custom_string_ownership;
mod slice_ownership_iteration;
mod set_key_ownership;
mod unnecessary_to_owned;
mod utf8_ownership;
mod cloned_ref_to_slice_refs;
mod needless_question_mark;
mod error_mapping;
mod macro_map_fallback;
mod mismatched_bit_width;
mod non_zero_conversion;
mod map_fallback;
mod map_or_predicate;
mod map_key;
mod map_result;
mod standard_item;
mod compound_result_unwrap;
mod ordered_projection;
mod projected_borrow;
mod slice_deref;
mod slice_bytes;
mod owned_comparison;
mod expression_relation;
mod useless_asref;
mod needs_drop;
mod shared_if_branches;
mod equivalent_if_branches;
mod shared_match_tail;
mod extraction;
mod future_check;
mod literal_extraction;
mod checked_unwrap;
mod panicking_extraction;
mod builtin_option_env;
mod option_env_forward;
mod debug_discarded_variant;
mod default_fallback;
mod written_msrv;
mod manual_pop_if;
mod manual_memcpy;
mod bounded_range_index;
mod sort_keys;
mod infinite_loop;
mod loop_macro;
mod use_self;
mod trait_use_self;
mod expression_use_self;
mod recursive_use_self;
mod indexing;
mod iterator_argument;
mod iterator_obligation;
mod iterator_identity;
mod iter_out_of_bounds;
mod iterator_filter;
mod volatile_record;
mod iterator_maps;
mod needless_collect;
mod adapter_flow;
mod predicate_map;
mod enumerate_discard;
mod map_cloning;
mod option_map_unit_fn;
mod question_mark_if_let;
mod option_mapping;
mod iterator_steps;
mod into_iter_adjustment;
mod for_unbounded_range;
mod while_let_on_iterator;
mod subgraph;
mod snapshot;
mod target_views;
mod session;
mod revision;
mod retention;
mod reuse;
mod inputs;
mod reply_cache;
use std::{
    io::{self, BufRead, Write},
    path::Path,
};
use whippy_evidence::{Query, Response, Gap, WorkspaceFeatures};

/// This machine runs the gate beside the scan.
const THREADS: usize = 4;

fn main() -> anyhow::Result<()> {
    let root = std::env::args_os()
        .nth(1)
        .ok_or_else(|| anyhow::anyhow!("missing workspace"))?;
    let members = std::env::args_os()
        .skip(2)
        .map(|name| {
            name.into_string()
                .map_err(|name| anyhow::anyhow!("non UTF-8 package name {name:?}"))
        })
        .collect::<anyhow::Result<Vec<_>>>()?;
    if let Some(names) = root.to_str().and_then(|flag| flag.strip_prefix("--reach=")) {
        return explain(
            names,
            &members,
            io::stdin().lock(),
            &mut io::stdout().lock(),
        );
    }
    if let [flag, selected @ ..] = members.as_slice()
        && flag == "--inference"
    {
        return inference::probe(
            Path::new(&root),
            selected,
            io::stdin().lock(),
            &mut io::stdout().lock(),
        );
    }
    if let [flag] = members.as_slice()
        && flag == "--session"
    {
        return session::run(
            Path::new(&root),
            io::stdin().lock(),
            &mut io::stdout().lock(),
        );
    }
    serve(
        Path::new(&root),
        &members,
        io::stdin().lock(),
        &mut io::stdout().lock(),
    )
}

/// `--reach=target,target macro...` reads source paths on stdin and says why each
/// macro would be expanded.
fn explain(
    targets: &str,
    macros: &[String],
    input: impl BufRead,
    out: &mut impl Write,
) -> anyhow::Result<()> {
    let texts = input
        .lines()
        .map(|path| anyhow::Ok(std::fs::read_to_string(path?)?))
        .collect::<anyhow::Result<Vec<_>>>()?;
    let names = targets.split(',').map(str::to_owned).collect();
    let reach = reach::Reach::build(
        &whippy_evidence::Targets {
            names,
            ..Default::default()
        },
        texts.iter().map(String::as_str),
    );
    for name in macros {
        writeln!(out, "{name} {:?}", reach.why(name))?;
    }
    Ok(())
}

fn threads() -> anyhow::Result<usize> {
    match std::env::var("WHIPPY_THREADS") {
        Ok(text) => Ok(text.parse()?),
        Err(std::env::VarError::NotPresent) => Ok(THREADS),
        Err(error) => Err(error.into()),
    }
}

fn serve(
    root: &Path,
    members: &[String],
    mut input: impl BufRead,
    out: &mut impl Write,
) -> anyhow::Result<()> {
    let start = std::time::Instant::now();
    let mut snapshot = if let [flag, names @ ..] = members
        && flag == "--graph"
    {
        let mut data = Vec::new();
        input.read_until(b'\n', &mut data)?;
        let graph = serde_json::from_slice(&data)?;
        let seed = reuse::Seed::for_process()?;
        let mut loaded = snapshot::Snapshot::configured(root, names, Some(graph))?;
        loaded.set_cache(seed.as_ref(), &data, names)?;
        loaded
    } else {
        let (features, selected) = match members.split_first() {
            Some((flag, names)) if flag == "--no-default-features" => {
                (WorkspaceFeatures::NoDefault, names)
            },
            _ => (WorkspaceFeatures::Default, members),
        };
        snapshot::Snapshot::load_with_features(root, selected, features)?
    };
    trace::phase(start, "project loaded");
    // Every question is read before the first reply, so queries can run together.
    let mut queries = Vec::new();
    let mut valid = Vec::new();
    for line in input.lines() {
        match serde_json::from_str::<Query>(&line?) {
            Ok(query) => {
                queries.push(query);
                valid.push(true);
            },
            Err(_malformed) => valid.push(false),
        }
    }
    let mut answers = snapshot.observe_all(&queries, threads()?)?.into_iter();
    for is_query in valid {
        let response = if is_query {
            answers
                .next()
                .ok_or_else(|| anyhow::anyhow!("missing answer"))?
        } else {
            Response::Unavailable {
                gap: Gap::InvalidRequest,
            }
        };
        serde_json::to_writer(&mut *out, &response)?;
        writeln!(out)?;
    }
    out.flush()?;
    Ok(())
}
#[cfg(test)]
#[path = "tests/serve.rs"]
mod tests;
#[cfg(test)]
#[path = "tests/debug_assert_mutation.rs"]
mod debug_assert_mutation_tests;
#[cfg(test)]
#[path = "tests/arithmetic_side_effects.rs"]
mod arithmetic_tests;
#[cfg(test)]
#[path = "tests/float_arithmetic.rs"]
mod float_arithmetic_tests;
#[cfg(test)]
#[path = "tests/expansion.rs"]
mod expansion_tests;
#[cfg(test)]
#[path = "tests/variants.rs"]
mod variants_tests;
#[cfg(test)]
#[path = "tests/formatting_borrow.rs"]
mod formatting_borrow_tests;
#[cfg(test)]
#[path = "tests/copy_iterator.rs"]
mod copy_iterator_tests;
#[cfg(test)]
#[path = "tests/manual_assert_eq.rs"]
mod manual_assert_eq_tests;
#[cfg(test)]
#[path = "tests/unnecessary_to_owned.rs"]
mod unnecessary_to_owned_tests;
#[cfg(test)]
#[path = "tests/function_item_cast.rs"]
mod function_item_cast_tests;
#[cfg(test)]
#[path = "tests/underscore_binding.rs"]
mod underscore_binding_tests;
#[cfg(test)]
#[path = "tests/tuple_array_conversion.rs"]
mod tuple_array_conversion_tests;

#[cfg(test)]
#[path = "tests/expl_impl_clone_on_copy.rs"]
mod expl_impl_clone_on_copy_tests;
