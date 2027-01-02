//! A served process pins one set of native rules and options. File rules
//! observe only the relative path, edition-keyed source, derived facts and declared auxiliary inputs.
mod auxiliary;
pub(crate) mod semantic;
mod syntax;
pub(crate) mod units;
mod output;
#[cfg(unix)]
mod inventory;
#[cfg(unix)]
mod join_cache;
#[cfg(unix)]
mod workspace;
#[cfg(unix)]
mod targets;
use std::{collections::HashMap, io::Write, path::Path, rc::Rc};
use whippy_levels::{Level, Lint};
use whippy_lint_api::Finding;
use whippy_lint_host::{Level as Selected, Rule};
use whippy_source::SyntaxKey;
use crate::source_policy::Active;

#[derive(PartialEq, Eq, Hash)]
enum CacheKey {
    File(
        usize,
        String,
        SyntaxKey,
        Option<auxiliary::Key>,
        Option<blake3::Hash>,
    ),
    Unit(usize, blake3::Hash),
    #[cfg(unix)]
    Workspace(usize, blake3::Hash),
}

#[derive(Default)]
pub(crate) struct Native {
    rules: Vec<(Rule, &'static Lint<'static>)>,
    tables: auxiliary::Tables,
    plans: semantic::PlanCache,
    graph: whippy_discovery::cache::GraphCache,
    #[cfg(unix)]
    joins: join_cache::JoinCache,
    cache: HashMap<CacheKey, Rc<[Finding]>>,
    target_cache: HashMap<CacheKey, Rc<[whippy_lint_host::targets::TargetFinding]>>,
    bytes: usize,
    callbacks: usize,
}

#[derive(Debug, thiserror::Error)]
pub(crate) enum Error {
    #[error("requested native semantic evidence unavailable")]
    MissingEvidence,
    #[error("cannot encode native semantic evidence")]
    Encoding(#[source] serde_json::Error),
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
                    groups: Box::leak(
                        rule.groups
                            .iter()
                            .map(|name| &*Box::leak(name.to_owned().into_boxed_str()))
                            .collect::<Vec<_>>()
                            .into_boxed_slice(),
                    ),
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

    /// Only complete, file-local callbacks can prove absence at a source attribute.
    pub(crate) fn covers_expectation(&self, selector: &str) -> bool {
        let mut matched = false;
        for (rule, lint) in &self.rules {
            if lint.name != selector && !lint.groups.contains(&selector) {
                continue;
            }
            if rule.scope != whippy_lint_api::Scope::File
                || rule.inventory.is_some()
                || rule.needs_semantics()
                || rule.auxiliary.is_some()
            {
                return false;
            }
            matched = true;
        }
        matched
    }

    pub(crate) fn visit(
        &mut self,
        root: &Path,
        item: &Active<'_>,
        observations: &crate::methods::Observations,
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
            // Preparation already recorded the failure for a rejected plan.
            if (rule.needs_semantics() && !item.plans.contains(index))
                || rule.needs_unit()
                || rule.inventory.is_some()
                || (rule.auxiliary.is_some() && !self.tables.active.contains_key(&index))
            {
                continue;
            }
            let lint = *lint;
            let evidence = if rule.needs_semantics() {
                let relative = item
                    .source
                    .physical
                    .strip_prefix(root)
                    .map_err(|_| Error::Path)?;
                Some(
                    item.plans
                        .encode(index, observations.get(relative, item.unit()))?,
                )
            } else {
                None
            };
            let rows = self.rows(index, path, item.source.key, snapshot, evidence.as_deref())?;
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
        evidence: Option<&str>,
    ) -> Result<Rc<[Finding]>, Error> {
        let (rule, _) = self.rules.get(index).ok_or(Error::Snapshot)?;
        let identity = self.tables.active.get(&index).copied();
        if identity.is_some() != rule.auxiliary.is_some() {
            return Err(Error::Snapshot);
        }
        if rule.needs_semantics() != evidence.is_some() {
            return Err(Error::MissingEvidence);
        }
        let key = CacheKey::File(
            index,
            path.to_owned(),
            source_key,
            identity,
            evidence.map(|s| blake3::hash(s.as_bytes())),
        );
        let rows = if let Some(cached) = self.cache.get(&key) {
            Rc::clone(cached)
        } else {
            let combined;
            let facts = if let Some(rows) = evidence {
                let prefix = snapshot.facts.strip_suffix('}').ok_or(Error::Snapshot)?;
                combined = format!(r#"{prefix},"semantic_v1":{rows}}}"#);
                combined.as_str()
            } else if let Some(id) = identity {
                let table = self.tables.values.get(&id).ok_or(Error::Snapshot)?;
                // Snapshot facts are always a nonempty JSON object. Splice
                // the pre-encoded table without parsing it for each file.
                let prefix = snapshot.facts.strip_suffix('}').ok_or(Error::Snapshot)?;
                combined = format!(r#"{prefix},"auxiliary":{table}}}"#);
                combined.as_str()
            } else {
                snapshot.facts.as_str()
            };
            self.callbacks = self.callbacks.saturating_add(1);
            let rows: Rc<[Finding]> = if rule.needs_syntax() {
                syntax::with_tree(&snapshot.tree, |access| {
                    rule.scan_with_syntax(path, &snapshot.source, facts, Some(access))
                })?
            } else {
                rule.scan(path, &snapshot.source, facts)?
            }
            .into();
            self.remember(key, &rows, path.len());
            rows
        };
        Ok(rows)
    }

    fn remember(&mut self, key: CacheKey, rows: &Rc<[Finding]>, path_len: usize) {
        let size = rows.iter().fold(
            path_len.saturating_add(std::mem::size_of_val(rows.as_ref())),
            |total, r| {
                total
                    .saturating_add(r.message.capacity())
                    .saturating_add(r.replacement.capacity())
            },
        );
        if self.reserve_cache(size) {
            self.cache.insert(key, Rc::clone(rows));
        }
    }

    fn reserve_cache(&mut self, size: usize) -> bool {
        const LIMIT: usize = 32 * 1024 * 1024;
        if size > LIMIT {
            return false;
        }
        if self.cache.len() + self.target_cache.len() >= 32768
            || self.bytes.saturating_add(size) > LIMIT
        {
            self.cache.clear();
            self.target_cache.clear();
            self.bytes = 0;
        }
        self.bytes += size;
        true
    }

    pub(crate) fn finish(&mut self, syntax_parses: usize) -> std::io::Result<()> {
        let callbacks = std::mem::take(&mut self.callbacks);
        let planning = std::mem::take(&mut self.plans.callbacks);
        let tables = std::mem::take(&mut self.tables.built);
        if self.enabled()
            && let Some(path) = std::env::var_os("WHIPPY_PLUGIN_METRICS")
        {
            let mut file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(path)?;
            let mut counts =
                serde_json::json!({"callbacks": callbacks, "syntax_parses": syntax_parses});
            if self.rules.iter().any(|(rule, _)| rule.needs_semantics())
                && let Some(fields) = counts.as_object_mut()
            {
                fields.insert("planning_callbacks".into(), planning.into());
            }
            if self.rules.iter().any(|(rule, _)| rule.auxiliary.is_some())
                && let Some(fields) = counts.as_object_mut()
            {
                fields.insert("auxiliary_tables".into(), tables.into());
            }
            #[cfg(unix)]
            if self.rules.iter().any(|(r, _)| r.workspace().is_some())
                && let Some(fields) = counts.as_object_mut()
            {
                fields.insert("fact_entries".into(), self.joins.len().into());
                fields.insert("fact_bytes".into(), self.joins.bytes().into());
            }
            writeln!(file, "{counts}")?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod cache_tests {
    use super::*;
    use whippy_lint_api::Fix;

    #[test]
    fn verdict_eviction_preserves_rule_isolation_and_current_rows() {
        let mut host = Native::default();
        let digest = blake3::hash(b"shared input");
        let rows: Rc<[Finding]> = vec![Finding {
            start: 0,
            end: 1,
            message: "x".repeat(512 * 1024),
            replacement: String::new(),
            fix: Fix::None,
        }]
        .into();
        // Reuse the allocation to exercise the production accounting limit cheaply.
        for rule in 0..64 {
            host.remember(CacheKey::Unit(rule, digest), &rows, 0);
            assert!(host.bytes <= 32 * 1024 * 1024);
        }
        assert!(!host.cache.contains_key(&CacheKey::Unit(0, digest)));
        let latest = host.cache.get(&CacheKey::Unit(63, digest));
        assert!(latest.is_some_and(|value| Rc::ptr_eq(value, &rows)));
        let replacement: Rc<[Finding]> = Rc::from([]);
        host.remember(CacheKey::Unit(0, digest), &replacement, 0);
        assert!(
            host.cache
                .get(&CacheKey::Unit(0, digest))
                .is_some_and(|value| value.is_empty())
        );
        assert!(
            host.cache
                .get(&CacheKey::Unit(63, digest))
                .is_some_and(|value| Rc::ptr_eq(value, &rows))
        );
    }
}
