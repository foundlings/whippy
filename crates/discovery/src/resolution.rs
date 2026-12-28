use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use cargo_metadata::{Package, FeatureName, Target};
use crate::DiscoveryError;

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
        let workspace = crate::Workspace::discover(directory)?;
        let crate::features::Selection::Declared(features) =
            crate::features::select(&workspace.members)
        else {
            return Self::load(directory);
        };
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
        })
    }

    pub fn load(directory: &Path) -> Result<Self, DiscoveryError> {
        let graph = crate::metadata(directory, crate::Mode::Resolved)?;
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
        })
    }
}

#[cfg(test)]
#[path = "tests/resolution.rs"]
mod tests;
