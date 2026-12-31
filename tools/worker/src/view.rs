//! Read access to one loaded crate graph, enough to answer a query.
use std::{
    collections::BTreeSet,
    path::{Component, Path},
};
use ra_ap_base_db::SourceDatabase;
use ra_ap_hir::{Crate, Semantics};
use ra_ap_ide_db::RootDatabase;
use ra_ap_paths::AbsPath;
use ra_ap_syntax::{AstNode, TextSize};
use ra_ap_vfs::{FileExcluded, Vfs, VfsPath};
use whippy_evidence::{Gap, Location, Query, Response};
use crate::{
    listed::{Known, Listed},
    reach::Reach,
};

/// Configured paths resolved per crate and list, reused between queries.
#[derive(Default)]
pub struct Cache {
    lists: Vec<(Crate, BTreeSet<String>, Listed)>,
    nothing: Option<Listed>,
    known: Known,
    exported: std::cell::RefCell<crate::candidate::Exported>,
}

impl Cache {
    fn both(
        &mut self,
        sema: &Semantics<'_, RootDatabase>,
        file: ra_ap_vfs::FileId,
        paths: &BTreeSet<String>,
    ) -> (&Listed, &std::cell::RefCell<crate::candidate::Exported>) {
        let index = self.index(sema, file, paths);
        let listed = match index.and_then(|at| self.lists.get(at)) {
            Some((_, _, listed)) => listed,
            None => self.nothing.get_or_insert_with(Listed::nothing),
        };
        (listed, &self.exported)
    }

    fn index(
        &mut self,
        sema: &Semantics<'_, RootDatabase>,
        file: ra_ap_vfs::FileId,
        paths: &BTreeSet<String>,
    ) -> Option<usize> {
        if paths.is_empty() {
            return None;
        }
        let krate = sema
            .file_to_module_defs(file)
            .next()
            .map(|module| module.krate(sema.db))?;
        let known = self
            .lists
            .iter()
            .position(|(owner, list, _)| *owner == krate && list == paths);
        Some(known.unwrap_or_else(|| {
            let resolved = Listed::resolve(sema.db, krate, paths.iter(), &mut self.known);
            self.lists.push((krate, paths.clone(), resolved));
            self.lists.len().saturating_sub(1)
        }))
    }
}

#[derive(Clone, Copy)]
pub struct View<'a> {
    pub db: &'a RootDatabase,
    pub vfs: &'a Vfs,
    pub root: &'a AbsPath,
}

impl View<'_> {
    pub(crate) fn file(self, file: &Path) -> Result<ra_ap_vfs::FileId, Gap> {
        if file
            .components()
            .any(|part| !matches!(part, Component::Normal(_)))
        {
            return Err(Gap::OutsideWorkspace);
        }
        let Some(relative) = file.to_str() else {
            return Err(Gap::InvalidRequest);
        };
        let path = VfsPath::from(self.root.join(relative));
        let file = match self.vfs.file_id(&path) {
            Some((file, FileExcluded::No)) => file,
            Some((_, FileExcluded::Yes)) => return Err(Gap::Excluded),
            None => return Err(Gap::Missing),
        };
        Ok(file)
    }

    pub fn source(
        self,
        sema: &Semantics<'_, RootDatabase>,
        file: &Path,
        digest: blake3::Hash,
    ) -> Result<(ra_ap_vfs::FileId, ra_ap_syntax::SourceFile), Gap> {
        let file = self.file(file)?;
        crate::trace::step(crate::trace::Step::ModuleLookup, || {
            let mut modules = sema.file_to_module_defs(file);
            let Some(module) = modules.next() else {
                return Err(Gap::Detached);
            };
            if modules.next().is_some() {
                return Err(Gap::Ambiguous);
            }
            if !module.krate(self.db).origin(self.db).is_local() {
                return Err(Gap::OutsideWorkspace);
            }
            Ok(())
        })?;
        let editioned = crate::trace::step(crate::trace::Step::EditionSelection, || {
            sema.attach_first_edition_opt(file)
        })
        .ok_or(Gap::Detached)?;
        crate::trace::step(crate::trace::Step::ParseValidation, || {
            validate(&editioned.parse(self.db), digest)
        })?;
        Ok((file, sema.parse(editioned)))
    }

    /// The path, line and column of an offset in any loaded file.
    fn location(self, file: ra_ap_vfs::FileId, offset: TextSize) -> Option<Location> {
        let text = self.db.file_text(file).text(self.db);
        let before = text.get(..usize::from(offset))?;
        let path = self.vfs.file_path(file).as_path()?.to_path_buf();
        let path = path.strip_prefix(self.root).map_or_else(
            || std::path::PathBuf::from(path.as_str()),
            |inside| inside.as_str().into(),
        );
        Some(Location {
            path,
            line: before.matches('\n').count().saturating_add(1),
            column: before
                .rsplit('\n')
                .next()
                .map_or(0, |line| line.chars().count())
                .saturating_add(1),
        })
    }

    pub fn respond(self, query: &Query, reach: &Reach, cache: &mut Cache) -> Response {
        ra_ap_hir::attach_db(self.db, || {
            let sema = Semantics::new(self.db);
            let found = crate::trace::step(crate::trace::Step::Source, || {
                self.source(&sema, &query.path, query.digest)
            });
            let (file, source) = match found {
                Ok(found) => found,
                Err(gap) => return Response::Unavailable { gap },
            };
            let place = |file, offset| self.location(file, offset);
            let (listed, exported) = crate::trace::step(crate::trace::Step::Paths, || {
                let empty = BTreeSet::new();
                let needs_paths = query.asks.iter().any(|ask| {
                    matches!(
                        ask.want,
                        whippy_evidence::Want::Listed
                            | whippy_evidence::Want::Expansion
                            | whippy_evidence::Want::Type
                    )
                });
                cache.both(
                    &sema,
                    file,
                    if needs_paths {
                        &query.targets.listed
                    } else {
                        &empty
                    },
                )
            });
            let context = crate::expansion::Context {
                file,
                reach,
                literal_macros: &query.targets.literal_macros,
                unwraps: query.targets.unwraps,
                templates: crate::template::Selection {
                    casts: query.targets.template_casts,
                    fields: query.targets.template_fields,
                    arithmetic: query.targets.template_arithmetic,
                },
                listed,
                exported,
                place: &place,
            };
            Response::Facts {
                facts: query
                    .asks
                    .iter()
                    .map(|ask| crate::answer::answer(&sema, &context, &source, *ask))
                    .collect(),
            }
        })
    }
}

pub fn validate(
    parsed: &ra_ap_syntax::Parse<ra_ap_syntax::SourceFile>,
    digest: blake3::Hash,
) -> Result<(), Gap> {
    let text = parsed.tree().syntax().text().to_string();
    if blake3::hash(text.as_bytes()) != digest {
        return Err(Gap::Changed);
    }
    if !parsed.errors().is_empty() {
        return Err(Gap::Syntax);
    }
    Ok(())
}
