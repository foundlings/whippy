//! A served process pins one set of native rules and options. File rules
//! observe only the relative path, edition-keyed source and derived facts.
mod syntax;
#[cfg(unix)]
mod inventory;
use std::{collections::HashMap, io::Write, path::Path, rc::Rc};
use whippy_levels::{Level, Lint};
use whippy_lint_api::Finding;
use whippy_lint_host::{Level as Selected, Rule};
use whippy_source::SyntaxKey;
use crate::source_policy::Active;

#[derive(Default)]
pub(crate) struct Native {
    rules: Vec<(Rule, &'static Lint<'static>)>,
    cache: HashMap<(usize, String, SyntaxKey), Rc<[Finding]>>,
    bytes: usize,
    callbacks: usize,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    #[error(transparent)]
    Library(#[from] whippy_lint_host::Error),
    #[error("native file snapshot unavailable")]
    Snapshot,
    #[error("native rule requires a UTF-8 workspace-relative path")]
    Path,
}

impl Native {
    pub(crate) fn load(manifest: &Path, root: &Path) -> Result<Self, Error> {
        let mut rules = whippy_lint_host::load(manifest, root)?;
        rules.sort_by(|a, b| a.id.cmp(&b.id));
        // Diagnostic codes use static descriptors. Intern only the bounded
        // selection once at startup, never plugin output or per-file data.
        let rules = rules
            .into_iter()
            .map(|rule| {
                let default = match rule.level {
                    Selected::Allow => Level::Allow,
                    Selected::Warn => Level::Warn,
                    Selected::Deny => Level::Deny,
                    Selected::Forbid => Level::Forbid,
                };
                let lint: &'static Lint<'static> = Box::leak(Box::new(Lint {
                    name: Box::leak(rule.id.clone().into_boxed_str()),
                    groups: &[],
                    default,
                }));
                (rule, lint)
            })
            .collect();
        Ok(Self {
            rules,
            ..Self::default()
        })
    }

    pub(crate) fn enabled(&self) -> bool {
        !self.rules.is_empty()
    }

    pub(crate) fn visit(
        &mut self,
        root: &Path,
        item: &Active<'_>,
        mut emit: impl FnMut(&'static Lint<'static>, &Finding),
    ) -> Result<(), Error> {
        let path = item
            .visit
            .path
            .strip_prefix(root)
            .map_err(|_cause| Error::Path)?
            .to_str()
            .ok_or(Error::Path)?;
        let snapshot = item.source.facts.snapshot.as_ref().ok_or(Error::Snapshot)?;
        for index in 0..self.rules.len() {
            let Some((rule, lint)) = self.rules.get(index) else {
                return Err(Error::Snapshot);
            };
            if rule.inventory.is_some() {
                continue;
            }
            let lint = *lint;
            let rows = self.rows(index, path, item.source.key, snapshot)?;
            for row in rows.iter() {
                emit(lint, row);
            }
        }
        Ok(())
    }

    fn rows(
        &mut self,
        index: usize,
        path: &str,
        source_key: SyntaxKey,
        snapshot: &crate::facts::Snapshot,
    ) -> Result<Rc<[Finding]>, Error> {
        let (rule, _) = self.rules.get(index).ok_or(Error::Snapshot)?;
        let key = (index, path.to_owned(), source_key);
        let rows = if let Some(cached) = self.cache.get(&key) {
            Rc::clone(cached)
        } else {
            self.callbacks = self.callbacks.saturating_add(1);
            let rows: Rc<[Finding]> = if rule.needs_syntax() {
                syntax::with_tree(&snapshot.tree, |access| {
                    rule.scan_with_syntax(path, &snapshot.source, &snapshot.facts, Some(access))
                })?
            } else {
                rule.scan(path, &snapshot.source, &snapshot.facts)?
            }
            .into();
            let size = rows.iter().fold(
                path.len()
                    .saturating_add(std::mem::size_of_val(rows.as_ref())),
                |total, r| {
                    total
                        .saturating_add(r.message.capacity())
                        .saturating_add(r.replacement.capacity())
                },
            );
            const LIMIT: usize = 32 * 1024 * 1024;
            if size <= LIMIT {
                if self.cache.len() >= 32768 || self.bytes.saturating_add(size) > LIMIT {
                    self.cache.clear();
                    self.bytes = 0;
                }
                self.cache.insert(key, Rc::clone(&rows));
                self.bytes = self.bytes.saturating_add(size);
            }
            rows
        };
        Ok(rows)
    }

    pub(crate) fn finish(&mut self, syntax_parses: usize) -> std::io::Result<()> {
        let callbacks = std::mem::take(&mut self.callbacks);
        if self.enabled()
            && let Some(path) = std::env::var_os("WHIPPY_PLUGIN_METRICS")
        {
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)?;
            writeln!(
                file,
                "{{\"callbacks\":{callbacks},\"syntax_parses\":{syntax_parses}}}"
            )?;
        }
        Ok(())
    }
}
