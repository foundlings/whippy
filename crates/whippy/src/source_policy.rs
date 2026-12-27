use std::{collections::BTreeSet, path::Path};
use ra_ap_syntax::TextRange;
use whippy_evidence::{Answer, Ask, Location, Skipped, Want};
use whippy_modules::{ExternalPath, Origin, Visit};
use whippy_scopes::context::Context;
use whippy_targets::Unit;
use crate::{
    diagnostic::{self, Code, Diagnostic},
    policy::{self, Gap},
    facts::File,
    held_types::Declared,
};

struct Active<'a> {
    visit: &'a Visit<'a, Unit<'a>, File>,
    source: &'a whippy_modules::Occurrence<File>,
    package: &'a policy::Package,
    context: Context<'a>,
    excluded: Vec<TextRange>,
    checked: Checked,
}

/// How much of a file is judged. Every walked file passes its lint levels on to
/// its children.
enum Checked {
    Whole,
    /// Only affected records, enum layouts and newly configured restrictions.
    Affected(Vec<TextRange>),
    Nothing,
}

impl Active<'_> {
    fn includes(&self, range: TextRange) -> bool {
        !self
            .excluded
            .iter()
            .any(|outer| outer.contains_range(range))
    }

    fn enabled(&self, range: TextRange, lint: &whippy_levels::Lint<'_>) -> bool {
        self.includes(range)
            && self.context.preview(range, &self.package.levels, lint)
                != whippy_scopes::Decision::Set(whippy_levels::Level::Allow)
    }

    fn arithmetic(&self) -> bool {
        !self
            .package
            .settings
            .unhandled
            .keys()
            .any(|key| key.starts_with("arithmetic-side-effects-"))
    }

    fn indexing(&self, site: &whippy_resolved_rules::indexing_slicing::Access) -> bool {
        self.package
            .settings
            .unhandled
            .get("suppress-restriction-lint-in-const")
            .is_none_or(|value| value.as_bool() == Some(false))
            && self.enabled(site.range, &whippy_resolved_rules::indexing_slicing::LINT)
    }

    fn string_slice(&self, site: &whippy_resolved_rules::indexing_slicing::Access) -> bool {
        self.package
            .settings
            .unhandled
            .get("suppress-restriction-lint-in-const")
            .is_none_or(|value| value.as_bool() == Some(false))
            && self.enabled(site.range, &whippy_resolved_rules::string_slice::LINT)
    }

    /// Calls that could be `drop`: by that name or a name this file gives it.
    fn drops(&self) -> impl Iterator<Item = whippy_resolved_rules::Calling> + '_ {
        let file = &self.source.facts;
        file.callings
            .iter()
            .filter(move |(name, _)| {
                name == "drop"
                    || file
                        .renames
                        .iter()
                        .any(|(from, to)| from == "drop" && to == name)
            })
            .map(|(_, site)| *site)
    }

    /// The enums among `held` whose size is judged here.
    fn sizes<'s>(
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

    fn references<'s>(
        &'s self,
        settings: &'s whippy_clippy_config::settings::Settings,
    ) -> impl Iterator<Item = Ask> + 's {
        let file = &self.source.facts;
        let spellings = whippy_resolved_rules::Spellings::new(
            settings
                .disallowed_methods
                .iter()
                .chain(&settings.disallowed_types),
            &file.renames,
        );
        file.references
            .iter()
            .filter(move |reference| {
                spellings.could_name(reference)
                    && (self.enabled(
                        reference.range,
                        &whippy_resolved_rules::disallowed_methods::LINT,
                    ) || self.enabled(
                        reference.range,
                        &whippy_resolved_rules::disallowed_types::LINT,
                    ))
            })
            .map(whippy_resolved_rules::Reference::ask)
    }

    /// What the rules enabled here need to know. Observation asks everything.
    fn asks(&self, mode: crate::methods::Mode) -> Vec<Ask> {
        match &self.checked {
            Checked::Whole => {},
            Checked::Affected(held) => {
                let mut questions = self
                    .sizes(held)
                    .map(whippy_resolved_rules::large_enum_variant::question)
                    .collect::<Vec<_>>();
                questions.extend(
                    self.source
                        .facts
                        .records
                        .iter()
                        .filter(|record| {
                            held.contains(&record.range) && self.includes(record.range)
                        })
                        .map(crate::record::Record::ask),
                );
                if let Some(settings) = &self.package.added {
                    questions.extend(self.references(settings));
                    if !settings.disallowed_macros.is_empty() {
                        questions.extend(
                            self.source
                                .facts
                                .invocations
                                .iter()
                                .filter(|inv| {
                                    self.enabled(
                                        inv.range,
                                        &whippy_invocation_rules::disallowed_macros::LINT,
                                    )
                                })
                                .map(|inv| inv.ask(true)),
                        );
                    }
                }
                return questions;
            },
            Checked::Nothing => return Vec::new(),
        }
        let file = &self.source.facts;
        let every = matches!(mode, crate::methods::Mode::Observe);
        let calls = file
            .requests
            .iter()
            .filter(|request| {
                let (range, lint) = request.target();
                every || self.enabled(range, lint)
            })
            .flat_map(whippy_method_rules::Request::asks);
        let imports = file
            .imports
            .iter()
            .filter(|import| {
                every
                    || import
                        .target()
                        .is_some_and(|(range, lint)| self.enabled(range, lint))
            })
            .flat_map(whippy_syntax_rules::unused_imports::Import::asks);
        let casts = file.lossless_casts.iter().flat_map(|cast| {
            use whippy_resolved_rules::{cast_lossless, cast_possible_truncation};
            let truncation = every || self.enabled(cast.range, &cast_possible_truncation::LINT);
            let types = truncation || self.enabled(cast.range, &cast_lossless::LINT);
            types
                .then(|| cast.asks())
                .into_iter()
                .flatten()
                .chain(truncation.then(|| cast_possible_truncation::operand_question(cast)))
        });
        let divisions = file
            .divisions
            .iter()
            .filter(|division| {
                every
                    || self.enabled(
                        division.range,
                        &whippy_resolved_rules::integer_division::LINT,
                    )
            })
            .flat_map(whippy_resolved_rules::integer_division::Division::asks);
        let operations = file
            .arithmetic
            .iter()
            .filter(|operation| {
                self.arithmetic()
                    && (every || self.enabled(operation.range, &whippy_arithmetic_rules::LINT))
            })
            .flat_map(whippy_arithmetic_rules::Operation::asks);
        let invocations = file.invocations.iter().filter_map(|invocation| {
            let enabled = |lint| self.enabled(invocation.range, lint);
            let inside = every
                || self.template_casts(invocation)
                || (!self.package.settings.disallowed_macros.is_empty()
                    && enabled(&whippy_invocation_rules::disallowed_macros::LINT))
                || (invocation.mentions_unwrap
                    && (enabled(&whippy_method_rules::unwrap_used::LINT)
                        || enabled(&whippy_method_rules::expect_used::LINT)));
            let named = enabled(&whippy_invocation_rules::panic::LINT)
                || enabled(&whippy_invocation_rules::print_stdout::LINT)
                || enabled(&whippy_invocation_rules::print_stderr::LINT);
            (inside || named).then(|| invocation.ask(inside))
        });
        let settings = &self.package.settings;
        let references = self.references(settings);
        let discards = file
            .discards
            .iter()
            .filter(|discard| {
                self.enabled(
                    discard.range,
                    &whippy_resolved_rules::let_underscore_must_use::LINT,
                )
            })
            .map(|discard| whippy_resolved_rules::let_underscore_must_use::question(*discard));
        let clonings = file
            .clonings
            .iter()
            .filter(|cloning| {
                self.enabled(cloning.range, &whippy_resolved_rules::clone_on_copy::LINT)
            })
            .map(|cloning| whippy_resolved_rules::clone_on_copy::question(*cloning));
        let map_fallbacks = file
            .map_fallbacks
            .iter()
            .filter(|site| self.enabled(site.range, &whippy_resolved_rules::map_unwrap_or::LINT))
            .map(whippy_resolved_rules::map_unwrap_or::MapFallback::question);
        let identity_conversions = file
            .identity_conversions
            .iter()
            .filter(|site| {
                self.enabled(site.range, &whippy_resolved_rules::useless_conversion::LINT)
            })
            .map(whippy_resolved_rules::useless_conversion::Conversion::question);
        let by_value = file
            .by_value
            .iter()
            .filter(|site| {
                self.enabled(
                    site.range,
                    &whippy_resolved_rules::needless_pass_by_value::LINT,
                )
            })
            .map(|site| whippy_resolved_rules::needless_pass_by_value::question(*site));
        let wildcards = file
            .matches
            .iter()
            .filter(|site| {
                self.enabled(
                    site.range,
                    &whippy_resolved_rules::wildcard_enum_match_arm::LINT,
                )
            })
            .map(|site| whippy_resolved_rules::wildcard_enum_match_arm::question(*site));
        let matches = file
            .matches
            .iter()
            .filter(|site| self.enabled(site.range, &whippy_resolved_rules::match_same_arms::LINT))
            .map(|site| whippy_resolved_rules::match_same_arms::question(*site));
        let computing = file
            .computing
            .iter()
            .filter(|site| {
                self.enabled(site.name, &whippy_resolved_rules::must_use_candidate::LINT)
            })
            .map(|site| whippy_resolved_rules::must_use_candidate::question(*site));
        let enumerations = file
            .enumerations
            .iter()
            .filter(|site| {
                self.enabled(site.range, &whippy_resolved_rules::large_enum_variant::LINT)
            })
            .map(|site| whippy_resolved_rules::large_enum_variant::question(*site));
        let drops = self
            .drops()
            .filter(|site| {
                self.enabled(
                    site.range,
                    &whippy_resolved_rules::dropping_copy_types::LINT,
                )
            })
            .map(whippy_resolved_rules::dropping_copy_types::question);
        calls
            .chain(drops)
            .chain(
                file.indexing
                    .iter()
                    .filter(|site| self.indexing(site) || self.string_slice(site))
                    .map(whippy_resolved_rules::indexing_slicing::Access::ask),
            )
            .chain(enumerations)
            .chain(computing)
            .chain(matches)
            .chain(wildcards)
            .chain(
                file.records
                    .iter()
                    .filter(|record| self.includes(record.range))
                    .map(crate::record::Record::ask),
            )
            .chain(by_value)
            .chain(references)
            .chain(discards)
            .chain(clonings)
            .chain(map_fallbacks)
            .chain(identity_conversions)
            .chain(invocations)
            .chain(imports)
            .chain(operations)
            .chain(casts)
            .chain(divisions)
            .chain(file.calls.iter().copied().filter(|_| every))
            .collect()
    }

    fn template_casts(&self, invocation: &whippy_invocation_rules::Invocation) -> bool {
        self.source.facts.template_casts
            && self.enabled(
                invocation.range,
                &whippy_resolved_rules::cast_possible_truncation::LINT,
            )
    }

    /// What could make an enabled rule report from inside an expansion.
    fn targets(&self) -> whippy_evidence::Targets {
        let file = &self.source.facts;
        let names = self
            .package
            .settings
            .disallowed_macros
            .iter()
            .filter_map(|restriction| restriction.path.rsplit("::").next())
            .map(str::to_owned)
            .collect();
        let invoked = file
            .invocations
            .iter()
            .flat_map(|invocation| {
                whippy_invocation_rules::invoked_targets(|lint| {
                    self.enabled(invocation.range, lint)
                })
            })
            .map(str::to_owned)
            .collect();
        let unwraps = file.invocations.iter().any(|invocation| {
            invocation.mentions_unwrap
                && (self.enabled(invocation.range, &whippy_method_rules::unwrap_used::LINT)
                    || self.enabled(invocation.range, &whippy_method_rules::expect_used::LINT))
        });
        whippy_evidence::Targets {
            names,
            invoked,
            unwraps,
            template_casts: file
                .invocations
                .iter()
                .any(|invocation| self.template_casts(invocation)),
            listed: self
                .package
                .settings
                .disallowed_methods
                .iter()
                .chain(&self.package.settings.disallowed_types)
                .map(|restriction| restriction.path.clone())
                .collect(),
        }
    }

    fn unit(&self) -> whippy_evidence::Unit {
        let unit = self.visit.target;
        whippy_evidence::Unit {
            package: unit.package.name.to_string(),
            target: unit.target.name.to_owned(),
            mode: match unit.mode {
                whippy_targets::Mode::Normal => whippy_evidence::Mode::Normal,
                whippy_targets::Mode::Test => whippy_evidence::Mode::Test,
            },
            cfg: *blake3::hash(format!("{:?}", unit.options).as_bytes()).as_bytes(),
        }
    }
}

pub fn check(
    root: &Path,
    visits: &[Visit<'_, Unit<'_>, File>],
    selection: &crate::changes::Selection<'_>,
    policies: &mut policy::Policies<'_>,
    mode: crate::methods::Mode,
    graph: Option<&mut whippy_discovery::cache::GraphCache>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Result<(crate::methods::Observations, crate::methods::Expansions), diagnostic::SetupError> {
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
        let mut context = match source.origin {
            Origin::Root => Context::default(),
            Origin::External { parent, range, .. } => contexts
                .get(&parent.index())
                .ok_or_else(|| diagnostic::SetupError::MissingParent(visit.path.to_owned()))?
                .context
                .child(range),
        };
        let manifest = visit.target.package.manifest_path.as_std_path();
        let package = policies
            .packages
            .get(manifest)
            .ok_or_else(|| diagnostic::SetupError::MissingPolicy(manifest.to_owned()))?;
        let excluded = configure(
            root,
            visit,
            &source.facts,
            &mut context,
            &mut policies.gaps,
            diagnostics,
        );
        contexts.insert(
            index,
            Active {
                visit,
                source,
                package,
                context,
                excluded,
                checked: checked(source, selection, &grown, package),
            },
        );
    }
    let selected = contexts
        .values()
        .map(|item| (item, item.asks(mode)))
        .filter(|(_, asks)| !asks.is_empty())
        .map(|(item, asks)| crate::methods::Demand {
            file: item.source.physical.as_ref(),
            key: item.source.key,
            unit: item.unit(),
            targets: item.targets(),
            member: match selection {
                crate::changes::Selection::Full => None,
                crate::changes::Selection::Local(_) | crate::changes::Selection::Files(_) => {
                    Some(item.visit.target.package.name.as_str())
                },
            },
            asks,
        });
    let (observations, expansions) =
        crate::methods::collect(root, mode, selected, graph, &mut policies.gaps)?;
    let mut emitted = std::collections::HashMap::new();
    let mut skipped = BTreeSet::new();
    let mut missing = BTreeSet::new();
    for item in contexts.values() {
        let file = &item.source.facts;
        if !file.records.is_empty()
            && let Ok(path) = item.source.physical.strip_prefix(root)
            && let Some(facts) = observations.get(path)
        {
            for record in &file.records {
                let ask = record.ask();
                if item.includes(record.range)
                    && matches!(facts.answer(ask.span, ask.want), Some(Answer::Holds(true)))
                    && missing.insert((path, record.range.start()))
                {
                    diagnostics.push(Diagnostic {
                        code: Code::MissingFields,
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
        match &item.checked {
            Checked::Whole => {},
            Checked::Affected(held) => {
                for candidate in affected_candidates(root, item, held, &observations) {
                    emit(
                        root,
                        item,
                        &candidate,
                        None,
                        None,
                        diagnostics,
                        &mut emitted,
                    );
                }
                continue;
            },
            Checked::Nothing => continue,
        }
        let file = &item.source.facts;
        let mut semantic = resolved_candidates(root, item, &observations);
        // One report per place, however many ways reach it.
        let mut seen = std::collections::HashSet::new();
        semantic.retain(|candidate| seen.insert((candidate.lint.name, candidate.range)));
        for (candidate, place) in defined_elsewhere(root, item, &observations)
            .into_iter()
            .chain(template_casts(root, item, &observations))
        {
            if item.includes(candidate.range) {
                emit(
                    root,
                    item,
                    &candidate,
                    None,
                    Some(place),
                    diagnostics,
                    &mut emitted,
                );
            }
        }
        unexpanded(root, item, &observations, &mut skipped);
        semantic.extend(file.signatures.iter().filter_map(|signature| {
            signature.check(
                item.package.settings.too_many_arguments_threshold,
                &item.excluded,
            )
        }));
        for candidate in file.candidates.iter().chain(&semantic) {
            if item.includes(candidate.range) {
                emit(root, item, candidate, None, None, diagnostics, &mut emitted);
            }
        }
    }
    count_unexpanded(skipped, &mut policies.gaps);
    // A descendant can satisfy an expectation on its parent.
    let whole = contexts
        .values()
        .filter(|item| matches!(item.checked, Checked::Whole));
    for item in whole {
        for target in item.context.pending() {
            let Some(candidate) = whippy_syntax_rules::unfulfilled_lint_expectations::check(
                &target.name,
                target.range,
                &item.source.facts.signatures,
            ) else {
                policies.gaps.insert(Gap::UncheckedExpectation {
                    target: target.name.to_owned(),
                });
                continue;
            };
            emit(
                root,
                item,
                &candidate,
                target.reason.as_deref(),
                None,
                diagnostics,
                &mut emitted,
            );
        }
    }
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
        .and_then(|relative| observations.get(relative))
    else {
        return Vec::new();
    };
    let mut result = Vec::new();
    if let Some(settings) = &item.package.added {
        for reference in &item.source.facts.references {
            result.extend(whippy_resolved_rules::disallowed_methods::check(
                reference, facts, settings,
            ));
            result.extend(whippy_resolved_rules::disallowed_types::check(
                reference, facts, settings,
            ));
        }
        for call in &item.source.facts.invocations {
            result.extend(whippy_invocation_rules::disallowed_macros::check(
                call, facts, settings,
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

fn emit<'a>(
    root: &Path,
    item: &Active<'a>,
    candidate: &whippy_candidate::Candidate,
    reason: Option<&str>,
    place: Option<Location>,
    diagnostics: &mut Vec<Diagnostic>,
    emitted: &mut std::collections::HashMap<FindingKey<'a>, whippy_targets::Mode>,
) {
    let file = &item.source.facts;
    let visit = item.visit;
    use whippy_levels::Level;
    use whippy_scopes::Decision;
    match item
        .context
        .record(candidate.range, &item.package.levels, candidate.lint)
    {
        Decision::Expected | Decision::Set(Level::Allow) => {},
        Decision::Set(Level::Warn | Level::Deny | Level::Forbid) => {
            let unit = visit.target;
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
            if *emitted.entry(key).or_insert(unit.mode) != unit.mode {
                return;
            }
            diagnostics.push(Diagnostic {
                code: Code::Lint(candidate.lint),
                message: match reason {
                    Some(reason) => format!("{} ({reason})", candidate.message),
                    None => candidate.message.to_owned(),
                },
                site: Some(match place {
                    None => diagnostic::site(root, visit, file.position(candidate.range.start())),
                    Some(Location { path, line, column }) => diagnostic::Site {
                        path,
                        ..diagnostic::site(root, visit, Some(diagnostic::Position { line, column }))
                    },
                }),
            });
        },
    }
}

fn configure<'a>(
    root: &Path,
    visit: &'a Visit<'_, Unit<'_>, File>,
    file: &'a File,
    context: &mut Context<'a>,
    gaps: &mut BTreeSet<Gap>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Vec<TextRange> {
    let mut excluded: Vec<TextRange> = Vec::new();
    for (range, scope) in &file.scopes {
        if excluded
            .last()
            .is_some_and(|outer| outer.contains_range(*range))
        {
            continue;
        }
        match scope.select(&visit.target.options) {
            Ok(None) => excluded.push(*range),
            Ok(Some(frame)) => {
                policy::track(gaps, frame.enabled_names());
                context.push(*range, frame);
            },
            Err(error) => diagnostics.push(Diagnostic {
                code: Code::LintAttribute,
                message: error.to_string(),
                site: Some(diagnostic::site(
                    root,
                    visit,
                    file.position(error.range().start()),
                )),
            }),
        }
    }
    excluded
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
    let Some(facts) = observations.get(relative) else {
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
        .and_then(|relative| observations.get(relative))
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

fn template_casts(
    root: &Path,
    item: &Active<'_>,
    observations: &crate::methods::Observations,
) -> Vec<(whippy_candidate::Candidate, Location)> {
    use whippy_resolved_rules::cast_possible_truncation;

    let file = &item.source.facts;
    let Ok(path) = item.source.physical.strip_prefix(root) else {
        return Vec::new();
    };
    let Some(facts) = observations.get(path) else {
        return Vec::new();
    };
    file.invocations
        .iter()
        .filter(|invocation| item.template_casts(invocation))
        .flat_map(|invocation| {
            let expansion = invocation.ask(true);
            facts
                .expansion(expansion.span)
                .into_iter()
                .flat_map(|expansion| &expansion.casts)
                .filter_map(move |cast| {
                    let start = cast.at.start.into();
                    let position = file.position(start)?;
                    item.includes(TextRange::new(start, cast.at.end.into()))
                        .then_some((
                            cast_possible_truncation::expanded(invocation.range, cast)?,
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

fn resolved_candidates(
    root: &Path,
    item: &Active<'_>,
    observations: &crate::methods::Observations,
) -> Vec<whippy_candidate::Candidate> {
    let path = item.source.physical.as_ref();
    let Ok(relative) = path.strip_prefix(root) else {
        return Vec::new();
    };
    let Some(package_root) = item
        .visit
        .target
        .package
        .manifest_path
        .as_std_path()
        .parent()
    else {
        return Vec::new();
    };
    let Ok(package_path) = path.strip_prefix(package_root) else {
        return Vec::new();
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
    let module_file =
        whippy_resolved_rules::mod_module_files::check(package_path, module_path_source).filter(
            |candidate| {
                item.enabled(
                    candidate.range,
                    &whippy_resolved_rules::mod_module_files::LINT,
                )
            },
        );
    let Some(facts) = observations.get(relative) else {
        return module_file.into_iter().collect();
    };
    let target = match item.visit.target.mode {
        whippy_targets::Mode::Normal => whippy_method_rules::Target::Normal,
        whippy_targets::Mode::Test => whippy_method_rules::Target::Test,
    };
    let file = &item.source.facts;
    let invoked = match item.visit.target.mode {
        whippy_targets::Mode::Normal if item.visit.target.target.is_custom_build() => {
            whippy_invocation_rules::Target::BuildScript
        },
        whippy_targets::Mode::Normal => whippy_invocation_rules::Target::Normal,
        whippy_targets::Mode::Test => whippy_invocation_rules::Target::Test,
    };
    let settings = &item.package.settings;
    let macros = file.invocations.iter().flat_map(|invocation| {
        let context = if invocation.constant {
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
        whippy_invocation_rules::direct(invocation, facts, settings, invoked)
            .into_iter()
            .chain(whippy_invocation_rules::disallowed_macros::check(
                invocation, facts, settings,
            ))
            .chain(inside)
    });
    // An unexpanded macro can use any import.
    let opaque = file.invocations.iter().any(|invocation| {
        facts
            .expansion(invocation.ask(true).span)
            .is_some_and(|expansion| !expansion.unexpanded.is_empty())
    });
    file.requests
        .iter()
        .filter_map(|request| request.check(facts, settings, target))
        .chain(module_file)
        .chain(
            file.imports
                .iter()
                .filter(|_| !opaque)
                .filter_map(|import| import.check(facts)),
        )
        .chain(file.lossless_casts.iter().flat_map(|cast| {
            item.enabled(cast.range, &whippy_resolved_rules::cast_lossless::LINT)
                .then(|| cast.check(facts))
                .flatten()
                .into_iter()
                .chain(
                    item.enabled(
                        cast.range,
                        &whippy_resolved_rules::cast_possible_truncation::LINT,
                    )
                    .then(|| whippy_resolved_rules::cast_possible_truncation::check(cast, facts))
                    .flatten(),
                )
        }))
        .chain(file.divisions.iter().filter_map(|division| {
            item.enabled(
                division.range,
                &whippy_resolved_rules::integer_division::LINT,
            )
            .then(|| division.check(facts))
            .flatten()
        }))
        .chain(whippy_arithmetic_rules::Operation::checks(
            file.arithmetic.iter().filter(|operation| {
                item.arithmetic() && item.enabled(operation.range, &whippy_arithmetic_rules::LINT)
            }),
            facts,
        ))
        .chain(macros)
        .chain(file.references.iter().flat_map(|reference| {
            whippy_resolved_rules::disallowed_methods::check(reference, facts, settings)
                .into_iter()
                .chain(whippy_resolved_rules::disallowed_types::check(
                    reference, facts, settings,
                ))
        }))
        .chain(file.discards.iter().filter_map(|discard| {
            whippy_resolved_rules::let_underscore_must_use::check(*discard, facts)
        }))
        .chain(
            item.drops()
                .filter_map(|site| whippy_resolved_rules::dropping_copy_types::check(site, facts)),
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
        .chain(file.enumerations.iter().filter_map(|site| {
            whippy_resolved_rules::large_enum_variant::check(
                *site,
                facts,
                settings.enum_variant_size_threshold,
            )
        }))
        .chain(
            file.computing
                .iter()
                .filter_map(|site| whippy_resolved_rules::must_use_candidate::check(*site, facts)),
        )
        .chain(
            file.matches.iter().flat_map(|site| {
                whippy_resolved_rules::wildcard_enum_match_arm::check(*site, facts)
            }),
        )
        .chain(
            file.matches
                .iter()
                .flat_map(|site| whippy_resolved_rules::match_same_arms::check(*site, facts)),
        )
        .chain(
            file.by_value.iter().filter_map(|site| {
                whippy_resolved_rules::needless_pass_by_value::check(*site, facts)
            }),
        )
        .chain(
            file.clonings
                .iter()
                .filter_map(|cloning| whippy_resolved_rules::clone_on_copy::check(*cloning, facts)),
        )
        .chain(
            file.map_fallbacks
                .iter()
                .filter_map(|site| site.check(facts)),
        )
        .chain(
            file.identity_conversions
                .iter()
                .filter_map(|site| site.check(facts)),
        )
        .collect()
}
