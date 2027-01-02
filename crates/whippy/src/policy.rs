use std::{
    collections::{BTreeSet, HashMap},
    fs,
    path::{Path, PathBuf},
};
use serde::Serialize;
use whippy_clippy_config::Search;
use whippy_coverage::REGISTRY;
use whippy_discovery::resolution::Resolution;
use whippy_levels::Workspace;
use whippy_syntax_rules::unexpected_cfgs::Vocabulary;
use crate::diagnostic::SetupError;

#[derive(Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Gap {
    DeclaredFeatures,
    CfgDeclaration {
        package: String,
    },
    CfgBuildScript {
        package: String,
    },
    TraversalOnly,
    NagzBaseWrittenOutput,
    NativeLint {
        path: PathBuf,
        message: String,
    },
    NagzBaseUnsupported,
    NagzBaseSource {
        path: PathBuf,
    },
    WorkerMissing,
    /// The dependency graph could not be kept for the next run.
    GraphNotStored {
        reason: String,
    },
    Untracked {
        lint: String,
    },
    /// No rule needing types ran on this file.
    Unavailable {
        path: PathBuf,
        reason: whippy_evidence::Gap,
    },
    /// A changed source that no walked unit compiles, so nothing checked it.
    NotCompiled {
        path: PathBuf,
    },
    /// Manifests or configuration changed; unchanged files were not rechecked.
    ChangedInputs {
        count: usize,
    },
    /// Macros whose inside was not examined.
    Unexpanded {
        path: PathBuf,
        reason: whippy_evidence::Skipped,
        /// The macro as written; empty where it could not be named.
        name: String,
        count: usize,
    },
    /// Some questions about this file had no answer.
    Unanswered {
        path: PathBuf,
        reason: whippy_evidence::Reason,
    },
    UncheckedExpectation {
        target: String,
    },
    Unhandled {
        option: String,
    },
}

fn read(path: &Path) -> Result<String, SetupError> {
    fs::read_to_string(path).map_err(|source| SetupError::ManifestRead {
        path: path.to_owned(),
        source,
    })
}

pub struct Package {
    pub vocabulary: Vocabulary,
    pub levels: whippy_levels::Levels,
    pub added: Option<Box<whippy_clippy_config::settings::Settings>>,
    pub settings: std::sync::Arc<whippy_clippy_config::settings::Settings>,
}

pub struct Policies<'a> {
    pub packages: HashMap<&'a Path, Package>,
    pub gaps: BTreeSet<Gap>,
}
pub fn load<'a>(
    workspace: &'a Resolution,
    mut base: Option<Search>,
    commands: &whippy_levels::Overrides,
    profile: crate::profile::Profile,
    diagnostics: &mut Vec<crate::diagnostic::Diagnostic>,
) -> Result<Policies<'a>, SetupError> {
    let mut packages = HashMap::new();
    let manifest = workspace.root.join("Cargo.toml");
    let root_source = read(&manifest)?;
    let (shared, workspace_conflicts) =
        Workspace::parse_with_conflicts(&root_source).map_err(|source| {
            SetupError::ManifestPolicy {
                path: manifest.clone(),
                source: Box::new(source),
            }
        })?;
    let workspace_owner = if workspace_conflicts.is_empty() {
        None
    } else {
        workspace
            .members
            .iter()
            .find(|member| member.package.manifest_path.as_std_path() == manifest)
            .or_else(|| workspace.members.first())
            .map(|member| member.package.manifest_path.as_std_path())
    };
    let mut search = Search::new(std::env::var_os("CLIPPY_CONF_DIR").map(PathBuf::from));
    let mut gaps = BTreeSet::new();
    track(
        &mut gaps,
        commands.names().filter(|name| *name != "warnings"),
    );
    for member in &workspace.members {
        let path = member.package.manifest_path.as_std_path();
        let member_source;
        let source = if path == manifest {
            &root_source
        } else {
            member_source = read(path)?;
            &member_source
        };
        let (mut levels, conflicts) =
            shared
                .package_with_conflicts(source, commands)
                .map_err(|source| SetupError::ManifestPolicy {
                    path: path.to_owned(),
                    source: Box::new(source),
                })?;
        profile.configure_levels(&mut levels);
        crate::cargo::append(
            &workspace.root,
            path,
            source,
            member,
            &levels,
            &conflicts,
            diagnostics,
        );
        if workspace_owner == Some(path) {
            crate::cargo::append(
                &workspace.root,
                &manifest,
                &root_source,
                member,
                &levels,
                &workspace_conflicts,
                diagnostics,
            );
        }
        track(&mut gaps, levels.enabled_names());

        let package = path.parent().ok_or_else(|| SetupError::ManifestRead {
            path: path.to_owned(),
            source: std::io::ErrorKind::InvalidInput.into(),
        })?;
        let settings = search
            .load(package)
            .map_err(|source| SetupError::ClippyConfig(Box::new(source)))?;
        for option in settings.unhandled.keys() {
            gaps.insert(Gap::Unhandled {
                option: option.to_owned(),
            });
        }
        let added = if let Some(old) = &mut base {
            let previous = old
                .load(package)
                .map_err(|source| SetupError::ClippyConfig(Box::new(source)))?;
            let delta = settings.additions(&previous);
            (!delta.disallowed_methods.is_empty()
                || !delta.disallowed_types.is_empty()
                || !delta.disallowed_macros.is_empty()
                || !delta.disallowed_fields.is_empty()
                || !delta.await_holding_invalid_types.is_empty()
                || !delta.enforced_import_renames.is_empty()
                || delta.policy_changed)
                .then(|| Box::new(delta))
        } else {
            None
        };
        let vocabulary = if member.has_build_script() {
            Vocabulary::BuildScript
        } else {
            Vocabulary::declared(
                levels.check_cfg(),
                member.package.features.keys().map(String::as_str),
            )
        };
        match &vocabulary {
            Vocabulary::BuildScript => {
                gaps.insert(Gap::CfgBuildScript {
                    package: member.package.name.to_string(),
                });
            },
            Vocabulary::Unrecognized => {
                gaps.insert(Gap::CfgDeclaration {
                    package: member.package.name.to_string(),
                });
            },
            Vocabulary::Declared(_) => {},
        }
        packages.insert(
            path,
            Package {
                vocabulary,
                levels,
                settings,
                added,
            },
        );
    }
    Ok(Policies { packages, gaps })
}

pub fn track<'a>(gaps: &mut BTreeSet<Gap>, names: impl Iterator<Item = &'a str>) {
    for lint in names {
        if !REGISTRY.iter().any(|tracked| tracked.name == lint) {
            gaps.insert(Gap::Untracked {
                lint: lint.to_owned(),
            });
        }
    }
}
