//! Content identities for local source roots and their forward dependencies.
//! Only the loaded rust-analyzer graph defines file ownership and dependency edges.
use std::collections::{BTreeMap, BTreeSet};
use blake3::{Hash, Hasher};
use ra_ap_base_db::{SourceDatabase, SourceRootId as Root, all_crates};
use whippy_evidence::Query;
use crate::{reuse::part, view::View};

pub struct Inputs {
    all: Hash,
    closed: BTreeMap<Root, Hash>,
}

impl Inputs {
    /// A missing file may appear after an edit. Include the complete path set,
    /// library text, and inputs to the workspace-wide macro prefilter in every key.
    pub fn collect(view: View<'_>, common: &mut Hasher) -> Self {
        let db = view.db;
        let mut files = view.vfs.iter().collect::<Vec<_>>();
        files.sort_unstable_by(|a, b| a.1.cmp(b.1));
        let mut local = BTreeMap::<Root, Hasher>::new();
        for (file, path) in files {
            let root = db.file_source_root(file).source_root_id(db);
            let library = db.source_root(root).source_root(db).is_library;
            let text = db.file_text(file).text(db);
            let path = path.to_string();
            part(common, path.as_bytes());
            if library || crate::reach::contributes(text) {
                common.update(&[1]);
                part(common, text.as_bytes());
            } else {
                common.update(&[0]);
            }
            if !library {
                let hash = local.entry(root).or_default();
                part(hash, path.as_bytes());
                part(hash, text.as_bytes());
            }
        }
        let local = local
            .into_iter()
            .map(|(id, hash)| (id, hash.finalize()))
            .collect::<BTreeMap<_, _>>();
        let all = combined(b"whole", local.values().copied());
        let mut edges = BTreeMap::<Root, BTreeSet<Root>>::new();
        // Targets in the same root can resolve the same module. Union their
        // edges even if only one target submitted questions for this mode.
        let owner = |krate: ra_ap_base_db::Crate| {
            db.file_source_root(krate.data(db).root_file_id)
                .source_root_id(db)
        };
        for &krate in all_crates(db).iter() {
            let root = owner(krate);
            let deps = krate
                .data(db)
                .dependencies
                .iter()
                .map(|dep| owner(dep.crate_id))
                .filter(|dep| root != *dep && local.contains_key(dep));
            if local.contains_key(&root) {
                edges.entry(root).or_default().extend(deps);
            } else if deps.count() != 0 {
                // A shared library may itself observe a local root.
                return Self {
                    all,
                    closed: BTreeMap::new(),
                };
            }
        }
        Self {
            all,
            closed: close(&local, &edges),
        }
    }

    pub fn key(&self, view: View<'_>, query: &Query) -> Hash {
        // Listed::resolve uses Impl::all_for_type, which can search other crates.
        if !query.targets.listed.is_empty() {
            return self.all;
        }
        let file = match view.file(&query.path) {
            Ok(file) => file,
            Err(_unavailable) => return self.all,
        };
        let root = view.db.file_source_root(file).source_root_id(view.db);
        self.closed.get(&root).copied().unwrap_or(self.all)
    }
}

/// No transient database IDs or graph traversal order enter the stored identity.
fn combined(domain: &[u8], parts: impl Iterator<Item = Hash>) -> Hash {
    let mut hashes = parts.collect::<Vec<_>>();
    hashes.sort_unstable_by(|a, b| a.as_bytes().cmp(b.as_bytes()));
    let mut hash = Hasher::new();
    part(&mut hash, domain);
    for input in hashes {
        hash.update(input.as_bytes());
    }
    hash.finalize()
}

/// Fold each dependency edge once. Cycles and incomplete ownership leave the
/// affected roots, including all their consumers, on the full snapshot key.
fn close(
    local: &BTreeMap<Root, Hash>,
    edges: &BTreeMap<Root, BTreeSet<Root>>,
) -> BTreeMap<Root, Hash> {
    let mut consumers = BTreeMap::<Root, Vec<Root>>::new();
    let mut ready = Vec::new();
    let mut pending = BTreeMap::new();
    for (&root, deps) in edges {
        if deps.is_empty() {
            ready.push(root);
        } else {
            pending.insert(root, deps.len());
            for &dep in deps {
                consumers.entry(dep).or_default().push(root);
            }
        }
    }
    let mut closed = BTreeMap::new();
    while let Some(root) = ready.pop() {
        let (Some(text), Some(deps)) = (local.get(&root), edges.get(&root)) else {
            continue;
        };
        let Some(keys) = deps
            .iter()
            .map(|dep| closed.get(dep).copied())
            .collect::<Option<Vec<_>>>()
        else {
            continue;
        };
        let mut hash = Hasher::new_keyed(text.as_bytes());
        hash.update(combined(b"dependencies", keys.into_iter()).as_bytes());
        closed.insert(root, hash.finalize());
        for consumer in consumers.get(&root).into_iter().flatten() {
            if let Some(count) = pending.get_mut(consumer) {
                *count = count.saturating_sub(1);
                if *count == 0 {
                    ready.push(*consumer);
                }
            }
        }
    }
    closed
}

#[cfg(test)]
#[path = "tests/inputs.rs"]
mod tests;
