//! Workspace callbacks consume one complete, sorted inventory. Partial output
//! never enters the diagnostic stream or the final-result cache.
use std::{
    collections::{BTreeMap, BTreeSet},
    path::Path,
    rc::Rc,
};
use serde::{Deserialize, Serialize};
use whippy_lint_api::{Finding, Fix, Status};
use whippy_lint_host::{
    inventory::{self, Entry},
    Error as HostError, Level, Workspace,
};
use crate::{
    diagnostic::{Code, Diagnostic, Severity},
    policy::Gap,
};
use super::{Native, CacheKey, output::diagnostic};

#[derive(Debug, thiserror::Error)]
pub(super) enum Error {
    #[error("workspace callbacks require a complete inventory")]
    Partial,
    #[error("workspace callback cancelled")]
    Cancelled,
    #[error("invalid workspace callback response")]
    Invalid,
    #[error(transparent)]
    Host(#[from] HostError),
    #[error(transparent)]
    Inventory(#[from] inventory::Error),
    #[error(transparent)]
    Encoding(#[from] serde_json::Error),
}

#[derive(Deserialize)]
#[serde(tag = "status", rename_all = "lowercase", deny_unknown_fields)]
enum FileFact {
    Ready { version: u32, data: Vec<u8> },
    Cancelled,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Report {
    path: String,
    start: u32,
    end: u32,
    message: String,
}

#[derive(Serialize)]
#[serde(tag = "action", rename_all = "lowercase")]
enum Request<'a> {
    Extract {
        version: u32,
    },
    Full {
        sources: BTreeMap<&'a str, &'a str>,
    },
    Join {
        version: u32,
        facts: BTreeMap<&'a str, &'a [u8]>,
    },
}

fn message(row: &Finding) -> Result<&str, Error> {
    if row.start != 0 || row.end != 0 || row.fix != Fix::None {
        return Err(Error::Invalid);
    }
    Ok(&row.message)
}

impl Native {
    pub(crate) fn workspace(
        &mut self,
        root: &Path,
        partial: bool,
        gaps: &mut BTreeSet<Gap>,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        for index in 0..self.rules.len() {
            let Some((rule, lint)) = self.rules.get(index) else {
                continue;
            };
            let Some(mode) = rule.workspace() else {
                continue;
            };
            let severity = match rule.level {
                Level::Allow => continue,
                Level::Warn => Severity::Warning,
                Level::Deny | Level::Forbid => Severity::Error,
            };
            let code = Code::Lint(lint, severity);
            let result = if partial {
                Err(Error::Partial)
            } else {
                self.scan_inventory(index, mode, code, root)
            };
            match result {
                Ok(rows) => diagnostics.extend(rows),
                Err(error) => {
                    gaps.insert(Gap::NativeLint {
                        path: root.to_owned(),
                        message: format!("{}: {error}", <&str>::from(code)),
                    });
                },
            }
        }
    }

    fn scan_inventory(
        &mut self,
        index: usize,
        mode: Workspace,
        code: Code,
        root: &Path,
    ) -> Result<Vec<Diagnostic>, Error> {
        let selection = self
            .rules
            .get(index)
            .and_then(|(rule, _)| rule.inventory.as_ref())
            .ok_or(Error::Partial)?;
        let entries = inventory::collect(root, &selection.roots, &selection.exclude)?;
        let mut identity = blake3::Hasher::new();
        let digests: Vec<_> = entries
            .iter()
            .map(|entry| {
                let hash = blake3::hash(entry.source.as_bytes());
                identity.update(&entry.path.len().to_le_bytes());
                identity.update(entry.path.as_bytes());
                identity.update(hash.as_bytes());
                hash
            })
            .collect();
        let key = CacheKey::Workspace(index, identity.finalize());
        if let Some(rows) = self.cache.get(&key) {
            return translate(&entries, code, rows);
        }
        let rows: Rc<[Finding]> = match mode {
            Workspace::Targets => {
                return self.target_diagnostics(index, key, code, &entries, || {
                    let sources = entries
                        .iter()
                        .map(|e| (e.path.as_str(), e.source.as_str()))
                        .collect();
                    serde_json::to_string(&Request::Full { sources })
                });
            },
            Workspace::Full => self.full(index, &entries)?,
            Workspace::Join(version) => match self.join(index, version.get(), &entries, &digests) {
                Ok(rows) => rows,
                Err(
                    Error::Invalid
                    | Error::Encoding(_)
                    | Error::Host(HostError::ScanStatus(Status::Unsupported)),
                ) => self.full(index, &entries)?,
                Err(error) => return Err(error),
            },
        }
        .into();
        let diagnostics = translate(&entries, code, &rows)?;
        self.remember(key, &rows, 0);
        Ok(diagnostics)
    }

    fn invoke(
        &mut self,
        index: usize,
        path: &str,
        source: &str,
        request: &Request<'_>,
    ) -> Result<Vec<Finding>, Error> {
        let (rule, _) = self.rules.get(index).ok_or(Error::Partial)?;
        let encoded = serde_json::to_string(request)?;
        self.callbacks = self.callbacks.saturating_add(1);
        Ok(rule.scan_workspace(path, source, &encoded)?)
    }

    fn full(&mut self, index: usize, entries: &[Entry]) -> Result<Vec<Finding>, Error> {
        let sources = entries
            .iter()
            .map(|entry| (entry.path.as_str(), entry.source.as_str()))
            .collect();
        self.invoke(index, "", "", &Request::Full { sources })
    }

    fn join(
        &mut self,
        index: usize,
        version: u32,
        entries: &[Entry],
        digests: &[blake3::Hash],
    ) -> Result<Vec<Finding>, Error> {
        let mut values = Vec::with_capacity(entries.len());
        let mut remaining = 16usize * 1024 * 1024;
        for (entry, &hash) in entries.iter().zip(digests) {
            let path = entry.path.as_str();
            let data = if let Some(found) = self.joins.get(index, version, path, hash) {
                found
            } else {
                let batch =
                    self.invoke(index, path, &entry.source, &Request::Extract { version })?;
                let [row] = batch.as_slice() else {
                    return Err(Error::Invalid);
                };
                let bytes: Rc<[u8]> = match serde_json::from_str(message(row)?)? {
                    FileFact::Ready {
                        version: actual,
                        data,
                    } if actual == version => data.into(),
                    FileFact::Ready { .. } => return Err(Error::Invalid),
                    FileFact::Cancelled => return Err(Error::Cancelled),
                };
                self.joins
                    .insert(index, version, path, hash, Rc::clone(&bytes));
                bytes
            };
            remaining = remaining.checked_sub(data.len()).ok_or(HostError::Limit)?;
            values.push((path, data));
        }
        if values.len() != entries.len() {
            return Err(Error::Partial);
        }
        let facts = values
            .iter()
            .map(|(path, data)| (*path, data.as_ref()))
            .collect();
        self.invoke(index, "", "", &Request::Join { version, facts })
    }
}

fn translate(entries: &[Entry], code: Code, rows: &[Finding]) -> Result<Vec<Diagnostic>, Error> {
    rows.iter()
        .map(|row| {
            let report: Report = serde_json::from_str(message(row)?)?;
            let index = entries
                .binary_search_by(|entry| entry.path.cmp(&report.path))
                .map_err(|_cause| Error::Invalid)?;
            let entry = entries.get(index).ok_or(Error::Invalid)?;
            let start = usize::try_from(report.start).map_err(|_cause| Error::Invalid)?;
            let end = usize::try_from(report.end).map_err(|_cause| Error::Invalid)?;
            entry.source.get(start..end).ok_or(Error::Invalid)?;
            let finding = Finding {
                start: report.start,
                end: report.end,
                message: report.message,
                replacement: String::new(),
                fix: Fix::None,
            };
            Ok(diagnostic(
                code,
                Path::new(&entry.path),
                &entry.source,
                &finding,
                "",
                "",
                "workspace",
            ))
        })
        .collect()
}
