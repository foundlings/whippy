pub mod settings;
use settings::Settings;
use std::{collections::HashMap, fs};
use std::{
    path::{Path, PathBuf},
    sync::Arc,
};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum Error {
    #[error("cannot read {path}: {source}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("invalid Clippy configuration {path}: {source}")]
    Parse {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },
}

#[derive(Default)]
pub struct Search {
    directory: Option<PathBuf>,
    overlay: HashMap<PathBuf, Option<String>>,
    known: HashMap<PathBuf, Arc<Settings>>,
}

impl Search {
    #[must_use]
    pub fn new(directory: Option<PathBuf>) -> Self {
        Self {
            directory,
            overlay: HashMap::new(),
            known: HashMap::new(),
        }
    }

    /// Replace changed files with their base contents. None means absent at the base.
    #[must_use]
    pub fn with_base(mut self, overlay: HashMap<PathBuf, Option<String>>) -> Self {
        self.overlay = overlay;
        self.known.clear();
        self
    }

    pub fn load(&mut self, package: &Path) -> Result<Arc<Settings>, Error> {
        let start = self.directory.as_deref().unwrap_or(package);
        let mut seen = Vec::new();
        let mut parents = start.ancestors();
        let settings = loop {
            let Some(dir) = parents.next() else {
                break Arc::new(Settings::default());
            };
            if let Some(cached) = self.known.get(dir) {
                break Arc::clone(cached);
            }
            seen.push(dir);
            if let Some(found) = in_directory(dir, &self.overlay)? {
                break Arc::new(found);
            }
        };
        for directory in seen {
            self.known
                .insert(directory.to_owned(), Arc::clone(&settings));
        }
        Ok(settings)
    }
}

fn in_directory(
    directory: &Path,
    overlay: &HashMap<PathBuf, Option<String>>,
) -> Result<Option<Settings>, Error> {
    for filename in [".clippy.toml", "clippy.toml"] {
        let path = directory.join(filename);
        if let Some(base) = overlay.get(&path) {
            let Some(text) = base else { continue };
            return toml::from_str(text)
                .map(Some)
                .map_err(|source| Error::Parse { path, source });
        }
        match fs::symlink_metadata(&path) {
            Err(source) if source.kind() == std::io::ErrorKind::NotFound => continue,
            Err(source) => return Err(Error::Read { path, source }),
            Ok(_) => {},
        }
        let text = fs::read_to_string(&path).map_err(|source| Error::Read {
            path: path.to_owned(),
            source,
        })?;
        return toml::from_str(&text)
            .map(Some)
            .map_err(|source| Error::Parse { path, source });
    }
    Ok(None)
}

#[cfg(test)]
#[path = "tests/search.rs"]
mod tests;
