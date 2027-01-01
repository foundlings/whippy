mod inputs;
use std::path::{Path, PathBuf};

use cargo_metadata::{Metadata, MetadataCommand, Package, PackageId, Target};
use thiserror::Error;
use whippy_evidence::WorkspaceFeatures;

#[derive(Debug, Error)]
pub enum DiscoveryError {
    #[error("cannot inspect discovery input {path}: {source}")]
    Input {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("cannot parse discovery input {path}: {source}")]
    Manifest {
        path: PathBuf,
        #[source]
        source: Box<toml::de::Error>,
    },
    #[error("cannot query rustc host tuple: {0}")]
    Launch(#[source] std::io::Error),
    #[error("rustc --print host-tuple exited with {status}: {stderr}")]
    Rustc {
        status: std::process::ExitStatus,
        stderr: String,
    },
    #[error("invalid UTF-8 in host tuple: {0}")]
    Encoding(#[from] std::string::FromUtf8Error),
    #[error("Cargo omitted the resolution graph for {directory}")]
    MissingGraph { directory: PathBuf },
    #[error("Cargo omitted workspace package {package}")]
    MissingPackage { package: PackageId },
    #[error("Cargo omitted the resolved features of {package}")]
    MissingFeatures { package: PackageId },
    #[error("Cargo discovery in {directory} failed: {source}")]
    Metadata {
        directory: PathBuf,
        #[source]
        source: cargo_metadata::Error,
    },
}

#[derive(Debug)]
pub struct Workspace {
    pub root: PathBuf,
    pub members: Vec<Package>,
}

pub struct TargetSource<'a> {
    pub package: &'a Package,
    pub target: &'a Target,
}

impl Workspace {
    pub fn discover(directory: &Path) -> Result<Self, DiscoveryError> {
        // --no-deps returns only workspace members, even from a member directory.
        let metadata = metadata(directory, Mode::Declared, WorkspaceFeatures::Default)?;
        Ok(Self {
            root: metadata.workspace_root.into_std_path_buf(),
            members: metadata.packages,
        })
    }

    pub fn targets(&self) -> impl Iterator<Item = TargetSource<'_>> {
        self.members.iter().flat_map(|package| {
            package
                .targets
                .iter()
                .map(move |target| TargetSource { package, target })
        })
    }
}

#[cfg(test)]
#[path = "tests/discovery.rs"]
mod tests;

pub mod resolution;

#[derive(Clone, Copy)]
enum Mode {
    Declared,
    Resolved,
}

fn metadata(
    directory: &Path,
    mode: Mode,
    features: WorkspaceFeatures,
) -> Result<Metadata, DiscoveryError> {
    let mut command = MetadataCommand::new();
    let mut options = vec!["--offline".into(), "--locked".into()];
    if features == WorkspaceFeatures::NoDefault {
        options.push("--no-default-features".into());
    }
    match mode {
        Mode::Declared => {
            command.no_deps();
        },
        Mode::Resolved => {
            let output = std::process::Command::new("rustc")
                .current_dir(directory)
                .args(["--print", "host-tuple"])
                .output()
                .map_err(DiscoveryError::Launch)?;
            if !output.status.success() {
                return Err(DiscoveryError::Rustc {
                    status: output.status,
                    stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
                });
            }
            options.push("--filter-platform".into());
            options.push(String::from_utf8(output.stdout)?.trim().to_owned());
        },
    }
    command.current_dir(directory).other_options(options);
    command.exec().map_err(|source| DiscoveryError::Metadata {
        directory: directory.to_owned(),
        source,
    })
}
mod features;
pub mod cache;
pub mod store;
