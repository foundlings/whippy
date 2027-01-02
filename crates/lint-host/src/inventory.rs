use std::collections::BTreeSet;
use std::fs::{self, File};
use std::io::{self, Read};
use std::path::{Component, Path, PathBuf};

use thiserror::Error;

const MAX_VISITED_ENTRIES: usize = 100_000;
const MAX_SOURCE_BYTES: usize = 4 * 1024 * 1024;
const MAX_TOTAL_BYTES: usize = 64 * 1024 * 1024;
const MAX_DEPTH: usize = 64;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    pub path: String,
    pub source: String,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("invalid relative source path: {path}")]
    InvalidRelativePath { path: PathBuf },
    #[error("source root contains a symlink: {path}")]
    SymlinkRoot { path: PathBuf },
    #[error("source inventory IO failed at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("source file is not valid UTF-8: {path}")]
    InvalidUtf8 { path: PathBuf },
    #[error("source inventory exceeded its {limit} limit")]
    LimitExceeded { limit: &'static str },
}

/// Collect a bounded, immutable snapshot of Rust files beneath approved roots.
/// Paths in the result are relative to `root`, use slash separators, and sort lexically.
pub fn collect(root: &Path, roots: &[PathBuf], exclusions: &[PathBuf]) -> Result<Vec<Entry>, Error> {
    let roots = roots
        .iter()
        .map(normalize_relative)
        .collect::<Result<Vec<_>, _>>()?;
    let exclusions = exclusions
        .iter()
        .map(normalize_relative)
        .collect::<Result<Vec<_>, _>>()?;
    let mut state = WalkState {
        root,
        exclusions: &exclusions,
        visited: BTreeSet::new(),
        entries: Vec::new(),
        visited_count: 0,
        total_bytes: 0,
    };

    for source_root in roots {
        state.walk_root(&source_root)?;
    }

    state.entries.sort_by(|left, right| left.path.cmp(&right.path));
    Ok(state.entries)
}

struct WalkState<'a> {
    root: &'a Path,
    exclusions: &'a [PathBuf],
    visited: BTreeSet<PathBuf>,
    entries: Vec<Entry>,
    visited_count: usize,
    total_bytes: usize,
}

impl WalkState<'_> {
    fn walk_root(&mut self, relative: &Path) -> Result<(), Error> {
        let root_metadata = fs::symlink_metadata(self.root).map_err(|source| Error::Io {
            path: self.root.to_path_buf(),
            source,
        })?;
        if root_metadata.file_type().is_symlink() {
            return Err(Error::SymlinkRoot {
                path: PathBuf::from("."),
            });
        }
        let mut current = PathBuf::new();
        let components = relative.components().collect::<Vec<_>>();
        if components.is_empty() {
            let metadata = fs::symlink_metadata(self.root).map_err(|source| Error::Io {
                path: self.root.to_path_buf(),
                source,
            })?;
            if metadata.file_type().is_symlink() {
                return Err(Error::SymlinkRoot {
                    path: PathBuf::from("."),
                });
            }
            return self.visit(Path::new("."), 0);
        }

        for (index, component) in components.iter().enumerate() {
            if let Component::Normal(name) = component {
                current.push(name);
            }
            if self.is_excluded(&current) {
                return Ok(());
            }
            let path = self.root.join(&current);
            let metadata = fs::symlink_metadata(&path).map_err(|source| Error::Io {
                path: path.clone(),
                source,
            })?;
            if metadata.file_type().is_symlink() {
                return Err(Error::SymlinkRoot { path: current });
            }
            if index + 1 == components.len() {
                return self.visit(&current, 0);
            }
            if !metadata.is_dir() {
                return Ok(());
            }
        }
        Ok(())
    }

    fn visit(&mut self, relative: &Path, depth: usize) -> Result<(), Error> {
        if self.is_excluded(relative) || !self.visited.insert(relative.to_path_buf()) {
            return Ok(());
        }
        if depth > MAX_DEPTH {
            return Err(Error::LimitExceeded { limit: "depth" });
        }
        if self.visited_count > MAX_VISITED_ENTRIES {
            return Err(Error::LimitExceeded { limit: "visited entries" });
        }
        let absolute = self.root.join(relative);
        let metadata = fs::symlink_metadata(&absolute).map_err(|source| Error::Io {
            path: absolute.clone(),
            source,
        })?;
        if metadata.file_type().is_symlink() {
            return Ok(());
        }
        if metadata.is_file() {
            if relative.extension().is_some_and(|extension| extension == "rs") {
                return self.read_source(relative, &absolute);
            }
            return Ok(());
        }
        if !metadata.is_dir() {
            return Ok(());
        }
        let directory = fs::read_dir(&absolute).map_err(|source| Error::Io {
            path: absolute,
            source,
        })?;
        let mut children = Vec::new();
        for result in directory {
            let item = result.map_err(|source| Error::Io {
                path: relative.to_path_buf(),
                source,
            })?;
            self.visited_count += 1;
            if self.visited_count > MAX_VISITED_ENTRIES {
                return Err(Error::LimitExceeded { limit: "visited entries" });
            }
            children.push(item.file_name());
        }
        children.sort();
        for name in children {
            let child = relative.join(name);
            if !self.is_excluded(&child) {
                self.visit(&child, depth + 1)?;
            }
        }
        Ok(())
    }

    fn read_source(&mut self, relative: &Path, absolute: &Path) -> Result<(), Error> {
        let mut file = File::open(absolute).map_err(|source| Error::Io {
            path: absolute.to_path_buf(),
            source,
        })?;
        let remaining = MAX_TOTAL_BYTES.saturating_sub(self.total_bytes);
        let read_limit = MAX_SOURCE_BYTES.min(remaining).saturating_add(1);
        let mut bytes = Vec::new();
        file.by_ref()
            .take(read_limit as u64)
            .read_to_end(&mut bytes)
            .map_err(|source| Error::Io {
                path: absolute.to_path_buf(),
                source,
            })?;
        if bytes.len() > MAX_SOURCE_BYTES {
            return Err(Error::LimitExceeded { limit: "source bytes" });
        }
        if bytes.len() > remaining {
            return Err(Error::LimitExceeded { limit: "total source bytes" });
        }
        let source = String::from_utf8(bytes).map_err(|_| Error::InvalidUtf8 {
            path: relative.to_path_buf(),
        })?;
        self.total_bytes += source.len();
        let path = relative.to_str().ok_or_else(|| Error::InvalidRelativePath {
            path: relative.to_path_buf(),
        })?;
        self.entries.push(Entry {
            path: path.replace('\\', "/"),
            source,
        });
        Ok(())
    }

    fn is_excluded(&self, relative: &Path) -> bool {
        self.exclusions
            .iter()
            .any(|exclusion| relative == exclusion || relative.starts_with(exclusion))
    }
}

fn normalize_relative(path: &Path) -> Result<PathBuf, Error> {
    let mut normalized = PathBuf::new();
    let mut had_component = false;
    let mut depth = 0;
    for component in path.components() {
        match component {
            Component::CurDir => {}
            Component::Normal(value) => {
                normalized.push(value);
                had_component = true;
                depth += 1;
                if depth > MAX_DEPTH {
                    return Err(Error::LimitExceeded { limit: "depth" });
                }
            }
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(Error::InvalidRelativePath {
                    path: path.to_path_buf(),
                });
            }
        }
    }
    if !had_component && path != Path::new(".") {
        return Err(Error::InvalidRelativePath {
            path: path.to_path_buf(),
        });
    }
    Ok(normalized)
}

#[cfg(test)]
#[path = "inventory/tests.rs"]
mod tests;
