//! Compare warning multiplicities for the compatible Git base workflow.
use std::{
    collections::BTreeSet,
    fs, io,
    path::{Path, PathBuf},
};
use serde::Serialize;
use whippy_discovery::resolution::Resolution;
use whippy_levels::Overrides;
use crate::{
    changes::{Changes, Comparison, OldFile, Strategy},
    diagnostic::{Code, Diagnostic, SetupError, Site},
    nagz_print::{self, PrintFacts},
    policy::{self, Gap},
    profile::Profile,
    report::{Scan, Scope},
};

pub(crate) enum ComparisonOutcome {
    Counts(Box<Scan>),
    Unsupported,
}

#[derive(Serialize)]
pub(crate) struct GroupCount {
    path: PathBuf,
    lint: &'static str,
    owner: String,
    current: usize,
    previous: usize,
}

pub(crate) fn compare(
    workspace: &Resolution,
    reference: &str,
    commands: &Overrides,
) -> Result<ComparisonOutcome, SetupError> {
    let root = &workspace.root;
    let changes = Changes::merge_base(root, reference).map_err(SetupError::NagzBaseReference)?;
    let count = changes.paths().count();
    let mut scan = Scan {
        traversal: None,
        evidence: None,
        expansion: None,
        diagnostic_counts: Some(Vec::new()),
        comparison: Some(Comparison {
            commit: changes.commit().to_owned(),
            changed_paths: count,
            selected_units: 0,
            strategy: Strategy::DiagnosticCounts,
        }),
        scope: Scope {
            members: workspace.members.len(),
            units: 0,
            parsed_visits: 0,
        },
        configuration_gaps: BTreeSet::from([Gap::NagzBaseWrittenOutput]),
        diagnostics: Vec::new(),
    };
    let [member] = workspace.members.as_slice() else {
        return Ok(ComparisonOutcome::Unsupported);
    };
    if !member.package.dependencies.is_empty()
        || member.has_build_script()
        || changes.paths().any(|path| changes_policy(root, path))
    {
        return Ok(ComparisonOutcome::Unsupported);
    }
    let edition = member
        .package
        .edition
        .as_str()
        .parse()
        .map_err(|_error| whippy_targets::ConfigError::Edition(member.package.edition))?;
    let policies = policy::load(
        workspace,
        None,
        commands,
        Profile::Nagz,
        &mut scan.diagnostics,
    )?;
    scan.configuration_gaps.extend(policies.gaps);
    let manifest = member.package.manifest_path.as_std_path();
    let package = policies
        .packages
        .get(manifest)
        .ok_or_else(|| SetupError::MissingPolicy(manifest.to_owned()))?;
    let mut counts = Vec::new();
    for path in changes
        .paths()
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
    {
        let relative = path
            .strip_prefix(root)
            .map_err(|_outside| SetupError::NagzBaseOutside {
                path: path.to_owned(),
            })?;
        let name = relative
            .to_str()
            .ok_or_else(|| SetupError::NagzBaseOutside {
                path: path.to_owned(),
            })?;
        let Some(text) = current_file(root, path)? else {
            continue;
        };
        let old = match changes.old_file(root, name)? {
            OldFile::Absent => PrintFacts::default(),
            OldFile::Unsupported => {
                scan.configuration_gaps.insert(Gap::NagzBaseSource {
                    path: relative.to_owned(),
                });
                continue;
            },
            OldFile::Text(text) => nagz_print::read(&text, edition, &package.levels)?,
        };
        let head = nagz_print::read(&text, edition, &package.levels)?;
        scan.scope.parsed_visits = scan.scope.parsed_visits.saturating_add(1);
        if old.incomplete || head.incomplete {
            scan.configuration_gaps.insert(Gap::NagzBaseSource {
                path: relative.to_owned(),
            });
            continue;
        }
        for (key, emissions) in head.groups {
            let previous = old.groups.get(&key).map_or(0, Vec::len);
            let (stream, owner) = key;
            if emissions.len() <= previous {
                continue;
            }
            let lint = stream.lint();
            let owner = owner.to_string();
            counts.push(GroupCount {
                path: relative.to_owned(),
                lint: lint.name,
                owner: owner.clone(),
                current: emissions.len(),
                previous,
            });
            for emission in emissions {
                scan.diagnostics.push(Diagnostic {
                    code: Code::Lint(lint, emission.severity),
                    message: emission.message.to_owned(),
                    site: Some(Site {
                        path: relative.to_owned(),
                        package: member.package.name.to_string(),
                        target: "standalone".into(),
                        mode: "normal",
                        module: owner.clone(),
                        position: Some(emission.position),
                    }),
                    suggestions: Vec::new(),
                    native_location: None,
                    primary_spans: Vec::new(),
                });
            }
        }
    }
    scan.diagnostic_counts = Some(counts);
    Ok(ComparisonOutcome::Counts(Box::new(scan)))
}

fn changes_policy(root: &Path, path: &Path) -> bool {
    path.starts_with(root.join(".cargo"))
        || path.file_name().is_some_and(|name| {
            matches!(
                name.to_str(),
                Some("Cargo.toml" | "Cargo.lock" | "clippy.toml" | ".clippy.toml")
            )
        })
}

fn current_file(root: &Path, path: &Path) -> Result<Option<String>, SetupError> {
    let error = |source| SetupError::NagzBaseRead {
        path: path.to_owned(),
        source,
    };
    let metadata = match fs::symlink_metadata(path) {
        Ok(metadata) => metadata,
        Err(source) if source.kind() == io::ErrorKind::NotFound => return Ok(None),
        Err(source) => return Err(error(source)),
    };
    if !metadata.is_file() {
        return Err(SetupError::NagzBaseOutside {
            path: path.to_owned(),
        });
    }
    if !path.canonicalize().map_err(error)?.starts_with(root) {
        return Err(SetupError::NagzBaseOutside {
            path: path.to_owned(),
        });
    }
    fs::read_to_string(path).map(Some).map_err(error)
}
