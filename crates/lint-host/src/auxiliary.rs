use std::collections::{BTreeMap, BTreeSet};
use std::fs::File;
use std::io::{self, Read};
use std::ffi::OsStr;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use rustix::fs::{Dir, FileType, Mode, OFlags, open};
use serde::Serialize;
use thiserror::Error;

use crate::inventory;

const MAX_DECLARATIONS: usize = 100_000;
const MAX_DIRECTORY_ENTRIES: usize = 100_000;
const MAX_FILE_BYTES: usize = 4 * 1024 * 1024;
const MAX_TOTAL_BYTES: usize = 64 * 1024 * 1024;
const MAX_DEPTH: usize = 64;

#[derive(Debug, Serialize, PartialEq, Eq)]
pub struct Table {
    pub files: BTreeMap<String, String>,
    pub directories: BTreeMap<String, Vec<String>>,
}

#[derive(Debug, Error)]
pub enum Error {
    #[error("invalid relative auxiliary path: {path}")]
    InvalidRelativePath { path: PathBuf },
    #[error("auxiliary path contains a symlink: {path}")]
    SymlinkPath { path: PathBuf },
    #[error("auxiliary path has the wrong file type: {path}")]
    WrongType { path: PathBuf },
    #[error("auxiliary path is not UTF-8: {path}")]
    InvalidUtf8 { path: PathBuf },
    #[error("auxiliary declarations repeat path: {path}")]
    DuplicateDeclaration { path: PathBuf },
    #[error("auxiliary input IO failed at {path}: {source}")]
    Io {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("auxiliary input exceeded its {limit} limit")]
    LimitExceeded { limit: &'static str },
}

/// Read bounded UTF-8 files and direct directory memberships under a held root.
pub fn read(root: &Path, files: &[PathBuf], directories: &[PathBuf]) -> Result<Table, Error> {
    if files.is_empty() && directories.is_empty() {
        return Err(Error::LimitExceeded {
            limit: "minimum declaration count",
        });
    }
    if files.len().saturating_add(directories.len()) > MAX_DECLARATIONS {
        return Err(Error::LimitExceeded {
            limit: "configured paths",
        });
    }
    let root_file = File::from(
        open(
            root,
            OFlags::RDONLY | OFlags::CLOEXEC | OFlags::NOFOLLOW | OFlags::DIRECTORY,
            Mode::empty(),
        )
        .map_err(inventory::errno_at(root))
        .map_err(map_inventory_error)?,
    );
    let mut declared = BTreeSet::new();
    let mut file_table = BTreeMap::new();
    let mut directory_table = BTreeMap::new();
    let mut total_bytes = 0usize;

    for path in files {
        let relative = normalize(path)?;
        if !declared.insert(relative.clone()) {
            return Err(Error::DuplicateDeclaration { path: path.clone() });
        }
        let (file, normalized) = open_declared(&root_file, &relative)?;
        if !file.metadata().map_err(io_at(path))?.is_file() {
            return Err(Error::WrongType { path: path.clone() });
        }
        let remaining = MAX_TOTAL_BYTES.saturating_sub(total_bytes);
        let read_limit = MAX_FILE_BYTES.min(remaining).saturating_add(1);
        let mut bytes = Vec::new();
        file.take(
            u64::try_from(read_limit).map_err(|_cause| Error::LimitExceeded {
                limit: "file bytes",
            })?,
        )
        .read_to_end(&mut bytes)
        .map_err(io_at(path))?;
        if bytes.len() > MAX_FILE_BYTES {
            return Err(Error::LimitExceeded {
                limit: "file bytes",
            });
        }
        if bytes.len() > remaining {
            return Err(Error::LimitExceeded {
                limit: "total file bytes",
            });
        }
        let source =
            String::from_utf8(bytes).map_err(|_cause| Error::InvalidUtf8 { path: path.clone() })?;
        total_bytes = total_bytes.saturating_add(source.len());
        file_table.insert(path_string(&normalized)?, source);
    }

    let mut visited_entries = 0usize;
    for path in directories {
        let relative = normalize(path)?;
        if !declared.insert(relative.clone()) {
            return Err(Error::DuplicateDeclaration { path: path.clone() });
        }
        let (directory, normalized) = open_declared(&root_file, &relative)?;
        if !directory.metadata().map_err(io_at(path))?.is_dir() {
            return Err(Error::WrongType { path: path.clone() });
        }
        let mut names = Vec::new();
        for entry in Dir::read_from(&directory)
            .map_err(inventory::errno_at(path))
            .map_err(map_inventory_error)?
        {
            let entry = entry
                .map_err(inventory::errno_at(path))
                .map_err(map_inventory_error)?;
            let name = OsStr::from_bytes(entry.file_name().to_bytes());
            if name.as_bytes() == b"." || name.as_bytes() == b".." {
                continue;
            }
            visited_entries = visited_entries.saturating_add(1);
            if visited_entries > MAX_DIRECTORY_ENTRIES {
                return Err(Error::LimitExceeded {
                    limit: "directory entries",
                });
            }
            names.push(
                name.to_str()
                    .ok_or_else(|| Error::InvalidUtf8 {
                        path: path.join(name),
                    })?
                    .to_owned(),
            );
        }
        names.sort();
        directory_table.insert(path_string(&normalized)?, names);
    }

    Ok(Table {
        files: file_table,
        directories: directory_table,
    })
}

fn normalize(path: &Path) -> Result<PathBuf, Error> {
    if path.as_os_str().is_empty() {
        return Err(Error::InvalidRelativePath {
            path: path.to_owned(),
        });
    }
    inventory::normalize_relative(path).map_err(|_cause| Error::InvalidRelativePath {
        path: path.to_owned(),
    })
}

fn open_declared(root: &File, relative: &Path) -> Result<(File, PathBuf), Error> {
    let mut parent = root.try_clone().map_err(io_at(relative))?;
    let components = relative.components().collect::<Vec<_>>();
    if components.len() > MAX_DEPTH {
        return Err(Error::LimitExceeded { limit: "depth" });
    }
    let mut current = PathBuf::new();
    let last = components
        .len()
        .checked_sub(1)
        .ok_or_else(|| Error::InvalidRelativePath {
            path: relative.to_owned(),
        })?;
    for (index, component) in components.iter().enumerate() {
        let name = component.as_os_str();
        current.push(name);
        let kind = inventory::kind(&parent, name, &current).map_err(map_inventory_error)?;
        if kind == FileType::Symlink {
            return Err(Error::SymlinkPath { path: current });
        }
        if !matches!(kind, FileType::RegularFile | FileType::Directory) {
            return Err(Error::WrongType { path: current });
        }
        let flags = if index == last {
            OFlags::NONBLOCK
        } else {
            OFlags::DIRECTORY
        };
        let opened =
            inventory::open_child(&parent, name, &current, flags).map_err(map_inventory_error)?;
        if index == last {
            return Ok((opened, current));
        }
        parent = opened;
    }
    Err(Error::InvalidRelativePath {
        path: relative.to_owned(),
    })
}

fn path_string(path: &Path) -> Result<String, Error> {
    path.to_str()
        .map(str::to_owned)
        .ok_or_else(|| Error::InvalidUtf8 {
            path: path.to_owned(),
        })
}

fn io_at(path: &Path) -> impl FnOnce(io::Error) -> Error + '_ {
    |source| Error::Io {
        path: path.to_owned(),
        source,
    }
}

fn map_inventory_error(error: inventory::Error) -> Error {
    match error {
        inventory::Error::Io { path, source } => Error::Io { path, source },
        inventory::Error::InvalidRelativePath { path } => Error::InvalidRelativePath { path },
        inventory::Error::SymlinkRoot { path } => Error::SymlinkPath { path },
        inventory::Error::InvalidUtf8 { path } => Error::InvalidUtf8 { path },
        inventory::Error::LimitExceeded { limit } => Error::LimitExceeded { limit },
    }
}

#[cfg(test)]
#[path = "auxiliary/tests.rs"]
mod tests;
