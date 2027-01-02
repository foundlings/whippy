mod impact;
mod cargo;
mod forwarded;
mod facts;
mod complexity;
mod iterator_maps;
mod option_transforms;
mod pointers;
mod format_literals;
mod doc_sections;
mod record;
mod changes;
mod future_calls;
mod methods;
mod native;
mod nagz_base;
mod nagz_print;
mod memory;
mod iterator_steps;
mod collection_checks;
mod matching;
mod naming;
mod ownership;
mod diagnostic;
mod report;
mod profile;
mod lint_flags;
mod policy;
mod source_policy;
mod control_flow;
mod maybe_flow;
mod flow_checks;
mod source_questions;
mod unit_calls;
mod unit_constructors;
mod trait_impls;
mod source_emission;
mod scanner_metrics;
mod held_types;
mod trait_methods;
mod vectors;

use std::{
    ffi::OsString,
    io::{self, Write},
    path::Path,
    process::ExitCode,
};
use diagnostic::SetupError;
use report::{Format, Scan, Scope};
use profile::Profile;
use whippy_discovery::resolution::Resolution;
use whippy_modules::{Root, Session};
use whippy_source::Input;
use whippy_targets::Host;
use whippy_evidence::WorkspaceFeatures;

fn graph_cache() -> whippy_discovery::cache::GraphCache {
    whippy_discovery::store::user_directory().map_or_else(
        whippy_discovery::cache::GraphCache::default,
        whippy_discovery::cache::GraphCache::stored_in,
    )
}

fn main() -> io::Result<ExitCode> {
    run(std::env::args_os().skip(1), &mut io::stdout().lock())
}

#[derive(Clone, Copy)]
struct Check {
    mode: methods::Mode,
    profile: Profile,
    occurrences: source_emission::Occurrences,
}

enum Action {
    Traverse,
    Check(Check, whippy_levels::Overrides),
}

impl Action {
    fn profile(&self) -> Profile {
        match self {
            Self::Traverse => Profile::Native,
            Self::Check(check, _) => check.profile,
        }
    }
}

/// What a base revision is used for.
#[derive(Clone, Copy)]
enum Against<'a> {
    Nothing,
    /// Whole units that hold a changed file.
    Units(&'a str),
    /// Only the changed files.
    Files(&'a str),
}

struct Analysis<'a> {
    root: &'a Path,
    features: WorkspaceFeatures,
    semantic: Option<&'a mut methods::Session>,
    native: &'a mut native::Native,
}

fn scan(
    analysis: Analysis<'_>,
    against: Against<'_>,
    action: &Action,
    session: &mut Session<facts::File>,
    cache: Option<&mut whippy_discovery::cache::Cache>,
    observed: &mut Option<changes::Observed>,
) -> Result<Scan, SetupError> {
    let Analysis {
        root: directory,
        features,
        semantic,
        native,
    } = analysis;
    let workspace = match cache {
        Some(cache) => cache.syntax_with_features(directory, features)?,
        None => std::rc::Rc::new(Resolution::syntax_with_features(directory, features)?),
    };
    let mut gaps = std::collections::BTreeSet::new();
    if let (Against::Units(reference), Action::Check(check, commands)) = (against, action)
        && check.profile == Profile::Nagz
    {
        if features == WorkspaceFeatures::Default
            && matches!(check.mode, methods::Mode::Automatic)
            && check.occurrences == source_emission::Occurrences::Compact
            && let nagz_base::ComparisonOutcome::Counts(scan) =
                nagz_base::compare(&workspace, reference, commands)?
        {
            return Ok(*scan);
        }
        gaps.insert(policy::Gap::NagzBaseUnsupported);
    }
    let changes = match against {
        Against::Nothing => None,
        Against::Units(base) => Some(changes::Changes::read(&workspace.root, base)?),
        Against::Files(base) => Some(
            changes::Changes::read(&workspace.root, base).map_err(|error| error.naming(base))?,
        ),
    };
    if matches!(
        workspace.source,
        whippy_discovery::resolution::Features::Declared
    ) {
        gaps.insert(policy::Gap::DeclaredFeatures);
    }
    let host = Host::query(&workspace)?;
    let units = host.units(&workspace)?;
    let restricted = changes
        .as_ref()
        .and_then(|changes| observed.as_ref()?.matching(&workspace, &host, changes));
    let roots = units
        .iter()
        .map(|unit| Root {
            source: Input {
                path: unit.target.src_path.as_std_path(),
                edition: unit.edition,
            },
            target: unit,
            options: &unit.options,
        })
        .collect::<Vec<_>>();
    let mut diagnostics = Vec::new();
    let base_config = match (&against, &changes) {
        (Against::Files(_), Some(edit)) => edit.base_configs(&workspace.root)?,
        _ => None,
    };
    let owners = changes
        .as_ref()
        .filter(|_| matches!(against, Against::Files(_)))
        .map(|changes| {
            let manifests = units
                .iter()
                .map(|unit| unit.package.manifest_path.as_std_path())
                .collect::<Vec<_>>();
            if base_config.is_some() {
                (0..units.len()).collect()
            } else {
                impact::consumers(&units, &changes.owners(&manifests))
            }
        });
    scanner_metrics::start(session);
    let mut visits = if let Some(indices) = owners.as_ref().or(restricted) {
        let subset = roots
            .iter()
            .enumerate()
            .filter(|(index, _)| indices.contains(index))
            .map(|(_, root)| Root {
                source: root.source,
                target: root.target,
                options: root.options,
            })
            .collect::<Vec<_>>();
        session.walk(&subset)?
    } else {
        session.walk(&roots)?
    };
    let (selection, comparison) = match changes {
        None => (changes::Selection::Full, None),
        Some(changes) if let Some(owned) = &owners => {
            let (selection, report, unchecked) = changes.only(&visits, owned.len());
            gaps.extend(unchecked.not_compiled.into_iter().map(|path| {
                policy::Gap::NotCompiled {
                    path: path
                        .strip_prefix(&workspace.root)
                        .map_or_else(|_outside| path.clone(), Path::to_path_buf),
                }
            }));
            if unchecked.inputs > 0 {
                gaps.insert(policy::Gap::ChangedInputs {
                    count: unchecked.inputs,
                });
            }
            (selection, Some(report))
        },
        Some(changes) => {
            let (mut selection, mut report) = changes.select(&visits, &units);
            if restricted.is_some() && matches!(selection, changes::Selection::Full) {
                visits = session.walk(&roots)?;
                (selection, report) = changes.select(&visits, &units);
            }
            *observed = changes::Observed::remember(&workspace, host, changes, &units, &selection);
            (selection, Some(report))
        },
    };
    scanner_metrics::emit(session).map_err(SetupError::ScannerMetricsIo)?;
    let scope = Scope {
        members: workspace.members.len(),
        units: units.len(),
        parsed_visits: visits.iter().filter(|visit| visit.result.is_ok()).count(),
    };
    let Action::Check(check, commands) = action else {
        let mut paths = std::collections::HashSet::new();
        let mut keys = std::collections::HashSet::new();
        for visit in &visits {
            match &visit.result {
                Ok(file) => {
                    paths.insert(&file.physical);
                    keys.insert(file.key);
                },
                Err(_) => diagnostic::record(&workspace.root, visit, &mut diagnostics),
            }
        }
        gaps.insert(policy::Gap::TraversalOnly);
        return Ok(Scan {
            traversal: Some(report::Traversal {
                distinct_files: paths.len(),
                syntax_keys: keys.len(),
                parses: session.parses(),
            }),
            evidence: None,
            expansion: None,
            diagnostic_counts: None,
            comparison,
            scope,
            diagnostics,
            configuration_gaps: gaps,
        });
    };
    let mut policies = policy::load(
        &workspace,
        base_config,
        commands,
        check.profile,
        &mut diagnostics,
    )?;
    policies.gaps.extend(gaps);
    #[cfg(unix)]
    native.prepare(&workspace.root, &mut policies.gaps);
    let (observations, expansions) = source_policy::check(
        Analysis {
            root: &workspace.root,
            features,
            semantic,
            native,
        },
        &visits,
        &selection,
        &mut policies,
        *check,
        &mut diagnostics,
    )?;
    native.units(
        native::units::Inputs {
            root: &workspace.root,
            features,
            units: &units,
            visits: &visits,
            partial: comparison.is_some(),
        },
        &mut policies.gaps,
        &mut diagnostics,
    );
    #[cfg(unix)]
    native.workspace(
        &workspace.root,
        comparison.is_some(),
        &mut policies.gaps,
        &mut diagnostics,
    );
    #[cfg(unix)]
    native.inventory(
        &workspace.root,
        session,
        &mut policies.gaps,
        &mut diagnostics,
    );
    native
        .finish(session.parses())
        .map_err(SetupError::ScannerMetricsIo)?;
    let evidence = match check.mode {
        methods::Mode::Automatic => None,
        methods::Mode::Observe => Some(observations.into_path_report()),
    };
    Ok(Scan {
        traversal: None,
        evidence,
        expansion: Some(expansions),
        diagnostic_counts: None,
        comparison,
        scope,
        diagnostics,
        configuration_gaps: policies.gaps,
    })
}

fn run(args: impl Iterator<Item = OsString>, out: &mut impl Write) -> io::Result<ExitCode> {
    run_with_input(args, io::stdin().lock(), out)
}

fn run_with_input(
    args: impl Iterator<Item = OsString>,
    input: impl io::BufRead,
    out: &mut impl Write,
) -> io::Result<ExitCode> {
    let args = args.collect::<Vec<_>>();
    if let [arg] = args.as_slice() {
        if arg == "--lint-status" {
            report::markdown(out)?;
            return Ok(ExitCode::SUCCESS);
        }
        if arg == "--help" {
            writeln!(
                out,
                "Usage: whippy [directory] [--plugin-manifest PATH] [--no-default-features] [-A LINT] [-W LINT] [-D LINT] [-F LINT] [--changed REV | --base REV] [--evidence | --traversal-only] [--compat=clippy|nagz] [--message-format=json] [--diagnostic-occurrences=target]\n       whippy [directory] [--plugin-manifest PATH] [--no-default-features] [--compat=clippy|nagz] [--diagnostic-occurrences=target] --serve (send scan on each line for JSON)\n       whippy --lint-status"
            )?;
            return Ok(ExitCode::SUCCESS);
        }
    }
    let serve = args.iter().any(|arg| arg == "--serve");
    let format = if serve || args.iter().any(|arg| arg == "--message-format=json") {
        Format::Json
    } else {
        Format::Human
    };
    let mut manifest = None;
    let mut root = None;
    let mut features = WorkspaceFeatures::Default;
    let mut base = Against::Nothing;
    let mut action = Action::Check(
        Check {
            mode: methods::Mode::Automatic,
            profile: Profile::Native,
            occurrences: source_emission::Occurrences::Compact,
        },
        whippy_levels::Overrides::default(),
    );
    let mut remaining = args.iter();
    while let Some(arg) = remaining.next() {
        if arg == "--plugin-manifest" {
            if manifest.is_none()
                && let Some(path) = remaining.next()
            {
                manifest = Some(Path::new(path));
                continue;
            }
            return report::emit(
                Err(SetupError::Arguments(arg.to_owned())),
                format,
                action.profile(),
                out,
            );
        }
        if let Action::Check(check, commands) = &mut action {
            match lint_flags::parse(arg, &mut remaining) {
                Ok(Some((level, name))) => {
                    commands.push(level, name);
                    continue;
                },
                Ok(None) => {},
                Err(error) => return report::emit(Err(error), format, check.profile, out),
            }
            if arg == "--diagnostic-occurrences=target" {
                check.occurrences = source_emission::Occurrences::Target;
                continue;
            }
            if arg == "--evidence" {
                check.mode = methods::Mode::Observe;
                continue;
            }
            if check.profile == Profile::Native
                && let Some(profile) = Profile::parse(arg)
            {
                check.profile = profile;
                continue;
            }
        }
        if arg == "--traversal-only"
            && match &action {
                Action::Traverse => true,
                Action::Check(check, commands) => {
                    matches!(check.mode, methods::Mode::Automatic)
                        && check.profile == Profile::Native
                        && check.occurrences == source_emission::Occurrences::Compact
                        && commands.is_empty()
                },
            }
        {
            action = Action::Traverse;
            continue;
        }
        if arg == "--no-default-features" {
            features = WorkspaceFeatures::NoDefault;
            continue;
        }
        if (arg == "--base" || arg == "--changed") && matches!(base, Against::Nothing) {
            let Some(reference) = remaining
                .next()
                .and_then(|value| value.to_str())
                .filter(|value| !value.is_empty() && !value.starts_with('-'))
            else {
                return report::emit(
                    Err(SetupError::Arguments(arg.to_owned())),
                    format,
                    action.profile(),
                    out,
                );
            };
            base = if arg == "--changed" {
                Against::Files(reference)
            } else {
                Against::Units(reference)
            };
            continue;
        }
        if arg == "--message-format=json"
            || arg == "--serve"
            || (!serve && arg == "--message-format=human")
        {
            continue;
        }
        if arg.as_encoded_bytes().starts_with(b"-") || root.is_some() {
            return report::emit(
                Err(SetupError::Arguments(arg.to_owned())),
                format,
                action.profile(),
                out,
            );
        }
        root = Some(Path::new(arg));
    }
    let root = root.unwrap_or(Path::new("."));
    let mut native = match manifest {
        None => native::Native::default(),
        Some(path) => {
            if matches!(action, Action::Traverse)
                || (matches!(base, Against::Units(_)) && action.profile() == Profile::Nagz)
            {
                return report::emit(
                    Err(SetupError::Arguments("--plugin-manifest".into())),
                    format,
                    action.profile(),
                    out,
                );
            }
            match native::Native::load(path, root) {
                Ok(rules) => rules,
                Err(error) => {
                    return report::emit(
                        Err(SetupError::Native(error)),
                        format,
                        action.profile(),
                        out,
                    );
                },
            }
        },
    };
    let mut session = if native.enabled() {
        Session::with_snapshot()
    } else {
        Session::default()
    };
    let mut observed = None;
    if !serve {
        return report::emit(
            scan(
                Analysis {
                    root,
                    features,
                    semantic: None,
                    native: &mut native,
                },
                base,
                &action,
                &mut session,
                None,
                &mut observed,
            ),
            format,
            action.profile(),
            out,
        );
    }
    let mut semantic = methods::Session::new();
    let mut cache = whippy_discovery::cache::Cache::default();
    let mut status = ExitCode::SUCCESS;
    for line in input.lines() {
        let request = line?;
        let result = if request == "scan" {
            scan(
                Analysis {
                    root,
                    features,
                    semantic: Some(&mut semantic),
                    native: &mut native,
                },
                base,
                &action,
                &mut session,
                Some(&mut cache),
                &mut observed,
            )
        } else {
            Err(SetupError::Arguments(request.into()))
        };
        status = report::emit(result, Format::Json, action.profile(), out)?;
        out.flush()?;
    }
    semantic.finish().map_err(io::Error::other)?;
    Ok(status)
}

#[cfg(test)]
#[path = "tests/command.rs"]
mod tests;
