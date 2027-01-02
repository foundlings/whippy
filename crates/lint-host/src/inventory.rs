use std::collections::BTreeSet;
use std::{fs::File, ffi::OsStr, os::unix::ffi::OsStrExt};
use rustix::fs::{AtFlags, Dir, FileType, Mode, OFlags, open, openat, statat};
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
pub fn collect(
    root: &Path,
    roots: &[PathBuf],
    exclusions: &[PathBuf],
) -> Result<Vec<Entry>, Error> {
    if roots.len() > MAX_VISITED_ENTRIES || exclusions.len() > MAX_VISITED_ENTRIES {
        return Err(Error::LimitExceeded {
            limit: "configured paths",
        });
    }
    let roots = roots
        .iter()
        .map(|path| normalize_relative(path))
        .collect::<Result<BTreeSet<_>, _>>()?;
    let exclusions = exclusions
        .iter()
        .map(|path| normalize_relative(path))
        .collect::<Result<BTreeSet<_>, _>>()?;
    let directory = File::from(
        open(
            root,
            OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::DIRECTORY,
            Mode::empty(),
        )
        .map_err(errno_at(root))?,
    );
    let mut state = WalkState {
        exclusions: &exclusions,
        visited: BTreeSet::new(),
        entries: Vec::new(),
        visited_count: 0,
        total_bytes: 0,
    };

    for source_root in roots {
        state.walk_root(&directory, &source_root)?;
    }

    state
        .entries
        .sort_by(|left, right| left.path.cmp(&right.path));
    Ok(state.entries)
}

struct WalkState<'a> {
    exclusions: &'a BTreeSet<PathBuf>,
    visited: BTreeSet<PathBuf>,
    entries: Vec<Entry>,
    visited_count: usize,
    total_bytes: usize,
}

impl WalkState<'_> {
    fn walk_root(&mut self, root: &File, relative: &Path) -> Result<(), Error> {
        let mut parent = root.try_clone().map_err(io_at(relative))?;
        let mut current = PathBuf::new();
        for name in relative.iter() {
            current.push(name);
            if self.is_excluded(&current) {
                return Ok(());
            }
            if kind(&parent, name, &current)? == FileType::Symlink {
                return Err(Error::SymlinkRoot { path: current });
            }
            parent = open_child(&parent, name, &current, OFlags::DIRECTORY)?;
        }
        self.visit(&parent, relative, relative.components().count())
    }

    fn visit(&mut self, directory: &File, relative: &Path, depth: usize) -> Result<(), Error> {
        if depth > MAX_DEPTH {
            return Err(Error::LimitExceeded { limit: "depth" });
        }
        if self.is_excluded(relative) || !self.visited.insert(relative.to_owned()) {
            return Ok(());
        }
        let children = Dir::read_from(directory).map_err(errno_at(relative))?;
        for child in children {
            let child = child.map_err(errno_at(relative))?;
            let name = OsStr::from_bytes(child.file_name().to_bytes());
            if name == "." || name == ".." {
                continue;
            }
            self.visited_count = self.visited_count.saturating_add(1);
            if self.visited_count > MAX_VISITED_ENTRIES {
                return Err(Error::LimitExceeded {
                    limit: "visited entries",
                });
            }
            let path = relative.join(name);
            if self.is_excluded(&path) {
                continue;
            }
            let ty = kind(directory, name, &path)?;
            if ty == FileType::Directory {
                let dir = open_child(directory, name, &path, OFlags::DIRECTORY)?;
                self.visit(&dir, &path, depth.saturating_add(1))?;
            } else if ty == FileType::RegularFile && path.extension().is_some_and(|ext| ext == "rs")
            {
                let file = open_child(directory, name, &path, OFlags::NONBLOCK)?;
                if !file.metadata().map_err(io_at(&path))?.is_file() {
                    return Err(Error::InvalidRelativePath { path });
                }
                self.read_source(&path, file)?;
            }
        }
        Ok(())
    }

    fn read_source(&mut self, relative: &Path, mut file: File) -> Result<(), Error> {
        let path = relative
            .to_str()
            .ok_or_else(|| Error::InvalidRelativePath {
                path: relative.to_owned(),
            })?;
        let remaining = MAX_TOTAL_BYTES.saturating_sub(self.total_bytes);
        let read_limit = MAX_SOURCE_BYTES.min(remaining).saturating_add(1);
        let mut bytes = Vec::new();
        file.by_ref()
            .take(
                u64::try_from(read_limit).map_err(|_cause| Error::LimitExceeded {
                    limit: "source bytes",
                })?,
            )
            .read_to_end(&mut bytes)
            .map_err(|source| Error::Io {
                path: relative.to_path_buf(),
                source,
            })?;
        if bytes.len() > MAX_SOURCE_BYTES {
            return Err(Error::LimitExceeded {
                limit: "source bytes",
            });
        }
        if bytes.len() > remaining {
            return Err(Error::LimitExceeded {
                limit: "total source bytes",
            });
        }
        let source = String::from_utf8(bytes).map_err(|_cause| Error::InvalidUtf8 {
            path: relative.to_path_buf(),
        })?;
        self.total_bytes = self.total_bytes.saturating_add(source.len());
        self.entries.push(Entry {
            path: path.to_owned(),
            source,
        });
        Ok(())
    }

    fn is_excluded(&self, relative: &Path) -> bool {
        relative
            .ancestors()
            .any(|prefix| self.exclusions.contains(prefix))
    }
}

fn io_at(path: &Path) -> impl FnOnce(io::Error) -> Error + '_ {
    |source| Error::Io {
        path: path.to_owned(),
        source,
    }
}

pub(super) fn errno_at(path: &Path) -> impl FnOnce(rustix::io::Errno) -> Error + '_ {
    |source| io_at(path)(source.into())
}

pub(super) fn kind(parent: &File, name: &OsStr, path: &Path) -> Result<FileType, Error> {
    let stat = statat(parent, name, AtFlags::SYMLINK_NOFOLLOW).map_err(errno_at(path))?;
    Ok(FileType::from_raw_mode(stat.st_mode))
}

// Resolve one component relative to a held directory. A concurrent symlink
// replacement cannot redirect the subsequent open outside the approved tree.
pub(super) fn open_child(
    parent: &File,
    name: &OsStr,
    path: &Path,
    flags: OFlags,
) -> Result<File, Error> {
    openat(
        parent,
        name,
        flags | OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW,
        Mode::empty(),
    )
    .map(File::from)
    .map_err(errno_at(path))
}

pub(super) fn normalize_relative(path: &Path) -> Result<PathBuf, Error> {
    let mut normalized = PathBuf::new();
    let mut had_component = false;
    let mut depth = 0usize;
    for component in path.components() {
        match component {
            Component::CurDir => {},
            Component::Normal(value) => {
                normalized.push(value);
                had_component = true;
                depth = depth.saturating_add(1);
                if depth > MAX_DEPTH {
                    return Err(Error::LimitExceeded { limit: "depth" });
                }
            },
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => {
                return Err(Error::InvalidRelativePath {
                    path: path.to_path_buf(),
                });
            },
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
