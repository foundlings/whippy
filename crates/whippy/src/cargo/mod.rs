mod lint_groups_priority;

use std::{collections::BTreeSet, fs, path::Path};
use whippy_discovery::resolution::Resolution;
use crate::{diagnostic::{self, Diagnostic}, policy::Policies};

pub(crate) fn append(
    root: &Path,
    workspace: &Resolution,
    policies: &Policies<'_>,
    diagnostics: &mut Vec<Diagnostic>,
) -> Result<(), diagnostic::SetupError> {
    let mut paths = BTreeSet::new();
    paths.insert(workspace.root.join("Cargo.toml"));
    paths.extend(workspace.members.iter().map(|member| member.package.manifest_path.as_std_path().to_owned()));
    for path in paths {
        let source = fs::read_to_string(&path).map_err(|source| diagnostic::SetupError::ManifestRead {
            path: path.clone(),
            source,
        })?;
        let conflicts = whippy_levels::priority_conflicts(&source).map_err(|source| {
            diagnostic::SetupError::ManifestPolicy {
                path: path.clone(),
                source: Box::new(source),
            }
        })?;
        let member = workspace
            .members
            .iter()
            .find(|member| member.package.manifest_path.as_std_path() == path.as_path())
            .or_else(|| workspace.members.first());
        let Some(member) = member else { continue };
        let package = policies
            .packages
            .get(member.package.manifest_path.as_std_path());
        let Some(package) = package else { continue };
        for conflict in conflicts {
            if let Some(diagnostic) = lint_groups_priority::diagnostic(
                root,
                &path,
                &source,
                &member.package.name,
                member.package.targets.first().map_or("manifest", |target| target.name.as_str()),
                &package.levels,
                conflict,
            ) {
                diagnostics.push(diagnostic);
            }
        }
    }
    Ok(())
}
