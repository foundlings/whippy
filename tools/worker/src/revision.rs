//! Keep old FileIds only after comparing all loaded paths and source-root edges.
use std::collections::{BTreeMap, BTreeSet};
use ra_ap_base_db::{SourceDatabase, SourceRootId};
use ra_ap_ide_db::{ChangeWithProcMacros, RootDatabase};
use ra_ap_vfs::{FileExcluded, FileId, LineEndings, Vfs};
use crate::view::View;

pub enum State {
    Cold,
    ProjectChanged,
    FilesChanged,
    Reused { edits: usize },
}

impl State {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Cold => "cold",
            Self::ProjectChanged => "project_changed",
            Self::FilesChanged => "files_changed",
            Self::Reused { .. } => "reused",
        }
    }

    pub fn edits(&self) -> usize {
        match self {
            Self::Reused { edits } => *edits,
            Self::Cold | Self::ProjectChanged | Self::FilesChanged => 0,
        }
    }
}

pub struct Edits(Vec<(FileId, String)>);

impl Edits {
    /// Compare text directly, including dependencies outside the selected units.
    /// IDs are local to the database that allocated them.
    pub fn between(old: View<'_>, fresh: View<'_>) -> Option<Self> {
        let mut edits = Vec::new();
        let mut roots = BTreeMap::<SourceRootId, SourceRootId>::new();
        let mut seen = BTreeSet::new();
        if old.vfs.iter().count() != fresh.vfs.iter().count() {
            return None;
        }
        for (new_id, path) in fresh.vfs.iter() {
            let (id, FileExcluded::No) = old.vfs.file_id(path)? else {
                return None;
            };
            let a = old.db.file_source_root(id).source_root_id(old.db);
            let b = fresh.db.file_source_root(new_id).source_root_id(fresh.db);
            match roots.get(&a) {
                Some(previous) if *previous != b => return None,
                Some(_) => {},
                None => {
                    if !seen.insert(b)
                        || old.db.source_root(a).source_root(old.db).is_library
                            != fresh.db.source_root(b).source_root(fresh.db).is_library
                    {
                        return None;
                    }
                    roots.insert(a, b);
                },
            }
            let endings = fresh.vfs.line_endings(new_id)?;
            if old.vfs.line_endings(id)? != endings {
                return None;
            }
            let text = fresh.db.file_text(new_id).text(fresh.db);
            let previous = old.db.file_text(id).text(old.db);
            if previous != text {
                // Retained inference can keep an old projected output in callers
                // whose bodies did not change. Use the fresh database on alias edits.
                if aliases(previous) != aliases(text) {
                    return None;
                }
                // The loader normalizes CRLF. Preserve its exact VFS identity by
                // taking the new snapshot if normalized text cannot reconstruct it.
                if endings != LineEndings::Unix {
                    return None;
                }
                edits.push((id, text.to_string()));
            }
        }
        Some(Self(edits))
    }

    pub fn apply(self, db: &mut RootDatabase, vfs: &mut Vfs) -> State {
        let edits = self.0.len();
        if edits > 0 {
            let mut change = ChangeWithProcMacros::default();
            for (id, text) in self.0 {
                vfs.set_file_contents(vfs.file_path(id).to_owned(), Some(text.as_bytes().to_vec()));
                change.change_file(id, Some(text));
            }
            drop(vfs.take_changes());
            db.apply_change(change);
        }
        State::Reused { edits }
    }
}

fn aliases(source: &str) -> Vec<String> {
    use ra_ap_syntax::{AstNode, Edition, SourceFile, ast};
    if !source.contains("type") {
        return Vec::new();
    }
    SourceFile::parse(source, Edition::CURRENT)
        .tree()
        .syntax()
        .descendants()
        .filter_map(ast::TypeAlias::cast)
        .map(|alias| alias.syntax().text().to_string())
        .collect()
}
