use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
    rc::Rc,
};
use crate::{
    resolution::Resolution,
    inputs, DiscoveryError,
    store::{self, StoreError},
};

use cargo_metadata::Metadata;
use rayon::prelude::*;
use whippy_evidence::WorkspaceFeatures;

struct Entry<T> {
    graph: Rc<T>,
    dirs: BTreeSet<PathBuf>,
    digest: blake3::Hash,
    features: WorkspaceFeatures,
}

#[derive(Default)]
pub struct Cache(Option<Entry<Resolution>>);

fn syntax_digest(
    graph: &Resolution,
    dirs: &BTreeSet<PathBuf>,
) -> Result<blake3::Hash, DiscoveryError> {
    inputs::digest(
        &graph.root,
        graph.manifest_paths.par_iter().map(PathBuf::as_path),
        dirs,
    )
}

fn toolchain(root: &Path) -> Result<String, DiscoveryError> {
    store::toolchain(root).map_err(DiscoveryError::Launch)
}

fn canonical(directory: &Path) -> Result<PathBuf, DiscoveryError> {
    directory
        .canonicalize()
        .map_err(|source| DiscoveryError::Input {
            path: directory.to_owned(),
            source,
        })
}

impl Cache {
    pub fn syntax(&mut self, directory: &Path) -> Result<Rc<Resolution>, DiscoveryError> {
        self.syntax_with_features(directory, WorkspaceFeatures::Default)
    }

    pub fn syntax_with_features(
        &mut self,
        directory: &Path,
        features: WorkspaceFeatures,
    ) -> Result<Rc<Resolution>, DiscoveryError> {
        let path = canonical(directory)?;
        if let Some(entry) = &self.0
            && entry.graph.root == path
            && entry.features == features
            && entry.digest == syntax_digest(&entry.graph, &entry.dirs)?
        {
            return Ok(Rc::clone(&entry.graph));
        }
        self.0 = None;
        let graph = Rc::new(Resolution::syntax_with_features(&path, features)?);
        if graph.root == path
            && let Some(dirs) = inputs::watches(&path)?
        {
            self.0 = Some(Entry {
                digest: syntax_digest(&graph, &dirs)?,
                graph: Rc::clone(&graph),
                dirs,
                features,
            });
        }
        Ok(graph)
    }
}

#[cfg(test)]
#[path = "tests/cache.rs"]
mod tests;

#[derive(Default)]
pub struct GraphCache {
    held: Option<Entry<Metadata>>,
    directory: Option<PathBuf>,
    unstored: Option<StoreError>,
}

fn resolved_digest(
    graph: &Metadata,
    dirs: &BTreeSet<PathBuf>,
) -> Result<blake3::Hash, DiscoveryError> {
    inputs::digest(
        graph.workspace_root.as_std_path(),
        graph
            .packages
            .par_iter()
            .map(|p| p.manifest_path.as_std_path()),
        dirs,
    )
}

impl GraphCache {
    /// Inputs of the most recent successful resolution when all inputs can be watched.
    #[must_use]
    pub fn fingerprint(&self) -> Option<blake3::Hash> {
        self.held.as_ref().map(|entry| entry.digest)
    }

    /// A cache that also keeps the graph in `directory` for later processes.
    #[must_use]
    pub fn stored_in(directory: PathBuf) -> Self {
        Self {
            directory: Some(directory),
            ..Self::default()
        }
    }

    /// Why the last graph was not kept on disk, once.
    pub fn take_unstored(&mut self) -> Option<StoreError> {
        self.unstored.take()
    }

    /// The stored entry of this workspace, if it still describes it.
    fn stored(
        &self,
        root: &Path,
        features: WorkspaceFeatures,
    ) -> Result<Option<Entry<Metadata>>, DiscoveryError> {
        let Some(directory) = &self.directory else {
            return Ok(None);
        };
        let found = match store::read(directory, root, features) {
            store::Stored::Found(found) => found,
            store::Stored::Absent | store::Stored::Damaged => return Ok(None),
        };
        if found.graph.workspace_root.as_std_path() != root || found.toolchain != toolchain(root)? {
            return Ok(None);
        }
        let digest = resolved_digest(&found.graph, &found.dirs)?;
        if found.inputs != digest.to_hex().as_str() {
            return Ok(None);
        }
        Ok(Some(Entry {
            digest,
            graph: Rc::new(found.graph),
            dirs: found.dirs,
            features,
        }))
    }

    /// A session has fixed process environment and host toolchain. Only the
    /// Cargo graph survives a request. The worker always reloads source files.
    pub fn resolve(&mut self, directory: &Path) -> Result<Rc<Metadata>, DiscoveryError> {
        self.resolve_with_features(directory, WorkspaceFeatures::Default)
    }

    pub fn resolve_with_features(
        &mut self,
        directory: &Path,
        features: WorkspaceFeatures,
    ) -> Result<Rc<Metadata>, DiscoveryError> {
        let path = canonical(directory)?;
        let directory = path.as_path();
        if let Some(entry) = &self.held
            && entry.graph.workspace_root.as_std_path() == directory
            && entry.features == features
            && entry.digest == resolved_digest(&entry.graph, &entry.dirs)?
        {
            return Ok(Rc::clone(&entry.graph));
        }
        self.held = self.stored(directory, features)?;
        if let Some(entry) = &self.held {
            return Ok(Rc::clone(&entry.graph));
        }
        let graph = Rc::new(crate::metadata(directory, crate::Mode::Resolved, features)?);
        if graph.workspace_root.as_std_path() == directory
            && let Some(dirs) = inputs::watches(directory)?
        {
            let digest = resolved_digest(&graph, &dirs)?;
            if let Some(store) = &self.directory {
                let entry = store::Entry {
                    toolchain: toolchain(directory)?,
                    inputs: digest.to_hex().to_string(),
                    dirs: dirs.clone(),
                    graph: graph.as_ref(),
                };
                self.unstored = store::write(store, directory, features, &entry).err();
            }
            self.held = Some(Entry {
                digest,
                graph: Rc::clone(&graph),
                dirs,
                features,
            });
        }
        Ok(graph)
    }
}
