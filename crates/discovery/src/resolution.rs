use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use cargo_metadata::{Package, FeatureName, Target};
use crate::DiscoveryError;
use whippy_evidence::WorkspaceFeatures;

#[derive(Debug)]
pub enum Features {
    Declared,
    Resolved,
}

#[derive(Debug)]
pub struct Resolution {
    pub source: Features,
    pub root: PathBuf,
    pub members: Vec<Member>,
    pub manifest_paths: Vec<PathBuf>,
}

#[derive(Debug)]
pub struct Member {
    pub package: Package,
    pub features: Vec<FeatureName>,
}

impl Member {
    #[must_use]
    pub fn has_build_script(&self) -> bool {
        self.package.targets.iter().any(Target::is_custom_build)
    }

    pub fn enabled_targets(&self) -> impl Iterator<Item = &Target> {
        self.package.targets.iter().filter(|target| {
            target
                .required_features
                .iter()
                .all(|required| self.features.iter().any(|feature| feature == required))
        })
    }
}

impl Resolution {
    pub fn syntax(directory: &Path) -> Result<Self, DiscoveryError> {
        Self::syntax_with_features(directory, WorkspaceFeatures::Default)
    }

    pub fn syntax_with_features(
        directory: &Path,
        selection: WorkspaceFeatures,
    ) -> Result<Self, DiscoveryError> {
        if selection == WorkspaceFeatures::NoDefault {
            return Self::load_with_features(directory, selection);
        }
        let workspace = crate::Workspace::discover(directory)?;
        let crate::features::Selection::Declared(features) =
            crate::features::select(&workspace.members)
        else {
            return Self::load_with_features(directory, selection);
        };
        let manifest_paths = workspace
            .members
            .iter()
            .map(|package| package.manifest_path.as_std_path().to_owned())
            .collect();
        let members = workspace
            .members
            .into_iter()
            .zip(features)
            .map(|(package, features)| Member { package, features })
            .collect();
        Ok(Self {
            source: Features::Declared,
            root: workspace.root,
            members,
            manifest_paths,
        })
    }

    pub fn load(directory: &Path) -> Result<Self, DiscoveryError> {
        Self::load_with_features(directory, WorkspaceFeatures::Default)
    }

    pub fn load_with_features(
        directory: &Path,
        selection: WorkspaceFeatures,
    ) -> Result<Self, DiscoveryError> {
        let graph = crate::metadata(directory, crate::Mode::Resolved, selection)?;
        let manifest_paths = graph
            .packages
            .iter()
            .map(|package| package.manifest_path.as_std_path().to_owned())
            .collect();
        let resolved = graph.resolve.ok_or_else(|| DiscoveryError::MissingGraph {
            directory: directory.to_owned(),
        })?;
        let mut features: HashMap<_, _> = resolved
            .nodes
            .into_iter()
            .map(|node| (node.id, node.features))
            .collect();
        let mut expected: HashSet<_> = graph.workspace_members.into_iter().collect();
        let mut members = Vec::with_capacity(expected.len());
        for package in graph.packages {
            if !expected.remove(&package.id) {
                continue;
            }
            let Some(features) = features.remove(&package.id) else {
                return Err(DiscoveryError::MissingFeatures {
                    package: package.id,
                });
            };
            members.push(Member { package, features });
        }
        if let Some(package) = expected.into_iter().next() {
            return Err(DiscoveryError::MissingPackage { package });
        }
        Ok(Self {
            source: Features::Resolved,
            root: graph.workspace_root.into_std_path_buf(),
            members,
            manifest_paths,
        })
    }
}

#[cfg(test)]
#[path = "tests/resolution.rs"]
mod tests;
