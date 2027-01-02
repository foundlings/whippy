mod declarations;
mod resolve;

use std::{
    path::{Path, PathBuf},
    rc::Rc,
};
use declarations::{Body, Declaration, File};
use resolve::Scope;

use ra_ap_cfg::CfgOptions;
use ra_ap_syntax::TextRange;
use thiserror::Error;
use whippy_attributes::{AttributeError, Selection};
use whippy_source::{Input, SourceError, SyntaxKey, cache::FactCache};

pub struct Root<'a, T> {
    pub source: Input<'a>,
    pub options: &'a CfgOptions,
    pub target: &'a T,
}

#[derive(Debug)]
pub struct Visit<'a, T, F = ()> {
    pub target: &'a T,
    pub path: PathBuf,
    pub logical: Vec<ModuleName>,
    pub result: Result<Occurrence<F>, ModuleError>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ModuleName(pub String);

#[derive(Debug, Error)]
pub enum ModuleError {
    #[error(transparent)]
    Source(#[from] SourceError),
    #[error(transparent)]
    Attribute(#[from] AttributeError),
    #[error("invalid path attribute at {range:?}")]
    InvalidPath { range: TextRange },
    #[error("cannot inspect {path}: {source}")]
    Inspect {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
    #[error("both {file} and {directory_module} supply this module")]
    Ambiguous {
        file: PathBuf,
        directory_module: PathBuf,
    },
    #[error("module cycle through {ancestor}")]
    Cycle { ancestor: PathBuf },
}

pub trait Extract: Send + Sync + Sized {
    fn extract(parsed: &whippy_source::Parsed<'_>) -> Self;

    #[must_use]
    fn extract_snapshot(parsed: &whippy_source::Parsed<'_>) -> Self {
        Self::extract(parsed)
    }
}
impl Extract for () {
    fn extract(_: &whippy_source::Parsed<'_>) -> Self {}
}
#[derive(Debug, Clone, Copy)]
pub struct VisitId(usize);
impl VisitId {
    #[must_use]
    pub fn index(self) -> usize {
        self.0
    }
}
#[derive(Debug, Clone, Copy)]
pub enum Origin {
    Root,
    External {
        parent: VisitId,
        range: TextRange,
        path: ExternalPath,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Activation {
    Active,
    DisabledByInnerCfg,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExternalPath {
    Conventional,
    Override,
}
#[derive(Debug)]
pub struct Occurrence<F> {
    pub physical: Rc<Path>,
    pub key: SyntaxKey,
    pub origin: Origin,
    pub activation: Activation,
    pub facts: std::sync::Arc<F>,
}

struct Ancestor {
    path: Rc<Path>,
    parent: Option<Rc<Self>>,
}

struct Pending<'r, 'a, T> {
    root: &'r Root<'a, T>,
    origin: Origin,
    logical: Vec<ModuleName>,
    path: PathBuf,
    scope: Scope,
    parent: Option<Rc<Ancestor>>,
}

fn descend(path: &Path, parent: Option<Rc<Ancestor>>) -> Result<Rc<Ancestor>, ModuleError> {
    let path = path.canonicalize().map_err(|source| ModuleError::Inspect {
        path: path.to_owned(),
        source,
    })?;
    let mut cursor = parent.as_deref();
    while let Some(ancestor) = cursor {
        if ancestor.path.as_ref() == path {
            return Err(ModuleError::Cycle { ancestor: path });
        }
        cursor = ancestor.parent.as_deref();
    }
    Ok(Rc::new(Ancestor {
        path: path.into(),
        parent,
    }))
}

struct Batch<'r, 'a, T, F> {
    next: Vec<Pending<'r, 'a, T>>,
    visits: Vec<Visit<'a, T, F>>,
}

impl<'r, 'a, T, F> Batch<'r, 'a, T, F> {
    fn children(
        &mut self,
        owner: &Pending<'r, 'a, T>,
        parent: &Rc<Ancestor>,
        id: VisitId,
        scope: &Scope,
        logical: &[ModuleName],
        modules: &[Declaration],
    ) {
        for module in modules {
            let mut names = logical.to_vec();
            names.push(module.name.clone());
            let result = (|| -> Result<(), ModuleError> {
                let Selection::Active(paths) = module.attrs.select(owner.root.options)? else {
                    return Ok(());
                };
                match &module.body {
                    Body::Inline(items) => {
                        let child = scope.inline(&module.name, &paths)?;
                        self.children(owner, parent, id, &child, &names, items);
                    },
                    Body::External => {
                        let (path, scope) = scope.external(&module.name, &paths)?;
                        self.next.push(Pending {
                            root: owner.root,
                            origin: Origin::External {
                                parent: id,
                                range: module.range,
                                path: if paths.is_empty() {
                                    ExternalPath::Conventional
                                } else {
                                    ExternalPath::Override
                                },
                            },
                            logical: std::mem::take(&mut names),
                            path,
                            scope,
                            parent: Some(Rc::clone(parent)),
                        });
                    },
                }
                Ok(())
            })();
            if let Err(error) = result {
                self.visits.push(Visit {
                    target: owner.root.target,
                    path: owner.path.clone(),
                    logical: names,
                    result: Err(error),
                });
            }
        }
    }

    fn expand(
        &mut self,
        owner: Pending<'r, 'a, T>,
        file: Result<std::sync::Arc<File<F>>, SourceError>,
    ) {
        let selected = (|| {
            let file = file?;
            let parent = descend(&owner.path, owner.parent.clone())?;
            let activation = match file.attrs.select(owner.root.options)? {
                Selection::Active(_) => Activation::Active,
                Selection::Inactive => Activation::DisabledByInnerCfg,
            };
            Ok(Some((file, parent, activation)))
        })();
        let Some(result) = selected.transpose() else {
            return;
        };
        let id = VisitId(self.visits.len());
        match result {
            Ok((file, parent, activation)) => {
                if activation == Activation::Active {
                    self.children(
                        &owner,
                        &parent,
                        id,
                        &owner.scope,
                        &owner.logical,
                        &file.modules,
                    );
                }
                // Only edge errors can have been appended since reserving this index.
                self.visits.insert(
                    id.index(),
                    Visit {
                        target: owner.root.target,
                        path: owner.path,
                        logical: owner.logical,
                        result: Ok(Occurrence {
                            physical: Rc::clone(&parent.path),
                            key: file.key,
                            origin: owner.origin,
                            activation,
                            facts: std::sync::Arc::clone(&file.facts),
                        }),
                    },
                );
            },
            Err(error) => self.visits.push(Visit {
                target: owner.root.target,
                path: owner.path,
                logical: owner.logical,
                result: Err(error),
            }),
        }
    }
}

#[must_use]
pub fn walk<'a, T>(roots: &[Root<'a, T>]) -> Vec<Visit<'a, T>> {
    walk_with::<_, ()>(roots)
}

#[must_use]
pub fn walk_with<'a, T, F: Extract>(roots: &[Root<'a, T>]) -> Vec<Visit<'a, T, F>> {
    traverse(roots, &FactCache::new(declarations::extract::<F>))
}

fn traverse<'a, T, F: Extract>(
    roots: &[Root<'a, T>],
    cache: &FactCache<File<F>>,
) -> Vec<Visit<'a, T, F>> {
    let mut batch = Batch {
        next: roots
            .iter()
            .map(|root| Pending {
                root,
                logical: Vec::new(),
                path: root.source.path.to_owned(),
                scope: Scope::root(root.source.path),
                parent: None,
                origin: Origin::Root,
            })
            .collect(),
        visits: Vec::new(),
    };
    while !batch.next.is_empty() {
        let current = std::mem::take(&mut batch.next);
        let inputs = current
            .iter()
            .map(|item| Input {
                path: &item.path,
                edition: item.root.source.edition,
            })
            .collect::<Vec<_>>();
        let results = cache.scan(&inputs);
        for (owner, file) in current.into_iter().zip(results) {
            batch.expand(owner, file);
        }
    }
    batch.visits
}

#[cfg(test)]
#[path = "tests/walk.rs"]
mod tests;

pub struct Session<F>(FactCache<File<F>>);
impl<F: Extract> Default for Session<F> {
    fn default() -> Self {
        Self(FactCache::new(declarations::extract::<F>))
    }
}
impl<F: Extract> Session<F> {
    #[must_use]
    pub fn with_snapshot() -> Self {
        Self(FactCache::new(declarations::extract_snapshot::<F>))
    }

    #[must_use]
    pub fn parses(&self) -> usize {
        self.0.parses()
    }

    /// Inspect one immutable source without treating it as a module root.
    pub fn snapshot(
        &self,
        edition: ra_ap_syntax::Edition,
        text: String,
    ) -> Result<(SyntaxKey, std::sync::Arc<F>), SourceError> {
        let file = self.0.snapshot(edition, text)?;
        Ok((file.key, std::sync::Arc::clone(&file.facts)))
    }

    pub fn begin_metrics(&mut self) {
        self.0.begin_metrics();
    }

    pub fn end_metrics(&mut self) -> Option<whippy_source::metrics::SourceMetrics> {
        self.0.end_metrics()
    }

    pub fn walk<'a, T>(
        &mut self,
        roots: &[Root<'a, T>],
    ) -> Result<Vec<Visit<'a, T, F>>, SourceError> {
        self.0.advance()?;
        Ok(self.0.measure_traversal(|cache| traverse(roots, cache)))
    }
}
