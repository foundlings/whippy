//! Keeps one resolved Cargo graph per workspace feature selection on disk. An entry only ever
//! saves work: one that is missing, out of date or damaged is rebuilt.

use std::{
    collections::BTreeSet,
    fs, io,
    path::{Path, PathBuf},
    process::Command,
};
use cargo_metadata::Metadata;
use serde::{Deserialize, Serialize};
use thiserror::Error;
use whippy_evidence::WorkspaceFeatures;

/// Why an entry could not be kept. The scan goes on without it.
#[derive(Debug, Error)]
pub enum StoreError {
    #[error("cannot write the graph cache at {path}: {source}")]
    Write { path: PathBuf, source: io::Error },
    #[error("cannot encode the graph for {path}: {source}")]
    Encode {
        path: PathBuf,
        source: serde_json::Error,
    },
}

#[derive(Serialize, Deserialize)]
pub(crate) struct Entry<G> {
    /// The tools and environment the graph was resolved with.
    pub toolchain: String,
    /// The digest of the files the graph was resolved from.
    pub inputs: String,
    pub dirs: BTreeSet<PathBuf>,
    pub graph: G,
}

/// Where this user's entries live: `WHIPPY_CACHE_DIR`, else the usual cache
/// folder. An empty `WHIPPY_CACHE_DIR` turns the store off.
#[must_use]
pub fn user_directory() -> Option<PathBuf> {
    let set = |name| std::env::var_os(name).map(PathBuf::from);
    if let Some(chosen) = set("WHIPPY_CACHE_DIR") {
        return Some(chosen).filter(|path| !path.as_os_str().is_empty());
    }
    set("XDG_CACHE_HOME")
        .or_else(|| std::env::home_dir().map(|home| home.join(".cache")))
        .map(|cache| cache.join("whippy"))
}

/// The versions of Cargo and rustc this workspace selects, and every variable
/// that steers them.
pub(crate) fn toolchain(root: &Path) -> io::Result<String> {
    let mut hash = blake3::Hasher::new();
    for (tool, argument) in [("cargo", "-V"), ("rustc", "-vV")] {
        let output = Command::new(tool)
            .current_dir(root)
            .arg(argument)
            .output()?;
        if !output.status.success() {
            return Err(io::Error::other(format!(
                "{tool} exited with {}",
                output.status
            )));
        }
        hash.update(&output.stdout);
    }
    let mut variables = std::env::vars_os()
        .filter(|(name, _)| {
            let name = name.as_encoded_bytes();
            name.starts_with(b"CARGO") || name.starts_with(b"RUSTUP")
        })
        .collect::<Vec<_>>();
    variables.sort();
    for (name, value) in variables {
        for part in [name, value] {
            hash.update(&part.len().to_le_bytes());
            hash.update(part.as_encoded_bytes());
        }
    }
    Ok(hash.finalize().to_hex().to_string())
}

pub(crate) fn file(
    directory: &Path,
    root: &Path,
    features: WorkspaceFeatures,
) -> PathBuf {
    // A slot collision only costs a miss. GraphCache validates workspace_root.
    let digest = blake3::hash(root.as_os_str().as_encoded_bytes());
    let slot = digest.as_bytes().first().copied().unwrap_or(0) & 1;
    match features {
        WorkspaceFeatures::Default => directory.join(format!("graph-{slot}.json")),
        WorkspaceFeatures::NoDefault => directory.join(format!("graph-no-default-{slot}.json")),
    }
}

/// What the store holds for a workspace.
pub(crate) enum Stored {
    Found(Box<Entry<Metadata>>),
    Absent,
    Damaged,
}

pub(crate) fn read(directory: &Path, root: &Path, features: WorkspaceFeatures) -> Stored {
    match fs::read(file(directory, root, features)) {
        Ok(data) => match serde_json::from_slice(&data) {
            Ok(entry) => Stored::Found(Box::new(entry)),
            Err(_damaged) => Stored::Damaged,
        },
        Err(error) if error.kind() == io::ErrorKind::NotFound => Stored::Absent,
        Err(_unreadable) => Stored::Damaged,
    }
}

/// Replaces the workspace's entry in one step.
pub(crate) fn write(
    directory: &Path,
    root: &Path,
    features: WorkspaceFeatures,
    entry: &Entry<&Metadata>,
) -> Result<(), StoreError> {
    let path = file(directory, root, features);
    let data = serde_json::to_vec(entry).map_err(|source| StoreError::Encode {
        path: path.clone(),
        source,
    })?;
    if data.len() > 64 * 1024 * 1024 {
        return Ok(());
    }
    let partial = path.with_extension(format!("{}.partial", std::process::id()));
    fs::create_dir_all(directory)
        .and_then(|()| fs::write(&partial, data))
        .and_then(|()| fs::rename(&partial, &path))
        .map_err(|source| StoreError::Write { path, source })
}
