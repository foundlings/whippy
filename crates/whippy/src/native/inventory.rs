//! Source inventory rules observe whole files, independently of Cargo reachability.
use std::{collections::BTreeSet, path::Path};
use ra_ap_syntax::Edition;
use whippy_lint_api::{Finding, Fix};
use whippy_lint_host::{Level, RustEdition, inventory};
use crate::{
    diagnostic::{
        Applicability, Code, Diagnostic, Edit, Position, Severity, Site, SourceRange, Suggestion,
    },
    facts::File,
    policy::Gap,
};
use super::Native;

impl Native {
    pub(crate) fn inventory(
        &mut self,
        root: &Path,
        session: &whippy_modules::Session<File>,
        gaps: &mut BTreeSet<Gap>,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        for index in 0..self.rules.len() {
            let Some((rule, lint)) = self.rules.get(index) else {
                continue;
            };
            if rule.auxiliary.is_some() && !self.tables.active.contains_key(&index) {
                continue;
            }
            let Some(selection) = &rule.inventory else {
                continue;
            };
            let severity = match rule.level {
                Level::Allow => continue,
                Level::Warn => Severity::Warning,
                Level::Deny | Level::Forbid => Severity::Error,
            };
            let edition = match selection.edition {
                RustEdition::E2015 => Edition::Edition2015,
                RustEdition::E2018 => Edition::Edition2018,
                RustEdition::E2021 => Edition::Edition2021,
                RustEdition::E2024 => Edition::Edition2024,
            };
            let code = Code::Lint(lint, severity);
            let entries = match inventory::collect(root, &selection.roots, &selection.exclude) {
                Ok(entries) => entries,
                Err(error) => {
                    gaps.insert(Gap::NativeLint {
                        path: root.to_owned(),
                        message: error.to_string(),
                    });
                    continue;
                },
            };
            for entry in entries {
                let path = Path::new(&entry.path);
                let (key, facts) = match session.snapshot(edition, entry.source) {
                    Ok(value) => value,
                    Err(error) => {
                        gaps.insert(Gap::NativeLint {
                            path: path.to_owned(),
                            message: error.to_string(),
                        });
                        continue;
                    },
                };
                let result = facts
                    .snapshot
                    .as_deref()
                    .ok_or(super::Error::Snapshot)
                    .and_then(|snapshot| {
                        self.rows(index, &entry.path, key, snapshot)
                            .map(|rows| (rows, &snapshot.source))
                    });
                match result {
                    Ok((rows, source)) => diagnostics
                        .extend(rows.iter().map(|row| diagnostic(code, path, source, row))),
                    Err(error) => {
                        gaps.insert(Gap::NativeLint {
                            path: path.to_owned(),
                            message: error.to_string(),
                        });
                    },
                }
            }
        }
    }
}

fn diagnostic(code: Code, path: &Path, source: &str, row: &Finding) -> Diagnostic {
    let start = || Position::at(source, usize::from(ra_ap_syntax::TextSize::from(row.start)));
    let end = Position::at(source, usize::from(ra_ap_syntax::TextSize::from(row.end)));
    let range = || SourceRange {
        path: path.to_owned(),
        start: start(),
        end_line: end.line,
        end_column: end.column,
    };
    let applicability = match row.fix {
        Fix::None => None,
        Fix::MaybeIncorrect => Some(Applicability::MaybeIncorrect),
        Fix::MachineApplicable => Some(Applicability::MachineApplicable),
    };
    Diagnostic {
        code,
        message: row.message.clone(),
        site: Some(Site {
            path: path.to_owned(),
            package: String::new(),
            target: String::new(),
            module: String::new(),
            mode: "inventory",
            position: Some(start()),
        }),
        primary_spans: vec![range()],
        suggestions: applicability
            .into_iter()
            .map(|applicability| Suggestion {
                applicability,
                edits: vec![Edit {
                    source: range(),
                    replacement: row.replacement.clone(),
                }],
            })
            .collect(),
    }
}
