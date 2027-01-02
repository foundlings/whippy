use std::{
    collections::{BTreeSet, HashSet},
    path::Path,
};
use ra_ap_syntax::TextRange;
use whippy_modules::{Visit, Origin};
use whippy_scopes::context::Context;
use whippy_targets::Unit;
use crate::{
    diagnostic::{self, Code, Diagnostic},
    policy::{self, Gap},
    facts::File,
    held_types::Declared,
};

pub(crate) struct Condition {
    pub(crate) owner: TextRange,
    pub(crate) candidate: whippy_candidate::Candidate,
}

pub(crate) struct Active<'a> {
    pub(crate) plans: crate::native::semantic::Plans,
    pub(crate) visit: &'a Visit<'a, Unit<'a>, File>,
    pub(crate) evidence_unit: std::cell::OnceCell<whippy_evidence::Unit>,
    pub(crate) source: &'a whippy_modules::Occurrence<File>,
    pub(crate) package: &'a policy::Package,
    pub(crate) context: Context<'a>,
    pub(crate) written_context: Context<'a>,
    pub(crate) crate_context: std::rc::Rc<Context<'a>>,
    pub(crate) duration_constructors:
        whippy_resolved_rules::duration_suboptimal_units::Constructors,
    pub(crate) applied_attributes: HashSet<TextRange>,
    pub(crate) conditions: Vec<Condition>,
    pub(crate) excluded: Vec<TextRange>,
    pub(crate) checked: Checked,
    pub(crate) has_child_modules: bool,
    pub(crate) child_units: crate::unit_constructors::Children<'a>,
    pub(crate) profile: crate::profile::Profile,
}

/// How much of a file is judged. Every walked file passes its lint levels on to
/// its children.
pub(crate) enum Checked {
    Whole,
    /// Only affected records, enum layouts and newly configured restrictions.
    Affected(Vec<TextRange>),
    Nothing,
}

impl Active<'_> {
    pub(crate) fn includes(&self, range: TextRange) -> bool {
        !self
            .excluded
            .iter()
            .any(|outer| outer.contains_range(range))
    }

    pub(crate) fn enabled(&self, range: TextRange, lint: &whippy_levels::Lint<'_>) -> bool {
        self.includes(range)
            && self.context.preview(range, &self.package.levels, lint)
                != whippy_scopes::Decision::Set(whippy_levels::Level::Allow)
    }

    pub(crate) fn configured_restriction_notice(&self) -> Option<whippy_candidate::Candidate> {
        (self.profile == crate::profile::Profile::Nagz
            && matches!(self.source.origin, Origin::Root)
            && self.visit.target.target.is_lib()
            && self.visit.target.mode == whippy_targets::Mode::Normal
            && self.package.levels.was_group_enabled("clippy::restriction"))
        .then(whippy_syntax_rules::blanket_clippy_restriction_lints::configured_notice)
    }

    pub(crate) fn compatible_matches(
        &self,
        invocation: &whippy_invocation_rules::Invocation,
    ) -> bool {
        self.profile == crate::profile::Profile::Clippy && invocation.written_matches
    }

    pub(crate) fn disallowed_macro_enabled(
        &self,
        invocation: &whippy_invocation_rules::Invocation,
    ) -> bool {
        let lint = &whippy_invocation_rules::disallowed_macros::LINT;
        let range = invocation.range;
        self.enabled(range, lint)
            || (self.compatible_matches(invocation)
                && self.includes(range)
                && self
                    .crate_context
                    .preview(range, &self.package.levels, lint)
                    != whippy_scopes::Decision::Set(whippy_levels::Level::Allow))
    }

    pub(crate) fn float_mul_add(&self, site: &whippy_syntax_rules::float_mul_add::Site) -> bool {
        self.enabled(site.range, &whippy_syntax_rules::float_powf::LINT)
            && site.available(
                self.package.settings.msrv.as_deref(),
                self.visit
                    .target
                    .package
                    .rust_version
                    .as_ref()
                    .map(|version| (version.major, version.minor)),
            )
    }

    pub(crate) fn float_angle(&self, site: &whippy_syntax_rules::float_angle::Site) -> bool {
        self.enabled(site.range, &whippy_syntax_rules::float_powf::LINT)
            && site.available(
                self.package.settings.msrv.as_deref(),
                self.visit
                    .target
                    .package
                    .rust_version
                    .as_ref()
                    .map(|version| (version.major, version.minor)),
            )
    }

    pub(crate) fn short_identifier(
        &self,
        site: &whippy_syntax_rules::min_ident_chars::Site,
    ) -> bool {
        self.enabled(site.range, &whippy_syntax_rules::min_ident_chars::LINT)
            && site.eligible(
                self.package.settings.min_ident_chars_threshold,
                &self.package.settings.allowed_idents_below_min_chars,
                self.package.settings.min_ident_chars_lint_trait_impl,
            )
    }

    pub(crate) fn pointer(&self, site: whippy_resolved_rules::pointer_site::Site) -> bool {
        self.enabled(site.range, site.lint)
            && !site
                .competing_lint()
                .is_some_and(|lint| self.enabled(site.range, lint))
            && site.available(
                self.package.settings.msrv.as_deref(),
                self.visit
                    .target
                    .package
                    .rust_version
                    .as_ref()
                    .map(|v| (v.major, v.minor)),
            )
    }

    pub(crate) fn option_transform_available(
        &self,
        site: &whippy_resolved_rules::option_transform::Site,
    ) -> bool {
        site.available(
            self.package.settings.msrv.as_deref(),
            self.visit
                .target
                .package
                .rust_version
                .as_ref()
                .map(|version| (version.major, version.minor)),
        )
    }

    pub(crate) fn boolean(&self, site: &whippy_syntax_rules::boolean_expression::Site) -> bool {
        self.enabled(site.range(), site.lint())
            && site.supported(
                self.package.settings.msrv.as_deref(),
                self.visit
                    .target
                    .package
                    .rust_version
                    .as_ref()
                    .map(|v| (v.major, v.minor)),
            )
    }

    pub(crate) fn map_fallback(
        &self,
        site: &whippy_resolved_rules::map_unwrap_or::MapFallback,
    ) -> bool {
        self.enabled(site.range, &whippy_resolved_rules::map_unwrap_or::LINT)
            && site.available(
                self.package.settings.msrv.as_deref(),
                self.visit
                    .target
                    .package
                    .rust_version
                    .as_ref()
                    .map(|version| (version.major, version.minor)),
            )
    }

    pub(crate) fn macro_map_fallback(
        &self,
        site: &whippy_resolved_rules::map_unwrap_or::MacroFallback,
    ) -> Option<whippy_evidence::Ask> {
        self.enabled(site.range, &whippy_resolved_rules::map_unwrap_or::LINT)
            .then(|| {
                site.question(
                    self.package.settings.msrv.as_deref(),
                    self.visit
                        .target
                        .package
                        .rust_version
                        .as_ref()
                        .map(|version| (version.major, version.minor)),
                )
            })
    }

    pub(crate) fn raw_hashes(
        &self,
        hashes: &whippy_syntax_rules::needless_raw_string_hashes::Hashes,
    ) -> bool {
        use whippy_syntax_rules::{needless_raw_string_hashes::Spelling, needless_raw_strings};
        self.package
            .settings
            .unhandled
            .get("allow-one-hash-in-raw-strings")
            .is_none_or(|value| value.as_bool() == Some(false))
            && (hashes.spelling == Spelling::NeedsRaw
                || !self.enabled(hashes.range, &needless_raw_strings::LINT))
    }

    pub(crate) fn format_literals(&self, format: &crate::format_literals::FormatLiterals) -> bool {
        format
            .candidates
            .iter()
            .any(|candidate| self.enabled(candidate.range, candidate.lint))
            || format.hashes.iter().any(|hashes| {
                self.raw_hashes(hashes)
                    && self.enabled(
                        hashes.range,
                        &whippy_syntax_rules::needless_raw_string_hashes::LINT,
                    )
            })
    }

    pub(crate) fn explicit_write(&self, range: TextRange) -> bool {
        let integration_test = self
            .visit
            .target
            .package
            .manifest_path
            .as_std_path()
            .parent()
            .and_then(|package| self.source.physical.strip_prefix(package).ok())
            .is_some_and(|path| path.starts_with("tests"));
        !integration_test
            && !self.source.facts.in_test_scope(range)
            && self.enabled(range, &whippy_invocation_rules::explicit_write::LINT)
    }

    pub(crate) fn private_functions(&self) -> bool {
        !self.has_child_modules
            && matches!(self.source.origin, Origin::Root)
            && self.source.facts.opaque.is_empty()
            && self
                .source
                .facts
                .unreferenced
                .iter()
                .any(|(range, _)| self.enabled(*range, &whippy_syntax_rules::dead_code::LINT))
    }

    pub(crate) fn arithmetic(&self) -> bool {
        !self
            .package
            .settings
            .unhandled
            .keys()
            .any(|key| key.starts_with("arithmetic-side-effects-"))
    }

    fn test_or_integration(&self, range: TextRange) -> bool {
        let unit = self.visit.target;
        if self.source.facts.in_test_scope(range) {
            return true;
        }
        unit.package.manifest_path.parent().is_some_and(|root| {
            unit.target
                .src_path
                .strip_prefix(root)
                .is_ok_and(|entry| entry.starts_with("tests"))
        })
    }

    fn indexing_context(&self, site: &whippy_resolved_rules::indexing_slicing::Access) -> bool {
        !self.package.settings.suppress_restriction_lint_in_const || !site.in_constant_context()
    }

    pub(crate) fn indexing(&self, site: &whippy_resolved_rules::indexing_slicing::Access) -> bool {
        self.enabled(site.range, &whippy_resolved_rules::indexing_slicing::LINT)
            && self.indexing_context(site)
            && (!self.package.settings.allow_indexing_slicing_in_tests
                || !self.test_or_integration(site.range))
    }

    pub(crate) fn out_of_bounds_indexing(
        &self,
        site: &whippy_resolved_rules::indexing_slicing::Access,
    ) -> bool {
        self.indexing_context(site)
            && self.enabled(
                site.range,
                &whippy_resolved_rules::out_of_bounds_indexing::LINT,
            )
    }

    pub(crate) fn string_slice(
        &self,
        site: &whippy_resolved_rules::indexing_slicing::Access,
    ) -> bool {
        self.enabled(site.range, &whippy_resolved_rules::string_slice::LINT)
    }

    pub(crate) fn calls_named(
        &self,
        original: &'static str,
    ) -> impl Iterator<Item = whippy_resolved_rules::Calling> + '_ {
        let file = &self.source.facts;
        file.callings
            .iter()
            .filter(move |(name, _)| {
                name == original
                    || file
                        .renames
                        .iter()
                        .any(|(from, to)| from == original && to == name)
            })
            .map(|(_, site)| *site)
    }

    /// The enums among `held` whose size is judged here.
    pub(crate) fn sizes<'s>(
        &'s self,
        held: &'s [TextRange],
    ) -> impl Iterator<Item = whippy_resolved_rules::Enumeration> + 's {
        self.source
            .facts
            .enumerations
            .iter()
            .copied()
            .filter(|site| held.contains(&site.asked))
            .filter(|site| {
                self.enabled(site.range, &whippy_resolved_rules::large_enum_variant::LINT)
            })
    }

    pub(crate) fn template_fields(&self, invocation: &whippy_invocation_rules::Invocation) -> bool {
        self.source.facts.template_fields
            && self.enabled(
                invocation.range,
                &whippy_syntax_rules::redundant_field_names::LINT,
            )
    }

    pub(crate) fn template_casts(&self, invocation: &whippy_invocation_rules::Invocation) -> bool {
        self.source.facts.template_casts
            && (self.enabled(
                invocation.range,
                &whippy_resolved_rules::cast_possible_truncation::LINT,
            ) || self.enabled(
                invocation.range,
                &whippy_resolved_rules::cast_sign_loss::LINT,
            ) || (!invocation.constant()
                && self.enabled(
                    invocation.range,
                    &whippy_resolved_rules::cast_lossless::LINT,
                )))
    }
}

pub fn check(
    analysis: crate::Analysis<'_>,
    visits: &[Visit<'_, Unit<'_>, File>],
    selection: &crate::changes::Selection<'_>,
    policies: &mut policy::Policies<'_>,
    check: crate::Check,
    diagnostics: &mut Vec<Diagnostic>,
) -> Result<(crate::methods::Observations, crate::methods::Expansions), diagnostic::SetupError> {
    let crate::Analysis {
        root,
        features,
        semantic,
        native,
    } = analysis;
    let mode = check.mode;
    let grown = grown_types(visits, selection);
    let mut contexts = std::collections::BTreeMap::<usize, Active<'_>>::new();
    for (index, visit) in visits.iter().enumerate() {
        let source = match &visit.result {
            Ok(source) => source,
            Err(_error) => {
                diagnostic::record(root, visit, diagnostics);
                continue;
            },
        };
        if !selection.includes(visit.target) {
            continue;
        }
        let (mut context, mut written_context, inherited_crate, duration_constructors) =
            match source.origin {
                Origin::Root => (
                    Context::default(),
                    Context::default(),
                    None,
                    if source.activation == whippy_modules::Activation::Active {
                        source.facts.duration_constructors
                    } else {
                        whippy_resolved_rules::duration_suboptimal_units::Constructors::Stable
                    },
                ),
                Origin::External { parent, range, .. } => {
                    let parent = contexts.get_mut(&parent.index()).ok_or_else(|| {
                        diagnostic::SetupError::MissingParent(visit.path.to_owned())
                    })?;
                    if source.activation == whippy_modules::Activation::Active {
                        parent.has_child_modules = true;
                        parent
                            .child_units
                            .attach(range, &source.facts.unit_calls.exports);
                    }
                    (
                        parent.context.child(range),
                        parent.written_context.child(range),
                        Some(std::rc::Rc::clone(&parent.crate_context)),
                        parent.duration_constructors,
                    )
                },
            };
        let manifest = visit.target.package.manifest_path.as_std_path();
        let package = policies
            .packages
            .get(manifest)
            .ok_or_else(|| diagnostic::SetupError::MissingPolicy(manifest.to_owned()))?;
        let configured = configure(
            root,
            visit,
            &source.facts,
            &package.vocabulary,
            (&mut context, &mut written_context),
            &mut policies.gaps,
            diagnostics,
        );
        let crate_context = inherited_crate
            .unwrap_or_else(|| std::rc::Rc::new(context.child(source.facts.source_range)));
        contexts.insert(
            index,
            Active {
                plans: Default::default(),
                visit,
                evidence_unit: std::cell::OnceCell::new(),
                source,
                package,
                context,
                written_context,
                crate_context,
                duration_constructors,
                excluded: configured.excluded,
                conditions: configured.conditions,
                applied_attributes: configured.applied_attributes,
                checked: checked(source, selection, &grown, package),
                has_child_modules: false,
                child_units: crate::unit_constructors::Children::default(),
                profile: check.profile,
            },
        );
    }
    if native.enabled() {
        for item in contexts.values_mut() {
            if let Err(error) = native.prepare_semantics(item) {
                policies.gaps.insert(Gap::NativeLint {
                    path: item.visit.path.clone(),
                    message: error.to_string(),
                });
            }
        }
    }
    let selected = contexts
        .values()
        .filter_map(|item| item.demand(selection, mode));
    let (observations, expansions) =
        crate::methods::collect(root, features, mode, selected, semantic, &mut policies.gaps)?;
    crate::source_emission::append(
        root,
        contexts.values(),
        &observations,
        check.occurrences,
        native,
        &mut policies.gaps,
        diagnostics,
    );
    Ok((observations, expansions))
}

fn declared(file: &File) -> Declared<'_> {
    Declared {
        declarations: &file.declarations,
        renames: &file.renames,
    }
}

/// The type names whose size a changed-files scan has to look at again.
fn grown_types<'a>(
    visits: &'a [Visit<'_, Unit<'_>, File>],
    selection: &crate::changes::Selection<'_>,
) -> crate::held_types::Changes<'a> {
    if !matches!(selection, crate::changes::Selection::Files(_)) {
        return crate::held_types::Changes::default();
    }
    let walked = visits
        .iter()
        .filter_map(|visit| visit.result.as_ref().ok())
        .filter(|source| source.activation == whippy_modules::Activation::Active)
        .collect::<Vec<_>>();
    let changed = walked
        .iter()
        .filter(|source| selection.checks(source.physical.as_ref()))
        .map(|source| declared(&source.facts))
        .collect::<Vec<_>>();
    let all = walked
        .iter()
        .map(|source| declared(&source.facts))
        .collect::<Vec<_>>();
    crate::held_types::Changes::between(&changed, &all)
}

fn checked(
    source: &whippy_modules::Occurrence<File>,
    selection: &crate::changes::Selection<'_>,
    grown: &crate::held_types::Changes<'_>,
    package: &policy::Package,
) -> Checked {
    if selection.checks(source.physical.as_ref()) {
        return Checked::Whole;
    }
    if package
        .added
        .as_ref()
        .is_some_and(|settings| settings.policy_changed)
    {
        return Checked::Whole;
    }
    let mut held = crate::held_types::enumerations(declared(&source.facts), &grown.layouts);
    held.extend(
        source
            .facts
            .records
            .iter()
            .filter(|record| record.affected(grown, &source.facts.renames))
            .map(|record| record.range),
    );
    if held.is_empty() && package.added.is_none() {
        Checked::Nothing
    } else {
        Checked::Affected(held)
    }
}

#[derive(Default)]
struct Configuration {
    excluded: Vec<TextRange>,
    conditions: Vec<Condition>,
    applied_attributes: HashSet<TextRange>,
}

fn configure<'a>(
    root: &Path,
    visit: &'a Visit<'_, Unit<'_>, File>,
    file: &'a File,
    vocabulary: &whippy_syntax_rules::unexpected_cfgs::Vocabulary,
    (context, written): (&mut Context<'a>, &mut Context<'a>),
    gaps: &mut BTreeSet<Gap>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Configuration {
    let mut configured = Configuration::default();
    for (range, scope) in &file.scopes {
        let report = |error: &whippy_scopes::Error| Diagnostic {
            suggestions: Vec::new(),
            native_location: None,
            primary_spans: Vec::new(),
            code: Code::LintAttribute,
            message: error.to_string(),
            site: Some(diagnostic::site(
                root,
                visit,
                file.position(error.range().start()),
            )),
        };
        // Early cfg checks see written levels even inside disabled modules.
        // Only a selected owner can report an invalid lint directive.
        let direct = scope.written().map(|frame| written.push(*range, frame));
        if configured
            .excluded
            .last()
            .is_some_and(|outer| outer.contains_range(*range))
        {
            continue;
        }
        match scope.select_applying(
            &visit.target.options,
            &mut |name, value, at| {
                if let Some(candidate) = vocabulary.check(name, value, at) {
                    configured.conditions.push(Condition {
                        owner: *range,
                        candidate,
                    });
                }
            },
            &mut |range| {
                configured.applied_attributes.insert(range);
            },
        ) {
            Ok(None) => configured.excluded.push(*range),
            Ok(Some(frame)) => {
                if let Err(error) = direct {
                    diagnostics.push(report(&error));
                }
                policy::track(gaps, frame.enabled_names());
                context.push(*range, frame);
            },
            Err(error) => diagnostics.push(report(&error)),
        }
    }
    configured
}
