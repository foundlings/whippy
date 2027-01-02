//! Findings and coverage gaps produced from each active source occurrence.
use std::{
    collections::{BTreeSet, HashMap},
    path::Path,
};
use ra_ap_syntax::TextRange;
use whippy_attributes::Selection;
use whippy_evidence::{Answer, Location, Skipped, Want};
use crate::{
    diagnostic::{self, Code, Diagnostic},
    methods::Observations,
    policy::Gap,
    source_policy::{Active, Checked},
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Occurrences {
    Compact,
    Target,
}

enum Emitted<'a> {
    Compact(HashMap<FindingKey<'a>, whippy_targets::Mode>),
    Target,
}

pub(crate) fn append<'a>(
    root: &Path,
    items: impl Iterator<Item = &'a Active<'a>> + Clone,
    observations: &Observations,
    occurrences: Occurrences,
    native: &mut crate::native::Native,
    gaps: &mut BTreeSet<Gap>,
    diagnostics: &mut Vec<Diagnostic>,
) {
    let mut emitted = match occurrences {
        Occurrences::Compact => Emitted::Compact(HashMap::new()),
        Occurrences::Target => Emitted::Target,
    };
    let mut skipped = BTreeSet::new();
    let mut missing = BTreeSet::new();
    for item in items.clone() {
        let file = &item.source.facts;
        if item.source.activation == whippy_modules::Activation::DisabledByInnerCfg {
            if matches!(item.checked, Checked::Whole) {
                for condition in &item.conditions {
                    emit(
                        root,
                        item,
                        &condition.candidate,
                        Site::Condition(condition.owner),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            continue;
        }
        if native.enabled()
            && matches!(item.checked, Checked::Whole)
            && let Err(error) = native.visit(root, item, observations, |lint, row| {
                let range = TextRange::new(row.start.into(), row.end.into());
                if !item.includes(range) {
                    return;
                }
                let candidate = whippy_candidate::Candidate {
                    lint,
                    range,
                    message: "native lint",
                };
                let site = match row.fix {
                    whippy_lint_api::Fix::None => Site::PrimaryMessage(&row.message),
                    whippy_lint_api::Fix::MachineApplicable => {
                        Site::SourceEdit(&row.message, &row.replacement)
                    },
                    whippy_lint_api::Fix::MaybeIncorrect => {
                        Site::PrimaryReviewEdit(&row.message, &row.replacement)
                    },
                };
                emit(root, item, &candidate, site, diagnostics, &mut emitted);
            })
        {
            gaps.insert(Gap::NativeLint {
                path: item.visit.path.clone(),
                message: error.to_string(),
            });
        }
        if matches!(item.source.origin, whippy_modules::Origin::Root) {
            for (candidate, cfg) in &file.special_module_names {
                if item.includes(candidate.range)
                    && matches!(
                        cfg.select(&item.visit.target.options),
                        Ok(Selection::Active(paths)) if paths.is_empty()
                    )
                {
                    emit(
                        root,
                        item,
                        candidate,
                        Site::Crate,
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
        }
        let source_site = |candidate: &whippy_candidate::Candidate| {
            if candidate.lint.name == whippy_syntax_rules::wildcard_imports::LINT.name
                && let Some(text) = file.wildcard_imports.local_edit(candidate.range)
            {
                return Site::SourceEdit(candidate.message, text);
            }
            if candidate.lint.name == whippy_syntax_rules::suspicious_operation_groupings::LINT.name
                && let Some(edit) = file
                    .expression_edits
                    .get(&(candidate.lint.name, candidate.range))
            {
                return Site::PrimaryReviewEdit(candidate.message, edit);
            }
            // rustc buffers this early format lint at crate scope.
            if candidate.lint.name == whippy_resolved_rules::vec_box::LINT.name
                && let Some(site) = file
                    .vec_box
                    .iter()
                    .find(|site| site.range == candidate.range)
            {
                Site::UnspecifiedEdit(&site.replacement)
            } else if candidate.lint.name
                == whippy_invocation_rules::named_arguments_used_positionally::LINT.name
            {
                Site::Crate
            } else if candidate.lint.name
                == whippy_syntax_rules::default_constructed_unit_structs::LINT.name
                && let Some((span, edits)) = file.unit_default_edits.get_key_value(&candidate.range)
            {
                Site::ChangesWithPrimarySpans {
                    spans: std::slice::from_ref(span),
                    edits,
                    message: candidate.message,
                }
            } else if candidate.lint.name == whippy_resolved_rules::ref_as_ptr::LINT.name
                && let Some(edit) = file
                    .reference_cast_edits
                    .iter()
                    .find(|edit| edit.cast == candidate.range)
            {
                Site::ChangesWithPrimarySpans {
                    spans: std::slice::from_ref(&edit.cast),
                    edits: std::slice::from_ref(&edit.edit),
                    message: candidate.message,
                }
            } else if matches!(
                candidate.lint.name,
                name if name == whippy_resolved_rules::trait_duplication_in_bounds::LINT.name
                    || name == whippy_resolved_rules::map_with_unused_argument_over_ranges::LINT.name
                    || name == whippy_invocation_rules::function_item_references::LINT.name
                    || name == whippy_invocation_rules::use_debug::LINT.name
                    || name == whippy_invocation_rules::pointer_format::LINT.name
                    || name == whippy_resolved_rules::c_void_returns::LINT.name
                    || name == whippy_resolved_rules::collection_is_never_read::LINT.name
                    || name == whippy_resolved_rules::mutable_key_type::LINT.name
                    || name == whippy_resolved_rules::result_large_err::LINT.name
                    || name == whippy_syntax_rules::needless_borrows_for_generic_args::LINT.name
                    || name == whippy_resolved_rules::system_calls::zombie_processes::LINT.name
                    || name == whippy_resolved_rules::format_push_string::LINT.name
                    || name == whippy_resolved_rules::return_and_then::LINT.name
                    || name == whippy_resolved_rules::iter_over_hash_type::LINT.name
                    || name == whippy_resolved_rules::if_then_some_else_none::LINT.name
                    || name == whippy_resolved_rules::explicit_iter_loop::LINT.name
                    || name == whippy_syntax_rules::tests_outside_test_module::LINT.name
                    || name == whippy_syntax_rules::partial_pub_fields::LINT.name
                    || name == whippy_syntax_rules::inline_modules::LINT.name
                    || name == whippy_syntax_rules::empty_enums::LINT.name
                    || name == whippy_syntax_rules::unnecessary_wraps::LINT.name
                    || name == whippy_syntax_rules::must_use_unit::LINT.name
                    || name == whippy_syntax_rules::new_ret_no_self::LINT.name
                    || name == whippy_syntax_rules::default_union_representation::LINT.name
                    || name == whippy_syntax_rules::needless_match::LINT.name
                    || name == whippy_resolved_rules::arc_with_non_send_sync::LINT.name
                    || name == whippy_resolved_rules::no_effect_replace::LINT.name
                    || name == whippy_resolved_rules::suspicious_map::LINT.name
                    || name == whippy_resolved_rules::partialeq_to_none::LINT.name
                    || name == whippy_syntax_rules::question_mark_used::LINT.name
                    || name == whippy_syntax_rules::ref_patterns::LINT.name
                    || name == whippy_invocation_rules::panic::LINT.name
                    || name == whippy_invocation_rules::unimplemented::LINT.name
                    || name == whippy_invocation_rules::unreachable::LINT.name
                    || name == whippy_invocation_rules::missing_assert_message::LINT.name
                    || name == whippy_invocation_rules::manual_assert_eq::LINT.name
                    || name == whippy_syntax_rules::field_scoped_visibility_modifiers::LINT.name
                    || name == whippy_resolved_rules::copy_iterator::LINT.name
                    || name == whippy_resolved_rules::into_iter_without_iter::LINT.name
                    || name == whippy_arithmetic_rules::float_arithmetic::LINT.name
                    || name == whippy_resolved_rules::ptr_offset_by_literal::LINT.name
                    || name == whippy_resolved_rules::integer_division_remainder_used::LINT.name
                    || name == whippy_syntax_rules::multiple_inherent_impl::LINT.name
                    || name == whippy_syntax_rules::single_char_lifetime_names::LINT.name
                    || name == whippy_syntax_rules::redundant_else::LINT.name
                    || name == whippy_resolved_rules::used_underscore_binding::LINT.name
                    || name == whippy_resolved_rules::indexing_slicing::LINT.name
            ) {
                Site::PrimaryRange
            } else if candidate.lint.name == whippy_invocation_rules::disallowed_macros::LINT.name
                && item.profile == crate::profile::Profile::Clippy
                && let Ok(relative) = item.source.physical.strip_prefix(root)
                && let Some(facts) = observations.get(relative, item.unit())
                && file.invocations.iter().any(|invocation| {
                    invocation.range == candidate.range && invocation.standard_matches(facts)
                })
            {
                Site::Crate
            } else {
                Site::Source(None)
            }
        };
        if !file.records.is_empty()
            && let Ok(path) = item.source.physical.strip_prefix(root)
            && let Some(facts) = observations.get(path, item.unit())
        {
            for record in &file.records {
                let ask = record.ask();
                if item.includes(record.range)
                    && matches!(facts.answer(ask.span, ask.want), Some(Answer::Holds(true)))
                    && (occurrences == Occurrences::Target
                        || missing.insert((path, record.range.start())))
                {
                    diagnostics.push(Diagnostic {
                        code: Code::MissingFields,
                        suggestions: Vec::new(),
                        native_location: None,
                        primary_spans: Vec::new(),
                        message: "missing fields in initializer".into(),
                        site: Some(diagnostic::site(
                            root,
                            item.visit,
                            file.position(record.range.start()),
                        )),
                    });
                }
            }
        }
        if let Checked::Whole = item.checked
            && let Ok(path) = item.source.physical.strip_prefix(root)
            && let Some(facts) = observations.get(path, item.unit())
        {
            for site in &file.implicit_returns {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::implicit_return::LINT)
                    && site.unresolved(facts)
                {
                    skipped.insert((
                        path.to_owned(),
                        Skipped::Unresolved,
                        site.range.start().into(),
                        whippy_resolved_rules::implicit_return::LINT.name.to_owned(),
                    ));
                }
            }
            for site in &file.return_and_then {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::return_and_then::LINT)
                    && site.unresolved(facts)
                {
                    skipped.insert((
                        path.to_owned(),
                        Skipped::Unresolved,
                        site.range.start().into(),
                        whippy_resolved_rules::return_and_then::LINT.name.to_owned(),
                    ));
                }
            }
            for site in &file.extractions {
                let ask = site.question();
                if matches!(
                    ask.want,
                    Want::PanickingMacroUnwrap(_) | Want::BuiltinOptionEnv
                ) && item.includes(site.range)
                    && item.enabled(site.range, site.lint)
                    && matches!(
                        facts.answer(ask.span, ask.want),
                        Some(Answer::Unavailable(_))
                    )
                {
                    skipped.insert((
                        path.to_owned(),
                        Skipped::Unresolved,
                        site.range.start().into(),
                        site.lint.name.to_owned(),
                    ));
                }
            }
            for site in &file.debug_assertions {
                let ask = site.question();
                if matches!(
                    facts.answer(ask.span, ask.want),
                    Some(Answer::Unavailable(_))
                ) {
                    skipped.insert((
                        path.to_owned(),
                        Skipped::Unresolved,
                        ask.span.start,
                        whippy_resolved_rules::debug_assert_with_mut_call::LINT
                            .name
                            .to_owned(),
                    ));
                }
                for span in site.unresolved(facts).iter().filter(|span| {
                    item.includes(TextRange::new(span.start.into(), span.end.into()))
                }) {
                    skipped.insert((
                        path.to_owned(),
                        Skipped::Unresolved,
                        span.start,
                        whippy_resolved_rules::debug_assert_with_mut_call::LINT
                            .name
                            .to_owned(),
                    ));
                }
            }
            for site in &file.typed_assign_ops {
                if !item.includes(site.range)
                    || !item.enabled(site.range, &whippy_syntax_rules::assign_op_pattern::LINT)
                {
                    continue;
                }
                let ask = site.question();
                if matches!(
                    facts.answer(ask.span, ask.want),
                    Some(Answer::Unavailable(_))
                ) {
                    skipped.insert((
                        path.to_owned(),
                        Skipped::Unresolved,
                        ask.span.start,
                        whippy_syntax_rules::assign_op_pattern::LINT.name.to_owned(),
                    ));
                }
                if let Some(candidate) = site.check(facts) {
                    emit(
                        root,
                        item,
                        &candidate,
                        site.replacement
                            .as_deref()
                            .map_or(Site::Source(None), |text| {
                                Site::SourceEdit(candidate.message, text)
                            }),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.operator_references {
                if !item.includes(site.range)
                    || !item.enabled(site.range, &whippy_syntax_rules::op_ref::LINT)
                {
                    continue;
                }
                let ask = site.question();
                if matches!(
                    facts.answer(ask.span, ask.want),
                    Some(Answer::Unavailable(_))
                ) {
                    skipped.insert((
                        path.to_owned(),
                        Skipped::Unresolved,
                        ask.span.start,
                        whippy_syntax_rules::op_ref::LINT.name.to_owned(),
                    ));
                }
                if let Some(candidate) = site.check(facts) {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::Source(None),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.multiple_unsafe_ops {
                let ask = site.question();
                if matches!(
                    facts.answer(ask.span, ask.want),
                    Some(Answer::Unavailable(_))
                ) {
                    skipped.insert((
                        path.to_owned(),
                        Skipped::Unresolved,
                        ask.span.start,
                        whippy_syntax_rules::multiple_unsafe_ops_per_block::LINT
                            .name
                            .to_owned(),
                    ));
                }
                if item.enabled(
                    site.range,
                    &whippy_syntax_rules::multiple_unsafe_ops_per_block::LINT,
                ) && let Some((candidate, count)) = site.candidate(facts)
                    && item.includes(candidate.range)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryMessage(&format!(
                            "this `unsafe` block contains {count} unsafe operations, expected only one"
                        )),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            let settings = item.package.settings.as_ref();
            for site in &file.field_sites {
                if let Some(candidate) = site.check(facts, item.package.settings.as_ref())
                    && item.includes(candidate.range)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::Source(None),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.await_sites {
                if let Some(candidate) = site.check(facts, item.package.settings.as_ref())
                    && item.includes(candidate.range)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::Source(None),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            let mut seen = std::collections::HashSet::new();
            for reference in &file.references {
                if let Some(candidate) =
                    whippy_resolved_rules::missing_enforced_import_renames::check(
                        reference, facts, settings,
                    )
                    && item.includes(candidate.range)
                    && seen.insert(candidate.range)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::Source(None),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
        }
        let restrictions = match &item.checked {
            Checked::Whole => Some(item.package.settings.as_ref()),
            Checked::Affected(_) => item.package.added.as_deref(),
            Checked::Nothing => None,
        };
        if matches!(&item.checked, Checked::Whole)
            && let Ok(path) = item.source.physical.strip_prefix(root)
            && let Some(facts) = observations.get(path, item.unit())
        {
            let mut seen = std::collections::HashSet::new();
            for reference in &file.references {
                let Some(lint) =
                    whippy_resolved_rules::endian_bytes::lint(reference.kind, &reference.name)
                else {
                    continue;
                };
                if !item.enabled(reference.range, lint) {
                    continue;
                }
                if let Some(candidate) =
                    whippy_resolved_rules::endian_bytes::check(reference, facts)
                    && item.includes(candidate.range)
                    && seen.insert(candidate.range)
                {
                    let alternatives = whippy_resolved_rules::endian_bytes::alternatives(
                        &candidate,
                        &reference.name,
                        |lint| item.enabled(candidate.range, lint),
                    );
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::SuggestionGroups(&alternatives, true),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
        }
        if let Some(settings) = restrictions
            && !settings.disallowed_methods.is_empty()
            && let Ok(path) = item.source.physical.strip_prefix(root)
            && let Some(facts) = observations.get(path, item.unit())
        {
            let mut seen = std::collections::HashSet::new();
            for (candidate, reason) in file.references.iter().filter_map(|reference| {
                whippy_resolved_rules::disallowed_methods::check(reference, facts, settings)
            }) {
                if item.includes(candidate.range) && seen.insert(candidate.range) {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::Source(reason),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
        }
        match &item.checked {
            Checked::Whole => {},
            Checked::Affected(held) => {
                for candidate in affected_candidates(root, item, held, observations) {
                    emit(
                        root,
                        item,
                        &candidate,
                        source_site(&candidate),
                        diagnostics,
                        &mut emitted,
                    );
                }
                continue;
            },
            Checked::Nothing => continue,
        }
        let file = &item.source.facts;
        if let Ok(path) = item.source.physical.strip_prefix(root) {
            for &(range, reason) in &file.float_errors {
                if item.includes(range) {
                    gaps.insert(Gap::Unanswered {
                        path: path.to_owned(),
                        reason,
                    });
                }
            }
        }
        // A false predicate excludes the item, never the condition itself.
        for condition in &item.conditions {
            emit(
                root,
                item,
                &condition.candidate,
                Site::Condition(condition.owner),
                diagnostics,
                &mut emitted,
            );
        }
        let manifest_msrv = item
            .visit
            .target
            .package
            .rust_version
            .as_ref()
            .map(|version| (version.major, version.minor));
        for site in &file.const_functions {
            if item.includes(site.range)
                && item.enabled(
                    site.range,
                    &whippy_resolved_rules::missing_const_for_fn::LINT,
                )
                && site.supported_update(
                    item.source
                        .physical
                        .strip_prefix(root)
                        .ok()
                        .and_then(|path| observations.get(path, item.unit())),
                )
                && let Some(edit) = site.edit(item.package.settings.msrv.as_deref(), manifest_msrv)
            {
                emit(
                    root,
                    item,
                    &site.candidate(),
                    Site::ChangesWithPrimarySpans {
                        spans: std::slice::from_ref(&site.range),
                        edits: std::slice::from_ref(&edit),
                        message: site.candidate().message,
                    },
                    diagnostics,
                    &mut emitted,
                );
            }
        }
        for site in &file.derivable_defaults {
            if site.supports_msrv(item.package.settings.msrv.as_deref(), manifest_msrv)
                && item.includes(site.candidate.range)
            {
                emit(
                    root,
                    item,
                    &site.candidate,
                    source_site(&site.candidate),
                    diagnostics,
                    &mut emitted,
                );
            }
        }
        for (scope, candidate) in &file.written_conditions {
            emit(
                root,
                item,
                candidate,
                Site::Written(*scope),
                diagnostics,
                &mut emitted,
            );
        }
        for (scope, site) in &file.legacy_rustfmt {
            if let Some(candidate) =
                site.check(item.package.settings.msrv.as_deref(), manifest_msrv)
            {
                emit(
                    root,
                    item,
                    &candidate,
                    Site::Written(*scope),
                    diagnostics,
                    &mut emitted,
                );
            }
        }
        let mut attribute_candidates = Vec::new();
        for attributes in &file.item_attributes {
            if !item.includes(attributes.scope) {
                continue;
            }
            let active = attributes.active(|range| item.applied_attributes.contains(&range));
            if item.visit.target.mode == whippy_targets::Mode::Normal
                && (active
                    .clone()
                    .any(|attr| matches!(attr.path.as_str(), "bench" | "test"))
                    || file.in_test_scope(attributes.scope))
            {
                continue;
            }
            if !file.opaque.is_empty()
                && active.clone().any(|attr| {
                    file.opaque
                        .binary_search_by_key(&attr.range.start(), |(range, _)| range.start())
                        .is_ok()
                })
            {
                continue;
            }
            attribute_candidates.extend(whippy_syntax_rules::useless_attribute::check_active(
                attributes.kind,
                active.clone(),
            ));
            whippy_syntax_rules::duplicated_attributes::check(
                active.clone(),
                &mut attribute_candidates,
            );
            attribute_candidates.extend(whippy_syntax_rules::mixed_attributes_style::check(
                attributes.first_outer,
                active.clone(),
            ));
            if let Some(function) = &attributes.function {
                attribute_candidates.extend(whippy_syntax_rules::no_mangle_with_rust_abi::check(
                    function, active,
                ));
            }
            for candidate in attribute_candidates.drain(..) {
                emit(
                    root,
                    item,
                    &candidate,
                    Site::Attribute(attributes.scope),
                    diagnostics,
                    &mut emitted,
                );
            }
        }
        let mut resolved_range_loops = BTreeSet::new();
        let type_complexity = file.complexity.type_candidates(&item.package.settings);
        let mut semantic = resolved_candidates(root, item, observations, &type_complexity);
        semantic.extend(
            file.nesting_sites
                .iter()
                .filter_map(|site| site.check(item.package.settings.excessive_nesting_threshold)),
        );
        semantic.extend(type_complexity);
        semantic.extend(file.complexity.function_candidates(&item.package.settings));
        semantic.extend(file.matching.written(item));
        if let Ok(relative) = item.source.physical.strip_prefix(root)
            && let Some(facts) = observations.get(relative, item.unit())
        {
            for site in &file.redundant_clones {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::redundant_clone::LINT)
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: std::slice::from_ref(&edit),
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.non_zero_suggestions {
                if !item.includes(site.range)
                    || !item.enabled(
                        site.range,
                        &whippy_resolved_rules::non_zero_suggestions::LINT,
                    )
                {
                    continue;
                }
                let Some(finding) = site.check(facts) else {
                    continue;
                };
                if finding.machine_applicable {
                    let edit = whippy_resolved_rules::SourceEdit {
                        range: finding.candidate.range,
                        replacement: finding.replacement,
                    };
                    emit(
                        root,
                        item,
                        &finding.candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&finding.candidate.range),
                            edits: std::slice::from_ref(&edit),
                            message: &finding.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                } else {
                    emit(
                        root,
                        item,
                        &finding.candidate,
                        Site::PrimaryReviewEdit(&finding.message, &finding.replacement),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.iterator_steps {
                if !item.enabled(site.range, site.lint) || !item.includes(site.range) {
                    continue;
                }
                let Some(candidate) = site.check(facts) else {
                    continue;
                };
                if let Some(edit) = site.source_edit(facts)
                    && edit.range == candidate.range
                {
                    let location = if candidate.lint.name
                        == whippy_resolved_rules::explicit_into_iter_loop::LINT.name
                        || candidate.lint.name == whippy_resolved_rules::iter_next_slice::LINT.name
                    {
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: std::slice::from_ref(edit),
                            message: candidate.message,
                        }
                    } else {
                        Site::SourceEdit(candidate.message, &edit.replacement)
                    };
                    emit(root, item, &candidate, location, diagnostics, &mut emitted);
                } else {
                    semantic.push(candidate);
                }
            }
            for site in &file.volatile_records {
                if let Some((candidate, message)) = site.check(facts) {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryMessage(&message),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.mismatching_type_params {
                for (candidate, message) in site.check(facts) {
                    if item.enabled(candidate.range, candidate.lint)
                        && item.includes(candidate.range)
                    {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::PrimaryMessage(&message),
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.iterator_filters {
                if let Some(candidate) = site.check(facts) {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PlaceholderEdit("flatten()"),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.integer_casts {
                if let Some((candidate, edit)) = site.check(facts) {
                    let message = site.message(&edit.replacement);
                    let initializer = site.initializer_edit(&edit.replacement);
                    let edits: Vec<_> = std::iter::once(edit).chain(initializer).collect();
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: &edits,
                            message: &message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in file.operators.iter().filter(|site| {
                site.supports_msrv(item.package.settings.msrv.as_deref(), manifest_msrv)
            }) {
                for candidate in site.check(
                    facts,
                    item.profile.clamp_bound_order(),
                    item.package.settings.allow_comparison_to_zero,
                    item.package.settings.msrv.as_deref(),
                    manifest_msrv,
                ) {
                    if let whippy_resolved_rules::operator_site::Site::ManualRangeContains(interval) =
                        site
                        && item.includes(candidate.range)
                        && let Some(edit) = interval.edit()
                        && edit.range == candidate.range
                    {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::ChangesWithPrimarySpans {
                                spans: std::slice::from_ref(&candidate.range),
                                edits: std::slice::from_ref(&edit),
                                message: candidate.message,
                            },
                            diagnostics,
                            &mut emitted,
                        );
                    } else if candidate.lint.name == whippy_resolved_rules::identity_op::LINT.name
                        && item.includes(candidate.range)
                        && let Some(edit) = site.identity_edit(facts)
                        && edit.range == candidate.range
                    {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::SourceEdit(candidate.message, &edit.replacement),
                            diagnostics,
                            &mut emitted,
                        );
                    } else if candidate.lint.name
                        == whippy_resolved_rules::manual_midpoint::LINT.name
                        && item.includes(candidate.range)
                        && let Some(edit) = site.midpoint_edit(facts)
                        && edit.range == candidate.range
                    {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::ChangesWithPrimarySpans {
                                spans: std::slice::from_ref(&candidate.range),
                                edits: std::slice::from_ref(&edit),
                                message: candidate.message,
                            },
                            diagnostics,
                            &mut emitted,
                        );
                    } else if candidate.lint.name
                        == whippy_resolved_rules::manual_is_power_of_two::LINT.name
                        && item.includes(candidate.range)
                        && let Some(edit) = site.power_of_two_edit()
                    {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::ChangesWithPrimarySpans {
                                spans: std::slice::from_ref(&candidate.range),
                                edits: std::slice::from_ref(&edit),
                                message: candidate.message,
                            },
                            diagnostics,
                            &mut emitted,
                        );
                    } else {
                        semantic.push(candidate);
                    }
                }
            }
        }
        for finding in crate::trait_impls::findings(root, item, observations) {
            if let Some(edit) = finding.edit
                && item.includes(edit.range())
            {
                use whippy_resolved_rules::trait_impl::BodyEdit;
                let site = match edit {
                    BodyEdit::Remove(range) => Site::Removal(
                        whippy_resolved_rules::needless_nonzero_get::Removal::Review(*range),
                    ),
                    BodyEdit::Replace(edit) => {
                        Site::UnspecifiedEditAt(edit.range, &edit.replacement)
                    },
                };
                emit(
                    root,
                    item,
                    &finding.candidate,
                    site,
                    diagnostics,
                    &mut emitted,
                );
            } else {
                semantic.push(finding.candidate);
            }
        }
        let raw_hashes = |hashes: &&whippy_syntax_rules::needless_raw_string_hashes::Hashes| {
            item.raw_hashes(hashes)
        };
        let raw_candidate = whippy_syntax_rules::needless_raw_string_hashes::Hashes::candidate;
        semantic.extend(file.raw_hashes.iter().filter(raw_hashes).map(raw_candidate));
        if let Ok(relative) = item.source.physical.strip_prefix(root)
            && let Some(facts) = observations.get(relative, item.unit())
        {
            semantic.extend(
                file.dormant_tuple_items
                    .candidates(facts)
                    .filter(|candidate| {
                        item.includes(candidate.range)
                            && item.enabled(
                                candidate.range,
                                &whippy_syntax_rules::dormant_tuple_items::LINT,
                            )
                    }),
            );
            semantic.extend(
                file.complexity.constants.iter().filter_map(|site| {
                    site.check(facts, item.package.settings.array_size_threshold)
                }),
            );
            semantic.extend(
                file.file_options
                    .iter()
                    .filter_map(|site| site.check(facts)),
            );
            semantic.extend(
                file.system_calls
                    .iter()
                    .filter_map(|site| site.check(facts)),
            );
            for site in &file.unwrap_in_result_sites {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::unwrap_in_result::LINT)
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryRange,
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.assertions_on_result_states_sites {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::assertions_on_result_states::LINT,
                    )
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: std::slice::from_ref(&edit),
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.capacity_zero_sites {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::with_capacity_zero::LINT)
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: std::slice::from_ref(&edit),
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.try_err_sites {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::try_err::LINT)
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: std::slice::from_ref(&edit),
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.single_call_sites {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::single_call_fn::LINT)
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimarySpans(std::slice::from_ref(&candidate.range)),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.semicolon_sites {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::unnecessary_semicolon::LINT,
                    )
                    && let Some(candidate) = site.check(facts)
                {
                    let edit = whippy_resolved_rules::SourceEdit {
                        range: candidate.range,
                        replacement: String::new(),
                    };
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: std::slice::from_ref(&edit),
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.unused_peekable_sites {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::unused_peekable::LINT)
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryRange,
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.same_name_method_sites {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::same_name_method::LINT)
                {
                    for candidate in site.check(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::PrimaryMessage(candidate.message),
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.iter_on_single_items_sites {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::iter_on_single_items::LINT,
                    )
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::MaybeIncorrectChanges(std::slice::from_ref(&edit)),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.iter_on_empty_collections_sites {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::iter_on_empty_collections::LINT,
                    )
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::MaybeIncorrectChanges(std::slice::from_ref(&edit)),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.str_to_string_sites {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::str_to_string::LINT)
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: std::slice::from_ref(&edit),
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.missing_trait_methods_sites {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::missing_trait_methods::LINT,
                    )
                {
                    for (candidate, message) in
                        site.check(facts, item.package.settings.msrv.as_deref(), manifest_msrv)
                    {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::PrimaryMessage(&message),
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.comparison_chain_sites {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::comparison_chain::LINT)
                {
                    if let Some((candidate, edit)) = site.check(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::PlaceholderEdit(edit),
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.iter_with_drain_sites {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::iter_with_drain::LINT)
                {
                    if let Some((candidate, edit)) = site.check(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::MaybeIncorrectChanges(std::slice::from_ref(&edit)),
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.while_float_sites {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::while_float::LINT)
                {
                    if let Some(candidate) = site.check(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::PrimaryRange,
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.manual_instant_elapsed_sites {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::manual_instant_elapsed::LINT,
                    )
                {
                    if let Some((candidate, edit)) = site.check(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::ChangesWithPrimarySpans {
                                spans: std::slice::from_ref(&candidate.range),
                                edits: std::slice::from_ref(&edit),
                                message: candidate.message,
                            },
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.mem_forget_sites {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::mem_forget::LINT)
                {
                    if let Some(candidate) = site.check(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::PrimaryRange,
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.filetype_is_file_sites {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::filetype_is_file::LINT)
                {
                    if let Some(candidate) = site.check(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::PrimaryRange,
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.option_as_ref_cloned_sites {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::option_as_ref_cloned::LINT,
                    )
                {
                    if let Some(candidate) = site.check(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::ChangesWithPrimarySpans {
                                spans: std::slice::from_ref(&candidate.range),
                                edits: &[whippy_resolved_rules::SourceEdit {
                                    range: candidate.range,
                                    replacement: "clone".into(),
                                }],
                                message: candidate.message,
                            },
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.duplicated_trait_bounds {
                let lint = &whippy_resolved_rules::trait_duplication_in_bounds::LINT;
                if !item.includes(site.range) || !item.enabled(site.range, lint) {
                    continue;
                }
                if let Some((candidate, edit)) = site.pair_finding(facts) {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&site.range),
                            edits: &[whippy_resolved_rules::SourceEdit {
                                range: site.range,
                                replacement: edit.to_owned(),
                            }],
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                } else if let Some((candidate, edit)) = site.object_finding(facts) {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryReviewEdit(candidate.message, &edit),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.unused_result_ok_sites {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::unused_result_ok::LINT)
                {
                    if let Some(candidate) = site.check(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::PrimaryReviewEdit(candidate.message, &site.replacement),
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.exhaustive_items_sites {
                if item.includes(site.range) && item.enabled(site.range, site.lint) {
                    if let Some(candidate) = site.check(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::MaybeIncorrectChanges(&[site.edit()]),
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            if !item.visit.target.target.is_proc_macro() {
                for site in &file.missing_inline_in_public_items_sites {
                    if item.includes(site.range)
                        && item.enabled(
                            site.range,
                            &whippy_resolved_rules::missing_inline_in_public_items::LINT,
                        )
                    {
                        if let Some(candidate) = site.check(facts) {
                            emit(
                                root,
                                item,
                                &candidate,
                                Site::PrimaryRange,
                                diagnostics,
                                &mut emitted,
                            );
                        }
                    }
                }
            }
            for site in &file.filter_map_next_sites {
                if site.supports_msrv(item.package.settings.msrv.as_deref(), manifest_msrv)
                    && item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::filter_map_next::LINT)
                {
                    if let Some(candidate) = site.check(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            if site.review {
                                Site::PrimaryReviewEdit(candidate.message, &site.edit.replacement)
                            } else {
                                Site::ChangesWithPrimarySpans {
                                    spans: std::slice::from_ref(&candidate.range),
                                    edits: std::slice::from_ref(&site.edit),
                                    message: candidate.message,
                                }
                            },
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.string_lit_chars_any_sites {
                if site.supports_msrv(item.package.settings.msrv.as_deref(), manifest_msrv)
                    && item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::string_lit_chars_any::LINT,
                    )
                {
                    if let Some(candidate) = site.check(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::ChangesWithPrimarySpans {
                                spans: std::slice::from_ref(&candidate.range),
                                edits: std::slice::from_ref(&site.edit),
                                message: candidate.message,
                            },
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.rc_mutex_sites {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::rc_mutex::LINT)
                {
                    if let Some(candidate) = site.check(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::PrimaryRange,
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.error_impl_error_sites {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::error_impl_error::LINT)
                {
                    if let Some(candidate) = site.check(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::PrimaryRange,
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.inefficient_to_string_sites {
                if site.supports_msrv(item.package.settings.msrv.as_deref(), manifest_msrv)
                    && item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::inefficient_to_string::LINT,
                    )
                {
                    if let Some((candidate, message, edit)) = site.check(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::ChangesWithPrimarySpans {
                                spans: std::slice::from_ref(&candidate.range),
                                edits: std::slice::from_ref(&edit),
                                message: &message,
                            },
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.cmp_owned_sites {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::cmp_owned::LINT)
                {
                    if let Some((candidate, edit)) = site.check(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::ChangesWithPrimarySpans {
                                spans: std::slice::from_ref(&candidate.range),
                                edits: std::slice::from_ref(&edit),
                                message: candidate.message,
                            },
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.manual_swap_sites {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_syntax_rules::manual_swap::LINT)
                {
                    if let Some(candidate) = site.check(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::ChangesWithPrimarySpans {
                                spans: std::slice::from_ref(&candidate.range),
                                edits: &[whippy_resolved_rules::SourceEdit {
                                    range: candidate.range,
                                    replacement: site.replacement.clone(),
                                }],
                                message: &site.message,
                            },
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.empty_drop_sites {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::empty_drop::LINT)
                {
                    if let Some(candidate) = site.check(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::MaybeIncorrectChanges(&[site.edit()]),
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.let_underscore_untyped_sites {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::let_underscore_untyped::LINT,
                    )
                {
                    if let Some(candidate) = site.check(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::PrimaryRange,
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.panic_in_result_fn_sites {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::panic_in_result_fn::LINT)
                {
                    if let Some(candidate) = site.check(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::PrimaryRange,
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.deref_methods {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::explicit_deref_methods::LINT,
                    )
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: std::slice::from_ref(&edit),
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.create_dirs {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::create_dir::LINT)
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::MaybeIncorrectChanges(&site.changes()),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.needless_for_each {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::needless_for_each::LINT)
                    && let Some(candidate) = site.candidate(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::SuggestionGroups(site.changes(), site.maybe_incorrect()),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.file_extension_comparisons {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::case_sensitive_file_extension_comparisons::LINT,
                    )
                    && let Some((candidate, edit)) =
                        site.check(facts, item.package.settings.msrv.as_deref(), manifest_msrv)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::MaybeIncorrectChanges(std::slice::from_ref(&edit)),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.or_fun_calls {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::or_fun_call::LINT)
                    && let Some(candidate) = site.check(facts)
                {
                    if let Some(replacement) = site.cast_edit(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::PlaceholderEdit(&replacement),
                            diagnostics,
                            &mut emitted,
                        );
                    } else {
                        semantic.push(candidate);
                    }
                }
            }
            for site in &file.option_if_let_else {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::option_if_let_else::LINT)
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::MaybeIncorrectChanges(std::slice::from_ref(edit)),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            semantic.extend(file.exits.iter().filter_map(|site| site.check(facts)));
            semantic.extend(
                file.macro_paren_sites
                    .iter()
                    .filter(|site| {
                        item.enabled(site.range(), &whippy_syntax_rules::double_parens::LINT)
                    })
                    .flat_map(|site| site.candidates(facts)),
            );
            semantic.extend(file.matching.resolved(item, facts));
            for site in &file.explicit_iter_loops {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::explicit_iter_loop::LINT)
                    && let Some((candidate, edit)) = site.check(
                        facts,
                        item.package.settings.msrv.as_deref(),
                        item.visit
                            .target
                            .package
                            .rust_version
                            .as_ref()
                            .map(|version| (version.major, version.minor)),
                    )
                {
                    if let Some(edit) = edit {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::ChangesWithPrimarySpans {
                                spans: std::slice::from_ref(&candidate.range),
                                edits: std::slice::from_ref(&edit),
                                message: candidate.message,
                            },
                            diagnostics,
                            &mut emitted,
                        );
                    } else {
                        semantic.push(candidate);
                    }
                }
            }
            if item.profile != crate::profile::Profile::Nagz {
                for (candidate, replacement) in file.wildcard_imports.ancestor_edits(facts) {
                    if item.includes(candidate.range)
                        && item.enabled(candidate.range, candidate.lint)
                    {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::SourceEdit(candidate.message, replacement),
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
            }
            for site in &file.booleans {
                if item.boolean(site)
                    && let Some(candidate) = site.check(facts)
                {
                    if let Some(text) = site.inversion(facts) {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::UnspecifiedEdit(text),
                            diagnostics,
                            &mut emitted,
                        );
                    } else {
                        semantic.push(candidate);
                    }
                }
            }
            for site in &file.unit_calls.ignored_patterns {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::ignored_unit_patterns::LINT,
                    )
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: std::slice::from_ref(&edit),
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in file.unit_calls.bindings() {
                if item.includes(site.range)
                    && let Some(candidate) = site.check(facts)
                {
                    if let Some(edit) = site.edit() {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::ChangesWithPrimarySpans {
                                spans: std::slice::from_ref(&candidate.range),
                                edits: std::slice::from_ref(&edit),
                                message: candidate.message,
                            },
                            diagnostics,
                            &mut emitted,
                        );
                    } else {
                        semantic.push(candidate);
                    }
                }
            }
            for site in &file.unit_calls.option_maps {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::option_map_unit_fn::LINT)
                    && let Some((candidate, edit)) = site.change(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::Changes(std::slice::from_ref(edit)),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for delayed in &file.delayed_clones {
                let site = delayed.site;
                if item.includes(site.range)
                    && item.enabled(site.range, site.lint)
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::Changes(std::slice::from_ref(&delayed.edit)),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.borrows {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_syntax_rules::needless_borrows_for_generic_args::LINT,
                    )
                    && let Some(edit) = site.literal_edit()
                    && let Some(ask) = site.generic_question()
                    && let Some(candidate) =
                        whippy_syntax_rules::needless_borrows_for_generic_args::path_literal(
                            site.range,
                            facts.holds(ask.span, ask.want),
                        )
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: std::slice::from_ref(edit),
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::needless_borrow::LINT)
                    && let Some((candidate, changes)) = site.changes(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::Changes(&changes),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.expect_messages {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::expect_fun_call::LINT)
                    && let Some((candidate, text)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::SourceEdit(candidate.message, &text),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.legacy_numeric {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_syntax_rules::legacy_numeric_constants::LINT,
                    )
                    && let Some((candidate, replacement)) =
                        site.check(facts, item.package.settings.msrv.as_deref(), manifest_msrv)
                {
                    let edit = replacement.as_deref().map_or(Site::Source(None), |text| {
                        Site::SourceEdit(candidate.message, text)
                    });
                    emit(root, item, &candidate, edit, diagnostics, &mut emitted);
                }
            }
            for site in &file.map_or_predicates {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::unnecessary_map_or::LINT)
                    && let Some((candidate, changes)) =
                        site.check(facts, item.package.settings.msrv.as_deref(), manifest_msrv)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::Changes(&changes),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.ascii_comparisons {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::manual_ignore_case_cmp::LINT,
                    )
                    && let Some((candidate, text)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::SourceEdit(candidate.message, &text),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.ascii_ranges {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::manual_is_ascii_check::LINT,
                    )
                    && let Some((candidate, changes)) =
                        site.check(facts, item.package.settings.msrv.as_deref(), manifest_msrv)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::Changes(&changes),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.manual_logs {
                if item.enabled(site.range, &whippy_resolved_rules::manual_ilog2::LINT)
                    && site.supports_msrv(item.package.settings.msrv.as_deref(), manifest_msrv)
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: std::slice::from_ref(&site.edit()),
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.explicit_clones {
                if item.includes(site.range)
                    && let Some(finding) = site.check(facts)
                    && item.includes(finding.declaration)
                    && matches!(item.context.record(finding.declaration, &item.package.levels, finding.candidate.lint),
                        whippy_scopes::Decision::Set(level) if level != whippy_levels::Level::Allow)
                {
                    emit(
                        root,
                        item,
                        &finding.candidate,
                        Site::PrimaryMessage(finding.candidate.message),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.slice_bindings {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::index_refutable_slice::LINT,
                    )
                    && let Some((candidate, edits)) = site.check(
                        facts,
                        item.package.settings.max_suggested_slice_pattern_length,
                    )
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::MaybeIncorrectChanges(&edits),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.strict_float_sites {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::float_cmp::LINT)
                    && let Some((candidate, replacement)) = site.check(facts)
                {
                    let detail = replacement.map_or(
                        Site::PrimaryMessage(candidate.message),
                        Site::PlaceholderEdit,
                    );
                    emit(root, item, &candidate, detail, diagnostics, &mut emitted);
                }
            }
            for site in &file.float_const_comparisons {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::float_cmp_const::LINT)
                    && let Some((candidate, replacement)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        replacement.map_or(Site::PrimaryRange, Site::PlaceholderEdit),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.flow_checks.checked_conversions {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::checked_conversions::LINT,
                    )
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: &[site.edit()],
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.range_offsets {
                if item.includes(site.range)
                    && item.enabled(site.range, site.lint())
                    && let Some(candidate) = site.check(facts)
                {
                    let location = match site.replacement() {
                        Some(text) => Site::SourceEdit(candidate.message, text),
                        None => source_site(&candidate),
                    };
                    emit(root, item, &candidate, location, diagnostics, &mut emitted);
                }
            }
            for site in &file.unnecessary_struct_initializations {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::unnecessary_struct_initialization::LINT,
                    )
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: std::slice::from_ref(&edit),
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.mutex_atomic {
                if !item.includes(site.range)
                    || !(item.enabled(
                        site.range,
                        &whippy_resolved_rules::mutex_atomic::ATOMIC_LINT,
                    ) || item.enabled(site.range, &whippy_resolved_rules::mutex_integer::LINT))
                {
                    continue;
                }
                if let Some((candidate, edits)) = site.check(facts)
                    && item.enabled(candidate.range, candidate.lint)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::MaybeIncorrectChanges(&edits),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.underscore_items {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::used_underscore_items::LINT,
                    )
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryRange,
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.inert_bindings {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::no_effect_underscore_binding::LINT,
                    )
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryRange,
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.record_rests {
                use whippy_resolved_rules::{
                    rest_pat_in_fully_bound_structs as bound,
                    rest_pattern_accessible_field as visible,
                };
                if !item.includes(site.range) {
                    continue;
                }
                let mut report =
                    |candidate: whippy_candidate::Candidate,
                     edit: &whippy_resolved_rules::SourceEdit| {
                        if item.enabled(site.range, candidate.lint) {
                            emit(
                                root,
                                item,
                                &candidate,
                                Site::ChangesWithPrimarySpans {
                                    spans: std::slice::from_ref(&site.range),
                                    edits: std::slice::from_ref(edit),
                                    message: candidate.message,
                                },
                                diagnostics,
                                &mut emitted,
                            );
                        }
                    };
                if let Some(candidate) = site.check(facts) {
                    report(candidate, &site.edit);
                }
                if let Some(candidate) = bound::check(site, facts) {
                    report(candidate, &site.edit);
                }
                if let Some((candidate, edit)) = visible::check(site, facts) {
                    report(candidate, &edit);
                }
            }
            for site in &file.string_sites {
                if let Some(candidate) = site.check(facts) {
                    if let Some(edits) = site.maybe_incorrect_edits() {
                        if item.includes(candidate.range) {
                            emit(
                                root,
                                item,
                                &candidate,
                                Site::MaybeIncorrectChanges(edits),
                                diagnostics,
                                &mut emitted,
                            );
                        }
                    } else if let Some(edits) = site.machine_edits() {
                        if item.includes(candidate.range)
                            && item.enabled(candidate.range, candidate.lint)
                        {
                            emit(
                                root,
                                item,
                                &candidate,
                                Site::ChangesWithPrimarySpans {
                                    spans: std::slice::from_ref(&candidate.range),
                                    edits,
                                    message: candidate.message,
                                },
                                diagnostics,
                                &mut emitted,
                            );
                        }
                    } else {
                        semantic.push(candidate);
                    }
                }
            }
            for site in &file.string_additions {
                let range = site.range();
                if item.includes(range)
                    && item.enabled(range, &whippy_resolved_rules::string_add::LINT)
                    && let Some(candidate) = site.check(facts)
                {
                    if site.is_self_assignment(facts)
                        && item.enabled(range, &whippy_resolved_rules::string_add_assign::LINT)
                    {
                        continue;
                    }
                    semantic.push(candidate);
                }
            }
            semantic.extend(file.string_add_assignments.iter().filter_map(|site| {
                (item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::string_add_assign::LINT))
                .then(|| site.check(facts))
                .flatten()
            }));
            semantic.extend(
                file.character_casts
                    .iter()
                    .filter_map(|cast| cast.check(facts)),
            );
            // Each written square can report at the same enclosing sum or difference.
            for candidate in file
                .square_addends
                .iter()
                .filter_map(|site| site.check(facts))
            {
                if item.includes(candidate.range) {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::Source(None),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            file.doc_contracts.candidates(item, facts, &mut semantic);
            semantic.extend(file.result_wrappers.iter().filter_map(|site| {
                site.check(facts, item.package.settings.avoid_breaking_exported_api)
            }));
            semantic.extend(
                file.method_sites
                    .by_value
                    .iter()
                    .filter_map(|site| site.check(facts)),
            );
            semantic.extend(
                file.method_sites
                    .constructors
                    .iter()
                    .filter_map(|site| site.check(facts)),
            );
            semantic.extend(
                file.macro_ranges
                    .iter()
                    .filter_map(|site| site.check(facts)),
            );
            for (candidate, message) in file
                .implied_bounds
                .iter()
                .flat_map(|site| site.check(facts))
            {
                if item.includes(candidate.range) {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::SourceMessage(&message),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.maybe_flow.unwrap_or_default {
                use whippy_syntax_rules::manual_unwrap_or_default::{Edit, LINT};
                if item.includes(site.range)
                    && item.enabled(site.range, &LINT)
                    && let Some(edit) = &site.edit
                    && let Some(candidate) = site.check(facts)
                {
                    let change = match edit {
                        Edit::Machine(text) => Site::SourceEdit(candidate.message, text),
                        Edit::Review(text) => Site::ReviewEdit(candidate.message, text),
                        Edit::Unspecified(text) => Site::UnspecifiedEdit(text),
                    };
                    emit(root, item, &candidate, change, diagnostics, &mut emitted);
                }
            }
            for (candidate, text) in file.maybe_flow.fallbacks(item, facts) {
                if item.includes(candidate.range) {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::SourceEdit(candidate.message, text),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.maybe_flow.filters {
                use whippy_syntax_rules::manual_filter::{Edit, LINT};
                if item.includes(site.range)
                    && item.enabled(site.range, &LINT)
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    let change = match &edit {
                        Edit::Machine(text) => Site::SourceEdit(candidate.message, text),
                        Edit::Review(text) => Site::ReviewEdit(candidate.message, text),
                    };
                    emit(root, item, &candidate, change, diagnostics, &mut emitted);
                }
            }
            for (candidate, replacement) in file.maybe_flow.mappings(item, facts) {
                if let Some(text) = replacement {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::SourceEdit(candidate.message, text),
                        diagnostics,
                        &mut emitted,
                    );
                } else {
                    semantic.push(candidate);
                }
            }
            for site in &file.extractions {
                if item.includes(site.range)
                    && item.enabled(site.range, site.lint)
                    && let Some((candidate, replacement)) =
                        whippy_resolved_rules::unwrap_or_default::edit(site, facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::SourceEdit(candidate.message, replacement),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.rotations {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_syntax_rules::manual_rotate::LINT)
                    && let Some((candidate, replacement)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::SourceEdit(candidate.message, &replacement),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.needless_nonzero_get {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::needless_nonzero_get::LINT,
                    )
                    && let Some((candidate, edit)) = site.operator_edit(
                        facts,
                        item.package.settings.msrv.as_deref(),
                        manifest_msrv,
                    )
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::Removal(edit),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.ownership {
                if item.includes(site.range)
                    && let Some((candidate, replacement)) = site.projected_edit(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::SourceEdit(candidate.message, &replacement),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for &site in &file.pointers {
                use whippy_resolved_rules::transmute_ptr_to_ref::{self, Edit};
                if site.lint.name == transmute_ptr_to_ref::LINT.name
                    && item.includes(site.range)
                    && item.pointer(site)
                    && let Some((candidate, message, edit)) = transmute_ptr_to_ref::wrapped(
                        site,
                        facts,
                        item.package.settings.msrv.as_deref(),
                        item.visit
                            .target
                            .package
                            .rust_version
                            .as_ref()
                            .map(|v| (v.major, v.minor)),
                    )
                {
                    let change = match &edit {
                        Edit::Machine(text) => Site::SourceEdit(&message, text),
                        Edit::Review(text) => Site::ReviewEdit(&message, text),
                    };
                    emit(root, item, &candidate, change, diagnostics, &mut emitted);
                }
            }
            for site in &file.counters {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::explicit_counter_loop::LINT,
                    )
                    && let Some((candidate, message, replacement)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::SourceEdit(&message, &replacement),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.maybe_flow.checked {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_syntax_rules::unnecessary_unwrap::LINT)
                    && let Some(candidate) = site.candidate(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::SourceMessage(&site.message()),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.iter_without_into_iter {
                if item.includes(site.range)
                    && item.enabled(
                        site.range,
                        &whippy_resolved_rules::iter_without_into_iter::LINT,
                    )
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryMessage(&site.message()),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.function_casts {
                if item.includes(site.range) {
                    for candidate in site.candidates(facts) {
                        if item.enabled(site.range, candidate.lint) {
                            let message = site.message_for(candidate.lint);
                            emit(
                                root,
                                item,
                                &candidate,
                                Site::SourceMessage(&message),
                                diagnostics,
                                &mut emitted,
                            );
                        }
                    }
                }
            }
            for site in &file.function_item_casts {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_syntax_rules::function_item_cast::LINT)
                    && let Some(candidate) = site.candidate(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimarySpans(std::slice::from_ref(&candidate.range)),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.tuple_array_conversions {
                if item.includes(site.range)
                    && site.supports_msrv(item.package.settings.msrv.as_deref(), manifest_msrv)
                    && item.enabled(
                        site.range,
                        &whippy_syntax_rules::tuple_array_conversions::LINT,
                    )
                    && let Some(candidate) = site.candidate(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimarySpans(std::slice::from_ref(&candidate.range)),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.cast_edits {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::unnecessary_cast::LINT)
                    && let Some(candidate) = site.candidate(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::SourceEdit(&site.message, &site.replacement),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.abs_casts {
                if item.includes(site.cast.range)
                    && item.enabled(
                        site.cast.range,
                        &whippy_resolved_rules::cast_abs_to_unsigned::LINT,
                    )
                    && let Some((candidate, message)) =
                        whippy_resolved_rules::cast_abs_to_unsigned::check(
                            &site.cast,
                            facts,
                            item.package.settings.msrv.as_deref(),
                            manifest_msrv,
                        )
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::SourceEdit(&message, &site.replacement),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.nonnull_macros {
                if item.includes(site.range)
                    && let Some((candidate, replacement)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: &[whippy_resolved_rules::SourceEdit {
                                range: candidate.range,
                                replacement,
                            }],
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.boxed_returns {
                if item.includes(site.range)
                    && let Some((candidate, message, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: &[edit],
                            message: &message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.reference_bindings {
                if item.includes(site.range)
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: &site.spans,
                            edits: &site.edits,
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.large_arguments {
                if item.includes(site.range)
                    && let Some((candidate, message, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryReviewEdit(&message, &edit.replacement),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.wild_errors {
                if item.includes(site.range)
                    && let Some((candidate, message)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryMessage(&message),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.path_pushes {
                if item.includes(site.range)
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PlaceholderEdit(&edit.replacement),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.fallible_conversions {
                if item.includes(site.range)
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryMessage(candidate.message),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.possible_infinite_consumers {
                if item.includes(site.range)
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryMessage(candidate.message),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.pointer_alignments {
                if item.includes(site.range)
                    && let Some((candidate, message)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryMessage(&message),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.non_iterator_returns {
                if item.includes(site.range)
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryMessage(candidate.message),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.self_returns {
                if item.includes(site.range)
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryMessage(candidate.message),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.byte_counts {
                if item.includes(site.range)
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryReviewEdit(candidate.message, &edit.replacement),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.format_collections {
                if item.includes(site.range)
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryMessage(candidate.message),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.option_mappers {
                if item.includes(site.range)
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: std::slice::from_ref(&edit),
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.joined_strings {
                if item.includes(site.range)
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: std::slice::from_ref(&edit),
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.rooted_pushes {
                if item.includes(site.range)
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryReviewEdit(candidate.message, &edit.replacement),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.direct_file_reads {
                if item.includes(site.range)
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryMessage(candidate.message),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.raw_constructors {
                if item.includes(site.range)
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryMessage(candidate.message),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.option_parameter_maps {
                if item.includes(site.range)
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryMessage(candidate.message),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.any_coercions {
                if item.includes(site.range)
                    && let Some((candidate, replacement)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryReviewEdit(candidate.message, &replacement),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.mixed_accesses {
                if item.includes(site.range)
                    && let Some((candidate, message)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryMessage(&message),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.guard_scalars {
                if item.includes(site.range)
                    && let Some((candidate, edits)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        if edits.is_empty() {
                            Site::PrimaryRange
                        } else {
                            Site::MaybeIncorrectChanges(&edits)
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.empty_referents {
                if item.includes(site.range)
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryMessage(candidate.message),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.get_unwrap {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::get_unwrap::LINT)
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: std::slice::from_ref(&edit),
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.ref_option {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::ref_option::LINT)
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::UnspecifiedEditAt(edit.range, &edit.replacement),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.std_reexport {
                if item.includes(site.range)
                    && item.enabled(site.range, site.lint())
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: std::slice::from_ref(&edit),
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.implicit_hashers {
                if item.includes(site.range)
                    && let Some((candidate, edits)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::MaybeIncorrectChanges(&edits),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.debug_fields {
                if item.includes(site.range)
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryMessage(candidate.message),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.guard_lifetimes {
                if item.includes(site.range)
                    && let Some((candidate, edits)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::MaybeIncorrectChanges(edits),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.transmute_layouts {
                if item.includes(site.range)
                    && let Some((candidate, message)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryMessage(&message),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.macro_decimals {
                if item.includes(site.range)
                    && let Some((candidate, edits)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&site.range),
                            edits: &edits,
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.print_dbg {
                let exempt = item.package.settings.allow_dbg_in_tests
                    && item.visit.target.mode == whippy_targets::Mode::Test
                    && (!matches!(item.source.origin, whippy_modules::Origin::Root)
                        || file.in_test_scope(site.range));
                if !exempt
                    && item.includes(site.range)
                    && item.enabled(site.range, &whippy_invocation_rules::dbg_macro::LINT)
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::SourceEdit(candidate.message, &site.replacement),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.boxed_clones {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::assigning_clones::LINT)
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::UnspecifiedEditAt(edit.range, &edit.replacement),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.format_clones {
                if item.includes(site.range)
                    && item.enabled(site.range, &whippy_resolved_rules::assigning_clones::LINT)
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::UnspecifiedEditAt(edit.range, &edit.replacement),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.str_clone_into {
                if item.includes(site.range)
                    && site.supports_msrv(item.package.settings.msrv.as_deref(), manifest_msrv)
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::UnspecifiedEditAt(edit.range, &edit.replacement),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.async_debug_mut {
                if item.includes(site.range)
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::UnspecifiedEditAt(edit.range, &edit.replacement),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.forwarded {
                let candidate = &site.candidate;
                if item.includes(candidate.range) && facts.holds(site.ask.span, site.ask.want) {
                    emit(
                        root,
                        item,
                        candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: std::slice::from_ref(&site.edit),
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.collect_push {
                if item.includes(site.range)
                    && let Some((candidate, edits)) =
                        site.check(facts, item.profile == crate::profile::Profile::Clippy)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::MaybeIncorrectChanges(&edits),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.borrowed_temporary {
                if item.includes(site.range)
                    && let Some((candidate, edit)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: std::slice::from_ref(&edit),
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.conditional_assignments {
                if item.includes(site.range)
                    && let Some(candidate) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ScopedPlaceholder(site.declaration, &site.edit.replacement),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.bounded_range_indexes {
                if item.includes(site.range)
                    && let Some((candidate, message)) = site.check(facts)
                {
                    // A direct index may also have a syntax fallback at this range.
                    resolved_range_loops.insert(site.range.start());
                    let edits = site.edits(facts);
                    let detail = if edits.is_empty() {
                        Site::SourceMessage(&message)
                    } else {
                        Site::PlaceholderChanges(&message, &edits)
                    };
                    emit(root, item, &candidate, detail, diagnostics, &mut emitted);
                }
            }
            for (candidate, replacement) in file
                .float_abs
                .iter()
                .filter_map(|site| Some((site.check(facts)?, &site.replacement)))
                .chain(
                    file.float_angles
                        .iter()
                        .filter_map(|site| Some((site.check(facts)?, &site.replacement))),
                )
            {
                emit(
                    root,
                    item,
                    &candidate,
                    Site::ChangesWithPrimarySpans {
                        spans: std::slice::from_ref(&candidate.range),
                        edits: &[whippy_resolved_rules::SourceEdit {
                            range: candidate.range,
                            replacement: replacement.clone(),
                        }],
                        message: candidate.message,
                    },
                    diagnostics,
                    &mut emitted,
                );
            }
            for candidate in file
                .redundant_type_annotations
                .iter()
                .filter_map(|site| site.check(facts))
            {
                emit(
                    root,
                    item,
                    &candidate,
                    Site::PrimaryRange,
                    diagnostics,
                    &mut emitted,
                );
            }
            for site in &file.stability_sites {
                if file.in_test_scope(site.range)
                    || !item.enabled(site.range, &whippy_resolved_rules::incompatible_msrv::LINT)
                {
                    continue;
                }
                for (candidate, message) in
                    site.check(facts).into_iter().chain(site.expanded(facts))
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::PrimaryMessage(&message),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.equatable_lets {
                if item.enabled(site.range(), &whippy_resolved_rules::equatable_if_let::LINT)
                    && let Some((candidate, replacement)) = site.check(facts)
                {
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: &[whippy_resolved_rules::SourceEdit {
                                range: candidate.range,
                                replacement,
                            }],
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for site in &file.collection_checks {
                let (range, lint) = site.target();
                if item.enabled(range, lint)
                    && let Some(candidate) = site.check_with_msrv(
                        facts,
                        item.package.settings.msrv.as_deref(),
                        manifest_msrv,
                    )
                {
                    if let crate::collection_checks::Site::Length(length) = site {
                        use whippy_resolved_rules::len_zero::Edit;
                        let edit = match &length.edit {
                            Edit::Machine(text) => Site::SourceEdit(candidate.message, text),
                            Edit::Review(text) => Site::ReviewEdit(candidate.message, text),
                        };
                        emit(root, item, &candidate, edit, diagnostics, &mut emitted);
                    } else if let crate::collection_checks::Site::SetContainsOrInsert(pair) = site {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::PrimarySpans(&pair.ranges),
                            diagnostics,
                            &mut emitted,
                        );
                    } else if let crate::collection_checks::Site::ManualSliceSize(size) = site
                        && let Some(text) = size.replacement(facts)
                    {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::SourceEdit(candidate.message, &text),
                            diagnostics,
                            &mut emitted,
                        );
                    } else if let crate::collection_checks::Site::SliceFill(fill) = site {
                        let (text, has_comments) = fill.replacement();
                        let edit = if has_comments {
                            Site::ReviewEdit(candidate.message, text)
                        } else {
                            Site::SourceEdit(candidate.message, text)
                        };
                        emit(root, item, &candidate, edit, diagnostics, &mut emitted);
                    } else if let crate::collection_checks::Site::MapEntry(entry) = site
                        && let Some(text) = entry.replacement(facts)
                    {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::SourceEdit(candidate.message, &text),
                            diagnostics,
                            &mut emitted,
                        );
                    } else if let crate::collection_checks::Site::NeedlessCollect(collect) = site
                        && let Some(edits) = collect.indirect_edits()
                    {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::MaybeIncorrectChanges(edits),
                            diagnostics,
                            &mut emitted,
                        );
                    } else if let crate::collection_checks::Site::NeedlessCollect(collect) = site
                        && let Some(edit) = collect.direct_edit()
                    {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::ChangesWithPrimarySpans {
                                spans: std::slice::from_ref(&candidate.range),
                                edits: std::slice::from_ref(edit),
                                message: candidate.message,
                            },
                            diagnostics,
                            &mut emitted,
                        );
                    } else if let crate::collection_checks::Site::NeedlessCollect(collect) = site
                        && collect.has_empty_replacement()
                    {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::ChangesWithPrimarySpans {
                                spans: std::slice::from_ref(&candidate.range),
                                edits: &[whippy_resolved_rules::SourceEdit {
                                    range: candidate.range,
                                    replacement: String::new(),
                                }],
                                message: candidate.message,
                            },
                            diagnostics,
                            &mut emitted,
                        );
                    } else if let crate::collection_checks::Site::DerefSlice(slice) = site
                        && let Some(replacement) = slice.replacement(facts)
                    {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::ChangesWithPrimarySpans {
                                spans: std::slice::from_ref(&candidate.range),
                                edits: &[whippy_resolved_rules::SourceEdit {
                                    range: candidate.range,
                                    replacement,
                                }],
                                message: candidate.message,
                            },
                            diagnostics,
                            &mut emitted,
                        );
                    } else if let crate::collection_checks::Site::ClonedInsteadOfCopied(cloned) =
                        site
                        && let Some((_, edit)) = cloned.check(
                            facts,
                            item.package.settings.msrv.as_deref(),
                            manifest_msrv,
                        )
                    {
                        emit(
                            root,
                            item,
                            &candidate,
                            Site::ChangesWithPrimarySpans {
                                spans: std::slice::from_ref(&candidate.range),
                                edits: std::slice::from_ref(&edit),
                                message: candidate.message,
                            },
                            diagnostics,
                            &mut emitted,
                        );
                    } else {
                        semantic.push(candidate);
                    }
                }
            }
            for binding in &file.single_bindings {
                if !binding.is_array_length()
                    || !item.includes(binding.range)
                    || !item.enabled(
                        binding.range,
                        &whippy_syntax_rules::match_single_binding::LINT,
                    )
                {
                    continue;
                }
                if let Some(candidate) = binding.check(facts)
                    && let Some((range, replacement)) = binding.array_length_edit()
                {
                    let edits = [whippy_resolved_rules::SourceEdit {
                        range,
                        replacement: replacement.to_owned(),
                    }];
                    emit(
                        root,
                        item,
                        &candidate,
                        Site::MaybeIncorrectChanges(&edits),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
            for format in file
                .format_literals
                .iter()
                .filter(|format| format.is_standard(facts))
            {
                for candidate in &format.candidates {
                    if item.includes(candidate.range) {
                        emit(
                            root,
                            item,
                            candidate,
                            Site::Source(None),
                            diagnostics,
                            &mut emitted,
                        );
                    }
                }
                semantic.extend(format.hashes.iter().filter(raw_hashes).map(raw_candidate));
            }
        }
        semantic.extend(module_file(item));
        if item.private_functions()
            && file
                .invocations
                .iter()
                .filter(|call| item.includes(call.range))
                .all(|call| {
                    item.source.physical.strip_prefix(root).is_ok_and(|path| {
                        observations
                            .get(path, item.unit())
                            .is_some_and(|facts| call.uses_written_names(facts))
                    })
                })
        {
            for (range, message) in &file.unreferenced {
                if item.includes(*range) {
                    emit(
                        root,
                        item,
                        &whippy_syntax_rules::dead_code::unused(*range),
                        Site::PrimaryMessage(message),
                        diagnostics,
                        &mut emitted,
                    );
                }
            }
        }
        // A marked call returning a marked type has two independent obligations.
        let mut seen = std::collections::HashSet::new();
        semantic.retain(|candidate| {
            // Each resolved invocation can report the same written template span.
            if candidate.lint.name == whippy_syntax_rules::double_parens::LINT.name {
                return true;
            }
            let origin = (candidate.lint.name == whippy_resolved_rules::unused_must_use::LINT.name
                || candidate.lint.name == whippy_syntax_rules::float_powf::LINT.name)
                .then_some(candidate.message);
            seen.insert((candidate.lint.name, candidate.range, origin))
        });
        for (candidate, place) in defined_elsewhere(root, item, observations)
            .into_iter()
            .chain(template_diagnostics(root, item, observations))
        {
            if item.includes(candidate.range) {
                emit(
                    root,
                    item,
                    &candidate,
                    Site::Expansion(place),
                    diagnostics,
                    &mut emitted,
                );
            }
        }
        unexpanded(root, item, observations, &mut skipped);
        semantic.extend(file.signatures.iter().filter_map(|signature| {
            signature.anchored(
                item.package.settings.too_many_arguments_threshold,
                &item.excluded,
                item.profile.argument_anchor(),
            )
        }));
        semantic.extend(file.boolean_parameters.iter().filter_map(|function| {
            function.check(item.package.settings.max_fn_params_bools, &item.excluded)
        }));
        for marked in &file.marked_items {
            if item.includes(marked.candidate.range) {
                emit(
                    root,
                    item,
                    &marked.candidate,
                    Site::SourceAt(marked.line_start),
                    diagnostics,
                    &mut emitted,
                );
            }
        }
        for (candidate, message) in &file.method_sites.length_traits {
            if item.includes(candidate.range) {
                emit(
                    root,
                    item,
                    candidate,
                    Site::PrimaryMessage(message),
                    diagnostics,
                    &mut emitted,
                );
            }
        }
        for length in &file.method_sites.lengths {
            if item.includes(length.candidate.range) && item.includes(length.declaration) {
                emit(
                    root,
                    item,
                    &length.candidate,
                    Site::WithDeclaration(
                        length.declaration,
                        &length.candidate.message.replacen(
                            "type ",
                            &format!("type `{}` ", length.name),
                            1,
                        ),
                    ),
                    diagnostics,
                    &mut emitted,
                );
            }
        }
        let attributes = file.attribute_candidates.iter().filter(|candidate| {
            item.visit.target.mode == whippy_targets::Mode::Test
                || !file.in_test_scope(candidate.range)
        });
        let written = file
            .candidates
            .iter()
            .enumerate()
            .filter_map(|(index, candidate)| {
                use crate::facts::CandidateDetail;
                if item.profile == crate::profile::Profile::Native
                    && matches!(
                        file.candidate_details.get(&index),
                        Some(CandidateDetail::CompatibilityOnly)
                    )
                {
                    return None;
                }
                let site = match file.candidate_details.get(&index) {
                    Some(CandidateDetail::BindingPrimarySpans(spans)) => Site::PrimarySpans(spans),
                    Some(CandidateDetail::MachineEditsWithPrimarySpans {
                        primary_spans,
                        edits,
                        message,
                    }) => Site::ChangesWithPrimarySpans {
                        spans: primary_spans,
                        edits,
                        message,
                    },
                    Some(CandidateDetail::MachineEdits(edits)) => Site::Changes(edits),
                    Some(CandidateDetail::MachineEditsWithRange(edits)) => {
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits,
                            message: candidate.message,
                        }
                    },
                    Some(CandidateDetail::MaybeIncorrectEdits(edits)) => {
                        Site::MaybeIncorrectChanges(edits)
                    },
                    Some(CandidateDetail::PlaceholderEdit(edit)) => {
                        if candidate.lint.name
                            == whippy_syntax_rules::impl_trait_in_params::LINT.name
                            && file.in_test_scope(candidate.range)
                        {
                            return None;
                        }
                        Site::PlaceholderEditAt(edit.range, &edit.replacement)
                    },
                    Some(CandidateDetail::PrimaryMessage(message)) => Site::PrimaryMessage(message),
                    Some(CandidateDetail::TestRename(name)) => {
                        Site::ReviewEdit(candidate.message, name)
                    },
                    Some(CandidateDetail::CompatibilityOnly) | None => source_site(candidate),
                };
                Some((candidate, site))
            });
        let configured_notice = item.configured_restriction_notice();
        let other = semantic
            .iter()
            .chain(attributes)
            .chain(configured_notice.iter())
            .map(|candidate| (candidate, source_site(candidate)));
        for (candidate, site) in written.chain(other) {
            if candidate.lint.name == whippy_resolved_rules::needless_range_loop::LINT.name
                && resolved_range_loops.contains(&candidate.range.start())
            {
                continue;
            }
            if (candidate.lint.name == whippy_syntax_rules::redundant_test_prefix::LINT.name
                || candidate.lint.name == whippy_syntax_rules::tests_outside_test_module::LINT.name)
                && item.visit.target.mode != whippy_targets::Mode::Test
            {
                continue;
            }
            if candidate.lint.name == whippy_syntax_rules::struct_field_names::LINT.name
                && ["struct-field-name-threshold", "avoid-breaking-exported-api"]
                    .iter()
                    .any(|key| item.package.settings.unhandled.contains_key(*key))
            {
                continue;
            }
            if candidate.lint.name == whippy_syntax_rules::struct_excessive_bools::LINT.name
                && item
                    .package
                    .settings
                    .unhandled
                    .contains_key("max-struct-bools")
            {
                continue;
            }
            if item.includes(candidate.range) {
                let manual_changes = (candidate.lint.name
                    == whippy_invocation_rules::manual_assert_eq::LINT.name)
                    .then(|| {
                        file.invocations
                            .iter()
                            .find(|invocation| invocation.range == candidate.range)?
                            .manual_assert_edits(candidate.range)
                            .map(|edits| {
                                edits.changes.map(|edit| whippy_resolved_rules::SourceEdit {
                                    range: edit.range,
                                    replacement: edit.replacement.to_owned(),
                                })
                            })
                    })
                    .flatten();
                if let Some(changes) = manual_changes {
                    emit(
                        root,
                        item,
                        candidate,
                        Site::ChangesWithPrimarySpans {
                            spans: std::slice::from_ref(&candidate.range),
                            edits: &changes,
                            message: candidate.message,
                        },
                        diagnostics,
                        &mut emitted,
                    );
                } else {
                    emit(root, item, candidate, site, diagnostics, &mut emitted);
                }
            }
        }
    }
    count_unexpanded(skipped, gaps);
    // A descendant can satisfy an expectation on its parent.
    let whole = items.filter(|item| {
        item.source.activation == whippy_modules::Activation::Active
            && matches!(item.checked, Checked::Whole)
    });
    for item in whole {
        for target in item.context.pending() {
            if item.written_context.fulfilled(target.range) {
                continue;
            }
            let native_unmet = || {
                if !native.covers_expectation(&target.name)
                    || item.has_child_modules
                    || gaps.iter().any(|gap| matches!(gap, Gap::NativeLint { .. }))
                {
                    return None;
                }
                Some(whippy_syntax_rules::unfulfilled_lint_expectations::unfulfilled(target.range))
            };
            let Some(candidate) = whippy_syntax_rules::unfulfilled_lint_expectations::check(
                &target.name,
                target.range,
                &item.source.facts.signatures,
            )
            .or_else(|| {
                whippy_syntax_rules::unfulfilled_lint_expectations::indexing(
                    &target.name,
                    target.range,
                    &item.source.facts.slice_accessors,
                )
            })
            .or_else(|| {
                let Ok(path) = item.source.physical.strip_prefix(root) else {
                    return None;
                };
                whippy_syntax_rules::unfulfilled_lint_expectations::parameter(
                    &target.name,
                    target.range,
                    &item.source.facts.parameters,
                    observations.get(path, item.unit())?,
                )
            })
            .or_else(native_unmet) else {
                gaps.insert(Gap::UncheckedExpectation {
                    target: target.name.to_owned(),
                });
                continue;
            };
            emit(
                root,
                item,
                &candidate,
                Site::Source(target.reason.as_deref()),
                diagnostics,
                &mut emitted,
            );
        }
    }
}

fn affected_candidates(
    root: &Path,
    item: &Active<'_>,
    held: &[TextRange],
    observations: &crate::methods::Observations,
) -> Vec<whippy_candidate::Candidate> {
    let Some(facts) = item
        .source
        .physical
        .strip_prefix(root)
        .ok()
        .and_then(|relative| observations.get(relative, item.unit()))
    else {
        return Vec::new();
    };
    let mut result = Vec::new();
    if let Some(settings) = &item.package.added {
        for reference in &item.source.facts.references {
            result.extend(whippy_resolved_rules::disallowed_types::check(
                reference, facts, settings,
            ));
        }
        for call in &item.source.facts.invocations {
            result.extend(whippy_invocation_rules::disallowed_macros::check(
                call.range, facts, settings,
            ));
        }
        let mut seen = std::collections::HashSet::new();
        result.retain(|c| item.includes(c.range) && seen.insert((c.lint.name, c.range)));
    }
    result.extend(item.sizes(held).filter_map(|site| {
        whippy_resolved_rules::large_enum_variant::check(
            site,
            facts,
            item.package.settings.enum_variant_size_threshold,
        )
    }));
    result
}

#[derive(PartialEq, Eq, Hash)]
struct FindingKey<'a> {
    manifest: &'a Path,
    target: &'a str,
    entry: &'a Path,
    file: &'a Path,
    module: Vec<&'a str>,
    lint: &'static str,
    range: TextRange,
    message: &'static str,
    place: Option<Location>,
}

enum Site<'a> {
    Source(Option<&'a str>),
    PrimaryMessage(&'a str),
    SourceMessage(&'a str),
    Removal(whippy_resolved_rules::needless_nonzero_get::Removal),
    SourceEdit(&'a str, &'a str),
    ReviewEdit(&'a str, &'a str),
    PrimaryReviewEdit(&'a str, &'a str),
    PlaceholderEdit(&'a str),
    ScopedPlaceholder(TextRange, &'a str),
    PlaceholderEditAt(TextRange, &'a str),
    UnspecifiedEdit(&'a str),
    UnspecifiedEditAt(TextRange, &'a str),
    Changes(&'a [whippy_resolved_rules::SourceEdit]),
    PlaceholderChanges(&'a str, &'a [whippy_resolved_rules::SourceEdit]),
    MaybeIncorrectChanges(&'a [whippy_resolved_rules::SourceEdit]),
    SuggestionGroups(&'a [Vec<whippy_resolved_rules::SourceEdit>], bool),
    ChangesWithPrimarySpans {
        spans: &'a [TextRange],
        edits: &'a [whippy_resolved_rules::SourceEdit],
        message: &'a str,
    },
    SourceAt(ra_ap_syntax::TextSize),
    PrimarySpans(&'a [TextRange]),
    PrimaryRange,
    Crate,
    Expansion(Location),
    Condition(TextRange),
    Written(TextRange),
    Attribute(TextRange),
    WithDeclaration(TextRange, &'a str),
}

fn emit<'a>(
    root: &Path,
    item: &Active<'a>,
    candidate: &whippy_candidate::Candidate,
    site: Site<'_>,
    diagnostics: &mut Vec<Diagnostic>,
    emitted: &mut Emitted<'a>,
) {
    // Clippy gives non_ascii_literal precedence for both written and formatted literals.
    if candidate.lint.name == whippy_syntax_rules::unicode_not_nfc::LINT.name
        && item.enabled(
            candidate.range,
            &whippy_syntax_rules::non_ascii_literal::LINT,
        )
    {
        return;
    }
    let file = &item.source.facts;
    let visit = item.visit;
    use whippy_levels::Level;
    use whippy_scopes::Decision;
    let record = || {
        item.context
            .record(candidate.range, &item.package.levels, candidate.lint)
    };
    let start = match &site {
        Site::SourceAt(offset) => *offset,
        Site::Source(_)
        | Site::SourceMessage(_)
        | Site::Removal(_)
        | Site::SourceEdit(_, _)
        | Site::UnspecifiedEdit(_)
        | Site::UnspecifiedEditAt(..)
        | Site::PrimaryReviewEdit(..)
        | Site::ReviewEdit(..)
        | Site::Changes(_)
        | Site::MaybeIncorrectChanges(_)
        | Site::SuggestionGroups(..)
        | Site::PlaceholderChanges(..)
        | Site::ChangesWithPrimarySpans { .. }
        | Site::PrimarySpans(_)
        | Site::ScopedPlaceholder(..)
        | Site::PlaceholderEdit(_)
        | Site::PlaceholderEditAt(..)
        | Site::PrimaryMessage(_)
        | Site::PrimaryRange
        | Site::Crate
        | Site::Expansion(_)
        | Site::Condition(_)
        | Site::Written(_)
        | Site::Attribute(_)
        | Site::WithDeclaration(..) => candidate.range.start(),
    };
    let suggestion_groups = match &site {
        Site::SuggestionGroups(groups, maybe_incorrect) => Some((*groups, *maybe_incorrect)),
        _ => None,
    };
    let expression_edit = file
        .expression_edits
        .get(&(candidate.lint.name, candidate.range));
    let primary_ranges = match &site {
        Site::Source(_)
            if candidate.lint.name
                == whippy_syntax_rules::unfulfilled_lint_expectations::LINT.name
                || candidate.lint.name == whippy_syntax_rules::trailing_empty_array::LINT.name
                || candidate.lint.name == whippy_resolved_rules::option_env_unwrap::LINT.name
                || candidate.lint.name == whippy_resolved_rules::modulo_arithmetic::LINT.name
                || candidate.lint.name == whippy_resolved_rules::or_fun_call::LINT.name
                || candidate.lint.name
                    == whippy_resolved_rules::collection_is_never_read::LINT.name
                || candidate.lint.name == whippy_syntax_rules::manual_let_else::LINT.name
                || candidate.lint.name == whippy_syntax_rules::redundant_else::LINT.name
                || candidate.lint.name
                    == whippy_syntax_rules::diverging_sub_expression::LINT.name =>
        {
            Some(std::slice::from_ref(&candidate.range))
        },
        Site::UnspecifiedEditAt(..)
            if candidate.lint.name == whippy_resolved_rules::assigning_clones::LINT.name
                || candidate.lint.name == whippy_resolved_rules::ref_option::LINT.name =>
        {
            Some(std::slice::from_ref(&candidate.range))
        },
        Site::UnspecifiedEditAt(..)
            if candidate.lint.name
                == whippy_resolved_rules::needless_pass_by_ref_mut::LINT.name =>
        {
            Some(std::slice::from_ref(&candidate.range))
        },
        Site::UnspecifiedEdit(_)
            if candidate.lint.name == whippy_resolved_rules::vec_box::LINT.name
                || candidate.lint.name == whippy_syntax_rules::nonminimal_bool::LINT.name =>
        {
            Some(std::slice::from_ref(&candidate.range))
        },
        Site::SourceEdit(..)
            if candidate.lint.name == whippy_invocation_rules::dbg_macro::LINT.name
                || candidate.lint.name == whippy_syntax_rules::assign_op_pattern::LINT.name
                || candidate.lint.name == whippy_syntax_rules::range_plus_one::LINT.name
                || candidate.lint.name == whippy_syntax_rules::wildcard_imports::LINT.name =>
        {
            Some(std::slice::from_ref(&candidate.range))
        },
        Site::Source(_)
            if candidate.lint.name
                == whippy_resolved_rules::declare_interior_mutable_const::LINT.name =>
        {
            Some(std::slice::from_ref(&candidate.range))
        },
        Site::Source(_) if expression_edit.is_some() => {
            Some(std::slice::from_ref(&candidate.range))
        },
        Site::PrimarySpans(spans) => Some(*spans),
        Site::ChangesWithPrimarySpans { spans, .. } => Some(*spans),
        Site::PrimaryReviewEdit(..)
        | Site::PrimaryMessage(_)
        | Site::ScopedPlaceholder(..)
        | Site::PlaceholderEdit(_)
        | Site::PlaceholderEditAt(..)
        | Site::WithDeclaration(..)
        | Site::PrimaryRange => Some(std::slice::from_ref(&candidate.range)),
        Site::PlaceholderChanges(..)
        | Site::MaybeIncorrectChanges(_)
        | Site::SuggestionGroups(..) => Some(std::slice::from_ref(&candidate.range)),
        Site::Source(_)
        | Site::SourceMessage(_)
        | Site::Removal(_)
        | Site::SourceEdit(_, _)
        | Site::UnspecifiedEdit(_)
        | Site::UnspecifiedEditAt(..)
        | Site::ReviewEdit(..)
        | Site::Changes(_)
        | Site::SourceAt(_)
        | Site::Crate
        | Site::Expansion(_)
        | Site::Condition(_)
        | Site::Written(_)
        | Site::Attribute(_) => None,
    };
    let changes = match &site {
        Site::PlaceholderChanges(_, changes)
        | Site::Changes(changes)
        | Site::MaybeIncorrectChanges(changes)
        | Site::ChangesWithPrimarySpans { edits: changes, .. } => Some(*changes),
        _ => None,
    };
    let changes_applicability = match &site {
        Site::ChangesWithPrimarySpans { .. }
            if candidate.lint.name == whippy_resolved_rules::unnecessary_box_returns::LINT.name =>
        {
            diagnostic::Applicability::Unspecified
        },
        Site::MaybeIncorrectChanges(_) => diagnostic::Applicability::MaybeIncorrect,
        Site::PlaceholderChanges(..) => diagnostic::Applicability::HasPlaceholders,
        _ => diagnostic::Applicability::MachineApplicable,
    };
    use whippy_resolved_rules::needless_nonzero_get::Removal;
    let edit_range = match &site {
        Site::Removal(Removal::Machine(range) | Removal::Review(range))
        | Site::PlaceholderEditAt(range, _)
        | Site::UnspecifiedEditAt(range, _) => *range,
        _ => candidate.range,
    };
    let placeholder = candidate.lint.name == whippy_resolved_rules::or_fun_call::LINT.name
        || matches!(
            &site,
            Site::ScopedPlaceholder(..) | Site::PlaceholderEdit(_) | Site::PlaceholderEditAt(..)
        );
    let unspecified = matches!(
        &site,
        Site::UnspecifiedEdit(_) | Site::UnspecifiedEditAt(..)
    );
    let review_edit = matches!(
        &site,
        Site::PrimaryReviewEdit(..) | Site::ReviewEdit(..) | Site::Removal(Removal::Review(_))
    );
    let (replacement, custom_message) = match &site {
        Site::Removal(_) => (Some(""), None),
        Site::PrimaryReviewEdit(message, text)
        | Site::SourceEdit(message, text)
        | Site::ReviewEdit(message, text) => (Some(*text), Some(*message)),
        Site::ScopedPlaceholder(_, text)
        | Site::PlaceholderEdit(text)
        | Site::PlaceholderEditAt(_, text)
        | Site::UnspecifiedEdit(text)
        | Site::UnspecifiedEditAt(_, text) => (Some(*text), None),
        Site::PlaceholderChanges(message, _)
        | Site::WithDeclaration(_, message)
        | Site::PrimaryMessage(message)
        | Site::SourceMessage(message)
        | Site::ChangesWithPrimarySpans { message, .. } => (None, Some(*message)),
        Site::Source(_)
        | Site::Changes(_)
        | Site::MaybeIncorrectChanges(_)
        | Site::SuggestionGroups(..)
        | Site::SourceAt(_)
        | Site::PrimarySpans(_)
        | Site::PrimaryRange
        | Site::Crate
        | Site::Expansion(_)
        | Site::Condition(_)
        | Site::Written(_)
        | Site::Attribute(_) => (None, None),
    };
    let (decision, reason, place) = match site {
        Site::SourceAt(_)
        | Site::SourceMessage(_)
        | Site::Removal(_)
        | Site::SourceEdit(_, _)
        | Site::UnspecifiedEdit(_)
        | Site::UnspecifiedEditAt(..)
        | Site::PrimaryReviewEdit(..)
        | Site::ReviewEdit(..)
        | Site::Changes(_)
        | Site::MaybeIncorrectChanges(_)
        | Site::SuggestionGroups(..)
        | Site::PlaceholderChanges(..)
        | Site::ChangesWithPrimarySpans { .. }
        | Site::PrimarySpans(_)
        | Site::PlaceholderEdit(_)
        | Site::PlaceholderEditAt(..)
        | Site::PrimaryMessage(_)
        | Site::PrimaryRange => (record(), None, None),
        Site::Source(reason) => (record(), reason, None),
        Site::Crate => (
            item.crate_context
                .record(candidate.range, &item.package.levels, candidate.lint),
            None,
            None,
        ),
        Site::Expansion(place) => (record(), None, Some(place)),
        Site::Written(scope) => (
            item.written_context
                .record(scope, &item.package.levels, candidate.lint),
            None,
            None,
        ),
        Site::ScopedPlaceholder(scope, _) | Site::Attribute(scope) => (
            item.context
                .record(scope, &item.package.levels, candidate.lint),
            None,
            None,
        ),
        Site::WithDeclaration(declaration, _) => {
            let decision = record();
            let declaration_decision =
                item.context
                    .record(declaration, &item.package.levels, candidate.lint);
            if matches!(decision, Decision::Expected | Decision::Set(Level::Allow))
                || matches!(
                    declaration_decision,
                    Decision::Expected | Decision::Set(Level::Allow)
                )
            {
                return;
            }
            (decision, None, None)
        },
        Site::Condition(owner) => (
            item.context
                .record_condition(owner, &item.package.levels, candidate.lint),
            None,
            None,
        ),
    };
    let severity = match decision {
        Decision::Expected | Decision::Set(Level::Allow) => return,
        Decision::Set(Level::Warn) => diagnostic::Severity::Warning,
        Decision::Set(Level::Deny | Level::Forbid) => diagnostic::Severity::Error,
    };
    let unit = visit.target;
    if let Emitted::Compact(previous) = emitted {
        let key = FindingKey {
            manifest: unit.package.manifest_path.as_std_path(),
            target: &unit.target.name,
            entry: unit.target.src_path.as_std_path(),
            file: &visit.path,
            module: visit.logical.iter().map(|name| name.0.as_str()).collect(),
            lint: candidate.lint.name,
            range: candidate.range,
            message: candidate.message,
            place: place.clone(),
        };
        if *previous.entry(key).or_insert(unit.mode) != unit.mode {
            return;
        }
    }
    let site = match place {
        None => diagnostic::site(root, visit, file.position(start)),
        Some(Location { path, line, column }) => diagnostic::Site {
            path,
            ..diagnostic::site(root, visit, Some(diagnostic::Position { line, column }))
        },
    };
    let projection = (candidate.lint.name == whippy_resolved_rules::option_as_ref_deref::LINT.name)
        .then(|| file.option_projections.get(&candidate.range))
        .flatten();
    use whippy_syntax_rules::question_mark::Edit as QuestionEdit;
    let question = (candidate.lint.name == whippy_syntax_rules::question_mark::LINT.name)
        .then(|| file.maybe_flow.question_edit(candidate.range))
        .flatten();
    let review_question = matches!(question, Some(QuestionEdit::Review(_)));
    let pointer_offset = (candidate.lint.name
        == whippy_resolved_rules::ptr_offset_by_literal::LINT.name)
        .then(|| {
            file.pointer_offset_edits
                .iter()
                .find(|edit| edit.call == candidate.range)
        })
        .flatten();
    let grouped_suggestions = match suggestion_groups {
        Some((groups, maybe_incorrect)) => groups
            .iter()
            .map(|group| {
                group
                    .iter()
                    .map(|change| {
                        Some(diagnostic::Edit {
                            source: source_range(file, change.range, &site.path)?,
                            replacement: change.replacement.clone(),
                        })
                    })
                    .collect::<Option<Vec<_>>>()
                    .map(|edits| diagnostic::Suggestion {
                        applicability: if maybe_incorrect {
                            diagnostic::Applicability::MaybeIncorrect
                        } else {
                            diagnostic::Applicability::MachineApplicable
                        },
                        edits,
                    })
            })
            .collect::<Option<Vec<_>>>(),
        None => None,
    };
    let suggestions = if let Some(groups) = grouped_suggestions {
        groups
    } else if let Some(edit) = pointer_offset.filter(|edit| !edit.changes.is_empty()) {
        edit.changes
            .iter()
            .map(|change| {
                Some(diagnostic::Edit {
                    source: source_range(file, change.range, &site.path)?,
                    replacement: change.replacement.clone(),
                })
            })
            .collect::<Option<Vec<_>>>()
            .map(|edits| diagnostic::Suggestion {
                applicability: diagnostic::Applicability::MachineApplicable,
                edits,
            })
            .into_iter()
            .collect()
    } else if let Some(text) = question
        .map(|edit| match edit {
            QuestionEdit::Review(text) | QuestionEdit::Machine(text) => text,
        })
        .or(replacement)
        .or_else(|| expression_edit.map(String::as_str))
        .or_else(|| {
            (candidate.lint.name == whippy_resolved_rules::partialeq_to_none::LINT.name)
                .then(|| file.none_edits.get(&candidate.range))
                .flatten()
                .map(String::as_str)
        })
        .or_else(|| {
            if candidate.lint.name != whippy_syntax_rules::needless_match::LINT.name {
                return None;
            }
            file.control_flow
                .rebuilt
                .iter()
                .find(|site| site.range == candidate.range)?
                .replacement
                .as_deref()
        })
        .or_else(|| projection.map(|edit| edit.replacement.as_str()))
    {
        source_range(file, edit_range, &site.path)
            .map(|source| diagnostic::Suggestion {
                applicability: if placeholder {
                    diagnostic::Applicability::HasPlaceholders
                } else if unspecified {
                    diagnostic::Applicability::Unspecified
                } else if review_edit
                    || review_question
                    || candidate.lint.name
                        == whippy_resolved_rules::explicit_counter_loop::LINT.name
                {
                    diagnostic::Applicability::MaybeIncorrect
                } else {
                    diagnostic::Applicability::MachineApplicable
                },
                edits: vec![diagnostic::Edit {
                    source,
                    replacement: text.to_owned(),
                }],
            })
            .into_iter()
            .collect()
    } else if let Some(changes) = changes {
        changes
            .iter()
            .map(|change| {
                Some(diagnostic::Edit {
                    source: source_range(file, change.range, &site.path)?,
                    replacement: change.replacement.to_owned(),
                })
            })
            .collect::<Option<Vec<_>>>()
            .map(|edits| diagnostic::Suggestion {
                applicability: changes_applicability,
                edits,
            })
            .into_iter()
            .collect()
    } else if candidate.lint.name == whippy_syntax_rules::doc_lazy_continuation::LINT.name {
        file.doc_lazy_continuations
            .iter()
            .find(|edit| edit.candidate == candidate.range)
            .and_then(|edit| {
                Some(diagnostic::Suggestion {
                    applicability: diagnostic::Applicability::MaybeIncorrect,
                    edits: vec![diagnostic::Edit {
                        source: source_range(file, edit.insertion, &site.path)?,
                        replacement: edit.replacement.clone(),
                    }],
                })
            })
            .into_iter()
            .collect()
    } else if candidate.lint.name == whippy_resolved_rules::eager_transmute::LINT.name {
        file.eager_edits
            .iter()
            .find(|edit| edit.call == candidate.range)
            .and_then(|edit| {
                Some(diagnostic::Suggestion {
                    applicability: diagnostic::Applicability::MaybeIncorrect,
                    edits: vec![
                        diagnostic::Edit {
                            source: source_range(file, edit.method, &site.path)?,
                            replacement: "then".into(),
                        },
                        diagnostic::Edit {
                            source: source_range(file, edit.insertion, &site.path)?,
                            replacement: "|| ".into(),
                        },
                    ],
                })
            })
            .into_iter()
            .collect()
    } else if candidate.lint.name == whippy_syntax_rules::never_loop::LINT.name {
        let flow = &file.control_flow;
        flow.reductions
            .iter()
            .find(|r| r.range == candidate.range)
            .map(|r| {
                (
                    r.range,
                    format!("if let Some(x) = {}.next() {{ ... }}", r.receiver),
                    diagnostic::Applicability::MaybeIncorrect,
                )
            })
            .or_else(|| {
                flow.loop_headers
                    .iter()
                    .find(|(range, _, _)| *range == candidate.range)
                    .map(|(_, header, text)| {
                        (
                            *header,
                            text.to_owned(),
                            diagnostic::Applicability::HasPlaceholders,
                        )
                    })
            })
            .and_then(|(range, replacement, applicability)| {
                Some(diagnostic::Suggestion {
                    applicability,
                    edits: vec![diagnostic::Edit {
                        source: source_range(file, range, &site.path)?,
                        replacement,
                    }],
                })
            })
            .into_iter()
            .collect()
    } else if candidate.lint.name == whippy_syntax_rules::collapsible_match::LINT.name {
        file.control_flow
            .guards
            .get(&candidate.range)
            .and_then(|changes| {
                let edits = changes
                    .iter()
                    .map(|change| {
                        Some(diagnostic::Edit {
                            source: source_range(file, change.range, &site.path)?,
                            replacement: change.replacement.to_owned(),
                        })
                    })
                    .collect::<Option<Vec<_>>>()?;
                Some(diagnostic::Suggestion {
                    applicability: diagnostic::Applicability::MachineApplicable,
                    edits,
                })
            })
            .into_iter()
            .collect()
    } else if candidate.lint.name == whippy_syntax_rules::needless_raw_string_hashes::LINT.name {
        raw_hash_suggestion(file, candidate.range, &site.path)
            .into_iter()
            .collect()
    } else {
        Vec::new()
    };
    let primary_spans = primary_ranges
        .and_then(|spans| {
            spans
                .iter()
                .map(|range| source_range(file, *range, &site.path))
                .collect()
        })
        .unwrap_or_default();
    let message = if let Some(edit) = pointer_offset {
        edit.message.clone()
    } else if let Some(edit) = projection {
        edit.message.clone()
    } else if candidate.lint.name == whippy_syntax_rules::unused_variables::LINT.name
        && let Some(name) = expression_edit.and_then(|text| text.strip_prefix('_'))
    {
        format!("unused variable: `{name}`")
    } else if let Some(message) = custom_message {
        message.to_owned()
    } else if candidate.lint.name == whippy_resolved_rules::unnecessary_cast::LINT.name
        && let Some(description) = file.cast_descriptions.get(&candidate.range)
    {
        description.message()
    } else if candidate.lint.name == whippy_syntax_rules::unnecessary_unwrap::LINT.name
        && let Some(site) = file.maybe_flow.direct_unwrap(candidate.range)
    {
        site.message()
    } else if candidate.lint.name == whippy_syntax_rules::unnecessary_unwrap::LINT.name
        && let Some(site) = file.maybe_flow.borrowed_unwrap(candidate.range)
    {
        site.message()
    } else if candidate.lint.name == whippy_resolved_rules::panicking_unwrap::LINT.name
        && file.maybe_flow.borrowed_unwrap(candidate.range).is_some()
    {
        "this call to `unwrap()` will always panic".to_owned()
    } else if candidate.lint.name == whippy_syntax_rules::struct_field_names::LINT.name
        && let Some(affix) = file.struct_field_affixes.get(&candidate.range)
    {
        affix.message()
    } else if candidate.lint.name == whippy_syntax_rules::fn_params_excessive_bools::LINT.name {
        format!(
            "more than {} bools in function parameters",
            item.package.settings.max_fn_params_bools
        )
    } else if candidate.lint.name == whippy_syntax_rules::min_ident_chars::LINT.name
        && item.package.settings.min_ident_chars_threshold > 1
        && let Ok(index) = file
            .min_ident_chars
            .binary_search_by_key(&candidate.range.start(), |site| site.range.start())
        && let Some(site) = file
            .min_ident_chars
            .get(index)
            .filter(|site| site.range == candidate.range)
        && let Some(message) =
            site.configured_message(item.package.settings.min_ident_chars_threshold)
    {
        message
    } else {
        candidate.message.to_owned()
    };
    diagnostics.push(Diagnostic {
        code: Code::Lint(candidate.lint, severity),
        message: match reason {
            Some(reason) => format!("{message} ({reason})"),
            None => message,
        },
        site: Some(site),
        suggestions,
        native_location: None,
        primary_spans,
    });
}

fn raw_hash_suggestion(
    file: &crate::facts::File,
    range: TextRange,
    path: &Path,
) -> Option<diagnostic::Suggestion> {
    let index = file
        .raw_hashes
        .binary_search_by_key(&range.start(), |hashes| hashes.range.start())
        .ok()?;
    let hashes = file
        .raw_hashes
        .get(index)
        .filter(|hashes| hashes.range == range)?;
    let edits = hashes
        .deletions
        .iter()
        .map(|deletion| {
            Some(diagnostic::Edit {
                source: source_range(file, *deletion, path)?,
                replacement: String::new(),
            })
        })
        .collect::<Option<Vec<_>>>()?;
    Some(diagnostic::Suggestion {
        applicability: diagnostic::Applicability::MachineApplicable,
        edits,
    })
}

fn source_range(
    file: &crate::facts::File,
    range: TextRange,
    path: &Path,
) -> Option<diagnostic::SourceRange> {
    let start = file.position(range.start())?;
    let end = file.position(range.end())?;
    Some(diagnostic::SourceRange {
        path: path.to_owned(),
        start,
        end_line: end.line,
        end_column: end.column,
    })
}

/// Where a macro was left unexpanded, one entry per site across all compilations.
type Skips = BTreeSet<(std::path::PathBuf, Skipped, u32, String)>;

fn unexpanded(
    root: &Path,
    item: &Active<'_>,
    observations: &crate::methods::Observations,
    skipped: &mut Skips,
) {
    let path = item.source.physical.as_ref();
    let Ok(relative) = path.strip_prefix(root) else {
        return;
    };
    let file = &item.source.facts;
    for (range, name) in file
        .opaque
        .iter()
        .filter(|(range, _)| item.includes(*range))
    {
        skipped.insert((
            relative.to_owned(),
            Skipped::ProcMacro,
            range.start().into(),
            name.clone(),
        ));
    }
    let Some(facts) = observations.get(relative, item.unit()) else {
        return;
    };
    for invocation in &file.invocations {
        let span = invocation.ask(true).span;
        if matches!(
            facts.answer(span, Want::Definition),
            Some(Answer::Unavailable(_))
        ) {
            skipped.insert((
                relative.to_owned(),
                Skipped::Unresolved,
                span.start,
                String::new(),
            ));
        }
        for left in facts
            .expansion(span)
            .into_iter()
            .flat_map(|expansion| &expansion.unexpanded)
        {
            skipped.insert((
                relative.to_owned(),
                left.reason,
                span.start,
                left.name.clone(),
            ));
        }
    }
}

fn count_unexpanded(skipped: Skips, gaps: &mut BTreeSet<Gap>) {
    let mut counts = std::collections::BTreeMap::<_, usize>::new();
    for (path, reason, _, name) in skipped {
        let count = counts.entry((path, reason, name)).or_default();
        *count = count.saturating_add(1);
    }
    gaps.extend(
        counts
            .into_iter()
            .map(|((path, reason, name), count)| Gap::Unexpanded {
                path,
                reason,
                name,
                count,
            }),
    );
}

/// Findings a macro definition wrote, checked at the invocation and shown there.
fn defined_elsewhere(
    root: &Path,
    item: &Active<'_>,
    observations: &crate::methods::Observations,
) -> Vec<(whippy_candidate::Candidate, Location)> {
    let Some(facts) = item
        .source
        .physical
        .strip_prefix(root)
        .ok()
        .and_then(|relative| observations.get(relative, item.unit()))
    else {
        return Vec::new();
    };
    item.source
        .facts
        .invocations
        .iter()
        .flat_map(|invocation| {
            whippy_invocation_rules::disallowed_macros::in_definitions(
                invocation,
                facts,
                &item.package.settings,
            )
        })
        .collect()
}

fn template_diagnostics(
    root: &Path,
    item: &Active<'_>,
    observations: &crate::methods::Observations,
) -> Vec<(whippy_candidate::Candidate, Location)> {
    use whippy_resolved_rules::{cast_lossless, cast_possible_truncation, cast_sign_loss};

    let file = &item.source.facts;
    let Ok(path) = item.source.physical.strip_prefix(root) else {
        return Vec::new();
    };
    let Some(facts) = observations.get(path, item.unit()) else {
        return Vec::new();
    };
    file.invocations
        .iter()
        .filter(|invocation| item.template_casts(invocation) || item.template_fields(invocation))
        .flat_map(|invocation| {
            let expansion = invocation.ask(true);
            facts
                .expansion(expansion.span)
                .into_iter()
                .flat_map(move |expansion| {
                    let casts = expansion.casts.iter().flat_map(move |cast| {
                        [
                            if cast.constant {
                                None
                            } else {
                                cast_lossless::expanded(invocation.range, cast)
                            },
                            cast_possible_truncation::expanded(invocation.range, cast),
                            cast_sign_loss::expanded(invocation.range, cast),
                        ]
                        .into_iter()
                        .flatten()
                        .map(move |finding| (cast.at, finding))
                    });
                    let fields = expansion.fields.iter().filter_map(move |field| {
                        whippy_syntax_rules::redundant_field_names::expanded(
                            invocation.range,
                            field,
                        )
                        .map(|finding| (field.at, finding))
                    });
                    casts.chain(fields)
                })
                .filter_map(move |(at, finding)| {
                    if !item.enabled(finding.range, finding.lint) {
                        return None;
                    }
                    let start = at.start.into();
                    let position = file.position(start)?;
                    item.includes(TextRange::new(start, at.end.into()))
                        .then_some((
                            finding,
                            Location {
                                path: path.to_owned(),
                                line: position.line,
                                column: position.column,
                            },
                        ))
                })
        })
        .collect()
}

fn module_file(item: &Active<'_>) -> Option<whippy_candidate::Candidate> {
    use whippy_modules::{ExternalPath, Origin};
    let package_root = item
        .visit
        .target
        .package
        .manifest_path
        .as_std_path()
        .parent()?;
    // A shared file outside the package still participates in all other rules.
    let Ok(package_path) = item.source.physical.strip_prefix(package_root) else {
        return None;
    };
    let module_path_source = match item.source.origin {
        Origin::Root => whippy_resolved_rules::mod_module_files::ModulePathSource::Root,
        Origin::External {
            path: ExternalPath::Conventional,
            ..
        } => whippy_resolved_rules::mod_module_files::ModulePathSource::Conventional,
        Origin::External {
            path: ExternalPath::Override,
            ..
        } => whippy_resolved_rules::mod_module_files::ModulePathSource::Override,
    };
    whippy_resolved_rules::mod_module_files::check(package_path, module_path_source)
        .or_else(|| {
            whippy_resolved_rules::self_named_module_files::check(
                package_path,
                module_path_source,
                item.has_child_modules,
            )
        })
        .filter(|candidate| item.enabled(candidate.range, candidate.lint))
}

fn resolved_candidates(
    root: &Path,
    item: &Active<'_>,
    observations: &crate::methods::Observations,
    type_complexity: &[whippy_candidate::Candidate],
) -> Vec<whippy_candidate::Candidate> {
    let path = item.source.physical.as_ref();
    let Ok(relative) = path.strip_prefix(root) else {
        return Vec::new();
    };
    let file = &item.source.facts;
    let available = observations.get(relative, item.unit());
    let mut candidates: Vec<_> = file.control_flow.candidates(item, available).collect();
    if let Some(facts) = available {
        candidates.extend(
            file.printed_pointers
                .iter()
                .flat_map(|site| site.candidates(facts)),
        );
    }
    candidates.extend(file.maybe_flow.candidates(item, available));
    candidates.extend(file.flow_checks.candidates(item, available));
    candidates.extend(
        file.equal_operands
            .iter()
            .filter_map(|site| site.check(available)),
    );
    if let Some(facts) = available {
        candidates.extend(file.unit_calls.candidates(facts));
    }
    let Some(facts) = available else {
        return candidates;
    };
    candidates.extend(file.wrapped_bool_guards.iter().filter_map(|site| {
        item.enabled(site.range, &whippy_syntax_rules::needless_bool::LINT)
            .then(|| site.check(facts))
            .flatten()
    }));
    let target = match item.visit.target.mode {
        whippy_targets::Mode::Normal => whippy_method_rules::Target::Normal,
        whippy_targets::Mode::Test => whippy_method_rules::Target::Test,
    };
    let invoked = match item.visit.target.mode {
        whippy_targets::Mode::Normal if item.visit.target.target.is_custom_build() => {
            whippy_invocation_rules::Target::BuildScript
        },
        whippy_targets::Mode::Normal => whippy_invocation_rules::Target::Normal,
        whippy_targets::Mode::Test => whippy_invocation_rules::Target::Test,
    };
    let settings = &item.package.settings;
    candidates.extend(file.regex_sites.iter().flat_map(|site| {
        [
            whippy_syntax_rules::invalid_regex::check(site, facts),
            whippy_syntax_rules::regex_creation_in_loops::check(site, facts),
        ]
        .into_iter()
        .flatten()
    }));
    candidates.extend(
        file.dangling_sites
            .iter()
            .filter(|site| {
                item.enabled(
                    site.range(),
                    &whippy_syntax_rules::manual_dangling_ptr::LINT,
                )
            })
            .filter_map(|site| site.check(facts)),
    );
    let target_at = |range: TextRange| {
        if invoked == whippy_invocation_rules::Target::Test
            && (settings.allow_panic_in_tests || settings.allow_dbg_in_tests)
            && matches!(item.source.origin, whippy_modules::Origin::Root)
            && !file.in_test_scope(range)
        {
            whippy_invocation_rules::Target::Harness
        } else {
            invoked
        }
    };
    let mut written_types = Vec::new();
    written_types.extend(
        file.option_option
            .iter()
            .filter_map(|site| site.check(facts)),
    );
    written_types.extend(
        file.borrowed_box
            .iter()
            .filter_map(|site| site.check(facts)),
    );
    written_types.extend(
        file.box_collection
            .iter()
            .filter_map(|site| site.check(facts)),
    );
    written_types.extend(file.linkedlist.iter().filter_map(|site| site.check(facts)));
    written_types.extend(file.vec_box.iter().filter_map(|site| site.check(facts)));
    written_types.extend(file.rc_buffer.iter().filter_map(|site| site.check(facts)));
    written_types.extend(
        file.redundant_allocations
            .iter()
            .filter_map(|site| site.check(facts)),
    );
    written_types.retain(|site| {
        item.includes(site.range) && !crate::complexity::masks_nested_type(type_complexity, site)
    });
    candidates.extend(whippy_resolved_rules::written_types::outermost(
        written_types.into_iter(),
    ));
    candidates.extend(
        file.implicit_returns
            .iter()
            .filter_map(|site| site.check(facts)),
    );
    candidates.extend(
        file.return_and_then
            .iter()
            .filter(|site| item.enabled(site.range, &whippy_resolved_rules::return_and_then::LINT))
            .filter_map(|site| site.check(facts)),
    );
    candidates.extend(
        file.c_void_returns
            .iter()
            .filter(|site| item.enabled(site.range, &whippy_resolved_rules::c_void_returns::LINT))
            .filter_map(|site| site.check(facts)),
    );
    candidates.extend(
        file.interior_const_declarations
            .iter()
            .filter_map(|site| site.check(facts)),
    );
    candidates.extend(
        file.interior_const_borrows
            .iter()
            .filter_map(|site| site.check(facts)),
    );
    candidates.extend(
        file.large_result_errors
            .iter()
            .filter_map(|site| site.check(facts)),
    );
    candidates.extend(
        file.unit_result_errors
            .iter()
            .filter_map(|site| site.check(facts)),
    );
    candidates.extend(
        file.mutable_key_types
            .iter()
            .filter_map(|site| site.check(facts)),
    );
    let explicit_writes = file
        .explicit_writes
        .iter()
        .copied()
        .filter(|range| item.explicit_write(*range))
        .filter_map(|range| whippy_invocation_rules::explicit_write::check(range, facts));
    let macros = file.invocations.iter().flat_map(|invocation| {
        let context = if invocation.constant() {
            whippy_method_rules::Context::Constant
        } else {
            whippy_method_rules::Context::Runtime
        };
        let inside = facts
            .expansion(invocation.ask(true).span)
            .into_iter()
            .flat_map(|expansion| &expansion.sites)
            .filter_map(move |site| {
                whippy_method_rules::Request::expanded(site, context, settings, target)
            });
        whippy_invocation_rules::direct(invocation, facts, settings, target_at(invocation.range))
            .into_iter()
            .chain(whippy_invocation_rules::disallowed_macros::check(
                invocation.range,
                facts,
                settings,
            ))
            .chain(inside)
            .filter(|candidate| {
                candidate.lint.name != whippy_invocation_rules::explicit_write::LINT.name
                    || item.explicit_write(candidate.range)
            })
    });
    // An unexpanded macro can use any import.
    let opaque = file.invocations.iter().any(|invocation| {
        facts
            .expansion(invocation.ask(true).span)
            .is_some_and(|expansion| !expansion.unexpanded.is_empty())
    });
    candidates.extend(
        file.requests
            .iter()
            .filter_map(|request| request.check(facts, settings, target))
            .chain(
                file.imports
                    .iter()
                    .filter(|_| !opaque)
                    .filter_map(|import| import.check(facts)),
            )
            .chain(file.wildcard_imports.check(facts, |spelling| {
                item.profile != crate::profile::Profile::Nagz
                    || spelling == whippy_syntax_rules::wildcard_imports::Spelling::Relative
            }))
            .chain(
                file.unused_locals.iter().filter_map(|&range| {
                    whippy_syntax_rules::unused_variables::local(range, facts)
                }),
            )
            .chain(
                file.parameters
                    .iter()
                    .filter_map(|parameter| parameter.check(facts)),
            )
            .chain(
                file.trailing_arrays
                    .iter()
                    .filter(|site| {
                        item.enabled(site.range, &whippy_syntax_rules::trailing_empty_array::LINT)
                    })
                    .filter_map(|site| site.check(facts)),
            )
            .chain(file.lossless_casts.iter().flat_map(|cast| {
                item.enabled(cast.range, &whippy_resolved_rules::cast_lossless::LINT)
                    .then(|| {
                        cast.check(
                            facts,
                            item.package.settings.msrv.as_deref(),
                            item.visit
                                .target
                                .package
                                .rust_version
                                .as_ref()
                                .map(|version| (version.major, version.minor)),
                        )
                    })
                    .flatten()
                    .into_iter()
                    .chain(
                        item.enabled(
                            cast.range,
                            &whippy_resolved_rules::cast_possible_truncation::LINT,
                        )
                        .then(|| {
                            whippy_resolved_rules::cast_possible_truncation::check(
                                cast,
                                facts,
                                item.profile.casts(),
                            )
                        })
                        .flatten(),
                    )
                    .chain(
                        item.enabled(cast.range, &whippy_resolved_rules::cast_possible_wrap::LINT)
                            .then(|| whippy_resolved_rules::cast_possible_wrap::check(cast, facts))
                            .flatten(),
                    )
                    .chain(
                        item.enabled(
                            cast.range,
                            &whippy_resolved_rules::cast_precision_loss::LINT,
                        )
                        .then(|| whippy_resolved_rules::cast_precision_loss::check(cast, facts))
                        .flatten(),
                    )
            }))
            .chain(file.lossless_casts.iter().filter_map(|cast| {
                item.enabled(cast.range, &whippy_resolved_rules::unnecessary_cast::LINT)
                    .then(|| whippy_resolved_rules::unnecessary_cast::check(cast, facts))
                    .flatten()
            }))
            .chain(file.mismatched_bit_widths.iter().filter_map(|site| {
                item.enabled(
                    site.range,
                    &whippy_resolved_rules::mismatched_bit_width_type::LINT,
                )
                .then(|| {
                    site.check(
                        facts,
                        item.package.settings.msrv.as_deref(),
                        item.visit
                            .target
                            .package
                            .rust_version
                            .as_ref()
                            .map(|v| (v.major, v.minor)),
                    )
                })
                .flatten()
            }))
            .chain(
                file.unnecessary_fallible_conversions
                    .iter()
                    .filter_map(|site| {
                        item.enabled(
                            site.range,
                            &whippy_resolved_rules::unnecessary_fallible_conversions::LINT,
                        )
                        .then(|| site.check(facts))
                        .flatten()
                    }),
            )
            .chain(file.needless_nonzero_get.iter().filter_map(|site| {
                item.enabled(
                    site.range,
                    &whippy_resolved_rules::needless_nonzero_get::LINT,
                )
                .then(|| site.check(facts))
                .flatten()
            }))
            .chain(file.manual_bits.iter().filter_map(|site| {
                item.enabled(site.range, &whippy_syntax_rules::manual_bits::LINT)
                    .then(|| site.check(facts))
                    .flatten()
            }))
            .chain(file.useless_nonzero.iter().filter_map(|site| {
                item.enabled(
                    site.range,
                    &whippy_syntax_rules::useless_nonzero_new_unchecked::LINT,
                )
                .then(|| site.check(facts))
                .flatten()
            }))
            .chain(file.nonnull_box_conversions.iter().filter_map(|site| {
                item.enabled(
                    site.range,
                    &whippy_syntax_rules::nonnull_unchecked_on_box_ptr::LINT,
                )
                .then(|| site.check(facts))
                .flatten()
            }))
            .chain(file.manual_finite.iter().filter_map(|site| {
                item.enabled(site.range, &whippy_syntax_rules::manual_is_finite::LINT)
                    .then(|| site.check(facts))
                    .flatten()
            }))
            .chain(file.manual_infinite.iter().filter_map(|site| {
                item.enabled(site.range, &whippy_syntax_rules::manual_is_infinite::LINT)
                    .then(|| site.check(facts))
                    .flatten()
            }))
            .chain(file.manual_isolate.iter().filter_map(|site| {
                item.enabled(
                    site.range,
                    &whippy_syntax_rules::manual_isolate_lowest_one::LINT,
                )
                .then(|| site.check(facts))
                .flatten()
            }))
            .chain(file.lossless_casts.iter().filter_map(|cast| {
                item.enabled(cast.range, &whippy_resolved_rules::cast_sign_loss::LINT)
                    .then(|| {
                        whippy_resolved_rules::cast_sign_loss::check(
                            cast,
                            facts,
                            item.profile.casts(),
                        )
                    })
                    .flatten()
            }))
            .chain(file.lossless_casts.iter().flat_map(|cast| {
                use whippy_resolved_rules::cast_enum_truncation::Source;
                [Source::Variant, Source::Value]
                    .into_iter()
                    .filter_map(move |source| {
                        item.enabled(cast.range, source.lint())
                            .then(|| source.check(cast, facts))
                            .flatten()
                    })
            }))
            .chain(file.mismatched_bit_widths.iter().filter_map(|site| {
                item.enabled(site.range, &whippy_resolved_rules::manual_bit_width::LINT)
                    .then(|| {
                        whippy_resolved_rules::manual_bit_width::check(
                            site,
                            facts,
                            item.package.settings.msrv.as_deref(),
                            item.visit
                                .target
                                .package
                                .rust_version
                                .as_ref()
                                .map(|v| (v.major, v.minor)),
                        )
                    })
                    .flatten()
            }))
            .chain(file.enum_discriminants.iter().filter_map(|site| {
                item.enabled(
                    site.range,
                    &whippy_syntax_rules::enum_clike_unportable_variant::LINT,
                )
                .then(|| site.check(facts))
                .flatten()
            }))
            .chain(file.redundant_pub_crate.iter().filter_map(|site| {
                item.enabled(site.range, &whippy_syntax_rules::redundant_pub_crate::LINT)
                    .then(|| site.check(facts))
                    .flatten()
            }))
            .chain(file.remainders.iter().filter_map(|site| {
                item.enabled(site.range, &whippy_resolved_rules::modulo_one::LINT)
                    .then(|| site.check(facts))
                    .flatten()
            }))
            .chain(file.adjusted_comparisons.iter().filter_map(|site| {
                item.enabled(site.range, &whippy_resolved_rules::int_plus_one::LINT)
                    .then(|| site.check(facts))
                    .flatten()
            }))
            .chain(file.divisions.iter().filter_map(|division| {
                item.enabled(
                    division.range,
                    &whippy_resolved_rules::integer_division::LINT,
                )
                .then(|| division.check(facts))
                .flatten()
            }))
            .chain(file.duration_units.iter().filter_map(|site| {
                item.enabled(
                    site.range,
                    &whippy_resolved_rules::duration_suboptimal_units::LINT,
                )
                .then(|| {
                    site.check(
                        facts,
                        item.duration_constructors,
                        item.package.settings.msrv.as_deref(),
                        item.visit
                            .target
                            .package
                            .rust_version
                            .as_ref()
                            .map(|version| (version.major, version.minor)),
                    )
                })
                .flatten()
            }))
            .chain(file.duration_subsecs.iter().filter_map(|site| {
                item.enabled(site.range, &whippy_resolved_rules::duration_subsec::LINT)
                    .then(|| site.check(facts))
                    .flatten()
            }))
            .chain(file.time_subtractions.iter().filter_map(|site| {
                item.enabled(
                    site.range,
                    &whippy_resolved_rules::unchecked_time_subtraction::LINT,
                )
                .then(|| {
                    site.check(
                        facts,
                        item.package.settings.msrv.as_deref(),
                        item.visit
                            .target
                            .package
                            .rust_version
                            .as_ref()
                            .map(|version| (version.major, version.minor)),
                    )
                })
                .flatten()
            }))
            .chain(file.ip_constants.iter().filter_map(|site| {
                item.enabled(site.range, &whippy_resolved_rules::ip_constant::LINT)
                    .then(|| site.check(facts))
                    .flatten()
            }))
            .chain(file.const_is_empty.iter().filter_map(|site| {
                item.enabled(site.range, &whippy_resolved_rules::const_is_empty::LINT)
                    .then(|| site.check(facts))
                    .flatten()
            }))
            .chain(file.manual_hash_ones.iter().filter_map(|site| {
                item.enabled(site.range, &whippy_resolved_rules::manual_hash_one::LINT)
                    .then(|| site.check(facts))
                    .flatten()
            }))
            .chain(file.thread_local_initializers.iter().filter_map(|site| {
                item.enabled(
                    site.range,
                    &whippy_resolved_rules::missing_const_for_thread_local::LINT,
                )
                .then(|| site.check(facts))
                .flatten()
            }))
            .chain(file.drop_non_drops.iter().filter_map(|site| {
                item.enabled(site.range, &whippy_resolved_rules::drop_non_drop::LINT)
                    .then(|| site.check(facts))
                    .flatten()
            }))
            .chain(file.drop_bounds.iter().filter_map(|site| {
                item.enabled(site.range, &whippy_resolved_rules::drop_bounds::LINT)
                    .then(|| site.check(facts))
                    .flatten()
            }))
            .chain(file.dyn_drops.iter().filter_map(|site| {
                item.enabled(site.range, &whippy_resolved_rules::dyn_drop::LINT)
                    .then(|| site.check(facts))
                    .flatten()
            }))
            .chain(file.forget_non_drops.iter().filter_map(|site| {
                item.enabled(site.range, &whippy_resolved_rules::forget_non_drop::LINT)
                    .then(|| site.check(facts))
                    .flatten()
            }))
            .chain(
                file.question_mark_wrappings
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(
                file.branch_question_returns
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(
                file.temporary_swaps
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(
                file.error_mappings
                    .iter()
                    .flat_map(|site| site.check(facts)),
            )
            .chain(
                file.division_assertions
                    .iter()
                    .flat_map(|assertion| assertion.check(facts)),
            )
            .chain(
                file.debug_assertions
                    .iter()
                    .flat_map(|site| site.check(facts)),
            )
            .chain(whippy_arithmetic_rules::Operation::checks(
                file.arithmetic.iter().filter(|operation| {
                    item.arithmetic()
                        && item.enabled(operation.range, &whippy_arithmetic_rules::LINT)
                }),
                facts,
                &item.package.settings.arithmetic_side_effects_allowed,
            ))
            .chain(
                whippy_arithmetic_rules::float_arithmetic::Operation::checks(
                    file.float_arithmetic.iter().filter(|operation| {
                        item.enabled(
                            operation.range,
                            &whippy_arithmetic_rules::float_arithmetic::LINT,
                        )
                    }),
                    facts,
                ),
            ),
    );
    candidates.extend(
        macros
            .chain(
                file.float_literals
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(
                file.float_comparisons
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(
                file.nan_comparisons
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(file.derives.iter().flat_map(|range| {
                whippy_invocation_rules::disallowed_macros::check(*range, facts, settings)
            }))
            .chain(item.calls_named("panic_any").filter_map(|site| {
                whippy_invocation_rules::panic::function(
                    site.range,
                    facts,
                    settings,
                    target_at(site.range),
                )
            }))
            .chain(
                file.public_underscore_fields
                    .iter()
                    .filter_map(|site| site.check(facts, item.profile.underscore_field_markers())),
            )
            .chain(
                file.ref_option_ref
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(file.box_default.iter().filter_map(|site| site.check(facts)))
            .chain(file.references.iter().filter_map(|reference| {
                whippy_resolved_rules::disallowed_types::check(reference, facts, settings)
            }))
            .chain(file.references.iter().filter_map(|reference| {
                whippy_resolved_rules::incompatible_msrv::check(
                    reference,
                    facts,
                    settings.msrv.as_deref(),
                )
            }))
            .chain(file.discards.iter().filter_map(|discard| {
                whippy_resolved_rules::let_underscore_must_use::check(*discard, facts)
            }))
            .chain(
                file.unused_results
                    .iter()
                    .flat_map(|site| whippy_resolved_rules::unused_must_use::check(*site, facts)),
            )
            .chain(
                item.calls_named("drop").filter_map(|site| {
                    whippy_resolved_rules::dropping_references::check(site, facts)
                }),
            )
            .chain(
                item.calls_named("drop_in_place").filter_map(|site| {
                    whippy_resolved_rules::dropping_references::check(site, facts)
                }),
            )
            .chain(item.calls_named("forget").filter_map(|site| {
                whippy_resolved_rules::forgetting_references::check(site, facts)
            }))
            .chain(item.calls_named("forget").filter_map(|site| {
                whippy_resolved_rules::forgetting_copy_types::check(site, facts)
            }))
            .chain(
                item.calls_named("new").filter_map(|site| {
                    whippy_resolved_rules::unused_allocation::check(site, facts)
                }),
            )
            .chain(
                item.calls_named("drop").filter_map(|site| {
                    whippy_resolved_rules::dropping_copy_types::check(site, facts)
                }),
            )
            .chain(
                file.indexing
                    .iter()
                    .filter(|site| item.indexing(site))
                    .filter_map(|site| site.check(facts)),
            )
            .chain(
                file.indexing
                    .iter()
                    .filter(|site| item.string_slice(site))
                    .filter_map(|site| whippy_resolved_rules::string_slice::check(site, facts)),
            )
            .chain(
                file.indexing
                    .iter()
                    .filter(|site| item.out_of_bounds_indexing(site))
                    .filter_map(|site| {
                        whippy_resolved_rules::out_of_bounds_indexing::check(site, facts)
                    }),
            )
            .chain(
                file.object_lifetimes
                    .iter()
                    .filter_map(|site| site.check(facts)),
            ),
    );
    candidates.extend(
        file.updates
            .iter()
            .filter_map(|site| site.check(facts))
            .chain(file.enumerations.iter().filter_map(|site| {
                whippy_resolved_rules::large_enum_variant::check(
                    *site,
                    facts,
                    settings.enum_variant_size_threshold,
                )
            }))
            .chain(
                file.computing.iter().filter_map(|site| {
                    whippy_resolved_rules::must_use_candidate::check(*site, facts)
                }),
            )
            .chain(file.matches.iter().filter_map(|site| {
                whippy_resolved_rules::wildcard_enum_match_arm::check(*site, facts)
            }))
            .chain(file.matches.iter().filter_map(|site| {
                whippy_resolved_rules::match_wildcard_for_single_variants::check(*site, facts)
            }))
            .chain(
                file.pattern_type_mismatches
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(
                file.underscore_binding_uses
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(
                file.matches
                    .iter()
                    .flat_map(|site| whippy_resolved_rules::match_same_arms::check(*site, facts)),
            )
            .chain(
                file.unit_patterns
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(
                file.reference_matches
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(file.float_log.iter().filter_map(|site| site.check(facts)))
            .chain(
                file.float_mul_add
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(file.float_powers.iter().flat_map(|site| site.check(facts)))
            .chain(
                file.imprecise_flops
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(
                file.min_ident_chars
                    .iter()
                    .filter(|site| item.short_identifier(site))
                    .filter_map(|site| {
                        site.check(
                            facts,
                            item.package.settings.min_ident_chars_threshold,
                            item.package.settings.min_ident_chars_lint_trait_impl,
                        )
                    }),
            )
            .chain(
                file.snake_bindings
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(
                file.collection_is_never_read
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(
                file.single_bindings
                    .iter()
                    .filter(|site| !site.is_array_length())
                    .filter_map(|site| site.check(facts)),
            )
            .chain(
                file.destructuring_matches
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(file.let_returns.iter().filter_map(|site| site.check(facts)))
            .chain(
                file.boolean_matches
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(file.overlaps.iter().filter_map(|site| site.check(facts)))
            .chain(
                file.reversed_ranges
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(
                file.masks
                    .iter()
                    .filter_map(|site| site.check(facts, item.profile.mask_verdict())),
            )
            .chain(file.by_value.iter().filter_map(|site| {
                whippy_resolved_rules::needless_pass_by_value::check(*site, facts)
            }))
            .chain(
                file.needless_mutable_vec_references
                    .iter()
                    .filter_map(|site| {
                        whippy_resolved_rules::needless_pass_by_ref_mut::check(*site, facts)
                    }),
            )
            .chain(
                file.clonings.iter().filter_map(|cloning| {
                    whippy_resolved_rules::clone_on_copy::check(*cloning, facts)
                }),
            )
            .chain(
                file.method_forwarding
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(
                file.forwarding
                    .iter()
                    .filter_map(|site| site.check(facts, item.profile.forwarding())),
            )
            .chain(file.borrows.iter().filter_map(|site| site.check(facts)))
            .chain(file.borrows.iter().filter_map(|site| {
                if site.literal_edit().is_some() {
                    return None;
                }
                let question = site.generic_question()?;
                whippy_syntax_rules::needless_borrows_for_generic_args::temporary(
                    site.range,
                    facts.holds(question.span, question.want),
                )
            }))
            .chain(
                file.numeric_fallbacks
                    .iter()
                    .flat_map(|site| site.check(facts, item.profile.numeric_closures())),
            )
            .chain(file.extractions.iter().filter_map(|site| site.check(facts)))
            .chain(
                file.map_fallbacks
                    .iter()
                    .filter(|site| item.map_fallback(site))
                    .filter_map(|site| site.check(facts)),
            )
            .chain(
                file.macro_map_fallbacks
                    .iter()
                    .filter_map(|site| item.macro_map_fallback(site))
                    .flat_map(|question| {
                        whippy_resolved_rules::map_unwrap_or::macro_candidates(facts, question)
                    }),
            )
            .chain(
                file.identity_conversions
                    .iter()
                    .filter_map(|site| site.check(facts)),
            )
            .chain(
                file.duplicated_trait_bounds
                    .iter()
                    .filter_map(|site| site.check(facts)),
            ),
    );
    candidates.extend(
        file.typed_else
            .iter()
            .filter(|site| item.enabled(site.range, &whippy_syntax_rules::redundant_else::LINT))
            .filter_map(|site| site.check(facts)),
    );
    candidates.extend(
        file.diverging_sub_expressions
            .iter()
            .filter(|site| {
                item.enabled(
                    site.range,
                    &whippy_syntax_rules::diverging_sub_expression::LINT,
                )
            })
            .filter_map(|site| site.check(facts)),
    );
    candidates.extend(
        file.if_let_mutex
            .iter()
            .filter(|site| item.enabled(site.range, &whippy_resolved_rules::if_let_mutex::LINT))
            .filter_map(|site| site.check(facts)),
    );
    candidates.extend(
        file.let_underscore_lock
            .iter()
            .filter(|site| {
                item.enabled(
                    site.range,
                    &whippy_resolved_rules::let_underscore_lock::LINT,
                )
            })
            .filter_map(|site| site.check(facts)),
    );
    candidates.extend(
        file.await_holding_lock
            .iter()
            .filter(|site| {
                item.enabled(site.range, &whippy_resolved_rules::await_holding_lock::LINT)
            })
            .filter_map(|site| site.check(facts)),
    );
    candidates.extend(
        file.await_holding_refcell_ref
            .iter()
            .filter(|site| {
                item.enabled(
                    site.range,
                    &whippy_resolved_rules::await_holding_refcell_ref::LINT,
                )
            })
            .filter_map(|site| site.check(facts)),
    );
    candidates.extend(
        file.arc_with_non_send_sync
            .iter()
            .filter(|site| {
                item.enabled(
                    site.range,
                    &whippy_resolved_rules::arc_with_non_send_sync::LINT,
                )
            })
            .filter_map(|site| site.check(facts)),
    );
    candidates.extend(
        file.readonly_write_lock
            .iter()
            .filter(|site| {
                item.enabled(
                    site.range,
                    &whippy_resolved_rules::readonly_write_lock::LINT,
                )
            })
            .filter_map(|site| site.check(facts)),
    );
    candidates.extend(
        file.mut_mutex_lock
            .iter()
            .filter(|site| item.enabled(site.range, &whippy_resolved_rules::mut_mutex_lock::LINT))
            .filter_map(|site| site.check(facts)),
    );
    candidates.extend(
        file.iterator_maps
            .iter()
            .filter_map(|site| site.check(facts)),
    );
    candidates.extend(
        file.option_transforms
            .iter()
            .filter(|site| item.option_transform_available(site))
            .filter_map(|site| site.check(facts)),
    );
    candidates.extend(
        file.assigning_clones
            .iter()
            .filter(|site| item.enabled(site.range, &whippy_resolved_rules::assigning_clones::LINT))
            .filter_map(|site| site.check(facts)),
    );
    candidates.extend(file.owned_views.iter().filter_map(|site| site.check(facts)));
    candidates.extend(file.ownership.iter().filter_map(|site| site.check(facts)));
    candidates.extend(explicit_writes);
    candidates.extend(item.vector_candidates(facts));
    candidates.extend(item.memory_candidates(facts));
    candidates.extend(
        file.strlen_on_c_strings
            .iter()
            .copied()
            .filter(|site| {
                item.enabled(
                    site.range,
                    &whippy_resolved_rules::strlen_on_c_strings::LINT,
                )
            })
            .filter_map(|site| site.check(facts)),
    );
    candidates.extend(crate::pointers::findings(&file.pointers, item, facts));
    candidates
}
